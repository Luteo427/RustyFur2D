# Записи 182001–183000

[По модулям](README.md) · [Предыдущий том](symbols-0182.md) · [Следующий том](symbols-0184.md)

<a id="sym-182001"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetStylusID::__anon3c3e926c0402

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 836 · function

```
UE::StylusInput::Wintab::FWintabInstance::GetStylusID::__anon3c3e926c0402
```

Лямбда AST · строки 836–850

```
835 Захват лямбды — [&TabletContexts = TabletContexts, TabletContextID, CursorIndex]
837 Если (const TSharedPtr<FTabletContext> TabletContextPtr = TabletContexts.Get(TabletContextID))
839   Объявляет — const FTabletContext& TabletContext = *TabletContextPtr;
840   Если (TabletContext.WintabFirstCursor <= CursorIndex && CursorIndex < static_cast<uint8>(TabletContext.WintabFirstCursor + TabletContext.WintabNumCursors))
842     Объявляет — const int8 CursorIndexTypeInt = CursorIndex - TabletContext.WintabFirstCursor;
843     Если (0 <= CursorIndexTypeInt && CursorIndexTypeInt < static_cast<int8>(ECursorIndexType::Num_Enumerators))
845       Возвращает static_cast<ECursorIndexType>(CursorIndexTypeInt)
849 Возвращает ECursorIndexType::Invalid_Enumerator
```

<a id="sym-182002"></a>

## UE::StylusInput::Wintab::FWintabInstance::ClearTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 925 · function

```
void UE::StylusInput::Wintab::FWintabInstance::ClearTabletContexts()
```

AST · строки 925–946

```
927 Цикл — for (int32 Index = 0, NumIndices = TabletContexts.Num(); Index < NumIndices; ++Index)
929   Объявляет — const HCTX WintabContextHandle = TabletContexts[Index]->WintabContextHandle;
931   Вызывает Interface.UnregisterTabletContext(WintabContextHandle)
933   Если (WintabAPI.WtClose(WintabContextHandle))
935     Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Closed Wintab context with handle {0}."), {HctxToUint32(WintabContextHandle)}))
938   Иначе
940     Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not close Wintab context with handle {0}."), {HctxToUint32(WintabContextHandle)}))
945 Вызывает TabletContexts.Clear()
```

<a id="sym-182003"></a>

## UE::StylusInput::Wintab::FWintabInstance::UpdateTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 948 · function

```
void UE::StylusInput::Wintab::FWintabInstance::UpdateTabletContexts()
```

AST · строки 948–1010

```
950 Вызывает ClearTabletContexts()
952 Объявляет — UINT WintabContextIndex = 0;
953 Объявляет — LOGCONTEXTW WintabContext;
955 Цикл с условием — while (WintabAPI.WtInfo(WTI_DDCTXS + WintabContextIndex, 0, &WintabContext) == sizeof(WintabContext))
957   Если (!SetupWintabContext(WintabAPI, WintabContextIndex, WintabContext))
959     Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Failed to setup Wintab context with index {0}."), {WintabContextIndex}))
960     Операция — ++WintabContextIndex
961     Переходит к следующей итерации — continue;
964   Объявляет — const HCTX WintabContextHandle = WintabAPI.WtOpen(OSWindowHandle, &WintabContext, Windows::TRUE);
965   Если (!WintabContextHandle)
967     Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Failed to open Wintab context with index {0}."), {WintabContextIndex}))
968     Операция — ++WintabContextIndex
969     Переходит к следующей итерации — continue;
972   Вызывает Interface.RegisterTabletContext(WintabContextHandle, this)
974   Объявляет — const uint32 TabletContextID = HctxToUint32(WintabContextHandle);
976   Объявляет — TSharedRef<FTabletContext> TabletContextPtr = [&TabletContexts = TabletContexts, TabletContextID] { if (TabletContexts.Contains(TabletContextID)) { return TabletContexts.Get(TabletContextID).ToSharedRef(); } return TabletContexts.Add(TabletContextID); }();
985   Объявляет — FTabletContext& TabletContext = *TabletContextPtr;
987   Если (!SetupTabletContext(WintabAPI, WintabContextIndex, WintabContextHandle, WintabContext, WindowRect, TabletContext, &CurrentStylusID))
989     Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Failed setting up tablet context with ID {0}."), {TabletContextID}))
991     Вызывает TabletContexts.Remove(TabletContextID)
993     Вызывает Interface.UnregisterTabletContext(WintabContextHandle)
995     Если (!WintabAPI.WtClose(WintabContextHandle))
997       Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not close Wintab context with handle {0}."), {HctxToUint32(WintabContextHandle)}))
1000     Операция — ++WintabContextIndex
1001     Переходит к следующей итерации — continue;
1004   Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Added tablet context for ID {0} [{1}, {2}]."), { TabletContext.ID, TabletContext.Name , TabletContext.PlugAndPlayID }))
1008   Операция — ++WintabContextIndex
```

<a id="sym-182004"></a>

## UE::StylusInput::Wintab::FWintabInstance::UpdateTabletContexts::__anon3c3e926c0502

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 977 · function

```
UE::StylusInput::Wintab::FWintabInstance::UpdateTabletContexts::__anon3c3e926c0502
```

Лямбда AST · строки 977–983

```
976 Захват лямбды — [&TabletContexts = TabletContexts, TabletContextID]
978 Если (TabletContexts.Contains(TabletContextID))
980   Возвращает TabletContexts.Get(TabletContextID).ToSharedRef()
982 Возвращает TabletContexts.Add(TabletContextID)
```

<a id="sym-182005"></a>

## UE::StylusInput::Wintab::FWintabInstance::UpdateWindowRect

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 1012 · function

```
void UE::StylusInput::Wintab::FWintabInstance::UpdateWindowRect()
```

AST · строки 1012–1018

```
1014 Если (!ensure(WintabAPI.GetWindowRect(OSWindowHandle, &WindowRect)))
1016   Вызывает LogError(LOG_PREAMBLE, "Could not retrieve window rectangle; coordinates mapping will be incorrect!")
```

<a id="sym-182006"></a>

## UE::StylusInput::Wintab::FWintabInstance::ProcessCursorChange

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 1020 · function

```
void UE::StylusInput::Wintab::FWintabInstance::ProcessCursorChange(uint32 TabletContextID,const PACKET & WintabPacket)
```

AST · строки 1020–1039

```
1022 Вызывает check(bCursorChange)
1024 Ветка препроцессора — #if CHECK_MESSAGE_ORDER_ASSUMPTIONS
1025   Если (CursorChangeTabletContextID != TabletContextID || !(CursorChangeSerialNumber == 0 || CursorChangeSerialNumber == WintabPacket.pkSerialNumber))
1027     Вызывает DebugEvent("Cursor change assumptions violated: the next packet does not match the previous WT_PROXIMITY/WT_CSRCHANGE messages.")
1031 Записывает в CurrentStylusID значение GetStylusID(TabletContextID, WintabPacket.pkCursor)
1033 Записывает в bCursorChange значение false
1035 Ветка препроцессора — #if CHECK_MESSAGE_ORDER_ASSUMPTIONS
1036   Записывает в CursorChangeTabletContextID значение 0
1037   Записывает в CursorChangeSerialNumber значение 0
```

<a id="sym-182007"></a>

## UE::StylusInput::Wintab::FWintabInstance::ProcessPacket

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 1041 · function

```
FStylusInputPacket UE::StylusInput::Wintab::FWintabInstance::ProcessPacket(uint32 TabletContextID,const PACKET & WintabPacket)
```

AST · строки 1041–1071

```
1043 Объявляет — FStylusInputPacket Packet{TabletContextID};
1045 Если (const FTabletContext* TabletContext = GetTabletContextInternal(TabletContextID))
1047   Объявляет — const ETabletSupportedProperties Supported = TabletContext->SupportedProperties;
1051   Объявляет — const bool bPacketOnDigitizer = static_cast<bool>(Supported & ETabletSupportedProperties::NormalPressure) ? WintabPacket.pkNormalPressure > 0 : !static_cast<bool>(Supported & ETabletSupportedProperties::Z) || WintabPacket.pkZ == 0;
1055   Записывает в Packet.Type значение bPacketOnDigitizer ? bLastPacketOnDigitizer ? EPacketType::OnDigitizer : EPacketType::StylusDown : bLastPacketOnDigitizer ? EPacketType::StylusUp : EPacketType::AboveDigitizer
1058   Записывает в bLastPacketOnDigitizer значение bPacketOnDigitizer
1061   Записывает в Packet.PenStatus значение bPacketOnDigitizer ? EPenStatus::CursorIsTouching : EPenStatus::None
1063   Цикл — for (int32 Index = 0, Num = TabletContext->NumPacketProperties; Index < Num; ++Index)
1065     Объявляет — const FPacketPropertyHandler& PropertyHandler = TabletContext->PacketPropertyHandlers[Index];
1066     Вызывает PropertyHandler.SetProperty(Packet, WintabPacket, PropertyHandler.SetPropertyData)
1070 Возвращает Packet
```

<a id="sym-182008"></a>

## UE::StylusInput::Wintab::FWintabInstance::DebugEvent

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 1073 · function

```
void UE::StylusInput::Wintab::FWintabInstance::DebugEvent(const FString & Message)
```

AST · строки 1073–1079

```
1075 Перебор — for (IStylusInputEventHandler* EventHandler : EventHandlers)
1077   Вызывает EventHandler->OnDebugEvent(Message, this)
```

<a id="sym-182009"></a>

## UE::StylusInput::Wintab::FWintabInstance::FWintabInstance

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 28 · prototype

```
UE::StylusInput::Wintab::FWintabInstance::FWintabInstance(uint32 ID,HWND OSWindowHandle,FWintabInterface & Interface)
```

[Разбор связанной реализации](symbols-0182.md#sym-181980)

<a id="sym-182010"></a>

## UE::StylusInput::Wintab::FWintabInstance::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 31 · prototype

```
bool UE::StylusInput::Wintab::FWintabInstance::AddEventHandler(IStylusInputEventHandler * EventHandler,EEventHandlerThread Thread)
```

[Разбор связанной реализации](symbols-0182.md#sym-181982)

<a id="sym-182011"></a>

## UE::StylusInput::Wintab::FWintabInstance::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 32 · prototype

```
bool UE::StylusInput::Wintab::FWintabInstance::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181983)

<a id="sym-182012"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetTabletContext

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 34 · prototype

```
const TSharedPtr<IStylusInputTabletContext> UE::StylusInput::Wintab::FWintabInstance::GetTabletContext(uint32 TabletContextID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181984)

<a id="sym-182013"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 35 · prototype

```
const TSharedPtr<IStylusInputStylusInfo> UE::StylusInput::Wintab::FWintabInstance::GetStylusInfo(uint32 StylusID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181985)

<a id="sym-182014"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 37 · prototype

```
float UE::StylusInput::Wintab::FWintabInstance::GetPacketsPerSecond(EEventHandlerThread EventHandlerThread) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181986)

<a id="sym-182015"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetInterfaceName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 39 · prototype

```
FName UE::StylusInput::Wintab::FWintabInstance::GetInterfaceName()
```

[Разбор связанной реализации](symbols-0182.md#sym-181987)

<a id="sym-182016"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 40 · prototype

```
FText UE::StylusInput::Wintab::FWintabInstance::GetName()
```

[Разбор связанной реализации](symbols-0182.md#sym-181988)

<a id="sym-182017"></a>

## UE::StylusInput::Wintab::FWintabInstance::WasInitializedSuccessfully

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 42 · prototype

```
bool UE::StylusInput::Wintab::FWintabInstance::WasInitializedSuccessfully() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181989)

<a id="sym-182018"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetOSWindowHandle

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 44 · function

```
HWND UE::StylusInput::Wintab::FWintabInstance::GetOSWindowHandle() const
```

AST · строки 44–44

```
44 Возвращает OSWindowHandle
```

<a id="sym-182019"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnPacket

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 46 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::OnPacket(HCTX TabletContextHandle,UINT SerialNumber)
```

[Разбор связанной реализации](symbols-0182.md#sym-181990)

<a id="sym-182020"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnProximity

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 47 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::OnProximity(HCTX TabletContextHandle,LPARAM LParam)
```

[Разбор связанной реализации](symbols-0182.md#sym-181991)

<a id="sym-182021"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnCursorChange

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 48 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::OnCursorChange(HCTX TabletContextHandle,UINT SerialNumber)
```

[Разбор связанной реализации](symbols-0182.md#sym-181992)

<a id="sym-182022"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnInfoChange

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 49 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::OnInfoChange()
```

[Разбор связанной реализации](symbols-0182.md#sym-181993)

<a id="sym-182023"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnWindowActivated

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 50 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::OnWindowActivated()
```

[Разбор связанной реализации](symbols-0182.md#sym-181994)

<a id="sym-182024"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnWindowPosChanged

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 51 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::OnWindowPosChanged()
```

[Разбор связанной реализации](symbols-0182.md#sym-181995)

<a id="sym-182025"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnDisplayChange

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 52 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::OnDisplayChange()
```

[Разбор связанной реализации](symbols-0182.md#sym-181996)

<a id="sym-182026"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnDpiChanged

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 53 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::OnDpiChanged()
```

[Разбор связанной реализации](symbols-0182.md#sym-181997)

<a id="sym-182027"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetTabletContextInternal

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 56 · prototype

```
const FTabletContext * UE::StylusInput::Wintab::FWintabInstance::GetTabletContextInternal(uint32 TabletContextID) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181998)

<a id="sym-182028"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetStylusID

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 57 · prototype

```
uint32 UE::StylusInput::Wintab::FWintabInstance::GetStylusID(uint32 TabletContextID,uint32 CursorIndex)
```

[Разбор связанной реализации](symbols-0182.md#sym-181999)

<a id="sym-182029"></a>

## UE::StylusInput::Wintab::FWintabInstance::ClearTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 59 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::ClearTabletContexts()
```

[Разбор связанной реализации](symbols-0183.md#sym-182002)

<a id="sym-182030"></a>

## UE::StylusInput::Wintab::FWintabInstance::UpdateTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 60 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::UpdateTabletContexts()
```

[Разбор связанной реализации](symbols-0183.md#sym-182003)

<a id="sym-182031"></a>

## UE::StylusInput::Wintab::FWintabInstance::UpdateWindowRect

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 61 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::UpdateWindowRect()
```

[Разбор связанной реализации](symbols-0183.md#sym-182005)

<a id="sym-182032"></a>

## UE::StylusInput::Wintab::FWintabInstance::ProcessCursorChange

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 63 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::ProcessCursorChange(uint32 TabletContextID,const PACKET & WintabPacket)
```

[Разбор связанной реализации](symbols-0183.md#sym-182006)

<a id="sym-182033"></a>

## UE::StylusInput::Wintab::FWintabInstance::ProcessPacket

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 64 · prototype

```
FStylusInputPacket UE::StylusInput::Wintab::FWintabInstance::ProcessPacket(uint32 TabletContextID,const PACKET & WintabPacket)
```

[Разбор связанной реализации](symbols-0183.md#sym-182007)

<a id="sym-182034"></a>

## UE::StylusInput::Wintab::FWintabInstance::DebugEvent

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.h, строка 66 · prototype

```
void UE::StylusInput::Wintab::FWintabInstance::DebugEvent(const FString & Message)
```

[Разбор связанной реализации](symbols-0183.md#sym-182008)

<a id="sym-182035"></a>

## UE::StylusInput::Wintab::FWintabInterface::FWintabInterface

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 23 · function

```
UE::StylusInput::Wintab::FWintabInterface::FWintabInterface()
```

AST · строки 23–33

```
24 Инициализирует — : MessageHandler(*this)
26 Если (FSlateApplication::IsInitialized())
28   Если (const TSharedPtr<GenericApplication> WindowsApplication = FSlateApplication::Get().GetPlatformApplication())
30     Вызывает static_cast<FWindowsApplication*>(WindowsApplication.Get())->AddMessageHandler(MessageHandler)
```

<a id="sym-182036"></a>

## UE::StylusInput::Wintab::FWintabInterface::~FWintabInterface

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 35 · function

```
UE::StylusInput::Wintab::FWintabInterface::~FWintabInterface()
```

AST · строки 35–44

```
37 Если (FSlateApplication::IsInitialized())
39   Если (const TSharedPtr<GenericApplication> WindowsApplication = FSlateApplication::Get().GetPlatformApplication())
41     Вызывает static_cast<FWindowsApplication*>(WindowsApplication.Get())->RemoveMessageHandler(MessageHandler)
```

<a id="sym-182037"></a>

## UE::StylusInput::Wintab::FWintabInterface::GetName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 46 · function

```
FName UE::StylusInput::Wintab::FWintabInterface::GetName() const
```

Возвращает результат FWintabAPI::GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FWintabAPI::GetName()
```

<a id="sym-182038"></a>

## UE::StylusInput::Wintab::FWintabInterface::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 51 · function

```
IStylusInputInstance * UE::StylusInput::Wintab::FWintabInterface::CreateInstance(SWindow & Window)
```

AST · строки 51–82

```
53 Если (FRefCountedInstance* ExistingRefCountedInstance = Instances.Find(&Window))
55   Операция — ++ExistingRefCountedInstance->RefCount
56   Возвращает ExistingRefCountedInstance->Instance.Get()
59 Объявляет — HWND OSWindowHandle = [&Window] { const TSharedPtr<const FGenericWindow> NativeWindow = Window.GetNativeWindow(); return NativeWindow.IsValid() ? static_cast<HWND>(NativeWindow->GetOSWindowHandle()) : nullptr; }();
65 Если (!OSWindowHandle)
67   Вызывает LogError("WintabInterface", "Could not get native window handle.")
68   Возвращает nullptr
71 Объявляет — FWintabInstance* NewInstance = Instances.Emplace( &Window, {MakeUnique<FWintabInstance>(NextInstanceID++, OSWindowHandle, *this), 1}).Instance.Get();
73 Если (!ensureMsgf(NewInstance, TEXT("WintabInterface: Failed to create stylus input instance.")))
75   Вызывает Instances.Remove(&Window)
76   Возвращает nullptr
79 Вызывает InstancesByHwnd.Add(OSWindowHandle, NewInstance)
81 Возвращает NewInstance
```

<a id="sym-182039"></a>

## UE::StylusInput::Wintab::FWintabInterface::CreateInstance::__anoncc2b20480102

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 60 · function

```
UE::StylusInput::Wintab::FWintabInterface::CreateInstance::__anoncc2b20480102
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — [&Window]
61 Объявляет — const TSharedPtr<const FGenericWindow> NativeWindow = Window.GetNativeWindow();
62 Возвращает NativeWindow.IsValid() ? static_cast<HWND>(NativeWindow->GetOSWindowHandle()) : nullptr
```

<a id="sym-182040"></a>

## UE::StylusInput::Wintab::FWintabInterface::ReleaseInstance

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 84 · function

```
bool UE::StylusInput::Wintab::FWintabInterface::ReleaseInstance(IStylusInputInstance * Instance)
```

AST · строки 84–115

```
86 Вызывает check(Instance)
88 Объявляет — FWintabInstance *const WindowsInstance = static_cast<FWintabInstance*>(Instance);
91 Перебор — for (TTuple<SWindow*, FRefCountedInstance>& Entry : Instances)
93   Объявляет — FRefCountedInstance& RefCountedInstance = Entry.Get<1>();
95   Если (RefCountedInstance.Instance.Get() == WindowsInstance)
98     Вызывает check(RefCountedInstance.RefCount > 0)
99     Если (--RefCountedInstance.RefCount == 0)
102       Если (FWintabInstance* InstanceToBeRemoved = RefCountedInstance.Instance.Get())
104         Вызывает InstancesByHwnd.Remove(InstanceToBeRemoved->GetOSWindowHandle())
106       Вызывает Instances.Remove(Entry.Key)
109     Возвращает true
113 Вызывает ensureMsgf(false, TEXT("WintabInterface: Failed to find provided instance."))
114 Возвращает false
```

<a id="sym-182041"></a>

## UE::StylusInput::Wintab::FWintabInterface::RegisterTabletContext

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 117 · function

```
void UE::StylusInput::Wintab::FWintabInterface::RegisterTabletContext(HCTX Handle,FWintabInstance * Instance)
```

AST · строки 117–121

```
119 Вызывает check(IsInGameThread())
120 Вызывает InstancesByHctx.Add(Handle, Instance)
```

<a id="sym-182042"></a>

## UE::StylusInput::Wintab::FWintabInterface::UnregisterTabletContext

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 123 · function

```
void UE::StylusInput::Wintab::FWintabInterface::UnregisterTabletContext(HCTX Handle)
```

AST · строки 123–127

```
125 Вызывает check(IsInGameThread())
126 Вызывает InstancesByHctx.Remove(Handle)
```

<a id="sym-182043"></a>

## UE::StylusInput::Wintab::FWintabInterface::FindInstanceByHctx

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 129 · function

```
FWintabInstance * UE::StylusInput::Wintab::FWintabInterface::FindInstanceByHctx(HCTX Handle) const
```

AST · строки 129–133

```
131 Объявляет — FWintabInstance* const* Instance = InstancesByHctx.Find(Handle);
132 Возвращает Instance ? *Instance : nullptr
```

<a id="sym-182044"></a>

## UE::StylusInput::Wintab::FWintabInterface::FindInstanceByHwnd

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 135 · function

```
FWintabInstance * UE::StylusInput::Wintab::FWintabInterface::FindInstanceByHwnd(HWND Window) const
```

AST · строки 135–139

```
137 Объявляет — FWintabInstance* const* Instance = InstancesByHwnd.Find(Window);
138 Возвращает Instance ? *Instance : nullptr
```

<a id="sym-182045"></a>

## UE::StylusInput::Wintab::FWintabInterface::Create

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.cpp, строка 141 · function

```
TUniquePtr<IStylusInputInterface> UE::StylusInput::Wintab::FWintabInterface::Create()
```

AST · строки 141–150

```
143 Если (FWintabAPI::GetInstance().IsValid())
145   Объявляет — TUniquePtr<FWintabInterface> WintabInterface = MakeUnique<FWintabInterface>();
146   Возвращает TUniquePtr<IStylusInputInterface>(MoveTemp(WintabInterface))
149 Возвращает nullptr
```

<a id="sym-182046"></a>

## UE::StylusInput::Wintab::FWintabInterface::FWintabInterface

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 20 · prototype

```
UE::StylusInput::Wintab::FWintabInterface::FWintabInterface()
```

[Разбор связанной реализации](symbols-0183.md#sym-182035)

<a id="sym-182047"></a>

## UE::StylusInput::Wintab::FWintabInterface::~FWintabInterface

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 21 · prototype

```
UE::StylusInput::Wintab::FWintabInterface::~FWintabInterface()
```

[Разбор связанной реализации](symbols-0183.md#sym-182036)

<a id="sym-182048"></a>

## UE::StylusInput::Wintab::FWintabInterface::GetName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 23 · prototype

```
FName UE::StylusInput::Wintab::FWintabInterface::GetName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182037)

<a id="sym-182049"></a>

## UE::StylusInput::Wintab::FWintabInterface::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 25 · prototype

```
IStylusInputInstance * UE::StylusInput::Wintab::FWintabInterface::CreateInstance(SWindow & Window)
```

[Разбор связанной реализации](symbols-0183.md#sym-182038)

<a id="sym-182050"></a>

## UE::StylusInput::Wintab::FWintabInterface::ReleaseInstance

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 26 · prototype

```
bool UE::StylusInput::Wintab::FWintabInterface::ReleaseInstance(IStylusInputInstance * Instance)
```

[Разбор связанной реализации](symbols-0183.md#sym-182040)

<a id="sym-182051"></a>

## UE::StylusInput::Wintab::FWintabInterface::RegisterTabletContext

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 28 · prototype

```
void UE::StylusInput::Wintab::FWintabInterface::RegisterTabletContext(HCTX Handle,FWintabInstance * Instance)
```

[Разбор связанной реализации](symbols-0183.md#sym-182041)

<a id="sym-182052"></a>

## UE::StylusInput::Wintab::FWintabInterface::UnregisterTabletContext

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 29 · prototype

```
void UE::StylusInput::Wintab::FWintabInterface::UnregisterTabletContext(HCTX Handle)
```

[Разбор связанной реализации](symbols-0183.md#sym-182042)

<a id="sym-182053"></a>

## UE::StylusInput::Wintab::FWintabInterface::FindInstanceByHctx

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 31 · prototype

```
FWintabInstance * UE::StylusInput::Wintab::FWintabInterface::FindInstanceByHctx(HCTX Handle) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182043)

<a id="sym-182054"></a>

## UE::StylusInput::Wintab::FWintabInterface::FindInstanceByHwnd

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 32 · prototype

```
FWintabInstance * UE::StylusInput::Wintab::FWintabInterface::FindInstanceByHwnd(HWND Window) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182044)

<a id="sym-182055"></a>

## UE::StylusInput::Wintab::FWintabInterface::ForEachInstance

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 35 · function

```
void UE::StylusInput::Wintab::FWintabInterface::ForEachInstance(FuncType && Func) const
```

AST · строки 35–44

```
37 Перебор — for (const TTuple<SWindow*, FRefCountedInstance>& Entry : Instances)
39   Если (FWintabInstance* InstancePtr = Entry.Value.Instance.Get())
41     Вызывает Func(*InstancePtr)
```

<a id="sym-182056"></a>

## UE::StylusInput::Wintab::FWintabInterface::Create

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInterface.h, строка 49 · prototype

```
TUniquePtr<IStylusInputInterface> UE::StylusInput::Wintab::FWintabInterface::Create()
```

[Разбор связанной реализации](symbols-0183.md#sym-182045)

<a id="sym-182057"></a>

## UE::StylusInput::Wintab::FWintabMessageHandler::FWintabMessageHandler

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabMessageHandler.cpp, строка 25 · function

```
UE::StylusInput::Wintab::FWintabMessageHandler::FWintabMessageHandler(FWintabInterface & Interface)
```

AST · строки 25–29

```
26 Инициализирует — : Interface(Interface) , WintabAPI(FWintabAPI::GetInstance())
28 Пустое тело функции.
```

<a id="sym-182058"></a>

## UE::StylusInput::Wintab::FWintabMessageHandler::ProcessMessage

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabMessageHandler.cpp, строка 31 · function

```
bool UE::StylusInput::Wintab::FWintabMessageHandler::ProcessMessage(const HWND Hwnd,const uint32 Msg,const WPARAM WParam,const LPARAM LParam,int32 & OutResult)
```

AST · строки 31–187

```
33 Объявляет — bool bHandled = false;
35 Выбор ветви — switch (Msg)
37   Ветка WT_PACKET
39     Ветка препроцессора — #if ENABLE_LOG_FOR_PACKET_MESSAGES
40       Вызывает LogVerbose(LOG_PREAMBLE, FString::Format( TEXT("Received WT_PACKET(SerialNumber={0}, Context={1}) message."), {static_cast<uint32>(WParam), static_cast<uint32>(LParam)}))
43     Если (FWintabInstance* Instance = Interface.FindInstanceByHctx(reinterpret_cast<HCTX>(LParam)))
45       Вызывает Instance->OnPacket(reinterpret_cast<HCTX>(LParam), static_cast<UINT>(WParam))
47     Записывает в bHandled значение true
48     Выходит из ближайшего цикла или switch — break;
51   Ветка WT_CTXOPEN
53     Ветка препроцессора — #if ENABLE_LOG_FOR_CONTEXT_OPEN_CLOSE_UPDATE_MESSAGES
54       Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Received WT_CTXOPEN message (Context={0}, Status={1})."), {WParam, LParam}))
56     Записывает в bHandled значение true
57     Выходит из ближайшего цикла или switch — break;
60   Ветка WT_CTXCLOSE
62     Ветка препроцессора — #if ENABLE_LOG_FOR_CONTEXT_OPEN_CLOSE_UPDATE_MESSAGES
63       Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Received WT_CTXCLOSE message (Context={0}, Status={1})."), {WParam, LParam}))
65     Записывает в bHandled значение true
66     Выходит из ближайшего цикла или switch — break;
69   Ветка WT_CTXUPDATE
71     Ветка препроцессора — #if ENABLE_LOG_FOR_CONTEXT_OPEN_CLOSE_UPDATE_MESSAGES
72       Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Received WT_CTXUPDATE message (Context={0}, Status={1})."), {WParam, LParam}))
74     Записывает в bHandled значение true
75     Выходит из ближайшего цикла или switch — break;
78   Ветка WT_CTXOVERLAP
80     Ветка препроцессора — #if ENABLE_LOG_FOR_CONTEXT_OVERLAP_MESSAGES
81       Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Received WT_CTXOVERLAP message (Context={0}, Status={1})."), {WParam, LParam}))
83     Записывает в bHandled значение true
84     Выходит из ближайшего цикла или switch — break;
87   Ветка WT_PROXIMITY
89     Ветка препроцессора — #if ENABLE_LOG_FOR_PROXIMITY_CSRCHANGE_MESSAGES
90       Вызывает LogVerbose(LOG_PREAMBLE, FString::Format( TEXT("Received WT_PROXIMITY message (Context={0}, ContextEnter={1}, ProximityEnter={2})."), { static_cast<uint32>(WParam), LOWORD(LParam), HIWORD(LParam) }))
95     Если (FWintabInstance* Instance = Interface.FindInstanceByHctx(reinterpret_cast<HCTX>(WParam)))
97       Вызывает Instance->OnProximity(reinterpret_cast<HCTX>(WParam), LParam)
99     Записывает в bHandled значение true
100     Выходит из ближайшего цикла или switch — break;
103   Ветка WT_INFOCHANGE
105     Ветка препроцессора — #if ENABLE_LOG_FOR_INFOCHANGE_MESSAGES
106       Вызывает LogVerbose(LOG_PREAMBLE, FString::Format( TEXT("Received WT_INFOCHANGE(Context={0}, Category={1}, Index={2}) message."), {WParam, LOWORD(LParam), HIWORD(LParam)}))
109     Вызывает WintabAPI.UpdateNumberOfDevices()
110     Вызывает Interface.ForEachInstance([](FWintabInstance& Inst) { Inst.OnInfoChange(); })
111     Записывает в bHandled значение true
112     Выходит из ближайшего цикла или switch — break;
115   Ветка WT_CSRCHANGE
117     Ветка препроцессора — #if ENABLE_LOG_FOR_PROXIMITY_CSRCHANGE_MESSAGES
118       Вызывает LogVerbose(LOG_PREAMBLE, FString::Format( TEXT("Received WT_CSRCHANGE message (SerialNumber={0}, Context={1})."), {static_cast<uint32>(WParam), static_cast<uint32>(LParam)}))
121     Если (FWintabInstance* Instance = Interface.FindInstanceByHctx(reinterpret_cast<HCTX>(LParam)))
123       Вызывает Instance->OnCursorChange(reinterpret_cast<HCTX>(LParam), static_cast<uint32>(WParam))
125     Записывает в bHandled значение true
126     Выходит из ближайшего цикла или switch — break;
129   Ветка WT_PACKETEXT
131     Ветка препроцессора — #if ENABLE_LOG_FOR_PACKETEXT_MESSAGES
132       Вызывает LogVerbose(LOG_PREAMBLE, "Received WT_PACKETEXT message.")
134     Записывает в bHandled значение true
135     Выходит из ближайшего цикла или switch — break;
142   Ветка WM_ACTIVATE
144     Если (LOWORD(WParam) != WA_INACTIVE)
146       Если (FWintabInstance* Instance = Interface.FindInstanceByHwnd(Hwnd))
148         Вызывает Instance->OnWindowActivated()
151     Выходит из ближайшего цикла или switch — break;
154   Ветка WM_WINDOWPOSCHANGED
156     Объявляет — const WINDOWPOS* WindowPos = reinterpret_cast<const WINDOWPOS*>(LParam);
157     Если (WindowPos && (WindowPos->flags & (SWP_NOMOVE | SWP_NOSIZE)) != (SWP_NOMOVE | SWP_NOSIZE))
159       Если (FWintabInstance* Instance = Interface.FindInstanceByHwnd(Hwnd))
161         Вызывает Instance->OnWindowPosChanged()
164     Выходит из ближайшего цикла или switch — break;
167   Ветка WM_DISPLAYCHANGE
169     Вызывает Interface.ForEachInstance([](FWintabInstance& Inst) { Inst.OnDisplayChange(); })
170     Выходит из ближайшего цикла или switch — break;
173   Ветка WM_DPICHANGED
175     Если (FWintabInstance* Instance = Interface.FindInstanceByHwnd(Hwnd))
177       Вызывает Instance->OnDpiChanged()
179     Выходит из ближайшего цикла или switch — break;
182   Ветка default
183     Операция — ;
186 Возвращает bHandled
```

<a id="sym-182059"></a>

## UE::StylusInput::Wintab::FWintabMessageHandler::ProcessMessage::__anona562817a0102

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabMessageHandler.cpp, строка 110 · function

```
UE::StylusInput::Wintab::FWintabMessageHandler::ProcessMessage::__anona562817a0102(FWintabInstance& Inst)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — []
110 Вызывает Inst.OnInfoChange()
```

<a id="sym-182060"></a>

## UE::StylusInput::Wintab::FWintabMessageHandler::ProcessMessage::__anona562817a0202

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabMessageHandler.cpp, строка 169 · function

```
UE::StylusInput::Wintab::FWintabMessageHandler::ProcessMessage::__anona562817a0202(FWintabInstance& Inst)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — []
169 Вызывает Inst.OnDisplayChange()
```

<a id="sym-182061"></a>

## UE::StylusInput::Wintab::FWintabMessageHandler::FWintabMessageHandler

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabMessageHandler.h, строка 15 · prototype

```
UE::StylusInput::Wintab::FWintabMessageHandler::FWintabMessageHandler(FWintabInterface & Interface)
```

[Разбор связанной реализации](symbols-0183.md#sym-182057)

<a id="sym-182062"></a>

## UE::StylusInput::Wintab::FWintabMessageHandler::~FWintabMessageHandler

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabMessageHandler.h, строка 16 · prototype

```
UE::StylusInput::Wintab::FWintabMessageHandler::~FWintabMessageHandler()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182063"></a>

## UE::StylusInput::Wintab::FWintabMessageHandler::ProcessMessage

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabMessageHandler.h, строка 18 · prototype

```
bool UE::StylusInput::Wintab::FWintabMessageHandler::ProcessMessage(HWND Hwnd,uint32 Msg,WPARAM WParam,LPARAM LParam,int32 & OutResult)
```

[Разбор связанной реализации](symbols-0183.md#sym-182058)

<a id="sym-182064"></a>

## UE::StylusInput::Wintab::FPacketStats::NewPacket

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStats.h, строка 12 · function

```
void UE::StylusInput::Wintab::FPacketStats::NewPacket(uint32 SerialNumber)
```

AST · строки 12–28

```
14 Объявляет — const uint64 Timestamp = FPlatformTime::Cycles64();
16 Если (LatestTimestamp - EarliestTimestamp >= CyclesPerSecond)
18   Записывает в PacketsPerSecond значение EarliestTimestamp != LatestTimestamp ? NumPackets / ((LatestTimestamp - EarliestTimestamp) / CyclesPerSecond) : 0.0f
19   Записывает в EarliestTimestamp значение Timestamp
20   Записывает в NumPackets значение -1
22 Записывает в LatestTimestamp значение Timestamp
24 Обновляет NumLostPackets операцией += с SerialNumber > LatestSerialNumber ? SerialNumber - LatestSerialNumber - 1 : 0
25 Записывает в LatestSerialNumber значение SerialNumber
27 Операция — ++NumPackets
```

<a id="sym-182065"></a>

## UE::StylusInput::Wintab::FPacketStats::InvalidPacket

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStats.h, строка 30 · function

```
void UE::StylusInput::Wintab::FPacketStats::InvalidPacket()
```

AST · строки 30–33

```
32 Операция — ++NumInvalidPackets
```

<a id="sym-182066"></a>

## UE::StylusInput::Wintab::FPacketStats::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStats.h, строка 35 · function

```
float UE::StylusInput::Wintab::FPacketStats::GetPacketsPerSecond() const
```

AST · строки 35–39

```
37 Объявляет — const uint64 Timestamp = FPlatformTime::Cycles64();
38 Возвращает Timestamp - LatestTimestamp <= CyclesPerSecond ? PacketsPerSecond : 0.0f
```

<a id="sym-182067"></a>

## UE::StylusInput::Wintab::FPacketStats::GetNumInvalidPackets

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStats.h, строка 41 · function

```
uint32 UE::StylusInput::Wintab::FPacketStats::GetNumInvalidPackets() const
```

AST · строки 41–44

```
43 Возвращает NumInvalidPackets
```

<a id="sym-182068"></a>

## UE::StylusInput::Wintab::FPacketStats::GetNumLostPackets

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStats.h, строка 46 · function

```
uint32 UE::StylusInput::Wintab::FPacketStats::GetNumLostPackets() const
```

AST · строки 46–49

```
48 Возвращает NumLostPackets
```

<a id="sym-182069"></a>

## UE::StylusInput::Wintab::MaskCursorType

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 22 · function

```
uint16 UE::StylusInput::Wintab::MaskCursorType(const UINT CursorType)
```

AST · строки 22–25

```
24 Возвращает static_cast<uint16>(CursorType) & static_cast<uint16>(ECursorType::CursorTypeMask)
```

<a id="sym-182070"></a>

## UE::StylusInput::Wintab::MaskCursorId

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 27 · function

```
uint16 UE::StylusInput::Wintab::MaskCursorId(const UINT CursorType)
```

AST · строки 27–30

```
29 Возвращает static_cast<uint16>(CursorType) & static_cast<uint16>(ECursorType::CursorIdMask)
```

<a id="sym-182071"></a>

## UE::StylusInput::Wintab::MaskedCursorTypeToString

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 32 · function

```
FString UE::StylusInput::Wintab::MaskedCursorTypeToString(uint16 MaskedCursorType)
```

AST · строки 32–49

```
34 Выбор ветви — switch (static_cast<ECursorType>(MaskedCursorType))
36   Ветка ECursorType::GeneralStylus
37     Возвращает TEXT("General Stylus")
38   Ветка ECursorType::Airbrush
39     Возвращает TEXT("Airbrush")
40   Ветка ECursorType::ArtPen
41     Возвращает TEXT("Art Pen")
42   Ветка ECursorType::FourDMouse
43     Возвращает TEXT("4D Mouse")
44   Ветка ECursorType::FiveButtonPuck
45     Возвращает TEXT("5 Button Puck")
46   Ветка default
47     Возвращает TEXT("Unknown Type")
```

<a id="sym-182072"></a>

## UE::StylusInput::Wintab::CursorIsInverted

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 64 · function

```
bool UE::StylusInput::Wintab::CursorIsInverted(ECursorIndexType Type)
```

AST · строки 64–67

```
66 Возвращает Type == ECursorIndexType::InvertedStylusDevice1 || Type == ECursorIndexType::InvertedStylusDevice2
```

<a id="sym-182073"></a>

## UE::StylusInput::Wintab::FStylusButton::GetID

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 72 · function

```
FString UE::StylusInput::Wintab::FStylusButton::GetID() const
```

AST · строки 72–72

```
72 Возвращает ID
```

<a id="sym-182074"></a>

## UE::StylusInput::Wintab::FStylusButton::GetName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 73 · function

```
FString UE::StylusInput::Wintab::FStylusButton::GetName() const
```

AST · строки 73–73

```
73 Возвращает Name
```

<a id="sym-182075"></a>

## UE::StylusInput::Wintab::FStylusInfo::FStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 82 · prototype

```
UE::StylusInput::Wintab::FStylusInfo::FStylusInfo()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182076"></a>

## UE::StylusInput::Wintab::FStylusInfo::FStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 84 · function

```
UE::StylusInput::Wintab::FStylusInfo::FStylusInfo(const uint32 ID)
```

AST · строки 84–87

```
85 Инициализирует — : ID(ID)
86 Пустое тело функции.
```

<a id="sym-182077"></a>

## UE::StylusInput::Wintab::FStylusInfo::GetID

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 89 · function

```
uint32 UE::StylusInput::Wintab::FStylusInfo::GetID() const
```

AST · строки 89–89

```
89 Возвращает ID
```

<a id="sym-182078"></a>

## UE::StylusInput::Wintab::FStylusInfo::GetName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 90 · function

```
FString UE::StylusInput::Wintab::FStylusInfo::GetName() const
```

AST · строки 90–90

```
90 Возвращает Name
```

<a id="sym-182079"></a>

## UE::StylusInput::Wintab::FStylusInfo::GetNumButtons

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 91 · function

```
uint32 UE::StylusInput::Wintab::FStylusInfo::GetNumButtons() const
```

Возвращает результат Buttons.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает Buttons.Num()
```

<a id="sym-182080"></a>

## UE::StylusInput::Wintab::FStylusInfo::GetButton

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabStylus.h, строка 93 · function

```
const IStylusInputStylusButton * UE::StylusInput::Wintab::FStylusInfo::GetButton(int32 Index) const
```

AST · строки 93–96

```
95 Возвращает 0 <= Index && Index < Buttons.Num() ? reinterpret_cast<const IStylusInputStylusButton*>(&Buttons[Index]) : nullptr
```

<a id="sym-182081"></a>

## UE::StylusInput::Wintab::FTabletContext::FTabletContext

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabTabletContext.h, строка 66 · function

```
UE::StylusInput::Wintab::FTabletContext::FTabletContext(const uint32 ID)
```

AST · строки 66–68

```
67 Инициализирует — : ID(ID)
68 Пустое тело функции.
```

<a id="sym-182082"></a>

## UE::StylusInput::Wintab::FTabletContext::GetID

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabTabletContext.h, строка 70 · function

```
uint32 UE::StylusInput::Wintab::FTabletContext::GetID() const
```

AST · строки 70–70

```
70 Возвращает ID
```

<a id="sym-182083"></a>

## UE::StylusInput::Wintab::FTabletContext::GetName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabTabletContext.h, строка 72 · function

```
FString UE::StylusInput::Wintab::FTabletContext::GetName() const
```

AST · строки 72–79

```
74 Если (!Name.IsEmpty() && !PlugAndPlayID.IsEmpty())
76   Возвращает FString::Format(TEXT("{0} ({1})"), {Name, PlugAndPlayID})
78 Возвращает !Name.IsEmpty() ? Name : PlugAndPlayID
```

<a id="sym-182084"></a>

## UE::StylusInput::Wintab::FTabletContext::GetInputRectangle

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabTabletContext.h, строка 81 · function

```
FIntRect UE::StylusInput::Wintab::FTabletContext::GetInputRectangle() const
```

AST · строки 81–81

```
81 Возвращает InputRectangle
```

<a id="sym-182085"></a>

## UE::StylusInput::Wintab::FTabletContext::GetHardwareCapabilities

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabTabletContext.h, строка 82 · function

```
ETabletHardwareCapabilities UE::StylusInput::Wintab::FTabletContext::GetHardwareCapabilities() const
```

AST · строки 82–82

```
82 Возвращает HardwareCapabilities
```

<a id="sym-182086"></a>

## UE::StylusInput::Wintab::FTabletContext::GetSupportedProperties

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabTabletContext.h, строка 83 · function

```
ETabletSupportedProperties UE::StylusInput::Wintab::FTabletContext::GetSupportedProperties() const
```

AST · строки 83–83

```
83 Возвращает SupportedProperties
```

<a id="sym-182087"></a>

## UAssetDefinition_WidgetPreview::UAssetDefinition_WidgetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.cpp, строка 14 · prototype

```
UAssetDefinition_WidgetPreview::UAssetDefinition_WidgetPreview()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182088"></a>

## UAssetDefinition_WidgetPreview::~UAssetDefinition_WidgetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.cpp, строка 16 · prototype

```
UAssetDefinition_WidgetPreview::~UAssetDefinition_WidgetPreview()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182089"></a>

## UAssetDefinition_WidgetPreview::GetAssetDisplayName

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.cpp, строка 18 · function

```
FText UAssetDefinition_WidgetPreview::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_WidgetPreview", "Widget Preview". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("AssetTypeActions_WidgetPreview", "Widget Preview")
```

<a id="sym-182090"></a>

## UAssetDefinition_WidgetPreview::GetAssetColor

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.cpp, строка 23 · function

```
FLinearColor UAssetDefinition_WidgetPreview::GetAssetColor() const
```

AST · строки 23–26

```
25 Возвращает FLinearColor(FColor(44, 89, 180))
```

<a id="sym-182091"></a>

## UAssetDefinition_WidgetPreview::GetAssetClass

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.cpp, строка 28 · function

```
TSoftClassPtr<> UAssetDefinition_WidgetPreview::GetAssetClass() const
```

Возвращает результат UWidgetPreview::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает UWidgetPreview::StaticClass()
```

<a id="sym-182092"></a>

## UAssetDefinition_WidgetPreview::GetAssetCategories

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.cpp, строка 33 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_WidgetPreview::GetAssetCategories() const
```

AST · строки 33–37

```
35 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::UI, LOCTEXT("WidgetPreview_SubMenu", "Widget"), ECategoryMenuType::Section) };
36 Возвращает Categories
```

<a id="sym-182093"></a>

## UAssetDefinition_WidgetPreview::OpenAssets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.cpp, строка 39 · function

```
EAssetCommandResult UAssetDefinition_WidgetPreview::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 39–52

```
41 Объявляет — EAssetCommandResult Result = EAssetCommandResult::Unhandled;
43 Перебор — for (UWidgetPreview* WidgetPreview : OpenArgs.LoadObjects<UWidgetPreview>())
45   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
46   Объявляет — UWidgetPreviewEditor* AssetEditor = NewObject<UWidgetPreviewEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
47   Вызывает AssetEditor->Initialize(WidgetPreview)
48   Записывает в Result значение EAssetCommandResult::Handled
51 Возвращает Result
```

<a id="sym-182094"></a>

## UAssetDefinition_WidgetPreview::GetAssetDescription

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.cpp, строка 54 · function

```
FText UAssetDefinition_WidgetPreview::GetAssetDescription(const FAssetData & AssetData) const
```

AST · строки 54–64

```
56 Объявляет — FString Description = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintDescription));
57 Если (!Description.IsEmpty())
59   Вызывает Description.ReplaceInline( TEXT( "\\n" ), TEXT( "\n" ) )
60   Возвращает FText::FromString( MoveTemp(Description) )
63 Возвращает FText::GetEmpty()
```

<a id="sym-182095"></a>

## UAssetDefinition_WidgetPreview::UAssetDefinition_WidgetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.h, строка 16 · prototype

```
UAssetDefinition_WidgetPreview::UAssetDefinition_WidgetPreview()
```

[Разбор связанной реализации](symbols-0183.md#sym-182087)

<a id="sym-182096"></a>

## UAssetDefinition_WidgetPreview::GetAssetDisplayName

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.h, строка 20 · prototype

```
FText UAssetDefinition_WidgetPreview::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182089)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-182097"></a>

## UAssetDefinition_WidgetPreview::GetAssetColor

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.h, строка 21 · prototype

```
FLinearColor UAssetDefinition_WidgetPreview::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182090)

<a id="sym-182098"></a>

## UAssetDefinition_WidgetPreview::GetAssetClass

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.h, строка 22 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_WidgetPreview::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-182099"></a>

## UAssetDefinition_WidgetPreview::GetAssetCategories

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.h, строка 23 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_WidgetPreview::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182092)

<a id="sym-182100"></a>

## UAssetDefinition_WidgetPreview::OpenAssets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.h, строка 24 · prototype

```
EAssetCommandResult UAssetDefinition_WidgetPreview::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182093)

<a id="sym-182101"></a>

## UAssetDefinition_WidgetPreview::GetAssetDescription

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/AssetDefinition_WidgetPreview.h, строка 25 · prototype

```
FText UAssetDefinition_WidgetPreview::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182094)

<a id="sym-182102"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::MakeInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 33 · function

```
TSharedRef<IPropertyTypeCustomization> UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::MakeInstance()
```

AST · строки 33–37

```
35 Объявляет — TSharedRef<FPreviewableWidgetCustomization> Customization = MakeShared<FPreviewableWidgetCustomization>();
36 Возвращает Customization
```

<a id="sym-182103"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CustomizeHeader

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 39 · function

```
void UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 39–58

```
44 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
45 Записывает в PreviewVariantHandle значение PropertyHandle
46 Записывает в ObjectPathHandle значение PreviewVariantHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPreviewableWidgetVariant, ObjectPath))
48 Объявляет — TArray<UObject*> OwningObjects;
49 Вызывает PropertyHandle->GetOuterObjects(OwningObjects)
50 Если (!OwningObjects.IsEmpty())
52   Если (UWidgetPreview* OwningPreview = Cast<UWidgetPreview>(OwningObjects[0]))
54     Вызывает OwningPreview->OnWidgetChanged().AddSP(this, &FPreviewableWidgetCustomization::OnWidgetChanged)
55     Записывает в WeakOwningPreview значение OwningPreview
```

<a id="sym-182104"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CustomizeChildren

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 60 · function

```
void UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 60–74

```
65 Вызывает check(ObjectPathHandle.IsValid() && ObjectPathHandle->IsValidHandle())
67 Вызывает ChildBuilder.AddProperty(ObjectPathHandle.ToSharedRef())
69 Объявляет — TArray<UFunction*> CallInEditorFunctions;
70 Если (GetCallInEditorFunctions(CallInEditorFunctions))
72   Вызывает AddCallInEditorFunctions(ChildBuilder, CallInEditorFunctions)
```

<a id="sym-182105"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetCallInEditorFunctions

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 76 · function

```
bool UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetCallInEditorFunctions(TArray<UFunction * > & OutCallInEditorFunctions) const
```

AST · строки 76–169

```
78 Вызывает check(PreviewVariantHandle.IsValid() && PreviewVariantHandle->IsValidHandle())
80 Объявляет — FPreviewableWidgetVariant* PreviewableWidgetVariant = GetPreviewableWidgetVariant();
81 Если (!PreviewableWidgetVariant || (PreviewableWidgetVariant && PreviewableWidgetVariant->ObjectPath.IsNull()))
84   Возвращает false
88 Объявляет — static const FName NAME_DisplayPriority("DisplayPriority");
90 Объявляет — const bool bDisallowEditorUtilityBlueprintFunctions = GetDefault<UBlueprintEditorProjectSettings>()->bDisallowEditorUtilityBlueprintFunctionsInDetailsView;
92 Объявляет — auto CanDisplayAndCallFunction = [](const UFunction* TestFunction) { bool bCanCall = TestFunction->GetBoolMetaData(FBlueprintMetadata::MD_CallInEditor) && TestFunction->HasAnyFunctionFlags(FUNC_Public) && TestFunction->ParmsSize == 0; // Params not supported return bCanCall; };
101 Если (const UUserWidget* UserWidgetCDO = PreviewableWidgetVariant->AsUserWidgetCDO())
103   Объявляет — UClass* WidgetClass = UserWidgetCDO->GetClass();
106   Цикл — for (TFieldIterator<UFunction> FunctionIter(WidgetClass, EFieldIteratorFlags::IncludeSuper); FunctionIter; ++FunctionIter)
108     Объявляет — UFunction* TestFunction = *FunctionIter;
109     Если (CanDisplayAndCallFunction(TestFunction))
111       Объявляет — bool bAllowFunction = true;
112       Если (UClass* TestFunctionOwnerClass = TestFunction->GetOwnerClass())
114         Если (UBlueprint* Blueprint = Cast<UBlueprint>(TestFunctionOwnerClass->ClassGeneratedBy))
116           Если (FBlueprintEditorUtils::IsEditorUtilityBlueprint(Blueprint))
119             Записывает в bAllowFunction значение !bDisallowEditorUtilityBlueprintFunctions
124       Если (bAllowFunction)
126         Объявляет — const FName FunctionName = TestFunction->GetFName();
127         Если (!OutCallInEditorFunctions.FindByPredicate([&FunctionName](const UFunction* Func) { return Func->GetFName() == FunctionName; }))
129           Вызывает OutCallInEditorFunctions.Add(*FunctionIter)
136 Если (!OutCallInEditorFunctions.IsEmpty())
139   Вызывает OutCallInEditorFunctions.Sort([](const UFunction& A, const UFunction& B) { const int32 CategorySort = A.GetMetaData(FBlueprintMetadata::MD_FunctionCategory).Compare(B.GetMetaData(FBlueprintMetadata::MD_FunctionCategory)); if (CategorySort != 0) { return (CategorySort <= 0); } else { FString DisplayPriorityAStr = A.GetMetaData(NAME_DisplayPriority); int32 DisplayPriorityA = (DisplayPriorityAStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityAStr)); if (DisplayPriorityA == 0 && !FCString::IsNumeric(*DisplayPriorityAStr)) { DisplayPriorityA = MAX_int32; } FString DisplayPriorityBStr = B.GetMetaData(NAME_DisplayPriority); int32 DisplayPriorityB = (DisplayPriorityBStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityBStr)); if (DisplayPriorityB == 0 && !FCString::IsNumeric(*DisplayPriorityBStr)) { DisplayPriorityB = MAX_int32; } return (DisplayPriorityA == DisplayPriorityB) ? (A.GetName() <= B.GetName()) : (DisplayPriorityA <= DisplayPriorityB); } })
168 Возвращает !OutCallInEditorFunctions.IsEmpty()
```

<a id="sym-182106"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetCallInEditorFunctions::__anon6a3a32510102

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 93 · function

```
UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetCallInEditorFunctions::__anon6a3a32510102(const UFunction* TestFunction)
```

Лямбда AST · строки 93–99

```
92 Захват лямбды — []
94 Объявляет — bool bCanCall = TestFunction->GetBoolMetaData(FBlueprintMetadata::MD_CallInEditor) && TestFunction->HasAnyFunctionFlags(FUNC_Public) && TestFunction->ParmsSize == 0;
98 Возвращает bCanCall
```

<a id="sym-182107"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetCallInEditorFunctions::__anon6a3a32510202

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 127 · function

```
UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetCallInEditorFunctions::__anon6a3a32510202(const UFunction* Func)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [&FunctionName]
127 Возвращает Func->GetFName() == FunctionName
```

<a id="sym-182108"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetCallInEditorFunctions::__anon6a3a32510302

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 140 · function

```
UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetCallInEditorFunctions::__anon6a3a32510302(const UFunction& A, const UFunction& B)
```

Лямбда AST · строки 140–164

```
139 Захват лямбды — []
141 Объявляет — const int32 CategorySort = A.GetMetaData(FBlueprintMetadata::MD_FunctionCategory).Compare(B.GetMetaData(FBlueprintMetadata::MD_FunctionCategory));
142 Если (CategorySort != 0)
144   Возвращает (CategorySort <= 0)
146 Иначе
148   Объявляет — FString DisplayPriorityAStr = A.GetMetaData(NAME_DisplayPriority);
149   Объявляет — int32 DisplayPriorityA = (DisplayPriorityAStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityAStr));
150   Если (DisplayPriorityA == 0 && !FCString::IsNumeric(*DisplayPriorityAStr))
152     Записывает в DisplayPriorityA значение MAX_int32
155   Объявляет — FString DisplayPriorityBStr = B.GetMetaData(NAME_DisplayPriority);
156   Объявляет — int32 DisplayPriorityB = (DisplayPriorityBStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityBStr));
157   Если (DisplayPriorityB == 0 && !FCString::IsNumeric(*DisplayPriorityBStr))
159     Записывает в DisplayPriorityB значение MAX_int32
162   Возвращает (DisplayPriorityA == DisplayPriorityB) ? (A.GetName() <= B.GetName()) : (DisplayPriorityA <= DisplayPriorityB)
```

<a id="sym-182109"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::AddCallInEditorFunctions

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 172 · function

```
void UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::AddCallInEditorFunctions(IDetailChildrenBuilder & ChildBuilder,const TArrayView<UFunction * > & InCallInEditorFunctions)
```

AST · строки 172–299

```
176 Если (InCallInEditorFunctions.IsEmpty())
178   Завершает вызов без значения
181 Объявляет — UUserWidget* WidgetInstance = GetWidgetInstance();
182 Если (!WidgetInstance)
184   Завершает вызов без значения
187 Записывает в WeakWidgetInstance значение WidgetInstance
189 Операция — struct FCategoryEntry { FName CategoryName; FName RowTag; TSharedPtr<SWrapBox> WrapBox; FTextBuilder FunctionSearchText; FCategoryEntry(FName InCategoryName) : CategoryName(InCategoryName) { WrapBox = SNew(SWrapBox) // Setting the preferred size here (despite using UseAllottedSize) is a workaround for an issue // when contained in a scroll box: prior to the first tick, the wrap box will use preferred size // instead of allotted, and if preferred size is set small, it will cause the box to wrap a lot and // request too much space from the scroll box. On next tick, SWrapBox is updated but the scroll box // does not realize that it needs to show more elements, until it is scrolled. // Setting a large value here means that the SWrapBox will request too little space prior to tick, // which will cause the scroll box to virtualize more elements at the start, but this is less broken. .PreferredSize(2000) .UseAllottedSize(true); } }
213 Объявляет — FName ActiveCategory;
214 Объявляет — TArray<FCategoryEntry, TInlineAllocator<8>> CategoryList;
215 Перебор — for (UFunction* Function : InCallInEditorFunctions)
217   Если (!Function)
219     Переходит к следующей итерации — continue;
222   Объявляет — FName FunctionCategoryName(NAME_Default);
223   Если (Function->HasMetaData(FBlueprintMetadata::MD_FunctionCategory))
225     Записывает в FunctionCategoryName значение FName(*Function->GetMetaData(FBlueprintMetadata::MD_FunctionCategory))
228   Если (FunctionCategoryName != ActiveCategory)
230     Записывает в ActiveCategory значение FunctionCategoryName
231     Вызывает CategoryList.Emplace(FunctionCategoryName)
234   Объявляет — FCategoryEntry& CategoryEntry = CategoryList.Last();
236   Объявляет — const FText ButtonCaption = ObjectTools::GetUserFacingFunctionName(Function);
237   Объявляет — FText FunctionTooltip = Function->GetToolTipText();
238   Если (FunctionTooltip.IsEmpty())
240     Записывает в FunctionTooltip значение ButtonCaption
243   Объявляет — TWeakObjectPtr<UFunction> WeakFunctionPtr(Function);
244   Операция — CategoryEntry.WrapBox->AddSlot() .Padding(0.0f, 0.0f, 5.0f, 3.0f) [ SNew(SButton) .Text(ButtonCaption) .OnClicked(FOnClicked::CreateSP(this, &FPreviewableWidgetCustomization::OnExecuteCallInEditorFunction, WeakFunctionPtr)) .IsEnabled(this, &FPreviewableWidgetCustomization::CanExecuteCallInEditorFunction, WeakFunctionPtr) .ToolTipText(FunctionTooltip.IsEmptyOrWhitespace() ? LOCTEXT("CallInEditorTooltip", "Call an event on the selected object(s)") : FunctionTooltip) ]
254   Записывает в CategoryEntry.RowTag значение Function->GetFName()
255   Вызывает CategoryEntry.FunctionSearchText.AppendLine(ButtonCaption)
256   Вызывает CategoryEntry.FunctionSearchText.AppendLine(FunctionTooltip)
258   Если (ButtonCaption.ToString() != Function->GetName())
260     Вызывает CategoryEntry.FunctionSearchText.AppendLine(FText::FromString(Function->GetName()))
264 Объявляет — IDetailGroup& FunctionsGroup = ChildBuilder.AddGroup("Functions", LOCTEXT("FunctionsGroupName", "Functions"));
265 Вызывает FunctionsGroup.ToggleExpansion(true)
266 Вызывает FunctionsGroup.SetToolTip(LOCTEXT("FunctionsGroupToolTip", "CallInEditor functions within the referenced widget."))
268 Объявляет — TMap<FName, IDetailGroup*> Groups;
271 Перебор — for (FCategoryEntry& CategoryEntry : CategoryList)
273   Объявляет — IDetailGroup* Group = nullptr;
274   Если (CategoryEntry.CategoryName == NAME_Default)
276     Записывает в Group значение &FunctionsGroup
278   Иначе
278     Если (IDetailGroup** ExistingGroup = Groups.Find(CategoryEntry.CategoryName))
280       Записывает в Group значение *ExistingGroup
282     Иначе
284       Записывает в Group значение Groups.Emplace( CategoryEntry.CategoryName, &FunctionsGroup.AddGroup( CategoryEntry.CategoryName, FText::FromName(CategoryEntry.CategoryName)))
291   Операция — Group->AddWidgetRow() .FilterString(CategoryEntry.FunctionSearchText.ToText()) .ShouldAutoExpand(true) .RowTag(CategoryEntry.RowTag) [ CategoryEntry.WrapBox.ToSharedRef() ]
```

<a id="sym-182110"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::AddCallInEditorFunctions::FCategoryEntry::FCategoryEntry

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 196 · function

```
UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::AddCallInEditorFunctions::FCategoryEntry::FCategoryEntry(FName InCategoryName)
```

AST · строки 196–209

```
197 Инициализирует — : CategoryName(InCategoryName)
199 Записывает в WrapBox значение SNew(SWrapBox) // Setting the preferred size here (despite using UseAllottedSize) is a workaround for an issue // when contained in a scroll box: prior to the first tick, the wrap box will use preferred size // instead of allotted, and if preferred size is set small, it will cause the box to wrap a lot and // request too much space from the scroll box. On next tick, SWrapBox is updated but the scroll box // does not realize that it needs to show more elements, until it is scrolled. // Setting a large value here means that the SWrapBox will request too little space prior to tick, // which will cause the scroll box to virtualize more elements at the start, but this is less broken. .PreferredSize(2000) .UseAllottedSize(true)
```

<a id="sym-182111"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::OnExecuteCallInEditorFunction

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 301 · function

```
FReply UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::OnExecuteCallInEditorFunction(TWeakObjectPtr<UFunction> InWeakFunction)
```

AST · строки 301–325

```
303 Объявляет — TArray<TWeakObjectPtr<UObject>> WeakExecutionObjects = GetFunctionCallExecutionContext(InWeakFunction);
304 Если (UFunction* Function = InWeakFunction.Get())
306   Объявляет — FScopedTransaction Transaction(LOCTEXT("ExecuteCallInEditorMethod", "Call In Editor Action"));
307   Если (!WeakExecutionObjects.IsEmpty())
309     Объявляет — TStrongObjectPtr<UFunction> StrongFunction(Function);
311     Объявляет — FEditorScriptExecutionGuard ScriptGuard;
312     Перебор — for (const TWeakObjectPtr<UObject>& WeakExecutionObject : WeakExecutionObjects)
314       Если (UObject* ExecutionObject = WeakExecutionObject.Get())
316         Вызывает ensure(Function->ParmsSize == 0)
317         Объявляет — TStrongObjectPtr<UObject> StrongExecutionObject(ExecutionObject);
318         Вызывает ExecutionObject->ProcessEvent(Function, nullptr)
324 Возвращает FReply::Handled()
```

<a id="sym-182112"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetFunctionCallExecutionContext

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 327 · function

```
TArray<TWeakObjectPtr<UObject>> UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetFunctionCallExecutionContext(TWeakObjectPtr<UFunction> InWeakFunction) const
```

AST · строки 327–330

```
329 Возвращает { GetWidgetInstance() }
```

<a id="sym-182113"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CanExecuteCallInEditorFunction

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 332 · function

```
bool UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CanExecuteCallInEditorFunction(TWeakObjectPtr<UFunction> InWeakFunction) const
```

AST · строки 332–335

```
334 Возвращает InWeakFunction.Get() && WeakWidgetInstance.IsValid()
```

<a id="sym-182114"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetPreviewableWidgetVariant

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 337 · function

```
FPreviewableWidgetVariant * UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetPreviewableWidgetVariant() const
```

AST · строки 337–346

```
339 Вызывает check(PreviewVariantHandle.IsValid() && PreviewVariantHandle->IsValidHandle())
341 Объявляет — void* StructPtr = nullptr;
342 Вызывает PreviewVariantHandle->GetValueData(StructPtr)
343 Объявляет — FPreviewableWidgetVariant* PreviewableWidgetVariant = reinterpret_cast<FPreviewableWidgetVariant*>(StructPtr);
345 Возвращает PreviewableWidgetVariant
```

<a id="sym-182115"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 348 · function

```
UUserWidget * UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetWidgetInstance() const
```

AST · строки 348–360

```
350 Если (const UWidgetPreview* OwningPreview = WeakOwningPreview.Get())
353   Если (UUserWidget* WidgetInstance = OwningPreview->GetWidgetInstance())
355     Возвращает WidgetInstance
359 Возвращает nullptr
```

<a id="sym-182116"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::OnWidgetChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.cpp, строка 362 · function

```
void UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::OnWidgetChanged(const EWidgetPreviewWidgetChangeType InChangeType)
```

AST · строки 362–368

```
364 Если (InChangeType != EWidgetPreviewWidgetChangeType::Resized)
366   Вызывает PropertyUtilities->RequestForceRefresh()
```

<a id="sym-182117"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::MakeInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 28 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0183.md#sym-182102)

<a id="sym-182118"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CustomizeHeader

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 31 · prototype

```
void UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0183.md#sym-182103)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-182119"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CustomizeChildren

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 32 · prototype

```
void UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0183.md#sym-182104)

<a id="sym-182120"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetCallInEditorFunctions

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 36 · prototype

```
bool UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetCallInEditorFunctions(TArray<UFunction * > & OutCallInEditorFunctions) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182105)

<a id="sym-182121"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::AddCallInEditorFunctions

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 37 · prototype

```
void UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::AddCallInEditorFunctions(IDetailChildrenBuilder & ChildBuilder,const TArrayView<UFunction * > & InCallInEditorFunctions)
```

[Разбор связанной реализации](symbols-0183.md#sym-182109)

<a id="sym-182122"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetFunctionCallExecutionContext

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 39 · prototype

```
TArray<TWeakObjectPtr<UObject>> UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetFunctionCallExecutionContext(TWeakObjectPtr<UFunction> InWeakFunction) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182112)

<a id="sym-182123"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::OnExecuteCallInEditorFunction

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 42 · prototype

```
FReply UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::OnExecuteCallInEditorFunction(TWeakObjectPtr<UFunction> InWeakFunction)
```

[Разбор связанной реализации](symbols-0183.md#sym-182111)

Комментарий исходника

```
Executes the specified method on the widget instance
```

<a id="sym-182124"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CanExecuteCallInEditorFunction

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 45 · prototype

```
bool UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::CanExecuteCallInEditorFunction(TWeakObjectPtr<UFunction> InWeakFunction) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182113)

Комментарий исходника

```
Checks if the function can be called - ie. that it has an object to call with.
```

<a id="sym-182125"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetPreviewableWidgetVariant

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 47 · prototype

```
FPreviewableWidgetVariant * UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetPreviewableWidgetVariant() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182114)

<a id="sym-182126"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 48 · prototype

```
UUserWidget * UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::GetWidgetInstance() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182115)

<a id="sym-182127"></a>

## UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::OnWidgetChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/PreviewableWidgetCustomization.h, строка 50 · prototype

```
void UE::UMGWidgetPreview::Private::FPreviewableWidgetCustomization::OnWidgetChanged(const EWidgetPreviewWidgetChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0183.md#sym-182116)

<a id="sym-182128"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewCustomization::MakeInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/WidgetPreviewCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> UE::UMGWidgetPreview::Private::FWidgetPreviewCustomization::MakeInstance()
```

AST · строки 18–22

```
20 Объявляет — TSharedRef<FWidgetPreviewCustomization> Customization = MakeShared<FWidgetPreviewCustomization>();
21 Возвращает Customization
```

<a id="sym-182129"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewCustomization::CustomizeDetails

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/WidgetPreviewCustomization.cpp, строка 24 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 24–74

```
26 Объявляет — TArray<TWeakObjectPtr<UWidgetPreview>> CustomizedWidgetPreviews = DetailBuilder.GetObjectsOfTypeBeingCustomized<UWidgetPreview>();
28 Объявляет — TSharedRef<IPropertyHandle> WidgetTypePropertyHandle = DetailBuilder.GetProperty(WidgetTypePropertyName);
29 Объявляет — TSharedRef<IPropertyHandle> SlotWidgetTypesPropertyHandle = DetailBuilder.GetProperty(SlotWidgetTypesPropertyName);
30 Объявляет — TSharedRef<IPropertyHandle> WidgetInstancePropertyHandle = DetailBuilder.GetProperty(WidgetInstancePropertyName);
31 Объявляет — TSharedRef<IPropertyHandle> OverriddenSizePropertyHandle = DetailBuilder.GetProperty(OverriddenSizePropertyName);
33 Объявляет — static const FName WidgetCategoryName = "Widget";
35 Перебор — for (TWeakObjectPtr<UWidgetPreview>& WeakWidgetPreview : CustomizedWidgetPreviews)
37   Если (UWidgetPreview* WidgetPreview = WeakWidgetPreview.Get())
39     Объявляет — IDetailCategoryBuilder& WidgetCategory = DetailBuilder.EditCategory(WidgetCategoryName);
40     Вызывает WidgetCategory.AddProperty(WidgetTypePropertyHandle)
41     Вызывает WidgetCategory.AddProperty(OverriddenSizePropertyHandle)
45     Объявляет — FAddPropertyParams AddPropertyParams;
47     Вызывает WidgetCategory.AddExternalObjects( { WidgetPreview->GetWidgetInstance() }, EPropertyLocation::Default, AddPropertyParams) ->DisplayName(LOCTEXT("WidgetInstanceHeader", "Widget Properties")) .ShouldAutoExpand(true)
56     Если (SlotWidgetTypesPropertyHandle->IsValidHandle())
58       Объявляет — TAttribute<bool> SlotWidgetTypesEditCondition = TAttribute<bool>::CreateLambda( [WeakWidgetPreview]() { if (UWidgetPreview* StrongWidgetPreview = WeakWidgetPreview.Get()) { return !StrongWidgetPreview->GetWidgetSlotNames().IsEmpty(); } return false; });
69       Вызывает WidgetCategory.AddProperty(SlotWidgetTypesPropertyHandle) .EditCondition(SlotWidgetTypesEditCondition, { })
```

<a id="sym-182130"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewCustomization::CustomizeDetails::__anon675cab5d0102

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/WidgetPreviewCustomization.cpp, строка 60 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewCustomization::CustomizeDetails::__anon675cab5d0102()
```

Лямбда AST · строки 60–67

```
59 Захват лямбды — [WeakWidgetPreview]
61 Если (UWidgetPreview* StrongWidgetPreview = WeakWidgetPreview.Get())
63   Возвращает !StrongWidgetPreview->GetWidgetSlotNames().IsEmpty()
66 Возвращает false
```

<a id="sym-182131"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewCustomization::MakeInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/WidgetPreviewCustomization.h, строка 29 · prototype

```
TSharedRef<IDetailCustomization> UE::UMGWidgetPreview::Private::FWidgetPreviewCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0183.md#sym-182128)

<a id="sym-182132"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewCustomization::CustomizeDetails

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Customizations/WidgetPreviewCustomization.h, строка 32 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0183.md#sym-182129)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-182133"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogWidgetPreview)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-182134"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::StartupModule

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.cpp, строка 37 · function

```
void UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::StartupModule()
```

AST · строки 37–63

```
39 Вызывает FWidgetPreviewCommands::Register()
41 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
42 Объявляет — FMessageLogInitializationOptions InitOptions;
43 Записывает в InitOptions.bShowFilters значение false
44 Записывает в InitOptions.bShowPages значение false
45 Записывает в InitOptions.bShowInLogWindow значение false
46 Записывает в InitOptions.bAllowClear значение true
47 Вызывает MessageLogModule.RegisterLogListing(MessageLogName, LOCTEXT("WidgetPreviewLog", "Widget Preview Log"), InitOptions)
50 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FUMGWidgetPreviewModule::RegisterMenus))
53 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
55 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( PreviewWidgetVariantName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPreviewableWidgetCustomization::MakeInstance))
59 Вызывает PropertyModule.RegisterCustomClassLayout( WidgetPreviewName, FOnGetDetailCustomizationInstance::CreateStatic(&FWidgetPreviewCustomization::MakeInstance))
```

<a id="sym-182135"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::ShutdownModule

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.cpp, строка 65 · function

```
void UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::ShutdownModule()
```

AST · строки 65–81

```
67 Вызывает UToolMenus::UnRegisterStartupCallback(this)
69 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
71   Вызывает PropertyModule->UnregisterCustomClassLayout(WidgetPreviewName)
72   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(PreviewWidgetVariantName)
75 Если (FMessageLogModule* MessageLogModule = FModuleManager::GetModulePtr<FMessageLogModule>("MessageLog"))
77   Вызывает MessageLogModule->UnregisterLogListing(MessageLogName)
80 Вызывает FWidgetPreviewCommands::Unregister()
```

<a id="sym-182136"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::OnRegisterTabsForEditor

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.cpp, строка 83 · function

```
IUMGWidgetPreviewModule::FOnRegisterTabs & UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::OnRegisterTabsForEditor()
```

Границы Ctags · строки 83–86

```
85 Возвращает RegisterTabsForEditorDelegate
```

<a id="sym-182137"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::RegisterMenus

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.cpp, строка 88 · function

```
void UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::RegisterMenus()
```

AST · строки 88–151

```
91 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
95 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.WidgetBlueprint");
96 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
97 Вызывает Section.AddDynamicEntry("OpenWidgetPreviewEditor", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& Section) { // We'll need to get the target assets out of the context
					if (UContentBrowserAssetContextMenuContext* Context = Section.FindContext<UContentBrowserAssetContextMenuContext>())
					{
						// We are deliberately not using Context->GetSelectedObjects() here to avoid triggering a load from right-clicking
						// an asset in the content browser.
						if (UWidgetPreviewEditor::AreAssetsValidTargets(Context->SelectedAssets))
						{
							const TSharedPtr<class FUICommandList> CommandListToBind = MakeShared<FUICommandList>();
							CommandListToBind->MapAction(
								FWidgetPreviewCommands::Get().OpenEditor,
								FExecuteAction::CreateLambda(
									[WeakContext = TWeakObjectPtr<UContentBrowserAssetContextMenuContext>(Context)]()
									{
										check(GEditor);

										if (UContentBrowserAssetContextMenuContext* Context = WeakContext.Get())
										{
											// When we actually do want to open the editor, trigger the load to get the objects
											TArray<TObjectPtr<UObject>> ObjectsToEdit;
											ObjectsToEdit.Append(Context->LoadSelectedObjects<UObject>());

											// If we fail the ensure here, then there must be something that we're failing to check properly // in AreAssetsValidTargets that we would need to track down and check in the asset data. if (ensure(UWidgetPreviewEditor::AreObjectsValidTargets(ObjectsToEdit))) { for (const TObjectPtr<UObject>& ObjectToEdit : ObjectsToEdit) { if (const UWidgetBlueprint* AsWidgetBlueprint = Cast<UWidgetBlueprint>(ObjectToEdit)) { UWidgetPreview* PreviewForWidget = UWidgetPreviewEditor::CreatePreviewForWidget( Cast<UUserWidget>(AsWidgetBlueprint->GeneratedClass->GetDefaultObject<UUserWidget>())); GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(PreviewForWidget); } } } } }), FCanExecuteAction::CreateWeakLambda(Context, [Context]() { return Context->bCanBeModified; })); const TAttribute<FText> ToolTipOverride = Context->bCanBeModified ? TAttribute<FText>() : LOCTEXT("ReadOnlyAssetWarning", "The selected asset(s) are read-only and cannot be edited."); Section.AddMenuEntryWithCommandList( FWidgetPreviewCommands::Get().OpenEditor, CommandListToBind, LOCTEXT("WidgetContextMenuPreviewLabel", "Preview"), // Just use "Preview" here, the context means it's already a "Widget" so we can omit the prefix ToolTipOverride, FSlateIcon(FWidgetPreviewStyle::Get().GetStyleSetName(), "WidgetPreview.OpenEditor")); } } }))
```

<a id="sym-182138"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::RegisterMenus::__anonebec86180102

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.cpp, строка 99 · function

```
UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::RegisterMenus::__anonebec86180102(FToolMenuSection& Section)
```

Лямбда AST · строки 99–149

```
98 Захват лямбды — []
101 Если (UContentBrowserAssetContextMenuContext* Context = Section.FindContext<UContentBrowserAssetContextMenuContext>())
105   Если (UWidgetPreviewEditor::AreAssetsValidTargets(Context->SelectedAssets))
107     Объявляет — const TSharedPtr<class FUICommandList> CommandListToBind = MakeShared<FUICommandList>();
108     Вызывает CommandListToBind->MapAction( FWidgetPreviewCommands::Get().OpenEditor, FExecuteAction::CreateLambda( [WeakContext = TWeakObjectPtr<UContentBrowserAssetContextMenuContext>(Context)]() { check(GEditor); if (UContentBrowserAssetContextMenuContext* Context = WeakContext.Get()) { // When we actually do want to open the editor, trigger the load to get the objects TArray<TObjectPtr<UObject>> ObjectsToEdit; ObjectsToEdit.Append(Context->LoadSelectedObjects<UObject>()); // If we fail the ensure here, then there must be something that we're failing to check properly // in AreAssetsValidTargets that we would need to track down and check in the asset data. if (ensure(UWidgetPreviewEditor::AreObjectsValidTargets(ObjectsToEdit))) { for (const TObjectPtr<UObject>& ObjectToEdit : ObjectsToEdit) { if (const UWidgetBlueprint* AsWidgetBlueprint = Cast<UWidgetBlueprint>(ObjectToEdit)) { UWidgetPreview* PreviewForWidget = UWidgetPreviewEditor::CreatePreviewForWidget( Cast<UUserWidget>(AsWidgetBlueprint->GeneratedClass->GetDefaultObject<UUserWidget>())); GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(PreviewForWidget); } } } } }), FCanExecuteAction::CreateWeakLambda(Context, [Context]() { return Context->bCanBeModified; }))
140     Объявляет — const TAttribute<FText> ToolTipOverride = Context->bCanBeModified ? TAttribute<FText>() : LOCTEXT("ReadOnlyAssetWarning", "The selected asset(s) are read-only and cannot be edited.");
141     Вызывает Section.AddMenuEntryWithCommandList( FWidgetPreviewCommands::Get().OpenEditor, CommandListToBind, LOCTEXT("WidgetContextMenuPreviewLabel", "Preview"), // Just use "Preview" here, the context means it's already a "Widget" so we can omit the prefix ToolTipOverride, FSlateIcon(FWidgetPreviewStyle::Get().GetStyleSetName(), "WidgetPreview.OpenEditor"))
```

<a id="sym-182139"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::RegisterMenus::__anonebec86180102::__anonebec86180202

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.cpp, строка 112 · function

```
UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::RegisterMenus::__anonebec86180102::__anonebec86180202()
```

Лямбда AST · строки 112–137

```
111 Захват лямбды — [WeakContext = TWeakObjectPtr<UContentBrowserAssetContextMenuContext>(Context)]
113 Вызывает check(GEditor)
115 Если (UContentBrowserAssetContextMenuContext* Context = WeakContext.Get())
118   Объявляет — TArray<TObjectPtr<UObject>> ObjectsToEdit;
119   Вызывает ObjectsToEdit.Append(Context->LoadSelectedObjects<UObject>())
123   Если (ensure(UWidgetPreviewEditor::AreObjectsValidTargets(ObjectsToEdit)))
125     Перебор — for (const TObjectPtr<UObject>& ObjectToEdit : ObjectsToEdit)
127       Если (const UWidgetBlueprint* AsWidgetBlueprint = Cast<UWidgetBlueprint>(ObjectToEdit))
129         Объявляет — UWidgetPreview* PreviewForWidget = UWidgetPreviewEditor::CreatePreviewForWidget( Cast<UUserWidget>(AsWidgetBlueprint->GeneratedClass->GetDefaultObject<UUserWidget>()));
132         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(PreviewForWidget)
```

<a id="sym-182140"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::RegisterMenus::__anonebec86180102::__anonebec86180302

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.cpp, строка 138 · function

```
UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::RegisterMenus::__anonebec86180102::__anonebec86180302()
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [Context]
138 Возвращает Context->bCanBeModified
```

<a id="sym-182141"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::StartupModule

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.h, строка 14 · prototype

```
void UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::StartupModule()
```

[Разбор связанной реализации](symbols-0183.md#sym-182134)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-182142"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::ShutdownModule

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.h, строка 15 · prototype

```
void UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0183.md#sym-182135)

<a id="sym-182143"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::OnRegisterTabsForEditor

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.h, строка 19 · prototype

```
FOnRegisterTabs & UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::OnRegisterTabsForEditor()
```

[Разбор связанной реализации](symbols-0183.md#sym-182136)

Комментарий исходника

```
~ Begin IUMGWidgetPreviewModule
```

<a id="sym-182144"></a>

## UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::RegisterMenus

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/UMGWidgetPreviewModule.h, строка 23 · prototype

```
void UE::UMGWidgetPreview::Private::FUMGWidgetPreviewModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0183.md#sym-182137)

<a id="sym-182145"></a>

## FPreviewableWidgetVariant::FPreviewableWidgetVariant

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 16 · function

```
FPreviewableWidgetVariant::FPreviewableWidgetVariant(const TSubclassOf<UUserWidget> & InWidgetType)
```

AST · строки 16–20

```
17 Инициализирует — : ObjectPath(InWidgetType)
19 Вызывает UpdateCachedWidget()
```

<a id="sym-182146"></a>

## FPreviewableWidgetVariant::FPreviewableWidgetVariant

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 22 · function

```
FPreviewableWidgetVariant::FPreviewableWidgetVariant(const UWidgetPreview * InWidgetPreview)
```

AST · строки 22–26

```
23 Инициализирует — : ObjectPath(InWidgetPreview)
25 Вызывает UpdateCachedWidget()
```

<a id="sym-182147"></a>

## FPreviewableWidgetVariant::UpdateCachedWidget

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 28 · function

```
void FPreviewableWidgetVariant::UpdateCachedWidget()
```

AST · строки 28–62

```
30 Объявляет — UE::UMGWidgetPreview::Private::FWidgetTypeTuple PreviewUserWidgetTuple;
32 Объявляет — const UUserWidget* PreviewUserWidgetCDO = nullptr;
33 Вызывает CachedWidgetPreview.Reset()
35 Если (UObject* ResolvedObject = ObjectPath.TryLoad())
37   Если (UWidgetPreview* WidgetPreview = Cast<UWidgetPreview>(ResolvedObject))
39     Записывает в CachedWidgetPreview значение WidgetPreview
42     Если (const UUserWidget* WidgetPreviewWidgetCDO = WidgetPreview->GetWidgetCDO())
44       Записывает в PreviewUserWidgetCDO значение WidgetPreviewWidgetCDO
45       Вызывает PreviewUserWidgetTuple.Set(WidgetPreviewWidgetCDO)
48   Иначе
48     Если (const UWidgetBlueprint* AsBlueprint = Cast<UWidgetBlueprint>(ResolvedObject))
50       Записывает в PreviewUserWidgetCDO значение AsBlueprint->GeneratedClass->GetDefaultObject<UUserWidget>()
52     Иначе
52       Если (const UClass* AsClass = Cast<UClass>(ResolvedObject))
54         Если (const UUserWidget* UserWidgetCDO = AsClass->GetDefaultObject<UUserWidget>())
56           Записывает в PreviewUserWidgetCDO значение UserWidgetCDO
61 Записывает в CachedWidgetCDO значение PreviewUserWidgetCDO
```

<a id="sym-182148"></a>

## FPreviewableWidgetVariant::AsUserWidgetCDO

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 64 · function

```
const UUserWidget * FPreviewableWidgetVariant::AsUserWidgetCDO() const
```

AST · строки 64–89

```
66 Если (ObjectPath.IsNull())
68   Возвращает nullptr
71 Если (const UUserWidget* UserWidgetCDO = CachedWidgetCDO.Get())
73   Возвращает UserWidgetCDO
76 Если (UObject* ResolvedObject = ObjectPath.TryLoad())
78   Если (const UClass* AsClass = Cast<UClass>(ResolvedObject))
80     Если (UUserWidget* UserWidget = AsClass->GetDefaultObject<UUserWidget>())
82       Вызывает UE_LOGF(LogWidgetPreview, Warning, "Tried to get the object as a UserWidget (CDO), but it wasn't cached. Ensure you have called Refresh() first.")
83       Возвращает UserWidget
88 Возвращает nullptr
```

<a id="sym-182149"></a>

## FPreviewableWidgetVariant::AsWidgetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 91 · function

```
const UWidgetPreview * FPreviewableWidgetVariant::AsWidgetPreview() const
```

AST · строки 91–113

```
93 Если (ObjectPath.IsNull())
95   Возвращает nullptr
98 Если (UWidgetPreview* WidgetPreview = CachedWidgetPreview.Get())
100   Возвращает WidgetPreview
103 Если (UObject* ResolvedObject = ObjectPath.TryLoad())
105   Если (UWidgetPreview* WidgetPreview = Cast<UWidgetPreview>(ResolvedObject))
107     Вызывает UE_LOGF(LogWidgetPreview, Warning, "Tried to get the object as a WidgetPreview, but it wasn't cached. Ensure you have called Refresh() first.")
108     Возвращает WidgetPreview
112 Возвращает nullptr
```

<a id="sym-182150"></a>

## UWidgetPreview::UWidgetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 115 · function

```
UWidgetPreview::UWidgetPreview(const FObjectInitializer & ObjectInitializer)
```

AST · строки 115–121

```
116 Инициализирует — : Super(ObjectInitializer) , bShouldOverrideWidgetSize(false) , bDefaultConstructViewmodels(false)
120 Записывает в OverriddenWidgetSize значение FVector2D(100,100)
```

<a id="sym-182151"></a>

## UWidgetPreview::GetWidgetSlotNames

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 123 · function

```
const TArray<FName> & UWidgetPreview::GetWidgetSlotNames() const
```

Границы Ctags · строки 123–126

```
125 Возвращает SlotNameCache
```

<a id="sym-182152"></a>

## UWidgetPreview::GetOrCreateWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 128 · function

```
UUserWidget * UWidgetPreview::GetOrCreateWidgetInstance(UWorld * InWorld,const bool bInForceRecreate)
```

AST · строки 128–140

```
130 Если (bInForceRecreate)
132   Вызывает ClearWidgetInstance()
134 Иначе
134   Если (WidgetInstance)
136     Возвращает WidgetInstance
139 Возвращает CreateWidgetInstance(InWorld)
```

<a id="sym-182153"></a>

## UWidgetPreview::CreateWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 142 · function

```
UUserWidget * UWidgetPreview::CreateWidgetInstance(UWorld * InWorld)
```

AST · строки 142–197

```
144 Если (!ensure(InWorld))
146   Возвращает nullptr
149 Объявляет — TArray<const UUserWidget*> UnsupportedWidgets;
150 Если (!CanCallInitializedWithoutPlayerContext(true, UnsupportedWidgets))
153   Возвращает nullptr
156 Если (const UUserWidget* Widget = GetWidgetCDO())
158   Объявляет — auto MakeWidget = [InWorld](UClass* InClass) -> UUserWidget* { ensureAlways(!InClass->GetName().StartsWith(TEXT("REINST_"))); UUserWidget* NewWidget = NewObject<UUserWidget>(InWorld, InClass); NewWidget->ClearFlags(RF_Transactional); return NewWidget; };
167   Записывает в WidgetInstance значение MakeWidget(Widget->GetClass())
169   Если (!WidgetType.ObjectPath.IsNull() && !SlotWidgetTypes.IsEmpty())
171     Объявляет — TArray<FName> ValidSlotNames;
172     Вызывает WidgetInstance->GetSlotNames(ValidSlotNames)
174     Перебор — for (TPair<FName, FPreviewableWidgetVariant>& SlotWidget : SlotWidgetTypes)
176       Если (!SlotWidget.Value.ObjectPath.IsNull() && ValidSlotNames.Contains(SlotWidget.Key))
179         Вызывает WidgetInstance->SetContentForSlot(SlotWidget.Key, MakeWidget(SlotWidget.Value.AsUserWidgetCDO()->GetClass()))
184   Если (ULocalPlayer* LocalPlayer = InWorld->GetFirstLocalPlayerFromController())
186     Вызывает WidgetInstance->SetPlayerContext(LocalPlayer)
189   Записывает в SlateWidgetInstance значение WidgetInstance->TakeWidget()
191   Вызывает OnWidgetChanged().Broadcast(EWidgetPreviewWidgetChangeType::Reinstanced)
193   Возвращает WidgetInstance
196 Возвращает nullptr
```

<a id="sym-182154"></a>

## UWidgetPreview::CreateWidgetInstance::__anon5d76e2690102

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 159 · function

```
UUserWidget * UWidgetPreview::CreateWidgetInstance::__anon5d76e2690102(UClass* InClass)
```

Лямбда AST · строки 159–165

```
158 Захват лямбды — [InWorld]
160 Вызывает ensureAlways(!InClass->GetName().StartsWith(TEXT("REINST_")))
162 Объявляет — UUserWidget* NewWidget = NewObject<UUserWidget>(InWorld, InClass);
163 Вызывает NewWidget->ClearFlags(RF_Transactional)
164 Возвращает NewWidget
```

<a id="sym-182155"></a>

## UWidgetPreview::GetWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 199 · function

```
UUserWidget * UWidgetPreview::GetWidgetInstance() const
```

AST · строки 199–202

```
201 Возвращает WidgetInstance
```

<a id="sym-182156"></a>

## UWidgetPreview::GetSlateWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 204 · function

```
TSharedPtr<SWidget> UWidgetPreview::GetSlateWidgetInstance() const
```

AST · строки 204–217

```
206 Если (SlateWidgetInstance.IsValid())
208   Возвращает SlateWidgetInstance
211 Если (UUserWidget* Instance = GetWidgetInstance())
213   Возвращает Instance->TakeWidget()
216 Возвращает nullptr
```

<a id="sym-182157"></a>

## UWidgetPreview::GetWidgetCDO

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 219 · function

```
const UUserWidget * UWidgetPreview::GetWidgetCDO() const
```

AST · строки 219–242

```
222 Если (!WidgetType.ObjectPath.IsNull())
224   Объявляет — const UUserWidget* LayoutWidgetCDO = WidgetType.AsUserWidgetCDO();
225   Если (const INamedSlotInterface* WidgetWithSlots = Cast<INamedSlotInterface>(LayoutWidgetCDO))
227     Объявляет — TArray<FName> SlotNames;
228     Вызывает WidgetWithSlots->GetSlotNames(SlotNames)
229     Если (!SlotNames.IsEmpty())
231       Возвращает LayoutWidgetCDO
236 Если (!WidgetType.ObjectPath.IsNull())
238   Возвращает WidgetType.AsUserWidgetCDO()
241 Возвращает nullptr
```

<a id="sym-182158"></a>

## UWidgetPreview::GetWidgetCDOForSlot

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 244 · function

```
const UUserWidget * UWidgetPreview::GetWidgetCDOForSlot(const FName InSlotName) const
```

AST · строки 244–257

```
246 Если (const FPreviewableWidgetVariant* WidgetInSlot = SlotWidgetTypes.Find(InSlotName))
248   Если (!WidgetInSlot->ObjectPath.IsNull())
250     Возвращает WidgetInSlot->AsUserWidgetCDO()
253   Вызывает UE_LOGF(LogTemp, Warning, "Slot %ls has invalid widget.", *InSlotName.ToString())
256 Возвращает nullptr
```

<a id="sym-182159"></a>

## UWidgetPreview::BeginDestroy

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 259 · function

```
void UWidgetPreview::BeginDestroy()
```

AST · строки 259–264

```
261 Вызывает UObject::BeginDestroy()
263 Вызывает CleanupReferences()
```

<a id="sym-182160"></a>

## UWidgetPreview::CanCallInitializedWithoutPlayerContext

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 266 · function

```
bool UWidgetPreview::CanCallInitializedWithoutPlayerContext(const bool bInRecursive,TArray<const UUserWidget * > & OutFailedWidgets)
```

AST · строки 266–287

```
268 Объявляет — bool bResult = true;
270 Если (!WidgetType.ObjectPath.IsNull())
272   Объявляет — const UUserWidget* WidgetCDO = WidgetType.AsUserWidgetCDO();
273   Записывает в bResult значение bResult && CanCallInitializedWithoutPlayerContextOnWidget(WidgetCDO, bInRecursive, OutFailedWidgets)
275   Перебор — for (const TPair<FName, FPreviewableWidgetVariant>& SlotWidget : SlotWidgetTypes)
277     Если (!SlotWidget.Value.ObjectPath.IsNull())
279       Объявляет — const UUserWidget* SlotWidgetCDO = SlotWidget.Value.AsUserWidgetCDO();
280       Записывает в bResult значение bResult && CanCallInitializedWithoutPlayerContextOnWidget(SlotWidgetCDO, bInRecursive, OutFailedWidgets)
286 Возвращает bResult
```

<a id="sym-182161"></a>

## UWidgetPreview::CanCallInitializedWithoutPlayerContextOnWidget

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 289 · function

```
bool UWidgetPreview::CanCallInitializedWithoutPlayerContextOnWidget(const UUserWidget * InUserWidget,const bool bInRecursive,TArray<const UUserWidget * > & OutFailedWidgets)
```

AST · строки 289–336

```
294 Объявляет — TFunction<bool(const UWidget* InWidgetGeneratedClass)> CanCallInitializedWithoutPlayerContextInternal;
295 Записывает в CanCallInitializedWithoutPlayerContextInternal значение [CanCallInitializedWithoutPlayerContextInternal, bInRecursive, &OutFailedWidgets](const UWidget* InWidget) { // In case there are no widgets to display, we want to return true bool bResultInternal = true; if (const UUserWidget* AsUserWidget = Cast<UUserWidget>(InWidget)) { UE::UMGWidgetPreview::Private::FWidgetTypeTuple WidgetTuple(AsUserWidget); if (WidgetTuple.BlueprintGeneratedClass) { bResultInternal = WidgetTuple.BlueprintGeneratedClass->bCanCallInitializedWithoutPlayerContext; if (!bResultInternal) { OutFailedWidgets.Emplace(WidgetTuple.ClassDefaultObject); } } if (bInRecursive) { if (const INamedSlotInterface* WidgetWithSlots = Cast<INamedSlotInterface>(AsUserWidget)) { TArray<FName> SlotNames; WidgetWithSlots->GetSlotNames(SlotNames); if (!SlotNames.IsEmpty()) { for (const FName SlotName : SlotNames) { if (const UWidget* SlotWidget = Cast<UWidget>(WidgetWithSlots->GetContentForSlot(SlotName))) { bResultInternal = bResultInternal && CanCallInitializedWithoutPlayerContextInternal(SlotWidget); } } } } } } return bResultInternal; }
335 Возвращает CanCallInitializedWithoutPlayerContextInternal(InUserWidget)
```

<a id="sym-182162"></a>

## UWidgetPreview::CanCallInitializedWithoutPlayerContextOnWidget::__anon5d76e2690202

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 296 · function

```
UWidgetPreview::CanCallInitializedWithoutPlayerContextOnWidget::__anon5d76e2690202(const UWidget* InWidget)
```

Лямбда AST · строки 296–333

```
295 Захват лямбды — [CanCallInitializedWithoutPlayerContextInternal, bInRecursive, &OutFailedWidgets]
298 Объявляет — bool bResultInternal = true;
300 Если (const UUserWidget* AsUserWidget = Cast<UUserWidget>(InWidget))
302   Объявляет — UE::UMGWidgetPreview::Private::FWidgetTypeTuple WidgetTuple(AsUserWidget);
303   Если (WidgetTuple.BlueprintGeneratedClass)
305     Записывает в bResultInternal значение WidgetTuple.BlueprintGeneratedClass->bCanCallInitializedWithoutPlayerContext
306     Если (!bResultInternal)
308       Вызывает OutFailedWidgets.Emplace(WidgetTuple.ClassDefaultObject)
312   Если (bInRecursive)
314     Если (const INamedSlotInterface* WidgetWithSlots = Cast<INamedSlotInterface>(AsUserWidget))
316       Объявляет — TArray<FName> SlotNames;
317       Вызывает WidgetWithSlots->GetSlotNames(SlotNames)
318       Если (!SlotNames.IsEmpty())
320         Перебор — for (const FName SlotName : SlotNames)
322           Если (const UWidget* SlotWidget = Cast<UWidget>(WidgetWithSlots->GetContentForSlot(SlotName)))
324             Записывает в bResultInternal значение bResultInternal && CanCallInitializedWithoutPlayerContextInternal(SlotWidget)
332 Возвращает bResultInternal
```

<a id="sym-182163"></a>

## UWidgetPreview::GetWidgetType

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 338 · function

```
const FPreviewableWidgetVariant & UWidgetPreview::GetWidgetType() const
```

Границы Ctags · строки 338–341

```
340 Возвращает WidgetType
```

<a id="sym-182164"></a>

## UWidgetPreview::SetWidgetType

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 343 · function

```
void UWidgetPreview::SetWidgetType(const FPreviewableWidgetVariant & InWidget)
```

AST · строки 343–361

```
345 Если (WidgetType != InWidget)
347   Записывает в WidgetType значение InWidget
348   Вызывает ClearWidgetInstance()
351   Если (WidgetType.ObjectPath == this)
353     Вызывает UE_LOGF(LogWidgetPreview, Warning, "Tried to reference self as the widget type. This is not allowed.")
354     Вызывает WidgetType.ObjectPath.Reset()
357   Вызывает UpdateWidgets()
359   Вызывает OnWidgetChanged().Broadcast(EWidgetPreviewWidgetChangeType::Assignment)
```

<a id="sym-182165"></a>

## UWidgetPreview::GetSlotWidgetTypes

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 363 · function

```
const TMap<FName,FPreviewableWidgetVariant> & UWidgetPreview::GetSlotWidgetTypes() const
```

Границы Ctags · строки 363–366

```
365 Возвращает SlotWidgetTypes
```

<a id="sym-182166"></a>

## UWidgetPreview::SetSlotWidgetTypes

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 368 · function

```
void UWidgetPreview::SetSlotWidgetTypes(const TMap<FName,FPreviewableWidgetVariant> & InWidgets)
```

AST · строки 368–378

```
370 Если (!SlotWidgetTypes.OrderIndependentCompareEqual(InWidgets))
372   Записывает в SlotWidgetTypes значение InWidgets
373   Вызывает ClearWidgetInstance()
374   Вызывает UpdateWidgets()
376   Вызывает OnWidgetChanged().Broadcast(EWidgetPreviewWidgetChangeType::Assignment)
```

<a id="sym-182167"></a>

## UWidgetPreview::GetbShouldOverrideWidgetSize

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 380 · function

```
const bool UWidgetPreview::GetbShouldOverrideWidgetSize() const
```

AST · строки 380–383

```
382 Возвращает bShouldOverrideWidgetSize
```

<a id="sym-182168"></a>

## UWidgetPreview::SetbShouldOverrideWidgetSize

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 385 · function

```
void UWidgetPreview::SetbShouldOverrideWidgetSize(bool InOverride)
```

AST · строки 385–392

```
387 Если (bShouldOverrideWidgetSize != InOverride)
389   Записывает в bShouldOverrideWidgetSize значение InOverride
390   Вызывает OnWidgetChanged().Broadcast(EWidgetPreviewWidgetChangeType::Resized)
```

<a id="sym-182169"></a>

## UWidgetPreview::GetOverriddenWidgetSize

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 394 · function

```
const FVector2D UWidgetPreview::GetOverriddenWidgetSize() const
```

AST · строки 394–397

```
396 Возвращает OverriddenWidgetSize
```

<a id="sym-182170"></a>

## UWidgetPreview::SetOverriddenWidgetSize

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 399 · function

```
void UWidgetPreview::SetOverriddenWidgetSize(FVector2D InWidgetSize)
```

AST · строки 399–407

```
401 Если (OverriddenWidgetSize != InWidgetSize)
403   Записывает в OverriddenWidgetSize значение InWidgetSize
404   Вызывает OnWidgetChanged().Broadcast(EWidgetPreviewWidgetChangeType::Resized)
```

<a id="sym-182171"></a>

## UWidgetPreview::ShouldDefaultConstructViewmodels

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 409 · function

```
bool UWidgetPreview::ShouldDefaultConstructViewmodels() const
```

AST · строки 409–412

```
411 Возвращает bDefaultConstructViewmodels
```

<a id="sym-182172"></a>

## UWidgetPreview::SetDefaultConstructViewmodels

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 414 · function

```
void UWidgetPreview::SetDefaultConstructViewmodels(bool bInDefaultConstruct)
```

Выполняет присваивание bDefaultConstructViewmodels из bInDefaultConstruct. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 414–417

```
416 Записывает в bDefaultConstructViewmodels значение bInDefaultConstruct
```

<a id="sym-182173"></a>

## UWidgetPreview::PostLoad

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 419 · function

```
void UWidgetPreview::PostLoad()
```

AST · строки 419–424

```
421 Вызывает UObject::PostLoad()
423 Вызывает UpdateWidgets()
```

<a id="sym-182174"></a>

## UWidgetPreview::PostEditChangeProperty

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 426 · function

```
void UWidgetPreview::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 426–452

```
428 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
430 Объявляет — FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
431 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWidgetPreview, WidgetType) || PropertyName == GET_MEMBER_NAME_CHECKED(UWidgetPreview, SlotWidgetTypes) || PropertyName.IsNone())
435   Вызывает ClearWidgetInstance()
438   Если (WidgetType.ObjectPath == this)
440     Вызывает UE_LOGF(LogWidgetPreview, Warning, "Tried to reference self as the widget type. This is not allowed.")
441     Вызывает WidgetType.ObjectPath.Reset()
444   Вызывает UpdateWidgets()
445   Вызывает OnWidgetChanged().Broadcast(EWidgetPreviewWidgetChangeType::Assignment)
447 Иначе
447   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWidgetPreview, bShouldOverrideWidgetSize) || PropertyName == GET_MEMBER_NAME_CHECKED(UWidgetPreview, OverriddenWidgetSize))
450     Вызывает OnWidgetChanged().Broadcast(EWidgetPreviewWidgetChangeType::Resized)
```

<a id="sym-182175"></a>

## UWidgetPreview::OnWidgetBlueprintChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 455 · function

```
void UWidgetPreview::OnWidgetBlueprintChanged(UBlueprint * InBlueprint)
```

AST · строки 455–460

```
457 Вызывает ClearWidgetInstance()
458 Вызывает UpdateWidgets()
459 Вызывает OnWidgetChanged().Broadcast(EWidgetPreviewWidgetChangeType::Structure)
```

<a id="sym-182176"></a>

## UWidgetPreview::ClearWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 462 · function

```
void UWidgetPreview::ClearWidgetInstance()
```

AST · строки 462–479

```
464 Если (WidgetInstance)
466   Если (SlateWidgetInstance.IsValid())
468     Вызывает SlateWidgetInstance.Reset()
471   Вызывает OnWidgetChanged().Broadcast(EWidgetPreviewWidgetChangeType::Destroyed)
473   Вызывает WidgetInstance->OnNativeDestruct.RemoveAll(this)
474   Вызывает WidgetInstance->MarkAsGarbage()
475   Записывает в WidgetInstance значение nullptr
477   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-182177"></a>

## UWidgetPreview::UpdateWidgets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 481 · function

```
void UWidgetPreview::UpdateWidgets()
```

AST · строки 481–525

```
483 Объявляет — auto AddOnChanged = [this](const UUserWidget* InUserWidgetCDO) { const UE::UMGWidgetPreview::Private::FWidgetTypeTuple WidgetTuple(InUserWidgetCDO); if (UWidgetBlueprint* BP = WidgetTuple.Blueprint) { BP->OnChanged().AddUObject(this, &UWidgetPreview::OnWidgetBlueprintChanged); } };
492 Вызывает CleanupReferences()
494 Вызывает WidgetType.UpdateCachedWidget()
495 Если (!WidgetType.ObjectPath.IsNull())
497   Вызывает SlotNameCache.Reset()
498   Если (const UUserWidget* AsUserWidget = WidgetType.AsUserWidgetCDO())
500     Вызывает WidgetReferenceCache.Emplace(MakeWeakObjectPtr(AsUserWidget))
501     Вызывает AddOnChanged(AsUserWidget)
503     Если (const INamedSlotInterface* WidgetWithSlots = Cast<INamedSlotInterface>(AsUserWidget))
505       Объявляет — TArray<FName> SlotNames;
506       Вызывает WidgetWithSlots->GetSlotNames(SlotNames)
508       Записывает в SlotNameCache значение SlotNames
512   Перебор — for (TPair<FName, FPreviewableWidgetVariant>& SlotWidget : SlotWidgetTypes)
514     Вызывает SlotWidget.Value.UpdateCachedWidget()
515     Если (!SlotWidget.Value.ObjectPath.IsNull())
517       Если (const UUserWidget* AsUserWidget = WidgetType.AsUserWidgetCDO())
519         Вызывает WidgetReferenceCache.Emplace(MakeWeakObjectPtr(AsUserWidget))
520         Вызывает AddOnChanged(AsUserWidget)
```

<a id="sym-182178"></a>

## UWidgetPreview::UpdateWidgets::__anon5d76e2690302

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 484 · function

```
UWidgetPreview::UpdateWidgets::__anon5d76e2690302(const UUserWidget* InUserWidgetCDO)
```

Лямбда AST · строки 484–490

```
483 Захват лямбды — [this]
485 Объявляет — const UE::UMGWidgetPreview::Private::FWidgetTypeTuple WidgetTuple(InUserWidgetCDO);
486 Если (UWidgetBlueprint* BP = WidgetTuple.Blueprint)
488   Вызывает BP->OnChanged().AddUObject(this, &UWidgetPreview::OnWidgetBlueprintChanged)
```

<a id="sym-182179"></a>

## UWidgetPreview::CleanupReferences

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 527 · function

```
void UWidgetPreview::CleanupReferences()
```

AST · строки 527–543

```
530 Объявляет — TArray<TWeakObjectPtr<const UUserWidget>> WidgetsToDeinitialize = WidgetReferenceCache;
531 Перебор — for (TWeakObjectPtr<const UUserWidget>& WeakUserWidget : WidgetsToDeinitialize)
533   Если (const UUserWidget* UserWidget = WeakUserWidget.Get())
535     Объявляет — const UE::UMGWidgetPreview::Private::FWidgetTypeTuple WidgetTuple(UserWidget);
536     Если (UWidgetBlueprint* BP = WidgetTuple.Blueprint)
538       Вызывает BP->OnChanged().RemoveAll(this)
542 Вызывает WidgetReferenceCache.Reset()
```

<a id="sym-182180"></a>

## UWidgetPreview::GetAvailableWidgetSlotNames

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreview.cpp, строка 545 · function

```
TArray<FName> UWidgetPreview::GetAvailableWidgetSlotNames()
```

AST · строки 545–557

```
547 Объявляет — const TArray<FName> AllSlotNames = GetWidgetSlotNames();
549 Объявляет — TArray<FName> UsedSlotNamesArray;
550 Вызывает SlotWidgetTypes.GenerateKeyArray(UsedSlotNamesArray)
552 Объявляет — const TSet<FName> UsedSlotNames(UsedSlotNamesArray);
554 Возвращает TSet<FName>(AllSlotNames) .Difference(UsedSlotNames) .Array()
```

<a id="sym-182181"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewCommands::FWidgetPreviewCommands

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewCommands.cpp, строка 12 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewCommands::FWidgetPreviewCommands()
```

AST · строки 12–18

```
13 Инициализирует — : TCommands<FWidgetPreviewCommands>("WidgetPreviewEditor", LOCTEXT("ContextDescription", "Widget Preview Editor"), NAME_None, FWidgetPreviewStyle::Get().GetStyleSetName())
17 Пустое тело функции.
```

<a id="sym-182182"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewCommands::RegisterCommands

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewCommands.cpp, строка 20 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewCommands::RegisterCommands()
```

AST · строки 20–24

```
22 Вызывает UI_COMMAND(OpenEditor, "Widget Preview", "Opens the Widget Preview window.", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(ResetPreview, "Reset", "Resets the current Widget Preview.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::R))
```

<a id="sym-182183"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewCommands::FWidgetPreviewCommands

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewCommands.h, строка 13 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewCommands::FWidgetPreviewCommands()
```

[Разбор связанной реализации](symbols-0183.md#sym-182181)

<a id="sym-182184"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewCommands::RegisterCommands

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewCommands.h, строка 16 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0183.md#sym-182182)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-182185"></a>

## UWidgetPreviewEditor::Initialize

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.cpp, строка 16 · function

```
void UWidgetPreviewEditor::Initialize(const TObjectPtr<UWidgetPreview> & InWidgetPreview)
```

AST · строки 16–21

```
18 Записывает в WidgetPreview значение InWidgetPreview
20 Вызывает UAssetEditor::Initialize()
```

<a id="sym-182186"></a>

## UWidgetPreviewEditor::GetObjectsToEdit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.cpp, строка 23 · function

```
void UWidgetPreviewEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

Передаёт управление InObjectsToEdit.Emplace с аргументами WidgetPreview. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает InObjectsToEdit.Emplace(WidgetPreview)
```

<a id="sym-182187"></a>

## UWidgetPreviewEditor::CreateToolkit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.cpp, строка 28 · function

```
TSharedPtr<FBaseAssetToolkit> UWidgetPreviewEditor::CreateToolkit()
```

AST · строки 28–31

```
30 Возвращает MakeShared<UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit>(this)
```

<a id="sym-182188"></a>

## UWidgetPreviewEditor::FocusWindow

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.cpp, строка 33 · function

```
void UWidgetPreviewEditor::FocusWindow(UObject * ObjectToFocusOn)
```

AST · строки 33–39

```
35 Если (ToolkitInstance)
37   Вызывает ToolkitInstance->FocusWindow(ObjectToFocusOn)
```

<a id="sym-182189"></a>

## UWidgetPreviewEditor::GetObjectToEdit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.cpp, строка 41 · function

```
UWidgetPreview * UWidgetPreviewEditor::GetObjectToEdit() const
```

AST · строки 41–44

```
43 Возвращает WidgetPreview
```

<a id="sym-182190"></a>

## UWidgetPreviewEditor::AreObjectsValidTargets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.cpp, строка 46 · function

```
bool UWidgetPreviewEditor::AreObjectsValidTargets(const TArray<UObject * > & InObjects)
```

AST · строки 46–57

```
48 Если (InObjects.IsEmpty())
50   Возвращает false
53 Возвращает Algo::AllOf(InObjects, [](const UObject* InObject) { return InObject->IsA<UWidgetBlueprint>(); })
```

<a id="sym-182191"></a>

## UWidgetPreviewEditor::AreObjectsValidTargets::__anon34dd5db00102

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.cpp, строка 54 · function

```
UWidgetPreviewEditor::AreObjectsValidTargets::__anon34dd5db00102(const UObject* InObject)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Возвращает InObject->IsA<UWidgetBlueprint>()
```

<a id="sym-182192"></a>

## UWidgetPreviewEditor::AreAssetsValidTargets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.cpp, строка 59 · function

```
bool UWidgetPreviewEditor::AreAssetsValidTargets(const TArray<FAssetData> & InAssets)
```

AST · строки 59–70

```
61 Если (InAssets.IsEmpty())
63   Возвращает false
66 Возвращает Algo::AllOf(InAssets, [](const FAssetData& InAsset) { return InAsset.IsInstanceOf<UWidgetBlueprint>(); })
```

<a id="sym-182193"></a>

## UWidgetPreviewEditor::AreAssetsValidTargets::__anon34dd5db00202

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.cpp, строка 67 · function

```
UWidgetPreviewEditor::AreAssetsValidTargets::__anon34dd5db00202(const FAssetData& InAsset)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — []
68 Возвращает InAsset.IsInstanceOf<UWidgetBlueprint>()
```

<a id="sym-182194"></a>

## UWidgetPreviewEditor::CreatePreviewForWidget

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.cpp, строка 72 · function

```
UWidgetPreview * UWidgetPreviewEditor::CreatePreviewForWidget(const UUserWidget * InUserWidget)
```

AST · строки 72–105

```
75 Объявляет — UWidgetPreviewFactory* Factory = NewObject<UWidgetPreviewFactory>();
77 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
79 Объявляет — FString WidgetAssetPath;
80 Объявляет — FString WidgetAssetName;
81 Вызывает InUserWidget->GetPackage()->GetName().Split(TEXT("/"), &WidgetAssetPath, &WidgetAssetName, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
83 Объявляет — const FString DesiredAssetName = WidgetAssetName + TEXT("_Preview");
84 Объявляет — const FString DesiredPackagePath = UPackageTools::SanitizePackageName(WidgetAssetPath + TEXT("/") + DesiredAssetName);
86 Объявляет — FString DefaultSuffix;
87 Объявляет — FString AssetName;
88 Объявляет — FString PackageName;
89 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DesiredPackagePath, DefaultSuffix, PackageName, AssetName)
91 Объявляет — EObjectFlags Flags = RF_Public | RF_Standalone;
92 Объявляет — UWidgetPreview* NewWidgetPreview = CastChecked<UWidgetPreview>( Factory->FactoryCreateNew( UWidgetPreview::StaticClass(), GetTransientPackage(), *AssetName, Flags, nullptr, GWarn));
101 Вызывает NewWidgetPreview->SetWidgetType(FPreviewableWidgetVariant(InUserWidget->GetClass()))
102 Вызывает NewWidgetPreview->MarkPackageDirty()
104 Возвращает NewWidgetPreview
```

<a id="sym-182195"></a>

## UWidgetPreviewEditor::Initialize

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.h, строка 23 · prototype

```
void UWidgetPreviewEditor::Initialize(const TObjectPtr<UWidgetPreview> & InWidgetPreview)
```

[Разбор связанной реализации](symbols-0183.md#sym-182185)

<a id="sym-182196"></a>

## UWidgetPreviewEditor::GetObjectsToEdit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.h, строка 26 · prototype

```
void UWidgetPreviewEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0183.md#sym-182186)

Комментарий исходника

```
~ Begin UAssetEditor
```

<a id="sym-182197"></a>

## UWidgetPreviewEditor::CreateToolkit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.h, строка 27 · prototype

```
TSharedPtr<FBaseAssetToolkit> UWidgetPreviewEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0183.md#sym-182187)

<a id="sym-182198"></a>

## UWidgetPreviewEditor::FocusWindow

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.h, строка 28 · prototype

```
void UWidgetPreviewEditor::FocusWindow(UObject * ObjectToFocusOn)
```

[Разбор связанной реализации](symbols-0183.md#sym-182188)

<a id="sym-182199"></a>

## UWidgetPreviewEditor::GetObjectToEdit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.h, строка 31 · prototype

```
UWidgetPreview * UWidgetPreviewEditor::GetObjectToEdit() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182189)

<a id="sym-182200"></a>

## UWidgetPreviewEditor::AreObjectsValidTargets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.h, строка 34 · prototype

```
bool UWidgetPreviewEditor::AreObjectsValidTargets(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0183.md#sym-182190)

Комментарий исходника

```
Checks that all of the objects are valid targets for a Widget Preview session.
```

<a id="sym-182201"></a>

## UWidgetPreviewEditor::AreAssetsValidTargets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.h, строка 42 · prototype

```
bool UWidgetPreviewEditor::AreAssetsValidTargets(const TArray<FAssetData> & InAssets)
```

[Разбор связанной реализации](symbols-0183.md#sym-182192)

Комментарий исходника

```
Checks that all of the assets are valid targets for an editor session. This
is preferable over AreObjectsValidTargets when we have FAssetData because it
allows us to avoid forcing a load of the underlying UObjects (for instance to
avoid triggering a load when right clicking an asset in the content browser).
```

<a id="sym-182202"></a>

## UWidgetPreviewEditor::CreatePreviewForWidget

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewEditor.h, строка 45 · prototype

```
UWidgetPreview * UWidgetPreviewEditor::CreatePreviewForWidget(const UUserWidget * InUserWidget)
```

[Разбор связанной реализации](symbols-0183.md#sym-182194)

Комментарий исходника

```
Creates a new, unsaved Widget Preview asset for the given UUserWidget.
```

<a id="sym-182203"></a>

## UWidgetPreviewFactory::UWidgetPreviewFactory

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewFactory.cpp, строка 9 · function

```
UWidgetPreviewFactory::UWidgetPreviewFactory()
```

AST · строки 9–14

```
11 Записывает в SupportedClass значение UWidgetPreview::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
```

<a id="sym-182204"></a>

## UWidgetPreviewFactory::FactoryCreateNew

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewFactory.cpp, строка 16 · function

```
UObject * UWidgetPreviewFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–23

```
18 Вызывает check(InClass == UWidgetPreview::StaticClass())
20 Объявляет — UWidgetPreview* WidgetPreviewAsset = NewObject<UWidgetPreview>(InParent, InName, Flags);
22 Возвращает WidgetPreviewAsset
```

<a id="sym-182205"></a>

## UWidgetPreviewFactory::UWidgetPreviewFactory

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewFactory.h, строка 15 · prototype

```
UWidgetPreviewFactory::UWidgetPreviewFactory()
```

[Разбор связанной реализации](symbols-0183.md#sym-182203)

<a id="sym-182206"></a>

## UWidgetPreviewFactory::FactoryCreateNew

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewFactory.h, строка 18 · prototype

```
UObject * UWidgetPreviewFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0183.md#sym-182204)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-182207"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewLog.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWidgetPreview,VeryVerbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-182208"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewStyle::Get

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewStyle.cpp, строка 15 · function

```
FWidgetPreviewStyle & UE::UMGWidgetPreview::Private::FWidgetPreviewStyle::Get()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FWidgetPreviewStyle Instance;
18 Возвращает Instance
```

<a id="sym-182209"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewStyle::FWidgetPreviewStyle

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewStyle.cpp, строка 21 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewStyle::FWidgetPreviewStyle()
```

AST · строки 21–41

```
22 Инициализирует — : FSlateStyleSet(StyleName)
24 Объявляет — const FVector2f Icon16(16.0f);
25 Объявляет — const FVector2f Icon64(64.0f);
27 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
28 Вызывает check(Plugin.IsValid())
30 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
31 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
33 Вызывает Set("WidgetPreview.OpenEditor", new IMAGE_BRUSH_SVG("Icons/WidgetPreview_16", Icon16))
34 Вызывает Set("WidgetPreview.Reset", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Reset", Icon16))
37 Вызывает Set("ClassIcon.WidgetPreview", new IMAGE_BRUSH_SVG(TEXT("Icons/WidgetPreview_16"), Icon16))
38 Вызывает Set("ClassThumbnail.WidgetPreview", new IMAGE_BRUSH_SVG(TEXT("Icons/WidgetPreview_64"), Icon64))
40 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-182210"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewStyle::~FWidgetPreviewStyle

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewStyle.cpp, строка 43 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewStyle::~FWidgetPreviewStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-182211"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewStyle::Get

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewStyle.h, строка 16 · prototype

```
FWidgetPreviewStyle & UE::UMGWidgetPreview::Private::FWidgetPreviewStyle::Get()
```

[Разбор связанной реализации](symbols-0183.md#sym-182208)

<a id="sym-182212"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewStyle::FWidgetPreviewStyle

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewStyle.h, строка 19 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewStyle::FWidgetPreviewStyle()
```

[Разбор связанной реализации](symbols-0183.md#sym-182209)

<a id="sym-182213"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::GetApplicability

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 39 · function

```
EFixApplicability UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::GetApplicability(int32 FixIndex) const
```

AST · строки 39–53

```
41 Если (const UUserWidget* UserWidget = WeakUserWidget.Get())
43   Объявляет — const FWidgetTypeTuple WidgetTuple(UserWidget);
44   Если (WidgetTuple.BlueprintGeneratedClass)
46     Возвращает WidgetTuple.BlueprintGeneratedClass->bCanCallInitializedWithoutPlayerContext ? EFixApplicability::Applied : EFixApplicability::CanBeApplied
52 Возвращает EFixApplicability::DidNotApply
```

<a id="sym-182214"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::ApplyFix

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 55 · function

```
FFixResult UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::ApplyFix(int32 FixIndex)
```

AST · строки 55–85

```
58 Если (const UUserWidget* UserWidget = WeakUserWidget.Get())
60   Объявляет — FWidgetTypeTuple WidgetTuple(UserWidget);
61   Если (UWidgetBlueprint* WidgetBlueprint = WidgetTuple.Blueprint)
63     Объявляет — FScopedTransaction Transaction(LOCTEXT("FixWidgetBlueprint", "Fix Widget Blueprint"));
67     Вызывает FObjectEditorUtils::SetPropertyValue( WidgetBlueprint, GET_MEMBER_NAME_CHECKED(UWidgetBlueprint, bCanCallInitializedWithoutPlayerContext), true)
75     Вызывает FKismetEditorUtilities::CompileBlueprint(WidgetBlueprint, EBlueprintCompileOptions::SkipGarbageCollection)
76     Вызывает WidgetBlueprint->PostEditChange()
77     Вызывает WidgetBlueprint->MarkPackageDirty()
80     Возвращает FFixResult::Success()
84 Возвращает FFixResult::Failure(LOCTEXT("FixWidgetBlueprint_Failure", "Failed to fix UserWidget."))
```

<a id="sym-182215"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::Create

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 87 · function

```
TSharedRef<FWidgetPreviewabilityFixer> UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::Create(const UUserWidget * InUserWidget)
```

AST · строки 87–92

```
89 Объявляет — TSharedRef<FWidgetPreviewabilityFixer> Fixer = MakeShared<FWidgetPreviewabilityFixer>();
90 Записывает в Fixer->WeakUserWidget значение InUserWidget
91 Возвращает Fixer
```

<a id="sym-182216"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::FWidgetPreviewScene

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 94 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewScene::FWidgetPreviewScene(const TSharedRef<FWidgetPreviewToolkit> & InPreviewToolkit)
```

AST · строки 94–103

```
95 Инициализирует — : WeakToolkit(InPreviewToolkit) , PreviewScene(MakeShared<FAdvancedPreviewScene>( FPreviewScene::ConstructionValues() .AllowAudioPlayback(true) .ShouldSimulatePhysics(true) .SetEditor(false)))
102 Вызывает PreviewScene->SetFloorVisibility(false)
```

<a id="sym-182217"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::Tick

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 105 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewScene::Tick(float DeltaTime)
```

AST · строки 105–118

```
107 Если (const TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
109   Если (!Toolkit->GetState()->CanTick() || GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != nullptr)
113     Завершает вызов без значения
116   Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaTime)
```

<a id="sym-182218"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetTickableTickType

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 120 · function

```
ETickableTickType UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetTickableTickType() const
```

AST · строки 120–123

```
122 Возвращает ETickableTickType::Always
```

<a id="sym-182219"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetStatId

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 125 · function

```
TStatId UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FWidgetPreviewScene, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FWidgetPreviewScene, STATGROUP_Tickables)
```

<a id="sym-182220"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetWorld

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 130 · function

```
UWorld * UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetWorld() const
```

Возвращает результат PreviewScene->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает PreviewScene->GetWorld()
```

<a id="sym-182221"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetPreviewScene

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 135 · function

```
TSharedRef<FAdvancedPreviewScene> UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetPreviewScene() const
```

Возвращает результат PreviewScene.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает PreviewScene.ToSharedRef()
```

<a id="sym-182222"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::FWidgetPreviewToolkitStateBase

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 140 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::FWidgetPreviewToolkitStateBase(const FName & Id)
```

AST · строки 140–143

```
141 Инициализирует — : Id(Id)
142 Пустое тело функции.
```

<a id="sym-182223"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::GetId

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 145 · function

```
FName UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::GetId() const
```

AST · строки 145–148

```
147 Возвращает Id
```

<a id="sym-182224"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::GetStatusMessage

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 150 · function

```
const TSharedPtr<FTokenizedMessage> & UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::GetStatusMessage() const
```

Границы Ctags · строки 150–153

```
152 Возвращает StatusMessage
```

<a id="sym-182225"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::CanTick

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 155 · function

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::CanTick() const
```

AST · строки 155–158

```
157 Возвращает bCanTick
```

<a id="sym-182226"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::ShouldOverlayStatusMessage

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 160 · function

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::ShouldOverlayStatusMessage() const
```

AST · строки 160–163

```
162 Возвращает bShouldOverlayMessage
```

<a id="sym-182227"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::OnEnter

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 165 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::OnEnter(const FWidgetPreviewToolkitStateBase * InFromState)
```

AST · строки 165–168

```
166 Пустое тело функции.
```

<a id="sym-182228"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::OnExit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 170 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::OnExit(const FWidgetPreviewToolkitStateBase * InToState)
```

AST · строки 170–173

```
171 Пустое тело функции.
```

<a id="sym-182229"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitPausedState::FWidgetPreviewToolkitPausedState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 175 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitPausedState::FWidgetPreviewToolkitPausedState()
```

AST · строки 175–180

```
175 Инициализирует — : FWidgetPreviewToolkitStateBase(TEXT("Paused"))
177 Записывает в StatusMessage значение FTokenizedMessage::Create(EMessageSeverity::Info, LOCTEXT("WidgetPreviewToolkitPausedState_Message", "The preview is currently paused."))
178 Записывает в bCanTick значение false
179 Записывает в bShouldOverlayMessage значение true
```

<a id="sym-182230"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitBackgroundState::FWidgetPreviewToolkitBackgroundState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 182 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitBackgroundState::FWidgetPreviewToolkitBackgroundState()
```

AST · строки 182–186

```
184 Записывает в Id значение TEXT("Background")
185 Записывает в StatusMessage значение FTokenizedMessage::Create(EMessageSeverity::Info, LOCTEXT("WidgetPreviewToolkitBackgroundState_Message", "The widget preview is paused while the window is in the background. Re-focus to unpause."))
```

<a id="sym-182231"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::FWidgetPreviewToolkitUnsupportedWidgetState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 188 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::FWidgetPreviewToolkitUnsupportedWidgetState()
```

AST · строки 188–192

```
190 Записывает в Id значение TEXT("UnsupportedWidget")
191 Вызывает ResetStatusMessage()
```

<a id="sym-182232"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::SetUnsupportedWidgets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 194 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::SetUnsupportedWidgets(const TArray<const UUserWidget * > & InWidgets)
```

AST · строки 194–218

```
196 Вызывает UnsupportedWidgets.Reset()
198 Вызывает Algo::Transform( InWidgets, UnsupportedWidgets, [](const UUserWidget* InWidget){ return MakeWeakObjectPtr(InWidget); })
206 Вызывает ResetStatusMessage()
208 Перебор — for (const TWeakObjectPtr<const UUserWidget>& WeakUnsupportedWidget : UnsupportedWidgets)
210   Если (const UUserWidget* UnsupportedWidget = WeakUnsupportedWidget.Get())
212     Объявляет — const TSharedRef<FWidgetPreviewabilityFixer> WidgetFixer = FWidgetPreviewabilityFixer::Create(UnsupportedWidget);
214     Вызывает StatusMessage->AddToken(FAssetNameToken::Create(UnsupportedWidget->GetPackage()->GetName()))
215     Вызывает StatusMessage->AddToken(WidgetFixer->CreateToken(LOCTEXT("FixUnsupportedWidget", "Fix")))
```

<a id="sym-182233"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::SetUnsupportedWidgets::__anone235f98f0102

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 201 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::SetUnsupportedWidgets::__anone235f98f0102(const UUserWidget* InWidget)
```

Лямбда AST · строки 201–203

```
201 Захват лямбды — []
202 Возвращает MakeWeakObjectPtr(InWidget)
```

<a id="sym-182234"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::ResetStatusMessage

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 220 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::ResetStatusMessage()
```

AST · строки 220–223

```
222 Записывает в StatusMessage значение FTokenizedMessage::Create(EMessageSeverity::Error, LOCTEXT("WidgetPreviewToolkitUnsupportedWidgetState_Message", "One or more referenced widgets isn't supported (\"Can Call Initialized Without Player Context\" might be disabled)."))
```

<a id="sym-182235"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitRunningState::FWidgetPreviewToolkitRunningState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 225 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitRunningState::FWidgetPreviewToolkitRunningState()
```

AST · строки 225–230

```
225 Инициализирует — : FWidgetPreviewToolkitStateBase(TEXT("Running"))
227 Записывает в StatusMessage значение FTokenizedMessage::Create(EMessageSeverity::Info, LOCTEXT("WidgetPreviewToolkitRunningState_Message", "The preview is running!"))
228 Записывает в bCanTick значение true
229 Записывает в bShouldOverlayMessage значение false
```

<a id="sym-182236"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::FWidgetPreviewToolkit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 232 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::FWidgetPreviewToolkit(UWidgetPreviewEditor * InOwningEditor)
```

AST · строки 232–274

```
233 Инициализирует — : FBaseAssetToolkit(InOwningEditor) , Preview(InOwningEditor->GetObjectToEdit())
236 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout("WidgetPreviewEditor_Layout_v1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.85f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.85f) ->AddTab(ViewportTabID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) ->AddTab(MessageLogTabID, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->AddTab(DetailsTabID, ETabState::OpenedTab) ->AddTab(PreviewSceneSettingsTabID, ETabState::OpenedTab) ->SetForegroundTab(DetailsTabID) ) ) )
```

<a id="sym-182237"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::~FWidgetPreviewToolkit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 276 · function

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::~FWidgetPreviewToolkit()
```

AST · строки 276–296

```
278 Если (GEditor)
280   Вызывает GEditor->OnBlueprintPreCompile().Remove(OnBlueprintPrecompileHandle)
283 Если (Preview)
285   Вызывает Preview->ClearWidgetInstance()
286   Вызывает Preview->OnWidgetChanged().Remove(OnWidgetChangedHandle)
290 Вызывает SetState(&PausedState)
292 Если (FSlateApplication::IsInitialized())
294   Вызывает FSlateApplication::Get().OnFocusChanging().Remove(OnFocusChangingHandle)
```

<a id="sym-182238"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::CreateWidgets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 298 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::CreateWidgets()
```

AST · строки 298–323

```
300 Вызывает FBaseAssetToolkit::CreateWidgets()
302 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
303 Записывает в MessageLogListing значение MessageLogModule.GetLogListing(MessageLogName)
304 Записывает в MessageLogWidget значение MessageLogModule.CreateLogListingWidget(MessageLogListing.ToSharedRef())
306 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
308 Объявляет — const TSharedRef<FWidgetPreviewToolkit>& Self = SharedThis(this);
309 Записывает в PreviewScene значение MakeShared<FWidgetPreviewScene>(Self)
311 Объявляет — TArray<FAdvancedPreviewSceneModule::FDetailDelegates> Delegates;
312 Вызывает Delegates.Add({ OnPreviewSceneChangedDelegate })
313 Записывает в PreviewSettingsWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget( PreviewScene->GetPreviewScene(), nullptr, TArray<FAdvancedPreviewSceneModule::FDetailCustomizationInfo>(), TArray<FAdvancedPreviewSceneModule::FPropertyTypeCustomizationInfo>(), Delegates)
319 Если (Preview)
321   Вызывает Preview->GetOrCreateWidgetInstance(GetPreviewWorld(), true)
```

<a id="sym-182239"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::RegisterToolbar

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 325 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::RegisterToolbar()
```

AST · строки 325–355

```
327 Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
329 Объявляет — FName ParentName;
330 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
331 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
332 Объявляет — UToolMenu* ToolbarMenu = ToolMenus->ExtendMenu(MenuName);
333 Если (!ToolMenus->IsMenuRegistered(MenuName))
335   Записывает в ToolbarMenu значение ToolMenus->RegisterMenu(MenuName, ParentName, EMultiBoxType::ToolBar)
338 Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
339 Объявляет — const FWidgetPreviewCommands& Commands = FWidgetPreviewCommands::Get();
343 Объявляет — FToolMenuSection& PreviewSection = ToolbarMenu->FindOrAddSection( "Preview", {}, InsertAfterAssetSection);
348 Вызывает PreviewSection.AddEntry( FToolMenuEntry::InitToolBarButton( Commands.ResetPreview, FText::GetEmpty(), {}, FSlateIcon(FWidgetPreviewStyle::Get().GetStyleSetName(), "WidgetPreview.Reset")))
```

<a id="sym-182240"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::RegisterTabSpawners

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 357 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 357–384

```
359 Вызывает FBaseAssetToolkit::RegisterTabSpawners(InTabManager)
361 Вызывает ensure(AssetEditorTabsCategory.IsValid())
363 Объявляет — const TSharedRef<FWorkspaceItem> AssetEditorTabsCategoryRef = AssetEditorTabsCategory.ToSharedRef();
365 Вызывает InTabManager->RegisterTabSpawner( PreviewSceneSettingsTabID, FOnSpawnTab::CreateSP(this, &FWidgetPreviewToolkit::SpawnTab_PreviewSceneSettings)) .SetDisplayName(LOCTEXT("PreviewSceneTab", "Preview Scene Settings")) .SetGroup(AssetEditorTabsCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Disabled)
373 Вызывает InTabManager->RegisterTabSpawner( MessageLogTabID, FOnSpawnTab::CreateSP(this, &FWidgetPreviewToolkit::SpawnTab_MessageLog)) .SetDisplayName(LOCTEXT("MessageLogTab", "Message Log")) .SetGroup(AssetEditorTabsCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "MessageLog.TabIcon"))
380 Объявляет — const TSharedRef<IWidgetPreviewToolkit> ToolkitRef = SharedThis(this);
382 Объявляет — IUMGWidgetPreviewModule& UMGWidgetPreviewModule = FModuleManager::LoadModuleChecked<IUMGWidgetPreviewModule>("UMGWidgetPreview");
383 Вызывает UMGWidgetPreviewModule.OnRegisterTabsForEditor().Broadcast(ToolkitRef, InTabManager)
```

<a id="sym-182241"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::UnregisterTabSpawners

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 386 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 386–392

```
388 Вызывает FBaseAssetToolkit::UnregisterTabSpawners(InTabManager)
390 Вызывает InTabManager->UnregisterTabSpawner(PreviewSceneSettingsTabID)
391 Вызывает InTabManager->UnregisterTabSpawner(MessageLogTabID)
```

<a id="sym-182242"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::PostInitAssetEditor

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 394 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::PostInitAssetEditor()
```

AST · строки 394–418

```
396 Если (GEditor)
398   Записывает в OnBlueprintPrecompileHandle значение GEditor->OnBlueprintPreCompile().AddRaw(this, &FWidgetPreviewToolkit::OnBlueprintPrecompile)
401 Записывает в OnWidgetChangedHandle значение Preview->OnWidgetChanged().AddSP(this, &FWidgetPreviewToolkit::OnWidgetChanged)
403 Если (FSlateApplication::IsInitialized())
405   Записывает в OnFocusChangingHandle значение FSlateApplication::Get().OnFocusChanging().AddSP(this, &FWidgetPreviewToolkit::OnFocusChanging)
410 Объявляет — const FWidgetPreviewCommands& Commands = FWidgetPreviewCommands::Get();
412 Вызывает ToolkitCommands->MapAction( Commands.ResetPreview, FExecuteAction::CreateSP(this, &FWidgetPreviewToolkit::ResetPreview))
417 Вызывает ResolveState()
```

<a id="sym-182243"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::CanSaveAsset

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 420 · function

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::CanSaveAsset() const
```

Возвращает результат IsSaveAssetVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–424

```
423 Возвращает IsSaveAssetVisible()
```

<a id="sym-182244"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SaveAsset_Execute

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 426 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SaveAsset_Execute()
```

AST · строки 426–471

```
428 Объявляет — TArray<UObject*> ObjectsToSave;
429 Вызывает GetSaveableObjects(ObjectsToSave)
431 Если (ObjectsToSave.Num() == 0)
433   Завершает вызов без значения
437 Перебор — for (UObject* Object : ObjectsToSave)
439   Объявляет — UPackage* Package = Object->GetPackage();
440   Если (!Package || Package == GetTransientPackage())
443     Вызывает SaveAssetAs_Execute()
444     Завершает вызов без значения
448 Объявляет — TArray<UObject*> SavedObjects;
449 Вызывает SavedObjects.Reserve(ObjectsToSave.Num())
451 Объявляет — TArray<UPackage*> PackagesToSave;
453 Перебор — for (UObject* Object : ObjectsToSave)
455   Если (Object == nullptr)
458     Вызывает UE_LOGF(LogWidgetPreview, Log, "Invalid preview to save: %ls", (Object != nullptr) ? *Object->GetFullName() : TEXT("Null Object"))
460   Иначе
462     Вызывает PackagesToSave.Add(Object->GetOutermost())
463     Вызывает SavedObjects.Add(Object)
467 Объявляет — constexpr bool bPromptToSave = false;
468 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirtyOnAssetSave, bPromptToSave)
470 Вызывает OnAssetsSaved(SavedObjects)
```

<a id="sym-182245"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::IsSaveAssetAsVisible

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 473 · function

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::IsSaveAssetAsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 473–478

```
477 Возвращает true
```

<a id="sym-182246"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SaveAssetAs_Execute

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 480 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SaveAssetAs_Execute()
```

AST · строки 480–557

```
482 Объявляет — TSharedPtr<IToolkitHost> MyToolkitHost = ToolkitHost.Pin();
483 Если (!MyToolkitHost.IsValid())
485   Завершает вызов без значения
488 Объявляет — TArray<UObject*> ObjectsToSave;
489 Вызывает GetSaveableObjects(ObjectsToSave)
491 Если (ObjectsToSave.Num() == 0)
493   Завершает вызов без значения
496 Объявляет — TArray<UObject*> ObjectsToSaveWithoutPackage;
497 Вызывает ObjectsToSaveWithoutPackage.Reserve(ObjectsToSave.Num())
500 Перебор — for (UObject* Object : ObjectsToSave)
502   Объявляет — UPackage* Package = Object->GetPackage();
503   Если (!Package || Package == GetTransientPackage())
505     Вызывает Object->SetFlags(Object->GetFlags() | RF_Transient)
506     Вызывает ObjectsToSaveWithoutPackage.Emplace(Object)
510 Объявляет — TArray<UObject*> SavedObjects;
511 Вызывает FEditorFileUtils::SaveAssetsAs(ObjectsToSave, SavedObjects)
513 Если (SavedObjects.Num() == 0)
516   Перебор — for (UObject* Object : ObjectsToSaveWithoutPackage)
518     Вызывает Object->ClearFlags(EObjectFlags::RF_Transient)
521   Завершает вызов без значения
525 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
527 Объявляет — TArray<UObject*> ObjectsBeingEdited = GetEditingObjects();
530 Объявляет — TArray<UObject*> ObjectsToReopen;
531 Перебор — for (UObject* Object : ObjectsBeingEdited)
533   Если (Object->IsAsset() && !ObjectsToSave.Contains(Object))
535     Вызывает ObjectsToReopen.Add(Object)
539 Перебор — for (UObject* Object : SavedObjects)
541   Если (ShouldReopenEditorForSavedAsset(Object))
543     Вызывает ObjectsToReopen.AddUnique(Object)
547 Перебор — for (UObject* Object : ObjectsBeingEdited)
549   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(Object)
550   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->NotifyAssetClosed(Object, this)
553 Вызывает AssetEditorSubsystem->OpenEditorForAssets_Advanced(ObjectsToReopen, ToolkitMode, MyToolkitHost.ToSharedRef())
556 Вызывает OnAssetsSavedAs(SavedObjects)
```

<a id="sym-182247"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetSaveableObjects

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 559 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

AST · строки 559–569

```
561 Вызывает FBaseAssetToolkit::GetSaveableObjects(OutObjects)
563 Объявляет — TArray<UObject*> ObjectsBeingEdited = GetEditingObjects();
564 Перебор — for (UObject* Object : ObjectsBeingEdited)
567   Вызывает OutObjects.Add(Object)
```

<a id="sym-182248"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetToolkitName

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 571 · function

```
FText UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetToolkitName() const
```

AST · строки 571–583

```
573 Объявляет — const TArray<UObject*>* Objects = GetObjectsCurrentlyBeingEdited();
576 Если (Objects->Num() == 1)
578   Возвращает FText::Format(LOCTEXT("WidgetPreviewTabNameWithObject", "Widget Preview: {0}"), GetLabelForObject((*Objects)[0]))
582 Возвращает LOCTEXT("WidgetPreviewTabNameWithObjects", "Widget Preview: (Multiple)")
```

<a id="sym-182249"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetToolkitFName

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 585 · function

```
FName UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetToolkitFName() const
```

AST · строки 585–588

```
587 Возвращает FName(FString::Printf(TEXT("WidgetPreview%p"), this))
```

<a id="sym-182250"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetBaseToolkitName

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 590 · function

```
FText UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "WidgetPreviewToolkitName", "Widget Preview". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает LOCTEXT("WidgetPreviewToolkitName", "Widget Preview")
```

<a id="sym-182251"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetWorldCentricTabPrefix

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 595 · function

```
FString UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 595–598

```
597 Возвращает LOCTEXT("WorldCentricTabPrefix", "WidgetPreview").ToString()
```

<a id="sym-182252"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetWorldCentricTabColorScale

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 600 · function

```
FLinearColor UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-182253"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::AddReferencedObjects

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 605 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Preview. Сам вызов записан как отдельная инструкция.

AST · строки 605–608

```
607 Вызывает Collector.AddReferencedObject(Preview)
```

<a id="sym-182254"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetReferencerName

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 610 · function

```
FString UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FWidgetPreviewToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает TEXT("FWidgetPreviewToolkit")
```

<a id="sym-182255"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetLayoutExtender

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 615 · function

```
TSharedPtr<FLayoutExtender> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetLayoutExtender() const
```

AST · строки 615–618

```
617 Возвращает LayoutExtender
```

<a id="sym-182256"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnSelectedObjectsChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 620 · function

```
IWidgetPreviewToolkit::FOnSelectedObjectsChanged & UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnSelectedObjectsChanged()
```

Границы Ctags · строки 620–623

```
622 Возвращает SelectedObjectsChangedDelegate
```

<a id="sym-182257"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetSelectedObjects

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 625 · function

```
TConstArrayView<TWeakObjectPtr<UObject>> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetSelectedObjects() const
```

AST · строки 625–628

```
627 Возвращает SelectedObjects
```

<a id="sym-182258"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SetSelectedObjects

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 630 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SetSelectedObjects(const TArray<TWeakObjectPtr<UObject>> & InObjects)
```

AST · строки 630–645

```
632 Если (InObjects.IsEmpty())
634   Записывает в SelectedObjects значение { Preview }
636 Иначе
638   Записывает в SelectedObjects значение InObjects
641 Если (SelectedObjectsChangedDelegate.IsBound())
643   Вызывает SelectedObjectsChangedDelegate.Broadcast(SelectedObjects)
```

<a id="sym-182259"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 647 · function

```
UWidgetPreview * UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreview() const
```

AST · строки 647–650

```
649 Возвращает Preview
```

<a id="sym-182260"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 652 · function

```
FWidgetPreviewToolkitStateBase * UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetState() const
```

AST · строки 652–655

```
654 Возвращает CurrentState
```

<a id="sym-182261"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnStateChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 657 · function

```
FWidgetPreviewToolkit::FOnStateChanged & UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnStateChanged()
```

Границы Ctags · строки 657–660

```
659 Возвращает OnStateChangedDelegate
```

<a id="sym-182262"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnMessageChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 662 · function

```
FSimpleMulticastDelegate & UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnMessageChanged()
```

Границы Ctags · строки 662–665

```
664 Возвращает OnMessageChangedDelegate
```

<a id="sym-182263"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreviewWorld

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 667 · function

```
UWorld * UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreviewWorld()
```

AST · строки 667–675

```
669 Если (TSharedPtr<FWidgetPreviewScene> PreviewScenePtr = GetPreviewScene())
671   Возвращает PreviewScenePtr->GetWorld()
674 Возвращает nullptr
```

<a id="sym-182264"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreviewScene

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 677 · function

```
TSharedPtr<FWidgetPreviewScene> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreviewScene()
```

AST · строки 677–686

```
679 Если (!PreviewScene.IsValid())
681   Объявляет — const TSharedRef<FWidgetPreviewToolkit>& Self = SharedThis(this);
682   Записывает в PreviewScene значение MakeShared<FWidgetPreviewScene>(Self)
685 Возвращает PreviewScene
```

<a id="sym-182265"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ShouldUpdate

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 688 · function

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ShouldUpdate() const
```

AST · строки 688–696

```
690 Если (CurrentState)
692   Возвращает CurrentState->CanTick()
695 Возвращает bIsFocused
```

<a id="sym-182266"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnBlueprintPrecompile

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 698 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnBlueprintPrecompile(UBlueprint * InBlueprint)
```

AST · строки 698–711

```
700 Если (Preview)
702   Если (const UUserWidget* WidgetCDO = Preview->GetWidgetCDO())
704     Если (InBlueprint && InBlueprint->GeneratedClass && WidgetCDO->IsA(InBlueprint->GeneratedClass))
707       Вызывает Preview->ClearWidgetInstance()
```

<a id="sym-182267"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnWidgetChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 713 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnWidgetChanged(const EWidgetPreviewWidgetChangeType InChangeType)
```

Передаёт управление ResolveState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 713–716

```
715 Вызывает ResolveState()
```

<a id="sym-182268"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnFocusChanging

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 718 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnFocusChanging(const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldWidgetPath,const TSharedPtr<SWidget> & InOldWidget,const FWidgetPath & InNewWidgetPath,const TSharedPtr<SWidget> & InNewWidget)
```

AST · строки 718–740

```
723 Если (IsHosted())
725   Объявляет — const SWidget* ToolkitParentWidget = GetToolkitHost()->GetParentWidget().ToSharedPtr().Get();
726   Объявляет — const bool bToolkitInNewWidgetPath = InNewWidgetPath.ContainsWidget(ToolkitParentWidget);
727   Если (bIsFocused && !bToolkitInNewWidgetPath)
730     Записывает в bIsFocused значение false
731     Вызывает ResolveState()
733   Иначе
733     Если (!bIsFocused && bToolkitInNewWidgetPath)
736       Записывает в bIsFocused значение true
737       Вызывает ResolveState()
```

<a id="sym-182269"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SetState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 742 · function

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SetState(FWidgetPreviewToolkitStateBase * InNewState)
```

AST · строки 742–766

```
744 Объявляет — FWidgetPreviewToolkitStateBase* OldState = CurrentState;
745 Объявляет — FWidgetPreviewToolkitStateBase* NewState = InNewState;
747 Если (OldState == NewState)
749   Возвращает false
752 Если (OldState)
754   Вызывает OldState->OnExit(NewState)
757 Если (NewState)
759   Вызывает NewState->OnEnter(OldState)
762 Записывает в CurrentState значение NewState
763 Вызывает OnStateChanged().Broadcast(OldState, NewState)
765 Возвращает true
```

<a id="sym-182270"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ResolveState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 768 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ResolveState()
```

AST · строки 768–800

```
770 Объявляет — FWidgetPreviewToolkitStateBase* NewState = nullptr;
771 Объявляет — bool bForceMessageUpdate = false;
773 Если (!bIsFocused)
775   Записывает в NewState значение &BackgroundState
777 Иначе
779   Объявляет — TArray<const UUserWidget*> FailedWidgets;
780   Если (!GetPreview()->CanCallInitializedWithoutPlayerContext(true, FailedWidgets))
782     Вызывает UnsupportedWidgetState.SetUnsupportedWidgets(FailedWidgets)
783     Записывает в NewState значение &UnsupportedWidgetState
784     Записывает в bForceMessageUpdate значение true
788   Если (NewState == nullptr)
790     Записывает в NewState значение &RunningState
794 Объявляет — const bool bStateChanged = SetState(NewState);
796 Если (!bStateChanged && bForceMessageUpdate)
798   Вызывает OnMessageChanged().Broadcast()
```

<a id="sym-182271"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ResetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 802 · function

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ResetPreview()
```

AST · строки 802–809

```
804 Если (Preview)
807   Вызывает Preview->GetOrCreateWidgetInstance(GetPreviewWorld(), true)
```

<a id="sym-182272"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_Viewport

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 811 · function

```
TSharedRef<SDockTab> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 811–851

```
813 Вызывает check(Args.GetTabId() == ViewportTabID)
815 Объявляет — FAssetEditorViewportConstructionArgs ViewportArgs;
816 Записывает в ViewportArgs.ViewportType значение LVT_Perspective
817 Записывает в ViewportArgs.bRealtime значение true
819 Объявляет — const TSharedRef<FWidgetPreviewToolkit>& Self = SharedThis(this);
820 Объявляет — TSharedRef<SEditorViewport> ViewportWidget = SNew(SWidgetPreviewViewport, Self);
822 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab);
824 Вызывает DockTab ->SetContent( SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ ViewportWidget ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SWidgetPreview, Self) .IsEnabled(this, &FWidgetPreviewToolkit::ShouldUpdate) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SWidgetPreviewStatus, Self) ] )
850 Возвращает DockTab
```

<a id="sym-182273"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_Details

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 853 · function

```
TSharedRef<SDockTab> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 853–863

```
855 Вызывает check(Args.GetTabId() == DetailsTabID)
857 Объявляет — const TSharedRef<FWidgetPreviewToolkit>& Self = SharedThis(this);
859 Возвращает SNew(SDockTab) [ SNew(SWidgetPreviewDetails, Self) ]
```

<a id="sym-182274"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_PreviewSceneSettings

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 865 · function

```
TSharedRef<SDockTab> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_PreviewSceneSettings(const FSpawnTabArgs & Args)
```

AST · строки 865–874

```
867 Вызывает check(Args.GetTabId().TabType == PreviewSceneSettingsTabID)
869 Возвращает SNew(SDockTab) .Label( LOCTEXT("StaticMeshPreviewScene_TabTitle", "Preview Scene Settings") ) [ PreviewSettingsWidget.IsValid() ? PreviewSettingsWidget.ToSharedRef() : SNullWidget::NullWidget ]
```

<a id="sym-182275"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_MessageLog

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.cpp, строка 876 · function

```
TSharedRef<SDockTab> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_MessageLog(const FSpawnTabArgs & Args)
```

AST · строки 876–883

```
878 Вызывает check(Args.GetTabId().TabType == MessageLogTabID)
879 Возвращает SNew(SDockTab) [ MessageLogWidget.ToSharedRef() ]
```

<a id="sym-182276"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::GetApplicability

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 25 · prototype

```
EFixApplicability UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::GetApplicability(int32 FixIndex) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182213)

<a id="sym-182277"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::ApplyFix

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 26 · prototype

```
FFixResult UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::ApplyFix(int32 FixIndex)
```

[Разбор связанной реализации](symbols-0183.md#sym-182214)

<a id="sym-182278"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::Create

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 30 · prototype

```
TSharedRef<FWidgetPreviewabilityFixer> UE::UMGWidgetPreview::Private::FWidgetPreviewabilityFixer::Create(const UUserWidget * InUserWidget)
```

[Разбор связанной реализации](symbols-0183.md#sym-182215)

<a id="sym-182279"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::FWidgetPreviewScene

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 40 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewScene::FWidgetPreviewScene(const TSharedRef<FWidgetPreviewToolkit> & InPreviewToolkit)
```

[Разбор связанной реализации](symbols-0183.md#sym-182216)

<a id="sym-182280"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::~FWidgetPreviewScene

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 41 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewScene::~FWidgetPreviewScene()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182281"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::Tick

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 44 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewScene::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0183.md#sym-182217)

Комментарий исходника

```
~ Begin FTickableEditorObject
```

<a id="sym-182282"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetTickableTickType

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 45 · prototype

```
ETickableTickType UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182218)

<a id="sym-182283"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetStatId

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 46 · prototype

```
TStatId UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetStatId() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182219)

<a id="sym-182284"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetWorld

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 50 · prototype

```
UWorld * UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetWorld() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182220)

<a id="sym-182285"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetPreviewScene

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 52 · prototype

```
TSharedRef<FAdvancedPreviewScene> UE::UMGWidgetPreview::Private::FWidgetPreviewScene::GetPreviewScene() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182221)

<a id="sym-182286"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::FWidgetPreviewToolkitStateBase

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 61 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::FWidgetPreviewToolkitStateBase(const FName & Id)
```

[Разбор связанной реализации](symbols-0183.md#sym-182222)

<a id="sym-182287"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::~FWidgetPreviewToolkitStateBase

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 63 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::~FWidgetPreviewToolkitStateBase()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182288"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::GetId

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 65 · prototype

```
FName UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::GetId() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182223)

<a id="sym-182289"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::GetStatusMessage

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 66 · prototype

```
const TSharedPtr<FTokenizedMessage> & UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::GetStatusMessage() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182224)

<a id="sym-182290"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::CanTick

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 67 · prototype

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::CanTick() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182225)

<a id="sym-182291"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::ShouldOverlayStatusMessage

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 68 · prototype

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::ShouldOverlayStatusMessage() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182226)

<a id="sym-182292"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::OnEnter

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 70 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::OnEnter(const FWidgetPreviewToolkitStateBase * InFromState)
```

[Разбор связанной реализации](symbols-0183.md#sym-182227)

<a id="sym-182293"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::OnExit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 71 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitStateBase::OnExit(const FWidgetPreviewToolkitStateBase * InToState)
```

[Разбор связанной реализации](symbols-0183.md#sym-182228)

<a id="sym-182294"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitPausedState::FWidgetPreviewToolkitPausedState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 82 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitPausedState::FWidgetPreviewToolkitPausedState()
```

[Разбор связанной реализации](symbols-0183.md#sym-182229)

<a id="sym-182295"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitBackgroundState::FWidgetPreviewToolkitBackgroundState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 87 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitBackgroundState::FWidgetPreviewToolkitBackgroundState()
```

[Разбор связанной реализации](symbols-0183.md#sym-182230)

<a id="sym-182296"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::FWidgetPreviewToolkitUnsupportedWidgetState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 92 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::FWidgetPreviewToolkitUnsupportedWidgetState()
```

[Разбор связанной реализации](symbols-0183.md#sym-182231)

<a id="sym-182297"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::SetUnsupportedWidgets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 94 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::SetUnsupportedWidgets(const TArray<const UUserWidget * > & InWidgets)
```

[Разбор связанной реализации](symbols-0183.md#sym-182232)

<a id="sym-182298"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::ResetStatusMessage

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 97 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitUnsupportedWidgetState::ResetStatusMessage()
```

[Разбор связанной реализации](symbols-0183.md#sym-182234)

<a id="sym-182299"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitRunningState::FWidgetPreviewToolkitRunningState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 105 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkitRunningState::FWidgetPreviewToolkitRunningState()
```

[Разбор связанной реализации](symbols-0183.md#sym-182235)

<a id="sym-182300"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::FWidgetPreviewToolkit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 114 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::FWidgetPreviewToolkit(UWidgetPreviewEditor * InOwningEditor)
```

[Разбор связанной реализации](symbols-0183.md#sym-182236)

<a id="sym-182301"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::CreateWidgets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 118 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0183.md#sym-182238)

Комментарий исходника

```
~ Begin FBaseAssetToolkit
```

<a id="sym-182302"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::RegisterToolbar

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 119 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0183.md#sym-182239)

<a id="sym-182303"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::RegisterTabSpawners

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 123 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0183.md#sym-182240)

Комментарий исходника

```
~ Begin FAssetEditorToolkit
```

<a id="sym-182304"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::UnregisterTabSpawners

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 124 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0183.md#sym-182241)

<a id="sym-182305"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::PostInitAssetEditor

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 125 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0183.md#sym-182242)

<a id="sym-182306"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::CanSaveAsset

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 126 · prototype

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::CanSaveAsset() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182243)

<a id="sym-182307"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SaveAsset_Execute

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 127 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0183.md#sym-182244)

<a id="sym-182308"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::IsSaveAssetAsVisible

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 128 · prototype

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::IsSaveAssetAsVisible() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182245)

<a id="sym-182309"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SaveAssetAs_Execute

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 129 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SaveAssetAs_Execute()
```

[Разбор связанной реализации](symbols-0183.md#sym-182246)

<a id="sym-182310"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetSaveableObjects

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 130 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182247)

<a id="sym-182311"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetToolkitName

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 134 · prototype

```
FText UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182248)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-182312"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetToolkitFName

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 135 · prototype

```
FName UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182249)

<a id="sym-182313"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetBaseToolkitName

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 136 · prototype

```
FText UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182250)

<a id="sym-182314"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetWorldCentricTabPrefix

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 137 · prototype

```
FString UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182251)

<a id="sym-182315"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetWorldCentricTabColorScale

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 138 · prototype

```
FLinearColor UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182252)

<a id="sym-182316"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::AddReferencedObjects

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 142 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0183.md#sym-182253)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-182317"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetReferencerName

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 143 · prototype

```
FString UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182254)

<a id="sym-182318"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetLayoutExtender

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 147 · prototype

```
TSharedPtr<FLayoutExtender> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetLayoutExtender() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182255)

Комментарий исходника

```
~ Begin IWidgetPreviewToolkit
```

<a id="sym-182319"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnSelectedObjectsChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 148 · prototype

```
FOnSelectedObjectsChanged & UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnSelectedObjectsChanged()
```

[Разбор связанной реализации](symbols-0183.md#sym-182256)

<a id="sym-182320"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetSelectedObjects

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 149 · prototype

```
TConstArrayView<TWeakObjectPtr<UObject>> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182257)

<a id="sym-182321"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SetSelectedObjects

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 150 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SetSelectedObjects(const TArray<TWeakObjectPtr<UObject>> & InObjects)
```

[Разбор связанной реализации](symbols-0183.md#sym-182258)

<a id="sym-182322"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 151 · prototype

```
UWidgetPreview * UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreview() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182259)

<a id="sym-182323"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreviewWorld

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 152 · prototype

```
UWorld * UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreviewWorld()
```

[Разбор связанной реализации](symbols-0183.md#sym-182263)

<a id="sym-182324"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 155 · prototype

```
FWidgetPreviewToolkitStateBase * UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetState() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182260)

<a id="sym-182325"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnStateChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 158 · prototype

```
FOnStateChanged & UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnStateChanged()
```

[Разбор связанной реализации](symbols-0183.md#sym-182261)

<a id="sym-182326"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnMessageChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 159 · prototype

```
FSimpleMulticastDelegate & UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnMessageChanged()
```

[Разбор связанной реализации](symbols-0183.md#sym-182262)

<a id="sym-182327"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreviewScene

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 161 · prototype

```
TSharedPtr<FWidgetPreviewScene> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::GetPreviewScene()
```

[Разбор связанной реализации](symbols-0183.md#sym-182264)

<a id="sym-182328"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ShouldUpdate

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 168 · prototype

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ShouldUpdate() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182265)

<a id="sym-182329"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnBlueprintPrecompile

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 170 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnBlueprintPrecompile(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0183.md#sym-182266)

<a id="sym-182330"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnWidgetChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 172 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnWidgetChanged(const EWidgetPreviewWidgetChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0183.md#sym-182267)

<a id="sym-182331"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnFocusChanging

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 174 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::OnFocusChanging(const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldWidgetPath,const TSharedPtr<SWidget> & InOldWidget,const FWidgetPath & InNewWidgetPath,const TSharedPtr<SWidget> & InNewWidget)
```

[Разбор связанной реализации](symbols-0183.md#sym-182268)

<a id="sym-182332"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SetState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 180 · prototype

```
bool UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SetState(FWidgetPreviewToolkitStateBase * InNewState)
```

[Разбор связанной реализации](symbols-0183.md#sym-182269)

Комментарий исходника

```
If the given state is different to the current state, this will handle transitions and events. Returns true if the state changed.
```

<a id="sym-182333"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ResolveState

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 183 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ResolveState()
```

[Разбор связанной реализации](symbols-0183.md#sym-182270)

Комментарий исходника

```
Resolve and set the current state based on various conditions.
```

<a id="sym-182334"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ResetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 186 · prototype

```
void UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::ResetPreview()
```

[Разбор связанной реализации](symbols-0183.md#sym-182271)

Комментарий исходника

```
Resets to the default state.
```

<a id="sym-182335"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_Viewport

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 188 · prototype

```
TSharedRef<SDockTab> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0183.md#sym-182272)

<a id="sym-182336"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_Details

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 189 · prototype

```
TSharedRef<SDockTab> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0183.md#sym-182273)

<a id="sym-182337"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_PreviewSceneSettings

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 190 · prototype

```
TSharedRef<SDockTab> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_PreviewSceneSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0183.md#sym-182274)

<a id="sym-182338"></a>

## UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_MessageLog

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewToolkit.h, строка 191 · prototype

```
TSharedRef<SDockTab> UE::UMGWidgetPreview::Private::FWidgetPreviewToolkit::SpawnTab_MessageLog(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0183.md#sym-182275)

<a id="sym-182339"></a>

## UE::UMGWidgetPreview::Private::FWidgetTypeTuple::FWidgetTypeTuple

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewTypesPrivate.h, строка 13 · prototype

```
UE::UMGWidgetPreview::Private::FWidgetTypeTuple::FWidgetTypeTuple()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182340"></a>

## UE::UMGWidgetPreview::Private::FWidgetTypeTuple::FWidgetTypeTuple

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewTypesPrivate.h, строка 15 · function

```
UE::UMGWidgetPreview::Private::FWidgetTypeTuple::FWidgetTypeTuple(const UUserWidget * InUserWidgetCDO)
```

AST · строки 15–19

```
16 Инициализирует — : bIsValid(true)
18 Вызывает Set(InUserWidgetCDO)
```

<a id="sym-182341"></a>

## UE::UMGWidgetPreview::Private::FWidgetTypeTuple::Set

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewTypesPrivate.h, строка 22 · function

```
void UE::UMGWidgetPreview::Private::FWidgetTypeTuple::Set(const UUserWidget * InUserWidgetCDO)
```

AST · строки 22–29

```
24 Вызывает check(InUserWidgetCDO)
26 Записывает в ClassDefaultObject значение InUserWidgetCDO
27 Записывает в BlueprintGeneratedClass значение Cast<UWidgetBlueprintGeneratedClass>(ClassDefaultObject->GetClass())
28 Записывает в Blueprint значение Cast<UWidgetBlueprint>(BlueprintGeneratedClass->ClassGeneratedBy)
```

<a id="sym-182342"></a>

## UE::UMGWidgetPreview::Private::FWidgetTypeTuple::IsValid

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/WidgetPreviewTypesPrivate.h, строка 36 · function

```
bool UE::UMGWidgetPreview::Private::FWidgetTypeTuple::IsValid() const
```

AST · строки 36–39

```
38 Возвращает bIsValid && (ClassDefaultObject || Blueprint || BlueprintGeneratedClass)
```

<a id="sym-182343"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::Construct

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.cpp, строка 17 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreview::Construct(const FArguments & Args,const TSharedRef<FWidgetPreviewToolkit> & InToolkit)
```

AST · строки 17–61

```
19 Записывает в WeakToolkit значение InToolkit
21 Записывает в OnStateChangedHandle значение InToolkit->OnStateChanged().AddSP(this, &SWidgetPreview::OnStateChanged)
22 Записывает в OnWidgetChangedHandle значение InToolkit->GetPreview()->OnWidgetChanged().AddSP(this, &SWidgetPreview::OnWidgetChanged)
24 Записывает в CreatedSlateWidget значение SNullWidget::NullWidget
26 Записывает в ContainerWidget значение SNew(SBorder) [ GetCreatedSlateWidget() ]
31 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .Expose(OverlaySlot) [ SAssignNew(SizeBoxWidget, SBox) [ SAssignNew(RetainerWidget, SRetainerWidget) .RenderOnPhase(false) .RenderOnInvalidation(false) [ ContainerWidget.ToSharedRef() ] ] ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0.0f, 0.0f, 6.0f, 2.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Text(this, &SWidgetPreview::GetPreviewSizeText) .ColorAndOpacity(FSlateColor(FLinearColor(1, 1, 1, 0.25f))) ] ]
59 Вызывает OnWidgetChanged(EWidgetPreviewWidgetChangeType::Assignment)
```

<a id="sym-182344"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::~SWidgetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.cpp, строка 63 · function

```
UE::UMGWidgetPreview::Private::SWidgetPreview::~SWidgetPreview()
```

AST · строки 63–76

```
65 Вызывает ContainerWidget->ClearContent()
67 Если (const TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
69   Вызывает Toolkit->OnStateChanged().Remove(OnStateChangedHandle)
71   Если (UWidgetPreview* Preview = Toolkit->GetPreview())
73     Вызывает Preview->OnWidgetChanged().Remove(OnWidgetChangedHandle)
```

<a id="sym-182345"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::OnPaint

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.cpp, строка 78 · function

```
int32 UE::UMGWidgetPreview::Private::SWidgetPreview::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 78–106

```
87 Объявляет — const int32 Result = SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
96 Если (bClearWidgetOnNextPaint)
98   Объявляет — SWidgetPreview* MutableThis = const_cast<SWidgetPreview*>(this);
100   Записывает в MutableThis->CreatedSlateWidget значение SNullWidget::NullWidget
101   Вызывает ContainerWidget->SetContent(GetCreatedSlateWidget())
102   Записывает в MutableThis->bClearWidgetOnNextPaint значение false
105 Возвращает Result
```

<a id="sym-182346"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::OnStateChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.cpp, строка 108 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreview::OnStateChanged(FWidgetPreviewToolkitStateBase * InOldState,FWidgetPreviewToolkitStateBase * InNewState)
```

AST · строки 108–120

```
110 Объявляет — const bool bShouldUseLiveWidget = InNewState->CanTick();
111 Записывает в bIsRetainedRender значение !bShouldUseLiveWidget
112 Записывает в bClearWidgetOnNextPaint значение bIsRetainedRender
113 Вызывает RetainerWidget->RequestRender()
114 Вызывает RetainerWidget->SetRetainedRendering(bIsRetainedRender)
116 Если (bShouldUseLiveWidget)
118   Вызывает OnWidgetChanged(EWidgetPreviewWidgetChangeType::Assignment)
```

<a id="sym-182347"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::OnWidgetChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.cpp, строка 122 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreview::OnWidgetChanged(const EWidgetPreviewWidgetChangeType InChangeType)
```

AST · строки 122–193

```
125 Если (bIsRetainedRender)
127   Завершает вызов без значения
130 Если (InChangeType == EWidgetPreviewWidgetChangeType::Resized)
132   Если (const TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
134     Если (UWidgetPreview* Preview = Toolkit->GetPreview())
137       Записывает в bSizeOverridden значение Preview->GetbShouldOverrideWidgetSize()
138       Если (bSizeOverridden)
140         Записывает в CreatedWidgetPreviewSizeMode значение EDesignPreviewSizeMode::Custom
141         Записывает в CreatedWidgetPreviewCustomSize значение Preview->GetOverriddenWidgetSize()
143       Иначе
143         Если (!Preview->GetWidgetType().ObjectPath.IsNull())
145           Если (const UUserWidget* WidgetCDO = Preview->GetWidgetCDO())
147             Записывает в CreatedWidgetPreviewSizeMode значение WidgetCDO->DesignSizeMode
148             Записывает в CreatedWidgetPreviewCustomSize значение WidgetCDO->DesignTimeSize
151       Вызывает RebuildContainer()
155 Иначе
155   Если (InChangeType != EWidgetPreviewWidgetChangeType::Destroyed)
157     Если (const TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
159       Если (UWidgetPreview* Preview = Toolkit->GetPreview())
161         Объявляет — UWorld* World = GetWorld();
162         Объявляет — bool bHasValidWidget = true;
163         Если (const TSharedPtr<SWidget> PreviewSlateWidget = Preview->GetSlateWidgetInstance())
165           Записывает в CreatedSlateWidget значение PreviewSlateWidget
167         Иначе
167           Если (UUserWidget* PreviewWidget = Preview->GetOrCreateWidgetInstance(World))
169             Записывает в CreatedSlateWidget значение PreviewWidget->TakeWidget()
171           Иначе
173             Записывает в CreatedSlateWidget значение SNullWidget::NullWidget
174             Записывает в bHasValidWidget значение false
178         Записывает в bSizeOverridden значение Preview->GetbShouldOverrideWidgetSize()
179         Если (bHasValidWidget && !bSizeOverridden)
181           Если (const UUserWidget* WidgetCDO = Preview->GetWidgetCDO())
183             Записывает в CreatedWidgetPreviewSizeMode значение WidgetCDO->DesignSizeMode
184             Записывает в CreatedWidgetPreviewCustomSize значение WidgetCDO->DesignTimeSize
188         Вызывает RebuildContainer()
189         Вызывает ContainerWidget->SetContent(GetCreatedSlateWidget())
```

<a id="sym-182348"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::GetWorld

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.cpp, строка 195 · function

```
UWorld * UE::UMGWidgetPreview::Private::SWidgetPreview::GetWorld() const
```

AST · строки 195–203

```
197 Если (const TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
199   Возвращает Toolkit->GetPreviewWorld()
202 Возвращает nullptr
```

<a id="sym-182349"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::GetCreatedSlateWidget

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.cpp, строка 205 · function

```
TSharedRef<SWidget> UE::UMGWidgetPreview::Private::SWidgetPreview::GetCreatedSlateWidget() const
```

AST · строки 205–213

```
207 Если (TSharedPtr<SWidget> SlateWidget = CreatedSlateWidget.Pin())
209   Возвращает SlateWidget.ToSharedRef()
212 Возвращает SNullWidget::NullWidget
```

<a id="sym-182350"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::RebuildContainer

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.cpp, строка 215 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreview::RebuildContainer()
```

AST · строки 215–260

```
217 Выбор ветви — switch (CreatedWidgetPreviewSizeMode)
219   Ветка EDesignPreviewSizeMode::Custom
220   Ветка EDesignPreviewSizeMode::CustomOnScreen
222     Если (SizeBoxWidget.IsValid())
224       Вызывает SizeBoxWidget->SetWidthOverride(CreatedWidgetPreviewCustomSize.X)
225       Вызывает SizeBoxWidget->SetHeightOverride(CreatedWidgetPreviewCustomSize.Y)
227     Вызывает OverlaySlot->SetHorizontalAlignment(HAlign_Center)
228     Вызывает OverlaySlot->SetVerticalAlignment(VAlign_Center)
229     Выходит из ближайшего цикла или switch — break;
231   Ветка EDesignPreviewSizeMode::Desired
232   Ветка EDesignPreviewSizeMode::DesiredOnScreen
234     Если (SizeBoxWidget.IsValid())
236       Вызывает SizeBoxWidget->SetWidthOverride(FOptionalSize())
237       Вызывает SizeBoxWidget->SetHeightOverride(FOptionalSize())
239     Вызывает OverlaySlot->SetHorizontalAlignment(HAlign_Center)
240     Вызывает OverlaySlot->SetVerticalAlignment(VAlign_Center)
241     Выходит из ближайшего цикла или switch — break;
243   Ветка EDesignPreviewSizeMode::FillScreen
245     Если (SizeBoxWidget.IsValid())
247       Вызывает SizeBoxWidget->SetWidthOverride(FOptionalSize())
248       Вызывает SizeBoxWidget->SetHeightOverride(FOptionalSize())
250     Вызывает OverlaySlot->SetHorizontalAlignment(HAlign_Fill)
251     Вызывает OverlaySlot->SetVerticalAlignment(VAlign_Fill)
252     Выходит из ближайшего цикла или switch — break;
254   Ветка default
256     Вызывает checkf(false, TEXT("Invalid Widget Preview Size Mode"))
257     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-182351"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::GetPreviewSizeText

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.cpp, строка 262 · function

```
FText UE::UMGWidgetPreview::Private::SWidgetPreview::GetPreviewSizeText() const
```

AST · строки 262–304

```
266 Выбор ветви — switch (CreatedWidgetPreviewSizeMode)
268   Ветка EDesignPreviewSizeMode::Custom
269   Ветка EDesignPreviewSizeMode::CustomOnScreen
271     Объявляет — FNumberFormattingOptions Options = FNumberFormattingOptions::DefaultNoGrouping();
273     Если (bSizeOverridden)
275       Возвращает FText::Format(LOCTEXT("PreviewSizeTextOverriden", "Preview Size: Overriden ({0}, {1})"), FText::AsNumber(CreatedWidgetPreviewCustomSize.X, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(CreatedWidgetPreviewCustomSize.Y, &FNumberFormattingOptions::DefaultNoGrouping()))
279     Иначе
281       Возвращает FText::Format(LOCTEXT("PreviewSizeTextCustom", "Preview Size: Custom ({0}, {1})"), FText::AsNumber(CreatedWidgetPreviewCustomSize.X, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(CreatedWidgetPreviewCustomSize.Y, &FNumberFormattingOptions::DefaultNoGrouping()))
286   Ветка EDesignPreviewSizeMode::Desired
287   Ветка EDesignPreviewSizeMode::DesiredOnScreen
289     Возвращает FText(LOCTEXT("PreviewSizeTextDesired", "Preview Size: Desired"))
291   Ветка EDesignPreviewSizeMode::FillScreen
293     Возвращает FText(LOCTEXT("PreviewSizeTextFill", "Preview Size: Fill Screen"))
295   Ветка default
297     Вызывает checkf(false, TEXT("Invalid Widget Preview Size Mode"))
298     Выходит из ближайшего цикла или switch — break;
303 Возвращает FText()
```

<a id="sym-182352"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::SLATE_BEGIN_ARGS

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.h, строка 29 · function

```
UE::UMGWidgetPreview::Private::SWidgetPreview::SLATE_BEGIN_ARGS(SWidgetPreview)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-182353"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::SLATE_END_ARGS

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.h, строка 30 · prototype

```
UE::UMGWidgetPreview::Private::SWidgetPreview::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-182354"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::OnPaint

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.h, строка 36 · prototype

```
int32 UE::UMGWidgetPreview::Private::SWidgetPreview::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182345)

<a id="sym-182355"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::OnStateChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.h, строка 39 · prototype

```
void UE::UMGWidgetPreview::Private::SWidgetPreview::OnStateChanged(FWidgetPreviewToolkitStateBase * InOldState,FWidgetPreviewToolkitStateBase * InNewState)
```

[Разбор связанной реализации](symbols-0183.md#sym-182346)

<a id="sym-182356"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::OnWidgetChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.h, строка 40 · prototype

```
void UE::UMGWidgetPreview::Private::SWidgetPreview::OnWidgetChanged(const EWidgetPreviewWidgetChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0183.md#sym-182347)

<a id="sym-182357"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::GetWorld

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.h, строка 43 · prototype

```
UWorld * UE::UMGWidgetPreview::Private::SWidgetPreview::GetWorld() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182348)

Комментарий исходника

```
Convenience method to get world from the associated viewport.
```

<a id="sym-182358"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::GetCreatedSlateWidget

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.h, строка 45 · prototype

```
TSharedRef<SWidget> UE::UMGWidgetPreview::Private::SWidgetPreview::GetCreatedSlateWidget() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182349)

<a id="sym-182359"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::RebuildContainer

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.h, строка 47 · prototype

```
void UE::UMGWidgetPreview::Private::SWidgetPreview::RebuildContainer()
```

[Разбор связанной реализации](symbols-0183.md#sym-182350)

<a id="sym-182360"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreview::GetPreviewSizeText

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreview.h, строка 48 · prototype

```
FText UE::UMGWidgetPreview::Private::SWidgetPreview::GetPreviewSizeText() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182351)

<a id="sym-182361"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::Construct

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewDetails.cpp, строка 14 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::Construct(const FArguments & Args,const TSharedRef<FWidgetPreviewToolkit> & InToolkit)
```

AST · строки 14–39

```
16 Записывает в WeakToolkit значение InToolkit
18 Записывает в OnSelectedObjectsChangedHandle значение InToolkit->OnSelectedObjectsChanged().AddSP(this, &SWidgetPreviewDetails::OnSelectedObjectChanged)
20 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
22 Объявляет — FDetailsViewArgs DetailsViewArgs;
23 Записывает в DetailsViewArgs.bShowOptions значение false
24 Записывает в DetailsViewArgs.bAllowSearch значение true
25 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
26 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
27 Записывает в DetailsViewArgs.bLockable значение false
28 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
29 Записывает в DetailsViewArgs.NotifyHook значение this
31 Записывает в DetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
33 Вызывает OnSelectedObjectChanged({})
35 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-182362"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::~SWidgetPreviewDetails

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewDetails.cpp, строка 41 · function

```
UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::~SWidgetPreviewDetails()
```

AST · строки 41–47

```
43 Если (const TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
45   Вызывает Toolkit->OnSelectedObjectsChanged().Remove(OnSelectedObjectsChangedHandle)
```

<a id="sym-182363"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::OnSelectedObjectChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewDetails.cpp, строка 49 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::OnSelectedObjectChanged(const TConstArrayView<TWeakObjectPtr<UObject>> InSelectedObjects) const
```

AST · строки 49–82

```
51 Если (InSelectedObjects.IsEmpty())
53   Если (const TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
55     Если (UWidgetPreview* Preview = Toolkit->GetPreview())
57       Вызывает DetailsView->SetObject(Preview)
59     Иначе
61       Вызывает DetailsView->SetObject(nullptr)
65 Иначе
67   Объявляет — TArray<UObject*> SelectedObjects;
68   Вызывает Algo::TransformIf( InSelectedObjects, SelectedObjects, [](const TWeakObjectPtr<UObject>& InWeakObject) { return InWeakObject.IsValid(); }, [](const TWeakObjectPtr<UObject>& InWeakObject) { return InWeakObject.Get(); })
80   Вызывает DetailsView->SetObjects(SelectedObjects)
```

<a id="sym-182364"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::OnSelectedObjectChanged::__anon1ffd8ae80102

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewDetails.cpp, строка 72 · function

```
UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::OnSelectedObjectChanged::__anon1ffd8ae80102(const TWeakObjectPtr<UObject>& InWeakObject)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает InWeakObject.IsValid()
```

<a id="sym-182365"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::OnSelectedObjectChanged::__anon1ffd8ae80202

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewDetails.cpp, строка 76 · function

```
UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::OnSelectedObjectChanged::__anon1ffd8ae80202(const TWeakObjectPtr<UObject>& InWeakObject)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает InWeakObject.Get()
```

<a id="sym-182366"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::NotifyPostChange

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewDetails.cpp, строка 84 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

AST · строки 84–107

```
88 Цикл — for (int32 ObjectIdx = 0; ObjectIdx < PropertyChangedEvent.GetNumObjectsBeingEdited(); ++ObjectIdx)
90   Если (const UObject* Object = PropertyChangedEvent.GetObjectBeingEdited(ObjectIdx))
92     Если (PropertyThatChanged->GetActiveMemberNode())
94       Объявляет — const FProperty* Property = PropertyThatChanged->GetActiveMemberNode()->GetValue();
95       Если (Property && Object->GetClass()->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
97         Объявляет — TScriptInterface<INotifyFieldValueChanged> Interface = const_cast<UObject*>(Object);
98         Объявляет — UE::FieldNotification::FFieldId FieldId = Interface->GetFieldNotificationDescriptor().GetField(Object->GetClass(), Property->GetFName());
99         Если (FieldId.IsValid())
101           Вызывает Interface->BroadcastFieldValueChanged(FieldId)
```

<a id="sym-182367"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::SLATE_BEGIN_ARGS

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewDetails.h, строка 21 · function

```
UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::SLATE_BEGIN_ARGS(SWidgetPreviewDetails)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-182368"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::SLATE_END_ARGS

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewDetails.h, строка 22 · prototype

```
UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-182369"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::NotifyPostChange

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewDetails.h, строка 28 · prototype

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0183.md#sym-182366)

<a id="sym-182370"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::OnSelectedObjectChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewDetails.h, строка 31 · prototype

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewDetails::OnSelectedObjectChanged(const TConstArrayView<TWeakObjectPtr<UObject>> InSelectedObjects) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182363)

<a id="sym-182371"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::Construct

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 14 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::Construct(const FArguments & Args,const TSharedRef<FWidgetPreviewToolkit> & InToolkit)
```

AST · строки 14–51

```
16 Записывает в WeakToolkit значение InToolkit
18 Записывает в OnStateChangedHandle значение InToolkit->OnStateChanged().AddSP(this, &SWidgetPreviewStatus::OnStateChanged)
19 Записывает в OnMessageChangedHandle значение InToolkit->OnMessageChanged().AddSP(this, &SWidgetPreviewStatus::OnMessageChanged)
21 Записывает в MessageContainerWidget значение SNew(SBox)
22 Вызывает MessageContainerWidget->SetContent(MakeMessageWidget())
24 Операция — ChildSlot [ SNew(SBorder) .BorderImage(new FSlateRoundedBoxBrush(FStyleColors::Panel, 4.0f, FStyleColors::Hover, 1.0f)) .Visibility(this, &SWidgetPreviewStatus::GetStatusVisibility) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(20.0f, 20.0f, 12.0f, 20.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SImage) .Image(this, &SWidgetPreviewStatus::GetSeverityIconBrush) ] + SHorizontalBox::Slot() .Padding(0.0f, 20.0f, 8.0f, 20.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Center) .AutoWidth() [ MessageContainerWidget.ToSharedRef() ] ] ]
```

<a id="sym-182372"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::~SWidgetPreviewStatus

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 53 · function

```
UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::~SWidgetPreviewStatus()
```

AST · строки 53–60

```
55 Если (const TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
57   Вызывает Toolkit->OnStateChanged().Remove(OnStateChangedHandle)
58   Вызывает Toolkit->OnMessageChanged().Remove(OnMessageChangedHandle)
```

<a id="sym-182373"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::OnStateChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 62 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::OnStateChanged(FWidgetPreviewToolkitStateBase * InOldState,FWidgetPreviewToolkitStateBase * InNewState)
```

AST · строки 62–65

```
64 Вызывает MessageContainerWidget->SetContent(MakeMessageWidget())
```

<a id="sym-182374"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::OnMessageChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 67 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::OnMessageChanged()
```

AST · строки 67–70

```
69 Вызывает MessageContainerWidget->SetContent(MakeMessageWidget())
```

<a id="sym-182375"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::MakeMessageWidget

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 72 · function

```
TSharedRef<SWidget> UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::MakeMessageWidget()
```

AST · строки 72–140

```
74 Если (const TSharedPtr<FTokenizedMessage>& StatusMessage = GetStatusMessage())
76   Объявляет — TSharedRef<SVerticalBox> Container = SNew(SVerticalBox);
78   Объявляет — TSharedPtr<SHorizontalBox> RowContainer = nullptr;
79   Объявляет — float RowPadding = 0.0f;
81   Объявляет — const TArray<TSharedRef<IMessageToken>>& MessageTokens = StatusMessage->GetMessageTokens();
82   Перебор — for (TSharedRef<IMessageToken> MessageToken : MessageTokens)
84     Объявляет — const EMessageToken::Type TokenType = MessageToken->GetType();
85     Выбор ветви — switch (TokenType)
87       Ветка EMessageToken::Severity
89         Выходит из ближайшего цикла или switch — break;
91       Ветка EMessageToken::Fix
93         Объявляет — TSharedRef<FFixToken> FixToken = StaticCastSharedRef<FFixToken>(MessageToken);
95         Операция — RowContainer->AddSlot() .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("WidgetPreviewStatus_FixToken_Label", "Apply Fix")) .ToolTipText(LOCTEXT("WidgetPreviewStatus_FixToken_Tooltip", "Apply the suggested fix.")) .OnClicked(FOnClicked::CreateSPLambda( AsShared(), [this, FixToken] { FFixResult FixResult = FixToken->GetFixer()->ApplyFix(FixToken->GetFixIndex()); return FReply::Handled(); })) ]
110         Выходит из ближайшего цикла или switch — break;
112       Ветка default
113       Ветка EMessageToken::Text
116         Записывает в RowContainer значение SNew(SHorizontalBox)
117         Операция — Container->AddSlot() .AutoHeight() .Padding(0.0f, RowPadding, 0.0f, 0.0f) [ RowContainer.ToSharedRef() ]
123         Записывает в RowPadding значение 8.0f
125         Операция — RowContainer->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(MessageToken->ToText()) ]
132         Выходит из ближайшего цикла или switch — break;
136   Возвращает Container
139 Возвращает SNullWidget::NullWidget
```

<a id="sym-182376"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::MakeMessageWidget::__anon62aa91260102

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 104 · function

```
UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::MakeMessageWidget::__anon62aa91260102
```

Лямбда AST · строки 104–107

```
103 Захват лямбды — [this, FixToken]
105 Объявляет — FFixResult FixResult = FixToken->GetFixer()->ApplyFix(FixToken->GetFixIndex());
106 Возвращает FReply::Handled()
```

<a id="sym-182377"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetStatusMessage

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 142 · function

```
TSharedPtr<FTokenizedMessage> UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetStatusMessage() const
```

AST · строки 142–153

```
144 Если (const TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
146   Если (FWidgetPreviewToolkitStateBase* CurrentState = Toolkit->GetState())
148     Возвращает CurrentState->GetStatusMessage()
152 Возвращает nullptr
```

<a id="sym-182378"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetStatusVisibility

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 155 · function

```
EVisibility UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetStatusVisibility() const
```

AST · строки 155–166

```
157 Если (const TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
159   Если (FWidgetPreviewToolkitStateBase* CurrentState = Toolkit->GetState())
161     Возвращает CurrentState->ShouldOverlayStatusMessage() ? EVisibility::Visible : EVisibility::Collapsed
165 Возвращает EVisibility::Collapsed
```

<a id="sym-182379"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetSeverityIconBrush

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 168 · function

```
const FSlateBrush * UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetSeverityIconBrush() const
```

AST · строки 168–183

```
170 Выбор ветви — switch (GetSeverity())
172   Ветка EMessageSeverity::Error
173     Возвращает FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
175   Ветка EMessageSeverity::PerformanceWarning
176   Ветка EMessageSeverity::Warning
177     Возвращает FAppStyle::Get().GetBrush("Icons.WarningWithColor")
179   Ветка default
180   Ветка EMessageSeverity::Info
181     Возвращает FAppStyle::Get().GetBrush("Icons.InfoWithColor")
```

<a id="sym-182380"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetSeverity

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 185 · function

```
EMessageSeverity::Type UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetSeverity() const
```

AST · строки 185–193

```
187 Если (const TSharedPtr<FTokenizedMessage>& StatusMessage = GetStatusMessage())
189   Возвращает StatusMessage->GetSeverity()
192 Возвращает EMessageSeverity::Info
```

<a id="sym-182381"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetMessage

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.cpp, строка 195 · function

```
FText UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetMessage() const
```

AST · строки 195–203

```
197 Если (const TSharedPtr<FTokenizedMessage>& StatusMessage = GetStatusMessage())
199   Возвращает StatusMessage->ToText()
202 Возвращает FText::GetEmpty()
```

<a id="sym-182382"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::SLATE_BEGIN_ARGS

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.h, строка 20 · function

```
UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::SLATE_BEGIN_ARGS(SWidgetPreviewStatus)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-182383"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::SLATE_END_ARGS

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.h, строка 21 · prototype

```
UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-182384"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::OnStateChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.h, строка 28 · prototype

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::OnStateChanged(FWidgetPreviewToolkitStateBase * InOldState,FWidgetPreviewToolkitStateBase * InNewState)
```

[Разбор связанной реализации](symbols-0183.md#sym-182373)

<a id="sym-182385"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::OnMessageChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.h, строка 29 · prototype

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::OnMessageChanged()
```

[Разбор связанной реализации](symbols-0183.md#sym-182374)

<a id="sym-182386"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::MakeMessageWidget

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::MakeMessageWidget()
```

[Разбор связанной реализации](symbols-0183.md#sym-182375)

<a id="sym-182387"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetStatusMessage

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.h, строка 33 · prototype

```
TSharedPtr<FTokenizedMessage> UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetStatusMessage() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182377)

<a id="sym-182388"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetStatusVisibility

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.h, строка 35 · prototype

```
EVisibility UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetStatusVisibility() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182378)

<a id="sym-182389"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetSeverityIconBrush

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.h, строка 36 · prototype

```
const FSlateBrush * UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetSeverityIconBrush() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182379)

<a id="sym-182390"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetSeverity

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.h, строка 37 · prototype

```
EMessageSeverity::Type UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetSeverity() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182380)

<a id="sym-182391"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetMessage

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewStatus.h, строка 38 · prototype

```
FText UE::UMGWidgetPreview::Private::SWidgetPreviewStatus::GetMessage() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182381)

<a id="sym-182392"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::Construct

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewViewport.cpp, строка 9 · function

```
void UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::Construct(const FArguments & InArgs,const TSharedRef<FWidgetPreviewToolkit> & InToolkit)
```

AST · строки 9–16

```
11 Записывает в WeakToolkit значение InToolkit
13 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() .ViewportSize(InArgs._ViewportSize))
```

<a id="sym-182393"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::MakeEditorViewportClient

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewViewport.cpp, строка 18 · function

```
TSharedRef<FEditorViewportClient> UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::MakeEditorViewportClient()
```

AST · строки 18–43

```
20 Объявляет — FPreviewScene* PreviewScene = nullptr;
21 Если (TSharedPtr<FWidgetPreviewToolkit> Toolkit = WeakToolkit.Pin())
23   Записывает в PreviewScene значение &Toolkit->GetPreviewScene()->GetPreviewScene().Get()
26 Объявляет — TSharedRef<FEditorViewportClient> ViewportClient = MakeShared<FEditorViewportClient>(nullptr, PreviewScene);
27 Вызывает ViewportClient->SetViewLocation(FVector::ZeroVector)
28 Вызывает ViewportClient->SetViewRotation(FRotator(-25.0f, -135.0f, 0.0f))
29 Вызывает ViewportClient->SetViewLocationForOrbiting(FVector::ZeroVector, 500)
30 Записывает в ViewportClient->bSetListenerPosition значение false
31 Вызывает ViewportClient->EngineShowFlags.EnableAdvancedFeatures()
32 Вызывает ViewportClient->EngineShowFlags.SetGrid(true)
33 Вызывает ViewportClient->EngineShowFlags.SetLighting(true)
34 Вызывает ViewportClient->EngineShowFlags.SetIndirectLightingCache(true)
35 Вызывает ViewportClient->EngineShowFlags.SetPostProcessing(true)
38 Записывает в ViewportClient->ExposureSettings.bFixed значение true
40 Вызывает ViewportClient->Invalidate()
42 Возвращает ViewportClient
```

<a id="sym-182394"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::SLATE_BEGIN_ARGS

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewViewport.h, строка 15 · function

```
UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::SLATE_BEGIN_ARGS(SWidgetPreviewViewport)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-182395"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::SLATE_ATTRIBUTE

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewViewport.h, строка 16 · prototype

```
UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::SLATE_ATTRIBUTE(FVector2D,ViewportSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-182396"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::SLATE_END_ARGS

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewViewport.h, строка 17 · prototype

```
UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-182397"></a>

## UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::MakeEditorViewportClient

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Private/Widgets/SWidgetPreviewViewport.h, строка 22 · prototype

```
TSharedRef<FEditorViewportClient> UE::UMGWidgetPreview::Private::SWidgetPreviewViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0183.md#sym-182393)

<a id="sym-182398"></a>

## IUMGWidgetPreviewModule::DECLARE_EVENT_TwoParams

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/IUMGWidgetPreviewModule.h, строка 23 · prototype

```
IUMGWidgetPreviewModule::DECLARE_EVENT_TwoParams(IUMGWidgetPreviewModule,FOnRegisterTabs,const TSharedPtr<UE::UMGWidgetPreview::IWidgetPreviewToolkit> &,const TSharedRef<FTabManager> &)
```

Явное объявление · строки 23–23

```
Объявляет событие. Аргументы объявления — (IUMGWidgetPreviewModule,FOnRegisterTabs,const TSharedPtr<UE::UMGWidgetPreview::IWidgetPreviewToolkit> &,const TSharedRef<FTabManager> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-182399"></a>

## IUMGWidgetPreviewModule::OnRegisterTabsForEditor

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/IUMGWidgetPreviewModule.h, строка 24 · prototype

```
FOnRegisterTabs & IUMGWidgetPreviewModule::OnRegisterTabsForEditor()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-182400"></a>

## UE::UMGWidgetPreview::IWidgetPreviewToolkit::~IWidgetPreviewToolkit

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/IWidgetPreviewToolkit.h, строка 17 · prototype

```
UE::UMGWidgetPreview::IWidgetPreviewToolkit::~IWidgetPreviewToolkit()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182401"></a>

## UE::UMGWidgetPreview::IWidgetPreviewToolkit::GetLayoutExtender

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/IWidgetPreviewToolkit.h, строка 19 · prototype

```
TSharedPtr<FLayoutExtender> UE::UMGWidgetPreview::IWidgetPreviewToolkit::GetLayoutExtender() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-182402"></a>

## UE::UMGWidgetPreview::IWidgetPreviewToolkit::OnSelectedObjectsChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/IWidgetPreviewToolkit.h, строка 22 · prototype

```
FOnSelectedObjectsChanged & UE::UMGWidgetPreview::IWidgetPreviewToolkit::OnSelectedObjectsChanged()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-182403"></a>

## UE::UMGWidgetPreview::IWidgetPreviewToolkit::GetSelectedObjects

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/IWidgetPreviewToolkit.h, строка 25 · prototype

```
TConstArrayView<TWeakObjectPtr<UObject>> UE::UMGWidgetPreview::IWidgetPreviewToolkit::GetSelectedObjects() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-182404"></a>

## UE::UMGWidgetPreview::IWidgetPreviewToolkit::SetSelectedObjects

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/IWidgetPreviewToolkit.h, строка 28 · prototype

```
void UE::UMGWidgetPreview::IWidgetPreviewToolkit::SetSelectedObjects(const TArray<TWeakObjectPtr<UObject>> & InObjects)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-182405"></a>

## UE::UMGWidgetPreview::IWidgetPreviewToolkit::GetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/IWidgetPreviewToolkit.h, строка 30 · prototype

```
UWidgetPreview * UE::UMGWidgetPreview::IWidgetPreviewToolkit::GetPreview() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-182406"></a>

## UE::UMGWidgetPreview::IWidgetPreviewToolkit::GetPreviewWorld

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/IWidgetPreviewToolkit.h, строка 33 · prototype

```
UWorld * UE::UMGWidgetPreview::IWidgetPreviewToolkit::GetPreviewWorld()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-182407"></a>

## FPreviewableWidgetVariant::FPreviewableWidgetVariant

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 37 · prototype

```
FPreviewableWidgetVariant::FPreviewableWidgetVariant()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182408"></a>

## FPreviewableWidgetVariant::FPreviewableWidgetVariant

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 38 · prototype

```
UE_API FPreviewableWidgetVariant::FPreviewableWidgetVariant(const TSubclassOf<UUserWidget> & InWidgetType)
```

[Разбор связанной реализации](symbols-0183.md#sym-182145)

<a id="sym-182409"></a>

## FPreviewableWidgetVariant::FPreviewableWidgetVariant

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 39 · prototype

```
UE_API FPreviewableWidgetVariant::FPreviewableWidgetVariant(const UWidgetPreview * InWidgetPreview)
```

[Разбор связанной реализации](symbols-0183.md#sym-182146)

<a id="sym-182410"></a>

## FPreviewableWidgetVariant::UpdateCachedWidget

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 43 · prototype

```
UE_API void FPreviewableWidgetVariant::UpdateCachedWidget()
```

[Разбор связанной реализации](symbols-0183.md#sym-182147)

Комментарий исходника

```
Flushes cached widgets and re-resolves from the ObjectPath.
```

<a id="sym-182411"></a>

## FPreviewableWidgetVariant::AsUserWidgetCDO

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 46 · prototype

```
UE_API const UUserWidget * FPreviewableWidgetVariant::AsUserWidgetCDO() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182148)

Комментарий исходника

```
Returns the referenced Object as a UUserWidget (CDO). Returns nullptr if not found, or we couldn't find a nested UUserWidget (ie. inside a UWidgetPreview).
```

<a id="sym-182412"></a>

## FPreviewableWidgetVariant::AsWidgetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 49 · prototype

```
UE_API const UWidgetPreview * FPreviewableWidgetVariant::AsWidgetPreview() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182149)

Комментарий исходника

```
Returns the referenced Object as a UWidgetPreview. Returns nullptr if not found, or not a UWidgetPreview.
```

<a id="sym-182413"></a>

## operator ==

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 51 · function

```
bool operator ==(const FPreviewableWidgetVariant & Left,const FPreviewableWidgetVariant & Right)
```

Результат определяет оператор == для левого операнда Left.ObjectPath и правого операнда Right.ObjectPath.

AST · строки 51–54

```
53 Возвращает Left.ObjectPath == Right.ObjectPath
```

<a id="sym-182414"></a>

## operator !=

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 56 · function

```
bool operator !=(const FPreviewableWidgetVariant & Left,const FPreviewableWidgetVariant & Right)
```

AST · строки 56–59

```
58 Возвращает !(Left == Right)
```

<a id="sym-182415"></a>

## UWidgetPreview::UWidgetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 77 · prototype

```
UE_API UWidgetPreview::UWidgetPreview(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0183.md#sym-182150)

<a id="sym-182416"></a>

## UWidgetPreview::BeginDestroy

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 79 · prototype

```
UE_API void UWidgetPreview::BeginDestroy()
```

[Разбор связанной реализации](symbols-0183.md#sym-182159)

<a id="sym-182417"></a>

## UWidgetPreview::CanCallInitializedWithoutPlayerContext

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 82 · prototype

```
UE_API bool UWidgetPreview::CanCallInitializedWithoutPlayerContext(const bool bInRecursive,TArray<const UUserWidget * > & OutFailedWidgets)
```

[Разбор связанной реализации](symbols-0183.md#sym-182160)

Комментарий исходника

```
Convenience function to check that all utilized widgets have bCanCallInitializedWithoutPlayerContext set to true, and reports any that don't.
```

<a id="sym-182418"></a>

## UWidgetPreview::CanCallInitializedWithoutPlayerContextOnWidget

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 86 · prototype

```
UE_API bool UWidgetPreview::CanCallInitializedWithoutPlayerContextOnWidget(const UUserWidget * InUserWidget,const bool bInRecursive,TArray<const UUserWidget * > & OutFailedWidgets)
```

[Разбор связанной реализации](symbols-0183.md#sym-182161)

Комментарий исходника

```
Convenience function to check that the provided widget (and it's children) has bCanCallInitializedWithoutPlayerContext set to true, and reports any that don't.
```

<a id="sym-182419"></a>

## UWidgetPreview::OnWidgetChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 91 · function

```
FOnWidgetChanged & UWidgetPreview::OnWidgetChanged()
```

Границы Ctags · строки 91–91

```
91 Возвращает OnWidgetChangedDelegate
```

<a id="sym-182420"></a>

## UWidgetPreview::GetWidgetSlotNames

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 94 · prototype

```
UE_API const TArray<FName> & UWidgetPreview::GetWidgetSlotNames() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182151)

<a id="sym-182421"></a>

## UWidgetPreview::GetOrCreateWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 97 · prototype

```
UE_API UUserWidget * UWidgetPreview::GetOrCreateWidgetInstance(UWorld * InWorld,const bool bInForceRecreate=false)
```

[Разбор связанной реализации](symbols-0183.md#sym-182152)

Комментарий исходника

```
Returns or builds and returns an instance of the root widget for previewing. Can be used to trigger a rebuild.
```

<a id="sym-182422"></a>

## UWidgetPreview::GetWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 100 · prototype

```
UE_API UUserWidget * UWidgetPreview::GetWidgetInstance() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182155)

Комментарий исходника

```
Returns the current widget instance, if any.
```

<a id="sym-182423"></a>

## UWidgetPreview::GetSlateWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 103 · prototype

```
UE_API TSharedPtr<SWidget> UWidgetPreview::GetSlateWidgetInstance() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182156)

Комментарий исходника

```
Returns the current underlying slate widget instance, if any.
```

<a id="sym-182424"></a>

## UWidgetPreview::ClearWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 106 · prototype

```
UE_API void UWidgetPreview::ClearWidgetInstance()
```

[Разбор связанной реализации](symbols-0183.md#sym-182176)

Комментарий исходника

```
Stores the current instance in PreviousWidgetInstance, and clears WidgetInstance.
```

<a id="sym-182425"></a>

## UWidgetPreview::GetWidgetCDO

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 108 · prototype

```
UE_API const UUserWidget * UWidgetPreview::GetWidgetCDO() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182157)

<a id="sym-182426"></a>

## UWidgetPreview::GetWidgetCDOForSlot

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 109 · prototype

```
UE_API const UUserWidget * UWidgetPreview::GetWidgetCDOForSlot(const FName InSlotName) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182158)

<a id="sym-182427"></a>

## UWidgetPreview::GetWidgetType

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 111 · prototype

```
UE_API const FPreviewableWidgetVariant & UWidgetPreview::GetWidgetType() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182163)

<a id="sym-182428"></a>

## UWidgetPreview::SetWidgetType

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 112 · prototype

```
UE_API void UWidgetPreview::SetWidgetType(const FPreviewableWidgetVariant & InWidget)
```

[Разбор связанной реализации](symbols-0183.md#sym-182164)

<a id="sym-182429"></a>

## UWidgetPreview::GetSlotWidgetTypes

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 114 · prototype

```
UE_API const TMap<FName,FPreviewableWidgetVariant> & UWidgetPreview::GetSlotWidgetTypes() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182165)

<a id="sym-182430"></a>

## UWidgetPreview::SetSlotWidgetTypes

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 115 · prototype

```
UE_API void UWidgetPreview::SetSlotWidgetTypes(const TMap<FName,FPreviewableWidgetVariant> & InWidgets)
```

[Разбор связанной реализации](symbols-0183.md#sym-182166)

<a id="sym-182431"></a>

## UWidgetPreview::GetbShouldOverrideWidgetSize

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 117 · prototype

```
UE_API const bool UWidgetPreview::GetbShouldOverrideWidgetSize() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182167)

<a id="sym-182432"></a>

## UWidgetPreview::SetbShouldOverrideWidgetSize

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 118 · prototype

```
UE_API void UWidgetPreview::SetbShouldOverrideWidgetSize(bool InOverride)
```

[Разбор связанной реализации](symbols-0183.md#sym-182168)

<a id="sym-182433"></a>

## UWidgetPreview::GetOverriddenWidgetSize

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 120 · prototype

```
UE_API const FVector2D UWidgetPreview::GetOverriddenWidgetSize() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182169)

<a id="sym-182434"></a>

## UWidgetPreview::SetOverriddenWidgetSize

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 121 · prototype

```
UE_API void UWidgetPreview::SetOverriddenWidgetSize(FVector2D InWidgetSize)
```

[Разбор связанной реализации](symbols-0183.md#sym-182170)

<a id="sym-182435"></a>

## UWidgetPreview::ShouldDefaultConstructViewmodels

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 123 · prototype

```
UE_API bool UWidgetPreview::ShouldDefaultConstructViewmodels() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182171)

<a id="sym-182436"></a>

## UWidgetPreview::SetDefaultConstructViewmodels

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 124 · prototype

```
UE_API void UWidgetPreview::SetDefaultConstructViewmodels(bool bInDefaultConstruct)
```

[Разбор связанной реализации](symbols-0183.md#sym-182172)

<a id="sym-182437"></a>

## UWidgetPreview::PostLoad

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 127 · prototype

```
UE_API void UWidgetPreview::PostLoad()
```

[Разбор связанной реализации](symbols-0183.md#sym-182173)

<a id="sym-182438"></a>

## UWidgetPreview::PostEditChangeProperty

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 129 · prototype

```
UE_API void UWidgetPreview::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0183.md#sym-182174)

<a id="sym-182439"></a>

## UWidgetPreview::OnWidgetBlueprintChanged

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 131 · prototype

```
UE_API void UWidgetPreview::OnWidgetBlueprintChanged(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0183.md#sym-182175)

<a id="sym-182440"></a>

## UWidgetPreview::UpdateWidgets

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 134 · prototype

```
UE_API void UWidgetPreview::UpdateWidgets()
```

[Разбор связанной реализации](symbols-0183.md#sym-182177)

Комментарий исходника

```
Misc. functionality to perform after a widget assignment is changed.
```

<a id="sym-182441"></a>

## UWidgetPreview::CreateWidgetInstance

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 137 · prototype

```
UE_API UUserWidget * UWidgetPreview::CreateWidgetInstance(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0183.md#sym-182153)

Комментарий исходника

```
Creates a new WidgetInstance, replacing the current one if it exists.
```

<a id="sym-182442"></a>

## UWidgetPreview::CleanupReferences

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 139 · prototype

```
UE_API void UWidgetPreview::CleanupReferences()
```

[Разбор связанной реализации](symbols-0183.md#sym-182179)

<a id="sym-182443"></a>

## UWidgetPreview::GetAvailableWidgetSlotNames

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/Public/WidgetPreview.h, строка 143 · prototype

```
UE_API TArray<FName> UWidgetPreview::GetAvailableWidgetSlotNames()
```

[Разбор связанной реализации](symbols-0183.md#sym-182180)

Комментарий исходника

```
Returns slot names not already occupied in SlotWidgets.
```

<a id="sym-182444"></a>

## UUnsetUVsAction::CanExecuteAction

Plugins/Editor/UVEditor/Source/UVEditor/Private/Actions/UnsetUVsAction.cpp, строка 25 · function

```
bool UUnsetUVsAction::CanExecuteAction() const
```

AST · строки 25–29

```
27 Возвращает SelectionAPI->HaveSelections() && SelectionAPI->GetSelectionsType() == UE::Geometry::FUVToolSelection::EType::Triangle
```

<a id="sym-182445"></a>

## UUnsetUVsAction::ExecuteAction

Plugins/Editor/UVEditor/Source/UVEditor/Private/Actions/UnsetUVsAction.cpp, строка 30 · function

```
bool UUnsetUVsAction::ExecuteAction()
```

AST · строки 30–95

```
32 Объявляет — using namespace UnsetUVsActionLocals;
33 Объявляет — using namespace UE::Geometry;
35 Вызывает EmitChangeAPI->BeginUndoTransaction(TransactionName)
37 Объявляет — bool bSuccess = true;
41 Объявляет — const TArray<FUVToolSelection> Selections = SelectionAPI->GetSelections();
43 Вызывает SelectionAPI->ClearSelections(false, true)
46 Объявляет — TArray<FUVToolSelection> UnsetSelections = SelectionAPI->GetUnsetElementAppliedMeshSelections();
48 Перебор — for (const FUVToolSelection& Selection : Selections)
50   Если (!ensure(Selection.Target.IsValid() && Selection.Target->AppliedCanonical && !Selection.SelectedIDs.IsEmpty() && Selection.Type == FUVToolSelection::EType::Triangle))
53     Переходит к следующей итерации — continue;
56   Объявляет — FDynamicMesh3& Mesh = *Selection.Target->AppliedCanonical;
57   Объявляет — FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->GetUVLayer(Selection.Target->UVLayerIndex);
58   Если (!ensure(UVOverlay))
60     Переходит к следующей итерации — continue;
63   Перебор — for (int32 Tid : Selection.SelectedIDs)
65     Вызывает UVOverlay->UnsetTriangle(Tid)
68   Объявляет — FDynamicMeshChangeTracker ChangeTracker(Selection.Target->UnwrapCanonical.Get());
69   Вызывает ChangeTracker.BeginChange()
70   Вызывает ChangeTracker.SaveTriangles(Selection.SelectedIDs, true)
72   Объявляет — TArray<int32> ChangedTidsArray = Selection.SelectedIDs.Array();
73   Вызывает Selection.Target->UpdateAllFromAppliedCanonical(UUVEditorToolMeshInput::NONE_CHANGED_ARG, &ChangedTidsArray, &ChangedTidsArray)
75   Вызывает checkSlow(UVUnwrapMeshUtil::DoesUnwrapMatchOverlay(*UVOverlay, *Selection.Target->UnwrapCanonical, Selection.Target->UVToVertPosition, 0.01))
77   Вызывает EmitChangeAPI->EmitToolIndependentUnwrapCanonicalChange(Selection.Target.Get(), ChangeTracker.EndChange(), TransactionName)
80   Если (FUVToolSelection* ExistingUnsetSelection = UnsetSelections.FindByPredicate( [Selection](const FUVToolSelection& ExistingSelection) { return ExistingSelection.Target == Selection.Target; }))
83     Вызывает ExistingUnsetSelection->SelectedIDs.Append(Selection.SelectedIDs)
85   Иначе
87     Вызывает UnsetSelections.Emplace(Selection)
92 Вызывает SelectionAPI->SetUnsetElementAppliedMeshSelections(UnsetSelections, true, true)
93 Вызывает EmitChangeAPI->EndUndoTransaction()
94 Возвращает bSuccess
```

<a id="sym-182446"></a>

## UUnsetUVsAction::ExecuteAction::__anon5ff46e740102

Plugins/Editor/UVEditor/Source/UVEditor/Private/Actions/UnsetUVsAction.cpp, строка 81 · function

```
UUnsetUVsAction::ExecuteAction::__anon5ff46e740102(const FUVToolSelection& ExistingSelection)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [Selection]
81 Возвращает ExistingSelection.Target == Selection.Target
```

<a id="sym-182447"></a>

## UUnsetUVsAction::CanExecuteAction

Plugins/Editor/UVEditor/Source/UVEditor/Private/Actions/UnsetUVsAction.h, строка 18 · prototype

```
bool UUnsetUVsAction::CanExecuteAction() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182444)

<a id="sym-182448"></a>

## UUnsetUVsAction::ExecuteAction

Plugins/Editor/UVEditor/Source/UVEditor/Private/Actions/UnsetUVsAction.h, строка 19 · prototype

```
bool UUnsetUVsAction::ExecuteAction()
```

[Разбор связанной реализации](symbols-0183.md#sym-182445)

<a id="sym-182449"></a>

## SUVEditor2DViewport::BindCommands

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 16 · function

```
void SUVEditor2DViewport::BindCommands()
```

AST · строки 16–156

```
18 Вызывает SAssetEditorViewport::BindCommands()
20 Объявляет — const FUVEditorCommands& CommandInfos = FUVEditorCommands::Get();
21 Вызывает CommandList->MapAction( CommandInfos.VertexSelection, FExecuteAction::CreateLambda([this]() { StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode::Vertex); }), FCanExecuteAction::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->AreSelectionButtonsEnabled(); }), FIsActionChecked::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->GetSelectionMode() == UUVToolViewportButtonsAPI::ESelectionMode::Vertex; }))
33 Вызывает CommandList->MapAction( CommandInfos.EdgeSelection, FExecuteAction::CreateLambda([this]() { StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode::Edge); }), FCanExecuteAction::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->AreSelectionButtonsEnabled(); }), FIsActionChecked::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->GetSelectionMode() == UUVToolViewportButtonsAPI::ESelectionMode::Edge; }))
45 Вызывает CommandList->MapAction( CommandInfos.TriangleSelection, FExecuteAction::CreateLambda([this]() { StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode::Triangle); }), FCanExecuteAction::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->AreSelectionButtonsEnabled(); }), FIsActionChecked::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->GetSelectionMode() == UUVToolViewportButtonsAPI::ESelectionMode::Triangle; }))
57 Вызывает CommandList->MapAction( CommandInfos.IslandSelection, FExecuteAction::CreateLambda([this]() { StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode::Island); }), FCanExecuteAction::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->AreSelectionButtonsEnabled(); }), FIsActionChecked::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->GetSelectionMode() == UUVToolViewportButtonsAPI::ESelectionMode::Island; }))
69 Вызывает CommandList->MapAction( CommandInfos.FullMeshSelection, FExecuteAction::CreateLambda([this]() { StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode::Mesh); }), FCanExecuteAction::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->AreSelectionButtonsEnabled(); }), FIsActionChecked::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->GetSelectionMode() == UUVToolViewportButtonsAPI::ESelectionMode::Mesh; }))
81 Вызывает CommandList->MapAction( FEditorViewportCommands::Get().Snapping, FExecuteAction::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin())) { Client->SetSnappingActive(!Client->IsSnappingActive()); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin())) { return Client->IsSnappingActive(); } return false; }))
100 Вызывает CommandList->MapAction( FEditorViewportCommands::Get().LocationGridSnap, FExecuteAction::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin())) { Client->SetLocationGridSnapEnabled(!Client->GetLocationGridSnapEnabled()); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin())) { return Client->GetLocationGridSnapEnabled(); } return false; }))
119 Вызывает CommandList->MapAction( FEditorViewportCommands::Get().RotationGridSnap, FExecuteAction::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin())) { Client->SetRotationGridSnapEnabled(!Client->GetRotationGridSnapEnabled()); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin())) { return Client->GetRotationGridSnapEnabled(); } return false; }))
138 Вызывает CommandList->MapAction( FEditorViewportCommands::Get().ScaleGridSnap, FExecuteAction::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin())) { Client->SetScaleGridSnapEnabled(!Client->GetScaleGridSnapEnabled()); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin())) { return Client->GetScaleGridSnapEnabled(); } return false; }))
```

<a id="sym-182450"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40102

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 23 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40102()
```

Лямбда AST · строки 23–25

```
23 Захват лямбды — [this]
24 Вызывает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode::Vertex)
```

<a id="sym-182451"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40202

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 26 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40202()
```

Лямбда AST · строки 26–28

```
26 Захват лямбды — [this]
27 Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->AreSelectionButtonsEnabled()
```

<a id="sym-182452"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40302

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 29 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40302()
```

Лямбда AST · строки 29–31

```
29 Захват лямбды — [this]
30 Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->GetSelectionMode() == UUVToolViewportButtonsAPI::ESelectionMode::Vertex
```

<a id="sym-182453"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40402

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 35 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40402()
```

Лямбда AST · строки 35–37

```
35 Захват лямбды — [this]
36 Вызывает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode::Edge)
```

<a id="sym-182454"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40502

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 38 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40502()
```

Лямбда AST · строки 38–40

```
38 Захват лямбды — [this]
39 Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->AreSelectionButtonsEnabled()
```

<a id="sym-182455"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40602

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 41 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40602()
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — [this]
42 Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->GetSelectionMode() == UUVToolViewportButtonsAPI::ESelectionMode::Edge
```

<a id="sym-182456"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40702

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 47 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40702()
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — [this]
48 Вызывает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode::Triangle)
```

<a id="sym-182457"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40802

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 50 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40802()
```

Лямбда AST · строки 50–52

```
50 Захват лямбды — [this]
51 Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->AreSelectionButtonsEnabled()
```

<a id="sym-182458"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40902

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 53 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40902()
```

Лямбда AST · строки 53–55

```
53 Захват лямбды — [this]
54 Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->GetSelectionMode() == UUVToolViewportButtonsAPI::ESelectionMode::Triangle
```

<a id="sym-182459"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40a02

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 59 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40a02()
```

Лямбда AST · строки 59–61

```
59 Захват лямбды — [this]
60 Вызывает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode::Island)
```

<a id="sym-182460"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40b02

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 62 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40b02()
```

Лямбда AST · строки 62–64

```
62 Захват лямбды — [this]
63 Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->AreSelectionButtonsEnabled()
```

<a id="sym-182461"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40c02

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 65 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40c02()
```

Лямбда AST · строки 65–67

```
65 Захват лямбды — [this]
66 Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->GetSelectionMode() == UUVToolViewportButtonsAPI::ESelectionMode::Island
```

<a id="sym-182462"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40d02

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 71 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40d02()
```

Лямбда AST · строки 71–73

```
71 Захват лямбды — [this]
72 Вызывает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode::Mesh)
```

<a id="sym-182463"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40e02

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 74 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40e02()
```

Лямбда AST · строки 74–76

```
74 Захват лямбды — [this]
75 Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->AreSelectionButtonsEnabled()
```

<a id="sym-182464"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a40f02

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 77 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a40f02()
```

Лямбда AST · строки 77–79

```
77 Захват лямбды — [this]
78 Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(Client)->GetSelectionMode() == UUVToolViewportButtonsAPI::ESelectionMode::Mesh
```

<a id="sym-182465"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a41002

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 84 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a41002
```

Лямбда AST · строки 84–89

```
83 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
85 Если (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin()))
87   Вызывает Client->SetSnappingActive(!Client->IsSnappingActive())
```

<a id="sym-182466"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a41102

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 92 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a41102
```

Лямбда AST · строки 92–98

```
91 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
93 Если (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin()))
95   Возвращает Client->IsSnappingActive()
97 Возвращает false
```

<a id="sym-182467"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a41202

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 103 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a41202
```

Лямбда AST · строки 103–108

```
102 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
104 Если (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin()))
106   Вызывает Client->SetLocationGridSnapEnabled(!Client->GetLocationGridSnapEnabled())
```

<a id="sym-182468"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a41302

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 111 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a41302
```

Лямбда AST · строки 111–117

```
110 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
112 Если (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin()))
114   Возвращает Client->GetLocationGridSnapEnabled()
116 Возвращает false
```

<a id="sym-182469"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a41402

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 122 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a41402
```

Лямбда AST · строки 122–127

```
121 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
123 Если (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin()))
125   Вызывает Client->SetRotationGridSnapEnabled(!Client->GetRotationGridSnapEnabled())
```

<a id="sym-182470"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a41502

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 130 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a41502
```

Лямбда AST · строки 130–136

```
129 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
131 Если (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin()))
133   Возвращает Client->GetRotationGridSnapEnabled()
135 Возвращает false
```

<a id="sym-182471"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a41602

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 141 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a41602
```

Лямбда AST · строки 141–146

```
140 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
142 Если (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin()))
144   Вызывает Client->SetScaleGridSnapEnabled(!Client->GetScaleGridSnapEnabled())
```

<a id="sym-182472"></a>

## SUVEditor2DViewport::BindCommands::__anona3e0b6a41702

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 149 · function

```
SUVEditor2DViewport::BindCommands::__anona3e0b6a41702
```

Лямбда AST · строки 149–155

```
148 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
150 Если (TSharedPtr<FUVEditor2DViewportClient> Client = StaticCastSharedPtr<FUVEditor2DViewportClient>(WeakClient.Pin()))
152   Возвращает Client->GetScaleGridSnapEnabled()
154 Возвращает false
```

<a id="sym-182473"></a>

## SUVEditor2DViewport::BuildViewportToolbar

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 158 · function

```
TSharedPtr<SWidget> SUVEditor2DViewport::BuildViewportToolbar()
```

AST · строки 158–262

```
160 Объявляет — const FName ToolbarName = "UVEditor2DToolbar";
162 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
164   Объявляет — UToolMenu* Toolbar = UToolMenus::Get()->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
165   Записывает в Toolbar->StyleName значение "ViewportToolbar"
168   Объявляет — FToolMenuSection& LeftSection = Toolbar->AddSection("Left");
171   Объявляет — FToolMenuEntry& TransformEntry = LeftSection.AddSubMenu( "Transform", LOCTEXT("TransformsSubmenuLabel", "Transform"), LOCTEXT("TransformsSubmenuTooltip", "Viewport-related transforms tools"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* ToolMenu) { FToolMenuSection& TransformToolsSection = ToolMenu->AddSection( "TransformTools", LOCTEXT("TransformToolsLabel", "Transform Tools") ); FToolMenuEntry& SelectMode = TransformToolsSection.AddMenuEntry(FEditorViewportCommands::Get().SelectMode); SelectMode.SetShowInToolbarTopLevel(true); SelectMode.ToolBarData.StyleNameOverride = "ViewportToolbar.TransformTools"; FToolMenuEntry& TranslateMode = TransformToolsSection.AddMenuEntry(FEditorViewportCommands::Get().TranslateMode); TranslateMode.SetShowInToolbarTopLevel(true); TranslateMode.ToolBarData.StyleNameOverride = "ViewportToolbar.TransformTools"; }) );
191   Записывает в TransformEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.SelectMode")
192   Записывает в TransformEntry.ToolBarData.LabelOverride значение FText()
193   Записывает в TransformEntry.ToolBarData.ResizeParams.ClippingPriority значение 1000
196   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateSnappingSubmenu())
199   Объявляет — FToolMenuEntry& ElementSelectionEntry = LeftSection.AddSubMenu( "ElementSelection", LOCTEXT("MeshElementSelectionSubmenuLabel", "Mesh Element Selection"), LOCTEXT("MeshElementSelectionSubmenuTooltip", "Mesh Element Selection settings in the viewport"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* ToolMenu) { FToolMenuSection& ElementSection = ToolMenu->AddSection( "Element Selection", LOCTEXT("ElementSelectionLabel", "Element Selection") ); FToolMenuEntryToolBarData ToolBarData; ToolBarData.BlockGroupName = "ElementSelection"; ToolBarData.LabelOverride = FText::GetEmpty(); FToolMenuEntry& VertexEntry = ElementSection.AddMenuEntry(FUVEditorCommands::Get().VertexSelection); VertexEntry.ToolBarData = ToolBarData; VertexEntry.TutorialHighlightName = TEXT("VertexSelection"); VertexEntry.SetShowInToolbarTopLevel(true); FToolMenuEntry& EdgeEntry = ElementSection.AddMenuEntry(FUVEditorCommands::Get().EdgeSelection); EdgeEntry.ToolBarData = ToolBarData; EdgeEntry.TutorialHighlightName = TEXT("EdgeSelection"); EdgeEntry.SetShowInToolbarTopLevel(true); FToolMenuEntry& TriangleEntry = ElementSection.AddMenuEntry(FUVEditorCommands::Get().TriangleSelection); TriangleEntry.ToolBarData = ToolBarData; TriangleEntry.TutorialHighlightName = TEXT("TriangleSelection"); TriangleEntry.SetShowInToolbarTopLevel(true); FToolMenuEntry& IslandEntry = ElementSection.AddMenuEntry(FUVEditorCommands::Get().IslandSelection); IslandEntry.ToolBarData = ToolBarData; IslandEntry.TutorialHighlightName = TEXT("IslandSelection"); IslandEntry.SetShowInToolbarTopLevel(true); FToolMenuEntry& MeshEntry = ElementSection.AddMenuEntry(FUVEditorCommands::Get().FullMeshSelection); MeshEntry.ToolBarData = ToolBarData; MeshEntry.TutorialHighlightName = TEXT("FullMeshSelection"); MeshEntry.SetShowInToolbarTopLevel(true); }) );
241   Записывает в ElementSelectionEntry.ToolBarData.ResizeParams.ClippingPriority значение 950
242   Записывает в ElementSelectionEntry.ToolBarData.LabelOverride значение FText()
243   Записывает в ElementSelectionEntry.Icon значение FSlateIcon(FUVEditorStyle::StyleName, "UVEditor.ElementSelection")
248   Объявляет — FToolMenuSection& RightSection = Toolbar->AddSection("Right");
249   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
253 Объявляет — FToolMenuContext Context;
255 Объявляет — UUVEditor2DViewportContext* ContextObject = NewObject<UUVEditor2DViewportContext>();
256 Записывает в ContextObject->Viewport значение SharedThis(this)
257 Вызывает Context.AddObject(ContextObject)
258 Вызывает Context.AppendCommandList(GetCommandList())
261 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarName, Context)
```

<a id="sym-182474"></a>

## SUVEditor2DViewport::BuildViewportToolbar::__anona3e0b6a41802

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 176 · function

```
SUVEditor2DViewport::BuildViewportToolbar::__anona3e0b6a41802(UToolMenu* ToolMenu)
```

Лямбда AST · строки 176–189

```
175 Захват лямбды — []
177 Объявляет — FToolMenuSection& TransformToolsSection = ToolMenu->AddSection( "TransformTools", LOCTEXT("TransformToolsLabel", "Transform Tools") );
182 Объявляет — FToolMenuEntry& SelectMode = TransformToolsSection.AddMenuEntry(FEditorViewportCommands::Get().SelectMode);
183 Вызывает SelectMode.SetShowInToolbarTopLevel(true)
184 Записывает в SelectMode.ToolBarData.StyleNameOverride значение "ViewportToolbar.TransformTools"
186 Объявляет — FToolMenuEntry& TranslateMode = TransformToolsSection.AddMenuEntry(FEditorViewportCommands::Get().TranslateMode);
187 Вызывает TranslateMode.SetShowInToolbarTopLevel(true)
188 Записывает в TranslateMode.ToolBarData.StyleNameOverride значение "ViewportToolbar.TransformTools"
```

<a id="sym-182475"></a>

## SUVEditor2DViewport::BuildViewportToolbar::__anona3e0b6a41902

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 204 · function

```
SUVEditor2DViewport::BuildViewportToolbar::__anona3e0b6a41902(UToolMenu* ToolMenu)
```

Лямбда AST · строки 204–238

```
203 Захват лямбды — []
205 Объявляет — FToolMenuSection& ElementSection = ToolMenu->AddSection( "Element Selection", LOCTEXT("ElementSelectionLabel", "Element Selection") );
210 Объявляет — FToolMenuEntryToolBarData ToolBarData;
211 Записывает в ToolBarData.BlockGroupName значение "ElementSelection"
212 Записывает в ToolBarData.LabelOverride значение FText::GetEmpty()
214 Объявляет — FToolMenuEntry& VertexEntry = ElementSection.AddMenuEntry(FUVEditorCommands::Get().VertexSelection);
215 Записывает в VertexEntry.ToolBarData значение ToolBarData
216 Записывает в VertexEntry.TutorialHighlightName значение TEXT("VertexSelection")
217 Вызывает VertexEntry.SetShowInToolbarTopLevel(true)
219 Объявляет — FToolMenuEntry& EdgeEntry = ElementSection.AddMenuEntry(FUVEditorCommands::Get().EdgeSelection);
220 Записывает в EdgeEntry.ToolBarData значение ToolBarData
221 Записывает в EdgeEntry.TutorialHighlightName значение TEXT("EdgeSelection")
222 Вызывает EdgeEntry.SetShowInToolbarTopLevel(true)
224 Объявляет — FToolMenuEntry& TriangleEntry = ElementSection.AddMenuEntry(FUVEditorCommands::Get().TriangleSelection);
225 Записывает в TriangleEntry.ToolBarData значение ToolBarData
226 Записывает в TriangleEntry.TutorialHighlightName значение TEXT("TriangleSelection")
227 Вызывает TriangleEntry.SetShowInToolbarTopLevel(true)
229 Объявляет — FToolMenuEntry& IslandEntry = ElementSection.AddMenuEntry(FUVEditorCommands::Get().IslandSelection);
230 Записывает в IslandEntry.ToolBarData значение ToolBarData
231 Записывает в IslandEntry.TutorialHighlightName значение TEXT("IslandSelection")
232 Вызывает IslandEntry.SetShowInToolbarTopLevel(true)
234 Объявляет — FToolMenuEntry& MeshEntry = ElementSection.AddMenuEntry(FUVEditorCommands::Get().FullMeshSelection);
235 Записывает в MeshEntry.ToolBarData значение ToolBarData
236 Записывает в MeshEntry.TutorialHighlightName значение TEXT("FullMeshSelection")
237 Вызывает MeshEntry.SetShowInToolbarTopLevel(true)
```

<a id="sym-182476"></a>

## SUVEditor2DViewport::IsWidgetModeActive

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor2DViewport.cpp, строка 264 · function

```
bool SUVEditor2DViewport::IsWidgetModeActive(UE::Widget::EWidgetMode Mode) const
```

AST · строки 264–268

```
266 Возвращает static_cast<FUVEditor2DViewportClient*>(Client.Get())->AreWidgetButtonsEnabled() && Client->GetWidgetMode() == Mode
```

<a id="sym-182477"></a>

## SUVEditor3DViewport::BindCommands

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor3DViewport.cpp, строка 15 · function

```
void SUVEditor3DViewport::BindCommands()
```

AST · строки 15–44

```
17 Вызывает SAssetEditorViewport::BindCommands()
19 Объявляет — const FUVEditorCommands& CommandInfos = FUVEditorCommands::Get();
20 Вызывает CommandList->MapAction( CommandInfos.EnableOrbitCamera, FExecuteAction::CreateLambda([this]() { StaticCastSharedPtr<FUVEditor3DViewportClient>(Client)->SetCameraMode(EUVEditor3DViewportClientCameraMode::Orbit); }), FCanExecuteAction::CreateLambda([this]() { return true; }), FIsActionChecked::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor3DViewportClient>(Client)->GetCameraMode() == EUVEditor3DViewportClientCameraMode::Orbit; }))
28 Вызывает CommandList->MapAction( CommandInfos.EnableFlyCamera, FExecuteAction::CreateLambda([this]() { StaticCastSharedPtr<FUVEditor3DViewportClient>(Client)->SetCameraMode(EUVEditor3DViewportClientCameraMode::Fly); }), FCanExecuteAction::CreateLambda([this]() { return true; }), FIsActionChecked::CreateLambda([this]() { return StaticCastSharedPtr<FUVEditor3DViewportClient>(Client)->GetCameraMode() == EUVEditor3DViewportClientCameraMode::Fly; }))
36 Вызывает CommandList->MapAction( CommandInfos.SetFocusCamera, FExecuteAction::CreateLambda([this]() { StaticCastSharedPtr<FUVEditor3DViewportClient>(Client)->FocusCameraOnSelection(); }), FCanExecuteAction::CreateLambda([this]() { return true; }))
```

<a id="sym-182478"></a>

## SUVEditor3DViewport::BindCommands::__anondf20f0450102

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor3DViewport.cpp, строка 22 · function

```
SUVEditor3DViewport::BindCommands::__anondf20f0450102()
```

Лямбда AST · строки 22–24

```
22 Захват лямбды — [this]
23 Вызывает StaticCastSharedPtr<FUVEditor3DViewportClient>(Client)->SetCameraMode(EUVEditor3DViewportClientCameraMode::Orbit)
```

<a id="sym-182479"></a>

## SUVEditor3DViewport::BindCommands::__anondf20f0450202

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor3DViewport.cpp, строка 25 · function

```
SUVEditor3DViewport::BindCommands::__anondf20f0450202()
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — [this]
25 Возвращает true
```

<a id="sym-182480"></a>

## SUVEditor3DViewport::BindCommands::__anondf20f0450302

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor3DViewport.cpp, строка 26 · function

```
SUVEditor3DViewport::BindCommands::__anondf20f0450302()
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [this]
26 Возвращает StaticCastSharedPtr<FUVEditor3DViewportClient>(Client)->GetCameraMode() == EUVEditor3DViewportClientCameraMode::Orbit
```

<a id="sym-182481"></a>

## SUVEditor3DViewport::BindCommands::__anondf20f0450402

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor3DViewport.cpp, строка 30 · function

```
SUVEditor3DViewport::BindCommands::__anondf20f0450402()
```

Лямбда AST · строки 30–32

```
30 Захват лямбды — [this]
31 Вызывает StaticCastSharedPtr<FUVEditor3DViewportClient>(Client)->SetCameraMode(EUVEditor3DViewportClientCameraMode::Fly)
```

<a id="sym-182482"></a>

## SUVEditor3DViewport::BindCommands::__anondf20f0450502

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor3DViewport.cpp, строка 33 · function

```
SUVEditor3DViewport::BindCommands::__anondf20f0450502()
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [this]
33 Возвращает true
```

<a id="sym-182483"></a>

## SUVEditor3DViewport::BindCommands::__anondf20f0450602

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor3DViewport.cpp, строка 34 · function

```
SUVEditor3DViewport::BindCommands::__anondf20f0450602()
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [this]
34 Возвращает StaticCastSharedPtr<FUVEditor3DViewportClient>(Client)->GetCameraMode() == EUVEditor3DViewportClientCameraMode::Fly
```

<a id="sym-182484"></a>

## SUVEditor3DViewport::BindCommands::__anondf20f0450702

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor3DViewport.cpp, строка 38 · function

```
SUVEditor3DViewport::BindCommands::__anondf20f0450702()
```

Лямбда AST · строки 38–40

```
38 Захват лямбды — [this]
39 Вызывает StaticCastSharedPtr<FUVEditor3DViewportClient>(Client)->FocusCameraOnSelection()
```

<a id="sym-182485"></a>

## SUVEditor3DViewport::BindCommands::__anondf20f0450802

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor3DViewport.cpp, строка 41 · function

```
SUVEditor3DViewport::BindCommands::__anondf20f0450802()
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — [this]
42 Возвращает true
```

<a id="sym-182486"></a>

## SUVEditor3DViewport::BuildViewportToolbar

Plugins/Editor/UVEditor/Source/UVEditor/Private/SUVEditor3DViewport.cpp, строка 46 · function

```
TSharedPtr<SWidget> SUVEditor3DViewport::BuildViewportToolbar()
```

AST · строки 46–99

```
48 Объявляет — const FName ToolbarName = "UVEditor3DViewportToolbar";
50 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
52   Объявляет — UToolMenu* Toolbar = UToolMenus::Get()->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
53   Записывает в Toolbar->StyleName значение "ViewportToolbar"
55   Вызывает Toolbar->AddSection("Left")
57   Объявляет — FToolMenuSection& RightSection = Toolbar->AddSection("Right");
58   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
61   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu())
63   Объявляет — UToolMenu* CameraMenu = UToolMenus::Get()->ExtendMenu(UToolMenus::JoinMenuPaths(ToolbarName, "Camera"));
64   Объявляет — FToolMenuSection& MovementSection = CameraMenu->FindOrAddSection("Movement");
66   Объявляет — FToolMenuEntry& OrbitEntry = MovementSection.AddMenuEntry(FUVEditorCommands::Get().EnableOrbitCamera);
67   Вызывает OrbitEntry.SetShowInToolbarTopLevel(true)
68   Записывает в OrbitEntry.Icon значение FSlateIcon(FUVEditorStyle::Get().GetStyleSetName(), "UVEditor.OrbitCamera")
69   Записывает в OrbitEntry.ToolBarData.LabelOverride значение FText()
70   Записывает в OrbitEntry.TutorialHighlightName значение "OrbitCamera"
72   Объявляет — FToolMenuEntry& FlyEntry = MovementSection.AddMenuEntry(FUVEditorCommands::Get().EnableFlyCamera);
73   Вызывает FlyEntry.SetShowInToolbarTopLevel(true)
74   Записывает в FlyEntry.Icon значение FSlateIcon(FUVEditorStyle::Get().GetStyleSetName(), "UVEditor.FlyCamera")
75   Записывает в FlyEntry.ToolBarData.LabelOverride значение FText()
76   Записывает в OrbitEntry.TutorialHighlightName значение "FlyCamera"
78   Вызывает MovementSection.AddSeparator("FocusSeparator")
80   Объявляет — FToolMenuEntry& FocusEntry = MovementSection.AddMenuEntry(FUVEditorCommands::Get().SetFocusCamera);
81   Вызывает FocusEntry.SetShowInToolbarTopLevel(true)
82   Записывает в FocusEntry.Icon значение FSlateIcon(FUVEditorStyle::Get().GetStyleSetName(), "UVEditor.FocusCamera")
83   Записывает в FocusEntry.ToolBarData.LabelOverride значение FText()
84   Записывает в FocusEntry.TutorialHighlightName значение "FocusCamera"
87   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
90 Объявляет — FToolMenuContext Context;
93 Объявляет — UUnrealEdViewportToolbarContext* ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
94 Вызывает Context.AddObject(ContextObject)
95 Вызывает Context.AppendCommandList(GetCommandList())
98 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarName, Context)
```

<a id="sym-182487"></a>

## UUVEditor::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor.cpp, строка 17 · function

```
void UUVEditor::Initialize(const TArray<TObjectPtr<UObject>> & InObjects)
```

AST · строки 17–29

```
20 Объявляет — UUVEditorSubsystem* UVSubsystem = GEditor->GetEditorSubsystem<UUVEditorSubsystem>();
21 Вызывает check(UVSubsystem && UVSubsystem->AreObjectsValidTargets(InObjects))
23 Записывает в OriginalObjectsToEdit значение InObjects
28 Вызывает UAssetEditor::Initialize()
```

<a id="sym-182488"></a>

## UUVEditor::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor.cpp, строка 30 · function

```
void UUVEditor::Initialize(const TArray<TObjectPtr<UObject>> & InObjects,const TArray<FTransform3d> & InTransforms)
```

AST · строки 30–35

```
32 Вызывает check(InTransforms.Num() == InObjects.Num())
33 Записывает в ObjectWorldspaceOffsets значение InTransforms
34 Вызывает Initialize(InObjects)
```

<a id="sym-182489"></a>

## UUVEditor::GetWorldspaceRelativeTransforms

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor.cpp, строка 37 · function

```
void UUVEditor::GetWorldspaceRelativeTransforms(TArray<FTransform3d> & OutTransforms)
```

Передаёт управление OutTransforms.Append с аргументами ObjectWorldspaceOffsets. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает OutTransforms.Append(ObjectWorldspaceOffsets)
```

<a id="sym-182490"></a>

## UUVEditor::GetInstanceInterface

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor.cpp, строка 42 · function

```
IAssetEditorInstance * UUVEditor::GetInstanceInterface()
```

AST · строки 42–45

```
44 Возвращает ToolkitInstance
```

<a id="sym-182491"></a>

## UUVEditor::GetObjectsToEdit

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor.cpp, строка 47 · function

```
void UUVEditor::GetObjectsToEdit(TArray<UObject * > & OutObjects)
```

AST · строки 47–51

```
49 Вызывает OutObjects.Append(OriginalObjectsToEdit)
50 Вызывает check(OutObjects.Num() > 0)
```

<a id="sym-182492"></a>

## UUVEditor::CreateToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor.cpp, строка 53 · function

```
TSharedPtr<FBaseAssetToolkit> UUVEditor::CreateToolkit()
```

AST · строки 53–58

```
55 Объявляет — TSharedPtr<FUVEditorToolkit> Toolkit = MakeShared<FUVEditorToolkit>(this);
57 Возвращает Toolkit
```

<a id="sym-182493"></a>

## FUVEditor2DViewportClientLocals::ENUM_CLASS_FLAGS

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 44 · prototype

```
FUVEditor2DViewportClientLocals::ENUM_CLASS_FLAGS(ETextAnchorPosition)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-182494"></a>

## FUVEditor2DViewportClientLocals::ConvertToExponentialNotation

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 54 · function

```
FText FUVEditor2DViewportClientLocals::ConvertToExponentialNotation(double InValue,double MinExponent=0.0)
```

AST · строки 54–68

```
56 Объявляет — double Exponent = FMath::LogX(10, InValue < 0 ? -InValue : InValue);
57 Записывает в Exponent значение FMath::Floor(Exponent)
58 Если (FMath::IsFinite(Exponent) && FMath::Abs(Exponent) > MinExponent)
60   Объявляет — double Divisor = FMath::Pow(10.0, Exponent);
61   Объявляет — double Base = InValue / Divisor;
62   Возвращает FText::Format(FTextFormat::FromString("{0}E{1}"), FText::AsNumber(Base), FText::AsNumber(Exponent))
64 Иначе
66   Возвращает FText::AsNumber(InValue)
```

<a id="sym-182495"></a>

## FUVEditor2DViewportClientLocals::ComputeAnchoredPosition

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 70 · function

```
FVector2D FUVEditor2DViewportClientLocals::ComputeAnchoredPosition(const FVector2D & InPosition,const FText & InText,const UFont * InFont,UCanvas & Canvas,ETextAnchorPosition InAnchorPosition,const FTextPadding & InPadding,bool bClampInsideScreenBounds)
```

AST · строки 70–117

```
71 Объявляет — FVector2D OutPosition = InPosition;
73 Объявляет — FVector2D TextSize(0, 0), TextShift(0, 0);
74 Вызывает Canvas.TextSize(InFont, InText.ToString(), TextSize[0], TextSize[1])
76 Объявляет — FBox2D TextBoundingBox(FVector2D(0, 0), TextSize);
77 Объявляет — FBox2D ScreenBoundingBox(FVector2D(0, 0), FVector2D(Canvas.SizeX, Canvas.SizeY));
79 Если ((InAnchorPosition & ETextAnchorPosition::VerticalTop) != ETextAnchorPosition::None)
81   Записывает в TextShift[1] значение InPadding.TopPadding
83 Иначе
83   Если ((InAnchorPosition & ETextAnchorPosition::VerticalMiddle) != ETextAnchorPosition::None)
85     Записывает в TextShift[1] значение -TextSize[1] / 2.0
87   Иначе
87     Если ((InAnchorPosition & ETextAnchorPosition::VerticalBottom) != ETextAnchorPosition::None)
89       Записывает в TextShift[1] значение -TextSize[1] - InPadding.BottomPadding
92 Если ((InAnchorPosition & ETextAnchorPosition::HorizontalLeft) != ETextAnchorPosition::None)
94   Записывает в TextShift[0] значение InPadding.LeftPadding
96 Иначе
96   Если ((InAnchorPosition & ETextAnchorPosition::HorizontalMiddle) != ETextAnchorPosition::None)
98     Записывает в TextShift[0] значение -TextSize[0] / 2.0
100   Иначе
100     Если ((InAnchorPosition & ETextAnchorPosition::HorizontalRight) != ETextAnchorPosition::None)
102       Записывает в TextShift[0] значение -TextSize[0] - InPadding.RightPadding
105 Записывает в TextBoundingBox значение TextBoundingBox.ShiftBy(InPosition + TextShift)
107 Если (bClampInsideScreenBounds && !ScreenBoundingBox.IsInside(TextBoundingBox))
108   Объявляет — FVector2D TextCenter, TextExtents;
109   Вызывает TextBoundingBox.GetCenterAndExtents(TextCenter, TextExtents)
110   Объявляет — FBox2D ScreenInsetBoundingBox(ScreenBoundingBox);
111   Записывает в ScreenInsetBoundingBox значение ScreenInsetBoundingBox.ExpandBy(TextExtents*-1.0)
112   Объявляет — FVector2D MovedCenter = ScreenInsetBoundingBox.GetClosestPointTo(TextCenter);
113   Записывает в TextBoundingBox значение TextBoundingBox.MoveTo(MovedCenter)
116 Возвращает TextBoundingBox.Min
```

<a id="sym-182496"></a>

## FUVEditor2DViewportClientLocals::CreateTextAnchored

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 119 · function

```
FCanvasTextItem FUVEditor2DViewportClientLocals::CreateTextAnchored(const FVector2D & InPosition,const FText & InText,const UFont * InFont,const FLinearColor & InColor,UCanvas & Canvas,ETextAnchorPosition InAnchorPosition,const FTextPadding & InPadding,bool bClampInsideScreenBounds=true)
```

AST · строки 119–124

```
122 Объявляет — FVector2D OutPosition = ComputeAnchoredPosition(InPosition, InText, InFont, Canvas, InAnchorPosition, InPadding, bClampInsideScreenBounds);
123 Возвращает FCanvasTextItem(OutPosition, InText, InFont, InColor)
```

<a id="sym-182497"></a>

## FUVEditor2DViewportClientLocals::ConvertUVToPixel

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 126 · function

```
bool FUVEditor2DViewportClientLocals::ConvertUVToPixel(const FVector2D & UVIn,FVector2D & PixelOut,const FSceneView & View)
```

AST · строки 126–132

```
128 Объявляет — FVector WorldPosition = FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition((FVector2f)UVIn);
129 Объявляет — FVector4 ProjectedHomogenous = View.WorldToScreen(WorldPosition);
130 Объявляет — bool bValid = View.ScreenToPixel(ProjectedHomogenous, PixelOut);
131 Возвращает bValid
```

<a id="sym-182498"></a>

## FUVEditor2DViewportClientLocals::ConvertPixelToUV

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 134 · function

```
void FUVEditor2DViewportClientLocals::ConvertPixelToUV(const FVector2D & PixelIn,double RelDepthIn,FVector2D & UVOut,const FSceneView & View)
```

AST · строки 134–142

```
136 Объявляет — FVector4 ScreenPoint = View.PixelToScreen(static_cast<float>(PixelIn.X), static_cast<float>(PixelIn.Y), static_cast<float>(RelDepthIn));
137 Объявляет — FVector4 WorldPointHomogenous = View.ViewMatrices.GetClipToWorld().TransformFVector4(ScreenPoint);
138 Объявляет — FVector WorldPoint(WorldPointHomogenous.X / WorldPointHomogenous.W, WorldPointHomogenous.Y / WorldPointHomogenous.W, WorldPointHomogenous.Z / WorldPointHomogenous.W);
141 Записывает в UVOut значение (FVector2D)FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(WorldPoint)
```

<a id="sym-182499"></a>

## FUVEditor2DViewportClient::FUVEditor2DViewportClient

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 147 · function

```
FUVEditor2DViewportClient::FUVEditor2DViewportClient(FEditorModeTools * InModeTools,FPreviewScene * InPreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget,UUVToolViewportButtonsAPI * ViewportButtonsAPIIn,UUVTool2DViewportAPI * UVTool2DViewportAPIIn)
```

AST · строки 147–208

```
151 Инициализирует — : FEditorViewportClient(InModeTools, InPreviewScene, InEditorViewportWidget) , ViewportButtonsAPI(ViewportButtonsAPIIn), UVTool2DViewportAPI(UVTool2DViewportAPIIn)
154 Вызывает ShowWidget(false)
157 Записывает в bDrawAxes значение false
160 Вызывает OverrideNearClipPlane(KINDA_SMALL_NUMBER)
166 Объявляет — FEditorCameraController* CameraControllerPtr = GetCameraController();
167 Записывает в CameraController->GetConfig().MovementAccelerationRate значение 0.0
168 Записывает в CameraController->GetConfig().RotationAccelerationRate значение 0.0
169 Записывает в CameraController->GetConfig().FOVAccelerationRate значение 0.0
171 Записывает в BehaviorSet значение NewObject<UInputBehaviorSet>()
175 Объявляет — static constexpr int DEFAULT_VIEWPORT_BEHAVIOR_PRIORITY = 150;
177 Записывает в ScrollBehaviorTarget значение MakeUnique<FEditor2DScrollBehaviorTarget>(this)
178 Объявляет — UClickDragInputBehavior* ScrollBehavior = NewObject<UClickDragInputBehavior>();
179 Вызывает ScrollBehavior->Initialize(ScrollBehaviorTarget.Get())
180 Вызывает ScrollBehavior->SetDefaultPriority(DEFAULT_VIEWPORT_BEHAVIOR_PRIORITY)
181 Вызывает ScrollBehavior->SetUseRightMouseButton()
182 Вызывает BehaviorSet->Add(ScrollBehavior)
184 Записывает в ZoomBehaviorTarget значение MakeUnique<FEditor2DMouseWheelZoomBehaviorTarget>(this)
185 Вызывает ZoomBehaviorTarget->SetCameraFarPlaneWorldZ(FUVEditorUXSettings::CameraFarPlaneWorldZ)
186 Вызывает ZoomBehaviorTarget->SetCameraNearPlaneProportionZ(FUVEditorUXSettings::CameraNearPlaneProportionZ)
187 Вызывает ZoomBehaviorTarget->SetZoomLimits(0.001, 100000)
188 Объявляет — UMouseWheelInputBehavior* ZoomBehavior = NewObject<UMouseWheelInputBehavior>();
189 Вызывает ZoomBehavior->Initialize(ZoomBehaviorTarget.Get())
190 Вызывает ZoomBehavior->SetDefaultPriority(DEFAULT_VIEWPORT_BEHAVIOR_PRIORITY)
191 Вызывает BehaviorSet->Add(ZoomBehavior)
193 Вызывает ModeTools->GetInteractiveToolsContext()->InputRouter->RegisterSource(this)
195 Объявляет — static const FName CanvasName(TEXT("UVEditor2DCanvas"));
196 Записывает в CanvasObject значение NewObject<UCanvas>(GetTransientPackage(), CanvasName)
198 Вызывает UVTool2DViewportAPI->OnDrawGridChange.AddLambda( [this](bool bDrawGridIn) { bDrawGrid = bDrawGridIn; })
203 Вызывает UVTool2DViewportAPI->OnDrawRulersChange.AddLambda( [this](bool bDrawRulersIn) { bDrawGridRulers = bDrawRulersIn; })
```

<a id="sym-182500"></a>

## FUVEditor2DViewportClient::FUVEditor2DViewportClient::__anonf3c5d3300102

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 199 · function

```
FUVEditor2DViewportClient::FUVEditor2DViewportClient::__anonf3c5d3300102(bool bDrawGridIn)
```

Лямбда AST · строки 199–201

```
199 Захват лямбды — [this]
200 Записывает в bDrawGrid значение bDrawGridIn
```

<a id="sym-182501"></a>

## FUVEditor2DViewportClient::FUVEditor2DViewportClient::__anonf3c5d3300202

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 204 · function

```
FUVEditor2DViewportClient::FUVEditor2DViewportClient::__anonf3c5d3300202(bool bDrawRulersIn)
```

Лямбда AST · строки 204–206

```
204 Захват лямбды — [this]
205 Записывает в bDrawGridRulers значение bDrawRulersIn
```

<a id="sym-182502"></a>

## FUVEditor2DViewportClient::GetInputBehaviors

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 211 · function

```
const UInputBehaviorSet * FUVEditor2DViewportClient::GetInputBehaviors() const
```

AST · строки 211–214

```
213 Возвращает BehaviorSet
```

<a id="sym-182503"></a>

## FUVEditor2DViewportClient::AddReferencedObjects

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 217 · function

```
void FUVEditor2DViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 217–224

```
219 Вызывает FEditorViewportClient::AddReferencedObjects(Collector)
221 Вызывает Collector.AddReferencedObject(BehaviorSet)
222 Вызывает Collector.AddReferencedObject(ViewportButtonsAPI)
223 Вызывает Collector.AddReferencedObject(CanvasObject)
```

<a id="sym-182504"></a>

## FUVEditor2DViewportClient::InputKey

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 226 · function

```
bool FUVEditor2DViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 226–237

```
229 Если (bDisableInput)
231   Возвращает true
235 Возвращает ModeTools->InputKey(this, EventArgs.Viewport, EventArgs.Key, EventArgs.Event)
```

<a id="sym-182505"></a>

## FUVEditor2DViewportClient::Draw

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 242 · function

```
void FUVEditor2DViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 242–251

```
244 Если (bDrawGrid)
246   Вызывает DrawGrid(View, PDI)
250 Вызывает FEditorViewportClient::Draw(View, PDI)
```

<a id="sym-182506"></a>

## FUVEditor2DViewportClient::DrawGrid

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 253 · function

```
void FUVEditor2DViewportClient::DrawGrid(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 253–307

```
260 Объявляет — const double UVScale = UUVEditorMode::GetUVMeshScalingFactor();
263 Объявляет — FVector WorldCenterPoint( 0,0,0 );
264 Объявляет — FVector4 WorldToScreenCenter = View->WorldToScreen(WorldCenterPoint);
265 Объявляет — double ZoomFactor = WorldToScreenCenter.W;
266 Объявляет — FVector4 MaxScreen(1 * ZoomFactor, 1 * ZoomFactor, 0, 1);
267 Объявляет — FVector4 MinScreen(-1 * ZoomFactor, -1 * ZoomFactor, 0, 1);
268 Объявляет — FVector WorldBoundsMax = View->ScreenToWorld(MaxScreen);
269 Объявляет — FVector WorldBoundsMin = View->ScreenToWorld(MinScreen);
270 Объявляет — FVector ViewLoc = GetViewLocation();
271 Записывает в ViewLoc.Z значение 0.0
275 Объявляет — UE::Geometry::FAxisAlignedBox3d WorldBounds;
276 Вызывает WorldBounds.Contain(WorldBoundsMax)
277 Вызывает WorldBounds.Contain(WorldBoundsMin)
280 Если (ZoomFactor < 100000 && ZoomFactor > 1)
283   Объявляет — UE::Geometry::FFrame3d LocalFrame(ViewLoc);
284   Объявляет — FTransform Transform;
285   Объявляет — TArray<FColor> Colors;
286   Вызывает Colors.Push(FUVEditorUXSettings::GridMajorColor)
287   Вызывает Colors.Push(FUVEditorUXSettings::GridMinorColor)
288   Вызывает MeshDebugDraw::DrawHierarchicalGrid(UVScale, ZoomFactor / UVScale, 500, // Maximum density of lines to draw per level before skipping the level WorldBounds.Max, WorldBounds.Min, FUVEditorUXSettings::GridLevels, // Number of levels to draw FUVEditorUXSettings::GridSubdivisionsPerLevel, // Number of subdivisions per level Colors, LocalFrame, FUVEditorUXSettings::GridMajorThickness, true, PDI, Transform)
299 Вызывает PDI->DrawLine(FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(FVector2f(0,0)), FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(FVector2f(1, 0)), FUVEditorUXSettings::XAxisColor, SDPG_World, FUVEditorUXSettings::AxisThickness, 0, true)
302 Вызывает PDI->DrawLine(FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(FVector2f(0, 0)), FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(FVector2f(0, 1)), FUVEditorUXSettings::YAxisColor, SDPG_World, FUVEditorUXSettings::AxisThickness, 0, true)
```

<a id="sym-182507"></a>

## FUVEditor2DViewportClient::ShouldOrbitCamera

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 309 · function

```
bool FUVEditor2DViewportClient::ShouldOrbitCamera() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 309–312

```
311 Возвращает false
```

<a id="sym-182508"></a>

## FUVEditor2DViewportClient::SetWidgetMode

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 314 · function

```
void FUVEditor2DViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

AST · строки 314–331

```
316 Если (ViewportButtonsAPI)
318   Выбор ветви — switch (NewMode)
320     Ветка UE::Widget::EWidgetMode::WM_None
321       Вызывает ViewportButtonsAPI->SetGizmoMode(UUVToolViewportButtonsAPI::EGizmoMode::Select)
322       Выходит из ближайшего цикла или switch — break;
323     Ветка UE::Widget::EWidgetMode::WM_Translate
324       Вызывает ViewportButtonsAPI->SetGizmoMode(UUVToolViewportButtonsAPI::EGizmoMode::Transform)
325       Выходит из ближайшего цикла или switch — break;
326     Ветка default
328       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-182509"></a>

## FUVEditor2DViewportClient::AreWidgetButtonsEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 333 · function

```
bool FUVEditor2DViewportClient::AreWidgetButtonsEnabled() const
```

AST · строки 333–336

```
335 Возвращает ViewportButtonsAPI && ViewportButtonsAPI->AreGizmoButtonsEnabled()
```

<a id="sym-182510"></a>

## FUVEditor2DViewportClient::SetSnappingActive

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 338 · function

```
void FUVEditor2DViewportClient::SetSnappingActive(bool bActive)
```

AST · строки 338–344

```
340 Если (ViewportButtonsAPI)
342   Вызывает ViewportButtonsAPI->SetSnappingActive(bActive)
```

<a id="sym-182511"></a>

## FUVEditor2DViewportClient::IsSnappingActive

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 346 · function

```
bool FUVEditor2DViewportClient::IsSnappingActive()
```

AST · строки 346–349

```
348 Возвращает ViewportButtonsAPI && ViewportButtonsAPI->IsSnappingActive()
```

<a id="sym-182512"></a>

## FUVEditor2DViewportClient::SetLocationGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 351 · function

```
void FUVEditor2DViewportClient::SetLocationGridSnapEnabled(bool bEnabled)
```

Передаёт управление ViewportButtonsAPI->ToggleSnapEnabled с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Location. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает ViewportButtonsAPI->ToggleSnapEnabled(UUVToolViewportButtonsAPI::ESnapTypeFlag::Location)
```

<a id="sym-182513"></a>

## FUVEditor2DViewportClient::GetLocationGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 356 · function

```
bool FUVEditor2DViewportClient::GetLocationGridSnapEnabled()
```

Возвращает результат ViewportButtonsAPI->GetSnapEnabled с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает ViewportButtonsAPI->GetSnapEnabled(UUVToolViewportButtonsAPI::ESnapTypeFlag::Location)
```

<a id="sym-182514"></a>

## FUVEditor2DViewportClient::SetLocationGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 361 · function

```
void FUVEditor2DViewportClient::SetLocationGridSnapValue(float SnapValue)
```

Передаёт управление ViewportButtonsAPI->SetSnapValue с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Location, SnapValue. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает ViewportButtonsAPI->SetSnapValue(UUVToolViewportButtonsAPI::ESnapTypeFlag::Location, SnapValue)
```

<a id="sym-182515"></a>

## FUVEditor2DViewportClient::GetLocationGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 366 · function

```
float FUVEditor2DViewportClient::GetLocationGridSnapValue()
```

Возвращает результат ViewportButtonsAPI->GetSnapValue с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает ViewportButtonsAPI->GetSnapValue(UUVToolViewportButtonsAPI::ESnapTypeFlag::Location)
```

<a id="sym-182516"></a>

## FUVEditor2DViewportClient::SetRotationGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 371 · function

```
void FUVEditor2DViewportClient::SetRotationGridSnapEnabled(bool bEnabled)
```

Передаёт управление ViewportButtonsAPI->ToggleSnapEnabled с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Rotation. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает ViewportButtonsAPI->ToggleSnapEnabled(UUVToolViewportButtonsAPI::ESnapTypeFlag::Rotation)
```

<a id="sym-182517"></a>

## FUVEditor2DViewportClient::GetRotationGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 376 · function

```
bool FUVEditor2DViewportClient::GetRotationGridSnapEnabled()
```

Возвращает результат ViewportButtonsAPI->GetSnapEnabled с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Rotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает ViewportButtonsAPI->GetSnapEnabled(UUVToolViewportButtonsAPI::ESnapTypeFlag::Rotation)
```

<a id="sym-182518"></a>

## FUVEditor2DViewportClient::SetRotationGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 381 · function

```
void FUVEditor2DViewportClient::SetRotationGridSnapValue(float SnapValue)
```

Передаёт управление ViewportButtonsAPI->SetSnapValue с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Rotation, SnapValue. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает ViewportButtonsAPI->SetSnapValue(UUVToolViewportButtonsAPI::ESnapTypeFlag::Rotation, SnapValue)
```

<a id="sym-182519"></a>

## FUVEditor2DViewportClient::GetRotationGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 386 · function

```
float FUVEditor2DViewportClient::GetRotationGridSnapValue()
```

Возвращает результат ViewportButtonsAPI->GetSnapValue с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Rotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает ViewportButtonsAPI->GetSnapValue(UUVToolViewportButtonsAPI::ESnapTypeFlag::Rotation)
```

<a id="sym-182520"></a>

## FUVEditor2DViewportClient::SetScaleGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 391 · function

```
void FUVEditor2DViewportClient::SetScaleGridSnapEnabled(bool bEnabled)
```

Передаёт управление ViewportButtonsAPI->ToggleSnapEnabled с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Scale. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает ViewportButtonsAPI->ToggleSnapEnabled(UUVToolViewportButtonsAPI::ESnapTypeFlag::Scale)
```

<a id="sym-182521"></a>

## FUVEditor2DViewportClient::GetScaleGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 396 · function

```
bool FUVEditor2DViewportClient::GetScaleGridSnapEnabled()
```

Возвращает результат ViewportButtonsAPI->GetSnapEnabled с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает ViewportButtonsAPI->GetSnapEnabled(UUVToolViewportButtonsAPI::ESnapTypeFlag::Scale)
```

<a id="sym-182522"></a>

## FUVEditor2DViewportClient::SetScaleGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 401 · function

```
void FUVEditor2DViewportClient::SetScaleGridSnapValue(float SnapValue)
```

Передаёт управление ViewportButtonsAPI->SetSnapValue с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Scale, SnapValue. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает ViewportButtonsAPI->SetSnapValue(UUVToolViewportButtonsAPI::ESnapTypeFlag::Scale, SnapValue)
```

<a id="sym-182523"></a>

## FUVEditor2DViewportClient::GetScaleGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 406 · function

```
float FUVEditor2DViewportClient::GetScaleGridSnapValue()
```

Возвращает результат ViewportButtonsAPI->GetSnapValue с аргументами UUVToolViewportButtonsAPI::ESnapTypeFlag::Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает ViewportButtonsAPI->GetSnapValue(UUVToolViewportButtonsAPI::ESnapTypeFlag::Scale)
```

<a id="sym-182524"></a>

## FUVEditor2DViewportClient::CanSetWidgetMode

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 411 · function

```
bool FUVEditor2DViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

AST · строки 411–420

```
413 Если (!AreWidgetButtonsEnabled())
415   Возвращает false
418 Возвращает NewMode == UE::Widget::EWidgetMode::WM_None || NewMode == UE::Widget::EWidgetMode::WM_Translate
```

<a id="sym-182525"></a>

## FUVEditor2DViewportClient::GetWidgetMode

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 422 · function

```
UE::Widget::EWidgetMode FUVEditor2DViewportClient::GetWidgetMode() const
```

AST · строки 422–438

```
424 Если (!AreWidgetButtonsEnabled())
426   Возвращает UE::Widget::EWidgetMode::WM_None
429 Выбор ветви — switch (ViewportButtonsAPI->GetGizmoMode())
431   Ветка UUVToolViewportButtonsAPI::EGizmoMode::Select
432     Возвращает UE::Widget::EWidgetMode::WM_None
433   Ветка UUVToolViewportButtonsAPI::EGizmoMode::Transform
434     Возвращает UE::Widget::EWidgetMode::WM_Translate
435   Ветка default
436     Возвращает UE::Widget::EWidgetMode::WM_None
```

<a id="sym-182526"></a>

## FUVEditor2DViewportClient::AreSelectionButtonsEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 440 · function

```
bool FUVEditor2DViewportClient::AreSelectionButtonsEnabled() const
```

AST · строки 440–443

```
442 Возвращает ViewportButtonsAPI && ViewportButtonsAPI->AreSelectionButtonsEnabled()
```

<a id="sym-182527"></a>

## FUVEditor2DViewportClient::SetSelectionMode

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 445 · function

```
void FUVEditor2DViewportClient::SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode NewMode)
```

AST · строки 445–451

```
447 Если (ViewportButtonsAPI)
449   Вызывает ViewportButtonsAPI->SetSelectionMode(NewMode)
```

<a id="sym-182528"></a>

## FUVEditor2DViewportClient::GetSelectionMode

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 453 · function

```
UUVToolViewportButtonsAPI::ESelectionMode FUVEditor2DViewportClient::GetSelectionMode() const
```

AST · строки 453–461

```
455 Если (!AreSelectionButtonsEnabled())
457   Возвращает UUVToolViewportButtonsAPI::ESelectionMode::None
460 Возвращает ViewportButtonsAPI->GetSelectionMode()
```

<a id="sym-182529"></a>

## FUVEditor2DViewportClient::DrawCanvas

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 463 · function

```
void FUVEditor2DViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 463–482

```
466 Если (CanvasObject)
468   Вызывает CanvasObject->Init(InViewport.GetSizeXY().X, InViewport.GetSizeXY().Y, &View, &Canvas)
469   Если (bDrawGridRulers)
471     Вызывает DrawGridRulers(InViewport, View, *CanvasObject)
474   Объявляет — bool bEnableUDIMSupport = (FUVEditorUXSettings::CVarEnablePrototypeUDIMSupport.GetValueOnGameThread() > 0);
475   Если (bEnableUDIMSupport)
477     Вызывает DrawUDIMLabels(InViewport, View, *CanvasObject)
481 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
```

<a id="sym-182530"></a>

## FUVEditor2DViewportClient::DrawGridRulers

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 484 · function

```
void FUVEditor2DViewportClient::DrawGridRulers(FViewport & InViewport,FSceneView & View,UCanvas & Canvas)
```

AST · строки 484–563

```
486 Объявляет — const double UVScale = FUVEditorUXSettings::UVMeshScalingFactor;
487 Объявляет — const int32 Level = FUVEditorUXSettings::RulerSubdivisionLevel;
488 Объявляет — const int32 Subdivisions = FUVEditorUXSettings::GridSubdivisionsPerLevel;
491 Объявляет — FVector WorldCenterPoint(0, 0, 0);
492 Объявляет — FVector4 WorldToScreenCenter = View.WorldToScreen(WorldCenterPoint);
493 Объявляет — double ZoomFactor = WorldToScreenCenter.W;
494 Объявляет — double GridZoomFactor = ZoomFactor / UVScale;
496 Объявляет — double LogZoom = FMath::LogX(Subdivisions, GridZoomFactor);
497 Объявляет — double LogZoomDirection = FMath::Sign(LogZoom);
498 Записывает в LogZoom значение FMath::Abs(LogZoom)
499 Записывает в LogZoom значение FMath::Floor(LogZoom)
500 Записывает в LogZoom значение LogZoomDirection * LogZoom
502 Объявляет — double GridScale = FMathd::Pow(Subdivisions, LogZoom - static_cast<double>(Level));
504 Объявляет — FVector2D PixelMinBounds(0, Canvas.SizeY);
505 Объявляет — FVector2D PixelMaxBounds(Canvas.SizeX, 0);
506 Объявляет — FVector2D UVMinBounds, UVMaxBounds;
507 Вызывает FUVEditor2DViewportClientLocals::ConvertPixelToUV(PixelMinBounds, WorldToScreenCenter.Z / WorldToScreenCenter.W, UVMinBounds, View)
508 Вызывает FUVEditor2DViewportClientLocals::ConvertPixelToUV(PixelMaxBounds, WorldToScreenCenter.Z / WorldToScreenCenter.W, UVMaxBounds, View)
510 Объявляет — double GridXOrigin = FMath::GridSnap(UVMinBounds.X, GridScale);
511 Объявляет — double GridYOrigin = FMath::GridSnap(UVMinBounds.Y, GridScale);
513 Объявляет — const UFont* Font = GEngine->GetTinyFont();
515 Объявляет — double CurrentGridXPos = GridXOrigin;
516 Цикл с условием — while (CurrentGridXPos < UVMinBounds.X)
518   Обновляет CurrentGridXPos операцией += с GridScale
521 Тело цикла — do
523   Объявляет — FVector2D UVRulerPoint(CurrentGridXPos, 0.0);
524   Объявляет — FVector2D PixelRulerPoint;
525   Вызывает FUVEditor2DViewportClientLocals::ConvertUVToPixel(UVRulerPoint, PixelRulerPoint, View)
527   Объявляет — FCanvasTextItem TextItem = FUVEditor2DViewportClientLocals::CreateTextAnchored(PixelRulerPoint, FUVEditor2DViewportClientLocals::ConvertToExponentialNotation(CurrentGridXPos, 2), Font, FLinearColor(FUVEditorUXSettings::RulerXColor), Canvas, FUVEditor2DViewportClientLocals::ETextAnchorPosition::TopLeftCorner, { 3,0,3,0 });
535   Вызывает Canvas.DrawItem(TextItem)
536   Обновляет CurrentGridXPos операцией += с GridScale
521 Условие продолжения — (CurrentGridXPos <= UVMaxBounds.X)
539 Объявляет — double CurrentGridYPos = GridYOrigin;
540 Цикл с условием — while (CurrentGridYPos < UVMinBounds.Y)
542   Обновляет CurrentGridYPos операцией += с GridScale
545 Тело цикла — do
547   Объявляет — FVector2D UVRulerPoint(0.0, CurrentGridYPos);
548   Объявляет — FVector2D PixelRulerPoint;
549   Вызывает FUVEditor2DViewportClientLocals::ConvertUVToPixel(UVRulerPoint, PixelRulerPoint, View)
551   Объявляет — FCanvasTextItem TextItem = FUVEditor2DViewportClientLocals::CreateTextAnchored(PixelRulerPoint, FUVEditor2DViewportClientLocals::ConvertToExponentialNotation(CurrentGridYPos, 2), Font, FLinearColor(FUVEditorUXSettings::RulerYColor), Canvas, FUVEditor2DViewportClientLocals::ETextAnchorPosition::BottomRightCorner, { 0,3,0,3 });
559   Вызывает Canvas.DrawItem(TextItem)
560   Обновляет CurrentGridYPos операцией += с GridScale
545 Условие продолжения — (CurrentGridYPos <= UVMaxBounds.Y)
```

<a id="sym-182531"></a>

## FUVEditor2DViewportClient::DrawUDIMLabels

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportClient.cpp, строка 565 · function

```
void FUVEditor2DViewportClient::DrawUDIMLabels(FViewport & InViewport,FSceneView & View,UCanvas & Canvas)
```

AST · строки 565–605

```
567 Объявляет — FVector2D Origin(0,0);
568 Объявляет — FVector2D OneUDimOffet(1.0, 0);
569 Объявляет — FVector2D OriginPixel, OneUDimOffetPixel;
571 Вызывает FUVEditor2DViewportClientLocals::ConvertUVToPixel(Origin, OriginPixel, View)
572 Вызывает FUVEditor2DViewportClientLocals::ConvertUVToPixel(OneUDimOffet, OneUDimOffetPixel, View)
574 Объявляет — double MaxAllowedLabelWidth = FMath::Abs(OriginPixel.X - OneUDimOffetPixel.X);
576 Объявляет — const UFont* Font = GEngine->GetLargeFont();
577 Объявляет — FNumberFormattingOptions FormatOptions;
578 Записывает в FormatOptions.UseGrouping значение false
580 Перебор — for (const FUDIMBlock& Block : UVTool2DViewportAPI->GetUDIMBlocks())
582   Объявляет — FVector2D TextSize;
583   Объявляет — FText UDIMLabel = FText::AsNumber(Block.UDIM, &FormatOptions);
584   Вызывает Canvas.TextSize(Font, UDIMLabel.ToString(), TextSize[0], TextSize[1])
585   Если (TextSize[0] > MaxAllowedLabelWidth)
587     Переходит к следующей итерации — continue;
590   Объявляет — FVector2D UDimUV(Block.BlockU() + 1.0, Block.BlockV() + 1.0);
591   Объявляет — FVector2D UDimPixel;
592   Вызывает FUVEditor2DViewportClientLocals::ConvertUVToPixel(UDimUV, UDimPixel, View)
594   Объявляет — FCanvasTextItem TextItem = FUVEditor2DViewportClientLocals::CreateTextAnchored(UDimPixel, UDIMLabel, Font, FLinearColor(FColor(255, 196, 196)), Canvas, FUVEditor2DViewportClientLocals::ETextAnchorPosition::TopRightCorner, { 5,0,0,5 }, false /* Don't clamp to screen bounds */ );
603   Вызывает Canvas.DrawItem(TextItem)
```

<a id="sym-182532"></a>

## UUVEditor2DViewportContext::UUVEditor2DViewportContext

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 13 · function

```
UUVEditor2DViewportContext::UUVEditor2DViewportContext()
```

AST · строки 13–22

```
15 Записывает в bShowSurfaceSnap значение false
17 Вызывает GridSnapSizes.Reserve(FUVEditorUXSettings::MaxLocationSnapValue())
18 Цикл — for (int32 Index = 0; Index < FUVEditorUXSettings::MaxLocationSnapValue(); ++Index)
20   Вызывает GridSnapSizes.Add(FUVEditorUXSettings::LocationSnapValue(Index))
```

<a id="sym-182533"></a>

## UUVEditor2DViewportContext::GetViewportClient

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 24 · function

```
TSharedPtr<FUVEditor2DViewportClient> UUVEditor2DViewportContext::GetViewportClient() const
```

AST · строки 24–31

```
26 Если (TSharedPtr<SEditorViewport> EditorViewport = Viewport.Pin())
28   Возвращает StaticCastSharedPtr<FUVEditor2DViewportClient>(EditorViewport->GetViewportClient())
30 Возвращает nullptr
```

<a id="sym-182534"></a>

## UUVEditor2DViewportContext::GetGridSnapLabel

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 33 · function

```
FText UUVEditor2DViewportContext::GetGridSnapLabel() const
```

AST · строки 33–40

```
35 Если (TSharedPtr<FUVEditor2DViewportClient> ViewportClient = GetViewportClient())
37   Возвращает FText::AsNumber(ViewportClient->GetLocationGridSnapValue())
39 Возвращает FText()
```

<a id="sym-182535"></a>

## UUVEditor2DViewportContext::GetGridSnapSizes

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 42 · function

```
TArray<float> UUVEditor2DViewportContext::GetGridSnapSizes() const
```

AST · строки 42–45

```
44 Возвращает GridSnapSizes
```

<a id="sym-182536"></a>

## UUVEditor2DViewportContext::IsGridSnapSizeActive

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 47 · function

```
bool UUVEditor2DViewportContext::IsGridSnapSizeActive(int32 GridSizeIndex) const
```

AST · строки 47–55

```
49 Если (TSharedPtr<FUVEditor2DViewportClient> ViewportClient = GetViewportClient())
51   Объявляет — const float CurrGridSize = GridSnapSizes[GridSizeIndex];
52   Возвращает FMath::IsNearlyEqual(ViewportClient->GetLocationGridSnapValue(), CurrGridSize)
54 Возвращает false
```

<a id="sym-182537"></a>

## UUVEditor2DViewportContext::SetGridSnapSize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 57 · function

```
void UUVEditor2DViewportContext::SetGridSnapSize(int32 GridSizeIndex)
```

AST · строки 57–64

```
59 Если (TSharedPtr<FUVEditor2DViewportClient> ViewportClient = GetViewportClient())
61   Объявляет — const float CurrGridSize = GridSnapSizes[GridSizeIndex];
62   Вызывает ViewportClient->SetLocationGridSnapValue(CurrGridSize)
```

<a id="sym-182538"></a>

## UUVEditor2DViewportContext::GetRotationSnapLabel

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 66 · function

```
FText UUVEditor2DViewportContext::GetRotationSnapLabel() const
```

AST · строки 66–73

```
68 Если (TSharedPtr<FUVEditor2DViewportClient> ViewportClient = GetViewportClient())
70   Возвращает FText::Format(LOCTEXT("GridRotation - Number - DegreeSymbol", "{0}\u00b0"), FText::AsNumber(ViewportClient->GetRotationGridSnapValue()))
72 Возвращает FText()
```

<a id="sym-182539"></a>

## UUVEditor2DViewportContext::IsRotationSnapActive

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 75 · function

```
bool UUVEditor2DViewportContext::IsRotationSnapActive(int32 RotationIndex,ERotationGridMode RotationMode) const
```

AST · строки 75–85

```
77 Если (TSharedPtr<FUVEditor2DViewportClient> ViewportClient = GetViewportClient())
79   Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
80   Объявляет — const TArray<float>& Sizes = RotationMode == GridMode_Common ? ViewportSettings->CommonRotGridSizes : ViewportSettings->DivisionsOf360RotGridSizes;
81   Объявляет — const float CurrGridAngle = Sizes[RotationIndex];
82   Возвращает FMath::IsNearlyEqual(ViewportClient->GetRotationGridSnapValue(), CurrGridAngle)
84 Возвращает false
```

<a id="sym-182540"></a>

## UUVEditor2DViewportContext::SetRotationSnapSize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 87 · function

```
void UUVEditor2DViewportContext::SetRotationSnapSize(int32 RotationIndex,ERotationGridMode RotationMode)
```

AST · строки 87–95

```
89 Если (TSharedPtr<FUVEditor2DViewportClient> ViewportClient = GetViewportClient())
91   Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
92   Объявляет — const TArray<float>& Sizes = RotationMode == GridMode_Common ? ViewportSettings->CommonRotGridSizes : ViewportSettings->DivisionsOf360RotGridSizes;
93   Возвращает ViewportClient->SetRotationGridSnapValue(Sizes[RotationIndex])
```

<a id="sym-182541"></a>

## UUVEditor2DViewportContext::GetScaleSnapLabel

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 97 · function

```
FText UUVEditor2DViewportContext::GetScaleSnapLabel() const
```

AST · строки 97–108

```
99 Если (TSharedPtr<FUVEditor2DViewportClient> ViewportClient = GetViewportClient())
101   Объявляет — FNumberFormattingOptions NumberFormattingOptions;
102   Записывает в NumberFormattingOptions.MaximumFractionalDigits значение 5
104   Объявляет — const float CurGridAmount = ViewportClient->GetScaleGridSnapValue();
105   Возвращает FText::AsNumber(CurGridAmount, &NumberFormattingOptions)
107 Возвращает FText()
```

<a id="sym-182542"></a>

## UUVEditor2DViewportContext::IsScaleSnapActive

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 110 · function

```
bool UUVEditor2DViewportContext::IsScaleSnapActive(int32 ScaleIndex) const
```

AST · строки 110–119

```
112 Если (TSharedPtr<FUVEditor2DViewportClient> ViewportClient = GetViewportClient())
114   Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
115   Объявляет — const float CurrGridAngle = ViewportSettings->ScalingGridSizes[ScaleIndex];
116   Возвращает FMath::IsNearlyEqual(ViewportClient->GetRotationGridSnapValue(), CurrGridAngle)
118 Возвращает false
```

<a id="sym-182543"></a>

## UUVEditor2DViewportContext::SetScaleSnapSize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor2DViewportContext.cpp, строка 121 · function

```
void UUVEditor2DViewportContext::SetScaleSnapSize(int32 ScaleIndex)
```

AST · строки 121–128

```
123 Если (TSharedPtr<FUVEditor2DViewportClient> ViewportClient = GetViewportClient())
125   Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
126   Вызывает ViewportClient->SetScaleGridSnapValue(ViewportSettings->ScalingGridSizes[ScaleIndex])
```

<a id="sym-182544"></a>

## FUVEditor3DViewportClient::FUVEditor3DViewportClient

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor3DViewportClient.cpp, строка 15 · function

```
FUVEditor3DViewportClient::FUVEditor3DViewportClient(FEditorModeTools * InModeTools,FPreviewScene * InPreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget,UUVToolViewportButtonsAPI * ViewportButtonsAPIIn)
```

AST · строки 15–23

```
18 Инициализирует — : FEditorViewportClient(InModeTools, InPreviewScene, InEditorViewportWidget), ViewportButtonsAPI(ViewportButtonsAPIIn)
22 Вызывает OverrideNearClipPlane(KINDA_SMALL_NUMBER)
```

<a id="sym-182545"></a>

## FUVEditor3DViewportClient::ShouldOrbitCamera

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor3DViewportClient.cpp, строка 25 · function

```
bool FUVEditor3DViewportClient::ShouldOrbitCamera() const
```

AST · строки 25–54

```
32 Если (!bIsTracking)
34   Возвращает false
40 Объявляет — const bool bLeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton) && !bLockFlightCamera;
41 Объявляет — const bool bMiddleMouseButtonDown = Viewport->KeyState(EKeys::MiddleMouseButton);
42 Объявляет — const bool bRightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton);
43 Объявляет — const bool bIsOnlyAltPressed = IsAltPressed() && !IsCtrlPressed() && !IsShiftPressed();
45 Выбор ветви — switch (CameraMode)
46   Ветка EUVEditor3DViewportClientCameraMode::Orbit
47     Возвращает bIsOnlyAltPressed || bLeftMouseButtonDown || bMiddleMouseButtonDown || bRightMouseButtonDown
48   Ветка EUVEditor3DViewportClientCameraMode::Fly
49     Возвращает FEditorViewportClient::ShouldOrbitCamera()
50   Ветка default
51     Вызывает ensure(false)
52     Возвращает FEditorViewportClient::ShouldOrbitCamera()
```

<a id="sym-182546"></a>

## FUVEditor3DViewportClient::FocusCameraOnSelection

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor3DViewportClient.cpp, строка 56 · function

```
void FUVEditor3DViewportClient::FocusCameraOnSelection()
```

AST · строки 56–62

```
58 Если (ViewportButtonsAPI)
60   Вызывает ViewportButtonsAPI->InitiateFocusCameraOnSelection()
```

<a id="sym-182547"></a>

## UUVEditor3DViewportMode::UUVEditor3DViewportMode

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor3DViewportMode.cpp, строка 11 · function

```
UUVEditor3DViewportMode::UUVEditor3DViewportMode()
```

AST · строки 11–18

```
13 Записывает в Info значение FEditorModeInfo( EM_ModeID, LOCTEXT("ModeName", "UV 3D Viewport Dummy Mode"), FSlateIcon(), false)
```

<a id="sym-182548"></a>

## UUVEditor3DViewportMode::UUVEditor3DViewportMode

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditor3DViewportMode.h, строка 28 · prototype

```
UUVEditor3DViewportMode::UUVEditor3DViewportMode()
```

[Разбор связанной реализации](symbols-0183.md#sym-182547)

<a id="sym-182549"></a>

## UUVEditorBackgroundPreview::OnCreated

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorBackgroundPreview.cpp, строка 19 · function

```
void UUVEditorBackgroundPreview::OnCreated()
```

AST · строки 19–33

```
21 Записывает в Settings значение NewObject<UUVEditorBackgroundPreviewProperties>(this)
22 Вызывает Settings->WatchProperty(Settings->bVisible, [this](bool) { bSettingsModified = true; })
23 Вызывает Settings->WatchProperty(Settings->SourceType, [this](EUVEditorBackgroundSourceType) { bSettingsModified = true; })
24 Вызывает Settings->WatchProperty(Settings->SourceTexture, [this](UTexture2D*) {bSettingsModified = true; })
25 Вызывает Settings->WatchProperty(Settings->SourceMaterial, [this](UMaterial*) {bSettingsModified = true; })
26 Вызывает Settings->WatchProperty(Settings->UDIMBlocks, [this](const TArray<int32>&) {bSettingsModified = true; })
28 Записывает в bSettingsModified значение false
30 Записывает в BackgroundComponent значение NewObject<UTriangleSetComponent>(GetActor())
31 Вызывает BackgroundComponent->SetupAttachment(GetActor()->GetRootComponent())
32 Вызывает BackgroundComponent->RegisterComponent()
```

<a id="sym-182550"></a>

## UUVEditorBackgroundPreview::OnCreated::__anoneec2acfd0102

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorBackgroundPreview.cpp, строка 22 · function

```
UUVEditorBackgroundPreview::OnCreated::__anoneec2acfd0102(bool)
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — [this]
22 Записывает в bSettingsModified значение true
```

<a id="sym-182551"></a>

## UUVEditorBackgroundPreview::OnCreated::__anoneec2acfd0202

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorBackgroundPreview.cpp, строка 23 · function

```
UUVEditorBackgroundPreview::OnCreated::__anoneec2acfd0202(EUVEditorBackgroundSourceType)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — [this]
23 Записывает в bSettingsModified значение true
```

<a id="sym-182552"></a>

## UUVEditorBackgroundPreview::OnCreated::__anoneec2acfd0302

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorBackgroundPreview.cpp, строка 24 · function

```
UUVEditorBackgroundPreview::OnCreated::__anoneec2acfd0302(UTexture2D*)
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — [this]
24 Записывает в bSettingsModified значение true
```

<a id="sym-182553"></a>

## UUVEditorBackgroundPreview::OnCreated::__anoneec2acfd0402

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorBackgroundPreview.cpp, строка 25 · function

```
UUVEditorBackgroundPreview::OnCreated::__anoneec2acfd0402(UMaterial*)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — [this]
25 Записывает в bSettingsModified значение true
```

<a id="sym-182554"></a>

## UUVEditorBackgroundPreview::OnCreated::__anoneec2acfd0502

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorBackgroundPreview.cpp, строка 26 · function

```
UUVEditorBackgroundPreview::OnCreated::__anoneec2acfd0502(const TArray<int32>&)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [this]
26 Записывает в bSettingsModified значение true
```

<a id="sym-182555"></a>

## UUVEditorBackgroundPreview::OnTick

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorBackgroundPreview.cpp, строка 35 · function

```
void UUVEditorBackgroundPreview::OnTick(float DeltaTime)
```

AST · строки 35–52

```
38 Объявляет — bool bEnableUDIMSupport = (FUVEditorUXSettings::CVarEnablePrototypeUDIMSupport.GetValueOnGameThread() > 0);
39 Если (Settings->bUDIMsEnabled != bEnableUDIMSupport)
41   Записывает в Settings->bUDIMsEnabled значение bEnableUDIMSupport
42   Записывает в bSettingsModified значение true
45 Если (bSettingsModified)
47   Вызывает UpdateBackground()
48   Вызывает UpdateVisibility()
49   Записывает в bSettingsModified значение false
50   Вызывает OnBackgroundMaterialChange.Broadcast(BackgroundMaterial)
```

<a id="sym-182556"></a>

## UUVEditorBackgroundPreview::UpdateVisibility

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorBackgroundPreview.cpp, строка 54 · function

```
void UUVEditorBackgroundPreview::UpdateVisibility()
```

AST · строки 54–64

```
56 Если (Settings->bVisible == false)
58   Вызывает BackgroundComponent->SetVisibility(false)
59   Завершает вызов без значения
62 Вызывает BackgroundComponent->SetVisibility(true)
63 Вызывает BackgroundComponent->MarkRenderStateDirty()
```

<a id="sym-182557"></a>

## UUVEditorBackgroundPreview::UpdateBackground

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorBackgroundPreview.cpp, строка 66 · function

```
void UUVEditorBackgroundPreview::UpdateBackground()
```

AST · строки 66–225

```
68 Объявляет — const FVector Normal(0, 0, 1);
69 Объявляет — const FColor BackgroundColor = FColor::Blue;
71 Объявляет — UMaterial* RegularMaterial = LoadObject<UMaterial>(nullptr, TEXT("/UVEditor/Materials/UVEditorBackground"));
72 Объявляет — UMaterial* VirtualTextureMaterial = LoadObject<UMaterial>(nullptr, TEXT("/UVEditor/Materials/UVEditorVTBackground"));
74 Вызывает check(RegularMaterial)
75 Вызывает check(VirtualTextureMaterial)
77 Записывает в BackgroundMaterial значение UMaterialInstanceDynamic::Create(RegularMaterial, this)
78 Выбор ветви — switch (Settings->SourceType)
80   Ветка EUVEditorBackgroundSourceType::Checkerboard
84     Выходит из ближайшего цикла или switch — break;
86   Ветка EUVEditorBackgroundSourceType::Material
88     Если (Settings->SourceMaterial)
90       Записывает в BackgroundMaterial значение UMaterialInstanceDynamic::Create(Settings->SourceMaterial.Get(), this)
93     Выходит из ближайшего цикла или switch — break;
95   Ветка EUVEditorBackgroundSourceType::Texture
97     Если (Settings->SourceTexture)
99       Если (Settings->SourceTexture->IsCurrentlyVirtualTextured())
101         Записывает в BackgroundMaterial значение UMaterialInstanceDynamic::Create(VirtualTextureMaterial, this)
104       Объявляет — EMaterialSamplerType SamplerRequiredForTexture = MaterialExpressionUtils::GetSamplerTypeForTexture(Settings->SourceTexture.Get());
106       Выбор ветви — switch (SamplerRequiredForTexture)
108         Ветка EMaterialSamplerType::SAMPLERTYPE_Color
109           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_Color"), Settings->SourceTexture)
110           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("TextureSampler"), 0)
111           Выходит из ближайшего цикла или switch — break;
112         Ветка EMaterialSamplerType::SAMPLERTYPE_Grayscale
113           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_Grayscale"), Settings->SourceTexture)
114           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("TextureSampler"), 1)
115           Выходит из ближайшего цикла или switch — break;
116         Ветка EMaterialSamplerType::SAMPLERTYPE_Alpha
117           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_Alpha"), Settings->SourceTexture)
118           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("TextureSampler"), 2)
119           Выходит из ближайшего цикла или switch — break;
120         Ветка EMaterialSamplerType::SAMPLERTYPE_Normal
121           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_Normal"), Settings->SourceTexture)
122           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("TextureSampler"), 3)
123           Выходит из ближайшего цикла или switch — break;
124         Ветка EMaterialSamplerType::SAMPLERTYPE_Masks
125           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_Masks"), Settings->SourceTexture)
126           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("TextureSampler"), 4)
127           Выходит из ближайшего цикла или switch — break;
128         Ветка EMaterialSamplerType::SAMPLERTYPE_DistanceFieldFont
129           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_DistanceFeildFont"), Settings->SourceTexture)
130           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("TextureSampler"), 5)
131           Выходит из ближайшего цикла или switch — break;
132         Ветка EMaterialSamplerType::SAMPLERTYPE_LinearColor
133           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_LinearColor"), Settings->SourceTexture)
134           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("TextureSampler"), 6)
135           Выходит из ближайшего цикла или switch — break;
136         Ветка EMaterialSamplerType::SAMPLERTYPE_LinearGrayscale
137           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_LinearGrayscale"), Settings->SourceTexture)
138           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("TextureSampler"), 7)
139           Выходит из ближайшего цикла или switch — break;
140         Ветка EMaterialSamplerType::SAMPLERTYPE_Data
141           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_Data"), Settings->SourceTexture)
142           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("TextureSampler"), 8)
143           Выходит из ближайшего цикла или switch — break;
144         Ветка EMaterialSamplerType::SAMPLERTYPE_External
147           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("TextureSampler"), 9)
148           Выходит из ближайшего цикла или switch — break;
150         Ветка EMaterialSamplerType::SAMPLERTYPE_VirtualColor
151           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_VTColor"), Settings->SourceTexture)
152           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("VirtualTextureSampler"), 0)
153           Выходит из ближайшего цикла или switch — break;
154         Ветка EMaterialSamplerType::SAMPLERTYPE_VirtualGrayscale
155           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_VTGrayscale"), Settings->SourceTexture)
156           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("VirtualTextureSampler"), 1)
157           Выходит из ближайшего цикла или switch — break;
158         Ветка EMaterialSamplerType::SAMPLERTYPE_VirtualAlpha
159           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_VTAlpha"), Settings->SourceTexture)
160           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("VirtualTextureSampler"), 2)
161           Выходит из ближайшего цикла или switch — break;
162         Ветка EMaterialSamplerType::SAMPLERTYPE_VirtualNormal
163           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_VTNormal"), Settings->SourceTexture)
164           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("VirtualTextureSampler"), 3)
165           Выходит из ближайшего цикла или switch — break;
166         Ветка EMaterialSamplerType::SAMPLERTYPE_VirtualMasks
167           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_VTMasks"), Settings->SourceTexture)
168           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("VirtualTextureSampler"), 4)
169           Выходит из ближайшего цикла или switch — break;
170         Ветка EMaterialSamplerType::SAMPLERTYPE_VirtualLinearColor
171           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_VTLinearColor"), Settings->SourceTexture)
172           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("VirtualTextureSampler"), 6)
173           Выходит из ближайшего цикла или switch — break;
174         Ветка EMaterialSamplerType::SAMPLERTYPE_VirtualLinearGrayscale
175           Вызывает BackgroundMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_VTLinearGrayscale"), Settings->SourceTexture)
176           Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("VirtualTextureSampler"), 7)
177           Выходит из ближайшего цикла или switch — break;
181     Выходит из ближайшего цикла или switch — break;
183   Ветка default
184     Вызывает ensure(false)
187 Вызывает BackgroundMaterial->SetScalarParameterValue(TEXT("BackgroundPixelDepthOffset"), FUVEditorUXSettings::BackgroundQuadDepthOffset)
188 Вызывает BackgroundComponent->Clear()
190 Объявляет — TArray<FIndex2i> UDimBlocksToRender;
191 Если (Settings->bUDIMsEnabled)
194   Цикл — for (int32 BlockIndex = 0; BlockIndex < Settings->UDIMBlocks.Num(); ++BlockIndex)
196     Объявляет — FIndex2i Block;
197     Вызывает UE::TextureUtilitiesCommon::ExtractUDIMCoordinates(Settings->UDIMBlocks[BlockIndex], Block.A, Block.B)
198     Вызывает UDimBlocksToRender.Push(Block)
201 Если (UDimBlocksToRender.Num() == 0)
203   Вызывает UDimBlocksToRender.Push(FIndex2i(0, 0))
206 Перебор — for (const FIndex2i& Block : UDimBlocksToRender)
208   Объявляет — auto MakeQuadVert = [&Block, &Normal, &BackgroundColor](int32 CornerX, int32 CornerY) { FVector2f ExternalUV(static_cast<float>(Block.A + CornerX), static_cast<float>(Block.B + CornerY)); return FRenderableTriangleVertex(FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(ExternalUV), (FVector2D)FUVEditorUXSettings::ExternalUVToInternalUV(ExternalUV), Normal, BackgroundColor); };
217   Объявляет — FRenderableTriangleVertex V00 = MakeQuadVert(0,0);
218   Объявляет — FRenderableTriangleVertex V10 = MakeQuadVert(1, 0);
219   Объявляет — FRenderableTriangleVertex V11 = MakeQuadVert(1, 1);
220   Объявляет — FRenderableTriangleVertex V01 = MakeQuadVert(0,1);
222   Вызывает BackgroundComponent->AddTriangle(FRenderableTriangle(BackgroundMaterial, V00, V10, V11))
223   Вызывает BackgroundComponent->AddTriangle(FRenderableTriangle(BackgroundMaterial, V00, V11, V01))
```

<a id="sym-182558"></a>

## UUVEditorBackgroundPreview::UpdateBackground::__anoneec2acfd0602

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorBackgroundPreview.cpp, строка 209 · function

```
UUVEditorBackgroundPreview::UpdateBackground::__anoneec2acfd0602(int32 CornerX, int32 CornerY)
```

Лямбда AST · строки 209–215

```
208 Захват лямбды — [&Block, &Normal, &BackgroundColor]
210 Объявляет — FVector2f ExternalUV(static_cast<float>(Block.A + CornerX), static_cast<float>(Block.B + CornerY));
212 Возвращает FRenderableTriangleVertex(FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(ExternalUV), (FVector2D)FUVEditorUXSettings::ExternalUVToInternalUV(ExternalUV), Normal, BackgroundColor)
```

<a id="sym-182559"></a>

## FUVEditorCommands::FUVEditorCommands

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorCommands.cpp, строка 12 · function

```
FUVEditorCommands::FUVEditorCommands()
```

AST · строки 12–19

```
13 Инициализирует — : TCommands<FUVEditorCommands>("UVEditor", LOCTEXT("ContextDescription", "UV Editor"), NAME_None, // Parent FUVEditorStyle::Get().GetStyleSetName() )
18 Пустое тело функции.
```

<a id="sym-182560"></a>

## FUVEditorCommands::RegisterCommands

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorCommands.cpp, строка 21 · function

```
void FUVEditorCommands::RegisterCommands()
```

AST · строки 21–68

```
24 Вызывает UI_COMMAND(OpenUVEditor, "UV Editor", "Open the UV Editor window.", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(ApplyChanges, "Apply", "Apply changes to original meshes", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(BeginLayoutTool, "Layout", "Pack existing UVs", EUserInterfaceActionType::ToggleButton, FInputChord())
29 Вызывает UI_COMMAND(BeginTransformTool, "Transform", "Transform existing UVs", EUserInterfaceActionType::ToggleButton, FInputChord())
30 Вызывает UI_COMMAND(BeginAlignTool, "Align", "Align existing UVs", EUserInterfaceActionType::ToggleButton, FInputChord())
31 Вызывает UI_COMMAND(BeginDistributeTool, "Distribute", "Distribute existing UVs", EUserInterfaceActionType::ToggleButton, FInputChord())
32 Вызывает UI_COMMAND(BeginTexelDensityTool, "Texel Density", "Modify UVs based on texel density", EUserInterfaceActionType::ToggleButton, FInputChord())
33 Вызывает UI_COMMAND(BeginParameterizeMeshTool, "AutoUV", "Auto-unwrap and pack UVs", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(BeginChannelEditTool, "Channels", "Modify UV channels", EUserInterfaceActionType::ToggleButton, FInputChord())
35 Вызывает UI_COMMAND(BeginSeamTool, "Seam", "Edit UV seams", EUserInterfaceActionType::ToggleButton, FInputChord())
36 Вызывает UI_COMMAND(BeginRecomputeUVsTool, "Unwrap", "Perform UV unwrapping", EUserInterfaceActionType::ToggleButton, FInputChord())
37 Вызывает UI_COMMAND(BeginBrushSelectTool, "Brush", "Brush select triangles", EUserInterfaceActionType::ToggleButton, FInputChord())
38 Вызывает UI_COMMAND(BeginUVSnapshotTool, "Snapshot", "Export a texture asset of a UV Layout", EUserInterfaceActionType::ToggleButton, FInputChord())
41 Вызывает UI_COMMAND(SewAction, "Sew", "Sew edges highlighted in red to edges highlighted in green", EUserInterfaceActionType::Button, FInputChord())
42 Вызывает UI_COMMAND(SplitAction, "Split", "Given an edge selection, split those edges. Given a vertex selection, split any selected bowtie vertices. Given a triangle selection, split along selection boundaries.", EUserInterfaceActionType::Button, FInputChord())
45 Вызывает UI_COMMAND(MakeIslandAction, "Island", "Given a triangle selection, make the selection into a single separate UV Island.", EUserInterfaceActionType::Button, FInputChord())
47 Вызывает UI_COMMAND(UnsetUVsAction, "UnsetUVs", "Unset the UVs on the given triangle selection.", EUserInterfaceActionType::Button, FInputChord())
51 Вызывает UI_COMMAND(AcceptOrCompleteActiveTool, "Accept", "Accept the active tool", EUserInterfaceActionType::Button, FInputChord(EKeys::Enter))
52 Вызывает UI_COMMAND(CancelOrCompleteActiveTool, "Cancel", "Cancel the active tool or clear current selection", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
55 Вызывает UI_COMMAND(VertexSelection, "Vertex Selection", "Select vertices", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::One))
56 Вызывает UI_COMMAND(EdgeSelection, "Edge Selection", "Select edges", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Two))
57 Вызывает UI_COMMAND(TriangleSelection, "Triangle Selection", "Select triangles", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Three))
58 Вызывает UI_COMMAND(IslandSelection, "Island Selection", "Select islands", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Four))
59 Вызывает UI_COMMAND(FullMeshSelection, "Mesh Selection", "Select meshes", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Five))
60 Вызывает UI_COMMAND(SelectAll, "Select All", "Select everything based on current selection mode", EUserInterfaceActionType::None, FInputChord(EKeys::A, EModifierKey::Control))
62 Вызывает UI_COMMAND(EnableOrbitCamera, "Orbit", "Enable orbit camera", EUserInterfaceActionType::RadioButton, FInputChord())
63 Вызывает UI_COMMAND(EnableFlyCamera, "Fly", "Enable fly camera", EUserInterfaceActionType::RadioButton, FInputChord())
64 Вызывает UI_COMMAND(SetFocusCamera, "Focus Camera", "Focus camera around the currently selected UVs", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Alt))
66 Вызывает UI_COMMAND(ToggleBackground, "Toggle Background", "Toggle background display", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::B))
```

<a id="sym-182561"></a>

## UE::Geometry::FUVEditorToolActionCommands::FUVEditorToolActionCommands

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorCommands.cpp, строка 71 · function

```
UE::Geometry::FUVEditorToolActionCommands::FUVEditorToolActionCommands()
```

Границы Ctags · строки 71–79

```
78 Пустое тело функции.
```

<a id="sym-182562"></a>

## UE::Geometry::FUVEditorToolActionCommands::GetToolDefaultObjectList

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorCommands.cpp, строка 80 · function

```
void UE::Geometry::FUVEditorToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

Границы Ctags · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-182563"></a>

## UE::Geometry::FUVEditorToolActionCommands::RegisterAllToolActions

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorCommands.cpp, строка 83 · function

```
void UE::Geometry::FUVEditorToolActionCommands::RegisterAllToolActions()
```

Передаёт управление UE::Geometry::FUVEditorBrushSelectToolCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 83–86

```
85 Вызывает UE::Geometry::FUVEditorBrushSelectToolCommands::Register()
```

<a id="sym-182564"></a>

## UE::Geometry::FUVEditorToolActionCommands::UnregisterAllToolActions

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorCommands.cpp, строка 87 · function

```
void UE::Geometry::FUVEditorToolActionCommands::UnregisterAllToolActions()
```

Передаёт управление UE::Geometry::FUVEditorBrushSelectToolCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 87–90

```
89 Вызывает UE::Geometry::FUVEditorBrushSelectToolCommands::Unregister()
```

<a id="sym-182565"></a>

## UE::Geometry::FUVEditorToolActionCommands::UpdateToolCommandBinding

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorCommands.cpp, строка 91 · function

```
void UE::Geometry::FUVEditorToolActionCommands::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind)
```

Границы Ctags · строки 91–101

```
93 Операция — #define UPDATE_BINDING(CommandsType) if (!bUnbind) \ CommandsType::Get().BindCommandsForCurrentTool(UICommandList, Tool); \ else CommandsType::Get().UnbindActiveCommands(UICommandList);
97 Если (ExactCast<UUVEditorBrushSelectTool>(Tool))
99   Вызывает UPDATE_BINDING(UE::Geometry::FUVEditorBrushSelectToolCommands)
```

<a id="sym-182566"></a>

## DistortionMetrics::Triangle2DArea

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 28 · function

```
double DistortionMetrics::Triangle2DArea(FVector2f p1,FVector2f p2,FVector2f p3)
```

AST · строки 28–31

```
30 Возвращает FMath::Abs(((p2.X - p1.X) * (p3.Y - p1.Y) - (p3.X - p1.X) * (p2.Y - p1.Y)) / 2.0)
```

<a id="sym-182567"></a>

## DistortionMetrics::Triangle3DArea

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 33 · function

```
double DistortionMetrics::Triangle3DArea(FVector3d q1,FVector3d q2,FVector3d q3)
```

AST · строки 33–41

```
35 Объявляет — FVector3d Q1 = FVector3d(q2.X - q1.X, q2.Y - q1.Y, q2.Z - q1.Z);
36 Объявляет — FVector3d Q2 = FVector3d(q3.X - q1.X, q3.Y - q1.Y, q3.Z - q1.Z);
38 Объявляет — FVector3d U = Q1.Cross(Q2);
40 Возвращает U.Length() / 2.0
```

<a id="sym-182568"></a>

## DistortionMetrics::ReedBeta

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 43 · function

```
double DistortionMetrics::ReedBeta(const FDynamicMesh3 & Mesh,int UVChannel,int Tid)
```

AST · строки 43–46

```
45 Возвращает 1 - FUVMetrics::ReedBeta(Mesh, UVChannel, Tid)
```

<a id="sym-182569"></a>

## DistortionMetrics::Sander

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 48 · function

```
double DistortionMetrics::Sander(const FDynamicMesh3 & Mesh,int UVChannel,int Tid,bool bUseL2)
```

AST · строки 48–51

```
50 Возвращает 2.0 - FMath::Clamp(FUVMetrics::Sander(Mesh, UVChannel, Tid, bUseL2), 1.0, 2.0)
```

<a id="sym-182570"></a>

## DistortionMetrics::TexelDensity

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 53 · function

```
double DistortionMetrics::TexelDensity(const FDynamicMesh3 & Mesh,int UVChannel,int Tid,int32 MapSize,float TargetTexelDensity)
```

AST · строки 53–64

```
55 Объявляет — double Density = FUVMetrics::TexelDensity(Mesh, UVChannel, Tid, MapSize);
61 Объявляет — double DensityDifference = FMath::Abs(TargetTexelDensity - Density);
62 Объявляет — double DensityRatio = DensityDifference < (TargetTexelDensity / 2.0f) ? DensityDifference / TargetTexelDensity : 0.5;
63 Возвращает DensityRatio * FMath::Sign(TargetTexelDensity - Density)
```

<a id="sym-182571"></a>

## UUVEditorDistortionVisualization::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 69 · function

```
void UUVEditorDistortionVisualization::Initialize()
```

AST · строки 69–84

```
71 Записывает в Settings значение NewObject<UUVEditorDistortionVisualizationProperties>(this)
72 Вызывает Settings->WatchProperty(Settings->bVisible, [this](bool) { bSettingsModified = true; })
73 Вызывает Settings->WatchProperty(Settings->Metric, [this](EDistortionMetric) { bSettingsModified = true; })
74 Вызывает Settings->WatchProperty(Settings->MapSize, [this](int32) { bSettingsModified = true; })
75 Вызывает Settings->WatchProperty(Settings->TargetTexelDensity, [this](float) { bSettingsModified = true; })
76 Вызывает Settings->WatchProperty(Settings->bCompareToAverageDensity, [this](bool) { bSettingsModified = true; })
77 Вызывает Settings->WatchProperty(Settings->bRespectUDIMTextureResolutions, [this](bool) { bSettingsModified = true; })
78 Вызывает Settings->WatchProperty(Settings->PerUDIMTextureResolution, [this](const TMap<int32, int32>&) { bSettingsModified = true; }, [this](const TMap<int32, int32>& A, const TMap<int32, int32>& B) -> bool { return !A.OrderIndependentCompareEqual(B); })
81 Записывает в bSettingsModified значение false
83 Вызывает PerTargetAverageTexelDensity.SetNum(Targets.Num())
```

<a id="sym-182572"></a>

## UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0102

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 72 · function

```
UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0102(bool)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [this]
72 Записывает в bSettingsModified значение true
```

<a id="sym-182573"></a>

## UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0202

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 73 · function

```
UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0202(EDistortionMetric)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [this]
73 Записывает в bSettingsModified значение true
```

<a id="sym-182574"></a>

## UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0302

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 74 · function

```
UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0302(int32)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Записывает в bSettingsModified значение true
```

<a id="sym-182575"></a>

## UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0402

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 75 · function

```
UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0402(float)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [this]
75 Записывает в bSettingsModified значение true
```

<a id="sym-182576"></a>

## UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0502

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 76 · function

```
UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0502(bool)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [this]
76 Записывает в bSettingsModified значение true
```

<a id="sym-182577"></a>

## UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0602

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 77 · function

```
UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0602(bool)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [this]
77 Записывает в bSettingsModified значение true
```

<a id="sym-182578"></a>

## UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0702

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 79 · function

```
UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0702(const TMap<int32, int32>&)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [this]
79 Записывает в bSettingsModified значение true
```

<a id="sym-182579"></a>

## UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0802

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 80 · function

```
bool UUVEditorDistortionVisualization::Initialize::__anonc89d4c9c0802(const TMap<int32, int32>& A, const TMap<int32, int32>& B)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this]
80 Возвращает !A.OrderIndependentCompareEqual(B)
```

<a id="sym-182580"></a>

## UUVEditorDistortionVisualization::ComputeInitialMeshSurfaceAreas

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 86 · function

```
void UUVEditorDistortionVisualization::ComputeInitialMeshSurfaceAreas()
```

AST · строки 86–146

```
88 Объявляет — double WorldSpaceSurfaceArea = 0.0;
89 Объявляет — double UVSpaceSurfaceArea = 0.0;
90 Объявляет — FVector3d q1, q2, q3;
91 Объявляет — FVector2f p1, p2, p3;
93 Записывает в MaximumTileTextureResolution значение 1000
94 Если (Settings->bRespectUDIMTextureResolutions && !Settings->PerUDIMTextureResolution.IsEmpty())
96   Записывает в MaximumTileTextureResolution значение 0
97   Перебор — for (TPair<int32, int32>& TileResolution : Settings->PerUDIMTextureResolution)
99     Записывает в MaximumTileTextureResolution значение FMath::Max(MaximumTileTextureResolution, TileResolution.Value)
103 Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
105   Объявляет — TMap<int32, double> WorldSpaceSurfaceAreaPerTileResolution;
106   Объявляет — TMap<int32, double> UVSpaceSurfaceAreaPerTileResolution;
107   Объявляет — TMap<int32, double> AverageDensityPerTileResolution;
108   Объявляет — TMap<int32, int32> CountPerTileResolution;
110   Объявляет — TObjectPtr<UUVEditorToolMeshInput>& Target = Targets[TargetIndex];
111   Цикл — for (int32 Tid = 0; Tid < Target->AppliedCanonical->TriangleCount(); ++Tid)
113     Объявляет — const int32* TileTextureResolution = nullptr;
114     Если (Settings->bRespectUDIMTextureResolutions)
116       Объявляет — TArray<int32> TidsToClassify;
117       Вызывает TidsToClassify.Add(Tid)
118       Объявляет — FVector2i UDIMCoords = FDynamicMeshUDIMClassifier::ClassifyTrianglesToUDIM(Target->AppliedCanonical->Attributes()->GetUVLayer(Target->UVLayerIndex), TidsToClassify);
119       Объявляет — int32 UDIMBlockIndex = UE::TextureUtilitiesCommon::GetUDIMIndex(UDIMCoords.X, UDIMCoords.Y);
120       Записывает в TileTextureResolution значение Settings->PerUDIMTextureResolution.Find(UDIMBlockIndex)
122     Если (!TileTextureResolution)
124       Записывает в TileTextureResolution значение &MaximumTileTextureResolution
128     Вызывает Target->AppliedCanonical->GetTriVertices(Tid, q1, q2, q3)
129     Вызывает Target->AppliedCanonical->Attributes()->GetUVLayer(Target->UVLayerIndex)->GetTriElements(Tid, p1, p2, p3)
131     Обновляет WorldSpaceSurfaceAreaPerTileResolution.FindOrAdd(*TileTextureResolution) операцией += с DistortionMetrics::Triangle3DArea(q1,q2,q3)
132     Обновляет UVSpaceSurfaceAreaPerTileResolution.FindOrAdd(*TileTextureResolution) операцией += с DistortionMetrics::Triangle2DArea(p1, p2, p3)
133     Операция — CountPerTileResolution.FindOrAdd(*TileTextureResolution)++
135     Обновляет AverageDensityPerTileResolution.FindOrAdd(*TileTextureResolution) операцией += с (DistortionMetrics::Triangle2DArea(p1, p2, p3) / DistortionMetrics::Triangle3DArea(q1, q2, q3))
137   Объявляет — TArray<int32> Resolutions;
138   Вызывает WorldSpaceSurfaceAreaPerTileResolution.GenerateKeyArray(Resolutions)
139   Записывает в PerTargetAverageTexelDensity[TargetIndex] значение 0.0
140   Перебор — for (int32 Resolution : Resolutions)
142     Обновляет PerTargetAverageTexelDensity[TargetIndex] операцией += с Resolution * FMath::Sqrt(AverageDensityPerTileResolution[Resolution] / CountPerTileResolution[Resolution])
144   Обновляет PerTargetAverageTexelDensity[TargetIndex] операцией /= с Resolutions.Num()
```

<a id="sym-182581"></a>

## UUVEditorDistortionVisualization::Shutdown

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 148 · function

```
void UUVEditorDistortionVisualization::Shutdown()
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-182582"></a>

## UUVEditorDistortionVisualization::OnTick

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 152 · function

```
void UUVEditorDistortionVisualization::OnTick(float DeltaTime)
```

AST · строки 152–160

```
155 Если (bSettingsModified)
157   Вызывает UpdateVisibility()
158   Записывает в bSettingsModified значение false
```

<a id="sym-182583"></a>

## UUVEditorDistortionVisualization::UpdateVisibility

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 162 · function

```
void UUVEditorDistortionVisualization::UpdateVisibility()
```

AST · строки 162–182

```
164 Если (Settings->bVisible && Settings->Metric == EDistortionMetric::TexelDensity)
166   Вызывает ComputeInitialMeshSurfaceAreas()
169 Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
171   Объявляет — TObjectPtr<UUVEditorToolMeshInput>& Target = Targets[TargetIndex];
173   Если (Settings->bVisible)
175     Вызывает ConfigureMeshColorsForTarget(TargetIndex)
177   Иначе
179     Вызывает Target->UnwrapPreview->PreviewMesh->ClearTriangleColorFunction(UPreviewMesh::ERenderUpdateMode::FastUpdate)
```

<a id="sym-182584"></a>

## UUVEditorDistortionVisualization::ConfigureMeshColorsForTarget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 184 · function

```
void UUVEditorDistortionVisualization::ConfigureMeshColorsForTarget(int32 TargetIndex)
```

AST · строки 184–197

```
186 Объявляет — TObjectPtr<UUVEditorToolMeshInput>& Target = Targets[TargetIndex];
188 Вызывает Target->UnwrapPreview->PreviewMesh->SetTriangleColorFunction([this, &Target, TargetIndex](const FDynamicMesh3* Mesh, int Tid) { FColor TidDistortionColor; Target->AppliedPreview->PreviewMesh->ProcessMesh([this, &TidDistortionColor, Tid, &Target, TargetIndex](const FDynamicMesh3& AppliedMesh) { TidDistortionColor = GetDistortionColorForTriangle(AppliedMesh, Target->UVLayerIndex, Tid, PerTargetAverageTexelDensity[TargetIndex]); }); return TidDistortionColor; }, UPreviewMesh::ERenderUpdateMode::FastUpdate)
```

<a id="sym-182585"></a>

## UUVEditorDistortionVisualization::ConfigureMeshColorsForTarget::__anonc89d4c9c0902

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 189 · function

```
UUVEditorDistortionVisualization::ConfigureMeshColorsForTarget::__anonc89d4c9c0902(const FDynamicMesh3* Mesh, int Tid)
```

Лямбда AST · строки 189–196

```
188 Захват лямбды — [this, &Target, TargetIndex]
190 Объявляет — FColor TidDistortionColor;
191 Вызывает Target->AppliedPreview->PreviewMesh->ProcessMesh([this, &TidDistortionColor, Tid, &Target, TargetIndex](const FDynamicMesh3& AppliedMesh) { TidDistortionColor = GetDistortionColorForTriangle(AppliedMesh, Target->UVLayerIndex, Tid, PerTargetAverageTexelDensity[TargetIndex]); })
195 Возвращает TidDistortionColor
```

<a id="sym-182586"></a>

## UUVEditorDistortionVisualization::ConfigureMeshColorsForTarget::__anonc89d4c9c0902::__anonc89d4c9c0a02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 192 · function

```
UUVEditorDistortionVisualization::ConfigureMeshColorsForTarget::__anonc89d4c9c0902::__anonc89d4c9c0a02(const FDynamicMesh3& AppliedMesh)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [this, &TidDistortionColor, Tid, &Target, TargetIndex]
193 Записывает в TidDistortionColor значение GetDistortionColorForTriangle(AppliedMesh, Target->UVLayerIndex, Tid, PerTargetAverageTexelDensity[TargetIndex])
```

<a id="sym-182587"></a>

## UUVEditorDistortionVisualization::GetDistortionColorForTriangle

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorDistortionVisualization.cpp, строка 199 · function

```
FColor UUVEditorDistortionVisualization::GetDistortionColorForTriangle(const FDynamicMesh3 & Mesh,int UVChannel,int Tid,double TargetAverageTexelDensity)
```

AST · строки 199–248

```
201 Объявляет — double MetricValue = 0;
202 Объявляет — FColor BackgroundColor = FColor::Black;
204 Выбор ветви — switch (Settings->Metric)
206   Ветка EDistortionMetric::ReedBeta
207     Записывает в MetricValue значение DistortionMetrics::ReedBeta(Mesh, UVChannel, Tid)
208     Записывает в BackgroundColor значение FUVEditorUXSettings::MakeCividisColorFromScalar(MetricValue)
209     Выходит из ближайшего цикла или switch — break;
210   Ветка EDistortionMetric::Sander_L2
211     Записывает в MetricValue значение DistortionMetrics::Sander(Mesh, UVChannel, Tid, true)
212     Записывает в BackgroundColor значение FUVEditorUXSettings::MakeCividisColorFromScalar(MetricValue)
213     Выходит из ближайшего цикла или switch — break;
214   Ветка EDistortionMetric::Sander_LInf
215     Записывает в MetricValue значение DistortionMetrics::Sander(Mesh, UVChannel, Tid, false)
216     Записывает в BackgroundColor значение FUVEditorUXSettings::MakeCividisColorFromScalar(MetricValue)
217     Выходит из ближайшего цикла или switch — break;
218   Ветка EDistortionMetric::TexelDensity
220     Объявляет — int32* TileTextureResolution = nullptr;
221     Если (Settings->bRespectUDIMTextureResolutions)
223       Объявляет — TArray<int32> TidsToClassify;
224       Вызывает TidsToClassify.Add(Tid)
225       Объявляет — FVector2i UDIMCoords = FDynamicMeshUDIMClassifier::ClassifyTrianglesToUDIM(Mesh.Attributes()->GetUVLayer(UVChannel), TidsToClassify);
226       Объявляет — int32 UDIMBlockIndex = UE::TextureUtilitiesCommon::GetUDIMIndex(UDIMCoords.X, UDIMCoords.Y);
227       Записывает в TileTextureResolution значение Settings->PerUDIMTextureResolution.Find(UDIMBlockIndex)
230     Если (Settings->bCompareToAverageDensity)
232       Записывает в MetricValue значение DistortionMetrics::TexelDensity(Mesh, UVChannel, Tid, TileTextureResolution ? *TileTextureResolution : MaximumTileTextureResolution /* Use some artifical "pixel density" here to avoid small numbers */, TargetAverageTexelDensity)
234     Иначе
236       Записывает в MetricValue значение DistortionMetrics::TexelDensity(Mesh, UVChannel, Tid, TileTextureResolution ? *TileTextureResolution : Settings->MapSize, Settings->TargetTexelDensity)
238     Записывает в BackgroundColor значение FUVEditorUXSettings::MakeTurboColorFromScalar(MetricValue)
240     Выходит из ближайшего цикла или switch — break;
241   Ветка default
242     Вызывает ensure(false)
246 Возвращает BackgroundColor
```

<a id="sym-182588"></a>

## UVEditorModeLocals::GetCameraState

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 84 · function

```
void UVEditorModeLocals::GetCameraState(const FEditorViewportClient & ViewportClientIn,FViewCameraState & CameraStateOut)
```

AST · строки 84–98

```
86 Объявляет — FViewportCameraTransform ViewTransform = ViewportClientIn.GetViewTransform();
87 Записывает в CameraStateOut.bIsOrthographic значение false
88 Записывает в CameraStateOut.bIsVR значение false
89 Записывает в CameraStateOut.Position значение ViewTransform.GetLocation()
90 Записывает в CameraStateOut.HorizontalFOVDegrees значение ViewportClientIn.ViewFOV
91 Записывает в CameraStateOut.AspectRatio значение ViewportClientIn.AspectRatio
95 Объявляет — FRotator ViewRotation = (ViewportClientIn.bUsingOrbitCamera) ? ViewTransform.ComputeOrbitMatrix().InverseFast().Rotator() : ViewTransform.GetRotation();
97 Записывает в CameraStateOut.Orientation значение ViewRotation.Quaternion()
```

<a id="sym-182589"></a>

## UVEditorModeLocals::FUVEditorBeginToolChange::Apply

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 107 · function

```
void UVEditorModeLocals::FUVEditorBeginToolChange::Apply(UObject * Object)
```

AST · строки 107–110

```
108 Пустое тело функции.
```

<a id="sym-182590"></a>

## UVEditorModeLocals::FUVEditorBeginToolChange::Revert

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 112 · function

```
void UVEditorModeLocals::FUVEditorBeginToolChange::Revert(UObject * Object)
```

AST · строки 112–122

```
114 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(Object);
117 Если (Mode && !Mode->IsDefaultToolActive())
119   Вызывает Mode->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
120   Вызывает Mode->ActivateDefaultTool()
```

<a id="sym-182591"></a>

## UVEditorModeLocals::FUVEditorBeginToolChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 124 · function

```
bool UVEditorModeLocals::FUVEditorBeginToolChange::HasExpired(UObject * Object) const
```

AST · строки 124–129

```
127 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(Object);
128 Возвращает !(Mode && Mode->IsActive() && !Mode->IsDefaultToolActive())
```

<a id="sym-182592"></a>

## UVEditorModeLocals::FUVEditorBeginToolChange::ToString

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 131 · function

```
FString UVEditorModeLocals::FUVEditorBeginToolChange::ToString() const
```

Возвращает результат TEXT с аргументами "UVEditorModeLocals::FUVEditorBeginToolChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает TEXT("UVEditorModeLocals::FUVEditorBeginToolChange")
```

<a id="sym-182593"></a>

## UVEditorModeLocals::FInputObjectUVLayerChange::FInputObjectUVLayerChange

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 143 · function

```
UVEditorModeLocals::FInputObjectUVLayerChange::FInputObjectUVLayerChange(int32 AssetIDIn,int32 OldUVLayerIndexIn,int32 NewUVLayerIndexIn)
```

AST · строки 143–148

```
144 Инициализирует — : AssetID(AssetIDIn) , OldUVLayerIndex(OldUVLayerIndexIn) , NewUVLayerIndex(NewUVLayerIndexIn)
147 Пустое тело функции.
```

<a id="sym-182594"></a>

## UVEditorModeLocals::FInputObjectUVLayerChange::Apply

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 150 · function

```
void UVEditorModeLocals::FInputObjectUVLayerChange::Apply(UObject * Object)
```

AST · строки 150–154

```
152 Объявляет — UUVEditorMode* UVEditorMode = Cast<UUVEditorMode>(Object);
153 Вызывает UVEditorMode->ChangeInputObjectLayer(AssetID, NewUVLayerIndex)
```

<a id="sym-182595"></a>

## UVEditorModeLocals::FInputObjectUVLayerChange::Revert

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 156 · function

```
void UVEditorModeLocals::FInputObjectUVLayerChange::Revert(UObject * Object)
```

AST · строки 156–160

```
158 Объявляет — UUVEditorMode* UVEditorMode = Cast<UUVEditorMode>(Object);
159 Вызывает UVEditorMode->ChangeInputObjectLayer(AssetID, OldUVLayerIndex)
```

<a id="sym-182596"></a>

## UVEditorModeLocals::FInputObjectUVLayerChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 162 · function

```
bool UVEditorModeLocals::FInputObjectUVLayerChange::HasExpired(UObject * Object) const
```

AST · строки 162–166

```
164 Объявляет — UUVEditorMode* UVEditorMode = Cast<UUVEditorMode>(Object);
165 Возвращает !(UVEditorMode && UVEditorMode->IsActive())
```

<a id="sym-182597"></a>

## UVEditorModeLocals::FInputObjectUVLayerChange::ToString

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 168 · function

```
FString UVEditorModeLocals::FInputObjectUVLayerChange::ToString() const
```

Возвращает результат TEXT с аргументами "UVEditorModeLocals::FInputObjectUVLayerChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает TEXT("UVEditorModeLocals::FInputObjectUVLayerChange")
```

<a id="sym-182598"></a>

## UVEditorModeLocals::InitializeAssetNames

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 179 · function

```
void UVEditorModeLocals::InitializeAssetNames(const TArray<TObjectPtr<UToolTarget>> & ToolTargets,TArray<FString> & AssetNamesOut)
```

AST · строки 179–187

```
181 Вызывает AssetNamesOut.Reset(ToolTargets.Num())
183 Перебор — for (const TObjectPtr<UToolTarget>& ToolTarget : ToolTargets)
185   Вызывает AssetNamesOut.Add(UE::ToolTarget::GetHumanReadableName(ToolTarget))
```

<a id="sym-182599"></a>

## UVEditorModeChange::FApplyChangesChange::FApplyChangesChange

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 199 · function

```
UVEditorModeChange::FApplyChangesChange::FApplyChangesChange(TSet<int32> OriginalModifiedAssetIDsIn)
```

AST · строки 199–202

```
200 Инициализирует — : OriginalModifiedAssetIDs(OriginalModifiedAssetIDsIn)
201 Пустое тело функции.
```

<a id="sym-182600"></a>

## UVEditorModeChange::FApplyChangesChange::Apply

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 204 · function

```
void UVEditorModeChange::FApplyChangesChange::Apply(UObject * Object)
```

AST · строки 204–208

```
206 Объявляет — UUVEditorMode* UVEditorMode = Cast<UUVEditorMode>(Object);
207 Вызывает UVEditorMode->ModifiedAssetIDs.Reset()
```

<a id="sym-182601"></a>

## UVEditorModeChange::FApplyChangesChange::Revert

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 210 · function

```
void UVEditorModeChange::FApplyChangesChange::Revert(UObject * Object)
```

AST · строки 210–214

```
212 Объявляет — UUVEditorMode* UVEditorMode = Cast<UUVEditorMode>(Object);
213 Записывает в UVEditorMode->ModifiedAssetIDs значение OriginalModifiedAssetIDs
```

<a id="sym-182602"></a>

## UVEditorModeChange::FApplyChangesChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 216 · function

```
bool UVEditorModeChange::FApplyChangesChange::HasExpired(UObject * Object) const
```

AST · строки 216–220

```
218 Объявляет — UUVEditorMode* UVEditorMode = Cast<UUVEditorMode>(Object);
219 Возвращает !(UVEditorMode && UVEditorMode->IsActive())
```

<a id="sym-182603"></a>

## UVEditorModeChange::FApplyChangesChange::ToString

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 222 · function

```
FString UVEditorModeChange::FApplyChangesChange::ToString() const
```

Возвращает результат TEXT с аргументами "UVEditorModeLocals::FApplyChangesChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает TEXT("UVEditorModeLocals::FApplyChangesChange")
```

<a id="sym-182604"></a>

## UUVEditorMode::GetToolTargetRequirements

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 232 · function

```
const FToolTargetTypeRequirements & UUVEditorMode::GetToolTargetRequirements()
```

Границы Ctags · строки 232–241

```
234 Объявляет — static const FToolTargetTypeRequirements ToolTargetRequirements = FToolTargetTypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UDynamicMeshProvider::StaticClass() });
240 Возвращает ToolTargetRequirements
```

<a id="sym-182605"></a>

## UUVEditorUDIMProperties::PostAction

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 243 · function

```
void UUVEditorUDIMProperties::PostAction(EUVEditorModeActions Action)
```

AST · строки 243–253

```
245 Если (Action == EUVEditorModeActions::ConfigureUDIMsFromTexture)
247   Вызывает UpdateActiveUDIMsFromTexture()
249 Если (Action == EUVEditorModeActions::ConfigureUDIMsFromAsset)
251   Вызывает UpdateActiveUDIMsFromAsset()
```

<a id="sym-182606"></a>

## UUVEditorUDIMProperties::GetAssetNames

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 255 · function

```
const TArray<FString> & UUVEditorUDIMProperties::GetAssetNames()
```

Границы Ctags · строки 255–258

```
257 Возвращает UVAssetNames
```

<a id="sym-182607"></a>

## UUVEditorUDIMProperties::AssetByIndex

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 260 · function

```
int32 UUVEditorUDIMProperties::AssetByIndex() const
```

Возвращает результат UVAssetNames.Find с аргументами UDIMSourceAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает UVAssetNames.Find(UDIMSourceAsset)
```

<a id="sym-182608"></a>

## UUVEditorUDIMProperties::InitializeAssets

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 265 · function

```
void UUVEditorUDIMProperties::InitializeAssets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

AST · строки 265–273

```
267 Вызывает UVAssetNames.Reset(TargetsIn.Num())
269 Цикл — for (int i = 0; i < TargetsIn.Num(); ++i)
271   Вызывает UVAssetNames.Add(UE::ToolTarget::GetHumanReadableName(TargetsIn[i]->SourceTarget))
```

<a id="sym-182609"></a>

## UUVEditorUDIMProperties::UpdateActiveUDIMsFromTexture

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 275 · function

```
void UUVEditorUDIMProperties::UpdateActiveUDIMsFromTexture()
```

AST · строки 275–293

```
277 Вызывает ActiveUDIMs.Empty()
278 Если (UDIMSourceTexture && UDIMSourceTexture->IsCurrentlyVirtualTextured() && UDIMSourceTexture->Source.GetNumBlocks() > 1)
280   Цикл — for (int32 Block = 0; Block < UDIMSourceTexture->Source.GetNumBlocks(); ++Block)
282     Объявляет — FTextureSourceBlock SourceBlock;
283     Вызывает UDIMSourceTexture->Source.GetBlock(Block, SourceBlock)
285     Вызывает ActiveUDIMs.Add(FUDIMSpecifier({ UE::TextureUtilitiesCommon::GetUDIMIndex(SourceBlock.BlockX, SourceBlock.BlockY), SourceBlock.BlockX, SourceBlock.BlockY, FMath::Min(SourceBlock.SizeX, SourceBlock.SizeY) }))
289 Вызывает CheckAndUpdateWatched()
292 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-182610"></a>

## UUVEditorUDIMProperties::UpdateActiveUDIMsFromAsset

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 295 · function

```
void UUVEditorUDIMProperties::UpdateActiveUDIMsFromAsset()
```

AST · строки 295–304

```
297 Вызывает ActiveUDIMs.Empty()
298 Объявляет — int32 AssetID = AssetByIndex();
299 Вызывает ParentMode->PopulateUDIMsByAsset(AssetID, ActiveUDIMs)
300 Вызывает CheckAndUpdateWatched()
303 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-182611"></a>

## UUVEditorMode::UUVEditorMode

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 306 · function

```
UUVEditorMode::UUVEditorMode()
```

AST · строки 306–313

```
308 Записывает в Info значение FEditorModeInfo( EM_UVEditorModeId, LOCTEXT("UVEditorModeName", "UV"), FSlateIcon(), false)
```

<a id="sym-182612"></a>

## UUVEditorMode::GetUVMeshScalingFactor

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 315 · function

```
double UUVEditorMode::GetUVMeshScalingFactor()
```

AST · строки 315–317

```
316 Возвращает FUVEditorUXSettings::UVMeshScalingFactor
```

<a id="sym-182613"></a>

## UUVEditorMode::Enter

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 319 · function

```
void UUVEditorMode::Enter()
```

AST · строки 319–578

```
321 Вызывает Super::Enter()
323 Записывает в bPIEModeActive значение false
324 Если (GEditor->PlayWorld != NULL || GEditor->bIsSimulatingInEditor)
326   Записывает в bPIEModeActive значение true
327   Вызывает SetSimulationWarning(true)
330 Записывает в BeginPIEDelegateHandle значение FEditorDelegates::PreBeginPIE.AddLambda([this](bool bSimulating) { bPIEModeActive = true; SetSimulationWarning(true); })
336 Записывает в EndPIEDelegateHandle значение FEditorDelegates::EndPIE.AddLambda([this](bool bSimulating) { bPIEModeActive = false; ActivateDefaultTool(); SetSimulationWarning(false); })
343 Записывает в CancelPIEDelegateHandle значение FEditorDelegates::CancelPIE.AddLambda([this]() { bPIEModeActive = false; ActivateDefaultTool(); SetSimulationWarning(false); })
350 Записывает в PostSaveWorldDelegateHandle значение FEditorDelegates::PostSaveWorldWithContext.AddLambda([this](UWorld*, FObjectPostSaveContext) { ActivateDefaultTool(); })
357 Вызывает GetInteractiveToolsContext()->OnRender.AddUObject(this, &UUVEditorMode::Render)
358 Вызывает GetInteractiveToolsContext()->OnDrawHUD.AddUObject(this, &UUVEditorMode::DrawHUD)
361 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
362 Объявляет — UUVEditorInitializationContext* InitContext = ContextStore->FindContext<UUVEditorInitializationContext>();
363 Объявляет — UUVToolLivePreviewAPI* LivePreviewAPI = ContextStore->FindContext<UUVToolLivePreviewAPI>();
364 Если (ensure(InitContext && InitContext->LivePreviewITC.IsValid() && LivePreviewAPI))
366   Записывает в LivePreviewITC значение InitContext->LivePreviewITC
367   Вызывает LivePreviewITC->OnRender.AddWeakLambda(this, [this, LivePreviewAPI](IToolsContextRenderAPI* RenderAPI) { if (LivePreviewAPI->IsValidLowLevel()) { LivePreviewAPI->OnRender.Broadcast(RenderAPI); } // This could have been attached to the LivePreviewAPI delegate the way that tools might do it, // but might as well do the call ourselves. Same for DrawHUD. if (SelectionAPI) { SelectionAPI->LivePreviewRender(RenderAPI); } })
381   Вызывает LivePreviewITC->OnDrawHUD.AddWeakLambda(this, [this, LivePreviewAPI](FCanvas* Canvas, IToolsContextRenderAPI* RenderAPI) { if (LivePreviewAPI->IsValidLowLevel()) { LivePreviewAPI->OnDrawHUD.Broadcast(Canvas, RenderAPI); } if (SelectionAPI) { SelectionAPI->LivePreviewDrawHUD(Canvas, RenderAPI); } })
394   Записывает в LivePreviewToolkitCommands значение InitContext->LivePreviewToolkitCommands
397 Вызывает InitializeModeContexts()
398 Вызывает InitializeTargets()
403 Вызывает GetInteractiveToolsContext()->SetForceCombinedGizmoMode(true)
405 Записывает в BackgroundVisualization значение NewObject<UUVEditorBackgroundPreview>(this)
406 Вызывает BackgroundVisualization->CreateInWorld(GetWorld(), FTransform::Identity)
408 Вызывает BackgroundVisualization->Settings->WatchProperty(BackgroundVisualization->Settings->bVisible, [this](bool IsVisible) { UpdateTriangleMaterialBasedOnDisplaySettings(); })
413 Вызывает BackgroundVisualization->OnBackgroundMaterialChange.AddWeakLambda(this, [this](TObjectPtr<UMaterialInstanceDynamic> MaterialInstance) { UpdatePreviewMaterialBasedOnBackground(); })
418 Вызывает PropertyObjectsToTick.Add(BackgroundVisualization->Settings)
420 Записывает в DistortionVisualization значение NewObject<UUVEditorDistortionVisualization>(this)
421 Записывает в DistortionVisualization->Targets значение ToolInputObjects
422 Вызывает DistortionVisualization->Initialize()
425 Вызывает DistortionVisualization->Settings->WatchProperty(DistortionVisualization->Settings->bVisible, [this](bool IsVisible) { UpdateTriangleMaterialBasedOnDisplaySettings(); })
430 Вызывает PropertyObjectsToTick.Add(DistortionVisualization->Settings)
432 Записывает в UVEditorGridProperties значение NewObject <UUVEditorGridProperties>(this)
434 Вызывает UVEditorGridProperties->WatchProperty(UVEditorGridProperties->bDrawGrid, [this](bool bDrawGrid) { UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore(); UUVTool2DViewportAPI* UVTool2DViewportAPI = ContextStore->FindContext<UUVTool2DViewportAPI>(); if (UVTool2DViewportAPI) { UVTool2DViewportAPI->SetDrawGrid(bDrawGrid, true); } })
444 Вызывает UVEditorGridProperties->WatchProperty(UVEditorGridProperties->bDrawRulers, [this](bool bDrawRulers) { UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore(); UUVTool2DViewportAPI* UVTool2DViewportAPI = ContextStore->FindContext<UUVTool2DViewportAPI>(); if (UVTool2DViewportAPI) { UVTool2DViewportAPI->SetDrawRulers(bDrawRulers, true); } })
454 Вызывает PropertyObjectsToTick.Add(UVEditorGridProperties)
456 Записывает в UVEditorUnwrappedUXProperties значение NewObject<UUVEditorUnwrappedUXProperties>(this)
458 Вызывает UVEditorUnwrappedUXProperties->BoundaryLineColors.Reserve(ToolInputObjects.Num())
460 Цикл — for (int ObjIndex = 0; ObjIndex < ToolInputObjects.Num(); ObjIndex++)
462   Вызывает UVEditorUnwrappedUXProperties->BoundaryLineColors.Add(ToolInputObjects[ObjIndex]->WireframeDisplay->Settings->BoundaryEdgeColor)
464 Записывает в UVEditorUnwrappedUXProperties->BoundaryLineThickness значение FUVEditorUXSettings::BoundaryEdgeThickness
465 Записывает в UVEditorUnwrappedUXProperties->WireframeThickness значение FUVEditorUXSettings::WireframeThickness
467 Вызывает UVEditorUnwrappedUXProperties->WatchProperty(UVEditorUnwrappedUXProperties->BoundaryLineColors, [this](const TArray<FColor>& EdgeColors) { for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID) { ToolInputObjects[AssetID]->WireframeDisplay->Settings->BoundaryEdgeColor = EdgeColors[AssetID]; } })
475 Вызывает UVEditorUnwrappedUXProperties->WatchProperty(UVEditorUnwrappedUXProperties->BoundaryLineThickness, [this](const float Thickness) { for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID) { ToolInputObjects[AssetID]->WireframeDisplay->WireframeComponent->BoundaryEdgeThickness = Thickness; ToolInputObjects[AssetID]->WireframeDisplay->WireframeComponent->UpdateWireframe(); } })
484 Вызывает UVEditorUnwrappedUXProperties->WatchProperty(UVEditorUnwrappedUXProperties->WireframeThickness, [this](const float WireframeThickness) { for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID) { ToolInputObjects[AssetID]->WireframeDisplay->WireframeComponent->WireframeThickness = WireframeThickness; ToolInputObjects[AssetID]->WireframeDisplay->WireframeComponent->UpdateWireframe(); } })
493 Вызывает PropertyObjectsToTick.Add(UVEditorUnwrappedUXProperties)
495 Записывает в UVEditorLivePreviewUXProperties значение NewObject<UUVEditorLivePreviewUXProperties>(this)
498 Записывает в UVEditorLivePreviewUXProperties->SelectionColor значение FUVEditorUXSettings::SelectionTriangleWireframeColor
499 Записывает в UVEditorLivePreviewUXProperties->SelectionLineThickness значение FUVEditorUXSettings::LivePreviewHighlightThickness
500 Записывает в UVEditorLivePreviewUXProperties->SelectionPointSize значение FUVEditorUXSettings::LivePreviewHighlightPointSize
502 Вызывает UVEditorLivePreviewUXProperties->WatchProperty(UVEditorLivePreviewUXProperties->SelectionColor, [this](const FColor InSelectionLineColor) { UUVToolSelectionAPI::FLivePreviewSelectionUXSettings Settings = UUVToolSelectionAPI::FLivePreviewSelectionUXSettings(); Settings.SelectionColor = InSelectionLineColor; SelectionAPI->SetLivePreviewSelectionUXSettings(Settings); SelectionAPI->RebuildAppliedPreviewHighlight(); })
511 Вызывает UVEditorLivePreviewUXProperties->WatchProperty(UVEditorLivePreviewUXProperties->SelectionLineThickness, [this](const float InLineThickness) { UUVToolSelectionAPI::FLivePreviewSelectionUXSettings Settings = UUVToolSelectionAPI::FLivePreviewSelectionUXSettings(); Settings.LineThickness = InLineThickness; SelectionAPI->SetLivePreviewSelectionUXSettings(Settings); SelectionAPI->RebuildAppliedPreviewHighlight(); })
520 Вызывает UVEditorLivePreviewUXProperties->WatchProperty(UVEditorLivePreviewUXProperties->SelectionPointSize, [this](const float InPointSize) { UUVToolSelectionAPI::FLivePreviewSelectionUXSettings Settings = UUVToolSelectionAPI::FLivePreviewSelectionUXSettings(); Settings.PointSize = InPointSize; SelectionAPI->SetLivePreviewSelectionUXSettings(Settings); SelectionAPI->RebuildAppliedPreviewHighlight(); })
530 Вызывает PropertyObjectsToTick.Add(UVEditorLivePreviewUXProperties)
532 Записывает в UVEditorUDIMProperties значение NewObject< UUVEditorUDIMProperties >(this)
533 Вызывает UVEditorUDIMProperties->Initialize(this)
534 Вызывает UVEditorUDIMProperties->InitializeAssets(ToolInputObjects)
535 Записывает в UDIMsChangedWatcherId значение UVEditorUDIMProperties->WatchProperty(UVEditorUDIMProperties->ActiveUDIMs, [this](const TArray<FUDIMSpecifier>& ActiveUDIMs) { UpdateActiveUDIMs(); }, [](const TArray<FUDIMSpecifier>& ActiveUDIMsOld, const TArray<FUDIMSpecifier>& ActiveUDIMsNew) { TSet<FUDIMSpecifier> NewCopy(ActiveUDIMsNew); TSet<FUDIMSpecifier> OldCopy(ActiveUDIMsOld); if (OldCopy.Num() != NewCopy.Num()) { return true; } TSet<FUDIMSpecifier> Test = OldCopy.Union(NewCopy); if (Test.Num() != OldCopy.Num()) { return true; } return false; })
554 Вызывает PropertyObjectsToTick.Add(UVEditorUDIMProperties)
556 Вызывает RegisterTools()
557 Вызывает RegisterActions()
558 Вызывает ActivateDefaultTool()
561 Если (Toolkit.IsValid())
563   Объявляет — FUVEditorModeToolkit* UVModeToolkit = (FUVEditorModeToolkit*)Toolkit.Get();
564   Вызывает UVModeToolkit->InitializeAfterModeSetup()
567 Если (FEngineAnalytics::IsAvailable())
569   Записывает в AnalyticsLastStartTimestamp значение FDateTime::UtcNow()
571   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
572   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), AnalyticsLastStartTimestamp.ToString()))
574   Вызывает FEngineAnalytics::GetProvider().RecordEvent(UVEditorAnalytics::UVEditorAnalyticsEventName(TEXT("Enter")), Attributes)
577 Записывает в bIsActive значение true
```

<a id="sym-182614"></a>

## UUVEditorMode::Enter::__anoncf59e9000102

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 331 · function

```
UUVEditorMode::Enter::__anoncf59e9000102(bool bSimulating)
```

Лямбда AST · строки 331–334

```
330 Захват лямбды — [this]
332 Записывает в bPIEModeActive значение true
333 Вызывает SetSimulationWarning(true)
```

<a id="sym-182615"></a>

## UUVEditorMode::Enter::__anoncf59e9000202

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 337 · function

```
UUVEditorMode::Enter::__anoncf59e9000202(bool bSimulating)
```

Лямбда AST · строки 337–341

```
336 Захват лямбды — [this]
338 Записывает в bPIEModeActive значение false
339 Вызывает ActivateDefaultTool()
340 Вызывает SetSimulationWarning(false)
```

<a id="sym-182616"></a>

## UUVEditorMode::Enter::__anoncf59e9000302

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 344 · function

```
UUVEditorMode::Enter::__anoncf59e9000302()
```

Лямбда AST · строки 344–348

```
343 Захват лямбды — [this]
345 Записывает в bPIEModeActive значение false
346 Вызывает ActivateDefaultTool()
347 Вызывает SetSimulationWarning(false)
```

<a id="sym-182617"></a>

## UUVEditorMode::Enter::__anoncf59e9000402

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 351 · function

```
UUVEditorMode::Enter::__anoncf59e9000402(UWorld*, FObjectPostSaveContext)
```

Лямбда AST · строки 351–353

```
350 Захват лямбды — [this]
352 Вызывает ActivateDefaultTool()
```

<a id="sym-182618"></a>

## UUVEditorMode::Enter::__anoncf59e9000502

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 368 · function

```
UUVEditorMode::Enter::__anoncf59e9000502(IToolsContextRenderAPI* RenderAPI)
```

Лямбда AST · строки 368–380

```
367 Захват лямбды — [this, LivePreviewAPI]
369 Если (LivePreviewAPI->IsValidLowLevel())
371   Вызывает LivePreviewAPI->OnRender.Broadcast(RenderAPI)
376 Если (SelectionAPI)
378   Вызывает SelectionAPI->LivePreviewRender(RenderAPI)
```

<a id="sym-182619"></a>

## UUVEditorMode::Enter::__anoncf59e9000602

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 382 · function

```
UUVEditorMode::Enter::__anoncf59e9000602(FCanvas* Canvas, IToolsContextRenderAPI* RenderAPI)
```

Лямбда AST · строки 382–392

```
381 Захват лямбды — [this, LivePreviewAPI]
383 Если (LivePreviewAPI->IsValidLowLevel())
385   Вызывает LivePreviewAPI->OnDrawHUD.Broadcast(Canvas, RenderAPI)
388 Если (SelectionAPI)
390   Вызывает SelectionAPI->LivePreviewDrawHUD(Canvas, RenderAPI)
```

<a id="sym-182620"></a>

## UUVEditorMode::Enter::__anoncf59e9000702

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 409 · function

```
UUVEditorMode::Enter::__anoncf59e9000702(bool IsVisible)
```

Лямбда AST · строки 409–411

```
409 Захват лямбды — [this]
410 Вызывает UpdateTriangleMaterialBasedOnDisplaySettings()
```

<a id="sym-182621"></a>

## UUVEditorMode::Enter::__anoncf59e9000802

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 414 · function

```
UUVEditorMode::Enter::__anoncf59e9000802(TObjectPtr<UMaterialInstanceDynamic> MaterialInstance)
```

Лямбда AST · строки 414–416

```
414 Захват лямбды — [this]
415 Вызывает UpdatePreviewMaterialBasedOnBackground()
```

<a id="sym-182622"></a>

## UUVEditorMode::Enter::__anoncf59e9000902

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 426 · function

```
UUVEditorMode::Enter::__anoncf59e9000902(bool IsVisible)
```

Лямбда AST · строки 426–428

```
426 Захват лямбды — [this]
427 Вызывает UpdateTriangleMaterialBasedOnDisplaySettings()
```

<a id="sym-182623"></a>

## UUVEditorMode::Enter::__anoncf59e9000a02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 435 · function

```
UUVEditorMode::Enter::__anoncf59e9000a02(bool bDrawGrid)
```

Лямбда AST · строки 435–442

```
435 Захват лямбды — [this]
436 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
437 Объявляет — UUVTool2DViewportAPI* UVTool2DViewportAPI = ContextStore->FindContext<UUVTool2DViewportAPI>();
438 Если (UVTool2DViewportAPI)
440   Вызывает UVTool2DViewportAPI->SetDrawGrid(bDrawGrid, true)
```

<a id="sym-182624"></a>

## UUVEditorMode::Enter::__anoncf59e9000b02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 445 · function

```
UUVEditorMode::Enter::__anoncf59e9000b02(bool bDrawRulers)
```

Лямбда AST · строки 445–452

```
445 Захват лямбды — [this]
446 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
447 Объявляет — UUVTool2DViewportAPI* UVTool2DViewportAPI = ContextStore->FindContext<UUVTool2DViewportAPI>();
448 Если (UVTool2DViewportAPI)
450   Вызывает UVTool2DViewportAPI->SetDrawRulers(bDrawRulers, true)
```

<a id="sym-182625"></a>

## UUVEditorMode::Enter::__anoncf59e9000c02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 469 · function

```
UUVEditorMode::Enter::__anoncf59e9000c02(const TArray<FColor>& EdgeColors)
```

Лямбда AST · строки 469–474

```
468 Захват лямбды — [this]
470 Цикл — for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID)
472   Записывает в ToolInputObjects[AssetID]->WireframeDisplay->Settings->BoundaryEdgeColor значение EdgeColors[AssetID]
```

<a id="sym-182626"></a>

## UUVEditorMode::Enter::__anoncf59e9000d02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 477 · function

```
UUVEditorMode::Enter::__anoncf59e9000d02(const float Thickness)
```

Лямбда AST · строки 477–483

```
476 Захват лямбды — [this]
478 Цикл — for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID)
480   Записывает в ToolInputObjects[AssetID]->WireframeDisplay->WireframeComponent->BoundaryEdgeThickness значение Thickness
481   Вызывает ToolInputObjects[AssetID]->WireframeDisplay->WireframeComponent->UpdateWireframe()
```

<a id="sym-182627"></a>

## UUVEditorMode::Enter::__anoncf59e9000e02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 486 · function

```
UUVEditorMode::Enter::__anoncf59e9000e02(const float WireframeThickness)
```

Лямбда AST · строки 486–492

```
485 Захват лямбды — [this]
487 Цикл — for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID)
489   Записывает в ToolInputObjects[AssetID]->WireframeDisplay->WireframeComponent->WireframeThickness значение WireframeThickness
490   Вызывает ToolInputObjects[AssetID]->WireframeDisplay->WireframeComponent->UpdateWireframe()
```

<a id="sym-182628"></a>

## UUVEditorMode::Enter::__anoncf59e9000f02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 504 · function

```
UUVEditorMode::Enter::__anoncf59e9000f02(const FColor InSelectionLineColor)
```

Лямбда AST · строки 504–510

```
503 Захват лямбды — [this]
505 Объявляет — UUVToolSelectionAPI::FLivePreviewSelectionUXSettings Settings = UUVToolSelectionAPI::FLivePreviewSelectionUXSettings();
506 Записывает в Settings.SelectionColor значение InSelectionLineColor
508 Вызывает SelectionAPI->SetLivePreviewSelectionUXSettings(Settings)
509 Вызывает SelectionAPI->RebuildAppliedPreviewHighlight()
```

<a id="sym-182629"></a>

## UUVEditorMode::Enter::__anoncf59e9001002

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 513 · function

```
UUVEditorMode::Enter::__anoncf59e9001002(const float InLineThickness)
```

Лямбда AST · строки 513–519

```
512 Захват лямбды — [this]
514 Объявляет — UUVToolSelectionAPI::FLivePreviewSelectionUXSettings Settings = UUVToolSelectionAPI::FLivePreviewSelectionUXSettings();
515 Записывает в Settings.LineThickness значение InLineThickness
517 Вызывает SelectionAPI->SetLivePreviewSelectionUXSettings(Settings)
518 Вызывает SelectionAPI->RebuildAppliedPreviewHighlight()
```

<a id="sym-182630"></a>

## UUVEditorMode::Enter::__anoncf59e9001102

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 522 · function

```
UUVEditorMode::Enter::__anoncf59e9001102(const float InPointSize)
```

Лямбда AST · строки 522–528

```
521 Захват лямбды — [this]
523 Объявляет — UUVToolSelectionAPI::FLivePreviewSelectionUXSettings Settings = UUVToolSelectionAPI::FLivePreviewSelectionUXSettings();
524 Записывает в Settings.PointSize значение InPointSize
526 Вызывает SelectionAPI->SetLivePreviewSelectionUXSettings(Settings)
527 Вызывает SelectionAPI->RebuildAppliedPreviewHighlight()
```

<a id="sym-182631"></a>

## UUVEditorMode::Enter::__anoncf59e9001202

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 536 · function

```
UUVEditorMode::Enter::__anoncf59e9001202(const TArray<FUDIMSpecifier>& ActiveUDIMs)
```

Лямбда AST · строки 536–538

```
536 Захват лямбды — [this]
537 Вызывает UpdateActiveUDIMs()
```

<a id="sym-182632"></a>

## UUVEditorMode::Enter::__anoncf59e9001302

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 539 · function

```
UUVEditorMode::Enter::__anoncf59e9001302(const TArray<FUDIMSpecifier>& ActiveUDIMsOld, const TArray<FUDIMSpecifier>& ActiveUDIMsNew)
```

Лямбда AST · строки 539–553

```
539 Захват лямбды — []
540 Объявляет — TSet<FUDIMSpecifier> NewCopy(ActiveUDIMsNew);
541 Объявляет — TSet<FUDIMSpecifier> OldCopy(ActiveUDIMsOld);
543 Если (OldCopy.Num() != NewCopy.Num())
545   Возвращает true
547 Объявляет — TSet<FUDIMSpecifier> Test = OldCopy.Union(NewCopy);
548 Если (Test.Num() != OldCopy.Num())
550   Возвращает true
552 Возвращает false
```

<a id="sym-182633"></a>

## UUVEditorMode::RegisterTools

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 580 · function

```
void UUVEditorMode::RegisterTools()
```

AST · строки 580–640

```
582 Объявляет — const FUVEditorCommands& CommandInfos = FUVEditorCommands::Get();
586 Объявляет — UUVSelectToolBuilder* UVSelectToolBuilder = NewObject<UUVSelectToolBuilder>();
587 Записывает в UVSelectToolBuilder->Targets значение &ToolInputObjects
588 Записывает в DefaultToolIdentifier значение TEXT("BeginSelectTool")
589 Вызывает GetToolManager()->RegisterToolType(DefaultToolIdentifier, UVSelectToolBuilder)
590 Вызывает ToolsThatAllowActions.Add(DefaultToolIdentifier)
596 Объявляет — UUVEditorLayoutToolBuilder* UVEditorLayoutToolBuilder = NewObject<UUVEditorLayoutToolBuilder>();
597 Записывает в UVEditorLayoutToolBuilder->Targets значение &ToolInputObjects
598 Вызывает RegisterTool(CommandInfos.BeginLayoutTool, TEXT("BeginLayoutTool"), UVEditorLayoutToolBuilder)
600 Объявляет — UUVEditorTransformToolBuilder* UVEditorTransformToolBuilder = NewObject<UUVEditorTransformToolBuilder>();
601 Записывает в UVEditorTransformToolBuilder->Targets значение &ToolInputObjects
602 Вызывает RegisterTool(CommandInfos.BeginTransformTool, TEXT("BeginTransformTool"), UVEditorTransformToolBuilder)
604 Объявляет — UUVEditorAlignToolBuilder* UVEditorAlignToolBuilder = NewObject<UUVEditorAlignToolBuilder>();
605 Записывает в UVEditorAlignToolBuilder->Targets значение &ToolInputObjects
606 Вызывает RegisterTool(CommandInfos.BeginAlignTool, TEXT("BeginAlignTool"), UVEditorAlignToolBuilder)
608 Объявляет — UUVEditorDistributeToolBuilder* UVEditorDistributeToolBuilder = NewObject<UUVEditorDistributeToolBuilder>();
609 Записывает в UVEditorDistributeToolBuilder->Targets значение &ToolInputObjects
610 Вызывает RegisterTool(CommandInfos.BeginDistributeTool, TEXT("BeginDistributeTool"), UVEditorDistributeToolBuilder)
612 Объявляет — UUVEditorTexelDensityToolBuilder* UVEditorTexelDensityToolBuilder = NewObject<UUVEditorTexelDensityToolBuilder>();
613 Записывает в UVEditorTexelDensityToolBuilder->Targets значение &ToolInputObjects
614 Вызывает RegisterTool(CommandInfos.BeginTexelDensityTool, TEXT("BeginTexelDensityTool"), UVEditorTexelDensityToolBuilder)
616 Объявляет — UUVEditorParameterizeMeshToolBuilder* UVEditorParameterizeMeshToolBuilder = NewObject<UUVEditorParameterizeMeshToolBuilder>();
617 Записывает в UVEditorParameterizeMeshToolBuilder->Targets значение &ToolInputObjects
618 Вызывает RegisterTool(CommandInfos.BeginParameterizeMeshTool, TEXT("BeginParameterizeMeshTool"), UVEditorParameterizeMeshToolBuilder)
620 Объявляет — UUVEditorChannelEditToolBuilder* UVEditorChannelEditToolBuilder = NewObject<UUVEditorChannelEditToolBuilder>();
621 Записывает в UVEditorChannelEditToolBuilder->Targets значение &ToolInputObjects
622 Вызывает RegisterTool(CommandInfos.BeginChannelEditTool, TEXT("BeginChannelEditTool"), UVEditorChannelEditToolBuilder)
624 Объявляет — UUVEditorSeamToolBuilder* UVEditorSeamToolBuilder = NewObject<UUVEditorSeamToolBuilder>();
625 Записывает в UVEditorSeamToolBuilder->Targets значение &ToolInputObjects
626 Вызывает RegisterTool(CommandInfos.BeginSeamTool, TEXT("BeginSeamTool"), UVEditorSeamToolBuilder)
628 Объявляет — UUVEditorRecomputeUVsToolBuilder* UVEditorRecomputeUVsToolBuilder = NewObject<UUVEditorRecomputeUVsToolBuilder>();
629 Записывает в UVEditorRecomputeUVsToolBuilder->Targets значение &ToolInputObjects
630 Вызывает RegisterTool(CommandInfos.BeginRecomputeUVsTool, TEXT("BeginRecomputeUVsTool"), UVEditorRecomputeUVsToolBuilder)
632 Объявляет — FString BrushToolIdentifier = TEXT("BeginBrushSelectTool");
633 Объявляет — UGenericUVEditorToolBuilder* BrushToolBuilder = NewObject<UGenericUVEditorToolBuilder>();
634 Вызывает BrushToolBuilder->Initialize(ToolInputObjects, UUVEditorBrushSelectTool::StaticClass())
635 Вызывает RegisterTool(CommandInfos.BeginBrushSelectTool, BrushToolIdentifier, BrushToolBuilder)
636 Вызывает ToolsThatAllowActions.Add(BrushToolIdentifier)
637 Объявляет — UUVEditorUVSnapshotToolBuilder* UVEditorUVSnapshotToolBuilder = NewObject<UUVEditorUVSnapshotToolBuilder>();
638 Записывает в UVEditorUVSnapshotToolBuilder->Targets значение &ToolInputObjects
639 Вызывает RegisterTool(CommandInfos.BeginUVSnapshotTool, TEXT("BeginUVSnapshotTool"), UVEditorUVSnapshotToolBuilder)
```

<a id="sym-182634"></a>

## UUVEditorMode::RegisterActions

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 642 · function

```
void UUVEditorMode::RegisterActions()
```

AST · строки 642–697

```
644 Объявляет — using namespace UVEditorModeLocals;
646 Объявляет — const FUVEditorCommands& CommandInfos = FUVEditorCommands::Get();
647 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
649 Объявляет — auto PrepAction = [this, CommandList](TSharedPtr<const FUICommandInfo> CommandInfo, UUVToolAction* Action) { Action->Setup(GetToolManager()); CommandList->MapAction(CommandInfo, FExecuteAction::CreateWeakLambda(Action, [this, Action]() { // If we're activating from some other selection tool, go ahead and switch to the regular one
				if (!IsDefaultToolActive())
				{
					ActivateDefaultTool();
				}

				Action->ExecuteAction();
				for (const FUVToolSelection& Selection : SelectionAPI->GetSelections())
				{
					// The actions are expected to have left the selection in a valid state. If this is not
					// the case, we'll clear the selection here, which is still not a proper solution because // undoing the transaction will still put things into an invalid state (but our Select Tool // should be robust to that in its OnSelectionChanged). if (!ensure(Selection.Target.IsValid() && Selection.AreElementsPresentInMesh(*Selection.Target->UnwrapCanonical))) { SelectionAPI->ClearSelections(true, true); SelectionAPI->ClearHighlight(); break; } } }), FCanExecuteAction::CreateWeakLambda(Action, [Action, this]() { // We could make some generic system for determining which tools are safe to call one-off actions from, // but it's unclear that it's worth it while we have so few. auto DoesCurrentToolAllowActions = [this]() { if (UInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext()) { return ToolsThatAllowActions.Contains(ToolsContext->GetActiveToolName(EToolSide::Mouse)); } return false; }; return DoesCurrentToolAllowActions() && Action->CanExecuteAction(); })); RegisteredActions.Add(Action); };
693 Вызывает PrepAction(CommandInfos.SewAction, NewObject<UUVSeamSewAction>())
694 Вызывает PrepAction(CommandInfos.SplitAction, NewObject<UUVSplitAction>())
695 Вызывает PrepAction(CommandInfos.MakeIslandAction, NewObject<UUVMakeIslandAction>())
696 Вызывает PrepAction(CommandInfos.UnsetUVsAction, NewObject<UUnsetUVsAction>())
```

<a id="sym-182635"></a>

## UUVEditorMode::RegisterActions::__anoncf59e9001402

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 650 · function

```
UUVEditorMode::RegisterActions::__anoncf59e9001402(TSharedPtr<const FUICommandInfo> CommandInfo, UUVToolAction* Action)
```

Лямбда AST · строки 650–692

```
649 Захват лямбды — [this, CommandList]
651 Вызывает Action->Setup(GetToolManager())
652 Вызывает CommandList->MapAction(CommandInfo, FExecuteAction::CreateWeakLambda(Action, [this, Action]() { // If we're activating from some other selection tool, go ahead and switch to the regular one
				if (!IsDefaultToolActive())
				{
					ActivateDefaultTool();
				}

				Action->ExecuteAction();
				for (const FUVToolSelection& Selection : SelectionAPI->GetSelections())
				{
					// The actions are expected to have left the selection in a valid state. If this is not
					// the case, we'll clear the selection here, which is still not a proper solution because // undoing the transaction will still put things into an invalid state (but our Select Tool // should be robust to that in its OnSelectionChanged). if (!ensure(Selection.Target.IsValid() && Selection.AreElementsPresentInMesh(*Selection.Target->UnwrapCanonical))) { SelectionAPI->ClearSelections(true, true); SelectionAPI->ClearHighlight(); break; } } }), FCanExecuteAction::CreateWeakLambda(Action, [Action, this]() { // We could make some generic system for determining which tools are safe to call one-off actions from, // but it's unclear that it's worth it while we have so few. auto DoesCurrentToolAllowActions = [this]() { if (UInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext()) { return ToolsThatAllowActions.Contains(ToolsContext->GetActiveToolName(EToolSide::Mouse)); } return false; }; return DoesCurrentToolAllowActions() && Action->CanExecuteAction(); }))
691 Вызывает RegisteredActions.Add(Action)
```

<a id="sym-182636"></a>

## UUVEditorMode::RegisterActions::__anoncf59e9001402::__anoncf59e9001502

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 654 · function

```
UUVEditorMode::RegisterActions::__anoncf59e9001402::__anoncf59e9001502()
```

Лямбда AST · строки 654–676

```
653 Захват лямбды — [this, Action]
656 Если (!IsDefaultToolActive())
658   Вызывает ActivateDefaultTool()
661 Вызывает Action->ExecuteAction()
662 Перебор — for (const FUVToolSelection& Selection : SelectionAPI->GetSelections())
668   Если (!ensure(Selection.Target.IsValid() && Selection.AreElementsPresentInMesh(*Selection.Target->UnwrapCanonical)))
671     Вызывает SelectionAPI->ClearSelections(true, true)
672     Вызывает SelectionAPI->ClearHighlight()
673     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-182637"></a>

## UUVEditorMode::RegisterActions::__anoncf59e9001402::__anoncf59e9001602

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 678 · function

```
UUVEditorMode::RegisterActions::__anoncf59e9001402::__anoncf59e9001602()
```

Лямбда AST · строки 678–690

```
677 Захват лямбды — [Action, this]
681 Объявляет — auto DoesCurrentToolAllowActions = [this]() { if (UInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext()) { return ToolsThatAllowActions.Contains(ToolsContext->GetActiveToolName(EToolSide::Mouse)); } return false; };
689 Возвращает DoesCurrentToolAllowActions() && Action->CanExecuteAction()
```

<a id="sym-182638"></a>

## UUVEditorMode::RegisterActions::__anoncf59e9001402::__anoncf59e9001602::__anoncf59e9001702

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 682 · function

```
UUVEditorMode::RegisterActions::__anoncf59e9001402::__anoncf59e9001602::__anoncf59e9001702()
```

Лямбда AST · строки 682–688

```
681 Захват лямбды — [this]
683 Если (UInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext())
685   Возвращает ToolsThatAllowActions.Contains(ToolsContext->GetActiveToolName(EToolSide::Mouse))
687 Возвращает false
```

<a id="sym-182639"></a>

## UUVEditorMode::ShouldToolStartBeAllowed

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 699 · function

```
bool UUVEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

AST · строки 699–713

```
701 Если (bPIEModeActive)
703   Возвращает false
707 Если (GetInteractiveToolsContext()->ActiveToolHasAccept())
709   Возвращает false
712 Возвращает Super::ShouldToolStartBeAllowed(ToolIdentifier)
```

<a id="sym-182640"></a>

## UUVEditorMode::CreateToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 715 · function

```
void UUVEditorMode::CreateToolkit()
```

AST · строки 715–718

```
717 Записывает в Toolkit значение MakeShared<FUVEditorModeToolkit>()
```

<a id="sym-182641"></a>

## UUVEditorMode::OnToolStarted

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 720 · function

```
void UUVEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 720–772

```
722 Объявляет — using namespace UVEditorModeLocals;
724 Вызывает FUVEditorToolActionCommands::UpdateToolCommandBinding(Tool, Toolkit->GetToolkitCommands(), false)
725 Если (LivePreviewToolkitCommands.IsValid())
727   Вызывает FUVEditorToolActionCommands::UpdateToolCommandBinding(Tool, LivePreviewToolkitCommands.Pin(), false)
730 Объявляет — FText TransactionName = LOCTEXT("ActivateTool", "Activate Tool");
732 Если (!IsDefaultToolActive())
734   Вызывает GetInteractiveToolsContext()->GetTransactionAPI()->BeginUndoTransaction(TransactionName)
738   Объявляет — IUVToolSupportsSelection* SelectionTool = Cast<IUVToolSupportsSelection>(Tool);
739   Если (!SelectionTool)
741     Вызывает SelectionAPI->BeginChange()
742     Вызывает SelectionAPI->ClearSelections(false, false)
743     Вызывает SelectionAPI->ClearUnsetElementAppliedMeshSelections(false, false)
744     Вызывает SelectionAPI->EndChangeAndEmitIfModified(true)
745     Вызывает SelectionAPI->ClearHighlight()
747   Иначе
749     Если (!SelectionTool->SupportsUnsetElementAppliedMeshSelections())
751       Вызывает SelectionAPI->BeginChange()
752       Вызывает SelectionAPI->ClearUnsetElementAppliedMeshSelections(false, false)
753       Вызывает SelectionAPI->EndChangeAndEmitIfModified(true)
754       Вызывает SelectionAPI->ClearHighlight(false, true)
755       Вызывает SelectionAPI->RebuildAppliedPreviewHighlight()
759   Вызывает GetInteractiveToolsContext()->GetTransactionAPI()->AppendChange( this, MakeUnique<FUVEditorBeginToolChange>(), TransactionName)
762   Вызывает GetInteractiveToolsContext()->GetTransactionAPI()->EndUndoTransaction()
765 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
766 Объявляет — UToolsContextCursorAPI* ToolsContextCursorAPI = ContextStore->FindContext<UToolsContextCursorAPI>();
767 Если (ToolsContextCursorAPI)
769   Вызывает ToolsContextCursorAPI->ClearCursorOverride()
```

<a id="sym-182642"></a>

## UUVEditorMode::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 774 · function

```
void UUVEditorMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 774–797

```
776 Вызывает FUVEditorToolActionCommands::UpdateToolCommandBinding(Tool, Toolkit->GetToolkitCommands(), true)
777 Если (LivePreviewToolkitCommands.IsValid())
779   Вызывает FUVEditorToolActionCommands::UpdateToolCommandBinding(Tool, LivePreviewToolkitCommands.Pin(), true)
782 Перебор — for (TWeakObjectPtr<UUVToolContextObject> Context : ContextsToUpdateOnToolEnd)
784   Если (ensure(Context.IsValid()))
786     Вызывает Context->OnToolEnded(Tool)
790 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
791 Объявляет — UToolsContextCursorAPI* ToolsContextCursorAPI = ContextStore->FindContext<UToolsContextCursorAPI>();
792 Если (ToolsContextCursorAPI)
794   Вызывает ToolsContextCursorAPI->ClearCursorOverride()
```

<a id="sym-182643"></a>

## UUVEditorMode::GetBackgroundSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 799 · function

```
UObject * UUVEditorMode::GetBackgroundSettingsObject()
```

AST · строки 799–806

```
801 Если (BackgroundVisualization)
803   Возвращает BackgroundVisualization->Settings
805 Возвращает nullptr
```

<a id="sym-182644"></a>

## UUVEditorMode::GetDistortionVisualsSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 808 · function

```
UObject * UUVEditorMode::GetDistortionVisualsSettingsObject()
```

AST · строки 808–815

```
810 Если (DistortionVisualization)
812   Возвращает DistortionVisualization->Settings
814 Возвращает nullptr
```

<a id="sym-182645"></a>

## UUVEditorMode::GetGridSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 817 · function

```
UObject * UUVEditorMode::GetGridSettingsObject()
```

AST · строки 817–824

```
819 Если (UVEditorGridProperties)
821   Возвращает UVEditorGridProperties
823 Возвращает nullptr
```

<a id="sym-182646"></a>

## UUVEditorMode::GetUnwrappedUXSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 826 · function

```
UObject * UUVEditorMode::GetUnwrappedUXSettingsObject() const
```

Возвращает результат UVEditorUnwrappedUXProperties.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает UVEditorUnwrappedUXProperties.Get()
```

<a id="sym-182647"></a>

## UUVEditorMode::GetLivePreviewUXSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 831 · function

```
UObject * UUVEditorMode::GetLivePreviewUXSettingsObject() const
```

Возвращает результат UVEditorLivePreviewUXProperties.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–834

```
833 Возвращает UVEditorLivePreviewUXProperties.Get()
```

<a id="sym-182648"></a>

## UUVEditorMode::GetUDIMSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 836 · function

```
UObject * UUVEditorMode::GetUDIMSettingsObject()
```

AST · строки 836–843

```
838 Если (UVEditorUDIMProperties)
840   Возвращает UVEditorUDIMProperties
842 Возвращает nullptr
```

<a id="sym-182649"></a>

## UUVEditorMode::GetToolDisplaySettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 845 · function

```
UObject * UUVEditorMode::GetToolDisplaySettingsObject()
```

AST · строки 845–855

```
847 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
848 Объявляет — UUVEditorToolPropertiesAPI* ToolPropertiesAPI = ContextStore->FindContext<UUVEditorToolPropertiesAPI>();
850 Если (ToolPropertiesAPI)
852   Возвращает ToolPropertiesAPI->GetToolDisplayProperties()
854 Возвращает nullptr
```

<a id="sym-182650"></a>

## UUVEditorMode::Render

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 858 · function

```
void UUVEditorMode::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 858–864

```
860 Если (SelectionAPI)
862   Вызывает SelectionAPI->Render(RenderAPI)
```

<a id="sym-182651"></a>

## UUVEditorMode::DrawHUD

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 866 · function

```
void UUVEditorMode::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 866–872

```
868 Если (SelectionAPI)
870   Вызывает SelectionAPI->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-182652"></a>

## UUVEditorMode::ActivateDefaultTool

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 874 · function

```
void UUVEditorMode::ActivateDefaultTool()
```

AST · строки 874–880

```
876 Если (!bPIEModeActive)
878   Вызывает GetInteractiveToolsContext()->StartTool(DefaultToolIdentifier)
```

<a id="sym-182653"></a>

## UUVEditorMode::IsDefaultToolActive

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 882 · function

```
bool UUVEditorMode::IsDefaultToolActive()
```

AST · строки 882–885

```
884 Возвращает GetInteractiveToolsContext() && GetInteractiveToolsContext()->IsToolActive(EToolSide::Mouse, DefaultToolIdentifier)
```

<a id="sym-182654"></a>

## UUVEditorMode::BindCommands

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 887 · function

```
void UUVEditorMode::BindCommands()
```

AST · строки 887–989

```
889 Объявляет — const FUVEditorCommands& CommandInfos = FUVEditorCommands::Get();
890 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
893 Вызывает CommandList->MapAction(CommandInfos.ToggleBackground, FExecuteAction::CreateLambda([this]() { BackgroundVisualization->Settings->bVisible = !BackgroundVisualization->Settings->bVisible; }))
898 Вызывает CommandList->MapAction( CommandInfos.AcceptOrCompleteActiveTool, FExecuteAction::CreateLambda([this]() { // Give the tool a chance to take the nested accept first if (GetToolManager()->HasAnyActiveTool()) { UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse); IInteractiveToolNestedAcceptCancelAPI* AcceptAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool); if (AcceptAPI && AcceptAPI->SupportsNestedAcceptCommand() && AcceptAPI->CanCurrentlyNestedAccept()) { if (AcceptAPI->ExecuteNestedAcceptCommand()) { return; } } } GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept); ActivateDefaultTool(); }), FCanExecuteAction::CreateLambda([this]() { if (GetInteractiveToolsContext()->CanAcceptActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool()) { return true; } // If we can't currently accept, may still be able to pass down to tool UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse); IInteractiveToolNestedAcceptCancelAPI* AcceptAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool); return AcceptAPI && AcceptAPI->SupportsNestedAcceptCommand() && AcceptAPI->CanCurrentlyNestedAccept(); }), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() {return GetInteractiveToolsContext()->ActiveToolHasAccept(); }), EUIActionRepeatMode::RepeatDisabled )
932 Вызывает CommandList->MapAction( CommandInfos.CancelOrCompleteActiveTool, FExecuteAction::CreateLambda([this]() { // Give the tool a chance to take the nested cancel first if (GetToolManager()->HasAnyActiveTool()) { UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse); IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool); if (CancelAPI && CancelAPI->SupportsNestedCancelCommand() && CancelAPI->CanCurrentlyNestedCancel()) { if (CancelAPI->ExecuteNestedCancelCommand()) { return; } } } GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel); ActivateDefaultTool(); }), FCanExecuteAction::CreateLambda([this]() { if (GetInteractiveToolsContext()->CanCancelActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool()) { return true; } // If we can't currently cancel, may still be able to pass down to tool UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse); IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool); return CancelAPI && CancelAPI->SupportsNestedCancelCommand() && CancelAPI->CanCurrentlyNestedCancel(); }), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() {return GetInteractiveToolsContext()->ActiveToolHasAccept(); }), EUIActionRepeatMode::RepeatDisabled )
967 Вызывает CommandList->MapAction( CommandInfos.SelectAll, FExecuteAction::CreateLambda([this]() { if (IsDefaultToolActive()) { UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse); UUVSelectTool* SelectTool = Cast<UUVSelectTool>(Tool); check(SelectTool); SelectTool->SelectAll(); } }), FCanExecuteAction::CreateLambda([this]() { return IsDefaultToolActive(); }))
983 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
984 Объявляет — UUVToolViewportButtonsAPI* UVToolViewportButtonsAPI = ContextStore->FindContext<UUVToolViewportButtonsAPI>();
985 Если (UVToolViewportButtonsAPI)
987   Вызывает UVToolViewportButtonsAPI->OnInitiateFocusCameraOnSelection.AddUObject(this, &UUVEditorMode::FocusLivePreviewCameraOnSelection)
```

<a id="sym-182655"></a>

## UUVEditorMode::BindCommands::__anoncf59e9001802

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 893 · function

```
UUVEditorMode::BindCommands::__anoncf59e9001802()
```

Лямбда AST · строки 893–895

```
893 Захват лямбды — [this]
894 Записывает в BackgroundVisualization->Settings->bVisible значение !BackgroundVisualization->Settings->bVisible
```

<a id="sym-182656"></a>

## UUVEditorMode::BindCommands::__anoncf59e9001902

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 900 · function

```
UUVEditorMode::BindCommands::__anoncf59e9001902()
```

Лямбда AST · строки 900–916

```
900 Захват лямбды — [this]
902 Если (GetToolManager()->HasAnyActiveTool())
904   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
905   Объявляет — IInteractiveToolNestedAcceptCancelAPI* AcceptAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
906   Если (AcceptAPI && AcceptAPI->SupportsNestedAcceptCommand() && AcceptAPI->CanCurrentlyNestedAccept())
908     Если (AcceptAPI->ExecuteNestedAcceptCommand())
910       Завершает вызов без значения
914 Вызывает GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept)
915 Вызывает ActivateDefaultTool()
```

<a id="sym-182657"></a>

## UUVEditorMode::BindCommands::__anoncf59e9001a02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 917 · function

```
UUVEditorMode::BindCommands::__anoncf59e9001a02()
```

Лямбда AST · строки 917–926

```
917 Захват лямбды — [this]
918 Если (GetInteractiveToolsContext()->CanAcceptActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool())
920   Возвращает true
923 Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
924 Объявляет — IInteractiveToolNestedAcceptCancelAPI* AcceptAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
925 Возвращает AcceptAPI && AcceptAPI->SupportsNestedAcceptCommand() && AcceptAPI->CanCurrentlyNestedAccept()
```

<a id="sym-182658"></a>

## UUVEditorMode::BindCommands::__anoncf59e9001b02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 928 · function

```
UUVEditorMode::BindCommands::__anoncf59e9001b02()
```

Лямбда AST · строки 928–928

```
928 Захват лямбды — [this]
928 Возвращает GetInteractiveToolsContext()->ActiveToolHasAccept()
```

<a id="sym-182659"></a>

## UUVEditorMode::BindCommands::__anoncf59e9001c02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 934 · function

```
UUVEditorMode::BindCommands::__anoncf59e9001c02()
```

Лямбда AST · строки 934–951

```
934 Захват лямбды — [this]
936 Если (GetToolManager()->HasAnyActiveTool())
938   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
939   Объявляет — IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
940   Если (CancelAPI && CancelAPI->SupportsNestedCancelCommand() && CancelAPI->CanCurrentlyNestedCancel())
942     Если (CancelAPI->ExecuteNestedCancelCommand())
944       Завершает вызов без значения
949 Вызывает GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
950 Вызывает ActivateDefaultTool()
```

<a id="sym-182660"></a>

## UUVEditorMode::BindCommands::__anoncf59e9001d02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 952 · function

```
UUVEditorMode::BindCommands::__anoncf59e9001d02()
```

Лямбда AST · строки 952–961

```
952 Захват лямбды — [this]
953 Если (GetInteractiveToolsContext()->CanCancelActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool())
955   Возвращает true
958 Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
959 Объявляет — IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
960 Возвращает CancelAPI && CancelAPI->SupportsNestedCancelCommand() && CancelAPI->CanCurrentlyNestedCancel()
```

<a id="sym-182661"></a>

## UUVEditorMode::BindCommands::__anoncf59e9001e02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 963 · function

```
UUVEditorMode::BindCommands::__anoncf59e9001e02()
```

Лямбда AST · строки 963–963

```
963 Захват лямбды — [this]
963 Возвращает GetInteractiveToolsContext()->ActiveToolHasAccept()
```

<a id="sym-182662"></a>

## UUVEditorMode::BindCommands::__anoncf59e9001f02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 969 · function

```
UUVEditorMode::BindCommands::__anoncf59e9001f02()
```

Лямбда AST · строки 969–978

```
969 Захват лямбды — [this]
971 Если (IsDefaultToolActive())
973   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
974   Объявляет — UUVSelectTool* SelectTool = Cast<UUVSelectTool>(Tool);
975   Вызывает check(SelectTool)
976   Вызывает SelectTool->SelectAll()
```

<a id="sym-182663"></a>

## UUVEditorMode::BindCommands::__anoncf59e9002002

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 979 · function

```
UUVEditorMode::BindCommands::__anoncf59e9002002()
```

Лямбда AST · строки 979–981

```
979 Захват лямбды — [this]
980 Возвращает IsDefaultToolActive()
```

<a id="sym-182664"></a>

## UUVEditorMode::Exit

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 991 · function

```
void UUVEditorMode::Exit()
```

AST · строки 991–1068

```
993 Если (FEngineAnalytics::IsAvailable())
995   Объявляет — const FDateTime Now = FDateTime::UtcNow();
996   Объявляет — const FTimespan ModeUsageDuration = Now - AnalyticsLastStartTimestamp;
998   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
999   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), Now.ToString()))
1000   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Duration.Seconds"), static_cast<float>(ModeUsageDuration.GetTotalSeconds())))
1002   Вызывает FEngineAnalytics::GetProvider().RecordEvent(UVEditorAnalytics::UVEditorAnalyticsEventName(TEXT("Exit")), Attributes)
1007 Вызывает GetToolManager()->DeactivateTool(EToolSide::Mouse, EToolShutdownType::Cancel)
1009 Перебор — for (UUVToolAction* Action : RegisteredActions)
1011   Вызывает Action->Shutdown()
1013 Вызывает RegisteredActions.Reset()
1015 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& ToolInput : ToolInputObjects)
1017   Вызывает ToolInput->Shutdown()
1019 Вызывает ToolInputObjects.Reset()
1020 Вызывает WireframesToTick.Reset()
1021 Вызывает OriginalObjectsToEdit.Reset()
1023 Перебор — for (const TObjectPtr<UMeshOpPreviewWithBackgroundCompute>& Preview : AppliedPreviews)
1025   Вызывает Preview->Shutdown()
1027 Вызывает AppliedPreviews.Reset()
1028 Вызывает AppliedCanonicalMeshes.Reset()
1029 Вызывает ToolTargets.Reset()
1031 Если (BackgroundVisualization)
1033   Вызывает BackgroundVisualization->Disconnect()
1034   Записывает в BackgroundVisualization значение nullptr
1037 Записывает в DistortionVisualization значение nullptr
1039 Вызывает PropertyObjectsToTick.Empty()
1040 Записывает в LivePreviewWorld значение nullptr
1042 Записывает в bIsActive значение false
1044 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
1045 Перебор — for (TWeakObjectPtr<UUVToolContextObject> Context : ContextsToShutdown)
1047   Если (ensure(Context.IsValid()))
1049     Вызывает Context->Shutdown()
1050     Вызывает ContextStore->RemoveContextObject(Context.Get())
1054 Вызывает GetInteractiveToolsContext()->OnRender.RemoveAll(this)
1055 Вызывает GetInteractiveToolsContext()->OnDrawHUD.RemoveAll(this)
1056 Если (LivePreviewITC.IsValid())
1058   Вызывает LivePreviewITC->OnRender.RemoveAll(this)
1059   Вызывает LivePreviewITC->OnDrawHUD.RemoveAll(this)
1062 Вызывает FEditorDelegates::PreBeginPIE.Remove(BeginPIEDelegateHandle)
1063 Вызывает FEditorDelegates::EndPIE.Remove(EndPIEDelegateHandle)
1064 Вызывает FEditorDelegates::CancelPIE.Remove(CancelPIEDelegateHandle)
1065 Вызывает FEditorDelegates::PostSaveWorldWithContext.Remove(PostSaveWorldDelegateHandle)
1067 Вызывает Super::Exit()
```

<a id="sym-182665"></a>

## UUVEditorMode::InitializeAssetEditorContexts

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1070 · function

```
void UUVEditorMode::InitializeAssetEditorContexts(UContextObjectStore & ContextStore,const TArray<TObjectPtr<UObject>> & AssetsIn,const TArray<FTransform> & TransformsIn,FEditorViewportClient & LivePreviewViewportClient,FAssetEditorModeManager & LivePreviewModeManager,UUVToolViewportButtonsAPI & ViewportButtonsAPI,UUVTool2DViewportAPI & UVTool2DViewportAPI)
```

AST · строки 1070–1157

```
1075 Объявляет — using namespace UVEditorModeLocals;
1077 Объявляет — UUVToolAssetInputsContext* AssetInputsContext = ContextStore.FindContext<UUVToolAssetInputsContext>();
1078 Если (!AssetInputsContext)
1080   Записывает в AssetInputsContext значение NewObject<UUVToolAssetInputsContext>()
1081   Вызывает AssetInputsContext->Initialize(AssetsIn, TransformsIn)
1082   Вызывает ContextStore.AddContextObject(AssetInputsContext)
1085 Объявляет — UEditorModelingObjectsCreationAPI* ModelingObjectsCreationAPI = ContextStore.FindContext<UEditorModelingObjectsCreationAPI>();
1086 Если (!ModelingObjectsCreationAPI)
1088   Записывает в ModelingObjectsCreationAPI значение NewObject<UEditorModelingObjectsCreationAPI>()
1089   Вызывает ContextStore.AddContextObject(ModelingObjectsCreationAPI)
1092 Объявляет — UToolsContextCursorAPI* LivePreviewToolsContextCursorAPI = LivePreviewModeManager.GetInteractiveToolsContext()->ContextObjectStore->FindContext<UToolsContextCursorAPI>();
1093 Объявляет — UUVToolLivePreviewAPI* LivePreviewAPI = ContextStore.FindContext<UUVToolLivePreviewAPI>();
1094 Если (!LivePreviewAPI)
1096   Записывает в LivePreviewAPI значение NewObject<UUVToolLivePreviewAPI>()
1097   Вызывает LivePreviewAPI->Initialize( LivePreviewModeManager.GetPreviewScene()->GetWorld(), LivePreviewModeManager.GetInteractiveToolsContext()->InputRouter, [LivePreviewViewportClientPtr = &LivePreviewViewportClient](FViewCameraState& CameraStateOut) { GetCameraState(*LivePreviewViewportClientPtr, CameraStateOut); }, [LivePreviewViewportClientPtr = &LivePreviewViewportClient](const FAxisAlignedBox3d& BoundingBox) { // We check for the Viewport here because it might not be open at the time this // method is called, e.g. during startup with an initially closed tab. And since // the FocusViewportOnBox method doesn't check internally that the Viewport is // available, this can crash. if (LivePreviewViewportClientPtr && LivePreviewViewportClientPtr->Viewport) { LivePreviewViewportClientPtr->FocusViewportOnBox((FBox)BoundingBox, true); } }, [LivePreviewToolsContextCursorAPI](const EMouseCursor::Type Cursor, bool bEnableOverride) { if(bEnableOverride) { LivePreviewToolsContextCursorAPI->SetCursorOverride(Cursor); } else { LivePreviewToolsContextCursorAPI->ClearCursorOverride(); } }, LivePreviewModeManager.GetInteractiveToolsContext()->GizmoManager)
1125   Вызывает ContextStore.AddContextObject(LivePreviewAPI)
1129 Если (!ContextStore.FindContext<UUVEditorInitializationContext>())
1131   Объявляет — UUVEditorInitializationContext* InitContext = NewObject<UUVEditorInitializationContext>();
1132   Записывает в InitContext->LivePreviewITC значение Cast<UEditorInteractiveToolsContext>(LivePreviewModeManager.GetInteractiveToolsContext())
1134   Вызывает LivePreviewModeManager.ActivateMode(UUVEditor3DViewportMode::EM_ModeID)
1135   Объявляет — UEdMode* LivePreviewDefaultMode = LivePreviewModeManager.GetActiveScriptableMode(UUVEditor3DViewportMode::EM_ModeID);
1136   Если (ensure(LivePreviewDefaultMode))
1138     Объявляет — TSharedPtr<FModeToolkit> Toolkit = LivePreviewDefaultMode->GetToolkit().Pin();
1139     Если (ensure(Toolkit.IsValid()))
1141       Записывает в InitContext->LivePreviewToolkitCommands значение Toolkit->GetToolkitCommands()
1145   Вызывает ContextStore.AddContextObject(InitContext)
1148 Если (!ContextStore.FindContext<UUVToolViewportButtonsAPI>())
1150   Вызывает ContextStore.AddContextObject(&ViewportButtonsAPI)
1153 Если (!ContextStore.FindContext<UUVTool2DViewportAPI>())
1155   Вызывает ContextStore.AddContextObject(&UVTool2DViewportAPI)
```

<a id="sym-182666"></a>

## UUVEditorMode::InitializeAssetEditorContexts::__anoncf59e9002102

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1100 · function

```
UUVEditorMode::InitializeAssetEditorContexts::__anoncf59e9002102(FViewCameraState& CameraStateOut)
```

Лямбда AST · строки 1100–1102

```
1100 Захват лямбды — [LivePreviewViewportClientPtr = &LivePreviewViewportClient]
1101 Вызывает GetCameraState(*LivePreviewViewportClientPtr, CameraStateOut)
```

<a id="sym-182667"></a>

## UUVEditorMode::InitializeAssetEditorContexts::__anoncf59e9002202

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1103 · function

```
UUVEditorMode::InitializeAssetEditorContexts::__anoncf59e9002202(const FAxisAlignedBox3d& BoundingBox)
```

Лямбда AST · строки 1103–1112

```
1103 Захват лямбды — [LivePreviewViewportClientPtr = &LivePreviewViewportClient]
1108 Если (LivePreviewViewportClientPtr && LivePreviewViewportClientPtr->Viewport)
1110   Вызывает LivePreviewViewportClientPtr->FocusViewportOnBox((FBox)BoundingBox, true)
```

<a id="sym-182668"></a>

## UUVEditorMode::InitializeAssetEditorContexts::__anoncf59e9002302

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1114 · function

```
UUVEditorMode::InitializeAssetEditorContexts::__anoncf59e9002302(const EMouseCursor::Type Cursor, bool bEnableOverride)
```

Лямбда AST · строки 1114–1123

```
1113 Захват лямбды — [LivePreviewToolsContextCursorAPI]
1115 Если (bEnableOverride)
1117   Вызывает LivePreviewToolsContextCursorAPI->SetCursorOverride(Cursor)
1119 Иначе
1121   Вызывает LivePreviewToolsContextCursorAPI->ClearCursorOverride()
```

<a id="sym-182669"></a>

## UUVEditorMode::InitializeModeContexts

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1159 · function

```
void UUVEditorMode::InitializeModeContexts()
```

AST · строки 1159–1226

```
1161 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
1163 Объявляет — UUVToolAssetInputsContext* AssetInputsContext = ContextStore->FindContext<UUVToolAssetInputsContext>();
1164 Вызывает check(AssetInputsContext)
1165 Вызывает AssetInputsContext->GetAssetInputs(OriginalObjectsToEdit, Transforms)
1166 Вызывает ContextsToUpdateOnToolEnd.Add(AssetInputsContext)
1168 Объявляет — UUVToolLivePreviewAPI* LivePreviewAPI = ContextStore->FindContext<UUVToolLivePreviewAPI>();
1169 Вызывает check(LivePreviewAPI)
1170 Записывает в LivePreviewWorld значение LivePreviewAPI->GetLivePreviewWorld()
1171 Вызывает ContextsToUpdateOnToolEnd.Add(LivePreviewAPI)
1173 Объявляет — UUVToolViewportButtonsAPI* ViewportButtonsAPI = ContextStore->FindContext<UUVToolViewportButtonsAPI>();
1174 Вызывает check(ViewportButtonsAPI)
1175 Вызывает ContextsToUpdateOnToolEnd.Add(ViewportButtonsAPI)
1177 Объявляет — UUVTool2DViewportAPI* UVTool2DViewportAPI = ContextStore->FindContext<UUVTool2DViewportAPI>();
1178 Вызывает check(UVTool2DViewportAPI)
1179 Вызывает ContextsToUpdateOnToolEnd.Add(UVTool2DViewportAPI)
1183 Объявляет — auto AddContextObject = [this, ContextStore](UUVToolContextObject* Object) { if (ensure(ContextStore->AddContextObject(Object))) { ContextsToShutdown.Add(Object); } ContextsToUpdateOnToolEnd.Add(Object); };
1192 Объявляет — UUVToolEmitChangeAPI* EmitChangeAPI = NewObject<UUVToolEmitChangeAPI>();
1193 Записывает в EmitChangeAPI значение NewObject<UUVToolEmitChangeAPI>()
1194 Вызывает EmitChangeAPI->Initialize(GetInteractiveToolsContext()->ToolManager)
1195 Вызывает AddContextObject(EmitChangeAPI)
1197 Объявляет — UUVToolAssetAndChannelAPI* AssetAndLayerAPI = NewObject<UUVToolAssetAndChannelAPI>();
1198 Записывает в AssetAndLayerAPI->RequestChannelVisibilityChangeFunc значение [this](const TArray<int32>& LayerPerAsset, bool bEmitUndoTransaction) { SetDisplayedUVChannels(LayerPerAsset, bEmitUndoTransaction); }
1201 Записывает в AssetAndLayerAPI->NotifyOfAssetChannelCountChangeFunc значение [this](int32 AssetID) { // Don't currently need to do anything because the layer selection menu gets populated
		// from scratch each time that it's opened. }
1205 Записывает в AssetAndLayerAPI->GetCurrentChannelVisibilityFunc значение [this]() { TArray<int32> VisibleLayers; VisibleLayers.SetNum(ToolTargets.Num()); for (int32 AssetID = 0; AssetID < ToolTargets.Num(); ++AssetID) { VisibleLayers[AssetID] = GetDisplayedChannel(AssetID); } return VisibleLayers; }
1214 Вызывает AddContextObject(AssetAndLayerAPI)
1216 Записывает в SelectionAPI значение NewObject<UUVToolSelectionAPI>()
1217 Вызывает SelectionAPI->Initialize(GetToolManager(), GetWorld(), GetInteractiveToolsContext()->InputRouter, LivePreviewAPI, EmitChangeAPI)
1219 Вызывает AddContextObject(SelectionAPI)
1221 Объявляет — UUVEditorToolPropertiesAPI* UVEditorToolPropertiesAPI = NewObject<UUVEditorToolPropertiesAPI>();
1222 Вызывает AddContextObject(UVEditorToolPropertiesAPI)
1225 Вызывает UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(GetInteractiveToolsContext())
```

<a id="sym-182670"></a>

## UUVEditorMode::InitializeModeContexts::__anoncf59e9002402

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1184 · function

```
UUVEditorMode::InitializeModeContexts::__anoncf59e9002402(UUVToolContextObject* Object)
```

Лямбда AST · строки 1184–1190

```
1183 Захват лямбды — [this, ContextStore]
1185 Если (ensure(ContextStore->AddContextObject(Object)))
1187   Вызывает ContextsToShutdown.Add(Object)
1189 Вызывает ContextsToUpdateOnToolEnd.Add(Object)
```

<a id="sym-182671"></a>

## UUVEditorMode::InitializeModeContexts::__anoncf59e9002502

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1198 · function

```
UUVEditorMode::InitializeModeContexts::__anoncf59e9002502(const TArray<int32>& LayerPerAsset, bool bEmitUndoTransaction)
```

Лямбда AST · строки 1198–1200

```
1198 Захват лямбды — [this]
1199 Вызывает SetDisplayedUVChannels(LayerPerAsset, bEmitUndoTransaction)
```

<a id="sym-182672"></a>

## UUVEditorMode::InitializeModeContexts::__anoncf59e9002602

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1201 · function

```
UUVEditorMode::InitializeModeContexts::__anoncf59e9002602(int32 AssetID)
```

Лямбда AST · строки 1201–1204

```
1201 Захват лямбды — [this]
1201 Пустое тело функции.
```

<a id="sym-182673"></a>

## UUVEditorMode::InitializeModeContexts::__anoncf59e9002702

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1205 · function

```
UUVEditorMode::InitializeModeContexts::__anoncf59e9002702()
```

Лямбда AST · строки 1205–1213

```
1205 Захват лямбды — [this]
1206 Объявляет — TArray<int32> VisibleLayers;
1207 Вызывает VisibleLayers.SetNum(ToolTargets.Num())
1208 Цикл — for (int32 AssetID = 0; AssetID < ToolTargets.Num(); ++AssetID)
1210   Записывает в VisibleLayers[AssetID] значение GetDisplayedChannel(AssetID)
1212 Возвращает VisibleLayers
```

<a id="sym-182674"></a>

## UUVEditorMode::InitializeTargets

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1228 · function

```
void UUVEditorMode::InitializeTargets()
```

AST · строки 1228–1368

```
1230 Объявляет — using namespace UVEditorModeLocals;
1233 Вызывает check(LivePreviewWorld)
1242 Операция — typedef TArray<int32> FObjectToTargets;
1243 Объявляет — FObjectToTargets ObjectToTargetMap;
1246 Объявляет — UUVEditorSubsystem* UVSubsystem = GEditor->GetEditorSubsystem<UUVEditorSubsystem>();
1247 Вызывает UVSubsystem->BuildTargets(OriginalObjectsToEdit, GetToolTargetRequirements(), ToolTargets, &ObjectToTargetMap)
1252 Перебор — for (UToolTarget* Target : ToolTargets)
1256   Объявляет — TSharedPtr<FDynamicMesh3> AppliedCanonical = MakeShared<FDynamicMesh3>(UE::ToolTarget::GetDynamicMeshCopy(Target));
1257   Вызывает AppliedCanonicalMeshes.Add(AppliedCanonical)
1262   Объявляет — UMeshOpPreviewWithBackgroundCompute* AppliedPreview = NewObject<UMeshOpPreviewWithBackgroundCompute>();
1263   Вызывает AppliedPreview->Setup(LivePreviewWorld)
1264   Вызывает AppliedPreview->PreviewMesh->UpdatePreview(AppliedCanonical.Get())
1266   Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
1267   Вызывает AppliedPreview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
1269   Вызывает AppliedPreviews.Add(AppliedPreview)
1272 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/UVEditor/Materials/UVEditor_UnwrapMaterial"));
1287 Цикл — for (int32 AssetID = 0; AssetID < ToolTargets.Num(); ++AssetID)
1289   Объявляет — UUVEditorToolMeshInput* ToolInputObject = NewObject<UUVEditorToolMeshInput>();
1291   Если (!ToolInputObject->InitializeMeshes(ToolTargets[AssetID], AppliedCanonicalMeshes[AssetID], AppliedPreviews[AssetID], AssetID, DefaultUVLayerIndex, GetWorld(), LivePreviewWorld, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()), FUVEditorUXSettings::UVToVertPosition, FUVEditorUXSettings::VertPositionToUV))
1296     Завершает вызов без значения
1299   Если (Transforms.Num() == ToolTargets.Num())
1301     Вызывает ToolInputObject->AppliedPreview->PreviewMesh->SetTransform(Transforms[AssetID])
1303   Иначе
1305     Объявляет — int32 TargetIndex = ObjectToTargetMap.IndexOfByKey(AssetID);
1306     Если (ensure(TargetIndex != -1))
1308       Вызывает ToolInputObject->AppliedPreview->PreviewMesh->SetTransform(Transforms[TargetIndex])
1312   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, GetToolManager());
1313   Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), FUVEditorUXSettings::GetTriangleColorByTargetIndex(AssetID))
1314   Вызывает MatInstance->SetScalarParameterValue(TEXT("DepthBias"), FUVEditorUXSettings::UnwrapTriangleDepthOffset)
1315   Вызывает MatInstance->SetScalarParameterValue(TEXT("Opacity"), FUVEditorUXSettings::UnwrapTriangleOpacity)
1316   Вызывает MatInstance->SetScalarParameterValue(TEXT("UseVertexColors"), false)
1318   Записывает в ToolInputObject->bEnableTriangleVertexColors значение false
1319   Вызывает ToolInputObject->UnwrapPreview->PreviewMesh->SetMaterial( 0, MatInstance)
1323   Объявляет — UMeshElementsVisualizer* WireframeDisplay = NewObject<UMeshElementsVisualizer>(this);
1324   Вызывает WireframeDisplay->CreateInWorld(GetWorld(), FTransform::Identity)
1326   Записывает в WireframeDisplay->Settings->DepthBias значение FUVEditorUXSettings::WireframeDepthOffset
1327   Записывает в WireframeDisplay->Settings->bAdjustDepthBiasUsingMeshSize значение false
1328   Записывает в WireframeDisplay->Settings->bShowWireframe значение true
1329   Записывает в WireframeDisplay->Settings->bShowBorders значение true
1330   Записывает в WireframeDisplay->Settings->WireframeColor значение FUVEditorUXSettings::GetWireframeColorByTargetIndex(AssetID).ToFColorSRGB()
1331   Записывает в WireframeDisplay->Settings->BoundaryEdgeColor значение FUVEditorUXSettings::GetBoundaryColorByTargetIndex(AssetID).ToFColorSRGB()
1331   Операция — ;
1332   Записывает в WireframeDisplay->Settings->bShowUVSeams значение false
1333   Записывает в WireframeDisplay->Settings->bShowNormalSeams значение false
1336   Записывает в WireframeDisplay->WireframeComponent->WireframeThickness значение FUVEditorUXSettings::WireframeThickness
1337   Записывает в WireframeDisplay->WireframeComponent->BoundaryEdgeThickness значение FUVEditorUXSettings::BoundaryEdgeThickness
1340   Вызывает WireframeDisplay->SetMeshAccessFunction([ToolInputObject](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { ToolInputObject->UnwrapPreview->ProcessCurrentMesh(ProcessFunc); })
1346   Вызывает PropertyObjectsToTick.Add(WireframeDisplay->Settings)
1347   Вызывает WireframesToTick.Add(WireframeDisplay)
1350   Записывает в ToolInputObject->WireframeDisplay значение WireframeDisplay
1353   Вызывает ToolInputObject->OnCanonicalModified.AddWeakLambda(this, [this] (UUVEditorToolMeshInput* InputObject, const UUVEditorToolMeshInput::FCanonicalModifiedInfo&) { ModifiedAssetIDs.Add(InputObject->AssetID); })
1358   Вызывает ToolInputObjects.Add(ToolInputObject)
1362 Вызывает InitializeAssetNames(ToolTargets, AssetNames)
1363 Вызывает PendingUVLayerIndex.SetNumZeroed(ToolTargets.Num())
1367 Вызывает SelectionAPI->SetTargets(ToolInputObjects)
```

<a id="sym-182675"></a>

## UUVEditorMode::InitializeTargets::__anoncf59e9002802

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1340 · function

```
UUVEditorMode::InitializeTargets::__anoncf59e9002802(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 1340–1342

```
1340 Захват лямбды — [ToolInputObject]
1341 Вызывает ToolInputObject->UnwrapPreview->ProcessCurrentMesh(ProcessFunc)
```

<a id="sym-182676"></a>

## UUVEditorMode::InitializeTargets::__anoncf59e9002902

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1354 · function

```
UUVEditorMode::InitializeTargets::__anoncf59e9002902(UUVEditorToolMeshInput* InputObject, const UUVEditorToolMeshInput::FCanonicalModifiedInfo&)
```

Лямбда AST · строки 1354–1356

```
1353 Захват лямбды — [this]
1355 Вызывает ModifiedAssetIDs.Add(InputObject->AssetID)
```

<a id="sym-182677"></a>

## UUVEditorMode::EmitToolIndependentObjectChange

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1370 · function

```
void UUVEditorMode::EmitToolIndependentObjectChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

AST · строки 1370–1373

```
1372 Вызывает GetInteractiveToolsContext()->GetTransactionAPI()->AppendChange(TargetObject, MoveTemp(Change), Description)
```

<a id="sym-182678"></a>

## UUVEditorMode::HaveUnappliedChanges

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1375 · function

```
bool UUVEditorMode::HaveUnappliedChanges() const
```

AST · строки 1375–1378

```
1377 Возвращает ModifiedAssetIDs.Num() > 0
```

<a id="sym-182679"></a>

## UUVEditorMode::CanApplyChanges

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1380 · function

```
bool UUVEditorMode::CanApplyChanges() const
```

AST · строки 1380–1383

```
1382 Возвращает !bPIEModeActive && HaveUnappliedChanges()
```

<a id="sym-182680"></a>

## UUVEditorMode::GetAssetsWithUnappliedChanges

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1386 · function

```
void UUVEditorMode::GetAssetsWithUnappliedChanges(TArray<TObjectPtr<UObject>> UnappliedAssetsOut)
```

AST · строки 1386–1393

```
1388 Перебор — for (int32 AssetID : ModifiedAssetIDs)
1391   Вызывает UnappliedAssetsOut.Add(OriginalObjectsToEdit[AssetID])
```

<a id="sym-182681"></a>

## UUVEditorMode::ApplyChanges

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1395 · function

```
void UUVEditorMode::ApplyChanges()
```

AST · строки 1395–1414

```
1397 Объявляет — using namespace UVEditorModeLocals;
1399 Объявляет — FText ApplyChangesText = LOCTEXT("UVEditorApplyChangesTransaction", "UV Editor Apply Changes");
1400 Вызывает GetToolManager()->BeginUndoTransaction(ApplyChangesText)
1402 Перебор — for (int32 AssetID : ModifiedAssetIDs)
1405   Вызывает UE::ToolTarget::CommitDynamicMeshUVUpdate(ToolTargets[AssetID], AppliedCanonicalMeshes[AssetID].Get())
1408 Вызывает GetInteractiveToolsContext()->GetTransactionAPI()->AppendChange( this, MakeUnique<UVEditorModeChange::FApplyChangesChange>(ModifiedAssetIDs), ApplyChangesText)
1410 Вызывает ModifiedAssetIDs.Reset()
1411 Вызывает GetInteractiveToolsContext()->GetTransactionAPI()->EndUndoTransaction()
1413 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-182682"></a>

## UUVEditorMode::UpdateActiveUDIMs

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1417 · function

```
void UUVEditorMode::UpdateActiveUDIMs()
```

AST · строки 1417–1472

```
1419 Объявляет — bool bEnableUDIMSupport = (FUVEditorUXSettings::CVarEnablePrototypeUDIMSupport.GetValueOnGameThread() > 0);
1420 Если (!bEnableUDIMSupport)
1422   Завершает вызов без значения
1425 Если (!UVEditorUDIMProperties)
1427   Завершает вызов без значения
1430 Объявляет — TSet<FUDIMSpecifier> ActiveUDIMs(UVEditorUDIMProperties->ActiveUDIMs);
1431 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
1432 Объявляет — UUVTool2DViewportAPI* UVTool2DViewportAPI = ContextStore->FindContext<UUVTool2DViewportAPI>();
1433 Если (UVTool2DViewportAPI)
1435   Объявляет — TArray<FUDIMBlock> Blocks;
1436   Если (ActiveUDIMs.Num() > 0)
1438     Вызывает Blocks.Reserve(ActiveUDIMs.Num())
1439     Перебор — for (FUDIMSpecifier& UDIMSpecifier : ActiveUDIMs)
1441       Вызывает Blocks.Add({ UDIMSpecifier.UDIM, UDIMSpecifier.TextureResolution })
1442       Записывает в UDIMSpecifier.UCoord значение Blocks.Last().BlockU()
1443       Записывает в UDIMSpecifier.VCoord значение Blocks.Last().BlockV()
1446   Вызывает UVTool2DViewportAPI->SetUDIMBlocks(Blocks, true)
1448 Записывает в UVEditorUDIMProperties->ActiveUDIMs значение ActiveUDIMs.Array()
1449 Вызывает UVEditorUDIMProperties->SilentUpdateWatcherAtIndex(UDIMsChangedWatcherId)
1451 Если (BackgroundVisualization)
1453   Вызывает BackgroundVisualization->Settings->UDIMBlocks.Empty()
1454   Вызывает BackgroundVisualization->Settings->UDIMBlocks.Reserve(ActiveUDIMs.Num())
1455   Перебор — for (FUDIMSpecifier& UDIMSpecifier : ActiveUDIMs)
1457     Вызывает BackgroundVisualization->Settings->UDIMBlocks.Add(UDIMSpecifier.UDIM)
1459   Вызывает BackgroundVisualization->Settings->CheckAndUpdateWatched()
1462 Если (DistortionVisualization)
1464   Вызывает DistortionVisualization->Settings->PerUDIMTextureResolution.Empty()
1465   Вызывает DistortionVisualization->Settings->PerUDIMTextureResolution.Reserve(ActiveUDIMs.Num())
1466   Перебор — for (FUDIMSpecifier& UDIMSpecifier : ActiveUDIMs)
1468     Вызывает DistortionVisualization->Settings->PerUDIMTextureResolution.Add(UDIMSpecifier.UDIM, UDIMSpecifier.TextureResolution)
1470   Вызывает DistortionVisualization->Settings->CheckAndUpdateWatched()
```

<a id="sym-182683"></a>

## UUVEditorMode::PopulateUDIMsByAsset

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1474 · function

```
void UUVEditorMode::PopulateUDIMsByAsset(int32 AssetId,TArray<FUDIMSpecifier> & UDIMsOut) const
```

AST · строки 1474–1503

```
1476 Вызывает UDIMsOut.Empty()
1477 Если (AssetId < 0 || AssetId >= ToolInputObjects.Num())
1479   Завершает вызов без значения
1482 Если (ToolInputObjects[AssetId]->AppliedCanonical->HasAttributes() && ToolInputObjects[AssetId]->UVLayerIndex >= 0)
1484   Объявляет — FDynamicMeshUVOverlay* UVLayer = ToolInputObjects[AssetId]->AppliedCanonical->Attributes()->GetUVLayer(ToolInputObjects[AssetId]->UVLayerIndex);
1485   Объявляет — FDynamicMeshUDIMClassifier TileClassifier(UVLayer);
1486   Объявляет — TArray<FVector2i> Tiles = TileClassifier.ActiveTiles();
1487   Перебор — for (FVector2i Tile : Tiles)
1489     Если (Tile.X >= 10 || Tile.X < 0 || Tile.Y < 0)
1491       Вызывает UE_LOGF(LogUVEditor, Warning, "Tile <%d,%d> is out of bounds of the UDIM10 convention, skipping...", Tile.X, Tile.Y)
1493     Иначе
1495       Объявляет — FUDIMSpecifier UDIMSpecifier;
1496       Записывает в UDIMSpecifier.UCoord значение Tile.X
1497       Записывает в UDIMSpecifier.VCoord значение Tile.Y
1498       Записывает в UDIMSpecifier.UDIM значение UE::TextureUtilitiesCommon::GetUDIMIndex(Tile.X, Tile.Y)
1499       Вызывает UDIMsOut.AddUnique(UDIMSpecifier)
```

<a id="sym-182684"></a>

## UUVEditorMode::UpdateTriangleMaterialBasedOnBackground

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1505 · function

```
void UUVEditorMode::UpdateTriangleMaterialBasedOnBackground(bool IsBackgroundVisible)
```

Передаёт управление UpdateTriangleMaterialBasedOnDisplaySettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1505–1508

```
1507 Вызывает UpdateTriangleMaterialBasedOnDisplaySettings()
```

<a id="sym-182685"></a>

## UUVEditorMode::UpdateTriangleMaterialBasedOnDisplaySettings

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1510 · function

```
void UUVEditorMode::UpdateTriangleMaterialBasedOnDisplaySettings()
```

AST · строки 1510–1543

```
1512 Объявляет — float TriangleOpacity;
1515 Если (BackgroundVisualization && BackgroundVisualization->Settings && BackgroundVisualization->Settings->bVisible)
1517   Записывает в TriangleOpacity значение FUVEditorUXSettings::UnwrapTriangleOpacityWithBackground
1519 Иначе
1521   Записывает в TriangleOpacity значение FUVEditorUXSettings::UnwrapTriangleOpacity
1524 Объявляет — bool bUseVertexColors = DistortionVisualization && DistortionVisualization->Settings && DistortionVisualization->Settings->bVisible;
1528 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/UVEditor/Materials/UVEditor_UnwrapMaterial"));
1529 Если (Material != nullptr)
1531   Цикл — for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID)
1532     Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, GetToolManager());
1533     Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), FUVEditorUXSettings::GetTriangleColorByTargetIndex(AssetID))
1534     Вызывает MatInstance->SetScalarParameterValue(TEXT("DepthBias"), FUVEditorUXSettings::UnwrapTriangleDepthOffset)
1535     Вызывает MatInstance->SetScalarParameterValue(TEXT("Opacity"), TriangleOpacity)
1536     Вызывает MatInstance->SetScalarParameterValue(TEXT("UseVertexColors"), bUseVertexColors)
1538     Записывает в ToolInputObjects[AssetID]->bEnableTriangleVertexColors значение bUseVertexColors
1539     Вызывает ToolInputObjects[AssetID]->UnwrapPreview->PreviewMesh->SetMaterial( 0, MatInstance)
```

<a id="sym-182686"></a>

## UUVEditorMode::UpdatePreviewMaterialBasedOnBackground

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1545 · function

```
void UUVEditorMode::UpdatePreviewMaterialBasedOnBackground()
```

AST · строки 1545–1560

```
1547 Цикл — for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID)
1548   Записывает в ToolInputObjects[AssetID]->AppliedPreview->OverrideMaterial значение nullptr
1550 Если (BackgroundVisualization->Settings->bVisible)
1552   Цикл — for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID)
1553     Объявляет — TObjectPtr<UMaterialInstanceDynamic> BackgroundMaterialOverride = UMaterialInstanceDynamic::Create(BackgroundVisualization->BackgroundMaterial->Parent, this);
1554     Вызывает BackgroundMaterialOverride->CopyInterpParameters(BackgroundVisualization->BackgroundMaterial)
1555     Вызывает BackgroundMaterialOverride->SetScalarParameterValue(TEXT("UVChannel"), static_cast<float>(GetDisplayedChannel(AssetID)))
1557     Записывает в ToolInputObjects[AssetID]->AppliedPreview->OverrideMaterial значение BackgroundMaterialOverride
```

<a id="sym-182687"></a>

## UUVEditorMode::FocusLivePreviewCameraOnSelection

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1562 · function

```
void UUVEditorMode::FocusLivePreviewCameraOnSelection()
```

AST · строки 1562–1599

```
1564 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
1565 Объявляет — UUVToolLivePreviewAPI* LivePreviewAPI = ContextStore->FindContext<UUVToolLivePreviewAPI>();
1566 Если (!LivePreviewAPI)
1568   Завершает вызов без значения
1571 Объявляет — FAxisAlignedBox3d SelectionBoundingBox;
1573 Объявляет — const TArray<FUVToolSelection>& CurrentSelections = SelectionAPI->GetSelections();
1574 Объявляет — const TArray<FUVToolSelection>& CurrentUnsetSelections = SelectionAPI->GetUnsetElementAppliedMeshSelections();
1576 Перебор — for (const FUVToolSelection& Selection : CurrentSelections)
1578   Объявляет — FTransform3d Transform = Selection.Target->AppliedPreview->PreviewMesh->GetTransform();
1579   Вызывает SelectionBoundingBox.Contain(Selection.GetConvertedSelectionForAppliedMesh().ToBoundingBox(*Selection.Target->AppliedCanonical, Transform))
1581 Перебор — for (const FUVToolSelection& Selection : CurrentUnsetSelections)
1583   Объявляет — FTransform3d Transform = Selection.Target->AppliedPreview->PreviewMesh->GetTransform();
1584   Вызывает SelectionBoundingBox.Contain(Selection.ToBoundingBox(*Selection.Target->AppliedCanonical, Transform))
1586 Если (CurrentSelections.Num() == 0 && CurrentUnsetSelections.Num() == 0)
1588   Цикл — for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID)
1590     Объявляет — FTransform3d Transform = ToolInputObjects[AssetID]->AppliedPreview->PreviewMesh->GetTransform();
1591     Объявляет — FAxisAlignedBox3d ObjectBoundingBox = ToolInputObjects[AssetID]->AppliedCanonical->GetBounds();
1592     Записывает в ObjectBoundingBox.Max значение Transform.TransformPosition(ObjectBoundingBox.Max)
1593     Записывает в ObjectBoundingBox.Min значение Transform.TransformPosition(ObjectBoundingBox.Min)
1594     Вызывает SelectionBoundingBox.Contain(ObjectBoundingBox)
1598 Вызывает LivePreviewAPI->SetLivePreviewCameraToLookAtVolume(SelectionBoundingBox)
```

<a id="sym-182688"></a>

## UUVEditorMode::ModeTick

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1601 · function

```
void UUVEditorMode::ModeTick(float DeltaTime)
```

AST · строки 1601–1682

```
1603 Объявляет — using namespace UVEditorModeLocals;
1605 Вызывает Super::ModeTick(DeltaTime)
1607 Объявляет — bool bSwitchingLayers = false;
1608 Цикл — for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID)
1610   Если (ToolInputObjects[AssetID]->UVLayerIndex != PendingUVLayerIndex[AssetID])
1612     Записывает в bSwitchingLayers значение true
1613     Выходит из ближайшего цикла или switch — break;
1617 Если (bSwitchingLayers)
1622   Вызывает GetInteractiveToolsContext()->ToolManager->DeactivateTool(EToolSide::Mouse, EToolShutdownType::Cancel)
1627   Вызывает GetToolManager()->BeginUndoTransaction(UVLayerChangeTransactionName)
1629   Вызывает SetDisplayedUVChannels(PendingUVLayerIndex, true)
1631   Вызывает ActivateDefaultTool()
1633   Вызывает GetToolManager()->EndUndoTransaction()
1636 Перебор — for (TObjectPtr<UInteractiveToolPropertySet>& Propset : PropertyObjectsToTick)
1638   Если (Propset)
1640     Если (Propset->IsPropertySetEnabled())
1642       Вызывает Propset->CheckAndUpdateWatched()
1644     Иначе
1646       Вызывает Propset->SilentUpdateWatched()
1651 Перебор — for (TWeakObjectPtr<UMeshElementsVisualizer> WireframeDisplay : WireframesToTick)
1653   Если (WireframeDisplay.IsValid())
1655     Вызывает WireframeDisplay->OnTick(DeltaTime)
1659 Если (BackgroundVisualization)
1661   Вызывает BackgroundVisualization->OnTick(DeltaTime)
1664 Если (DistortionVisualization)
1666   Вызывает DistortionVisualization->OnTick(DeltaTime)
1669 Цикл — for (int i = 0; i < ToolInputObjects.Num(); ++i)
1671   Объявляет — TObjectPtr<UUVEditorToolMeshInput> ToolInput = ToolInputObjects[i];
1672   Вызывает ToolInput->AppliedPreview->Tick(DeltaTime)
1673   Вызывает ToolInput->UnwrapPreview->Tick(DeltaTime)
1677 Если (GetInteractiveToolsContext() && !GetInteractiveToolsContext()->HasActiveTool())
1679   Вызывает ActivateDefaultTool()
```

<a id="sym-182689"></a>

## UUVEditorMode::SetSimulationWarning

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1684 · function

```
void UUVEditorMode::SetSimulationWarning(bool bEnabled)
```

AST · строки 1684–1691

```
1686 Если (Toolkit.IsValid())
1688   Объявляет — FUVEditorModeToolkit* UVEditorModeToolkit = StaticCast<FUVEditorModeToolkit*>(Toolkit.Get());
1689   Вызывает UVEditorModeToolkit->EnableShowPIEWarning(bEnabled)
```

<a id="sym-182690"></a>

## UUVEditorMode::GetNumUVChannels

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1693 · function

```
int32 UUVEditorMode::GetNumUVChannels(int32 AssetID) const
```

AST · строки 1693–1702

```
1695 Если (AssetID < 0 || AssetID >= AppliedCanonicalMeshes.Num())
1697   Возвращает IndexConstants::InvalidID
1700 Возвращает AppliedCanonicalMeshes[AssetID]->HasAttributes() ? AppliedCanonicalMeshes[AssetID]->Attributes()->NumUVLayers() : 0
```

<a id="sym-182691"></a>

## UUVEditorMode::GetDisplayedChannel

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1704 · function

```
int32 UUVEditorMode::GetDisplayedChannel(int32 AssetID) const
```

AST · строки 1704–1712

```
1706 Если (!ensure(AssetID >= 0 && AssetID < ToolInputObjects.Num()))
1708   Возвращает IndexConstants::InvalidID
1711 Возвращает ToolInputObjects[AssetID]->UVLayerIndex
1711 Операция — ;
```

<a id="sym-182692"></a>

## UUVEditorMode::RequestUVChannelChange

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1714 · function

```
void UUVEditorMode::RequestUVChannelChange(int32 AssetID,int32 Channel)
```

AST · строки 1714–1724

```
1716 Если (!ensure( AssetID >= 0 && AssetID < ToolTargets.Num()) && Channel >= 0 && Channel < GetNumUVChannels(AssetID))
1720   Завершает вызов без значения
1723 Записывает в PendingUVLayerIndex[AssetID] значение Channel
```

<a id="sym-182693"></a>

## UUVEditorMode::ChangeInputObjectLayer

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1726 · function

```
void UUVEditorMode::ChangeInputObjectLayer(int32 AssetID,int32 NewLayerIndex)
```

AST · строки 1726–1745

```
1728 Объявляет — using namespace UVEditorModeLocals;
1730 Если (!ensure(AssetID >= 0 && AssetID < ToolInputObjects.Num() && ToolInputObjects[AssetID]->AssetID == AssetID))
1733   Завершает вызов без значения
1736 Объявляет — UUVEditorToolMeshInput* InputObject = ToolInputObjects[AssetID];
1737 Если (InputObject->UVLayerIndex != NewLayerIndex)
1739   Записывает в InputObject->UVLayerIndex значение NewLayerIndex
1740   Вызывает InputObject->UpdateAllFromAppliedCanonical()
1743 Записывает в PendingUVLayerIndex[AssetID] значение InputObject->UVLayerIndex
1744 Вызывает UpdatePreviewMaterialBasedOnBackground()
```

<a id="sym-182694"></a>

## UUVEditorMode::SetDisplayedUVChannels

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorMode.cpp, строка 1747 · function

```
void UUVEditorMode::SetDisplayedUVChannels(const TArray<int32> & LayerPerAsset,bool bEmitUndoTransaction)
```

AST · строки 1747–1773

```
1753 Если (SelectionAPI)
1755   Вызывает SelectionAPI->ClearSelections(true, bEmitUndoTransaction)
1759 Цикл — for (int32 AssetID = 0; AssetID < ToolInputObjects.Num(); ++AssetID)
1761   Если (ToolInputObjects[AssetID]->UVLayerIndex != LayerPerAsset[AssetID])
1763     Если (bEmitUndoTransaction)
1765       Вызывает GetInteractiveToolsContext()->GetTransactionAPI()->AppendChange(this, MakeUnique<UVEditorModeLocals::FInputObjectUVLayerChange>(AssetID, ToolInputObjects[AssetID]->UVLayerIndex, LayerPerAsset[AssetID]), UVEditorModeLocals::UVLayerChangeTransactionName)
1770     Вызывает ChangeInputObjectLayer(AssetID, LayerPerAsset[AssetID])
```

<a id="sym-182695"></a>

## UUVEditorUVChannelProperties::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeChannelProperties.cpp, строка 12 · function

```
void UUVEditorUVChannelProperties::Initialize(TArray<TObjectPtr<UToolTarget>> & TargetObjects,TArray<TSharedPtr<UE::Geometry::FDynamicMesh3>> AppliedCanonicalMeshes,bool bInitializeSelection)
```

AST · строки 12–42

```
17 Если (!ensure(TargetObjects.Num() == AppliedCanonicalMeshes.Num()))
19   Завершает вызов без значения
22 Вызывает UVAssetNames.Reset(TargetObjects.Num())
23 Вызывает NumUVLayersPerAsset.Reset(TargetObjects.Num())
25 Цикл — for (int i = 0; i < TargetObjects.Num(); ++i)
27   Вызывает UVAssetNames.Add(UE::ToolTarget::GetHumanReadableName(TargetObjects[i]))
29   Объявляет — int32 NumUVChannels = AppliedCanonicalMeshes[i]->HasAttributes() ? AppliedCanonicalMeshes[i]->Attributes()->NumUVLayers() : 0;
32   Вызывает NumUVLayersPerAsset.Add(NumUVChannels)
35 Вызывает UVChannelNames.Reset()
36 Если (bInitializeSelection)
38   Записывает в Asset значение UVAssetNames[0]
39   Вызывает GetUVChannelNames()
40   Записывает в UVChannel значение UVChannelNames.Num() > 0 ? UVChannelNames[0] : TEXT("")
```

<a id="sym-182696"></a>

## UUVEditorUVChannelProperties::GetAssetNames

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeChannelProperties.cpp, строка 44 · function

```
const TArray<FString> & UUVEditorUVChannelProperties::GetAssetNames()
```

Границы Ctags · строки 44–47

```
46 Возвращает UVAssetNames
```

<a id="sym-182697"></a>

## UUVEditorUVChannelProperties::GetUVChannelNames

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeChannelProperties.cpp, строка 49 · function

```
const TArray<FString> & UUVEditorUVChannelProperties::GetUVChannelNames()
```

Границы Ctags · строки 49–69

```
51 Объявляет — int32 FoundAssetIndex = UVAssetNames.IndexOfByKey(Asset);
53 Если (FoundAssetIndex == INDEX_NONE)
55   Вызывает UVChannelNames.Reset()
56   Возвращает UVChannelNames
59 Если (UVChannelNames.Num() != NumUVLayersPerAsset[FoundAssetIndex])
61   Вызывает UVChannelNames.Reset()
62   Цикл — for (int32 i = 0; i < NumUVLayersPerAsset[FoundAssetIndex]; ++i)
64     Вызывает UVChannelNames.Add(FString::Printf(TEXT("UV%d"), i))
68 Возвращает UVChannelNames
```

<a id="sym-182698"></a>

## UUVEditorUVChannelProperties::ValidateUVAssetSelection

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeChannelProperties.cpp, строка 71 · function

```
bool UUVEditorUVChannelProperties::ValidateUVAssetSelection(bool bUpdateIfInvalid)
```

AST · строки 71–83

```
73 Объявляет — int32 FoundIndex = UVAssetNames.IndexOfByKey(Asset);
74 Если (FoundIndex == INDEX_NONE)
76   Если (bUpdateIfInvalid)
78     Записывает в Asset значение (UVAssetNames.Num() > 0) ? UVAssetNames[0] : TEXT("")
80   Возвращает false
82 Возвращает true
```

<a id="sym-182699"></a>

## UUVEditorUVChannelProperties::ValidateUVChannelSelection

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeChannelProperties.cpp, строка 85 · function

```
bool UUVEditorUVChannelProperties::ValidateUVChannelSelection(bool bUpdateIfInvalid)
```

AST · строки 85–115

```
87 Объявляет — bool bValid = ValidateUVAssetSelection(bUpdateIfInvalid);
89 Объявляет — int32 FoundAssetIndex = UVAssetNames.IndexOfByKey(Asset);
90 Если (FoundAssetIndex == INDEX_NONE)
92   Если (bUpdateIfInvalid)
94     Записывает в UVChannel значение TEXT("")
96   Возвращает false
99 Объявляет — int32 FoundIndex = UVChannelNames.IndexOfByKey(UVChannel);
100 Если (FoundIndex >= NumUVLayersPerAsset[FoundAssetIndex])
102   Записывает в FoundIndex значение INDEX_NONE
105 Если (FoundIndex == INDEX_NONE)
107   Если (bUpdateIfInvalid)
109     Записывает в UVChannel значение (NumUVLayersPerAsset[FoundAssetIndex] > 0) ? UVChannelNames[0] : TEXT("")
111   Возвращает false
114 Возвращает bValid
```

<a id="sym-182700"></a>

## UUVEditorUVChannelProperties::GetSelectedAssetID

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeChannelProperties.cpp, строка 117 · function

```
int32 UUVEditorUVChannelProperties::GetSelectedAssetID()
```

AST · строки 117–125

```
119 Объявляет — int32 FoundIndex = UVAssetNames.IndexOfByKey(Asset);
120 Если (FoundIndex == INDEX_NONE)
122   Возвращает INDEX_NONE
124 Возвращает FoundIndex
```

<a id="sym-182701"></a>

## UUVEditorUVChannelProperties::GetSelectedChannelIndex

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeChannelProperties.cpp, строка 127 · function

```
int32 UUVEditorUVChannelProperties::GetSelectedChannelIndex(bool bForceToZeroOnFailure)
```

AST · строки 127–141

```
129 Объявляет — int32 FoundAssetIndex = UVAssetNames.IndexOfByKey(Asset);
130 Если (FoundAssetIndex == INDEX_NONE)
132   Возвращает INDEX_NONE
135 Объявляет — int32 FoundUVIndex = UVChannelNames.IndexOfByKey(UVChannel);
136 Если (!ensure(FoundUVIndex < NumUVLayersPerAsset[FoundAssetIndex]))
138   Возвращает INDEX_NONE
140 Возвращает FoundUVIndex
```

<a id="sym-182702"></a>

## FUVEditorModeToolkit::FUVEditorModeToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 40 · function

```
FUVEditorModeToolkit::FUVEditorModeToolkit()
```

AST · строки 40–73

```
47 Операция — SAssignNew(ToolkitWidget, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ToolWarningArea, STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f))) //TODO: This probably needs to not be hardcoded .Text(FText::GetEmpty()) .Visibility(EVisibility::Collapsed) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ModeWarningArea, STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f))) //TODO: This probably needs to not be hardcoded .Text(FText::GetEmpty()) .Visibility(EVisibility::Collapsed) ] + SVerticalBox::Slot() [ SAssignNew(ToolDetailsContainer, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) ]
```

<a id="sym-182703"></a>

## FUVEditorModeToolkit::~FUVEditorModeToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 75 · function

```
FUVEditorModeToolkit::~FUVEditorModeToolkit()
```

AST · строки 75–87

```
77 Объявляет — UEdMode* Mode = GetScriptableEditorMode().Get();
78 Если (ensure(Mode))
80   Объявляет — UEditorInteractiveToolsContext* Context = Mode->GetInteractiveToolsContext();
81   Если (ensure(Context))
83     Вызывает Context->OnToolNotificationMessage.RemoveAll(this)
84     Вызывает Context->OnToolWarningMessage.RemoveAll(this)
```

<a id="sym-182704"></a>

## FUVEditorModeToolkit::Init

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 89 · function

```
void FUVEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 89–226

```
91 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
93 Объявляет — UUVEditorMode* UVEditorMode = Cast<UUVEditorMode>(GetScriptableEditorMode());
94 Вызывает check(UVEditorMode)
95 Объявляет — UEditorInteractiveToolsContext* InteractiveToolsContext = UVEditorMode->GetInteractiveToolsContext();
96 Вызывает check(InteractiveToolsContext)
101 Вызывает InteractiveToolsContext->ToolManager->ConfigureChangeTrackingMode(EToolChangeTrackingMode::NoChangeTracking)
104 Вызывает ClearNotification()
105 Вызывает ClearWarning()
106 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->OnToolNotificationMessage.AddSP(this, &FUVEditorModeToolkit::PostNotification)
107 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->OnToolWarningMessage.AddSP(this, &FUVEditorModeToolkit::PostWarning)
110 Вызывает ToolDetailsContainer->SetContent(DetailsView.ToSharedRef())
114 Операция — SAssignNew(ViewportOverlayWidget, SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image_Lambda([this] () { return ActiveToolIcon; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(this, &FUVEditorModeToolkit::GetActiveToolDisplayName) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0, 0.f, 2.f, 0.f)) [ SNew(SPrimaryButton) .Text(LOCTEXT("OverlayAccept", "Accept")) .ToolTipText(LOCTEXT("OverlayAcceptTooltip", "Accept/Commit the results of the active Tool [Enter]")) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept); Cast<UUVEditorMode>(GetScriptableEditorMode())->ActivateDefaultTool(); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("OverlayCancel", "Cancel")) .ToolTipText(LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel); Cast<UUVEditorMode>(GetScriptableEditorMode())->ActivateDefaultTool(); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("OverlayComplete", "Complete")) .ToolTipText(LOCTEXT("OverlayCompleteTooltip", "Exit the active Tool [Enter]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); Cast<UUVEditorMode>(GetScriptableEditorMode())->ActivateDefaultTool(); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode()); return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ]
205 Записывает в GizmoNumericalUIOverlayWidget значение SNew(STransformGizmoNumericalUIOverlay) .bPositionRelativeToBottom(true) .DefaultLeftPadding(15.0f) // Unlike the level editor, we don't have an axis indicator that we have to be above, so this value is different .DefaultVerticalPadding(15.0f) // Enable non-delta mode by giving a default reference transform .DefaultLocalReferenceTransform(FTransform()) // Make our displays show 0-1 units instead of world units. .InternalToDisplayFunction([](const FVector3d& WorldPosition) { FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(WorldPosition); return FVector3d(UV.X, UV.Y, 0); }) .DisplayToInternalFunction([](const FVector3d& UVPosition) { return FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(FVector2f(UVPosition.X, UVPosition.Y)); }) .TranslationScrubSensitivity(1 / FUVEditorUXSettings::UVMeshScalingFactor)
225 Вызывает GetToolkitHost()->AddViewportOverlayWidget(GizmoNumericalUIOverlayWidget.ToSharedRef())
```

<a id="sym-182705"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460102

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 133 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460102()
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Возвращает ActiveToolIcon
```

<a id="sym-182706"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460202

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 152 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460202()
```

Лямбда AST · строки 152–156

```
152 Захват лямбды — [this]
153 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept)
154 Вызывает Cast<UUVEditorMode>(GetScriptableEditorMode())->ActivateDefaultTool()
155 Возвращает FReply::Handled()
```

<a id="sym-182707"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460302

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 157 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460302()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [this]
157 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool()
```

<a id="sym-182708"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460402

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 158 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460402()
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [this]
158 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-182709"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460502

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 171 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460502()
```

Лямбда AST · строки 171–175

```
171 Захват лямбды — [this]
172 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
173 Вызывает Cast<UUVEditorMode>(GetScriptableEditorMode())->ActivateDefaultTool()
174 Возвращает FReply::Handled()
```

<a id="sym-182710"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460602

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 176 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460602()
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [this]
176 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-182711"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460702

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 177 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460702()
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [this]
177 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-182712"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460802

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 190 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460802()
```

Лямбда AST · строки 190–194

```
190 Захват лямбды — [this]
191 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed)
192 Вызывает Cast<UUVEditorMode>(GetScriptableEditorMode())->ActivateDefaultTool()
193 Возвращает FReply::Handled()
```

<a id="sym-182713"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460902

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 195 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460902()
```

Лямбда AST · строки 195–198

```
195 Захват лямбды — [this]
196 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode());
197 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-182714"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460a02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 199 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460a02()
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — [this]
199 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-182715"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460b02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 214 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460b02(const FVector3d& WorldPosition)
```

Лямбда AST · строки 214–217

```
213 Захват лямбды — []
215 Объявляет — FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(WorldPosition);
216 Возвращает FVector3d(UV.X, UV.Y, 0)
```

<a id="sym-182716"></a>

## FUVEditorModeToolkit::Init::__anondc8ad0460c02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 219 · function

```
FUVEditorModeToolkit::Init::__anondc8ad0460c02(const FVector3d& UVPosition)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — []
220 Возвращает FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(FVector2f(UVPosition.X, UVPosition.Y))
```

<a id="sym-182717"></a>

## FUVEditorModeToolkit::InitializeAfterModeSetup

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 228 · function

```
void FUVEditorModeToolkit::InitializeAfterModeSetup()
```

AST · строки 228–240

```
230 Если (bFirstInitializeAfterModeSetup)
232   Если (ensure(GizmoNumericalUIOverlayWidget.IsValid()))
235     Вызывает GizmoNumericalUIOverlayWidget->BindToGizmoContextObject(GetScriptableEditorMode()->GetInteractiveToolsContext())
237   Записывает в bFirstInitializeAfterModeSetup значение false
```

<a id="sym-182718"></a>

## FUVEditorModeToolkit::GetToolkitFName

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 242 · function

```
FName FUVEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "UVEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает FName("UVEditorMode")
```

<a id="sym-182719"></a>

## FUVEditorModeToolkit::GetBaseToolkitName

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 247 · function

```
FText FUVEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "UVEditorModeToolkit", "DisplayName", "UVEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает NSLOCTEXT("UVEditorModeToolkit", "DisplayName", "UVEditorMode")
```

<a id="sym-182720"></a>

## FUVEditorModeToolkit::CreateChannelMenu

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 252 · function

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateChannelMenu()
```

AST · строки 252–298

```
254 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode());
256 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
257 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
260 Объявляет — const TArray<FString>& AssetNames = Mode->GetAssetNames();
261 Цикл — for (int32 AssetID = 0; AssetID < AssetNames.Num(); ++AssetID)
263   Вызывает MenuBuilder.AddSubMenu( FText::AsCultureInvariant(AssetNames[AssetID]), // label FText(), // tooltip FNewMenuDelegate::CreateWeakLambda(Mode, [this, Mode, AssetID](FMenuBuilder& SubMenuBuilder) { // Inside each submenu, create a button for each channel int32 NumChannels = Mode->GetNumUVChannels(AssetID); for (int32 Channel = 0; Channel < NumChannels; ++Channel) { SubMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ChannelLabel", "UV Channel {0}"), Channel), // label FText(), // tooltip FSlateIcon(), FUIAction( FExecuteAction::CreateWeakLambda(Mode, [Mode, AssetID, Channel]() { Mode->RequestUVChannelChange(AssetID, Channel); // A bit of a hack to force the menu to close if the checkbox is clicked (which usually doesn't // close the menu) FSlateApplication::Get().DismissAllMenus(); }), FCanExecuteAction::CreateWeakLambda(Mode, []() { return true; }), FIsActionChecked::CreateWeakLambda(Mode, [Mode, AssetID, Channel]() { return Mode->GetDisplayedChannel(AssetID) == Channel; })), NAME_None, EUserInterfaceActionType::RadioButton); } }))
297 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-182721"></a>

## FUVEditorModeToolkit::CreateChannelMenu::__anondc8ad0460d02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 267 · function

```
FUVEditorModeToolkit::CreateChannelMenu::__anondc8ad0460d02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 267–294

```
266 Захват лямбды — [this, Mode, AssetID]
270 Объявляет — int32 NumChannels = Mode->GetNumUVChannels(AssetID);
271 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
273   Вызывает SubMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ChannelLabel", "UV Channel {0}"), Channel), // label FText(), // tooltip FSlateIcon(), FUIAction( FExecuteAction::CreateWeakLambda(Mode, [Mode, AssetID, Channel]() { Mode->RequestUVChannelChange(AssetID, Channel); // A bit of a hack to force the menu to close if the checkbox is clicked (which usually doesn't // close the menu) FSlateApplication::Get().DismissAllMenus(); }), FCanExecuteAction::CreateWeakLambda(Mode, []() { return true; }), FIsActionChecked::CreateWeakLambda(Mode, [Mode, AssetID, Channel]() { return Mode->GetDisplayedChannel(AssetID) == Channel; })), NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-182722"></a>

## FUVEditorModeToolkit::CreateChannelMenu::__anondc8ad0460d02::__anondc8ad0460e02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 279 · function

```
FUVEditorModeToolkit::CreateChannelMenu::__anondc8ad0460d02::__anondc8ad0460e02()
```

Лямбда AST · строки 279–285

```
278 Захват лямбды — [Mode, AssetID, Channel]
280 Вызывает Mode->RequestUVChannelChange(AssetID, Channel)
284 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-182723"></a>

## FUVEditorModeToolkit::CreateChannelMenu::__anondc8ad0460d02::__anondc8ad0460f02

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 286 · function

```
FUVEditorModeToolkit::CreateChannelMenu::__anondc8ad0460d02::__anondc8ad0460f02()
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — []
286 Возвращает true
```

<a id="sym-182724"></a>

## FUVEditorModeToolkit::CreateChannelMenu::__anondc8ad0460d02::__anondc8ad0461002

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 288 · function

```
FUVEditorModeToolkit::CreateChannelMenu::__anondc8ad0460d02::__anondc8ad0461002()
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [Mode, AssetID, Channel]
289 Возвращает Mode->GetDisplayedChannel(AssetID) == Channel
```

<a id="sym-182725"></a>

## FUVEditorModeToolkit::CreateBackgroundSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 300 · function

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateBackgroundSettingsWidget()
```

AST · строки 300–304

```
302 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode());
303 Возвращает CreateDisplaySettingsWidget(Mode->GetBackgroundSettingsObject())
```

<a id="sym-182726"></a>

## FUVEditorModeToolkit::CreateDistortionVisualsSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 306 · function

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateDistortionVisualsSettingsWidget()
```

AST · строки 306–310

```
308 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode());
309 Возвращает CreateDisplaySettingsWidget(Mode->GetDistortionVisualsSettingsObject())
```

<a id="sym-182727"></a>

## FUVEditorModeToolkit::CreateGridSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 312 · function

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateGridSettingsWidget()
```

AST · строки 312–316

```
314 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode());
315 Возвращает CreateDisplaySettingsWidget(Mode->GetGridSettingsObject())
```

<a id="sym-182728"></a>

## FUVEditorModeToolkit::CreateUnwrappedUXSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 318 · function

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateUnwrappedUXSettingsWidget()
```

AST · строки 318–322

```
320 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode());
321 Возвращает CreateDisplaySettingsWidget(Mode->GetUnwrappedUXSettingsObject())
```

<a id="sym-182729"></a>

## FUVEditorModeToolkit::CreateLivePreviewUXSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 324 · function

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateLivePreviewUXSettingsWidget()
```

AST · строки 324–328

```
326 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode());
327 Возвращает CreateDisplaySettingsWidget(Mode->GetLivePreviewUXSettingsObject())
```

<a id="sym-182730"></a>

## FUVEditorModeToolkit::CreateUDIMSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 330 · function

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateUDIMSettingsWidget()
```

AST · строки 330–334

```
332 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode());
333 Возвращает CreateDisplaySettingsWidget(Mode->GetUDIMSettingsObject())
```

<a id="sym-182731"></a>

## FUVEditorModeToolkit::GetToolDisplaySettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 336 · function

```
TSharedRef<SWidget> FUVEditorModeToolkit::GetToolDisplaySettingsWidget()
```

AST · строки 336–350

```
338 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode());
339 Объявляет — UObject* SettingsObject = Mode->GetToolDisplaySettingsObject();
340 Если (SettingsObject)
342   Возвращает CreateDisplaySettingsWidget(SettingsObject)
344 Иначе
346   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0)
```

<a id="sym-182732"></a>

## FUVEditorModeToolkit::MakeGizmoNumericalUISubMenu

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 352 · function

```
void FUVEditorModeToolkit::MakeGizmoNumericalUISubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 352–358

```
354 Если (GizmoNumericalUIOverlayWidget.IsValid())
356   Вызывает GizmoNumericalUIOverlayWidget->MakeNumericalUISubMenu(MenuBuilder)
```

<a id="sym-182733"></a>

## FUVEditorModeToolkit::CreateDisplaySettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 360 · function

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateDisplaySettingsWidget(UObject * SettingsObject) const
```

AST · строки 360–393

```
362 Объявляет — TSharedRef<SBorder> GridDetailsContainer = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder"));
366 Объявляет — TSharedRef<SWidget> Widget = SNew(SBorder) .HAlign(HAlign_Fill) .Padding(4) [ SNew(SBox) .MinDesiredWidth(500) [ GridDetailsContainer ] ];
377 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
379 Объявляет — FDetailsViewArgs GridDetailsViewArgs;
380 Записывает в GridDetailsViewArgs.bAllowSearch значение false
381 Записывает в GridDetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
382 Записывает в GridDetailsViewArgs.bHideSelectionTip значение true
383 Записывает в GridDetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
384 Записывает в GridDetailsViewArgs.bShowOptions значение false
385 Записывает в GridDetailsViewArgs.bAllowMultipleTopLevelObjects значение false
387 Объявляет — TSharedRef<IDetailsView> GridDetailsView = PropertyEditorModule.CreateDetailView(GridDetailsViewArgs);
388 Вызывает GridDetailsView->SetObject(SettingsObject)
389 Вызывает GridDetailsContainer->SetContent(GridDetailsView)
391 Возвращает Widget
```

<a id="sym-182734"></a>

## FUVEditorModeToolkit::UpdateActiveToolProperties

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 396 · function

```
void FUVEditorModeToolkit::UpdateActiveToolProperties()
```

AST · строки 396–403

```
398 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager()->GetActiveTool(EToolSide::Left);
399 Если (CurTool != nullptr)
401   Вызывает DetailsView->SetObjects(CurTool->GetToolProperties(true))
```

<a id="sym-182735"></a>

## FUVEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 405 · function

```
void FUVEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

Передаёт управление DetailsView->InvalidateCachedState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 405–408

```
407 Вызывает DetailsView->InvalidateCachedState()
```

<a id="sym-182736"></a>

## FUVEditorModeToolkit::OnToolStarted

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 410 · function

```
void FUVEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 410–431

```
412 Вызывает FModeToolkit::OnToolStarted(Manager, Tool)
414 Объявляет — UUVEditorMode* Mode = Cast<UUVEditorMode>(GetScriptableEditorMode());
415 Объявляет — UInteractiveTool* CurTool = Mode->GetToolManager()->GetActiveTool(EToolSide::Left);
416 Вызывает CurTool->OnPropertySetsModified.AddSP(this, &FUVEditorModeToolkit::UpdateActiveToolProperties)
417 Вызывает CurTool->OnPropertyModifiedDirectlyByTool.AddSP(this, &FUVEditorModeToolkit::InvalidateCachedDetailPanelState)
419 Записывает в ActiveToolName значение Tool->GetToolInfo().ToolDisplayName
421 Объявляет — FString ActiveToolIdentifier = GetScriptableEditorMode()->GetToolManager()->GetActiveToolName(EToolSide::Mouse);
422 Вызывает ActiveToolIdentifier.InsertAt(0, ".")
423 Объявляет — FName ActiveToolIconName = ISlateStyle::Join(FUVEditorCommands::Get().GetContextName(), TCHAR_TO_ANSI(*ActiveToolIdentifier));
424 Записывает в ActiveToolIcon значение FUVEditorStyle::Get().GetOptionalBrush(ActiveToolIconName)
426 Если (!Mode->IsDefaultToolActive())
429   Вызывает GetToolkitHost()->AddViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
```

<a id="sym-182737"></a>

## FUVEditorModeToolkit::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 433 · function

```
void FUVEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 433–452

```
435 Вызывает FModeToolkit::OnToolEnded(Manager, Tool)
437 Записывает в ActiveToolName значение FText::GetEmpty()
438 Вызывает ClearNotification()
439 Вызывает ClearWarning()
441 Если (IsHosted())
443   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
446 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager()->GetActiveTool(EToolSide::Left);
447 Если (CurTool)
449   Вызывает CurTool->OnPropertySetsModified.RemoveAll(this)
450   Вызывает CurTool->OnPropertyModifiedDirectlyByTool.RemoveAll(this)
```

<a id="sym-182738"></a>

## FUVEditorModeToolkit::GetToolPaletteNames

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 460 · function

```
void FUVEditorModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

Выполняет присваивание PaletteNames из PaletteNames_Standard. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 460–463

```
462 Записывает в PaletteNames значение PaletteNames_Standard
```

<a id="sym-182739"></a>

## FUVEditorModeToolkit::GetToolPaletteDisplayName

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 465 · function

```
FText FUVEditorModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

Возвращает результат FText::FromName с аргументами Palette. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает FText::FromName(Palette)
```

<a id="sym-182740"></a>

## FUVEditorModeToolkit::BuildToolPalette

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 470 · function

```
void FUVEditorModeToolkit::BuildToolPalette(FName PaletteIndex,class FToolBarBuilder & ToolbarBuilder)
```

AST · строки 470–498

```
472 Объявляет — using namespace UVEditorModeToolkitLocals;
474 Объявляет — const FUVEditorCommands& Commands = FUVEditorCommands::Get();
476 Если (PaletteIndex == ToolsTabName)
478   Вызывает ToolbarBuilder.AddToolBarButton(Commands.SewAction)
479   Вызывает ToolbarBuilder.AddToolBarButton(Commands.SplitAction)
480   Вызывает ToolbarBuilder.AddToolBarButton(Commands.MakeIslandAction)
481   Если (CVarAddDebugTools.GetValueOnGameThread())
483     Вызывает ToolbarBuilder.AddToolBarButton(Commands.UnsetUVsAction)
486   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginLayoutTool)
487   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginTransformTool)
488   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginAlignTool)
489   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginDistributeTool)
490   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginTexelDensityTool)
491   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginChannelEditTool)
492   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginSeamTool)
493   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginParameterizeMeshTool)
494   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginRecomputeUVsTool)
495   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginBrushSelectTool)
496   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginUVSnapshotTool)
```

<a id="sym-182741"></a>

## FUVEditorModeToolkit::PostNotification

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 500 · function

```
void FUVEditorModeToolkit::PostNotification(const FText & Message)
```

AST · строки 500–509

```
502 Вызывает ClearNotification()
504 Если (ModeUILayer.IsValid())
506   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
507   Записывает в ActiveToolMessageHandle значение GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PushStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), Message)
```

<a id="sym-182742"></a>

## FUVEditorModeToolkit::ClearNotification

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 511 · function

```
void FUVEditorModeToolkit::ClearNotification()
```

AST · строки 511–519

```
513 Если (ModeUILayer.IsValid())
515   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
516   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PopStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), ActiveToolMessageHandle)
518 Вызывает ActiveToolMessageHandle.Reset()
```

<a id="sym-182743"></a>

## FUVEditorModeToolkit::PostWarning

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 521 · function

```
void FUVEditorModeToolkit::PostWarning(const FText & Message)
```

AST · строки 521–532

```
523 Если (Message.IsEmpty())
525   Вызывает ClearWarning()
527 Иначе
529   Вызывает ToolWarningArea->SetText(Message)
530   Вызывает ToolWarningArea->SetVisibility(EVisibility::Visible)
```

<a id="sym-182744"></a>

## FUVEditorModeToolkit::ClearWarning

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 534 · function

```
void FUVEditorModeToolkit::ClearWarning()
```

AST · строки 534–538

```
536 Вызывает ToolWarningArea->SetText(FText())
537 Вызывает ToolWarningArea->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-182745"></a>

## FUVEditorModeToolkit::PostModeWarning

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 540 · function

```
void FUVEditorModeToolkit::PostModeWarning(const FText & Message)
```

AST · строки 540–551

```
542 Если (Message.IsEmpty())
544   Вызывает ClearModeWarning()
546 Иначе
548   Вызывает ModeWarningArea->SetText(Message)
549   Вызывает ModeWarningArea->SetVisibility(EVisibility::Visible)
```

<a id="sym-182746"></a>

## FUVEditorModeToolkit::ClearModeWarning

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 553 · function

```
void FUVEditorModeToolkit::ClearModeWarning()
```

AST · строки 553–557

```
555 Вызывает ModeWarningArea->SetText(FText())
556 Вызывает ModeWarningArea->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-182747"></a>

## FUVEditorModeToolkit::UpdatePIEWarnings

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 559 · function

```
void FUVEditorModeToolkit::UpdatePIEWarnings()
```

AST · строки 559–569

```
561 Если (bShowPIEWarning)
563   Вызывает PostModeWarning(LOCTEXT("ModelingModeToolkitPIEWarning", "UV Editor functionality is limited during Play in Editor sessions. End the current Play in Editor session to continue using the editor."))
565 Иначе
567   Вызывает ClearModeWarning()
```

<a id="sym-182748"></a>

## FUVEditorModeToolkit::EnableShowPIEWarning

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeToolkit.cpp, строка 571 · function

```
void FUVEditorModeToolkit::EnableShowPIEWarning(bool bEnable)
```

AST · строки 571–578

```
573 Если (bShowPIEWarning != bEnable)
575   Записывает в bShowPIEWarning значение bEnable
576   Вызывает UpdatePIEWarnings()
```

<a id="sym-182749"></a>

## UUVEditorUISubsystem::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeUILayer.cpp, строка 12 · function

```
void UUVEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 12–16

```
14 Объявляет — FUVEditorModule& UVEditorModule = FModuleManager::GetModuleChecked<FUVEditorModule>("UVEditor");
15 Вызывает UVEditorModule.OnRegisterLayoutExtensions().AddUObject(this, &UUVEditorUISubsystem::RegisterLayoutExtensions)
```

<a id="sym-182750"></a>

## UUVEditorUISubsystem::Deinitialize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeUILayer.cpp, строка 17 · function

```
void UUVEditorUISubsystem::Deinitialize()
```

AST · строки 17–21

```
19 Объявляет — FUVEditorModule& UVEditorModule = FModuleManager::GetModuleChecked<FUVEditorModule>("UVEditor");
20 Вызывает UVEditorModule.OnRegisterLayoutExtensions().RemoveAll(this)
```

<a id="sym-182751"></a>

## UUVEditorUISubsystem::RegisterLayoutExtensions

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeUILayer.cpp, строка 22 · function

```
void UUVEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

AST · строки 22–26

```
24 Объявляет — FTabManager::FTab NewTab(FTabId(UAssetEditorUISubsystem::TopLeftTabID), ETabState::ClosedTab);
25 Вызывает Extender.ExtendStack("EditorSidePanelArea", ELayoutExtensionPosition::After, NewTab)
```

<a id="sym-182752"></a>

## FUVEditorModeUILayer::FUVEditorModeUILayer

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeUILayer.cpp, строка 28 · function

```
FUVEditorModeUILayer::FUVEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

AST · строки 28–30

```
28 Инициализирует — : FAssetEditorModeUILayer(InToolkitHost)
30 Пустое тело функции.
```

<a id="sym-182753"></a>

## FUVEditorModeUILayer::OnToolkitHostingStarted

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeUILayer.cpp, строка 32 · function

```
void FUVEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 32–43

```
34 Если (!Toolkit->IsAssetEditor())
36   Вызывает FAssetEditorModeUILayer::OnToolkitHostingStarted(Toolkit)
37   Записывает в HostedToolkit значение Toolkit
38   Вызывает Toolkit->SetModeUILayer(SharedThis(this))
39   Вызывает Toolkit->RegisterTabSpawners(ToolkitHost->GetTabManager().ToSharedRef())
40   Вызывает RegisterModeTabSpawners()
41   Вызывает OnToolkitHostReadyForUI.ExecuteIfBound()
```

<a id="sym-182754"></a>

## FUVEditorModeUILayer::OnToolkitHostingFinished

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeUILayer.cpp, строка 45 · function

```
void FUVEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 45–51

```
47 Если (HostedToolkit.IsValid() && HostedToolkit.Pin() == Toolkit)
49   Вызывает FAssetEditorModeUILayer::OnToolkitHostingFinished(Toolkit)
```

<a id="sym-182755"></a>

## FUVEditorModeUILayer::GetModeMenuCategory

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeUILayer.cpp, строка 53 · function

```
TSharedPtr<FWorkspaceItem> FUVEditorModeUILayer::GetModeMenuCategory() const
```

AST · строки 53–57

```
55 Вызывает check(UVEditorMenuCategory)
56 Возвращает UVEditorMenuCategory
```

<a id="sym-182756"></a>

## FUVEditorModeUILayer::SetModeMenuCategory

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModeUILayer.cpp, строка 59 · function

```
void FUVEditorModeUILayer::SetModeMenuCategory(TSharedPtr<FWorkspaceItem> MenuCategoryIn)
```

Выполняет присваивание UVEditorMenuCategory из MenuCategoryIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в UVEditorMenuCategory значение MenuCategoryIn
```

<a id="sym-182757"></a>

## UE::Geometry::FUVEditorModularFeature::LaunchUVEditor

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModularFeature.cpp, строка 14 · function

```
void UE::Geometry::FUVEditorModularFeature::LaunchUVEditor(const TArray<TObjectPtr<UObject>> & ObjectsIn)
```

AST · строки 14–21

```
16 Объявляет — UUVEditorSubsystem* UVSubsystem = GEditor->GetEditorSubsystem<UUVEditorSubsystem>();
17 Вызывает check(UVSubsystem)
18 Объявляет — TArray<TObjectPtr<UObject>> ProcessedObjects;
19 Вызывает ConvertInputArgsToValidTargets(ObjectsIn, ProcessedObjects)
20 Вызывает UVSubsystem->StartUVEditor(ProcessedObjects)
```

<a id="sym-182758"></a>

## UE::Geometry::FUVEditorModularFeature::CanLaunchUVEditor

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModularFeature.cpp, строка 23 · function

```
bool UE::Geometry::FUVEditorModularFeature::CanLaunchUVEditor(const TArray<TObjectPtr<UObject>> & ObjectsIn)
```

AST · строки 23–30

```
25 Объявляет — UUVEditorSubsystem* UVSubsystem = GEditor->GetEditorSubsystem<UUVEditorSubsystem>();
26 Вызывает check(UVSubsystem)
27 Объявляет — TArray<TObjectPtr<UObject>> ProcessedObjects;
28 Вызывает ConvertInputArgsToValidTargets(ObjectsIn, ProcessedObjects)
29 Возвращает UVSubsystem->AreObjectsValidTargets(ProcessedObjects)
```

<a id="sym-182759"></a>

## UE::Geometry::FUVEditorModularFeature::ConvertInputArgsToValidTargets

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModularFeature.cpp, строка 32 · function

```
void UE::Geometry::FUVEditorModularFeature::ConvertInputArgsToValidTargets(const TArray<TObjectPtr<UObject>> & ObjectsIn,TArray<TObjectPtr<UObject>> & ObjectsOut) const
```

AST · строки 32–60

```
34 Объявляет — UUVEditorSubsystem* UVSubsystem = GEditor->GetEditorSubsystem<UUVEditorSubsystem>();
35 Если (!UVSubsystem)
37   Завершает вызов без значения
40 Перебор — for (const TObjectPtr<UObject>& Object : ObjectsIn)
42   Если (const AActor* Actor = Cast<const AActor>(Object))
45     Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents;
46     Вызывает Actor->GetComponents(ActorComponents)
47     Перебор — for (UActorComponent* ActorComponent : ActorComponents)
49       Если (UVSubsystem->IsObjectValidTarget(ActorComponent))
51         Вызывает ObjectsOut.AddUnique(ActorComponent)
55   Иначе
55     Если (UVSubsystem->IsObjectValidTarget(Object))
57       Вызывает ObjectsOut.AddUnique(Object)
```

<a id="sym-182760"></a>

## UVEditorModuleLocals::BlockUntilAssetsReady

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 25 · function

```
void UVEditorModuleLocals::BlockUntilAssetsReady(const TArray<TObjectPtr<UObject>> & Assets)
```

AST · строки 25–35

```
27 Перебор — for (const TObjectPtr<UObject>& Asset : Assets)
29   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Asset))
32     Вызывает StaticMesh->GetNumSourceModels()
```

<a id="sym-182761"></a>

## FUVEditorModule::StartupModule

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 38 · function

```
void FUVEditorModule::StartupModule()
```

AST · строки 38–62

```
40 Записывает в UVEditorAssetEditor значение MakeShared<UE::Geometry::FUVEditorModularFeature>()
42 Если (UVEditorAssetEditor.IsValid())
44   Вызывает IModularFeatures::Get().RegisterModularFeature(IUVEditorModularFeature::GetModularFeatureName(), UVEditorAssetEditor.Get())
47 Вызывает FUVEditorStyle::Get()
48 Вызывает FUVEditorCommands::Register()
49 Вызывает UE::Geometry::FUVEditorToolActionCommands::RegisterAllToolActions()
52 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FUVEditorModule::RegisterMenus))
56 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
57 Вызывает ClassesToUnregisterOnShutdown.Reset()
```

<a id="sym-182762"></a>

## FUVEditorModule::ShutdownModule

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 64 · function

```
void FUVEditorModule::ShutdownModule()
```

AST · строки 64–91

```
66 Если (UVEditorAssetEditor.IsValid())
68   Вызывает IModularFeatures::Get().UnregisterModularFeature(IUVEditorModularFeature::GetModularFeatureName(), UVEditorAssetEditor.Get())
69   Записывает в UVEditorAssetEditor значение nullptr
73 Вызывает UToolMenus::UnRegisterStartupCallback(this)
74 Вызывает UToolMenus::UnregisterOwner(this)
76 Вызывает UE::Geometry::FUVEditorToolActionCommands::UnregisterAllToolActions()
77 Вызывает FUVEditorCommands::Unregister()
79 Вызывает FEditorModeRegistry::Get().UnregisterMode(UUVEditorMode::EM_UVEditorModeId)
80 Вызывает FEditorModeRegistry::Get().UnregisterMode(UUVEditor3DViewportMode::EM_ModeID)
83 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
84 Если (PropertyEditorModule)
86   Перебор — for (FName ClassName : ClassesToUnregisterOnShutdown)
88     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ClassName)
```

<a id="sym-182763"></a>

## FUVEditorModule::RegisterMenus

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 93 · function

```
void FUVEditorModule::RegisterMenus()
```

AST · строки 93–226

```
95 Объявляет — using namespace UVEditorModuleLocals;
98 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
101 Объявляет — auto AddToContextMenuSection = [this](FToolMenuSection& Section) { Section.AddDynamicEntry("OpenUVEditor", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& Section) { // We'll need to get the target assets out of the context
				if (UContentBrowserAssetContextMenuContext* Context = Section.FindContext<UContentBrowserAssetContextMenuContext>())
				{
					UUVEditorSubsystem* UVSubsystem = GEditor->GetEditorSubsystem<UUVEditorSubsystem>();
					check(UVSubsystem);

					// We are deliberately not using Context->GetSelectedObjects() here to avoid triggering a load from right clicking
					// an asset in the content browser.
					if (UVSubsystem->AreAssetsValidTargets(Context->SelectedAssets))
					{
						TSharedPtr<class FUICommandList> CommandListToBind = MakeShared<FUICommandList>();
						CommandListToBind->MapAction(
							FUVEditorCommands::Get().OpenUVEditor,
							FExecuteAction::CreateWeakLambda(UVSubsystem, [Context, UVSubsystem]()
							{
								// When we actually do want to open the editor, trigger the load to get the objects
								TArray<TObjectPtr<UObject>> AssetsToEdit;
								AssetsToEdit.Append(Context->LoadSelectedObjects<UObject>());

								// The checks we do above are done on asset data, and the UVSubsystem->AreObjectsValidTargets call
								//  we do below is done on loaded objects. However, it would be possible for the former to pass while
								//  the latter fails if the target is a static mesh that is valid, but is currently being compiled 
								//  (see the early out in UStaticMeshReadOnlyToolTarget::HasNonGeneratedLOD).
								// What we want to do is let the static mesh finish compiling if needed, which is what this call does.
								BlockUntilAssetsReady(AssetsToEdit);

								// If we fail the ensure here, then there must be something that we're failing to check properly // in AreAssetsValidTargets that we would need to track down and check in the asset data. if (ensure(UVSubsystem->AreObjectsValidTargets(AssetsToEdit))) { UVSubsystem->StartUVEditor(AssetsToEdit); } }), FCanExecuteAction::CreateWeakLambda(Context, [Context]() { return Context->bCanBeModified; })); const TAttribute<FText> ToolTipOverride = Context->bCanBeModified ? TAttribute<FText>() : LOCTEXT("ReadOnlyAssetWarning", "The selected asset(s) are read-only and cannot be edited."); Section.AddMenuEntryWithCommandList(FUVEditorCommands::Get().OpenUVEditor, CommandListToBind, TAttribute<FText>(), ToolTipOverride, FSlateIcon(FUVEditorStyle::Get().GetStyleSetName(), "UVEditor.OpenUVEditor")); } } })); };
148 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.StaticMesh");
149 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
150 Вызывает AddToContextMenuSection(Section)
153 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.SkeletalMesh");
154 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
155 Вызывает AddToContextMenuSection(Section)
161 Операция — struct FMenuEntryParameters { TArray<TObjectPtr<UObject>> TargetObjects; UUVEditorSubsystem* UVSubsystem; bool bValidTargets; }
169 Объявляет — auto SetupMenuEntryParameters = [] { FMenuEntryParameters Result; Result.UVSubsystem = GEditor->GetEditorSubsystem<UUVEditorSubsystem>(); Result.bValidTargets = false; if (!Result.UVSubsystem) { return Result; } for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It) { const AActor* Actor = static_cast<AActor*>(*It); TInlineComponentArray<UActorComponent*> ActorComponents; Actor->GetComponents(ActorComponents); for (UActorComponent* ActorComponent : ActorComponents) { if (Result.UVSubsystem->IsObjectValidTarget(ActorComponent)) { Result.TargetObjects.Add(ActorComponent); } } } Result.bValidTargets = Result.TargetObjects.Num() > 0; return Result; };
199 Объявляет — auto AddMenuEntry = [](FToolMenuSection& Section, const FMenuEntryParameters& MenuEntryParameters) { const bool bValidTargets = MenuEntryParameters.bValidTargets; const TSharedPtr<class FUICommandList> CommandListToBind = MakeShared<FUICommandList>(); CommandListToBind->MapAction( FUVEditorCommands::Get().OpenUVEditor, FExecuteAction::CreateUObject(MenuEntryParameters.UVSubsystem, &UUVEditorSubsystem::StartUVEditor, MenuEntryParameters.TargetObjects), FCanExecuteAction::CreateLambda([bValidTargets]() { return bValidTargets; })); Section.AddMenuEntryWithCommandList(FUVEditorCommands::Get().OpenUVEditor, CommandListToBind); };
214 Объявляет — UToolMenu* ActorContextMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.ActorContextMenu");
215 Объявляет — FToolMenuSection& ActorTypeToolsSection = ActorContextMenu->FindOrAddSection("ActorTypeTools");
216 Вызывает ActorTypeToolsSection.AddDynamicEntry("OpenUVEditor", FNewToolMenuSectionDelegate::CreateLambda( [&SetupMenuEntryParameters, &AddMenuEntry](FToolMenuSection& Section) { const FMenuEntryParameters MenuEntryParameters = SetupMenuEntryParameters(); if (MenuEntryParameters.bValidTargets) { AddMenuEntry(Section, MenuEntryParameters); } }))
```

<a id="sym-182764"></a>

## FUVEditorModule::RegisterMenus::__anon6dbba3a10102

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 102 · function

```
FUVEditorModule::RegisterMenus::__anon6dbba3a10102(FToolMenuSection& Section)
```

Лямбда AST · строки 102–146

```
101 Захват лямбды — [this]
103 Вызывает Section.AddDynamicEntry("OpenUVEditor", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& Section) { // We'll need to get the target assets out of the context
				if (UContentBrowserAssetContextMenuContext* Context = Section.FindContext<UContentBrowserAssetContextMenuContext>())
				{
					UUVEditorSubsystem* UVSubsystem = GEditor->GetEditorSubsystem<UUVEditorSubsystem>();
					check(UVSubsystem);

					// We are deliberately not using Context->GetSelectedObjects() here to avoid triggering a load from right clicking
					// an asset in the content browser.
					if (UVSubsystem->AreAssetsValidTargets(Context->SelectedAssets))
					{
						TSharedPtr<class FUICommandList> CommandListToBind = MakeShared<FUICommandList>();
						CommandListToBind->MapAction(
							FUVEditorCommands::Get().OpenUVEditor,
							FExecuteAction::CreateWeakLambda(UVSubsystem, [Context, UVSubsystem]()
							{
								// When we actually do want to open the editor, trigger the load to get the objects
								TArray<TObjectPtr<UObject>> AssetsToEdit;
								AssetsToEdit.Append(Context->LoadSelectedObjects<UObject>());

								// The checks we do above are done on asset data, and the UVSubsystem->AreObjectsValidTargets call
								//  we do below is done on loaded objects. However, it would be possible for the former to pass while
								//  the latter fails if the target is a static mesh that is valid, but is currently being compiled 
								//  (see the early out in UStaticMeshReadOnlyToolTarget::HasNonGeneratedLOD).
								// What we want to do is let the static mesh finish compiling if needed, which is what this call does.
								BlockUntilAssetsReady(AssetsToEdit);

								// If we fail the ensure here, then there must be something that we're failing to check properly // in AreAssetsValidTargets that we would need to track down and check in the asset data. if (ensure(UVSubsystem->AreObjectsValidTargets(AssetsToEdit))) { UVSubsystem->StartUVEditor(AssetsToEdit); } }), FCanExecuteAction::CreateWeakLambda(Context, [Context]() { return Context->bCanBeModified; })); const TAttribute<FText> ToolTipOverride = Context->bCanBeModified ? TAttribute<FText>() : LOCTEXT("ReadOnlyAssetWarning", "The selected asset(s) are read-only and cannot be edited."); Section.AddMenuEntryWithCommandList(FUVEditorCommands::Get().OpenUVEditor, CommandListToBind, TAttribute<FText>(), ToolTipOverride, FSlateIcon(FUVEditorStyle::Get().GetStyleSetName(), "UVEditor.OpenUVEditor")); } } }))
```

<a id="sym-182765"></a>

## FUVEditorModule::RegisterMenus::__anon6dbba3a10102::__anon6dbba3a10202

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 105 · function

```
FUVEditorModule::RegisterMenus::__anon6dbba3a10102::__anon6dbba3a10202(FToolMenuSection& Section)
```

Лямбда AST · строки 105–145

```
104 Захват лямбды — []
107 Если (UContentBrowserAssetContextMenuContext* Context = Section.FindContext<UContentBrowserAssetContextMenuContext>())
109   Объявляет — UUVEditorSubsystem* UVSubsystem = GEditor->GetEditorSubsystem<UUVEditorSubsystem>();
110   Вызывает check(UVSubsystem)
114   Если (UVSubsystem->AreAssetsValidTargets(Context->SelectedAssets))
116     Объявляет — TSharedPtr<class FUICommandList> CommandListToBind = MakeShared<FUICommandList>();
117     Вызывает CommandListToBind->MapAction( FUVEditorCommands::Get().OpenUVEditor, FExecuteAction::CreateWeakLambda(UVSubsystem, [Context, UVSubsystem]() { // When we actually do want to open the editor, trigger the load to get the objects TArray<TObjectPtr<UObject>> AssetsToEdit; AssetsToEdit.Append(Context->LoadSelectedObjects<UObject>()); // The checks we do above are done on asset data, and the UVSubsystem->AreObjectsValidTargets call // we do below is done on loaded objects. However, it would be possible for the former to pass while // the latter fails if the target is a static mesh that is valid, but is currently being compiled // (see the early out in UStaticMeshReadOnlyToolTarget::HasNonGeneratedLOD). // What we want to do is let the static mesh finish compiling if needed, which is what this call does. BlockUntilAssetsReady(AssetsToEdit); // If we fail the ensure here, then there must be something that we're failing to check properly // in AreAssetsValidTargets that we would need to track down and check in the asset data. if (ensure(UVSubsystem->AreObjectsValidTargets(AssetsToEdit))) { UVSubsystem->StartUVEditor(AssetsToEdit); } }), FCanExecuteAction::CreateWeakLambda(Context, [Context]() { return Context->bCanBeModified; }))
141     Объявляет — const TAttribute<FText> ToolTipOverride = Context->bCanBeModified ? TAttribute<FText>() : LOCTEXT("ReadOnlyAssetWarning", "The selected asset(s) are read-only and cannot be edited.");
142     Вызывает Section.AddMenuEntryWithCommandList(FUVEditorCommands::Get().OpenUVEditor, CommandListToBind, TAttribute<FText>(), ToolTipOverride, FSlateIcon(FUVEditorStyle::Get().GetStyleSetName(), "UVEditor.OpenUVEditor"))
```

<a id="sym-182766"></a>

## FUVEditorModule::RegisterMenus::__anon6dbba3a10102::__anon6dbba3a10202::__anon6dbba3a10302

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 120 · function

```
FUVEditorModule::RegisterMenus::__anon6dbba3a10102::__anon6dbba3a10202::__anon6dbba3a10302()
```

Лямбда AST · строки 120–138

```
119 Захват лямбды — [Context, UVSubsystem]
122 Объявляет — TArray<TObjectPtr<UObject>> AssetsToEdit;
123 Вызывает AssetsToEdit.Append(Context->LoadSelectedObjects<UObject>())
130 Вызывает BlockUntilAssetsReady(AssetsToEdit)
134 Если (ensure(UVSubsystem->AreObjectsValidTargets(AssetsToEdit)))
136   Вызывает UVSubsystem->StartUVEditor(AssetsToEdit)
```

<a id="sym-182767"></a>

## FUVEditorModule::RegisterMenus::__anon6dbba3a10102::__anon6dbba3a10202::__anon6dbba3a10402

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 139 · function

```
FUVEditorModule::RegisterMenus::__anon6dbba3a10102::__anon6dbba3a10202::__anon6dbba3a10402()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [Context]
139 Возвращает Context->bCanBeModified
```

<a id="sym-182768"></a>

## FUVEditorModule::RegisterMenus::__anon6dbba3a10502

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 170 · function

```
FUVEditorModule::RegisterMenus::__anon6dbba3a10502
```

Лямбда AST · строки 170–196

```
169 Захват лямбды — []
171 Объявляет — FMenuEntryParameters Result;
172 Записывает в Result.UVSubsystem значение GEditor->GetEditorSubsystem<UUVEditorSubsystem>()
173 Записывает в Result.bValidTargets значение false
174 Если (!Result.UVSubsystem)
176   Возвращает Result
179 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
181   Объявляет — const AActor* Actor = static_cast<AActor*>(*It);
182   Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents;
183   Вызывает Actor->GetComponents(ActorComponents)
185   Перебор — for (UActorComponent* ActorComponent : ActorComponents)
187     Если (Result.UVSubsystem->IsObjectValidTarget(ActorComponent))
189       Вызывает Result.TargetObjects.Add(ActorComponent)
194 Записывает в Result.bValidTargets значение Result.TargetObjects.Num() > 0
195 Возвращает Result
```

<a id="sym-182769"></a>

## FUVEditorModule::RegisterMenus::__anon6dbba3a10602

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 200 · function

```
FUVEditorModule::RegisterMenus::__anon6dbba3a10602(FToolMenuSection& Section, const FMenuEntryParameters& MenuEntryParameters)
```

Лямбда AST · строки 200–210

```
199 Захват лямбды — []
201 Объявляет — const bool bValidTargets = MenuEntryParameters.bValidTargets;
203 Объявляет — const TSharedPtr<class FUICommandList> CommandListToBind = MakeShared<FUICommandList>();
204 Вызывает CommandListToBind->MapAction( FUVEditorCommands::Get().OpenUVEditor, FExecuteAction::CreateUObject(MenuEntryParameters.UVSubsystem, &UUVEditorSubsystem::StartUVEditor, MenuEntryParameters.TargetObjects), FCanExecuteAction::CreateLambda([bValidTargets]() { return bValidTargets; }))
209 Вызывает Section.AddMenuEntryWithCommandList(FUVEditorCommands::Get().OpenUVEditor, CommandListToBind)
```

<a id="sym-182770"></a>

## FUVEditorModule::RegisterMenus::__anon6dbba3a10602::__anon6dbba3a10702

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 207 · function

```
FUVEditorModule::RegisterMenus::__anon6dbba3a10602::__anon6dbba3a10702()
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [bValidTargets]
207 Возвращает bValidTargets
```

<a id="sym-182771"></a>

## FUVEditorModule::RegisterMenus::__anon6dbba3a10802

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorModule.cpp, строка 218 · function

```
FUVEditorModule::RegisterMenus::__anon6dbba3a10802(FToolMenuSection& Section)
```

Лямбда AST · строки 218–224

```
217 Захват лямбды — [&SetupMenuEntryParameters, &AddMenuEntry]
219 Объявляет — const FMenuEntryParameters MenuEntryParameters = SetupMenuEntryParameters();
220 Если (MenuEntryParameters.bValidTargets)
222   Вызывает AddMenuEntry(Section, MenuEntryParameters)
```

<a id="sym-182772"></a>

## UVSubsystemLocals::ArrangeAsLine

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 34 · function

```
void UVSubsystemLocals::ArrangeAsLine(TArray<FTransform3d> & ObjectTransforms,TArray<double> & ObjectBoundingRadii,FVector3d & ObjectsAverageCenter)
```

AST · строки 34–48

```
36 Объявляет — double ObjectsMaxRadius = FMath::Max(ObjectBoundingRadii);
39 Записывает в ObjectsMaxRadius значение ObjectsMaxRadius * 1.2
41 Цикл — for (int32 TargetIndex = 0; TargetIndex < ObjectBoundingRadii.Num(); ++TargetIndex)
43   Записывает в ObjectTransforms[TargetIndex] значение FTransform3d(FVector(0, TargetIndex * ObjectsMaxRadius * 2, 0))
44   Обновляет ObjectsAverageCenter операцией += с FVector(TargetIndex * ObjectsMaxRadius, 0, 0)
47 Записывает в ObjectsAverageCenter значение ObjectsAverageCenter / ObjectBoundingRadii.Num()
```

<a id="sym-182773"></a>

## UVSubsystemLocals::ArrangeAsCircles

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 50 · function

```
void UVSubsystemLocals::ArrangeAsCircles(TArray<FTransform3d> & ObjectTransforms,TArray<double> & ObjectBoundingRadii,FVector3d & ObjectsAverageCenter)
```

AST · строки 50–117

```
62 Объявляет — double ObjectsMaxRadius = FMath::Max(ObjectBoundingRadii);
65 Записывает в ObjectsMaxRadius значение ObjectsMaxRadius * 1.2
71 Цикл — for (int32 Index = 0; Index < ObjectBoundingRadii.Num(); ++Index)
73   Записывает в ObjectBoundingRadii[Index] значение ObjectsMaxRadius
77 Записывает в ObjectsAverageCenter значение FVector3d::ZeroVector
78 Записывает в ObjectTransforms[0] значение FTransform3d::Identity
79 Объявляет — double NextPlacementAngle = 0.0;
81 Цикл — for (int32 TargetIndex = 1; TargetIndex < ObjectBoundingRadii.Num(); ++TargetIndex)
84   Объявляет — FVector3d TestPlacementRay = FVector3d(FMath::Cos(NextPlacementAngle), FMath::Sin(NextPlacementAngle), 0.0);
85   Объявляет — FVector3d TestTranslation = ((ObjectBoundingRadii[0] + ObjectBoundingRadii[TargetIndex]) * TestPlacementRay);
88   Объявляет — double TestRadius = ObjectBoundingRadii[0] + ObjectBoundingRadii[TargetIndex];
90   Цикл — for (int32 PriorIndex = 0; PriorIndex < TargetIndex; ++PriorIndex)
93     Объявляет — double CenterDistance = FVector3d::DistSquaredXY(TestTranslation, ObjectTransforms[PriorIndex].GetTranslation());
94     Объявляет — double TestCollisionPenetration = CenterDistance - FMath::Square(ObjectBoundingRadii[TargetIndex] + ObjectBoundingRadii[PriorIndex]);
95     Если (TestCollisionPenetration < 0.0 && !FMath::IsNearlyZero(TestCollisionPenetration))
97       Обновляет TestTranslation операцией += с TestPlacementRay * 2.0 * ObjectBoundingRadii[PriorIndex]
98       Обновляет TestRadius операцией += с ObjectBoundingRadii[PriorIndex]
102   Записывает в ObjectTransforms[TargetIndex] значение FTransform3d(TestTranslation)
103   Обновляет ObjectsAverageCenter операцией += с TestTranslation
109   Если (TargetIndex + 1 < ObjectBoundingRadii.Num())
111     Объявляет — double NextChordDistance = ObjectBoundingRadii[TargetIndex] + ObjectBoundingRadii[TargetIndex + 1];
112     Записывает в NextPlacementAngle значение NextPlacementAngle + (2 * FMath::FastAsin(NextChordDistance / (2 * TestRadius)))
116 Записывает в ObjectsAverageCenter значение ObjectsAverageCenter / ObjectBoundingRadii.Num()
```

<a id="sym-182774"></a>

## UUVEditorSubsystem::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 120 · function

```
void UUVEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 120–132

```
124 Записывает в ToolTargetManager значение NewObject<UToolTargetManager>(this)
125 Вызывает ToolTargetManager->Initialize()
127 Вызывает ToolTargetManager->AddTargetFactory(NewObject<UStaticMeshToolTargetFactory>(ToolTargetManager))
128 Вызывает ToolTargetManager->AddTargetFactory(NewObject<USkeletalMeshToolTargetFactory>(ToolTargetManager))
129 Вызывает ToolTargetManager->AddTargetFactory(NewObject<UDynamicMeshComponentToolTargetFactory>(ToolTargetManager))
130 Вызывает ToolTargetManager->AddTargetFactory(NewObject<UStaticMeshComponentToolTargetFactory>(ToolTargetManager))
131 Вызывает ToolTargetManager->AddTargetFactory(NewObject<USkeletalMeshComponentToolTargetFactory>(ToolTargetManager))
```

<a id="sym-182775"></a>

## UUVEditorSubsystem::Deinitialize

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 134 · function

```
void UUVEditorSubsystem::Deinitialize()
```

AST · строки 134–138

```
136 Вызывает ToolTargetManager->Shutdown()
137 Записывает в ToolTargetManager значение nullptr
```

<a id="sym-182776"></a>

## UUVEditorSubsystem::IsObjectValidTarget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 140 · function

```
bool UUVEditorSubsystem::IsObjectValidTarget(const TObjectPtr<UObject> InObject) const
```

AST · строки 140–143

```
142 Возвращает InObject && ToolTargetManager->CanBuildTarget(InObject, UUVEditorMode::GetToolTargetRequirements())
```

<a id="sym-182777"></a>

## UUVEditorSubsystem::AreObjectsValidTargets

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 145 · function

```
bool UUVEditorSubsystem::AreObjectsValidTargets(const TArray<UObject * > & InObjects) const
```

AST · строки 145–161

```
147 Если (InObjects.IsEmpty())
149   Возвращает false
152 Перебор — for (UObject* Object : InObjects)
154   Если (!IsObjectValidTarget(Object))
156     Возвращает false
160 Возвращает true
```

<a id="sym-182778"></a>

## UUVEditorSubsystem::IsAssetValidTarget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 163 · function

```
bool UUVEditorSubsystem::IsAssetValidTarget(const FAssetData & InAsset) const
```

AST · строки 163–182

```
168 Объявляет — auto IsValidStaticMeshAsset = [](const FAssetData& AssetData) { // The static mesh tool target checks GetNumSourceModels, which we can't do directly, hence our check of the LODs tag int32 NumLODs = 0; return AssetData.IsInstanceOf<UStaticMesh>() && AssetData.GetTagValue<int32>("LODs", NumLODs) && NumLODs > 0; };
174 Объявляет — auto IsValidSkeletalMeshAsset = [](const FAssetData& AssetData) { // The skeletal mesh tool targets don't seem to try to check the number of LODs, but the skeletal mesh tool target
		// uses an exact cast for the class, hence the '==' comparison here. return AssetData.GetClass() == USkeletalMesh::StaticClass(); };
181 Возвращает IsValidStaticMeshAsset(InAsset) || IsValidSkeletalMeshAsset(InAsset)
```

<a id="sym-182779"></a>

## UUVEditorSubsystem::IsAssetValidTarget::__anon075e716a0102

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 169 · function

```
UUVEditorSubsystem::IsAssetValidTarget::__anon075e716a0102(const FAssetData& AssetData)
```

Лямбда AST · строки 169–173

```
168 Захват лямбды — []
171 Объявляет — int32 NumLODs = 0;
172 Возвращает AssetData.IsInstanceOf<UStaticMesh>() && AssetData.GetTagValue<int32>("LODs", NumLODs) && NumLODs > 0
```

<a id="sym-182780"></a>

## UUVEditorSubsystem::IsAssetValidTarget::__anon075e716a0202

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 175 · function

```
UUVEditorSubsystem::IsAssetValidTarget::__anon075e716a0202(const FAssetData& AssetData)
```

Лямбда AST · строки 175–179

```
174 Захват лямбды — []
178 Возвращает AssetData.GetClass() == USkeletalMesh::StaticClass()
```

<a id="sym-182781"></a>

## UUVEditorSubsystem::AreAssetsValidTargets

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 184 · function

```
bool UUVEditorSubsystem::AreAssetsValidTargets(const TArray<FAssetData> & InAssets) const
```

AST · строки 184–200

```
186 Если (InAssets.IsEmpty())
188   Возвращает false
191 Перебор — for (const FAssetData& AssetData : InAssets)
193   Если (!IsAssetValidTarget(AssetData))
195     Возвращает false
199 Возвращает true
```

<a id="sym-182782"></a>

## UUVEditorSubsystem::BuildTargets

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 202 · function

```
void UUVEditorSubsystem::BuildTargets(const TArray<TObjectPtr<UObject>> & ObjectsIn,const FToolTargetTypeRequirements & TargetRequirements,TArray<TObjectPtr<UToolTarget>> & TargetsOut,TArray<int32> * ObjectToTargetMapOut)
```

AST · строки 202–255

```
206 Вызывает TargetsOut.Reset()
207 Если (ObjectToTargetMapOut)
209   Вызывает ObjectToTargetMapOut->SetNum(ObjectsIn.Num())
213 Объявляет — TMap<UObject*, uint32> TargetAssets;
215 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectsIn.Num(); ++ObjectIndex)
217   Объявляет — UObject* Object = ObjectsIn[ObjectIndex];
219   Если (UToolTarget* Target = ToolTargetManager->BuildTarget(Object, TargetRequirements))
222     Если (IAssetBackedTarget* AssetTarget = Cast<IAssetBackedTarget>(Target))
224       Объявляет — UObject* SourceData = AssetTarget->GetSourceData();
225       Если (!TargetAssets.Contains(SourceData))
227         Вызывает TargetsOut.Add(Target)
228         Вызывает TargetAssets.Add(SourceData, TargetsOut.Num()-1)
231       Если (ObjectToTargetMapOut)
233         Записывает в (*ObjectToTargetMapOut)[ObjectIndex] значение TargetAssets[SourceData]
236     Иначе
238       Вызывает TargetsOut.Add(Target)
239       Если (ObjectToTargetMapOut)
241         Записывает в (*ObjectToTargetMapOut)[ObjectIndex] значение (TargetsOut.Num() - 1)
247   Иначе
249     Если (ObjectToTargetMapOut)
251       Записывает в (*ObjectToTargetMapOut)[ObjectIndex] значение -1
```

<a id="sym-182783"></a>

## UUVEditorSubsystem::StartUVEditor

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 257 · function

```
void UUVEditorSubsystem::StartUVEditor(TArray<TObjectPtr<UObject>> ObjectsToEdit)
```

AST · строки 257–358

```
265 Перебор — for (TObjectPtr<UObject>& Object : ObjectsToEdit)
267   Если (OpenedEditorInstances.Contains(Object))
269     Вызывает OpenedEditorInstances[Object]->GetInstanceInterface()->FocusWindow(Object)
270     Завершает вызов без значения
278 Если (!ensure(AreObjectsValidTargets(ObjectsToEdit)))
280   Завершает вызов без значения
283 Объявляет — TArray<FTransform3d> ObjectTransforms;
284 Объявляет — TArray<double> ObjectBoundingRadii;
285 Объявляет — TArray<UToolTarget*> Targets;
286 Объявляет — FVector3d ObjectsAverageCenter = FVector3d::ZeroVector;
288 Объявляет — bool bInitializeTransformsFromBoundingBoxes = true;
293 Перебор — for (UObject* Object : ObjectsToEdit)
295   Объявляет — UToolTarget* Target = ToolTargetManager->BuildTarget(Object, UUVEditorMode::GetToolTargetRequirements());
296   Вызывает Targets.Add(Target)
302   Объявляет — UPrimitiveComponent* Component = UE::ToolTarget::GetTargetComponent(Target);
303   Если (Component)
305     Записывает в bInitializeTransformsFromBoundingBoxes значение false
306     Объявляет — FTransform3d Transform = UE::ToolTarget::GetLocalToWorldTransform(Target);
307     Вызывает ObjectTransforms.Add(Transform)
308     Обновляет ObjectsAverageCenter операцией += с Transform.GetTranslation()
310   Иначе
312     Объявляет — FDynamicMesh3 Mesh = UE::ToolTarget::GetDynamicMeshCopy(Target);
313     Объявляет — double MaxXYRadius = FMath::Max(Mesh.GetBounds().Dimension(0), Mesh.GetBounds().Dimension(1)) * 0.5;
314     Вызывает ObjectBoundingRadii.Add(MaxXYRadius)
315     Вызывает ObjectTransforms.Add(FTransform3d::Identity)
320 Объявляет — bool bEnableAutoArrangement = (CVarEnableLivePreviewArrangement.GetValueOnGameThread() > 0);
321 Если (bEnableAutoArrangement && bInitializeTransformsFromBoundingBoxes && Targets.Num() > 0)
323   Выбор ветви — switch (CVarLivePreviewArrangementMode.GetValueOnGameThread())
325     Ветка 0
326       Вызывает UVSubsystemLocals::ArrangeAsLine(ObjectTransforms, ObjectBoundingRadii, ObjectsAverageCenter)
327       Выходит из ближайшего цикла или switch — break;
328     Ветка 1
329       Вызывает UVSubsystemLocals::ArrangeAsCircles(ObjectTransforms, ObjectBoundingRadii, ObjectsAverageCenter)
330       Выходит из ближайшего цикла или switch — break;
331     Ветка default
332       Вызывает ensureMsgf(false, TEXT("No valid arrangement CVAR selected for UV Editor auto-arrange. Defaulting to no arrangement (legacy behavior).") )
333       Выходит из ближайшего цикла или switch — break;
336 Иначе
338   Записывает в ObjectsAverageCenter значение ObjectsAverageCenter / ObjectsToEdit.Num()
342 Перебор — for (FTransform3d& Transform: ObjectTransforms)
344   Вызывает Transform.SetTranslation(Transform.GetTranslation() - ObjectsAverageCenter)
348 Объявляет — UUVEditor* UVEditor = NewObject<UUVEditor>(this);
352 Вызывает UVEditor->Initialize(ObjectsToEdit, ObjectTransforms)
354 Перебор — for (TObjectPtr<UObject>& Object : ObjectsToEdit)
356   Вызывает OpenedEditorInstances.Add(Object, UVEditor)
```

<a id="sym-182784"></a>

## UUVEditorSubsystem::NotifyThatUVEditorClosed

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorSubsystem.cpp, строка 360 · function

```
void UUVEditorSubsystem::NotifyThatUVEditorClosed(TArray<TObjectPtr<UObject>> ObjectsItWasEditing)
```

AST · строки 360–366

```
362 Перебор — for (TObjectPtr<UObject>& Object : ObjectsItWasEditing)
364   Вызывает OpenedEditorInstances.Remove(Object)
```

<a id="sym-182785"></a>

## FUVEditorToolkit::FUVEditorToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 42 · function

```
FUVEditorToolkit::FUVEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 42–127

```
43 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
45 Вызывает check(Cast<UUVEditor>(InOwningAssetEditor))
56 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout(FName("UVEditorLayout2")) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetExtensionId("EditorSidePanelArea") ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(ViewportTabID, ETabState::OpenedTab) ->SetExtensionId("Viewport2DArea") ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(LivePreviewTabID, ETabState::OpenedTab) ->SetExtensionId("Viewport3DArea") ->SetHideTabWell(true) ) ) )
92 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
93 Объявляет — FUVEditorModule* UVEditorModule = &FModuleManager::LoadModuleChecked<FUVEditorModule>("UVEditor");
94 Вызывает UVEditorModule->OnRegisterLayoutExtensions().Broadcast(*LayoutExtender)
95 Вызывает StandaloneDefaultLayout->ProcessExtensions(*LayoutExtender)
100 Записывает в ViewportButtonsAPI значение NewObject<UUVToolViewportButtonsAPI>()
102 Записывает в UVTool2DViewportAPI значение NewObject<UUVTool2DViewportAPI>()
106 Объявляет — FPreviewScene::ConstructionValues PreviewSceneArgs;
107 Записывает в UnwrapScene значение MakeUnique<FPreviewScene>(PreviewSceneArgs)
108 Записывает в LivePreviewScene значение MakeUnique<FAdvancedPreviewScene>(PreviewSceneArgs)
109 Вызывает LivePreviewScene->SetFloorVisibility(false, true)
111 Записывает в LivePreviewEditorModeManager значение MakeShared<FAssetEditorModeManager>()
112 Вызывает LivePreviewEditorModeManager->SetPreviewScene(LivePreviewScene.Get())
113 Вызывает LivePreviewEditorModeManager->SetDefaultMode(UUVEditor3DViewportMode::EM_ModeID)
114 Записывает в LivePreviewInputRouter значение LivePreviewEditorModeManager->GetInteractiveToolsContext()->InputRouter
116 Записывает в LivePreviewTabContent значение MakeShareable(new FEditorViewportTabContent())
117 Записывает в LivePreviewViewportClient значение MakeShared<FUVEditor3DViewportClient>( LivePreviewEditorModeManager.Get(), LivePreviewScene.Get(), nullptr, ViewportButtonsAPI)
120 Записывает в LivePreviewViewportDelegate значение [this](FAssetEditorViewportConstructionArgs InArgs) { return SNew(SUVEditor3DViewport, InArgs) .EditorViewportClient(LivePreviewViewportClient); }
```

<a id="sym-182786"></a>

## FUVEditorToolkit::FUVEditorToolkit::__anon3ef13dc10102

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 121 · function

```
FUVEditorToolkit::FUVEditorToolkit::__anon3ef13dc10102(FAssetEditorViewportConstructionArgs InArgs)
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — [this]
122 Возвращает SNew(SUVEditor3DViewport, InArgs) .EditorViewportClient(LivePreviewViewportClient)
```

<a id="sym-182787"></a>

## FUVEditorToolkit::~FUVEditorToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 129 · function

```
FUVEditorToolkit::~FUVEditorToolkit()
```

AST · строки 129–145

```
134 Вызывает EditorModeManager->DestroyMode(UUVEditorMode::EM_UVEditorModeId)
138 Объявляет — UUVEditorSubsystem* UVSubsystem = GEditor->GetEditorSubsystem<UUVEditorSubsystem>();
139 Если (UVSubsystem)
141   Объявляет — TArray<TObjectPtr<UObject>> ObjectsWeWereEditing;
142   Вызывает OwningAssetEditor->GetObjectsToEdit(MutableView(ObjectsWeWereEditing))
143   Вызывает UVSubsystem->NotifyThatUVEditorClosed(ObjectsWeWereEditing)
```

<a id="sym-182788"></a>

## FUVEditorToolkit::GetToolkitName

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 148 · function

```
FText FUVEditorToolkit::GetToolkitName() const
```

AST · строки 148–157

```
150 Объявляет — const TArray<UObject*>* Objects = GetObjectsCurrentlyBeingEdited();
151 Если (Objects->Num() == 1)
153   Возвращает FText::Format(LOCTEXT("UVEditorTabNameWithObject", "UV: {0}"), GetLabelForObject((*Objects)[0]))
156 Возвращает LOCTEXT("UVEditorMultipleTabName", "UV: Multiple")
```

<a id="sym-182789"></a>

## FUVEditorToolkit::GetToolkitFName

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 167 · function

```
FName FUVEditorToolkit::GetToolkitFName() const
```

AST · строки 167–170

```
169 Возвращает FName(FString::Printf(TEXT("UVEditor%p"), this))
```

<a id="sym-182790"></a>

## FUVEditorToolkit::GetBaseToolkitName

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 173 · function

```
FText FUVEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "UVBaseToolkitName", "UV". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает LOCTEXT("UVBaseToolkitName", "UV")
```

<a id="sym-182791"></a>

## FUVEditorToolkit::GetToolkitToolTipText

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 178 · function

```
FText FUVEditorToolkit::GetToolkitToolTipText() const
```

AST · строки 178–201

```
180 Объявляет — FString ToolTipString;
181 Обновляет ToolTipString операцией += с LOCTEXT("ToolTipAssetLabel", "Asset").ToString()
182 Обновляет ToolTipString операцией += с TEXT(": ")
184 Объявляет — const TArray<UObject*>* Objects = GetObjectsCurrentlyBeingEdited();
185 Если (Objects && Objects->Num() > 0)
187   Обновляет ToolTipString операцией += с GetLabelForObject((*Objects)[0]).ToString()
188   Цикл — for (int32 i = 1; i < Objects->Num(); ++i)
190     Обновляет ToolTipString операцией += с TEXT(", ")
191     Обновляет ToolTipString операцией += с GetLabelForObject((*Objects)[i]).ToString()
194 Иначе
198   Обновляет ToolTipString операцией += с TEXT("<NO OBJECT>")
200 Возвращает FText::FromString(ToolTipString)
```

<a id="sym-182792"></a>

## FUVEditorToolkit::RegisterTabSpawners

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 203 · function

```
void FUVEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 203–225

```
207 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
209 Записывает в UVEditorMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_UVEditor", "UV Editor"))
215 Вызывает InTabManager->RegisterTabSpawner(ViewportTabID, FOnSpawnTab::CreateSP(this, &FUVEditorToolkit::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("2DViewportTabLabel", "2D Viewport")) .SetGroup(UVEditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
220 Вызывает InTabManager->RegisterTabSpawner(LivePreviewTabID, FOnSpawnTab::CreateSP(this, &FUVEditorToolkit::SpawnTab_LivePreview)) .SetDisplayName(LOCTEXT("3DViewportTabLabel", "3D Viewport")) .SetGroup(UVEditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
```

<a id="sym-182793"></a>

## FUVEditorToolkit::OnRequestClose

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 227 · function

```
bool FUVEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 227–294

```
234 Объявляет — UUVEditorMode* UVMode = Cast<UUVEditorMode>(EditorModeManager->GetActiveScriptableMode(UUVEditorMode::EM_UVEditorModeId));
235 Если (!UVMode)
238   Возвращает true
242 Если (InCloseReason == EAssetEditorCloseReason::AssetForceDeleted)
244   Возвращает true
247 Объявляет — bool bHasUnappliedChanges = UVMode->HaveUnappliedChanges();
248 Объявляет — bool bCanApplyChanges = UVMode->CanApplyChanges();
251 Если (bHasUnappliedChanges && !bCanApplyChanges)
253   Объявляет — EAppReturnType::Type YesNoReply = FMessageDialog::Open(EAppMsgType::YesNo, NSLOCTEXT("UVEditor", "Prompt_UVEditorCloseCannotSave", "At least one of the assets has unapplied changes, however the UV Editor cannot currently apply changes due to current editor conditions. Do you still want to exit the UV Editor? (Selecting 'Yes' will cause all yet unapplied changes to be lost!)"));
256   Выбор ветви — switch (YesNoReply)
258     Ветка EAppReturnType::Yes
260       Выходит из ближайшего цикла или switch — break;
262     Ветка EAppReturnType::No
264       Возвращает false
269 Если (bHasUnappliedChanges && bCanApplyChanges)
271   Объявляет — TArray<TObjectPtr<UObject>> UnappliedAssets;
272   Вызывает UVMode->GetAssetsWithUnappliedChanges(UnappliedAssets)
274   Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open(EAppMsgType::YesNoCancel, NSLOCTEXT("UVEditor", "Prompt_UVEditorClose", "At least one of the assets has unapplied changes. Would you like to apply them? (Selecting 'No' will cause all changes to be lost!)"));
277   Выбор ветви — switch (YesNoCancelReply)
279     Ветка EAppReturnType::Yes
280       Вызывает UVMode->ApplyChanges()
281       Выходит из ближайшего цикла или switch — break;
283     Ветка EAppReturnType::No
285       Выходит из ближайшего цикла или switch — break;
287     Ветка EAppReturnType::Cancel
289       Возвращает false
293 Возвращает FAssetEditorToolkit::OnRequestClose(InCloseReason)
```

<a id="sym-182794"></a>

## FUVEditorToolkit::OnClose

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 296 · function

```
void FUVEditorToolkit::OnClose()
```

AST · строки 296–305

```
302 Вызывает GetEditorModeManager().DeactivateAllModes()
304 Вызывает FAssetEditorToolkit::OnClose()
```

<a id="sym-182795"></a>

## FUVEditorToolkit::AddViewportOverlayWidget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 309 · function

```
void FUVEditorToolkit::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder)
```

AST · строки 309–313

```
311 Объявляет — TSharedPtr<SUVEditor2DViewport> ViewportWidget = StaticCastSharedPtr<SUVEditor2DViewport>(ViewportTabContent->GetFirstViewport());
312 Вызывает ViewportWidget->AddOverlayWidget(InViewportOverlayWidget, ZOrder)
```

<a id="sym-182796"></a>

## FUVEditorToolkit::RemoveViewportOverlayWidget

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 314 · function

```
void FUVEditorToolkit::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

AST · строки 314–318

```
316 Объявляет — TSharedPtr<SUVEditor2DViewport> ViewportWidget = StaticCastSharedPtr<SUVEditor2DViewport>(ViewportTabContent->GetFirstViewport());
317 Вызывает ViewportWidget->RemoveOverlayWidget(InViewportOverlayWidget)
```

<a id="sym-182797"></a>

## FUVEditorToolkit::SaveAsset_Execute

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 321 · function

```
void FUVEditorToolkit::SaveAsset_Execute()
```

AST · строки 321–330

```
323 Объявляет — UUVEditorMode* UVMode = Cast<UUVEditorMode>(EditorModeManager->GetActiveScriptableMode(UUVEditorMode::EM_UVEditorModeId));
324 Если (ensure(UVMode) && UVMode->HaveUnappliedChanges())
326   Вызывает UVMode->ApplyChanges()
329 Вызывает FAssetEditorToolkit::SaveAsset_Execute()
```

<a id="sym-182798"></a>

## FUVEditorToolkit::CanSaveAsset

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 332 · function

```
bool FUVEditorToolkit::CanSaveAsset() const
```

AST · строки 332–340

```
334 Объявляет — UUVEditorMode* UVMode = Cast<UUVEditorMode>(EditorModeManager->GetActiveScriptableMode(UUVEditorMode::EM_UVEditorModeId));
335 Если (ensure(UVMode))
337   Возвращает UVMode->CanApplyChanges()
339 Возвращает false
```

<a id="sym-182799"></a>

## FUVEditorToolkit::CanSaveAssetAs

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 342 · function

```
bool FUVEditorToolkit::CanSaveAssetAs() const
```

Возвращает результат CanSaveAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает CanSaveAsset()
```

<a id="sym-182800"></a>

## FUVEditorToolkit::SpawnTab_LivePreview

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 348 · function

```
TSharedRef<SDockTab> FUVEditorToolkit::SpawnTab_LivePreview(const FSpawnTabArgs & Args)
```

AST · строки 348–356

```
350 Объявляет — TSharedRef< SDockTab > DockableTab = SNew(SDockTab);
353 Объявляет — const FString LayoutId = FString("UVEditorLivePreviewViewport");
354 Вызывает LivePreviewTabContent->Initialize(LivePreviewViewportDelegate, DockableTab, LayoutId)
355 Возвращает DockableTab
```

<a id="sym-182801"></a>

## FUVEditorToolkit::SpawnTab_InteractiveToolsPanel

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 359 · function

```
TSharedRef<SDockTab> FUVEditorToolkit::SpawnTab_InteractiveToolsPanel(const FSpawnTabArgs & Args)
```

AST · строки 359–382

```
361 Объявляет — TSharedRef<SDockTab> ToolsPanel = SNew(SDockTab);
363 Объявляет — UUVEditorMode* UVMode = Cast<UUVEditorMode>(EditorModeManager->GetActiveScriptableMode(UUVEditorMode::EM_UVEditorModeId));
364 Если (!UVMode)
372   Возвращает ToolsPanel
374 Объявляет — TSharedPtr<FModeToolkit> UVModeToolkit = UVMode->GetToolkit().Pin();
375 Если (!UVModeToolkit.IsValid())
377   Возвращает ToolsPanel
380 Вызывает ToolsPanel->SetContent(UVModeToolkit->GetInlineContent().ToSharedRef())
381 Возвращает ToolsPanel
```

<a id="sym-182802"></a>

## FUVEditorToolkit::CreateWidgets

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 384 · function

```
void FUVEditorToolkit::CreateWidgets()
```

Передаёт управление FBaseAssetToolkit::CreateWidgets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 384–392

```
391 Вызывает FBaseAssetToolkit::CreateWidgets()
```

<a id="sym-182803"></a>

## FUVEditorToolkit::CreateEditorViewportClient

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 396 · function

```
TSharedPtr<FEditorViewportClient> FUVEditorToolkit::CreateEditorViewportClient() const
```

AST · строки 396–406

```
403 Вызывает check(EditorModeManager.IsValid())
404 Возвращает MakeShared<FUVEditor2DViewportClient>(EditorModeManager.Get(), UnwrapScene.Get(), UVEditor2DViewport, ViewportButtonsAPI, UVTool2DViewportAPI)
```

<a id="sym-182804"></a>

## FUVEditorToolkit::GetViewportDelegate

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 410 · function

```
AssetEditorViewportFactoryFunction FUVEditorToolkit::GetViewportDelegate()
```

AST · строки 410–419

```
412 Объявляет — AssetEditorViewportFactoryFunction TempViewportDelegate = [this](FAssetEditorViewportConstructionArgs InArgs) { return SAssignNew(UVEditor2DViewport, SUVEditor2DViewport, InArgs) .EditorViewportClient(ViewportClient); };
418 Возвращает TempViewportDelegate
```

<a id="sym-182805"></a>

## FUVEditorToolkit::GetViewportDelegate::__anon3ef13dc10202

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 413 · function

```
FUVEditorToolkit::GetViewportDelegate::__anon3ef13dc10202(FAssetEditorViewportConstructionArgs InArgs)
```

Лямбда AST · строки 413–416

```
412 Захват лямбды — [this]
414 Возвращает SAssignNew(UVEditor2DViewport, SUVEditor2DViewport, InArgs) .EditorViewportClient(ViewportClient)
```

<a id="sym-182806"></a>

## FUVEditorToolkit::CreateEditorModeManager

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 422 · function

```
void FUVEditorToolkit::CreateEditorModeManager()
```

AST · строки 422–431

```
424 Записывает в EditorModeManager значение MakeShared<FAssetEditorModeManager>()
430 Вызывает StaticCastSharedPtr<FAssetEditorModeManager>(EditorModeManager)->SetPreviewScene(UnwrapScene.Get())
```

<a id="sym-182807"></a>

## FUVEditorToolkit::PostInitAssetEditor

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 433 · function

```
void FUVEditorToolkit::PostInitAssetEditor()
```

AST · строки 433–736

```
438 Объявляет — TSharedPtr<class IToolkitHost> PinnedToolkitHost = ToolkitHost.Pin();
439 Вызывает check(PinnedToolkitHost.IsValid())
440 Записывает в ModeUILayer значение MakeShareable(new FUVEditorModeUILayer(PinnedToolkitHost.Get()))
441 Вызывает ModeUILayer->SetModeMenuCategory( UVEditorMenuCategory )
444 Вызывает LivePreviewEditorModeManager->SetToolkitHost(PinnedToolkitHost.ToSharedRef())
446 Объявляет — TArray<TObjectPtr<UObject>> ObjectsToEdit;
447 Вызывает OwningAssetEditor->GetObjectsToEdit(MutableView(ObjectsToEdit))
449 Объявляет — TArray<FTransform> ObjectTransforms;
450 Вызывает Cast<UUVEditor>(OwningAssetEditor)->GetWorldspaceRelativeTransforms(ObjectTransforms)
454 Вызывает UUVEditorMode::InitializeAssetEditorContexts(*EditorModeManager->GetInteractiveToolsContext()->ContextObjectStore, ObjectsToEdit, ObjectTransforms, *LivePreviewViewportClient, *LivePreviewEditorModeManager, *ViewportButtonsAPI, *UVTool2DViewportAPI)
462 Вызывает check(EditorModeManager.IsValid())
463 Вызывает EditorModeManager->ActivateMode(UUVEditorMode::EM_UVEditorModeId)
464 Объявляет — UUVEditorMode* UVMode = Cast<UUVEditorMode>( EditorModeManager->GetActiveScriptableMode(UUVEditorMode::EM_UVEditorModeId));
466 Вызывает check(UVMode)
472 Если (!TabManager->FindExistingLiveTab(ViewportTabID))
474   Вызывает TabManager->TryInvokeTab(ViewportTabID)
482 Если (!TabManager->FindExistingLiveTab(LivePreviewTabID))
484   Вызывает TabManager->TryInvokeTab(LivePreviewTabID)
494 Вызывает ToolkitCommands->MapAction( FUVEditorCommands::Get().ApplyChanges, FExecuteAction::CreateUObject(UVMode, &UUVEditorMode::ApplyChanges), FCanExecuteAction::CreateUObject(UVMode, &UUVEditorMode::CanApplyChanges))
498 Объявляет — FName ParentToolbarName;
499 Объявляет — const FName ToolBarName = GetToolMenuToolbarName(ParentToolbarName);
500 Объявляет — UToolMenu* AssetToolbar = UToolMenus::Get()->ExtendMenu(ToolBarName);
501 Объявляет — FToolMenuSection& Section = AssetToolbar->FindOrAddSection("Asset");
502 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FUVEditorCommands::Get().ApplyChanges))
505 Вызывает check(UVMode->GetToolkit().Pin())
506 Объявляет — FUVEditorModeToolkit* UVModeToolkit = static_cast<FUVEditorModeToolkit*>(UVMode->GetToolkit().Pin().Get());
507 Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton( "UVEditorChannelMenu", FUIAction(), FOnGetContent::CreateLambda([UVModeToolkit]() { return UVModeToolkit->CreateChannelMenu(); }), LOCTEXT("UVEditorChannelMenu_Label", "Channels"), LOCTEXT("UVEditorChannelMenu_ToolTip", "Select the current UV Channel for each mesh"), FSlateIcon(FUVEditorStyle::Get().GetStyleSetName(), "UVEditor.ChannelSettings") ))
520 Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton( "UVEditorBackgroundSettings", FUIAction(), FOnGetContent::CreateLambda([UVModeToolkit]() { TSharedRef<SVerticalBox> Container = SNew(SVerticalBox); Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateGridSettingsWidget() ] ]; Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->GetToolDisplaySettingsWidget() ] ]; bool bEnableUDIMSupport = (FUVEditorUXSettings::CVarEnablePrototypeUDIMSupport.GetValueOnGameThread() > 0); if (bEnableUDIMSupport) { Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateUDIMSettingsWidget() ] ]; } Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateBackgroundSettingsWidget() ] ]; Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateUnwrappedUXSettingsWidget() ] ]; Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateLivePreviewUXSettingsWidget() ] ]; Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateDistortionVisualsSettingsWidget() ] ]; // TODO: We're moving this to the bottom because there's currently a bug with menu handling where mousing // over this entry will break other menus in the overall display menu. // The bug causes premature menu closure, preventing settings from being applied to properties. FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>(), TSharedPtr<FExtender>(), true); MenuBuilder.BeginSection("Section_Gizmo", LOCTEXT("Section_Gizmo", "Gizmo")); MenuBuilder.AddSubMenu( LOCTEXT("GizmoTransformPanelSubMenu", "Gizmo Transform Panel"), LOCTEXT("GizmoTransformPanelSubMenu_ToolTip", "Configure the Gizmo Transform Panel."), FNewMenuDelegate::CreateLambda([UVModeToolkit](FMenuBuilder& SubMenuBuilder) { UVModeToolkit->MakeGizmoNumericalUISubMenu(SubMenuBuilder); })); MenuBuilder.EndSection(); Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ MenuBuilder.MakeWidget() ] ]; TSharedRef<SWidget> Widget = SNew(SBorder) .HAlign(HAlign_Fill) .Padding(4) [ Container ]; return Widget; }), LOCTEXT("UVEditorBackgroundSettings_Label", "Display"), LOCTEXT("UVEditorBackgroundSettings_ToolTip", "Change the background display settings"), FSlateIcon(FUVEditorStyle::Get().GetStyleSetName(), "UVEditor.BackgroundSettings") ))
652 Объявляет — auto SetCommonViewportClientOptions = [](FEditorViewportClient* Client) { // Normally the bIsRealtime flag is determined by whether the connection is remote, but our // tools require always being ticked. Client->SetRealtime(true); // Disable motion blur effects that cause our renders to "fade in" as things are moved Client->EngineShowFlags.SetTemporalAA(false); Client->EngineShowFlags.SetMotionBlur(false); // Disable the dithering of occluded portions of gizmos. Client->EngineShowFlags.SetOpaqueCompositeEditorPrimitives(true); // Disable hardware occlusion queries, which make it harder to use vertex shaders to pull materials // toward camera for z ordering because non-translucent materials start occluding themselves (once // the component bounds are behind the displaced geometry). Client->EngineShowFlags.SetDisableOcclusionQueries(true); };
670 Вызывает SetCommonViewportClientOptions(ViewportClient.Get())
686 Вызывает ViewportClient->SetViewportType(ELevelViewportType::LVT_Perspective)
689 Вызывает ViewportClient->SetViewMode(EViewModeIndex::VMI_Lit)
694 Объявляет — FVector3d ViewLocation = FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(FVector2f(0.5, 0.5));
695 Записывает в ViewLocation.Z значение FUVEditorUXSettings::UVMeshScalingFactor
696 Вызывает ViewportClient->SetViewLocation(ViewLocation)
705 Вызывает ViewportClient->SetViewRotation(FRotator(-90, 0, -90))
708 Записывает в ViewportClient->ExposureSettings.bFixed значение true
712 Вызывает ViewportClient->ReceivedFocus(ViewportClient->Viewport)
716 Вызывает SetCommonViewportClientOptions(LivePreviewViewportClient.Get())
717 Вызывает LivePreviewViewportClient->ToggleOrbitCamera(true)
720 Вызывает LivePreviewViewportClient->SetViewLocation(FVector(-200, 100, 100))
721 Вызывает LivePreviewViewportClient->SetLookAtLocation(FVector(0, 0, 0))
724 Вызывает UVMode->FocusLivePreviewCameraOnSelection()
734 Объявляет — TSharedPtr<SUVEditor2DViewport> ViewportWidget = StaticCastSharedPtr<SUVEditor2DViewport>(ViewportTabContent->GetFirstViewport());
735 Вызывает ViewportWidget->GetCommandList()->Append(ToolkitCommands)
```

<a id="sym-182808"></a>

## FUVEditorToolkit::PostInitAssetEditor::__anon3ef13dc10302

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 511 · function

```
FUVEditorToolkit::PostInitAssetEditor::__anon3ef13dc10302()
```

Лямбда AST · строки 511–513

```
510 Захват лямбды — [UVModeToolkit]
512 Возвращает UVModeToolkit->CreateChannelMenu()
```

<a id="sym-182809"></a>

## FUVEditorToolkit::PostInitAssetEditor::__anon3ef13dc10402

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 524 · function

```
FUVEditorToolkit::PostInitAssetEditor::__anon3ef13dc10402()
```

Лямбда AST · строки 524–644

```
523 Захват лямбды — [UVModeToolkit]
526 Объявляет — TSharedRef<SVerticalBox> Container = SNew(SVerticalBox);
528 Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateGridSettingsWidget() ] ]
539 Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->GetToolDisplaySettingsWidget() ] ]
550 Объявляет — bool bEnableUDIMSupport = (FUVEditorUXSettings::CVarEnablePrototypeUDIMSupport.GetValueOnGameThread() > 0);
551 Если (bEnableUDIMSupport)
553   Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateUDIMSettingsWidget() ] ]
565 Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateBackgroundSettingsWidget() ] ]
576 Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateUnwrappedUXSettingsWidget() ] ]
587 Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateLivePreviewUXSettingsWidget() ] ]
598 Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ UVModeToolkit->CreateDistortionVisualsSettingsWidget() ] ]
613 Объявляет — FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>(), TSharedPtr<FExtender>(), true);
614 Вызывает MenuBuilder.BeginSection("Section_Gizmo", LOCTEXT("Section_Gizmo", "Gizmo"))
616 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("GizmoTransformPanelSubMenu", "Gizmo Transform Panel"), LOCTEXT("GizmoTransformPanelSubMenu_ToolTip", "Configure the Gizmo Transform Panel."), FNewMenuDelegate::CreateLambda([UVModeToolkit](FMenuBuilder& SubMenuBuilder) { UVModeToolkit->MakeGizmoNumericalUISubMenu(SubMenuBuilder); }))
622 Вызывает MenuBuilder.EndSection()
625 Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SBox) .MinDesiredWidth(500) [ MenuBuilder.MakeWidget() ] ]
636 Объявляет — TSharedRef<SWidget> Widget = SNew(SBorder) .HAlign(HAlign_Fill) .Padding(4) [ Container ];
643 Возвращает Widget
```

<a id="sym-182810"></a>

## FUVEditorToolkit::PostInitAssetEditor::__anon3ef13dc10402::__anon3ef13dc10502

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 618 · function

```
FUVEditorToolkit::PostInitAssetEditor::__anon3ef13dc10402::__anon3ef13dc10502(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 618–620

```
618 Захват лямбды — [UVModeToolkit]
619 Вызывает UVModeToolkit->MakeGizmoNumericalUISubMenu(SubMenuBuilder)
```

<a id="sym-182811"></a>

## FUVEditorToolkit::PostInitAssetEditor::__anon3ef13dc10602

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 653 · function

```
FUVEditorToolkit::PostInitAssetEditor::__anon3ef13dc10602(FEditorViewportClient* Client)
```

Лямбда AST · строки 653–669

```
652 Захват лямбды — []
656 Вызывает Client->SetRealtime(true)
659 Вызывает Client->EngineShowFlags.SetTemporalAA(false)
660 Вызывает Client->EngineShowFlags.SetMotionBlur(false)
663 Вызывает Client->EngineShowFlags.SetOpaqueCompositeEditorPrimitives(true)
668 Вызывает Client->EngineShowFlags.SetDisableOcclusionQueries(true)
```

<a id="sym-182812"></a>

## FUVEditorToolkit::GetDefaultTabIcon

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 738 · function

```
const FSlateBrush * FUVEditorToolkit::GetDefaultTabIcon() const
```

AST · строки 738–741

```
740 Возвращает FUVEditorStyle::Get().GetBrush("UVEditor.OpenUVEditor")
```

<a id="sym-182813"></a>

## FUVEditorToolkit::GetDefaultTabColor

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 743 · function

```
FLinearColor FUVEditorToolkit::GetDefaultTabColor() const
```

AST · строки 743–746

```
745 Возвращает FLinearColor::White
```

<a id="sym-182814"></a>

## FUVEditorToolkit::OnToolkitHostingStarted

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 748 · function

```
void FUVEditorToolkit::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

Передаёт управление ModeUILayer->OnToolkitHostingStarted с аргументами Toolkit. Сам вызов записан как отдельная инструкция.

AST · строки 748–751

```
750 Вызывает ModeUILayer->OnToolkitHostingStarted(Toolkit)
```

<a id="sym-182815"></a>

## FUVEditorToolkit::OnToolkitHostingFinished

Plugins/Editor/UVEditor/Source/UVEditor/Private/UVEditorToolkit.cpp, строка 753 · function

```
void FUVEditorToolkit::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

Передаёт управление ModeUILayer->OnToolkitHostingFinished с аргументами Toolkit. Сам вызов записан как отдельная инструкция.

AST · строки 753–756

```
755 Вызывает ModeUILayer->OnToolkitHostingFinished(Toolkit)
```

<a id="sym-182816"></a>

## SUVEditor2DViewport::BindCommands

Plugins/Editor/UVEditor/Source/UVEditor/Public/SUVEditor2DViewport.h, строка 18 · prototype

```
UE_API void SUVEditor2DViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0183.md#sym-182449)

Комментарий исходника

```
SEditorViewport
```

<a id="sym-182817"></a>

## SUVEditor2DViewport::BuildViewportToolbar

Plugins/Editor/UVEditor/Source/UVEditor/Public/SUVEditor2DViewport.h, строка 19 · prototype

```
UE_API TSharedPtr<SWidget> SUVEditor2DViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0183.md#sym-182473)

<a id="sym-182818"></a>

## SUVEditor2DViewport::IsWidgetModeActive

Plugins/Editor/UVEditor/Source/UVEditor/Public/SUVEditor2DViewport.h, строка 20 · prototype

```
UE_API bool SUVEditor2DViewport::IsWidgetModeActive(UE::Widget::EWidgetMode Mode) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182476)

<a id="sym-182819"></a>

## SUVEditor3DViewport::BindCommands

Plugins/Editor/UVEditor/Source/UVEditor/Public/SUVEditor3DViewport.h, строка 19 · prototype

```
UE_API void SUVEditor3DViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0183.md#sym-182477)

Комментарий исходника

```
SAssetEditorViewport
```

<a id="sym-182820"></a>

## SUVEditor3DViewport::BuildViewportToolbar

Plugins/Editor/UVEditor/Source/UVEditor/Public/SUVEditor3DViewport.h, строка 20 · prototype

```
UE_API TSharedPtr<SWidget> SUVEditor3DViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0183.md#sym-182486)

<a id="sym-182821"></a>

## UUVEditor::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor.h, строка 42 · prototype

```
UE_API void UUVEditor::Initialize(const TArray<TObjectPtr<UObject>> & InObjects)
```

[Разбор связанной реализации](symbols-0183.md#sym-182487)

<a id="sym-182822"></a>

## UUVEditor::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor.h, строка 43 · prototype

```
UE_API void UUVEditor::Initialize(const TArray<TObjectPtr<UObject>> & InObjects,const TArray<FTransform3d> & InTransforms)
```

[Разбор связанной реализации](symbols-0183.md#sym-182488)

<a id="sym-182823"></a>

## UUVEditor::GetWorldspaceRelativeTransforms

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor.h, строка 45 · prototype

```
UE_API void UUVEditor::GetWorldspaceRelativeTransforms(TArray<FTransform3d> & OutTransforms)
```

[Разбор связанной реализации](symbols-0183.md#sym-182489)

<a id="sym-182824"></a>

## UUVEditor::GetInstanceInterface

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor.h, строка 48 · prototype

```
UE_API IAssetEditorInstance * UUVEditor::GetInstanceInterface()
```

[Разбор связанной реализации](symbols-0183.md#sym-182490)

Комментарий исходника

```
Returns the asset editor instance interface, so that its window can be focused, for example.
```

<a id="sym-182825"></a>

## UUVEditor::GetObjectsToEdit

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor.h, строка 51 · prototype

```
UE_API void UUVEditor::GetObjectsToEdit(TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0183.md#sym-182491)

Комментарий исходника

```
UAssetEditor overrides
```

<a id="sym-182826"></a>

## UUVEditor::CreateToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor.h, строка 52 · prototype

```
UE_API TSharedPtr<FBaseAssetToolkit> UUVEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0183.md#sym-182492)

<a id="sym-182827"></a>

## FUVEditor2DViewportClient::FUVEditor2DViewportClient

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 24 · prototype

```
UE_API FUVEditor2DViewportClient::FUVEditor2DViewportClient(FEditorModeTools * InModeTools,FPreviewScene * InPreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget,UUVToolViewportButtonsAPI * ViewportButtonsAPI,UUVTool2DViewportAPI * UVTool2DViewportAPI)
```

[Разбор связанной реализации](symbols-0183.md#sym-182499)

<a id="sym-182828"></a>

## FUVEditor2DViewportClient::~FUVEditor2DViewportClient

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 27 · prototype

```
FUVEditor2DViewportClient::~FUVEditor2DViewportClient()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182829"></a>

## FUVEditor2DViewportClient::AreSelectionButtonsEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 29 · prototype

```
UE_API bool FUVEditor2DViewportClient::AreSelectionButtonsEnabled() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182526)

<a id="sym-182830"></a>

## FUVEditor2DViewportClient::SetSelectionMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 30 · prototype

```
UE_API void FUVEditor2DViewportClient::SetSelectionMode(UUVToolViewportButtonsAPI::ESelectionMode NewMode)
```

[Разбор связанной реализации](symbols-0183.md#sym-182527)

<a id="sym-182831"></a>

## FUVEditor2DViewportClient::GetSelectionMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 31 · prototype

```
UE_API UUVToolViewportButtonsAPI::ESelectionMode FUVEditor2DViewportClient::GetSelectionMode() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182528)

<a id="sym-182832"></a>

## FUVEditor2DViewportClient::AreWidgetButtonsEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 32 · prototype

```
UE_API bool FUVEditor2DViewportClient::AreWidgetButtonsEnabled() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182509)

<a id="sym-182833"></a>

## FUVEditor2DViewportClient::SetSnappingActive

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 34 · prototype

```
UE_API void FUVEditor2DViewportClient::SetSnappingActive(bool bActive)
```

[Разбор связанной реализации](symbols-0183.md#sym-182510)

<a id="sym-182834"></a>

## FUVEditor2DViewportClient::IsSnappingActive

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 35 · prototype

```
UE_API bool FUVEditor2DViewportClient::IsSnappingActive()
```

[Разбор связанной реализации](symbols-0183.md#sym-182511)

<a id="sym-182835"></a>

## FUVEditor2DViewportClient::SetLocationGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 36 · prototype

```
UE_API void FUVEditor2DViewportClient::SetLocationGridSnapEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0183.md#sym-182512)

<a id="sym-182836"></a>

## FUVEditor2DViewportClient::GetLocationGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 37 · prototype

```
UE_API bool FUVEditor2DViewportClient::GetLocationGridSnapEnabled()
```

[Разбор связанной реализации](symbols-0183.md#sym-182513)

<a id="sym-182837"></a>

## FUVEditor2DViewportClient::SetLocationGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 38 · prototype

```
UE_API void FUVEditor2DViewportClient::SetLocationGridSnapValue(float SnapValue)
```

[Разбор связанной реализации](symbols-0183.md#sym-182514)

<a id="sym-182838"></a>

## FUVEditor2DViewportClient::GetLocationGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 39 · prototype

```
UE_API float FUVEditor2DViewportClient::GetLocationGridSnapValue()
```

[Разбор связанной реализации](symbols-0183.md#sym-182515)

<a id="sym-182839"></a>

## FUVEditor2DViewportClient::SetRotationGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 40 · prototype

```
UE_API void FUVEditor2DViewportClient::SetRotationGridSnapEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0183.md#sym-182516)

<a id="sym-182840"></a>

## FUVEditor2DViewportClient::GetRotationGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 41 · prototype

```
UE_API bool FUVEditor2DViewportClient::GetRotationGridSnapEnabled()
```

[Разбор связанной реализации](symbols-0183.md#sym-182517)

<a id="sym-182841"></a>

## FUVEditor2DViewportClient::SetRotationGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 42 · prototype

```
UE_API void FUVEditor2DViewportClient::SetRotationGridSnapValue(float SnapValue)
```

[Разбор связанной реализации](symbols-0183.md#sym-182518)

<a id="sym-182842"></a>

## FUVEditor2DViewportClient::GetRotationGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 43 · prototype

```
UE_API float FUVEditor2DViewportClient::GetRotationGridSnapValue()
```

[Разбор связанной реализации](symbols-0183.md#sym-182519)

<a id="sym-182843"></a>

## FUVEditor2DViewportClient::SetScaleGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 44 · prototype

```
UE_API void FUVEditor2DViewportClient::SetScaleGridSnapEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0183.md#sym-182520)

<a id="sym-182844"></a>

## FUVEditor2DViewportClient::GetScaleGridSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 45 · prototype

```
UE_API bool FUVEditor2DViewportClient::GetScaleGridSnapEnabled()
```

[Разбор связанной реализации](symbols-0183.md#sym-182521)

<a id="sym-182845"></a>

## FUVEditor2DViewportClient::SetScaleGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 46 · prototype

```
UE_API void FUVEditor2DViewportClient::SetScaleGridSnapValue(float SnapValue)
```

[Разбор связанной реализации](symbols-0183.md#sym-182522)

<a id="sym-182846"></a>

## FUVEditor2DViewportClient::GetScaleGridSnapValue

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 47 · prototype

```
UE_API float FUVEditor2DViewportClient::GetScaleGridSnapValue()
```

[Разбор связанной реализации](symbols-0183.md#sym-182523)

<a id="sym-182847"></a>

## FUVEditor2DViewportClient::InputKey

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 50 · prototype

```
UE_API bool FUVEditor2DViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0183.md#sym-182504)

Комментарий исходника

```
FEditorViewportClient
```

<a id="sym-182848"></a>

## FUVEditor2DViewportClient::Draw

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 52 · prototype

```
UE_API void FUVEditor2DViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0183.md#sym-182505)

<a id="sym-182849"></a>

## FUVEditor2DViewportClient::ShouldOrbitCamera

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 53 · prototype

```
UE_API bool FUVEditor2DViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182507)

<a id="sym-182850"></a>

## FUVEditor2DViewportClient::CanSetWidgetMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 54 · prototype

```
UE_API bool FUVEditor2DViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182524)

<a id="sym-182851"></a>

## FUVEditor2DViewportClient::SetWidgetMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 55 · prototype

```
UE_API void FUVEditor2DViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

[Разбор связанной реализации](symbols-0183.md#sym-182508)

<a id="sym-182852"></a>

## FUVEditor2DViewportClient::GetWidgetMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 56 · prototype

```
UE_API UE::Widget::EWidgetMode FUVEditor2DViewportClient::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182525)

<a id="sym-182853"></a>

## FUVEditor2DViewportClient::DrawCanvas

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 57 · prototype

```
UE_API void FUVEditor2DViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0183.md#sym-182529)

<a id="sym-182854"></a>

## FUVEditor2DViewportClient::GetInputBehaviors

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 64 · prototype

```
UE_API const UInputBehaviorSet * FUVEditor2DViewportClient::GetInputBehaviors() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182502)

Комментарий исходника

```
IInputBehaviorSource
```

<a id="sym-182855"></a>

## FUVEditor2DViewportClient::AddReferencedObjects

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 67 · prototype

```
UE_API void FUVEditor2DViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0183.md#sym-182503)

Комментарий исходника

```
FGCObject
```

<a id="sym-182856"></a>

## FUVEditor2DViewportClient::DrawGrid

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 70 · prototype

```
UE_API void FUVEditor2DViewportClient::DrawGrid(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0183.md#sym-182506)

<a id="sym-182857"></a>

## FUVEditor2DViewportClient::DrawGridRulers

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 71 · prototype

```
UE_API void FUVEditor2DViewportClient::DrawGridRulers(FViewport & InViewport,FSceneView & View,UCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0183.md#sym-182530)

<a id="sym-182858"></a>

## FUVEditor2DViewportClient::DrawUDIMLabels

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportClient.h, строка 72 · prototype

```
UE_API void FUVEditor2DViewportClient::DrawUDIMLabels(FViewport & InViewport,FSceneView & View,UCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0183.md#sym-182531)

<a id="sym-182859"></a>

## UUVEditor2DViewportContext::UUVEditor2DViewportContext

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 18 · prototype

```
UUVEditor2DViewportContext::UUVEditor2DViewportContext()
```

[Разбор связанной реализации](symbols-0183.md#sym-182532)

<a id="sym-182860"></a>

## UUVEditor2DViewportContext::GetGridSnapLabel

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 20 · prototype

```
FText UUVEditor2DViewportContext::GetGridSnapLabel() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182534)

<a id="sym-182861"></a>

## UUVEditor2DViewportContext::GetGridSnapSizes

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 21 · prototype

```
TArray<float> UUVEditor2DViewportContext::GetGridSnapSizes() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182535)

<a id="sym-182862"></a>

## UUVEditor2DViewportContext::IsGridSnapSizeActive

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 22 · prototype

```
bool UUVEditor2DViewportContext::IsGridSnapSizeActive(int32 GridSizeIndex) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182536)

<a id="sym-182863"></a>

## UUVEditor2DViewportContext::SetGridSnapSize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 23 · prototype

```
void UUVEditor2DViewportContext::SetGridSnapSize(int32 GridSizeIndex)
```

[Разбор связанной реализации](symbols-0183.md#sym-182537)

<a id="sym-182864"></a>

## UUVEditor2DViewportContext::GetRotationSnapLabel

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 25 · prototype

```
FText UUVEditor2DViewportContext::GetRotationSnapLabel() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182538)

<a id="sym-182865"></a>

## UUVEditor2DViewportContext::IsRotationSnapActive

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 26 · prototype

```
bool UUVEditor2DViewportContext::IsRotationSnapActive(int32 RotationIndex,ERotationGridMode RotationMode) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182539)

<a id="sym-182866"></a>

## UUVEditor2DViewportContext::SetRotationSnapSize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 27 · prototype

```
void UUVEditor2DViewportContext::SetRotationSnapSize(int32 RotationIndex,ERotationGridMode RotationMode)
```

[Разбор связанной реализации](symbols-0183.md#sym-182540)

<a id="sym-182867"></a>

## UUVEditor2DViewportContext::GetScaleSnapLabel

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 29 · prototype

```
FText UUVEditor2DViewportContext::GetScaleSnapLabel() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182541)

<a id="sym-182868"></a>

## UUVEditor2DViewportContext::IsScaleSnapActive

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 30 · prototype

```
bool UUVEditor2DViewportContext::IsScaleSnapActive(int32 ScaleIndex) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182542)

<a id="sym-182869"></a>

## UUVEditor2DViewportContext::SetScaleSnapSize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 31 · prototype

```
void UUVEditor2DViewportContext::SetScaleSnapSize(int32 ScaleIndex)
```

[Разбор связанной реализации](symbols-0183.md#sym-182543)

<a id="sym-182870"></a>

## UUVEditor2DViewportContext::GetViewportClient

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor2DViewportContext.h, строка 34 · prototype

```
TSharedPtr<FUVEditor2DViewportClient> UUVEditor2DViewportContext::GetViewportClient() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182533)

<a id="sym-182871"></a>

## FUVEditor3DViewportClient::FUVEditor3DViewportClient

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor3DViewportClient.h, строка 27 · prototype

```
UE_API FUVEditor3DViewportClient::FUVEditor3DViewportClient(FEditorModeTools * InModeTools,FPreviewScene * InPreviewScene=nullptr,const TWeakPtr<SEditorViewport> & InEditorViewportWidget=nullptr,UUVToolViewportButtonsAPI * ViewportButtonsAPI=nullptr)
```

[Разбор связанной реализации](symbols-0183.md#sym-182544)

<a id="sym-182872"></a>

## FUVEditor3DViewportClient::~FUVEditor3DViewportClient

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor3DViewportClient.h, строка 30 · prototype

```
FUVEditor3DViewportClient::~FUVEditor3DViewportClient()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-182873"></a>

## FUVEditor3DViewportClient::ShouldOrbitCamera

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor3DViewportClient.h, строка 33 · prototype

```
UE_API bool FUVEditor3DViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182545)

Комментарий исходника

```
FEditorViewportClient
```

<a id="sym-182874"></a>

## FUVEditor3DViewportClient::CanSetWidgetMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor3DViewportClient.h, строка 34 · function

```
bool FUVEditor3DViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-182875"></a>

## FUVEditor3DViewportClient::SetWidgetMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor3DViewportClient.h, строка 35 · function

```
void FUVEditor3DViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-182876"></a>

## FUVEditor3DViewportClient::GetWidgetMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor3DViewportClient.h, строка 36 · function

```
UE::Widget::EWidgetMode FUVEditor3DViewportClient::GetWidgetMode() const
```

AST · строки 36–36

```
36 Возвращает UE::Widget::EWidgetMode::WM_None
```

<a id="sym-182877"></a>

## FUVEditor3DViewportClient::FocusCameraOnSelection

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor3DViewportClient.h, строка 37 · prototype

```
UE_API void FUVEditor3DViewportClient::FocusCameraOnSelection()
```

[Разбор связанной реализации](symbols-0183.md#sym-182546)

<a id="sym-182878"></a>

## FUVEditor3DViewportClient::SetCameraMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor3DViewportClient.h, строка 40 · function

```
void FUVEditor3DViewportClient::SetCameraMode(EUVEditor3DViewportClientCameraMode CameraModeIn)
```

Выполняет присваивание CameraMode из CameraModeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в CameraMode значение CameraModeIn
```

<a id="sym-182879"></a>

## FUVEditor3DViewportClient::GetCameraMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditor3DViewportClient.h, строка 41 · function

```
EUVEditor3DViewportClientCameraMode FUVEditor3DViewportClient::GetCameraMode() const
```

AST · строки 41–41

```
41 Возвращает CameraMode
```

<a id="sym-182880"></a>

## UUVEditorBackgroundPreview::OnTick

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorBackgroundPreview.h, строка 71 · prototype

```
UE_API void UUVEditorBackgroundPreview::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0183.md#sym-182555)

Комментарий исходника

```
Client must call this every frame for changes to .Settings to be reflected in rendered result.
```

<a id="sym-182881"></a>

## UUVEditorBackgroundPreview::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorBackgroundPreview.h, строка 86 · prototype

```
UUVEditorBackgroundPreview::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBackgroundMaterialChange,TObjectPtr<UMaterialInstanceDynamic> MaterialInstance)
```

Явное объявление · строки 86–86

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBackgroundMaterialChange,TObjectPtr<UMaterialInstanceDynamic> MaterialInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-182882"></a>

## UUVEditorBackgroundPreview::OnCreated

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorBackgroundPreview.h, строка 90 · prototype

```
UE_API void UUVEditorBackgroundPreview::OnCreated()
```

[Разбор связанной реализации](symbols-0183.md#sym-182549)

<a id="sym-182883"></a>

## UUVEditorBackgroundPreview::UpdateVisibility

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorBackgroundPreview.h, строка 94 · prototype

```
UE_API void UUVEditorBackgroundPreview::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0183.md#sym-182556)

<a id="sym-182884"></a>

## UUVEditorBackgroundPreview::UpdateBackground

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorBackgroundPreview.h, строка 95 · prototype

```
UE_API void UUVEditorBackgroundPreview::UpdateBackground()
```

[Разбор связанной реализации](symbols-0183.md#sym-182557)

<a id="sym-182885"></a>

## FUVEditorCommands::FUVEditorCommands

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorCommands.h, строка 13 · prototype

```
FUVEditorCommands::FUVEditorCommands()
```

[Разбор связанной реализации](symbols-0183.md#sym-182559)

<a id="sym-182886"></a>

## FUVEditorCommands::RegisterCommands

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorCommands.h, строка 16 · prototype

```
void FUVEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0183.md#sym-182560)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-182887"></a>

## UE::Geometry::FUVEditorToolActionCommands::FUVEditorToolActionCommands

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorCommands.h, строка 62 · prototype

```
UE::Geometry::FUVEditorToolActionCommands::FUVEditorToolActionCommands()
```

[Разбор связанной реализации](symbols-0183.md#sym-182561)

<a id="sym-182888"></a>

## UE::Geometry::FUVEditorToolActionCommands::GetToolDefaultObjectList

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorCommands.h, строка 64 · prototype

```
void UE::Geometry::FUVEditorToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

[Разбор связанной реализации](symbols-0183.md#sym-182562)

<a id="sym-182889"></a>

## UE::Geometry::FUVEditorToolActionCommands::RegisterAllToolActions

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorCommands.h, строка 65 · prototype

```
void UE::Geometry::FUVEditorToolActionCommands::RegisterAllToolActions()
```

[Разбор связанной реализации](symbols-0183.md#sym-182563)

<a id="sym-182890"></a>

## UE::Geometry::FUVEditorToolActionCommands::UnregisterAllToolActions

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorCommands.h, строка 66 · prototype

```
void UE::Geometry::FUVEditorToolActionCommands::UnregisterAllToolActions()
```

[Разбор связанной реализации](symbols-0183.md#sym-182564)

<a id="sym-182891"></a>

## UE::Geometry::FUVEditorToolActionCommands::UpdateToolCommandBinding

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorCommands.h, строка 73 · prototype

```
void UE::Geometry::FUVEditorToolActionCommands::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind=false)
```

[Разбор связанной реализации](symbols-0183.md#sym-182565)

Комментарий исходника

```
Add or remove commands relevant to Tool to the given UICommandList.
Call this when the active tool changes (eg on ToolManager.OnToolStarted / OnToolEnded)
@param bUnbind if true, commands are removed, otherwise added
```

<a id="sym-182892"></a>

## UE::Geometry::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorCommands.h, строка 88 · prototype

```
UE::Geometry::DECLARE_TOOL_ACTION_COMMANDS(FUVEditorBrushSelectToolCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-182893"></a>

## UUVEditorDistortionVisualization::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorDistortionVisualization.h, строка 86 · prototype

```
UE_API void UUVEditorDistortionVisualization::Initialize()
```

[Разбор связанной реализации](symbols-0183.md#sym-182571)

Комментарий исходника

```
Client must call this after construction and parameter configuration to complete setup.
```

<a id="sym-182894"></a>

## UUVEditorDistortionVisualization::Shutdown

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorDistortionVisualization.h, строка 91 · prototype

```
UE_API void UUVEditorDistortionVisualization::Shutdown()
```

[Разбор связанной реализации](symbols-0183.md#sym-182581)

Комментарий исходника

```
Client must call this before destruction to clean up state.
```

<a id="sym-182895"></a>

## UUVEditorDistortionVisualization::OnTick

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorDistortionVisualization.h, строка 96 · prototype

```
UE_API void UUVEditorDistortionVisualization::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0183.md#sym-182582)

Комментарий исходника

```
Client must call this every frame for changes to .Settings to be reflected in rendered result.
```

<a id="sym-182896"></a>

## UUVEditorDistortionVisualization::UpdateVisibility

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorDistortionVisualization.h, строка 114 · prototype

```
UE_API void UUVEditorDistortionVisualization::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0183.md#sym-182583)

<a id="sym-182897"></a>

## UUVEditorDistortionVisualization::ConfigureMeshColorsForTarget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorDistortionVisualization.h, строка 115 · prototype

```
UE_API void UUVEditorDistortionVisualization::ConfigureMeshColorsForTarget(int32 TargetIndex)
```

[Разбор связанной реализации](symbols-0183.md#sym-182584)

<a id="sym-182898"></a>

## UUVEditorDistortionVisualization::GetDistortionColorForTriangle

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorDistortionVisualization.h, строка 116 · prototype

```
UE_API FColor UUVEditorDistortionVisualization::GetDistortionColorForTriangle(const UE::Geometry::FDynamicMesh3 & Mesh,int UVChannel,int Tid,double TargetAverageTexelDensity)
```

Реализация для этой записи пока не установлена.

<a id="sym-182899"></a>

## UUVEditorDistortionVisualization::ComputeInitialMeshSurfaceAreas

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorDistortionVisualization.h, строка 117 · prototype

```
UE_API void UUVEditorDistortionVisualization::ComputeInitialMeshSurfaceAreas()
```

[Разбор связанной реализации](symbols-0183.md#sym-182580)

<a id="sym-182900"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 17 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-182901"></a>

## FUDIMSpecifier::GENERATED_USTRUCT_BODY

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 63 · prototype

```
FUDIMSpecifier::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-182902"></a>

## operator ==

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 77 · function

```
bool operator ==(const FUDIMSpecifier & A,const FUDIMSpecifier & B)
```

AST · строки 77–80

```
79 Возвращает A.UDIM == B.UDIM && A.TextureResolution == B.TextureResolution
```

<a id="sym-182903"></a>

## GetTypeHash

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 82 · function

```
uint32 GetTypeHash(const FUDIMSpecifier & UDIMSpecifier)
```

AST · строки 82–87

```
85 Объявляет — uint32 HashCode = GetTypeHash(UDIMSpecifier.UDIM);
86 Возвращает HashCode
```

<a id="sym-182904"></a>

## UUVEditorUDIMProperties::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 107 · function

```
void UUVEditorUDIMProperties::Initialize(UUVEditorMode * ParentModeIn)
```

Выполняет присваивание ParentMode из ParentModeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в ParentMode значение ParentModeIn
```

<a id="sym-182905"></a>

## UUVEditorUDIMProperties::PostAction

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 108 · prototype

```
UE_API void UUVEditorUDIMProperties::PostAction(EUVEditorModeActions Action)
```

[Разбор связанной реализации](symbols-0183.md#sym-182605)

<a id="sym-182906"></a>

## UUVEditorUDIMProperties::GetAssetNames

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 114 · prototype

```
UE_API const TArray<FString> & UUVEditorUDIMProperties::GetAssetNames()
```

[Разбор связанной реализации](symbols-0183.md#sym-182606)

<a id="sym-182907"></a>

## UUVEditorUDIMProperties::AssetByIndex

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 117 · prototype

```
UE_API int32 UUVEditorUDIMProperties::AssetByIndex() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182607)

<a id="sym-182908"></a>

## UUVEditorUDIMProperties::SetUDIMsFromAsset

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 121 · function

```
void UUVEditorUDIMProperties::SetUDIMsFromAsset()
```

Передаёт управление PostAction с аргументами EUVEditorModeActions::ConfigureUDIMsFromAsset. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает PostAction(EUVEditorModeActions::ConfigureUDIMsFromAsset)
```

<a id="sym-182909"></a>

## UUVEditorUDIMProperties::SetUDIMsFromTexture

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 129 · function

```
void UUVEditorUDIMProperties::SetUDIMsFromTexture()
```

Передаёт управление PostAction с аргументами EUVEditorModeActions::ConfigureUDIMsFromTexture. Сам вызов записан как отдельная инструкция.

AST · строки 129–129

```
129 Вызывает PostAction(EUVEditorModeActions::ConfigureUDIMsFromTexture)
```

<a id="sym-182910"></a>

## UUVEditorUDIMProperties::InitializeAssets

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 136 · prototype

```
UE_API void UUVEditorUDIMProperties::InitializeAssets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

[Разбор связанной реализации](symbols-0183.md#sym-182608)

<a id="sym-182911"></a>

## UUVEditorUDIMProperties::UpdateActiveUDIMsFromTexture

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 139 · prototype

```
UE_API void UUVEditorUDIMProperties::UpdateActiveUDIMsFromTexture()
```

[Разбор связанной реализации](symbols-0183.md#sym-182609)

<a id="sym-182912"></a>

## UUVEditorUDIMProperties::UpdateActiveUDIMsFromAsset

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 140 · prototype

```
UE_API void UUVEditorUDIMProperties::UpdateActiveUDIMsFromAsset()
```

[Разбор связанной реализации](symbols-0183.md#sym-182610)

<a id="sym-182913"></a>

## UUVEditorMode::UUVEditorMode

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 165 · prototype

```
UUVEditorMode::UUVEditorMode()
```

[Разбор связанной реализации](symbols-0183.md#sym-182611)

<a id="sym-182914"></a>

## UUVEditorMode::GetToolTargetRequirements

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 171 · prototype

```
const FToolTargetTypeRequirements & UUVEditorMode::GetToolTargetRequirements()
```

[Разбор связанной реализации](symbols-0183.md#sym-182604)

Комментарий исходника

```
Gets the tool target requirements for the mode. The resulting targets undergo further processing
to turn them into the input objects that tools get (since these need preview meshes, etc).
```

<a id="sym-182915"></a>

## UUVEditorMode::GetUVMeshScalingFactor

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 176 · prototype

```
double UUVEditorMode::GetUVMeshScalingFactor()
```

[Разбор связанной реализации](symbols-0183.md#sym-182612)

Комментарий исходника

```
Gets the factor by which UV layer unwraps get scaled (scaling makes certain things easier, like zooming in, etc).
```

<a id="sym-182916"></a>

## UUVEditorMode::InitializeAssetEditorContexts

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 181 · prototype

```
void UUVEditorMode::InitializeAssetEditorContexts(UContextObjectStore & ContextStore,const TArray<TObjectPtr<UObject>> & AssetsIn,const TArray<FTransform> & TransformsIn,FEditorViewportClient & LivePreviewViewportClient,FAssetEditorModeManager & LivePreviewModeManager,UUVToolViewportButtonsAPI & ViewportButtonsAPI,UUVTool2DViewportAPI & UVTool2DViewportAPI)
```

[Разбор связанной реализации](symbols-0183.md#sym-182665)

Комментарий исходника

```
Called by an asset editor so that a created instance of the mode has all the data it needs on Enter() to initialize itself.
```

<a id="sym-182917"></a>

## UUVEditorMode::ChangeInputObjectLayer

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 187 · prototype

```
void UUVEditorMode::ChangeInputObjectLayer(int32 AssetID,int32 NewLayerIndex)
```

[Разбор связанной реализации](symbols-0183.md#sym-182693)

Комментарий исходника

```
Public for use by undo/redo. Otherwise should use RequestUVChannelChange
```

<a id="sym-182918"></a>

## UUVEditorMode::RequestUVChannelChange

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 193 · prototype

```
void UUVEditorMode::RequestUVChannelChange(int32 AssetID,int32 Channel)
```

[Разбор связанной реализации](symbols-0183.md#sym-182692)

Комментарий исходника

```
Request a change of the displayed UV channel/layer. It will happen on the next tick, and 
create an undo/redo event.
```

<a id="sym-182919"></a>

## UUVEditorMode::IsActive

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 195 · function

```
bool UUVEditorMode::IsActive()
```

AST · строки 195–195

```
195 Возвращает bIsActive
```

<a id="sym-182920"></a>

## UUVEditorMode::EmitToolIndependentObjectChange

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 206 · prototype

```
void UUVEditorMode::EmitToolIndependentObjectChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

[Разбор связанной реализации](symbols-0183.md#sym-182677)

Комментарий исходника

```
Unlike UInteractiveToolManager::EmitObjectChange, emitting an object change using this
function does not cause it to expire when the active tool doesn't match the emitting tool.
It is important that the emitted change deals properly with expiration itself, for instance
expiring itself when a tool input is invalid or a contained preview is disconnected.
TODO: Should this sort of option exist in UInteractiveToolManager?
```

<a id="sym-182921"></a>

## UUVEditorMode::HaveUnappliedChanges

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 209 · prototype

```
bool UUVEditorMode::HaveUnappliedChanges() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182678)

Комментарий исходника

```
Asset management
```

<a id="sym-182922"></a>

## UUVEditorMode::CanApplyChanges

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 210 · prototype

```
bool UUVEditorMode::CanApplyChanges() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182679)

<a id="sym-182923"></a>

## UUVEditorMode::GetAssetsWithUnappliedChanges

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 211 · prototype

```
void UUVEditorMode::GetAssetsWithUnappliedChanges(TArray<TObjectPtr<UObject>> UnappliedAssetsOut)
```

[Разбор связанной реализации](symbols-0183.md#sym-182680)

<a id="sym-182924"></a>

## UUVEditorMode::ApplyChanges

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 212 · prototype

```
void UUVEditorMode::ApplyChanges()
```

[Разбор связанной реализации](symbols-0183.md#sym-182681)

<a id="sym-182925"></a>

## UUVEditorMode::GetAssetNames

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 215 · function

```
const TArray<FString> & UUVEditorMode::GetAssetNames() const
```

Границы Ctags · строки 215–215

```
215 Возвращает AssetNames
```

<a id="sym-182926"></a>

## UUVEditorMode::GetNumUVChannels

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 218 · prototype

```
int32 UUVEditorMode::GetNumUVChannels(int32 AssetID) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182690)

Комментарий исходника

```
@return Number of UV channels in the given asset, or IndexConstants::InvalidID if AssetID was invalid.
```

<a id="sym-182927"></a>

## UUVEditorMode::GetDisplayedChannel

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 221 · prototype

```
int32 UUVEditorMode::GetDisplayedChannel(int32 AssetID) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182691)

Комментарий исходника

```
@return The index of the channel currently displayed for the given AssetID.
```

<a id="sym-182928"></a>

## UUVEditorMode::GetBackgroundSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 224 · prototype

```
UObject * UUVEditorMode::GetBackgroundSettingsObject()
```

[Разбор связанной реализации](symbols-0183.md#sym-182643)

Комментарий исходника

```
@return A settings object suitable for display in a details panel to control the background visualization.
```

<a id="sym-182929"></a>

## UUVEditorMode::GetGridSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 227 · prototype

```
UObject * UUVEditorMode::GetGridSettingsObject()
```

[Разбор связанной реализации](symbols-0183.md#sym-182645)

Комментарий исходника

```
@return A settings object suitable for display in a details panel to control the grid.
```

<a id="sym-182930"></a>

## UUVEditorMode::GetUnwrappedUXSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 230 · prototype

```
UObject * UUVEditorMode::GetUnwrappedUXSettingsObject() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182646)

Комментарий исходника

```
@return A settings object suitable for display in a details panel to control the unwrapped viewport visualization.
```

<a id="sym-182931"></a>

## UUVEditorMode::GetLivePreviewUXSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 233 · prototype

```
UObject * UUVEditorMode::GetLivePreviewUXSettingsObject() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182647)

Комментарий исходника

```
@return A settings object suitable for display in a details panel to control the visualization in the live preview (3d) viewport.
```

<a id="sym-182932"></a>

## UUVEditorMode::GetUDIMSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 236 · prototype

```
UObject * UUVEditorMode::GetUDIMSettingsObject()
```

[Разбор связанной реализации](symbols-0183.md#sym-182648)

Комментарий исходника

```
@return A settings object suitable for display in a details panel to control UDIM configuration.
```

<a id="sym-182933"></a>

## UUVEditorMode::GetToolDisplaySettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 239 · prototype

```
UObject * UUVEditorMode::GetToolDisplaySettingsObject()
```

[Разбор связанной реализации](symbols-0183.md#sym-182649)

Комментарий исходника

```
@return A settings object suitable for display in a details panel to control the active tool's visualization settings.
```

<a id="sym-182934"></a>

## UUVEditorMode::GetDistortionVisualsSettingsObject

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 242 · prototype

```
UObject * UUVEditorMode::GetDistortionVisualsSettingsObject()
```

[Разбор связанной реализации](symbols-0183.md#sym-182644)

Комментарий исходника

```
@return A settings object suitable for display in a details panel to control the UV distortion visualization settings.
```

<a id="sym-182935"></a>

## UUVEditorMode::Render

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 244 · prototype

```
void UUVEditorMode::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0183.md#sym-182650)

<a id="sym-182936"></a>

## UUVEditorMode::DrawHUD

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 245 · prototype

```
void UUVEditorMode::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0183.md#sym-182651)

<a id="sym-182937"></a>

## UUVEditorMode::Enter

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 248 · prototype

```
void UUVEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0183.md#sym-182613)

Комментарий исходника

```
UEdMode overrides
```

<a id="sym-182938"></a>

## UUVEditorMode::ShouldToolStartBeAllowed

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 249 · prototype

```
bool UUVEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182639)

<a id="sym-182939"></a>

## UUVEditorMode::Exit

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 250 · prototype

```
void UUVEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0183.md#sym-182664)

<a id="sym-182940"></a>

## UUVEditorMode::ModeTick

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 251 · prototype

```
void UUVEditorMode::ModeTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0183.md#sym-182688)

<a id="sym-182941"></a>

## UUVEditorMode::ActivateDefaultTool

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 256 · prototype

```
void UUVEditorMode::ActivateDefaultTool()
```

[Разбор связанной реализации](symbols-0183.md#sym-182652)

Комментарий исходника

```
We're changing visibility of this one to public here so that we can call it from the toolkit
when clicking accept/cancel buttons. We don't want to friend the toolkit because we don't want
it to later get (accidentally) more entangled with mode internals. At the same time, we're not
sure whether we want to make the UEdMode one public. So this is the minimal-impact tweak.
```

<a id="sym-182942"></a>

## UUVEditorMode::IsDefaultToolActive

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 259 · prototype

```
bool UUVEditorMode::IsDefaultToolActive()
```

[Разбор связанной реализации](symbols-0183.md#sym-182653)

Комментарий исходника

```
This is currently not part of the base class at all... Should it be?
```

<a id="sym-182943"></a>

## UUVEditorMode::PopulateUDIMsByAsset

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 278 · prototype

```
void UUVEditorMode::PopulateUDIMsByAsset(int32 AssetId,TArray<FUDIMSpecifier> & UDIMsOut) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182683)

<a id="sym-182944"></a>

## UUVEditorMode::FocusLivePreviewCameraOnSelection

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 280 · prototype

```
void UUVEditorMode::FocusLivePreviewCameraOnSelection()
```

[Разбор связанной реализации](symbols-0183.md#sym-182687)

<a id="sym-182945"></a>

## UUVEditorMode::InitializeModeContexts

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 286 · prototype

```
void UUVEditorMode::InitializeModeContexts()
```

[Разбор связанной реализации](symbols-0183.md#sym-182669)

<a id="sym-182946"></a>

## UUVEditorMode::InitializeTargets

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 287 · prototype

```
void UUVEditorMode::InitializeTargets()
```

[Разбор связанной реализации](symbols-0183.md#sym-182674)

<a id="sym-182947"></a>

## UUVEditorMode::RegisterTools

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 288 · prototype

```
void UUVEditorMode::RegisterTools()
```

[Разбор связанной реализации](symbols-0183.md#sym-182633)

<a id="sym-182948"></a>

## UUVEditorMode::RegisterActions

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 289 · prototype

```
void UUVEditorMode::RegisterActions()
```

[Разбор связанной реализации](symbols-0183.md#sym-182634)

<a id="sym-182949"></a>

## UUVEditorMode::SetSimulationWarning

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 290 · prototype

```
void UUVEditorMode::SetSimulationWarning(bool bEnabled)
```

[Разбор связанной реализации](symbols-0183.md#sym-182689)

<a id="sym-182950"></a>

## UUVEditorMode::CreateToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 293 · prototype

```
void UUVEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0183.md#sym-182640)

Комментарий исходника

```
UEdMode overrides
```

<a id="sym-182951"></a>

## UUVEditorMode::BindCommands

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 295 · prototype

```
void UUVEditorMode::BindCommands()
```

[Разбор связанной реализации](symbols-0183.md#sym-182654)

Комментарий исходника

```
Not sure whether we need these yet
```

<a id="sym-182952"></a>

## UUVEditorMode::OnToolStarted

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 296 · prototype

```
void UUVEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0183.md#sym-182641)

<a id="sym-182953"></a>

## UUVEditorMode::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 297 · prototype

```
void UUVEditorMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0183.md#sym-182642)

<a id="sym-182954"></a>

## UUVEditorMode::UpdateTriangleMaterialBasedOnBackground

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 300 · prototype

```
void UUVEditorMode::UpdateTriangleMaterialBasedOnBackground(bool IsBackgroundVisible)
```

[Разбор связанной реализации](symbols-0183.md#sym-182684)

<a id="sym-182955"></a>

## UUVEditorMode::UpdatePreviewMaterialBasedOnBackground

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 301 · prototype

```
void UUVEditorMode::UpdatePreviewMaterialBasedOnBackground()
```

[Разбор связанной реализации](symbols-0183.md#sym-182686)

<a id="sym-182956"></a>

## UUVEditorMode::UpdateTriangleMaterialBasedOnDisplaySettings

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 302 · prototype

```
void UUVEditorMode::UpdateTriangleMaterialBasedOnDisplaySettings()
```

[Разбор связанной реализации](symbols-0183.md#sym-182685)

<a id="sym-182957"></a>

## UUVEditorMode::UpdateActiveUDIMs

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 304 · prototype

```
void UUVEditorMode::UpdateActiveUDIMs()
```

[Разбор связанной реализации](symbols-0183.md#sym-182682)

<a id="sym-182958"></a>

## UUVEditorMode::SetDisplayedUVChannels

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorMode.h, строка 365 · prototype

```
void UUVEditorMode::SetDisplayedUVChannels(const TArray<int32> & LayerPerAsset,bool bEmitUndoTransaction)
```

[Разбор связанной реализации](symbols-0183.md#sym-182694)

Комментарий исходника

```
Used with the ToolAssetAndLayerAPI to process tool layer change requests
```

<a id="sym-182959"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeChannelProperties.h, строка 14 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-182960"></a>

## UUVEditorUVChannelProperties::GetAssetNames

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeChannelProperties.h, строка 33 · prototype

```
UE_API const TArray<FString> & UUVEditorUVChannelProperties::GetAssetNames()
```

[Разбор связанной реализации](symbols-0183.md#sym-182696)

<a id="sym-182961"></a>

## UUVEditorUVChannelProperties::GetUVChannelNames

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeChannelProperties.h, строка 39 · prototype

```
UE_API const TArray<FString> & UUVEditorUVChannelProperties::GetUVChannelNames()
```

[Разбор связанной реализации](symbols-0183.md#sym-182697)

<a id="sym-182962"></a>

## UUVEditorUVChannelProperties::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeChannelProperties.h, строка 49 · prototype

```
UE_API void UUVEditorUVChannelProperties::Initialize(TArray<TObjectPtr<UToolTarget>> & TargetObjects,TArray<TSharedPtr<UE::Geometry::FDynamicMesh3>> AppliedCanonicalMeshes,bool bInitializeSelection)
```

[Разбор связанной реализации](symbols-0183.md#sym-182695)

<a id="sym-182963"></a>

## UUVEditorUVChannelProperties::ValidateUVAssetSelection

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeChannelProperties.h, строка 59 · prototype

```
UE_API bool UUVEditorUVChannelProperties::ValidateUVAssetSelection(bool bUpdateIfInvalid)
```

[Разбор связанной реализации](symbols-0183.md#sym-182698)

Комментарий исходника

```
Verify that the UV asset selection is valid
@param bUpdateIfInvalid if selection is not valid, reset UVAsset to Asset0 or empty if no assets exist
@return true if selection in UVAsset is an entry in UVAssetNames.
```

<a id="sym-182964"></a>

## UUVEditorUVChannelProperties::ValidateUVChannelSelection

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeChannelProperties.h, строка 66 · prototype

```
UE_API bool UUVEditorUVChannelProperties::ValidateUVChannelSelection(bool bUpdateIfInvalid)
```

[Разбор связанной реализации](symbols-0183.md#sym-182699)

Комментарий исходника

```
Verify that the UV channel selection is valid
@param bUpdateIfInvalid if selection is not valid, UVChannel to UV0 or empty if no UV channels exist
@return true if selection in UVChannel is an entry in UVChannelNamesList.
```

<a id="sym-182965"></a>

## UUVEditorUVChannelProperties::GetSelectedAssetID

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeChannelProperties.h, строка 72 · prototype

```
UE_API int32 UUVEditorUVChannelProperties::GetSelectedAssetID()
```

[Разбор связанной реализации](symbols-0183.md#sym-182700)

Комментарий исходника

```
@return selected UV asset ID, or -1 if invalid selection
```

<a id="sym-182966"></a>

## UUVEditorUVChannelProperties::GetSelectedChannelIndex

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeChannelProperties.h, строка 78 · prototype

```
UE_API int32 UUVEditorUVChannelProperties::GetSelectedChannelIndex(bool bForceToZeroOnFailure=false)
```

[Разбор связанной реализации](symbols-0183.md#sym-182701)

Комментарий исходника

```
@param bForceToZeroOnFailure if true, then instead of returning -1 we return 0 so calling code can fallback to default UV paths
@return selected UV channel index, or -1 if invalid selection, or 0 if invalid selection and bool bForceToZeroOnFailure = true
```

<a id="sym-182967"></a>

## FUVEditorModeToolkit::FUVEditorModeToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 24 · prototype

```
FUVEditorModeToolkit::FUVEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0183.md#sym-182702)

<a id="sym-182968"></a>

## FUVEditorModeToolkit::~FUVEditorModeToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 25 · prototype

```
FUVEditorModeToolkit::~FUVEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0183.md#sym-182703)

<a id="sym-182969"></a>

## FUVEditorModeToolkit::InitializeAfterModeSetup

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 27 · prototype

```
void FUVEditorModeToolkit::InitializeAfterModeSetup()
```

[Разбор связанной реализации](symbols-0183.md#sym-182717)

<a id="sym-182970"></a>

## FUVEditorModeToolkit::CreateChannelMenu

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 30 · prototype

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateChannelMenu()
```

[Разбор связанной реализации](symbols-0183.md#sym-182720)

Комментарий исходника

```
Creates a menu where the displayed UV Channel can be changed for each asset
```

<a id="sym-182971"></a>

## FUVEditorModeToolkit::CreateBackgroundSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 33 · prototype

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateBackgroundSettingsWidget()
```

[Разбор связанной реализации](symbols-0183.md#sym-182725)

Комментарий исходника

```
Creates a widget where the background visualization can be changed.
```

<a id="sym-182972"></a>

## FUVEditorModeToolkit::CreateGridSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 36 · prototype

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateGridSettingsWidget()
```

[Разбор связанной реализации](symbols-0183.md#sym-182727)

Комментарий исходника

```
Creates a widget where the grid display can be changed.
```

<a id="sym-182973"></a>

## FUVEditorModeToolkit::CreateUnwrappedUXSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 39 · prototype

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateUnwrappedUXSettingsWidget()
```

[Разбор связанной реализации](symbols-0183.md#sym-182728)

Комментарий исходника

```
Creates a widget where the visualization in the 2d/unwrapped view can be changed.
```

<a id="sym-182974"></a>

## FUVEditorModeToolkit::CreateLivePreviewUXSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 42 · prototype

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateLivePreviewUXSettingsWidget()
```

[Разбор связанной реализации](symbols-0183.md#sym-182729)

Комментарий исходника

```
Creates a widget where the visualization properties in the 3d viewport can be changed.
```

<a id="sym-182975"></a>

## FUVEditorModeToolkit::CreateUDIMSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 45 · prototype

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateUDIMSettingsWidget()
```

[Разбор связанной реализации](symbols-0183.md#sym-182730)

Комментарий исходника

```
Creates a widget where the visible UDIMs can be changed.
```

<a id="sym-182976"></a>

## FUVEditorModeToolkit::GetToolDisplaySettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 48 · prototype

```
TSharedRef<SWidget> FUVEditorModeToolkit::GetToolDisplaySettingsWidget()
```

[Разбор связанной реализации](symbols-0183.md#sym-182731)

Комментарий исходника

```
Creates a widget where the active tool's display settings can be changed.
```

<a id="sym-182977"></a>

## FUVEditorModeToolkit::MakeGizmoNumericalUISubMenu

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 51 · prototype

```
void FUVEditorModeToolkit::MakeGizmoNumericalUISubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0183.md#sym-182732)

Комментарий исходника

```
Creates submenu for manipulating the gizmo numerical UI
```

<a id="sym-182978"></a>

## FUVEditorModeToolkit::CreateDistortionVisualsSettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 54 · prototype

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateDistortionVisualsSettingsWidget()
```

[Разбор связанной реализации](symbols-0183.md#sym-182726)

Комментарий исходника

```
Creates a widget where the distortion visualization settings can be changed.
```

<a id="sym-182979"></a>

## FUVEditorModeToolkit::EnableShowPIEWarning

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 57 · prototype

```
void FUVEditorModeToolkit::EnableShowPIEWarning(bool bEnable)
```

[Разбор связанной реализации](symbols-0183.md#sym-182748)

Комментарий исходника

```
Enables or diables the Play in Editor mode warning for the editor
```

<a id="sym-182980"></a>

## FUVEditorModeToolkit::Init

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 60 · prototype

```
void FUVEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0183.md#sym-182704)

Комментарий исходника

```
FModeToolkit
```

<a id="sym-182981"></a>

## FUVEditorModeToolkit::GetActiveToolDisplayName

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 61 · function

```
FText FUVEditorModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 61–61

```
61 Возвращает ActiveToolName
```

<a id="sym-182982"></a>

## FUVEditorModeToolkit::GetToolPaletteNames

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 63 · prototype

```
void FUVEditorModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182738)

Комментарий исходника

```
Returns the Mode specific tabs in the mode toolbar *
```

<a id="sym-182983"></a>

## FUVEditorModeToolkit::GetToolPaletteDisplayName

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 65 · prototype

```
FText FUVEditorModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182739)

Комментарий исходника

```
Returns human readable name for the specific palette tool category *
```

<a id="sym-182984"></a>

## FUVEditorModeToolkit::BuildToolPalette

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 67 · prototype

```
void FUVEditorModeToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0183.md#sym-182740)

Комментарий исходника

```
For a specific tool palette category, construct and fill ToolbarBuilder with the category's tools *
```

<a id="sym-182985"></a>

## FUVEditorModeToolkit::HasIntegratedToolPalettes

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 69 · function

```
bool FUVEditorModeToolkit::HasIntegratedToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-182986"></a>

## FUVEditorModeToolkit::HasExclusiveToolPalettes

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 70 · function

```
bool FUVEditorModeToolkit::HasExclusiveToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-182987"></a>

## FUVEditorModeToolkit::GetToolkitFName

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 73 · prototype

```
FName FUVEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182718)

Комментарий исходника

```
IToolkit
```

<a id="sym-182988"></a>

## FUVEditorModeToolkit::GetBaseToolkitName

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 74 · prototype

```
FText FUVEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182719)

<a id="sym-182989"></a>

## FUVEditorModeToolkit::GetInlineContent

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 75 · function

```
TSharedPtr<class SWidget> FUVEditorModeToolkit::GetInlineContent() const
```

AST · строки 75–75

```
75 Возвращает ToolkitWidget
```

<a id="sym-182990"></a>

## FUVEditorModeToolkit::PostNotification

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 78 · prototype

```
void FUVEditorModeToolkit::PostNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0183.md#sym-182741)

Комментарий исходника

```
set/clear notification message area
```

<a id="sym-182991"></a>

## FUVEditorModeToolkit::ClearNotification

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 79 · prototype

```
void FUVEditorModeToolkit::ClearNotification()
```

[Разбор связанной реализации](symbols-0183.md#sym-182742)

<a id="sym-182992"></a>

## FUVEditorModeToolkit::PostWarning

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 82 · prototype

```
void FUVEditorModeToolkit::PostWarning(const FText & Message)
```

[Разбор связанной реализации](symbols-0183.md#sym-182743)

Комментарий исходника

```
set/clear warning message area
```

<a id="sym-182993"></a>

## FUVEditorModeToolkit::ClearWarning

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 83 · prototype

```
void FUVEditorModeToolkit::ClearWarning()
```

[Разбор связанной реализации](symbols-0183.md#sym-182744)

<a id="sym-182994"></a>

## FUVEditorModeToolkit::PostModeWarning

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 86 · prototype

```
void FUVEditorModeToolkit::PostModeWarning(const FText & Message)
```

[Разбор связанной реализации](symbols-0183.md#sym-182745)

Комментарий исходника

```
set/clear mode-level warning message area. These messages don't get cleared on tool shutdown.
```

<a id="sym-182995"></a>

## FUVEditorModeToolkit::ClearModeWarning

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 87 · prototype

```
void FUVEditorModeToolkit::ClearModeWarning()
```

[Разбор связанной реализации](symbols-0183.md#sym-182746)

<a id="sym-182996"></a>

## FUVEditorModeToolkit::CreateDisplaySettingsWidget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 92 · prototype

```
TSharedRef<SWidget> FUVEditorModeToolkit::CreateDisplaySettingsWidget(UObject * SettingsObject) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182733)

<a id="sym-182997"></a>

## FUVEditorModeToolkit::UpdatePIEWarnings

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 93 · prototype

```
void FUVEditorModeToolkit::UpdatePIEWarnings()
```

[Разбор связанной реализации](symbols-0183.md#sym-182747)

<a id="sym-182998"></a>

## FUVEditorModeToolkit::OnToolStarted

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 96 · prototype

```
void FUVEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0183.md#sym-182736)

Комментарий исходника

```
FModeToolkit
```

<a id="sym-182999"></a>

## FUVEditorModeToolkit::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 97 · prototype

```
void FUVEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0183.md#sym-182737)

<a id="sym-183000"></a>

## FUVEditorModeToolkit::UpdateActiveToolProperties

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 129 · prototype

```
void FUVEditorModeToolkit::UpdateActiveToolProperties()
```

[Разбор связанной реализации](symbols-0183.md#sym-182734)

