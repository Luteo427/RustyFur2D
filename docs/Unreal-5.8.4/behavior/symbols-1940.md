# Записи 1939001–1940000

[По модулям](README.md) · [Предыдущий том](symbols-1939.md) · [Следующий том](symbols-1941.md)

<a id="sym-1939001"></a>

## STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 151 · prototype

```
STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR(ISteamHTTP *,SteamGameServerHTTP,STEAMHTTP_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1842)

<a id="sym-1939002"></a>

## ISteamInput::Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 813 · prototype

```
bool ISteamInput::Init(bool bExplicitlyCallRunFrame)
```

Явное объявление · строки 813–813

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939003"></a>

## ISteamInput::Shutdown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 814 · prototype

```
bool ISteamInput::Shutdown()
```

Явное объявление · строки 814–814

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939004"></a>

## ISteamInput::SetInputActionManifestFilePath

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 819 · prototype

```
bool ISteamInput::SetInputActionManifestFilePath(const char * pchInputActionManifestAbsolutePath)
```

Явное объявление · строки 819–819

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939005"></a>

## ISteamInput::RunFrame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 826 · prototype

```
void ISteamInput::RunFrame(bool bReservedValue=true)
```

Явное объявление · строки 826–826

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939006"></a>

## ISteamInput::BWaitForData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 831 · prototype

```
bool ISteamInput::BWaitForData(bool bWaitForever,uint32 unTimeout)
```

Явное объявление · строки 831–831

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939007"></a>

## ISteamInput::BNewDataAvailable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 836 · prototype

```
bool ISteamInput::BNewDataAvailable()
```

Явное объявление · строки 836–836

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939008"></a>

## ISteamInput::GetConnectedControllers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 842 · prototype

```
int ISteamInput::GetConnectedControllers(STEAM_OUT_ARRAY_COUNT (STEAM_INPUT_MAX_COUNT,Receives list of connected controllers)InputHandle_t * handlesOut)
```

Явное объявление · строки 842–842

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939009"></a>

## ISteamInput::STEAM_CALL_BACK

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 850 · prototype

```
ISteamInput::STEAM_CALL_BACK(SteamInputConfigurationLoaded_t)
```

[Одноимённые определения макроса](macros.md#macro-1840)

Комментарий исходника

```
Controller configuration loaded - these callbacks will always fire if you have
a handler. Note: this is called within either SteamInput()->RunFrame or by SteamAPI_RunCallbacks
```

<a id="sym-1939010"></a>

## ISteamInput::STEAM_CALL_BACK

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 863 · prototype

```
SteamInputDeviceConnected_t ISteamInput::STEAM_CALL_BACK(SteamInputDeviceDisconnected_t)
```

[Одноимённые определения макроса](macros.md#macro-1840)

Комментарий исходника

```
Controller Disconnected - provides info about a single disconnected controller
Note: this is called within either SteamInput()->RunFrame or by SteamAPI_RunCallbacks
```

<a id="sym-1939011"></a>

## ISteamInput::GetActionSetHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 881 · prototype

```
InputActionSetHandle_t ISteamInput::GetActionSetHandle(const char * pszActionSetName)
```

Явное объявление · строки 881–881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939012"></a>

## ISteamInput::ActivateActionSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 886 · prototype

```
void ISteamInput::ActivateActionSet(InputHandle_t inputHandle,InputActionSetHandle_t actionSetHandle)
```

Явное объявление · строки 886–886

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939013"></a>

## ISteamInput::GetCurrentActionSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 887 · prototype

```
InputActionSetHandle_t ISteamInput::GetCurrentActionSet(InputHandle_t inputHandle)
```

Явное объявление · строки 887–887

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939014"></a>

## ISteamInput::ActivateActionSetLayer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 890 · prototype

```
void ISteamInput::ActivateActionSetLayer(InputHandle_t inputHandle,InputActionSetHandle_t actionSetLayerHandle)
```

Явное объявление · строки 890–890

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939015"></a>

## ISteamInput::DeactivateActionSetLayer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 891 · prototype

```
void ISteamInput::DeactivateActionSetLayer(InputHandle_t inputHandle,InputActionSetHandle_t actionSetLayerHandle)
```

Явное объявление · строки 891–891

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939016"></a>

## ISteamInput::DeactivateAllActionSetLayers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 892 · prototype

```
void ISteamInput::DeactivateAllActionSetLayers(InputHandle_t inputHandle)
```

Явное объявление · строки 892–892

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939017"></a>

## ISteamInput::GetActiveActionSetLayers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 897 · prototype

```
int ISteamInput::GetActiveActionSetLayers(InputHandle_t inputHandle,STEAM_OUT_ARRAY_COUNT (STEAM_INPUT_MAX_ACTIVE_LAYERS,Receives list of active layers)InputActionSetHandle_t * handlesOut)
```

Явное объявление · строки 897–897

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939018"></a>

## ISteamInput::GetDigitalActionHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 904 · prototype

```
InputDigitalActionHandle_t ISteamInput::GetDigitalActionHandle(const char * pszActionName)
```

Явное объявление · строки 904–904

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939019"></a>

## ISteamInput::GetDigitalActionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 907 · prototype

```
InputDigitalActionData_t ISteamInput::GetDigitalActionData(InputHandle_t inputHandle,InputDigitalActionHandle_t digitalActionHandle)
```

Явное объявление · строки 907–907

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939020"></a>

## ISteamInput::GetDigitalActionOrigins

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 912 · prototype

```
int ISteamInput::GetDigitalActionOrigins(InputHandle_t inputHandle,InputActionSetHandle_t actionSetHandle,InputDigitalActionHandle_t digitalActionHandle,STEAM_OUT_ARRAY_COUNT (STEAM_INPUT_MAX_ORIGINS,Receives list of action origins)EInputActionOrigin * originsOut)
```

Явное объявление · строки 912–912

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939021"></a>

## ISteamInput::GetStringForDigitalActionName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 915 · prototype

```
const char * ISteamInput::GetStringForDigitalActionName(InputDigitalActionHandle_t eActionHandle)
```

Явное объявление · строки 915–915

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939022"></a>

## ISteamInput::GetAnalogActionHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 918 · prototype

```
InputAnalogActionHandle_t ISteamInput::GetAnalogActionHandle(const char * pszActionName)
```

Явное объявление · строки 918–918

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939023"></a>

## ISteamInput::GetAnalogActionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 921 · prototype

```
InputAnalogActionData_t ISteamInput::GetAnalogActionData(InputHandle_t inputHandle,InputAnalogActionHandle_t analogActionHandle)
```

Явное объявление · строки 921–921

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939024"></a>

## ISteamInput::GetAnalogActionOrigins

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 926 · prototype

```
int ISteamInput::GetAnalogActionOrigins(InputHandle_t inputHandle,InputActionSetHandle_t actionSetHandle,InputAnalogActionHandle_t analogActionHandle,STEAM_OUT_ARRAY_COUNT (STEAM_INPUT_MAX_ORIGINS,Receives list of action origins)EInputActionOrigin * originsOut)
```

Явное объявление · строки 926–926

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939025"></a>

## ISteamInput::GetGlyphPNGForActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 929 · prototype

```
const char * ISteamInput::GetGlyphPNGForActionOrigin(EInputActionOrigin eOrigin,ESteamInputGlyphSize eSize,uint32 unFlags)
```

Явное объявление · строки 929–929

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939026"></a>

## ISteamInput::GetGlyphSVGForActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 932 · prototype

```
const char * ISteamInput::GetGlyphSVGForActionOrigin(EInputActionOrigin eOrigin,uint32 unFlags)
```

Явное объявление · строки 932–932

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939027"></a>

## ISteamInput::GetGlyphForActionOrigin_Legacy

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 935 · prototype

```
const char * ISteamInput::GetGlyphForActionOrigin_Legacy(EInputActionOrigin eOrigin)
```

Явное объявление · строки 935–935

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939028"></a>

## ISteamInput::GetStringForActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 938 · prototype

```
const char * ISteamInput::GetStringForActionOrigin(EInputActionOrigin eOrigin)
```

Явное объявление · строки 938–938

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939029"></a>

## ISteamInput::GetStringForAnalogActionName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 941 · prototype

```
const char * ISteamInput::GetStringForAnalogActionName(InputAnalogActionHandle_t eActionHandle)
```

Явное объявление · строки 941–941

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939030"></a>

## ISteamInput::StopAnalogActionMomentum

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 944 · prototype

```
void ISteamInput::StopAnalogActionMomentum(InputHandle_t inputHandle,InputAnalogActionHandle_t eAction)
```

Явное объявление · строки 944–944

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939031"></a>

## ISteamInput::GetMotionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 947 · prototype

```
InputMotionData_t ISteamInput::GetMotionData(InputHandle_t inputHandle)
```

Явное объявление · строки 947–947

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939032"></a>

## ISteamInput::TriggerVibration

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 954 · prototype

```
void ISteamInput::TriggerVibration(InputHandle_t inputHandle,unsigned short usLeftSpeed,unsigned short usRightSpeed)
```

Явное объявление · строки 954–954

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939033"></a>

## ISteamInput::TriggerVibrationExtended

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 957 · prototype

```
void ISteamInput::TriggerVibrationExtended(InputHandle_t inputHandle,unsigned short usLeftSpeed,unsigned short usRightSpeed,unsigned short usLeftTriggerSpeed,unsigned short usRightTriggerSpeed)
```

Явное объявление · строки 957–957

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939034"></a>

## ISteamInput::TriggerSimpleHapticEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 960 · prototype

```
void ISteamInput::TriggerSimpleHapticEvent(InputHandle_t inputHandle,EControllerHapticLocation eHapticLocation,uint8 nIntensity,char nGainDB,uint8 nOtherIntensity,char nOtherGainDB)
```

Явное объявление · строки 960–960

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939035"></a>

## ISteamInput::SetLEDColor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 964 · prototype

```
void ISteamInput::SetLEDColor(InputHandle_t inputHandle,uint8 nColorR,uint8 nColorG,uint8 nColorB,unsigned int nFlags)
```

Явное объявление · строки 964–964

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939036"></a>

## ISteamInput::Legacy_TriggerHapticPulse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 968 · prototype

```
void ISteamInput::Legacy_TriggerHapticPulse(InputHandle_t inputHandle,ESteamControllerPad eTargetPad,unsigned short usDurationMicroSec)
```

Явное объявление · строки 968–968

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939037"></a>

## ISteamInput::Legacy_TriggerRepeatedHapticPulse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 972 · prototype

```
void ISteamInput::Legacy_TriggerRepeatedHapticPulse(InputHandle_t inputHandle,ESteamControllerPad eTargetPad,unsigned short usDurationMicroSec,unsigned short usOffMicroSec,unsigned short unRepeat,unsigned int nFlags)
```

Явное объявление · строки 972–972

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939038"></a>

## ISteamInput::ShowBindingPanel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 980 · prototype

```
bool ISteamInput::ShowBindingPanel(InputHandle_t inputHandle)
```

Явное объявление · строки 980–980

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939039"></a>

## ISteamInput::GetInputTypeForHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 984 · prototype

```
ESteamInputType ISteamInput::GetInputTypeForHandle(InputHandle_t inputHandle)
```

Явное объявление · строки 984–984

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939040"></a>

## ISteamInput::GetControllerForGamepadIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 988 · prototype

```
InputHandle_t ISteamInput::GetControllerForGamepadIndex(int nIndex)
```

Явное объявление · строки 988–988

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939041"></a>

## ISteamInput::GetGamepadIndexForController

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 991 · prototype

```
int ISteamInput::GetGamepadIndexForController(InputHandle_t ulinputHandle)
```

Явное объявление · строки 991–991

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939042"></a>

## ISteamInput::GetStringForXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 994 · prototype

```
const char * ISteamInput::GetStringForXboxOrigin(EXboxOrigin eOrigin)
```

Явное объявление · строки 994–994

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939043"></a>

## ISteamInput::GetGlyphForXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 997 · prototype

```
const char * ISteamInput::GetGlyphForXboxOrigin(EXboxOrigin eOrigin)
```

Явное объявление · строки 997–997

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939044"></a>

## ISteamInput::GetActionOriginFromXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 1001 · prototype

```
EInputActionOrigin ISteamInput::GetActionOriginFromXboxOrigin(InputHandle_t inputHandle,EXboxOrigin eOrigin)
```

Явное объявление · строки 1001–1001

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939045"></a>

## ISteamInput::TranslateActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 1006 · prototype

```
EInputActionOrigin ISteamInput::TranslateActionOrigin(ESteamInputType eDestinationInputType,EInputActionOrigin eSourceOrigin)
```

Явное объявление · строки 1006–1006

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939046"></a>

## ISteamInput::GetDeviceBindingRevision

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 1009 · prototype

```
bool ISteamInput::GetDeviceBindingRevision(InputHandle_t inputHandle,int * pMajor,int * pMinor)
```

Явное объявление · строки 1009–1009

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939047"></a>

## ISteamInput::GetRemotePlaySessionID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 1013 · prototype

```
uint32 ISteamInput::GetRemotePlaySessionID(InputHandle_t inputHandle)
```

Явное объявление · строки 1013–1013

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939048"></a>

## ISteamInput::GetSessionInputConfigurationSettings

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 1017 · prototype

```
uint16 ISteamInput::GetSessionInputConfigurationSettings()
```

Явное объявление · строки 1017–1017

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939049"></a>

## ISteamInput::SetDualSenseTriggerEffect

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 1020 · prototype

```
void ISteamInput::SetDualSenseTriggerEffect(InputHandle_t inputHandle,const ScePadTriggerEffectParam * pParam)
```

Явное объявление · строки 1020–1020

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939050"></a>

## SteamInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 1026 · prototype

```
ISteamInput * SteamInput()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939051"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminput.h, строка 1027 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamInput *,SteamInput,STEAMINPUT_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939052"></a>

## ISteamInventory::GetResultStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 89 · prototype

```
EResult ISteamInventory::GetResultStatus(SteamInventoryResult_t resultHandle)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939053"></a>

## ISteamInventory::GetResultItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 93 · prototype

```
bool ISteamInventory::GetResultItems(SteamInventoryResult_t resultHandle,STEAM_OUT_ARRAY_COUNT (punOutItemsArraySize,Output array)SteamItemDetails_t * pOutItemsArray,uint32 * punOutItemsArraySize)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939054"></a>

## ISteamInventory::GetResultItemProperty

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 109 · prototype

```
bool ISteamInventory::GetResultItemProperty(SteamInventoryResult_t resultHandle,uint32 unItemIndex,const char * pchPropertyName,STEAM_OUT_STRING_COUNT (punValueBufferSizeOut)char * pchValueBuffer,uint32 * punValueBufferSizeOut)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939055"></a>

## ISteamInventory::GetResultTimestamp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 116 · prototype

```
uint32 ISteamInventory::GetResultTimestamp(SteamInventoryResult_t resultHandle)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939056"></a>

## ISteamInventory::CheckResultSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 121 · prototype

```
bool ISteamInventory::CheckResultSteamID(SteamInventoryResult_t resultHandle,CSteamID steamIDExpected)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939057"></a>

## ISteamInventory::DestroyResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 124 · prototype

```
void ISteamInventory::DestroyResult(SteamInventoryResult_t resultHandle)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939058"></a>

## ISteamInventory::GetAllItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 137 · prototype

```
bool ISteamInventory::GetAllItems(SteamInventoryResult_t * pResultHandle)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939059"></a>

## ISteamInventory::GetItemsByID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 147 · prototype

```
bool ISteamInventory::GetItemsByID(SteamInventoryResult_t * pResultHandle,STEAM_ARRAY_COUNT (unCountInstanceIDs)const SteamItemInstanceID_t * pInstanceIDs,uint32 unCountInstanceIDs)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939060"></a>

## ISteamInventory::SerializeResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 165 · prototype

```
bool ISteamInventory::SerializeResult(SteamInventoryResult_t resultHandle,STEAM_OUT_BUFFER_COUNT (punOutBufferSize)void * pOutBuffer,uint32 * punOutBufferSize)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939061"></a>

## ISteamInventory::DeserializeResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 183 · prototype

```
bool ISteamInventory::DeserializeResult(SteamInventoryResult_t * pOutResultHandle,STEAM_BUFFER_COUNT (punOutBufferSize)const void * pBuffer,uint32 unBufferSize,bool bRESERVED_MUST_BE_FALSE=false)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939062"></a>

## ISteamInventory::GenerateItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 195 · prototype

```
bool ISteamInventory::GenerateItems(SteamInventoryResult_t * pResultHandle,STEAM_ARRAY_COUNT (unArrayLength)const SteamItemDef_t * pArrayItemDefs,STEAM_ARRAY_COUNT (unArrayLength)const uint32 * punArrayQuantity,uint32 unArrayLength)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939063"></a>

## ISteamInventory::GrantPromoItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 201 · prototype

```
bool ISteamInventory::GrantPromoItems(SteamInventoryResult_t * pResultHandle)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939064"></a>

## ISteamInventory::AddPromoItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 207 · prototype

```
bool ISteamInventory::AddPromoItem(SteamInventoryResult_t * pResultHandle,SteamItemDef_t itemDef)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939065"></a>

## ISteamInventory::AddPromoItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 208 · prototype

```
bool ISteamInventory::AddPromoItems(SteamInventoryResult_t * pResultHandle,STEAM_ARRAY_COUNT (unArrayLength)const SteamItemDef_t * pArrayItemDefs,uint32 unArrayLength)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939066"></a>

## ISteamInventory::ConsumeItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 213 · prototype

```
bool ISteamInventory::ConsumeItem(SteamInventoryResult_t * pResultHandle,SteamItemInstanceID_t itemConsume,uint32 unQuantity)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939067"></a>

## ISteamInventory::ExchangeItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 223 · prototype

```
bool ISteamInventory::ExchangeItems(SteamInventoryResult_t * pResultHandle,STEAM_ARRAY_COUNT (unArrayGenerateLength)const SteamItemDef_t * pArrayGenerate,STEAM_ARRAY_COUNT (unArrayGenerateLength)const uint32 * punArrayGenerateQuantity,uint32 unArrayGenerateLength,STEAM_ARRAY_COUNT (unArrayDestroyLength)const SteamItemInstanceID_t * pArrayDestroy,STEAM_ARRAY_COUNT (unArrayDestroyLength)const uint32 * punArrayDestroyQuantity,uint32 unArrayDestroyLength)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939068"></a>

## ISteamInventory::TransferItemQuantity

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 232 · prototype

```
bool ISteamInventory::TransferItemQuantity(SteamInventoryResult_t * pResultHandle,SteamItemInstanceID_t itemIdSource,uint32 unQuantity,SteamItemInstanceID_t itemIdDest)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939069"></a>

## ISteamInventory::SendItemDropHeartbeat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 239 · prototype

```
void ISteamInventory::SendItemDropHeartbeat()
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939070"></a>

## ISteamInventory::TriggerItemDrop

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 250 · prototype

```
bool ISteamInventory::TriggerItemDrop(SteamInventoryResult_t * pResultHandle,SteamItemDef_t dropListDefinition)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939071"></a>

## ISteamInventory::TradeItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 254 · prototype

```
bool ISteamInventory::TradeItems(SteamInventoryResult_t * pResultHandle,CSteamID steamIDTradePartner,STEAM_ARRAY_COUNT (nArrayGiveLength)const SteamItemInstanceID_t * pArrayGive,STEAM_ARRAY_COUNT (nArrayGiveLength)const uint32 * pArrayGiveQuantity,uint32 nArrayGiveLength,STEAM_ARRAY_COUNT (nArrayGetLength)const SteamItemInstanceID_t * pArrayGet,STEAM_ARRAY_COUNT (nArrayGetLength)const uint32 * pArrayGetQuantity,uint32 nArrayGetLength)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939072"></a>

## ISteamInventory::LoadItemDefinitions

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 273 · prototype

```
bool ISteamInventory::LoadItemDefinitions()
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939073"></a>

## ISteamInventory::GetItemDefinitionIDs

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 280 · prototype

```
bool ISteamInventory::GetItemDefinitionIDs(STEAM_OUT_ARRAY_COUNT (punItemDefIDsArraySize,List of item definition IDs)SteamItemDef_t * pItemDefIDs,STEAM_DESC (Size of array is passed in and actual size used is returned in this param)uint32 * punItemDefIDsArraySize)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939074"></a>

## ISteamInventory::GetItemDefinitionProperty

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 293 · prototype

```
bool ISteamInventory::GetItemDefinitionProperty(SteamItemDef_t iDefinition,const char * pchPropertyName,STEAM_OUT_STRING_COUNT (punValueBufferSizeOut)char * pchValueBuffer,uint32 * punValueBufferSizeOut)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939075"></a>

## ISteamInventory::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 299 · prototype

```
ISteamInventory::STEAM_CALL_RESULT(SteamInventoryEligiblePromoItemDefIDs_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Request the list of "eligible" promo items that can be manually granted to the given
user.  These are promo items of type "manual" that won't be granted automatically.
An example usage of this is an item that becomes available every week.
```

<a id="sym-1939076"></a>

## ISteamInventory::GetEligiblePromoItemDefinitionIDs

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 305 · prototype

```
bool ISteamInventory::GetEligiblePromoItemDefinitionIDs(CSteamID steamID,STEAM_OUT_ARRAY_COUNT (punItemDefIDsArraySize,List of item definition IDs)SteamItemDef_t * pItemDefIDs,STEAM_DESC (Size of array is passed in and actual size used is returned in this param)uint32 * punItemDefIDsArraySize)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939077"></a>

## ISteamInventory::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 315 · prototype

```
ISteamInventory::STEAM_CALL_RESULT(SteamInventoryStartPurchaseResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Starts the purchase process for the given item definitions.  The callback SteamInventoryStartPurchaseResult_t
will be posted if Steam was able to initialize the transaction.

Once the purchase has been authorized and completed by the user, the callback SteamInventoryResultReady_t
will be posted.
```

<a id="sym-1939078"></a>

## ISteamInventory::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 319 · prototype

```
ISteamInventory::STEAM_CALL_RESULT(SteamInventoryRequestPricesResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Request current prices for all applicable item definitions
```

<a id="sym-1939079"></a>

## ISteamInventory::GetNumItemsWithPrices

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 323 · prototype

```
uint32 ISteamInventory::GetNumItemsWithPrices()
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939080"></a>

## ISteamInventory::GetItemsWithPrices

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 327 · prototype

```
bool ISteamInventory::GetItemsWithPrices(STEAM_ARRAY_COUNT (unArrayLength)STEAM_OUT_ARRAY_COUNT (pArrayItemDefs,Items with prices)SteamItemDef_t * pArrayItemDefs,STEAM_ARRAY_COUNT (unArrayLength)STEAM_OUT_ARRAY_COUNT (pPrices,List of prices for the given item defs)uint64 * pCurrentPrices,STEAM_ARRAY_COUNT (unArrayLength)STEAM_OUT_ARRAY_COUNT (pPrices,List of prices for the given item defs)uint64 * pBasePrices,uint32 unArrayLength)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939081"></a>

## ISteamInventory::GetItemPrice

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 334 · prototype

```
bool ISteamInventory::GetItemPrice(SteamItemDef_t iDefinition,uint64 * pCurrentPrice,uint64 * pBasePrice)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939082"></a>

## ISteamInventory::StartUpdateProperties

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 337 · prototype

```
SteamInventoryUpdateHandle_t ISteamInventory::StartUpdateProperties()
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939083"></a>

## ISteamInventory::RemoveProperty

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 339 · prototype

```
bool ISteamInventory::RemoveProperty(SteamInventoryUpdateHandle_t handle,SteamItemInstanceID_t nItemID,const char * pchPropertyName)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939084"></a>

## ISteamInventory::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 342 · prototype

```
ISteamInventory::STEAM_FLAT_NAME(SetPropertyString)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939085"></a>

## ISteamInventory::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 345 · prototype

```
ISteamInventory::STEAM_FLAT_NAME(SetPropertyBool)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939086"></a>

## ISteamInventory::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 348 · prototype

```
ISteamInventory::STEAM_FLAT_NAME(SetPropertyInt64)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939087"></a>

## ISteamInventory::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 351 · prototype

```
ISteamInventory::STEAM_FLAT_NAME(SetPropertyFloat)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939088"></a>

## ISteamInventory::SubmitUpdateProperties

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 355 · prototype

```
bool ISteamInventory::SubmitUpdateProperties(SteamInventoryUpdateHandle_t handle,SteamInventoryResult_t * pResultHandle)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939089"></a>

## ISteamInventory::InspectItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 357 · prototype

```
bool ISteamInventory::InspectItem(SteamInventoryResult_t * pResultHandle,const char * pchItemToken)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939090"></a>

## SteamInventory

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 363 · prototype

```
ISteamInventory * SteamInventory()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939091"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 364 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamInventory *,SteamInventory,STEAMINVENTORY_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939092"></a>

## SteamGameServerInventory

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 367 · prototype

```
ISteamInventory * SteamGameServerInventory()
```

Комментарий исходника

```
Global accessor for the gameserver client
```

<a id="sym-1939093"></a>

## STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteaminventory.h, строка 368 · prototype

```
STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR(ISteamInventory *,SteamGameServerInventory,STEAMINVENTORY_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1842)

<a id="sym-1939094"></a>

## ISteamMatchmaking::GetFavoriteGameCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 64 · prototype

```
int ISteamMatchmaking::GetFavoriteGameCount()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939095"></a>

## ISteamMatchmaking::GetFavoriteGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 71 · prototype

```
bool ISteamMatchmaking::GetFavoriteGame(int iGame,AppId_t * pnAppID,uint32 * pnIP,uint16 * pnConnPort,uint16 * pnQueryPort,uint32 * punFlags,uint32 * pRTime32LastPlayedOnServer)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939096"></a>

## ISteamMatchmaking::AddFavoriteGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 74 · prototype

```
int ISteamMatchmaking::AddFavoriteGame(AppId_t nAppID,uint32 nIP,uint16 nConnPort,uint16 nQueryPort,uint32 unFlags,uint32 rTime32LastPlayedOnServer)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939097"></a>

## ISteamMatchmaking::RemoveFavoriteGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 77 · prototype

```
bool ISteamMatchmaking::RemoveFavoriteGame(AppId_t nAppID,uint32 nIP,uint16 nConnPort,uint16 nQueryPort,uint32 unFlags)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939098"></a>

## ISteamMatchmaking::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 106 · prototype

```
ISteamMatchmaking::STEAM_CALL_RESULT(LobbyMatchList_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939099"></a>

## ISteamMatchmaking::AddRequestLobbyListStringFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 111 · prototype

```
void ISteamMatchmaking::AddRequestLobbyListStringFilter(const char * pchKeyToMatch,const char * pchValueToMatch,ELobbyComparison eComparisonType)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939100"></a>

## ISteamMatchmaking::AddRequestLobbyListNumericalFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 113 · prototype

```
void ISteamMatchmaking::AddRequestLobbyListNumericalFilter(const char * pchKeyToMatch,int nValueToMatch,ELobbyComparison eComparisonType)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939101"></a>

## ISteamMatchmaking::AddRequestLobbyListNearValueFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 115 · prototype

```
void ISteamMatchmaking::AddRequestLobbyListNearValueFilter(const char * pchKeyToMatch,int nValueToBeCloseTo)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939102"></a>

## ISteamMatchmaking::AddRequestLobbyListFilterSlotsAvailable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 117 · prototype

```
void ISteamMatchmaking::AddRequestLobbyListFilterSlotsAvailable(int nSlotsAvailable)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939103"></a>

## ISteamMatchmaking::AddRequestLobbyListDistanceFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 119 · prototype

```
void ISteamMatchmaking::AddRequestLobbyListDistanceFilter(ELobbyDistanceFilter eLobbyDistanceFilter)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939104"></a>

## ISteamMatchmaking::AddRequestLobbyListResultCountFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 121 · prototype

```
void ISteamMatchmaking::AddRequestLobbyListResultCountFilter(int cMaxResults)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939105"></a>

## ISteamMatchmaking::AddRequestLobbyListCompatibleMembersFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 123 · prototype

```
void ISteamMatchmaking::AddRequestLobbyListCompatibleMembersFilter(CSteamID steamIDLobby)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939106"></a>

## ISteamMatchmaking::GetLobbyByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 129 · prototype

```
CSteamID ISteamMatchmaking::GetLobbyByIndex(int iLobby)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939107"></a>

## ISteamMatchmaking::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 137 · prototype

```
ISteamMatchmaking::STEAM_CALL_RESULT(LobbyCreated_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Create a lobby on the Steam servers.
If private, then the lobby will not be returned by any RequestLobbyList() call; the CSteamID
of the lobby will need to be communicated via game channels or via InviteUserToLobby()
this is an asynchronous request
results will be returned by LobbyCreated_t callback and call result; lobby is joined & ready to use at this point
a LobbyEnter_t callback will also be received (since the local user is joining their own lobby)
```

<a id="sym-1939108"></a>

## ISteamMatchmaking::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 144 · prototype

```
ISteamMatchmaking::STEAM_CALL_RESULT(LobbyEnter_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Joins an existing lobby
this is an asynchronous request
results will be returned by LobbyEnter_t callback & call result, check m_EChatRoomEnterResponse to see if was successful
lobby metadata is available to use immediately on this call completing
```

<a id="sym-1939109"></a>

## ISteamMatchmaking::LeaveLobby

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 149 · prototype

```
void ISteamMatchmaking::LeaveLobby(CSteamID steamIDLobby)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939110"></a>

## ISteamMatchmaking::InviteUserToLobby

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 157 · prototype

```
bool ISteamMatchmaking::InviteUserToLobby(CSteamID steamIDLobby,CSteamID steamIDInvitee)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939111"></a>

## ISteamMatchmaking::GetNumLobbyMembers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 165 · prototype

```
int ISteamMatchmaking::GetNumLobbyMembers(CSteamID steamIDLobby)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939112"></a>

## ISteamMatchmaking::GetLobbyMemberByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 169 · prototype

```
CSteamID ISteamMatchmaking::GetLobbyMemberByIndex(CSteamID steamIDLobby,int iMember)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939113"></a>

## ISteamMatchmaking::GetLobbyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 174 · prototype

```
const char * ISteamMatchmaking::GetLobbyData(CSteamID steamIDLobby,const char * pchKey)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939114"></a>

## ISteamMatchmaking::SetLobbyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 180 · prototype

```
bool ISteamMatchmaking::SetLobbyData(CSteamID steamIDLobby,const char * pchKey,const char * pchValue)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939115"></a>

## ISteamMatchmaking::GetLobbyDataCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 183 · prototype

```
int ISteamMatchmaking::GetLobbyDataCount(CSteamID steamIDLobby)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939116"></a>

## ISteamMatchmaking::GetLobbyDataByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 186 · prototype

```
bool ISteamMatchmaking::GetLobbyDataByIndex(CSteamID steamIDLobby,int iLobbyData,char * pchKey,int cchKeyBufferSize,char * pchValue,int cchValueBufferSize)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939117"></a>

## ISteamMatchmaking::DeleteLobbyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 189 · prototype

```
bool ISteamMatchmaking::DeleteLobbyData(CSteamID steamIDLobby,const char * pchKey)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939118"></a>

## ISteamMatchmaking::GetLobbyMemberData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 192 · prototype

```
const char * ISteamMatchmaking::GetLobbyMemberData(CSteamID steamIDLobby,CSteamID steamIDUser,const char * pchKey)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939119"></a>

## ISteamMatchmaking::SetLobbyMemberData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 194 · prototype

```
void ISteamMatchmaking::SetLobbyMemberData(CSteamID steamIDLobby,const char * pchKey,const char * pchValue)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939120"></a>

## ISteamMatchmaking::SendLobbyChatMsg

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 201 · prototype

```
bool ISteamMatchmaking::SendLobbyChatMsg(CSteamID steamIDLobby,const void * pvMsgBody,int cubMsgBody)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939121"></a>

## ISteamMatchmaking::GetLobbyChatEntry

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 207 · prototype

```
int ISteamMatchmaking::GetLobbyChatEntry(CSteamID steamIDLobby,int iChatID,STEAM_OUT_STRUCT ()CSteamID * pSteamIDUser,void * pvData,int cubData,EChatEntryType * peChatEntryType)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939122"></a>

## ISteamMatchmaking::RequestLobbyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 216 · prototype

```
bool ISteamMatchmaking::RequestLobbyData(CSteamID steamIDLobby)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939123"></a>

## ISteamMatchmaking::SetLobbyGameServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 221 · prototype

```
void ISteamMatchmaking::SetLobbyGameServer(CSteamID steamIDLobby,uint32 unGameServerIP,uint16 unGameServerPort,CSteamID steamIDGameServer)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939124"></a>

## ISteamMatchmaking::GetLobbyGameServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 223 · prototype

```
bool ISteamMatchmaking::GetLobbyGameServer(CSteamID steamIDLobby,uint32 * punGameServerIP,uint16 * punGameServerPort,STEAM_OUT_STRUCT ()CSteamID * psteamIDGameServer)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939125"></a>

## ISteamMatchmaking::SetLobbyMemberLimit

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 226 · prototype

```
bool ISteamMatchmaking::SetLobbyMemberLimit(CSteamID steamIDLobby,int cMaxMembers)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939126"></a>

## ISteamMatchmaking::GetLobbyMemberLimit

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 228 · prototype

```
int ISteamMatchmaking::GetLobbyMemberLimit(CSteamID steamIDLobby)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939127"></a>

## ISteamMatchmaking::SetLobbyType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 232 · prototype

```
bool ISteamMatchmaking::SetLobbyType(CSteamID steamIDLobby,ELobbyType eLobbyType)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939128"></a>

## ISteamMatchmaking::SetLobbyJoinable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 236 · prototype

```
bool ISteamMatchmaking::SetLobbyJoinable(CSteamID steamIDLobby,bool bLobbyJoinable)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939129"></a>

## ISteamMatchmaking::GetLobbyOwner

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 242 · prototype

```
CSteamID ISteamMatchmaking::GetLobbyOwner(CSteamID steamIDLobby)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939130"></a>

## ISteamMatchmaking::SetLobbyOwner

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 247 · prototype

```
bool ISteamMatchmaking::SetLobbyOwner(CSteamID steamIDLobby,CSteamID steamIDNewOwner)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939131"></a>

## ISteamMatchmaking::SetLinkedLobby

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 251 · prototype

```
bool ISteamMatchmaking::SetLinkedLobby(CSteamID steamIDLobby,CSteamID steamIDLobbyDependent)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939132"></a>

## SteamMatchmaking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 256 · prototype

```
ISteamMatchmaking * SteamMatchmaking()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939133"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 257 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamMatchmaking *,SteamMatchmaking,STEAMMATCHMAKING_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939134"></a>

## ISteamMatchmakingServerListResponse::ServerResponded

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 289 · prototype

```
void ISteamMatchmakingServerListResponse::ServerResponded(HServerListRequest hRequest,int iServer)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939135"></a>

## ISteamMatchmakingServerListResponse::ServerFailedToRespond

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 292 · prototype

```
void ISteamMatchmakingServerListResponse::ServerFailedToRespond(HServerListRequest hRequest,int iServer)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939136"></a>

## ISteamMatchmakingServerListResponse::RefreshComplete

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 295 · prototype

```
void ISteamMatchmakingServerListResponse::RefreshComplete(HServerListRequest hRequest,EMatchMakingServerResponse response)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939137"></a>

## ISteamMatchmakingPingResponse::ServerResponded

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 313 · prototype

```
void ISteamMatchmakingPingResponse::ServerResponded(gameserveritem_t & server)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939138"></a>

## ISteamMatchmakingPingResponse::ServerFailedToRespond

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 316 · prototype

```
void ISteamMatchmakingPingResponse::ServerFailedToRespond()
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939139"></a>

## ISteamMatchmakingPlayersResponse::AddPlayerToList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 336 · prototype

```
void ISteamMatchmakingPlayersResponse::AddPlayerToList(const char * pchName,int nScore,float flTimePlayed)
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939140"></a>

## ISteamMatchmakingPlayersResponse::PlayersFailedToRespond

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 339 · prototype

```
void ISteamMatchmakingPlayersResponse::PlayersFailedToRespond()
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939141"></a>

## ISteamMatchmakingPlayersResponse::PlayersRefreshComplete

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 343 · prototype

```
void ISteamMatchmakingPlayersResponse::PlayersRefreshComplete()
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939142"></a>

## ISteamMatchmakingRulesResponse::RulesResponded

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 363 · prototype

```
void ISteamMatchmakingRulesResponse::RulesResponded(const char * pchRule,const char * pchValue)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939143"></a>

## ISteamMatchmakingRulesResponse::RulesFailedToRespond

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 366 · prototype

```
void ISteamMatchmakingRulesResponse::RulesFailedToRespond()
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939144"></a>

## ISteamMatchmakingRulesResponse::RulesRefreshComplete

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 370 · prototype

```
void ISteamMatchmakingRulesResponse::RulesRefreshComplete()
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939145"></a>

## ISteamMatchmakingServers::RequestInternetServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 389 · prototype

```
HServerListRequest ISteamMatchmakingServers::RequestInternetServerList(AppId_t iApp,STEAM_ARRAY_COUNT (nFilters)MatchMakingKeyValuePair_t ** ppchFilters,uint32 nFilters,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939146"></a>

## ISteamMatchmakingServers::RequestLANServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 390 · prototype

```
HServerListRequest ISteamMatchmakingServers::RequestLANServerList(AppId_t iApp,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939147"></a>

## ISteamMatchmakingServers::RequestFriendsServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 391 · prototype

```
HServerListRequest ISteamMatchmakingServers::RequestFriendsServerList(AppId_t iApp,STEAM_ARRAY_COUNT (nFilters)MatchMakingKeyValuePair_t ** ppchFilters,uint32 nFilters,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939148"></a>

## ISteamMatchmakingServers::RequestFavoritesServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 392 · prototype

```
HServerListRequest ISteamMatchmakingServers::RequestFavoritesServerList(AppId_t iApp,STEAM_ARRAY_COUNT (nFilters)MatchMakingKeyValuePair_t ** ppchFilters,uint32 nFilters,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939149"></a>

## ISteamMatchmakingServers::RequestHistoryServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 393 · prototype

```
HServerListRequest ISteamMatchmakingServers::RequestHistoryServerList(AppId_t iApp,STEAM_ARRAY_COUNT (nFilters)MatchMakingKeyValuePair_t ** ppchFilters,uint32 nFilters,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939150"></a>

## ISteamMatchmakingServers::RequestSpectatorServerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 394 · prototype

```
HServerListRequest ISteamMatchmakingServers::RequestSpectatorServerList(AppId_t iApp,STEAM_ARRAY_COUNT (nFilters)MatchMakingKeyValuePair_t ** ppchFilters,uint32 nFilters,ISteamMatchmakingServerListResponse * pRequestServersResponse)
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939151"></a>

## ISteamMatchmakingServers::ReleaseRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 398 · prototype

```
void ISteamMatchmakingServers::ReleaseRequest(HServerListRequest hServerListRequest)
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939152"></a>

## ISteamMatchmakingServers::GetServerDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 473 · prototype

```
gameserveritem_t * ISteamMatchmakingServers::GetServerDetails(HServerListRequest hRequest,int iServer)
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939153"></a>

## ISteamMatchmakingServers::CancelQuery

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 481 · prototype

```
void ISteamMatchmakingServers::CancelQuery(HServerListRequest hRequest)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939154"></a>

## ISteamMatchmakingServers::RefreshQuery

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 488 · prototype

```
void ISteamMatchmakingServers::RefreshQuery(HServerListRequest hRequest)
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939155"></a>

## ISteamMatchmakingServers::IsRefreshing

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 491 · prototype

```
bool ISteamMatchmakingServers::IsRefreshing(HServerListRequest hRequest)
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939156"></a>

## ISteamMatchmakingServers::GetServerCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 494 · prototype

```
int ISteamMatchmakingServers::GetServerCount(HServerListRequest hRequest)
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939157"></a>

## ISteamMatchmakingServers::RefreshServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 497 · prototype

```
void ISteamMatchmakingServers::RefreshServer(HServerListRequest hRequest,int iServer)
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939158"></a>

## ISteamMatchmakingServers::PingServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 505 · prototype

```
HServerQuery ISteamMatchmakingServers::PingServer(uint32 unIP,uint16 usPort,ISteamMatchmakingPingResponse * pRequestServersResponse)
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939159"></a>

## ISteamMatchmakingServers::PlayerDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 508 · prototype

```
HServerQuery ISteamMatchmakingServers::PlayerDetails(uint32 unIP,uint16 usPort,ISteamMatchmakingPlayersResponse * pRequestServersResponse)
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939160"></a>

## ISteamMatchmakingServers::ServerRules

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 511 · prototype

```
HServerQuery ISteamMatchmakingServers::ServerRules(uint32 unIP,uint16 usPort,ISteamMatchmakingRulesResponse * pRequestServersResponse)
```

Явное объявление · строки 511–511

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939161"></a>

## ISteamMatchmakingServers::CancelServerQuery

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 516 · prototype

```
void ISteamMatchmakingServers::CancelServerQuery(HServerQuery hServerQuery)
```

Явное объявление · строки 516–516

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939162"></a>

## SteamMatchmakingServers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 521 · prototype

```
ISteamMatchmakingServers * SteamMatchmakingServers()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939163"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 522 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamMatchmakingServers *,SteamMatchmakingServers,STEAMMATCHMAKINGSERVERS_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939164"></a>

## ISteamParties::GetNumActiveBeacons

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 593 · prototype

```
uint32 ISteamParties::GetNumActiveBeacons()
```

Явное объявление · строки 593–593

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939165"></a>

## ISteamParties::GetBeaconByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 594 · prototype

```
PartyBeaconID_t ISteamParties::GetBeaconByIndex(uint32 unIndex)
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939166"></a>

## ISteamParties::GetBeaconDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 595 · prototype

```
bool ISteamParties::GetBeaconDetails(PartyBeaconID_t ulBeaconID,CSteamID * pSteamIDBeaconOwner,STEAM_OUT_STRUCT ()SteamPartyBeaconLocation_t * pLocation,STEAM_OUT_STRING_COUNT (cchMetadata)char * pchMetadata,int cchMetadata)
```

Явное объявление · строки 595–595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939167"></a>

## ISteamParties::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 599 · prototype

```
ISteamParties::STEAM_CALL_RESULT(JoinPartyCallback_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Join an open party. Steam will reserve one beacon slot for your SteamID,
and return the necessary JoinGame string for you to use to connect
```

<a id="sym-1939168"></a>

## ISteamParties::GetNumAvailableBeaconLocations

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 606 · prototype

```
bool ISteamParties::GetNumAvailableBeaconLocations(uint32 * puNumLocations)
```

Явное объявление · строки 606–606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939169"></a>

## ISteamParties::GetAvailableBeaconLocations

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 607 · prototype

```
bool ISteamParties::GetAvailableBeaconLocations(SteamPartyBeaconLocation_t * pLocationList,uint32 uMaxNumLocations)
```

Явное объявление · строки 607–607

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939170"></a>

## ISteamParties::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 613 · prototype

```
ISteamParties::STEAM_CALL_RESULT(CreateBeaconCallback_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Create a new party beacon and activate it in the selected location.
unOpenSlots is the maximum number of users that Steam will send to you.
When people begin responding to your beacon, Steam will send you
PartyReservationCallback_t callbacks to let you know who is on the way.
```

<a id="sym-1939171"></a>

## ISteamParties::OnReservationCompleted

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 619 · prototype

```
void ISteamParties::OnReservationCompleted(PartyBeaconID_t ulBeacon,CSteamID steamIDUser)
```

Явное объявление · строки 619–619

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939172"></a>

## ISteamParties::CancelReservation

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 624 · prototype

```
void ISteamParties::CancelReservation(PartyBeaconID_t ulBeacon,CSteamID steamIDUser)
```

Явное объявление · строки 624–624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939173"></a>

## ISteamParties::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 628 · prototype

```
ISteamParties::STEAM_CALL_RESULT(ChangeNumOpenSlotsCallback_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Change the number of open beacon reservation slots.
Call this if, for example, someone without a reservation joins your party (eg a friend, or via your own matchmaking system).
```

<a id="sym-1939174"></a>

## ISteamParties::DestroyBeacon

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 632 · prototype

```
bool ISteamParties::DestroyBeacon(PartyBeaconID_t ulBeacon)
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939175"></a>

## ISteamParties::GetBeaconLocationData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 635 · prototype

```
bool ISteamParties::GetBeaconLocationData(SteamPartyBeaconLocation_t BeaconLocation,ESteamPartyBeaconLocationData eData,STEAM_OUT_STRING_COUNT (cchDataStringOut)char * pchDataStringOut,int cchDataStringOut)
```

Явное объявление · строки 635–635

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939176"></a>

## SteamParties

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 641 · prototype

```
ISteamParties * SteamParties()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939177"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammatchmaking.h, строка 642 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamParties *,SteamParties,STEAMPARTIES_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939178"></a>

## ISteamMusic::BIsEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 29 · prototype

```
bool ISteamMusic::BIsEnabled()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939179"></a>

## ISteamMusic::BIsPlaying

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 30 · prototype

```
bool ISteamMusic::BIsPlaying()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939180"></a>

## ISteamMusic::GetPlaybackStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 32 · prototype

```
AudioPlayback_Status ISteamMusic::GetPlaybackStatus()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939181"></a>

## ISteamMusic::Play

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 34 · prototype

```
void ISteamMusic::Play()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939182"></a>

## ISteamMusic::Pause

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 35 · prototype

```
void ISteamMusic::Pause()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939183"></a>

## ISteamMusic::PlayPrevious

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 36 · prototype

```
void ISteamMusic::PlayPrevious()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939184"></a>

## ISteamMusic::PlayNext

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 37 · prototype

```
void ISteamMusic::PlayNext()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939185"></a>

## ISteamMusic::SetVolume

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 40 · prototype

```
void ISteamMusic::SetVolume(float flVolume)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939186"></a>

## ISteamMusic::GetVolume

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 41 · prototype

```
float ISteamMusic::GetVolume()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939187"></a>

## SteamMusic

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 48 · prototype

```
ISteamMusic * SteamMusic()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939188"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteammusic.h, строка 49 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamMusic *,SteamMusic,STEAMMUSIC_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939189"></a>

## ISteamNetworking::SendP2PPacket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 157 · prototype

```
bool ISteamNetworking::SendP2PPacket(CSteamID steamIDRemote,const void * pubData,uint32 cubData,EP2PSend eP2PSendType,int nChannel=0)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939190"></a>

## ISteamNetworking::IsP2PPacketAvailable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 160 · prototype

```
bool ISteamNetworking::IsP2PPacketAvailable(uint32 * pcubMsgSize,int nChannel=0)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939191"></a>

## ISteamNetworking::ReadP2PPacket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 166 · prototype

```
bool ISteamNetworking::ReadP2PPacket(void * pubDest,uint32 cubDest,uint32 * pcubMsgSize,CSteamID * psteamIDRemote,int nChannel=0)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939192"></a>

## ISteamNetworking::AcceptP2PSessionWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 174 · prototype

```
bool ISteamNetworking::AcceptP2PSessionWithUser(CSteamID steamIDRemote)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939193"></a>

## ISteamNetworking::CloseP2PSessionWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 178 · prototype

```
bool ISteamNetworking::CloseP2PSessionWithUser(CSteamID steamIDRemote)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939194"></a>

## ISteamNetworking::CloseP2PChannelWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 183 · prototype

```
bool ISteamNetworking::CloseP2PChannelWithUser(CSteamID steamIDRemote,int nChannel)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939195"></a>

## ISteamNetworking::GetP2PSessionState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 188 · prototype

```
bool ISteamNetworking::GetP2PSessionState(CSteamID steamIDRemote,P2PSessionState_t * pConnectionState)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939196"></a>

## ISteamNetworking::AllowP2PPacketRelay

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 199 · prototype

```
bool ISteamNetworking::AllowP2PPacketRelay(bool bAllow)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939197"></a>

## ISteamNetworking::CreateListenSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 230 · prototype

```
SNetListenSocket_t ISteamNetworking::CreateListenSocket(int nVirtualP2PPort,SteamIPAddress_t nIP,uint16 nPort,bool bAllowUseOfPacketRelay)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939198"></a>

## ISteamNetworking::CreateP2PConnectionSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 236 · prototype

```
SNetSocket_t ISteamNetworking::CreateP2PConnectionSocket(CSteamID steamIDTarget,int nVirtualPort,int nTimeoutSec,bool bAllowUseOfPacketRelay)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939199"></a>

## ISteamNetworking::CreateConnectionSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 237 · prototype

```
SNetSocket_t ISteamNetworking::CreateConnectionSocket(SteamIPAddress_t nIP,uint16 nPort,int nTimeoutSec)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939200"></a>

## ISteamNetworking::DestroySocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 242 · prototype

```
bool ISteamNetworking::DestroySocket(SNetSocket_t hSocket,bool bNotifyRemoteEnd)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939201"></a>

## ISteamNetworking::DestroyListenSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 244 · prototype

```
bool ISteamNetworking::DestroyListenSocket(SNetListenSocket_t hSocket,bool bNotifyRemoteEnd)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939202"></a>

## ISteamNetworking::SendDataOnSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 251 · prototype

```
bool ISteamNetworking::SendDataOnSocket(SNetSocket_t hSocket,void * pubData,uint32 cubData,bool bReliable)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939203"></a>

## ISteamNetworking::IsDataAvailableOnSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 256 · prototype

```
bool ISteamNetworking::IsDataAvailableOnSocket(SNetSocket_t hSocket,uint32 * pcubMsgSize)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939204"></a>

## ISteamNetworking::RetrieveDataFromSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 262 · prototype

```
bool ISteamNetworking::RetrieveDataFromSocket(SNetSocket_t hSocket,void * pubDest,uint32 cubDest,uint32 * pcubMsgSize)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939205"></a>

## ISteamNetworking::IsDataAvailable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 268 · prototype

```
bool ISteamNetworking::IsDataAvailable(SNetListenSocket_t hListenSocket,uint32 * pcubMsgSize,SNetSocket_t * phSocket)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939206"></a>

## ISteamNetworking::RetrieveData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 276 · prototype

```
bool ISteamNetworking::RetrieveData(SNetListenSocket_t hListenSocket,void * pubDest,uint32 cubDest,uint32 * pcubMsgSize,SNetSocket_t * phSocket)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939207"></a>

## ISteamNetworking::GetSocketInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 279 · prototype

```
bool ISteamNetworking::GetSocketInfo(SNetSocket_t hSocket,CSteamID * pSteamIDRemote,int * peSocketStatus,SteamIPAddress_t * punIPRemote,uint16 * punPortRemote)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939208"></a>

## ISteamNetworking::GetListenSocketInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 283 · prototype

```
bool ISteamNetworking::GetListenSocketInfo(SNetListenSocket_t hListenSocket,SteamIPAddress_t * pnIP,uint16 * pnPort)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939209"></a>

## ISteamNetworking::GetSocketConnectionType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 286 · prototype

```
ESNetSocketConnectionType ISteamNetworking::GetSocketConnectionType(SNetSocket_t hSocket)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939210"></a>

## ISteamNetworking::GetMaxPacketSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 289 · prototype

```
int ISteamNetworking::GetMaxPacketSize(SNetSocket_t hSocket)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939211"></a>

## SteamNetworking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 294 · prototype

```
ISteamNetworking * SteamNetworking()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939212"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 295 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamNetworking *,SteamNetworking,STEAMNETWORKING_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939213"></a>

## SteamGameServerNetworking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 298 · prototype

```
ISteamNetworking * SteamGameServerNetworking()
```

Комментарий исходника

```
Global accessor for the gameserver client
```

<a id="sym-1939214"></a>

## STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworking.h, строка 299 · prototype

```
STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR(ISteamNetworking *,SteamGameServerNetworking,STEAMNETWORKING_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1842)

<a id="sym-1939215"></a>

## ISteamNetworkingMessages::SendMessageToUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 83 · prototype

```
EResult ISteamNetworkingMessages::SendMessageToUser(const SteamNetworkingIdentity & identityRemote,const void * pubData,uint32 cubData,int nSendFlags,int nRemoteChannel)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939216"></a>

## ISteamNetworkingMessages::ReceiveMessagesOnChannel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 89 · prototype

```
int ISteamNetworkingMessages::ReceiveMessagesOnChannel(int nLocalChannel,SteamNetworkingMessage_t ** ppOutMessages,int nMaxMessages)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939217"></a>

## ISteamNetworkingMessages::AcceptSessionWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 101 · prototype

```
bool ISteamNetworkingMessages::AcceptSessionWithUser(const SteamNetworkingIdentity & identityRemote)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939218"></a>

## ISteamNetworkingMessages::CloseSessionWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 108 · prototype

```
bool ISteamNetworkingMessages::CloseSessionWithUser(const SteamNetworkingIdentity & identityRemote)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939219"></a>

## ISteamNetworkingMessages::CloseChannelWithUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 114 · prototype

```
bool ISteamNetworkingMessages::CloseChannelWithUser(const SteamNetworkingIdentity & identityRemote,int nLocalChannel)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939220"></a>

## ISteamNetworkingMessages::GetSessionConnectionInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 125 · prototype

```
ESteamNetworkingConnectionState ISteamNetworkingMessages::GetSessionConnectionInfo(const SteamNetworkingIdentity & identityRemote,SteamNetConnectionInfo_t * pConnectionInfo,SteamNetConnectionRealTimeStatus_t * pQuickStatus)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939221"></a>

## SteamNetworkingMessages_LibV2

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 172 · prototype

```
STEAMNETWORKINGSOCKETS_INTERFACE ISteamNetworkingMessages * SteamNetworkingMessages_LibV2()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 173](symbols-1940.md#sym-1939222) · [строка 180](symbols-1940.md#sym-1939225)

<a id="sym-1939222"></a>

## SteamNetworkingMessages_Lib

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 173 · function

```
ISteamNetworkingMessages * SteamNetworkingMessages_Lib()
```

Возвращает результат SteamNetworkingMessages_LibV2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает SteamNetworkingMessages_LibV2()
```

<a id="sym-1939223"></a>

## SteamGameServerNetworkingMessages_LibV2

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 176 · prototype

```
STEAMNETWORKINGSOCKETS_INTERFACE ISteamNetworkingMessages * SteamGameServerNetworkingMessages_LibV2()
```

Комментарий исходника

```
If running in context of steam, we also define a gameserver instance.
```

<a id="sym-1939224"></a>

## SteamGameServerNetworkingMessages_Lib

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 177 · function

```
ISteamNetworkingMessages * SteamGameServerNetworkingMessages_Lib()
```

Возвращает результат SteamGameServerNetworkingMessages_LibV2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает SteamGameServerNetworkingMessages_LibV2()
```

<a id="sym-1939225"></a>

## SteamNetworkingMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 180 · function

```
ISteamNetworkingMessages * SteamNetworkingMessages()
```

Возвращает результат SteamNetworkingMessages_LibV2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает SteamNetworkingMessages_LibV2()
```

<a id="sym-1939226"></a>

## SteamGameServerNetworkingMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 181 · function

```
ISteamNetworkingMessages * SteamGameServerNetworkingMessages()
```

Возвращает результат SteamGameServerNetworkingMessages_LibV2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает SteamGameServerNetworkingMessages_LibV2()
```

<a id="sym-1939227"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 189 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamNetworkingMessages *,SteamNetworkingMessages_SteamAPI,STEAMNETWORKINGMESSAGES_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

Комментарий исходника

```
Steamworks SDK
```

<a id="sym-1939228"></a>

## STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 190 · prototype

```
STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR(ISteamNetworkingMessages *,SteamGameServerNetworkingMessages_SteamAPI,STEAMNETWORKINGMESSAGES_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1842)

<a id="sym-1939229"></a>

## SteamNetworkingMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 193 · function

```
ISteamNetworkingMessages * SteamNetworkingMessages()
```

Возвращает результат SteamNetworkingMessages_SteamAPI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает SteamNetworkingMessages_SteamAPI()
```

<a id="sym-1939230"></a>

## SteamGameServerNetworkingMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingmessages.h, строка 194 · function

```
ISteamNetworkingMessages * SteamGameServerNetworkingMessages()
```

Возвращает результат SteamGameServerNetworkingMessages_SteamAPI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает SteamGameServerNetworkingMessages_SteamAPI()
```

<a id="sym-1939231"></a>

## ISteamNetworkingSockets::CreateListenSocketIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 65 · prototype

```
HSteamListenSocket ISteamNetworkingSockets::CreateListenSocketIP(const SteamNetworkingIPAddr & localAddress,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939232"></a>

## ISteamNetworkingSockets::ConnectByIPAddress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 89 · prototype

```
HSteamNetConnection ISteamNetworkingSockets::ConnectByIPAddress(const SteamNetworkingIPAddr & address,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939233"></a>

## ISteamNetworkingSockets::CreateListenSocketP2P

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 114 · prototype

```
HSteamListenSocket ISteamNetworkingSockets::CreateListenSocketP2P(int nLocalVirtualPort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939234"></a>

## ISteamNetworkingSockets::ConnectP2P

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 127 · prototype

```
HSteamNetConnection ISteamNetworkingSockets::ConnectP2P(const SteamNetworkingIdentity & identityRemote,int nRemoteVirtualPort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939235"></a>

## ISteamNetworkingSockets::AcceptConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 168 · prototype

```
EResult ISteamNetworkingSockets::AcceptConnection(HSteamNetConnection hConn)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939236"></a>

## ISteamNetworkingSockets::CloseConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 191 · prototype

```
bool ISteamNetworkingSockets::CloseConnection(HSteamNetConnection hPeer,int nReason,const char * pszDebug,bool bEnableLinger)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939237"></a>

## ISteamNetworkingSockets::CloseListenSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 195 · prototype

```
bool ISteamNetworkingSockets::CloseListenSocket(HSteamListenSocket hSocket)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939238"></a>

## ISteamNetworkingSockets::SetConnectionUserData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 219 · prototype

```
bool ISteamNetworkingSockets::SetConnectionUserData(HSteamNetConnection hPeer,int64 nUserData)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939239"></a>

## ISteamNetworkingSockets::GetConnectionUserData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 223 · prototype

```
int64 ISteamNetworkingSockets::GetConnectionUserData(HSteamNetConnection hPeer)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939240"></a>

## ISteamNetworkingSockets::SetConnectionName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 226 · prototype

```
void ISteamNetworkingSockets::SetConnectionName(HSteamNetConnection hPeer,const char * pszName)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939241"></a>

## ISteamNetworkingSockets::GetConnectionName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 229 · prototype

```
bool ISteamNetworkingSockets::GetConnectionName(HSteamNetConnection hPeer,char * pszName,int nMaxLen)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939242"></a>

## ISteamNetworkingSockets::SendMessageToConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 268 · prototype

```
EResult ISteamNetworkingSockets::SendMessageToConnection(HSteamNetConnection hConn,const void * pData,uint32 cbData,int nSendFlags,int64 * pOutMessageNumber)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939243"></a>

## ISteamNetworkingSockets::SendMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 302 · prototype

```
void ISteamNetworkingSockets::SendMessages(int nMessages,SteamNetworkingMessage_t * const * pMessages,int64 * pOutMessageNumberOrResult)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939244"></a>

## ISteamNetworkingSockets::FlushMessagesOnConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 317 · prototype

```
EResult ISteamNetworkingSockets::FlushMessagesOnConnection(HSteamNetConnection hConn)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939245"></a>

## ISteamNetworkingSockets::ReceiveMessagesOnConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 334 · prototype

```
int ISteamNetworkingSockets::ReceiveMessagesOnConnection(HSteamNetConnection hConn,SteamNetworkingMessage_t ** ppOutMessages,int nMaxMessages)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939246"></a>

## ISteamNetworkingSockets::GetConnectionInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 337 · prototype

```
bool ISteamNetworkingSockets::GetConnectionInfo(HSteamNetConnection hConn,SteamNetConnectionInfo_t * pInfo)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939247"></a>

## ISteamNetworkingSockets::GetConnectionRealTimeStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 353 · prototype

```
EResult ISteamNetworkingSockets::GetConnectionRealTimeStatus(HSteamNetConnection hConn,SteamNetConnectionRealTimeStatus_t * pStatus,int nLanes,SteamNetConnectionRealTimeLaneStatus_t * pLanes)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939248"></a>

## ISteamNetworkingSockets::GetDetailedConnectionStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 364 · prototype

```
int ISteamNetworkingSockets::GetDetailedConnectionStatus(HSteamNetConnection hConn,char * pszBuf,int cbBuf)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939249"></a>

## ISteamNetworkingSockets::GetListenSocketAddress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 370 · prototype

```
bool ISteamNetworkingSockets::GetListenSocketAddress(HSteamListenSocket hSocket,SteamNetworkingIPAddr * address)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939250"></a>

## ISteamNetworkingSockets::CreateSocketPair

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 392 · prototype

```
bool ISteamNetworkingSockets::CreateSocketPair(HSteamNetConnection * pOutConnection1,HSteamNetConnection * pOutConnection2,bool bUseNetworkLoopback,const SteamNetworkingIdentity * pIdentity1,const SteamNetworkingIdentity * pIdentity2)
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939251"></a>

## ISteamNetworkingSockets::ConfigureConnectionLanes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 461 · prototype

```
EResult ISteamNetworkingSockets::ConfigureConnectionLanes(HSteamNetConnection hConn,int nNumLanes,const int * pLanePriorities,const uint16 * pLaneWeights)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939252"></a>

## ISteamNetworkingSockets::GetIdentity

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 472 · prototype

```
bool ISteamNetworkingSockets::GetIdentity(SteamNetworkingIdentity * pIdentity)
```

Явное объявление · строки 472–472

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939253"></a>

## ISteamNetworkingSockets::InitAuthentication

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 497 · prototype

```
ESteamNetworkingAvailability ISteamNetworkingSockets::InitAuthentication()
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939254"></a>

## ISteamNetworkingSockets::GetAuthenticationStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 506 · prototype

```
ESteamNetworkingAvailability ISteamNetworkingSockets::GetAuthenticationStatus(SteamNetAuthenticationStatus_t * pDetails)
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939255"></a>

## ISteamNetworkingSockets::CreatePollGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 517 · prototype

```
HSteamNetPollGroup ISteamNetworkingSockets::CreatePollGroup()
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939256"></a>

## ISteamNetworkingSockets::DestroyPollGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 524 · prototype

```
bool ISteamNetworkingSockets::DestroyPollGroup(HSteamNetPollGroup hPollGroup)
```

Явное объявление · строки 524–524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939257"></a>

## ISteamNetworkingSockets::SetConnectionPollGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 540 · prototype

```
bool ISteamNetworkingSockets::SetConnectionPollGroup(HSteamNetConnection hConn,HSteamNetPollGroup hPollGroup)
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939258"></a>

## ISteamNetworkingSockets::ReceiveMessagesOnPollGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 557 · prototype

```
int ISteamNetworkingSockets::ReceiveMessagesOnPollGroup(HSteamNetPollGroup hPollGroup,SteamNetworkingMessage_t ** ppOutMessages,int nMaxMessages)
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939259"></a>

## ISteamNetworkingSockets::ReceivedRelayAuthTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 570 · prototype

```
bool ISteamNetworkingSockets::ReceivedRelayAuthTicket(const void * pvTicket,int cbTicket,SteamDatagramRelayAuthTicket * pOutParsedTicket)
```

Явное объявление · строки 570–570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939260"></a>

## ISteamNetworkingSockets::FindRelayAuthTicketForServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 578 · prototype

```
int ISteamNetworkingSockets::FindRelayAuthTicketForServer(const SteamNetworkingIdentity & identityGameServer,int nRemoteVirtualPort,SteamDatagramRelayAuthTicket * pOutParsedTicket)
```

Явное объявление · строки 578–578

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939261"></a>

## ISteamNetworkingSockets::ConnectToHostedDedicatedServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 596 · prototype

```
HSteamNetConnection ISteamNetworkingSockets::ConnectToHostedDedicatedServer(const SteamNetworkingIdentity & identityTarget,int nRemoteVirtualPort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Явное объявление · строки 596–596

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939262"></a>

## ISteamNetworkingSockets::GetHostedDedicatedServerPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 609 · prototype

```
uint16 ISteamNetworkingSockets::GetHostedDedicatedServerPort()
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939263"></a>

## ISteamNetworkingSockets::GetHostedDedicatedServerPOPID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 613 · prototype

```
SteamNetworkingPOPID ISteamNetworkingSockets::GetHostedDedicatedServerPOPID()
```

Явное объявление · строки 613–613

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939264"></a>

## ISteamNetworkingSockets::GetHostedDedicatedServerAddress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 641 · prototype

```
EResult ISteamNetworkingSockets::GetHostedDedicatedServerAddress(SteamDatagramHostedAddress * pRouting)
```

Явное объявление · строки 641–641

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939265"></a>

## ISteamNetworkingSockets::CreateHostedDedicatedServerListenSocket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 656 · prototype

```
HSteamListenSocket ISteamNetworkingSockets::CreateHostedDedicatedServerListenSocket(int nLocalVirtualPort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Явное объявление · строки 656–656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939266"></a>

## ISteamNetworkingSockets::GetGameCoordinatorServerLogin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 688 · prototype

```
EResult ISteamNetworkingSockets::GetGameCoordinatorServerLogin(SteamDatagramGameCoordinatorServerLogin * pLoginInfo,int * pcbSignedBlob,void * pBlob)
```

Явное объявление · строки 688–688

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939267"></a>

## ISteamNetworkingSockets::ConnectP2PCustomSignaling

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 731 · prototype

```
HSteamNetConnection ISteamNetworkingSockets::ConnectP2PCustomSignaling(ISteamNetworkingConnectionSignaling * pSignaling,const SteamNetworkingIdentity * pPeerIdentity,int nRemoteVirtualPort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Явное объявление · строки 731–731

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939268"></a>

## ISteamNetworkingSockets::ReceivedP2PCustomSignal

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 762 · prototype

```
bool ISteamNetworkingSockets::ReceivedP2PCustomSignal(const void * pMsg,int cbMsg,ISteamNetworkingSignalingRecvContext * pContext)
```

Явное объявление · строки 762–762

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939269"></a>

## ISteamNetworkingSockets::GetCertificateRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 775 · prototype

```
bool ISteamNetworkingSockets::GetCertificateRequest(int * pcbBlob,void * pBlob,SteamNetworkingErrMsg & errMsg)
```

Явное объявление · строки 775–775

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939270"></a>

## ISteamNetworkingSockets::SetCertificate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 779 · prototype

```
bool ISteamNetworkingSockets::SetCertificate(const void * pCertificate,int cbCertificate,SteamNetworkingErrMsg & errMsg)
```

Явное объявление · строки 779–779

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939271"></a>

## ISteamNetworkingSockets::ResetIdentity

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 789 · prototype

```
void ISteamNetworkingSockets::ResetIdentity(const SteamNetworkingIdentity * pIdentity)
```

Явное объявление · строки 789–789

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939272"></a>

## ISteamNetworkingSockets::RunCallbacks

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 800 · prototype

```
void ISteamNetworkingSockets::RunCallbacks()
```

Явное объявление · строки 800–800

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939273"></a>

## ISteamNetworkingSockets::BeginAsyncRequestFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 862 · prototype

```
bool ISteamNetworkingSockets::BeginAsyncRequestFakeIP(int nNumPorts)
```

Явное объявление · строки 862–862

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939274"></a>

## ISteamNetworkingSockets::GetFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 867 · prototype

```
void ISteamNetworkingSockets::GetFakeIP(int idxFirstPort,SteamNetworkingFakeIPResult_t * pInfo)
```

Явное объявление · строки 867–867

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939275"></a>

## ISteamNetworkingSockets::CreateListenSocketP2PFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 878 · prototype

```
HSteamListenSocket ISteamNetworkingSockets::CreateListenSocketP2PFakeIP(int idxFakePort,int nOptions,const SteamNetworkingConfigValue_t * pOptions)
```

Явное объявление · строки 878–878

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939276"></a>

## ISteamNetworkingSockets::GetRemoteFakeIPForConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 895 · prototype

```
EResult ISteamNetworkingSockets::GetRemoteFakeIPForConnection(HSteamNetConnection hConn,SteamNetworkingIPAddr * pOutAddr)
```

Явное объявление · строки 895–895

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939277"></a>

## ISteamNetworkingSockets::CreateFakeUDPPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 914 · prototype

```
ISteamNetworkingFakeUDPPort * ISteamNetworkingSockets::CreateFakeUDPPort(int idxFakeServerPort)
```

Явное объявление · строки 914–914

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939278"></a>

## ISteamNetworkingSockets::~ISteamNetworkingSockets

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 917 · prototype

```
ISteamNetworkingSockets::~ISteamNetworkingSockets()
```

Реализация для этой записи пока не установлена.

<a id="sym-1939279"></a>

## SteamNetworkingSockets_LibV12

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 927 · prototype

```
STEAMNETWORKINGSOCKETS_INTERFACE ISteamNetworkingSockets * SteamNetworkingSockets_LibV12()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 928](symbols-1940.md#sym-1939280) · [строка 934](symbols-1940.md#sym-1939283)

<a id="sym-1939280"></a>

## SteamNetworkingSockets_Lib

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 928 · function

```
ISteamNetworkingSockets * SteamNetworkingSockets_Lib()
```

Возвращает результат SteamNetworkingSockets_LibV12 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–928

```
928 Возвращает SteamNetworkingSockets_LibV12()
```

<a id="sym-1939281"></a>

## SteamGameServerNetworkingSockets_LibV12

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 930 · prototype

```
STEAMNETWORKINGSOCKETS_INTERFACE ISteamNetworkingSockets * SteamGameServerNetworkingSockets_LibV12()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 931](symbols-1940.md#sym-1939282) · [строка 935](symbols-1940.md#sym-1939284)

<a id="sym-1939282"></a>

## SteamGameServerNetworkingSockets_Lib

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 931 · function

```
ISteamNetworkingSockets * SteamGameServerNetworkingSockets_Lib()
```

Возвращает результат SteamGameServerNetworkingSockets_LibV12 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 931–931

```
931 Возвращает SteamGameServerNetworkingSockets_LibV12()
```

<a id="sym-1939283"></a>

## SteamNetworkingSockets

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 934 · function

```
ISteamNetworkingSockets * SteamNetworkingSockets()
```

Возвращает результат SteamNetworkingSockets_LibV12 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–934

```
934 Возвращает SteamNetworkingSockets_LibV12()
```

<a id="sym-1939284"></a>

## SteamGameServerNetworkingSockets

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 935 · function

```
ISteamNetworkingSockets * SteamGameServerNetworkingSockets()
```

Возвращает результат SteamGameServerNetworkingSockets_LibV12 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 935–935

```
935 Возвращает SteamGameServerNetworkingSockets_LibV12()
```

<a id="sym-1939285"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 941 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamNetworkingSockets *,SteamNetworkingSockets_SteamAPI,STEAMNETWORKINGSOCKETS_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939286"></a>

## STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 942 · prototype

```
STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR(ISteamNetworkingSockets *,SteamGameServerNetworkingSockets_SteamAPI,STEAMNETWORKINGSOCKETS_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1842)

<a id="sym-1939287"></a>

## SteamNetworkingSockets

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 945 · function

```
ISteamNetworkingSockets * SteamNetworkingSockets()
```

Возвращает результат SteamNetworkingSockets_SteamAPI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 945–945

```
945 Возвращает SteamNetworkingSockets_SteamAPI()
```

<a id="sym-1939288"></a>

## SteamGameServerNetworkingSockets

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingsockets.h, строка 946 · function

```
ISteamNetworkingSockets * SteamGameServerNetworkingSockets()
```

Возвращает результат SteamGameServerNetworkingSockets_SteamAPI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 946–946

```
946 Возвращает SteamGameServerNetworkingSockets_SteamAPI()
```

<a id="sym-1939289"></a>

## ISteamNetworkingUtils::AllocateMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 41 · prototype

```
SteamNetworkingMessage_t * ISteamNetworkingUtils::AllocateMessage(int cbAllocateBuffer)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939290"></a>

## ISteamNetworkingUtils::InitRelayNetworkAccess

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 71 · prototype

```
void ISteamNetworkingUtils::InitRelayNetworkAccess()
```

[Разбор связанной реализации](symbols-1940.md#sym-1939339)

Комментарий исходника

```
If you know that you are going to be using the relay network (for example,
because you anticipate making P2P connections), call this to initialize the
relay network.  If you do not call this, the initialization will
be delayed until the first time you use a feature that requires access
to the relay network, which will delay that first access.

You can also call this to force a retry if the previous attempt has failed.
Performing any action that requires access to the relay network will also
trigger a retry, and so calling this function is never strictly necessary,
but it can be useful to call it a program launch time, if access to the
relay network is anticipated.

Use GetRelayNetworkStatus or listen for SteamRelayNetworkStatus_t
callbacks to know when initialization has completed.
Typically initialization completes in a few seconds.

Note: dedicated servers hosted in known data centers do *not* need
to call this, since they do not make routing decisions.  However, if
the dedicated server will be using P2P functionality, it will act as
a "client" and this should be called.
```

<a id="sym-1939291"></a>

## ISteamNetworkingUtils::GetRelayNetworkStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 81 · prototype

```
ESteamNetworkingAvailability ISteamNetworkingUtils::GetRelayNetworkStatus(SteamRelayNetworkStatus_t * pDetails)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939292"></a>

## ISteamNetworkingUtils::GetLocalPingLocation

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 110 · prototype

```
float ISteamNetworkingUtils::GetLocalPingLocation(SteamNetworkPingLocation_t & result)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939293"></a>

## ISteamNetworkingUtils::EstimatePingTimeBetweenTwoLocations

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 134 · prototype

```
int ISteamNetworkingUtils::EstimatePingTimeBetweenTwoLocations(const SteamNetworkPingLocation_t & location1,const SteamNetworkPingLocation_t & location2)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939294"></a>

## ISteamNetworkingUtils::EstimatePingTimeFromLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 144 · prototype

```
int ISteamNetworkingUtils::EstimatePingTimeFromLocalHost(const SteamNetworkPingLocation_t & remoteLocation)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939295"></a>

## ISteamNetworkingUtils::ConvertPingLocationToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 150 · prototype

```
void ISteamNetworkingUtils::ConvertPingLocationToString(const SteamNetworkPingLocation_t & location,char * pszBuf,int cchBufSize)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939296"></a>

## ISteamNetworkingUtils::ParsePingLocationString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 154 · prototype

```
bool ISteamNetworkingUtils::ParsePingLocationString(const char * pszString,SteamNetworkPingLocation_t & result)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939297"></a>

## ISteamNetworkingUtils::CheckPingDataUpToDate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 174 · prototype

```
bool ISteamNetworkingUtils::CheckPingDataUpToDate(float flMaxAgeSeconds)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939298"></a>

## ISteamNetworkingUtils::GetPingToDataCenter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 184 · prototype

```
int ISteamNetworkingUtils::GetPingToDataCenter(SteamNetworkingPOPID popID,SteamNetworkingPOPID * pViaRelayPoP)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939299"></a>

## ISteamNetworkingUtils::GetDirectPingToPOP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 187 · prototype

```
int ISteamNetworkingUtils::GetDirectPingToPOP(SteamNetworkingPOPID popID)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939300"></a>

## ISteamNetworkingUtils::GetPOPCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 190 · prototype

```
int ISteamNetworkingUtils::GetPOPCount()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939301"></a>

## ISteamNetworkingUtils::GetPOPList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 194 · prototype

```
int ISteamNetworkingUtils::GetPOPList(SteamNetworkingPOPID * list,int nListSz)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939302"></a>

## ISteamNetworkingUtils::GetLocalTimestamp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 217 · prototype

```
SteamNetworkingMicroseconds ISteamNetworkingUtils::GetLocalTimestamp()
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939303"></a>

## ISteamNetworkingUtils::SetDebugOutputFunction

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 242 · prototype

```
void ISteamNetworkingUtils::SetDebugOutputFunction(ESteamNetworkingSocketsDebugOutputType eDetailLevel,FSteamNetworkingSocketsDebugOutput pfnFunc)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939304"></a>

## ISteamNetworkingUtils::IsFakeIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 253 · function

```
bool ISteamNetworkingUtils::IsFakeIPv4(uint32 nIPv4)
```

AST · строки 253–253

```
253 Возвращает GetIPv4FakeIPType( nIPv4 ) > k_ESteamNetworkingFakeIPType_NotFake
```

<a id="sym-1939305"></a>

## ISteamNetworkingUtils::GetIPv4FakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 254 · prototype

```
ESteamNetworkingFakeIPType ISteamNetworkingUtils::GetIPv4FakeIPType(uint32 nIPv4)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939306"></a>

## ISteamNetworkingUtils::GetRealIdentityForFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 268 · prototype

```
EResult ISteamNetworkingUtils::GetRealIdentityForFakeIP(const SteamNetworkingIPAddr & fakeIP,SteamNetworkingIdentity * pOutRealIdentity)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939307"></a>

## ISteamNetworkingUtils::SetGlobalConfigValueInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 275 · prototype

```
bool ISteamNetworkingUtils::SetGlobalConfigValueInt32(ESteamNetworkingConfigValue eValue,int32 val)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939340)

Комментарий исходника

```
Shortcuts for common cases.  (Implemented as inline functions below)
```

<a id="sym-1939308"></a>

## ISteamNetworkingUtils::SetGlobalConfigValueFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 276 · prototype

```
bool ISteamNetworkingUtils::SetGlobalConfigValueFloat(ESteamNetworkingConfigValue eValue,float val)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939341)

<a id="sym-1939309"></a>

## ISteamNetworkingUtils::SetGlobalConfigValueString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 277 · prototype

```
bool ISteamNetworkingUtils::SetGlobalConfigValueString(ESteamNetworkingConfigValue eValue,const char * val)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939342)

<a id="sym-1939310"></a>

## ISteamNetworkingUtils::SetGlobalConfigValuePtr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 278 · prototype

```
bool ISteamNetworkingUtils::SetGlobalConfigValuePtr(ESteamNetworkingConfigValue eValue,void * val)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939343)

<a id="sym-1939311"></a>

## ISteamNetworkingUtils::SetConnectionConfigValueInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 279 · prototype

```
bool ISteamNetworkingUtils::SetConnectionConfigValueInt32(HSteamNetConnection hConn,ESteamNetworkingConfigValue eValue,int32 val)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939344)

<a id="sym-1939312"></a>

## ISteamNetworkingUtils::SetConnectionConfigValueFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 280 · prototype

```
bool ISteamNetworkingUtils::SetConnectionConfigValueFloat(HSteamNetConnection hConn,ESteamNetworkingConfigValue eValue,float val)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939345)

<a id="sym-1939313"></a>

## ISteamNetworkingUtils::SetConnectionConfigValueString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 281 · prototype

```
bool ISteamNetworkingUtils::SetConnectionConfigValueString(HSteamNetConnection hConn,ESteamNetworkingConfigValue eValue,const char * val)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939346)

<a id="sym-1939314"></a>

## ISteamNetworkingUtils::SetGlobalCallback_SteamNetConnectionStatusChanged

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 289 · prototype

```
bool ISteamNetworkingUtils::SetGlobalCallback_SteamNetConnectionStatusChanged(FnSteamNetConnectionStatusChanged fnCallback)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939347)

Комментарий исходника

```

Set global callbacks.  If you do not want to use Steam's callback dispatch mechanism and you
want to use the same callback on all (or most) listen sockets and connections, then
simply install these callbacks first thing, and you are good to go.
See ISteamNetworkingSockets::RunCallbacks
```

<a id="sym-1939315"></a>

## ISteamNetworkingUtils::SetGlobalCallback_SteamNetAuthenticationStatusChanged

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 290 · prototype

```
bool ISteamNetworkingUtils::SetGlobalCallback_SteamNetAuthenticationStatusChanged(FnSteamNetAuthenticationStatusChanged fnCallback)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939348)

<a id="sym-1939316"></a>

## ISteamNetworkingUtils::SetGlobalCallback_SteamRelayNetworkStatusChanged

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 291 · prototype

```
bool ISteamNetworkingUtils::SetGlobalCallback_SteamRelayNetworkStatusChanged(FnSteamRelayNetworkStatusChanged fnCallback)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939349)

<a id="sym-1939317"></a>

## ISteamNetworkingUtils::SetGlobalCallback_FakeIPResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 292 · prototype

```
bool ISteamNetworkingUtils::SetGlobalCallback_FakeIPResult(FnSteamNetworkingFakeIPResult fnCallback)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939350)

<a id="sym-1939318"></a>

## ISteamNetworkingUtils::SetGlobalCallback_MessagesSessionRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 293 · prototype

```
bool ISteamNetworkingUtils::SetGlobalCallback_MessagesSessionRequest(FnSteamNetworkingMessagesSessionRequest fnCallback)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939351)

<a id="sym-1939319"></a>

## ISteamNetworkingUtils::SetGlobalCallback_MessagesSessionFailed

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 294 · prototype

```
bool ISteamNetworkingUtils::SetGlobalCallback_MessagesSessionFailed(FnSteamNetworkingMessagesSessionFailed fnCallback)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939352)

<a id="sym-1939320"></a>

## ISteamNetworkingUtils::SetConfigValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 306 · prototype

```
bool ISteamNetworkingUtils::SetConfigValue(ESteamNetworkingConfigValue eValue,ESteamNetworkingConfigScope eScopeType,intptr_t scopeObj,ESteamNetworkingConfigDataType eDataType,const void * pArg)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939321"></a>

## ISteamNetworkingUtils::SetConfigValueStruct

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 313 · prototype

```
bool ISteamNetworkingUtils::SetConfigValueStruct(const SteamNetworkingConfigValue_t & opt,ESteamNetworkingConfigScope eScopeType,intptr_t scopeObj)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939353)

Комментарий исходника

```
Set a configuration value, using a struct to pass the value.
(This is just a convenience shortcut; see below for the implementation and
a little insight into how SteamNetworkingConfigValue_t is used when
setting config options during listen socket and connection creation.)
```

<a id="sym-1939322"></a>

## ISteamNetworkingUtils::GetConfigValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 322 · prototype

```
ESteamNetworkingGetConfigValueResult ISteamNetworkingUtils::GetConfigValue(ESteamNetworkingConfigValue eValue,ESteamNetworkingConfigScope eScopeType,intptr_t scopeObj,ESteamNetworkingConfigDataType * pOutDataType,void * pResult,size_t * cbResult)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939323"></a>

## ISteamNetworkingUtils::GetConfigValueInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 328 · prototype

```
const char * ISteamNetworkingUtils::GetConfigValueInfo(ESteamNetworkingConfigValue eValue,ESteamNetworkingConfigDataType * pOutDataType,ESteamNetworkingConfigScope * pOutScope)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939324"></a>

## ISteamNetworkingUtils::IterateGenericEditableConfigValues

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 339 · prototype

```
ESteamNetworkingConfigValue ISteamNetworkingUtils::IterateGenericEditableConfigValues(ESteamNetworkingConfigValue eCurrent,bool bEnumerateDevVars)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939325"></a>

## ISteamNetworkingUtils::SteamNetworkingIPAddr_ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 345 · prototype

```
void ISteamNetworkingUtils::SteamNetworkingIPAddr_ToString(const SteamNetworkingIPAddr & addr,char * buf,size_t cbBuf,bool bWithPort)
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939326"></a>

## ISteamNetworkingUtils::SteamNetworkingIPAddr_ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 346 · prototype

```
bool ISteamNetworkingUtils::SteamNetworkingIPAddr_ParseString(SteamNetworkingIPAddr * pAddr,const char * pszStr)
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939327"></a>

## ISteamNetworkingUtils::SteamNetworkingIPAddr_GetFakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 347 · prototype

```
ESteamNetworkingFakeIPType ISteamNetworkingUtils::SteamNetworkingIPAddr_GetFakeIPType(const SteamNetworkingIPAddr & addr)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939328"></a>

## ISteamNetworkingUtils::SteamNetworkingIdentity_ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 348 · prototype

```
void ISteamNetworkingUtils::SteamNetworkingIdentity_ToString(const SteamNetworkingIdentity & identity,char * buf,size_t cbBuf)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939329"></a>

## ISteamNetworkingUtils::SteamNetworkingIdentity_ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 349 · prototype

```
bool ISteamNetworkingUtils::SteamNetworkingIdentity_ParseString(SteamNetworkingIdentity * pIdentity,const char * pszStr)
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939330"></a>

## ISteamNetworkingUtils::~ISteamNetworkingUtils

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 352 · prototype

```
ISteamNetworkingUtils::~ISteamNetworkingUtils()
```

Реализация для этой записи пока не установлена.

<a id="sym-1939331"></a>

## SteamNetworkingUtils_LibV4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 362 · prototype

```
STEAMNETWORKINGSOCKETS_INTERFACE ISteamNetworkingUtils * SteamNetworkingUtils_LibV4()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 363](symbols-1940.md#sym-1939332) · [строка 366](symbols-1940.md#sym-1939333)

<a id="sym-1939332"></a>

## SteamNetworkingUtils_Lib

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 363 · function

```
ISteamNetworkingUtils * SteamNetworkingUtils_Lib()
```

Возвращает результат SteamNetworkingUtils_LibV4 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–363

```
363 Возвращает SteamNetworkingUtils_LibV4()
```

<a id="sym-1939333"></a>

## SteamNetworkingUtils

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 366 · function

```
ISteamNetworkingUtils * SteamNetworkingUtils()
```

Возвращает результат SteamNetworkingUtils_LibV4 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает SteamNetworkingUtils_LibV4()
```

<a id="sym-1939334"></a>

## SteamNetworkingUtils

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 383 · function

```
SteamNetworkingUtils()
```

Возвращает результат SteamNetworkingUtils_SteamAPI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает SteamNetworkingUtils_SteamAPI()
```

<a id="sym-1939335"></a>

## SteamNetworkingIdentityRender::SteamNetworkingIdentityRender

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 428 · function

```
SteamNetworkingIdentityRender::SteamNetworkingIdentityRender(const SteamNetworkingIdentity & x)
```

AST · строки 428–428

```
428 Вызывает x.ToString( buf, sizeof(buf) )
```

<a id="sym-1939336"></a>

## SteamNetworkingIdentityRender::c_str

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 429 · function

```
const char * SteamNetworkingIdentityRender::c_str() const
```

AST · строки 429–429

```
429 Возвращает buf
```

<a id="sym-1939337"></a>

## SteamNetworkingIPAddrRender::SteamNetworkingIPAddrRender

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 437 · function

```
SteamNetworkingIPAddrRender::SteamNetworkingIPAddrRender(const SteamNetworkingIPAddr & x,bool bWithPort=true)
```

AST · строки 437–437

```
437 Вызывает x.ToString( buf, sizeof(buf), bWithPort )
```

<a id="sym-1939338"></a>

## SteamNetworkingIPAddrRender::c_str

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 438 · function

```
const char * SteamNetworkingIPAddrRender::c_str() const
```

AST · строки 438–438

```
438 Возвращает buf
```

<a id="sym-1939339"></a>

## ISteamNetworkingUtils::InitRelayNetworkAccess

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 449 · function

```
void ISteamNetworkingUtils::InitRelayNetworkAccess()
```

Передаёт управление CheckPingDataUpToDate с аргументами  1e10f . Сам вызов записан как отдельная инструкция.

AST · строки 449–449

```
449 Вызывает CheckPingDataUpToDate( 1e10f )
```

<a id="sym-1939340"></a>

## ISteamNetworkingUtils::SetGlobalConfigValueInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 450 · function

```
bool ISteamNetworkingUtils::SetGlobalConfigValueInt32(ESteamNetworkingConfigValue eValue,int32 val)
```

Возвращает результат SetConfigValue с аргументами  eValue, k_ESteamNetworkingConfig_Global, 0, k_ESteamNetworkingConfig_Int32, &val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–450

```
450 Возвращает SetConfigValue( eValue, k_ESteamNetworkingConfig_Global, 0, k_ESteamNetworkingConfig_Int32, &val )
```

<a id="sym-1939341"></a>

## ISteamNetworkingUtils::SetGlobalConfigValueFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 451 · function

```
bool ISteamNetworkingUtils::SetGlobalConfigValueFloat(ESteamNetworkingConfigValue eValue,float val)
```

Возвращает результат SetConfigValue с аргументами  eValue, k_ESteamNetworkingConfig_Global, 0, k_ESteamNetworkingConfig_Float, &val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает SetConfigValue( eValue, k_ESteamNetworkingConfig_Global, 0, k_ESteamNetworkingConfig_Float, &val )
```

<a id="sym-1939342"></a>

## ISteamNetworkingUtils::SetGlobalConfigValueString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 452 · function

```
bool ISteamNetworkingUtils::SetGlobalConfigValueString(ESteamNetworkingConfigValue eValue,const char * val)
```

Возвращает результат SetConfigValue с аргументами  eValue, k_ESteamNetworkingConfig_Global, 0, k_ESteamNetworkingConfig_String, val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–452

```
452 Возвращает SetConfigValue( eValue, k_ESteamNetworkingConfig_Global, 0, k_ESteamNetworkingConfig_String, val )
```

<a id="sym-1939343"></a>

## ISteamNetworkingUtils::SetGlobalConfigValuePtr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 453 · function

```
bool ISteamNetworkingUtils::SetGlobalConfigValuePtr(ESteamNetworkingConfigValue eValue,void * val)
```

Возвращает результат SetConfigValue с аргументами  eValue, k_ESteamNetworkingConfig_Global, 0, k_ESteamNetworkingConfig_Ptr, &val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–453

```
453 Возвращает SetConfigValue( eValue, k_ESteamNetworkingConfig_Global, 0, k_ESteamNetworkingConfig_Ptr, &val )
```

<a id="sym-1939344"></a>

## ISteamNetworkingUtils::SetConnectionConfigValueInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 454 · function

```
bool ISteamNetworkingUtils::SetConnectionConfigValueInt32(HSteamNetConnection hConn,ESteamNetworkingConfigValue eValue,int32 val)
```

Возвращает результат SetConfigValue с аргументами  eValue, k_ESteamNetworkingConfig_Connection, hConn, k_ESteamNetworkingConfig_Int32, &val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–454

```
454 Возвращает SetConfigValue( eValue, k_ESteamNetworkingConfig_Connection, hConn, k_ESteamNetworkingConfig_Int32, &val )
```

<a id="sym-1939345"></a>

## ISteamNetworkingUtils::SetConnectionConfigValueFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 455 · function

```
bool ISteamNetworkingUtils::SetConnectionConfigValueFloat(HSteamNetConnection hConn,ESteamNetworkingConfigValue eValue,float val)
```

Возвращает результат SetConfigValue с аргументами  eValue, k_ESteamNetworkingConfig_Connection, hConn, k_ESteamNetworkingConfig_Float, &val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–455

```
455 Возвращает SetConfigValue( eValue, k_ESteamNetworkingConfig_Connection, hConn, k_ESteamNetworkingConfig_Float, &val )
```

<a id="sym-1939346"></a>

## ISteamNetworkingUtils::SetConnectionConfigValueString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 456 · function

```
bool ISteamNetworkingUtils::SetConnectionConfigValueString(HSteamNetConnection hConn,ESteamNetworkingConfigValue eValue,const char * val)
```

Возвращает результат SetConfigValue с аргументами  eValue, k_ESteamNetworkingConfig_Connection, hConn, k_ESteamNetworkingConfig_String, val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–456

```
456 Возвращает SetConfigValue( eValue, k_ESteamNetworkingConfig_Connection, hConn, k_ESteamNetworkingConfig_String, val )
```

<a id="sym-1939347"></a>

## ISteamNetworkingUtils::SetGlobalCallback_SteamNetConnectionStatusChanged

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 457 · function

```
bool ISteamNetworkingUtils::SetGlobalCallback_SteamNetConnectionStatusChanged(FnSteamNetConnectionStatusChanged fnCallback)
```

AST · строки 457–457

```
457 Возвращает SetGlobalConfigValuePtr( k_ESteamNetworkingConfig_Callback_ConnectionStatusChanged, (void*)fnCallback )
```

<a id="sym-1939348"></a>

## ISteamNetworkingUtils::SetGlobalCallback_SteamNetAuthenticationStatusChanged

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 458 · function

```
bool ISteamNetworkingUtils::SetGlobalCallback_SteamNetAuthenticationStatusChanged(FnSteamNetAuthenticationStatusChanged fnCallback)
```

AST · строки 458–458

```
458 Возвращает SetGlobalConfigValuePtr( k_ESteamNetworkingConfig_Callback_AuthStatusChanged, (void*)fnCallback )
```

<a id="sym-1939349"></a>

## ISteamNetworkingUtils::SetGlobalCallback_SteamRelayNetworkStatusChanged

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 459 · function

```
bool ISteamNetworkingUtils::SetGlobalCallback_SteamRelayNetworkStatusChanged(FnSteamRelayNetworkStatusChanged fnCallback)
```

AST · строки 459–459

```
459 Возвращает SetGlobalConfigValuePtr( k_ESteamNetworkingConfig_Callback_RelayNetworkStatusChanged, (void*)fnCallback )
```

<a id="sym-1939350"></a>

## ISteamNetworkingUtils::SetGlobalCallback_FakeIPResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 460 · function

```
bool ISteamNetworkingUtils::SetGlobalCallback_FakeIPResult(FnSteamNetworkingFakeIPResult fnCallback)
```

AST · строки 460–460

```
460 Возвращает SetGlobalConfigValuePtr( k_ESteamNetworkingConfig_Callback_FakeIPResult, (void*)fnCallback )
```

<a id="sym-1939351"></a>

## ISteamNetworkingUtils::SetGlobalCallback_MessagesSessionRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 461 · function

```
bool ISteamNetworkingUtils::SetGlobalCallback_MessagesSessionRequest(FnSteamNetworkingMessagesSessionRequest fnCallback)
```

AST · строки 461–461

```
461 Возвращает SetGlobalConfigValuePtr( k_ESteamNetworkingConfig_Callback_MessagesSessionRequest, (void*)fnCallback )
```

<a id="sym-1939352"></a>

## ISteamNetworkingUtils::SetGlobalCallback_MessagesSessionFailed

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 462 · function

```
bool ISteamNetworkingUtils::SetGlobalCallback_MessagesSessionFailed(FnSteamNetworkingMessagesSessionFailed fnCallback)
```

AST · строки 462–462

```
462 Возвращает SetGlobalConfigValuePtr( k_ESteamNetworkingConfig_Callback_MessagesSessionFailed, (void*)fnCallback )
```

<a id="sym-1939353"></a>

## ISteamNetworkingUtils::SetConfigValueStruct

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 464 · function

```
bool ISteamNetworkingUtils::SetConfigValueStruct(const SteamNetworkingConfigValue_t & opt,ESteamNetworkingConfigScope eScopeType,intptr_t scopeObj)
```

AST · строки 464–472

```
470 Объявляет — const void *pVal = ( opt.m_eDataType == k_ESteamNetworkingConfig_String ) ? (const void *)opt.m_val.m_string : (const void *)&opt.m_val;
471 Возвращает SetConfigValue( opt.m_eValue, eScopeType, scopeObj, opt.m_eDataType, pVal )
```

<a id="sym-1939354"></a>

## SteamNetworkingIPAddr_ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 478 · prototype

```
STEAMNETWORKINGSOCKETS_INTERFACE void SteamNetworkingIPAddr_ToString(const SteamNetworkingIPAddr * pAddr,char * buf,size_t cbBuf,bool bWithPort)
```

Комментарий исходника

```
Call direct to static functions
```

<a id="sym-1939355"></a>

## SteamNetworkingIPAddr_ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 479 · prototype

```
STEAMNETWORKINGSOCKETS_INTERFACE bool SteamNetworkingIPAddr_ParseString(SteamNetworkingIPAddr * pAddr,const char * pszStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939356"></a>

## SteamNetworkingIPAddr_GetFakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 480 · prototype

```
STEAMNETWORKINGSOCKETS_INTERFACE ESteamNetworkingFakeIPType SteamNetworkingIPAddr_GetFakeIPType(const SteamNetworkingIPAddr * pAddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939357"></a>

## SteamNetworkingIdentity_ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 481 · prototype

```
STEAMNETWORKINGSOCKETS_INTERFACE void SteamNetworkingIdentity_ToString(const SteamNetworkingIdentity * pIdentity,char * buf,size_t cbBuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939358"></a>

## SteamNetworkingIdentity_ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 482 · prototype

```
STEAMNETWORKINGSOCKETS_INTERFACE bool SteamNetworkingIdentity_ParseString(SteamNetworkingIdentity * pIdentity,size_t sizeofIdentity,const char * pszStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939359"></a>

## SteamNetworkingIPAddr::ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 483 · function

```
void SteamNetworkingIPAddr::ToString(char * buf,size_t cbBuf,bool bWithPort) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ISTEAMNETWORKINGUTILS
#if defined( STEAMNETWORKINGSOCKETS_STATIC_LINK ) || defined(STEAMNETWORKINGSOCKETS_FOREXPORT) || defined( STEAMNETWORKINGSOCKETS_STANDALONELIB )
```

Передаёт управление SteamNetworkingIPAddr_ToString с аргументами  this, buf, cbBuf, bWithPort . Сам вызов записан как отдельная инструкция.

AST · строки 483–483

```
483 Вызывает SteamNetworkingIPAddr_ToString( this, buf, cbBuf, bWithPort )
```

<a id="sym-1939360"></a>

## SteamNetworkingIPAddr::ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 484 · function

```
bool SteamNetworkingIPAddr::ParseString(const char * pszStr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ISTEAMNETWORKINGUTILS
#if defined( STEAMNETWORKINGSOCKETS_STATIC_LINK ) || defined(STEAMNETWORKINGSOCKETS_FOREXPORT) || defined( STEAMNETWORKINGSOCKETS_STANDALONELIB )
```

Возвращает результат SteamNetworkingIPAddr_ParseString с аргументами  this, pszStr . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–484

```
484 Возвращает SteamNetworkingIPAddr_ParseString( this, pszStr )
```

<a id="sym-1939361"></a>

## SteamNetworkingIPAddr::GetFakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 485 · function

```
ESteamNetworkingFakeIPType SteamNetworkingIPAddr::GetFakeIPType() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ISTEAMNETWORKINGUTILS
#if defined( STEAMNETWORKINGSOCKETS_STATIC_LINK ) || defined(STEAMNETWORKINGSOCKETS_FOREXPORT) || defined( STEAMNETWORKINGSOCKETS_STANDALONELIB )
```

Возвращает результат SteamNetworkingIPAddr_GetFakeIPType с аргументами  this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–485

```
485 Возвращает SteamNetworkingIPAddr_GetFakeIPType( this )
```

<a id="sym-1939362"></a>

## SteamNetworkingIdentity::ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 486 · function

```
void SteamNetworkingIdentity::ToString(char * buf,size_t cbBuf) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ISTEAMNETWORKINGUTILS
#if defined( STEAMNETWORKINGSOCKETS_STATIC_LINK ) || defined(STEAMNETWORKINGSOCKETS_FOREXPORT) || defined( STEAMNETWORKINGSOCKETS_STANDALONELIB )
```

Передаёт управление SteamNetworkingIdentity_ToString с аргументами  this, buf, cbBuf . Сам вызов записан как отдельная инструкция.

AST · строки 486–486

```
486 Вызывает SteamNetworkingIdentity_ToString( this, buf, cbBuf )
```

<a id="sym-1939363"></a>

## SteamNetworkingIdentity::ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 487 · function

```
bool SteamNetworkingIdentity::ParseString(const char * pszStr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ISTEAMNETWORKINGUTILS
#if defined( STEAMNETWORKINGSOCKETS_STATIC_LINK ) || defined(STEAMNETWORKINGSOCKETS_FOREXPORT) || defined( STEAMNETWORKINGSOCKETS_STANDALONELIB )
```

AST · строки 487–487

```
487 Возвращает SteamNetworkingIdentity_ParseString( this, sizeof(*this), pszStr )
```

<a id="sym-1939364"></a>

## SteamNetworkingIPAddr::ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 491 · function

```
void SteamNetworkingIPAddr::ToString(char * buf,size_t cbBuf,bool bWithPort) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ISTEAMNETWORKINGUTILS
#if defined( STEAMNETWORKINGSOCKETS_STATIC_LINK ) || defined(STEAMNETWORKINGSOCKETS_FOREXPORT) || defined( STEAMNETWORKINGSOCKETS_STANDALONELIB ) → #elif defined( STEAMNETWORKINGSOCKETS_STEAMAPI )
```

AST · строки 491–491

```
491 Вызывает SteamNetworkingUtils()->SteamNetworkingIPAddr_ToString( *this, buf, cbBuf, bWithPort )
```

<a id="sym-1939365"></a>

## SteamNetworkingIPAddr::ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 492 · function

```
bool SteamNetworkingIPAddr::ParseString(const char * pszStr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ISTEAMNETWORKINGUTILS
#if defined( STEAMNETWORKINGSOCKETS_STATIC_LINK ) || defined(STEAMNETWORKINGSOCKETS_FOREXPORT) || defined( STEAMNETWORKINGSOCKETS_STANDALONELIB ) → #elif defined( STEAMNETWORKINGSOCKETS_STEAMAPI )
```

AST · строки 492–492

```
492 Возвращает SteamNetworkingUtils()->SteamNetworkingIPAddr_ParseString( this, pszStr )
```

<a id="sym-1939366"></a>

## SteamNetworkingIPAddr::GetFakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 493 · function

```
ESteamNetworkingFakeIPType SteamNetworkingIPAddr::GetFakeIPType() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ISTEAMNETWORKINGUTILS
#if defined( STEAMNETWORKINGSOCKETS_STATIC_LINK ) || defined(STEAMNETWORKINGSOCKETS_FOREXPORT) || defined( STEAMNETWORKINGSOCKETS_STANDALONELIB ) → #elif defined( STEAMNETWORKINGSOCKETS_STEAMAPI )
```

AST · строки 493–493

```
493 Возвращает SteamNetworkingUtils()->SteamNetworkingIPAddr_GetFakeIPType( *this )
```

<a id="sym-1939367"></a>

## SteamNetworkingIdentity::ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 494 · function

```
void SteamNetworkingIdentity::ToString(char * buf,size_t cbBuf) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ISTEAMNETWORKINGUTILS
#if defined( STEAMNETWORKINGSOCKETS_STATIC_LINK ) || defined(STEAMNETWORKINGSOCKETS_FOREXPORT) || defined( STEAMNETWORKINGSOCKETS_STANDALONELIB ) → #elif defined( STEAMNETWORKINGSOCKETS_STEAMAPI )
```

AST · строки 494–494

```
494 Вызывает SteamNetworkingUtils()->SteamNetworkingIdentity_ToString( *this, buf, cbBuf )
```

<a id="sym-1939368"></a>

## SteamNetworkingIdentity::ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamnetworkingutils.h, строка 495 · function

```
bool SteamNetworkingIdentity::ParseString(const char * pszStr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ISTEAMNETWORKINGUTILS
#if defined( STEAMNETWORKINGSOCKETS_STATIC_LINK ) || defined(STEAMNETWORKINGSOCKETS_FOREXPORT) || defined( STEAMNETWORKINGSOCKETS_STANDALONELIB ) → #elif defined( STEAMNETWORKINGSOCKETS_STEAMAPI )
```

AST · строки 495–495

```
495 Возвращает SteamNetworkingUtils()->SteamNetworkingIdentity_ParseString( this, pszStr )
```

<a id="sym-1939369"></a>

## ISteamParentalSettings::BIsParentalLockEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamparentalsettings.h, строка 43 · prototype

```
bool ISteamParentalSettings::BIsParentalLockEnabled()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939370"></a>

## ISteamParentalSettings::BIsParentalLockLocked

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamparentalsettings.h, строка 44 · prototype

```
bool ISteamParentalSettings::BIsParentalLockLocked()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939371"></a>

## ISteamParentalSettings::BIsAppBlocked

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamparentalsettings.h, строка 46 · prototype

```
bool ISteamParentalSettings::BIsAppBlocked(AppId_t nAppID)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939372"></a>

## ISteamParentalSettings::BIsAppInBlockList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamparentalsettings.h, строка 47 · prototype

```
bool ISteamParentalSettings::BIsAppInBlockList(AppId_t nAppID)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939373"></a>

## ISteamParentalSettings::BIsFeatureBlocked

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamparentalsettings.h, строка 49 · prototype

```
bool ISteamParentalSettings::BIsFeatureBlocked(EParentalFeature eFeature)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939374"></a>

## ISteamParentalSettings::BIsFeatureInBlockList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamparentalsettings.h, строка 50 · prototype

```
bool ISteamParentalSettings::BIsFeatureInBlockList(EParentalFeature eFeature)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939375"></a>

## SteamParentalSettings

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamparentalsettings.h, строка 56 · prototype

```
ISteamParentalSettings * SteamParentalSettings()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939376"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamparentalsettings.h, строка 57 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamParentalSettings *,SteamParentalSettings,STEAMPARENTALSETTINGS_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939377"></a>

## ISteamPS3OverlayRenderHost::DrawTexturedRect

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamps3overlayrenderer.h, строка 50 · prototype

```
void ISteamPS3OverlayRenderHost::DrawTexturedRect(int x0,int y0,int x1,int y1,float u0,float v0,float u1,float v1,int32 iTextureID,DWORD colorStart,DWORD colorEnd,EOverlayGradientDirection eDirection)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939378"></a>

## ISteamPS3OverlayRenderHost::LoadOrUpdateTexture

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamps3overlayrenderer.h, строка 53 · prototype

```
void ISteamPS3OverlayRenderHost::LoadOrUpdateTexture(int32 iTextureID,bool bIsFullTexture,int x0,int y0,uint32 uWidth,uint32 uHeight,int32 iBytes,char * pData)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939379"></a>

## ISteamPS3OverlayRenderHost::DeleteTexture

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamps3overlayrenderer.h, строка 56 · prototype

```
void ISteamPS3OverlayRenderHost::DeleteTexture(int32 iTextureID)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939380"></a>

## ISteamPS3OverlayRenderHost::DeleteAllTextures

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamps3overlayrenderer.h, строка 59 · prototype

```
void ISteamPS3OverlayRenderHost::DeleteAllTextures()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939381"></a>

## ISteamPS3OverlayRender::BHostInitialize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamps3overlayrenderer.h, строка 71 · prototype

```
bool ISteamPS3OverlayRender::BHostInitialize(uint32 unScreenWidth,uint32 unScreenHeight,uint32 unRefreshRate,ISteamPS3OverlayRenderHost * pRenderHost,void * CellFontLib)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939382"></a>

## ISteamPS3OverlayRender::Render

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamps3overlayrenderer.h, строка 74 · prototype

```
void ISteamPS3OverlayRender::Render()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939383"></a>

## ISteamPS3OverlayRender::BHandleCellPadData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamps3overlayrenderer.h, строка 81 · prototype

```
bool ISteamPS3OverlayRender::BHandleCellPadData(const CellPadData & padData)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939384"></a>

## ISteamPS3OverlayRender::BResetInputState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamps3overlayrenderer.h, строка 87 · prototype

```
bool ISteamPS3OverlayRender::BResetInputState()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939385"></a>

## ISteamRemotePlay::GetSessionCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 280 · prototype

```
uint32 ISteamRemotePlay::GetSessionCount()
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939386"></a>

## ISteamRemotePlay::GetSessionID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 283 · prototype

```
RemotePlaySessionID_t ISteamRemotePlay::GetSessionID(int iSessionIndex)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939387"></a>

## ISteamRemotePlay::BSessionRemotePlayTogether

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 286 · prototype

```
bool ISteamRemotePlay::BSessionRemotePlayTogether(RemotePlaySessionID_t unSessionID)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939388"></a>

## ISteamRemotePlay::GetSessionSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 289 · prototype

```
CSteamID ISteamRemotePlay::GetSessionSteamID(RemotePlaySessionID_t unSessionID)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939389"></a>

## ISteamRemotePlay::GetSessionGuestID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 293 · prototype

```
uint32 ISteamRemotePlay::GetSessionGuestID(RemotePlaySessionID_t unSessionID)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939390"></a>

## ISteamRemotePlay::GetSmallSessionAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 297 · prototype

```
int ISteamRemotePlay::GetSmallSessionAvatar(RemotePlaySessionID_t unSessionID)
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939391"></a>

## ISteamRemotePlay::GetMediumSessionAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 301 · prototype

```
int ISteamRemotePlay::GetMediumSessionAvatar(RemotePlaySessionID_t unSessionID)
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939392"></a>

## ISteamRemotePlay::GetLargeSessionAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 305 · prototype

```
int ISteamRemotePlay::GetLargeSessionAvatar(RemotePlaySessionID_t unSessionID)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939393"></a>

## ISteamRemotePlay::GetSessionClientName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 309 · prototype

```
const char * ISteamRemotePlay::GetSessionClientName(RemotePlaySessionID_t unSessionID)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939394"></a>

## ISteamRemotePlay::GetSessionClientFormFactor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 312 · prototype

```
ESteamDeviceFormFactor ISteamRemotePlay::GetSessionClientFormFactor(RemotePlaySessionID_t unSessionID)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939395"></a>

## ISteamRemotePlay::BGetSessionClientResolution

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 316 · prototype

```
bool ISteamRemotePlay::BGetSessionClientResolution(RemotePlaySessionID_t unSessionID,int * pnResolutionX,int * pnResolutionY)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939396"></a>

## ISteamRemotePlay::ShowRemotePlayTogetherUI

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 320 · prototype

```
bool ISteamRemotePlay::ShowRemotePlayTogetherUI()
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939397"></a>

## ISteamRemotePlay::BSendRemotePlayTogetherInvite

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 324 · prototype

```
bool ISteamRemotePlay::BSendRemotePlayTogetherInvite(CSteamID steamIDFriend)
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939398"></a>

## ISteamRemotePlay::BEnableRemotePlayTogetherDirectInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 327 · prototype

```
bool ISteamRemotePlay::BEnableRemotePlayTogetherDirectInput()
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939399"></a>

## ISteamRemotePlay::DisableRemotePlayTogetherDirectInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 330 · prototype

```
void ISteamRemotePlay::DisableRemotePlayTogetherDirectInput()
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939400"></a>

## ISteamRemotePlay::GetInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 337 · prototype

```
uint32 ISteamRemotePlay::GetInput(RemotePlayInput_t * pInput,uint32 unMaxEvents)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939401"></a>

## ISteamRemotePlay::SetMouseVisibility

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 341 · prototype

```
void ISteamRemotePlay::SetMouseVisibility(RemotePlaySessionID_t unSessionID,bool bVisible)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939402"></a>

## ISteamRemotePlay::SetMousePosition

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 349 · prototype

```
void ISteamRemotePlay::SetMousePosition(RemotePlaySessionID_t unSessionID,float flNormalizedX,float flNormalizedY)
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939403"></a>

## ISteamRemotePlay::CreateMouseCursor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 361 · prototype

```
RemotePlayCursorID_t ISteamRemotePlay::CreateMouseCursor(int nWidth,int nHeight,int nHotX,int nHotY,const void * pBGRA,int nPitch=0)
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939404"></a>

## ISteamRemotePlay::SetMouseCursor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 367 · prototype

```
void ISteamRemotePlay::SetMouseCursor(RemotePlaySessionID_t unSessionID,RemotePlayCursorID_t unCursorID)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939405"></a>

## SteamRemotePlay

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 373 · prototype

```
ISteamRemotePlay * SteamRemotePlay()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939406"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremoteplay.h, строка 374 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamRemotePlay *,SteamRemotePlay,STEAMREMOTEPLAY_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939407"></a>

## ISteamRemoteStorage::FileWrite

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 198 · prototype

```
bool ISteamRemoteStorage::FileWrite(const char * pchFile,const void * pvData,int32 cubData)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939408"></a>

## ISteamRemoteStorage::FileRead

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 199 · prototype

```
int32 ISteamRemoteStorage::FileRead(const char * pchFile,void * pvData,int32 cubDataToRead)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939409"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 201 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageFileWriteAsyncComplete_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939410"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 204 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageFileReadAsyncComplete_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939411"></a>

## ISteamRemoteStorage::FileReadAsyncComplete

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 206 · prototype

```
bool ISteamRemoteStorage::FileReadAsyncComplete(SteamAPICall_t hReadCall,void * pvBuffer,uint32 cubToRead)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939412"></a>

## ISteamRemoteStorage::FileForget

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 208 · prototype

```
bool ISteamRemoteStorage::FileForget(const char * pchFile)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939413"></a>

## ISteamRemoteStorage::FileDelete

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 209 · prototype

```
bool ISteamRemoteStorage::FileDelete(const char * pchFile)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939414"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 210 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageFileShareResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939415"></a>

## ISteamRemoteStorage::SetSyncPlatforms

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 212 · prototype

```
bool ISteamRemoteStorage::SetSyncPlatforms(const char * pchFile,ERemoteStoragePlatform eRemoteStoragePlatform)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939416"></a>

## ISteamRemoteStorage::FileWriteStreamOpen

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 215 · prototype

```
UGCFileWriteStreamHandle_t ISteamRemoteStorage::FileWriteStreamOpen(const char * pchFile)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939417"></a>

## ISteamRemoteStorage::FileWriteStreamWriteChunk

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 216 · prototype

```
bool ISteamRemoteStorage::FileWriteStreamWriteChunk(UGCFileWriteStreamHandle_t writeHandle,const void * pvData,int32 cubData)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939418"></a>

## ISteamRemoteStorage::FileWriteStreamClose

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 217 · prototype

```
bool ISteamRemoteStorage::FileWriteStreamClose(UGCFileWriteStreamHandle_t writeHandle)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939419"></a>

## ISteamRemoteStorage::FileWriteStreamCancel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 218 · prototype

```
bool ISteamRemoteStorage::FileWriteStreamCancel(UGCFileWriteStreamHandle_t writeHandle)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939420"></a>

## ISteamRemoteStorage::FileExists

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 221 · prototype

```
bool ISteamRemoteStorage::FileExists(const char * pchFile)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939421"></a>

## ISteamRemoteStorage::FilePersisted

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 222 · prototype

```
bool ISteamRemoteStorage::FilePersisted(const char * pchFile)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939422"></a>

## ISteamRemoteStorage::GetFileSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 223 · prototype

```
int32 ISteamRemoteStorage::GetFileSize(const char * pchFile)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939423"></a>

## ISteamRemoteStorage::GetFileTimestamp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 224 · prototype

```
int64 ISteamRemoteStorage::GetFileTimestamp(const char * pchFile)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939424"></a>

## ISteamRemoteStorage::GetSyncPlatforms

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 225 · prototype

```
ERemoteStoragePlatform ISteamRemoteStorage::GetSyncPlatforms(const char * pchFile)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939425"></a>

## ISteamRemoteStorage::GetFileCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 228 · prototype

```
int32 ISteamRemoteStorage::GetFileCount()
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939426"></a>

## ISteamRemoteStorage::GetFileNameAndSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 229 · prototype

```
const char * ISteamRemoteStorage::GetFileNameAndSize(int iFile,int32 * pnFileSizeInBytes)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939427"></a>

## ISteamRemoteStorage::GetQuota

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 232 · prototype

```
bool ISteamRemoteStorage::GetQuota(uint64 * pnTotalBytes,uint64 * puAvailableBytes)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939428"></a>

## ISteamRemoteStorage::IsCloudEnabledForAccount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 233 · prototype

```
bool ISteamRemoteStorage::IsCloudEnabledForAccount()
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939429"></a>

## ISteamRemoteStorage::IsCloudEnabledForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 234 · prototype

```
bool ISteamRemoteStorage::IsCloudEnabledForApp()
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939430"></a>

## ISteamRemoteStorage::SetCloudEnabledForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 235 · prototype

```
void ISteamRemoteStorage::SetCloudEnabledForApp(bool bEnabled)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939431"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 242 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageDownloadUGCResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Downloads a UGC file.  A priority value of 0 will download the file immediately,
otherwise it will wait to download the file until all downloads with a lower priority
value are completed.  Downloads with equal priority will occur simultaneously.
```

<a id="sym-1939432"></a>

## ISteamRemoteStorage::GetUGCDownloadProgress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 247 · prototype

```
bool ISteamRemoteStorage::GetUGCDownloadProgress(UGCHandle_t hContent,int32 * pnBytesDownloaded,int32 * pnBytesExpected)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939433"></a>

## ISteamRemoteStorage::GetUGCDetails

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 250 · prototype

```
bool ISteamRemoteStorage::GetUGCDetails(UGCHandle_t hContent,AppId_t * pnAppID,STEAM_OUT_STRING ()char ** ppchName,int32 * pnFileSizeInBytes,STEAM_OUT_STRUCT ()CSteamID * pSteamIDOwner)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939434"></a>

## ISteamRemoteStorage::UGCRead

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 258 · prototype

```
int32 ISteamRemoteStorage::UGCRead(UGCHandle_t hContent,void * pvData,int32 cubDataToRead,uint32 cOffset,EUGCReadAction eAction)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939435"></a>

## ISteamRemoteStorage::GetCachedUGCCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 261 · prototype

```
int32 ISteamRemoteStorage::GetCachedUGCCount()
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939436"></a>

## ISteamRemoteStorage::GetCachedUGCHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 262 · prototype

```
UGCHandle_t ISteamRemoteStorage::GetCachedUGCHandle(int32 iCachedContent)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939437"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 265 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStoragePublishFileProgress_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
publishing UGC
```

<a id="sym-1939438"></a>

## ISteamRemoteStorage::CreatePublishedFileUpdateRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 267 · prototype

```
PublishedFileUpdateHandle_t ISteamRemoteStorage::CreatePublishedFileUpdateRequest(PublishedFileId_t unPublishedFileId)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939439"></a>

## ISteamRemoteStorage::UpdatePublishedFileFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 268 · prototype

```
bool ISteamRemoteStorage::UpdatePublishedFileFile(PublishedFileUpdateHandle_t updateHandle,const char * pchFile)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939440"></a>

## ISteamRemoteStorage::UpdatePublishedFilePreviewFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 269 · prototype

```
bool ISteamRemoteStorage::UpdatePublishedFilePreviewFile(PublishedFileUpdateHandle_t updateHandle,const char * pchPreviewFile)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939441"></a>

## ISteamRemoteStorage::UpdatePublishedFileTitle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 270 · prototype

```
bool ISteamRemoteStorage::UpdatePublishedFileTitle(PublishedFileUpdateHandle_t updateHandle,const char * pchTitle)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939442"></a>

## ISteamRemoteStorage::UpdatePublishedFileDescription

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 271 · prototype

```
bool ISteamRemoteStorage::UpdatePublishedFileDescription(PublishedFileUpdateHandle_t updateHandle,const char * pchDescription)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939443"></a>

## ISteamRemoteStorage::UpdatePublishedFileVisibility

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 272 · prototype

```
bool ISteamRemoteStorage::UpdatePublishedFileVisibility(PublishedFileUpdateHandle_t updateHandle,ERemoteStoragePublishedFileVisibility eVisibility)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939444"></a>

## ISteamRemoteStorage::UpdatePublishedFileTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 273 · prototype

```
bool ISteamRemoteStorage::UpdatePublishedFileTags(PublishedFileUpdateHandle_t updateHandle,SteamParamStringArray_t * pTags)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939445"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 274 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageUpdatePublishedFileResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939446"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 279 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageGetPublishedFileDetailsResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Gets published file details for the given publishedfileid.  If unMaxSecondsOld is greater than 0,
cached data may be returned, depending on how long ago it was cached.  A value of 0 will force a refresh.
A value of k_WorkshopForceLoadPublishedFileDetailsFromCache will use cached data if it exists, no matter how old it is.
```

<a id="sym-1939447"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 281 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageDeletePublishedFileResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939448"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 284 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageEnumerateUserPublishedFilesResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
enumerate the files that the current user published with this app
```

<a id="sym-1939449"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 286 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageSubscribePublishedFileResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939450"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 288 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageEnumerateUserSubscribedFilesResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939451"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 290 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageUnsubscribePublishedFileResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939452"></a>

## ISteamRemoteStorage::UpdatePublishedFileSetChangeDescription

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 292 · prototype

```
bool ISteamRemoteStorage::UpdatePublishedFileSetChangeDescription(PublishedFileUpdateHandle_t updateHandle,const char * pchChangeDescription)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939453"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 293 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageGetPublishedItemVoteDetailsResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939454"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 295 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageUpdateUserPublishedItemVoteResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939455"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 297 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageGetPublishedItemVoteDetailsResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939456"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 299 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageEnumerateUserPublishedFilesResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939457"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 301 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStoragePublishFileProgress_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939458"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 303 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageSetUserPublishedFileActionResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939459"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 305 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageEnumeratePublishedFilesByUserActionResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939460"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 308 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageEnumerateWorkshopFilesResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
this method enumerates the public view of workshop files
```

<a id="sym-1939461"></a>

## ISteamRemoteStorage::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 311 · prototype

```
ISteamRemoteStorage::STEAM_CALL_RESULT(RemoteStorageDownloadUGCResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939462"></a>

## ISteamRemoteStorage::GetLocalFileChangeCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 315 · prototype

```
int32 ISteamRemoteStorage::GetLocalFileChangeCount()
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939463"></a>

## ISteamRemoteStorage::GetLocalFileChange

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 316 · prototype

```
const char * ISteamRemoteStorage::GetLocalFileChange(int iFile,ERemoteStorageLocalFileChange * pEChangeType,ERemoteStorageFilePathType * pEFilePathType)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939464"></a>

## ISteamRemoteStorage::BeginFileWriteBatch

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 320 · prototype

```
bool ISteamRemoteStorage::BeginFileWriteBatch()
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939465"></a>

## ISteamRemoteStorage::EndFileWriteBatch

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 321 · prototype

```
bool ISteamRemoteStorage::EndFileWriteBatch()
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939466"></a>

## SteamRemoteStorage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 327 · prototype

```
ISteamRemoteStorage * SteamRemoteStorage()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939467"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamremotestorage.h, строка 328 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamRemoteStorage *,SteamRemoteStorage,STEAMREMOTESTORAGE_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939468"></a>

## ISteamScreenshots::WriteScreenshot

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 46 · prototype

```
ScreenshotHandle ISteamScreenshots::WriteScreenshot(void * pubRGB,uint32 cubRGB,int nWidth,int nHeight)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939469"></a>

## ISteamScreenshots::AddScreenshotToLibrary

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 52 · prototype

```
ScreenshotHandle ISteamScreenshots::AddScreenshotToLibrary(const char * pchFilename,const char * pchThumbnailFilename,int nWidth,int nHeight)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939470"></a>

## ISteamScreenshots::TriggerScreenshot

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 55 · prototype

```
void ISteamScreenshots::TriggerScreenshot()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939471"></a>

## ISteamScreenshots::HookScreenshots

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 60 · prototype

```
void ISteamScreenshots::HookScreenshots(bool bHook)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939472"></a>

## ISteamScreenshots::SetLocation

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 63 · prototype

```
bool ISteamScreenshots::SetLocation(ScreenshotHandle hScreenshot,const char * pchLocation)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939473"></a>

## ISteamScreenshots::TagUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 66 · prototype

```
bool ISteamScreenshots::TagUser(ScreenshotHandle hScreenshot,CSteamID steamID)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939474"></a>

## ISteamScreenshots::TagPublishedFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 69 · prototype

```
bool ISteamScreenshots::TagPublishedFile(ScreenshotHandle hScreenshot,PublishedFileId_t unPublishedFileID)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939475"></a>

## ISteamScreenshots::IsScreenshotsHooked

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 72 · prototype

```
bool ISteamScreenshots::IsScreenshotsHooked()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939476"></a>

## ISteamScreenshots::AddVRScreenshotToLibrary

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 79 · prototype

```
ScreenshotHandle ISteamScreenshots::AddVRScreenshotToLibrary(EVRScreenshotType eType,const char * pchFilename,const char * pchVRFilename)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939477"></a>

## SteamScreenshots

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 85 · prototype

```
ISteamScreenshots * SteamScreenshots()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939478"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamscreenshots.h, строка 86 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamScreenshots *,SteamScreenshots,STEAMSCREENSHOTS_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939479"></a>

## ISteamTimeline::SetTimelineTooltip

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 79 · prototype

```
void ISteamTimeline::SetTimelineTooltip(const char * pchDescription,float flTimeDelta)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939480"></a>

## ISteamTimeline::ClearTimelineTooltip

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 80 · prototype

```
void ISteamTimeline::ClearTimelineTooltip(float flTimeDelta)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939481"></a>

## ISteamTimeline::SetTimelineGameMode

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 83 · prototype

```
void ISteamTimeline::SetTimelineGameMode(ETimelineGameMode eMode)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939482"></a>

## ISteamTimeline::AddInstantaneousTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 137 · prototype

```
TimelineEventHandle_t ISteamTimeline::AddInstantaneousTimelineEvent(const char * pchTitle,const char * pchDescription,const char * pchIcon,uint32 unIconPriority,float flStartOffsetSeconds=0.f,ETimelineEventClipPriority ePossibleClip=k_ETimelineEventClipPriority_None)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939483"></a>

## ISteamTimeline::AddRangeTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 138 · prototype

```
TimelineEventHandle_t ISteamTimeline::AddRangeTimelineEvent(const char * pchTitle,const char * pchDescription,const char * pchIcon,uint32 unIconPriority,float flStartOffsetSeconds=0.f,float flDuration=0.f,ETimelineEventClipPriority ePossibleClip=k_ETimelineEventClipPriority_None)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939484"></a>

## ISteamTimeline::StartRangeTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 142 · prototype

```
TimelineEventHandle_t ISteamTimeline::StartRangeTimelineEvent(const char * pchTitle,const char * pchDescription,const char * pchIcon,uint32 unPriority,float flStartOffsetSeconds,ETimelineEventClipPriority ePossibleClip)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939485"></a>

## ISteamTimeline::UpdateRangeTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 145 · prototype

```
void ISteamTimeline::UpdateRangeTimelineEvent(TimelineEventHandle_t ulEvent,const char * pchTitle,const char * pchDescription,const char * pchIcon,uint32 unPriority,ETimelineEventClipPriority ePossibleClip)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939486"></a>

## ISteamTimeline::EndRangeTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 148 · prototype

```
void ISteamTimeline::EndRangeTimelineEvent(TimelineEventHandle_t ulEvent,float flEndOffsetSeconds)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939487"></a>

## ISteamTimeline::RemoveTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 153 · prototype

```
void ISteamTimeline::RemoveTimelineEvent(TimelineEventHandle_t ulEvent)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939488"></a>

## ISteamTimeline::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 156 · prototype

```
ISteamTimeline::STEAM_CALL_RESULT(SteamTimelineEventRecordingExists_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
add a tag to whatever time range is represented by the event
```

<a id="sym-1939489"></a>

## ISteamTimeline::StartGamePhase

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 196 · prototype

```
void ISteamTimeline::StartGamePhase()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939490"></a>

## ISteamTimeline::EndGamePhase

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 197 · prototype

```
void ISteamTimeline::EndGamePhase()
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939491"></a>

## ISteamTimeline::SetGamePhaseID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 200 · prototype

```
void ISteamTimeline::SetGamePhaseID(const char * pchPhaseID)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939492"></a>

## ISteamTimeline::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 201 · prototype

```
ISteamTimeline::STEAM_CALL_RESULT(SteamTimelineGamePhaseRecordingExists_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939493"></a>

## ISteamTimeline::AddGamePhaseTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 205 · prototype

```
void ISteamTimeline::AddGamePhaseTag(const char * pchTagName,const char * pchTagIcon,const char * pchTagGroup,uint32 unPriority)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939494"></a>

## ISteamTimeline::SetGamePhaseAttribute

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 208 · prototype

```
void ISteamTimeline::SetGamePhaseAttribute(const char * pchAttributeGroup,const char * pchAttributeValue,uint32 unPriority)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939495"></a>

## ISteamTimeline::OpenOverlayToGamePhase

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 216 · prototype

```
void ISteamTimeline::OpenOverlayToGamePhase(const char * pchPhaseID)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939496"></a>

## ISteamTimeline::OpenOverlayToTimelineEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 222 · prototype

```
void ISteamTimeline::OpenOverlayToTimelineEvent(const TimelineEventHandle_t ulEvent)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939497"></a>

## SteamTimeline

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 229 · prototype

```
ISteamTimeline * SteamTimeline()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939498"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamtimeline.h, строка 230 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamTimeline *,SteamTimeline,STEAMTIMELINE_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939499"></a>

## ISteamUGC::CreateQueryUserUGCRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 217 · prototype

```
UGCQueryHandle_t ISteamUGC::CreateQueryUserUGCRequest(AccountID_t unAccountID,EUserUGCList eListType,EUGCMatchingUGCType eMatchingUGCType,EUserUGCListSortOrder eSortOrder,AppId_t nCreatorAppID,AppId_t nConsumerAppID,uint32 unPage)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939500"></a>

## ISteamUGC::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 220 · prototype

```
ISteamUGC::STEAM_FLAT_NAME(CreateQueryAllUGCRequestPage)
```

[Одноимённые определения макроса](macros.md#macro-1844)

Комментарий исходника

```
Query for all matching UGC. Creator app id or consumer app id must be valid and be set to the current running app. unPage should start at 1.
```

<a id="sym-1939501"></a>

## ISteamUGC::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 224 · prototype

```
ISteamUGC::STEAM_FLAT_NAME(CreateQueryAllUGCRequestCursor)
```

[Одноимённые определения макроса](macros.md#macro-1844)

Комментарий исходника

```
Query for all matching UGC using the new deep paging interface. Creator app id or consumer app id must be valid and be set to the current running app. pchCursor should be set to NULL or "*" to get the first result set.
```

<a id="sym-1939502"></a>

## ISteamUGC::CreateQueryUGCDetailsRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 228 · prototype

```
UGCQueryHandle_t ISteamUGC::CreateQueryUGCDetailsRequest(PublishedFileId_t * pvecPublishedFileID,uint32 unNumPublishedFileIDs)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939503"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 231 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(SteamUGCQueryCompleted_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Send the query to Steam
```

<a id="sym-1939504"></a>

## ISteamUGC::GetQueryUGCResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 235 · prototype

```
bool ISteamUGC::GetQueryUGCResult(UGCQueryHandle_t handle,uint32 index,SteamUGCDetails_t * pDetails)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939505"></a>

## ISteamUGC::GetQueryUGCNumTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 236 · prototype

```
uint32 ISteamUGC::GetQueryUGCNumTags(UGCQueryHandle_t handle,uint32 index)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939506"></a>

## ISteamUGC::GetQueryUGCTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 237 · prototype

```
bool ISteamUGC::GetQueryUGCTag(UGCQueryHandle_t handle,uint32 index,uint32 indexTag,STEAM_OUT_STRING_COUNT (cchValueSize)char * pchValue,uint32 cchValueSize)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939507"></a>

## ISteamUGC::GetQueryUGCTagDisplayName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 238 · prototype

```
bool ISteamUGC::GetQueryUGCTagDisplayName(UGCQueryHandle_t handle,uint32 index,uint32 indexTag,STEAM_OUT_STRING_COUNT (cchValueSize)char * pchValue,uint32 cchValueSize)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939508"></a>

## ISteamUGC::GetQueryUGCPreviewURL

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 239 · prototype

```
bool ISteamUGC::GetQueryUGCPreviewURL(UGCQueryHandle_t handle,uint32 index,STEAM_OUT_STRING_COUNT (cchURLSize)char * pchURL,uint32 cchURLSize)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939509"></a>

## ISteamUGC::GetQueryUGCMetadata

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 240 · prototype

```
bool ISteamUGC::GetQueryUGCMetadata(UGCQueryHandle_t handle,uint32 index,STEAM_OUT_STRING_COUNT (cchMetadatasize)char * pchMetadata,uint32 cchMetadatasize)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939510"></a>

## ISteamUGC::GetQueryUGCChildren

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 241 · prototype

```
bool ISteamUGC::GetQueryUGCChildren(UGCQueryHandle_t handle,uint32 index,PublishedFileId_t * pvecPublishedFileID,uint32 cMaxEntries)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939511"></a>

## ISteamUGC::GetQueryUGCStatistic

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 242 · prototype

```
bool ISteamUGC::GetQueryUGCStatistic(UGCQueryHandle_t handle,uint32 index,EItemStatistic eStatType,uint64 * pStatValue)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939512"></a>

## ISteamUGC::GetQueryUGCNumAdditionalPreviews

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 243 · prototype

```
uint32 ISteamUGC::GetQueryUGCNumAdditionalPreviews(UGCQueryHandle_t handle,uint32 index)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939513"></a>

## ISteamUGC::GetQueryUGCAdditionalPreview

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 244 · prototype

```
bool ISteamUGC::GetQueryUGCAdditionalPreview(UGCQueryHandle_t handle,uint32 index,uint32 previewIndex,STEAM_OUT_STRING_COUNT (cchURLSize)char * pchURLOrVideoID,uint32 cchURLSize,STEAM_OUT_STRING_COUNT (cchOriginalFileNameSize)char * pchOriginalFileName,uint32 cchOriginalFileNameSize,EItemPreviewType * pPreviewType)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939514"></a>

## ISteamUGC::GetQueryUGCNumKeyValueTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 245 · prototype

```
uint32 ISteamUGC::GetQueryUGCNumKeyValueTags(UGCQueryHandle_t handle,uint32 index)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939515"></a>

## ISteamUGC::GetQueryUGCKeyValueTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 246 · prototype

```
bool ISteamUGC::GetQueryUGCKeyValueTag(UGCQueryHandle_t handle,uint32 index,uint32 keyValueTagIndex,STEAM_OUT_STRING_COUNT (cchKeySize)char * pchKey,uint32 cchKeySize,STEAM_OUT_STRING_COUNT (cchValueSize)char * pchValue,uint32 cchValueSize)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939516"></a>

## ISteamUGC::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 249 · prototype

```
ISteamUGC::STEAM_FLAT_NAME(GetQueryFirstUGCKeyValueTag)
```

[Одноимённые определения макроса](macros.md#macro-1844)

Комментарий исходника

```
Return the first value matching the pchKey. Note that a key may map to multiple values.  Returns false if there was an error or no matching value was found.
```

<a id="sym-1939517"></a>

## ISteamUGC::GetNumSupportedGameVersions

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 253 · prototype

```
uint32 ISteamUGC::GetNumSupportedGameVersions(UGCQueryHandle_t handle,uint32 index)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939518"></a>

## ISteamUGC::GetSupportedGameVersionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 254 · prototype

```
bool ISteamUGC::GetSupportedGameVersionData(UGCQueryHandle_t handle,uint32 index,uint32 versionIndex,STEAM_OUT_STRING_COUNT (cchGameBranchSize)char * pchGameBranchMin,STEAM_OUT_STRING_COUNT (cchGameBranchSize)char * pchGameBranchMax,uint32 cchGameBranchSize)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939519"></a>

## ISteamUGC::GetQueryUGCContentDescriptors

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 256 · prototype

```
uint32 ISteamUGC::GetQueryUGCContentDescriptors(UGCQueryHandle_t handle,uint32 index,EUGCContentDescriptorID * pvecDescriptors,uint32 cMaxEntries)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939520"></a>

## ISteamUGC::ReleaseQueryUGCRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 259 · prototype

```
bool ISteamUGC::ReleaseQueryUGCRequest(UGCQueryHandle_t handle)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939521"></a>

## ISteamUGC::AddRequiredTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 262 · prototype

```
bool ISteamUGC::AddRequiredTag(UGCQueryHandle_t handle,const char * pTagName)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939522"></a>

## ISteamUGC::AddRequiredTagGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 263 · prototype

```
bool ISteamUGC::AddRequiredTagGroup(UGCQueryHandle_t handle,const SteamParamStringArray_t * pTagGroups)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939523"></a>

## ISteamUGC::AddExcludedTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 264 · prototype

```
bool ISteamUGC::AddExcludedTag(UGCQueryHandle_t handle,const char * pTagName)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939524"></a>

## ISteamUGC::SetReturnOnlyIDs

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 265 · prototype

```
bool ISteamUGC::SetReturnOnlyIDs(UGCQueryHandle_t handle,bool bReturnOnlyIDs)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939525"></a>

## ISteamUGC::SetReturnKeyValueTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 266 · prototype

```
bool ISteamUGC::SetReturnKeyValueTags(UGCQueryHandle_t handle,bool bReturnKeyValueTags)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939526"></a>

## ISteamUGC::SetReturnLongDescription

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 267 · prototype

```
bool ISteamUGC::SetReturnLongDescription(UGCQueryHandle_t handle,bool bReturnLongDescription)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939527"></a>

## ISteamUGC::SetReturnMetadata

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 268 · prototype

```
bool ISteamUGC::SetReturnMetadata(UGCQueryHandle_t handle,bool bReturnMetadata)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939528"></a>

## ISteamUGC::SetReturnChildren

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 269 · prototype

```
bool ISteamUGC::SetReturnChildren(UGCQueryHandle_t handle,bool bReturnChildren)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939529"></a>

## ISteamUGC::SetReturnAdditionalPreviews

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 270 · prototype

```
bool ISteamUGC::SetReturnAdditionalPreviews(UGCQueryHandle_t handle,bool bReturnAdditionalPreviews)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939530"></a>

## ISteamUGC::SetReturnTotalOnly

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 271 · prototype

```
bool ISteamUGC::SetReturnTotalOnly(UGCQueryHandle_t handle,bool bReturnTotalOnly)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939531"></a>

## ISteamUGC::SetReturnPlaytimeStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 272 · prototype

```
bool ISteamUGC::SetReturnPlaytimeStats(UGCQueryHandle_t handle,uint32 unDays)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939532"></a>

## ISteamUGC::SetLanguage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 273 · prototype

```
bool ISteamUGC::SetLanguage(UGCQueryHandle_t handle,const char * pchLanguage)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939533"></a>

## ISteamUGC::SetAllowCachedResponse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 274 · prototype

```
bool ISteamUGC::SetAllowCachedResponse(UGCQueryHandle_t handle,uint32 unMaxAgeSeconds)
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939534"></a>

## ISteamUGC::SetAdminQuery

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 275 · prototype

```
bool ISteamUGC::SetAdminQuery(UGCUpdateHandle_t handle,bool bAdminQuery)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939535"></a>

## ISteamUGC::SetCloudFileNameFilter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 278 · prototype

```
bool ISteamUGC::SetCloudFileNameFilter(UGCQueryHandle_t handle,const char * pMatchCloudFileName)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939536"></a>

## ISteamUGC::SetMatchAnyTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 281 · prototype

```
bool ISteamUGC::SetMatchAnyTag(UGCQueryHandle_t handle,bool bMatchAnyTag)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939537"></a>

## ISteamUGC::SetSearchText

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 282 · prototype

```
bool ISteamUGC::SetSearchText(UGCQueryHandle_t handle,const char * pSearchText)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939538"></a>

## ISteamUGC::SetRankedByTrendDays

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 283 · prototype

```
bool ISteamUGC::SetRankedByTrendDays(UGCQueryHandle_t handle,uint32 unDays)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939539"></a>

## ISteamUGC::SetTimeCreatedDateRange

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 284 · prototype

```
bool ISteamUGC::SetTimeCreatedDateRange(UGCQueryHandle_t handle,RTime32 rtStart,RTime32 rtEnd)
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939540"></a>

## ISteamUGC::SetTimeUpdatedDateRange

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 285 · prototype

```
bool ISteamUGC::SetTimeUpdatedDateRange(UGCQueryHandle_t handle,RTime32 rtStart,RTime32 rtEnd)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939541"></a>

## ISteamUGC::AddRequiredKeyValueTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 286 · prototype

```
bool ISteamUGC::AddRequiredKeyValueTag(UGCQueryHandle_t handle,const char * pKey,const char * pValue)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939542"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 289 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(SteamUGCRequestUGCDetailsResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
DEPRECATED - Use CreateQueryUGCDetailsRequest call above instead!
```

<a id="sym-1939543"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 293 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(CreateItemResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Steam Workshop Creator API
```

<a id="sym-1939544"></a>

## ISteamUGC::StartItemUpdate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 296 · prototype

```
UGCUpdateHandle_t ISteamUGC::StartItemUpdate(AppId_t nConsumerAppId,PublishedFileId_t nPublishedFileID)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939545"></a>

## ISteamUGC::SetItemTitle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 298 · prototype

```
bool ISteamUGC::SetItemTitle(UGCUpdateHandle_t handle,const char * pchTitle)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939546"></a>

## ISteamUGC::SetItemDescription

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 299 · prototype

```
bool ISteamUGC::SetItemDescription(UGCUpdateHandle_t handle,const char * pchDescription)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939547"></a>

## ISteamUGC::SetItemUpdateLanguage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 300 · prototype

```
bool ISteamUGC::SetItemUpdateLanguage(UGCUpdateHandle_t handle,const char * pchLanguage)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939548"></a>

## ISteamUGC::SetItemMetadata

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 301 · prototype

```
bool ISteamUGC::SetItemMetadata(UGCUpdateHandle_t handle,const char * pchMetaData)
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939549"></a>

## ISteamUGC::SetItemVisibility

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 302 · prototype

```
bool ISteamUGC::SetItemVisibility(UGCUpdateHandle_t handle,ERemoteStoragePublishedFileVisibility eVisibility)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939550"></a>

## ISteamUGC::SetItemTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 303 · prototype

```
bool ISteamUGC::SetItemTags(UGCUpdateHandle_t updateHandle,const SteamParamStringArray_t * pTags,bool bAllowAdminTags=false)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939551"></a>

## ISteamUGC::SetItemContent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 304 · prototype

```
bool ISteamUGC::SetItemContent(UGCUpdateHandle_t handle,const char * pszContentFolder)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939552"></a>

## ISteamUGC::SetItemPreview

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 305 · prototype

```
bool ISteamUGC::SetItemPreview(UGCUpdateHandle_t handle,const char * pszPreviewFile)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939553"></a>

## ISteamUGC::SetAllowLegacyUpload

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 306 · prototype

```
bool ISteamUGC::SetAllowLegacyUpload(UGCUpdateHandle_t handle,bool bAllowLegacyUpload)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939554"></a>

## ISteamUGC::RemoveAllItemKeyValueTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 307 · prototype

```
bool ISteamUGC::RemoveAllItemKeyValueTags(UGCUpdateHandle_t handle)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939555"></a>

## ISteamUGC::RemoveItemKeyValueTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 308 · prototype

```
bool ISteamUGC::RemoveItemKeyValueTags(UGCUpdateHandle_t handle,const char * pchKey)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939556"></a>

## ISteamUGC::AddItemKeyValueTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 309 · prototype

```
bool ISteamUGC::AddItemKeyValueTag(UGCUpdateHandle_t handle,const char * pchKey,const char * pchValue)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939557"></a>

## ISteamUGC::AddItemPreviewFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 310 · prototype

```
bool ISteamUGC::AddItemPreviewFile(UGCUpdateHandle_t handle,const char * pszPreviewFile,EItemPreviewType type)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939558"></a>

## ISteamUGC::AddItemPreviewVideo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 311 · prototype

```
bool ISteamUGC::AddItemPreviewVideo(UGCUpdateHandle_t handle,const char * pszVideoID)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939559"></a>

## ISteamUGC::UpdateItemPreviewFile

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 312 · prototype

```
bool ISteamUGC::UpdateItemPreviewFile(UGCUpdateHandle_t handle,uint32 index,const char * pszPreviewFile)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939560"></a>

## ISteamUGC::UpdateItemPreviewVideo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 313 · prototype

```
bool ISteamUGC::UpdateItemPreviewVideo(UGCUpdateHandle_t handle,uint32 index,const char * pszVideoID)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939561"></a>

## ISteamUGC::RemoveItemPreview

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 314 · prototype

```
bool ISteamUGC::RemoveItemPreview(UGCUpdateHandle_t handle,uint32 index)
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939562"></a>

## ISteamUGC::AddContentDescriptor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 315 · prototype

```
bool ISteamUGC::AddContentDescriptor(UGCUpdateHandle_t handle,EUGCContentDescriptorID descid)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939563"></a>

## ISteamUGC::RemoveContentDescriptor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 316 · prototype

```
bool ISteamUGC::RemoveContentDescriptor(UGCUpdateHandle_t handle,EUGCContentDescriptorID descid)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939564"></a>

## ISteamUGC::SetRequiredGameVersions

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 317 · prototype

```
bool ISteamUGC::SetRequiredGameVersions(UGCUpdateHandle_t handle,const char * pszGameBranchMin,const char * pszGameBranchMax)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939565"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 319 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(SubmitItemUpdateResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939566"></a>

## ISteamUGC::GetItemUpdateProgress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 321 · prototype

```
EItemUpdateStatus ISteamUGC::GetItemUpdateProgress(UGCUpdateHandle_t handle,uint64 * punBytesProcessed,uint64 * punBytesTotal)
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939567"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 324 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(SetUserItemVoteResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Steam Workshop Consumer API
```

<a id="sym-1939568"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 326 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(GetUserItemVoteResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939569"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 328 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(UserFavoriteItemsListChanged_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939570"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 330 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(UserFavoriteItemsListChanged_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939571"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 332 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(RemoteStorageSubscribePublishedFileResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939572"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 334 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(RemoteStorageUnsubscribePublishedFileResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939573"></a>

## ISteamUGC::GetNumSubscribedItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 336 · prototype

```
uint32 ISteamUGC::GetNumSubscribedItems(bool bIncludeLocallyDisabled=false)
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939574"></a>

## ISteamUGC::GetSubscribedItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 337 · prototype

```
uint32 ISteamUGC::GetSubscribedItems(PublishedFileId_t * pvecPublishedFileID,uint32 cMaxEntries,bool bIncludeLocallyDisabled=false)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939575"></a>

## ISteamUGC::GetItemState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 340 · prototype

```
uint32 ISteamUGC::GetItemState(PublishedFileId_t nPublishedFileID)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939576"></a>

## ISteamUGC::GetItemInstallInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 344 · prototype

```
bool ISteamUGC::GetItemInstallInfo(PublishedFileId_t nPublishedFileID,uint64 * punSizeOnDisk,STEAM_OUT_STRING_COUNT (cchFolderSize)char * pchFolder,uint32 cchFolderSize,uint32 * punTimeStamp)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939577"></a>

## ISteamUGC::GetItemDownloadInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 347 · prototype

```
bool ISteamUGC::GetItemDownloadInfo(PublishedFileId_t nPublishedFileID,uint64 * punBytesDownloaded,uint64 * punBytesTotal)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939578"></a>

## ISteamUGC::DownloadItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 352 · prototype

```
bool ISteamUGC::DownloadItem(PublishedFileId_t nPublishedFileID,bool bHighPriority)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939579"></a>

## ISteamUGC::BInitWorkshopForGameServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 356 · prototype

```
bool ISteamUGC::BInitWorkshopForGameServer(DepotId_t unWorkshopDepotID,const char * pszFolder)
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939580"></a>

## ISteamUGC::SuspendDownloads

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 359 · prototype

```
void ISteamUGC::SuspendDownloads(bool bSuspend)
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939581"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 362 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(StartPlaytimeTrackingResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
usage tracking
```

<a id="sym-1939582"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 364 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(StopPlaytimeTrackingResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939583"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 366 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(StopPlaytimeTrackingResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939584"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 370 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(AddUGCDependencyResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
parent-child relationship or dependency management
```

<a id="sym-1939585"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 372 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(RemoveUGCDependencyResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939586"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 376 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(AddAppDependencyResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
add/remove app dependence/requirements (usually DLC)
```

<a id="sym-1939587"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 378 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(RemoveAppDependencyResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939588"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 382 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(GetAppDependenciesResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
request app dependencies. note that whatever callback you register for GetAppDependenciesResult_t may be called multiple times
until all app dependencies have been returned
```

<a id="sym-1939589"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 386 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(DeleteItemResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
delete the item without prompting the user
```

<a id="sym-1939590"></a>

## ISteamUGC::ShowWorkshopEULA

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 390 · prototype

```
bool ISteamUGC::ShowWorkshopEULA()
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939591"></a>

## ISteamUGC::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 392 · prototype

```
ISteamUGC::STEAM_CALL_RESULT(WorkshopEULAStatus_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Retrieve information related to the user's acceptance or not of the app's specific Workshop EULA
```

<a id="sym-1939592"></a>

## ISteamUGC::GetUserContentDescriptorPreferences

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 396 · prototype

```
uint32 ISteamUGC::GetUserContentDescriptorPreferences(EUGCContentDescriptorID * pvecDescriptors,uint32 cMaxEntries)
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939593"></a>

## ISteamUGC::SetItemsDisabledLocally

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 399 · prototype

```
bool ISteamUGC::SetItemsDisabledLocally(PublishedFileId_t * pvecPublishedFileIDs,uint32 unNumPublishedFileIDs,bool bDisabledLocally)
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939594"></a>

## ISteamUGC::SetSubscriptionsLoadOrder

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 402 · prototype

```
bool ISteamUGC::SetSubscriptionsLoadOrder(PublishedFileId_t * pvecPublishedFileIDs,uint32 unNumPublishedFileIDs)
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939595"></a>

## ISteamUGC::MarkDownloadedItemAsUnused

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 405 · prototype

```
bool ISteamUGC::MarkDownloadedItemAsUnused(PublishedFileId_t nPublishedFileID)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939596"></a>

## ISteamUGC::GetNumDownloadedItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 408 · prototype

```
uint32 ISteamUGC::GetNumDownloadedItems()
```

Явное объявление · строки 408–408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939597"></a>

## ISteamUGC::GetDownloadedItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 411 · prototype

```
uint32 ISteamUGC::GetDownloadedItems(PublishedFileId_t * pvecPublishedFileIDs,uint32 cMaxEntries)
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939598"></a>

## SteamUGC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 417 · prototype

```
ISteamUGC * SteamUGC()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939599"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 418 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamUGC *,SteamUGC,STEAMUGC_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939600"></a>

## SteamGameServerUGC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 421 · prototype

```
ISteamUGC * SteamGameServerUGC()
```

Комментарий исходника

```
Global accessor for the gameserver client
```

<a id="sym-1939601"></a>

## STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamugc.h, строка 422 · prototype

```
STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR(ISteamUGC *,SteamGameServerUGC,STEAMUGC_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1842)

<a id="sym-1939602"></a>

## ISteamUser::GetHSteamUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 24 · prototype

```
HSteamUser ISteamUser::GetHSteamUser()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939603"></a>

## ISteamUser::BLoggedOn

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 29 · prototype

```
bool ISteamUser::BLoggedOn()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939604"></a>

## ISteamUser::GetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 33 · prototype

```
CSteamID ISteamUser::GetSteamID()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939605"></a>

## ISteamUser::InitiateGameConnection_DEPRECATED

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 53 · prototype

```
int ISteamUser::InitiateGameConnection_DEPRECATED(void * pAuthBlob,int cbMaxAuthBlob,CSteamID steamIDGameServer,uint32 unIPServer,uint16 usPortServer,bool bSecure)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939606"></a>

## ISteamUser::TerminateGameConnection_DEPRECATED

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 60 · prototype

```
void ISteamUser::TerminateGameConnection_DEPRECATED(uint32 unIPServer,uint16 usPortServer)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939607"></a>

## ISteamUser::TrackAppUsageEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 65 · prototype

```
void ISteamUser::TrackAppUsageEvent(CGameID gameID,int eAppUsageEvent,const char * pchExtraInfo="")
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939608"></a>

## ISteamUser::GetUserDataFolder

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 69 · prototype

```
bool ISteamUser::GetUserDataFolder(char * pchBuffer,int cubBuffer)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939609"></a>

## ISteamUser::StartVoiceRecording

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 72 · prototype

```
void ISteamUser::StartVoiceRecording()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939610"></a>

## ISteamUser::StopVoiceRecording

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 77 · prototype

```
void ISteamUser::StopVoiceRecording()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939611"></a>

## ISteamUser::GetAvailableVoice

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 83 · prototype

```
EVoiceResult ISteamUser::GetAvailableVoice(uint32 * pcbCompressed,uint32 * pcbUncompressed_Deprecated=0,uint32 nUncompressedVoiceDesiredSampleRate_Deprecated=0)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939612"></a>

## ISteamUser::GetVoice

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 106 · prototype

```
EVoiceResult ISteamUser::GetVoice(bool bWantCompressed,void * pDestBuffer,uint32 cbDestBufferSize,uint32 * nBytesWritten,bool bWantUncompressed_Deprecated=false,void * pUncompressedDestBuffer_Deprecated=0,uint32 cbUncompressedDestBufferSize_Deprecated=0,uint32 * nUncompressBytesWritten_Deprecated=0,uint32 nUncompressedVoiceDesiredSampleRate_Deprecated=0)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939613"></a>

## ISteamUser::DecompressVoice

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 114 · prototype

```
EVoiceResult ISteamUser::DecompressVoice(const void * pCompressed,uint32 cbCompressed,void * pDestBuffer,uint32 cbDestBufferSize,uint32 * nBytesWritten,uint32 nDesiredSampleRate)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939614"></a>

## ISteamUser::GetVoiceOptimalSampleRate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 123 · prototype

```
uint32 ISteamUser::GetVoiceOptimalSampleRate()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939615"></a>

## ISteamUser::GetAuthSessionTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 131 · prototype

```
HAuthTicket ISteamUser::GetAuthSessionTicket(void * pTicket,int cbMaxTicket,uint32 * pcbTicket,const SteamNetworkingIdentity * pSteamNetworkingIdentity)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939616"></a>

## ISteamUser::GetAuthTicketForWebApi

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 136 · prototype

```
HAuthTicket ISteamUser::GetAuthTicketForWebApi(const char * pchIdentity)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939617"></a>

## ISteamUser::BeginAuthSession

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 140 · prototype

```
EBeginAuthSessionResult ISteamUser::BeginAuthSession(const void * pAuthTicket,int cbAuthTicket,CSteamID steamID)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939618"></a>

## ISteamUser::EndAuthSession

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 143 · prototype

```
void ISteamUser::EndAuthSession(CSteamID steamID)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939619"></a>

## ISteamUser::CancelAuthTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 146 · prototype

```
void ISteamUser::CancelAuthTicket(HAuthTicket hAuthTicket)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939620"></a>

## ISteamUser::UserHasLicenseForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 150 · prototype

```
EUserHasLicenseForAppResult ISteamUser::UserHasLicenseForApp(CSteamID steamID,AppId_t appID)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939621"></a>

## ISteamUser::BIsBehindNAT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 154 · prototype

```
bool ISteamUser::BIsBehindNAT()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939622"></a>

## ISteamUser::AdvertiseGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 159 · prototype

```
void ISteamUser::AdvertiseGame(CSteamID steamIDGameServer,uint32 unIPServer,uint16 usPortServer)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939623"></a>

## ISteamUser::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 164 · prototype

```
ISteamUser::STEAM_CALL_RESULT(EncryptedAppTicketResponse_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Requests a ticket encrypted with an app specific shared key
pDataToInclude, cbDataToInclude will be encrypted into the ticket
( This is asynchronous, you must wait for the ticket to be completed by the server )
```

<a id="sym-1939624"></a>

## ISteamUser::GetEncryptedAppTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 173 · prototype

```
bool ISteamUser::GetEncryptedAppTicket(void * pTicket,int cbMaxTicket,uint32 * pcbTicket)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939625"></a>

## ISteamUser::GetGameBadgeLevel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 178 · prototype

```
int ISteamUser::GetGameBadgeLevel(int nSeries,bool bFoil)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939626"></a>

## ISteamUser::GetPlayerSteamLevel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 181 · prototype

```
int ISteamUser::GetPlayerSteamLevel()
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939627"></a>

## ISteamUser::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 193 · prototype

```
ISteamUser::STEAM_CALL_RESULT(StoreAuthURLResponse_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Requests a URL which authenticates an in-game browser for store check-out,
and then redirects to the specified URL. As long as the in-game browser
accepts and handles session cookies, Steam microtransaction checkout pages
will automatically recognize the user instead of presenting a login page.
The result of this API call will be a StoreAuthURLResponse_t callback.
NOTE: The URL has a very short lifetime to prevent history-snooping attacks,
so you should only call this API when you are about to launch the browser,
or else immediately navigate to the result URL using a hidden browser window.
NOTE 2: The resulting authorization cookie has an expiration time of one day,
so it would be a good idea to request and visit a new auth URL every 12 hours.
```

<a id="sym-1939628"></a>

## ISteamUser::BIsPhoneVerified

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 197 · prototype

```
bool ISteamUser::BIsPhoneVerified()
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939629"></a>

## ISteamUser::BIsTwoFactorEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 200 · prototype

```
bool ISteamUser::BIsTwoFactorEnabled()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939630"></a>

## ISteamUser::BIsPhoneIdentifying

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 203 · prototype

```
bool ISteamUser::BIsPhoneIdentifying()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939631"></a>

## ISteamUser::BIsPhoneRequiringVerification

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 206 · prototype

```
bool ISteamUser::BIsPhoneRequiringVerification()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939632"></a>

## ISteamUser::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 208 · prototype

```
ISteamUser::STEAM_CALL_RESULT(MarketEligibilityResponse_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1939633"></a>

## ISteamUser::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 212 · prototype

```
ISteamUser::STEAM_CALL_RESULT(DurationControl_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Retrieves anti indulgence / duration control for current user
```

<a id="sym-1939634"></a>

## ISteamUser::BSetDurationControlOnlineState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 218 · prototype

```
bool ISteamUser::BSetDurationControlOnlineState(EDurationControlOnlineState eNewState)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939635"></a>

## SteamUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 225 · prototype

```
ISteamUser * SteamUser()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939636"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuser.h, строка 226 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamUser *,SteamUser,STEAMUSER_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939637"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 98 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(GetStatInt32)
```

[Одноимённые определения макроса](macros.md#macro-1844)

Комментарий исходника

```
Data accessors
```

<a id="sym-1939638"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 101 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(GetStatFloat)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939639"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 105 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(SetStatInt32)
```

[Одноимённые определения макроса](macros.md#macro-1844)

Комментарий исходника

```
Set / update data
```

<a id="sym-1939640"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 108 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(SetStatFloat)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939641"></a>

## ISteamUserStats::UpdateAvgRateStat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 111 · prototype

```
bool ISteamUserStats::UpdateAvgRateStat(const char * pchName,float flCountThisSession,double dSessionLength)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939642"></a>

## ISteamUserStats::GetAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 114 · prototype

```
bool ISteamUserStats::GetAchievement(const char * pchName,bool * pbAchieved)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939643"></a>

## ISteamUserStats::SetAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 115 · prototype

```
bool ISteamUserStats::SetAchievement(const char * pchName)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939644"></a>

## ISteamUserStats::ClearAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 116 · prototype

```
bool ISteamUserStats::ClearAchievement(const char * pchName)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939645"></a>

## ISteamUserStats::GetAchievementAndUnlockTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 121 · prototype

```
bool ISteamUserStats::GetAchievementAndUnlockTime(const char * pchName,bool * pbAchieved,uint32 * punUnlockTime)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939646"></a>

## ISteamUserStats::StoreStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 130 · prototype

```
bool ISteamUserStats::StoreStats()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939647"></a>

## ISteamUserStats::GetAchievementIcon

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 138 · prototype

```
int ISteamUserStats::GetAchievementIcon(const char * pchName)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939648"></a>

## ISteamUserStats::GetAchievementDisplayAttribute

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 143 · prototype

```
const char * ISteamUserStats::GetAchievementDisplayAttribute(const char * pchName,const char * pchKey)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939649"></a>

## ISteamUserStats::IndicateAchievementProgress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 147 · prototype

```
bool ISteamUserStats::IndicateAchievementProgress(const char * pchName,uint32 nCurProgress,uint32 nMaxProgress)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939650"></a>

## ISteamUserStats::GetNumAchievements

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 151 · prototype

```
uint32 ISteamUserStats::GetNumAchievements()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939651"></a>

## ISteamUserStats::GetAchievementName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 153 · prototype

```
const char * ISteamUserStats::GetAchievementName(uint32 iAchievement)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939652"></a>

## ISteamUserStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 161 · prototype

```
ISteamUserStats::STEAM_CALL_RESULT(UserStatsReceived_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
downloads stats for the user
returns a UserStatsReceived_t received when completed
if the other user has no stats, UserStatsReceived_t.m_eResult will be set to k_EResultFail
these stats won't be auto-updated; you'll need to call RequestUserStats() again to refresh any data
```

<a id="sym-1939653"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 165 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(GetUserStatInt32)
```

[Одноимённые определения макроса](macros.md#macro-1844)

Комментарий исходника

```
requests stat information for a user, usable after a successful call to RequestUserStats()
```

<a id="sym-1939654"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 168 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(GetUserStatFloat)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939655"></a>

## ISteamUserStats::GetUserAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 171 · prototype

```
bool ISteamUserStats::GetUserAchievement(CSteamID steamIDUser,const char * pchName,bool * pbAchieved)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939656"></a>

## ISteamUserStats::GetUserAchievementAndUnlockTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 173 · prototype

```
bool ISteamUserStats::GetUserAchievementAndUnlockTime(CSteamID steamIDUser,const char * pchName,bool * pbAchieved,uint32 * punUnlockTime)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939657"></a>

## ISteamUserStats::ResetAllStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 176 · prototype

```
bool ISteamUserStats::ResetAllStats(bool bAchievementsToo)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939658"></a>

## ISteamUserStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 182 · prototype

```
ISteamUserStats::STEAM_CALL_RESULT(LeaderboardFindResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
asks the Steam back-end for a leaderboard by name, and will create it if it's not yet
This call is asynchronous, with the result returned in LeaderboardFindResult_t
```

<a id="sym-1939659"></a>

## ISteamUserStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 187 · prototype

```
ISteamUserStats::STEAM_CALL_RESULT(LeaderboardFindResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
as above, but won't create the leaderboard if it's not found
This call is asynchronous, with the result returned in LeaderboardFindResult_t
```

<a id="sym-1939660"></a>

## ISteamUserStats::GetLeaderboardName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 191 · prototype

```
const char * ISteamUserStats::GetLeaderboardName(SteamLeaderboard_t hSteamLeaderboard)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939661"></a>

## ISteamUserStats::GetLeaderboardEntryCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 194 · prototype

```
int ISteamUserStats::GetLeaderboardEntryCount(SteamLeaderboard_t hSteamLeaderboard)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939662"></a>

## ISteamUserStats::GetLeaderboardSortMethod

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 197 · prototype

```
ELeaderboardSortMethod ISteamUserStats::GetLeaderboardSortMethod(SteamLeaderboard_t hSteamLeaderboard)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939663"></a>

## ISteamUserStats::GetLeaderboardDisplayType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 200 · prototype

```
ELeaderboardDisplayType ISteamUserStats::GetLeaderboardDisplayType(SteamLeaderboard_t hSteamLeaderboard)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939664"></a>

## ISteamUserStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 210 · prototype

```
ISteamUserStats::STEAM_CALL_RESULT(LeaderboardScoresDownloaded_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Asks the Steam back-end for a set of rows in the leaderboard.
This call is asynchronous, with the result returned in LeaderboardScoresDownloaded_t
LeaderboardScoresDownloaded_t will contain a handle to pull the results from GetDownloadedLeaderboardEntries() (below)
You can ask for more entries than exist, and it will return as many as do exist.
k_ELeaderboardDataRequestGlobal requests rows in the leaderboard from the full table, with nRangeStart & nRangeEnd in the range [1, TotalEntries]
k_ELeaderboardDataRequestGlobalAroundUser requests rows around the current user, nRangeStart being negate
e.g. DownloadLeaderboardEntries( hLeaderboard, k_ELeaderboardDataRequestGlobalAroundUser, -3, 3 ) will return 7 rows, 3 before the user, 3 after
k_ELeaderboardDataRequestFriends requests all the rows for friends of the current user
```

<a id="sym-1939665"></a>

## ISteamUserStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 215 · prototype

```
ISteamUserStats::STEAM_CALL_RESULT(LeaderboardScoresDownloaded_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
as above, but downloads leaderboard entries for an arbitrary set of users - ELeaderboardDataRequest is k_ELeaderboardDataRequestUsers
if a user doesn't have a leaderboard entry, they won't be included in the result
a max of 100 users can be downloaded at a time, with only one outstanding call at a time
```

<a id="sym-1939666"></a>

## ISteamUserStats::GetDownloadedLeaderboardEntry

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 233 · prototype

```
bool ISteamUserStats::GetDownloadedLeaderboardEntry(SteamLeaderboardEntries_t hSteamLeaderboardEntries,int index,LeaderboardEntry_t * pLeaderboardEntry,int32 * pDetails,int cDetailsMax)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939667"></a>

## ISteamUserStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 239 · prototype

```
ISteamUserStats::STEAM_CALL_RESULT(LeaderboardScoreUploaded_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Uploads a user score to the Steam back-end.
This call is asynchronous, with the result returned in LeaderboardScoreUploaded_t
Details are extra game-defined information regarding how the user got that score
pScoreDetails points to an array of int32's, cScoreDetailsCount is the number of int32's in the list
```

<a id="sym-1939668"></a>

## ISteamUserStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 245 · prototype

```
ISteamUserStats::STEAM_CALL_RESULT(LeaderboardUGCSet_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Attaches a piece of user generated content the user's entry on a leaderboard.
hContent is a handle to a piece of user generated content that was shared using ISteamUserRemoteStorage::FileShare().
This call is asynchronous, with the result returned in LeaderboardUGCSet_t.
```

<a id="sym-1939669"></a>

## ISteamUserStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 250 · prototype

```
ISteamUserStats::STEAM_CALL_RESULT(NumberOfCurrentPlayers_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Retrieves the number of players currently playing your game (online + offline)
This call is asynchronous, with the result returned in NumberOfCurrentPlayers_t
```

<a id="sym-1939670"></a>

## ISteamUserStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 256 · prototype

```
ISteamUserStats::STEAM_CALL_RESULT(GlobalAchievementPercentagesReady_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Requests that Steam fetch data on the percentage of players who have received each achievement
for the game globally.
This call is asynchronous, with the result returned in GlobalAchievementPercentagesReady_t.
```

<a id="sym-1939671"></a>

## ISteamUserStats::GetMostAchievedAchievementInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 262 · prototype

```
int ISteamUserStats::GetMostAchievedAchievementInfo(char * pchName,uint32 unNameBufLen,float * pflPercent,bool * pbAchieved)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939672"></a>

## ISteamUserStats::GetNextMostAchievedAchievementInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 267 · prototype

```
int ISteamUserStats::GetNextMostAchievedAchievementInfo(int iIteratorPrevious,char * pchName,uint32 unNameBufLen,float * pflPercent,bool * pbAchieved)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939673"></a>

## ISteamUserStats::GetAchievementAchievedPercent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 270 · prototype

```
bool ISteamUserStats::GetAchievementAchievedPercent(const char * pchName,float * pflPercent)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939674"></a>

## ISteamUserStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 276 · prototype

```
ISteamUserStats::STEAM_CALL_RESULT(GlobalStatsReceived_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Requests global stats data, which is available for stats marked as "aggregated".
This call is asynchronous, with the results returned in GlobalStatsReceived_t.
nHistoryDays specifies how many days of day-by-day history to retrieve in addition
to the overall totals. The limit is 60.
```

<a id="sym-1939675"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 280 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(GetGlobalStatInt64)
```

[Одноимённые определения макроса](macros.md#macro-1844)

Комментарий исходника

```
Gets the lifetime totals for an aggregated stat
```

<a id="sym-1939676"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 283 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(GetGlobalStatDouble)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939677"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 291 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(GetGlobalStatHistoryInt64)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939678"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 294 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(GetGlobalStatHistoryDouble)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939679"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 300 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(GetAchievementProgressLimitsInt32)
```

[Одноимённые определения макроса](macros.md#macro-1844)

Комментарий исходника

```
For achievements that have related Progress stats, use this to query what the bounds of that progress are.
You may want this info to selectively call IndicateAchievementProgress when appropriate milestones of progress
have been made, to show a progress notification to the user.
```

<a id="sym-1939680"></a>

## ISteamUserStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 303 · prototype

```
ISteamUserStats::STEAM_FLAT_NAME(GetAchievementProgressLimitsFloat)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1939681"></a>

## SteamUserStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 311 · prototype

```
ISteamUserStats * SteamUserStats()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939682"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamuserstats.h, строка 312 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamUserStats *,SteamUserStats,STEAMUSERSTATS_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939683"></a>

## ISteamUtils::GetSecondsSinceAppActive

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 67 · prototype

```
uint32 ISteamUtils::GetSecondsSinceAppActive()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939684"></a>

## ISteamUtils::GetSecondsSinceComputerActive

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 68 · prototype

```
uint32 ISteamUtils::GetSecondsSinceComputerActive()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939685"></a>

## ISteamUtils::GetConnectedUniverse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 71 · prototype

```
EUniverse ISteamUtils::GetConnectedUniverse()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939686"></a>

## ISteamUtils::GetServerRealTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 74 · prototype

```
uint32 ISteamUtils::GetServerRealTime()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939687"></a>

## ISteamUtils::GetIPCountry

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 78 · prototype

```
const char * ISteamUtils::GetIPCountry()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939688"></a>

## ISteamUtils::GetImageSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 81 · prototype

```
bool ISteamUtils::GetImageSize(int iImage,uint32 * pnWidth,uint32 * pnHeight)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939689"></a>

## ISteamUtils::GetImageRGBA

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 86 · prototype

```
bool ISteamUtils::GetImageRGBA(int iImage,uint8 * pubDest,int nDestBufferSize)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939690"></a>

## ISteamUtils::STEAM_PRIVATE_API

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 89 · prototype

```
ISteamUtils::STEAM_PRIVATE_API(virtual bool GetCSERIPPort (uint32 * unIP,uint16 * usPort)=0;)
```

[Одноимённые определения макроса](macros.md#macro-1846)

Комментарий исходника

```
Deprecated.  Do not call this.
```

<a id="sym-1939691"></a>

## ISteamUtils::GetAppID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 95 · prototype

```
uint32 ISteamUtils::GetAppID()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939692"></a>

## ISteamUtils::SetOverlayNotificationPosition

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 99 · prototype

```
void ISteamUtils::SetOverlayNotificationPosition(ENotificationPosition eNotificationPosition)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939693"></a>

## ISteamUtils::IsAPICallCompleted

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 103 · prototype

```
bool ISteamUtils::IsAPICallCompleted(SteamAPICall_t hSteamAPICall,bool * pbFailed)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939694"></a>

## ISteamUtils::GetAPICallFailureReason

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 104 · prototype

```
ESteamAPICallFailure ISteamUtils::GetAPICallFailureReason(SteamAPICall_t hSteamAPICall)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939695"></a>

## ISteamUtils::GetAPICallResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 105 · prototype

```
bool ISteamUtils::GetAPICallResult(SteamAPICall_t hSteamAPICall,void * pCallback,int cubCallback,int iCallbackExpected,bool * pbFailed)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939696"></a>

## ISteamUtils::STEAM_PRIVATE_API

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 108 · prototype

```
ISteamUtils::STEAM_PRIVATE_API(virtual void RunFrame ()=0;)
```

[Одноимённые определения макроса](macros.md#macro-1846)

Комментарий исходника

```
Deprecated. Applications should use SteamAPI_RunCallbacks() instead. Game servers do not need to call this function.
```

<a id="sym-1939697"></a>

## ISteamUtils::SetWarningMessageHook

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 120 · prototype

```
void ISteamUtils::SetWarningMessageHook(SteamAPIWarningMessageHook_t pFunction)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939698"></a>

## ISteamUtils::IsOverlayEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 124 · prototype

```
bool ISteamUtils::IsOverlayEnabled()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939699"></a>

## ISteamUtils::BOverlayNeedsPresent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 135 · prototype

```
bool ISteamUtils::BOverlayNeedsPresent()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939700"></a>

## ISteamUtils::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 145 · prototype

```
ISteamUtils::STEAM_CALL_RESULT(CheckFileSignature_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Asynchronous call to check if an executable file has been signed using the public key set on the signing tab
of the partner site, for example to refuse to load modified executable files.
The result is returned in CheckFileSignature_t.
k_ECheckFileSignatureNoSignaturesFoundForThisApp - This app has not been configured on the signing tab of the partner site to enable this function.
k_ECheckFileSignatureNoSignaturesFoundForThisFile - This file is not listed on the signing tab for the partner site.
k_ECheckFileSignatureFileNotFound - The file does not exist on disk.
k_ECheckFileSignatureInvalidSignature - The file exists, and the signing tab has been set for this file, but the file is either not signed or the signature does not match.
k_ECheckFileSignatureValidSignature - The file is signed and the signature is valid.
```

<a id="sym-1939701"></a>

## ISteamUtils::ShowGamepadTextInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 149 · prototype

```
bool ISteamUtils::ShowGamepadTextInput(EGamepadTextInputMode eInputMode,EGamepadTextInputLineMode eLineInputMode,const char * pchDescription,uint32 unCharMax,const char * pchExistingText)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939702"></a>

## ISteamUtils::GetEnteredGamepadTextLength

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 152 · prototype

```
uint32 ISteamUtils::GetEnteredGamepadTextLength()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939703"></a>

## ISteamUtils::GetEnteredGamepadTextInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 153 · prototype

```
bool ISteamUtils::GetEnteredGamepadTextInput(char * pchText,uint32 cchText)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939704"></a>

## ISteamUtils::GetSteamUILanguage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 156 · prototype

```
const char * ISteamUtils::GetSteamUILanguage()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939705"></a>

## ISteamUtils::IsSteamRunningInVR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 159 · prototype

```
bool ISteamUtils::IsSteamRunningInVR()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939706"></a>

## ISteamUtils::SetOverlayNotificationInset

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 162 · prototype

```
void ISteamUtils::SetOverlayNotificationInset(int nHorizontalInset,int nVerticalInset)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939707"></a>

## ISteamUtils::IsSteamInBigPictureMode

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 167 · prototype

```
bool ISteamUtils::IsSteamInBigPictureMode()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939708"></a>

## ISteamUtils::StartVRDashboard

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 170 · prototype

```
void ISteamUtils::StartVRDashboard()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939709"></a>

## ISteamUtils::IsVRHeadsetStreamingEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 173 · prototype

```
bool ISteamUtils::IsVRHeadsetStreamingEnabled()
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939710"></a>

## ISteamUtils::SetVRHeadsetStreamingEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 180 · prototype

```
void ISteamUtils::SetVRHeadsetStreamingEnabled(bool bEnabled)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939711"></a>

## ISteamUtils::IsSteamChinaLauncher

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 183 · prototype

```
bool ISteamUtils::IsSteamChinaLauncher()
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939712"></a>

## ISteamUtils::InitFilterText

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 191 · prototype

```
bool ISteamUtils::InitFilterText(uint32 unFilterOptions=0)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939713"></a>

## ISteamUtils::FilterText

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 200 · prototype

```
int ISteamUtils::FilterText(ETextFilteringContext eContext,CSteamID sourceSteamID,const char * pchInputMessage,char * pchOutFilteredText,uint32 nByteSizeOutFilteredText)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939714"></a>

## ISteamUtils::GetIPv6ConnectivityState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 204 · prototype

```
ESteamIPv6ConnectivityState ISteamUtils::GetIPv6ConnectivityState(ESteamIPv6ConnectivityProtocol eProtocol)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939715"></a>

## ISteamUtils::IsSteamRunningOnSteamDeck

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 207 · prototype

```
bool ISteamUtils::IsSteamRunningOnSteamDeck()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939716"></a>

## ISteamUtils::ShowFloatingGamepadTextInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 211 · prototype

```
bool ISteamUtils::ShowFloatingGamepadTextInput(EFloatingGamepadTextInputMode eKeyboardMode,int nTextFieldXPosition,int nTextFieldYPosition,int nTextFieldWidth,int nTextFieldHeight)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939717"></a>

## ISteamUtils::SetGameLauncherMode

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 214 · prototype

```
void ISteamUtils::SetGameLauncherMode(bool bLauncherMode)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939718"></a>

## ISteamUtils::DismissFloatingGamepadTextInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 217 · prototype

```
bool ISteamUtils::DismissFloatingGamepadTextInput()
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939719"></a>

## ISteamUtils::DismissGamepadTextInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 220 · prototype

```
bool ISteamUtils::DismissGamepadTextInput()
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939720"></a>

## SteamUtils

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 226 · prototype

```
ISteamUtils * SteamUtils()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939721"></a>

## SteamGameServerUtils

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamutils.h, строка 230 · prototype

```
ISteamUtils * SteamGameServerUtils()
```

Комментарий исходника

```
Global accessor for the gameserver client
```

<a id="sym-1939722"></a>

## ISteamVideo::GetVideoURL

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamvideo.h, строка 32 · prototype

```
void ISteamVideo::GetVideoURL(AppId_t unVideoAppID)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939723"></a>

## ISteamVideo::IsBroadcasting

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamvideo.h, строка 35 · prototype

```
bool ISteamVideo::IsBroadcasting(int * pnNumViewers)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939724"></a>

## ISteamVideo::STEAM_CALL_BACK

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamvideo.h, строка 38 · prototype

```
ISteamVideo::STEAM_CALL_BACK(GetOPFSettingsResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1840)

Комментарий исходника

```
Get the OPF Details for 360 Video Playback
```

<a id="sym-1939725"></a>

## ISteamVideo::GetOPFStringForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamvideo.h, строка 40 · prototype

```
bool ISteamVideo::GetOPFStringForApp(AppId_t unVideoAppID,char * pchBuffer,int32 * pnBufferSize)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939726"></a>

## SteamVideo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamvideo.h, строка 48 · prototype

```
ISteamVideo * SteamVideo()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1939727"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamvideo.h, строка 49 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamVideo *,SteamVideo,STEAMVIDEO_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939728"></a>

## MatchMakingKeyValuePair_t::MatchMakingKeyValuePair_t

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 32 · function

```
MatchMakingKeyValuePair_t::MatchMakingKeyValuePair_t()
```

AST · строки 32–32

```
32 Записывает в m_szKey[0] значение m_szValue[0] = 0
```

<a id="sym-1939729"></a>

## MatchMakingKeyValuePair_t::MatchMakingKeyValuePair_t

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 33 · function

```
MatchMakingKeyValuePair_t::MatchMakingKeyValuePair_t(const char * pchKey,const char * pchValue)
```

AST · строки 33–39

```
35 Вызывает strncpy( m_szKey, pchKey, sizeof(m_szKey) )
36 Записывает в m_szKey[ sizeof( m_szKey ) - 1 ] значение '\0'
37 Вызывает strncpy( m_szValue, pchValue, sizeof(m_szValue) )
38 Записывает в m_szValue[ sizeof( m_szValue ) - 1 ] значение '\0'
```

<a id="sym-1939730"></a>

## servernetadr_t::servernetadr_t

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 58 · function

```
servernetadr_t::servernetadr_t()
```

AST · строки 58–58

```
58 Инициализирует — : m_usConnectionPort( 0 ), m_usQueryPort( 0 ), m_unIP( 0 )
58 Пустое тело функции.
```

<a id="sym-1939731"></a>

## servernetadr_t::Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 60 · prototype

```
void servernetadr_t::Init(unsigned int ip,uint16 usQueryPort,uint16 usConnectionPort)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939743)

<a id="sym-1939732"></a>

## servernetadr_t::GetQueryPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 63 · prototype

```
uint16 servernetadr_t::GetQueryPort() const
```

[Разбор связанной реализации](symbols-1940.md#sym-1939744)

Комментарий исходника

```
Access the query port.
```

<a id="sym-1939733"></a>

## servernetadr_t::SetQueryPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 64 · prototype

```
void servernetadr_t::SetQueryPort(uint16 usPort)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939745)

<a id="sym-1939734"></a>

## servernetadr_t::GetConnectionPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 67 · prototype

```
uint16 servernetadr_t::GetConnectionPort() const
```

[Разбор связанной реализации](symbols-1940.md#sym-1939746)

Комментарий исходника

```
Access the connection port.
```

<a id="sym-1939735"></a>

## servernetadr_t::SetConnectionPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 68 · prototype

```
void servernetadr_t::SetConnectionPort(uint16 usPort)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939747)

<a id="sym-1939736"></a>

## servernetadr_t::GetIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 71 · prototype

```
uint32 servernetadr_t::GetIP() const
```

[Разбор связанной реализации](symbols-1940.md#sym-1939748)

Комментарий исходника

```
Access the IP
```

<a id="sym-1939737"></a>

## servernetadr_t::SetIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 72 · prototype

```
void servernetadr_t::SetIP(uint32 unIP)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939749)

<a id="sym-1939738"></a>

## servernetadr_t::GetConnectionAddressString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 75 · prototype

```
const char * servernetadr_t::GetConnectionAddressString() const
```

[Разбор связанной реализации](symbols-1940.md#sym-1939751)

Комментарий исходника

```
This gets the 'a.b.c.d:port' string with the connection port (instead of the query port).
```

<a id="sym-1939739"></a>

## servernetadr_t::GetQueryAddressString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 76 · prototype

```
const char * servernetadr_t::GetQueryAddressString() const
```

[Разбор связанной реализации](symbols-1940.md#sym-1939752)

<a id="sym-1939740"></a>

## servernetadr_t::operator <

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 79 · prototype

```
bool servernetadr_t::operator <(const servernetadr_t & netadr) const
```

[Разбор связанной реализации](symbols-1940.md#sym-1939753)

Комментарий исходника

```
Comparison operators and functions.
```

<a id="sym-1939741"></a>

## servernetadr_t::operator =

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 80 · function

```
void servernetadr_t::operator =(const servernetadr_t & that)
```

AST · строки 80–85

```
82 Записывает в m_usConnectionPort значение that.m_usConnectionPort
83 Записывает в m_usQueryPort значение that.m_usQueryPort
84 Записывает в m_unIP значение that.m_unIP
```

<a id="sym-1939742"></a>

## servernetadr_t::ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 89 · prototype

```
const char * servernetadr_t::ToString(uint32 unIP,uint16 usPort) const
```

[Разбор связанной реализации](symbols-1940.md#sym-1939750)

<a id="sym-1939743"></a>

## servernetadr_t::Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 96 · function

```
void servernetadr_t::Init(unsigned int ip,uint16 usQueryPort,uint16 usConnectionPort)
```

AST · строки 96–101

```
98 Записывает в m_unIP значение ip
99 Записывает в m_usQueryPort значение usQueryPort
100 Записывает в m_usConnectionPort значение usConnectionPort
```

<a id="sym-1939744"></a>

## servernetadr_t::GetQueryPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 103 · function

```
uint16 servernetadr_t::GetQueryPort() const
```

AST · строки 103–106

```
105 Возвращает m_usQueryPort
```

<a id="sym-1939745"></a>

## servernetadr_t::SetQueryPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 108 · function

```
void servernetadr_t::SetQueryPort(uint16 usPort)
```

Выполняет присваивание m_usQueryPort из usPort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в m_usQueryPort значение usPort
```

<a id="sym-1939746"></a>

## servernetadr_t::GetConnectionPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 113 · function

```
uint16 servernetadr_t::GetConnectionPort() const
```

AST · строки 113–116

```
115 Возвращает m_usConnectionPort
```

<a id="sym-1939747"></a>

## servernetadr_t::SetConnectionPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 118 · function

```
void servernetadr_t::SetConnectionPort(uint16 usPort)
```

Выполняет присваивание m_usConnectionPort из usPort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в m_usConnectionPort значение usPort
```

<a id="sym-1939748"></a>

## servernetadr_t::GetIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 123 · function

```
uint32 servernetadr_t::GetIP() const
```

AST · строки 123–126

```
125 Возвращает m_unIP
```

<a id="sym-1939749"></a>

## servernetadr_t::SetIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 128 · function

```
void servernetadr_t::SetIP(uint32 unIP)
```

Выполняет присваивание m_unIP из unIP. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в m_unIP значение unIP
```

<a id="sym-1939750"></a>

## servernetadr_t::ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 133 · function

```
const char * servernetadr_t::ToString(uint32 unIP,uint16 usPort) const
```

AST · строки 133–147

```
135 Объявляет — static char s[4][64];
136 Объявляет — static int nBuf = 0;
137 Объявляет — unsigned char *ipByte = (unsigned char *)&unIP;
138 Ветка препроцессора — #ifdef VALVE_BIG_ENDIAN
139   Вызывает snprintf(s[nBuf], sizeof( s[nBuf] ), "%u.%u.%u.%u:%i", (int)(ipByte[0]), (int)(ipByte[1]), (int)(ipByte[2]), (int)(ipByte[3]), usPort )
140   Ветка препроцессора — #else
141     Вызывает snprintf(s[nBuf], sizeof( s[nBuf] ), "%u.%u.%u.%u:%i", (int)(ipByte[3]), (int)(ipByte[2]), (int)(ipByte[1]), (int)(ipByte[0]), usPort )
143 Объявляет — const char *pchRet = s[nBuf];
144 Операция — ++nBuf
145 Обновляет nBuf операцией %= с ( (sizeof(s)/sizeof(s[0])) )
146 Возвращает pchRet
```

<a id="sym-1939751"></a>

## servernetadr_t::GetConnectionAddressString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 149 · function

```
const char * servernetadr_t::GetConnectionAddressString() const
```

Возвращает результат ToString с аргументами  m_unIP, m_usConnectionPort . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает ToString( m_unIP, m_usConnectionPort )
```

<a id="sym-1939752"></a>

## servernetadr_t::GetQueryAddressString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 154 · function

```
const char * servernetadr_t::GetQueryAddressString() const
```

Возвращает результат ToString с аргументами  m_unIP, m_usQueryPort . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает ToString( m_unIP, m_usQueryPort )
```

<a id="sym-1939753"></a>

## servernetadr_t::operator <

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 159 · function

```
bool servernetadr_t::operator <(const servernetadr_t & netadr) const
```

AST · строки 159–162

```
161 Возвращает ( m_unIP < netadr.m_unIP ) || ( m_unIP == netadr.m_unIP && m_usQueryPort < netadr.m_usQueryPort )
```

<a id="sym-1939754"></a>

## gameserveritem_t::gameserveritem_t

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 170 · prototype

```
gameserveritem_t::gameserveritem_t()
```

[Разбор связанной реализации](symbols-1940.md#sym-1939757)

<a id="sym-1939755"></a>

## gameserveritem_t::GetName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 172 · prototype

```
const char * gameserveritem_t::GetName() const
```

[Разбор связанной реализации](symbols-1940.md#sym-1939758)

<a id="sym-1939756"></a>

## gameserveritem_t::SetName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 173 · prototype

```
void gameserveritem_t::SetName(const char * pName)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939759)

<a id="sym-1939757"></a>

## gameserveritem_t::gameserveritem_t

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 207 · function

```
gameserveritem_t::gameserveritem_t()
```

AST · строки 207–213

```
209 Записывает в m_szGameDir[0] значение m_szMap[0] = m_szGameDescription[0] = m_szServerName[0] = 0
210 Записывает в m_bHadSuccessfulResponse значение m_bDoNotRefresh = m_bPassword = m_bSecure = false
211 Записывает в m_nPing значение m_nAppID = m_nPlayers = m_nMaxPlayers = m_nBotPlayers = m_ulTimeLastPlayed = m_nServerVersion = 0
212 Записывает в m_szGameTags[0] значение 0
```

<a id="sym-1939758"></a>

## gameserveritem_t::GetName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 215 · function

```
const char * gameserveritem_t::GetName() const
```

AST · строки 215–222

```
218 Если ( m_szServerName[0] == 0 )
219   Возвращает m_NetAdr.GetConnectionAddressString()
220 Иначе
221   Возвращает m_szServerName
```

<a id="sym-1939759"></a>

## gameserveritem_t::SetName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/matchmakingtypes.h, строка 224 · function

```
void gameserveritem_t::SetName(const char * pName)
```

AST · строки 224–228

```
226 Вызывает strncpy( m_szServerName, pName, sizeof( m_szServerName ) )
227 Записывает в m_szServerName[ sizeof( m_szServerName ) - 1 ] значение '\0'
```

<a id="sym-1939760"></a>

## SteamAPI_InitEx

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 92 · prototype

```
ESteamAPIInitResult SteamAPI_InitEx(SteamErrMsg * pOutErrMsg)
```

[Разбор связанной реализации](symbols-1940.md#sym-1939780)

Комментарий исходника

```
See "Initializing the Steamworks SDK" above for how to choose an init method.
On success k_ESteamAPIInitResult_OK is returned. Otherwise, returns a value that can be used
to create a localized error message for the user. If pOutErrMsg is non-NULL,
it will receive an example error message, in English, that explains the reason for the failure.

Example usage:

SteamErrMsg errMsg;
if ( SteamAPI_Init(&errMsg) != k_ESteamAPIInitResult_OK )
FatalError( "Failed to init Steam.  %s", errMsg );
```

<a id="sym-1939761"></a>

## SteamAPI_Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 96 · function

```
bool SteamAPI_Init()
```

AST · строки 96–99

```
98 Возвращает SteamAPI_InitEx( NULL ) == k_ESteamAPIInitResult_OK
```

<a id="sym-1939762"></a>

## SteamAPI_InitFlat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 104 · prototype

```
S_API ESteamAPIInitResult S_CALLTYPE SteamAPI_InitFlat(SteamErrMsg * pOutErrMsg)
```

Комментарий исходника

```
See "Initializing the Steamworks SDK" above for how to choose an init method.
Same usage as SteamAPI_InitEx(), however does not verify ISteam* interfaces are
supported by the user's client and is exported from the dll
```

<a id="sym-1939763"></a>

## SteamAPI_Shutdown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 107 · prototype

```
S_API void S_CALLTYPE SteamAPI_Shutdown()
```

Комментарий исходника

```
SteamAPI_Shutdown should be called during process shutdown if possible.
```

<a id="sym-1939764"></a>

## SteamAPI_RestartAppIfNecessary

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 119 · prototype

```
S_API bool S_CALLTYPE SteamAPI_RestartAppIfNecessary(uint32 unOwnAppID)
```

Комментарий исходника

```
SteamAPI_RestartAppIfNecessary ensures that your executable was launched through Steam.

Returns true if the current process should terminate. Steam is now re-launching your application.

Returns false if no action needs to be taken. This means that your executable was started through
the Steam client, or a steam_appid.txt file is present in your game's directory (for development).
Your current process should continue if false is returned.

NOTE: If you use the Steam DRM wrapper on your primary executable file, this check is unnecessary
since the DRM wrapper will ensure that your application was launched properly through Steam.
```

<a id="sym-1939765"></a>

## SteamAPI_ReleaseCurrentThreadMemory

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 125 · prototype

```
S_API void S_CALLTYPE SteamAPI_ReleaseCurrentThreadMemory()
```

Комментарий исходника

```
Many Steam API functions allocate a small amount of thread-local memory for parameter storage.
SteamAPI_ReleaseCurrentThreadMemory() will free API memory associated with the calling thread.
This function is also called automatically by SteamAPI_RunCallbacks(), so a single-threaded
program never needs to explicitly call this function.
```

<a id="sym-1939766"></a>

## SteamAPI_WriteMiniDump

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 129 · prototype

```
S_API void S_CALLTYPE SteamAPI_WriteMiniDump(uint32 uStructuredExceptionCode,void * pvExceptionInfo,uint32 uBuildID)
```

Комментарий исходника

```
crash dump recording functions
```

<a id="sym-1939767"></a>

## SteamAPI_SetMiniDumpComment

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 130 · prototype

```
S_API void S_CALLTYPE SteamAPI_SetMiniDumpComment(const char * pchMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939768"></a>

## SteamAPI_IsSteamRunning

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 139 · prototype

```
S_API bool S_CALLTYPE SteamAPI_IsSteamRunning()
```

Комментарий исходника

```
SteamAPI_IsSteamRunning() returns true if Steam is currently running
```

<a id="sym-1939769"></a>

## SteamAPI_GetSteamInstallPath

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 143 · prototype

```
S_API const char * SteamAPI_GetSteamInstallPath()
```

Комментарий исходника

```
returns the filename path of the current running Steam process, used if you need to load an explicit steam dll by name.
DEPRECATED - implementation is Windows only, and the path returned is a UTF-8 string which must be converted to UTF-16 for use with Win32 APIs
```

<a id="sym-1939770"></a>

## SteamAPI_SetTryCatchCallbacks

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 147 · prototype

```
S_API void SteamAPI_SetTryCatchCallbacks(bool bTryCatchCallbacks)
```

Комментарий исходника

```
sets whether or not Steam_RunCallbacks() should do a try {} catch (...) {} around calls to issuing callbacks
This is ignored if you are using the manual callback dispatch method
```

<a id="sym-1939771"></a>

## SteamAPI_InitSafe

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 151 · prototype

```
S_API bool S_CALLTYPE SteamAPI_InitSafe()
```

Комментарий исходника

```
exists only for backwards compat with code written against older SDKs
```

<a id="sym-1939772"></a>

## SteamAPI_UseBreakpadCrashHandler

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 161 · prototype

```
S_API void S_CALLTYPE SteamAPI_UseBreakpadCrashHandler(char const * pchVersion,char const * pchDate,char const * pchTime,bool bFullMemoryDumps,void * pvContext,PFNPreMinidumpCallback m_pfnPreMinidumpCallback)
```

Комментарий исходника

```
this should be called before the game initialized the steam APIs
pchDate should be of the format "Mmm dd yyyy" (such as from the __ DATE __ macro )
pchTime should be of the format "hh:mm:ss" (such as from the __ TIME __ macro )
bFullMemoryDumps (Win32 only) -- writes out a uuid-full.dmp in the client/dumps folder
pvContext-- can be NULL, will be the void * context passed into m_pfnPreMinidumpCallback
PFNPreMinidumpCallback m_pfnPreMinidumpCallback   -- optional callback which occurs just before a .dmp file is written during a crash.  Applications can hook this to allow adding additional information into the .dmp comment stream.
```

<a id="sym-1939773"></a>

## SteamAPI_SetBreakpadAppID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 162 · prototype

```
S_API void S_CALLTYPE SteamAPI_SetBreakpadAppID(uint32 unAppID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939774"></a>

## SteamAPI_ManualDispatch_Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 210 · prototype

```
S_API void S_CALLTYPE SteamAPI_ManualDispatch_Init()
```

Комментарий исходника

```
Inform the API that you wish to use manual event dispatch.  This must be called after SteamAPI_Init, but before
you use any of the other manual dispatch functions below.
```

<a id="sym-1939775"></a>

## SteamAPI_ManualDispatch_RunFrame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 213 · prototype

```
S_API void S_CALLTYPE SteamAPI_ManualDispatch_RunFrame(HSteamPipe hSteamPipe)
```

Комментарий исходника

```
Perform certain periodic actions that need to be performed.
```

<a id="sym-1939776"></a>

## SteamAPI_ManualDispatch_GetNextCallback

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 218 · prototype

```
S_API bool S_CALLTYPE SteamAPI_ManualDispatch_GetNextCallback(HSteamPipe hSteamPipe,CallbackMsg_t * pCallbackMsg)
```

Комментарий исходника

```
Fetch the next pending callback on the given pipe, if any.  If a callback is available, true is returned
and the structure is populated.  In this case, you MUST call SteamAPI_ManualDispatch_FreeLastCallback
(after dispatching the callback) before calling SteamAPI_ManualDispatch_GetNextCallback again.
```

<a id="sym-1939777"></a>

## SteamAPI_ManualDispatch_FreeLastCallback

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 221 · prototype

```
S_API void S_CALLTYPE SteamAPI_ManualDispatch_FreeLastCallback(HSteamPipe hSteamPipe)
```

Комментарий исходника

```
You must call this after dispatching the callback, if SteamAPI_ManualDispatch_GetNextCallback returns true.
```

<a id="sym-1939778"></a>

## SteamAPI_ManualDispatch_GetAPICallResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 225 · prototype

```
S_API bool S_CALLTYPE SteamAPI_ManualDispatch_GetAPICallResult(HSteamPipe hSteamPipe,SteamAPICall_t hSteamAPICall,void * pCallback,int cubCallback,int iCallbackExpected,bool * pbFailed)
```

Комментарий исходника

```
Return the call result for the specified call on the specified pipe.  You really should
only call this in a handler for SteamAPICallCompleted_t callback.
```

<a id="sym-1939779"></a>

## SteamInternal_SteamAPI_Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 229 · prototype

```
S_API ESteamAPIInitResult S_CALLTYPE SteamInternal_SteamAPI_Init(const char * pszInternalCheckInterfaceVersions,SteamErrMsg * pOutErrMsg)
```

Комментарий исходника

```
Internal implementation of SteamAPI_InitEx.  This is done in a way that checks
all of the versions of interfaces from headers being compiled into this code.
```

<a id="sym-1939780"></a>

## SteamAPI_InitEx

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api.h, строка 230 · function

```
ESteamAPIInitResult SteamAPI_InitEx(SteamErrMsg * pOutErrMsg)
```

AST · строки 230–261

```
232 Объявляет — const char *pszInternalCheckInterfaceVersions = STEAMUTILS_INTERFACE_VERSION "\0" STEAMNETWORKINGUTILS_INTERFACE_VERSION "\0" STEAMAPPS_INTERFACE_VERSION "\0" STEAMCONTROLLER_INTERFACE_VERSION "\0" STEAMFRIENDS_INTERFACE_VERSION "\0" STEAMHTMLSURFACE_INTERFACE_VERSION "\0" STEAMHTTP_INTERFACE_VERSION "\0" STEAMINPUT_INTERFACE_VERSION "\0" STEAMINVENTORY_INTERFACE_VERSION "\0" STEAMMATCHMAKINGSERVERS_INTERFACE_VERSION "\0" STEAMMATCHMAKING_INTERFACE_VERSION "\0" STEAMMUSIC_INTERFACE_VERSION "\0" STEAMNETWORKINGMESSAGES_INTERFACE_VERSION "\0" STEAMNETWORKINGSOCKETS_INTERFACE_VERSION "\0" STEAMNETWORKING_INTERFACE_VERSION "\0" STEAMPARENTALSETTINGS_INTERFACE_VERSION "\0" STEAMPARTIES_INTERFACE_VERSION "\0" STEAMREMOTEPLAY_INTERFACE_VERSION "\0" STEAMREMOTESTORAGE_INTERFACE_VERSION "\0" STEAMSCREENSHOTS_INTERFACE_VERSION "\0" STEAMUGC_INTERFACE_VERSION "\0" STEAMUSERSTATS_INTERFACE_VERSION "\0" STEAMUSER_INTERFACE_VERSION "\0" STEAMVIDEO_INTERFACE_VERSION "\0" "\0";
260 Возвращает SteamInternal_SteamAPI_Init( pszInternalCheckInterfaceVersions, pOutErrMsg )
```

<a id="sym-1939781"></a>

## SteamAPI_RunCallbacks

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 109 · prototype

```
S_API void S_CALLTYPE SteamAPI_RunCallbacks()
```

Комментарий исходника

```
Dispatch all queued Steamworks callbacks.

This is safe to call from multiple threads simultaneously,
but if you choose to do this, callback code could be executed on any thread.
One alternative is to call SteamAPI_RunCallbacks from the main thread only,
and call SteamAPI_ReleaseCurrentThreadMemory regularly on other threads.
```

<a id="sym-1939782"></a>

## SteamGameServer_RunCallbacks

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 126 · prototype

```
S_API void S_CALLTYPE SteamGameServer_RunCallbacks()
```

Комментарий исходника

```
Dispatch callbacks relevant to the gameserver client and interfaces.
To register for these, you need to use STEAM_GAMESERVER_CALLBACK.
(Or call SetGameserverFlag on your CCallbackBase object.)
```

<a id="sym-1939783"></a>

## CCallbackBase::CCallbackBase

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 141 · function

```
CCallbackBase::CCallbackBase()
```

AST · строки 141–141

```
141 Записывает в m_nCallbackFlags значение 0
141 Записывает в m_iCallback значение 0
```

<a id="sym-1939784"></a>

## CCallbackBase::Run

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 143 · prototype

```
void CCallbackBase::Run(void * pvParam)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939785"></a>

## CCallbackBase::Run

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 144 · prototype

```
void CCallbackBase::Run(void * pvParam,bool bIOFailure,SteamAPICall_t hSteamAPICall)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939786"></a>

## CCallbackBase::GetICallback

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 145 · function

```
int CCallbackBase::GetICallback()
```

AST · строки 145–145

```
145 Возвращает m_iCallback
```

<a id="sym-1939787"></a>

## CCallbackBase::GetCallbackSizeBytes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 146 · prototype

```
int CCallbackBase::GetCallbackSizeBytes()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1939788"></a>

## CCallbackBase::CCallbackBase

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 155 · prototype

```
CCallbackBase::CCallbackBase(const CCallbackBase &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939789"></a>

## CCallbackBase::operator =

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 156 · prototype

```
CCallbackBase & CCallbackBase::operator =(const CCallbackBase &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939790"></a>

## CCallbackImpl::~CCallbackImpl

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 166 · function

```
CCallbackImpl::~CCallbackImpl()
```

AST · строки 166–166

```
166 Если ( m_nCallbackFlags & k_ECallbackFlagsRegistered )
166   Вызывает SteamAPI_UnregisterCallback( this )
```

<a id="sym-1939791"></a>

## CCallbackImpl::SetGameserverFlag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 167 · function

```
void CCallbackImpl::SetGameserverFlag()
```

AST · строки 167–167

```
167 Обновляет m_nCallbackFlags операцией |= с k_ECallbackFlagsGameServer
```

<a id="sym-1939792"></a>

## CCallbackImpl::Run

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 171 · prototype

```
void CCallbackImpl::Run(void * pvParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939793"></a>

## CCallbackImpl::Run

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 172 · function

```
void CCallbackImpl::Run(void * pvParam,bool,SteamAPICall_t)
```

Передаёт управление Run с аргументами  pvParam . Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает Run( pvParam )
```

<a id="sym-1939794"></a>

## CCallbackImpl::GetCallbackSizeBytes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 173 · function

```
int CCallbackImpl::GetCallbackSizeBytes()
```

AST · строки 173–173

```
173 Возвращает sizeof_P
```

<a id="sym-1939795"></a>

## CCallResult::CCallResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 187 · prototype

```
CCallResult::CCallResult()
```

[Разбор связанной реализации](symbols-1941.md#sym-1940866)

<a id="sym-1939796"></a>

## CCallResult::~CCallResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 188 · prototype

```
CCallResult::~CCallResult()
```

[Разбор связанной реализации](symbols-1941.md#sym-1940870)

<a id="sym-1939797"></a>

## CCallResult::Set

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 190 · prototype

```
void CCallResult::Set(SteamAPICall_t hAPICall,T * p,func_t func)
```

[Разбор связанной реализации](symbols-1941.md#sym-1940867)

<a id="sym-1939798"></a>

## CCallResult::IsActive

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 191 · prototype

```
bool CCallResult::IsActive() const
```

[Разбор связанной реализации](symbols-1941.md#sym-1940868)

<a id="sym-1939799"></a>

## CCallResult::Cancel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 192 · prototype

```
void CCallResult::Cancel()
```

[Разбор связанной реализации](symbols-1941.md#sym-1940869)

<a id="sym-1939800"></a>

## CCallResult::SetGameserverFlag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 194 · function

```
void CCallResult::SetGameserverFlag()
```

AST · строки 194–194

```
194 Обновляет m_nCallbackFlags операцией |= с k_ECallbackFlagsGameServer
```

<a id="sym-1939801"></a>

## CCallResult::Run

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 196 · prototype

```
void CCallResult::Run(void * pvParam)
```

[Разбор связанной реализации](symbols-1941.md#sym-1940871)

<a id="sym-1939802"></a>

## CCallResult::Run

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 197 · prototype

```
void CCallResult::Run(void * pvParam,bool bIOFailure,SteamAPICall_t hSteamAPICall)
```

[Разбор связанной реализации](symbols-1941.md#sym-1940872)

<a id="sym-1939803"></a>

## CCallResult::GetCallbackSizeBytes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 198 · function

```
int CCallResult::GetCallbackSizeBytes()
```

Возвращает результат sizeof с аргументами  P . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает sizeof( P )
```

<a id="sym-1939804"></a>

## CCallback::CCallback

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 220 · prototype

```
CCallback::CCallback(T * pObj,func_t func)
```

[Разбор связанной реализации](symbols-1941.md#sym-1940873)

Комментарий исходника

```
NOTE: If you can't provide the correct parameters at construction time, you should
use the CCallbackManual callback object (STEAM_CALLBACK_MANUAL macro) instead.
```

<a id="sym-1939805"></a>

## CCallback::Register

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 222 · prototype

```
void CCallback::Register(T * pObj,func_t func)
```

[Разбор связанной реализации](symbols-1941.md#sym-1940874)

<a id="sym-1939806"></a>

## CCallback::Unregister

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 223 · prototype

```
void CCallback::Unregister()
```

[Разбор связанной реализации](symbols-1941.md#sym-1940875)

<a id="sym-1939807"></a>

## CCallback::Run

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 226 · prototype

```
void CCallback::Run(void * pvParam)
```

[Разбор связанной реализации](symbols-1941.md#sym-1940876)

<a id="sym-1939808"></a>

## CCallbackManual::CCallbackManual

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_common.h, строка 241 · function

```
CCallbackManual::CCallbackManual()
```

AST · строки 241–241

```
241 Инициализирует — : CCallback< T, P, bGameServer >( nullptr, nullptr )
241 Пустое тело функции.
```

<a id="sym-1939809"></a>

## SteamAPI_ISteamClient_CreateSteamPipe

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 21 · prototype

```
S_API HSteamPipe SteamAPI_ISteamClient_CreateSteamPipe(ISteamClient * self)
```

Комментарий исходника

```
ISteamClient
```

<a id="sym-1939810"></a>

## SteamAPI_ISteamClient_BReleaseSteamPipe

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 22 · prototype

```
S_API bool SteamAPI_ISteamClient_BReleaseSteamPipe(ISteamClient * self,HSteamPipe hSteamPipe)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939811"></a>

## SteamAPI_ISteamClient_ConnectToGlobalUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 23 · prototype

```
S_API HSteamUser SteamAPI_ISteamClient_ConnectToGlobalUser(ISteamClient * self,HSteamPipe hSteamPipe)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939812"></a>

## SteamAPI_ISteamClient_CreateLocalUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 24 · prototype

```
S_API HSteamUser SteamAPI_ISteamClient_CreateLocalUser(ISteamClient * self,HSteamPipe * phSteamPipe,EAccountType eAccountType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939813"></a>

## SteamAPI_ISteamClient_ReleaseUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 25 · prototype

```
S_API void SteamAPI_ISteamClient_ReleaseUser(ISteamClient * self,HSteamPipe hSteamPipe,HSteamUser hUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939814"></a>

## SteamAPI_ISteamClient_GetISteamUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 26 · prototype

```
S_API ISteamUser * SteamAPI_ISteamClient_GetISteamUser(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939815"></a>

## SteamAPI_ISteamClient_GetISteamGameServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 27 · prototype

```
S_API ISteamGameServer * SteamAPI_ISteamClient_GetISteamGameServer(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939816"></a>

## SteamAPI_ISteamClient_SetLocalIPBinding

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 28 · prototype

```
S_API void SteamAPI_ISteamClient_SetLocalIPBinding(ISteamClient * self,const SteamIPAddress_t & unIP,uint16 usPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939817"></a>

## SteamAPI_ISteamClient_GetISteamFriends

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 29 · prototype

```
S_API ISteamFriends * SteamAPI_ISteamClient_GetISteamFriends(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939818"></a>

## SteamAPI_ISteamClient_GetISteamUtils

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 30 · prototype

```
S_API ISteamUtils * SteamAPI_ISteamClient_GetISteamUtils(ISteamClient * self,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939819"></a>

## SteamAPI_ISteamClient_GetISteamMatchmaking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 31 · prototype

```
S_API ISteamMatchmaking * SteamAPI_ISteamClient_GetISteamMatchmaking(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939820"></a>

## SteamAPI_ISteamClient_GetISteamMatchmakingServers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 32 · prototype

```
S_API ISteamMatchmakingServers * SteamAPI_ISteamClient_GetISteamMatchmakingServers(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939821"></a>

## SteamAPI_ISteamClient_GetISteamGenericInterface

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 33 · prototype

```
S_API void * SteamAPI_ISteamClient_GetISteamGenericInterface(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939822"></a>

## SteamAPI_ISteamClient_GetISteamUserStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 34 · prototype

```
S_API ISteamUserStats * SteamAPI_ISteamClient_GetISteamUserStats(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939823"></a>

## SteamAPI_ISteamClient_GetISteamGameServerStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 35 · prototype

```
S_API ISteamGameServerStats * SteamAPI_ISteamClient_GetISteamGameServerStats(ISteamClient * self,HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939824"></a>

## SteamAPI_ISteamClient_GetISteamApps

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 36 · prototype

```
S_API ISteamApps * SteamAPI_ISteamClient_GetISteamApps(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939825"></a>

## SteamAPI_ISteamClient_GetISteamNetworking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 37 · prototype

```
S_API ISteamNetworking * SteamAPI_ISteamClient_GetISteamNetworking(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939826"></a>

## SteamAPI_ISteamClient_GetISteamRemoteStorage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 38 · prototype

```
S_API ISteamRemoteStorage * SteamAPI_ISteamClient_GetISteamRemoteStorage(ISteamClient * self,HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939827"></a>

## SteamAPI_ISteamClient_GetISteamScreenshots

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 39 · prototype

```
S_API ISteamScreenshots * SteamAPI_ISteamClient_GetISteamScreenshots(ISteamClient * self,HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939828"></a>

## SteamAPI_ISteamClient_GetIPCCallCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 40 · prototype

```
S_API uint32 SteamAPI_ISteamClient_GetIPCCallCount(ISteamClient * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939829"></a>

## SteamAPI_ISteamClient_SetWarningMessageHook

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 41 · prototype

```
S_API void SteamAPI_ISteamClient_SetWarningMessageHook(ISteamClient * self,SteamAPIWarningMessageHook_t pFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939830"></a>

## SteamAPI_ISteamClient_BShutdownIfAllPipesClosed

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 42 · prototype

```
S_API bool SteamAPI_ISteamClient_BShutdownIfAllPipesClosed(ISteamClient * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939831"></a>

## SteamAPI_ISteamClient_GetISteamHTTP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 43 · prototype

```
S_API ISteamHTTP * SteamAPI_ISteamClient_GetISteamHTTP(ISteamClient * self,HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939832"></a>

## SteamAPI_ISteamClient_GetISteamController

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 44 · prototype

```
S_API ISteamController * SteamAPI_ISteamClient_GetISteamController(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939833"></a>

## SteamAPI_ISteamClient_GetISteamUGC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 45 · prototype

```
S_API ISteamUGC * SteamAPI_ISteamClient_GetISteamUGC(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939834"></a>

## SteamAPI_ISteamClient_GetISteamMusic

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 46 · prototype

```
S_API ISteamMusic * SteamAPI_ISteamClient_GetISteamMusic(ISteamClient * self,HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939835"></a>

## SteamAPI_ISteamClient_GetISteamHTMLSurface

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 47 · prototype

```
S_API ISteamHTMLSurface * SteamAPI_ISteamClient_GetISteamHTMLSurface(ISteamClient * self,HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939836"></a>

## SteamAPI_ISteamClient_GetISteamInventory

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 48 · prototype

```
S_API ISteamInventory * SteamAPI_ISteamClient_GetISteamInventory(ISteamClient * self,HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939837"></a>

## SteamAPI_ISteamClient_GetISteamVideo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 49 · prototype

```
S_API ISteamVideo * SteamAPI_ISteamClient_GetISteamVideo(ISteamClient * self,HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939838"></a>

## SteamAPI_ISteamClient_GetISteamParentalSettings

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 50 · prototype

```
S_API ISteamParentalSettings * SteamAPI_ISteamClient_GetISteamParentalSettings(ISteamClient * self,HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939839"></a>

## SteamAPI_ISteamClient_GetISteamInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 51 · prototype

```
S_API ISteamInput * SteamAPI_ISteamClient_GetISteamInput(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939840"></a>

## SteamAPI_ISteamClient_GetISteamParties

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 52 · prototype

```
S_API ISteamParties * SteamAPI_ISteamClient_GetISteamParties(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939841"></a>

## SteamAPI_ISteamClient_GetISteamRemotePlay

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 53 · prototype

```
S_API ISteamRemotePlay * SteamAPI_ISteamClient_GetISteamRemotePlay(ISteamClient * self,HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939842"></a>

## SteamAPI_SteamUser_v023

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 58 · prototype

```
S_API ISteamUser * SteamAPI_SteamUser_v023()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1939843"></a>

## SteamAPI_SteamUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 60 · function

```
ISteamUser * SteamAPI_SteamUser()
```

Возвращает результат SteamAPI_SteamUser_v023 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает SteamAPI_SteamUser_v023()
```

<a id="sym-1939844"></a>

## SteamAPI_ISteamUser_GetHSteamUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 61 · prototype

```
S_API HSteamUser SteamAPI_ISteamUser_GetHSteamUser(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939845"></a>

## SteamAPI_ISteamUser_BLoggedOn

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 62 · prototype

```
S_API bool SteamAPI_ISteamUser_BLoggedOn(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939846"></a>

## SteamAPI_ISteamUser_GetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 63 · prototype

```
S_API uint64_steamid SteamAPI_ISteamUser_GetSteamID(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939847"></a>

## SteamAPI_ISteamUser_InitiateGameConnection_DEPRECATED

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 64 · prototype

```
S_API int SteamAPI_ISteamUser_InitiateGameConnection_DEPRECATED(ISteamUser * self,void * pAuthBlob,int cbMaxAuthBlob,uint64_steamid steamIDGameServer,uint32 unIPServer,uint16 usPortServer,bool bSecure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939848"></a>

## SteamAPI_ISteamUser_TerminateGameConnection_DEPRECATED

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 65 · prototype

```
S_API void SteamAPI_ISteamUser_TerminateGameConnection_DEPRECATED(ISteamUser * self,uint32 unIPServer,uint16 usPortServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939849"></a>

## SteamAPI_ISteamUser_TrackAppUsageEvent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 66 · prototype

```
S_API void SteamAPI_ISteamUser_TrackAppUsageEvent(ISteamUser * self,uint64_gameid gameID,int eAppUsageEvent,const char * pchExtraInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939850"></a>

## SteamAPI_ISteamUser_GetUserDataFolder

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 67 · prototype

```
S_API bool SteamAPI_ISteamUser_GetUserDataFolder(ISteamUser * self,char * pchBuffer,int cubBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939851"></a>

## SteamAPI_ISteamUser_StartVoiceRecording

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 68 · prototype

```
S_API void SteamAPI_ISteamUser_StartVoiceRecording(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939852"></a>

## SteamAPI_ISteamUser_StopVoiceRecording

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 69 · prototype

```
S_API void SteamAPI_ISteamUser_StopVoiceRecording(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939853"></a>

## SteamAPI_ISteamUser_GetAvailableVoice

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 70 · prototype

```
S_API EVoiceResult SteamAPI_ISteamUser_GetAvailableVoice(ISteamUser * self,uint32 * pcbCompressed,uint32 * pcbUncompressed_Deprecated,uint32 nUncompressedVoiceDesiredSampleRate_Deprecated)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939854"></a>

## SteamAPI_ISteamUser_GetVoice

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 71 · prototype

```
S_API EVoiceResult SteamAPI_ISteamUser_GetVoice(ISteamUser * self,bool bWantCompressed,void * pDestBuffer,uint32 cbDestBufferSize,uint32 * nBytesWritten,bool bWantUncompressed_Deprecated,void * pUncompressedDestBuffer_Deprecated,uint32 cbUncompressedDestBufferSize_Deprecated,uint32 * nUncompressBytesWritten_Deprecated,uint32 nUncompressedVoiceDesiredSampleRate_Deprecated)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939855"></a>

## SteamAPI_ISteamUser_DecompressVoice

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 72 · prototype

```
S_API EVoiceResult SteamAPI_ISteamUser_DecompressVoice(ISteamUser * self,const void * pCompressed,uint32 cbCompressed,void * pDestBuffer,uint32 cbDestBufferSize,uint32 * nBytesWritten,uint32 nDesiredSampleRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939856"></a>

## SteamAPI_ISteamUser_GetVoiceOptimalSampleRate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 73 · prototype

```
S_API uint32 SteamAPI_ISteamUser_GetVoiceOptimalSampleRate(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939857"></a>

## SteamAPI_ISteamUser_GetAuthSessionTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 74 · prototype

```
S_API HAuthTicket SteamAPI_ISteamUser_GetAuthSessionTicket(ISteamUser * self,void * pTicket,int cbMaxTicket,uint32 * pcbTicket,const SteamNetworkingIdentity * pSteamNetworkingIdentity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939858"></a>

## SteamAPI_ISteamUser_GetAuthTicketForWebApi

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 75 · prototype

```
S_API HAuthTicket SteamAPI_ISteamUser_GetAuthTicketForWebApi(ISteamUser * self,const char * pchIdentity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939859"></a>

## SteamAPI_ISteamUser_BeginAuthSession

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 76 · prototype

```
S_API EBeginAuthSessionResult SteamAPI_ISteamUser_BeginAuthSession(ISteamUser * self,const void * pAuthTicket,int cbAuthTicket,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939860"></a>

## SteamAPI_ISteamUser_EndAuthSession

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 77 · prototype

```
S_API void SteamAPI_ISteamUser_EndAuthSession(ISteamUser * self,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939861"></a>

## SteamAPI_ISteamUser_CancelAuthTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 78 · prototype

```
S_API void SteamAPI_ISteamUser_CancelAuthTicket(ISteamUser * self,HAuthTicket hAuthTicket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939862"></a>

## SteamAPI_ISteamUser_UserHasLicenseForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 79 · prototype

```
S_API EUserHasLicenseForAppResult SteamAPI_ISteamUser_UserHasLicenseForApp(ISteamUser * self,uint64_steamid steamID,AppId_t appID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939863"></a>

## SteamAPI_ISteamUser_BIsBehindNAT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 80 · prototype

```
S_API bool SteamAPI_ISteamUser_BIsBehindNAT(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939864"></a>

## SteamAPI_ISteamUser_AdvertiseGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 81 · prototype

```
S_API void SteamAPI_ISteamUser_AdvertiseGame(ISteamUser * self,uint64_steamid steamIDGameServer,uint32 unIPServer,uint16 usPortServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939865"></a>

## SteamAPI_ISteamUser_RequestEncryptedAppTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 82 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUser_RequestEncryptedAppTicket(ISteamUser * self,void * pDataToInclude,int cbDataToInclude)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939866"></a>

## SteamAPI_ISteamUser_GetEncryptedAppTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 83 · prototype

```
S_API bool SteamAPI_ISteamUser_GetEncryptedAppTicket(ISteamUser * self,void * pTicket,int cbMaxTicket,uint32 * pcbTicket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939867"></a>

## SteamAPI_ISteamUser_GetGameBadgeLevel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 84 · prototype

```
S_API int SteamAPI_ISteamUser_GetGameBadgeLevel(ISteamUser * self,int nSeries,bool bFoil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939868"></a>

## SteamAPI_ISteamUser_GetPlayerSteamLevel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 85 · prototype

```
S_API int SteamAPI_ISteamUser_GetPlayerSteamLevel(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939869"></a>

## SteamAPI_ISteamUser_RequestStoreAuthURL

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 86 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUser_RequestStoreAuthURL(ISteamUser * self,const char * pchRedirectURL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939870"></a>

## SteamAPI_ISteamUser_BIsPhoneVerified

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 87 · prototype

```
S_API bool SteamAPI_ISteamUser_BIsPhoneVerified(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939871"></a>

## SteamAPI_ISteamUser_BIsTwoFactorEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 88 · prototype

```
S_API bool SteamAPI_ISteamUser_BIsTwoFactorEnabled(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939872"></a>

## SteamAPI_ISteamUser_BIsPhoneIdentifying

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 89 · prototype

```
S_API bool SteamAPI_ISteamUser_BIsPhoneIdentifying(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939873"></a>

## SteamAPI_ISteamUser_BIsPhoneRequiringVerification

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 90 · prototype

```
S_API bool SteamAPI_ISteamUser_BIsPhoneRequiringVerification(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939874"></a>

## SteamAPI_ISteamUser_GetMarketEligibility

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 91 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUser_GetMarketEligibility(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939875"></a>

## SteamAPI_ISteamUser_GetDurationControl

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 92 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUser_GetDurationControl(ISteamUser * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939876"></a>

## SteamAPI_ISteamUser_BSetDurationControlOnlineState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 93 · prototype

```
S_API bool SteamAPI_ISteamUser_BSetDurationControlOnlineState(ISteamUser * self,EDurationControlOnlineState eNewState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939877"></a>

## SteamAPI_SteamFriends_v018

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 98 · prototype

```
S_API ISteamFriends * SteamAPI_SteamFriends_v018()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1939878"></a>

## SteamAPI_SteamFriends

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 100 · function

```
ISteamFriends * SteamAPI_SteamFriends()
```

Возвращает результат SteamAPI_SteamFriends_v018 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает SteamAPI_SteamFriends_v018()
```

<a id="sym-1939879"></a>

## SteamAPI_ISteamFriends_GetPersonaName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 101 · prototype

```
S_API const char * SteamAPI_ISteamFriends_GetPersonaName(ISteamFriends * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939880"></a>

## SteamAPI_ISteamFriends_GetPersonaState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 102 · prototype

```
S_API EPersonaState SteamAPI_ISteamFriends_GetPersonaState(ISteamFriends * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939881"></a>

## SteamAPI_ISteamFriends_GetFriendCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 103 · prototype

```
S_API int SteamAPI_ISteamFriends_GetFriendCount(ISteamFriends * self,int iFriendFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939882"></a>

## SteamAPI_ISteamFriends_GetFriendByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 104 · prototype

```
S_API uint64_steamid SteamAPI_ISteamFriends_GetFriendByIndex(ISteamFriends * self,int iFriend,int iFriendFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939883"></a>

## SteamAPI_ISteamFriends_GetFriendRelationship

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 105 · prototype

```
S_API EFriendRelationship SteamAPI_ISteamFriends_GetFriendRelationship(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939884"></a>

## SteamAPI_ISteamFriends_GetFriendPersonaState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 106 · prototype

```
S_API EPersonaState SteamAPI_ISteamFriends_GetFriendPersonaState(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939885"></a>

## SteamAPI_ISteamFriends_GetFriendPersonaName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 107 · prototype

```
S_API const char * SteamAPI_ISteamFriends_GetFriendPersonaName(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939886"></a>

## SteamAPI_ISteamFriends_GetFriendGamePlayed

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 108 · prototype

```
S_API bool SteamAPI_ISteamFriends_GetFriendGamePlayed(ISteamFriends * self,uint64_steamid steamIDFriend,FriendGameInfo_t * pFriendGameInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939887"></a>

## SteamAPI_ISteamFriends_GetFriendPersonaNameHistory

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 109 · prototype

```
S_API const char * SteamAPI_ISteamFriends_GetFriendPersonaNameHistory(ISteamFriends * self,uint64_steamid steamIDFriend,int iPersonaName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939888"></a>

## SteamAPI_ISteamFriends_GetFriendSteamLevel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 110 · prototype

```
S_API int SteamAPI_ISteamFriends_GetFriendSteamLevel(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939889"></a>

## SteamAPI_ISteamFriends_GetPlayerNickname

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 111 · prototype

```
S_API const char * SteamAPI_ISteamFriends_GetPlayerNickname(ISteamFriends * self,uint64_steamid steamIDPlayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939890"></a>

## SteamAPI_ISteamFriends_GetFriendsGroupCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 112 · prototype

```
S_API int SteamAPI_ISteamFriends_GetFriendsGroupCount(ISteamFriends * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939891"></a>

## SteamAPI_ISteamFriends_GetFriendsGroupIDByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 113 · prototype

```
S_API FriendsGroupID_t SteamAPI_ISteamFriends_GetFriendsGroupIDByIndex(ISteamFriends * self,int iFG)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939892"></a>

## SteamAPI_ISteamFriends_GetFriendsGroupName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 114 · prototype

```
S_API const char * SteamAPI_ISteamFriends_GetFriendsGroupName(ISteamFriends * self,FriendsGroupID_t friendsGroupID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939893"></a>

## SteamAPI_ISteamFriends_GetFriendsGroupMembersCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 115 · prototype

```
S_API int SteamAPI_ISteamFriends_GetFriendsGroupMembersCount(ISteamFriends * self,FriendsGroupID_t friendsGroupID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939894"></a>

## SteamAPI_ISteamFriends_GetFriendsGroupMembersList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 116 · prototype

```
S_API void SteamAPI_ISteamFriends_GetFriendsGroupMembersList(ISteamFriends * self,FriendsGroupID_t friendsGroupID,CSteamID * pOutSteamIDMembers,int nMembersCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939895"></a>

## SteamAPI_ISteamFriends_HasFriend

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 117 · prototype

```
S_API bool SteamAPI_ISteamFriends_HasFriend(ISteamFriends * self,uint64_steamid steamIDFriend,int iFriendFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939896"></a>

## SteamAPI_ISteamFriends_GetClanCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 118 · prototype

```
S_API int SteamAPI_ISteamFriends_GetClanCount(ISteamFriends * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939897"></a>

## SteamAPI_ISteamFriends_GetClanByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 119 · prototype

```
S_API uint64_steamid SteamAPI_ISteamFriends_GetClanByIndex(ISteamFriends * self,int iClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939898"></a>

## SteamAPI_ISteamFriends_GetClanName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 120 · prototype

```
S_API const char * SteamAPI_ISteamFriends_GetClanName(ISteamFriends * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939899"></a>

## SteamAPI_ISteamFriends_GetClanTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 121 · prototype

```
S_API const char * SteamAPI_ISteamFriends_GetClanTag(ISteamFriends * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939900"></a>

## SteamAPI_ISteamFriends_GetClanActivityCounts

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 122 · prototype

```
S_API bool SteamAPI_ISteamFriends_GetClanActivityCounts(ISteamFriends * self,uint64_steamid steamIDClan,int * pnOnline,int * pnInGame,int * pnChatting)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939901"></a>

## SteamAPI_ISteamFriends_DownloadClanActivityCounts

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 123 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamFriends_DownloadClanActivityCounts(ISteamFriends * self,CSteamID * psteamIDClans,int cClansToRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939902"></a>

## SteamAPI_ISteamFriends_GetFriendCountFromSource

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 124 · prototype

```
S_API int SteamAPI_ISteamFriends_GetFriendCountFromSource(ISteamFriends * self,uint64_steamid steamIDSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939903"></a>

## SteamAPI_ISteamFriends_GetFriendFromSourceByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 125 · prototype

```
S_API uint64_steamid SteamAPI_ISteamFriends_GetFriendFromSourceByIndex(ISteamFriends * self,uint64_steamid steamIDSource,int iFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939904"></a>

## SteamAPI_ISteamFriends_IsUserInSource

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 126 · prototype

```
S_API bool SteamAPI_ISteamFriends_IsUserInSource(ISteamFriends * self,uint64_steamid steamIDUser,uint64_steamid steamIDSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939905"></a>

## SteamAPI_ISteamFriends_SetInGameVoiceSpeaking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 127 · prototype

```
S_API void SteamAPI_ISteamFriends_SetInGameVoiceSpeaking(ISteamFriends * self,uint64_steamid steamIDUser,bool bSpeaking)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939906"></a>

## SteamAPI_ISteamFriends_ActivateGameOverlay

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 128 · prototype

```
S_API void SteamAPI_ISteamFriends_ActivateGameOverlay(ISteamFriends * self,const char * pchDialog)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939907"></a>

## SteamAPI_ISteamFriends_ActivateGameOverlayToUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 129 · prototype

```
S_API void SteamAPI_ISteamFriends_ActivateGameOverlayToUser(ISteamFriends * self,const char * pchDialog,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939908"></a>

## SteamAPI_ISteamFriends_ActivateGameOverlayToWebPage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 130 · prototype

```
S_API void SteamAPI_ISteamFriends_ActivateGameOverlayToWebPage(ISteamFriends * self,const char * pchURL,EActivateGameOverlayToWebPageMode eMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939909"></a>

## SteamAPI_ISteamFriends_ActivateGameOverlayToStore

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 131 · prototype

```
S_API void SteamAPI_ISteamFriends_ActivateGameOverlayToStore(ISteamFriends * self,AppId_t nAppID,EOverlayToStoreFlag eFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939910"></a>

## SteamAPI_ISteamFriends_SetPlayedWith

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 132 · prototype

```
S_API void SteamAPI_ISteamFriends_SetPlayedWith(ISteamFriends * self,uint64_steamid steamIDUserPlayedWith)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939911"></a>

## SteamAPI_ISteamFriends_ActivateGameOverlayInviteDialog

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 133 · prototype

```
S_API void SteamAPI_ISteamFriends_ActivateGameOverlayInviteDialog(ISteamFriends * self,uint64_steamid steamIDLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939912"></a>

## SteamAPI_ISteamFriends_GetSmallFriendAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 134 · prototype

```
S_API int SteamAPI_ISteamFriends_GetSmallFriendAvatar(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939913"></a>

## SteamAPI_ISteamFriends_GetMediumFriendAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 135 · prototype

```
S_API int SteamAPI_ISteamFriends_GetMediumFriendAvatar(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939914"></a>

## SteamAPI_ISteamFriends_GetLargeFriendAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 136 · prototype

```
S_API int SteamAPI_ISteamFriends_GetLargeFriendAvatar(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939915"></a>

## SteamAPI_ISteamFriends_RequestUserInformation

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 137 · prototype

```
S_API bool SteamAPI_ISteamFriends_RequestUserInformation(ISteamFriends * self,uint64_steamid steamIDUser,bool bRequireNameOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939916"></a>

## SteamAPI_ISteamFriends_RequestClanOfficerList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 138 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamFriends_RequestClanOfficerList(ISteamFriends * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939917"></a>

## SteamAPI_ISteamFriends_GetClanOwner

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 139 · prototype

```
S_API uint64_steamid SteamAPI_ISteamFriends_GetClanOwner(ISteamFriends * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939918"></a>

## SteamAPI_ISteamFriends_GetClanOfficerCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 140 · prototype

```
S_API int SteamAPI_ISteamFriends_GetClanOfficerCount(ISteamFriends * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939919"></a>

## SteamAPI_ISteamFriends_GetClanOfficerByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 141 · prototype

```
S_API uint64_steamid SteamAPI_ISteamFriends_GetClanOfficerByIndex(ISteamFriends * self,uint64_steamid steamIDClan,int iOfficer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939920"></a>

## SteamAPI_ISteamFriends_SetRichPresence

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 142 · prototype

```
S_API bool SteamAPI_ISteamFriends_SetRichPresence(ISteamFriends * self,const char * pchKey,const char * pchValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939921"></a>

## SteamAPI_ISteamFriends_ClearRichPresence

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 143 · prototype

```
S_API void SteamAPI_ISteamFriends_ClearRichPresence(ISteamFriends * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939922"></a>

## SteamAPI_ISteamFriends_GetFriendRichPresence

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 144 · prototype

```
S_API const char * SteamAPI_ISteamFriends_GetFriendRichPresence(ISteamFriends * self,uint64_steamid steamIDFriend,const char * pchKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939923"></a>

## SteamAPI_ISteamFriends_GetFriendRichPresenceKeyCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 145 · prototype

```
S_API int SteamAPI_ISteamFriends_GetFriendRichPresenceKeyCount(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939924"></a>

## SteamAPI_ISteamFriends_GetFriendRichPresenceKeyByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 146 · prototype

```
S_API const char * SteamAPI_ISteamFriends_GetFriendRichPresenceKeyByIndex(ISteamFriends * self,uint64_steamid steamIDFriend,int iKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939925"></a>

## SteamAPI_ISteamFriends_RequestFriendRichPresence

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 147 · prototype

```
S_API void SteamAPI_ISteamFriends_RequestFriendRichPresence(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939926"></a>

## SteamAPI_ISteamFriends_InviteUserToGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 148 · prototype

```
S_API bool SteamAPI_ISteamFriends_InviteUserToGame(ISteamFriends * self,uint64_steamid steamIDFriend,const char * pchConnectString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939927"></a>

## SteamAPI_ISteamFriends_GetCoplayFriendCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 149 · prototype

```
S_API int SteamAPI_ISteamFriends_GetCoplayFriendCount(ISteamFriends * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939928"></a>

## SteamAPI_ISteamFriends_GetCoplayFriend

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 150 · prototype

```
S_API uint64_steamid SteamAPI_ISteamFriends_GetCoplayFriend(ISteamFriends * self,int iCoplayFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939929"></a>

## SteamAPI_ISteamFriends_GetFriendCoplayTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 151 · prototype

```
S_API int SteamAPI_ISteamFriends_GetFriendCoplayTime(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939930"></a>

## SteamAPI_ISteamFriends_GetFriendCoplayGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 152 · prototype

```
S_API AppId_t SteamAPI_ISteamFriends_GetFriendCoplayGame(ISteamFriends * self,uint64_steamid steamIDFriend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939931"></a>

## SteamAPI_ISteamFriends_JoinClanChatRoom

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 153 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamFriends_JoinClanChatRoom(ISteamFriends * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939932"></a>

## SteamAPI_ISteamFriends_LeaveClanChatRoom

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 154 · prototype

```
S_API bool SteamAPI_ISteamFriends_LeaveClanChatRoom(ISteamFriends * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939933"></a>

## SteamAPI_ISteamFriends_GetClanChatMemberCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 155 · prototype

```
S_API int SteamAPI_ISteamFriends_GetClanChatMemberCount(ISteamFriends * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939934"></a>

## SteamAPI_ISteamFriends_GetChatMemberByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 156 · prototype

```
S_API uint64_steamid SteamAPI_ISteamFriends_GetChatMemberByIndex(ISteamFriends * self,uint64_steamid steamIDClan,int iUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939935"></a>

## SteamAPI_ISteamFriends_SendClanChatMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 157 · prototype

```
S_API bool SteamAPI_ISteamFriends_SendClanChatMessage(ISteamFriends * self,uint64_steamid steamIDClanChat,const char * pchText)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939936"></a>

## SteamAPI_ISteamFriends_GetClanChatMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 158 · prototype

```
S_API int SteamAPI_ISteamFriends_GetClanChatMessage(ISteamFriends * self,uint64_steamid steamIDClanChat,int iMessage,void * prgchText,int cchTextMax,EChatEntryType * peChatEntryType,CSteamID * psteamidChatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939937"></a>

## SteamAPI_ISteamFriends_IsClanChatAdmin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 159 · prototype

```
S_API bool SteamAPI_ISteamFriends_IsClanChatAdmin(ISteamFriends * self,uint64_steamid steamIDClanChat,uint64_steamid steamIDUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939938"></a>

## SteamAPI_ISteamFriends_IsClanChatWindowOpenInSteam

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 160 · prototype

```
S_API bool SteamAPI_ISteamFriends_IsClanChatWindowOpenInSteam(ISteamFriends * self,uint64_steamid steamIDClanChat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939939"></a>

## SteamAPI_ISteamFriends_OpenClanChatWindowInSteam

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 161 · prototype

```
S_API bool SteamAPI_ISteamFriends_OpenClanChatWindowInSteam(ISteamFriends * self,uint64_steamid steamIDClanChat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939940"></a>

## SteamAPI_ISteamFriends_CloseClanChatWindowInSteam

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 162 · prototype

```
S_API bool SteamAPI_ISteamFriends_CloseClanChatWindowInSteam(ISteamFriends * self,uint64_steamid steamIDClanChat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939941"></a>

## SteamAPI_ISteamFriends_SetListenForFriendsMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 163 · prototype

```
S_API bool SteamAPI_ISteamFriends_SetListenForFriendsMessages(ISteamFriends * self,bool bInterceptEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939942"></a>

## SteamAPI_ISteamFriends_ReplyToFriendMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 164 · prototype

```
S_API bool SteamAPI_ISteamFriends_ReplyToFriendMessage(ISteamFriends * self,uint64_steamid steamIDFriend,const char * pchMsgToSend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939943"></a>

## SteamAPI_ISteamFriends_GetFriendMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 165 · prototype

```
S_API int SteamAPI_ISteamFriends_GetFriendMessage(ISteamFriends * self,uint64_steamid steamIDFriend,int iMessageID,void * pvData,int cubData,EChatEntryType * peChatEntryType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939944"></a>

## SteamAPI_ISteamFriends_GetFollowerCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 166 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamFriends_GetFollowerCount(ISteamFriends * self,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939945"></a>

## SteamAPI_ISteamFriends_IsFollowing

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 167 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamFriends_IsFollowing(ISteamFriends * self,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939946"></a>

## SteamAPI_ISteamFriends_EnumerateFollowingList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 168 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamFriends_EnumerateFollowingList(ISteamFriends * self,uint32 unStartIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939947"></a>

## SteamAPI_ISteamFriends_IsClanPublic

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 169 · prototype

```
S_API bool SteamAPI_ISteamFriends_IsClanPublic(ISteamFriends * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939948"></a>

## SteamAPI_ISteamFriends_IsClanOfficialGameGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 170 · prototype

```
S_API bool SteamAPI_ISteamFriends_IsClanOfficialGameGroup(ISteamFriends * self,uint64_steamid steamIDClan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939949"></a>

## SteamAPI_ISteamFriends_GetNumChatsWithUnreadPriorityMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 171 · prototype

```
S_API int SteamAPI_ISteamFriends_GetNumChatsWithUnreadPriorityMessages(ISteamFriends * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939950"></a>

## SteamAPI_ISteamFriends_ActivateGameOverlayRemotePlayTogetherInviteDialog

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 172 · prototype

```
S_API void SteamAPI_ISteamFriends_ActivateGameOverlayRemotePlayTogetherInviteDialog(ISteamFriends * self,uint64_steamid steamIDLobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939951"></a>

## SteamAPI_ISteamFriends_RegisterProtocolInOverlayBrowser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 173 · prototype

```
S_API bool SteamAPI_ISteamFriends_RegisterProtocolInOverlayBrowser(ISteamFriends * self,const char * pchProtocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939952"></a>

## SteamAPI_ISteamFriends_ActivateGameOverlayInviteDialogConnectString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 174 · prototype

```
S_API void SteamAPI_ISteamFriends_ActivateGameOverlayInviteDialogConnectString(ISteamFriends * self,const char * pchConnectString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939953"></a>

## SteamAPI_ISteamFriends_RequestEquippedProfileItems

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 175 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamFriends_RequestEquippedProfileItems(ISteamFriends * self,uint64_steamid steamID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939954"></a>

## SteamAPI_ISteamFriends_BHasEquippedProfileItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 176 · prototype

```
S_API bool SteamAPI_ISteamFriends_BHasEquippedProfileItem(ISteamFriends * self,uint64_steamid steamID,ECommunityProfileItemType itemType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939955"></a>

## SteamAPI_ISteamFriends_GetProfileItemPropertyString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 177 · prototype

```
S_API const char * SteamAPI_ISteamFriends_GetProfileItemPropertyString(ISteamFriends * self,uint64_steamid steamID,ECommunityProfileItemType itemType,ECommunityProfileItemProperty prop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939956"></a>

## SteamAPI_ISteamFriends_GetProfileItemPropertyUint

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 178 · prototype

```
S_API uint32 SteamAPI_ISteamFriends_GetProfileItemPropertyUint(ISteamFriends * self,uint64_steamid steamID,ECommunityProfileItemType itemType,ECommunityProfileItemProperty prop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939957"></a>

## SteamAPI_SteamUtils_v010

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 183 · prototype

```
S_API ISteamUtils * SteamAPI_SteamUtils_v010()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1939958"></a>

## SteamAPI_SteamUtils

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 185 · function

```
ISteamUtils * SteamAPI_SteamUtils()
```

Возвращает результат SteamAPI_SteamUtils_v010 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает SteamAPI_SteamUtils_v010()
```

<a id="sym-1939959"></a>

## SteamAPI_SteamGameServerUtils_v010

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 188 · prototype

```
S_API ISteamUtils * SteamAPI_SteamGameServerUtils_v010()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1939960"></a>

## SteamAPI_SteamGameServerUtils

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 190 · function

```
ISteamUtils * SteamAPI_SteamGameServerUtils()
```

Возвращает результат SteamAPI_SteamGameServerUtils_v010 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает SteamAPI_SteamGameServerUtils_v010()
```

<a id="sym-1939961"></a>

## SteamAPI_ISteamUtils_GetSecondsSinceAppActive

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 191 · prototype

```
S_API uint32 SteamAPI_ISteamUtils_GetSecondsSinceAppActive(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939962"></a>

## SteamAPI_ISteamUtils_GetSecondsSinceComputerActive

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 192 · prototype

```
S_API uint32 SteamAPI_ISteamUtils_GetSecondsSinceComputerActive(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939963"></a>

## SteamAPI_ISteamUtils_GetConnectedUniverse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 193 · prototype

```
S_API EUniverse SteamAPI_ISteamUtils_GetConnectedUniverse(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939964"></a>

## SteamAPI_ISteamUtils_GetServerRealTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 194 · prototype

```
S_API uint32 SteamAPI_ISteamUtils_GetServerRealTime(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939965"></a>

## SteamAPI_ISteamUtils_GetIPCountry

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 195 · prototype

```
S_API const char * SteamAPI_ISteamUtils_GetIPCountry(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939966"></a>

## SteamAPI_ISteamUtils_GetImageSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 196 · prototype

```
S_API bool SteamAPI_ISteamUtils_GetImageSize(ISteamUtils * self,int iImage,uint32 * pnWidth,uint32 * pnHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939967"></a>

## SteamAPI_ISteamUtils_GetImageRGBA

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 197 · prototype

```
S_API bool SteamAPI_ISteamUtils_GetImageRGBA(ISteamUtils * self,int iImage,uint8 * pubDest,int nDestBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939968"></a>

## SteamAPI_ISteamUtils_GetCurrentBatteryPower

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 198 · prototype

```
S_API uint8 SteamAPI_ISteamUtils_GetCurrentBatteryPower(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939969"></a>

## SteamAPI_ISteamUtils_GetAppID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 199 · prototype

```
S_API uint32 SteamAPI_ISteamUtils_GetAppID(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939970"></a>

## SteamAPI_ISteamUtils_SetOverlayNotificationPosition

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 200 · prototype

```
S_API void SteamAPI_ISteamUtils_SetOverlayNotificationPosition(ISteamUtils * self,ENotificationPosition eNotificationPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939971"></a>

## SteamAPI_ISteamUtils_IsAPICallCompleted

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 201 · prototype

```
S_API bool SteamAPI_ISteamUtils_IsAPICallCompleted(ISteamUtils * self,SteamAPICall_t hSteamAPICall,bool * pbFailed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939972"></a>

## SteamAPI_ISteamUtils_GetAPICallFailureReason

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 202 · prototype

```
S_API ESteamAPICallFailure SteamAPI_ISteamUtils_GetAPICallFailureReason(ISteamUtils * self,SteamAPICall_t hSteamAPICall)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939973"></a>

## SteamAPI_ISteamUtils_GetAPICallResult

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 203 · prototype

```
S_API bool SteamAPI_ISteamUtils_GetAPICallResult(ISteamUtils * self,SteamAPICall_t hSteamAPICall,void * pCallback,int cubCallback,int iCallbackExpected,bool * pbFailed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939974"></a>

## SteamAPI_ISteamUtils_GetIPCCallCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 204 · prototype

```
S_API uint32 SteamAPI_ISteamUtils_GetIPCCallCount(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939975"></a>

## SteamAPI_ISteamUtils_SetWarningMessageHook

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 205 · prototype

```
S_API void SteamAPI_ISteamUtils_SetWarningMessageHook(ISteamUtils * self,SteamAPIWarningMessageHook_t pFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939976"></a>

## SteamAPI_ISteamUtils_IsOverlayEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 206 · prototype

```
S_API bool SteamAPI_ISteamUtils_IsOverlayEnabled(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939977"></a>

## SteamAPI_ISteamUtils_BOverlayNeedsPresent

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 207 · prototype

```
S_API bool SteamAPI_ISteamUtils_BOverlayNeedsPresent(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939978"></a>

## SteamAPI_ISteamUtils_CheckFileSignature

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 208 · prototype

```
S_API SteamAPICall_t SteamAPI_ISteamUtils_CheckFileSignature(ISteamUtils * self,const char * szFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939979"></a>

## SteamAPI_ISteamUtils_ShowGamepadTextInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 209 · prototype

```
S_API bool SteamAPI_ISteamUtils_ShowGamepadTextInput(ISteamUtils * self,EGamepadTextInputMode eInputMode,EGamepadTextInputLineMode eLineInputMode,const char * pchDescription,uint32 unCharMax,const char * pchExistingText)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939980"></a>

## SteamAPI_ISteamUtils_GetEnteredGamepadTextLength

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 210 · prototype

```
S_API uint32 SteamAPI_ISteamUtils_GetEnteredGamepadTextLength(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939981"></a>

## SteamAPI_ISteamUtils_GetEnteredGamepadTextInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 211 · prototype

```
S_API bool SteamAPI_ISteamUtils_GetEnteredGamepadTextInput(ISteamUtils * self,char * pchText,uint32 cchText)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939982"></a>

## SteamAPI_ISteamUtils_GetSteamUILanguage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 212 · prototype

```
S_API const char * SteamAPI_ISteamUtils_GetSteamUILanguage(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939983"></a>

## SteamAPI_ISteamUtils_IsSteamRunningInVR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 213 · prototype

```
S_API bool SteamAPI_ISteamUtils_IsSteamRunningInVR(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939984"></a>

## SteamAPI_ISteamUtils_SetOverlayNotificationInset

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 214 · prototype

```
S_API void SteamAPI_ISteamUtils_SetOverlayNotificationInset(ISteamUtils * self,int nHorizontalInset,int nVerticalInset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939985"></a>

## SteamAPI_ISteamUtils_IsSteamInBigPictureMode

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 215 · prototype

```
S_API bool SteamAPI_ISteamUtils_IsSteamInBigPictureMode(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939986"></a>

## SteamAPI_ISteamUtils_StartVRDashboard

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 216 · prototype

```
S_API void SteamAPI_ISteamUtils_StartVRDashboard(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939987"></a>

## SteamAPI_ISteamUtils_IsVRHeadsetStreamingEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 217 · prototype

```
S_API bool SteamAPI_ISteamUtils_IsVRHeadsetStreamingEnabled(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939988"></a>

## SteamAPI_ISteamUtils_SetVRHeadsetStreamingEnabled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 218 · prototype

```
S_API void SteamAPI_ISteamUtils_SetVRHeadsetStreamingEnabled(ISteamUtils * self,bool bEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939989"></a>

## SteamAPI_ISteamUtils_IsSteamChinaLauncher

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 219 · prototype

```
S_API bool SteamAPI_ISteamUtils_IsSteamChinaLauncher(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939990"></a>

## SteamAPI_ISteamUtils_InitFilterText

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 220 · prototype

```
S_API bool SteamAPI_ISteamUtils_InitFilterText(ISteamUtils * self,uint32 unFilterOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939991"></a>

## SteamAPI_ISteamUtils_FilterText

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 221 · prototype

```
S_API int SteamAPI_ISteamUtils_FilterText(ISteamUtils * self,ETextFilteringContext eContext,uint64_steamid sourceSteamID,const char * pchInputMessage,char * pchOutFilteredText,uint32 nByteSizeOutFilteredText)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939992"></a>

## SteamAPI_ISteamUtils_GetIPv6ConnectivityState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 222 · prototype

```
S_API ESteamIPv6ConnectivityState SteamAPI_ISteamUtils_GetIPv6ConnectivityState(ISteamUtils * self,ESteamIPv6ConnectivityProtocol eProtocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939993"></a>

## SteamAPI_ISteamUtils_IsSteamRunningOnSteamDeck

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 223 · prototype

```
S_API bool SteamAPI_ISteamUtils_IsSteamRunningOnSteamDeck(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939994"></a>

## SteamAPI_ISteamUtils_ShowFloatingGamepadTextInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 224 · prototype

```
S_API bool SteamAPI_ISteamUtils_ShowFloatingGamepadTextInput(ISteamUtils * self,EFloatingGamepadTextInputMode eKeyboardMode,int nTextFieldXPosition,int nTextFieldYPosition,int nTextFieldWidth,int nTextFieldHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939995"></a>

## SteamAPI_ISteamUtils_SetGameLauncherMode

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 225 · prototype

```
S_API void SteamAPI_ISteamUtils_SetGameLauncherMode(ISteamUtils * self,bool bLauncherMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939996"></a>

## SteamAPI_ISteamUtils_DismissFloatingGamepadTextInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 226 · prototype

```
S_API bool SteamAPI_ISteamUtils_DismissFloatingGamepadTextInput(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939997"></a>

## SteamAPI_ISteamUtils_DismissGamepadTextInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 227 · prototype

```
S_API bool SteamAPI_ISteamUtils_DismissGamepadTextInput(ISteamUtils * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1939998"></a>

## SteamAPI_SteamMatchmaking_v009

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 232 · prototype

```
S_API ISteamMatchmaking * SteamAPI_SteamMatchmaking_v009()
```

Комментарий исходника

```
A versioned accessor is exported by the library
```

<a id="sym-1939999"></a>

## SteamAPI_SteamMatchmaking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 234 · function

```
ISteamMatchmaking * SteamAPI_SteamMatchmaking()
```

Возвращает результат SteamAPI_SteamMatchmaking_v009 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает SteamAPI_SteamMatchmaking_v009()
```

<a id="sym-1940000"></a>

## SteamAPI_ISteamMatchmaking_GetFavoriteGameCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steam_api_flat.h, строка 235 · prototype

```
S_API int SteamAPI_ISteamMatchmaking_GetFavoriteGameCount(ISteamMatchmaking * self)
```

Реализация для этой записи пока не установлена.

