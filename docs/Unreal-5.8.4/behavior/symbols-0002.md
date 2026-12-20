# Записи 1001–2000

[По модулям](README.md) · [Предыдущий том](symbols-0001.md) · [Следующий том](symbols-0003.md)

<a id="sym-1001"></a>

## GetMatrix34TrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1921 · method

```
GetMatrix34TrackedDeviceProperty(uint unDeviceIndex,ETrackedDeviceProperty prop,ref ETrackedPropertyError pError)
```

AST · строки 1921–1925

```
1923 Объявляет — HmdMatrix34_t result = FnTable.GetMatrix34TrackedDeviceProperty(unDeviceIndex,prop,ref pError);
1924 Возвращает result
```

<a id="sym-1002"></a>

## GetArrayTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1926 · method

```
GetArrayTrackedDeviceProperty(uint unDeviceIndex,ETrackedDeviceProperty prop,uint propType,IntPtr pBuffer,uint unBufferSize,ref ETrackedPropertyError pError)
```

AST · строки 1926–1930

```
1928 Объявляет — uint result = FnTable.GetArrayTrackedDeviceProperty(unDeviceIndex,prop,propType,pBuffer,unBufferSize,ref pError);
1929 Возвращает result
```

<a id="sym-1003"></a>

## GetStringTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1931 · method

```
GetStringTrackedDeviceProperty(uint unDeviceIndex,ETrackedDeviceProperty prop,System.Text.StringBuilder pchValue,uint unBufferSize,ref ETrackedPropertyError pError)
```

AST · строки 1931–1935

```
1933 Объявляет — uint result = FnTable.GetStringTrackedDeviceProperty(unDeviceIndex,prop,pchValue,unBufferSize,ref pError);
1934 Возвращает result
```

<a id="sym-1004"></a>

## GetPropErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1936 · method

```
GetPropErrorNameFromEnum(ETrackedPropertyError error)
```

AST · строки 1936–1940

```
1938 Объявляет — IntPtr result = FnTable.GetPropErrorNameFromEnum(error);
1939 Возвращает Marshal.PtrToStringAnsi(result)
```

<a id="sym-1005"></a>

## _PollNextEventPacked

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1944 · method

```
_PollNextEventPacked(ref VREvent_t_Packed pEvent,uint uncbVREvent)
```

Явное объявление · строки 1944–1944

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-1006"></a>

## PollNextEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1953 · method

```
PollNextEvent(ref VREvent_t pEvent,uint uncbVREvent)
```

AST · строки 1953–1971

```
1955 Ветка препроцессора — #if !UNITY_METRO
1956   Если (System.Environment.OSVersion.Platform == System.PlatformID.MacOSX) || (System.Environment.OSVersion.Platform == System.PlatformID.Unix)
1959     Объявляет — PollNextEventUnion u;
1960     Объявляет — VREvent_t_Packed event_packed = new VREvent_t_Packed();
1961     Записывает в u.pPollNextEventPacked значение null
1962     Записывает в u.pPollNextEvent значение FnTable.PollNextEvent
1963     Объявляет — bool packed_result = u.pPollNextEventPacked(ref event_packed,(uint)System.Runtime.InteropServices.Marshal.SizeOf(typeof(VREvent_t_Packed)));
1965     Вызывает event_packed.Unpack(ref pEvent)
1966     Возвращает packed_result
1969 Объявляет — bool result = FnTable.PollNextEvent(ref pEvent,uncbVREvent);
1970 Возвращает result
```

<a id="sym-1007"></a>

## PollNextEventWithPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1972 · method

```
PollNextEventWithPose(ETrackingUniverseOrigin eOrigin,ref VREvent_t pEvent,uint uncbVREvent,ref TrackedDevicePose_t pTrackedDevicePose)
```

AST · строки 1972–1976

```
1974 Объявляет — bool result = FnTable.PollNextEventWithPose(eOrigin,ref pEvent,uncbVREvent,ref pTrackedDevicePose);
1975 Возвращает result
```

<a id="sym-1008"></a>

## GetEventTypeNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1977 · method

```
GetEventTypeNameFromEnum(EVREventType eType)
```

AST · строки 1977–1981

```
1979 Объявляет — IntPtr result = FnTable.GetEventTypeNameFromEnum(eType);
1980 Возвращает Marshal.PtrToStringAnsi(result)
```

<a id="sym-1009"></a>

## GetHiddenAreaMesh

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1982 · method

```
GetHiddenAreaMesh(EVREye eEye,EHiddenAreaMeshType type)
```

AST · строки 1982–1986

```
1984 Объявляет — HiddenAreaMesh_t result = FnTable.GetHiddenAreaMesh(eEye,type);
1985 Возвращает result
```

<a id="sym-1010"></a>

## _GetControllerStatePacked

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1990 · method

```
_GetControllerStatePacked(uint unControllerDeviceIndex,ref VRControllerState_t_Packed pControllerState,uint unControllerStateSize)
```

Явное объявление · строки 1990–1990

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-1011"></a>

## GetControllerState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1999 · method

```
GetControllerState(uint unControllerDeviceIndex,ref VRControllerState_t pControllerState,uint unControllerStateSize)
```

AST · строки 1999–2017

```
2001 Ветка препроцессора — #if !UNITY_METRO
2002   Если (System.Environment.OSVersion.Platform == System.PlatformID.MacOSX) || (System.Environment.OSVersion.Platform == System.PlatformID.Unix)
2005     Объявляет — GetControllerStateUnion u;
2006     Объявляет — VRControllerState_t_Packed state_packed = new VRControllerState_t_Packed(pControllerState);
2007     Записывает в u.pGetControllerStatePacked значение null
2008     Записывает в u.pGetControllerState значение FnTable.GetControllerState
2009     Объявляет — bool packed_result = u.pGetControllerStatePacked(unControllerDeviceIndex,ref state_packed,(uint)System.Runtime.InteropServices.Marshal.SizeOf(typeof(VRControllerState_t_Packed)));
2011     Вызывает state_packed.Unpack(ref pControllerState)
2012     Возвращает packed_result
2015 Объявляет — bool result = FnTable.GetControllerState(unControllerDeviceIndex,ref pControllerState,unControllerStateSize);
2016 Возвращает result
```

<a id="sym-1012"></a>

## _GetControllerStateWithPosePacked

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2021 · method

```
_GetControllerStateWithPosePacked(ETrackingUniverseOrigin eOrigin,uint unControllerDeviceIndex,ref VRControllerState_t_Packed pControllerState,uint unControllerStateSize,ref TrackedDevicePose_t pTrackedDevicePose)
```

Явное объявление · строки 2021–2021

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-1013"></a>

## GetControllerStateWithPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2030 · method

```
GetControllerStateWithPose(ETrackingUniverseOrigin eOrigin,uint unControllerDeviceIndex,ref VRControllerState_t pControllerState,uint unControllerStateSize,ref TrackedDevicePose_t pTrackedDevicePose)
```

AST · строки 2030–2048

```
2032 Ветка препроцессора — #if !UNITY_METRO
2033   Если (System.Environment.OSVersion.Platform == System.PlatformID.MacOSX) || (System.Environment.OSVersion.Platform == System.PlatformID.Unix)
2036     Объявляет — GetControllerStateWithPoseUnion u;
2037     Объявляет — VRControllerState_t_Packed state_packed = new VRControllerState_t_Packed(pControllerState);
2038     Записывает в u.pGetControllerStateWithPosePacked значение null
2039     Записывает в u.pGetControllerStateWithPose значение FnTable.GetControllerStateWithPose
2040     Объявляет — bool packed_result = u.pGetControllerStateWithPosePacked(eOrigin,unControllerDeviceIndex,ref state_packed,(uint)System.Runtime.InteropServices.Marshal.SizeOf(typeof(VRControllerState_t_Packed)),ref pTrackedDevicePose);
2042     Вызывает state_packed.Unpack(ref pControllerState)
2043     Возвращает packed_result
2046 Объявляет — bool result = FnTable.GetControllerStateWithPose(eOrigin,unControllerDeviceIndex,ref pControllerState,unControllerStateSize,ref pTrackedDevicePose);
2047 Возвращает result
```

<a id="sym-1014"></a>

## TriggerHapticPulse

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2049 · method

```
TriggerHapticPulse(uint unControllerDeviceIndex,uint unAxisId,ushort usDurationMicroSec)
```

AST · строки 2049–2052

```
2051 Вызывает FnTable.TriggerHapticPulse(unControllerDeviceIndex,unAxisId,usDurationMicroSec)
```

<a id="sym-1015"></a>

## GetButtonIdNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2053 · method

```
GetButtonIdNameFromEnum(EVRButtonId eButtonId)
```

AST · строки 2053–2057

```
2055 Объявляет — IntPtr result = FnTable.GetButtonIdNameFromEnum(eButtonId);
2056 Возвращает Marshal.PtrToStringAnsi(result)
```

<a id="sym-1016"></a>

## GetControllerAxisTypeNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2058 · method

```
GetControllerAxisTypeNameFromEnum(EVRControllerAxisType eAxisType)
```

AST · строки 2058–2062

```
2060 Объявляет — IntPtr result = FnTable.GetControllerAxisTypeNameFromEnum(eAxisType);
2061 Возвращает Marshal.PtrToStringAnsi(result)
```

<a id="sym-1017"></a>

## IsInputAvailable

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2063 · method

```
IsInputAvailable()
```

AST · строки 2063–2067

```
2065 Объявляет — bool result = FnTable.IsInputAvailable();
2066 Возвращает result
```

<a id="sym-1018"></a>

## IsSteamVRDrawingControllers

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2068 · method

```
IsSteamVRDrawingControllers()
```

AST · строки 2068–2072

```
2070 Объявляет — bool result = FnTable.IsSteamVRDrawingControllers();
2071 Возвращает result
```

<a id="sym-1019"></a>

## ShouldApplicationPause

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2073 · method

```
ShouldApplicationPause()
```

AST · строки 2073–2077

```
2075 Объявляет — bool result = FnTable.ShouldApplicationPause();
2076 Возвращает result
```

<a id="sym-1020"></a>

## ShouldApplicationReduceRenderingWork

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2078 · method

```
ShouldApplicationReduceRenderingWork()
```

AST · строки 2078–2082

```
2080 Объявляет — bool result = FnTable.ShouldApplicationReduceRenderingWork();
2081 Возвращает result
```

<a id="sym-1021"></a>

## PerformFirmwareUpdate

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2083 · method

```
PerformFirmwareUpdate(uint unDeviceIndex)
```

AST · строки 2083–2087

```
2085 Объявляет — EVRFirmwareError result = FnTable.PerformFirmwareUpdate(unDeviceIndex);
2086 Возвращает result
```

<a id="sym-1022"></a>

## AcknowledgeQuit_Exiting

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2088 · method

```
AcknowledgeQuit_Exiting()
```

AST · строки 2088–2091

```
2090 Вызывает FnTable.AcknowledgeQuit_Exiting()
```

<a id="sym-1023"></a>

## AcknowledgeQuit_UserPrompt

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2092 · method

```
AcknowledgeQuit_UserPrompt()
```

AST · строки 2092–2095

```
2094 Вызывает FnTable.AcknowledgeQuit_UserPrompt()
```

<a id="sym-1024"></a>

## CVRExtendedDisplay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2102 · method

```
CVRExtendedDisplay(IntPtr pInterface)
```

Границы Ctags · строки 2102–2105

```
2104 Записывает в FnTable значение (IVRExtendedDisplay)Marshal.PtrToStructure(pInterface, typeof(IVRExtendedDisplay))
```

<a id="sym-1025"></a>

## GetWindowBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2106 · method

```
GetWindowBounds(ref int pnX,ref int pnY,ref uint pnWidth,ref uint pnHeight)
```

AST · строки 2106–2113

```
2108 Записывает в pnX значение 0
2109 Записывает в pnY значение 0
2110 Записывает в pnWidth значение 0
2111 Записывает в pnHeight значение 0
2112 Вызывает FnTable.GetWindowBounds(ref pnX,ref pnY,ref pnWidth,ref pnHeight)
```

<a id="sym-1026"></a>

## GetEyeOutputViewport

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2114 · method

```
GetEyeOutputViewport(EVREye eEye,ref uint pnX,ref uint pnY,ref uint pnWidth,ref uint pnHeight)
```

AST · строки 2114–2121

```
2116 Записывает в pnX значение 0
2117 Записывает в pnY значение 0
2118 Записывает в pnWidth значение 0
2119 Записывает в pnHeight значение 0
2120 Вызывает FnTable.GetEyeOutputViewport(eEye,ref pnX,ref pnY,ref pnWidth,ref pnHeight)
```

<a id="sym-1027"></a>

## GetDXGIOutputInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2122 · method

```
GetDXGIOutputInfo(ref int pnAdapterIndex,ref int pnAdapterOutputIndex)
```

AST · строки 2122–2127

```
2124 Записывает в pnAdapterIndex значение 0
2125 Записывает в pnAdapterOutputIndex значение 0
2126 Вызывает FnTable.GetDXGIOutputInfo(ref pnAdapterIndex,ref pnAdapterOutputIndex)
```

<a id="sym-1028"></a>

## CVRTrackedCamera

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2134 · method

```
CVRTrackedCamera(IntPtr pInterface)
```

Границы Ctags · строки 2134–2137

```
2136 Записывает в FnTable значение (IVRTrackedCamera)Marshal.PtrToStructure(pInterface, typeof(IVRTrackedCamera))
```

<a id="sym-1029"></a>

## GetCameraErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2138 · method

```
GetCameraErrorNameFromEnum(EVRTrackedCameraError eCameraError)
```

AST · строки 2138–2142

```
2140 Объявляет — IntPtr result = FnTable.GetCameraErrorNameFromEnum(eCameraError);
2141 Возвращает Marshal.PtrToStringAnsi(result)
```

<a id="sym-1030"></a>

## HasCamera

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2143 · method

```
HasCamera(uint nDeviceIndex,ref bool pHasCamera)
```

AST · строки 2143–2148

```
2145 Записывает в pHasCamera значение false
2146 Объявляет — EVRTrackedCameraError result = FnTable.HasCamera(nDeviceIndex,ref pHasCamera);
2147 Возвращает result
```

<a id="sym-1031"></a>

## GetCameraFrameSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2149 · method

```
GetCameraFrameSize(uint nDeviceIndex,EVRTrackedCameraFrameType eFrameType,ref uint pnWidth,ref uint pnHeight,ref uint pnFrameBufferSize)
```

AST · строки 2149–2156

```
2151 Записывает в pnWidth значение 0
2152 Записывает в pnHeight значение 0
2153 Записывает в pnFrameBufferSize значение 0
2154 Объявляет — EVRTrackedCameraError result = FnTable.GetCameraFrameSize(nDeviceIndex,eFrameType,ref pnWidth,ref pnHeight,ref pnFrameBufferSize);
2155 Возвращает result
```

<a id="sym-1032"></a>

## GetCameraIntrinsics

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2157 · method

```
GetCameraIntrinsics(uint nDeviceIndex,uint nCameraIndex,EVRTrackedCameraFrameType eFrameType,ref HmdVector2_t pFocalLength,ref HmdVector2_t pCenter)
```

AST · строки 2157–2161

```
2159 Объявляет — EVRTrackedCameraError result = FnTable.GetCameraIntrinsics(nDeviceIndex,nCameraIndex,eFrameType,ref pFocalLength,ref pCenter);
2160 Возвращает result
```

<a id="sym-1033"></a>

## GetCameraProjection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2162 · method

```
GetCameraProjection(uint nDeviceIndex,uint nCameraIndex,EVRTrackedCameraFrameType eFrameType,float flZNear,float flZFar,ref HmdMatrix44_t pProjection)
```

AST · строки 2162–2166

```
2164 Объявляет — EVRTrackedCameraError result = FnTable.GetCameraProjection(nDeviceIndex,nCameraIndex,eFrameType,flZNear,flZFar,ref pProjection);
2165 Возвращает result
```

<a id="sym-1034"></a>

## AcquireVideoStreamingService

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2167 · method

```
AcquireVideoStreamingService(uint nDeviceIndex,ref ulong pHandle)
```

AST · строки 2167–2172

```
2169 Записывает в pHandle значение 0
2170 Объявляет — EVRTrackedCameraError result = FnTable.AcquireVideoStreamingService(nDeviceIndex,ref pHandle);
2171 Возвращает result
```

<a id="sym-1035"></a>

## ReleaseVideoStreamingService

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2173 · method

```
ReleaseVideoStreamingService(ulong hTrackedCamera)
```

AST · строки 2173–2177

```
2175 Объявляет — EVRTrackedCameraError result = FnTable.ReleaseVideoStreamingService(hTrackedCamera);
2176 Возвращает result
```

<a id="sym-1036"></a>

## GetVideoStreamFrameBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2178 · method

```
GetVideoStreamFrameBuffer(ulong hTrackedCamera,EVRTrackedCameraFrameType eFrameType,IntPtr pFrameBuffer,uint nFrameBufferSize,ref CameraVideoStreamFrameHeader_t pFrameHeader,uint nFrameHeaderSize)
```

AST · строки 2178–2182

```
2180 Объявляет — EVRTrackedCameraError result = FnTable.GetVideoStreamFrameBuffer(hTrackedCamera,eFrameType,pFrameBuffer,nFrameBufferSize,ref pFrameHeader,nFrameHeaderSize);
2181 Возвращает result
```

<a id="sym-1037"></a>

## GetVideoStreamTextureSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2183 · method

```
GetVideoStreamTextureSize(uint nDeviceIndex,EVRTrackedCameraFrameType eFrameType,ref VRTextureBounds_t pTextureBounds,ref uint pnWidth,ref uint pnHeight)
```

AST · строки 2183–2189

```
2185 Записывает в pnWidth значение 0
2186 Записывает в pnHeight значение 0
2187 Объявляет — EVRTrackedCameraError result = FnTable.GetVideoStreamTextureSize(nDeviceIndex,eFrameType,ref pTextureBounds,ref pnWidth,ref pnHeight);
2188 Возвращает result
```

<a id="sym-1038"></a>

## GetVideoStreamTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2190 · method

```
GetVideoStreamTextureD3D11(ulong hTrackedCamera,EVRTrackedCameraFrameType eFrameType,IntPtr pD3D11DeviceOrResource,ref IntPtr ppD3D11ShaderResourceView,ref CameraVideoStreamFrameHeader_t pFrameHeader,uint nFrameHeaderSize)
```

AST · строки 2190–2194

```
2192 Объявляет — EVRTrackedCameraError result = FnTable.GetVideoStreamTextureD3D11(hTrackedCamera,eFrameType,pD3D11DeviceOrResource,ref ppD3D11ShaderResourceView,ref pFrameHeader,nFrameHeaderSize);
2193 Возвращает result
```

<a id="sym-1039"></a>

## GetVideoStreamTextureGL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2195 · method

```
GetVideoStreamTextureGL(ulong hTrackedCamera,EVRTrackedCameraFrameType eFrameType,ref uint pglTextureId,ref CameraVideoStreamFrameHeader_t pFrameHeader,uint nFrameHeaderSize)
```

AST · строки 2195–2200

```
2197 Записывает в pglTextureId значение 0
2198 Объявляет — EVRTrackedCameraError result = FnTable.GetVideoStreamTextureGL(hTrackedCamera,eFrameType,ref pglTextureId,ref pFrameHeader,nFrameHeaderSize);
2199 Возвращает result
```

<a id="sym-1040"></a>

## ReleaseVideoStreamTextureGL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2201 · method

```
ReleaseVideoStreamTextureGL(ulong hTrackedCamera,uint glTextureId)
```

AST · строки 2201–2205

```
2203 Объявляет — EVRTrackedCameraError result = FnTable.ReleaseVideoStreamTextureGL(hTrackedCamera,glTextureId);
2204 Возвращает result
```

<a id="sym-1041"></a>

## CVRApplications

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2212 · method

```
CVRApplications(IntPtr pInterface)
```

Границы Ctags · строки 2212–2215

```
2214 Записывает в FnTable значение (IVRApplications)Marshal.PtrToStructure(pInterface, typeof(IVRApplications))
```

<a id="sym-1042"></a>

## AddApplicationManifest

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2216 · method

```
AddApplicationManifest(string pchApplicationManifestFullPath,bool bTemporary)
```

AST · строки 2216–2220

```
2218 Объявляет — EVRApplicationError result = FnTable.AddApplicationManifest(pchApplicationManifestFullPath,bTemporary);
2219 Возвращает result
```

<a id="sym-1043"></a>

## RemoveApplicationManifest

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2221 · method

```
RemoveApplicationManifest(string pchApplicationManifestFullPath)
```

AST · строки 2221–2225

```
2223 Объявляет — EVRApplicationError result = FnTable.RemoveApplicationManifest(pchApplicationManifestFullPath);
2224 Возвращает result
```

<a id="sym-1044"></a>

## IsApplicationInstalled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2226 · method

```
IsApplicationInstalled(string pchAppKey)
```

AST · строки 2226–2230

```
2228 Объявляет — bool result = FnTable.IsApplicationInstalled(pchAppKey);
2229 Возвращает result
```

<a id="sym-1045"></a>

## GetApplicationCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2231 · method

```
GetApplicationCount()
```

AST · строки 2231–2235

```
2233 Объявляет — uint result = FnTable.GetApplicationCount();
2234 Возвращает result
```

<a id="sym-1046"></a>

## GetApplicationKeyByIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2236 · method

```
GetApplicationKeyByIndex(uint unApplicationIndex,System.Text.StringBuilder pchAppKeyBuffer,uint unAppKeyBufferLen)
```

AST · строки 2236–2240

```
2238 Объявляет — EVRApplicationError result = FnTable.GetApplicationKeyByIndex(unApplicationIndex,pchAppKeyBuffer,unAppKeyBufferLen);
2239 Возвращает result
```

<a id="sym-1047"></a>

## GetApplicationKeyByProcessId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2241 · method

```
GetApplicationKeyByProcessId(uint unProcessId,System.Text.StringBuilder pchAppKeyBuffer,uint unAppKeyBufferLen)
```

AST · строки 2241–2245

```
2243 Объявляет — EVRApplicationError result = FnTable.GetApplicationKeyByProcessId(unProcessId,pchAppKeyBuffer,unAppKeyBufferLen);
2244 Возвращает result
```

<a id="sym-1048"></a>

## LaunchApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2246 · method

```
LaunchApplication(string pchAppKey)
```

AST · строки 2246–2250

```
2248 Объявляет — EVRApplicationError result = FnTable.LaunchApplication(pchAppKey);
2249 Возвращает result
```

<a id="sym-1049"></a>

## LaunchTemplateApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2251 · method

```
LaunchTemplateApplication(string pchTemplateAppKey,string pchNewAppKey,AppOverrideKeys_t [] pKeys)
```

AST · строки 2251–2255

```
2253 Объявляет — EVRApplicationError result = FnTable.LaunchTemplateApplication(pchTemplateAppKey,pchNewAppKey,pKeys,(uint) pKeys.Length);
2254 Возвращает result
```

<a id="sym-1050"></a>

## LaunchApplicationFromMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2256 · method

```
LaunchApplicationFromMimeType(string pchMimeType,string pchArgs)
```

AST · строки 2256–2260

```
2258 Объявляет — EVRApplicationError result = FnTable.LaunchApplicationFromMimeType(pchMimeType,pchArgs);
2259 Возвращает result
```

<a id="sym-1051"></a>

## LaunchDashboardOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2261 · method

```
LaunchDashboardOverlay(string pchAppKey)
```

AST · строки 2261–2265

```
2263 Объявляет — EVRApplicationError result = FnTable.LaunchDashboardOverlay(pchAppKey);
2264 Возвращает result
```

<a id="sym-1052"></a>

## CancelApplicationLaunch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2266 · method

```
CancelApplicationLaunch(string pchAppKey)
```

AST · строки 2266–2270

```
2268 Объявляет — bool result = FnTable.CancelApplicationLaunch(pchAppKey);
2269 Возвращает result
```

<a id="sym-1053"></a>

## IdentifyApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2271 · method

```
IdentifyApplication(uint unProcessId,string pchAppKey)
```

AST · строки 2271–2275

```
2273 Объявляет — EVRApplicationError result = FnTable.IdentifyApplication(unProcessId,pchAppKey);
2274 Возвращает result
```

<a id="sym-1054"></a>

## GetApplicationProcessId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2276 · method

```
GetApplicationProcessId(string pchAppKey)
```

AST · строки 2276–2280

```
2278 Объявляет — uint result = FnTable.GetApplicationProcessId(pchAppKey);
2279 Возвращает result
```

<a id="sym-1055"></a>

## GetApplicationsErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2281 · method

```
GetApplicationsErrorNameFromEnum(EVRApplicationError error)
```

AST · строки 2281–2285

```
2283 Объявляет — IntPtr result = FnTable.GetApplicationsErrorNameFromEnum(error);
2284 Возвращает Marshal.PtrToStringAnsi(result)
```

<a id="sym-1056"></a>

## GetApplicationPropertyString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2286 · method

```
GetApplicationPropertyString(string pchAppKey,EVRApplicationProperty eProperty,System.Text.StringBuilder pchPropertyValueBuffer,uint unPropertyValueBufferLen,ref EVRApplicationError peError)
```

AST · строки 2286–2290

```
2288 Объявляет — uint result = FnTable.GetApplicationPropertyString(pchAppKey,eProperty,pchPropertyValueBuffer,unPropertyValueBufferLen,ref peError);
2289 Возвращает result
```

<a id="sym-1057"></a>

## GetApplicationPropertyBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2291 · method

```
GetApplicationPropertyBool(string pchAppKey,EVRApplicationProperty eProperty,ref EVRApplicationError peError)
```

AST · строки 2291–2295

```
2293 Объявляет — bool result = FnTable.GetApplicationPropertyBool(pchAppKey,eProperty,ref peError);
2294 Возвращает result
```

<a id="sym-1058"></a>

## GetApplicationPropertyUint64

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2296 · method

```
GetApplicationPropertyUint64(string pchAppKey,EVRApplicationProperty eProperty,ref EVRApplicationError peError)
```

AST · строки 2296–2300

```
2298 Объявляет — ulong result = FnTable.GetApplicationPropertyUint64(pchAppKey,eProperty,ref peError);
2299 Возвращает result
```

<a id="sym-1059"></a>

## SetApplicationAutoLaunch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2301 · method

```
SetApplicationAutoLaunch(string pchAppKey,bool bAutoLaunch)
```

AST · строки 2301–2305

```
2303 Объявляет — EVRApplicationError result = FnTable.SetApplicationAutoLaunch(pchAppKey,bAutoLaunch);
2304 Возвращает result
```

<a id="sym-1060"></a>

## GetApplicationAutoLaunch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2306 · method

```
GetApplicationAutoLaunch(string pchAppKey)
```

AST · строки 2306–2310

```
2308 Объявляет — bool result = FnTable.GetApplicationAutoLaunch(pchAppKey);
2309 Возвращает result
```

<a id="sym-1061"></a>

## SetDefaultApplicationForMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2311 · method

```
SetDefaultApplicationForMimeType(string pchAppKey,string pchMimeType)
```

AST · строки 2311–2315

```
2313 Объявляет — EVRApplicationError result = FnTable.SetDefaultApplicationForMimeType(pchAppKey,pchMimeType);
2314 Возвращает result
```

<a id="sym-1062"></a>

## GetDefaultApplicationForMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2316 · method

```
GetDefaultApplicationForMimeType(string pchMimeType,System.Text.StringBuilder pchAppKeyBuffer,uint unAppKeyBufferLen)
```

AST · строки 2316–2320

```
2318 Объявляет — bool result = FnTable.GetDefaultApplicationForMimeType(pchMimeType,pchAppKeyBuffer,unAppKeyBufferLen);
2319 Возвращает result
```

<a id="sym-1063"></a>

## GetApplicationSupportedMimeTypes

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2321 · method

```
GetApplicationSupportedMimeTypes(string pchAppKey,System.Text.StringBuilder pchMimeTypesBuffer,uint unMimeTypesBuffer)
```

AST · строки 2321–2325

```
2323 Объявляет — bool result = FnTable.GetApplicationSupportedMimeTypes(pchAppKey,pchMimeTypesBuffer,unMimeTypesBuffer);
2324 Возвращает result
```

<a id="sym-1064"></a>

## GetApplicationsThatSupportMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2326 · method

```
GetApplicationsThatSupportMimeType(string pchMimeType,System.Text.StringBuilder pchAppKeysThatSupportBuffer,uint unAppKeysThatSupportBuffer)
```

AST · строки 2326–2330

```
2328 Объявляет — uint result = FnTable.GetApplicationsThatSupportMimeType(pchMimeType,pchAppKeysThatSupportBuffer,unAppKeysThatSupportBuffer);
2329 Возвращает result
```

<a id="sym-1065"></a>

## GetApplicationLaunchArguments

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2331 · method

```
GetApplicationLaunchArguments(uint unHandle,System.Text.StringBuilder pchArgs,uint unArgs)
```

AST · строки 2331–2335

```
2333 Объявляет — uint result = FnTable.GetApplicationLaunchArguments(unHandle,pchArgs,unArgs);
2334 Возвращает result
```

<a id="sym-1066"></a>

## GetStartingApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2336 · method

```
GetStartingApplication(System.Text.StringBuilder pchAppKeyBuffer,uint unAppKeyBufferLen)
```

AST · строки 2336–2340

```
2338 Объявляет — EVRApplicationError result = FnTable.GetStartingApplication(pchAppKeyBuffer,unAppKeyBufferLen);
2339 Возвращает result
```

<a id="sym-1067"></a>

## GetTransitionState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2341 · method

```
GetTransitionState()
```

AST · строки 2341–2345

```
2343 Объявляет — EVRApplicationTransitionState result = FnTable.GetTransitionState();
2344 Возвращает result
```

<a id="sym-1068"></a>

## PerformApplicationPrelaunchCheck

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2346 · method

```
PerformApplicationPrelaunchCheck(string pchAppKey)
```

AST · строки 2346–2350

```
2348 Объявляет — EVRApplicationError result = FnTable.PerformApplicationPrelaunchCheck(pchAppKey);
2349 Возвращает result
```

<a id="sym-1069"></a>

## GetApplicationsTransitionStateNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2351 · method

```
GetApplicationsTransitionStateNameFromEnum(EVRApplicationTransitionState state)
```

AST · строки 2351–2355

```
2353 Объявляет — IntPtr result = FnTable.GetApplicationsTransitionStateNameFromEnum(state);
2354 Возвращает Marshal.PtrToStringAnsi(result)
```

<a id="sym-1070"></a>

## IsQuitUserPromptRequested

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2356 · method

```
IsQuitUserPromptRequested()
```

AST · строки 2356–2360

```
2358 Объявляет — bool result = FnTable.IsQuitUserPromptRequested();
2359 Возвращает result
```

<a id="sym-1071"></a>

## LaunchInternalProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2361 · method

```
LaunchInternalProcess(string pchBinaryPath,string pchArguments,string pchWorkingDirectory)
```

AST · строки 2361–2365

```
2363 Объявляет — EVRApplicationError result = FnTable.LaunchInternalProcess(pchBinaryPath,pchArguments,pchWorkingDirectory);
2364 Возвращает result
```

<a id="sym-1072"></a>

## GetCurrentSceneProcessId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2366 · method

```
GetCurrentSceneProcessId()
```

AST · строки 2366–2370

```
2368 Объявляет — uint result = FnTable.GetCurrentSceneProcessId();
2369 Возвращает result
```

<a id="sym-1073"></a>

## CVRChaperone

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2377 · method

```
CVRChaperone(IntPtr pInterface)
```

Границы Ctags · строки 2377–2380

```
2379 Записывает в FnTable значение (IVRChaperone)Marshal.PtrToStructure(pInterface, typeof(IVRChaperone))
```

<a id="sym-1074"></a>

## GetCalibrationState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2381 · method

```
GetCalibrationState()
```

AST · строки 2381–2385

```
2383 Объявляет — ChaperoneCalibrationState result = FnTable.GetCalibrationState();
2384 Возвращает result
```

<a id="sym-1075"></a>

## GetPlayAreaSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2386 · method

```
GetPlayAreaSize(ref float pSizeX,ref float pSizeZ)
```

AST · строки 2386–2392

```
2388 Записывает в pSizeX значение 0
2389 Записывает в pSizeZ значение 0
2390 Объявляет — bool result = FnTable.GetPlayAreaSize(ref pSizeX,ref pSizeZ);
2391 Возвращает result
```

<a id="sym-1076"></a>

## GetPlayAreaRect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2393 · method

```
GetPlayAreaRect(ref HmdQuad_t rect)
```

AST · строки 2393–2397

```
2395 Объявляет — bool result = FnTable.GetPlayAreaRect(ref rect);
2396 Возвращает result
```

<a id="sym-1077"></a>

## ReloadInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2398 · method

```
ReloadInfo()
```

AST · строки 2398–2401

```
2400 Вызывает FnTable.ReloadInfo()
```

<a id="sym-1078"></a>

## SetSceneColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2402 · method

```
SetSceneColor(HmdColor_t color)
```

AST · строки 2402–2405

```
2404 Вызывает FnTable.SetSceneColor(color)
```

<a id="sym-1079"></a>

## GetBoundsColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2406 · method

```
GetBoundsColor(ref HmdColor_t pOutputColorArray,int nNumOutputColors,float flCollisionBoundsFadeDistance,ref HmdColor_t pOutputCameraColor)
```

AST · строки 2406–2409

```
2408 Вызывает FnTable.GetBoundsColor(ref pOutputColorArray,nNumOutputColors,flCollisionBoundsFadeDistance,ref pOutputCameraColor)
```

<a id="sym-1080"></a>

## AreBoundsVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2410 · method

```
AreBoundsVisible()
```

AST · строки 2410–2414

```
2412 Объявляет — bool result = FnTable.AreBoundsVisible();
2413 Возвращает result
```

<a id="sym-1081"></a>

## ForceBoundsVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2415 · method

```
ForceBoundsVisible(bool bForce)
```

AST · строки 2415–2418

```
2417 Вызывает FnTable.ForceBoundsVisible(bForce)
```

<a id="sym-1082"></a>

## CVRChaperoneSetup

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2425 · method

```
CVRChaperoneSetup(IntPtr pInterface)
```

Границы Ctags · строки 2425–2428

```
2427 Записывает в FnTable значение (IVRChaperoneSetup)Marshal.PtrToStructure(pInterface, typeof(IVRChaperoneSetup))
```

<a id="sym-1083"></a>

## CommitWorkingCopy

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2429 · method

```
CommitWorkingCopy(EChaperoneConfigFile configFile)
```

AST · строки 2429–2433

```
2431 Объявляет — bool result = FnTable.CommitWorkingCopy(configFile);
2432 Возвращает result
```

<a id="sym-1084"></a>

## RevertWorkingCopy

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2434 · method

```
RevertWorkingCopy()
```

AST · строки 2434–2437

```
2436 Вызывает FnTable.RevertWorkingCopy()
```

<a id="sym-1085"></a>

## GetWorkingPlayAreaSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2438 · method

```
GetWorkingPlayAreaSize(ref float pSizeX,ref float pSizeZ)
```

AST · строки 2438–2444

```
2440 Записывает в pSizeX значение 0
2441 Записывает в pSizeZ значение 0
2442 Объявляет — bool result = FnTable.GetWorkingPlayAreaSize(ref pSizeX,ref pSizeZ);
2443 Возвращает result
```

<a id="sym-1086"></a>

## GetWorkingPlayAreaRect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2445 · method

```
GetWorkingPlayAreaRect(ref HmdQuad_t rect)
```

AST · строки 2445–2449

```
2447 Объявляет — bool result = FnTable.GetWorkingPlayAreaRect(ref rect);
2448 Возвращает result
```

<a id="sym-1087"></a>

## GetWorkingCollisionBoundsInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2450 · method

```
GetWorkingCollisionBoundsInfo(out HmdQuad_t [] pQuadsBuffer)
```

AST · строки 2450–2457

```
2452 Объявляет — uint punQuadsCount = 0;
2453 Объявляет — bool result = FnTable.GetWorkingCollisionBoundsInfo(null,ref punQuadsCount);
2454 Записывает в pQuadsBuffer значение new HmdQuad_t[punQuadsCount]
2455 Записывает в result значение FnTable.GetWorkingCollisionBoundsInfo(pQuadsBuffer,ref punQuadsCount)
2456 Возвращает result
```

<a id="sym-1088"></a>

## GetLiveCollisionBoundsInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2458 · method

```
GetLiveCollisionBoundsInfo(out HmdQuad_t [] pQuadsBuffer)
```

AST · строки 2458–2465

```
2460 Объявляет — uint punQuadsCount = 0;
2461 Объявляет — bool result = FnTable.GetLiveCollisionBoundsInfo(null,ref punQuadsCount);
2462 Записывает в pQuadsBuffer значение new HmdQuad_t[punQuadsCount]
2463 Записывает в result значение FnTable.GetLiveCollisionBoundsInfo(pQuadsBuffer,ref punQuadsCount)
2464 Возвращает result
```

<a id="sym-1089"></a>

## GetWorkingSeatedZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2466 · method

```
GetWorkingSeatedZeroPoseToRawTrackingPose(ref HmdMatrix34_t pmatSeatedZeroPoseToRawTrackingPose)
```

AST · строки 2466–2470

```
2468 Объявляет — bool result = FnTable.GetWorkingSeatedZeroPoseToRawTrackingPose(ref pmatSeatedZeroPoseToRawTrackingPose);
2469 Возвращает result
```

<a id="sym-1090"></a>

## GetWorkingStandingZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2471 · method

```
GetWorkingStandingZeroPoseToRawTrackingPose(ref HmdMatrix34_t pmatStandingZeroPoseToRawTrackingPose)
```

AST · строки 2471–2475

```
2473 Объявляет — bool result = FnTable.GetWorkingStandingZeroPoseToRawTrackingPose(ref pmatStandingZeroPoseToRawTrackingPose);
2474 Возвращает result
```

<a id="sym-1091"></a>

## SetWorkingPlayAreaSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2476 · method

```
SetWorkingPlayAreaSize(float sizeX,float sizeZ)
```

AST · строки 2476–2479

```
2478 Вызывает FnTable.SetWorkingPlayAreaSize(sizeX,sizeZ)
```

<a id="sym-1092"></a>

## SetWorkingCollisionBoundsInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2480 · method

```
SetWorkingCollisionBoundsInfo(HmdQuad_t [] pQuadsBuffer)
```

AST · строки 2480–2483

```
2482 Вызывает FnTable.SetWorkingCollisionBoundsInfo(pQuadsBuffer,(uint) pQuadsBuffer.Length)
```

<a id="sym-1093"></a>

## SetWorkingPerimeter

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2484 · method

```
SetWorkingPerimeter(HmdVector2_t [] pPointBuffer)
```

AST · строки 2484–2487

```
2486 Вызывает FnTable.SetWorkingPerimeter(pPointBuffer,(uint) pPointBuffer.Length)
```

<a id="sym-1094"></a>

## SetWorkingSeatedZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2488 · method

```
SetWorkingSeatedZeroPoseToRawTrackingPose(ref HmdMatrix34_t pMatSeatedZeroPoseToRawTrackingPose)
```

AST · строки 2488–2491

```
2490 Вызывает FnTable.SetWorkingSeatedZeroPoseToRawTrackingPose(ref pMatSeatedZeroPoseToRawTrackingPose)
```

<a id="sym-1095"></a>

## SetWorkingStandingZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2492 · method

```
SetWorkingStandingZeroPoseToRawTrackingPose(ref HmdMatrix34_t pMatStandingZeroPoseToRawTrackingPose)
```

AST · строки 2492–2495

```
2494 Вызывает FnTable.SetWorkingStandingZeroPoseToRawTrackingPose(ref pMatStandingZeroPoseToRawTrackingPose)
```

<a id="sym-1096"></a>

## ReloadFromDisk

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2496 · method

```
ReloadFromDisk(EChaperoneConfigFile configFile)
```

AST · строки 2496–2499

```
2498 Вызывает FnTable.ReloadFromDisk(configFile)
```

<a id="sym-1097"></a>

## GetLiveSeatedZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2500 · method

```
GetLiveSeatedZeroPoseToRawTrackingPose(ref HmdMatrix34_t pmatSeatedZeroPoseToRawTrackingPose)
```

AST · строки 2500–2504

```
2502 Объявляет — bool result = FnTable.GetLiveSeatedZeroPoseToRawTrackingPose(ref pmatSeatedZeroPoseToRawTrackingPose);
2503 Возвращает result
```

<a id="sym-1098"></a>

## ExportLiveToBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2505 · method

```
ExportLiveToBuffer(System.Text.StringBuilder pBuffer,ref uint pnBufferLength)
```

AST · строки 2505–2510

```
2507 Записывает в pnBufferLength значение 0
2508 Объявляет — bool result = FnTable.ExportLiveToBuffer(pBuffer,ref pnBufferLength);
2509 Возвращает result
```

<a id="sym-1099"></a>

## ImportFromBufferToWorking

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2511 · method

```
ImportFromBufferToWorking(string pBuffer,uint nImportFlags)
```

AST · строки 2511–2515

```
2513 Объявляет — bool result = FnTable.ImportFromBufferToWorking(pBuffer,nImportFlags);
2514 Возвращает result
```

<a id="sym-1100"></a>

## ShowWorkingSetPreview

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2516 · method

```
ShowWorkingSetPreview()
```

AST · строки 2516–2519

```
2518 Вызывает FnTable.ShowWorkingSetPreview()
```

<a id="sym-1101"></a>

## HideWorkingSetPreview

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2520 · method

```
HideWorkingSetPreview()
```

AST · строки 2520–2523

```
2522 Вызывает FnTable.HideWorkingSetPreview()
```

<a id="sym-1102"></a>

## RoomSetupStarting

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2524 · method

```
RoomSetupStarting()
```

AST · строки 2524–2527

```
2526 Вызывает FnTable.RoomSetupStarting()
```

<a id="sym-1103"></a>

## CVRCompositor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2534 · method

```
CVRCompositor(IntPtr pInterface)
```

Границы Ctags · строки 2534–2537

```
2536 Записывает в FnTable значение (IVRCompositor)Marshal.PtrToStructure(pInterface, typeof(IVRCompositor))
```

<a id="sym-1104"></a>

## SetTrackingSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2538 · method

```
SetTrackingSpace(ETrackingUniverseOrigin eOrigin)
```

AST · строки 2538–2541

```
2540 Вызывает FnTable.SetTrackingSpace(eOrigin)
```

<a id="sym-1105"></a>

## GetTrackingSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2542 · method

```
GetTrackingSpace()
```

AST · строки 2542–2546

```
2544 Объявляет — ETrackingUniverseOrigin result = FnTable.GetTrackingSpace();
2545 Возвращает result
```

<a id="sym-1106"></a>

## WaitGetPoses

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2547 · method

```
WaitGetPoses(TrackedDevicePose_t [] pRenderPoseArray,TrackedDevicePose_t [] pGamePoseArray)
```

AST · строки 2547–2551

```
2549 Объявляет — EVRCompositorError result = FnTable.WaitGetPoses(pRenderPoseArray,(uint) pRenderPoseArray.Length,pGamePoseArray,(uint) pGamePoseArray.Length);
2550 Возвращает result
```

<a id="sym-1107"></a>

## GetLastPoses

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2552 · method

```
GetLastPoses(TrackedDevicePose_t [] pRenderPoseArray,TrackedDevicePose_t [] pGamePoseArray)
```

AST · строки 2552–2556

```
2554 Объявляет — EVRCompositorError result = FnTable.GetLastPoses(pRenderPoseArray,(uint) pRenderPoseArray.Length,pGamePoseArray,(uint) pGamePoseArray.Length);
2555 Возвращает result
```

<a id="sym-1108"></a>

## GetLastPoseForTrackedDeviceIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2557 · method

```
GetLastPoseForTrackedDeviceIndex(uint unDeviceIndex,ref TrackedDevicePose_t pOutputPose,ref TrackedDevicePose_t pOutputGamePose)
```

AST · строки 2557–2561

```
2559 Объявляет — EVRCompositorError result = FnTable.GetLastPoseForTrackedDeviceIndex(unDeviceIndex,ref pOutputPose,ref pOutputGamePose);
2560 Возвращает result
```

<a id="sym-1109"></a>

## Submit

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2562 · method

```
Submit(EVREye eEye,ref Texture_t pTexture,ref VRTextureBounds_t pBounds,EVRSubmitFlags nSubmitFlags)
```

AST · строки 2562–2566

```
2564 Объявляет — EVRCompositorError result = FnTable.Submit(eEye,ref pTexture,ref pBounds,nSubmitFlags);
2565 Возвращает result
```

<a id="sym-1110"></a>

## ClearLastSubmittedFrame

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2567 · method

```
ClearLastSubmittedFrame()
```

AST · строки 2567–2570

```
2569 Вызывает FnTable.ClearLastSubmittedFrame()
```

<a id="sym-1111"></a>

## PostPresentHandoff

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2571 · method

```
PostPresentHandoff()
```

AST · строки 2571–2574

```
2573 Вызывает FnTable.PostPresentHandoff()
```

<a id="sym-1112"></a>

## GetFrameTiming

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2575 · method

```
GetFrameTiming(ref Compositor_FrameTiming pTiming,uint unFramesAgo)
```

AST · строки 2575–2579

```
2577 Объявляет — bool result = FnTable.GetFrameTiming(ref pTiming,unFramesAgo);
2578 Возвращает result
```

<a id="sym-1113"></a>

## GetFrameTimings

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2580 · method

```
GetFrameTimings(Compositor_FrameTiming [] pTiming)
```

AST · строки 2580–2584

```
2582 Объявляет — uint result = FnTable.GetFrameTimings(pTiming,(uint) pTiming.Length);
2583 Возвращает result
```

<a id="sym-1114"></a>

## GetFrameTimeRemaining

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2585 · method

```
GetFrameTimeRemaining()
```

AST · строки 2585–2589

```
2587 Объявляет — float result = FnTable.GetFrameTimeRemaining();
2588 Возвращает result
```

<a id="sym-1115"></a>

## GetCumulativeStats

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2590 · method

```
GetCumulativeStats(ref Compositor_CumulativeStats pStats,uint nStatsSizeInBytes)
```

AST · строки 2590–2593

```
2592 Вызывает FnTable.GetCumulativeStats(ref pStats,nStatsSizeInBytes)
```

<a id="sym-1116"></a>

## FadeToColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2594 · method

```
FadeToColor(float fSeconds,float fRed,float fGreen,float fBlue,float fAlpha,bool bBackground)
```

AST · строки 2594–2597

```
2596 Вызывает FnTable.FadeToColor(fSeconds,fRed,fGreen,fBlue,fAlpha,bBackground)
```

<a id="sym-1117"></a>

## GetCurrentFadeColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2598 · method

```
GetCurrentFadeColor(bool bBackground)
```

AST · строки 2598–2602

```
2600 Объявляет — HmdColor_t result = FnTable.GetCurrentFadeColor(bBackground);
2601 Возвращает result
```

<a id="sym-1118"></a>

## FadeGrid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2603 · method

```
FadeGrid(float fSeconds,bool bFadeIn)
```

AST · строки 2603–2606

```
2605 Вызывает FnTable.FadeGrid(fSeconds,bFadeIn)
```

<a id="sym-1119"></a>

## GetCurrentGridAlpha

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2607 · method

```
GetCurrentGridAlpha()
```

AST · строки 2607–2611

```
2609 Объявляет — float result = FnTable.GetCurrentGridAlpha();
2610 Возвращает result
```

<a id="sym-1120"></a>

## SetSkyboxOverride

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2612 · method

```
SetSkyboxOverride(Texture_t [] pTextures)
```

AST · строки 2612–2616

```
2614 Объявляет — EVRCompositorError result = FnTable.SetSkyboxOverride(pTextures,(uint) pTextures.Length);
2615 Возвращает result
```

<a id="sym-1121"></a>

## ClearSkyboxOverride

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2617 · method

```
ClearSkyboxOverride()
```

AST · строки 2617–2620

```
2619 Вызывает FnTable.ClearSkyboxOverride()
```

<a id="sym-1122"></a>

## CompositorBringToFront

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2621 · method

```
CompositorBringToFront()
```

AST · строки 2621–2624

```
2623 Вызывает FnTable.CompositorBringToFront()
```

<a id="sym-1123"></a>

## CompositorGoToBack

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2625 · method

```
CompositorGoToBack()
```

AST · строки 2625–2628

```
2627 Вызывает FnTable.CompositorGoToBack()
```

<a id="sym-1124"></a>

## CompositorQuit

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2629 · method

```
CompositorQuit()
```

AST · строки 2629–2632

```
2631 Вызывает FnTable.CompositorQuit()
```

<a id="sym-1125"></a>

## IsFullscreen

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2633 · method

```
IsFullscreen()
```

AST · строки 2633–2637

```
2635 Объявляет — bool result = FnTable.IsFullscreen();
2636 Возвращает result
```

<a id="sym-1126"></a>

## GetCurrentSceneFocusProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2638 · method

```
GetCurrentSceneFocusProcess()
```

AST · строки 2638–2642

```
2640 Объявляет — uint result = FnTable.GetCurrentSceneFocusProcess();
2641 Возвращает result
```

<a id="sym-1127"></a>

## GetLastFrameRenderer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2643 · method

```
GetLastFrameRenderer()
```

AST · строки 2643–2647

```
2645 Объявляет — uint result = FnTable.GetLastFrameRenderer();
2646 Возвращает result
```

<a id="sym-1128"></a>

## CanRenderScene

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2648 · method

```
CanRenderScene()
```

AST · строки 2648–2652

```
2650 Объявляет — bool result = FnTable.CanRenderScene();
2651 Возвращает result
```

<a id="sym-1129"></a>

## ShowMirrorWindow

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2653 · method

```
ShowMirrorWindow()
```

AST · строки 2653–2656

```
2655 Вызывает FnTable.ShowMirrorWindow()
```

<a id="sym-1130"></a>

## HideMirrorWindow

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2657 · method

```
HideMirrorWindow()
```

AST · строки 2657–2660

```
2659 Вызывает FnTable.HideMirrorWindow()
```

<a id="sym-1131"></a>

## IsMirrorWindowVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2661 · method

```
IsMirrorWindowVisible()
```

AST · строки 2661–2665

```
2663 Объявляет — bool result = FnTable.IsMirrorWindowVisible();
2664 Возвращает result
```

<a id="sym-1132"></a>

## CompositorDumpImages

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2666 · method

```
CompositorDumpImages()
```

AST · строки 2666–2669

```
2668 Вызывает FnTable.CompositorDumpImages()
```

<a id="sym-1133"></a>

## ShouldAppRenderWithLowResources

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2670 · method

```
ShouldAppRenderWithLowResources()
```

AST · строки 2670–2674

```
2672 Объявляет — bool result = FnTable.ShouldAppRenderWithLowResources();
2673 Возвращает result
```

<a id="sym-1134"></a>

## ForceInterleavedReprojectionOn

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2675 · method

```
ForceInterleavedReprojectionOn(bool bOverride)
```

AST · строки 2675–2678

```
2677 Вызывает FnTable.ForceInterleavedReprojectionOn(bOverride)
```

<a id="sym-1135"></a>

## ForceReconnectProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2679 · method

```
ForceReconnectProcess()
```

AST · строки 2679–2682

```
2681 Вызывает FnTable.ForceReconnectProcess()
```

<a id="sym-1136"></a>

## SuspendRendering

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2683 · method

```
SuspendRendering(bool bSuspend)
```

AST · строки 2683–2686

```
2685 Вызывает FnTable.SuspendRendering(bSuspend)
```

<a id="sym-1137"></a>

## GetMirrorTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2687 · method

```
GetMirrorTextureD3D11(EVREye eEye,IntPtr pD3D11DeviceOrResource,ref IntPtr ppD3D11ShaderResourceView)
```

AST · строки 2687–2691

```
2689 Объявляет — EVRCompositorError result = FnTable.GetMirrorTextureD3D11(eEye,pD3D11DeviceOrResource,ref ppD3D11ShaderResourceView);
2690 Возвращает result
```

<a id="sym-1138"></a>

## ReleaseMirrorTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2692 · method

```
ReleaseMirrorTextureD3D11(IntPtr pD3D11ShaderResourceView)
```

AST · строки 2692–2695

```
2694 Вызывает FnTable.ReleaseMirrorTextureD3D11(pD3D11ShaderResourceView)
```

<a id="sym-1139"></a>

## GetMirrorTextureGL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2696 · method

```
GetMirrorTextureGL(EVREye eEye,ref uint pglTextureId,IntPtr pglSharedTextureHandle)
```

AST · строки 2696–2701

```
2698 Записывает в pglTextureId значение 0
2699 Объявляет — EVRCompositorError result = FnTable.GetMirrorTextureGL(eEye,ref pglTextureId,pglSharedTextureHandle);
2700 Возвращает result
```

<a id="sym-1140"></a>

## ReleaseSharedGLTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2702 · method

```
ReleaseSharedGLTexture(uint glTextureId,IntPtr glSharedTextureHandle)
```

AST · строки 2702–2706

```
2704 Объявляет — bool result = FnTable.ReleaseSharedGLTexture(glTextureId,glSharedTextureHandle);
2705 Возвращает result
```

<a id="sym-1141"></a>

## LockGLSharedTextureForAccess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2707 · method

```
LockGLSharedTextureForAccess(IntPtr glSharedTextureHandle)
```

AST · строки 2707–2710

```
2709 Вызывает FnTable.LockGLSharedTextureForAccess(glSharedTextureHandle)
```

<a id="sym-1142"></a>

## UnlockGLSharedTextureForAccess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2711 · method

```
UnlockGLSharedTextureForAccess(IntPtr glSharedTextureHandle)
```

AST · строки 2711–2714

```
2713 Вызывает FnTable.UnlockGLSharedTextureForAccess(glSharedTextureHandle)
```

<a id="sym-1143"></a>

## GetVulkanInstanceExtensionsRequired

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2715 · method

```
GetVulkanInstanceExtensionsRequired(System.Text.StringBuilder pchValue,uint unBufferSize)
```

AST · строки 2715–2719

```
2717 Объявляет — uint result = FnTable.GetVulkanInstanceExtensionsRequired(pchValue,unBufferSize);
2718 Возвращает result
```

<a id="sym-1144"></a>

## GetVulkanDeviceExtensionsRequired

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2720 · method

```
GetVulkanDeviceExtensionsRequired(IntPtr pPhysicalDevice,System.Text.StringBuilder pchValue,uint unBufferSize)
```

AST · строки 2720–2724

```
2722 Объявляет — uint result = FnTable.GetVulkanDeviceExtensionsRequired(pPhysicalDevice,pchValue,unBufferSize);
2723 Возвращает result
```

<a id="sym-1145"></a>

## SetExplicitTimingMode

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2725 · method

```
SetExplicitTimingMode(EVRCompositorTimingMode eTimingMode)
```

AST · строки 2725–2728

```
2727 Вызывает FnTable.SetExplicitTimingMode(eTimingMode)
```

<a id="sym-1146"></a>

## SubmitExplicitTimingData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2729 · method

```
SubmitExplicitTimingData()
```

AST · строки 2729–2733

```
2731 Объявляет — EVRCompositorError result = FnTable.SubmitExplicitTimingData();
2732 Возвращает result
```

<a id="sym-1147"></a>

## IsMotionSmoothingEnabled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2734 · method

```
IsMotionSmoothingEnabled()
```

AST · строки 2734–2738

```
2736 Объявляет — bool result = FnTable.IsMotionSmoothingEnabled();
2737 Возвращает result
```

<a id="sym-1148"></a>

## IsMotionSmoothingSupported

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2739 · method

```
IsMotionSmoothingSupported()
```

AST · строки 2739–2743

```
2741 Объявляет — bool result = FnTable.IsMotionSmoothingSupported();
2742 Возвращает result
```

<a id="sym-1149"></a>

## IsCurrentSceneFocusAppLoading

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2744 · method

```
IsCurrentSceneFocusAppLoading()
```

AST · строки 2744–2748

```
2746 Объявляет — bool result = FnTable.IsCurrentSceneFocusAppLoading();
2747 Возвращает result
```

<a id="sym-1150"></a>

## CVROverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2755 · method

```
CVROverlay(IntPtr pInterface)
```

Границы Ctags · строки 2755–2758

```
2757 Записывает в FnTable значение (IVROverlay)Marshal.PtrToStructure(pInterface, typeof(IVROverlay))
```

<a id="sym-1151"></a>

## FindOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2759 · method

```
FindOverlay(string pchOverlayKey,ref ulong pOverlayHandle)
```

AST · строки 2759–2764

```
2761 Записывает в pOverlayHandle значение 0
2762 Объявляет — EVROverlayError result = FnTable.FindOverlay(pchOverlayKey,ref pOverlayHandle);
2763 Возвращает result
```

<a id="sym-1152"></a>

## CreateOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2765 · method

```
CreateOverlay(string pchOverlayKey,string pchOverlayName,ref ulong pOverlayHandle)
```

AST · строки 2765–2770

```
2767 Записывает в pOverlayHandle значение 0
2768 Объявляет — EVROverlayError result = FnTable.CreateOverlay(pchOverlayKey,pchOverlayName,ref pOverlayHandle);
2769 Возвращает result
```

<a id="sym-1153"></a>

## DestroyOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2771 · method

```
DestroyOverlay(ulong ulOverlayHandle)
```

AST · строки 2771–2775

```
2773 Объявляет — EVROverlayError result = FnTable.DestroyOverlay(ulOverlayHandle);
2774 Возвращает result
```

<a id="sym-1154"></a>

## SetHighQualityOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2776 · method

```
SetHighQualityOverlay(ulong ulOverlayHandle)
```

AST · строки 2776–2780

```
2778 Объявляет — EVROverlayError result = FnTable.SetHighQualityOverlay(ulOverlayHandle);
2779 Возвращает result
```

<a id="sym-1155"></a>

## GetHighQualityOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2781 · method

```
GetHighQualityOverlay()
```

AST · строки 2781–2785

```
2783 Объявляет — ulong result = FnTable.GetHighQualityOverlay();
2784 Возвращает result
```

<a id="sym-1156"></a>

## GetOverlayKey

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2786 · method

```
GetOverlayKey(ulong ulOverlayHandle,System.Text.StringBuilder pchValue,uint unBufferSize,ref EVROverlayError pError)
```

AST · строки 2786–2790

```
2788 Объявляет — uint result = FnTable.GetOverlayKey(ulOverlayHandle,pchValue,unBufferSize,ref pError);
2789 Возвращает result
```

<a id="sym-1157"></a>

## GetOverlayName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2791 · method

```
GetOverlayName(ulong ulOverlayHandle,System.Text.StringBuilder pchValue,uint unBufferSize,ref EVROverlayError pError)
```

AST · строки 2791–2795

```
2793 Объявляет — uint result = FnTable.GetOverlayName(ulOverlayHandle,pchValue,unBufferSize,ref pError);
2794 Возвращает result
```

<a id="sym-1158"></a>

## SetOverlayName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2796 · method

```
SetOverlayName(ulong ulOverlayHandle,string pchName)
```

AST · строки 2796–2800

```
2798 Объявляет — EVROverlayError result = FnTable.SetOverlayName(ulOverlayHandle,pchName);
2799 Возвращает result
```

<a id="sym-1159"></a>

## GetOverlayImageData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2801 · method

```
GetOverlayImageData(ulong ulOverlayHandle,IntPtr pvBuffer,uint unBufferSize,ref uint punWidth,ref uint punHeight)
```

AST · строки 2801–2807

```
2803 Записывает в punWidth значение 0
2804 Записывает в punHeight значение 0
2805 Объявляет — EVROverlayError result = FnTable.GetOverlayImageData(ulOverlayHandle,pvBuffer,unBufferSize,ref punWidth,ref punHeight);
2806 Возвращает result
```

<a id="sym-1160"></a>

## GetOverlayErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2808 · method

```
GetOverlayErrorNameFromEnum(EVROverlayError error)
```

AST · строки 2808–2812

```
2810 Объявляет — IntPtr result = FnTable.GetOverlayErrorNameFromEnum(error);
2811 Возвращает Marshal.PtrToStringAnsi(result)
```

<a id="sym-1161"></a>

## SetOverlayRenderingPid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2813 · method

```
SetOverlayRenderingPid(ulong ulOverlayHandle,uint unPID)
```

AST · строки 2813–2817

```
2815 Объявляет — EVROverlayError result = FnTable.SetOverlayRenderingPid(ulOverlayHandle,unPID);
2816 Возвращает result
```

<a id="sym-1162"></a>

## GetOverlayRenderingPid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2818 · method

```
GetOverlayRenderingPid(ulong ulOverlayHandle)
```

AST · строки 2818–2822

```
2820 Объявляет — uint result = FnTable.GetOverlayRenderingPid(ulOverlayHandle);
2821 Возвращает result
```

<a id="sym-1163"></a>

## SetOverlayFlag

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2823 · method

```
SetOverlayFlag(ulong ulOverlayHandle,VROverlayFlags eOverlayFlag,bool bEnabled)
```

AST · строки 2823–2827

```
2825 Объявляет — EVROverlayError result = FnTable.SetOverlayFlag(ulOverlayHandle,eOverlayFlag,bEnabled);
2826 Возвращает result
```

<a id="sym-1164"></a>

## GetOverlayFlag

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2828 · method

```
GetOverlayFlag(ulong ulOverlayHandle,VROverlayFlags eOverlayFlag,ref bool pbEnabled)
```

AST · строки 2828–2833

```
2830 Записывает в pbEnabled значение false
2831 Объявляет — EVROverlayError result = FnTable.GetOverlayFlag(ulOverlayHandle,eOverlayFlag,ref pbEnabled);
2832 Возвращает result
```

<a id="sym-1165"></a>

## SetOverlayColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2834 · method

```
SetOverlayColor(ulong ulOverlayHandle,float fRed,float fGreen,float fBlue)
```

AST · строки 2834–2838

```
2836 Объявляет — EVROverlayError result = FnTable.SetOverlayColor(ulOverlayHandle,fRed,fGreen,fBlue);
2837 Возвращает result
```

<a id="sym-1166"></a>

## GetOverlayColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2839 · method

```
GetOverlayColor(ulong ulOverlayHandle,ref float pfRed,ref float pfGreen,ref float pfBlue)
```

AST · строки 2839–2846

```
2841 Записывает в pfRed значение 0
2842 Записывает в pfGreen значение 0
2843 Записывает в pfBlue значение 0
2844 Объявляет — EVROverlayError result = FnTable.GetOverlayColor(ulOverlayHandle,ref pfRed,ref pfGreen,ref pfBlue);
2845 Возвращает result
```

<a id="sym-1167"></a>

## SetOverlayAlpha

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2847 · method

```
SetOverlayAlpha(ulong ulOverlayHandle,float fAlpha)
```

AST · строки 2847–2851

```
2849 Объявляет — EVROverlayError result = FnTable.SetOverlayAlpha(ulOverlayHandle,fAlpha);
2850 Возвращает result
```

<a id="sym-1168"></a>

## GetOverlayAlpha

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2852 · method

```
GetOverlayAlpha(ulong ulOverlayHandle,ref float pfAlpha)
```

AST · строки 2852–2857

```
2854 Записывает в pfAlpha значение 0
2855 Объявляет — EVROverlayError result = FnTable.GetOverlayAlpha(ulOverlayHandle,ref pfAlpha);
2856 Возвращает result
```

<a id="sym-1169"></a>

## SetOverlayTexelAspect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2858 · method

```
SetOverlayTexelAspect(ulong ulOverlayHandle,float fTexelAspect)
```

AST · строки 2858–2862

```
2860 Объявляет — EVROverlayError result = FnTable.SetOverlayTexelAspect(ulOverlayHandle,fTexelAspect);
2861 Возвращает result
```

<a id="sym-1170"></a>

## GetOverlayTexelAspect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2863 · method

```
GetOverlayTexelAspect(ulong ulOverlayHandle,ref float pfTexelAspect)
```

AST · строки 2863–2868

```
2865 Записывает в pfTexelAspect значение 0
2866 Объявляет — EVROverlayError result = FnTable.GetOverlayTexelAspect(ulOverlayHandle,ref pfTexelAspect);
2867 Возвращает result
```

<a id="sym-1171"></a>

## SetOverlaySortOrder

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2869 · method

```
SetOverlaySortOrder(ulong ulOverlayHandle,uint unSortOrder)
```

AST · строки 2869–2873

```
2871 Объявляет — EVROverlayError result = FnTable.SetOverlaySortOrder(ulOverlayHandle,unSortOrder);
2872 Возвращает result
```

<a id="sym-1172"></a>

## GetOverlaySortOrder

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2874 · method

```
GetOverlaySortOrder(ulong ulOverlayHandle,ref uint punSortOrder)
```

AST · строки 2874–2879

```
2876 Записывает в punSortOrder значение 0
2877 Объявляет — EVROverlayError result = FnTable.GetOverlaySortOrder(ulOverlayHandle,ref punSortOrder);
2878 Возвращает result
```

<a id="sym-1173"></a>

## SetOverlayWidthInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2880 · method

```
SetOverlayWidthInMeters(ulong ulOverlayHandle,float fWidthInMeters)
```

AST · строки 2880–2884

```
2882 Объявляет — EVROverlayError result = FnTable.SetOverlayWidthInMeters(ulOverlayHandle,fWidthInMeters);
2883 Возвращает result
```

<a id="sym-1174"></a>

## GetOverlayWidthInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2885 · method

```
GetOverlayWidthInMeters(ulong ulOverlayHandle,ref float pfWidthInMeters)
```

AST · строки 2885–2890

```
2887 Записывает в pfWidthInMeters значение 0
2888 Объявляет — EVROverlayError result = FnTable.GetOverlayWidthInMeters(ulOverlayHandle,ref pfWidthInMeters);
2889 Возвращает result
```

<a id="sym-1175"></a>

## SetOverlayAutoCurveDistanceRangeInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2891 · method

```
SetOverlayAutoCurveDistanceRangeInMeters(ulong ulOverlayHandle,float fMinDistanceInMeters,float fMaxDistanceInMeters)
```

AST · строки 2891–2895

```
2893 Объявляет — EVROverlayError result = FnTable.SetOverlayAutoCurveDistanceRangeInMeters(ulOverlayHandle,fMinDistanceInMeters,fMaxDistanceInMeters);
2894 Возвращает result
```

<a id="sym-1176"></a>

## GetOverlayAutoCurveDistanceRangeInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2896 · method

```
GetOverlayAutoCurveDistanceRangeInMeters(ulong ulOverlayHandle,ref float pfMinDistanceInMeters,ref float pfMaxDistanceInMeters)
```

AST · строки 2896–2902

```
2898 Записывает в pfMinDistanceInMeters значение 0
2899 Записывает в pfMaxDistanceInMeters значение 0
2900 Объявляет — EVROverlayError result = FnTable.GetOverlayAutoCurveDistanceRangeInMeters(ulOverlayHandle,ref pfMinDistanceInMeters,ref pfMaxDistanceInMeters);
2901 Возвращает result
```

<a id="sym-1177"></a>

## SetOverlayTextureColorSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2903 · method

```
SetOverlayTextureColorSpace(ulong ulOverlayHandle,EColorSpace eTextureColorSpace)
```

AST · строки 2903–2907

```
2905 Объявляет — EVROverlayError result = FnTable.SetOverlayTextureColorSpace(ulOverlayHandle,eTextureColorSpace);
2906 Возвращает result
```

<a id="sym-1178"></a>

## GetOverlayTextureColorSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2908 · method

```
GetOverlayTextureColorSpace(ulong ulOverlayHandle,ref EColorSpace peTextureColorSpace)
```

AST · строки 2908–2912

```
2910 Объявляет — EVROverlayError result = FnTable.GetOverlayTextureColorSpace(ulOverlayHandle,ref peTextureColorSpace);
2911 Возвращает result
```

<a id="sym-1179"></a>

## SetOverlayTextureBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2913 · method

```
SetOverlayTextureBounds(ulong ulOverlayHandle,ref VRTextureBounds_t pOverlayTextureBounds)
```

AST · строки 2913–2917

```
2915 Объявляет — EVROverlayError result = FnTable.SetOverlayTextureBounds(ulOverlayHandle,ref pOverlayTextureBounds);
2916 Возвращает result
```

<a id="sym-1180"></a>

## GetOverlayTextureBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2918 · method

```
GetOverlayTextureBounds(ulong ulOverlayHandle,ref VRTextureBounds_t pOverlayTextureBounds)
```

AST · строки 2918–2922

```
2920 Объявляет — EVROverlayError result = FnTable.GetOverlayTextureBounds(ulOverlayHandle,ref pOverlayTextureBounds);
2921 Возвращает result
```

<a id="sym-1181"></a>

## GetOverlayRenderModel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2923 · method

```
GetOverlayRenderModel(ulong ulOverlayHandle,System.Text.StringBuilder pchValue,uint unBufferSize,ref HmdColor_t pColor,ref EVROverlayError pError)
```

AST · строки 2923–2927

```
2925 Объявляет — uint result = FnTable.GetOverlayRenderModel(ulOverlayHandle,pchValue,unBufferSize,ref pColor,ref pError);
2926 Возвращает result
```

<a id="sym-1182"></a>

## SetOverlayRenderModel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2928 · method

```
SetOverlayRenderModel(ulong ulOverlayHandle,string pchRenderModel,ref HmdColor_t pColor)
```

AST · строки 2928–2932

```
2930 Объявляет — EVROverlayError result = FnTable.SetOverlayRenderModel(ulOverlayHandle,pchRenderModel,ref pColor);
2931 Возвращает result
```

<a id="sym-1183"></a>

## GetOverlayTransformType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2933 · method

```
GetOverlayTransformType(ulong ulOverlayHandle,ref VROverlayTransformType peTransformType)
```

AST · строки 2933–2937

```
2935 Объявляет — EVROverlayError result = FnTable.GetOverlayTransformType(ulOverlayHandle,ref peTransformType);
2936 Возвращает result
```

<a id="sym-1184"></a>

## SetOverlayTransformAbsolute

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2938 · method

```
SetOverlayTransformAbsolute(ulong ulOverlayHandle,ETrackingUniverseOrigin eTrackingOrigin,ref HmdMatrix34_t pmatTrackingOriginToOverlayTransform)
```

AST · строки 2938–2942

```
2940 Объявляет — EVROverlayError result = FnTable.SetOverlayTransformAbsolute(ulOverlayHandle,eTrackingOrigin,ref pmatTrackingOriginToOverlayTransform);
2941 Возвращает result
```

<a id="sym-1185"></a>

## GetOverlayTransformAbsolute

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2943 · method

```
GetOverlayTransformAbsolute(ulong ulOverlayHandle,ref ETrackingUniverseOrigin peTrackingOrigin,ref HmdMatrix34_t pmatTrackingOriginToOverlayTransform)
```

AST · строки 2943–2947

```
2945 Объявляет — EVROverlayError result = FnTable.GetOverlayTransformAbsolute(ulOverlayHandle,ref peTrackingOrigin,ref pmatTrackingOriginToOverlayTransform);
2946 Возвращает result
```

<a id="sym-1186"></a>

## SetOverlayTransformTrackedDeviceRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2948 · method

```
SetOverlayTransformTrackedDeviceRelative(ulong ulOverlayHandle,uint unTrackedDevice,ref HmdMatrix34_t pmatTrackedDeviceToOverlayTransform)
```

AST · строки 2948–2952

```
2950 Объявляет — EVROverlayError result = FnTable.SetOverlayTransformTrackedDeviceRelative(ulOverlayHandle,unTrackedDevice,ref pmatTrackedDeviceToOverlayTransform);
2951 Возвращает result
```

<a id="sym-1187"></a>

## GetOverlayTransformTrackedDeviceRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2953 · method

```
GetOverlayTransformTrackedDeviceRelative(ulong ulOverlayHandle,ref uint punTrackedDevice,ref HmdMatrix34_t pmatTrackedDeviceToOverlayTransform)
```

AST · строки 2953–2958

```
2955 Записывает в punTrackedDevice значение 0
2956 Объявляет — EVROverlayError result = FnTable.GetOverlayTransformTrackedDeviceRelative(ulOverlayHandle,ref punTrackedDevice,ref pmatTrackedDeviceToOverlayTransform);
2957 Возвращает result
```

<a id="sym-1188"></a>

## SetOverlayTransformTrackedDeviceComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2959 · method

```
SetOverlayTransformTrackedDeviceComponent(ulong ulOverlayHandle,uint unDeviceIndex,string pchComponentName)
```

AST · строки 2959–2963

```
2961 Объявляет — EVROverlayError result = FnTable.SetOverlayTransformTrackedDeviceComponent(ulOverlayHandle,unDeviceIndex,pchComponentName);
2962 Возвращает result
```

<a id="sym-1189"></a>

## GetOverlayTransformTrackedDeviceComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2964 · method

```
GetOverlayTransformTrackedDeviceComponent(ulong ulOverlayHandle,ref uint punDeviceIndex,System.Text.StringBuilder pchComponentName,uint unComponentNameSize)
```

AST · строки 2964–2969

```
2966 Записывает в punDeviceIndex значение 0
2967 Объявляет — EVROverlayError result = FnTable.GetOverlayTransformTrackedDeviceComponent(ulOverlayHandle,ref punDeviceIndex,pchComponentName,unComponentNameSize);
2968 Возвращает result
```

<a id="sym-1190"></a>

## GetOverlayTransformOverlayRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2970 · method

```
GetOverlayTransformOverlayRelative(ulong ulOverlayHandle,ref ulong ulOverlayHandleParent,ref HmdMatrix34_t pmatParentOverlayToOverlayTransform)
```

AST · строки 2970–2975

```
2972 Записывает в ulOverlayHandleParent значение 0
2973 Объявляет — EVROverlayError result = FnTable.GetOverlayTransformOverlayRelative(ulOverlayHandle,ref ulOverlayHandleParent,ref pmatParentOverlayToOverlayTransform);
2974 Возвращает result
```

<a id="sym-1191"></a>

## SetOverlayTransformOverlayRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2976 · method

```
SetOverlayTransformOverlayRelative(ulong ulOverlayHandle,ulong ulOverlayHandleParent,ref HmdMatrix34_t pmatParentOverlayToOverlayTransform)
```

AST · строки 2976–2980

```
2978 Объявляет — EVROverlayError result = FnTable.SetOverlayTransformOverlayRelative(ulOverlayHandle,ulOverlayHandleParent,ref pmatParentOverlayToOverlayTransform);
2979 Возвращает result
```

<a id="sym-1192"></a>

## ShowOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2981 · method

```
ShowOverlay(ulong ulOverlayHandle)
```

AST · строки 2981–2985

```
2983 Объявляет — EVROverlayError result = FnTable.ShowOverlay(ulOverlayHandle);
2984 Возвращает result
```

<a id="sym-1193"></a>

## HideOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2986 · method

```
HideOverlay(ulong ulOverlayHandle)
```

AST · строки 2986–2990

```
2988 Объявляет — EVROverlayError result = FnTable.HideOverlay(ulOverlayHandle);
2989 Возвращает result
```

<a id="sym-1194"></a>

## IsOverlayVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2991 · method

```
IsOverlayVisible(ulong ulOverlayHandle)
```

AST · строки 2991–2995

```
2993 Объявляет — bool result = FnTable.IsOverlayVisible(ulOverlayHandle);
2994 Возвращает result
```

<a id="sym-1195"></a>

## GetTransformForOverlayCoordinates

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 2996 · method

```
GetTransformForOverlayCoordinates(ulong ulOverlayHandle,ETrackingUniverseOrigin eTrackingOrigin,HmdVector2_t coordinatesInOverlay,ref HmdMatrix34_t pmatTransform)
```

AST · строки 2996–3000

```
2998 Объявляет — EVROverlayError result = FnTable.GetTransformForOverlayCoordinates(ulOverlayHandle,eTrackingOrigin,coordinatesInOverlay,ref pmatTransform);
2999 Возвращает result
```

<a id="sym-1196"></a>

## _PollNextOverlayEventPacked

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3004 · method

```
_PollNextOverlayEventPacked(ulong ulOverlayHandle,ref VREvent_t_Packed pEvent,uint uncbVREvent)
```

Явное объявление · строки 3004–3004

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-1197"></a>

## PollNextOverlayEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3013 · method

```
PollNextOverlayEvent(ulong ulOverlayHandle,ref VREvent_t pEvent,uint uncbVREvent)
```

AST · строки 3013–3031

```
3015 Ветка препроцессора — #if !UNITY_METRO
3016   Если (System.Environment.OSVersion.Platform == System.PlatformID.MacOSX) || (System.Environment.OSVersion.Platform == System.PlatformID.Unix)
3019     Объявляет — PollNextOverlayEventUnion u;
3020     Объявляет — VREvent_t_Packed event_packed = new VREvent_t_Packed();
3021     Записывает в u.pPollNextOverlayEventPacked значение null
3022     Записывает в u.pPollNextOverlayEvent значение FnTable.PollNextOverlayEvent
3023     Объявляет — bool packed_result = u.pPollNextOverlayEventPacked(ulOverlayHandle,ref event_packed,(uint)System.Runtime.InteropServices.Marshal.SizeOf(typeof(VREvent_t_Packed)));
3025     Вызывает event_packed.Unpack(ref pEvent)
3026     Возвращает packed_result
3029 Объявляет — bool result = FnTable.PollNextOverlayEvent(ulOverlayHandle,ref pEvent,uncbVREvent);
3030 Возвращает result
```

<a id="sym-1198"></a>

## GetOverlayInputMethod

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3032 · method

```
GetOverlayInputMethod(ulong ulOverlayHandle,ref VROverlayInputMethod peInputMethod)
```

AST · строки 3032–3036

```
3034 Объявляет — EVROverlayError result = FnTable.GetOverlayInputMethod(ulOverlayHandle,ref peInputMethod);
3035 Возвращает result
```

<a id="sym-1199"></a>

## SetOverlayInputMethod

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3037 · method

```
SetOverlayInputMethod(ulong ulOverlayHandle,VROverlayInputMethod eInputMethod)
```

AST · строки 3037–3041

```
3039 Объявляет — EVROverlayError result = FnTable.SetOverlayInputMethod(ulOverlayHandle,eInputMethod);
3040 Возвращает result
```

<a id="sym-1200"></a>

## GetOverlayMouseScale

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3042 · method

```
GetOverlayMouseScale(ulong ulOverlayHandle,ref HmdVector2_t pvecMouseScale)
```

AST · строки 3042–3046

```
3044 Объявляет — EVROverlayError result = FnTable.GetOverlayMouseScale(ulOverlayHandle,ref pvecMouseScale);
3045 Возвращает result
```

<a id="sym-1201"></a>

## SetOverlayMouseScale

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3047 · method

```
SetOverlayMouseScale(ulong ulOverlayHandle,ref HmdVector2_t pvecMouseScale)
```

AST · строки 3047–3051

```
3049 Объявляет — EVROverlayError result = FnTable.SetOverlayMouseScale(ulOverlayHandle,ref pvecMouseScale);
3050 Возвращает result
```

<a id="sym-1202"></a>

## ComputeOverlayIntersection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3052 · method

```
ComputeOverlayIntersection(ulong ulOverlayHandle,ref VROverlayIntersectionParams_t pParams,ref VROverlayIntersectionResults_t pResults)
```

AST · строки 3052–3056

```
3054 Объявляет — bool result = FnTable.ComputeOverlayIntersection(ulOverlayHandle,ref pParams,ref pResults);
3055 Возвращает result
```

<a id="sym-1203"></a>

## IsHoverTargetOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3057 · method

```
IsHoverTargetOverlay(ulong ulOverlayHandle)
```

AST · строки 3057–3061

```
3059 Объявляет — bool result = FnTable.IsHoverTargetOverlay(ulOverlayHandle);
3060 Возвращает result
```

<a id="sym-1204"></a>

## GetGamepadFocusOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3062 · method

```
GetGamepadFocusOverlay()
```

AST · строки 3062–3066

```
3064 Объявляет — ulong result = FnTable.GetGamepadFocusOverlay();
3065 Возвращает result
```

<a id="sym-1205"></a>

## SetGamepadFocusOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3067 · method

```
SetGamepadFocusOverlay(ulong ulNewFocusOverlay)
```

AST · строки 3067–3071

```
3069 Объявляет — EVROverlayError result = FnTable.SetGamepadFocusOverlay(ulNewFocusOverlay);
3070 Возвращает result
```

<a id="sym-1206"></a>

## SetOverlayNeighbor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3072 · method

```
SetOverlayNeighbor(EOverlayDirection eDirection,ulong ulFrom,ulong ulTo)
```

AST · строки 3072–3076

```
3074 Объявляет — EVROverlayError result = FnTable.SetOverlayNeighbor(eDirection,ulFrom,ulTo);
3075 Возвращает result
```

<a id="sym-1207"></a>

## MoveGamepadFocusToNeighbor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3077 · method

```
MoveGamepadFocusToNeighbor(EOverlayDirection eDirection,ulong ulFrom)
```

AST · строки 3077–3081

```
3079 Объявляет — EVROverlayError result = FnTable.MoveGamepadFocusToNeighbor(eDirection,ulFrom);
3080 Возвращает result
```

<a id="sym-1208"></a>

## SetOverlayDualAnalogTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3082 · method

```
SetOverlayDualAnalogTransform(ulong ulOverlay,EDualAnalogWhich eWhich,ref HmdVector2_t pvCenter,float fRadius)
```

AST · строки 3082–3086

```
3084 Объявляет — EVROverlayError result = FnTable.SetOverlayDualAnalogTransform(ulOverlay,eWhich,ref pvCenter,fRadius);
3085 Возвращает result
```

<a id="sym-1209"></a>

## GetOverlayDualAnalogTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3087 · method

```
GetOverlayDualAnalogTransform(ulong ulOverlay,EDualAnalogWhich eWhich,ref HmdVector2_t pvCenter,ref float pfRadius)
```

AST · строки 3087–3092

```
3089 Записывает в pfRadius значение 0
3090 Объявляет — EVROverlayError result = FnTable.GetOverlayDualAnalogTransform(ulOverlay,eWhich,ref pvCenter,ref pfRadius);
3091 Возвращает result
```

<a id="sym-1210"></a>

## SetOverlayTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3093 · method

```
SetOverlayTexture(ulong ulOverlayHandle,ref Texture_t pTexture)
```

AST · строки 3093–3097

```
3095 Объявляет — EVROverlayError result = FnTable.SetOverlayTexture(ulOverlayHandle,ref pTexture);
3096 Возвращает result
```

<a id="sym-1211"></a>

## ClearOverlayTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3098 · method

```
ClearOverlayTexture(ulong ulOverlayHandle)
```

AST · строки 3098–3102

```
3100 Объявляет — EVROverlayError result = FnTable.ClearOverlayTexture(ulOverlayHandle);
3101 Возвращает result
```

<a id="sym-1212"></a>

## SetOverlayRaw

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3103 · method

```
SetOverlayRaw(ulong ulOverlayHandle,IntPtr pvBuffer,uint unWidth,uint unHeight,uint unDepth)
```

AST · строки 3103–3107

```
3105 Объявляет — EVROverlayError result = FnTable.SetOverlayRaw(ulOverlayHandle,pvBuffer,unWidth,unHeight,unDepth);
3106 Возвращает result
```

<a id="sym-1213"></a>

## SetOverlayFromFile

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3108 · method

```
SetOverlayFromFile(ulong ulOverlayHandle,string pchFilePath)
```

AST · строки 3108–3112

```
3110 Объявляет — EVROverlayError result = FnTable.SetOverlayFromFile(ulOverlayHandle,pchFilePath);
3111 Возвращает result
```

<a id="sym-1214"></a>

## GetOverlayTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3113 · method

```
GetOverlayTexture(ulong ulOverlayHandle,ref IntPtr pNativeTextureHandle,IntPtr pNativeTextureRef,ref uint pWidth,ref uint pHeight,ref uint pNativeFormat,ref ETextureType pAPIType,ref EColorSpace pColorSpace,ref VRTextureBounds_t pTextureBounds)
```

AST · строки 3113–3120

```
3115 Записывает в pWidth значение 0
3116 Записывает в pHeight значение 0
3117 Записывает в pNativeFormat значение 0
3118 Объявляет — EVROverlayError result = FnTable.GetOverlayTexture(ulOverlayHandle,ref pNativeTextureHandle,pNativeTextureRef,ref pWidth,ref pHeight,ref pNativeFormat,ref pAPIType,ref pColorSpace,ref pTextureBounds);
3119 Возвращает result
```

<a id="sym-1215"></a>

## ReleaseNativeOverlayHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3121 · method

```
ReleaseNativeOverlayHandle(ulong ulOverlayHandle,IntPtr pNativeTextureHandle)
```

AST · строки 3121–3125

```
3123 Объявляет — EVROverlayError result = FnTable.ReleaseNativeOverlayHandle(ulOverlayHandle,pNativeTextureHandle);
3124 Возвращает result
```

<a id="sym-1216"></a>

## GetOverlayTextureSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3126 · method

```
GetOverlayTextureSize(ulong ulOverlayHandle,ref uint pWidth,ref uint pHeight)
```

AST · строки 3126–3132

```
3128 Записывает в pWidth значение 0
3129 Записывает в pHeight значение 0
3130 Объявляет — EVROverlayError result = FnTable.GetOverlayTextureSize(ulOverlayHandle,ref pWidth,ref pHeight);
3131 Возвращает result
```

<a id="sym-1217"></a>

## CreateDashboardOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3133 · method

```
CreateDashboardOverlay(string pchOverlayKey,string pchOverlayFriendlyName,ref ulong pMainHandle,ref ulong pThumbnailHandle)
```

AST · строки 3133–3139

```
3135 Записывает в pMainHandle значение 0
3136 Записывает в pThumbnailHandle значение 0
3137 Объявляет — EVROverlayError result = FnTable.CreateDashboardOverlay(pchOverlayKey,pchOverlayFriendlyName,ref pMainHandle,ref pThumbnailHandle);
3138 Возвращает result
```

<a id="sym-1218"></a>

## IsDashboardVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3140 · method

```
IsDashboardVisible()
```

AST · строки 3140–3144

```
3142 Объявляет — bool result = FnTable.IsDashboardVisible();
3143 Возвращает result
```

<a id="sym-1219"></a>

## IsActiveDashboardOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3145 · method

```
IsActiveDashboardOverlay(ulong ulOverlayHandle)
```

AST · строки 3145–3149

```
3147 Объявляет — bool result = FnTable.IsActiveDashboardOverlay(ulOverlayHandle);
3148 Возвращает result
```

<a id="sym-1220"></a>

## SetDashboardOverlaySceneProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3150 · method

```
SetDashboardOverlaySceneProcess(ulong ulOverlayHandle,uint unProcessId)
```

AST · строки 3150–3154

```
3152 Объявляет — EVROverlayError result = FnTable.SetDashboardOverlaySceneProcess(ulOverlayHandle,unProcessId);
3153 Возвращает result
```

<a id="sym-1221"></a>

## GetDashboardOverlaySceneProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3155 · method

```
GetDashboardOverlaySceneProcess(ulong ulOverlayHandle,ref uint punProcessId)
```

AST · строки 3155–3160

```
3157 Записывает в punProcessId значение 0
3158 Объявляет — EVROverlayError result = FnTable.GetDashboardOverlaySceneProcess(ulOverlayHandle,ref punProcessId);
3159 Возвращает result
```

<a id="sym-1222"></a>

## ShowDashboard

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3161 · method

```
ShowDashboard(string pchOverlayToShow)
```

AST · строки 3161–3164

```
3163 Вызывает FnTable.ShowDashboard(pchOverlayToShow)
```

<a id="sym-1223"></a>

## GetPrimaryDashboardDevice

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3165 · method

```
GetPrimaryDashboardDevice()
```

AST · строки 3165–3169

```
3167 Объявляет — uint result = FnTable.GetPrimaryDashboardDevice();
3168 Возвращает result
```

<a id="sym-1224"></a>

## ShowKeyboard

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3170 · method

```
ShowKeyboard(int eInputMode,int eLineInputMode,string pchDescription,uint unCharMax,string pchExistingText,bool bUseMinimalMode,ulong uUserValue)
```

AST · строки 3170–3174

```
3172 Объявляет — EVROverlayError result = FnTable.ShowKeyboard(eInputMode,eLineInputMode,pchDescription,unCharMax,pchExistingText,bUseMinimalMode,uUserValue);
3173 Возвращает result
```

<a id="sym-1225"></a>

## ShowKeyboardForOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3175 · method

```
ShowKeyboardForOverlay(ulong ulOverlayHandle,int eInputMode,int eLineInputMode,string pchDescription,uint unCharMax,string pchExistingText,bool bUseMinimalMode,ulong uUserValue)
```

AST · строки 3175–3179

```
3177 Объявляет — EVROverlayError result = FnTable.ShowKeyboardForOverlay(ulOverlayHandle,eInputMode,eLineInputMode,pchDescription,unCharMax,pchExistingText,bUseMinimalMode,uUserValue);
3178 Возвращает result
```

<a id="sym-1226"></a>

## GetKeyboardText

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3180 · method

```
GetKeyboardText(System.Text.StringBuilder pchText,uint cchText)
```

AST · строки 3180–3184

```
3182 Объявляет — uint result = FnTable.GetKeyboardText(pchText,cchText);
3183 Возвращает result
```

<a id="sym-1227"></a>

## HideKeyboard

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3185 · method

```
HideKeyboard()
```

AST · строки 3185–3188

```
3187 Вызывает FnTable.HideKeyboard()
```

<a id="sym-1228"></a>

## SetKeyboardTransformAbsolute

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3189 · method

```
SetKeyboardTransformAbsolute(ETrackingUniverseOrigin eTrackingOrigin,ref HmdMatrix34_t pmatTrackingOriginToKeyboardTransform)
```

AST · строки 3189–3192

```
3191 Вызывает FnTable.SetKeyboardTransformAbsolute(eTrackingOrigin,ref pmatTrackingOriginToKeyboardTransform)
```

<a id="sym-1229"></a>

## SetKeyboardPositionForOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3193 · method

```
SetKeyboardPositionForOverlay(ulong ulOverlayHandle,HmdRect2_t avoidRect)
```

AST · строки 3193–3196

```
3195 Вызывает FnTable.SetKeyboardPositionForOverlay(ulOverlayHandle,avoidRect)
```

<a id="sym-1230"></a>

## SetOverlayIntersectionMask

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3197 · method

```
SetOverlayIntersectionMask(ulong ulOverlayHandle,ref VROverlayIntersectionMaskPrimitive_t pMaskPrimitives,uint unNumMaskPrimitives,uint unPrimitiveSize)
```

AST · строки 3197–3201

```
3199 Объявляет — EVROverlayError result = FnTable.SetOverlayIntersectionMask(ulOverlayHandle,ref pMaskPrimitives,unNumMaskPrimitives,unPrimitiveSize);
3200 Возвращает result
```

<a id="sym-1231"></a>

## GetOverlayFlags

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3202 · method

```
GetOverlayFlags(ulong ulOverlayHandle,ref uint pFlags)
```

AST · строки 3202–3207

```
3204 Записывает в pFlags значение 0
3205 Объявляет — EVROverlayError result = FnTable.GetOverlayFlags(ulOverlayHandle,ref pFlags);
3206 Возвращает result
```

<a id="sym-1232"></a>

## ShowMessageOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3208 · method

```
ShowMessageOverlay(string pchText,string pchCaption,string pchButton0Text,string pchButton1Text,string pchButton2Text,string pchButton3Text)
```

AST · строки 3208–3212

```
3210 Объявляет — VRMessageOverlayResponse result = FnTable.ShowMessageOverlay(pchText,pchCaption,pchButton0Text,pchButton1Text,pchButton2Text,pchButton3Text);
3211 Возвращает result
```

<a id="sym-1233"></a>

## CloseMessageOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3213 · method

```
CloseMessageOverlay()
```

AST · строки 3213–3216

```
3215 Вызывает FnTable.CloseMessageOverlay()
```

<a id="sym-1234"></a>

## CVRRenderModels

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3223 · method

```
CVRRenderModels(IntPtr pInterface)
```

Границы Ctags · строки 3223–3226

```
3225 Записывает в FnTable значение (IVRRenderModels)Marshal.PtrToStructure(pInterface, typeof(IVRRenderModels))
```

<a id="sym-1235"></a>

## LoadRenderModel_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3227 · method

```
LoadRenderModel_Async(string pchRenderModelName,ref IntPtr ppRenderModel)
```

AST · строки 3227–3231

```
3229 Объявляет — EVRRenderModelError result = FnTable.LoadRenderModel_Async(pchRenderModelName,ref ppRenderModel);
3230 Возвращает result
```

<a id="sym-1236"></a>

## FreeRenderModel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3232 · method

```
FreeRenderModel(IntPtr pRenderModel)
```

AST · строки 3232–3235

```
3234 Вызывает FnTable.FreeRenderModel(pRenderModel)
```

<a id="sym-1237"></a>

## LoadTexture_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3236 · method

```
LoadTexture_Async(int textureId,ref IntPtr ppTexture)
```

AST · строки 3236–3240

```
3238 Объявляет — EVRRenderModelError result = FnTable.LoadTexture_Async(textureId,ref ppTexture);
3239 Возвращает result
```

<a id="sym-1238"></a>

## FreeTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3241 · method

```
FreeTexture(IntPtr pTexture)
```

AST · строки 3241–3244

```
3243 Вызывает FnTable.FreeTexture(pTexture)
```

<a id="sym-1239"></a>

## LoadTextureD3D11_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3245 · method

```
LoadTextureD3D11_Async(int textureId,IntPtr pD3D11Device,ref IntPtr ppD3D11Texture2D)
```

AST · строки 3245–3249

```
3247 Объявляет — EVRRenderModelError result = FnTable.LoadTextureD3D11_Async(textureId,pD3D11Device,ref ppD3D11Texture2D);
3248 Возвращает result
```

<a id="sym-1240"></a>

## LoadIntoTextureD3D11_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3250 · method

```
LoadIntoTextureD3D11_Async(int textureId,IntPtr pDstTexture)
```

AST · строки 3250–3254

```
3252 Объявляет — EVRRenderModelError result = FnTable.LoadIntoTextureD3D11_Async(textureId,pDstTexture);
3253 Возвращает result
```

<a id="sym-1241"></a>

## FreeTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3255 · method

```
FreeTextureD3D11(IntPtr pD3D11Texture2D)
```

AST · строки 3255–3258

```
3257 Вызывает FnTable.FreeTextureD3D11(pD3D11Texture2D)
```

<a id="sym-1242"></a>

## GetRenderModelName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3259 · method

```
GetRenderModelName(uint unRenderModelIndex,System.Text.StringBuilder pchRenderModelName,uint unRenderModelNameLen)
```

AST · строки 3259–3263

```
3261 Объявляет — uint result = FnTable.GetRenderModelName(unRenderModelIndex,pchRenderModelName,unRenderModelNameLen);
3262 Возвращает result
```

<a id="sym-1243"></a>

## GetRenderModelCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3264 · method

```
GetRenderModelCount()
```

AST · строки 3264–3268

```
3266 Объявляет — uint result = FnTable.GetRenderModelCount();
3267 Возвращает result
```

<a id="sym-1244"></a>

## GetComponentCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3269 · method

```
GetComponentCount(string pchRenderModelName)
```

AST · строки 3269–3273

```
3271 Объявляет — uint result = FnTable.GetComponentCount(pchRenderModelName);
3272 Возвращает result
```

<a id="sym-1245"></a>

## GetComponentName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3274 · method

```
GetComponentName(string pchRenderModelName,uint unComponentIndex,System.Text.StringBuilder pchComponentName,uint unComponentNameLen)
```

AST · строки 3274–3278

```
3276 Объявляет — uint result = FnTable.GetComponentName(pchRenderModelName,unComponentIndex,pchComponentName,unComponentNameLen);
3277 Возвращает result
```

<a id="sym-1246"></a>

## GetComponentButtonMask

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3279 · method

```
GetComponentButtonMask(string pchRenderModelName,string pchComponentName)
```

AST · строки 3279–3283

```
3281 Объявляет — ulong result = FnTable.GetComponentButtonMask(pchRenderModelName,pchComponentName);
3282 Возвращает result
```

<a id="sym-1247"></a>

## GetComponentRenderModelName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3284 · method

```
GetComponentRenderModelName(string pchRenderModelName,string pchComponentName,System.Text.StringBuilder pchComponentRenderModelName,uint unComponentRenderModelNameLen)
```

AST · строки 3284–3288

```
3286 Объявляет — uint result = FnTable.GetComponentRenderModelName(pchRenderModelName,pchComponentName,pchComponentRenderModelName,unComponentRenderModelNameLen);
3287 Возвращает result
```

<a id="sym-1248"></a>

## GetComponentStateForDevicePath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3289 · method

```
GetComponentStateForDevicePath(string pchRenderModelName,string pchComponentName,ulong devicePath,ref RenderModel_ControllerMode_State_t pState,ref RenderModel_ComponentState_t pComponentState)
```

AST · строки 3289–3293

```
3291 Объявляет — bool result = FnTable.GetComponentStateForDevicePath(pchRenderModelName,pchComponentName,devicePath,ref pState,ref pComponentState);
3292 Возвращает result
```

<a id="sym-1249"></a>

## _GetComponentStatePacked

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3297 · method

```
_GetComponentStatePacked(string pchRenderModelName,string pchComponentName,ref VRControllerState_t_Packed pControllerState,ref RenderModel_ControllerMode_State_t pState,ref RenderModel_ComponentState_t pComponentState)
```

Явное объявление · строки 3297–3297

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-1250"></a>

## GetComponentState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3306 · method

```
GetComponentState(string pchRenderModelName,string pchComponentName,ref VRControllerState_t pControllerState,ref RenderModel_ControllerMode_State_t pState,ref RenderModel_ComponentState_t pComponentState)
```

AST · строки 3306–3324

```
3308 Ветка препроцессора — #if !UNITY_METRO
3309   Если (System.Environment.OSVersion.Platform == System.PlatformID.MacOSX) || (System.Environment.OSVersion.Platform == System.PlatformID.Unix)
3312     Объявляет — GetComponentStateUnion u;
3313     Объявляет — VRControllerState_t_Packed state_packed = new VRControllerState_t_Packed(pControllerState);
3314     Записывает в u.pGetComponentStatePacked значение null
3315     Записывает в u.pGetComponentState значение FnTable.GetComponentState
3316     Объявляет — bool packed_result = u.pGetComponentStatePacked(pchRenderModelName,pchComponentName,ref state_packed,ref pState,ref pComponentState);
3318     Вызывает state_packed.Unpack(ref pControllerState)
3319     Возвращает packed_result
3322 Объявляет — bool result = FnTable.GetComponentState(pchRenderModelName,pchComponentName,ref pControllerState,ref pState,ref pComponentState);
3323 Возвращает result
```

<a id="sym-1251"></a>

## RenderModelHasComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3325 · method

```
RenderModelHasComponent(string pchRenderModelName,string pchComponentName)
```

AST · строки 3325–3329

```
3327 Объявляет — bool result = FnTable.RenderModelHasComponent(pchRenderModelName,pchComponentName);
3328 Возвращает result
```

<a id="sym-1252"></a>

## GetRenderModelThumbnailURL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3330 · method

```
GetRenderModelThumbnailURL(string pchRenderModelName,System.Text.StringBuilder pchThumbnailURL,uint unThumbnailURLLen,ref EVRRenderModelError peError)
```

AST · строки 3330–3334

```
3332 Объявляет — uint result = FnTable.GetRenderModelThumbnailURL(pchRenderModelName,pchThumbnailURL,unThumbnailURLLen,ref peError);
3333 Возвращает result
```

<a id="sym-1253"></a>

## GetRenderModelOriginalPath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3335 · method

```
GetRenderModelOriginalPath(string pchRenderModelName,System.Text.StringBuilder pchOriginalPath,uint unOriginalPathLen,ref EVRRenderModelError peError)
```

AST · строки 3335–3339

```
3337 Объявляет — uint result = FnTable.GetRenderModelOriginalPath(pchRenderModelName,pchOriginalPath,unOriginalPathLen,ref peError);
3338 Возвращает result
```

<a id="sym-1254"></a>

## GetRenderModelErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3340 · method

```
GetRenderModelErrorNameFromEnum(EVRRenderModelError error)
```

AST · строки 3340–3344

```
3342 Объявляет — IntPtr result = FnTable.GetRenderModelErrorNameFromEnum(error);
3343 Возвращает Marshal.PtrToStringAnsi(result)
```

<a id="sym-1255"></a>

## CVRNotifications

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3351 · method

```
CVRNotifications(IntPtr pInterface)
```

Границы Ctags · строки 3351–3354

```
3353 Записывает в FnTable значение (IVRNotifications)Marshal.PtrToStructure(pInterface, typeof(IVRNotifications))
```

<a id="sym-1256"></a>

## CreateNotification

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3355 · method

```
CreateNotification(ulong ulOverlayHandle,ulong ulUserValue,EVRNotificationType type,string pchText,EVRNotificationStyle style,ref NotificationBitmap_t pImage,ref uint pNotificationId)
```

AST · строки 3355–3360

```
3357 Записывает в pNotificationId значение 0
3358 Объявляет — EVRNotificationError result = FnTable.CreateNotification(ulOverlayHandle,ulUserValue,type,pchText,style,ref pImage,ref pNotificationId);
3359 Возвращает result
```

<a id="sym-1257"></a>

## RemoveNotification

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3361 · method

```
RemoveNotification(uint notificationId)
```

AST · строки 3361–3365

```
3363 Объявляет — EVRNotificationError result = FnTable.RemoveNotification(notificationId);
3364 Возвращает result
```

<a id="sym-1258"></a>

## CVRSettings

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3372 · method

```
CVRSettings(IntPtr pInterface)
```

Границы Ctags · строки 3372–3375

```
3374 Записывает в FnTable значение (IVRSettings)Marshal.PtrToStructure(pInterface, typeof(IVRSettings))
```

<a id="sym-1259"></a>

## GetSettingsErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3376 · method

```
GetSettingsErrorNameFromEnum(EVRSettingsError eError)
```

AST · строки 3376–3380

```
3378 Объявляет — IntPtr result = FnTable.GetSettingsErrorNameFromEnum(eError);
3379 Возвращает Marshal.PtrToStringAnsi(result)
```

<a id="sym-1260"></a>

## Sync

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3381 · method

```
Sync(bool bForce,ref EVRSettingsError peError)
```

AST · строки 3381–3385

```
3383 Объявляет — bool result = FnTable.Sync(bForce,ref peError);
3384 Возвращает result
```

<a id="sym-1261"></a>

## SetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3386 · method

```
SetBool(string pchSection,string pchSettingsKey,bool bValue,ref EVRSettingsError peError)
```

AST · строки 3386–3389

```
3388 Вызывает FnTable.SetBool(pchSection,pchSettingsKey,bValue,ref peError)
```

<a id="sym-1262"></a>

## SetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3390 · method

```
SetInt32(string pchSection,string pchSettingsKey,int nValue,ref EVRSettingsError peError)
```

AST · строки 3390–3393

```
3392 Вызывает FnTable.SetInt32(pchSection,pchSettingsKey,nValue,ref peError)
```

<a id="sym-1263"></a>

## SetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3394 · method

```
SetFloat(string pchSection,string pchSettingsKey,float flValue,ref EVRSettingsError peError)
```

AST · строки 3394–3397

```
3396 Вызывает FnTable.SetFloat(pchSection,pchSettingsKey,flValue,ref peError)
```

<a id="sym-1264"></a>

## SetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3398 · method

```
SetString(string pchSection,string pchSettingsKey,string pchValue,ref EVRSettingsError peError)
```

AST · строки 3398–3401

```
3400 Вызывает FnTable.SetString(pchSection,pchSettingsKey,pchValue,ref peError)
```

<a id="sym-1265"></a>

## GetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3402 · method

```
GetBool(string pchSection,string pchSettingsKey,ref EVRSettingsError peError)
```

AST · строки 3402–3406

```
3404 Объявляет — bool result = FnTable.GetBool(pchSection,pchSettingsKey,ref peError);
3405 Возвращает result
```

<a id="sym-1266"></a>

## GetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3407 · method

```
GetInt32(string pchSection,string pchSettingsKey,ref EVRSettingsError peError)
```

AST · строки 3407–3411

```
3409 Объявляет — int result = FnTable.GetInt32(pchSection,pchSettingsKey,ref peError);
3410 Возвращает result
```

<a id="sym-1267"></a>

## GetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3412 · method

```
GetFloat(string pchSection,string pchSettingsKey,ref EVRSettingsError peError)
```

AST · строки 3412–3416

```
3414 Объявляет — float result = FnTable.GetFloat(pchSection,pchSettingsKey,ref peError);
3415 Возвращает result
```

<a id="sym-1268"></a>

## GetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3417 · method

```
GetString(string pchSection,string pchSettingsKey,System.Text.StringBuilder pchValue,uint unValueLen,ref EVRSettingsError peError)
```

AST · строки 3417–3420

```
3419 Вызывает FnTable.GetString(pchSection,pchSettingsKey,pchValue,unValueLen,ref peError)
```

<a id="sym-1269"></a>

## RemoveSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3421 · method

```
RemoveSection(string pchSection,ref EVRSettingsError peError)
```

AST · строки 3421–3424

```
3423 Вызывает FnTable.RemoveSection(pchSection,ref peError)
```

<a id="sym-1270"></a>

## RemoveKeyInSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3425 · method

```
RemoveKeyInSection(string pchSection,string pchSettingsKey,ref EVRSettingsError peError)
```

AST · строки 3425–3428

```
3427 Вызывает FnTable.RemoveKeyInSection(pchSection,pchSettingsKey,ref peError)
```

<a id="sym-1271"></a>

## CVRScreenshots

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3435 · method

```
CVRScreenshots(IntPtr pInterface)
```

Границы Ctags · строки 3435–3438

```
3437 Записывает в FnTable значение (IVRScreenshots)Marshal.PtrToStructure(pInterface, typeof(IVRScreenshots))
```

<a id="sym-1272"></a>

## RequestScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3439 · method

```
RequestScreenshot(ref uint pOutScreenshotHandle,EVRScreenshotType type,string pchPreviewFilename,string pchVRFilename)
```

AST · строки 3439–3444

```
3441 Записывает в pOutScreenshotHandle значение 0
3442 Объявляет — EVRScreenshotError result = FnTable.RequestScreenshot(ref pOutScreenshotHandle,type,pchPreviewFilename,pchVRFilename);
3443 Возвращает result
```

<a id="sym-1273"></a>

## HookScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3445 · method

```
HookScreenshot(EVRScreenshotType [] pSupportedTypes)
```

AST · строки 3445–3449

```
3447 Объявляет — EVRScreenshotError result = FnTable.HookScreenshot(pSupportedTypes,(int) pSupportedTypes.Length);
3448 Возвращает result
```

<a id="sym-1274"></a>

## GetScreenshotPropertyType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3450 · method

```
GetScreenshotPropertyType(uint screenshotHandle,ref EVRScreenshotError pError)
```

AST · строки 3450–3454

```
3452 Объявляет — EVRScreenshotType result = FnTable.GetScreenshotPropertyType(screenshotHandle,ref pError);
3453 Возвращает result
```

<a id="sym-1275"></a>

## GetScreenshotPropertyFilename

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3455 · method

```
GetScreenshotPropertyFilename(uint screenshotHandle,EVRScreenshotPropertyFilenames filenameType,System.Text.StringBuilder pchFilename,uint cchFilename,ref EVRScreenshotError pError)
```

AST · строки 3455–3459

```
3457 Объявляет — uint result = FnTable.GetScreenshotPropertyFilename(screenshotHandle,filenameType,pchFilename,cchFilename,ref pError);
3458 Возвращает result
```

<a id="sym-1276"></a>

## UpdateScreenshotProgress

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3460 · method

```
UpdateScreenshotProgress(uint screenshotHandle,float flProgress)
```

AST · строки 3460–3464

```
3462 Объявляет — EVRScreenshotError result = FnTable.UpdateScreenshotProgress(screenshotHandle,flProgress);
3463 Возвращает result
```

<a id="sym-1277"></a>

## TakeStereoScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3465 · method

```
TakeStereoScreenshot(ref uint pOutScreenshotHandle,string pchPreviewFilename,string pchVRFilename)
```

AST · строки 3465–3470

```
3467 Записывает в pOutScreenshotHandle значение 0
3468 Объявляет — EVRScreenshotError result = FnTable.TakeStereoScreenshot(ref pOutScreenshotHandle,pchPreviewFilename,pchVRFilename);
3469 Возвращает result
```

<a id="sym-1278"></a>

## SubmitScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3471 · method

```
SubmitScreenshot(uint screenshotHandle,EVRScreenshotType type,string pchSourcePreviewFilename,string pchSourceVRFilename)
```

AST · строки 3471–3475

```
3473 Объявляет — EVRScreenshotError result = FnTable.SubmitScreenshot(screenshotHandle,type,pchSourcePreviewFilename,pchSourceVRFilename);
3474 Возвращает result
```

<a id="sym-1279"></a>

## CVRResources

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3482 · method

```
CVRResources(IntPtr pInterface)
```

Границы Ctags · строки 3482–3485

```
3484 Записывает в FnTable значение (IVRResources)Marshal.PtrToStructure(pInterface, typeof(IVRResources))
```

<a id="sym-1280"></a>

## LoadSharedResource

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3486 · method

```
LoadSharedResource(string pchResourceName,string pchBuffer,uint unBufferLen)
```

AST · строки 3486–3490

```
3488 Объявляет — uint result = FnTable.LoadSharedResource(pchResourceName,pchBuffer,unBufferLen);
3489 Возвращает result
```

<a id="sym-1281"></a>

## GetResourceFullPath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3491 · method

```
GetResourceFullPath(string pchResourceName,string pchResourceTypeDirectory,System.Text.StringBuilder pchPathBuffer,uint unBufferLen)
```

AST · строки 3491–3495

```
3493 Объявляет — uint result = FnTable.GetResourceFullPath(pchResourceName,pchResourceTypeDirectory,pchPathBuffer,unBufferLen);
3494 Возвращает result
```

<a id="sym-1282"></a>

## CVRDriverManager

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3502 · method

```
CVRDriverManager(IntPtr pInterface)
```

Границы Ctags · строки 3502–3505

```
3504 Записывает в FnTable значение (IVRDriverManager)Marshal.PtrToStructure(pInterface, typeof(IVRDriverManager))
```

<a id="sym-1283"></a>

## GetDriverCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3506 · method

```
GetDriverCount()
```

AST · строки 3506–3510

```
3508 Объявляет — uint result = FnTable.GetDriverCount();
3509 Возвращает result
```

<a id="sym-1284"></a>

## GetDriverName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3511 · method

```
GetDriverName(uint nDriver,System.Text.StringBuilder pchValue,uint unBufferSize)
```

AST · строки 3511–3515

```
3513 Объявляет — uint result = FnTable.GetDriverName(nDriver,pchValue,unBufferSize);
3514 Возвращает result
```

<a id="sym-1285"></a>

## GetDriverHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3516 · method

```
GetDriverHandle(string pchDriverName)
```

AST · строки 3516–3520

```
3518 Объявляет — ulong result = FnTable.GetDriverHandle(pchDriverName);
3519 Возвращает result
```

<a id="sym-1286"></a>

## IsEnabled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3521 · method

```
IsEnabled(uint nDriver)
```

AST · строки 3521–3525

```
3523 Объявляет — bool result = FnTable.IsEnabled(nDriver);
3524 Возвращает result
```

<a id="sym-1287"></a>

## CVRInput

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3532 · method

```
CVRInput(IntPtr pInterface)
```

Границы Ctags · строки 3532–3535

```
3534 Записывает в FnTable значение (IVRInput)Marshal.PtrToStructure(pInterface, typeof(IVRInput))
```

<a id="sym-1288"></a>

## SetActionManifestPath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3536 · method

```
SetActionManifestPath(string pchActionManifestPath)
```

AST · строки 3536–3540

```
3538 Объявляет — EVRInputError result = FnTable.SetActionManifestPath(pchActionManifestPath);
3539 Возвращает result
```

<a id="sym-1289"></a>

## GetActionSetHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3541 · method

```
GetActionSetHandle(string pchActionSetName,ref ulong pHandle)
```

AST · строки 3541–3546

```
3543 Записывает в pHandle значение 0
3544 Объявляет — EVRInputError result = FnTable.GetActionSetHandle(pchActionSetName,ref pHandle);
3545 Возвращает result
```

<a id="sym-1290"></a>

## GetActionHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3547 · method

```
GetActionHandle(string pchActionName,ref ulong pHandle)
```

AST · строки 3547–3552

```
3549 Записывает в pHandle значение 0
3550 Объявляет — EVRInputError result = FnTable.GetActionHandle(pchActionName,ref pHandle);
3551 Возвращает result
```

<a id="sym-1291"></a>

## GetInputSourceHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3553 · method

```
GetInputSourceHandle(string pchInputSourcePath,ref ulong pHandle)
```

AST · строки 3553–3558

```
3555 Записывает в pHandle значение 0
3556 Объявляет — EVRInputError result = FnTable.GetInputSourceHandle(pchInputSourcePath,ref pHandle);
3557 Возвращает result
```

<a id="sym-1292"></a>

## UpdateActionState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3559 · method

```
UpdateActionState(VRActiveActionSet_t [] pSets,uint unSizeOfVRSelectedActionSet_t)
```

AST · строки 3559–3563

```
3561 Объявляет — EVRInputError result = FnTable.UpdateActionState(pSets,unSizeOfVRSelectedActionSet_t,(uint) pSets.Length);
3562 Возвращает result
```

<a id="sym-1293"></a>

## GetDigitalActionData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3564 · method

```
GetDigitalActionData(ulong action,ref InputDigitalActionData_t pActionData,uint unActionDataSize,ulong ulRestrictToDevice)
```

AST · строки 3564–3568

```
3566 Объявляет — EVRInputError result = FnTable.GetDigitalActionData(action,ref pActionData,unActionDataSize,ulRestrictToDevice);
3567 Возвращает result
```

<a id="sym-1294"></a>

## GetAnalogActionData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3569 · method

```
GetAnalogActionData(ulong action,ref InputAnalogActionData_t pActionData,uint unActionDataSize,ulong ulRestrictToDevice)
```

AST · строки 3569–3573

```
3571 Объявляет — EVRInputError result = FnTable.GetAnalogActionData(action,ref pActionData,unActionDataSize,ulRestrictToDevice);
3572 Возвращает result
```

<a id="sym-1295"></a>

## GetPoseActionDataRelativeToNow

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3574 · method

```
GetPoseActionDataRelativeToNow(ulong action,ETrackingUniverseOrigin eOrigin,float fPredictedSecondsFromNow,ref InputPoseActionData_t pActionData,uint unActionDataSize,ulong ulRestrictToDevice)
```

AST · строки 3574–3578

```
3576 Объявляет — EVRInputError result = FnTable.GetPoseActionDataRelativeToNow(action,eOrigin,fPredictedSecondsFromNow,ref pActionData,unActionDataSize,ulRestrictToDevice);
3577 Возвращает result
```

<a id="sym-1296"></a>

## GetPoseActionDataForNextFrame

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3579 · method

```
GetPoseActionDataForNextFrame(ulong action,ETrackingUniverseOrigin eOrigin,ref InputPoseActionData_t pActionData,uint unActionDataSize,ulong ulRestrictToDevice)
```

AST · строки 3579–3583

```
3581 Объявляет — EVRInputError result = FnTable.GetPoseActionDataForNextFrame(action,eOrigin,ref pActionData,unActionDataSize,ulRestrictToDevice);
3582 Возвращает result
```

<a id="sym-1297"></a>

## GetSkeletalActionData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3584 · method

```
GetSkeletalActionData(ulong action,ref InputSkeletalActionData_t pActionData,uint unActionDataSize)
```

AST · строки 3584–3588

```
3586 Объявляет — EVRInputError result = FnTable.GetSkeletalActionData(action,ref pActionData,unActionDataSize);
3587 Возвращает result
```

<a id="sym-1298"></a>

## GetBoneCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3589 · method

```
GetBoneCount(ulong action,ref uint pBoneCount)
```

AST · строки 3589–3594

```
3591 Записывает в pBoneCount значение 0
3592 Объявляет — EVRInputError result = FnTable.GetBoneCount(action,ref pBoneCount);
3593 Возвращает result
```

<a id="sym-1299"></a>

## GetBoneHierarchy

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3595 · method

```
GetBoneHierarchy(ulong action,int [] pParentIndices)
```

AST · строки 3595–3599

```
3597 Объявляет — EVRInputError result = FnTable.GetBoneHierarchy(action,pParentIndices,(uint) pParentIndices.Length);
3598 Возвращает result
```

<a id="sym-1300"></a>

## GetBoneName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3600 · method

```
GetBoneName(ulong action,int nBoneIndex,System.Text.StringBuilder pchBoneName,uint unNameBufferSize)
```

AST · строки 3600–3604

```
3602 Объявляет — EVRInputError result = FnTable.GetBoneName(action,nBoneIndex,pchBoneName,unNameBufferSize);
3603 Возвращает result
```

<a id="sym-1301"></a>

## GetSkeletalReferenceTransforms

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3605 · method

```
GetSkeletalReferenceTransforms(ulong action,EVRSkeletalTransformSpace eTransformSpace,EVRSkeletalReferencePose eReferencePose,VRBoneTransform_t [] pTransformArray)
```

AST · строки 3605–3609

```
3607 Объявляет — EVRInputError result = FnTable.GetSkeletalReferenceTransforms(action,eTransformSpace,eReferencePose,pTransformArray,(uint) pTransformArray.Length);
3608 Возвращает result
```

<a id="sym-1302"></a>

## GetSkeletalTrackingLevel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3610 · method

```
GetSkeletalTrackingLevel(ulong action,ref EVRSkeletalTrackingLevel pSkeletalTrackingLevel)
```

AST · строки 3610–3614

```
3612 Объявляет — EVRInputError result = FnTable.GetSkeletalTrackingLevel(action,ref pSkeletalTrackingLevel);
3613 Возвращает result
```

<a id="sym-1303"></a>

## GetSkeletalBoneData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3615 · method

```
GetSkeletalBoneData(ulong action,EVRSkeletalTransformSpace eTransformSpace,EVRSkeletalMotionRange eMotionRange,VRBoneTransform_t [] pTransformArray)
```

AST · строки 3615–3619

```
3617 Объявляет — EVRInputError result = FnTable.GetSkeletalBoneData(action,eTransformSpace,eMotionRange,pTransformArray,(uint) pTransformArray.Length);
3618 Возвращает result
```

<a id="sym-1304"></a>

## GetSkeletalSummaryData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3620 · method

```
GetSkeletalSummaryData(ulong action,EVRSummaryType eSummaryType,ref VRSkeletalSummaryData_t pSkeletalSummaryData)
```

AST · строки 3620–3624

```
3622 Объявляет — EVRInputError result = FnTable.GetSkeletalSummaryData(action,eSummaryType,ref pSkeletalSummaryData);
3623 Возвращает result
```

<a id="sym-1305"></a>

## GetSkeletalBoneDataCompressed

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3625 · method

```
GetSkeletalBoneDataCompressed(ulong action,EVRSkeletalMotionRange eMotionRange,IntPtr pvCompressedData,uint unCompressedSize,ref uint punRequiredCompressedSize)
```

AST · строки 3625–3630

```
3627 Записывает в punRequiredCompressedSize значение 0
3628 Объявляет — EVRInputError result = FnTable.GetSkeletalBoneDataCompressed(action,eMotionRange,pvCompressedData,unCompressedSize,ref punRequiredCompressedSize);
3629 Возвращает result
```

<a id="sym-1306"></a>

## DecompressSkeletalBoneData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3631 · method

```
DecompressSkeletalBoneData(IntPtr pvCompressedBuffer,uint unCompressedBufferSize,EVRSkeletalTransformSpace eTransformSpace,VRBoneTransform_t [] pTransformArray)
```

AST · строки 3631–3635

```
3633 Объявляет — EVRInputError result = FnTable.DecompressSkeletalBoneData(pvCompressedBuffer,unCompressedBufferSize,eTransformSpace,pTransformArray,(uint) pTransformArray.Length);
3634 Возвращает result
```

<a id="sym-1307"></a>

## TriggerHapticVibrationAction

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3636 · method

```
TriggerHapticVibrationAction(ulong action,float fStartSecondsFromNow,float fDurationSeconds,float fFrequency,float fAmplitude,ulong ulRestrictToDevice)
```

AST · строки 3636–3640

```
3638 Объявляет — EVRInputError result = FnTable.TriggerHapticVibrationAction(action,fStartSecondsFromNow,fDurationSeconds,fFrequency,fAmplitude,ulRestrictToDevice);
3639 Возвращает result
```

<a id="sym-1308"></a>

## GetActionOrigins

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3641 · method

```
GetActionOrigins(ulong actionSetHandle,ulong digitalActionHandle,ulong [] originsOut)
```

AST · строки 3641–3645

```
3643 Объявляет — EVRInputError result = FnTable.GetActionOrigins(actionSetHandle,digitalActionHandle,originsOut,(uint) originsOut.Length);
3644 Возвращает result
```

<a id="sym-1309"></a>

## GetOriginLocalizedName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3646 · method

```
GetOriginLocalizedName(ulong origin,System.Text.StringBuilder pchNameArray,uint unNameArraySize,int unStringSectionsToInclude)
```

AST · строки 3646–3650

```
3648 Объявляет — EVRInputError result = FnTable.GetOriginLocalizedName(origin,pchNameArray,unNameArraySize,unStringSectionsToInclude);
3649 Возвращает result
```

<a id="sym-1310"></a>

## GetOriginTrackedDeviceInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3651 · method

```
GetOriginTrackedDeviceInfo(ulong origin,ref InputOriginInfo_t pOriginInfo,uint unOriginInfoSize)
```

AST · строки 3651–3655

```
3653 Объявляет — EVRInputError result = FnTable.GetOriginTrackedDeviceInfo(origin,ref pOriginInfo,unOriginInfoSize);
3654 Возвращает result
```

<a id="sym-1311"></a>

## GetActionBindingInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3656 · method

```
GetActionBindingInfo(ulong action,ref InputBindingInfo_t pOriginInfo,uint unBindingInfoSize,uint unBindingInfoCount,ref uint punReturnedBindingInfoCount)
```

AST · строки 3656–3661

```
3658 Записывает в punReturnedBindingInfoCount значение 0
3659 Объявляет — EVRInputError result = FnTable.GetActionBindingInfo(action,ref pOriginInfo,unBindingInfoSize,unBindingInfoCount,ref punReturnedBindingInfoCount);
3660 Возвращает result
```

<a id="sym-1312"></a>

## ShowActionOrigins

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3662 · method

```
ShowActionOrigins(ulong actionSetHandle,ulong ulActionHandle)
```

AST · строки 3662–3666

```
3664 Объявляет — EVRInputError result = FnTable.ShowActionOrigins(actionSetHandle,ulActionHandle);
3665 Возвращает result
```

<a id="sym-1313"></a>

## ShowBindingsForActionSet

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3667 · method

```
ShowBindingsForActionSet(VRActiveActionSet_t [] pSets,uint unSizeOfVRSelectedActionSet_t,ulong originToHighlight)
```

AST · строки 3667–3671

```
3669 Объявляет — EVRInputError result = FnTable.ShowBindingsForActionSet(pSets,unSizeOfVRSelectedActionSet_t,(uint) pSets.Length,originToHighlight);
3670 Возвращает result
```

<a id="sym-1314"></a>

## IsUsingLegacyInput

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3672 · method

```
IsUsingLegacyInput()
```

AST · строки 3672–3676

```
3674 Объявляет — bool result = FnTable.IsUsingLegacyInput();
3675 Возвращает result
```

<a id="sym-1315"></a>

## CVRIOBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3683 · method

```
CVRIOBuffer(IntPtr pInterface)
```

Границы Ctags · строки 3683–3686

```
3685 Записывает в FnTable значение (IVRIOBuffer)Marshal.PtrToStructure(pInterface, typeof(IVRIOBuffer))
```

<a id="sym-1316"></a>

## Open

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3687 · method

```
Open(string pchPath,EIOBufferMode mode,uint unElementSize,uint unElements,ref ulong pulBuffer)
```

AST · строки 3687–3692

```
3689 Записывает в pulBuffer значение 0
3690 Объявляет — EIOBufferError result = FnTable.Open(pchPath,mode,unElementSize,unElements,ref pulBuffer);
3691 Возвращает result
```

<a id="sym-1317"></a>

## Close

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3693 · method

```
Close(ulong ulBuffer)
```

AST · строки 3693–3697

```
3695 Объявляет — EIOBufferError result = FnTable.Close(ulBuffer);
3696 Возвращает result
```

<a id="sym-1318"></a>

## Read

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3698 · method

```
Read(ulong ulBuffer,IntPtr pDst,uint unBytes,ref uint punRead)
```

AST · строки 3698–3703

```
3700 Записывает в punRead значение 0
3701 Объявляет — EIOBufferError result = FnTable.Read(ulBuffer,pDst,unBytes,ref punRead);
3702 Возвращает result
```

<a id="sym-1319"></a>

## Write

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3704 · method

```
Write(ulong ulBuffer,IntPtr pSrc,uint unBytes)
```

AST · строки 3704–3708

```
3706 Объявляет — EIOBufferError result = FnTable.Write(ulBuffer,pSrc,unBytes);
3707 Возвращает result
```

<a id="sym-1320"></a>

## PropertyContainer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3709 · method

```
PropertyContainer(ulong ulBuffer)
```

AST · строки 3709–3713

```
3711 Объявляет — ulong result = FnTable.PropertyContainer(ulBuffer);
3712 Возвращает result
```

<a id="sym-1321"></a>

## HasReaders

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3714 · method

```
HasReaders(ulong ulBuffer)
```

AST · строки 3714–3718

```
3716 Объявляет — bool result = FnTable.HasReaders(ulBuffer);
3717 Возвращает result
```

<a id="sym-1322"></a>

## CVRSpatialAnchors

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3725 · method

```
CVRSpatialAnchors(IntPtr pInterface)
```

Границы Ctags · строки 3725–3728

```
3727 Записывает в FnTable значение (IVRSpatialAnchors)Marshal.PtrToStructure(pInterface, typeof(IVRSpatialAnchors))
```

<a id="sym-1323"></a>

## CreateSpatialAnchorFromDescriptor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3729 · method

```
CreateSpatialAnchorFromDescriptor(string pchDescriptor,ref uint pHandleOut)
```

AST · строки 3729–3734

```
3731 Записывает в pHandleOut значение 0
3732 Объявляет — EVRSpatialAnchorError result = FnTable.CreateSpatialAnchorFromDescriptor(pchDescriptor,ref pHandleOut);
3733 Возвращает result
```

<a id="sym-1324"></a>

## CreateSpatialAnchorFromPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3735 · method

```
CreateSpatialAnchorFromPose(uint unDeviceIndex,ETrackingUniverseOrigin eOrigin,ref SpatialAnchorPose_t pPose,ref uint pHandleOut)
```

AST · строки 3735–3740

```
3737 Записывает в pHandleOut значение 0
3738 Объявляет — EVRSpatialAnchorError result = FnTable.CreateSpatialAnchorFromPose(unDeviceIndex,eOrigin,ref pPose,ref pHandleOut);
3739 Возвращает result
```

<a id="sym-1325"></a>

## GetSpatialAnchorPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3741 · method

```
GetSpatialAnchorPose(uint unHandle,ETrackingUniverseOrigin eOrigin,ref SpatialAnchorPose_t pPoseOut)
```

AST · строки 3741–3745

```
3743 Объявляет — EVRSpatialAnchorError result = FnTable.GetSpatialAnchorPose(unHandle,eOrigin,ref pPoseOut);
3744 Возвращает result
```

<a id="sym-1326"></a>

## GetSpatialAnchorDescriptor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3746 · method

```
GetSpatialAnchorDescriptor(uint unHandle,System.Text.StringBuilder pchDescriptorOut,ref uint punDescriptorBufferLenInOut)
```

AST · строки 3746–3751

```
3748 Записывает в punDescriptorBufferLenInOut значение 0
3749 Объявляет — EVRSpatialAnchorError result = FnTable.GetSpatialAnchorDescriptor(unHandle,pchDescriptorOut,ref punDescriptorBufferLenInOut);
3750 Возвращает result
```

<a id="sym-1327"></a>

## CVRDebug

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3758 · method

```
CVRDebug(IntPtr pInterface)
```

Границы Ctags · строки 3758–3761

```
3760 Записывает в FnTable значение (IVRDebug)Marshal.PtrToStructure(pInterface, typeof(IVRDebug))
```

<a id="sym-1328"></a>

## EmitVrProfilerEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3762 · method

```
EmitVrProfilerEvent(string pchMessage)
```

AST · строки 3762–3766

```
3764 Объявляет — EVRDebugError result = FnTable.EmitVrProfilerEvent(pchMessage);
3765 Возвращает result
```

<a id="sym-1329"></a>

## BeginVrProfilerEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3767 · method

```
BeginVrProfilerEvent(ref ulong pHandleOut)
```

AST · строки 3767–3772

```
3769 Записывает в pHandleOut значение 0
3770 Объявляет — EVRDebugError result = FnTable.BeginVrProfilerEvent(ref pHandleOut);
3771 Возвращает result
```

<a id="sym-1330"></a>

## FinishVrProfilerEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3773 · method

```
FinishVrProfilerEvent(ulong hHandle,string pchMessage)
```

AST · строки 3773–3777

```
3775 Объявляет — EVRDebugError result = FnTable.FinishVrProfilerEvent(hHandle,pchMessage);
3776 Возвращает result
```

<a id="sym-1331"></a>

## DriverDebugRequest

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3778 · method

```
DriverDebugRequest(uint unDeviceIndex,string pchRequest,System.Text.StringBuilder pchResponseBuffer,uint unResponseBufferSize)
```

AST · строки 3778–3782

```
3780 Объявляет — uint result = FnTable.DriverDebugRequest(unDeviceIndex,pchRequest,pchResponseBuffer,unResponseBufferSize);
3781 Возвращает result
```

<a id="sym-1332"></a>

## InitInternal

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3789 · method

```
InitInternal(ref EVRInitError peError, EVRApplicationType eApplicationType)
```

Явное объявление · строки 3789–3789

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-1333"></a>

## InitInternal2

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3791 · method

```
InitInternal2(ref EVRInitError peError, EVRApplicationType eApplicationType,[In, MarshalAs(UnmanagedType.LPStr)] string pStartupInfo)
```

Явное объявление · строки 3791–3791

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-1334"></a>

## ShutdownInternal

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3793 · method

```
ShutdownInternal()
```

Явное объявление · строки 3793–3793

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-1335"></a>

## IsHmdPresent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3795 · method

```
IsHmdPresent()
```

Явное объявление · строки 3795–3795

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-1336"></a>

## IsRuntimeInstalled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3797 · method

```
IsRuntimeInstalled()
```

Явное объявление · строки 3797–3797

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-1337"></a>

## RuntimePath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3799 · method

```
RuntimePath()
```

Явное объявление · строки 3799–3799

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-1338"></a>

## GetStringForHmdError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3801 · method

```
GetStringForHmdError(EVRInitError error)
```

Явное объявление · строки 3801–3801

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-1339"></a>

## GetGenericInterface

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3803 · method

```
GetGenericInterface([In, MarshalAs(UnmanagedType.LPStr)] string pchInterfaceVersion, ref EVRInitError peError)
```

Явное объявление · строки 3803–3803

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-1340"></a>

## IsInterfaceVersionValid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3805 · method

```
IsInterfaceVersionValid([In, MarshalAs(UnmanagedType.LPStr)] string pchInterfaceVersion)
```

Явное объявление · строки 3805–3805

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-1341"></a>

## GetInitToken

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 3807 · method

```
GetInitToken()
```

Явное объявление · строки 3807–3807

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-1342"></a>

## VREvent_t_Packed

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 5412 · method

```
VREvent_t_Packed(VREvent_t unpacked)
```

Границы Ctags · строки 5412–5418

```
5414 Записывает в this.eventType значение unpacked.eventType
5415 Записывает в this.trackedDeviceIndex значение unpacked.trackedDeviceIndex
5416 Записывает в this.eventAgeSeconds значение unpacked.eventAgeSeconds
5417 Записывает в this.data значение unpacked.data
```

<a id="sym-1343"></a>

## Unpack

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 5419 · method

```
Unpack(ref VREvent_t unpacked)
```

AST · строки 5419–5425

```
5421 Записывает в unpacked.eventType значение this.eventType
5422 Записывает в unpacked.trackedDeviceIndex значение this.trackedDeviceIndex
5423 Записывает в unpacked.eventAgeSeconds значение this.eventAgeSeconds
5424 Записывает в unpacked.data значение this.data
```

<a id="sym-1344"></a>

## VRControllerState_t_Packed

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 5459 · method

```
VRControllerState_t_Packed(VRControllerState_t unpacked)
```

Границы Ctags · строки 5459–5469

```
5461 Записывает в this.unPacketNum значение unpacked.unPacketNum
5462 Записывает в this.ulButtonPressed значение unpacked.ulButtonPressed
5463 Записывает в this.ulButtonTouched значение unpacked.ulButtonTouched
5464 Записывает в this.rAxis0 значение unpacked.rAxis0
5465 Записывает в this.rAxis1 значение unpacked.rAxis1
5466 Записывает в this.rAxis2 значение unpacked.rAxis2
5467 Записывает в this.rAxis3 значение unpacked.rAxis3
5468 Записывает в this.rAxis4 значение unpacked.rAxis4
```

<a id="sym-1345"></a>

## Unpack

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 5470 · method

```
Unpack(ref VRControllerState_t unpacked)
```

AST · строки 5470–5480

```
5472 Записывает в unpacked.unPacketNum значение this.unPacketNum
5473 Записывает в unpacked.ulButtonPressed значение this.ulButtonPressed
5474 Записывает в unpacked.ulButtonTouched значение this.ulButtonTouched
5475 Записывает в unpacked.rAxis0 значение this.rAxis0
5476 Записывает в unpacked.rAxis1 значение this.rAxis1
5477 Записывает в unpacked.rAxis2 значение this.rAxis2
5478 Записывает в unpacked.rAxis3 значение this.rAxis3
5479 Записывает в unpacked.rAxis4 значение this.rAxis4
```

<a id="sym-1346"></a>

## RenderModel_TextureMap_t_Packed

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 5639 · method

```
RenderModel_TextureMap_t_Packed(RenderModel_TextureMap_t unpacked)
```

Границы Ctags · строки 5639–5644

```
5641 Записывает в this.unWidth значение unpacked.unWidth
5642 Записывает в this.unHeight значение unpacked.unHeight
5643 Записывает в this.rubTextureMapData значение unpacked.rubTextureMapData
```

<a id="sym-1347"></a>

## Unpack

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 5645 · method

```
Unpack(ref RenderModel_TextureMap_t unpacked)
```

AST · строки 5645–5650

```
5647 Записывает в unpacked.unWidth значение this.unWidth
5648 Записывает в unpacked.unHeight значение this.unHeight
5649 Записывает в unpacked.rubTextureMapData значение this.rubTextureMapData
```

<a id="sym-1348"></a>

## RenderModel_t_Packed

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 5668 · method

```
RenderModel_t_Packed(RenderModel_t unpacked)
```

Границы Ctags · строки 5668–5675

```
5670 Записывает в this.rVertexData значение unpacked.rVertexData
5671 Записывает в this.unVertexCount значение unpacked.unVertexCount
5672 Записывает в this.rIndexData значение unpacked.rIndexData
5673 Записывает в this.unTriangleCount значение unpacked.unTriangleCount
5674 Записывает в this.diffuseTextureId значение unpacked.diffuseTextureId
```

<a id="sym-1349"></a>

## Unpack

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 5676 · method

```
Unpack(ref RenderModel_t unpacked)
```

AST · строки 5676–5683

```
5678 Записывает в unpacked.rVertexData значение this.rVertexData
5679 Записывает в unpacked.unVertexCount значение this.unVertexCount
5680 Записывает в unpacked.rIndexData значение this.rIndexData
5681 Записывает в unpacked.unTriangleCount значение this.unTriangleCount
5682 Записывает в unpacked.diffuseTextureId значение this.diffuseTextureId
```

<a id="sym-1350"></a>

## InitInternal

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6480 · method

```
InitInternal(ref EVRInitError peError, EVRApplicationType eApplicationType)
```

AST · строки 6480–6483

```
6482 Возвращает OpenVRInterop.InitInternal(ref peError, eApplicationType)
```

<a id="sym-1351"></a>

## InitInternal2

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6485 · method

```
InitInternal2(ref EVRInitError peError, EVRApplicationType eApplicationType, string pchStartupInfo)
```

AST · строки 6485–6488

```
6487 Возвращает OpenVRInterop.InitInternal2(ref peError, eApplicationType, pchStartupInfo)
```

<a id="sym-1352"></a>

## ShutdownInternal

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6490 · method

```
ShutdownInternal()
```

AST · строки 6490–6493

```
6492 Вызывает OpenVRInterop.ShutdownInternal()
```

<a id="sym-1353"></a>

## IsHmdPresent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6495 · method

```
IsHmdPresent()
```

AST · строки 6495–6498

```
6497 Возвращает OpenVRInterop.IsHmdPresent()
```

<a id="sym-1354"></a>

## IsRuntimeInstalled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6500 · method

```
IsRuntimeInstalled()
```

AST · строки 6500–6503

```
6502 Возвращает OpenVRInterop.IsRuntimeInstalled()
```

<a id="sym-1355"></a>

## RuntimePath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6505 · method

```
RuntimePath()
```

AST · строки 6505–6508

```
6507 Возвращает OpenVRInterop.RuntimePath()
```

<a id="sym-1356"></a>

## GetStringForHmdError

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6510 · method

```
GetStringForHmdError(EVRInitError error)
```

AST · строки 6510–6513

```
6512 Возвращает Marshal.PtrToStringAnsi(OpenVRInterop.GetStringForHmdError(error))
```

<a id="sym-1357"></a>

## GetGenericInterface

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6515 · method

```
GetGenericInterface(string pchInterfaceVersion, ref EVRInitError peError)
```

AST · строки 6515–6518

```
6517 Возвращает OpenVRInterop.GetGenericInterface(pchInterfaceVersion, ref peError)
```

<a id="sym-1358"></a>

## IsInterfaceVersionValid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6520 · method

```
IsInterfaceVersionValid(string pchInterfaceVersion)
```

AST · строки 6520–6523

```
6522 Возвращает OpenVRInterop.IsInterfaceVersionValid(pchInterfaceVersion)
```

<a id="sym-1359"></a>

## GetInitToken

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6525 · method

```
GetInitToken()
```

AST · строки 6525–6528

```
6527 Возвращает OpenVRInterop.GetInitToken()
```

<a id="sym-1360"></a>

## COpenVRContext

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6783 · method

```
COpenVRContext()
```

Границы Ctags · строки 6783–6783

```
6783 Вызывает Clear()
```

<a id="sym-1361"></a>

## Clear

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6785 · method

```
Clear()
```

AST · строки 6785–6803

```
6787 Записывает в m_pVRSystem значение null
6788 Записывает в m_pVRChaperone значение null
6789 Записывает в m_pVRChaperoneSetup значение null
6790 Записывает в m_pVRCompositor значение null
6791 Записывает в m_pVROverlay значение null
6792 Записывает в m_pVRRenderModels значение null
6793 Записывает в m_pVRExtendedDisplay значение null
6794 Записывает в m_pVRSettings значение null
6795 Записывает в m_pVRApplications значение null
6796 Записывает в m_pVRScreenshots значение null
6797 Записывает в m_pVRTrackedCamera значение null
6798 Записывает в m_pVRInput значение null
6799 Записывает в m_pVRIOBuffer значение null
6800 Записывает в m_pVRSpatialAnchors значение null
6801 Записывает в m_pVRNotifications значение null
6802 Записывает в m_pVRDebug значение null
```

<a id="sym-1362"></a>

## CheckClear

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6805 · method

```
CheckClear()
```

AST · строки 6805–6812

```
6807 Если VRToken != GetInitToken()
6809   Вызывает Clear()
6810   Записывает в VRToken значение GetInitToken()
```

<a id="sym-1363"></a>

## VRSystem

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6814 · method

```
VRSystem()
```

AST · строки 6814–6825

```
6816 Вызывает CheckClear()
6817 Если m_pVRSystem == null
6819   Объявляет — var eError = EVRInitError.None;
6820   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRSystem_Version, ref eError);
6821   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6822     Записывает в m_pVRSystem значение new CVRSystem(pInterface)
6824 Возвращает m_pVRSystem
```

<a id="sym-1364"></a>

## VRChaperone

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6827 · method

```
VRChaperone()
```

AST · строки 6827–6838

```
6829 Вызывает CheckClear()
6830 Если m_pVRChaperone == null
6832   Объявляет — var eError = EVRInitError.None;
6833   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRChaperone_Version, ref eError);
6834   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6835     Записывает в m_pVRChaperone значение new CVRChaperone(pInterface)
6837 Возвращает m_pVRChaperone
```

<a id="sym-1365"></a>

## VRChaperoneSetup

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6840 · method

```
VRChaperoneSetup()
```

AST · строки 6840–6851

```
6842 Вызывает CheckClear()
6843 Если m_pVRChaperoneSetup == null
6845   Объявляет — var eError = EVRInitError.None;
6846   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRChaperoneSetup_Version, ref eError);
6847   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6848     Записывает в m_pVRChaperoneSetup значение new CVRChaperoneSetup(pInterface)
6850 Возвращает m_pVRChaperoneSetup
```

<a id="sym-1366"></a>

## VRCompositor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6853 · method

```
VRCompositor()
```

AST · строки 6853–6864

```
6855 Вызывает CheckClear()
6856 Если m_pVRCompositor == null
6858   Объявляет — var eError = EVRInitError.None;
6859   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRCompositor_Version, ref eError);
6860   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6861     Записывает в m_pVRCompositor значение new CVRCompositor(pInterface)
6863 Возвращает m_pVRCompositor
```

<a id="sym-1367"></a>

## VROverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6866 · method

```
VROverlay()
```

AST · строки 6866–6877

```
6868 Вызывает CheckClear()
6869 Если m_pVROverlay == null
6871   Объявляет — var eError = EVRInitError.None;
6872   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVROverlay_Version, ref eError);
6873   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6874     Записывает в m_pVROverlay значение new CVROverlay(pInterface)
6876 Возвращает m_pVROverlay
```

<a id="sym-1368"></a>

## VRRenderModels

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6879 · method

```
VRRenderModels()
```

AST · строки 6879–6890

```
6881 Вызывает CheckClear()
6882 Если m_pVRRenderModels == null
6884   Объявляет — var eError = EVRInitError.None;
6885   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRRenderModels_Version, ref eError);
6886   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6887     Записывает в m_pVRRenderModels значение new CVRRenderModels(pInterface)
6889 Возвращает m_pVRRenderModels
```

<a id="sym-1369"></a>

## VRExtendedDisplay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6892 · method

```
VRExtendedDisplay()
```

AST · строки 6892–6903

```
6894 Вызывает CheckClear()
6895 Если m_pVRExtendedDisplay == null
6897   Объявляет — var eError = EVRInitError.None;
6898   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRExtendedDisplay_Version, ref eError);
6899   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6900     Записывает в m_pVRExtendedDisplay значение new CVRExtendedDisplay(pInterface)
6902 Возвращает m_pVRExtendedDisplay
```

<a id="sym-1370"></a>

## VRSettings

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6905 · method

```
VRSettings()
```

AST · строки 6905–6916

```
6907 Вызывает CheckClear()
6908 Если m_pVRSettings == null
6910   Объявляет — var eError = EVRInitError.None;
6911   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRSettings_Version, ref eError);
6912   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6913     Записывает в m_pVRSettings значение new CVRSettings(pInterface)
6915 Возвращает m_pVRSettings
```

<a id="sym-1371"></a>

## VRApplications

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6918 · method

```
VRApplications()
```

AST · строки 6918–6929

```
6920 Вызывает CheckClear()
6921 Если m_pVRApplications == null
6923   Объявляет — var eError = EVRInitError.None;
6924   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRApplications_Version, ref eError);
6925   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6926     Записывает в m_pVRApplications значение new CVRApplications(pInterface)
6928 Возвращает m_pVRApplications
```

<a id="sym-1372"></a>

## VRScreenshots

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6931 · method

```
VRScreenshots()
```

AST · строки 6931–6942

```
6933 Вызывает CheckClear()
6934 Если m_pVRScreenshots == null
6936   Объявляет — var eError = EVRInitError.None;
6937   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRScreenshots_Version, ref eError);
6938   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6939     Записывает в m_pVRScreenshots значение new CVRScreenshots(pInterface)
6941 Возвращает m_pVRScreenshots
```

<a id="sym-1373"></a>

## VRTrackedCamera

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6944 · method

```
VRTrackedCamera()
```

AST · строки 6944–6955

```
6946 Вызывает CheckClear()
6947 Если m_pVRTrackedCamera == null
6949   Объявляет — var eError = EVRInitError.None;
6950   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRTrackedCamera_Version, ref eError);
6951   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6952     Записывает в m_pVRTrackedCamera значение new CVRTrackedCamera(pInterface)
6954 Возвращает m_pVRTrackedCamera
```

<a id="sym-1374"></a>

## VRInput

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6957 · method

```
VRInput()
```

AST · строки 6957–6968

```
6959 Вызывает CheckClear()
6960 Если m_pVRInput == null
6962   Объявляет — var eError = EVRInitError.None;
6963   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix+IVRInput_Version, ref eError);
6964   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6965     Записывает в m_pVRInput значение new CVRInput(pInterface)
6967 Возвращает m_pVRInput
```

<a id="sym-1375"></a>

## VRIOBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6970 · method

```
VRIOBuffer()
```

AST · строки 6970–6981

```
6972 Вызывает CheckClear()
6973 Если m_pVRIOBuffer == null
6975   Объявляет — var eError = EVRInitError.None;
6976   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix + IVRIOBuffer_Version, ref eError);
6977   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6978     Записывает в m_pVRIOBuffer значение new CVRIOBuffer(pInterface)
6980 Возвращает m_pVRIOBuffer
```

<a id="sym-1376"></a>

## VRSpatialAnchors

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6983 · method

```
VRSpatialAnchors()
```

AST · строки 6983–6994

```
6985 Вызывает CheckClear()
6986 Если m_pVRSpatialAnchors == null
6988   Объявляет — var eError = EVRInitError.None;
6989   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix + IVRSpatialAnchors_Version, ref eError);
6990   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
6991     Записывает в m_pVRSpatialAnchors значение new CVRSpatialAnchors(pInterface)
6993 Возвращает m_pVRSpatialAnchors
```

<a id="sym-1377"></a>

## VRDebug

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 6996 · method

```
VRDebug()
```

AST · строки 6996–7007

```
6998 Вызывает CheckClear()
6999 Если m_pVRDebug == null
7001   Объявляет — var eError = EVRInitError.None;
7002   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix + IVRDebug_Version, ref eError);
7003   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
7004     Записывает в m_pVRDebug значение new CVRDebug(pInterface)
7006 Возвращает m_pVRDebug
```

<a id="sym-1378"></a>

## VRNotifications

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 7009 · method

```
VRNotifications()
```

AST · строки 7009–7020

```
7011 Вызывает CheckClear()
7012 Если m_pVRNotifications == null
7014   Объявляет — var eError = EVRInitError.None;
7015   Объявляет — var pInterface = OpenVRInterop.GetGenericInterface(FnTable_Prefix + IVRNotifications_Version, ref eError);
7016   Если pInterface != IntPtr.Zero && eError == EVRInitError.None
7017     Записывает в m_pVRNotifications значение new CVRNotifications(pInterface)
7019 Возвращает m_pVRNotifications
```

<a id="sym-1379"></a>

## Init

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 7070 · method

```
Init(ref EVRInitError peError, EVRApplicationType eApplicationType = EVRApplicationType.VRApplication_Scene, string pchStartupInfo= "")
```

AST · строки 7070–7095

```
7072 Защищённый блок — try
7074   Записывает в VRToken значение InitInternal2(ref peError, eApplicationType, pchStartupInfo)
7076   Обработчик исключения — catch (EntryPointNotFoundException)
7078     Записывает в VRToken значение InitInternal(ref peError, eApplicationType)
7081 Вызывает OpenVRInternal_ModuleContext.Clear()
7083 Если peError != EVRInitError.None
7084   Возвращает null
7086 Объявляет — bool bInterfaceValid = IsInterfaceVersionValid(IVRSystem_Version);
7087 Если !bInterfaceValid
7089   Вызывает ShutdownInternal()
7090   Записывает в peError значение EVRInitError.Init_InterfaceNotFound
7091   Возвращает null
7094 Возвращает OpenVR.System
```

<a id="sym-1380"></a>

## Shutdown

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 7099 · method

```
Shutdown()
```

AST · строки 7099–7102

```
7101 Вызывает ShutdownInternal()
```

<a id="sym-1381"></a>

## LocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/LocalizableMessage.Build.cs, строка 7 · method

```
LocalizableMessage(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
```

<a id="sym-1382"></a>

## LocalizableMessageBlueprint

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessageBlueprint/LocalizableMessageBlueprint.Build.cs, строка 7 · method

```
LocalizableMessageBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "LocalizableMessage", })
```

<a id="sym-1383"></a>

## LowLevelNetTrace

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/LowLevelNetTrace.Build.cs, строка 9 · method

```
LowLevelNetTrace(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–12

```
11 Вызывает PrivateDependencyModuleNames.Add("Core")
```

<a id="sym-1384"></a>

## MediaStream

Plugins/Experimental/MediaStream/Source/MediaStream/MediaStream.Build.cs, строка 7 · method

```
MediaStream(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "MediaAssets" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "LevelSequence", "MediaCompositing", "MediaUtils", "MovieScene" } )
31 Если Target.Type == TargetType.Editor
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopWidgets", "PropertyEditor", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-1385"></a>

## MediaStreamEditor

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/MediaStreamEditor.Build.cs, строка 7 · method

```
MediaStreamEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DesktopWidgets", "LevelSequence", "LevelSequenceEditor", "MediaAssets", "MediaCompositing", "MediaPlayerEditor", "MediaStream", "MediaUtils", "MovieScene", "Projects", "PropertyEditor", "Sequencer", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-1386"></a>

## GeometryProcessingAdapters

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/GeometryProcessingAdapters.Build.cs, строка 7 · method

```
GeometryProcessingAdapters(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–74

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GeometryProcessingInterfaces", "InteractiveToolsFramework", "MeshDescription", "StaticMeshDescription", "ModelingOperators", "GeometryCore", "DynamicMesh", "MeshConversion", "GeometryAlgorithms", // required for constrained Delaunay triangulation "MeshUtilitiesCommon", // required by uvlayoutop "ModelingComponents", "ModelingComponentsEditorOnly", "ModelingOperators", "ModelingOperatorsEditorOnly" // ... add other public dependencies that you statically link with here ... } )
49 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "RenderCore", "MaterialUtilities", "MeshBuilder", "MeshReductionInterface", // for UE standard simplification "MeshUtilities", // for tangents calculation } )
64 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
72 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MikkTSpace")
```

<a id="sym-1387"></a>

## MeshModelingToolsEditorOnlyExp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/MeshModelingToolsEditorOnlyExp.Build.cs, строка 7 · method

```
MeshModelingToolsEditorOnlyExp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–73

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InteractiveToolsFramework", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "GeometryCore", "GeometryFramework", "DynamicMesh", "MeshConversion", "MeshModelingTools", "MeshModelingToolsExp", "ModelingComponents", "ModelingComponentsEditorOnly", "ModelingOperators", "ModelingOperatorsEditorOnly", "MeshModelingToolsEditorOnly", // ... add other public dependencies that you statically link with here ... } )
48 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BSPUtils", "CoreUObject", "Engine", "RenderCore", "InputCore", "UnrealEd", "Persona", "AdvancedPreviewScene", "SceneOutliner", "Slate", "Json", "ApplicationCore" // ... add private dependencies that you statically link with here ... } )
67 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1388"></a>

## MeshModelingToolsExp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/MeshModelingToolsExp.Build.cs, строка 7 · method

```
MeshModelingToolsExp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–73

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InteractiveToolsFramework", "GeometryCore", "GeometryFramework", "DynamicMesh", "MeshConversion", "MeshDescription", "MeshModelingTools", "StaticMeshDescription", "SkeletalMeshDescription", "ModelingComponents", "ModelingOperators" // ... add other public dependencies that you statically link with here ... } )
44 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "GeometryAlgorithms", "RenderCore", "InputCore", "PhysicsCore", "SlateCore", // ... add private dependencies that you statically link with here ... } )
58 Если Target.bCompileAgainstEditor
60   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ModelingComponentsEditorOnly" })
67 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1389"></a>

## ModelingEditorUI

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/ModelingEditorUI.build.cs, строка 7 · method

```
ModelingEditorUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–55

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ApplicationCore", "Slate", "SlateCore", "Engine", "InputCore", "EditorFramework", "UnrealEd", "ContentBrowser", "ContentBrowserData", "InteractiveToolsFramework", "LevelEditor", "ModelingComponents", // FTransformGizmoDataBinder "StatusBar", "Projects", "ToolWidgets", "EditorWidgets", "DeveloperSettings", "Persona", "ModelingUI", "MeshModelingToolsEditorOnlyExp", "MeshModelingTools", } )
49 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1390"></a>

## ModelingUI

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/ModelingUI.build.cs, строка 7 · method

```
ModelingUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ApplicationCore", "Slate", "SlateCore", "Engine", "InputCore" } )
33 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1391"></a>

## MeshPartition

Plugins/Experimental/MeshPartition/Source/MeshPartition/MeshPartition.Build.cs, строка 7 · method

```
MeshPartition(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bAllowUETypesInNamespaces значение true
12 Вызывает PublicIncludePaths.AddRange( new string[] { } )
17 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", "DynamicMesh", "Engine", "GeometryCore", "MeshConversion", "MeshDescription", "PhysicsCore", // for collision mesh serialization "RenderCore", "Renderer", "RHI" } )
46 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
52 Если Target.bBuildEditor
54   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DataLayerEditor" } )
```

<a id="sym-1392"></a>

## MeshPartitionCompute

Plugins/Experimental/MeshPartition/Source/MeshPartitionCompute/MeshPartitionCompute.Build.cs, строка 7 · method

```
MeshPartitionCompute(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
16 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects" } )
36 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1393"></a>

## MeshPartitionEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/MeshPartitionEditor.Build.cs, строка 7 · method

```
MeshPartitionEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–80

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bAllowUETypesInNamespaces значение true
12 Вызывает PublicIncludePaths.AddRange( new string[] { } )
17 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "EditorSubsystem", "ModelingComponents", // IMeshSculptLayersManager "MeshPartition", } )
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActionableMessage", "CoreUObject", "DynamicMesh", "Engine", "GeometryCore", "GeometryFramework", "GeometryAlgorithms", "GeometryScriptingEditor", "ImageCore", "InputCore", "MeshPartitionCompute", "MeshConversion", "MeshConversionEngineTypes", "MeshDescription", "ModelingOperators", "ModelingComponentsEditorOnly", "ModelingToolsEditorMode", "NaniteUtilities", "PhysicsCore", "RenderCore", "Renderer", "RHI", "ToolMenus", "Slate", "SlateCore", "SourceControl", "StaticMeshDescription", "TypedElementFramework", "TypedElementRuntime", "UnrealEd", "Projects", "LevelEditor", "SceneOutliner", "DerivedDataCache", "CQTest", "Foliage", "VEUVCore", } )
75 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1394"></a>

## MeshPartitionEditorUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/MeshPartitionEditorUI.Build.cs, строка 7 · method

```
MeshPartitionEditorUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–72

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bAllowUETypesInNamespaces значение true
12 Вызывает PublicIncludePaths.AddRange( new string[] { } )
17 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DynamicMesh", "Engine", "GeometryCore", "GeometryFramework", "GeometryAlgorithms", "GeometryScriptingEditor", "InputCore", "MeshPartition", "MeshPartitionEditor", "MeshConversion", "PropertyEditor", "RenderCore", "Renderer", "RHI", "ToolMenus", "Slate", "SlateCore", "SourceControl", "TypedElementFramework", "TypedElementRuntime", "UnrealEd", "Projects", "LevelEditor", "SceneOutliner", "WorkspaceMenuStructure", "TedsEditorCompatibility", "TedsTableViewer", "TedsQueryStack", "TedsOutliner", "ToolWidgets", "ModelingEditorUI" } )
67 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1395"></a>

## MeshPartitionModelingToolset

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/MeshPartitionModelingToolset.Build.cs, строка 7 · method

```
MeshPartitionModelingToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–75

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bAllowUETypesInNamespaces значение true
12 Вызывает PublicIncludePaths.AddRange( new string[] { } )
17 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MeshPartition", // UE::MeshPartition::FChannelName "MeshPartitionEditor", } )
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "ToolMenus", "Slate", "SlateCore", "UnrealEd", "ImageCore", "TypedElementFramework", "TypedElementRuntime", "MeshPartitionEditorUI", "MathCore", "DynamicMesh", "GeometryCore", "GeometryFramework", "GeometryAlgorithms", "MeshConversion", "MeshDescription", "StaticMeshDescription", "ModelingComponents", "ModelingComponentsEditorOnly", // UDynamicMeshComponentToolTarget "ModelingOperators", "ModelingOperatorsEditorOnly", "MeshModelingToolsExp", "MeshModelingTools", "HairStrandsCore", "ModelingToolsEditorMode", "InteractiveToolsFramework", "Projects", "SourceControl" } )
70 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1396"></a>

## MeshPartitionWater

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/MeshPartitionWater.Build.cs, строка 7 · method

```
MeshPartitionWater(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bAllowUETypesInNamespaces значение true
12 Вызывает PublicIncludePaths.AddRange( new string[] { } )
17 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Water", "MeshPartition", "MeshPartitionEditor", } )
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "GeometryCore", "GeometryAlgorithms", "DynamicMesh", "UnrealEd", "CQTest" } )
45 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1397"></a>

## MeshResizingCore

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/MeshResizingCore.Build.cs, строка 7 · method

```
MeshResizingCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Chaos", "Core", "CoreUObject", "GeometryCore", "HairStrandsCore", "MeshDescription" } )
```

<a id="sym-1398"></a>

## MeshResizingEditorTools

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/MeshResizingEditorTools.Build.cs, строка 6 · method

```
MeshResizingEditorTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–41

```
8 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GeometryCore", "UnrealEd", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DataflowCore", "DataflowEngine", "DataflowEditor", "DynamicMesh", "GeometryFramework", "InteractiveToolsFramework", "MeshModelingTools", "MeshResizingCore", "MeshResizingDataflowNodes", "ModelingComponents", "Slate", "SlateCore", } )
```

<a id="sym-1399"></a>

## MeshResizingEngine

Plugins/Experimental/MeshResizing/Source/MeshResizingEngine/MeshResizingEngine.Build.cs, строка 7 · method

```
MeshResizingEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в bTreatAsEngineModule значение true
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-1400"></a>

## MeshResizingDataflowNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/MeshResizingDataflowNodes.Build.cs, строка 6 · method

```
MeshResizingDataflowNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–48

```
8 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GeometryCore", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DataflowCore", "DataflowEngine", "DataflowNodes", "DynamicMesh", "GeometryFramework", "MeshConversion", "MeshConversionEngineTypes", "MeshResizingCore", "DynamicMesh", "ImageCore" } )
39 Если Target.bCompileAgainstEditor
41   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DataflowEditor", } )
```

<a id="sym-1401"></a>

## MeshTerrainMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/MeshTerrainMode.Build.cs, строка 7 · method

```
MeshTerrainMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–85

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bAllowUETypesInNamespaces значение true
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" // ... add other public dependencies that you statically link with here ... } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "RHI", "Slate", "SlateCore", "Engine", "InputCore", "EditorFramework", "UnrealEd", "ContentBrowserData", "StatusBar", "Projects", "LevelEditor", "TypedElementRuntime", "InteractiveToolsFramework", "EditorInteractiveToolsFramework", "GeometryFramework", "GeometryCore", "GeometryProcessingInterfaces", "DynamicMesh", "ModelingComponents", "ModelingComponentsEditorOnly", "MeshModelingTools", "MeshModelingToolsExp", "MeshModelingToolsEditorOnly", "MeshModelingToolsEditorOnlyExp", "MeshLODToolset", "ToolWidgets", "EditorWidgets", "ModelingEditorUI", "WidgetRegistration", "DeveloperSettings", "PropertyEditor", "ToolMenus", "EditorConfig", "ToolPresetAsset", "ToolPresetEditor", "EditorConfig", "StylusInput", "ModelingToolsEditorMode", "MeshPartitionModelingToolset", "MeshPartitionEditor", "MeshPartition" // ... add private dependencies that you statically link with here ... } )
69 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "PlacementMode" } )
76 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "PlacementMode" } )
83 Вызывает PublicDefinitions.Add("WITH_PROXYLOD=" + (Target.Platform == UnrealTargetPlatform.Win64 ? '1' : '0'))
84 Вызывает PrivateDefinitions.Add("ENABLE_STYLUS_SUPPORT=1")
```

<a id="sym-1402"></a>

## MessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/MessageBusTester.Build.cs, строка 7 · method

```
MessageBusTester(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в bUseUnity значение false
12 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "MessagingCommon", "UdpMessaging" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Messaging", } )
32 Если Target.bBuildEditor
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessageLog", } )
```

<a id="sym-1403"></a>

## MessageBusTesterEditor

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/MessageBusTesterEditor.Build.cs, строка 7 · method

```
MessageBusTesterEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DesktopPlatform", "EditorStyle", "InputCore", "MessageLog", "Projects", "RenderCore", "Settings", "Slate", "SlateCore", "MessageBusTester", "WorkspaceMenuStructure", "UdpMessaging", "Messaging", "Networking" } )
```

<a id="sym-1404"></a>

## MetaHumanCalibrationDiagnostics

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/MetaHumanCalibrationDiagnostics.Build.cs, строка 7 · method

```
MetaHumanCalibrationDiagnostics(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Записывает в ShortName значение "MHStereoCalibDiag"
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "CaptureDataCore", "MetaHumanCalibrationCore" })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MetaHumanCalibrationLib", "CaptureDataEditor", "CaptureDataUtils", "SlateCore", "Slate", "ImageWrapper", "ImgMedia", "ImageCore", "OpenCVHelper", "OpenCV", "CaptureUtils", "MetaHumanImageViewer", "SequencerWidgets", "Projects", "InputCore", "OutputLog", "Json", "JsonUtilities", "WorkspaceMenuStructure" })
41 Если Target.bBuildEditor
43   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ToolMenus", "ToolWidgets", "ContentBrowser", "UnrealEd" })
```

<a id="sym-1405"></a>

## MetaHumanCharacterUAFEditor

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/MetaHumanCharacterUAFEditor.Build.cs, строка 7 · method

```
MetaHumanCharacterUAFEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "SubobjectDataInterface", "RigVMDeveloper", "UAF", "UAFAnimGraph", "UAFUncookedOnly", "MetaHumanCharacterEditor", "MetaHumanDefaultEditorPipeline", "MetaHumanCharacterPalette", "MetaHumanSDKRuntime" })
```

<a id="sym-1406"></a>

## AudioExperimentalRuntime

Plugins/Experimental/MetasoundExperimental/Source/AudioExperimentalRuntime/AudioExperimentalRuntime.Build.cs, строка 7 · method

```
AudioExperimentalRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AudioChannelAgnosticCore" } )
23 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AudioMixer" } )
32 Если Target.bCompileAgainstEngine
34   Вызывает PublicDependencyModuleNames.Add("CoreUObject")
40 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SignalProcessing", } )
```

<a id="sym-1407"></a>

## MetasoundExperimentalEditor

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/MetasoundExperimentalEditor.build.cs, строка 8 · method

```
MetasoundExperimentalEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–66

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
19 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
27 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "MetasoundExperimentalRuntime", "MetasoundExperimentalEngineRuntime", "PropertyEditor", "UnrealEd", "Slate", "SlateCore", "AudioWidgets", "MetasoundEditor", "StructUtilsEditor", "MetasoundEngine", "MetasoundFrontend", "MetasoundGraphCore", "AssetDefinition", "AssetTools", "AudioEditor", "ContentBrowser", "ToolMenus", } )
60 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1408"></a>

## MetasoundExperimentalEngineRuntime

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/MetasoundExperimentalEngineRuntime.Build.cs, строка 7 · method

```
MetasoundExperimentalEngineRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в bValidateExperimentalApi значение false
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MetasoundGraphCore", "MetasoundFrontend", "AudioExperimentalRuntime", "MetasoundExperimentalRuntime" } )
24 Если Target.bCompileAgainstEngine
26   Вызывает PublicDependencyModuleNames.Add("CoreUObject")
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MetasoundGraphCore", "MetasoundFrontend", "MetasoundEngine", "MetasoundStandardNodes", "SignalProcessing", "MetasoundExperimentalRuntime", "AudioChannelAgnosticCore", "AudioExtensions", } )
46 Вызывает PrivateDefinitions.AddRange( new string[] { "METASOUND_PLUGIN=MetasoundExperimental", "METASOUND_MODULE=MetasoundExperimentalEngineRuntime" } )
```

<a id="sym-1409"></a>

## MetasoundExperimentalRuntime

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/MetasoundExperimentalRuntime.Build.cs, строка 7 · method

```
MetasoundExperimentalRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–59

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MetasoundGraphCore", "MetasoundFrontend", "AudioExperimentalRuntime" } )
27 Если Target.bCompileAgainstEngine
29   Вызывает PublicDependencyModuleNames.Add("CoreUObject")
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "MetasoundGraphCore", "MetasoundFrontend", "MetasoundStandardNodes", "SignalProcessing", "Serialization", "Projects", "AudioChannelAgnosticCore" } )
48 Вызывает PrivateDefinitions.AddRange( new string[] { "METASOUND_PLUGIN=MetasoundExperimental", "METASOUND_MODULE=MetasoundExperimentalRuntime" })
56 Вызывает RuntimeDependencies.Add("$(PluginDir)/Content/Schemas/ChannelAgnostic/Composite/*.json", StagedFileType.UFS)
57 Вызывает RuntimeDependencies.Add("$(PluginDir)/Content/Schemas/ChannelAgnostic/Discrete/*.json", StagedFileType.UFS)
58 Вызывает RuntimeDependencies.Add("$(PluginDir)/Content/Schemas/ChannelAgnostic/Soundfield/*.json", StagedFileType.UFS)
```

<a id="sym-1410"></a>

## GDKPlatformDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/GDKPlatformDLC.Build.cs, строка 8 · method

```
GDKPlatformDLC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–23

```
10 Вызывает PrivateDependencyModuleNames.AddAll( "GRDK", "GDKRuntime", "GDKPackageManifest", "PlatformDLC", "Core", "CoreUObject", "Engine", "Projects", "AssetRegistry" )
22 Вызывает PublicIncludePathModuleNames.Add("GDKRuntime")
```

<a id="sym-1411"></a>

## ModelContextProtocol

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/ModelContextProtocol.Build.cs, строка 7 · method

```
ModelContextProtocol(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Analytics", "AnalyticsET", "HTTPServer", "JsonUtilities", "Json" })
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject" })
```

<a id="sym-1412"></a>

## ModelContextProtocolEditor

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/ModelContextProtocolEditor.Build.cs, строка 7 · method

```
ModelContextProtocolEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AssetDefinition", "EngineAssetDefinitions", "ModelContextProtocol", "ModelContextProtocolEngine", "Blutility" })
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "InputCore", "EditorFramework", "UnrealEd", "ToolMenus", "CoreUObject", "Engine", "Json", "JsonUtilities", "Slate", "SlateCore", "BlueprintGraph", "DeveloperSettings", "JsonUtilitiesEditor", "KismetCompiler", "ToolsetRegistry" })
```

<a id="sym-1413"></a>

## ModelContextProtocolEditorTests

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditorTests/ModelContextProtocolEditorTests.Build.cs, строка 7 · method

```
ModelContextProtocolEditorTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(PluginDirectory, "Source", "ModelContextProtocolTests", "Private"))
15 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(PluginDirectory, "Source", "ModelContextProtocolEditor", "Private"))
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Json", "JsonUtilities", "HTTPServer", "HTTP", "ModelContextProtocol", "ModelContextProtocolEngine", "ModelContextProtocolEditor", "ModelContextProtocolTests" })
38 Если Target.bBuildEditor
40   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "Slate", "SlateCore", "AssetDefinition", "Blutility", "ToolsetRegistry" })
```

<a id="sym-1414"></a>

## ModelContextProtocolEngine

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEngine/ModelContextProtocolEngine.Build.cs, строка 7 · method

```
ModelContextProtocolEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DeveloperSettings", "ModelContextProtocol" })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Analytics", "AnalyticsET", "Engine", "HTTPServer", "Json", "JsonUtilities" })
31 Если Target.bBuildEditor
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "JsonUtilitiesEditor", "UnrealEd" })
```

<a id="sym-1415"></a>

## ModelContextProtocolEngineTests

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEngineTests/ModelContextProtocolEngineTests.Build.cs, строка 7 · method

```
ModelContextProtocolEngineTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Json", "ModelContextProtocol", "ModelContextProtocolEngine" })
```

<a id="sym-1416"></a>

## ModelContextProtocolTests

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolTests/ModelContextProtocolTests.Build.cs, строка 7 · method

```
ModelContextProtocolTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Analytics", "AnalyticsET", "Json", "JsonUtilities", "HTTPServer", "HTTP", "ModelContextProtocol", "ModelContextProtocolEngine" })
31 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(ModuleDirectory, "..", "ModelContextProtocol", "Private", "Tests"))
```

<a id="sym-1417"></a>

## MotoSynth

Plugins/Experimental/MotoSynth/Source/MotoSynth/MotoSynth.Build.cs, строка 7 · method

```
MotoSynth(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AudioExtensions", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixer", "SignalProcessing", } )
```

<a id="sym-1418"></a>

## MotoSynthEditor

Plugins/Experimental/MotoSynth/Source/MotoSynthEditor/MotoSynthEditor.Build.cs, строка 7 · method

```
MotoSynthEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "AudioEditor", "MotoSynth", "AudioMixer", "ToolMenus", "Slate", "SlateCore", "ContentBrowser", } )
27 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AssetDefinition", "DeveloperSettings", } )
36 Вызывает PrivateIncludePathModuleNames.AddRange ( new string[] { "AssetTools" } )
```

<a id="sym-1419"></a>

## MotorSimOutputMotoSynth

Plugins/Experimental/MotorSimOutputMotoSynth/Source/MotorSimOutputMotoSynth/MotorSimOutputMotoSynth.build.cs, строка 7 · method

```
MotorSimOutputMotoSynth(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AudioExtensions", "MotoSynth", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixer", "AudioMotorSim", } )
```

<a id="sym-1420"></a>

## Mover

Plugins/Experimental/Mover/Source/Mover/Mover.Build.cs, строка 7 · method

```
Mover(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–49

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "NetCore", "InputCore", "NetworkPrediction", "AnimGraphRuntime", "MotionWarping", "Water", "GameplayTags", "NavigationSystem" } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Chaos", "CoreUObject", "Engine", "PhysicsCore", "DeveloperSettings", "PoseSearch" } )
40 Если IsChaosVisualDebuggerSupported(Target)
42   Вызывает PublicDependencyModuleNames.Add("MoverCVDData")
44 Вызывает SetupModuleChaosVisualDebuggerSupport(Target)
46 Вызывает SetupGameplayDebuggerSupport(Target)
48 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-1421"></a>

## MoverCVDData

Plugins/Experimental/Mover/Source/MoverCVDData/MoverCVDData.Build.cs, строка 7 · method

```
MoverCVDData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ChaosVDRuntime", } )
```

<a id="sym-1422"></a>

## MoverCVDEditor

Plugins/Experimental/Mover/Source/MoverCVDEditor/MoverCVDEditor.Build.cs, строка 7 · method

```
MoverCVDEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "ChaosVD", "ChaosVDData", "ChaosVDRuntime", "CoreUObject", "EditorWidgets", "Engine", "Mover", "MoverCVDData", "Projects", "Slate", "SlateCore", "ToolMenus", "TraceServices", "TypedElementFramework", "UnrealEd", } )
37 Вызывает SetupModulePhysicsSupport(Target)
39 Вызывает SetupModuleChaosVisualDebuggerSupport(Target)
```

<a id="sym-1423"></a>

## MoverEditor

Plugins/Experimental/Mover/Source/MoverEditor/MoverEditor.Build.cs, строка 7 · method

```
MoverEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Mover", "BlueprintGraph", })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", })
```

<a id="sym-1424"></a>

## MoverAnimNext

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/MoverAnimNext.Build.cs, строка 7 · method

```
MoverAnimNext(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Mover", "UAF", "PoseSearch" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "RigVM", "Engine", "PhysicsCore", "DeveloperSettings" } )
32 Если Target.bBuildEditor == true
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RigVMDeveloper" } )
42 Вызывает SetupGameplayDebuggerSupport(Target)
```

<a id="sym-1425"></a>

## MoverExamples

Plugins/Experimental/MoverExamples/Source/MoverExamples/MoverExamples.Build.cs, строка 7 · method

```
MoverExamples(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Mover", "EnhancedInput", "CableComponent" })
```

<a id="sym-1426"></a>

## MoverIntegrations

Plugins/Experimental/MoverIntegrations/Source/MoverIntegrations/MoverIntegrations.Build.cs, строка 7 · method

```
MoverIntegrations(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", // ... add private dependencies that you statically link with here ... } )
44 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1427"></a>

## MoverMassIntegration

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/MoverMassIntegration.Build.cs, строка 7 · method

```
MoverMassIntegration(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Mover", "MassActors", "MassCore", "MassEntity", "MassSpawner", "MassCommon", "MassMovement" } )
```

<a id="sym-1428"></a>

## MoverTests

Plugins/Experimental/MoverTests/Source/MoverTests/MoverTests.Build.cs, строка 7 · method

```
MoverTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–56

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NetCore", "Engine", "Slate", "SlateCore", "RuntimeTests", "Mover", "MoverExamples" // ... add other public dependencies that you statically link with here ... } )
42 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... } )
50 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1429"></a>

## MovieSceneAnimMixer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/MovieSceneAnimMixer.Build.cs, строка 7 · method

```
MovieSceneAnimMixer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "DeveloperSettings", "MovieScene", "MovieSceneTracks", "AnimGraphRuntime", "UAF", "UAFAnimGraph", "SlateCore", "UAFMirroring" } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MovieSceneTracks", } )
33 Если Target.bBuildDeveloperTools
35   Вызывает PrivateDependencyModuleNames.Add("Settings")
38 Если Target.bBuildWithEditorOnlyData && Target.bBuildEditor
40   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "EditorFramework", "UnrealEd", })
```

<a id="sym-1430"></a>

## MovieSceneAnimMixerEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/MovieSceneAnimMixerEditor.Build.cs, строка 7 · method

```
MovieSceneAnimMixerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AnimGraph", "AnimGraphRuntime", "Core", "CoreUObject", "SequencerCore", "Sequencer", "MovieSceneAnimMixer", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "BlueprintGraph", "EditorFramework", "Engine", "InputCore", "LevelEditor", "LevelSequence", "Persona", "MovieScene", "MovieSceneAnimMixer", "MovieSceneTracks", "MovieSceneTools", "Sequencer", "SequencerAnimTools", "SequencerCore", "SequencerWidgets", "Slate", "SlateCore", "ToolMenus", "UAF", "UAFEditor", "UAFUncookedOnly", "UnrealEd", "PropertyEditor", "EditorInteractiveToolsFramework" } )
```

<a id="sym-1431"></a>

## MovieSceneAnimMixerScripting

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/MovieSceneAnimMixerScripting.Build.cs, строка 7 · method

```
MovieSceneAnimMixerScripting(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MovieScene", "MovieSceneTracks", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "MovieSceneAnimMixer", } )
```

<a id="sym-1432"></a>

## MovieSceneMixedControlRig

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/MovieSceneMixedControlRig.build.cs, строка 7 · method

```
MovieSceneMixedControlRig(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "DeveloperSettings", "MovieScene", "MovieSceneTracks", "AnimGraphRuntime", "MovieSceneAnimMixer", "ControlRig", "UAFControlRig", "RigVM", "AnimationCore", "UAF", "UAFAnimGraph" } )
```

<a id="sym-1433"></a>

## MovieSceneMixedControlRigEditor

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/MovieSceneMixedControlRigEditor.Build.cs, строка 7 · method

```
MovieSceneMixedControlRigEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "UnrealEd", "EditorFramework", "LevelEditor", "MovieScene", "MovieSceneAnimMixer", "MovieSceneTools", "Sequencer", "ControlRig", "ControlRigEditor", } )
```

<a id="sym-1434"></a>

## MovieScenePoseSearchTracks

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/MovieScenePoseSearchTracks.Build.cs, строка 7 · method

```
MovieScenePoseSearchTracks(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "MovieSceneAnimMixer", "UAF", "UAFPoseSearch", "UAFAnimGraph", "AnimGraphRuntime", "PoseSearch", "SlateCore" } )
```

<a id="sym-1435"></a>

## MovieScenePoseSearchTracksEditor

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/MovieScenePoseSearchTracksEditor.Build.cs, строка 7 · method

```
MovieScenePoseSearchTracksEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "MovieSceneTools", "MovieScenePoseSearchTracks", "MovieSceneAnimMixer", "MovieSceneAnimMixerEditor", "AnimGraphRuntime", "UAF", "UAFAnimGraph", "UAFPoseSearch", "Sequencer", "SequencerCore", "SlateCore", "Slate", "UnrealEd", "PoseSearch" } )
```

<a id="sym-1436"></a>

## MutableAssetUserData

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/MutableAssetUserData.Build.cs, строка 7 · method

```
MutableAssetUserData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PrivateIncludePaths.Add(ModuleDirectory + "/Private")
10 Вызывает PublicIncludePaths.Add(ModuleDirectory + "/Public")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "Core", "CoreUObject", "MutableRuntime" })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CustomizableObject" })
```

<a id="sym-1437"></a>

## MutableClothing

Plugins/Experimental/MutableClothing/Source/MutableClothing/MutableClothing.Build.cs, строка 7 · method

```
MutableClothing(ReadOnlyTargetRules TargetRules)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ClothingSystemRuntimeCommon", })
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CustomizableObject", })
```

<a id="sym-1438"></a>

## MutableDataflowEditor

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/MutableDataflowEditor.Build.cs, строка 7 · method

```
MutableDataflowEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateIncludePaths.Add(ModuleDirectory + "/Private")
10 Вызывает PublicIncludePaths.Add(ModuleDirectory + "/Public")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "CustomizableObject", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DataflowCore", "DataflowEditor", "DataflowEngine", })
```

<a id="sym-1439"></a>

## MutableExtensionExample

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/MutableExtensionExample.Build.cs, строка 7 · method

```
MutableExtensionExample(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateIncludePaths.Add(ModuleDirectory + "/Private")
10 Вызывает PublicIncludePaths.Add(ModuleDirectory + "/Public")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MutableRuntime" })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CustomizableObject" })
```

<a id="sym-1440"></a>

## CustomizableObjectPopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/CustomizableObjectPopulation.Build.cs, строка 7 · method

```
CustomizableObjectPopulation(ReadOnlyTargetRules TargetRules)
```

Границы Ctags · строки 7–45

```
9 Записывает в ShortName значение "MuCOP"
11 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "InputCore", "SlateCore", "CoreUObject", "RenderCore", "RHI", "AppFramework", "Projects", "ApplicationCore", "ClothingSystemRuntimeCommon", "ClothingSystemRuntimeInterface", })
26 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Slate", "Core", "Engine", "CustomizableObject", })
33 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
37 Если TargetRules.bBuildEditor == true
39   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
40   Вызывает PublicDependencyModuleNames.Add("DerivedDataCache")
41   Вызывает PublicDependencyModuleNames.Add("EditorStyle")
42   Вызывает PublicDependencyModuleNames.Add("MessageLog")
43   Вызывает PrivateIncludePathModuleNames.Add("CustomizableObjectEditor")
```

<a id="sym-1441"></a>

## CustomizableObjectPopulationEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/CustomizableObjectPopulationEditor.Build.cs, строка 9 · method

```
CustomizableObjectPopulationEditor(ReadOnlyTargetRules TargetRules)
```

Границы Ctags · строки 9–64

```
11 Записывает в ShortName значение "MuCOPE"
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "RenderCore", "RHI", "UnrealEd", "TargetPlatform", "RawMesh", "LevelEditor", "AssetTools", "GraphEditor", "InputCore", "Kismet", "AdvancedPreviewScene", "AppFramework", "Projects", "ClothingSystemRuntimeCommon", "MutableRuntime", "MutableTools", "ContentBrowser", "AssetDefinition", "ToolMenus", "WorkspaceMenuStructure" } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "SceneOutliner", "ClassViewer", } )
56 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "PropertyEditor", "CustomizableObject", "CustomizableObjectEditor", "CustomizableObjectPopulation", } )
```

<a id="sym-1442"></a>

## NFORDenoise

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/NFORDenoise.Build.cs, строка 7 · method

```
NFORDenoise(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "Renderer", "RHI", "Projects", // Use shader folder remapping "Eigen", // Debug first order regression } )
```

<a id="sym-1443"></a>

## NNEModelTests

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/NNEModelTests.Build.cs, строка 7 · method

```
NNEModelTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Engine", "Json", "NNE", "RenderCore", "RHI" } )
31 Вызывает PublicDefinitions.Add("NNEMODELTESTS_TENSOR_DATA_ALIGNMENT=64")
32 Вызывает PrivateDefinitions.Add("NNEMODELTESTS_RDG_BUFFER_MULTIPLE=4")
```

<a id="sym-1444"></a>

## NNEModelTestsEditor

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/NNEModelTestsEditor.Build.cs, строка 7 · method

```
NNEModelTestsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "UnrealEd" } )
20 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AssetTools", "Engine", "NNE", "NNEModelTests" } )
```

<a id="sym-1445"></a>

## NNERuntimeBasicCpu

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/NNERuntimeBasicCpu.Build.cs, строка 7 · method

```
NNERuntimeBasicCpu( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "Engine", "NNE", } )
21 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "CoreUObject", } )
```

<a id="sym-1446"></a>

## NNERuntimeCoreML

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/NNERuntimeCoreML.Build.cs, строка 7 · method

```
NNERuntimeCoreML( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–31

```
9 Записывает в bRequiresPlatformSDK значение true
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "NNE", "NNERuntimeCoreMLUtils", "Projects" })
22 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Type == TargetType.Editor
24   Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_COREML")
27 Если Target.Platform == UnrealTargetPlatform.Mac
29   Вызывает PublicFrameworks.AddRange(new string[] { "CoreML" })
```

<a id="sym-1447"></a>

## NNERuntimeCoreMLEditor

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/NNERuntimeCoreMLEditor.Build.cs, строка 7 · method

```
NNERuntimeCoreMLEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "MainFrame", "NNE", "NNERuntimeCoreML", "NNERuntimeCoreMLUtils", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-1448"></a>

## NNERuntimeCoreMLUtils

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/NNERuntimeCoreMLUtils.Build.cs, строка 7 · method

```
NNERuntimeCoreMLUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core" } )
```

<a id="sym-1449"></a>

## IREEDriverRDG

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/IREEDriverRDG.Build.cs, строка 7 · method

```
IREEDriverRDG(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "IREE", "NNE", "Projects", "RenderCore", "RHI", "IREEUtils", "NNERuntimeIREEShader" } )
28 Если Target.Type == TargetType.Editor
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", "ShaderCompilerCommon" } )
39 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64
41   Вызывает PublicDefinitions.Add("WITH_IREE_DRIVER_RDG")
42   Вызывает PrivateDefinitions.Add("IREE_DRIVER_RDG_VERBOSITY=0")
44 Иначе
44   Если Target.Platform == UnrealTargetPlatform.Linux
46     Вызывает PublicDefinitions.Add("WITH_IREE_DRIVER_RDG")
47     Вызывает PrivateDefinitions.Add("IREE_DRIVER_RDG_VERBOSITY=0")
49   Иначе
49     Если Target.Platform == UnrealTargetPlatform.Mac
51       Вызывает PublicDefinitions.Add("WITH_IREE_DRIVER_RDG")
52       Вызывает PrivateDefinitions.Add("IREE_DRIVER_RDG_VERBOSITY=0")
```

<a id="sym-1450"></a>

## IREETracing

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/IREETracing.Build.cs, строка 8 · method

```
IREETracing(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–21

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "Engine", "TraceLog" } )
```

<a id="sym-1451"></a>

## IREEUtils

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/IREEUtils.Build.cs, строка 7 · method

```
IREEUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core" } )
```

<a id="sym-1452"></a>

## NNERuntimeIREE

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/NNERuntimeIREE.Build.cs, строка 8 · method

```
NNERuntimeIREE(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–60

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "IREE", "IREEDriverRDG", "IREEUtils", "NNE", "NNEMlirTools", "Projects", "RenderCore", "RHI" } )
31 Если Target.Type == TargetType.Editor
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DerivedDataCache", "Json", "TargetPlatform" } )
43 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64
45   Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_IREE")
46   Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_IREE_RDG")
48 Иначе
48   Если Target.Platform == UnrealTargetPlatform.Linux
50     Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_IREE")
51     Вызывает PrivateDefinitions.Add("NNE_RUNTIME_IREE_USE_COMBINED_LIB_PATH")
52     Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_IREE_RDG")
54   Иначе
54     Если Target.Platform == UnrealTargetPlatform.Mac
56       Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_IREE")
57       Вызывает PrivateDefinitions.Add("NNE_RUNTIME_IREE_USE_COMBINED_LIB_PATH")
58       Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_IREE_RDG")
```

<a id="sym-1453"></a>

## NNERuntimeIREEEditor

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/NNERuntimeIREEEditor.Build.cs, строка 7 · method

```
NNERuntimeIREEEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "MainFrame", "NNE", "NNERuntimeIREE", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-1454"></a>

## NNERuntimeIREEShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/NNERuntimeIREEShader.Build.cs, строка 7 · method

```
NNERuntimeIREEShader(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "Projects", "RenderCore", "RHI", } )
24 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64
26   Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_IREE_SHADER")
28 Иначе
28   Если Target.Platform == UnrealTargetPlatform.Linux
30     Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_IREE_SHADER")
32   Иначе
32     Если Target.Platform == UnrealTargetPlatform.Mac
34       Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_IREE_SHADER")
```

<a id="sym-1455"></a>

## IREE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/IREE.Build.cs, строка 8 · method

```
IREE(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–85

```
10 Записывает в Type значение ModuleType.External
12 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Include"))
14 Объявляет — bool bUseLibraryDeveloperVersion = Target.Configuration == UnrealTargetConfiguration.Debug || Target.Configuration == UnrealTargetConfiguration.DebugGame || Target.Configuration == UnrealTargetConfiguration.Development;
19 Если bUseLibraryDeveloperVersion
21   Вызывает PrivateDependencyModuleNames.Add("IREETracing")
24 Если Target.Platform == UnrealTargetPlatform.Win64
26   Объявляет — string LibraryName = bUseLibraryDeveloperVersion ? "ireert_dev.lib" : "ireert.lib";
28   Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Lib", "Windows", "flatcc_parsing.lib"))
29   Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Lib", "Windows", LibraryName))
31   Если Target.WindowsPlatform.Compiler.IsClang()
33     Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Include", "Clang"))
36 Иначе
36   Если Target.Platform == UnrealTargetPlatform.Linux
38     Объявляет — string LibraryName = bUseLibraryDeveloperVersion ? "libireert_dev.a" : "libireert.a";
39     Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Lib", "Linux", "libflatcc_parsing.a"))
40     Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Lib", "Linux", LibraryName))
42   Иначе
42     Если Target.Platform == UnrealTargetPlatform.Mac
44       Объявляет — string LibraryName = bUseLibraryDeveloperVersion ? "libireert_dev.a" : "libireert.a";
45       Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Lib", "Mac", "libflatcc_parsing.a"))
46       Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Lib", "Mac", LibraryName))
49 Если Target.Type == TargetType.Editor
51   Объявляет — string BinariesPath = Path.Combine(PluginDirectory, "Binaries", "ThirdParty", "IREE");
53   Если Target.Platform == UnrealTargetPlatform.Win64
55     Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Windows", "iree-compile.exe"))
56     Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Windows", "IREECompiler.dll"))
58     Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Windows", "lld-link.exe"))
59     Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Windows", "clang_rt.builtins-x86_64.lib"))
60     Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Windows", "libfltused.lib"))
61     Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Windows", "ucrtbase_applocal.lib"))
63     Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Windows", "torch-mlir-import-onnx.exe"))
64     Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Windows", "abseil_dll.dll"))
65     Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Windows", "libprotobuf.dll"))
67   Иначе
67     Если Target.Platform == UnrealTargetPlatform.Linux
69       Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Linux", "iree-compile"))
70       Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Linux", "ld.lld"))
71       Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Linux", "libIREECompiler.so"))
72       Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Linux", "torch-mlir-import-onnx"))
74     Иначе
74       Если Target.Platform == UnrealTargetPlatform.Mac
76         Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Mac", "iree-compile"))
77         Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Mac", "ld.lld"))
78         Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Mac", "ld64.lld"))
79         Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Mac", "libIREECompiler.dylib"))
80         Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "Mac", "torch-mlir-import-onnx"))
84 Вызывает PublicDefinitions.Add("IREE_SYNCHRONIZATION_DISABLE_UNSAFE=1")
```

<a id="sym-1456"></a>

## NNEMlirTools

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/NNEMlirTools.Build.cs, строка 10 · method

```
NNEMlirTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–60

```
12 Записывает в Type значение ModuleType.External
14 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Internal"))
16 Объявляет — string LibPlatformRelativePath = Path.Combine("Binaries", "ThirdParty", "NNEMlirTools");
17 Объявляет — string SharedLibFileName = "UNSUPPORTED_PLATFORM";
19 Если Target.Platform == UnrealTargetPlatform.Win64
21   Записывает в LibPlatformRelativePath значение Path.Combine(LibPlatformRelativePath, /*Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : */"Win64")
22   Объявляет — string LibPlatformPath = Path.Combine(PluginDirectory, LibPlatformRelativePath);
24   Записывает в SharedLibFileName значение "NNEMlirTools.dll"
26   Вызывает PublicDelayLoadDLLs.Add(SharedLibFileName)
27   Вызывает RuntimeDependencies.Add(Path.Combine(LibPlatformPath, SharedLibFileName))
29 Иначе
29   Если Target.Platform == UnrealTargetPlatform.Linux
31     Записывает в LibPlatformRelativePath значение Path.Combine(LibPlatformRelativePath, Target.Platform.ToString())
32     Объявляет — string LibPlatformPath = Path.Combine(PluginDirectory, LibPlatformRelativePath);
34     Записывает в SharedLibFileName значение "libNNEMlirTools.so"
36     Вызывает PublicDelayLoadDLLs.Add(Path.Combine(LibPlatformPath, SharedLibFileName))
37     Вызывает RuntimeDependencies.Add(Path.Combine(LibPlatformPath, SharedLibFileName))
39   Иначе
39     Если Target.Platform == UnrealTargetPlatform.Mac
41       Записывает в LibPlatformRelativePath значение Path.Combine(LibPlatformRelativePath, Target.Platform.ToString())
42       Объявляет — string LibPlatformPath = Path.Combine(PluginDirectory, LibPlatformRelativePath);
44       Записывает в SharedLibFileName значение "libNNEMlirTools.dylib"
46       Вызывает PublicDelayLoadDLLs.Add(Path.Combine(LibPlatformPath, SharedLibFileName))
47       Вызывает RuntimeDependencies.Add(Path.Combine(LibPlatformPath, SharedLibFileName))
50 Если Target.Type == TargetType.Editor
52   Записывает в bEnableExceptions значение true
55 Иначе
56   Вызывает PublicDefinitions.Add("NNEMLIR_NO_EXCEPTIONS")
59 Вызывает PublicDefinitions.Add("NNEMLIRTOOLS_SHAREDLIB_PATH=" + Path.Combine(LibPlatformRelativePath, SharedLibFileName).Replace('\\', '/'))
```

<a id="sym-1457"></a>

## NNEHlslShaders

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/NNEHlslShaders.Build.cs, строка 7 · method

```
NNEHlslShaders( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–21

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "Projects", "RenderCore", "RHI", "NNE" } )
```

<a id="sym-1458"></a>

## NNERuntimeRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/NNERuntimeRDG.Build.cs, строка 9 · method

```
NNERuntimeRDG(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–68

```
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "RenderCore" })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "NNE", "NNEHlslShaders", "NNERuntimeRDGData", "RHI", "Projects", "TraceLog" })
30 Если Target.Platform == UnrealTargetPlatform.Mac
32   Вызывает PrivateDependencyModuleNames.Add("MetalRHI")
35 Если Target.Platform == UnrealTargetPlatform.Linux
37   Вызывает PrivateDependencyModuleNames.Add("VulkanRHI")
40 Если Target.Type == TargetType.Editor || Target.Type == TargetType.Program
43   Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.Mac
48     Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_HLSL")
49     Вызывает PrivateDefinitions.Add("NNE_UTILITIES_AVAILABLE")
50     Вызывает PrivateDependencyModuleNames.Add("NNERuntimeRDGUtils")
54 Иначе
59   Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac
63     Вызывает PublicDefinitions.Add("WITH_NNE_RUNTIME_HLSL")
67 Вызывает PublicDefinitions.Add("NNERUNTIMERDGHLSL_BUFFER_LENGTH_ALIGNMENT=4")
```

<a id="sym-1459"></a>

## NNERuntimeRDGData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/NNERuntimeRDGData.Build.cs, строка 8 · method

```
NNERuntimeRDGData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.Add("NNE")
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
```

<a id="sym-1460"></a>

## NNERuntimeRDGUtils

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/NNERuntimeRDGUtils.Build.cs, строка 9 · method

```
NNERuntimeRDGUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–29

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.Add("NNE")
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "NNEHlslShaders", "NNERuntimeRDGData", "NNERuntimeRDGProtobufEditor", "NNERuntimeRDGOnnxruntimeEditor", "NNERuntimeRDGOnnxEditor" } )
```

<a id="sym-1461"></a>

## GetPlatformDir

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/NNERuntimeRDGOnnxEditor.Build.cs, строка 10 · method

```
GetPlatformDir(ReadOnlyTargetRules Target)
```

AST · строки 10–20

```
12 Объявляет — string PlatformDir = Target.Platform.ToString();
14 Если Target.Platform == UnrealTargetPlatform.Win64
16   Записывает в PlatformDir значение Path.Combine(PlatformDir, Target.Architecture.WindowsLibDir)
19 Возвращает PlatformDir
```

<a id="sym-1462"></a>

## NNERuntimeRDGOnnxEditor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/NNERuntimeRDGOnnxEditor.Build.cs, строка 22 · method

```
NNERuntimeRDGOnnxEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 22–59

```
24 Записывает в Type значение ModuleType.External
26 Если Target.Type != TargetType.Editor && Target.Type != TargetType.Program
28   Завершает вызов без значения
31 Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
32 Вызывает PublicSystemIncludePaths.Add(IncPath)
34 Объявляет — string PlatformDir = GetPlatformDir(Target);
35 Объявляет — string LibDirPath = Path.Combine(ModuleDirectory, "lib", PlatformDir);
37 Объявляет — string[] LibFileNames = new string[] {};
38 Если Target.Platform == UnrealTargetPlatform.Win64
40   Записывает в LibFileNames значение new string[] { "onnx.lib", "onnx_proto.lib" }
42 Иначе
42   Если Target.Platform == UnrealTargetPlatform.Linux
44     Записывает в LibFileNames значение new string[] { "libonnx.a", "libonnx_proto.a" }
46   Иначе
46     Если Target.Platform == UnrealTargetPlatform.Mac
48       Записывает в LibFileNames значение new string[] { "libonnx.a", "libonnx_proto.a" }
51 Перебор — foreach (string LibFileName in LibFileNames)
53   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirPath, LibFileName))
56 Вызывает PublicDefinitions.Add("ONNX_ML")
57 Вызывает PublicDefinitions.Add("ONNX_NAMESPACE = onnx")
58 Вызывает PublicDefinitions.Add("__ONNX_NO_DOC_STRINGS")
```

<a id="sym-1463"></a>

## GetPlatformDir

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/NNERuntimeRDGOnnxruntimeEditor.build.cs, строка 10 · method

```
GetPlatformDir(ReadOnlyTargetRules Target)
```

AST · строки 10–20

```
12 Объявляет — string PlatformDir = Target.Platform.ToString();
14 Если Target.Platform == UnrealTargetPlatform.Win64
16   Записывает в PlatformDir значение Path.Combine(PlatformDir, Target.Architecture.WindowsLibDir)
19 Возвращает PlatformDir
```

<a id="sym-1464"></a>

## NNERuntimeRDGOnnxruntimeEditor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/NNERuntimeRDGOnnxruntimeEditor.build.cs, строка 22 · method

```
NNERuntimeRDGOnnxruntimeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 22–82

```
24 Записывает в Type значение ModuleType.External
26 Если Target.Type != TargetType.Editor && Target.Type != TargetType.Program
28   Завершает вызов без значения
31 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Internal"))
33 Объявляет — string PlatformDir = GetPlatformDir(Target);
34 Объявляет — string OrtPlatformRelativePath = Path.Combine("Binaries", "ThirdParty", "OnnxruntimeEditor", PlatformDir);
35 Объявляет — string OrtPlatformPath = Path.Combine(PluginDirectory, OrtPlatformRelativePath);
37 Объявляет — string SharedLibBaseName = "runtimerdg_onnxruntime";
39 Объявляет — string SharedLibFileName = "UNSUPPORTED_PLATFORM";
41 Если Target.Platform == UnrealTargetPlatform.Win64
43   Записывает в SharedLibFileName значение SharedLibBaseName + ".dll"
45   Вызывает PublicDelayLoadDLLs.Add(SharedLibFileName)
47   Вызывает RuntimeDependencies.Add(Path.Combine(OrtPlatformPath, SharedLibFileName))
49 Иначе
49   Если Target.Platform == UnrealTargetPlatform.Linux
51     Записывает в SharedLibFileName значение "lib" + SharedLibBaseName + ".so.1.14.1"
52     Объявляет — string SharedLibFileNameWithoutVersion = "lib" + SharedLibBaseName + ".so";
54     Вызывает PublicDelayLoadDLLs.Add(Path.Combine(OrtPlatformPath, SharedLibFileNameWithoutVersion))
55     Вызывает PublicDelayLoadDLLs.Add(Path.Combine(OrtPlatformPath, SharedLibFileName))
57     Вызывает RuntimeDependencies.Add(Path.Combine(OrtPlatformPath, SharedLibFileNameWithoutVersion))
58     Вызывает RuntimeDependencies.Add(Path.Combine(OrtPlatformPath, SharedLibFileName))
60   Иначе
60     Если Target.Platform == UnrealTargetPlatform.Mac
62       Записывает в SharedLibFileName значение "lib" + SharedLibBaseName + ".1.14.1.dylib"
63       Объявляет — string SharedLibFileNameWithoutVersion = "lib" + SharedLibBaseName + ".dylib";
65       Вызывает PublicDelayLoadDLLs.Add(Path.Combine(OrtPlatformPath, SharedLibFileNameWithoutVersion))
66       Вызывает PublicDelayLoadDLLs.Add(Path.Combine(OrtPlatformPath, SharedLibFileName))
68       Вызывает RuntimeDependencies.Add(Path.Combine(OrtPlatformPath, SharedLibFileNameWithoutVersion))
69       Вызывает RuntimeDependencies.Add(Path.Combine(OrtPlatformPath, SharedLibFileName))
72 Вызывает PublicDefinitions.Add("UE_ORT_USE_INLINE_NAMESPACE = 1")
73 Вызывает PublicDefinitions.Add("UE_ORT_INLINE_NAMESPACE_NAME = RuntimeRDG")
75 Если Target.Type == TargetType.Game
77   Вызывает PublicDefinitions.Add("ORT_NO_EXCEPTIONS")
80 Вызывает PublicDefinitions.Add("ORT_API_MANUAL_INIT")
81 Вызывает PublicDefinitions.Add("ONNXRUNTIME_SHAREDLIB_PATH=" + Path.Combine(OrtPlatformRelativePath, SharedLibFileName).Replace('\\', '/'))
```

<a id="sym-1465"></a>

## GetPlatformDir

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/NNERuntimeRDGProtobufEditor.Build.cs, строка 8 · method

```
GetPlatformDir(ReadOnlyTargetRules Target)
```

AST · строки 8–18

```
10 Объявляет — string PlatformDir = Target.Platform.ToString();
12 Если Target.Platform == UnrealTargetPlatform.Win64
14   Записывает в PlatformDir значение Path.Combine(PlatformDir, Target.Architecture.WindowsLibDir)
17 Возвращает PlatformDir
```

<a id="sym-1466"></a>

## NNERuntimeRDGProtobufEditor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/NNERuntimeRDGProtobufEditor.Build.cs, строка 20 · method

```
NNERuntimeRDGProtobufEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 20–50

```
22 Записывает в Type значение ModuleType.External
24 Если Target.Type != TargetType.Editor && Target.Type != TargetType.Program
26   Завершает вызов без значения
29 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "include"))
31 Объявляет — string LibraryName = "libprotobuf-lite";
32 Объявляет — string PlatformDir = GetPlatformDir(Target);
33 Объявляет — string LibraryPath = Path.Combine(ModuleDirectory, "lib", PlatformDir);
35 Объявляет — string LibPlatformExtension = "";
36 Если Target.Platform == UnrealTargetPlatform.Win64
38   Записывает в LibPlatformExtension значение ".lib"
40 Иначе
40   Если Target.Platform == UnrealTargetPlatform.Linux
42     Записывает в LibPlatformExtension значение ".a"
44   Иначе
44     Если Target.Platform == UnrealTargetPlatform.Mac
46       Записывает в LibPlatformExtension значение ".a"
49 Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, LibraryName + LibPlatformExtension))
```

<a id="sym-1467"></a>

## NaniteAssemblyEditorUtils

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/NaniteAssemblyEditorUtils.Build.cs, строка 7 · method

```
NaniteAssemblyEditorUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools" } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "Renderer", } )
25 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools" } )
```

<a id="sym-1468"></a>

## NaniteDisplacedMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/NaniteDisplacedMesh.Build.cs, строка 7 · method

```
NaniteDisplacedMesh(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ImageCore", "GeometryCore", "RenderCore", "RHI", "SlateCore", } )
29 Если Target.bBuildEditor
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "DerivedDataCache", "ImageCore", "MeshBuilder", "MeshBuilderCommon", "MeshDescription", "MeshUtilities", "MeshUtilitiesCommon", "NaniteUtilities", "RawMesh", "StaticMeshDescription", } )
48   Вызывает PrivateIncludePathModuleNames.Add("NaniteBuilder")
49   Вызывает DynamicallyLoadedModuleNames.Add("NaniteBuilder")
```

<a id="sym-1469"></a>

## NaniteDisplacedMeshEditor

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/NaniteDisplacedMeshEditor.Build.cs, строка 7 · method

```
NaniteDisplacedMeshEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "Core", "CoreUObject", "DeveloperToolSettings", "EditorFramework", "EditorStyle", "Engine", "Json", "Projects", "PropertyEditor", "RHI", "Slate", "Slate", "SlateCore", "TargetPlatform", "UnrealEd", "SourceControl", } )
33 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorSubsystem", "NaniteDisplacedMesh" } )
41 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", } )
```

<a id="sym-1470"></a>

## NetworkServiceDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/NetworkServiceDiscovery.Build.cs, строка 8 · method

```
NetworkServiceDiscovery(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–47

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", } )
28 Если Target.Platform == UnrealTargetPlatform.Android
30   Вызывает PrivateDependencyModuleNames.Add("Launch")
32   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
33   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "NetworkServiceDiscovery_APL_Android.xml"))
37 Если Target.Platform == UnrealTargetPlatform.Win64
39   Вызывает PublicDefinitions.Add("WITH_WINDOWS_DNSSD=1")
44 Иначе
45   Вызывает PublicDefinitions.Add("WITH_WINDOWS_DNSSD=0")
```

<a id="sym-1471"></a>

## NeuralPostProcessing

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/NeuralPostProcessing.Build.cs, строка 7 · method

```
NeuralPostProcessing(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Записывает в bTreatAsEngineModule значение true
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... "Projects", "RenderCore", "RHI", "Renderer", "NNE" } )
45 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1472"></a>

## OpenImageDenoise

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/OpenImageDenoise.Build.cs, строка 7 · method

```
OpenImageDenoise(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", "Renderer", "RHI", "IntelOIDN" } )
18 Если Target.bBuildEditor
20   Вызывает PrivateDependencyModuleNames.Add("MessageLog")
```

<a id="sym-1473"></a>

## OptiXDenoise

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/OptixDenoise.Build.cs, строка 8 · method

```
OptiXDenoise(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–35

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "Renderer", "RHI", "CUDA", "Projects", "OptiXDenoiseBase" } )
25 Если Target.bBuildEditor
27   Вызывает PrivateDependencyModuleNames.Add("MessageLog")
30 Если Target.Platform == UnrealTargetPlatform.Win64
32   Вызывает PrivateDependencyModuleNames.Add("D3D12RHI")
33   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
```

<a id="sym-1474"></a>

## OptiXDenoiseBase

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/OptiXDenoiseBase.Build.cs, строка 8 · method

```
OptiXDenoiseBase(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.WindowsPlatform.Architecture != UnrealArch.Arm64
14   Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Public"))
15   Вызывает PublicDelayLoadDLLs.Add("OptiXDenoiseBase.dll")
16   Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "lib", "OptiXDenoiseBase.lib"))
19 Иначе
```

<a id="sym-1475"></a>

## PCGBiomeCore

Plugins/Experimental/PCGBiomeCore/Source/PCGBiomeCore/PCGBiomeCore.Build.cs, строка 7 · method

```
PCGBiomeCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
46 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1476"></a>

## PCGFastGeoInterop

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/PCGFastGeoInterop.Build.cs, строка 7 · method

```
PCGFastGeoInterop(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "FastGeoStreaming", "PCG", })
```

<a id="sym-1477"></a>

## PCGInstancedActorsInterop

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/PCGInstancedActorsInterop.Build.cs, строка 7 · method

```
PCGInstancedActorsInterop(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "PCG", "InstancedActors", } )
```

<a id="sym-1478"></a>

## PCGNaniteAssembliesInterop

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/PCGNaniteAssembliesInterop.Build.cs, строка 7 · method

```
PCGNaniteAssembliesInterop(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "PCG", "NaniteAssemblyEditorUtils", } )
```

<a id="sym-1479"></a>

## PCGNiagaraInterop

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/PCGNiagaraInterop.Build.cs, строка 7 · method

```
PCGNiagaraInterop(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "PCG", "Niagara", } )
```

<a id="sym-1480"></a>

## PCGWaterInterop

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/PCGWaterInterop.Build.cs, строка 7 · method

```
PCGWaterInterop(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "PCG", "Water", } )
```

<a id="sym-1481"></a>

## PCGMeshPartitionInterop

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/PCGMeshPartitionInterop.Build.cs, строка 7 · method

```
PCGMeshPartitionInterop(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bAllowUETypesInNamespaces значение true
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Landscape", "PCG", "PCGCompute", "MeshPartition", "GeometryCore", "GeometryFramework", "PCGGeometryScriptInterop", // UPCGDynamicMeshData "RenderCore", "RHI", "Renderer" } )
30 Если Target.bBuildEditor
32   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MeshPartitionEditor", } )
```

<a id="sym-1482"></a>

## PCGMeshPartitionInteropEditor

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/PCGMeshPartitionInteropEditor.Build.cs, строка 7 · method

```
PCGMeshPartitionInteropEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bAllowUETypesInNamespaces значение true
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorSubsystem", "Engine", "PCG", "MeshPartition", "MeshPartitionEditor", "GeometryCore", "GeometryFramework", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MeshConversion", "MeshConversionEngineTypes", "PCGMeshPartitionInterop", "PCGGeometryScriptInterop", "UnrealEd", // GEditor } )
```

<a id="sym-1483"></a>

## PSDImporter

Plugins/Experimental/PSDImporter/Source/PSDImporter/PSDImporter.Build.cs, строка 7 · method

```
PSDImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PSDImporterCore", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "ImageCore", "ImageWrapper", } )
29 Если Target.Type == TargetRules.TargetType.Editor
31   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd", })
```

<a id="sym-1484"></a>

## PSDImporterCore

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/PSDImporterCore.Build.cs, строка 8 · method

```
PSDImporterCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–32

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "..", "ThirdParty", "PsdSDK", "Includes"))
13 Вызывает PublicSystemLibraryPaths.Add(Path.Combine(ModuleDirectory, "..", "ThirdParty", "PsdSDK", "Libraries"))
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "ImageCore", "ImageWrapper", "PsdSDK", } )
```

<a id="sym-1485"></a>

## PSDImporterEditor

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/PSDImporterEditor.Build.cs, строка 7 · method

```
PSDImporterEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PSDImporterCore", })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "DeveloperSettings", "EditorFramework", "EditorSubsystem", "Engine", "ImageCore", "InputCore", "MaterialEditor", "PSDImporter", "Projects", "PsdSDK", "SequencerCore", "Slate", "SlateCore", "UnrealEd", })
```

<a id="sym-1486"></a>

## PsdSDK

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/PsdSDK.Build.cs, строка 8 · method

```
PsdSDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–38

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — bool bIsDebugConfig = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
14 Объявляет — string ConfigName = bIsDebugConfig ? "Debug" : "Release";
16 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Includes"))
18 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
20   Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Libraries", Target.Platform.ToString(), Target.Architecture.WindowsLibDir, ConfigName, "Psd.lib"))
21   Вызывает PublicDefinitions.Add("WITH_PSD")
23 Иначе
23   Если Target.Platform == UnrealTargetPlatform.Mac
28     Вызывает PublicDefinitions.Add("WITH_PSD")
31   Иначе
31     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
36       Вызывает PublicDefinitions.Add("WITH_PSD")
```

<a id="sym-1487"></a>

## PSDImporterMaterialDesignerBridge

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge.build.cs, строка 7 · method

```
PSDImporterMaterialDesignerBridge(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DynamicMaterial", "DynamicMaterialEditor", "Engine", "ImageCore", "ImageWrapper", "PSDImporter", "PSDImporterCore", "Slate", "SlateCore", "UnrealEd", } )
29 Записывает в ShortName значение "PSImporterMDB"
```

<a id="sym-1488"></a>

## PanoramicCapture

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/PanoramicCapture.Build.cs, строка 7 · method

```
PanoramicCapture( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–33

```
9 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ImageWrapper", "InputCore", "RenderCore", "RHI", "Slate", "MessageLog", } )
28 Если Target.bBuildEditor == true
30   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
31   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-1489"></a>

## Phya

Plugins/Experimental/Phya/Source/Phya/Phya.Build.cs, строка 7 · method

```
Phya(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateIncludePaths.Add("Phya/Private/PhyaLib/include")
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
```

<a id="sym-1490"></a>

## PixelStreamingPlayer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/PixelStreamingPlayer.Build.cs, строка 12 · method

```
PixelStreamingPlayer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–36

```
14 Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
16 Вызывает PublicIncludePaths.AddRange( new string[] { })
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "WebRTC", })
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MediaAssets", "PixelStreaming", "RenderCore", "RHI", "WebSockets", })
```

<a id="sym-1491"></a>

## PixelStreamingPlayerEditor

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayerEditor/PixelStreamingPlayerEditor.Build.cs, строка 12 · method

```
PixelStreamingPlayerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–36

```
14 Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
16 Вызывает PublicIncludePaths.AddRange( new string[] { })
20 Вызывает PrivateIncludePaths.AddRange( new string[] { })
24 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PixelStreaming", "PixelStreamingPlayer", "UnrealEd" })
```

<a id="sym-1492"></a>

## PlainProps

Plugins/Experimental/PlainProps/Source/PlainProps.Build.cs, строка 7 · method

```
PlainProps(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в bDisableStaticAnalysis значение true
11 Записывает в CppStandard значение CppStandardVersion.Cpp20
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CorePreciseFP", })
```

<a id="sym-1493"></a>

## PlainPropsEngine

Plugins/Experimental/PlainPropsEngine/Source/PlainPropsEngine.Build.cs, строка 7 · method

```
PlainPropsEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в bDisableStaticAnalysis значение true
11 Записывает в CppStandard значение CppStandardVersion.Cpp20
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CorePreciseFP", "Engine", "GameplayAbilities", "Niagara", "PlainProps", "PlainPropsUObject" })
25 Если Target.bBuildEditor == true
27   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
28   Вызывает PrivateDependencyModuleNames.Add("BlueprintGraph")
```

<a id="sym-1494"></a>

## PlainPropsUObject

Plugins/Experimental/PlainPropsUObject/Source/PlainPropsUObject.Build.cs, строка 7 · method

```
PlainPropsUObject(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в bDisableStaticAnalysis значение true
10 Записывает в bValidateInternalApi значение false
12 Записывает в CppStandard значение CppStandardVersion.Cpp20
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CorePreciseFP", "JsonObjectGraph", // for UE::JsonObjectGraph::Stringify for debugging "PlainProps" })
```

<a id="sym-1495"></a>

## PlanarCut

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/PlanarCut.Build.cs, строка 7 · method

```
PlanarCut(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MeshUtilitiesCommon", "StaticMeshDescription", "MeshConversion", "Eigen", } )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Voronoi", "GeometryCore", "DynamicMesh", "Chaos", "GeometryAlgorithms", "MeshDescription", } )
33 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-1496"></a>

## PlatformCrypto

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/PlatformCrypto.Build.cs, строка 7 · method

```
PlatformCrypto(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "PlatformCryptoTypes", "PlatformCryptoContext" } )
```

<a id="sym-1497"></a>

## PlatformCryptoContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/PlatformCryptoContext.Build.cs, строка 10 · method

```
PlatformCryptoContext(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–33

```
13 Записывает в bUseUnity значение false
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "PlatformCryptoTypes", } )
23 Если DefaultToSSL
25   Вызывает PrivateDefinitions.Add($"PLATFORMCRYPTOCONTEXT_USE_OPENSSL=1")
26   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
29 Иначе
30   Вызывает PrivateDefinitions.Add($"PLATFORMCRYPTOCONTEXT_USE_OPENSSL=0")
32 Вызывает PublicDefinitions.Add("PLATFORM_ENCRYPTION_CONTEXT_HEADER=\"" + PlatformEncryptionContextHeader + "\"")
```

<a id="sym-1498"></a>

## PlatformCryptoOpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoOpenSSL/PlatformCryptoOpenSSL.Build.cs, строка 10 · method

```
PlatformCryptoOpenSSL(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–13

```
12 Записывает в Type значение ModuleType.External
```

<a id="sym-1499"></a>

## PlatformCryptoTypes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/PlatformCryptoTypes.Build.cs, строка 7 · method

```
PlatformCryptoTypes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–14

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
```

<a id="sym-1500"></a>

## PlatformDLC

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/PlatformDLC.Build.cs, строка 8 · method

```
PlatformDLC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Вызывает PrivateDependencyModuleNames.Add("Core")
```

<a id="sym-1501"></a>

## PlayerInputDebugger

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/PlayerInputDebugger.Build.cs, строка 7 · method

```
PlayerInputDebugger(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CommonInput", "CommonUI", "Core", "CoreUObject", "Engine", "EnhancedInput", "GameplayTags", "InputCore", "EditorWidgets", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "UMG", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-1502"></a>

## PluginAudit

Plugins/Experimental/PluginAudit/Source/PluginAudit.Build.cs, строка 7 · method

```
PluginAudit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "StatsViewer", } )
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "TargetPlatform", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", "ApplicationCore", "InputCore", "EditorFramework", "UnrealEd", "AssetRegistry", "Json", "CollectionManager", "ContentBrowser", "ContentBrowserData", "WorkspaceMenuStructure", "AssetDefinition", "AssetTools", "PropertyEditor", "GraphEditor", "BlueprintGraph", "KismetCompiler", "MessageLog", "LevelEditor", "SandboxFile", "EditorWidgets", "TreeMap", "ToolMenus", "ToolWidgets", "SourceControl", "SourceControlWindows", "UncontrolledChangelists", "Projects", "GameFeatures", "GameplayTags", "AssetManagerEditor", "PluginReferenceViewer", } )
```

<a id="sym-1503"></a>

## PluginReferenceViewer

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/PluginReferenceViewer.Build.cs, строка 8 · method

```
PluginReferenceViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "Slate", "SlateCore", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetManagerEditor", "AssetRegistry", "EditorFramework", "PluginUtils", "Projects", "ApplicationCore", "UnrealEd", "GameplayTags", "GraphEditor", "EditorWidgets", "ToolMenus", "ToolWidgets", "PluginBrowser", "ContentBrowserData" } )
```

<a id="sym-1504"></a>

## PluginTemplateTool

Plugins/Experimental/PluginTemplateTool/Source/PluginTemplateTool.Build.cs, строка 7 · method

```
PluginTemplateTool(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "Slate", "SlateCore", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "PluginBrowser", "ToolWidgets", "EditorWidgets", "WorkspaceMenuStructure", } )
```

<a id="sym-1505"></a>

## PPMChainGraph

Plugins/Experimental/PostProcessMaterialChainGraph/Source/PostProcessMaterialChainGraph/PPMChainGraph.Build.cs, строка 8 · method

```
PPMChainGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–32

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RHI", "Projects", "Renderer", "RenderCore", "Slate", "SlateCore", } )
28 Если Target.Type == TargetType.Editor
30   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-1506"></a>

## PPMChainGraphEditor

Plugins/Experimental/PostProcessMaterialChainGraph/Source/PostProcessMaterialChainGraphEditor/PPMChainGraphEditor.Build.cs, строка 7 · method

```
PPMChainGraphEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "EditorFramework", "PPMChainGraph", "UnrealEd", "Slate", "SlateCore", })
21 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
26 Вызывает PrivateIncludePaths.AddRange( new string[] { })
```

<a id="sym-1507"></a>

## ProceduralVegetation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/ProceduralVegetation.Build.cs, строка 7 · method

```
ProceduralVegetation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DynamicWind" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Chaos", "ChaosCore", "Core", "CoreUObject", "Engine", "GeometryCore", "GeometryFramework", "Json", "JsonUtilities", "MeshDescription", "MeshConversionEngineTypes", "ModelingComponents", "PCG", "RenderCore", "StaticMeshDescription", "RHI", "Projects", "ImageCore" } )
```

<a id="sym-1508"></a>

## ProceduralVegetationEditor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/ProceduralVegetationEditor.Build.cs, строка 8 · method

```
ProceduralVegetationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–61

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateIncludePaths.Add(Path.Combine(ModuleDirectory, "../ProceduralVegetation/Private"))
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "AssetDefinition", "AssetTools", "Chaos", "ContentBrowser", "ContentBrowserData", "Core", "CoreUObject", "CurveEditor", "DataflowEditor", "DynamicWind", "DynamicWindEditor", "EditorFramework", "EditorWidgets", "Engine", "GeometryCore", "GeometryFramework", "GeometryScriptingCore", "InputCore", "InteractiveToolsFramework", "Json", "JsonUtilities", "LevelEditor", "MeshConversion", "MeshConversionEngineTypes", "ModelingComponents", "PCG", "PCGEditor", "PackagesDialog", "PlanarCut", "ProceduralVegetation", "Projects", "PropertyEditor", "RHI", "RenderCore", "SkeletalMeshDescription", "Slate", "SlateCore", "StaticMeshDescription", "ToolMenus", "ToolWidgets", "UnrealEd" } )
```

<a id="sym-1509"></a>

## PythonScriptPlugin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/PythonScriptPlugin.Build.cs, строка 8 · method

```
PythonScriptPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–58

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "AssetRegistry", "Projects", "Python3", "Slate", "SlateCore", "InputCore", "Sockets", "Networking", "Json", "DeveloperSettings" } )
34 Если Target.bBuildEditor == true
36   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ToolMenus" } )
42   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "LevelEditor", "EditorFramework", "UnrealEd", "EditorSubsystem", "BlueprintGraph", "KismetCompiler", "AssetTools", "ContentBrowserData", "ContentBrowserFileDataSource", "SourceControl", } )
```

<a id="sym-1510"></a>

## PythonScriptPluginPreload

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPluginPreload/PythonScriptPluginPreload.Build.cs, строка 8 · method

```
PythonScriptPluginPreload(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Если Target.bBuildEditor
18   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Python3", } )
25 Иначе
26   Вызывает PrivateDefinitions.Add("WITH_PYTHON=0")
```

<a id="sym-1511"></a>

## QuicMessaging

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/QuicMessaging.Build.cs, строка 8 · method

```
QuicMessaging(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–68

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "QuicMessagingTransport" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Json", "JsonUtilities", "Cbor", "Messaging", "Networking", "Serialization", "TraceLog", "Sockets", "Projects", "MsQuicRuntime" } )
33 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessagingCommon", "MsQuicRuntime" } )
40 Вызывает PrivateIncludePaths.AddRange( new string[] { "QuicMessaging/Private/Transport", "QuicMessaging/Private/Serialization", "QuicMessaging/Public/Shared", } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
53 Если Target.bCompileAgainstEditor
56   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Settings", } )
62   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", } )
```

<a id="sym-1512"></a>

## QuicMessagingTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/QuicMessagingTransport.Build.cs, строка 8 · method

```
QuicMessagingTransport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–48

```
10 Записывает в bEnableExceptions значение true
13 Если Target.Platform == UnrealTargetPlatform.Win64
15   Вызывает PublicSystemLibraries.AddRange( new string[] { "shlwapi.lib", "crypt32.lib" } )
24 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MsQuic", "MsQuicRuntime" } )
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Messaging", "Networking", "SSL" } )
40 Вызывает PrivateIncludePaths.AddRange( new string[] { "QuicMessagingTransport/Private", "QuicMessagingTransport/Public", } )
47 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
```

<a id="sym-1513"></a>

## RawInput

Plugins/Experimental/RawInput/Source/RawInput/RawInput.Build.cs, строка 9 · method

```
RawInput(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–31

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ApplicationCore", "InputCore", "SlateCore", "Slate" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputDevice", "DeveloperSettings" } )
```

<a id="sym-1514"></a>

## RazerChromaDevices

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/RazerChromaDevices.build.cs, строка 9 · method

```
RazerChromaDevices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–39

```
12 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ApplicationCore", "Engine", "Projects", "InputCore", "InputDevice", "CoreUObject", "DeveloperSettings", } )
28 Вызывает PrivateDependencyModuleNames.Add("RazerChromaSDK")
33 Объявляет — bool bPlatformSupportsChroma = Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && (Target.Architecture != UnrealArch.Arm64);
38 Вызывает PublicDefinitions.Add("RAZER_CHROMA_SUPPORT=" + (bPlatformSupportsChroma ? "1" : "0"))
```

<a id="sym-1515"></a>

## RazerChromaEditor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/RazerChromaEditor.build.cs, строка 7 · method

```
RazerChromaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MediaAssets", "UnrealEd", "Engine", "RazerChromaDevices", "SlateCore", "Slate", "ToolMenus", "Projects" })
23 Вызывает PrivateDependencyModuleNames.Add("RazerChromaSDK")
```

<a id="sym-1516"></a>

## RazerChromaSDK

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaSDK/RazerChromaSDK.build.cs, строка 10 · method

```
RazerChromaSDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–40

```
12 Записывает в Type значение ModuleType.External
15 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
18   Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "ThirdParty"))
20   Если Target.Architecture != UnrealArch.Arm64
23     Объявляет — string DllPath = Path.GetFullPath(Path.Combine(PluginDirectory, "Binaries/ThirdParty/Win64"));
25     Вызывает RuntimeDependencies.Add(Path.Combine(DllPath, "CChromaEditorLibrary64.dll"))
28     Если Target.Configuration != UnrealTargetConfiguration.Shipping
32       Объявляет — string PDBPath = Path.Combine(DllPath, "CChromaEditorLibrary64.pdb");
33       Если File.Exists(PDBPath)
35         Вызывает RuntimeDependencies.Add(PDBPath)
```

<a id="sym-1517"></a>

## RemoteControlActorModifierBridge

Plugins/Experimental/RemoteControlActorModifierBridge/Source/RemoteControlActorModifierBridge.build.cs, строка 7 · method

```
RemoteControlActorModifierBridge(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "Core", "CoreUObject", "OperatorStackEditor", "PropertyEditor", "PropertyAnimatorCore", "RemoteControl", "RemoteControlUI" } )
```

<a id="sym-1518"></a>

## RemoteControlComponents

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/RemoteControlComponents.Build.cs, строка 7 · method

```
RemoteControlComponents(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RemoteControl" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", } )
29 Если Target.Type == TargetRules.TargetType.Editor
31   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "RemoteControlUI", "UnrealEd", })
```

<a id="sym-1519"></a>

## RemoteControlComponentsEditor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponentsEditor/RemoteControlComponentsEditor.Build.cs, строка 7 · method

```
RemoteControlComponentsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EditorSubsystem", "Projects", "RemoteControl", "RemoteControlComponents", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-1520"></a>

## RemoteSession

Plugins/Experimental/RemoteSession/Source/RemoteSession/RemoteSession.Build.cs, строка 8 · method

```
RemoteSession(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–93

```
10 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MediaIOCore", "BackChannel", "ApplicationCore", "XRBase", // ... add other public dependencies that you statically link with here ... } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "InputDevice", "InputCore", "RHI", "Renderer", "RenderCore", "ImageWrapper", "MovieSceneCapture", "Sockets", "EngineSettings", "HeadMountedDisplay", "AugmentedReality", "AnalyticsET", // iOS uses the Apple Image Utils plugin for GPU accellerated JPEG compression "AppleImageUtils" } )
57 Объявляет — string NSDPublicPath = Path.Combine(PluginDirectory, "..", "NetworkServiceDiscovery", "Source", "NetworkServiceDiscovery", "Public");
58 Если Directory.Exists(NSDPublicPath)
60   Вызывает PrivateIncludePaths.Add(NSDPublicPath)
61   Вызывает PrivateDefinitions.Add("WITH_NETWORK_SERVICE_DISCOVERY=1")
64 Иначе
65   Вызывает PrivateDefinitions.Add("WITH_NETWORK_SERVICE_DISCOVERY=0")
69 Если Target.bBuildEditor == true
72   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
73   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
80   Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture == UnrealArch.Arm64
83     Вызывает PrivateDefinitions.Add("MISSING_LIBEPICRTC")
86   Иначе
87     Вызывает PrivateDependencyModuleNames.Add("PixelStreaming2")
88     Вызывает PrivateDependencyModuleNames.Add("PixelStreaming2Settings")
89     Вызывает PrivateDependencyModuleNames.Add("PixelStreaming2Servers")
90     Вызывает PrivateDependencyModuleNames.Add("PixelStreaming2Editor")
```

<a id="sym-1521"></a>

## RemoteSessionEditor

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/RemoteSessionEditor.Build.cs, строка 7 · method

```
RemoteSessionEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RemoteSession", "FieldNotification", "UMG", "UMGEditor", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "EditorFramework", "Engine", "LevelEditor", "MediaIOCore", "RenderCore", "Slate", "SlateCore", "UnrealEd", "WorkspaceMenuStructure", } )
```

<a id="sym-1522"></a>

## RenderGrid

Plugins/Experimental/RenderGrid/Source/RenderGrid/RenderGrid.Build.cs, строка 7 · method

```
RenderGrid(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RemoteControl", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", "LevelSequence", "LevelSequenceEditor", "MovieRenderPipelineCore", "MovieRenderPipelineEditor", "MovieRenderPipelineRenderPasses", "MovieScene", "Serialization", "UnrealEd", } )
```

<a id="sym-1523"></a>

## RenderGridDeveloper

Plugins/Experimental/RenderGrid/Source/RenderGridDeveloper/RenderGridDeveloper.Build.cs, строка 7 · method

```
RenderGridDeveloper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Blutility", "Core", "CoreUObject", "Engine", "KismetCompiler", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Engine", "GraphEditor", "RenderGrid", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-1524"></a>

## RenderGridEditor

Plugins/Experimental/RenderGrid/Source/RenderGridEditor/RenderGridEditor.Build.cs, строка 7 · method

```
RenderGridEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RemoteControl", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "AssetDefinition", "DesktopPlatform", "EditorStyle", "GraphEditor", "InputCore", "Kismet", "LevelSequence", "MovieRenderPipelineCore", "MovieScene", "Projects", "PropertyEditor", "RenderGrid", "RenderGridDeveloper", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-1525"></a>

## RigLogicUAF

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAF/RigLogicUAF.Build.cs, строка 7 · method

```
RigLogicUAF(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "RigLogicModule", "UAF", "UAFAnimGraph" } )
37 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1526"></a>

## RigLogicUAFUncookedOnly

Plugins/Experimental/RigLogicUAF/Source/RigLogicUAFUncookedOnly/RigLogicUAFUncookedOnly.Build.cs, строка 7 · method

```
RigLogicUAFUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–56

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "RigLogicModule", "UAF", "UAFAnimGraph", "RigLogicUAF", "UAFAnimGraphUncookedOnly", "Projects" } )
40 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", } )
51 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1527"></a>

## RuntimeTelemetry

Plugins/Experimental/RuntimeTelemetry/Source/RuntimeTelemetry.Build.cs, строка 7 · method

```
RuntimeTelemetry(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "IoStoreOnDemandCore" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Analytics", "StudioTelemetry" } )
```

<a id="sym-1528"></a>

## ScreenReader

Plugins/Experimental/ScreenReader/Source/ScreenReader/ScreenReader.Build.cs, строка 7 · method

```
ScreenReader(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "TextToSpeech", "Engine" })
```

<a id="sym-1529"></a>

## SecuritySandbox

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/SecuritySandbox.Build.cs, строка 9 · method

```
SecuritySandbox(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–27

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ApplicationCore" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings" } )
```

<a id="sym-1530"></a>

## SemanticSearch

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/SemanticSearch.Build.cs, строка 13 · method

```
SemanticSearch(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–38

```
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Core", "CoreUObject", "Engine", "HTTP", "ImageCore", "Json", "PhysicsCore", "Projects", "Slate", "UnrealEd", "DeveloperSettings", "FAISS" })
33 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DerivedDataCache", })
```

<a id="sym-1531"></a>

## SemanticSearchEditorIntegrations

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/SemanticSearchEditorIntegrations.Build.cs, строка 13 · method

```
SemanticSearchEditorIntegrations(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–35

```
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "ContentBrowser", "ContentBrowserData", "CoreUObject", "Engine", "SemanticSearch", "Slate", "SlateCore", "ToolMenus", "UnrealEd", })
30 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
```

<a id="sym-1532"></a>

## SequenceNavigator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/SequenceNavigator.Build.cs, строка 7 · method

```
SequenceNavigator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–49

```
9 Вызывает PublicIncludePaths.AddRange(new string[] { })
13 Вызывает PrivateIncludePaths.AddRange(new string[] { })
17 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "SequencerCore" })
23 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AppFramework", "BlueprintGraph", "CoreUObject", "DeveloperSettings", "Engine", "InputCore", "LevelSequence", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "Projects", "Sequencer", "Slate", "SlateCore", "SourceControl", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure" })
46 Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { })
```

<a id="sym-1533"></a>

## JsonSerialization

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/JsonSerialization.Build.cs, строка 8 · method

```
JsonSerialization(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Serialization", } )
```

<a id="sym-1534"></a>

## XmlSerialization

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/XmlSerialization.Build.cs, строка 8 · method

```
XmlSerialization(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "pugixml", "Serialization", } )
```

<a id="sym-1535"></a>

## Shotgrid

Plugins/Experimental/Shotgrid/Source/Shotgrid/Shotgrid.Build.cs, строка 7 · method

```
Shotgrid(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "ContentBrowser", "Core", "CoreUObject", "EditorStyle", "Engine", "LevelEditor", "PythonScriptPlugin", "Settings", "Slate", "SlateCore", "ToolMenus", "UnrealEd" } )
```

<a id="sym-1536"></a>

## SimpleHMD

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/SimpleHMD.Build.cs, строка 7 · method

```
SimpleHMD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "RHI", "RenderCore", "Renderer", "HeadMountedDisplay", "XRBase" } )
```

<a id="sym-1537"></a>

## SkeletalMeshReduction

Plugins/Experimental/SkeletalReduction/Source/SkeletalMeshReduction.Build.cs, строка 7 · method

```
SkeletalMeshReduction(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–68

```
9 Вызывает StaticAnalyzerDisabledCheckers.Add("core.uninitialized.ArraySubscript")
27 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "UnrealEd", "RawMesh", "MeshUtilities", "MaterialUtilities", "PropertyEditor", "SlateCore", "Slate", "RenderCore", "RHI", "QuadricMeshReduction", "SkeletalMeshUtilitiesCommon" // ... add other public dependencies that you statically link with here ... } )
49 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "AnimationBlueprintLibrary", "MeshBoneReduction", "ClothingSystemRuntimeCommon" // ... add private dependencies that you statically link with here ... // QuadricMeshReduction is only for testing } )
```

<a id="sym-1538"></a>

## SlateIM

Plugins/Experimental/SlateIM/Source/SlateIM/SlateIM.Build.cs, строка 7 · method

```
SlateIM(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Slate", "SlateCore", "InputCore", } )
28 Если Target.bCompileAgainstEngine
30   Вызывает PublicDependencyModuleNames.Add("SlateIMEngine")
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", })
40 Если Target.bCompileAgainstEditor
42   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", })
49 Если Target.Configuration != UnrealTargetConfiguration.Shipping
51   Вызывает PublicDefinitions.Add("WITH_SLATEIM_EXAMPLES=1")
54 Иначе
55   Вызывает PublicDefinitions.Add("WITH_SLATEIM_EXAMPLES=0")
```

<a id="sym-1539"></a>

## SlateIMBlueprint

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/SlateIMBlueprint.Build.cs, строка 7 · method

```
SlateIMBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "SlateCore", "SlateIM", "SlateIMEngine", } )
```

<a id="sym-1540"></a>

## SlateIMEngine

Plugins/Experimental/SlateIM/Source/SlateIMEngine/SlateIMEngine.Build.cs, строка 7 · method

```
SlateIMEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SlateCore", } )
```

<a id="sym-1541"></a>

## SlateIMInGame

Plugins/Experimental/SlateIM/Source/SlateIMInGame/SlateIMInGame.Build.cs, строка 7 · method

```
SlateIMInGame(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "SlateIM", } )
```

<a id="sym-1542"></a>

## SlateMVVM

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/SlateMVVM.Build.cs, строка 7 · method

```
SlateMVVM(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "FieldNotification", "SlateCore", } )
```

<a id="sym-1543"></a>

## SlateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/SlateScreenReader.Build.cs, строка 7 · method

```
SlateScreenReader(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "SlateCore", "Slate", "InputCore", "TextToSpeech", "ScreenReader" })
```

<a id="sym-1544"></a>

## SpatialReadiness

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/SpatialReadiness.Build.cs, строка 7 · method

```
SpatialReadiness(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "CoreUObject", })
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
22 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-1545"></a>

## StateGraph

Plugins/Experimental/StateGraph/Source/StateGraph/StateGraph.Build.cs, строка 7 · method

```
StateGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–12

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core" })
```

<a id="sym-1546"></a>

## StateGraphManager

Plugins/Experimental/StateGraph/Source/StateGraphManager/StateGraphManager.Build.cs, строка 7 · method

```
StateGraphManager(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "StateGraph" })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject" })
```

<a id="sym-1547"></a>

## StructUtils

Plugins/Experimental/StructUtils/Source/StructUtils/StructUtils.Build.cs, строка 7 · method

```
StructUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
20 Если Target.bCompileAgainstEngine
22   Вызывает PrivateDependencyModuleNames.Add("Engine")
25 Вызывает SetupIrisSupport(Target)
```

<a id="sym-1548"></a>

## StructUtilsEngine

Plugins/Experimental/StructUtils/Source/StructUtilsEngine/StructUtilsEngine.Build.cs, строка 7 · method

```
StructUtilsEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
```

<a id="sym-1549"></a>

## SubmitToolEditor

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/SubmitToolEditor.Build.cs, строка 6 · method

```
SubmitToolEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–22

```
8 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SourceControlWindows", "SourceControl", "DeveloperSettings", "DataValidation" } )
```

<a id="sym-1550"></a>

## SubsonicCore

Plugins/Experimental/Subsonic/Source/SubsonicCore/SubsonicCore.Build.cs, строка 7 · method

```
SubsonicCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioMixerCore", "Core", "GameplayTags", "PropertyBindingUtils" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", } )
28 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-1551"></a>

## SubsonicEditor

Plugins/Experimental/Subsonic/Source/SubsonicEditor/SubsonicEditor.Build.cs, строка 7 · method

```
SubsonicEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AudioEditor", "AudioMixer", "AudioWidgets", "BlueprintGraph", "ContentBrowser", "EditorSubsystem", "Engine", "GameplayTags", "GameplayTagsEditor", "InputCore", "PropertyBindingUtils", "PropertyBindingUtilsEditor", "PropertyEditor", "Slate", "SlateCore", "SubsonicCore", "SubsonicEngine", "ToolWidgets", "UnrealEd" } )
45 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-1552"></a>

## SubsonicEngine

Plugins/Experimental/Subsonic/Source/SubsonicEngine/SubsonicEngine.Build.cs, строка 7 · method

```
SubsonicEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioMixerCore", "Core", "CoreUObject", "Engine", "GameplayTags", "SubsonicCore", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "AudioMixer", "MetasoundEngine", "MetasoundFrontend", "MetasoundGenerator", "MetasoundGraphCore", "PropertyBindingUtils", "SignalProcessing", } )
37 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-1553"></a>

## SubsonicEngineTest

Plugins/Experimental/Subsonic/Source/SubsonicEngineTest/SubsonicEngineTest.Build.cs, строка 7 · method

```
SubsonicEngineTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CQTest", "Engine", "GameplayTags", "SubsonicCore", "SubsonicEngine" } )
24 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-1554"></a>

## SurfaceEffects

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/SurfaceEffects.Build.cs, строка 7 · method

```
SurfaceEffects(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DeveloperSettings", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", } )
```

<a id="sym-1555"></a>

## TargetDeviceServicesScripting

Plugins/Experimental/TargetDeviceServicesScripting/Source/TargetDeviceServicesScripting/TargetDeviceServicesScripting.Build.cs, строка 9 · method

```
TargetDeviceServicesScripting(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–24

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "TargetDeviceServices", })
23 Записывает в ShortName значение "TDSScripting"
```

<a id="sym-1556"></a>

## TechAudioTools

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/TechAudioTools.Build.cs, строка 7 · method

```
TechAudioTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ModelViewViewModel", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", } )
```

<a id="sym-1557"></a>

## TechAudioToolsMetaSound

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/TechAudioToolsMetaSound.Build.cs, строка 7 · method

```
TechAudioToolsMetaSound(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MetasoundEngine", "MetasoundFrontend", "ModelViewViewModel", "SlateCore", "TechAudioTools", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "CoreUObject", "Engine", "Slate", "UMG", } )
```

<a id="sym-1558"></a>

## TechAudioToolsMetaSoundEditor

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/TechAudioToolsMetaSoundEditor.Build.cs, строка 7 · method

```
TechAudioToolsMetaSoundEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Blutility", "Core", "MetasoundEditor", "MetasoundEngine", "MetasoundFrontend", "ModelViewViewModel", "ModelViewViewModelEditor", "TechAudioTools", "TechAudioToolsMetaSound", "UnrealEd", } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", } )
```

<a id="sym-1559"></a>

## Terminal

Plugins/Experimental/Terminal/Source/Terminal/Terminal.Build.cs, строка 7 · method

```
Terminal(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "DeveloperSettings", "EditorSubsystem", "Engine", "InputCore", "Json", "JsonUtilities", "MainFrame", "Projects", "Slate", "SlateCore", "ToolMenus", "UnrealEd", "WorkspaceMenuStructure", } )
31 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Linux)
33   Вызывает PublicSystemLibraries.Add("util")
```

<a id="sym-1560"></a>

## TerminalTests

Plugins/Experimental/Terminal/Source/TerminalTests/TerminalTests.Build.cs, строка 7 · method

```
TerminalTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "Terminal", "UnrealEd" })
```

<a id="sym-1561"></a>

## TetMeshing

Plugins/Experimental/TetMeshing/Source/TetMeshing/TetMeshing.Build.cs, строка 7 · method

```
TetMeshing(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MeshUtilitiesCommon", "StaticMeshDescription", "MeshConversion", } )
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "GeometryCore", "DynamicMesh", "Chaos", "GeometryAlgorithms", "MeshDescription", } )
```

<a id="sym-1562"></a>

## TextToSpeech

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/TextToSpeech.Build.cs, строка 21 · method

```
TextToSpeech(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 21–61

```
23 Записывает в bRequiresPlatformSDK значение true
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
33 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { // For access to platform includes to support TTS // E.g Mac and IOS TTS requires Apple's frameworks "ApplicationCore" } )
42 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine" } )
48 Если bIsFliteUsed
50   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixer", "SignalProcessing", "AudioPlatformConfiguration" } )
58   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Flite")
60 Вызывает PrivateDefinitions.Add("USING_FLITE=" + (bIsFliteUsed ? "1" : "0"))
```

<a id="sym-1563"></a>

## Flite

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite.Build.cs, строка 81 · method

```
Flite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 81–103

```
83 Записывает в Type значение ModuleType.External
85 Вызывает PublicSystemIncludePaths.Add(FliteIncludePath)
87 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
90   Объявляет — string VSVersion = "VS2019";
91   Вызывает PublicAdditionalLibraries.Add(Path.Combine(FliteLibPath, VSVersion, bUseDebugLibs ? "Debug" : "Release", "libFlite.lib"))
93 Иначе
93   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
95     Вызывает PublicAdditionalLibraries.Add(Path.Combine(FliteLibPath, "ARM64", bUseDebugLibs ? "Debug" : "Release", "libFlite.a"))
96     Вызывает PublicAdditionalLibraries.Add(Path.Combine(FliteLibPath, "x64", bUseDebugLibs ? "Debug" : "Release", "libFlite.a"))
98   Иначе
98     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
100       Вызывает PublicAdditionalLibraries.Add(Path.Combine(FliteLibPath , Target.Architecture.LinuxName, bUseDebugLibs ? "Debug" : "Release", "libFlite.a"))
102 Вызывает PublicDefinitions.Add("UE_FLITE_REQUIRES_WINDOWS_HEADERS=" + (bRequiresWindowsHeaders ? "1" : "0"))
```

<a id="sym-1564"></a>

## ToolPresetAsset

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/ToolPresetAsset.Build.cs, строка 7 · method

```
ToolPresetAsset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "CoreUObject", "EditorConfig", "EditorSubsystem", "Engine", "Json", "JsonUtilities", "Slate", "SlateCore", "UnrealEd", })
```

<a id="sym-1565"></a>

## ToolPresetEditor

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/ToolPresetEditor.Build.cs, строка 7 · method

```
ToolPresetEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetTools", "ContentBrowser", "ContentBrowserData", "CoreUObject", "DeveloperSettings", "EditorConfig", "EditorFramework", "EditorStyle", "Engine", "InputCore", "Projects", "Slate", "SlateCore", "ToolPresetAsset", "ToolWidgets", "UnrealEd", } )
```

<a id="sym-1566"></a>

## ToolsetRegistry

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/ToolsetRegistry.Build.cs, строка 7 · method

```
ToolsetRegistry(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в IWYUSupport значение IWYUSupport.Full
12 Записывает в bUseUnity значение true
15 Вызывает PublicDefinitions.Add("WITH_AIASSISTANT_EPIC_INTERNAL=1")
18 Вызывает PublicIncludePaths.AddRange( new string[] { } )
24 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
30 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
38 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "CoreUObject", "DeveloperSettings", "EditorFramework", "EditorScriptingUtilities", "EditorSubsystem", "Engine", "Json", "JsonUtilities", "JsonUtilitiesEditor", "Kismet", "PythonScriptPlugin", "UnrealEd", "FileSandboxCore", } )
59 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1567"></a>

## AIModuleToolset

Plugins/Experimental/Toolsets/AIModuleToolset/Source/AIModuleToolset/AIModuleToolset.Build.cs, строка 7 · method

```
AIModuleToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–11

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Вызывает PublicDependencyModuleNames.Add("Core")
```

<a id="sym-1568"></a>

## AnimationAssistantToolset

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Source/AnimationAssistantToolset/AnimationAssistantToolset.Build.cs, строка 7 · method

```
AnimationAssistantToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
46 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1569"></a>

## AutomationTestToolset

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/AutomationTestToolset.Build.cs, строка 7 · method

```
AutomationTestToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ToolsetRegistry", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutomationController", "AutomationTest", "Core", "CoreUObject", "EditorSubsystem", "Engine", "Json", "SessionServices", "UnrealEd", } )
```

<a id="sym-1570"></a>

## AutomationTestToolsetTests

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolsetTests/AutomationTestToolsetTests.Build.cs, строка 7 · method

```
AutomationTestToolsetTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AutomationController", "AutomationTestToolset", "Core", "CoreUObject", "CQTest", "Engine", "UnrealEd", })
```

<a id="sym-1571"></a>

## ChaosClothAssetToolset

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/ChaosClothAssetToolset.Build.cs, строка 7 · method

```
ChaosClothAssetToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в IWYUSupport значение IWYUSupport.Full
12 Вызывает PublicDependencyModuleNames.Add("Core")
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ChaosClothAssetEditor", // FLegacyClothingConverter "ChaosClothAssetEngine", // UChaosClothAssetBase, UChaosClothAssetSKMClothingAsset "ClothingSystemEditorInterface", // FClothingSystemEditorInterfaceModule, UClothingAssetFactoryBase, FScopedSkeletalMeshPostEditChange "ClothingSystemRuntimeCommon", // UClothingAssetCommon "ClothingSystemRuntimeInterface", // UClothingAssetBase "CoreUObject", "Engine", "SkeletalMeshEditor", "ToolsetRegistry", "UnrealEd", // FScopedTransaction })
```

<a id="sym-1572"></a>

## ConfigSettingsToolset

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/ConfigSettingsToolset.Build.cs, строка 7 · method

```
ConfigSettingsToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Kismet", "Settings", "SourceControl", "ToolsetRegistry", } )
```

<a id="sym-1573"></a>

## ConversationToolset

Plugins/Experimental/Toolsets/ConversationToolset/Source/ConversationToolset/ConversationToolset.Build.cs, строка 7 · method

```
ConversationToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–11

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Вызывает PublicDependencyModuleNames.Add("Core")
```

<a id="sym-1574"></a>

## DataRegistryToolset

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/DataRegistryToolset.Build.cs, строка 7 · method

```
DataRegistryToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.Add("Core")
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "DataRegistry", "Engine", "GameplayTags", "Json", "ToolsetRegistry", })
```

<a id="sym-1575"></a>

## DataflowAgent

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/DataflowAgent.Build.cs, строка 7 · method

```
DataflowAgent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bTreatAsEngineModule значение true
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ToolsetRegistry", "DataflowCore", "DataflowEngine", "Projects", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "UnrealEd", "DataflowEditor", "AssetTools", "AssetRegistry", "Json", "JsonUtilities", "EditorSubsystem", "GraphEditor", "Kismet", } )
```

<a id="sym-1576"></a>

## EditorToolset

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/EditorToolset.Build.cs, строка 7 · method

```
EditorToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "ContentBrowser", "ContentBrowserData", "CoreUObject", "EditorFramework", "EditorScriptingUtilities", "EditorSubsystem", "Engine", "Json", "JsonUtilities", "Kismet", "LevelEditor", "RenderCore", "RHI", "Slate", "SlateCore", "StatusBar", "ToolsetRegistry", "UnrealEd", } )
```

<a id="sym-1577"></a>

## GASToolsets

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/GASToolsets.Build.cs, строка 7 · method

```
GASToolsets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.Add("Core")
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetRegistry", "CoreUObject", "Engine", "GameplayAbilities", "GameplayTags", "GameplayTagsEditor", "Kismet", "KismetCompiler", "ToolsetRegistry", "UnrealEd", })
```

<a id="sym-1578"></a>

## GameFeaturesToolset

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/GameFeaturesToolset.Build.cs, строка 7 · method

```
GameFeaturesToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в IWYUSupport значение IWYUSupport.Full
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "CoreUObject", "Engine", "GameFeatures", "Kismet", "PluginUtils", "Projects", "ToolsetRegistry", "UnrealEd", } )
```

<a id="sym-1579"></a>

## GameplayTagsToolset

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/GameplayTagsToolset.Build.cs, строка 7 · method

```
GameplayTagsToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в IWYUSupport значение IWYUSupport.Full
11 Записывает в bUseUnity значение true
13 Вызывает PublicDependencyModuleNames.Add("Core")
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetRegistry", "CoreUObject", "EditorScriptingUtilities", "Engine", "GameplayTags", "GameplayTagsEditor", "Kismet", "ToolsetRegistry", "UnrealEd", })
```

<a id="sym-1580"></a>

## LiveCodingToolset

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/LiveCodingToolset.Build.cs, строка 7 · method

```
LiveCodingToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ToolsetRegistry", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorSubsystem", "Engine", "UnrealEd", } )
25 Если Target.bWithLiveCoding
27   Вызывает PrivateDependencyModuleNames.Add("LiveCoding")
```

<a id="sym-1581"></a>

## LiveCodingToolsetTests

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolsetTests/LiveCodingToolsetTests.Build.cs, строка 7 · method

```
LiveCodingToolsetTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "CQTest", "Engine", "LiveCodingToolset", "ToolsetRegistry", "UnrealEd", })
```

<a id="sym-1582"></a>

## MCPClientToolset

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/MCPClientToolset.Build.cs, строка 7 · method

```
MCPClientToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в IWYUSupport значение IWYUSupport.Full
11 Записывает в bUseUnity значение true
13 Вызывает PublicDefinitions.Add("WITH_AIASSISTANT_EPIC_INTERNAL=1")
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ToolsetRegistry", })
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", "EditorSubsystem", "Engine", "HTTP", "HTTPServer", "Json", "UnrealEd", })
```

<a id="sym-1583"></a>

## MVVMToolset

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/MVVMToolset.Build.cs, строка 7 · method

```
MVVMToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.Add("Core")
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetRegistry", "BlueprintEditorLibrary", "BlueprintGraph", "CoreUObject", "Engine", "Json", "Kismet", "ModelViewViewModel", "ModelViewViewModelBlueprint", "ModelViewViewModelEditor", "ToolsetRegistry", "UnrealEd", "UMG", "UMGEditor", })
```

<a id="sym-1584"></a>

## MetaHumanGenerator

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/MetaHumanGenerator.Build.cs, строка 7 · method

```
MetaHumanGenerator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–13

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core" })
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "UnrealEd", "MetaHumanCharacter", "MetaHumanCharacterEditor", "MetaHumanCoreTechLib" })
```

<a id="sym-1585"></a>

## NiagaraToolsets

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/NiagaraToolsets.Build.cs, строка 9 · method

```
NiagaraToolsets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–47

```
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "NiagaraEditor", "Core", "RHI", "RenderCore", "CoreUObject", "Engine", "Niagara", "NiagaraCore", "ToolsetRegistry", "NiagaraBlueprintNodes", "Kismet", "BlueprintGraph", "Json", "JsonUtilities", "JsonUtilitiesEditor", "DeveloperSettings", } )
36 Если Target.bBuildEditor == true
39   Вызывает PrivateDependencyModuleNames.AddRange( new[] { "UnrealEd", "StructUtilsEditor", } )
```

<a id="sym-1586"></a>

## PCGToolset

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/PCGToolset.Build.cs, строка 7 · method

```
PCGToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–67

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "ToolsetRegistry", "PCG", "Projects", "EditorScriptingUtilities" // ... add other public dependencies that you statically link with here ... } )
41 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "UnrealEd", "LevelEditor", "Slate", "SlateCore", "PCG", "PCGEditor", "Json", "JsonUtilities", "UMG", "Blutility", "Kismet" // ... add private dependencies that you statically link with here ... } )
61 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1587"></a>

## PhysicsToolsets

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/PhysicsToolsets.Build.cs, строка 7 · method

```
PhysicsToolsets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в IWYUSupport значение IWYUSupport.Full
11 Записывает в bUseUnity значение true
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "CoreUObject", "Engine", "PhysicsUtilities", "ToolsetRegistry", "UnrealEd", } )
```

<a id="sym-1588"></a>

## PluginToolset

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/PluginToolset.Build.cs, строка 7 · method

```
PluginToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Kismet", "PluginUtils", "Projects", "SourceControl", "ToolsetRegistry", "UnrealEd", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-1589"></a>

## SemanticSearchToolset

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/SemanticSearchToolset.Build.cs, строка 7 · method

```
SemanticSearchToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в IWYUSupport значение IWYUSupport.Full
11 Записывает в bUseUnity значение true
13 Вызывает PublicDependencyModuleNames.Add("Core")
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetRegistry", "CoreUObject", "Engine", "Json", "SemanticSearch", "ToolsetRegistry", "UnrealEd", })
```

<a id="sym-1590"></a>

## SlateInspectorToolset

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/SlateInspectorToolset.Build.cs, строка 7 · method

```
SlateInspectorToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ToolsetRegistry", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorSubsystem", "Engine", "ImageWrapper", "InputCore", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-1591"></a>

## SlateInspectorToolsetTests

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/SlateInspectorToolsetTests.Build.cs, строка 7 · method

```
SlateInspectorToolsetTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "CQTest", "Engine", "InputCore", "Slate", "SlateCore", "SlateInspectorToolset", })
```

<a id="sym-1592"></a>

## StateTreeToolset

Plugins/Experimental/Toolsets/StateTreeToolset/Source/StateTreeToolset/StateTreeToolset.Build.cs, строка 7 · method

```
StateTreeToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–11

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Вызывает PublicDependencyModuleNames.Add("Core")
```

<a id="sym-1593"></a>

## UMGToolSet

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/UMGToolSet.Build.cs, строка 7 · method

```
UMGToolSet(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ToolsetRegistry", "UMG", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "Slate", "SlateCore", "UMGEditor", "Kismet", "AssetRegistry", "MessageLog", "BlueprintGraph", "MovieScene", "MovieSceneTracks", } )
```

<a id="sym-1594"></a>

## WorldConditionsToolset

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/WorldConditionsToolset.Build.cs, строка 7 · method

```
WorldConditionsToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Вызывает PublicDependencyModuleNames.Add("Core")
11 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "Json", "ToolsetRegistry", "UnrealEd", "WorldConditions", })
```

<a id="sym-1595"></a>

## UAF

Plugins/Experimental/UAF/UAF/Source/UAF/UAF.Build.cs, строка 7 · method

```
UAF(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–65

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RigVM", "Engine", "RenderCore", "HierarchyTableRuntime", "HierarchyTableAnimationRuntime", "RewindDebuggerRuntimeInterface", "PropertyBindingUtils", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "UniversalObjectLocator", "TraceLog", } )
33 Если Target.bWithLiveCoding
35   Вызывает PrivateDependencyModuleNames.Add("LiveCoding")
38 Если Target.bBuildEditor == true
40   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RigVMDeveloper", "ToolMenus", "Slate", "SlateCore", "UnrealEd" } )
51   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "UAFUncookedOnly", } )
58   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "UAFUncookedOnly" } )
```

<a id="sym-1596"></a>

## UAFEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/UAFEditor.Build.cs, строка 7 · method

```
UAFEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–78

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "AssetTools", "UnrealEd", "UAF", "UAFUncookedOnly", "UnrealEd", "SlateCore", "AnimationCore", "AnimGraph", "Slate", "InputCore", "PropertyEditor", "RigVM", "RigVMEditor", "RigVMDeveloper", "GraphEditor", "ToolWidgets", "ToolMenus", "AssetDefinition", "SourceControl", "KismetWidgets", "StructUtilsEditor", "BlueprintGraph", // For K2 Schema "DesktopWidgets", "ClassViewer", "ContentBrowserAssetDataSource", "ContentBrowserFileDataSource", "SubobjectEditor", "Settings", "StatusBar", "EditorWidgets", "WorkspaceEditor", "ContentBrowser", "ContentBrowserData", "DataHierarchyEditor", "UniversalObjectLocator", "UniversalObjectLocatorEditor", "UserAssetTagsEditor", "Kismet", "AdvancedWidgets", "SceneOutliner", "EditorFramework", "EditorSubsystem", "InteractiveToolsFramework", "EditorInteractiveToolsFramework", "TraceAnalysis", "TraceLog", "TraceServices", "TraceInsights", "RewindDebuggerInterface", "GameplayInsights", "Projects", "Persona", "DeveloperSettings", "AdvancedPreviewScene", "HierarchyTableRuntime", "HierarchyTableEditor", "HierarchyTableAnimationRuntime", "PropertyBindingUtils", } )
77 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-1597"></a>

## UAFTestData

Plugins/Experimental/UAF/UAF/Source/UAFTestData/UAFTestData.Build.cs, строка 7 · method

```
UAFTestData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "UAF", })
```

<a id="sym-1598"></a>

## UAFUncookedOnly

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/UAFUncookedOnly.Build.cs, строка 7 · method

```
UAFUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–76

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "RigVM", "RigVMDeveloper", "UAF", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "BlueprintGraph", // For K2 schema "AnimationCore", "AnimGraph", "Kismet", "Slate", "SlateCore", "StructUtilsEditor", "ToolMenus", "UniversalObjectLocator", "UniversalObjectLocatorEditor", "WorkspaceEditor", "MessageLog", "AdvancedWidgets", } )
40 Если Target.bWithLiveCoding
42   Вызывает PrivateDependencyModuleNames.Add("LiveCoding")
45 Если Target.bBuildEditor
47   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "SourceControl", } )
55   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "WorkspaceEditor", } )
62   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "UAFEditor", } )
69   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "UAFEditor", } )
```

<a id="sym-1599"></a>

## UAFAnimGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/UAFAnimGraph.Build.cs, строка 7 · method

```
UAFAnimGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RigVM", "Engine", "UAF", "HierarchyTableRuntime", "HierarchyTableAnimationRuntime", "TraceLog", } )
30 Если Target.bBuildEditor == true
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "AssetRegistry", "RigVMDeveloper", } )
42 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-1600"></a>

## UAFAnimGraphEditor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/UAFAnimGraphEditor.Build.cs, строка 7 · method

```
UAFAnimGraphEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–55

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "UnrealEd", "InputCore", "SlateCore", "Slate", "UAF", "UAFEditor", "UAFUncookedOnly", "UAFAnimGraph", "UAFAnimGraphUncookedOnly", "Settings", "StructUtilsEditor", "WorkspaceEditor", "EditorWidgets", "MessageLog", "AssetDefinition", "RigVM", "RigVMDeveloper", "ToolMenus", "RigVMEditor", "GraphEditor", "Persona", "PropertyEditor", "TraceAnalysis", "TraceLog", "TraceServices", "TraceInsights", "RewindDebuggerInterface", "GameplayInsights", "BlueprintGraph", "ToolWidgets", "Kismet", "DeveloperSettings", } )
```

<a id="sym-1601"></a>

## UAFAnimGraphUncookedOnly

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/UAFAnimGraphUncookedOnly.Build.cs, строка 7 · method

```
UAFAnimGraphUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SlateCore" })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UAF", "UAFUncookedOnly", "UAFAnimGraph", "RigVMDeveloper", "BlueprintGraph", // For K2 schema "AnimGraph", "RigVM", "Slate", "AssetDefinition", "Projects", } )
34 Если Target.bBuildEditor
36   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "BlueprintGraph", "WorkspaceEditor", "UAFEditor", "RigVMEditor", } )
```

<a id="sym-1602"></a>

## UAFAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/UAFAnimNode.Build.cs, строка 7 · method

```
UAFAnimNode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "UAF" })
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RigVM", "ControlRig", "Engine", "UAFAnimGraph", "TraceLog", } )
25 Если Target.bBuildEditor
27   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UAFUncookedOnly", "UAFEditor", "WorkspaceEditor", } )
```

<a id="sym-1603"></a>

## UAFAnimNodeEditor

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/UAFAnimNodeEditor.Build.cs, строка 7 · method

```
UAFAnimNodeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "UnrealEd", "InputCore", "SlateCore", "Slate", "UAF", "UAFEditor", "UAFUncookedOnly", "UAFAnimGraph", "UAFAnimGraphUncookedOnly", "UAFAnimNode", "Settings", "StructUtilsEditor", "WorkspaceEditor", "EditorWidgets", "MessageLog", "AssetDefinition", "RigVM", "RigVMDeveloper", "ToolMenus", "RigVMEditor", "GraphEditor", "Persona", "PropertyEditor", "TraceAnalysis", "TraceLog", "TraceServices", "TraceInsights", "RewindDebuggerInterface", "GameplayInsights", "BlueprintGraph", "ToolWidgets", "EditorFramework", "Kismet", "UAFAnimNodeUncookedOnly", } )
```

<a id="sym-1604"></a>

## UAFAnimNodeUncookedOnly

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeUncookedOnly/UAFAnimNodeUncookedOnly.Build.cs, строка 7 · method

```
UAFAnimNodeUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "UAFAnimNode", } )
```

<a id="sym-1605"></a>

## UAFChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/UAFChooser.Build.cs, строка 7 · method

```
UAFChooser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "UAF", "Chooser"})
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RigVM", "ControlRig", "Engine", "Chooser", "UAFAnimGraph", "UAFAnimNode", } )
26 Если Target.bBuildEditor
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UAFUncookedOnly", "UAFEditor", "WorkspaceEditor", "UAFChooserUncookedOnly" } )
```

<a id="sym-1606"></a>

## UAFChooserEditor

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/UAFChooserEditor.Build.cs, строка 7 · method

```
UAFChooserEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "UnrealEd", "InputCore", "SlateCore", "Slate", "Chooser", "ChooserEditor", "UAF", "UAFEditor", "UAFUncookedOnly", "UAFAnimGraph", "UAFAnimNode", "UAFAnimGraphUncookedOnly", "UAFChooser", "Settings", "StructUtilsEditor", "WorkspaceEditor", "EditorWidgets", "MessageLog", "AssetDefinition", "RigVM", "RigVMDeveloper", "ToolMenus", "RigVMEditor", "GraphEditor", "Persona", "PropertyEditor", "TraceAnalysis", "TraceLog", "TraceServices", "TraceInsights", "RewindDebuggerInterface", "GameplayInsights", "BlueprintGraph", "ToolWidgets", "EditorFramework", "Kismet", "UAFChooserUncookedOnly", "UAFAnimNodeEditor", } )
```

<a id="sym-1607"></a>

## UAFChooserUncookedOnly

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserUncookedOnly/UAFChooserUncookedOnly.Build.cs, строка 7 · method

```
UAFChooserUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "ChooserEditor", "UAF", "UAFEditor", "UAFUncookedOnly", "UAFAnimGraph", "UAFAnimGraphUncookedOnly", "WorkspaceEditor" } )
```

<a id="sym-1608"></a>

## UAFControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/UAFControlRig.Build.cs, строка 7 · method

```
UAFControlRig(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Core", "ControlRig", "RigVM", "UAF", "UAFAnimGraph", } )
22 Если Target.bBuildEditor == true
24   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ControlRigDeveloper" } )
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "WorkspaceEditor", "SlateCore", "Slate", "UAFUncookedOnly", "RigVMDeveloper", "AnimationCore", })
```

<a id="sym-1609"></a>

## UAFControlRigEditor

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/UAFControlRigEditor.Build.cs, строка 7 · method

```
UAFControlRigEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Core", "ControlRig", "ControlRigDeveloper", "RigVM", "UAF", "UAFAnimGraph", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "RigVMDeveloper", "WorkspaceEditor", "SlateCore", "Slate", "RigVMEditor", "UAFEditor", "UAFControlRig", "UAFUncookedOnly", "UAFAnimGraphUncookedOnly", } )
```

<a id="sym-1610"></a>

## UAFLayering

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/UAFLayering.Build.cs, строка 7 · method

```
UAFLayering(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "UAF" // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "UAFAnimGraph", "RigVM", "UAFAnimGraph" // ... add private dependencies that you statically link with here ... } )
36 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1611"></a>

## UAFLayeringEditor

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/UAFLayeringEditor.Build.cs, строка 8 · method

```
UAFLayeringEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–57

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "WorkspaceEditor", "RigVMDeveloper", "UAFUncookedOnly", "InputCore" // ... add other public dependencies that you statically link with here ... } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UAFAnimGraph", "UnrealEd", "AssetDefinition", "UAFLayering", "UAF", "RigVM", "EditorInteractiveToolsFramework", "InteractiveToolsFramework", "EditorFramework", "UAFEditor", "UAFLayeringUncookedOnly" // ... add private dependencies that you statically link with here ... } )
51 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "UAFEditor", } )
```

<a id="sym-1612"></a>

## UAFLayeringUncookedOnly

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/UAFLayeringUncookedOnly.Build.cs, строка 9 · method

```
UAFLayeringUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–61

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "WorkspaceEditor", "UAF", "UAFUncookedOnly", "UAFAnimGraphUncookedOnly", "PropertyEditor", "HierarchyTableRuntime", "HierarchyTableAnimationRuntime", "InputCore" // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UAFLayering", "RigVM", "RigVMDeveloper", "UAFAnimGraph", "UnrealEd", "EditorWidgets", "EditorInteractiveToolsFramework", "InteractiveToolsFramework", // ... add private dependencies that you statically link with here ... } )
49 Если Target.bBuildEditor
51   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "UAFLayeringEditor", } )
60 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-1613"></a>

## UAFMass

Plugins/Experimental/UAF/UAFMass/Source/UAFMass/UAFMass.Build.cs, строка 7 · method

```
UAFMass(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "UAF", "MassCommon" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "RigVM", "Engine", "MassSpawner", "MassSimulation", "MassCore", "MassEntity", "MassCharacterTrajectory" } )
34 Вызывает SetupGameplayDebuggerSupport(Target)
```

<a id="sym-1614"></a>

## UAFMirroring

Plugins/Experimental/UAF/UAFMirroring/Source/UAFMirroring/UAFMirroring.Build.cs, строка 7 · method

```
UAFMirroring(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // ... add other public dependencies that you statically link with here ... } )
33 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AnimationCore", "RigVM", "Engine", "UAF", "UAFAnimGraph", // ... add private dependencies that you statically link with here ... } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1615"></a>

## UAFMirroringUncookedOnly

Plugins/Experimental/UAF/UAFMirroring/Source/UAFMirroringUncookedOnly/UAFMirroringUncookedOnly.Build.cs, строка 7 · method

```
UAFMirroringUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AnimationCore", "Engine", "UAF", "UAFUncookedOnly", "UAFAnimGraph", "UAFAnimGraphUncookedOnly", "UAFMirroring", "RigVMDeveloper", "RigVM", "Slate", "SlateCore", } )
```

<a id="sym-1616"></a>

## UAFPoseSearch

Plugins/Experimental/UAF/UAFPoseSearch/Source/UAFPoseSearch/UAFPoseSearch.Build.cs, строка 7 · method

```
UAFPoseSearch(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Chooser", "Core", "CoreUObject", "Engine", "EvaluationNotifiesRuntime", "HierarchyTableAnimationRuntime", "HierarchyTableRuntime", "PoseSearch", "RigVM", "UAF", "UAFAnimGraph", "UAFAnimNode" } )
```

<a id="sym-1617"></a>

## UAFPoseSearchUncookedOnly

Plugins/Experimental/UAF/UAFPoseSearch/Source/UAFPoseSearchUncookedOnly/UAFPoseSearchUncookedOnly.Build.cs, строка 7 · method

```
UAFPoseSearchUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "UAF", "UAFUncookedOnly", "UAFAnimGraph", "UAFAnimGraphUncookedOnly", "PoseSearch", "UAFPoseSearch", "RigVMDeveloper", "RigVM", "Slate", "SlateCore", "RewindDebuggerInterface", "PoseSearchEditor", } )
```

<a id="sym-1618"></a>

## UAFStateTree

Plugins/Experimental/UAF/UAFStateTree/Source/UAFStateTree/UAFStateTree.Build.cs, строка 7 · method

```
UAFStateTree(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UAFAnimGraph", "UAFAnimNode", "RigVM" })
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "StateTreeModule", "Engine", "UAF", "HierarchyTableRuntime", "HierarchyTableAnimationRuntime", } )
32 Если Target.bBuildEditor == true
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UAFAnimGraph", "UAFAnimGraphUncookedOnly", "UAFEditor", "UAFUncookedOnly", "RigVMDeveloper", "StateTreeEditorModule", "UnrealEd" })
```

<a id="sym-1619"></a>

## UAFStateTreeEditor

Plugins/Experimental/UAF/UAFStateTree/Source/UAFStateTreeEditor/UAFStateTreeEditor.Build.cs, строка 7 · method

```
UAFStateTreeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UAFStateTree", "MessageLog", "EditorInteractiveToolsFramework", "InteractiveToolsFramework", "EditorFramework", "UAF", "UnrealEd", "AssetDefinition", "UAFAnimGraph", "RigVM", "StructUtilsEditor", "PropertyEditor", "ToolMenus", "UAFAnimNodeEditor", "UAFAnimNode" })
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "WorkspaceEditor", "StateTreeEditorModule", "StateTreeModule", "PropertyBindingUtils", "UAFStateTreeUncookedOnly", "UAFEditor", "SlateCore", "EditorSubsystem", "Engine", "Slate", "RigVMDeveloper", "UAFUncookedOnly" } )
```

<a id="sym-1620"></a>

## UAFStateTreeUncookedOnly

Plugins/Experimental/UAF/UAFStateTree/Source/UAFStateTreeUncookedOnly/UAFStateTreeUncookedOnly.Build.cs, строка 7 · method

```
UAFStateTreeUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "StateTreeEditorModule", "PropertyBindingUtils", "RigVM", "RigVMDeveloper" })
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "StateTreeModule", "Engine", "WorkspaceEditor", "SlateCore", "UAF", "UAFUncookedOnly", "UAFStateTree", "UAFAnimGraph", "UAFAnimNode", "UAFAnimGraphUncookedOnly" } )
```

<a id="sym-1621"></a>

## UAFAnimGraphTestSuite

Plugins/Experimental/UAF/UAFTestSuites/Source/UAFAnimGraphTestSuite/UAFAnimGraphTestSuite.Build.cs, строка 7 · method

```
UAFAnimGraphTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CQTest", "Engine", "UAF", "UAFTestSuite", "UAFAnimGraph", "RigVM", "PythonScriptPlugin", } )
26 Если Target.bBuildEditor == true
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "UAFUncookedOnly", "UAFEditor", "RigVMDeveloper", "UAFAnimGraphEditor", "UAFAnimGraphUncookedOnly", } )
```

<a id="sym-1622"></a>

## UAFAnimNodeTestData

Plugins/Experimental/UAF/UAFTestSuites/Source/UAFAnimNodeTestData/UAFAnimNodeTestData.Build.cs, строка 7 · method

```
UAFAnimNodeTestData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "UAF", "UAFAnimNode", })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UAFAnimGraph", "RigVM", "ControlRig", "Engine", })
```

<a id="sym-1623"></a>

## UAFCQTestSuite

Plugins/Experimental/UAF/UAFTestSuites/Source/UAFCQTestSuite/UAFCQTestSuite.Build.cs, строка 8 · method

```
UAFCQTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–65

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в bTreatAsEngineModule значение true
13 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
20 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
27 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "UnrealEd" // ... add other public dependencies that you statically link with here ... } )
37 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "CQTest", "Engine", "UAF", "WorkspaceEditor", "UAFEditor", "UAFStateTree", "UAFTestSuite", "UAFStateTreeEditor", "UAFAnimGraph", "UAFAnimGraphEditor", "UAFUncookedOnly", "RigVM", "RigVMDeveloper", "UAFAnimNodeTestData" // ... add private dependencies that you statically link with here ... } )
59 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1624"></a>

## UAFTestSuite

Plugins/Experimental/UAF/UAFTestSuites/Source/UAFTestSuite/UAFTestSuite.Build.cs, строка 7 · method

```
UAFTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UAF", "RigVM", "UniversalObjectLocator", } )
24 Если Target.bBuildEditor == true
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "UAFUncookedOnly", "UAFEditor", "PythonScriptPlugin", "RigVMDeveloper", } )
```

<a id="sym-1625"></a>

## UAFWarping

Plugins/Experimental/UAF/UAFWarping/Source/UAFWarping/UAFWarping.Build.cs, строка 7 · method

```
UAFWarping(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AnimationCore", "RigVM", "Engine", "UAF", "UAFAnimGraph", "UAFAnimNode", } )
```

<a id="sym-1626"></a>

## UIFramework

Plugins/Experimental/UIFramework/Source/UIFramework.Build.cs, строка 7 · method

```
UIFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CommonUI", "Core", "CoreUObject", "DeveloperSettings", "Engine", "EnhancedInput", "FieldNotification", "LocalizableMessage", "ModelViewViewModel", "SlateCore", "Slate", "UMG", } )
27 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { } )
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "NetCore", "CommonInput", "GameplayTags", } )
41 Вызывает SetupIrisSupport(Target)
```

<a id="sym-1627"></a>

## USDPregenCore

Plugins/Experimental/USDPregen/Source/USDPregenCore/UsdPregenCore.Build.cs, строка 11 · method

```
USDPregenCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–26

```
13 Записывает в bUseRTTI значение true
14 Записывает в bLegalToDistributeObjectCode значение true
15 Записывает в bUseUnity значение false
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "UnrealUSDWrapper", } )
25 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-1628"></a>

## USDPregenHttpWorker

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/USDPregenHttpWorker.Build.cs, строка 7 · method

```
USDPregenHttpWorker(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "HTTP", "HTTPServer", "Json", "JsonUtilities", "USDPregenInterchange" } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1629"></a>

## USDPregenInterchange

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/USDPregenInterchange.Build.cs, строка 9 · method

```
USDPregenInterchange(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–42

```
11 Записывает в bUseRTTI значение false
12 Записывает в bLegalToDistributeObjectCode значение true
13 Записывает в bUseUnity значение false
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "DeveloperSettings", "InterchangeCore", "USDPregenWrapper" } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "ContentBrowser", "InterchangeEngine", "InterchangeFactoryNodes", "InterchangeOpenUSDImport", "LevelSequence", "UnrealEd", "UnrealUSDWrapper", "USDUtilities", } )
```

<a id="sym-1630"></a>

## USDPregenInterchangeEditor

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/USDPregenInterchangeEditor.Build.cs, строка 9 · method

```
USDPregenInterchangeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–28

```
11 Записывает в bUseUnity значение false
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "DesktopPlatform", "EditorFramework", "Engine", "Slate", "SlateCore", "ToolMenus", "UnrealEd", "UnrealUSDWrapper", "USDPregenInterchange" } )
```

<a id="sym-1631"></a>

## USDPregenPy

Plugins/Experimental/USDPregen/Source/USDPregenPy/USDPregenPy.Build.cs, строка 11 · method

```
USDPregenPy(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–46

```
13 Записывает в bUseRTTI значение true
14 Записывает в bLegalToDistributeObjectCode значение true
15 Записывает в bUseUnity значение false
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "USDPregenCore", "UnrealUSDWrapper" } )
26 Объявляет — bool bIsUsdSdkEnabled = UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this);
27 Если bIsUsdSdkEnabled && (Target.Type == TargetType.Editor || Target.Platform == UnrealTargetPlatform.Win64)
29   Вызывает PrivateDependencyModuleNames.Add("Python3")
32 Объявляет — string PlatformStr = Target.Platform.ToString();
33 Объявляет — string PluginBinariesDir = Path.Combine(PluginDirectory, "Binaries", PlatformStr);
34 Объявляет — string PythonSitePackagesDir = Path.Combine(PluginDirectory, "Content", "Python", PlatformStr, "Lib", "site-packages");
38 Если !Directory.Exists(PythonSitePackagesDir)
40   Защищённый блок — try
40     Вызывает Directory.CreateDirectory(PythonSitePackagesDir)
41     Обработчик исключения — catch (Exception InException)
43       Вызывает Console.WriteLine("UsdPregenPy: Failed to add Python site-packages directory: " + InException.Message)
```

<a id="sym-1632"></a>

## USDPregenUObjectStorage

Plugins/Experimental/USDPregen/Source/USDPregenUObjectStorage/USDPregenUObjectStorage.Build.cs, строка 11 · method

```
USDPregenUObjectStorage(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–35

```
13 Записывает в bUseRTTI значение false
14 Записывает в bLegalToDistributeObjectCode значение true
15 Записывает в bUseUnity значение false
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealUSDWrapper", "USDPregenCore", "USDPregenInterchange", "USDPregenWrapper" } )
```

<a id="sym-1633"></a>

## USDPregenWrapper

Plugins/Experimental/USDPregen/Source/USDPregenWrapper/USDPregenWrapper.Build.cs, строка 11 · method

```
USDPregenWrapper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–43

```
13 Записывает в bUseRTTI значение true
14 Записывает в bLegalToDistributeObjectCode значение true
15 Записывает в bUseUnity значение true
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "USDPregenCore", "UnrealUSDWrapper" } )
35 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(ModuleDirectory, "..", "USDPregenCore", "Private") } )
42 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-1634"></a>

## UserToolBoxBasicCommand

Plugins/Experimental/UserToolBoxBasicCommand/Source/UserToolBoxBasicCommand/UserToolBoxBasicCommand.Build.cs, строка 7 · method

```
UserToolBoxBasicCommand(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–71

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AssetTools" // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "UserToolBoxCore", "EditorScriptingUtilities", "UnrealEd", "EditorStyle", "Blutility", "DatasmithContent", "EditorInteractiveToolsFramework", "DatasmithContent", "EditorWidgets", "ToolWidgets", "InputCore", "PropertyEditor" // ... add private dependencies that you statically link with here ... } )
57 Если Target.Version.MajorVersion >= 5
59   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "StaticMeshEditor","GeometryFramework","GeometryScriptingCore" })
65 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1635"></a>

## UserToolBoxCore

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/UserToolBoxCore.Build.cs, строка 7 · method

```
UserToolBoxCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–86

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
19 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "UnrealEd", "CoreUObject", "Engine", "Slate", "SlateCore", "EditorSubsystem", "Blutility", "ToolWidgets", "AssetTools", "PropertyEditor", "UMG", "UMGEditor", "ToolMenus", "Projects", "LevelEditor", "Kismet", "InputCore", "EditorStyle", "EditorInteractiveToolsFramework", "InteractiveToolsFramework", "EditorWidgets", "SlateScriptingCommands" ,"StatusBar" // ... add private dependencies that you statically link with here ... } )
67 Если Target.Version.MajorVersion >= 5
69   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework" })
76 Иначе
80 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1636"></a>

## VEUVCore

Plugins/Experimental/VEUV/Source/VEUVCore/VEUVCore.Build.cs, строка 7 · method

```
VEUVCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", })
18 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Eigen", })
```

<a id="sym-1637"></a>

## VEUVEditor

Plugins/Experimental/VEUV/Source/VEUVEditor/VEUVEditor.Build.cs, строка 7 · method

```
VEUVEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "VEUVCore", })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Slate", "SlateCore", "UnrealEd", "WorkspaceMenuStructure", "ToolMenus", "InputCore", "PropertyEditor", })
```

<a id="sym-1638"></a>

## VirtualHeightfieldMesh

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/VirtualHeightfieldMesh.Build.cs, строка 7 · method

```
VirtualHeightfieldMesh(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Projects", "RenderCore", "Renderer", "RHI", })
```

<a id="sym-1639"></a>

## VirtualHeightfieldMeshEditor

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/VirtualHeightfieldMeshEditor.Build.cs, строка 7 · method

```
VirtualHeightfieldMeshEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "Renderer", "RHI", "SourceControl", "Slate", "SlateCore", "UnrealEd", "VirtualHeightfieldMesh", })
```

<a id="sym-1640"></a>

## LedWallCalibration

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/LedWallCalibration.Build.cs, строка 7 · method

```
LedWallCalibration(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CameraCalibrationCore", "Core", "CoreUObject", "Engine", "MeshDescription", "OpenCV", "OpenCVHelper", "StaticMeshDescription", } )
```

<a id="sym-1641"></a>

## LedWallCalibrationEditor

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/LedWallCalibrationEditor.Build.cs, строка 7 · method

```
LedWallCalibrationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в OptimizeCode значение CodeOptimization.Never
11 Записывает в bUseUnity значение false
12 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
14 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "CameraCalibrationCore", "CameraCalibrationCoreEditor", "Core", "CoreUObject", "Engine", "LedWallCalibration", "OpenCV", "OpenCVHelper", "Settings", "Slate", "SlateCore", "ToolWidgets", "UnrealEd", } )
37 Записывает в ShortName значение "LedWCalEd"
```

<a id="sym-1642"></a>

## VPRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/VPRoles.Build.cs, строка 7 · method

```
VPRoles(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayTags", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "VPSettings" } )
26 Если Target.bBuildEditor
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GameplayTagsEditor", "UnrealEd", } )
```

<a id="sym-1643"></a>

## VPRolesEditor

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/VPRolesEditor.Build.cs, строка 7 · method

```
VPRolesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "GameplayTags", "GameplayTagsEditor", "LevelEditor", "Projects", "Slate", "SlateCore", "ToolMenus", "VPRoles", "SharedSettingsWidgets" } )
```

<a id="sym-1644"></a>

## VPSettings

Plugins/Experimental/VirtualProduction/VPSettings/Source/VPSettings.Build.cs, строка 7 · method

```
VPSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "CoreUObject", "GameplayTags", } )
```

<a id="sym-1645"></a>

## VPBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/VPBookmark.Build.cs, строка 7 · method

```
VPBookmark(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-1646"></a>

## VPBookmarkEditor

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/VPBookmarkEditor.Build.cs, строка 7 · method

```
VPBookmarkEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "VPBookmark", "Core", "CoreUObject", "Engine", "SlateCore", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "HeadMountedDisplay", "InputCore", "LevelEditor", "Slate", "ViewportInteraction", "VREditor", "UnrealEd", } )
```

<a id="sym-1647"></a>

## VPUtilities

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/VPUtilities.Build.cs, строка 7 · method

```
VPUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "CinematicCamera", "CineCameraSceneCapture", "Core", "CoreUObject", "Engine", "GameplayTags", "TimeManagement", "UMG", "VPBookmark", "VPSettings" } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Projects", "Renderer", "RenderCore", "RHI", "Slate", "SlateCore", "ConcertClient", "VPRoles", "ViewportWidgetOverlay" } )
44 Если Target.Type == TargetType.Editor
46   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Blutility", "EditorFramework", "LevelEditor", "UMGEditor", "UnrealEd", "ViewportInteraction", "VPBookmarkEditor", "VREditor", } )
```

<a id="sym-1648"></a>

## VPUtilitiesEditor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/VPUtilitiesEditor.Build.cs, строка 7 · method

```
VPUtilitiesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Blutility", "Core", "CoreUObject", "EditorSubsystem", "Engine", "Slate", "SlateCore", "VPUtilities", "VREditor", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "EditorFramework", "EditorStyle", "GameplayTags", "InputCore", "LevelEditor", "OSC", "PlacementMode", "Settings", "TimeManagement", "UMG", "UMGEditor", "UnrealEd", "VPBookmark", "VPRoles", "VPSettings", "WorkspaceMenuStructure", } )
```

<a id="sym-1649"></a>

## WaterEditor

Plugins/Experimental/Water/Source/Editor/WaterEditor.Build.cs, строка 7 · method

```
WaterEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ComponentVisualizers", "DetailCustomizations", "Engine", "InputCore", "SlateCore", "Slate", "UnrealEd", "AssetDefinition", "Water", "Projects", "PropertyEditor", "Landscape", "LandscapeEditorUtilities", "EditorFramework", "EditorSubsystem", "ComponentVisualizers", "DeveloperSettings", "AdvancedPreviewScene", "PlacementMode", "ActionableMessage", "ToolMenus" })
38 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
43 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
```

<a id="sym-1650"></a>

## Water

Plugins/Experimental/Water/Source/Runtime/Water.Build.cs, строка 7 · method

```
Water(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–73

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает StaticAnalyzerDisabledCheckers.Add("core.uninitialized.ArraySubscript")
13 Вызывает PrivateIncludePaths.AddRange( new string[] { System.IO.Path.Combine(GetModuleDirectory("Renderer"), "Private"), } )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Landmass", "RHI", "NavigationSystem", "AIModule", "GeometryCore", } )
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "Renderer", "NiagaraCore", "Niagara", "NiagaraShader", "Projects", "Landscape", "GeometryAlgorithms", "DynamicMesh", "MeshConversion", "ChaosCore", "Chaos", "PhysicsCore", "DeveloperSettings" } )
51 Объявляет — bool bWithWaterSelectionSupport = false;
52 Если Target.bBuildEditor
54   Записывает в bWithWaterSelectionSupport значение true
56   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MeshDescription" } )
62   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SourceControl", "UnrealEd", "StaticMeshDescription", "MeshMergeUtilities" } )
72 Вызывает PublicDefinitions.Add("WITH_WATER_SELECTION_SUPPORT=" + (bWithWaterSelectionSupport ? 1 : 0))
```

<a id="sym-1651"></a>

## WaterAdvanced

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/WaterAdvanced.Build.cs, строка 8 · method

```
WaterAdvanced(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–62

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "Niagara", "Water", "DeveloperSettings", "Projects", "GameplayTags", "Landscape" } )
42 Если Target.bBuildEditor == true
44   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TargetPlatform", "DerivedDataCache", "EditorFramework", "UnrealEd", "SlateCore", "Slate" })
56 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1652"></a>

## WaveFunctionCollapse

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/WaveFunctionCollapse.Build.cs, строка 7 · method

```
WaveFunctionCollapse(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в ShortName значение "WFC"
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "EditorSubsystem", "EditorStyle", "LevelEditor", "EditorFramework", "UnrealEd", "Blutility", "UMG", "UMGEditor", "AssetTools", "PropertyEditor", } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "InputCore", "Engine", "Slate", "SlateCore", } )
```

<a id="sym-1653"></a>

## WebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPI/WebAPI.Build.cs, строка 7 · method

```
WebAPI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Объявляет — bool bWithWebAPIDebug = true;
15 Обновляет bWithWebAPIDebug операцией &= с Target.Type == TargetType.Editor || Target.Type == TargetType.Program
16 Вызывает PublicDefinitions.Add($"WITH_WEBAPI_DEBUG={(bWithWebAPIDebug ? 1 : 0)}")
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", })
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "HTTP", "Slate", "SlateCore", "Json", "JsonUtilities" })
35 Если Target.bBuildEditor == true
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd" })
```

<a id="sym-1654"></a>

## WebAPIBlueprintGraph

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/WebAPIBlueprintGraph.Build.cs, строка 7 · method

```
WebAPIBlueprintGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "Core", "CoreUObject", "Engine", "InputCore", "Json", "Slate", "SlateCore", "WebAPI", } )
26 Если Target.bBuildEditor == true
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "BlueprintGraph", "EditorStyle", "GraphEditor", "Kismet", "KismetCompiler", "KismetWidgets", "Projects", "PropertyEditor", "ToolMenus", "UnrealEd" })
```

<a id="sym-1655"></a>

## WebAPIEditor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/WebAPIEditor.build.cs, строка 7 · method

```
WebAPIEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetTools", "Core", "CoreUObject", "Engine", "GraphEditor", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "ApplicationCore", "AssetRegistry", "AssetTools", "Core", "CoreUObject", "CurveEditor", "DesktopPlatform", "DeveloperSettings", "EditorFramework", "EditorStyle", "EditorSubsystem", "EditorWidgets", "Engine", "EngineSettings", "GameProjectGeneration", "GraphEditor", "InputCore", "Json", "JsonUtilities", "MessageLog", "PluginBrowser", "Projects", "PropertyEditor", "Sequencer", "Slate", "SlateCore", "ToolMenus", "UnrealEd", "WebAPI", })
```

<a id="sym-1656"></a>

## WebAPILiquidJS

Plugins/Experimental/Web/WebAPI/Source/WebAPILiquidJS/WebAPILiquidJS.Build.cs, строка 7 · method

```
WebAPILiquidJS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetTools", "Core", "CoreUObject", "Engine", "Json", "JsonUtilities", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "DeveloperSettings", "EditorStyle", "EditorWidgets", "Engine", "HTTP", "InputCore", "Projects", "Slate", "SlateCore", "Sockets", "UnrealEd", "WebAPI", "WebAPIEditor", "WebSocketNetworking", })
```

<a id="sym-1657"></a>

## WebAPIOpenAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIOpenAPI/WebAPIOpenAPI.build.cs, строка 7 · method

```
WebAPIOpenAPI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetTools", "Core", "CoreUObject", "Engine", "Json", "JsonUtilities", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "Core", "CoreUObject", "EditorStyle", "EditorWidgets", "Engine", "InputCore", "Json", "JsonUtilities", "Slate", "SlateCore", "UnrealEd", "WebAPI", "WebAPIEditor" })
40 Если Target.bBuildEditor
42   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects" })
```

<a id="sym-1658"></a>

## PLUGIN_NAMEGenerated

Plugins/Experimental/Web/WebAPI/Templates/GeneratedAPI/Source/PLUGIN_NAMEGenerated/PLUGIN_NAMEGenerated.Build.cs, строка 7 · method

```
PLUGIN_NAMEGenerated(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Json", "JsonUtilities", "WebAPI", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "HTTP", "Slate", "SlateCore", })
```

<a id="sym-1659"></a>

## WebSocketMessaging

Plugins/Experimental/WebSocketMessaging/Source/WebSocketMessaging/WebSocketMessaging.Build.cs, строка 7 · method

```
WebSocketMessaging(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DiscoveryBeaconReceiver", "Engine", "Messaging", "Networking", "WebSockets", "WebSocketNetworking", "Json", "JsonUtilities", "Cbor", "Serialization" } )
```

<a id="sym-1660"></a>

## WebSocketNetworking

Plugins/Experimental/WebSocketNetworking/Source/WebSocketNetworking/WebSocketNetworking.Build.cs, строка 7 · method

```
WebSocketNetworking(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine" } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NetCore", "EngineSettings", "ImageCore", "Sockets", "PacketHandler", "OpenSSL", "libWebSockets", "zlib" } )
31 Вызывает PublicDefinitions.Add("USE_LIBWEBSOCKET=1")
```

<a id="sym-1661"></a>

## WidgetEditorToolPalette

Plugins/Experimental/WidgetEditorToolPalette/Source/WidgetEditorToolPalette/WidgetEditorToolPalette.Build.cs, строка 7 · method

```
WidgetEditorToolPalette(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–66

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // ... add other public dependencies that you statically link with here ... } )
33 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "InputCore", "CoreUObject", "DeveloperSettings", "Engine", "EditorInteractiveToolsFramework", "EditorStyle", "EditorFramework", "GraphEditor", "ContentBrowser", "LevelEditor", "Projects", "InteractiveToolsFramework", "Slate", "SlateCore", "UMG", "UMGEditor", "ToolMenus", "UnrealEd", } )
59 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1662"></a>

## WorkspaceEditor

Plugins/Experimental/Workspace/Source/WorkspaceEditor/WorkspaceEditor.Build.cs, строка 7 · method

```
WorkspaceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "UnrealEd", })
16 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "SceneOutliner", })
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "AssetTools", "ApplicationCore", "SlateCore", "Slate", "InputCore", "PropertyEditor", "GraphEditor", "ToolWidgets", "ToolMenus", "AssetDefinition", "SourceControl", "KismetWidgets", "DesktopWidgets", "Settings", "EditorWidgets", "Json", "JsonUtilities", "AssetRegistry", "ContentBrowser", "SceneOutliner", "EditorInteractiveToolsFramework", "InteractiveToolsFramework", "EditorFramework", "AdvancedPreviewScene" } )
```

<a id="sym-1663"></a>

## XRCreative

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/XRCreative.Build.cs, строка 7 · method

```
XRCreative(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CommonUI", "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", "Engine", "EnhancedInput", "HeadMountedDisplay", "XRBase", "InputCore", "InteractiveToolsFramework", "LevelSequence", "ModelViewViewModel", "RenderCore", // TODO: Kill this? Only for FlushRenderingCommands "Slate", "SlateCore", "TypedElementFramework", "TypedElementRuntime", "UMG", } )
41 Если Target.bBuildEditor
43   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ConcertSyncClient", "ConcertSyncCore", "InputEditor", "LevelEditor", "MultiUserClient", "UnrealEd", "VREditor", })
```

<a id="sym-1664"></a>

## XRCreativeEditor

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/XRCreativeEditor.Build.cs, строка 7 · method

```
XRCreativeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", } )
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "OpenXRHMD", "OpenXRInput", "UnrealEd", "VREditor", "EnhancedInput", "HeadMountedDisplay", "InputCore", "InputEditor", "InteractiveToolsFramework", "LevelEditor", "RenderCore", "Slate", "SlateCore", "UMG", "XRCreative", } )
```

<a id="sym-1665"></a>

## Cascade

Plugins/FX/Cascade/Source/Cascade/Cascade.Build.cs, строка 7 · method

```
Cascade(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "DistCurveEditor", "UnrealEd", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AppFramework", "ContentBrowser", "Core", "CoreUObject", "InputCore", "Engine", "Slate", "SlateCore", "DistCurveEditor", "EditorFramework", "ApplicationCore", "UnrealEd", "ToolMenus", "RHI", "RenderCore", "PhysicsCore" } )
38 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "PropertyEditor" } )
```

<a id="sym-1666"></a>

## CascadeToNiagaraConverter

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/CascadeToNiagaraConverter.Build.cs, строка 7 · method

```
CascadeToNiagaraConverter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessageLog", } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "NiagaraCore", "Engine", "AssetRegistry", "Niagara", "NiagaraEditor", "CoreUObject", "Slate", "SlateCore", "PythonScriptPlugin", } )
34 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Sequencer", } )
```

<a id="sym-1667"></a>

## ExampleCustomDataInterface

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/ExampleCustomDataInterface.Build.cs, строка 7 · method

```
ExampleCustomDataInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new[] { "Core" })
18 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "CoreUObject", "Engine", "Slate", "SlateCore", "Projects", // Data interface dependencies "Niagara", "NiagaraCore", "VectorVM", "RenderCore", "RHI" })
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-1668"></a>

## Niagara

Plugins/FX/Niagara/Source/Niagara/Niagara.Build.cs, строка 8 · method

```
Niagara(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–68

```
10 Записывает в NumIncludedBytesPerUnityCPPOverride значение 491520
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AudioPlatformConfiguration", "Core", "ImageCore", "DeveloperSettings", "Engine", "Json", "JsonUtilities", "Landscape", "Projects", "Renderer", "SignalProcessing", "TimeManagement", "TraceLog", } )
32 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "IntelISPC", "MovieScene", "MovieSceneTracks", "NiagaraCore", "NiagaraShader", "NiagaraVertexFactories", "PhysicsCore", "RenderCore", "RHI", "SlateCore", "VectorVM", "GameplayTags" } )
50 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", "Shaders" })
56 Если Target.bBuildEditor == true
58   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TargetPlatform", "DerivedDataCache", "EditorFramework", "UnrealEd", "SlateCore", "Slate" })
```

<a id="sym-1669"></a>

## NiagaraAnimNotifies

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/NiagaraAnimNotifies.Build.cs, строка 7 · method

```
NiagaraAnimNotifies(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–10

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Niagara" })
```

<a id="sym-1670"></a>

## NiagaraBlueprintNodes

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/NiagaraBlueprintNodes.build.cs, строка 7 · method

```
NiagaraBlueprintNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "CoreUObject", "UnrealEd", "Engine", "NiagaraCore", "Niagara", "Kismet", "KismetCompiler", "BlueprintEditorLibrary", "StructUtilsEditor", "SlateCore", "Slate", "PropertyEditor", } )
```

<a id="sym-1671"></a>

## NiagaraCore

Plugins/FX/Niagara/Source/NiagaraCore/NiagaraCore.Build.cs, строка 7 · method

```
NiagaraCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "VectorVM", } )
24 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "RenderCore", } )
```

<a id="sym-1672"></a>

## NiagaraEditor

Plugins/FX/Niagara/Source/NiagaraEditor/NiagaraEditor.Build.cs, строка 8 · method

```
NiagaraEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–112

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RHI", "Core", "CoreUObject", "CurveEditor", "DerivedDataCache", "ApplicationCore", "InputCore", "RenderCore", "Json", "Slate", "SlateCore", "Kismet", "EditorStyle", "VectorVM", "MovieScene", "SequencerCore", "Sequencer", "TimeManagement", "PropertyEditor", "GraphEditor", "ShaderFormatVectorVM", "TargetPlatform", "DesktopPlatform", "MovieSceneTools", "MovieSceneTracks", "AdvancedPreviewScene", "Projects", "MainFrame", "MeshDescription", "StaticMeshDescription", "ToolMenus", "Renderer", "EditorWidgets", "Renderer", "DeveloperSettings", "PythonScriptPlugin", "ImageWrapper", "AssetDefinition", "ContentBrowser", "ContentBrowserData", "AssetTools", "LevelSequence", "SparseVolumeTexture", "PlacementMode", "EngineSettings", "EditorConfig", "MaterialEditor", "JsonUtilities", } )
63 Если Target.bBuildTargetDeveloperTools
65   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SessionServices", "SessionFrontend" } )
73 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessageLog", "Messaging", "LevelEditor", "WorkspaceMenuStructure" } )
82 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "NiagaraCore", "NiagaraShader", "Engine", "NiagaraCore", "Niagara", "EditorFramework", "UnrealEd", "AppFramework", "ToolWidgets", "Sequencer", "DataHierarchyEditor", "MediaAssets", "UserAssetTagsEditor", } )
100 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Engine", "Niagara" } )
107 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", } )
```

<a id="sym-1673"></a>

## NiagaraEditorWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/NiagaraEditorWidgets.Build.cs, строка 8 · method

```
NiagaraEditorWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–51

```
10 Вызывает PrivateIncludePaths.AddRange(new string[] { })
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "NiagaraCore", "Niagara", "NiagaraEditor", "NiagaraBlueprintNodes", "Engine", "Core", "CoreUObject", "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "GraphEditor", "EditorStyle", "PropertyEditor", "AppFramework", "Projects", "Sequencer", "EditorWidgets", "ApplicationCore", "CurveEditor", "DesktopPlatform", "ToolWidgets", "KismetWidgets", "ToolMenus", "DataHierarchyEditor", "UserAssetTagsEditor" })
43 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { })
46 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
49 Вызывает PublicIncludePathModuleNames.AddRange(new string[] { })
```

<a id="sym-1674"></a>

## NiagaraShader

Plugins/FX/Niagara/Source/NiagaraShader/NiagaraShader.Build.cs, строка 8 · method

```
NiagaraShader(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–57

```
10 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "../../Shaders/Shared"))
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Renderer", } )
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", "VectorVM", "RHI", "Projects", "NiagaraCore", "NiagaraVertexFactories", } )
32 Если Target.bBuildEditor == true
34   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TargetPlatform", })
39   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DerivedDataCache", })
45 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { })
49 Вызывает PrivateIncludePaths.AddRange(new string[] { })
52 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", "Niagara", })
```

<a id="sym-1675"></a>

## NiagaraVertexFactories

Plugins/FX/Niagara/Source/NiagaraVertexFactories/NiagaraVertexFactories.Build.cs, строка 7 · method

```
NiagaraVertexFactories(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "RenderCore", "Renderer", "RHI", } )
19 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "NiagaraCore", "Niagara", } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "VectorVM", } )
33 Вызывает PrivateIncludePaths.AddRange( new string[] { })
```

<a id="sym-1676"></a>

## NiagaraFluids

Plugins/FX/NiagaraFluids/Source/NiagaraFluids/NiagaraFluids.Build.cs, строка 7 · method

```
NiagaraFluids(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–12

```
9 Вызывает PublicDependencyModuleNames.Add("Core")
10 Вызывает PrivateDependencyModuleNames.Add("RenderCore")
11 Вызывает PrivateDependencyModuleNames.Add("Projects")
```

<a id="sym-1677"></a>

## NiagaraInsights

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/NiagaraInsights.build.cs, строка 7 · method

```
NiagaraInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "Slate", "TraceLog", "TraceAnalysis", "TraceServices", "TraceInsights", "TraceInsightsCore", "InputCore" })
```

<a id="sym-1678"></a>

## NiagaraMRQ

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/NiagaraMRQ.Build.cs, строка 7 · method

```
NiagaraMRQ(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new[] { "Core" })
13 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "CoreUObject", "Engine", "Slate", "SlateCore", "Projects", "MovieRenderPipelineCore", // Data interface dependencies "Niagara", "NiagaraCore", "VectorVM", "RenderCore", "RHI" } )
32 Если Target.bBuildEditor == true
34   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-1679"></a>

## NiagaraNanite

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/NiagaraNanite.Build.cs, строка 7 · method

```
NiagaraNanite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new[] { "Core" })
13 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "CoreUObject", "Engine", "Renderer", "Slate", "SlateCore", "Projects", // Data interface dependencies "Niagara", "NiagaraCore", "NiagaraNaniteShader", "VectorVM", "RenderCore", "RHI" } )
33 Если Target.bBuildEditor == true
35   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-1680"></a>

## NiagaraNaniteEditor

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/NiagaraNaniteEditor.Build.cs, строка 7 · method

```
NiagaraNaniteEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "RenderCore", "RHI", "EditorFramework", "UnrealEd", "AssetTools", "NiagaraNanite", "ToolMenus", "GraphEditor", "Niagara", "NiagaraEditor" } )
```

<a id="sym-1681"></a>

## NiagaraNaniteShader

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteShader/NiagaraNaniteShader.Build.cs, строка 8 · method

```
NiagaraNaniteShader(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Renderer", } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", "VectorVM", "RHI", "Projects", "NiagaraCore", } )
```

<a id="sym-1682"></a>

## NiagaraPreviewContent

Plugins/FX/NiagaraPreviewContent/Source/NiagaraPreviewContent/NiagaraPreviewContent.Build.cs, строка 7 · method

```
NiagaraPreviewContent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
46 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1683"></a>

## NiagaraSimCaching

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/NiagaraSimCaching.Build.cs, строка 7 · method

```
NiagaraSimCaching(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new[] { "Core", "CoreUObject", "Engine", "EngineSettings", "RenderCore", "RHI", "Niagara", "MovieScene", "MovieSceneTracks", "LevelSequence", })
24 Если Target.bBuildEditor
27   Вызывает PublicDependencyModuleNames.AddRange( new[] { "UnrealEd", "SlateCore", "Slate", "TakeRecorder" })
```

<a id="sym-1684"></a>

## NiagaraSimCachingEditor

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/NiagaraSimCachingEditor.Build.cs, строка 7 · method

```
NiagaraSimCachingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new[] { "Core", "CoreUObject", "Slate", "SlateCore", "InputCore", "Engine", "UnrealEd", "PropertyEditor", "ToolMenus", "Niagara", "NiagaraSimCaching", "LevelSequence", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "SequencerCore", "Sequencer", "TimeManagement", "EditorFramework", "TakesCore", "TakeRecorder", "TakeTrackRecorders", "CacheTrackRecorder", })
```

<a id="sym-1685"></a>

## NiagaraUIRenderer

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/NiagaraUIRenderer.Build.cs, строка 7 · method

```
NiagaraUIRenderer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Niagara", "NiagaraCore", "SlateCore", "Slate", "UMG", })
23 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "RenderCore", "RHI", })
```

<a id="sym-1686"></a>

## NiagaraUIRendererEditor

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRendererEditor/NiagaraUIRendererEditor.Build.cs, строка 7 · method

```
NiagaraUIRendererEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "NiagaraUIRenderer", })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "NiagaraEditor", "UnrealEd", "PropertyEditor", "SlateCore", "Slate", })
```

<a id="sym-1687"></a>

## Fab

Plugins/Fab/Source/Fab/Fab.Build.cs, строка 8 · method

```
Fab(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–89

```
10 Записывает в bRequiresPlatformSDK значение true
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Записывает в IWYUSupport значение IWYUSupport.None
14 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... // Path.Combine(ModuleDirectory, "ThirdParty") } )
22 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
37 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetTools", "BuildPatchServices", "ContentBrowser", "CoreUObject", "DesktopWidgets", "EditorScriptingUtilities", "EditorStyle", "EditorSubsystem", "Engine", "EOSSDK", "EOSShared", "FileUtilities", "Foliage", "GameProjectGeneration", "HTTP", "InputCore", "InterchangeCore", "InterchangeEngine", "InterchangePipelines", "Json", "JsonUtilities", "LevelEditor", "MainFrame", "PlacementMode", "Projects", "RenderCore", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "TypedElementFramework", "UMG", "UnrealEd", "WebBrowser", "InterchangeImport", "InterchangeNodes", "InterchangeFactoryNodes", "DeveloperSettings" // ... add private dependencies that you statically link with here ... } )
83 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1688"></a>

## FastBuildController

Plugins/FastBuildController/Source/FastbuildController.Build.cs, строка 7 · method

```
FastBuildController(ReadOnlyTargetRules TargetRules)
```

Границы Ctags · строки 7–24

```
10 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "RenderCore" })
18 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DistributedBuildInterface", "TargetPlatform" } )
```

<a id="sym-1689"></a>

## GameInputWindows

Plugins/GameInputWindows/Source/GameInputWindows/GameInputWindows.build.cs, строка 9 · method

```
GameInputWindows(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–24

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ApplicationCore", "Engine", "InputCore", "InputDevice", "CoreUObject", "DeveloperSettings", "GameInputBase", } )
```

<a id="sym-1690"></a>

## AlembicHairTranslatorModule

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/AlembicHairTranslatorModule.Build.cs, строка 7 · method

```
AlembicHairTranslatorModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Imath", "AlembicLib", "Core", "Engine", "HairStrandsCore", "HairStrandsEditor", "CoreUObject" })
```

<a id="sym-1691"></a>

## AlembicImporter

Plugins/Importers/AlembicImporter/Source/AlembicImporter/AlembicImporter.Build.cs, строка 7 · method

```
AlembicImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "MainFrame", "PropertyEditor", "AlembicLibrary", "GeometryCache", "RenderCore", "RHI" } )
```

<a id="sym-1692"></a>

## AlembicLibrary

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/AlembicLibrary.Build.cs, строка 7 · method

```
AlembicLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "UnrealEd", "GeometryCache", "Imath", "AlembicLib", "MeshUtilities", "MaterialUtilities", "PropertyEditor", "SlateCore", "Slate", "Eigen", "RenderCore", "RHI" } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "MeshDescription", "StaticMeshDescription", } )
38 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-1693"></a>

## GeometryCacheUSD

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/GeometryCacheUSD.build.cs, строка 7 · method

```
GeometryCacheUSD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GeometryCache", "GeometryCacheStreamer", "RenderCore", "RHI", "UnrealUSDWrapper", "USDUtilities" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "USDClasses", } )
29 Вызывает PrivateIncludePathModuleNames.Add("DerivedDataCache")
```

<a id="sym-1694"></a>

## USDClassesEditor

Plugins/Importers/USDImporter/Source/USDClassesEditor/USDClassesEditor.Build.cs, строка 10 · method

```
USDClassesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–33

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "Engine", "Slate", "SlateCore" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ContentBrowser", "InputCore", "UnrealEd", "USDClasses", } )
```

<a id="sym-1695"></a>

## USDExporter

Plugins/Importers/USDImporter/Source/USDExporter/USDExporter.Build.cs, строка 11 · method

```
USDExporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–65

```
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealUSDWrapper", "Foliage" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "AnalyticsBlueprintLibrary", "CinematicCamera", "Constraints", "ControlRig", // For detecting rigged skeletal animations when exporting level sequences to USD "EditorStyle", "GeometryCache", "InputCore", "JsonUtilities", "Landscape", "LevelSequence", "LevelSequenceEditor", // For LevelSequenceEditorSpawnRegister, which we need to use when exporting level sequences with spawnables "MaterialBaking", // So that we can use some of the export option properties "MaterialUtilities", "MeshDescription", "MeshUtilities", "MessageLog", "MovieScene", "MovieSceneTracks", "PropertyEditor", "PythonScriptPlugin", "RawMesh", "RenderCore", "RHI", "Sequencer", "Slate", "SlateCore", "StaticMeshDescription", "UniversalObjectLocator", "UnrealEd", "USDClasses", "USDStage", "USDStageImporter", // For USDOptionsWindow "USDUtilities", } )
64 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-1696"></a>

## USDSchemas

Plugins/Importers/USDImporter/Source/USDSchemas/USDSchemas.Build.cs, строка 11 · method

```
USDSchemas(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–86

```
13 Записывает в bUseRTTI значение true
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Boost", "CinematicCamera", "Core", "CoreUObject", "Engine", "GeometryCache", "GeometryCore", // for FitKDOP "HairStrandsCore", "InterchangeCore", "InterchangeEngine", "InterchangeFactoryNodes", "InterchangeNodes", "InterchangePipelines", "LiveLinkAnimationCore", "LiveLinkComponents", "LiveLinkInterface", "MeshDescription", "RenderCore", "RHI", // For FMaterialUpdateContext and the right way of updating material instance constants "Slate", "SlateCore", "StaticMeshDescription", "UnrealUSDWrapper", "USDClasses", } )
45 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "USDUtilities", // Public because we moved some headers here so that we can use them from Interchange } )
52 Если Target.bBuildEditor
54   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioEditor", // For USoundFactory, which we use for parsing UsdMediaSpatialAudio "BlueprintGraph", "GeometryCacheUSD", "HairStrandsEditor", "Kismet", "LiveLinkGraphNode", "MaterialEditor", "MeshUtilities", "PhysicsUtilities", // For generating UPhysicsAssets for SkeletalMeshes and ConvexDecompTool "PropertyEditor", "SparseVolumeTexture", "UnrealEd", } )
72   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) || Target.Platform == UnrealTargetPlatform.Mac
76     Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MaterialX" } )
85 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-1697"></a>

## USDStage

Plugins/Importers/USDImporter/Source/USDStage/USDStage.Build.cs, строка 11 · method

```
USDStage(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–76

```
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "USDSchemas" // Has to be a public dependency because the stage actor has an FUsdInfoCache member } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationCore", "CinematicCamera", "ControlRig", "Core", "CoreUObject", "Engine", "GeometryCache", "GeometryCacheTracks", "GeometryCacheUSD", "HairStrandsCore", "LevelSequence", "LiveLinkComponents", // For tracking edits to LiveLinkComponentController properties and writing to USD "LiveLinkInterface", "MeshDescription", "MovieScene", "MovieSceneTracks", "Niagara", // Needed by GroomComponent.h "RigVM", "Slate", "SlateCore", "StaticMeshDescription", "UniversalObjectLocator", "UnrealUSDWrapper", "USDClasses", "USDUtilities", } )
51 Если Target.bBuildEditor
53   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", // For setting up the Sequencer Dynamic Binding blueprint graphs "ControlRigDeveloper", "DeveloperToolSettings", "EditorStyle", // For the font style on the stage actor customization "InputCore", // For keyboard control on the widget in the stage actor customization "Kismet", // For setting up the Sequencer Dynamic Binding blueprint graphs "LevelSequenceEditor", "MovieSceneTools", "PropertyEditor", // For the stage actor's details customization "RigVMDeveloper", "SceneOutliner", // For drag and drop operations on the Universal Object Locator editor "Sequencer", "UniversalObjectLocatorEditor", "UnrealEd", "USDClassesEditor", } )
75 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-1698"></a>

## USDStageEditor

Plugins/Importers/USDImporter/Source/USDStageEditor/USDStageEditor.Build.cs, строка 11 · method

```
USDStageEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–44

```
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DesktopPlatform", "DesktopWidgets", "EditorFramework", "Engine", "InputCore", "LevelEditor", "LevelSequence", "LiveLinkEditor", // For SLiveLinkSubjectRepresentationPicker "LiveLinkInterface", // For the ULiveLinkAnimation/TransformRole classes "Projects", // So that we can use the IPluginManager, required for our custom style "SceneOutliner", "Slate", "SlateCore", "UnrealEd", "UnrealUSDWrapper", "USDClasses", "USDSchemas", "USDStage", "USDStageEditorViewModels", "USDStageImporter", "USDUtilities", "WorkspaceMenuStructure", } )
43 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-1699"></a>

## USDStageEditorViewModels

Plugins/Importers/USDImporter/Source/USDStageEditorViewModels/USDStageEditorViewModels.Build.cs, строка 11 · method

```
USDStageEditorViewModels(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–38

```
13 Записывает в bUseRTTI значение true
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DesktopWidgets", "EditorFramework", "Engine", "InputCore", "LevelEditor", "Slate", "SlateCore", "UnrealEd", "UnrealUSDWrapper", "USDClasses", "USDStage", "USDStageImporter", "USDUtilities", "WorkspaceMenuStructure", } )
37 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-1700"></a>

## USDStageImporter

Plugins/Importers/USDImporter/Source/USDStageImporter/USDStageImporter.Build.cs, строка 11 · method

```
USDStageImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–50

```
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "EditorFramework", "EditorStyle", // For the font style on the stage actor customization "Engine", "GeometryCache", "InputCore", "JsonUtilities", "LevelSequence", "MainFrame", "MessageLog", "MovieScene", "PropertyEditor", // For the import options's details customization "RenderCore", // So that we can release resources of reimported meshes "Slate", "SlateCore", "UnrealEd", "UnrealUSDWrapper", "USDClasses", "USDSchemas", "USDStage", "USDUtilities", } )
42 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "HairStrandsCore", } )
49 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-1701"></a>

## USDTests

Plugins/Importers/USDImporter/Source/USDTests/USDTests.Build.cs, строка 11 · method

```
USDTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–39

```
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealUSDWrapper", "USDClasses", "USDSchemas", "USDStage", "USDUtilities", } )
27 Если Target.bBuildEditor
29   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "UnrealEd", } )
38 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-1702"></a>

## USDImporterMDL

Plugins/Importers/USDImporterMDL/Source/USDImporterMDL/USDImporterMDL.Build.cs, строка 11 · method

```
USDImporterMDL(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–46

```
13 Записывает в bUseRTTI значение true
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "MDLImporter", // Always add the dependency so we don't have to #ifdef our code that uses the MDLImporter includes directly "RHI", // Because the MDL shader translator uses GMaxRHIShaderPlatform "UnrealUSDWrapper", // Needed to link with USD and its dependencies, like Python "USDClasses", // To register the render context "USDSchemas", // Because the MDL schema translator actually derives the MDL schema translator "USDUtilities", // To register the new schema translator } )
34 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
36 Если Target.bBuildEditor
39   Объявляет — string ExpectedMDLSDKPath = Path.GetFullPath(Path.Combine(EngineDirectory, "Restricted/NotForLicensees/Source/ThirdParty/Enterprise/mdl-sdk-349500.8766a/include"));
40   Если Directory.Exists(ExpectedMDLSDKPath)
43     Вызывает PrivateDefinitions.Add("USE_MDLSDK")
```

<a id="sym-1703"></a>

## USDMultiUser

Plugins/Importers/USDMultiUser/Source/USDMultiUser/USDMultiUser.Build.cs, строка 7 · method

```
USDMultiUser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ConcertSyncClient", "ConcertSyncCore", "Engine", "UnrealUSDWrapper", "USDClasses", "USDStage", "USDUtilities", } )
```

<a id="sym-1704"></a>

## InterchangeAssets

Plugins/Interchange/Assets/Source/Assets/InterchangeAssets.Build.cs, строка 7 · method

```
InterchangeAssets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "RenderCore" } )
```

<a id="sym-1705"></a>

## InterchangeEditor

Plugins/Interchange/Editor/Source/InterchangeEditor/InterchangeEditor.Build.cs, строка 9 · method

```
InterchangeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–45

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AssetTools", "ContentBrowser", "EditorSubsystem", "InterchangeCommonParser", "InterchangeCore", "InterchangeEngine", "InterchangeFactoryNodes", "InterchangeFbxParser", "InterchangeImport", "InterchangeNodes", "InterchangePipelines", "LevelEditor", "MessageLog", "Slate", "SlateCore", "InputCore", // Translator settings customizations "Slate", // Translator settings customizations "ToolMenus", } )
```

<a id="sym-1706"></a>

## InterchangeEditorPipelines

Plugins/Interchange/Editor/Source/Pipelines/InterchangeEditorPipelines.Build.cs, строка 7 · method

```
InterchangeEditorPipelines(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InterchangeCore", "InterchangeEngine" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AssetTools", "EngineAssetDefinitions", "InputCore", "InterchangePipelines", "InterchangeNodes", "MainFrame", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolWidgets", "UnrealEd" } )
```

<a id="sym-1707"></a>

## InterchangeEditorUtilities

Plugins/Interchange/Editor/Source/Utilities/InterchangeEditorUtilities.Build.cs, строка 7 · method

```
InterchangeEditorUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InterchangeCore", "InterchangeEngine" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-1708"></a>

## InterchangeChaosClothAssetImport

Plugins/Interchange/Extensions/ChaosClothAsset/Source/Import/InterchangeChaosClothAssetImport.Build.cs, строка 9 · method

```
InterchangeChaosClothAssetImport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–44

```
11 Записывает в ShortName значение "IntCCA"
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Chaos", "ChaosClothAsset", "ChaosClothAssetDataflowNodes", "ChaosClothAssetEngine", "DataflowEngine", "InterchangeAnalytics", "InterchangeCore", "InterchangeEngine", "InterchangeFactoryNodes", "InterchangeImport", "InterchangeNodes", "MeshDescription", "StaticMeshDescription", } )
43 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(GetModuleDirectory("ChaosClothAssetDataflowNodes"), "Internal"))
```

<a id="sym-1709"></a>

## InterchangeOpenUSDEditor

Plugins/Interchange/Extensions/OpenUSD/Source/Editor/InterchangeOpenUSDEditor.build.cs, строка 9 · method

```
InterchangeOpenUSDEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", // For EKeys "InterchangeEditor", "InterchangeEngine", // For UInterchangeManager::GetInterchangeManager "InterchangeOpenUSDImport", "Slate", "SlateCore", "UnrealEd", // For FScopedTransaction "UnrealUSDWrapper", // UnrealIdentifiers in the USD translator settings customization "USDClasses" // For USDProjectSettings and render context } )
```

<a id="sym-1710"></a>

## InterchangeOpenUSDImport

Plugins/Interchange/Extensions/OpenUSD/Source/Import/InterchangeOpenUSDImport.build.cs, строка 9 · method

```
InterchangeOpenUSDImport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–55

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InterchangeCommon", "InterchangeCommonParser", // For FAnimationPayloadData "InterchangeCore", // For UInterchangeBaseNode, base translator "InterchangeImport", // For the translator settings, pipeline interface, etc. "UnrealUSDWrapper", "USDUtilities" } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DynamicMesh", // For FMeshMapMaker "GeometryCore", // For FDynamicMesh3 "HairStrandsCore", "InterchangeEngine", // For UInterchangeManager::GetInterchangeManager "InterchangeFactoryNodes", "InterchangeNodes", // For UInterchangeShaderGraphNode "InterchangePipelines", "MeshConversion", // For FMeshDescriptionToDynamicMesh "MeshDescription", "StaticMeshDescription", // FStaticMeshOperations "TextureUtilitiesCommon", // For UDIM functions "USDClasses" } )
44 Если Target.Type == TargetType.Editor
46   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InterchangeOpenVDBImport", "MaterialX", "ModelingComponents", // For FTexture2DBuilder } )
```

<a id="sym-1711"></a>

## InterchangeOpenUSDChaosClothAssetImport

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/InterchangeOpenUSDChaosClothAssetImport.build.cs, строка 9 · method

```
InterchangeOpenUSDChaosClothAssetImport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–47

```
11 Записывает в ShortName значение "IUSDCA"
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Chaos", "ChaosClothAsset", "ChaosClothAssetDataflowNodes", "ChaosClothAssetEngine", "InterchangeChaosClothAssetImport", "InterchangeCore", "InterchangeEngine", "InterchangeFactoryNodes", "InterchangeNodes", "InterchangeOpenUSDImport", "InterchangePipelines", "MeshDescription", "StaticMeshDescription", "UnrealUSDWrapper", "USDClasses", "USDUtilities", } )
46 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(GetModuleDirectory("ChaosClothAssetDataflowNodes"), "Internal"))
```

<a id="sym-1712"></a>

## InterchangeOpenVDBImport

Plugins/Interchange/Extensions/OpenVDB/Source/Import/InterchangeOpenVDBImport.Build.cs, строка 9 · method

```
InterchangeOpenVDBImport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–30

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InterchangeCore", // For UInterchangeBaseNode, base translator "InterchangeImport", // For the translator settings, pipeline interface, etc. "InterchangeNodes", // For the actual volume nodes "InterchangeEngine", // For UInterchangeManager::GetInterchangeManager "SparseVolumeTexture", // For the legacy OpenVDB importer reference, that actually uses the OpenVDB SDK } )
```

<a id="sym-1713"></a>

## InterchangeAnalytics

Plugins/Interchange/Runtime/Source/Analytics/InterchangeAnalytics.Build.cs, строка 7 · method

```
InterchangeAnalytics(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InterchangeCore", "InterchangeCommon", "InterchangeEngine", "InterchangeFactoryNodes", "InterchangeNodes", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GeometryCache", "HairStrandsCore", "LevelSequence", } )
```

<a id="sym-1714"></a>

## InterchangeCommon

Plugins/Interchange/Runtime/Source/Common/InterchangeCommon.Build.cs, строка 7 · method

```
InterchangeCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
17 Вызывает PublicIncludePathModuleNames.Add("MaterialX")
```

<a id="sym-1715"></a>

## InterchangeDispatcher

Plugins/Interchange/Runtime/Source/Dispatcher/InterchangeDispatcher.Build.cs, строка 9 · method

```
InterchangeDispatcher(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Sockets", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", } )
```

<a id="sym-1716"></a>

## InterchangeExport

Plugins/Interchange/Runtime/Source/Export/InterchangeExport.Build.cs, строка 7 · method

```
InterchangeExport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InterchangeCore", "InterchangeEngine" } )
```

<a id="sym-1717"></a>

## InterchangeFactoryNodes

Plugins/Interchange/Runtime/Source/FactoryNodes/InterchangeFactoryNodes.Build.cs, строка 7 · method

```
InterchangeFactoryNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "Engine", "InterchangeCommon", "InterchangeCore", "InterchangeEngine", "InterchangeNodes", "TextureUtilitiesCommon", "VariantManagerContent", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "HairStrandsCore", "GeometryCache", "LevelSequence", } )
```

<a id="sym-1718"></a>

## InterchangeImport

Plugins/Interchange/Runtime/Source/Import/InterchangeImport.Build.cs, строка 7 · method

```
InterchangeImport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–80

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ClothingSystemRuntimeCommon", "Core", "CoreUObject", "Engine", "HairStrandsCore", "InterchangeCore", "InterchangeCommon", "InterchangeDispatcher", "InterchangeEngine", "InterchangeFactoryNodes", "InterchangeNodes", "LevelSequence", "MeshDescription", "MovieScene", "MovieSceneTracks", "StaticMeshDescription", "SkeletalMeshDescription", } )
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AudioMixer", "CinematicCamera", "ClothingSystemRuntimeCommon", "GeometryCache", "GLTFCore", "IESFile", "ImageCore", "ImageWrapper", "InterchangeCommonParser", "InterchangeMessages", "Json", "RenderCore", "RHI", "TextureUtilitiesCommon", "VariantManagerContent", } )
53 Если Target.bBuildEditor
55   Записывает в bEnableExceptions значение true
56   Записывает в bDisableAutoRTFMInstrumentation значение true
60   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MaterialX" } )
67   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BSPUtils", "HairStrandsEditor", "InterchangeFbxParser", "MaterialEditor", "SkeletalMeshUtilitiesCommon", "UnrealEd", "VariantManager", } )
```

<a id="sym-1719"></a>

## InterchangeMessages

Plugins/Interchange/Runtime/Source/Messages/InterchangeMessages.Build.cs, строка 7 · method

```
InterchangeMessages(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InterchangeCore", } )
18 Если Target.bCompileAgainstEngine
20   Вызывает PublicDependencyModuleNames.Add("Engine")
```

<a id="sym-1720"></a>

## InterchangeNodes

Plugins/Interchange/Runtime/Source/Nodes/InterchangeNodes.Build.cs, строка 7 · method

```
InterchangeNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InterchangeCore", } )
```

<a id="sym-1721"></a>

## InterchangeCommonParser

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/InterchangeCommonParser.Build.cs, строка 9 · method

```
InterchangeCommonParser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–30

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InterchangeCore", "InterchangeNodes", } )
21 Если Target.bCompileAgainstEngine
23   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Json", } )
```

<a id="sym-1722"></a>

## InterchangeFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/InterchangeFbxParser.Build.cs, строка 9 · method

```
InterchangeFbxParser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–84

```
12 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
14 Если Target.Type != TargetType.Editor && Target.Type != TargetType.Program
16   Выбрасывает исключение — throw new BuildException("InterchangeFbxParser module can be build only on editor or program target.");
19 Если Target.Platform != UnrealTargetPlatform.Win64 && Target.Platform != UnrealTargetPlatform.Linux && Target.Platform != UnrealTargetPlatform.Mac
23   Выбрасывает исключение — throw new BuildException("InterchangeFbxParser module do not support target platform {0}.", Target.Platform.ToString());
26 Записывает в bEnableExceptions значение true
28 Записывает в bDisableAutoRTFMInstrumentation значение true
30 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InterchangeCore", } )
39 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "ImageCore", "ImageWrapper", "InterchangeCommonParser", "InterchangeMessages", "InterchangeNodes", "MeshDescription", "SkeletalMeshDescription", "StaticMeshDescription", } )
54 Если Target.bCompileAgainstEngine
56   Вызывает PrivateDefinitions.Add("WITH_MESH_DESCRIPTION_BUILDER")
58   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "InterchangeEngine", "MeshConversion", } )
66   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "InterchangeImport", } )
74 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FBX")
77 Объявляет — string UfbxDir = Path.GetFullPath(Path.Combine(ModuleDirectory, "..", "ThirdParty", "uFBX", "0.21.2"));
78 Вызывает PublicSystemIncludePaths.Add(UfbxDir)
79 Вызывает PublicDebugVisualizerPaths.Add(Path.Combine(UfbxDir, "misc", "ufbx.natvis"))
82 Вызывает PrivateDefinitions.Add("_UCRT_LEGACY_INFINITY")
```

<a id="sym-1723"></a>

## GLTFCore

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/GLTFCore.Build.cs, строка 9 · method

```
GLTFCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
11 Вызывает PublicDependencyModuleNames.AddAll( "Core", "CoreUObject" )
16 Вызывает PrivateDependencyModuleNames.AddAll( "Draco", "Engine", "MeshDescription", "StaticMeshDescription", "Json", "RenderCore", "HTTP", "InterchangeCore" )
```

<a id="sym-1724"></a>

## InterchangePipelines

Plugins/Interchange/Runtime/Source/Pipelines/InterchangePipelines.Build.cs, строка 7 · method

```
InterchangePipelines(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InterchangeCore", "InterchangeCommon", "InterchangeEngine", "InterchangeFactoryNodes", "InterchangeNodes", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CinematicCamera", "DeveloperSettings", "Foliage", "GeometryCache", "GLTFCore", "HairStrandsCore", "ImageCore", "InputCore", "InterchangeImport", "LevelSequence", "Slate", "SlateCore", "VariantManagerContent", } )
43 Если Target.Type == TargetType.Editor
45   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MainFrame", "PhysicsUtilities", "TextureUtilitiesCommon", "UnrealEd", } )
56 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-1725"></a>

## Draco

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/Draco.Build.cs, строка 8 · method

```
Draco(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–79

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string DracoLibsDir = Path.Combine(ModuleDirectory, "lib");
13 Объявляет — string DracoIncDir = Path.Combine(ModuleDirectory, "include");
15 Если Target.Platform == UnrealTargetPlatform.Win64
17   Объявляет — string Win64DracoLibsDir = Path.Combine(DracoLibsDir, "Win64");
18   Если Target.Architecture == UnrealArch.Arm64
20     Записывает в Win64DracoLibsDir значение Path.Combine(Win64DracoLibsDir, "Arm64")
23   Вызывает PublicSystemIncludePaths.Add(DracoIncDir)
24   Вызывает PublicSystemLibraryPaths.Add(Win64DracoLibsDir)
26   Перебор — foreach (string DracoLib in Directory.EnumerateFiles(Win64DracoLibsDir, "*.lib", SearchOption.TopDirectoryOnly))
28     Вызывает PublicAdditionalLibraries.Add(DracoLib)
31   Вызывает PublicDefinitions.Add("USE_DRACO_LIBRARY=1")
33 Иначе
33   Если Target.Platform == UnrealTargetPlatform.Linux
35     Объявляет — string MacOSDracoLibsDir = Path.Combine(DracoLibsDir, "Linux");
37     Вызывает PublicSystemIncludePaths.Add(DracoIncDir)
38     Вызывает PublicSystemLibraryPaths.Add(MacOSDracoLibsDir)
40     Перебор — foreach (string DracoLib in Directory.EnumerateFiles(MacOSDracoLibsDir, "*.a", SearchOption.AllDirectories))
42       Вызывает PublicAdditionalLibraries.Add(DracoLib)
45     Вызывает PublicDefinitions.Add("USE_DRACO_LIBRARY=1")
47   Иначе
47     Если Target.Platform == UnrealTargetPlatform.Mac
49       Объявляет — string MacOSDracoLibsDir = Path.Combine(DracoLibsDir, "MacOS");
51       Вызывает PublicSystemIncludePaths.Add(DracoIncDir)
52       Вызывает PublicSystemLibraryPaths.Add(MacOSDracoLibsDir)
54       Перебор — foreach (string DracoLib in Directory.EnumerateFiles(MacOSDracoLibsDir, "*.a", SearchOption.AllDirectories))
56         Вызывает PublicAdditionalLibraries.Add(DracoLib)
59       Вызывает PublicDefinitions.Add("USE_DRACO_LIBRARY=1")
61     Иначе
61       Если Target.Platform == UnrealTargetPlatform.IOS
63         Объявляет — string iOSDracoLibsDir = Path.Combine(DracoLibsDir, "iOS");
65         Вызывает PublicSystemIncludePaths.Add(DracoIncDir)
66         Вызывает PublicSystemLibraryPaths.Add(iOSDracoLibsDir)
68         Перебор — foreach (string DracoLib in Directory.EnumerateFiles(iOSDracoLibsDir, "*.a", SearchOption.AllDirectories))
70           Вызывает PublicAdditionalLibraries.Add(DracoLib)
73         Вызывает PublicDefinitions.Add("USE_DRACO_LIBRARY=1")
76       Иначе
77         Вызывает PublicDefinitions.Add("USE_DRACO_LIBRARY=0")
```

<a id="sym-1726"></a>

## IoStoreInsights

Plugins/IoStoreInsights/Source/IoStoreInsights/IoStoreInsights.Build.cs, строка 7 · method

```
IoStoreInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SlateCore", "Slate", "InputCore", "TraceAnalysis", "TraceServices", "TraceInsights", "TraceInsightsCore", })
```

<a id="sym-1727"></a>

## JsonBlueprintGraph

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/JsonBlueprintGraph.Build.cs, строка 7 · method

```
JsonBlueprintGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "BlueprintGraph", "Core", "CoreUObject", "Engine", "GraphEditor", "InputCore", "Json", "JsonBlueprintUtilities", "Kismet", "KismetCompiler", "KismetWidgets", "Slate", "SlateCore", } )
32 Если Target.bBuildEditor == true
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "Projects", "PropertyEditor", "UnrealEd", } )
```

<a id="sym-1728"></a>

## JsonBlueprintUtilities

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/JsonBlueprintUtilities.Build.cs, строка 7 · method

```
JsonBlueprintUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", "JsonUtilities" })
```

<a id="sym-1729"></a>

## LightWeightInstancesEditor

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/LightWeightInstancesEditor.Build.cs, строка 7 · method

```
LightWeightInstancesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
45 Если Target.Type == TargetType.Editor
47   Вызывает PrivateDependencyModuleNames.Add("DataLayerEditor")
52 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-1730"></a>

## MassInsightsAnalysis

Plugins/MassInsights/Source/MassInsightsAnalysis/MassInsightsAnalysis.Build.cs, строка 7 · method

```
MassInsightsAnalysis(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "MassDeveloper", "TraceLog", "TraceAnalysis", "TraceServices", })
```

<a id="sym-1731"></a>

## MassInsightsUI

Plugins/MassInsights/Source/MassInsightsUI/MassInsightsUI.Build.cs, строка 7 · method

```
MassInsightsUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "Slate", "InputCore", "TraceInsights", "TraceInsightsCore", "TraceServices", "MassDeveloper", "MassInsightsAnalysis", })
```

<a id="sym-1732"></a>

## APVDecoderElectra

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/APVDecoderElectra.Build.cs, строка 9 · method

```
APVDecoderElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "ElectraBase", "ElectraSamples", "ElectraCodecFactory", "ElectraDecoders", "MP4Utilities" })
22 Если Target.Platform == UnrealTargetPlatform.Win64
24   Вызывает PrivateDependencyModuleNames.Add("UEOpenAPV")
```

<a id="sym-1733"></a>

## AV1DecoderElectra

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/AV1DecoderElectra.Build.cs, строка 9 · method

```
AV1DecoderElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–37

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ElectraBase", "ElectraSamples", "ElectraCodecFactory", "ElectraDecoders", "LibDav1d" })
21 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
23   Вызывает PublicDependencyModuleNames.Add("DirectX")
24   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
26   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.WindowsPlatform.Architecture != UnrealArch.Arm64
28     Вызывает PublicAdditionalLibraries.AddRange(new string[] { Path.Combine(Target.WindowsPlatform.DirectXLibDir, "dxerr.lib"), })
33 Иначе
33   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Unix)
```

<a id="sym-1734"></a>

## AjaCore

Plugins/Media/AjaMedia/Source/Aja/AjaCore.Build.cs, строка 8 · method

```
AjaCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–59

```
10 Объявляет — string EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
11 Объявляет — string AjaPluginDirectory = Path.Combine(EngineDir, "Plugins", "Media", "AjaMedia");
12 Объявляет — string AjaThirdPartyPath = Path.Combine(AjaPluginDirectory, "Source", "ThirdParty", "AjaLib");
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GPUTextureTransfer", "RenderCore" })
22 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(AjaThirdPartyPath, "ntv2lib-deploy", "includes"), Path.Combine(AjaThirdPartyPath, "ntv2lib-deploy", "includes", "ajantv2", "includes"), Path.Combine(AjaThirdPartyPath, "ntv2lib-deploy", "includes", "ajantv2", "src", "win") })
30 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RHI" })
36 Записывает в bDisableStaticAnalysis значение true
38 Если Target.Platform == UnrealTargetPlatform.Win64
40   Объявляет — string LibName = "libajantv2.lib";
42   Если Target.Configuration == UnrealTargetConfiguration.Debug
48   Объявляет — string LibPath = Path.Combine(AjaThirdPartyPath, "ntv2lib-deploy", "lib", Target.Architecture.WindowsLibDir, LibName);
49   Вызывает PublicAdditionalLibraries.Add(LibPath)
50   Вызывает PublicSystemLibraries.Add("shlwapi.lib")
51   Вызывает PublicSystemLibraries.Add("wbemuuid.lib")
52   Вызывает PublicDefinitions.Add("AJAMEDIA_DLL_PLATFORM=1")
55 Иначе
56   Вызывает PublicDefinitions.Add("AJAMEDIA_DLL_PLATFORM=0")
57   Вызывает System.Console.WriteLine("AJA not supported on this platform")
```

<a id="sym-1735"></a>

## AjaMedia

Plugins/Media/AjaMedia/Source/AjaMedia/AjaMedia.Build.cs, строка 11 · method

```
AjaMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–45

```
13 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
15 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AjaCore", "Core", "CoreUObject", "Engine", "MediaIOCore", "MediaUtils", "OpenColorIO", "Projects", "TimeManagement", "RenderCore", "RHI", "SlateCore" })
36 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
41 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MediaAssets", })
```

<a id="sym-1736"></a>

## AjaMediaEditor

Plugins/Media/AjaMedia/Source/AjaMediaEditor/AjaMediaEditor.Build.cs, строка 7 · method

```
AjaMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AjaMedia", "AjaMediaOutput", "AssetDefinition", "Core", "CoreUObject", "EditorFramework", "Engine", "MediaAssets", "MediaIOCore", "MediaIOEditor", "MediaPlayerEditor", "Projects", "PropertyEditor", "Settings", "Slate", "SlateCore", "TimeManagement", "UnrealEd" })
31 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools" })
```

<a id="sym-1737"></a>

## AjaMediaFactory

Plugins/Media/AjaMedia/Source/AjaMediaFactory/AjaMediaFactory.Build.cs, строка 7 · method

```
AjaMediaFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaAssets", "Projects", })
20 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", "AjaMedia", })
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
32 Если Target.Platform == UnrealTargetPlatform.Win64
34   Вызывает DynamicallyLoadedModuleNames.Add("AjaMedia")
```

<a id="sym-1738"></a>

## AjaMediaOutput

Plugins/Media/AjaMedia/Source/AjaMediaOutput/AjaMediaOutput.Build.cs, строка 9 · method

```
AjaMediaOutput(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–45

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AjaMedia", "MediaIOCore", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AjaCore", "Core", "CoreUObject", "Engine", "GPUTextureTransfer", "MovieSceneCapture", "RenderCore", "RHI", "Slate", "SlateCore", "TimeManagement" } )
34 Если Target.bBuildEditor == true
36   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "MainFrame", "UnrealEd" } )
```

<a id="sym-1739"></a>

## AndroidCamera

Plugins/Media/AndroidCamera/Source/AndroidCamera/AndroidCamera.Build.cs, строка 10 · method

```
AndroidCamera(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–34

```
12 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AndroidCameraFactory", "Core", "Engine", "Launch", "MediaUtils", "RenderCore", })
27 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
32 Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
33 Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "AndroidCamera_UPL.xml"))
```

<a id="sym-1740"></a>

## AndroidCameraEditor

Plugins/Media/AndroidCamera/Source/AndroidCameraEditor/AndroidCameraEditor.Build.cs, строка 7 · method

```
AndroidCameraEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "MediaAssets", "UnrealEd", })
```

<a id="sym-1741"></a>

## AndroidCameraFactory

Plugins/Media/AndroidCamera/Source/AndroidCameraFactory/AndroidCameraFactory.Build.cs, строка 7 · method

```
AndroidCameraFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaAssets", })
19 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AndroidCamera", "Media", })
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
31 Если Target.Platform == UnrealTargetPlatform.Android
33   Вызывает DynamicallyLoadedModuleNames.Add("AndroidCamera")
```

<a id="sym-1742"></a>

## AndroidMedia

Plugins/Media/AndroidMedia/Source/AndroidMedia/AndroidMedia.Build.cs, строка 7 · method

```
AndroidMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AndroidMediaFactory", "Core", "Engine", "MediaUtils", "RenderCore", })
23 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
```

<a id="sym-1743"></a>

## AndroidMediaEditor

Plugins/Media/AndroidMedia/Source/AndroidMediaEditor/AndroidMediaEditor.Build.cs, строка 7 · method

```
AndroidMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MediaAssets", "UnrealEd", })
```

<a id="sym-1744"></a>

## AndroidMediaFactory

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/AndroidMediaFactory.Build.cs, строка 7 · method

```
AndroidMediaFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaAssets", })
19 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AndroidMedia", "Media", })
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
31 Если Target.Platform == UnrealTargetPlatform.Android
33   Вызывает DynamicallyLoadedModuleNames.Add("AndroidMedia")
```

<a id="sym-1745"></a>

## AppleProResDecoderElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/AppleProResDecoderElectra.Build.cs, строка 9 · method

```
AppleProResDecoderElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–52

```
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "ElectraBase", "ElectraSamples", "ElectraCodecFactory", "ElectraDecoders", "MP4Utilities" })
24 Если Target.Platform == UnrealTargetPlatform.Win64
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ProResLib", })
31   Вызывает PublicDependencyModuleNames.Add("DirectX")
32   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
34   Если Target.WindowsPlatform.Architecture != UnrealArch.Arm64
36     Вызывает PublicAdditionalLibraries.AddRange(new string[] { Path.Combine(Target.WindowsPlatform.DirectXLibDir, "dxerr.lib"), })
41 Иначе
41   Если Target.Platform == UnrealTargetPlatform.Mac
43     Вызывает PublicFrameworks.AddRange( new string[] { "CoreMedia", "CoreVideo", "AVFoundation", "VideoToolbox", "QuartzCore" })
```

<a id="sym-1746"></a>

## AppleProResMedia

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/AppleProResMedia.Build.cs, строка 7 · method

```
AppleProResMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ProResLib", "ProResToolbox", "WmfMediaFactory", "ImageWriteQueue", "MovieRenderPipelineCore", "OpenColorIO", "SlateCore", })
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieSceneCapture", "Projects", "WmfMediaFactory" } )
34 Если Target.Platform == UnrealTargetPlatform.Win64
36   Вызывает PublicDependencyModuleNames.Add("WmfMedia")
37   Вызывает PrivateDependencyModuleNames.Add("WmfMedia")
39   Вызывает PublicDelayLoadDLLs.Add("mf.dll")
40   Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
41   Вызывает PublicDelayLoadDLLs.Add("mfplay.dll")
42   Вызывает PublicDelayLoadDLLs.Add("shlwapi.dll")
44   Вызывает PublicSystemLibraries.Add("mf.lib")
45   Вызывает PublicSystemLibraries.Add("mfplat.lib")
46   Вызывает PublicSystemLibraries.Add("mfuuid.lib")
47   Вызывает PublicSystemLibraries.Add("shlwapi.lib")
48   Вызывает PublicSystemLibraries.Add("d3d11.lib")
50 Иначе
50   Если Target.Platform == UnrealTargetPlatform.Mac
52     Вызывает PublicFrameworks.Add("VideoToolbox")
```

<a id="sym-1747"></a>

## ProResToolbox

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/ProResToolbox.Build.cs, строка 8 · method

```
ProResToolbox(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–25

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
13 Вызывает PublicSystemIncludePaths.Add(IncPath)
15 Если Target.Platform == UnrealTargetPlatform.Win64
17   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib");
18   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "ProResToolbox.lib"))
20   Объявляет — string LibraryName = "ProResToolbox";
21   Вызывает PublicDelayLoadDLLs.Add(LibraryName + ".dll")
23   Вызывает RuntimeDependencies.Add("$(PluginDir)/Binaries/ThirdParty/Win64/ProResToolbox.dll")
```

<a id="sym-1748"></a>

## AudioCaptureTimecodeProvider

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/AudioCaptureTimecodeProvider.Build.cs, строка 7 · method

```
AudioCaptureTimecodeProvider(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioCapture", "AudioCaptureCore", "Core", "CoreUObject", "Engine", "LinearTimecode", "TimeManagement" } )
```

<a id="sym-1749"></a>

## AvfMedia

Plugins/Media/AvfMedia/Source/AvfMedia/AvfMedia.Build.cs, строка 7 · method

```
AvfMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в bRequiresPlatformSDK значение true
10 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvfMediaFactory", "Core", "Engine", "ApplicationCore", "MediaUtils", "RenderCore", "RHI", "MetalRHI" })
27 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
29 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
34 Вызывает PublicFrameworks.AddRange( new string[] { "CoreMedia", "CoreVideo", "AVFoundation", "AudioToolbox", "MediaToolbox", "QuartzCore" })
```

<a id="sym-1750"></a>

## AvfMediaCapture

Plugins/Media/AvfMedia/Source/AvfMediaCapture/AvfMediaCapture.Build.cs, строка 7 · method

```
AvfMediaCapture(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "ApplicationCore", "MediaUtils", "RenderCore", "RHI", "MetalRHI", "AvfMedia" })
28 Если Target.bBuildEditor
30   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd", "CoreUObject" })
36 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
38 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
44 Вызывает PublicFrameworks.AddRange( new string[] { "CoreMedia", "CoreVideo", "AVFoundation", "AudioToolbox", "MediaToolbox", "QuartzCore" })
```

<a id="sym-1751"></a>

## AvfMediaEditor

Plugins/Media/AvfMedia/Source/AvfMediaEditor/AvfMediaEditor.Build.cs, строка 7 · method

```
AvfMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MediaAssets", "UnrealEd", })
```

<a id="sym-1752"></a>

## AvfMediaFactory

Plugins/Media/AvfMedia/Source/AvfMediaFactory/AvfMediaFactory.Build.cs, строка 7 · method

```
AvfMediaFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaAssets", })
19 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AvfMedia", "Media", })
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
31 Если Target.Type == TargetType.Editor
33   Вызывает DynamicallyLoadedModuleNames.Add("Settings")
34   Вызывает PrivateIncludePathModuleNames.Add("Settings")
37 Если (Target.Platform == UnrealTargetPlatform.IOS) || (Target.Platform == UnrealTargetPlatform.Mac)
40   Вызывает DynamicallyLoadedModuleNames.Add("AvfMedia")
```

<a id="sym-1753"></a>

## AvidDNxHDDecoderElectra

Plugins/Media/AvidDNxHDDecoderElectra/Source/AvidDNxHDDecoderElectra.Build.cs, строка 9 · method

```
AvidDNxHDDecoderElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–41

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "ElectraBase", "ElectraSamples", "ElectraCodecFactory", "ElectraDecoders" })
21 Если Target.Platform == UnrealTargetPlatform.Win64
23   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DNxHR", //"DNxUncompressed", } )
31   Вызывает PublicDependencyModuleNames.Add("DirectX")
32   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
34   Если Target.WindowsPlatform.Architecture != UnrealArch.Arm64
36     Вызывает PublicAdditionalLibraries.AddRange(new string[] { Path.Combine(Target.WindowsPlatform.DirectXLibDir, "dxerr.lib"), })
```

<a id="sym-1754"></a>

## AvidDNxMedia

Plugins/Media/AvidDNxMedia/Source/Source/AvidDNxMedia.Build.cs, строка 7 · method

```
AvidDNxMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieSceneCapture", "Projects", "MovieRenderPipelineCore", "SlateCore", "OpenColorIO", } )
23 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DNxHR", "DNxMXF", "DNxUncompressed" } )
```

<a id="sym-1755"></a>

## BinkMediaPlayer

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/BinkMediaPlayer.Build.cs, строка 10 · method

```
BinkMediaPlayer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–47

```
12 Вызывает PublicDependencyModuleNames.Add("Core")
13 Вызывает PublicDependencyModuleNames.Add("CoreUObject")
14 Вызывает PublicDependencyModuleNames.Add("Engine")
15 Вызывает PublicDependencyModuleNames.Add("InputCore")
16 Вызывает PublicDependencyModuleNames.Add("MoviePlayer")
17 Вызывает PublicDependencyModuleNames.Add("Projects")
19 Вызывает PrivateDependencyModuleNames.Add("RenderCore")
20 Вызывает PrivateDependencyModuleNames.Add("RHI")
21 Вызывает PrivateDependencyModuleNames.Add("Renderer")
22 Вызывает PrivateDependencyModuleNames.Add("Slate")
23 Вызывает PrivateDependencyModuleNames.Add("SlateCore")
25 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "BinkMediaPlayerSDK")
27 Если Target.bBuildEditor == true
29   Вызывает PublicDependencyModuleNames.Add("Slate")
30   Вызывает PublicDependencyModuleNames.Add("SlateCore")
31   Вызывает PublicDependencyModuleNames.Add("DesktopWidgets")
32   Вызывает PublicDefinitions.Add("BINKPLUGIN_UE4_EDITOR=1")
33   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "PropertyEditor", "DesktopPlatform", "SourceControl", "EditorStyle", "UnrealEd" })
36 Иначе
37   Вызывает PublicDefinitions.Add("BINKPLUGIN_UE4_EDITOR=0")
42 Если Target.Platform == UnrealTargetPlatform.Android
44   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
45   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "BinkMediaPlayer_APL.xml"))
```

<a id="sym-1756"></a>

## BinkMediaPlayerEditor

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/BinkMediaPlayerEditor.Build.cs, строка 10 · method

```
BinkMediaPlayerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–60

```
12 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", "MainFrame", "WorkspaceMenuStructure" } )
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ContentBrowser", "Core", "CoreUObject", "Engine", "InputCore", "PropertyEditor", "RenderCore", "RHI", "Slate", "SlateCore", "TextureEditor", "UnrealEd", "DesktopPlatform", "BinkMediaPlayer", } )
33 Вызывает PublicDefinitions.Add("BUILDING_FOR_UNREAL_ONLY=1")
34 Вызывает PublicDefinitions.Add("__RADNOEXPORTS__=1")
35 Вызывает PublicDefinitions.Add("__RADINSTATICLIB__=1")
36 Вызывает PublicDependencyModuleNames.Add("BinkMediaPlayer")
38 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "UnrealEd", "WorkspaceMenuStructure", } )
46 Если Target.bBuildEditor
48   Вызывает PublicDefinitions.Add("BINKPLUGIN_UE4_EDITOR=1")
51 Иначе
52   Вызывает PublicDefinitions.Add("BINKPLUGIN_UE4_EDITOR=0")
55 Если Target.Platform == UnrealTargetPlatform.Mac
57   Вызывает PublicDependencyModuleNames.Add("MetalRHI")
58   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
```

<a id="sym-1757"></a>

## BinkMediaPlayerSDK

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/BinkMediaPlayerSDK.Build.cs, строка 19 · method

```
BinkMediaPlayerSDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 19–109

```
21 Записывает в Type значение ModuleType.External
23 Вызывает PublicDependencyModuleNames.Add("Core")
24 Вызывает PublicDependencyModuleNames.Add("CoreUObject")
25 Вызывает PublicDependencyModuleNames.Add("Engine")
26 Вызывает PublicDependencyModuleNames.Add("InputCore")
27 Вызывает PublicDependencyModuleNames.Add("RenderCore")
28 Вызывает PublicDependencyModuleNames.Add("RHI")
29 Вызывает PublicDependencyModuleNames.Add("MoviePlayer")
31 Вызывает PublicDependencyModuleNames.Add("Projects")
33 Записывает в PrivatePCHHeaderFile значение "Private/BinkMediaPlayerPCH.h"
35 Если Target.bBuildEditor == true
37   Вызывает PublicDependencyModuleNames.Add("Slate")
38   Вызывает PublicDependencyModuleNames.Add("SlateCore")
39   Вызывает PublicDependencyModuleNames.Add("DesktopWidgets")
40   Вызывает PublicDefinitions.Add("BINKPLUGIN_UE4_EDITOR=1")
41   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "PropertyEditor", "DesktopPlatform", "SourceControl", "EditorStyle", "UnrealEd" })
44 Иначе
45   Вызывает PublicDefinitions.Add("BINKPLUGIN_UE4_EDITOR=0")
48 Вызывает PublicDefinitions.Add("BUILDING_FOR_UNREAL_ONLY=1")
49 Вызывает PublicDefinitions.Add("__RADNOEXPORTS__=1")
50 Вызывает PublicDefinitions.Add("__RADINSTATICLIB__=1")
53 Объявляет — string Lib = LibName;
54 Объявляет — string Platform = Target.Platform.ToString();
56 Если Lib == null
58   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Microsoft)
60     Если Target.Architecture == UnrealArch.Arm64
62       Записывает в Lib значение "BinkUnrealWinArm64.lib"
65     Иначе
66       Записывает в Lib значение "BinkUnreal" + Platform + ".lib"
69   Иначе
69     Если Target.Platform == UnrealTargetPlatform.Mac
71       Записывает в Lib значение "BinkUnreal" + Platform + ".a"
72       Вызывает PublicDependencyModuleNames.Add("MetalRHI")
73       Вызывает PublicFrameworks.Add("AudioToolbox")
75     Иначе
75       Если Target.Platform == UnrealTargetPlatform.IOS
77         Записывает в Lib значение "libBinkUnreal" + Platform + ".a"
78         Вызывает PublicDependencyModuleNames.Add("MetalRHI")
80       Иначе
80         Если Target.Platform == UnrealTargetPlatform.TVOS || Target.Platform == UnrealTargetPlatform.VisionOS
82           Записывает в Lib значение null
83           Вызывает PublicDependencyModuleNames.Add("MetalRHI")
85         Иначе
85           Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
87             Записывает в Lib значение "BinkUnreal" + Platform + ".a"
88             Вызывает PublicDependencyModuleNames.Add("MetalRHI")
90           Иначе
90             Если Target.Platform == UnrealTargetPlatform.Android
92               Вызывает PublicDependencyModuleNames.Add("Launch")
93               Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "android", "armv7", "libBinkUnrealAndroid.a"))
94               Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "android", "arm64", "libBinkUnrealAndroid.a"))
95               Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "android", "x86", "libBinkUnrealAndroid.a"))
96               Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "android", "x64", "libBinkUnrealAndroid.a"))
99             Иначе
100               Записывает в Lib значение "BinkUnreal" + Platform + ".a"
104 Если Lib != null
106   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, Lib))
108 Вызывает PublicSystemIncludePaths.Add(IncDirectory)
```

<a id="sym-1758"></a>

## BlackmagicCore

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/BlackmagicCore.build.cs, строка 7 · method

```
BlackmagicCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlackmagicSDK", "MediaIOCore", "GPUTextureTransfer" })
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RHI", "Engine" })
25 Записывает в bDisableStaticAnalysis значение true
```

<a id="sym-1759"></a>

## BlackmagicMedia

Plugins/Media/BlackmagicMedia/Source/BlackmagicMedia/BlackmagicMedia.Build.cs, строка 11 · method

```
BlackmagicMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–46

```
13 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Записывает в IWYUSupport значение IWYUSupport.None
16 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MediaAssets", "MediaIOCore", "RHI", "TimeManagement", "RenderCore" })
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlackmagicCore", "Engine", "MediaUtils", "OpenColorIO", "Projects", "SlateCore" })
42 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
```

<a id="sym-1760"></a>

## BlackmagicMediaEditor

Plugins/Media/BlackmagicMedia/Source/BlackmagicMediaEditor/BlackmagicMediaEditor.Build.cs, строка 7 · method

```
BlackmagicMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "MediaIOCore", "UnrealEd" })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "BlackmagicMedia", "BlackmagicMediaOutput", "Engine", "MediaAssets", "MediaIOEditor", "MediaPlayerEditor", "Projects", "SlateCore", })
31 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", })
```

<a id="sym-1761"></a>

## BlackmagicMediaFactory

Plugins/Media/BlackmagicMedia/Source/BlackmagicMediaFactory/BlackmagicMediaFactory.Build.cs, строка 7 · method

```
BlackmagicMediaFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaAssets", "Projects", })
20 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", "BlackmagicMedia", })
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
32 Если Target.Platform == UnrealTargetPlatform.Win64
34   Вызывает DynamicallyLoadedModuleNames.Add("BlackmagicMedia")
```

<a id="sym-1762"></a>

## BlackmagicMediaOutput

Plugins/Media/BlackmagicMedia/Source/BlackmagicMediaOutput/BlackmagicMediaOutput.Build.cs, строка 9 · method

```
BlackmagicMediaOutput(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–30

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "BlackmagicMedia", "MediaIOCore", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlackmagicCore", "Core", "CoreUObject", "Engine", "GPUTextureTransfer", "RenderCore", "RHI", "Slate" } )
```

<a id="sym-1763"></a>

## BlackmagicSDK

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/BlackmagicSDK.build.cs, строка 8 · method

```
BlackmagicSDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string LibraryName = "libBlackmagicLib";
13 Объявляет — string ThirdPartyPath = Path.Combine(ModuleDirectory, "../../../Binaries/ThirdParty");
15 Если Target.Platform == UnrealTargetPlatform.Win64
17   Объявляет — string LibPath = Path.Combine(ThirdPartyPath, "Win64");
18   Объявляет — string ArchPath = (Target.Architecture == UnrealArch.Arm64) ? "arm64" : "";
19   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, ArchPath, LibraryName + ".lib"))
21   Объявляет — string IncludeDir = Path.Combine(ModuleDirectory, "..", "Build", "Include");
22   Вызывает PublicSystemIncludePaths.Add(IncludeDir)
24 Иначе
24   Если Target.Platform == UnrealTargetPlatform.Linux
26     Объявляет — string LibPath = Path.Combine(ThirdPartyPath, "Linux");
28     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, LibraryName + ".so"))
29     Вызывает RuntimeDependencies.Add(Path.Combine(LibPath, LibraryName + ".so"))
30     Вызывает PrivateRuntimeLibraryPaths.Add(LibPath)
33     Объявляет — string IncludeDir = Path.Combine(ModuleDirectory, "Include", "Linux");
34     Вызывает PublicSystemIncludePaths.Add(IncludeDir)
```

<a id="sym-1764"></a>

## D3D12VideoDecodersElectra

Plugins/Media/D3D12VideoDecodersElectra/Source/D3D12VideoDecodersElectra.Build.cs, строка 22 · method

```
D3D12VideoDecodersElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 22–37

```
24 Вызывает PublicDefinitions.Add("ELECTRA_DECODERS_D3D12VIDEO_DISABLED_ON_PLATFORM=" + (bIsDefaultDisabledOnPlatform ? "1" : "0"))
25 Вызывает PublicDefinitions.Add("ELECTRA_DECODERS_D3D12VIDEO_IGNORED_ON_PLATFORM=" + (bIsDefaultIgnoredOnPlatform ? "1" : "0"))
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RHI", "ElectraBase", "ElectraSamples", "ElectraCodecFactory", "ElectraDecoders" })
36 Вызывает PrivateIncludePathModuleNames.Add("D3D12RHI")
```

<a id="sym-1765"></a>

## ElectraCDM

Plugins/Media/ElectraCDM/Source/ElectraCDM/ElectraCDM.Build.cs, строка 7 · method

```
ElectraCDM(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Записывает в IWYUSupport значение IWYUSupport.None
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Json" })
```

<a id="sym-1766"></a>

## ElectraCodecFactory

Plugins/Media/ElectraCodecs/Source/ElectraCodecFactory/ElectraCodecFactory.Build.cs, строка 7 · method

```
ElectraCodecFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в bLegalToDistributeObjectCode значение true
11 Объявляет — bool bSupportedPlatform = IsSupportedPlatform(Target);
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ElectraDecoders", "ElectraBase" })
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
24 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
26   Вызывает PublicDefinitions.Add("_CRT_SECURE_NO_WARNINGS")
29 Если bSupportedPlatform
```

<a id="sym-1767"></a>

## IsSupportedPlatform

Plugins/Media/ElectraCodecs/Source/ElectraCodecFactory/ElectraCodecFactory.Build.cs, строка 35 · method

```
IsSupportedPlatform(ReadOnlyTargetRules Target)
```

AST · строки 35–43

```
37 Возвращает Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Android) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) || Target.IsInPlatformGroup(UnrealPlatformGroup.Apple) || false
```

<a id="sym-1768"></a>

## ElectraDecoders

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/ElectraDecoders.Build.cs, строка 21 · method

```
ElectraDecoders(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 21–127

```
26 Записывает в bLegalToDistributeObjectCode значение true
28 Записывает в bRequiresPlatformSDK значение true
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RHI", "Media", "MediaUtils", "ElectraSamples", "ElectraBase", "MP4Utilities", "MP4Boxes", // Common codecs "dr_libs" // MPEG audio layer 3 })
43 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "ElectraCodecFactory" })
51 Вызывает PublicDefinitions.Add("ELECTRA_DECODERS_HAVE_PLATFORM_DEFAULTS=" + (bPlatformHasDefaultDecoders ? "1" : "0"))
53 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
55   Вызывает PrivateDependencyModuleNames.Add("SignalProcessing")
57   Вызывает PublicDependencyModuleNames.Add("DirectX")
59   Вызывает PrivateDependencyModuleNames.AddAll("D3D11RHI", "D3D12RHI")
60   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12")
63   Вызывает PrivateDefinitions.Add("_CRT_SECURE_NO_WARNINGS=1")
65   Вызывает PrivateDefinitions.Add("ELECTRA_DECODERS_ENABLE_DX=1")
68   Если WinSupportsDX11()
70     Вызывает PrivateDefinitions.Add("ELECTRA_DECODERS_HAVE_DX11")
73   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.WindowsPlatform.Architecture != UnrealArch.Arm64
75     Вызывает PublicAdditionalLibraries.AddRange(new string[] { Path.Combine(Target.WindowsPlatform.DirectXLibDir, "dxerr.lib"), })
80   Вызывает PublicSystemLibraries.AddRange(new string[] { "strmiids.lib", "legacy_stdio_definitions.lib", "Dxva2.lib", })
87   Вызывает PublicSystemLibraries.Add("mfplat.lib")
88   Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
89   Вызывает PublicSystemLibraries.Add("mfuuid.lib")
91   Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Windows")
92   Вызывает PublicIncludePaths.Add("$(ModuleDir)/Private/Windows")
94 Иначе
94   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Android)
96     Вызывает PrivateIncludePaths.Add("ElectraDecoders/Private/Android")
97     Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Android")
99     Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
100     Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "ElectraDecoders_UPL.xml"))
102   Иначе
102     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
104       Вызывает PrivateDefinitions.Add("ELECTRA_DECODERS_ENABLE_LINUX=1")
105       Вызывает PrivateIncludePaths.Add("ElectraDecoders/Private/Linux")
106       Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Linux")
108       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libav")
110     Иначе
110       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
112         Вызывает PublicFrameworks.AddRange( new string[] { "CoreMedia", "CoreVideo", "AVFoundation", "AudioToolbox", "VideoToolbox", "QuartzCore" })
122         Вызывает PrivateIncludePathModuleNames.Add("MetalRHI")
124         Вызывает PrivateDefinitions.Add("ELECTRA_DECODERS_ENABLE_APPLE=1")
125         Вызывает PrivateIncludePaths.Add("ElectraDecoders/Private/Apple")
```

<a id="sym-1769"></a>

## WinSupportsDX11

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/ElectraDecoders.Build.cs, строка 129 · method

```
WinSupportsDX11()
```

AST · строки 129–132

```
131 Возвращает true
```

<a id="sym-1770"></a>

## ElectraPlayerFactory

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/ElectraPlayerFactory.Build.cs, строка 7 · method

```
ElectraPlayerFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в bLegalToDistributeObjectCode значение true
11 Объявляет — bool bSupportedPlatform = IsSupportedPlatform(Target);
13 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaAssets", })
23 Вызывает PrivateIncludePathModuleNames.Add("Media")
25 Если bSupportedPlatform
27   Вызывает PrivateDependencyModuleNames.Add("ElectraBase")
28   Вызывает PrivateIncludePathModuleNames.Add("ElectraPlayerPlugin")
29   Вызывает PublicDefinitions.Add("UE_PLATFORM_ELECTRAPLAYER=1")
32 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
38 Если Target.Type == TargetType.Editor
40   Вызывает DynamicallyLoadedModuleNames.Add("Settings")
41   Вызывает PrivateIncludePathModuleNames.Add("Settings")
44 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
46   Вызывает PublicDefinitions.Add("_CRT_SECURE_NO_WARNINGS")
49 Если bSupportedPlatform
51   Вызывает DynamicallyLoadedModuleNames.Add("ElectraPlayerPlugin")
```

<a id="sym-1771"></a>

## IsSupportedPlatform

Plugins/Media/ElectraPlayer/Source/ElectraPlayerFactory/ElectraPlayerFactory.Build.cs, строка 55 · method

```
IsSupportedPlatform(ReadOnlyTargetRules Target)
```

AST · строки 55–62

```
57 Возвращает Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Apple) || Target.IsInPlatformGroup(UnrealPlatformGroup.Android) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
```

<a id="sym-1772"></a>

## ElectraPlayerPlugin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPlugin/ElectraPlayerPlugin.Build.cs, строка 9 · method

```
ElectraPlayerPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Записывает в bLegalToDistributeObjectCode значение true
13 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RHI", "ElectraPlayerRuntime" })
25 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
30 Если Target.bCompileAgainstEngine
32   Вызывает PrivateDependencyModuleNames.Add("Engine")
```

<a id="sym-1773"></a>

## ElectraPlayerPluginHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPluginHandler/ElectraPlayerPluginHandler.Build.cs, строка 10 · method

```
ElectraPlayerPluginHandler(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–29

```
12 Если DoesPlatformSupportElectra(Target) && Target.Type != TargetType.Server
14   Вызывает PublicDefinitions.Add("HAVE_ELECTRA=1")
15   Вызывает PublicDependencyModuleNames.Add("ElectraPlayerRuntime")
16   Вызывает PublicDependencyModuleNames.Add("ElectraPlayerPlugin")
19 Иначе
20   Вызывает PublicDefinitions.Add("HAVE_ELECTRA=0")
23 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
```

<a id="sym-1774"></a>

## DoesPlatformSupportElectra

Plugins/Media/ElectraPlayer/Source/ElectraPlayerPluginHandler/ElectraPlayerPluginHandler.Build.cs, строка 31 · method

```
DoesPlatformSupportElectra(ReadOnlyTargetRules InTarget)
```

AST · строки 31–38

```
33 Возвращает InTarget.Platform == UnrealTargetPlatform.Win64 || InTarget.Platform == UnrealTargetPlatform.IOS || InTarget.Platform == UnrealTargetPlatform.Mac || InTarget.Platform == UnrealTargetPlatform.Linux || InTarget.Platform == UnrealTargetPlatform.Android
```

<a id="sym-1775"></a>

## ElectraPlayerRuntime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/ElectraPlayerRuntime.Build.cs, строка 10 · method

```
ElectraPlayerRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–111

```
15 Записывает в bLegalToDistributeObjectCode значение true
16 Записывает в IWYUSupport значение IWYUSupport.None
18 Записывает в bRequiresPlatformSDK значение true
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RHI", "RenderCore", "Json", "MediaUtils", "Media", "ElectraBase", "ElectraSamples", "ElectraCodecFactory", "ElectraDecoders", "ElectraHTTPStream", "ElectraCDM", "ElectraSubtitles", "MP4Utilities", "MP4Boxes", "XmlParser", "SoundTouchZ", "HTTP" })
41 Если Target.bCompileAgainstEngine
44   Вызывает PrivateDependencyModuleNames.Add("Engine")
47 Вызывает PrivateIncludePaths.AddRange( new string[] { "ElectraPlayerRuntime/Private/Runtime", })
55 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
57   Вызывает PublicDependencyModuleNames.Add("DirectX")
59   Вызывает PrivateDefinitions.Add("_CRT_SECURE_NO_WARNINGS=1")
61   Вызывает PrivateDependencyModuleNames.AddAll("D3D11RHI", "D3D12RHI")
62   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12")
64   Вызывает PrivateDefinitions.Add("ELECTRA_HAVE_DX11")
66   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.WindowsPlatform.Architecture != UnrealArch.Arm64
68     Вызывает PublicAdditionalLibraries.AddRange(new string[] { Path.Combine(Target.WindowsPlatform.DirectXLibDir, "dxerr.lib"), })
73   Вызывает PublicSystemLibraries.AddRange(new string[] { "strmiids.lib", "legacy_stdio_definitions.lib", "Dxva2.lib", })
80   Вызывает PublicSystemLibraries.Add("mfplat.lib")
81   Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
82   Вызывает PublicSystemLibraries.Add("mfuuid.lib")
84   Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Windows")
86 Иначе
86   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
88     Вызывает PrivateDependencyModuleNames.Add("MetalRHI")
89     Вызывает PublicFrameworks.AddRange( new string[] { "CoreMedia", "CoreVideo", "AVFoundation", "AudioToolbox", "VideoToolbox", "QuartzCore" })
99     Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Apple")
101   Иначе
101     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
103       Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Android")
105     Иначе
105       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
107         Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Linux")
109         Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libav")
```

<a id="sym-1776"></a>

## ElectraProtron

Plugins/Media/ElectraPlayer/Source/ElectraProtron/ElectraProtron.Build.cs, строка 7 · method

```
ElectraProtron(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ElectraProtronFactory", "Core", "Engine", "MediaUtils", "RenderCore", "RHI", "ElectraBase", "ElectraDecoders", "ElectraSamples", "MP4Utilities", "MP4Boxes" })
31 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
36 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
38   Вызывает PrivateDependencyModuleNames.Add("D3D12RHI")
39   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
```

<a id="sym-1777"></a>

## ElectraProtronFactory

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/ElectraProtronFactory.Build.cs, строка 7 · method

```
ElectraProtronFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в bLegalToDistributeObjectCode значение true
11 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", "ElectraProtron" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaAssets", })
22 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", "ElectraProtron" })
28 Вызывает PrivateDependencyModuleNames.Add("ElectraBase")
30 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
36 Если Target.Type == TargetType.Editor
38   Вызывает DynamicallyLoadedModuleNames.Add("Settings")
39   Вызывает PrivateIncludePathModuleNames.Add("Settings")
42 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
44   Вызывает PublicDefinitions.Add("_CRT_SECURE_NO_WARNINGS")
```

<a id="sym-1778"></a>

## ElectraSubtitles

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/ElectraSubtitles.Build.cs, строка 7 · method

```
ElectraSubtitles(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ElectraBase", "Expat" })
17 Вызывает PrivateDefinitions.Add("XML_STATIC=1")
```

<a id="sym-1779"></a>

## ElectraBase

Plugins/Media/ElectraUtil/Source/ElectraBase/ElectraBase.Build.cs, строка 7 · method

```
ElectraBase(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Записывает в IWYUSupport значение IWYUSupport.KeepAsIsForNow
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine" })
```

<a id="sym-1780"></a>

## ElectraHTTPStream

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/ElectraHTTPStream.Build.cs, строка 7 · method

```
ElectraHTTPStream(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ElectraBase", "HTTP" })
```

<a id="sym-1781"></a>

## ElectraSamples

Plugins/Media/ElectraUtil/Source/ElectraSamples/ElectraSamples.Build.cs, строка 10 · method

```
ElectraSamples(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–85

```
12 Записывает в bRequiresPlatformSDK значение true
13 Записывает в bLegalToDistributeObjectCode значение true
15 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MediaUtils", "RenderCore", "RHI", "ElectraBase", })
30 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
35 Если Target.bCompileAgainstEngine
37   Вызывает PrivateDependencyModuleNames.Add("Engine")
40 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
42   Вызывает PublicDependencyModuleNames.Add("DirectX")
44   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX9")
46   Если Target.WindowsPlatform.Architecture != UnrealArch.Arm64
48     Вызывает PublicAdditionalLibraries.AddRange(new string[] { Path.Combine(Target.WindowsPlatform.DirectXLibDir, "dxerr.lib"), })
53   Вызывает PrivateDependencyModuleNames.AddAll("D3D11RHI", "D3D12RHI")
54   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12")
56   Вызывает PrivateDefinitions.Add("ELECTRA_SUPPORT_PREWIN8")
57   Вызывает PrivateDefinitions.Add("ELECTRA_HAVE_DX11")
59   Вызывает PublicSystemLibraries.AddRange(new string[] { "strmiids.lib", "legacy_stdio_definitions.lib", "Dxva2.lib", })
65   Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Windows")
67 Иначе
67   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
69     Вызывает PrivateDependencyModuleNames.Add("MetalRHI")
70     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
71     Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Apple")
73   Иначе
73     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
75       Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Android")
76       Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
77       Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "ElectraSamples_UPL.xml"))
78       Вызывает PrivateDependencyModuleNames.Add("VulkanRHI")
79       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
81     Иначе
81       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
83         Вызывает PublicIncludePaths.Add("$(ModuleDir)/Public/Linux")
```

<a id="sym-1782"></a>

## FlacDecoderElectra

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/FlacDecoderElectra.Build.cs, строка 7 · method

```
FlacDecoderElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ElectraBase", "ElectraCodecFactory", "ElectraDecoders", "MP4Utilities", "libFLAC" })
```

<a id="sym-1783"></a>

## HAPDecoderElectra

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/HAPDecoderElectra.Build.cs, строка 9 · method

```
HAPDecoderElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–42

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "ElectraBase", "ElectraSamples", "ElectraCodecFactory", "ElectraDecoders" })
21 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac
23   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "HAPLib", "SnappyLib", })
29   Если Target.Platform == UnrealTargetPlatform.Win64
31     Вызывает PublicDependencyModuleNames.Add("DirectX")
32     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
34     Если Target.WindowsPlatform.Architecture != UnrealArch.Arm64
36       Вызывает PublicAdditionalLibraries.AddRange(new string[] { Path.Combine(Target.WindowsPlatform.DirectXLibDir, "dxerr.lib"), })
```

<a id="sym-1784"></a>

## HAPMedia

Plugins/Media/HAPMedia/Source/HAPMedia/HAPMedia.Build.cs, строка 7 · method

```
HAPMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "WmfMediaFactory", "WmfMedia", })
17 Если Target.Platform == UnrealTargetPlatform.Win64
19   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "HAPLib", "SnappyLib", })
25   Вызывает PublicDelayLoadDLLs.Add("mf.dll")
26   Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
27   Вызывает PublicDelayLoadDLLs.Add("mfplay.dll")
28   Вызывает PublicDelayLoadDLLs.Add("shlwapi.dll")
30   Вызывает PublicSystemLibraries.Add("mf.lib")
31   Вызывает PublicSystemLibraries.Add("mfplat.lib")
32   Вызывает PublicSystemLibraries.Add("mfuuid.lib")
33   Вызывает PublicSystemLibraries.Add("shlwapi.lib")
34   Вызывает PublicSystemLibraries.Add("d3d11.lib")
```

<a id="sym-1785"></a>

## EncoderAMF

Plugins/Media/HardwareEncoders/Source/EncoderAMF/EncoderAMF.Build.cs, строка 9 · method

```
EncoderAMF(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–41

```
12 Записывает в bLegacyPublicIncludePaths значение false
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
19 Вызывает PublicIncludePaths.AddRange(new string[] { // ... add public include paths required here ... })
23 Вызывает PrivateIncludePaths.AddRange(new string[] { // ... add other private include paths required here ... })
27 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "AVEncoder", "VulkanRHI", "Amf", "RenderCore", "Core", "RHI" })
37 Объявляет — string EngineSourceDirectory = Path.GetFullPath(Target.RelativeEnginePath);
38 Вызывает PrivateIncludePaths.Add(Path.Combine(EngineSourceDirectory, "Source/Runtime/AVEncoder/Private"))
40 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
```

<a id="sym-1786"></a>

## EncoderNVENC

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/EncoderNVENC.Build.cs, строка 9 · method

```
EncoderNVENC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–38

```
12 Записывает в bLegacyPublicIncludePaths значение false
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "AVEncoder", "VulkanRHI", "nvEncode", "CUDA" })
23 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core", "RHI" })
29 Объявляет — string EngineSourceDirectory = Path.GetFullPath(Target.RelativeEnginePath);
31 Вызывает PrivateIncludePaths.Add(Path.Combine(EngineSourceDirectory, "Source/Runtime/AVEncoder/Private"))
33 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
34 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
36   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
```

<a id="sym-1787"></a>

## ExrReaderGpu

Plugins/Media/ImgMedia/Source/ExrReaderGpu/ExrReaderGpu.Build.cs, строка 7 · method

```
ExrReaderGpu(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в bEnableExceptions значение true
10 Записывает в bDisableAutoRTFMInstrumentation значение true
11 Записывает в bUseRTTI значение true
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RenderCore", "Projects", })
21 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
23   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Imath")
24   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOpenExr")
25   Вызывает PrivateDependencyModuleNames.Add("OpenExrWrapper")
```

<a id="sym-1788"></a>

## ImgMedia

Plugins/Media/ImgMedia/Source/ImgMedia/ImgMedia.Build.cs, строка 7 · method

```
ImgMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ImageCore", "ImgMediaEngine", "ImgMediaFactory", "MediaUtils", "MovieScene", "RenderCore", "Renderer", "RHI", "Slate", "SlateCore", "TmvMedia" })
32 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
37 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MediaAssets", "TimeManagement", })
43 Объявляет — bool bLinuxEnabled = Target.Platform == UnrealTargetPlatform.Linux && Target.Architecture == UnrealArch.X64;
45 Если (Target.Platform == UnrealTargetPlatform.Mac) || Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || bLinuxEnabled
49   Вызывает PrivateDependencyModuleNames.Add("OpenExrWrapper")
50   Вызывает PrivateDependencyModuleNames.Add("ExrReaderGpu")
54 Если Target.bBuildEditor == true
56   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-1789"></a>

## ImgMediaEditor

Plugins/Media/ImgMedia/Source/ImgMediaEditor/ImgMediaEditor.Build.cs, строка 7 · method

```
ImgMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "ContentBrowser", "Core", "CoreUObject", "DesktopWidgets", "EditorFramework", "ImageCore", "ImageWrapper", "ImgMedia", "InputCore", "MediaAssets", "MediaPlayerEditor", "MediaUtils", "RenderCore", "Slate", "SlateCore", "TmvMedia", "ToolMenus", "UnrealEd", "WorkspaceMenuStructure", })
33 Вызывает PrivateIncludePaths.AddRange( new string[] { //"ImgMedia/Private", })
39 Если Target.bCompileAgainstEngine
41   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", })
47 Объявляет — bool bLinuxEnabled = Target.Platform == UnrealTargetPlatform.Linux && Target.Architecture == UnrealArch.X64;
50 Если (Target.Platform == UnrealTargetPlatform.Mac) || Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || bLinuxEnabled
54   Вызывает PrivateDependencyModuleNames.Add("OpenExrWrapper")
55   Вызывает PublicDefinitions.Add("IMGMEDIAEDITOR_EXR_SUPPORTED_PLATFORM=1")
58 Иначе
59   Вызывает PublicDefinitions.Add("IMGMEDIAEDITOR_EXR_SUPPORTED_PLATFORM=0")
```

<a id="sym-1790"></a>

## ImgMediaEngine

Plugins/Media/ImgMedia/Source/ImgMediaEngine/ImgMediaEngine.Build.cs, строка 7 · method

```
ImgMediaEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MediaAssets", })
15 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
20 Если Target.bCompileAgainstEngine
22   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", })
30 Если Target.bBuildEditor
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", })
```

<a id="sym-1791"></a>

## ImgMediaFactory

Plugins/Media/ImgMedia/Source/ImgMediaFactory/ImgMediaFactory.Build.cs, строка 7 · method

```
ImgMediaFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", "ImgMedia", "TmvMedia" })
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TimeManagement", })
28 Если Target.Type == TargetRules.TargetType.Editor
30   Вызывает DynamicallyLoadedModuleNames.Add("Settings")
31   Вызывает PrivateIncludePathModuleNames.Add("Settings")
34 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
36   Вызывает DynamicallyLoadedModuleNames.Add("ImgMedia")
37   Вызывает DynamicallyLoadedModuleNames.Add("TmvMedia")
```

<a id="sym-1792"></a>

## OpenExrWrapper

Plugins/Media/ImgMedia/Source/OpenExrWrapper/OpenExrWrapper.Build.cs, строка 7 · method

```
OpenExrWrapper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в bEnableExceptions значение true
10 Записывает в bDisableAutoRTFMInstrumentation значение true
11 Записывает в bUseRTTI значение true
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TimeManagement", "TmvMedia", })
21 Объявляет — bool bLinuxEnabled = Target.Platform == UnrealTargetPlatform.Linux && Target.Architecture == UnrealArch.X64;
23 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || (Target.Platform == UnrealTargetPlatform.Mac) || bLinuxEnabled
27   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Imath")
28   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOpenExr")
29   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
32 Иначе
33   Вызывает System.Console.WriteLine("OpenExrWrapper does not supported this platform")
```

<a id="sym-1793"></a>

## LinearTimecode

Plugins/Media/LinearTimecode/Source/LinearTimecode/LinearTimecode.Build.cs, строка 7 · method

```
LinearTimecode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Media", "MediaUtils", "MediaAssets", "TimeManagement", } )
```

<a id="sym-1794"></a>

## MJPEGDecoderElectra

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/MJPEGDecoderElectra.Build.cs, строка 9 · method

```
MJPEGDecoderElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–21

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "Projects", "ElectraBase", "ElectraSamples", "ElectraCodecFactory", "ElectraDecoders" })
```

<a id="sym-1795"></a>

## MP4Boxes

Plugins/Media/MP4Utilities/Source/MP4Boxes/MP4Boxes.Build.cs, строка 10 · method

```
MP4Boxes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–16

```
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "MP4Utilities" })
```

<a id="sym-1796"></a>

## MP4Muxer

Plugins/Media/MP4Utilities/Source/MP4Muxer/MP4Muxer.Build.cs, строка 10 · method

```
MP4Muxer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–16

```
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "MP4Utilities" })
```

<a id="sym-1797"></a>

## MP4Utilities

Plugins/Media/MP4Utilities/Source/MP4Utilities/MP4Utilities.Build.cs, строка 10 · method

```
MP4Utilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–16

```
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Media" })
```

<a id="sym-1798"></a>

## MediaCompositing

Plugins/Media/MediaCompositing/Source/MediaCompositing/MediaCompositing.Build.cs, строка 7 · method

```
MediaCompositing(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MediaUtils", "MovieScene", "MovieSceneTracks", "TimeManagement", })
20 Если Target.bBuildEditor
22   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Media", "MediaAssets", "RenderCore", "RHI", })
```

<a id="sym-1799"></a>

## MediaCompositingEditor

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/MediaCompositingEditor.Build.cs, строка 7 · method

```
MediaCompositingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "ContentBrowser", "Core", "CoreUObject", "DeveloperSettings", "EditorFramework", "EditorWidgets", "Engine", "ImageCore", "ImgMedia", "InputCore", "LevelSequence", "MediaAssets", "MediaCompositing", "MediaUtils", "MovieScene", "MovieSceneTracks", "RenderCore", "RHI", "SequencerCore", "Sequencer", "SequenceRecorder", "Slate", "SlateCore", "UnrealEd", "TimeManagement" })
40 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MovieSceneTools", })
```

<a id="sym-1800"></a>

## MediaFrameworkUtilities

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/MediaFrameworkUtilities.Build.cs, строка 7 · method

```
MediaFrameworkUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MediaProfile", "OpenCVLensDistortion", "OpenCVHelper", "TimeManagement", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Media", "MediaAssets", "MediaIOCore", "MediaUtils", })
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "LevelEditor", "MediaPlayerEditor", "Slate", "SlateCore", "Settings", "UnrealEd" })
```

<a id="sym-1801"></a>

## MediaFrameworkUtilitiesEditor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/MediaFrameworkUtilitiesEditor.Build.cs, строка 7 · method

```
MediaFrameworkUtilitiesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "PropertyEditor" })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetRegistry", "AssetTools", "ClassViewer", "CommonMenuExtensions", "ContentBrowser", "Core", "CoreUObject", "EditorFramework", "EditorStyle", "EditorWidgets", "Engine", "RenderCore", "InputCore", "Json", "JsonUtilities", "LevelEditor", "MainFrame", "MaterialEditor", "MediaAssets", "MediaFrameworkUtilities", "MediaIOCore", "MediaIOEditor", "MediaPlayerEditor", "MediaProfile", "MediaProfileEditor", "MediaUtils", "PlacementMode", "PropertyEditor", "SharedSettingsWidgets", "Slate", "SlateCore", "TimeManagement", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-1802"></a>

## GPUTextureTransfer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/GPUTextureTransfer.Build.cs, строка 7 · method

```
GPUTextureTransfer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
10 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64
12   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "GPUDirect")
13   Вызывает PublicDefinitions.Add("DVP_SUPPORTED_PLATFORM=1")
15   Если Target.bCompileAgainstEngine
17     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan", "DX11", "DX12")
18     Вызывает PrivateDependencyModuleNames.AddRange(["VulkanRHI", "D3D11RHI", "D3D12RHI"])
21   Иначе
22     Вызывает PublicDefinitions.Add("DVP_SUPPORTED_PLATFORM=0")
25 Иначе
25   Если Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.LinuxArm64
27     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
28     Вызывает PrivateDependencyModuleNames.Add("VulkanRHI")
29     Вызывает PublicDefinitions.Add("DVP_SUPPORTED_PLATFORM=0")
32   Иначе
33     Вызывает PublicDefinitions.Add("DVP_SUPPORTED_PLATFORM=0")
36 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RHI" })
43 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GPUDirect", "RenderCore", })
50 Вызывает PublicDefinitions.Add("PERF_LOGGING=0")
52 Если Target.bBuildEditor
54   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
55   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-1803"></a>

## MediaIOCore

Plugins/Media/MediaIOFramework/Source/MediaIOCore/MediaIOCore.Build.cs, строка 9 · method

```
MediaIOCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–53

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "Core", "CoreUObject", "Engine", "ImageWriteQueue", "Media", "MediaAssets", "MediaUtils", "MovieSceneCapture", "OpenColorIO", "Projects", "RenderCore", "RHI", "Slate", "SlateCore", "TimeManagement" })
33 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixer", "AudioMixerCore", "GPUTextureTransfer", "ImageWrapper", "Renderer", "SignalProcessing", "SoundFieldRendering" })
45 Вызывает PublicDefinitions.Add("WITH_MEDIA_IO_AUDIO_DEBUGGING=0")
47 Если Target.bBuildEditor == true
49   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
50   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
51   Вызывает PrivateDependencyModuleNames.Add("LevelEditor")
```

<a id="sym-1804"></a>

## MediaIOEditor

Plugins/Media/MediaIOFramework/Source/MediaIOEditor/MediaIOEditor.Build.cs, строка 7 · method

```
MediaIOEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "MediaIOCore", "Slate", "SlateCore", "TimeManagement", "UnrealEd", })
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Engine", "PropertyEditor", "MediaAssets" })
```

<a id="sym-1805"></a>

## MediaMovieStreamer

Plugins/Media/MediaMovieStreamer/Source/MediaMovieStreamer/MediaMovieStreamer.Build.cs, строка 7 · method

```
MediaMovieStreamer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Media", "MediaAssets", "MoviePlayer", "RenderCore", "RHI", "Slate", "SlateCore", } )
```

<a id="sym-1806"></a>

## MediaPlate

Plugins/Media/MediaPlate/Source/MediaPlate/MediaPlate.Build.cs, строка 7 · method

```
MediaPlate(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixer", "CoreUObject", "Engine", "MediaAssets", "MediaUtils", "CompositeCore" } )
30 Если Target.bBuildEditor
32   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-1807"></a>

## MediaPlateEditor

Plugins/Media/MediaPlate/Source/MediaPlateEditor/MediaPlateEditor.Build.cs, строка 7 · method

```
MediaPlateEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "ApplicationCore", "CinematicCamera", "CoreUObject", "DesktopWidgets", "EditorStyle", "Engine", "GeometryCore", "InputCore", "MediaAssets", "MediaCompositing", "MediaCompositingEditor", "MediaPlate", "MediaPlayerEditor", "ModelingComponentsEditorOnly", "ModelingComponents", "MovieScene", "PlacementMode", "Projects", "PropertyEditor", "SceneOutliner", "Sequencer", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-1808"></a>

## MediaPlayerEditor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/MediaPlayerEditor.Build.cs, строка 8 · method

```
MediaPlayerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–55

```
10 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", "MainFrame", "Media", "WorkspaceMenuStructure", })
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "Slate", "SlateCore" })
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixer", "ComponentVisualizers", "ContentBrowser", "CoreUObject", "ApplicationCore", "DesktopPlatform", "DesktopWidgets", "EditorWidgets", "Engine", "InputCore", "MediaAssets", "MediaUtils", "PropertyEditor", "RenderCore", "Renderer", "RHI", "TextureEditor", "EditorFramework", "UnrealEd", "ToolMenus", })
50 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "Media", })
```

<a id="sym-1809"></a>

## MediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/MediaProfile.Build.cs, строка 7 · method

```
MediaProfile(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "MediaAssets", "MediaIOCore" })
25 Если Target.bBuildEditor == true
27   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "LevelEditor", "MediaPlayerEditor", "Slate", "SlateCore", "Settings", "UnrealEd" })
```

<a id="sym-1810"></a>

## MediaProfileEditor

Plugins/Media/MediaProfile/Source/MediaProfileEditor/MediaProfileEditor.Build.cs, строка 7 · method

```
MediaProfileEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "CoreUObject", "Engine", "MediaAssets", "MediaIOCore", "MediaIOEditor", "MediaPlayerEditor", "MediaProfile", "Projects", "PropertyEditor", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-1811"></a>

## MediaViewer

Plugins/Media/MediaViewer/Source/MediaViewer/MediaViewer.build.cs, строка 7 · method

```
MediaViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bUseUnity значение false
12 Вызывает PublicDependencyModuleNames.AddRange( new[] { "Core", "CoreUObject" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "AppFramework", "ApplicationCore", "ContentBrowser", "ContentBrowserData", "EditorWidgets", "Engine", "ImageCore", "ImgMedia", "InputCore", "LevelEditor", "MediaAssets", "MediaCompositing", "MediaPlayerEditor", "MediaStream", "Projects", "PropertyEditor", "RenderCore", "RHI", "SlateCore", "Slate", "TimeManagement", "ToolWidgets", "WorkspaceMenuStructure", "UMG", "UnrealEd" } )
53 Если Target.bBuildEditor && Target.bBuildDeveloperTools
55   Вызывает PrivateDependencyModuleNames.Add("CQTest")
```

<a id="sym-1812"></a>

## MfMedia

Plugins/Media/MfMedia/Source/MfMedia/MfMedia.Build.cs, строка 7 · method

```
MfMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "MediaUtils", "RenderCore", })
21 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
26 Если Target.Type != TargetType.Server
28   Если Target.Platform == UnrealTargetPlatform.Win64
30     Вызывает PublicDelayLoadDLLs.Add("mf.dll")
31     Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
32     Вызывает PublicDelayLoadDLLs.Add("mfreadwrite.dll")
33     Вызывает PublicDelayLoadDLLs.Add("mfuuid.dll")
34     Вызывает PublicDelayLoadDLLs.Add("propsys.dll")
35     Вызывает PublicDelayLoadDLLs.Add("shlwapi.dll")
38   Иначе
39     Вызывает PublicSystemLibraries.Add("mfplat.lib")
40     Вызывает PublicSystemLibraries.Add("mfreadwrite.lib")
41     Вызывает PublicSystemLibraries.Add("mfuuid.lib")
```

<a id="sym-1813"></a>

## MfMediaEditor

Plugins/Media/MfMedia/Source/MfMediaEditor/MfMediaEditor.Build.cs, строка 7 · method

```
MfMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MediaAssets", "UnrealEd", })
```

<a id="sym-1814"></a>

## MfMediaFactory

Plugins/Media/MfMedia/Source/MfMediaFactory/MfMediaFactory.Build.cs, строка 7 · method

```
MfMediaFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MediaAssets", })
21 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", "MfMedia", })
27 Если DoAllowHTTPSPlayback()
29   Вызывает PrivateDefinitions.Add("MFMEDIAFACTORY_ALLOW_HTTPS=1")
32 Иначе
33   Вызывает PrivateDefinitions.Add("MFMEDIAFACTORY_ALLOW_HTTPS=0")
```

<a id="sym-1815"></a>

## DoAllowHTTPSPlayback

Plugins/Media/MfMedia/Source/MfMediaFactory/MfMediaFactory.Build.cs, строка 37 · method

```
DoAllowHTTPSPlayback()
```

AST · строки 37–40

```
39 Возвращает Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
```

<a id="sym-1816"></a>

## NDIMedia

Plugins/Media/NDIMedia/Source/NDIMedia/NDIMedia.Build.cs, строка 7 · method

```
NDIMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MediaAssets", "MediaIOCore" })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", "Engine", "MediaIOCore", "MediaUtils", "NDIMediaRendering", "NDISDK", "OpenColorIO", "Projects", "RenderCore", "RHI", "Slate", "SlateCore", "TimeManagement", "XmlParser", })
37 Если Target.bBuildEditor == true
39   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd", })
```

<a id="sym-1817"></a>

## NDIMediaEditor

Plugins/Media/NDIMedia/Source/NDIMediaEditor/NDIMediaEditor.Build.cs, строка 7 · method

```
NDIMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MediaIOCore", "MediaIOEditor", "NDIMedia", "Slate", "SlateCore", "TimeManagement", "UnrealEd", })
25 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "TargetPlatform", })
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "MediaPlayerEditor", "Projects", })
```

<a id="sym-1818"></a>

## NDIMediaRendering

Plugins/Media/NDIMedia/Source/NDIMediaRendering/NDIMediaRendering.Build.cs, строка 7 · method

```
NDIMediaRendering(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "RenderCore", "RHI" })
```

<a id="sym-1819"></a>

## NDISDK

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/NDISDK.Build.cs, строка 8 · method

```
NDISDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–45

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string IncludePath = Path.Combine(ModuleDirectory, "Include");
13 Вызывает PublicIncludePaths.Add(IncludePath)
15 Если Target.Platform == UnrealTargetPlatform.Win64
17   Объявляет — string DllName = Path.Combine("Processing.NDI.Lib.x64.dll");
18   Объявляет — string DllPath = Path.Combine(PluginDirectory, "Binaries", "ThirdParty", "Win64", DllName);
19   Вызывает RuntimeDependencies.Add(DllPath)
22   Вызывает PublicDefinitions.Add("NDI_SDK_ENABLED")
25 Если Target.Platform == UnrealTargetPlatform.Mac
27   Объявляет — string DllName = Path.Combine("libndi.dylib");
28   Объявляет — string DllPath = Path.Combine(PluginDirectory, "Binaries", "ThirdParty", "Mac", DllName);
29   Вызывает RuntimeDependencies.Add(DllPath)
32   Вызывает PublicDefinitions.Add("NDI_SDK_ENABLED")
35 Если Target.Platform == UnrealTargetPlatform.Linux
38   Объявляет — string DllName = Path.Combine("libndi.so.6");
39   Объявляет — string DllPath = Path.Combine(PluginDirectory, "Binaries", "ThirdParty", "Linux", DllName);
40   Вызывает RuntimeDependencies.Add(DllPath)
43   Вызывает PublicDefinitions.Add("NDI_SDK_ENABLED")
```

<a id="sym-1820"></a>

## NVDECElectra

Plugins/Media/NVDECElectra/Source/NVDECElectra/NVDECElectra.Build.cs, строка 10 · method

```
NVDECElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–52

```
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "RHI", "CUDA", "ElectraBase", "ElectraSamples", "ElectraCodecFactory", "ElectraDecoders" })
21 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "nvDecode" })
25 Объявляет — bool bHaveNVDEC = false;
27 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
29   Вызывает PublicDependencyModuleNames.Add("DirectX")
30   Вызывает PrivateDependencyModuleNames.Add("D3D12RHI")
31   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
33   Записывает в bHaveNVDEC значение true
34   Вызывает PublicDefinitions.Add("ELECTRA_DECODER_NVDEC_USE_D3D12=1")
36   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.WindowsPlatform.Architecture != UnrealArch.Arm64
38     Вызывает PublicAdditionalLibraries.AddRange(new string[] { Path.Combine(Target.WindowsPlatform.DirectXLibDir, "dxerr.lib"), })
44 Если bHaveNVDEC
46   Вызывает PublicDefinitions.Add("ELECTRA_DECODER_HAVE_NVDEC=1")
49 Иначе
50   Вызывает PublicDefinitions.Add("ELECTRA_DECODER_HAVE_NVDEC=0")
```

<a id="sym-1821"></a>

## OpusDecoderElectra

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/OpusDecoderElectra.Build.cs, строка 7 · method

```
OpusDecoderElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ElectraBase", "ElectraCodecFactory", "ElectraDecoders", "MP4Utilities", "libOpus" })
```

<a id="sym-1822"></a>

## PixelCapture

Plugins/Media/PixelCapture/Source/PixelCapture/PixelCapture.build.cs, строка 12 · method

```
PixelCapture(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–31

```
14 Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
17 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RHI", "MediaIOCore", })
22 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "PixelCaptureShaders", "RenderCore", "Renderer", "WebRTC", })
```

<a id="sym-1823"></a>

## PixelCaptureShaders

Plugins/Media/PixelCapture/Source/PixelCaptureShaders/PixelCaptureShaders.build.cs, строка 12 · method

```
PixelCaptureShaders(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–31

```
15 Вызывает PublicDependencyModuleNames.AddRange(new string[] {})
18 Вызывает PrivateIncludePaths.AddRange(new string[] {})
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "Projects", "RenderCore", "RHI", })
30 Вызывает PrivateDependencyModuleNames.AddRange(new string[] {})
```

<a id="sym-1824"></a>

## AddFolder

Plugins/Media/PixelStreaming/Source/PixelStreaming/PixelStreaming.Build.cs, строка 13 · method

```
AddFolder(string Folder)
```

AST · строки 13–58

```
15 Объявляет — string DirectoryToAdd = new DirectoryInfo(Path.Combine(PixelStreamingProgramsDirectory, Folder)).FullName;
17 Если !Directory.Exists(DirectoryToAdd)
19   Завершает вызов без значения
22 Объявляет — List<string> DependenciesToAdd = new List<string>();
23 Вызывает DependenciesToAdd.AddRange(Directory.GetFiles(DirectoryToAdd, "*.*", SearchOption.AllDirectories))
25 Объявляет — List<string> PathsToIgnore = new List<string>();
26 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/node_modules").FullName)
27 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/implementations/typescript/node_modules").FullName)
28 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/implementations/EpicGames/node_modules").FullName)
29 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/implementations/react/node_modules").FullName)
30 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/library/node_modules").FullName)
31 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/ui-library/node_modules").FullName)
32 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/logs").FullName)
33 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/platform_scripts/cmd/node").FullName)
34 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/platform_scripts/cmd/coturn").FullName)
35 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/platform_scripts/bash/node").FullName)
38 Перебор — foreach (var DependencySource in DependenciesToAdd)
41   Объявляет — bool bSkip = false;
42   Перебор — foreach (var PathToIgnore in PathsToIgnore)
44     Если DependencySource.StartsWith(PathToIgnore)
46       Записывает в bSkip значение true
47       Переходит к следующей итерации — continue;
52   Если !bSkip
54     Объявляет — string RelativeSourcePath = Path.GetRelativePath(PixelStreamingProgramsDirectory, DependencySource);
55     Вызывает RuntimeDependencies.Add(Path.Combine(PixelStreamingProgramsOutputDirectory, RelativeSourcePath), DependencySource, StagedFileType.SystemNonUFS)
```

<a id="sym-1825"></a>

## PixelStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/PixelStreaming.Build.cs, строка 60 · method

```
PixelStreaming(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 60–154

```
62 Записывает в bRequiresPlatformSDK значение true
64 Записывает в IWYUSupport значение IWYUSupport.None
67 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "ApplicationCore", "InputDevice", "WebRTC", "PixelCapture", "PixelStreamingInput", "MediaIOCore" })
77 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "EngineSettings", "InputCore", "Json", "Renderer", "RenderCore", "RHI", "SignalProcessing", "Slate", "SlateCore", "AudioMixer", "WebRTC", "WebSockets", "Sockets", "MediaUtils", "DeveloperSettings", "AVCodecsCore", "AVCodecsCoreRHI", "PixelCaptureShaders", "PixelStreamingServers", "PixelStreamingHMD", "TraceLog", "HTTP", "NVML", "AudioPlatformConfiguration" })
107 Если Target.bBuildEditor == true
109   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd" })
115 Вызывает PrivateDefinitions.Add("PIXELSTREAMING_DUMP_ENCODING=0")
117 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
119   Вызывает PrivateDependencyModuleNames.Add("VulkanRHI")
120   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan", "CUDA")
123 Вызывает PrivateDefinitions.Add("PIXELSTREAMING_DUMP_ENCODING=0")
126 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
128   Вызывает PrivateDependencyModuleNames.Add("D3D11RHI")
129   Вызывает PrivateDependencyModuleNames.Add("D3D12RHI")
131   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12")
134 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
136   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
140 Если Target.Type == TargetType.Game && Target.ProjectFile != null
142   Вызывает AddFolder("Frontend")
143   Вызывает AddFolder("SignallingWebServer")
144   Вызывает AddFolder("Matchmaker")
145   Вызывает AddFolder("SFU")
146   Вызывает AddFolder("Extras")
147   Вызывает AddFolder("Signalling")
148   Вызывает AddFolder("Common")
149   Вызывает AddFolder("SS_Test")
151   Вызывает RuntimeDependencies.Add("$(ProjectDir)/Samples/PixelStreaming/WebServers/get_ps_servers.bat", "$(PluginDir)/Resources/WebServers/get_ps_servers.bat", StagedFileType.NonUFS)
152   Вызывает RuntimeDependencies.Add("$(ProjectDir)/Samples/PixelStreaming/WebServers/get_ps_servers.sh", "$(PluginDir)/Resources/WebServers/get_ps_servers.sh", StagedFileType.NonUFS)
```

<a id="sym-1826"></a>

## PixelStreamingBlueprint

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/PixelStreamingBlueprint.Build.cs, строка 12 · method

```
PixelStreamingBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–40

```
14 Записывает в bRequiresPlatformSDK значение true
19 Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
21 Вызывает PublicIncludePaths.AddRange( new string[] { })
25 Вызывает PrivateIncludePaths.AddRange( new string[] { })
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
33 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "PixelStreaming" })
```

<a id="sym-1827"></a>

## PixelStreamingBlueprintEditor

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/PixelStreamingBlueprintEditor.Build.cs, строка 12 · method

```
PixelStreamingBlueprintEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–41

```
14 Записывает в bRequiresPlatformSDK значение true
16 Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
18 Вызывает PublicIncludePaths.AddRange( new string[] { })
22 Вызывает PrivateIncludePaths.AddRange( new string[] { })
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "SlateCore", "PixelStreaming", "PixelStreamingBlueprint", "PixelStreamingEditor", "UnrealEd" })
```

<a id="sym-1828"></a>

## PixelStreamingEditor

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/PixelStreamingEditor.build.cs, строка 9 · method

```
PixelStreamingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–56

```
11 Записывает в bRequiresPlatformSDK значение true
13 Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Projects", "RenderCore", "Renderer", "RHI", "PixelStreaming", "Slate", "SlateCore", "EngineSettings", "InputCore", "Json", "PixelCapture", "PixelStreamingServers", "HTTP", "Sockets", "ApplicationCore", "PixelStreamingInput", "AVCodecsCore" })
39 Если Target.bBuildEditor
41   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd", "ToolMenus", "EditorStyle", "DesktopPlatform", "LevelEditor", "MainFrame" })
52 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
54   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
```

<a id="sym-1829"></a>

## PixelStreamingHMD

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/PixelStreamingHMD.build.cs, строка 7 · method

```
PixelStreamingHMD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "RHI", "RenderCore", "Renderer", "HeadMountedDisplay", "XRBase", "SlateCore" } )
```

<a id="sym-1830"></a>

## PixelStreamingInput

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/PixelStreamingInput.build.cs, строка 7 · method

```
PixelStreamingInput(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputDevice", "Json", "SlateCore", "Slate", "DeveloperSettings", "HeadMountedDisplay", "XRBase", } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "PixelStreamingHMD", "InputCore", "Core" } )
```

<a id="sym-1831"></a>

## PixelStreamingServers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/PixelStreamingServers.build.cs, строка 12 · method

```
PixelStreamingServers(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–31

```
15 Вызывает PublicDependencyModuleNames.AddRange(new string[] {})
18 Вызывает PrivateIncludePaths.AddRange(new string[] {})
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "Json", "WebSocketNetworking", "WebSockets", "Sockets" })
30 Вызывает PrivateDependencyModuleNames.AddRange(new string[] {})
```

<a id="sym-1832"></a>

## PixelStreaming2

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/PixelStreaming2.Build.cs, строка 10 · method

```
PixelStreaming2(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–73

```
12 Записывает в bRequiresPlatformSDK значение true
15 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "AudioMixer", "AudioPlatformConfiguration", "AVCodecsCore", "AVCodecsCoreRHI", "CoreUObject", "Json", "MediaIOCore", "MediaUtils", "PixelCapture", "PixelStreaming2Input", "PixelStreaming2Core", "RHI", "Renderer", "RenderCore", "SignalProcessing", "Slate", "SlateCore", "TraceLog", "WebRTC" // Used by pixelcapture :facepalm: })
38 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "PixelStreaming2Settings" })
45 Если Target.bBuildEditor
47   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { // Needed for the PIE viewport video producer "UnrealEd", })
54 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
56   Вызывает PrivateDependencyModuleNames.Add("VulkanRHI")
57   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan", "CUDA")
61 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
63   Вызывает PrivateDependencyModuleNames.Add("D3D11RHI")
64   Вызывает PrivateDependencyModuleNames.Add("D3D12RHI")
66   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12")
69 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
71   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
```

<a id="sym-1833"></a>

## PixelStreaming2Core

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/PixelStreaming2Core.Build.cs, строка 10 · method

```
PixelStreaming2Core(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–23

```
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CoreUObject", "PixelCapture", "RHI", "WebRTC" })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core" })
```

<a id="sym-1834"></a>

## PixelStreaming2Editor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/PixelStreaming2Editor.build.cs, строка 9 · method

```
PixelStreaming2Editor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–64

```
11 Записывает в bRequiresPlatformSDK значение true
13 Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetDefinition", "Core", "CoreUObject", "Engine", "Projects", "RenderCore", "Renderer", "RHI", "PixelStreaming2RTC", "PixelStreaming2Settings", "Slate", "EngineSettings", "InputCore", "Json", "PixelCapture", "PixelStreaming2Servers", "HTTP", "Sockets", "ApplicationCore", "PixelStreaming2Input", "AVCodecsCore", "PixelStreaming2", "PixelStreaming2Core" })
42 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "SlateCore" })
47 Если Target.bBuildEditor
49   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd", "ToolMenus", "EditorStyle", "DesktopPlatform", "LevelEditor", "MainFrame" })
60 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
62   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
```

<a id="sym-1835"></a>

## PixelStreaming2HMD

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/PixelStreaming2HMD.build.cs, строка 7 · method

```
PixelStreaming2HMD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "RHI", "RenderCore", "Renderer", "HeadMountedDisplay", "XRBase", "SlateCore", "PixelStreaming2Settings" } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
```

<a id="sym-1836"></a>

## PixelStreaming2Input

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/PixelStreaming2Input.build.cs, строка 7 · method

```
PixelStreaming2Input(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Json", "SlateCore", "Slate", "DeveloperSettings", "HeadMountedDisplay", "PixelStreaming2Settings" } )
24 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "InputCore", "InputDevice", "XRBase", "PixelStreaming2HMD" } )
```

<a id="sym-1837"></a>

## AddFolder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/PixelStreaming2RTC.Build.cs, строка 13 · method

```
AddFolder(string Folder)
```

AST · строки 13–58

```
15 Объявляет — string DirectoryToAdd = new DirectoryInfo(Path.Combine(PixelStreaming2ProgramsDirectory, Folder)).FullName;
17 Если !Directory.Exists(DirectoryToAdd)
19   Завершает вызов без значения
22 Объявляет — List<string> DependenciesToAdd = new List<string>();
23 Вызывает DependenciesToAdd.AddRange(Directory.GetFiles(DirectoryToAdd, "*.*", SearchOption.AllDirectories))
25 Объявляет — List<string> PathsToIgnore = new List<string>();
26 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/node_modules").FullName)
27 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/implementations/typescript/node_modules").FullName)
28 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/implementations/EpicGames/node_modules").FullName)
29 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/implementations/react/node_modules").FullName)
30 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/library/node_modules").FullName)
31 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/ui-library/node_modules").FullName)
32 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/logs").FullName)
33 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/platform_scripts/cmd/node").FullName)
34 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/platform_scripts/cmd/coturn").FullName)
35 Вызывает PathsToIgnore.Add(new DirectoryInfo(DirectoryToAdd + "/platform_scripts/bash/node").FullName)
38 Перебор — foreach (var DependencySource in DependenciesToAdd)
41   Объявляет — bool bSkip = false;
42   Перебор — foreach (var PathToIgnore in PathsToIgnore)
44     Если DependencySource.StartsWith(PathToIgnore)
46       Записывает в bSkip значение true
47       Переходит к следующей итерации — continue;
52   Если !bSkip
54     Объявляет — string RelativeSourcePath = Path.GetRelativePath(PixelStreaming2ProgramsDirectory, DependencySource);
55     Вызывает RuntimeDependencies.Add(Path.Combine(PixelStreaming2ProgramsOutputDirectory, RelativeSourcePath), DependencySource, StagedFileType.SystemNonUFS)
```

<a id="sym-1838"></a>

## PixelStreaming2RTC

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/PixelStreaming2RTC.Build.cs, строка 60 · method

```
PixelStreaming2RTC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 60–155

```
62 Записывает в bRequiresPlatformSDK значение true
65 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "ApplicationCore", "InputDevice", "WebRTC", "PixelCapture", "PixelStreaming2Input", "EpicRtc", "AVCodecsCore", "PixelStreaming2", "PixelStreaming2Core", "TraceLog", })
79 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "EngineSettings", "InputCore", "Json", "Renderer", "RenderCore", "RHI", "SignalProcessing", "Slate", "SlateCore", "AudioMixer", "WebRTC", "WebSockets", "Sockets", "MediaUtils", "DeveloperSettings", "AVCodecsCore", "AVCodecsCoreRHI", "PixelCaptureShaders", "PixelStreaming2Servers", "PixelStreaming2HMD", "HTTP", "NVML", "EpicRtc", "AudioPlatformConfiguration", "LibVpx", "PixelStreaming2Settings", "XRBase" })
113 Вызывает PrivateDefinitions.Add("PIXELSTREAMING2_DUMP_ENCODING=0")
115 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
117   Вызывает PrivateDependencyModuleNames.Add("VulkanRHI")
118   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan", "CUDA")
122 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
124   Вызывает PrivateDependencyModuleNames.Add("D3D11RHI")
125   Вызывает PrivateDependencyModuleNames.Add("D3D12RHI")
127   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12")
130 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
132   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
135 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
137   Вызывает PublicDependencyModuleNames.Add("Launch")
141 Если Target.Type == TargetType.Game && Target.ProjectFile != null
143   Вызывает AddFolder("Frontend")
144   Вызывает AddFolder("SignallingWebServer")
145   Вызывает AddFolder("Matchmaker")
146   Вызывает AddFolder("SFU")
147   Вызывает AddFolder("Extras")
148   Вызывает AddFolder("Signalling")
149   Вызывает AddFolder("Common")
150   Вызывает AddFolder("SS_Test")
152   Вызывает RuntimeDependencies.Add("$(ProjectDir)/Samples/PixelStreaming2/WebServers/get_ps_servers.bat", "$(PluginDir)/Resources/WebServers/get_ps_servers.bat", StagedFileType.NonUFS)
153   Вызывает RuntimeDependencies.Add("$(ProjectDir)/Samples/PixelStreaming2/WebServers/get_ps_servers.sh", "$(PluginDir)/Resources/WebServers/get_ps_servers.sh", StagedFileType.NonUFS)
```

<a id="sym-1839"></a>

## PixelStreaming2Servers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/PixelStreaming2Servers.build.cs, строка 12 · method

```
PixelStreaming2Servers(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–31

```
15 Вызывает PublicDependencyModuleNames.AddRange(new string[] {})
18 Вызывает PrivateIncludePaths.AddRange(new string[] {})
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "Json", "WebSocketNetworking", "WebSockets", "Sockets" })
30 Вызывает PrivateDependencyModuleNames.AddRange(new string[] {})
```

<a id="sym-1840"></a>

## PixelStreaming2Settings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/PixelStreaming2Settings.Build.cs, строка 9 · method

```
PixelStreaming2Settings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–36

```
11 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ApplicationCore", "Core", "CoreUObject", "DeveloperSettings", "Engine", "EngineSettings", "PixelStreaming2Core" })
22 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "AVCodecsCore", "EpicRtc", "Slate" })
29 Если Target.bBuildEditor
31   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd" })
```

<a id="sym-1841"></a>

## GetPlatformName

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/EpicRtc.Build.cs, строка 19 · method

```
GetPlatformName(UnrealTargetPlatform Platform)
```

AST · строки 19–43

```
21 Если Platform == UnrealTargetPlatform.Win64
23   Возвращает "Windows"
25 Иначе
25   Если Platform == UnrealTargetPlatform.Mac
27     Возвращает "Mac"
29   Иначе
29     Если Platform == UnrealTargetPlatform.Linux || Platform == UnrealTargetPlatform.LinuxArm64
31       Возвращает "Linux"
33     Иначе
33       Если Platform == UnrealTargetPlatform.IOS
35         Возвращает "IOS"
37       Иначе
37         Если Platform == UnrealTargetPlatform.Android
39           Возвращает "Android"
42 Возвращает ""
```

<a id="sym-1842"></a>

## GetPlatformArchitectures

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/EpicRtc.Build.cs, строка 45 · method

```
GetPlatformArchitectures(UnrealTargetPlatform Platform)
```

AST · строки 45–74

```
47 Если Platform == UnrealTargetPlatform.Win64 || Platform == UnrealTargetPlatform.Linux
49   Возвращает [ "x86_64" ]
51 Иначе
51   Если Platform == UnrealTargetPlatform.Mac
54     Возвращает [ "" ]
56   Иначе
56     Если Platform == UnrealTargetPlatform.LinuxArm64
58       Возвращает [ "aarch64" ]
60     Иначе
60       Если Platform == UnrealTargetPlatform.IOS
62         Возвращает [ "aarch64" ]
64       Иначе
64         Если Platform == UnrealTargetPlatform.Android
66           Возвращает [ "arm64-v8a", "x86_64" ]
73 Возвращает [ "" ]
```

<a id="sym-1843"></a>

## GetPlatformExtension

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/EpicRtc.Build.cs, строка 76 · method

```
GetPlatformExtension(UnrealTargetPlatform Platform)
```

AST · строки 76–106

```
78 Если Platform == UnrealTargetPlatform.Win64
80   Если bIsLinkedDynamic
82     Возвращает ".dll"
85   Иначе
86     Возвращает ".lib"
89 Иначе
89   Если Platform == UnrealTargetPlatform.Mac || Platform == UnrealTargetPlatform.IOS || Platform == UnrealTargetPlatform.Linux || Platform == UnrealTargetPlatform.LinuxArm64 || Platform == UnrealTargetPlatform.Android
95     Если bIsLinkedDynamic
97       Возвращает ".so"
100     Иначе
101       Возвращает ".a"
105 Возвращает ""
```

<a id="sym-1844"></a>

## EpicRtc

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/EpicRtc.Build.cs, строка 108 · method

```
EpicRtc(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 108–185

```
110 Записывает в Type значение ModuleType.External
112 Если Target.Configuration != UnrealTargetConfiguration.Debug
114   Записывает в ConfigPath значение "Release"
117 Иначе
121   Записывает в ConfigPath значение "Release"
124 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Include"))
126 Объявляет — string PlatformName = GetPlatformName(Target.Platform);
127 Объявляет — string[] PlatformArchitectures = GetPlatformArchitectures(Target.Platform);
128 Объявляет — string PlatformFileExtension = GetPlatformExtension(Target.Platform);
130 Если PlatformName == ""
133   Завершает вызов без значения
136 Если Target.Platform == UnrealTargetPlatform.Android
139   Вызывает PublicDefinitions.Add(PlatformName.ToUpper())
142 Объявляет — string LibraryName = "libepicrtc" + PlatformFileExtension;
144 Перебор — foreach (string PlatformArchitecture in PlatformArchitectures)
146   Объявляет — string LibrarySourcePath = Path.Combine(ModuleDirectory, "Lib", PlatformName, PlatformArchitecture, ConfigPath, LibraryName);
147   Если bIsLinkedDynamic
149     Объявляет — string RuntimeLibraryTargetPath = Path.Combine("$(TargetOutputDir)", LibraryName);
151     Вызывает PublicAdditionalLibraries.Add(LibrarySourcePath)
153     Вызывает RuntimeDependencies.Add( RuntimeLibraryTargetPath, LibrarySourcePath, StagedFileType.NonUFS)
158     Вызывает PublicSystemLibraryPaths.Add(LibrarySourcePath)
159     Вызывает PublicRuntimeLibraryPaths.Add("$(TargetOutputDir)")
160     Вызывает PublicDelayLoadDLLs.Add(LibraryName)
165   Иначе
166     Вызывает PublicAdditionalLibraries.Add(LibrarySourcePath)
171 Если !bIsLinkedDynamic
173   Вызывает PublicDefinitions.Add("EMRTC_STATIC")
176   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
179     Вызывает PublicSystemLibraries.Add("Secur32.lib")
181   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "WebRTC")
182   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
183   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libOpus")
```

<a id="sym-1845"></a>

## RTSPMedia

Plugins/Media/RTSPMedia/Source/RTSPMedia/RTSPMedia.Build.cs, строка 8 · method

```
RTSPMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–43

```
10 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "MediaAssets" })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "ElectraBase", "ElectraDecoders", "ElectraCodecFactory", "ElectraSamples", "Engine", "Media", "MediaIOCore", "MediaUtils", "Networking", "RenderCore", "RHI", "Slate", "SlateCore", "Sockets", "TimeManagement" })
39 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
41   Вызывает PublicFrameworks.Add("CoreVideo")
```

<a id="sym-1846"></a>

## RTSPMediaEditor

Plugins/Media/RTSPMedia/Source/RTSPMediaEditor/RTSPMediaEditor.Build.cs, строка 7 · method

```
RTSPMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetDefinition", "Core", "CoreUObject", "MediaPlayerEditor", "Projects", "RTSPMedia", "Slate", "SlateCore", "UnrealEd" })
```

<a id="sym-1847"></a>

## TimecodeSynchronizer

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizer/TimecodeSynchronizer.Build.cs, строка 7 · method

```
TimecodeSynchronizer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MediaAssets", "MediaUtils", "TimeManagement", })
19 Если Target.bBuildEditor == true
21   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaPlayerEditor", "Slate", "SlateCore", })
```

<a id="sym-1848"></a>

## TimecodeSynchronizerEditor

Plugins/Media/TimecodeSynchronizer/Source/TimecodeSynchronizerEditor/TimecodeSynchronizerEditor.build.cs, строка 7 · method

```
TimecodeSynchronizerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "Core", "CoreUObject", "EditorFramework", "Engine", "InputCore", "MediaAssets", "MediaPlayerEditor", "PropertyEditor", "SlateCore", "Slate", "TimecodeSynchronizer", "UnrealEd", })
```

<a id="sym-1849"></a>

## ApvMedia

Plugins/Media/TmvMedia/Source/ApvMedia/ApvMedia.Build.cs, строка 7 · method

```
ApvMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "Media", "Projects", "RHI", "RenderCore", "Renderer", "TmvMedia", })
25 Если Target.Platform == UnrealTargetPlatform.Win64
27   Вызывает PrivateDependencyModuleNames.Add("UEOpenAPV")
```

<a id="sym-1850"></a>

## TmvMedia

Plugins/Media/TmvMedia/Source/TmvMedia/TmvMedia.Build.cs, строка 7 · method

```
TmvMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Media", "RHI", "TmvMediaShaders", })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ImageCore", "ImageWrapper", "Json", "JsonUtilities", "MediaAssets", "MediaUtils", "Projects", "Renderer", "RenderCore", })
39 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
41   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
42   Вызывает PrivateDependencyModuleNames.Add("D3D12RHI")
47 Если Target.bBuildEditor && Target.bBuildDeveloperTools
49   Вызывает PrivateDependencyModuleNames.Add("CQTest")
```

<a id="sym-1851"></a>

## TmvMediaEditor

Plugins/Media/TmvMedia/Source/TmvMediaEditor/TmvMediaEditor.Build.cs, строка 7 · method

```
TmvMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "ContentBrowserData", "Core", "CoreUObject", "DesktopWidgets", "EditorWidgets", "InputCore", "MediaAssets", "Projects", "PropertyEditor", "Slate", "SlateCore", "TmvMedia", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-1852"></a>

## TmvMediaMp4Utils

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/TmvMediaMp4Utils.Build.cs, строка 7 · method

```
TmvMediaMp4Utils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "TmvMedia", "MP4Muxer", "MP4Boxes", "MP4Utilities", })
```

<a id="sym-1853"></a>

## TmvMediaShaders

Plugins/Media/TmvMedia/Source/TmvMediaShaders/TmvMediaShaders.Build.cs, строка 7 · method

```
TmvMediaShaders(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "RenderCore", "RHI" })
```

<a id="sym-1854"></a>

## MovieRenderPipelineTmvEncoder

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/MovieRenderPipelineTmvEncoder.Build.cs, строка 7 · method

```
MovieRenderPipelineTmvEncoder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ImageCore", "MovieRenderPipelineCore", "OpenColorIO", "RHI", "SlateCore", "TmvMedia", } )
25 Если Target.Platform == UnrealTargetPlatform.Win64
27   Вызывает PrivateDependencyModuleNames.Add("ApvMedia")
```

<a id="sym-1855"></a>

## VPxDecoderElectra

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/VPxDecoderElectra.Build.cs, строка 9 · method

```
VPxDecoderElectra(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–33

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ElectraBase", "ElectraSamples", "ElectraCodecFactory", "ElectraDecoders", "LibVpx" })
21 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
23   Вызывает PublicDependencyModuleNames.Add("DirectX")
24   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
26   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.WindowsPlatform.Architecture != UnrealArch.Arm64
28     Вызывает PublicAdditionalLibraries.AddRange(new string[] { Path.Combine(Target.WindowsPlatform.DirectXLibDir, "dxerr.lib"), })
```

<a id="sym-1856"></a>

## LibWebM

Plugins/Media/WebMMedia/Source/ThirdParty/webm/libwebm.Build.cs, строка 14 · method

```
LibWebM(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 14–32

```
16 Записывает в Type значение ModuleType.External
18 Вызывает PublicSystemIncludePaths.Add(VersionPath)
20 Если Target.Platform == UnrealTargetPlatform.Win64
22   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", Target.Architecture.WindowsLibDir, BuildConfig, LibraryName))
24 Иначе
24   Если Target.Platform == UnrealTargetPlatform.Linux
26     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Linux", Target.Architecture.LinuxName, BuildConfig, LibraryName))
28   Иначе
28     Если Target.Platform == UnrealTargetPlatform.Mac
30       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", BuildConfig, LibraryName))
```

<a id="sym-1857"></a>

## WebMMedia

Plugins/Media/WebMMedia/Source/WebMMedia/WebMMedia.Build.cs, строка 8 · method

```
WebMMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–45

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "WebMMediaFactory", "Core", "Engine", "RenderCore", "RHI", })
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Media", "MediaUtils", "libOpus", "UEOgg", "Vorbis", })
28 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Win64 || (Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) && Target.Architecture == UnrealArch.X64)
32   Вызывает PublicDependencyModuleNames.Add("LibVpx")
34   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "LibWebM", })
39   Вызывает PublicDefinitions.Add("WITH_WEBM_LIBS=1")
42 Иначе
43   Вызывает PublicDefinitions.Add("WITH_WEBM_LIBS=0")
```

<a id="sym-1858"></a>

## WebMMediaEditor

Plugins/Media/WebMMedia/Source/WebMMediaEditor/WebMMediaEditor.Build.cs, строка 7 · method

```
WebMMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MediaAssets", "EditorFramework", "UnrealEd", })
```

<a id="sym-1859"></a>

## WebMMediaFactory

Plugins/Media/WebMMedia/Source/WebMMediaFactory/WebMMediaFactory.Build.cs, строка 7 · method

```
WebMMediaFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaAssets", })
19 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
24 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
30 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
32   Вызывает DynamicallyLoadedModuleNames.Add("WebMMedia")
```

<a id="sym-1860"></a>

## WmfMedia

Plugins/Media/WmfMedia/Source/WmfMedia/WmfMedia.Build.cs, строка 7 · method

```
WmfMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–55

```
9 Записывает в bEnableExceptions значение true
10 Записывает в bDisableAutoRTFMInstrumentation значение true
12 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "WmfMediaFactory" })
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MediaUtils", "Projects", "RenderCore", "RHI", })
34 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", })
39 Если Target.bCompileAgainstEngine
41   Вызывает PrivateDependencyModuleNames.Add("Engine")
42   Вызывает PrivateDependencyModuleNames.Add("HeadMountedDisplay")
45 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
47   Вызывает PrivateDependencyModuleNames.Add("D3D11RHI")
48   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
50   Вызывает PublicDelayLoadDLLs.Add("mf.dll")
51   Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
52   Вызывает PublicDelayLoadDLLs.Add("mfplay.dll")
53   Вызывает PublicDelayLoadDLLs.Add("shlwapi.dll")
```

<a id="sym-1861"></a>

## WmfMediaEditor

Plugins/Media/WmfMedia/Source/WmfMediaEditor/WmfMediaEditor.Build.cs, строка 7 · method

```
WmfMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MediaAssets", "UnrealEd", })
```

<a id="sym-1862"></a>

## WmfMediaFactory

Plugins/Media/WmfMedia/Source/WmfMediaFactory/WmfMediaFactory.Build.cs, строка 7 · method

```
WmfMediaFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaAssets", })
19 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", "WmfMedia", })
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
31 Если Target.Type == TargetType.Editor
33   Вызывает DynamicallyLoadedModuleNames.Add("Settings")
34   Вызывает PrivateIncludePathModuleNames.Add("Settings")
37 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
39   Вызывает DynamicallyLoadedModuleNames.Add("WmfMedia")
```

<a id="sym-1863"></a>

## MemoryUsageQueries

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/MemoryUsageQueries.Build.cs, строка 7 · method

```
MemoryUsageQueries(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { "$(ModuleDir)/Public", } )
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Engine", "EngineSettings", "PakFile" } )
```

<a id="sym-1864"></a>

## MeshPaintEditorMode

Plugins/MeshPainting/Source/MeshPaintEditorMode/MeshPaintEditorMode.Build.cs, строка 7 · method

```
MeshPaintEditorMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", "EditorSubsystem" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "EditorFramework", "EditorWidgets", "UnrealEd", "InteractiveToolsFramework", "EditorInteractiveToolsFramework", "MeshPaintingToolset", "GeometryCollectionEngine", "PropertyEditor", "MainFrame", "DesktopPlatform", "RenderCore", "RHI", "ToolWidgets", "InterchangeEngine", "InterchangePipelines", "DynamicMesh", "GeometryCore", "ImageCore", "MeshConversionEngineTypes", "Landscape" } )
```

<a id="sym-1865"></a>

## MeshPaintingToolset

Plugins/MeshPainting/Source/MeshPaintingToolset/MeshPaintingToolset.Build.cs, строка 7 · method

```
MeshPaintingToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", "MeshDescription", "StaticMeshDescription", "GeometryCollectionEngine", "TypedElementFramework", "TypedElementRuntime", "UnrealEd", "InterchangeEngine", "InterchangePipelines", "Chaos", "ImageCore" } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "InteractiveToolsFramework", "EditorInteractiveToolsFramework", "GeometryCore", } )
```

<a id="sym-1866"></a>

## MessagingDebugger

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/MessagingDebugger.Build.cs, строка 7 · method

```
MessagingDebugger(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Serialization", "Slate", "SlateCore", })
20 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", })
25 Вызывает PrivateIncludePaths.AddRange( new string[] { "MessagingDebugger/Private/Models", "MessagingDebugger/Private/Styles", "MessagingDebugger/Private/Widgets", "MessagingDebugger/Private/Widgets/Breakpoints", "MessagingDebugger/Private/Widgets/EndpointDetails", "MessagingDebugger/Private/Widgets/Endpoints", "MessagingDebugger/Private/Widgets/Graph", "MessagingDebugger/Private/Widgets/History", "MessagingDebugger/Private/Widgets/Interceptors", "MessagingDebugger/Private/Widgets/MessageData", "MessagingDebugger/Private/Widgets/MessageDetails", "MessagingDebugger/Private/Widgets/Types", "MessagingDebugger/Private/Widgets/Toolbar", })
42 Если Target.bBuildEditor
44   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PropertyEditor", "WorkspaceMenuStructure", })
```

<a id="sym-1867"></a>

## UdpMessagingInsights

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/UdpMessagingInsights.Build.cs, строка 7 · method

```
UdpMessagingInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ApplicationCore", "Core", "CoreUObject", "Messaging", "Networking", "Slate", "SlateCore", "TraceAnalysis", "TraceLog", "TraceInsights", "TraceInsightsCore", "TraceServices", "UdpMessaging", })
26 Если Target.bCompileAgainstEngine
28   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", })
```

<a id="sym-1868"></a>

## TcpMessaging

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/TcpMessaging.Build.cs, строка 7 · method

```
TcpMessaging(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Messaging", })
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Networking", "Serialization", "Sockets", })
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", "MessagingCommon", })
34 Вызывает PrivateIncludePaths.AddRange( new string[] { "TcpMessaging/Private/Settings", "TcpMessaging/Private/Transport", })
40 Если Target.bCompileAgainstEditor
42   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Settings", })
47   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", })
```

<a id="sym-1869"></a>

## UdpMessaging

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/UdpMessaging.Build.cs, строка 7 · method

```
UdpMessaging(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Networking", "AtomicQueue" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Json", "Cbor", "Messaging", "Projects", "Serialization", "TraceLog", "Sockets" })
29 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessagingCommon", })
34 Если Target.bCompileAgainstEditor
36   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Settings", })
41   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", })
46   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "EditorStyle", "Engine", "InputCore", "PropertyEditor", "Slate", "SlateCore", "UnrealEd" })
```

<a id="sym-1870"></a>

## MetaHumanAnimationSerialization

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/MetaHumanAnimationSerialization.Build.cs, строка 7 · method

```
MetaHumanAnimationSerialization(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "Core", })
```

<a id="sym-1871"></a>

## MetaHumanAnimationSerializationEditor

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerializationEditor/MetaHumanAnimationSerializationEditor.Build.cs, строка 7 · method

```
MetaHumanAnimationSerializationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "Core", "MetaHumanAnimationSerialization", })
```

<a id="sym-1872"></a>

## MeshTrackerInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/MeshTrackerInterface.build.cs, строка 7 · method

```
MeshTrackerInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "CoreUObject", "Projects", } )
```

<a id="sym-1873"></a>

## MetaHumanBatchProcessor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/MetaHumanBatchProcessor.build.cs, строка 7 · method

```
MetaHumanBatchProcessor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange(new string[] { // ... add public include paths required here ... })
17 Вызывает PrivateIncludePaths.AddRange(new string[] { // ... add other private include paths required here ... })
22 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", })
28 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "MetaHumanCore", "MetaHumanPerformance", "MetaHumanPipelineCore", "MetaHumanPipeline", "MetaHumanCoreTech", "MetaHumanCoreTechLib", "MetaHumanSpeech2Face" })
40 Если Target.bBuildEditor == true
42   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetDefinition", "AudioEditor", "SlateCore", "Slate", "ToolMenus", "ContentBrowser", "ContentBrowserData", "UnrealEd" })
```

<a id="sym-1874"></a>

## MetaHumanCaptureDataEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/MetaHumanCaptureDataEditor.Build.cs, строка 7 · method

```
MetaHumanCaptureDataEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "MetaHumanCoreEditor", "CaptureDataCore", "CaptureDataEditor", "SlateCore", "Slate", "InputCore", "Engine" })
29 Если Target.Type == TargetType.Editor
34   Вызывает PrivateDependencyModuleNames.Add("MetaHumanImageViewerEditor")
```

<a id="sym-1875"></a>

## MetaHumanCaptureProtocolStack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/MetaHumanCaptureProtocolStack.Build.cs, строка 8 · method

```
MetaHumanCaptureProtocolStack(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicIncludePaths.AddRange(new string[] { // ... add public include paths required here ... })
18 Вызывает PrivateIncludePaths.AddRange(new string[] { // ... add other private include paths required here ... })
23 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "MetaHumanCaptureUtils" })
29 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "Json", "JsonUtilities", "Sockets", "Networking", "UnrealEd" })
```

<a id="sym-1876"></a>

## MetaHumanCaptureSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/MetaHumanCaptureSource.Build.cs, строка 7 · method

```
MetaHumanCaptureSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–65

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "ImgMedia", "Engine", "MetaHumanCaptureUtils", "CaptureDataCore" })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AudioEditor", "UnrealEd", "DesktopWidgets", "Slate", "SlateCore", "Json", "AssetDefinition", "CameraCalibrationCore", "OodleDataCompression", "MetaHumanCaptureData", "MetaHumanCore", "MetaHumanCoreEditor", "MetaHumanPipelineCore", "MetaHumanPipeline", "MetaHumanCaptureProtocolStack", "ImageWriteQueue", "RenderCore", "NNE", "MetaHumanFaceContourTracker", "InputCore", "CaptureDataUtils" })
44 Если Target.Platform == UnrealTargetPlatform.Win64
48   Вызывает PublicDelayLoadDLLs.AddRange(new[] { "mf.dll", "mfplat.dll", "mfreadwrite.dll", "propsys.dll" })
52   Вызывает PublicSystemLibraries.AddRange(new[] { "mf.lib", "mfplat.lib", "mfreadwrite.lib", "mfuuid.lib", "propsys.lib" })
58 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || Target.Platform == UnrealTargetPlatform.Mac || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
62   Вызывает PublicDefinitions.Add("WITH_LIBJPEGTURBO=1")
63   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "LibJpegTurbo")
```

<a id="sym-1877"></a>

## MetaHumanCaptureUtils

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureUtils/MetaHumanCaptureUtils.Build.cs, строка 7 · method

```
MetaHumanCaptureUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicIncludePaths.AddRange(new string[] { // ... add public include paths required here ... })
15 Вызывает PrivateIncludePaths.AddRange(new string[] { // ... add other private include paths required here ... })
20 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", })
27 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { })
```

<a id="sym-1878"></a>

## MetaHumanConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanConfig/MetaHumanConfig.Build.cs, строка 7 · method

```
MetaHumanConfig(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Projects", "Slate", "SlateCore", "PlatformCrypto", "PlatformCryptoContext", "PlatformCryptoTypes", "MetaHumanCaptureData", "MeshTrackerInterface", "MetaHumanCore", "Engine", "RigLogicModule", "CaptureDataCore", "MetaHumanCoreTech", })
32 Если Target.bBuildEditor
34   Вызывает PrivateDependencyModuleNames.Add("MetaHumanCoreTechLib")
```

<a id="sym-1879"></a>

## MetaHumanConfigEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanConfigEditor/MetaHumanConfigEditor.Build.cs, строка 7 · method

```
MetaHumanConfigEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "UnrealEd", "AssetDefinition", "SlateCore", "Slate", "PropertyEditor", "InputCore", "MetaHumanConfig", "MetaHumanCoreEditor", })
```

<a id="sym-1880"></a>

## MetaHumanControlsConversionTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanControlsConversionTest/MetaHumanControlsConversionTest.Build.cs, строка 7 · method

```
MetaHumanControlsConversionTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PublicIncludePaths.AddRange(new string[] { // ... add public include paths required here ... })
15 Вызывает PrivateIncludePaths.AddRange(new string[] { })
19 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
23 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "MetaHumanCore", "MetaHumanCoreTech", "MetaHumanConfig", "RigLogicModule", "Json", "Projects", "MeshTrackerInterface", "MetaHumanSDKRuntime", })
```

<a id="sym-1881"></a>

## MetaHumanCore

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCore/MetaHumanCore.Build.cs, строка 7 · method

```
MetaHumanCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "RigLogicLib", "RigLogicModule", "CaptureDataCore", "MetaHumanCoreTech", })
22 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Slate", "SlateCore", "Projects", "ImgMedia", "Json", "JsonUtilities", "CameraCalibrationCore", "RHI", })
34 Если Target.Type == TargetType.Editor
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
39 Вызывает PrivateDefinitions.Add("CORE_BUILD_SHARED")
```

<a id="sym-1882"></a>

## MetaHumanCoreEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCoreEditor/MetaHumanCoreEditor.Build.cs, строка 7 · method

```
MetaHumanCoreEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "UnrealEd", "Engine", "AssetDefinition", "RigLogicModule", "PropertyEditor", "Slate", "SlateCore", "InputCore", "MetaHumanCore", "CaptureDataCore", "CaptureDataEditor" })
```

<a id="sym-1883"></a>

## MetaHumanDepthGenerator

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanDepthGenerator/MetaHumanDepthGenerator.Build.cs, строка 7 · method

```
MetaHumanDepthGenerator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "CaptureDataCore" })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "SlateCore", "Slate", "MetaHumanCore", "MetaHumanPipelineCore", "MetaHumanPipeline", "MetaHumanCaptureSource", "CameraCalibrationCore", "ImgMedia", "CaptureDataEditor", "CaptureDataUtils", "MetaHumanCaptureData", "MeshTrackerInterface" })
32 Если Target.bBuildEditor == true
34   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ToolMenus", "ToolWidgets", "ContentBrowser", "ContentBrowserData", "UnrealEd" })
```

<a id="sym-1884"></a>

## MetaHumanFaceAnimationSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceAnimationSolver/MetaHumanFaceAnimationSolver.Build.cs, строка 7 · method

```
MetaHumanFaceAnimationSolver(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "Projects", "Json", "Slate", "SlateCore", "MetaHumanConfig", })
```

<a id="sym-1885"></a>

## MetaHumanFaceAnimationSolverEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceAnimationSolverEditor/MetaHumanFaceAnimationSolverEditor.Build.cs, строка 7 · method

```
MetaHumanFaceAnimationSolverEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "UnrealEd", "AssetDefinition", "SlateCore", "Slate", "PropertyEditor", "MetaHumanFaceAnimationSolver", "MetaHumanCoreEditor", "MetaHumanConfig", "MetaHumanConfigEditor", })
```

<a id="sym-1886"></a>

## MetaHumanFaceContourTracker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceContourTracker/MetaHumanFaceContourTracker.Build.cs, строка 7 · method

```
MetaHumanFaceContourTracker(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "NNE", })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "Slate", "SlateCore", "Projects", "MetaHumanCore", })
```

<a id="sym-1887"></a>

## MetaHumanFaceContourTrackerEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceContourTrackerEditor/MetaHumanFaceContourTrackerEditor.Build.cs, строка 8 · method

```
MetaHumanFaceContourTrackerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "UnrealEd", "AssetDefinition", "MetaHumanCoreEditor", "MetaHumanFaceContourTracker", "MetaHumanCore", })
```

<a id="sym-1888"></a>

## MetaHumanFaceFittingSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/MetaHumanFaceFittingSolver.Build.cs, строка 7 · method

```
MetaHumanFaceFittingSolver(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "Projects", "Json", "Slate", "SlateCore", "MetaHumanFaceAnimationSolver", "MetaHumanConfig", })
```

<a id="sym-1889"></a>

## MetaHumanFaceFittingSolverEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/MetaHumanFaceFittingSolverEditor.Build.cs, строка 7 · method

```
MetaHumanFaceFittingSolverEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "UnrealEd", "AssetDefinition", "SlateCore", "Slate", "PropertyEditor", "MetaHumanFaceFittingSolver", "MetaHumanCoreEditor", "MetaHumanConfig", "MetaHumanConfigEditor", })
```

<a id="sym-1890"></a>

## MetaHumanFootageIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/MetaHumanFootageIngest.Build.cs, строка 7 · method

```
MetaHumanFootageIngest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Объявляет — bool bIsUEFN = ((Target.Name == "UnrealEditorFortnite") || (Target.Name == "FortniteContentWorker"));
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", })
17 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Slate", "SlateCore", "ContentBrowserData", "CoreUObject", "Engine", "UnrealEd", "InputCore", "MetaHumanCore", "ToolMenus", "ToolWidgets", "EditorStyle", "Projects", "PropertyEditor", "ImgMedia", "Json", "Sockets", "Networking", "GeometryCore", "GeometryFramework", "MeshDescription", "StaticMeshDescription", "MetaHumanCaptureSource", "MetaHumanCaptureData", "MetaHumanCaptureUtils", "MetaHumanCoreEditor", "CaptureDataCore", "MeshTrackerInterface", "WorkspaceMenuStructure", "CaptureDataUtils", "LauncherPlatform", "LiveLinkHubEditor" })
52 Вызывает PrivateDefinitions.Add("HIDE_MAIN_MENU")
54 Если !bIsUEFN
56   Вызывает PrivateDefinitions.Add("SHOW_CAPTURE_SOURCE_FILTER")
```

<a id="sym-1891"></a>

## MetaHumanIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/MetaHumanIdentity.Build.cs, строка 7 · method

```
MetaHumanIdentity(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "SlateCore", "GeometryFramework", "MetaHumanCore", "MetaHumanCaptureData", "MetaHumanPipelineCore", "MetaHumanCoreTechLib", "Json", })
22 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "ImgMedia", "GeometryCore", "RigLogicModule", "MeshConversion", "MeshDescription", "SkeletalMeshDescription", "StaticMeshDescription", "Projects", "JsonUtilities", "MetaHumanFaceContourTracker", "MetaHumanFaceFittingSolver", "MetaHumanFaceAnimationSolver", "MetaHumanConfig", "MetaHumanPipeline", "CameraCalibrationCore", "InterchangeDNA", "CaptureDataCore", "MetaHumanCoreTech", })
45 Если Target.Type == TargetType.Editor
47   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
48   Вызывает PrivateDependencyModuleNames.Add("SkeletalMeshUtilitiesCommon")
49   Вызывает PrivateDependencyModuleNames.Add("Slate")
50   Вызывает PrivateDependencyModuleNames.Add("ControlRigDeveloper")
51   Вызывает PrivateDependencyModuleNames.Add("MetaHumanCaptureDataEditor")
52   Вызывает PublicDependencyModuleNames.Add("MetaHumanSDKEditor")
```

<a id="sym-1892"></a>

## MetaHumanIdentityEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/MetaHumanIdentityEditor.Build.cs, строка 7 · method

```
MetaHumanIdentityEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "Projects", "Sequencer", "MediaAssets", "ImgMedia", "DesktopPlatform", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "MovieScene", "GeometryFramework", "GeometryCore", "MeshConversion", "AdvancedPreviewScene", "InputCore", "ControlRigDeveloper", "RigVMDeveloper", "RigLogicModule", "AnimGraph", "ControlRig", "AssetDefinition", "SkeletalMeshDescription", "NNE", "ImageCore", "MetaHumanCore", "MetaHumanCoreEditor", "MetaHumanFaceContourTracker", "MetaHumanFaceFittingSolver", "MetaHumanImageViewerEditor", "MetaHumanCaptureData", "MetaHumanCaptureDataEditor", "MetaHumanPipeline", "MetaHumanSequencer", "MetaHumanIdentity", "MetaHumanToolkit", "MetaHumanPlatform", "CaptureDataCore", "MetaHumanCaptureUtils", "CaptureDataUtils", "MetaHumanCoreTechLib", "MetaHumanCoreTech", "MetaHumanSDKEditor" })
```

<a id="sym-1893"></a>

## MetaHumanImageViewerEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/MetaHumanImageViewerEditor.Build.cs, строка 7 · method

```
MetaHumanImageViewerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "EditorStyle", "SlateCore", "MediaAssets", "ProceduralMeshComponent", "MetaHumanImageViewer", "MetaHumanCore", "MetaHumanCoreTech" })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "Slate", "InputCore", "EditorStyle", "UnrealEd", "CaptureDataCore", "MetaHumanCoreEditor", })
```

<a id="sym-1894"></a>

## MetaHumanPerformance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/MetaHumanPerformance.Build.cs, строка 7 · method

```
MetaHumanPerformance(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–95

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "MetaHumanCaptureData", "MetaHumanPipelineCore", "MetaHumanPipeline", "MetaHumanCoreTech", "MetaHumanCoreTechLib", "MetaHumanBodyTrackerInterface", })
21 Если Target.bBuildEditor == true
23   Вызывает PublicDependencyModuleNames.AddRange(new string[] { "MetaHumanCoreEditor", "CaptureDataEditor" })
28   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd", "ToolWidgets", })
35 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Slate", "SlateCore", "InputCore", "EditorFramework", "MovieSceneTools", "MediaCompositing", "MediaCompositingEditor", "CinematicCamera", "MediaAssets", "AnimationCore", "Sequencer", "LevelSequence", "LevelSequenceEditor", "MovieScene", "MovieSceneTracks", "ImgMedia", "ToolMenus", "ControlRig", "ControlRigDeveloper", "ControlRigEditor", "RigLogicModule", "RigVM", "RigVMDeveloper", "Projects", "PropertyEditor", "NNE", "InteractiveToolsFramework", "EditorInteractiveToolsFramework", "AdvancedPreviewScene", "AssetDefinition", "CameraCalibrationCore", "LensComponent", "ContentBrowserData", "IKRig", "PerformanceCaptureCore", "MetaHumanCore", "MetaHumanCoreEditor", "MetaHumanImageViewer", "MetaHumanImageViewerEditor", "MetaHumanIdentity", "MetaHumanIdentityEditor", "MetaHumanSequencer", "MetaHumanToolkit", "MetaHumanFaceContourTracker", "MetaHumanFaceAnimationSolver", "MetaHumanCaptureDataEditor", "MetaHumanPlatform", "CaptureDataCore", "MetaHumanCaptureUtils", "CaptureDataUtils", "AudioPlatformConfiguration", "MetaHumanSpeech2Face", "SpeechAnimationSolver", "MetaHumanBodyTrackerInterface", "EditorScriptingUtilities", "OutputLog" })
```

<a id="sym-1895"></a>

## MetaHumanPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/MetaHumanPipeline.Build.cs, строка 7 · method

```
MetaHumanPipeline(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Eigen", "MetaHumanCore", "MetaHumanSpeech2Face", "MetaHumanCoreTech", "MetaHumanCoreTechLib", "MetaHumanPipelineCore", "MeshTrackerInterface", })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "ModelingOperators", "NNE", "Engine", "Json", "AudioPlatformConfiguration", "MetaHumanCaptureData", "GeometryCore", "Projects", "RenderCore", "MetaHumanConfig", "MetaHumanFaceAnimationSolver", "MetaHumanPlatform", "CaptureDataCore", })
37 Если Target.Type == TargetType.Editor
39   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-1896"></a>

## MetaHumanPlatform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/MetaHumanPlatform.Build.cs, строка 7 · method

```
MetaHumanPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MeshTrackerInterface", "MetaHumanCore", "RHI", })
21 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
23   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "D3D12RHI", "DX12" })
30 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Linux)
32   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "VulkanRHI", })
38 Если Target.Platform == UnrealTargetPlatform.Mac
40   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MetalRHI", })
```

<a id="sym-1897"></a>

## MetaHumanSequencer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/MetaHumanSequencer.Build.cs, строка 7 · method

```
MetaHumanSequencer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "MovieScene", "MediaCompositing", "MovieSceneTools", "MovieSceneTracks", "Sequencer", "CaptureDataCore" })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "UnrealEd", "ModelingOperators", "GeometryCore", "Slate", "SlateCore", "MediaCompositingEditor", "MediaAssets", "ImgMedia", "ToolMenus", "Persona", "ControlRig", "MetaHumanCaptureData", "MetaHumanCore", })
```

<a id="sym-1898"></a>

## MetaHumanSpeech2Face

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/MetaHumanSpeech2Face.Build.cs, строка 7 · method

```
MetaHumanSpeech2Face(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "ControlRig" })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "Json", "JsonUtilities", "NNE", "AudioPlatformConfiguration", "Projects", "Slate", "SlateCore", "MovieScene", "MovieSceneTracks", "LevelSequence", "AssetRegistry", "MetaHumanCore", "SignalProcessing", "MetaHumanCoreTech", "SpeechAnimationSolver", })
36 Если Target.bBuildEditor == true
38   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ToolMenus", "ContentBrowser", "UnrealEd" })
```

<a id="sym-1899"></a>

## MetaHumanToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/MetaHumanToolkit.Build.cs, строка 7 · method

```
MetaHumanToolkit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "UnrealEd", "Slate", "SlateCore", "AdvancedPreviewScene", "MovieScene", "Sequencer", "ImgMedia", "MovieSceneTracks", "MetaHumanCaptureData", "MetaHumanImageViewer", "MetaHumanImageViewerEditor", "MetaHumanSequencer", })
27 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "InputCore", "ToolMenus", "PropertyEditor", "Projects", "MediaAssets", "ProceduralMeshComponent", "RenderCore", "MetaHumanCore", "CaptureDataCore" })
```

<a id="sym-1900"></a>

## MetaHumanCalibrationCore

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/MetaHumanCalibrationCore.Build.cs, строка 7 · method

```
MetaHumanCalibrationCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Записывает в ShortName значение "MHCalibCore"
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "CaptureDataCore" })
18 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MetaHumanCalibrationLib", "MetaHumanCaptureData", "CaptureDataEditor", "CaptureDataUtils", "SlateCore", "Slate", "ImageWrapper", "ImgMedia", "ImageCore", "CaptureUtils", "MetaHumanImageViewer", "SequencerWidgets", "Projects", "InputCore", "OutputLog", "Json", "JsonUtilities", "WorkspaceMenuStructure", "SettingsEditor", "OpenCVHelper", "OpenCV" })
42 Если Target.bBuildEditor
44   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ToolMenus", "ToolWidgets", "ContentBrowser", "UnrealEd" })
```

<a id="sym-1901"></a>

## MetaHumanCalibrationGenerator

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/MetaHumanCalibrationGenerator.Build.cs, строка 7 · method

```
MetaHumanCalibrationGenerator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Записывает в ShortName значение "MHCalibGenerator"
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "CaptureDataCore" })
18 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MetaHumanCalibrationLib", "MetaHumanCalibrationCore", "CaptureDataEditor", "CaptureDataUtils", "SlateCore", "Slate", "ImageWrapper", "ImgMedia", "ImageCore", "CaptureUtils", "MetaHumanImageViewer", "SequencerWidgets", "Projects", "InputCore", "OutputLog", "Json", "JsonUtilities", "WorkspaceMenuStructure", "SettingsEditor", "OpenCVHelper", "OpenCV" })
42 Если Target.bBuildEditor
44   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ToolMenus", "ToolWidgets", "ContentBrowser", "UnrealEd" })
```

<a id="sym-1902"></a>

## MetaHumanCalibrationLib

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/MetaHumanCalibrationLib.Build.cs, строка 8 · method

```
MetaHumanCalibrationLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–59

```
10 Записывает в IWYUSupport значение IWYUSupport.None
11 Записывает в CppCompileWarningSettings.UndefinedIdentifierWarningLevel значение WarningLevel.Off
12 Записывает в CppCompileWarningSettings.ShadowVariableWarningLevel значение WarningLevel.Warning
13 Записывает в bUseUnity значение false
15 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
18 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "OpenCVHelper", "OpenCV", "ImageCore", "Eigen", "CaptureDataCore", "RigLogicLib" })
29 Если Target.Type == TargetType.Editor
31   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
34 Вызывает PrivateIncludePaths.AddRange(new string[] { Path.Combine(ModuleDirectory, "Private/api"), Path.Combine(ModuleDirectory, "Private/carbon/include"), Path.Combine(ModuleDirectory, "Private/nls/include"), Path.Combine(ModuleDirectory, "Private/calib/include"), Path.Combine(ModuleDirectory, "Private/rig/include"), Path.Combine(ModuleDirectory, "Private/robustfeaturematcher/include"), Path.Combine(ModuleDirectory, "Private/resourceloader/include") })
45 Вызывает PrivateDefinitions.Add("TITAN_DYNAMIC_API")
46 Вызывает PrivateDefinitions.Add("CALIB_DYNAMIC_API")
47 Вызывает PrivateDefinitions.Add("EIGEN_MPL2_ONLY")
48 Вызывает PrivateDefinitions.Add("TITAN_NAMESPACE=calibrationlib::epic::nls")
49 Вызывает PrivateDefinitions.Add("TITAN_API_NAMESPACE=calibrationlib::titan::api")
51 Вызывает PrivateDefinitions.Add("CARBON_ENABLE_SSE=0")
52 Вызывает PrivateDefinitions.Add("CARBON_ENABLE_AVX=0")
55 Записывает в bEnableExceptions значение true
58 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-1903"></a>

## MetaHumanCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/MetaHumanCharacter.Build.cs, строка 8 · method

```
MetaHumanCharacter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–24

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в bAllowUETypesInNamespaces значение true
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "ImageCore", "MetaHumanCharacterPalette", "MetaHumanSDKRuntime", "Projects", "SlateCore" })
```

<a id="sym-1904"></a>

## MetaHumanCharacterEditor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/MetaHumanCharacterEditor.Build.cs, строка 8 · method

```
MetaHumanCharacterEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–124

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "MetaHumanCoreTechLib", "RigLogicModule", "MetaHumanSDKEditor", "MetaHumanCoreTech", "MetaHumanCharacter", "ScriptableToolsFramework", "InteractiveToolsFramework" })
24 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "ApplicationCore", "UnrealEd", "Engine", "EngineSettings", "SlateCore", "Slate", "InputCore", "Projects", "AppFramework", "AssetDefinition", "AssetTools", "AssetRegistry", "AnimGraph", "AnimGraphRuntime", "DataflowEngine", "BlueprintGraph", "EditorFramework", "EditorInteractiveToolsFramework", "ToolMenus", "ToolWidgets", "StatusBar", "ModelingComponents", "ModelingComponentsEditorOnly", "GeometryCore", "EditorScriptingUtilities", "EditorSubsystem", "PropertyEditor", "ImageCore", "RigLogicLib", "WidgetRegistration", "DeveloperSettings", "GeometryFramework", "ContentBrowser", "ContentBrowserData", "Kismet", "EditorWidgets", "DesktopWidgets", "KismetWidgets", "ClassViewer", "SkeletalMeshDescription", "SkeletalMeshUtilitiesCommon", "DNACalibModule", "PerformanceCaptureCore", "IKRig", "RigVM", "RigVMEditor", "RigVMDeveloper", "ControlRigDeveloper", "ControlRigEditor", "ControlRig", "DirectoryWatcher", "HairStrandsCore", "ChaosClothAssetEngine", "ChaosOutfitAssetEngine", "MeshDescription", "MessageLog", "DerivedDataCache", "Json", "TextureUtilitiesCommon", "StaticMeshDescription", "MetaHumanIdentity", "MetaHumanConfig", "MetaHumanCore", "MetaHumanPipeline", "MetaHumanPipelineCore", "MetaHumanFaceContourTracker", "MetaHumanCharacterPalette", "MetaHumanCharacterPaletteEditor", "MetaHumanDefaultPipeline", "MetaHumanSDKEditor", "InterchangeDNA", "HTTP", "MetaHumanSDKRuntime", "PhysicsCore", "LiveLinkInterface", "AnimGraphRuntime", "GeometryScriptingCore", "GeometryScriptingEditor", "RenderCore", "TargetPlatform", "RHI", "CommonMenuExtensions", "ControlRigDeveloper", "LauncherPlatform", "TextureGraph", "FileUtilities", "JsonUtilities", "RigLogicLib", "MeshConversion", "LevelSequence", "LevelSequenceEditor", "StructUtilsEditor", "MetaHumanImageViewerEditor", "MetaHumanImageViewer", "SourceControl" })
```

<a id="sym-1905"></a>

## MetaHumanCharacterMigrationEditor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/MetaHumanCharacterMigrationEditor.Build.cs, строка 8 · method

```
MetaHumanCharacterMigrationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
17 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "SlateCore", "Slate", "ToolWidgets", "Json", "JsonUtilities", "AssetTools", "HairStrandsCore", "RigLogicModule", "MetaHumanSDKRuntime", "MetaHumanSDKEditor", "MetaHumanCharacter", "MetaHumanCharacterEditor", "MetaHumanCharacterPalette", "MetaHumanCharacterPaletteEditor", "MetaHumanDefaultPipeline" })
```

<a id="sym-1906"></a>

## MetaHumanCharacterPalette

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/MetaHumanCharacterPalette.Build.cs, строка 8 · method

```
MetaHumanCharacterPalette(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–33

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "DeveloperSettings", "MetaHumanSDKRuntime", })
21 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { })
26 Если Target.bCompileAgainstEditor
28   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd" })
```

<a id="sym-1907"></a>

## MetaHumanCharacterPaletteEditor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/MetaHumanCharacterPaletteEditor.Build.cs, строка 8 · method

```
MetaHumanCharacterPaletteEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–43

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
17 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "UnrealEd", "Engine", "SlateCore", "Slate", "InputCore", "Projects", "AssetDefinition", "AdvancedPreviewScene", "EditorFramework", "InteractiveToolsFramework", "EditorInteractiveToolsFramework", "ToolMenus", "PropertyEditor", "ContentBrowser", "MessageLog", "ToolWidgets", "Analytics", "EngineSettings", "MetaHumanCharacterPalette", "MetaHumanSDKEditor", })
```

<a id="sym-1908"></a>

## MetaHumanDefaultEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanDefaultEditorPipeline/MetaHumanDefaultEditorPipeline.Build.cs, строка 8 · method

```
MetaHumanDefaultEditorPipeline(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–62

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "HairStrandsCore", "ChaosClothAssetEngine", "ChaosOutfitAssetEngine", "MetaHumanCharacter", "MetaHumanCharacterEditor", "MetaHumanCharacterPalette", "MetaHumanCharacterPaletteEditor", "MetaHumanDefaultPipeline", "MetaHumanSDKRuntime", "MetaHumanCoreTech", "TextureGraph", })
30 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MetaHumanCoreTechLib", "UnrealEd", "SlateCore", "Slate", "Kismet", "SubobjectDataInterface", "DataflowEngine", "MetaHumanSDKEditor", "PerformanceCaptureCore", "IKRig", "FileUtilities", "RigLogicModule", "Projects", "RenderCore", "AssetTools", "MaterialEditor", "Json", "PluginUtils", "RigLogicModule", "ControlRigDeveloper", "EditorScriptingUtilities", "Blutility", "GeometryScriptingCore", "SkeletalMeshUtilitiesCommon", "ImageCore", "MeshBoneReduction", "MeshUtilities", "EditorWidgets", "PropertyEditor" })
```

<a id="sym-1909"></a>

## MetaHumanDefaultPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanDefaultPipeline/MetaHumanDefaultPipeline.Build.cs, строка 8 · method

```
MetaHumanDefaultPipeline(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "HairStrandsCore", "ChaosClothAssetEngine", "ChaosOutfitAssetEngine", "MetaHumanCharacter", "MetaHumanCharacterPalette", })
24 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { })
```

<a id="sym-1910"></a>

## MetaHumanBodyTrackerInterface

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanBodyTrackerInterface/MetaHumanBodyTrackerInterface.Build.cs, строка 7 · method

```
MetaHumanBodyTrackerInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CaptureDataCore", })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "MetaHumanCoreTech", "MetaHumanPipelineCore", })
```

<a id="sym-1911"></a>

## MetaHumanCaptureData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCaptureData/MetaHumanCaptureData.Build.cs, строка 7 · method

```
MetaHumanCaptureData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CaptureDataCore", "ImgMedia" })
20 Если Target.Type == TargetType.Editor
25   Вызывает PrivateDependencyModuleNames.Add("MetaHumanImageViewer")
26   Вызывает PrivateDependencyModuleNames.Add("DirectoryWatcher")
```

<a id="sym-1912"></a>

## MetaHumanCoreTech

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTech/MetaHumanCoreTech.Build.cs, строка 7 · method

```
MetaHumanCoreTech(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "SpeechAnimationSolver", })
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Projects", "Slate", "SlateCore", })
```

<a id="sym-1913"></a>

## MetaHumanCoreTechLib

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/MetaHumanCoreTechLib.Build.cs, строка 8 · method

```
MetaHumanCoreTechLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–76

```
10 Записывает в IWYUSupport значение IWYUSupport.None
11 Записывает в CppCompileWarningSettings.UndefinedIdentifierWarningLevel значение WarningLevel.Off
12 Записывает в CppCompileWarningSettings.ShadowVariableWarningLevel значение WarningLevel.Warning
13 Записывает в bUseUnity значение false
15 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Eigen", "RigLogicLib", "RigLogicModule", "MetaHumanSDKRuntime", })
22 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Projects", "Json", "ImageCore", "CaptureDataCore", "MetaHumanCoreTech", "simde" })
34 Если Target.Type == TargetType.Editor
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
44 Вызывает PrivateIncludePaths.AddRange(new string[] { Path.Combine(ModuleDirectory, "Private/api"), Path.Combine(ModuleDirectory, "Private/bodyshapeeditor/include"), Path.Combine(ModuleDirectory, "Private/carbon/include"), Path.Combine(ModuleDirectory, "Private/nls/include"), Path.Combine(ModuleDirectory, "Private/nrr/include"), Path.Combine(ModuleDirectory, "Private/rig/include"), Path.Combine(ModuleDirectory, "Private/rigcalibration_core/include"), Path.Combine(ModuleDirectory, "Private/texture_synthesis/include"), Path.Combine(ModuleDirectory, "Private/rigmorpher/include"), Path.Combine(ModuleDirectory, "Private/conformer/include"), Path.Combine(ModuleDirectory, "Private/resourceloader/include"), })
59 Вызывает PrivateDefinitions.Add("TITAN_DYNAMIC_API")
60 Вызывает PrivateDefinitions.Add("LOG_INTEGRATION")
61 Вызывает PrivateDefinitions.Add("EIGEN_MPL2_ONLY")
62 Вызывает PrivateDefinitions.Add("TITAN_NAMESPACE=coretechlib::epic::nls")
63 Вызывает PrivateDefinitions.Add("TITAN_API_NAMESPACE=coretechlib::titan::api")
65 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Desktop)
67   Вызывает PrivateDefinitions.Add("CARBON_ENABLE_SSE=1")
68   Вызывает PrivateDefinitions.Add("CARBON_ENABLE_AVX=0")
72 Записывает в bEnableExceptions значение true
75 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-1914"></a>

## MetaHumanImageViewer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/MetaHumanImageViewer.Build.cs, строка 7 · method

```
MetaHumanImageViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "SlateCore", "Slate", "InputCore", "MetaHumanCoreTech" })
```

<a id="sym-1915"></a>

## MetaHumanPipelineCore

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/MetaHumanPipelineCore.Build.cs, строка 7 · method

```
MetaHumanPipelineCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Объявляет — bool bUseOpenCV = false;
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Eigen", })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "EventLoop", "ModelingOperators", "NNE", "SpeechAnimationSolver", "AudioPlatformConfiguration", "CaptureDataCore", "MetaHumanCoreTech", "MetaHumanCaptureData", "Projects" })
30 Если Target.Type == TargetType.Editor
32   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
35 Если bUseOpenCV
37   Вызывает PrivateDefinitions.Add("USE_OPENCV")
38   Вызывает PrivateDependencyModuleNames.Add("OpenCVHelper")
39   Вызывает PrivateDependencyModuleNames.Add("OpenCV")
```

<a id="sym-1916"></a>

## MetaHumanCrowd

Plugins/MetaHuman/MetaHumanCrowd/Source/MetaHumanCrowd/MetaHumanCrowd.Build.cs, строка 9 · method

```
MetaHumanCrowd(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–55

```
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "MassAIBehavior", "MassActors", "MassCommon", "MassCore", "MassCrowd", "MassEntity", "MassLOD", "MassMovement", "MassCharacterTrajectory", "MassNavMeshNavigation", "MassNavigation", "MassRepresentation", "MassSimulation", "MassSpawner", "MeshDescription", "MetaHumanCharacter", "Mover", "MoverMassIntegration", "MetaHumanCharacterPalette", "MetaHumanDefaultPipeline", "NavigationSystem", "MassSmartObjects", "PropertyBindingUtils", "SmartObjectsModule", "StateTreeModule", })
46 Если Target.Configuration != UnrealTargetConfiguration.Shipping
48   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "SlateIM", "Slate", "SlateCore", })
```

<a id="sym-1917"></a>

## MetaHumanCrowdEditor

Plugins/MetaHuman/MetaHumanCrowd/Source/MetaHumanCrowdEditor/MetaHumanCrowdEditor.Build.cs, строка 9 · method

```
MetaHumanCrowdEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–52

```
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "AnimationBlueprintLibrary", "Core", "CoreUObject", "Engine", "ChaosClothAssetEngine", "ChaosOutfitAssetEngine", "DataflowEngine", "HairStrandsCore", "ImageCore", "MeshDescription", "MeshBoneReduction", "MetaHumanCharacter", "MetaHumanCharacterEditor", "MetaHumanCharacterPalette", "MetaHumanCharacterPaletteEditor", "MetaHumanDefaultPipeline", "MetaHumanDefaultEditorPipeline", "MetaHumanCrowd", "RHI", "RigLogicModule", "SkeletalMeshDescription", "SkeletalMeshModifiers", "SkeletalMeshUtilitiesCommon", "StaticMeshDescription", "DerivedDataCache", "DNACalibModule", })
43 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetTools", "ContentBrowser", "Slate", "SlateCore", "ToolWidgets", "UnrealEd", })
```

<a id="sym-1918"></a>

## LiveLinkFaceDiscovery

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceDiscovery/LiveLinkFaceDiscovery.Build.cs, строка 7 · method

```
LiveLinkFaceDiscovery(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CaptureProtocolStack", "CaptureUtils" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore" } )
```

<a id="sym-1919"></a>

## LiveLinkFaceSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/LiveLinkFaceSource.Build.cs, строка 8 · method

```
LiveLinkFaceSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–38

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "LiveLink", "LiveLinkInterface", "Slate", "SlateCore", "InputCore", "HTTP", "Json", "JsonUtilities", "Networking", "Sockets", "MetaHumanCoreTech", "MetaHumanLiveLinkSource", "CaptureProtocolStack", "CaptureUtils" } )
```

<a id="sym-1920"></a>

## LiveLinkFaceSourceEditor

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/LiveLinkFaceSourceEditor.Build.cs, строка 8 · method

```
LiveLinkFaceSourceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "LiveLinkInterface", "Slate", "SlateCore", "InputCore", "Sockets", "LiveLinkFaceSource", "LiveLinkFaceDiscovery", "CaptureProtocolStack", "CaptureUtils" })
```

<a id="sym-1921"></a>

## MetaHumanLiveLinkSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/MetaHumanLiveLinkSource.Build.cs, строка 8 · method

```
MetaHumanLiveLinkSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "LiveLinkInterface", "LiveLink", "Engine", })
18 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "RenderCore", "SlateCore", "Slate", "Projects", "MetaHumanCoreTech" })
```

<a id="sym-1922"></a>

## MetaHumanLiveLinkSourceEditor

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/MetaHumanLiveLinkSourceEditor.Build.cs, строка 8 · method

```
MetaHumanLiveLinkSourceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–26

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "LiveLinkInterface", "UnrealEd", })
17 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "MetaHumanLiveLinkSource", "MetaHumanCoreTech" })
```

<a id="sym-1923"></a>

## MetaHumanLocalLiveLinkSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/MetaHumanLocalLiveLinkSource.Build.cs, строка 8 · method

```
MetaHumanLocalLiveLinkSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–50

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "MetaHumanLiveLinkSource", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "LiveLink", "LiveLinkInterface", "MediaUtils", "MediaAssets", "MediaFrameworkUtilities", "MediaProfile", "SlateCore", "Slate", "InputCore", "UMG", "Engine", "AudioPlatformConfiguration", "MetaHumanPipelineCore", "MetaHumanImageViewer", "MetaHumanCoreTech", "SpeechAnimationSolver", })
37 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
39   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AudioMixerWasapi", })
44 Если Target.Type == TargetType.Editor
46   Вызывает PrivateDependencyModuleNames.Add("EditorWidgets")
47   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
48   Вызывает PrivateDependencyModuleNames.Add("PropertyEditor")
```

<a id="sym-1924"></a>

## MetaHumanLocalLiveLinkSourceEditor

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/MetaHumanLocalLiveLinkSourceEditor.Build.cs, строка 8 · method

```
MetaHumanLocalLiveLinkSourceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "LiveLinkInterface", "Slate", "SlateCore", "EditorStyle", "MetaHumanCoreTech", "MetaHumanImageViewer", "MetaHumanPipelineCore", "MetaHumanLocalLiveLinkSource", "MetaHumanLiveLinkSource", })
```

<a id="sym-1925"></a>

## InterchangeDNA

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/InterchangeDNA.Build.cs, строка 7 · method

```
InterchangeDNA(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InterchangeCore", "InterchangeCommon", "InterchangeEngine", "InterchangePipelines", "InterchangeImport", "InterchangeNodes", "LevelSequence", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "RigLogicLib", "ToolMenus" } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "RigLogicModule", "Projects", "ToolMenus", "ContentBrowser", "ContentBrowserData", "MetaHumanSDKEditor", "UnrealEd", "PhysicsUtilities" } )
```

<a id="sym-1926"></a>

## MetaHumanSDKEditor

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/MetaHumanSDKEditor.Build.cs, строка 7 · method

```
MetaHumanSDKEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–94

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
19 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
27 Вызывает PublicDependencyModuleNames.AddRange( new[] { "Core", "Engine", "MetaHumanSDKRuntime" // ... add other public dependencies that you statically link with here ... } )
38 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "AssetDefinition", "ApplicationCore", "BlueprintGraph", "ContentBrowser", "ControlRig", "ControlRigDeveloper", "CoreUObject", "DerivedDataCache", "EditorScriptingUtilities", "FileUtilities", "GeometryCore", "HTTP", "HairStrandsCore", "InputCore", "Json", "JsonUtilities", "MeshDescription", "StaticMeshDescription", "Projects", "RenderCore", "RigLogicModule", "RigLogicDeveloper", "RigVMDeveloper", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd" } )
73 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
81 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
83 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Protobuf")
85 Если Target.Type == TargetType.Editor
87   Вызывает PrivateDependencyModuleNames.AddRange( new[] { "EOSSDK", "EOSShared" } )
```

<a id="sym-1927"></a>

## MetaHumanSDKRuntime

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/MetaHumanSDKRuntime.Build.cs, строка 7 · method

```
MetaHumanSDKRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "AnimationCore", "AnimGraphRuntime", "ControlRig", "RigVM", } )
```

<a id="sym-1928"></a>

## ActorSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequence/ActorSequence.Build.cs, строка 7 · method

```
ActorSequence(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "TimeManagement", } )
```

<a id="sym-1929"></a>

## ActorSequenceEditor

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/ActorSequenceEditor.Build.cs, строка 7 · method

```
ActorSequenceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorSequence", "BlueprintGraph", "ClassViewer", "Core", "CoreUObject", "EditorFramework", "Engine", "InputCore", "Kismet", "MovieScene", "MovieSceneTools", "Sequencer", "Slate", "SlateCore", "SubobjectEditor", "SubobjectDataInterface", "UnrealEd", "TimeManagement", "ToolMenus" } )
33 Объявляет — var DynamicModuleNames = new string[] { "LevelEditor", "PropertyEditor", };
38 Перебор — foreach (var Name in DynamicModuleNames)
40   Вызывает PrivateIncludePathModuleNames.Add(Name)
41   Вызывает DynamicallyLoadedModuleNames.Add(Name)
```

<a id="sym-1930"></a>

## CinematicPrestreaming

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/CinematicPrestreaming.Build.cs, строка 7 · method

```
CinematicPrestreaming(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в ShortName значение "CinePrestream"
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MovieScene" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "RenderCore", "RHI" } )
```

<a id="sym-1931"></a>

## CinematicPrestreamingEditor

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/CinematicPrestreamingEditor.Build.cs, строка 7 · method

```
CinematicPrestreamingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в ShortName значение "CinePrestreamEd"
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CinematicPrestreaming", "LevelSequence", "MovieRenderPipelineCore", "MovieRenderPipelineRenderPasses", "MovieRenderPipelineEditor", "MovieScene", "SequencerCore", "Sequencer", "UnrealEd", "EditorSubsystem" } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "RenderCore", "Slate", "SlateCore", } )
```

<a id="sym-1932"></a>

## CustomizableSequencerTracks

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/CustomizableSequencerTracks.Build.cs, строка 7 · method

```
CustomizableSequencerTracks(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MovieScene", "SlateCore", } )
```

<a id="sym-1933"></a>

## CustomizableSequencerTracksEditor

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/CustomizableSequencerTracksEditor.Build.cs, строка 7 · method

```
CustomizableSequencerTracksEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Core", "CoreUObject", "CustomizableSequencerTracks", "EditorFramework", "MovieScene", "SequencerCore", "Sequencer", "SlateCore", "Slate", "UnrealEd", } )
28 Записывает в ShortName значение "CustomSeqTrEd"
```

<a id="sym-1934"></a>

## LevelSequenceEditor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/LevelSequenceEditor.Build.cs, строка 7 · method

```
LevelSequenceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–89

```
9 Вызывает PrivateIncludePaths.AddRange( new string[] { "../../../../Source/Editor/UnrealEd/Private", // TODO: Fix this, for now it's needed for the fbx exporter } )
15 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", "PlacementMode", } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SequencerScripting", "SequencerScriptingEditor", } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AppFramework", "LevelSequence", "BlueprintGraph", "CinematicCamera", "ClassViewer", "Constraints", "ContentBrowser", "Core", "CoreUObject", "CurveEditor", "EditorFramework", "EditorSubsystem", "Engine", "InputCore", "Kismet", "KismetCompiler", "LevelEditor", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "Projects", "PropertyEditor", "SequencerCore", "Sequencer", "Slate", "SlateCore", "SceneOutliner", "UnrealEd", "VREditor", "TimeManagement", "ToolMenus", "ToolWidgets", "AssetDefinition", "UniversalObjectLocator" } )
69 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "PlacementMode", "Settings", "MovieSceneCaptureDialog", "DesktopPlatform", } )
79 Вызывает PrivateIncludePaths.AddRange( new string[] { "LevelSequenceEditor/Private/AssetTools", "LevelSequenceEditor/Private/Factories", "LevelSequenceEditor/Private/Misc", "LevelSequenceEditor/Private/Styles", } )
88 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FBX")
```

<a id="sym-1935"></a>

## MoviePipelineMaskRenderPass

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/MoviePipelineMaskRenderPass.Build.cs, строка 7 · method

```
MoviePipelineMaskRenderPass(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Json", "ImageCore", "MovieScene", } )
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MovieRenderPipelineCore", "MovieRenderPipelineRenderPasses", "RenderCore", "RHI", "ActorLayerUtilities", "OpenColorIO", "SlateCore", } )
32 Если Target.bBuildEditor
34   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "UnrealEd" })
```

<a id="sym-1936"></a>

## MovieRenderPipelineCore

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/MovieRenderPipelineCore.Build.cs, строка 7 · method

```
MovieRenderPipelineCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–66

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "RenderCore", "RHI", "UMG", "Landscape", // To flush grass "AudioMixer", "NonRealtimeAudioRenderer", "Sockets", "Networking", "HTTP", "DeveloperSettings", "ClothingSystemRuntimeInterface", "Slate", "OpenColorIOWrapper", "ImageCore", "ChaosClothAssetEngine", "Renderer", } )
33 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SlateCore", "MovieScene", "MovieSceneTracks", "LevelSequence", "Engine", "ImageWriteQueue", // For debug tile writing "OpenColorIO", "CinematicCamera", "NamingTokens", } )
47 Если Target.bBuildEditor == true
49   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ClassViewer", "ContentBrowserData", "DataLayerEditor", "EditorWidgets", "Layers", "SceneOutliner", "UnrealEd", "SettingsEditor", "Slate", "SlateCore", })
64   Вызывает PublicDependencyModuleNames.Add("MovieSceneTools")
```

<a id="sym-1937"></a>

## MovieRenderPipelineEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/MovieRenderPipelineEditor.Build.cs, строка 7 · method

```
MovieRenderPipelineEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–90

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
16 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "TimeManagement", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "MovieRenderPipelineCore", "MovieRenderPipelineRenderPasses", "MovieRenderPipelineSettings", "Settings", "ContentBrowser", "PropertyEditor", "EditorWidgets", "EditorSubsystem", "FunctionalTesting", } )
41 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "CoreUObject", "Engine", "Kismet", "Slate", "SlateCore", "InputCore", "MovieSceneCaptureDialog", "MovieSceneCapture", "LevelSequence", "EditorFramework", "UnrealEd", "WorkspaceMenuStructure", "LevelSequenceEditor", "DeveloperSettings", "MessageLog", "Sequencer", "ToolMenus", "EditorStyle", "Json", "JsonUtilities", "ScreenShotComparisonTools", "AutomationMessages", "ToolWidgets", "ConsoleVariablesEditor", "GraphEditor", "StructUtilsEditor", "ApplicationCore", "KismetWidgets", "BlueprintGraph", "OpenColorIO", "OpenColorIOEditor", "Imath", // This and UEOpenExr are only required for use of UMovieGraphImageSequenceOutputNode. Ideally these are refactored "UEOpenExr", // out of the ImageSequenceOutputNode header at some point so these dependencies can be removed. "Projects", // For IPluginManager "NamingTokensUI", "CinematicCamera", } )
84 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1938"></a>

## MovieRenderPipelineMP4Encoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/MovieRenderPipelineMP4Encoder.Build.cs, строка 7 · method

```
MovieRenderPipelineMP4Encoder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MovieRenderPipelineCore", "MovieRenderPipelineSettings", "OpenColorIO", "SlateCore", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
26 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
28   Вызывает PublicDelayLoadDLLs.Add("mfreadwrite.dll")
29   Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
30   Вызывает PublicDelayLoadDLLs.Add("mfuuid.dll")
32   Вызывает PublicSystemLibraries.Add("mfreadwrite.lib")
33   Вызывает PublicSystemLibraries.Add("mfplat.lib")
34   Вызывает PublicSystemLibraries.Add("mfuuid.lib")
36   Вызывает PrivateIncludePaths.Add("MovieRenderPipelineMP4Encoder/Private/Windows/")
38 Иначе
38   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Linux)
40     Вызывает PrivateIncludePaths.Add("MovieRenderPipelineMP4Encoder/Private/GenericPlatform/")
42   Иначе
42     Если Target.Platform.IsInGroup(UnrealPlatformGroup.Apple)
44       Вызывает PrivateIncludePaths.Add("MovieRenderPipelineMP4Encoder/Private/GenericPlatform/")
```

<a id="sym-1939"></a>

## MovieRenderPipelineRenderPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/MovieRenderPipelineRenderPasses.Build.cs, строка 7 · method

```
MovieRenderPipelineRenderPasses(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Записывает в bEnableExceptions значение true
10 Записывает в bDisableAutoRTFMInstrumentation значение true
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ImageWriteQueue", "SignalProcessing", // Needed for wave writer. "AudioMixer", "Imath", "UEOpenExr", // Needed for multilayer EXRs "UEOpenExrRTTI", // Needed for EXR metadata "ImageWrapper", "CinematicCamera", // For metadata "MovieRenderPipelineSettings", // For settings "MovieScene", "Slate", "SlateCore", "ImageCore", "OpenColorIOWrapper", } )
34 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MovieRenderPipelineCore", "Renderer", "RenderCore", "RHI", "OpenColorIO", "ActorLayerUtilities", // For Layering } )
46 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
```

<a id="sym-1940"></a>

## MovieRenderPipelineSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/MovieRenderPipelineSettings.Build.cs, строка 7 · method

```
MovieRenderPipelineSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NonRealtimeAudioRenderer", "AudioMixer", "UMG", "Slate", "RenderCore", "RHI", "ApplicationCore" } )
23 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SlateCore", "MovieScene", "MovieSceneTracks", "LevelSequence", "Engine", "MovieRenderPipelineCore", "OpenColorIO", } )
35 Если Target.bBuildEditor
37   Вызывает PublicDependencyModuleNames.Add("ConsoleVariablesEditor")
```

<a id="sym-1941"></a>

## UEOpenExrRTTI

Plugins/MovieScene/MovieRenderPipeline/Source/openexrRTTI/UEOpenExrRTTI.Build.cs, строка 7 · method

```
UEOpenExrRTTI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || Target.Platform == UnrealTargetPlatform.Mac || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
11   Записывает в bEnableExceptions значение true
12   Записывает в bDisableAutoRTFMInstrumentation значение true
16   Записывает в bUseRTTI значение true
18   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core" } )
24   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Imath", "UEOpenExr" } )
32   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
```

<a id="sym-1942"></a>

## MovieSceneTextTrack

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrack/MovieSceneTextTrack.Build.cs, строка 7 · method

```
MovieSceneTextTrack(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", } )
```

<a id="sym-1943"></a>

## MovieSceneTextTrackEditor

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrackEditor/MovieSceneTextTrackEditor.Build.cs, строка 7 · method

```
MovieSceneTextTrackEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
```

<a id="sym-1944"></a>

## ReplayTracks

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/ReplayTracks.Build.cs, строка 7 · method

```
ReplayTracks(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "TimeManagement", } )
```

<a id="sym-1945"></a>

## ReplayTracksEditor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/ReplayTracksEditor.Build.cs, строка 7 · method

```
ReplayTracksEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ReplayTracks", "Core", "CoreUObject", "Engine", "InputCore", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "Sequencer", "Slate", "SlateCore", "UnrealEd", "TimeManagement", } )
```

<a id="sym-1946"></a>

## SequenceValidator

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/SequenceValidator.Build.cs, строка 7 · method

```
SequenceValidator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "ContentBrowser", "Core", "CoreUObject", "Engine", "InputCore", "LevelSequence", "LevelSequenceEditor", "MovieScene", "MovieSceneTracks", "Projects", "Sequencer", "SequencerCore", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure", } )
```

<a id="sym-1947"></a>

## SequencerScripting

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/SequencerScripting.Build.cs, строка 7 · method

```
SequencerScripting(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
16 Вызывает PrivateIncludePaths.AddRange( new string[] { "SequencerScripting/Private/ExtensionLibraries", "SequencerScripting/Private/KeysAndChannels", } )
23 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "TimeManagement", "MovieScene", "MovieSceneTracks", } )
33 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "LevelSequence", "UniversalObjectLocator", } )
45 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-1948"></a>

## SequencerScriptingEditor

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/SequencerScriptingEditor.Build.cs, строка 7 · method

```
SequencerScriptingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
16 Вызывает PrivateIncludePaths.AddRange( new string[] { "../../../../Source/Editor/UnrealEd/Private", // TODO: Fix this, for now it's needed for the fbx exporter } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "TimeManagement", "MovieScene", "MovieSceneCaptureDialog", "MovieSceneTools", "MovieSceneTracks", "CinematicCamera", "SequencerScripting" } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Kismet", "PythonScriptPlugin", "Slate", "SlateCore", "MovieSceneCapture", "LevelSequence", "EditorFramework", "UnrealEd", "Sequencer", "BlueprintGraph", "CurveEditor", "SequencerCore" } )
56 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
62 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FBX")
```

<a id="sym-1949"></a>

## TemplateSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/TemplateSequence.Build.cs, строка 7 · method

```
TemplateSequence(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "TimeManagement", "CinematicCamera", "LevelSequence" } )
```

<a id="sym-1950"></a>

## TemplateSequenceEditor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/TemplateSequenceEditor.Build.cs, строка 7 · method

```
TemplateSequenceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "TemplateSequence", "BlueprintGraph", "CinematicCamera", "Core", "CoreUObject", "EditorFramework", "Engine", "InputCore", "Kismet", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "Sequencer", "SequencerCore", "Slate", "SlateCore", "UnrealEd", "TimeManagement", "LevelSequence", "LevelSequenceEditor" } )
35 Объявляет — var DynamicModuleNames = new string[] { "LevelEditor", "PropertyEditor", };
40 Перебор — foreach (var Name in DynamicModuleNames)
42   Вызывает PrivateIncludePathModuleNames.Add(Name)
43   Вызывает DynamicallyLoadedModuleNames.Add(Name)
```

<a id="sym-1951"></a>

## CustomizableObject

Plugins/Mutable/Source/CustomizableObject/CustomizableObject.Build.cs, строка 7 · method

```
CustomizableObject(ReadOnlyTargetRules TargetRules)
```

Границы Ctags · строки 7–52

```
9 Записывает в ShortName значение "MuCO"
11 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
15 Вызывает PrivateDependencyModuleNames.AddRange([ "InputCore", "SlateCore", "CoreUObject", "RenderCore", "RHI", "AppFramework", "Projects", "ApplicationCore", "ClothingSystemRuntimeInterface", //"ClothingSystemEditor", "UMG", "ImageCore", "TraceLog", "MeshDescription" ])
32 Вызывает PublicDependencyModuleNames.AddRange([ "Slate", "Core", "Engine", "SkeletalMerging", "ClothingSystemRuntimeCommon", "GameplayTags", "MutableRuntime", "AnimGraphRuntime" ])
43 Если TargetRules.bBuildEditor == true
45   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
46   Вызывает PublicDependencyModuleNames.Add("DerivedDataCache")
47   Вызывает PublicDependencyModuleNames.Add("EditorStyle")
48   Вызывает PublicDependencyModuleNames.Add("MessageLog")
50   Вызывает PrivateDependencyModuleNames.Add("MutableTools")
```

<a id="sym-1952"></a>

## CustomizableObjectEditor

Plugins/Mutable/Source/CustomizableObjectEditor/CustomizableObjectEditor.Build.cs, строка 9 · method

```
CustomizableObjectEditor(ReadOnlyTargetRules TargetRules)
```

Границы Ctags · строки 9–97

```
11 Записывает в ShortName значение "MuCOE"
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
16 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "MeshUtilities", "SkeletonEditor", "WorkspaceMenuStructure", "MessageLog", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ImageCore", "Engine", "Slate", "SlateCore", "EditorWidgets", "ApplicationCore", "RenderCore", "RHI", "UnrealEd", "TargetPlatform", "RawMesh", "LevelEditor", "AssetTools", "GraphEditor", "InputCore", "Kismet", "AdvancedPreviewScene", "AppFramework", "Projects", "ClothingSystemRuntimeCommon", "ClothingSystemRuntimeInterface", "DeveloperToolSettings", "ToolMenus", "ToolWidgets", "EditorFramework", "UMG", "Persona", "CurveEditor", "AnimGraphRuntime", "AnimGraph", "MutableRuntime", "MutableTools", "GameplayTags", "AssetDefinition", "ContentBrowser", "TextureCompressor", "TextureBuildUtilities", "ImageCore", "KismetWidgets", "MeshDescription", "StructUtilsEditor", } )
79 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "SceneOutliner", "ClassViewer", "WorkspaceMenuStructure", } )
89 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "PropertyEditor", "CustomizableObject", "DerivedDataCache", "MutableTools", } )
```

<a id="sym-1953"></a>

## MutableRuntime

Plugins/Mutable/Source/MutableRuntime/MutableRuntime.Build.cs, строка 9 · method

```
MutableRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
11 Записывает в ShortName значение "MuR"
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
14 Записывает в IWYUSupport значение IWYUSupport.KeepAsIsForNow
17 Записывает в bAllowUETypesInNamespaces значение true
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ImageCore", "ClothingSystemRuntimeCommon", } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GeometryCore", "TraceLog", } )
```

<a id="sym-1954"></a>

## MutableTools

Plugins/Mutable/Source/MutableTools/MutableTools.Build.cs, строка 9 · method

```
MutableTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–28

```
11 Записывает в ShortName значение "MuT"
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
14 Записывает в IWYUSupport значение IWYUSupport.KeepAsIsForNow
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MutableRuntime", "Core", "CoreUObject", "GeometryCore", "ImageCore", "TextureCompressor", "TextureBuildUtilities", "Engine", } )
```

<a id="sym-1955"></a>

## MutableValidation

Plugins/Mutable/Source/MutableValidation/MutableValidation.Build.cs, строка 10 · method

```
MutableValidation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–37

```
12 Записывает в ShortName значение "MuV"
14 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Settings", "Engine", "MutableRuntime", "RHI" })
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "DataValidation", "CustomizableObject", "CustomizableObjectEditor", "MutableTools", } )
```

<a id="sym-1956"></a>

## NNEDenoiser

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/NNEDenoiser.Build.cs, строка 7 · method

```
NNEDenoiser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore" })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", "Engine", "NNE", "NNEDenoiserShaders", "Renderer", "RHI" })
```

<a id="sym-1957"></a>

## NNEDenoiserShaders

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/NNEDenoiserShaders.Build.cs, строка 7 · method

```
NNEDenoiserShaders(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore" })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "Renderer", "RHI" })
```

<a id="sym-1958"></a>

## NNERuntimeORT

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/NNERuntimeORT.Build.cs, строка 8 · method

```
NNERuntimeORT( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 8–49

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "NNE", "NNEOnnxruntime", "Projects", "RenderCore", "DeveloperSettings", "RHI" })
24 Если Target.Platform == UnrealTargetPlatform.Win64
26   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "D3D12RHI" })
31   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, new string[] { "DirectML", "DX12" })
44 Если Target.bBuildEditor
46   Записывает в bEnableExceptions значение true
47   Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-1959"></a>

## NNEOnnxruntime

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/NNEOnnxruntime.build.cs, строка 10 · method

```
NNEOnnxruntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–74

```
12 Записывает в Type значение ModuleType.External
14 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Internal"))
16 Объявляет — string OrtPlatformRelativePath = Path.Combine("Binaries", "ThirdParty", "Onnxruntime");
17 Объявляет — string SharedLibFileName = "UNSUPPORTED_PLATFORM";
19 Если Target.Platform == UnrealTargetPlatform.Win64
21   Записывает в OrtPlatformRelativePath значение Path.Combine(OrtPlatformRelativePath, Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : "Win64")
22   Объявляет — string OrtPlatformPath = Path.Combine(PluginDirectory, OrtPlatformRelativePath);
24   Записывает в SharedLibFileName значение "onnxruntime.dll"
26   Вызывает PublicDelayLoadDLLs.Add(SharedLibFileName)
28   Вызывает RuntimeDependencies.Add(Path.Combine(OrtPlatformPath, SharedLibFileName))
30 Иначе
30   Если Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.LinuxArm64
32     Записывает в OrtPlatformRelativePath значение Path.Combine(OrtPlatformRelativePath, Target.Platform.ToString())
33     Объявляет — string OrtPlatformPath = Path.Combine(PluginDirectory, OrtPlatformRelativePath);
35     Записывает в SharedLibFileName значение "libonnxruntime.so.1.24"
36     Объявляет — string SharedLibFileNameWithoutVersion = "libonnxruntime.so";
38     Вызывает PublicDelayLoadDLLs.Add(Path.Combine(OrtPlatformPath, SharedLibFileNameWithoutVersion))
39     Вызывает PublicDelayLoadDLLs.Add(Path.Combine(OrtPlatformPath, SharedLibFileName))
41     Вызывает RuntimeDependencies.Add(Path.Combine(OrtPlatformPath, SharedLibFileNameWithoutVersion))
42     Вызывает RuntimeDependencies.Add(Path.Combine(OrtPlatformPath, SharedLibFileName))
44   Иначе
44     Если Target.Platform == UnrealTargetPlatform.Mac
46       Записывает в OrtPlatformRelativePath значение Path.Combine(OrtPlatformRelativePath, Target.Platform.ToString())
47       Объявляет — string OrtPlatformPath = Path.Combine(PluginDirectory, OrtPlatformRelativePath);
49       Записывает в SharedLibFileName значение "libonnxruntime.1.24.dylib"
50       Объявляет — string SharedLibFileNameWithoutVersion = "libonnxruntime.dylib";
52       Вызывает PublicDelayLoadDLLs.Add(Path.Combine(OrtPlatformPath, SharedLibFileNameWithoutVersion))
53       Вызывает PublicDelayLoadDLLs.Add(Path.Combine(OrtPlatformPath, SharedLibFileName))
55       Вызывает RuntimeDependencies.Add(Path.Combine(OrtPlatformPath, SharedLibFileNameWithoutVersion))
56       Вызывает RuntimeDependencies.Add(Path.Combine(OrtPlatformPath, SharedLibFileName))
59 Вызывает PublicDefinitions.Add("UE_ORT_USE_INLINE_NAMESPACE = 1")
60 Вызывает PublicDefinitions.Add("UE_ORT_INLINE_NAMESPACE_NAME = Ort01241")
62 Если Target.Type == TargetType.Editor
64   Записывает в bEnableExceptions значение true
65   Записывает в bDisableAutoRTFMInstrumentation значение true
68 Иначе
69   Вызывает PublicDefinitions.Add("ORT_NO_EXCEPTIONS")
72 Вызывает PublicDefinitions.Add("ORT_API_MANUAL_INIT")
73 Вызывает PublicDefinitions.Add("ONNXRUNTIME_SHAREDLIB_PATH=" + Path.Combine(OrtPlatformRelativePath, SharedLibFileName).Replace('\\', '/'))
```

<a id="sym-1960"></a>

## NUTUnrealEngine

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/NUTUnrealEngine.Build.cs, строка 7 · method

```
NUTUnrealEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "NetcodeUnitTest" } )
20 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-1961"></a>

## NetcodeUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/NetcodeUnitTest.Build.cs, строка 7 · method

```
NetcodeUnitTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "Sockets" } )
20 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "ApplicationCore", "EngineSettings", "InputCore", "PacketHandler", "RenderCore", "Slate", "SlateCore", "NetCore" } )
35 Если Target.LinkType != TargetLinkType.Monolithic
37   Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "StandaloneRenderer" } )
46 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-1962"></a>

## AndroidFetchBackgroundDownload

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/AndroidFetchBackgroundDownload.Build.cs, строка 9 · method

```
AndroidFetchBackgroundDownload(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–29

```
11 Записывает в ShortName значение "AndroidFBGDL"
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Launch", "AndroidBackgroundService", "BackgroundHTTP", "BuildSettings", })
24 Если Target.Platform == UnrealTargetPlatform.Android
26   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
27   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "AndroidFetchBackgroundDownload_UPL.xml"))
```

<a id="sym-1963"></a>

## OnlineSubsystemGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/OnlineSubsystemGooglePlay.Build.cs, строка 9 · method

```
OnlineSubsystemGooglePlay(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–36

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает ConfigCache.ReadSettings(DirectoryReference.FromFile(Target.ProjectFile), Target.Platform, this)
15 Вызывает PublicDefinitions.Add("ONLINESUBSYSTEMGOOGLEPLAY_PACKAGE=1")
17 Вызывает PrivateIncludePaths.AddRange( new string[] { "Private", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "CoreOnline", "OnlineSubsystem", "AndroidRuntimeSettings", "Launch" } )
34 Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
35 Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "OnlineSubsystemGooglePlay_UPL.xml"))
```

<a id="sym-1964"></a>

## EOSOverlayInputProvider

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/EOSOverlayInputProvider.Build.cs, строка 10 · method

```
EOSOverlayInputProvider(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–29

```
12 Записывает в Type значение ModuleType.CPlusPlus
14 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EOSSDK", "EOSShared", "InputCore", "SlateCore", "Slate" } )
```

<a id="sym-1965"></a>

## EOSShared

Plugins/Online/EOSShared/Source/EOSShared/EOSShared.Build.cs, строка 22 · method

```
EOSShared(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 22–58

```
24 Записывает в bRequiresPlatformSDK значение true
26 Записывает в Type значение ModuleType.CPlusPlus
28 Записывает в bRequiresPlatformSDK значение true
30 Вызывает PublicDefinitions.Add("UE_WITH_EOS_SDK_APIVERSION_WARNINGS=" + (EnableApiVersionWarnings ? "1" : "0"))
32 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "EOSSDK" } )
40 Если Target.Platform == UnrealTargetPlatform.IOS
42   Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
45 Если Target.bCompileAgainstEngine
47   Вызывает PrivateDependencyModuleNames.Add("Slate")
48   Вызывает PrivateIncludePathModuleNames.Add("Engine")
52 Объявляет — bool bWithSteamIntegration = (Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64) || Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux;
53 Вызывает PrivateDefinitions.Add("UE_WITH_EOS_STEAM_INTEGRATION=" + (bWithSteamIntegration ? "1" : "0"))
54 Если bWithSteamIntegration
56   Вызывает PrivateIncludePathModuleNames.Add("SteamShared")
```

<a id="sym-1966"></a>

## OnlineSubsystemIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/OnlineSubsystemIOS.Build.cs, строка 7 · method

```
OnlineSubsystemIOS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в bRequiresPlatformSDK значение true
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateIncludePaths.AddRange( new string[] { "Private", })
17 Вызывает PublicIncludePaths.AddRange( new string[] { "Runtime/IOS/IOSPlatformFeatures/Public" })
22 Вызывает PublicDefinitions.Add("ONLINESUBSYSTEMIOS_PACKAGE=1")
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "HTTP", "IOSPlatformFeatures", "OnlineSubsystem", "Sockets", } )
36 Вызывает PublicWeakFrameworks.Add("CloudKit")
37 Записывает в SwiftInteropHeader значение System.IO.Path.Combine(ModuleDirectory, "Private/StoreKitSwiftInterop.h")
39 Если Target.Platform == UnrealTargetPlatform.IOS
41   Вызывает PublicWeakFrameworks.Add("MultipeerConnectivity")
42   Вызывает PrivateDependencyModuleNames.Add("MarketplaceKit")
```

<a id="sym-1967"></a>

## GDKNetDriver

Plugins/Online/Microsoft/GDKNetDriver/Source/GDKNetDriver.Build.cs, строка 5 · method

```
GDKNetDriver(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 5–14

```
7 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "Core", "CoreUObject", "OnlineSubsystemUtils" })
```

<a id="sym-1968"></a>

## OnlineServicesXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/OnlineServicesXbl.Build.cs, строка 8 · method

```
OnlineServicesXbl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Если GRDK.IsValid(Target)
12   Записывает в ExtraRootPath значение ("GSDK", GRDK.GetGDKRoot())
15 Вызывает PublicDependencyModuleNames.AddRange( [ "Core", "CoreOnline", "Sockets", "OnlineServicesInterface", "OnlineServicesCommon", "GRDK", "GDKRuntime", ] )
27 Вызывает PrivateDependencyModuleNames.AddRange( [ "ApplicationCore", "Engine", "OnlineBase", "OnlineServicesCommonEngineUtils", "XSAPI", "Json", ] )
37 Вызывает RuntimeDependencies.Add("$(ProjectDir)/Config/Xbl/*", StagedFileType.NonUFS)
38 Вызывает RuntimeDependencies.Add("$(ProjectDir)/Platforms/GDK/Config/OSS/*", StagedFileType.NonUFS)
```

<a id="sym-1969"></a>

## OnlineSubsystemGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/OnlineSubsystemGDK.Build.cs, строка 14 · method

```
OnlineSubsystemGDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 14–108

```
16 Вызывает PrivateDefinitions.Add("ONLINESUBSYSTEMGDK_PACKAGE=1")
17 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
19 Если Target.bCompileAgainstEngine
21   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "OnlineSubsystemUtils", "CoreUObject", "Voice", "GDKNetDriver", "HTTP", })
33 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ApplicationCore", "Sockets", "Json", } )
42 Если Target.bBuildEditor
44   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd" })
51 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "OnlineSubsystem", "GRDK", "GDKRuntime", "XSAPI", "XCurl", } )
61 Если GRDK.IsValid(Target)
63   Записывает в ExtraRootPath значение ("GSDK", GRDK.GetGDKRoot())
65   Если Target.bCompileAgainstEngine
67     Вызывает PublicDependencyModuleNames.Add("PlayFabParty")
70   Вызывает ConfigCache.ReadSettings(DirectoryReference.FromFile(Target.ProjectFile), Target.Platform, this, Target.CustomConfig)
73   Если GRDK.IsLegacyFolderStructure()
76     Вызывает GRDK.AddLegacyExtensionDependency(Target, this, "Xbox.Game.Chat.2.Cpp.API", "GameChat2")
79     Если EnablePlayfabMatchmaking
82       Вызывает GRDK.AddLegacyExtensionDependency(Target, this, "PlayFab.Party.Cpp", "Party")
83       Вызывает GRDK.AddLegacyExtensionDependency(Target, this, "PlayFab.Multiplayer.Cpp", "PlayFabMultiplayerGDK")
84       Вызывает PublicDefinitions.Add("UE_PLAYFAB_MATCHMAKING=1")
88   Иначе
89     Вызывает GRDK.AddDependency(Target, this, "GameChat2")
91     Если EnablePlayfabMatchmaking
93       Вызывает GRDK.AddDependency(Target, this, "Party", IncludeSubPath:"playfab/party")
94       Вызывает GRDK.AddDependency(Target, this, "PlayFabMultiplayer", IncludeSubPath:"playfab/multiplayer")
95       Вызывает PublicDefinitions.Add("UE_PLAYFAB_MATCHMAKING=1")
99   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
101     Вызывает PublicDefinitions.Add("_GAMING_DESKTOP")
105   Вызывает RuntimeDependencies.Add("$(ProjectDir)/Config/Xbl/*", StagedFileType.UFS)
106   Вызывает RuntimeDependencies.Add("$(ProjectDir)/Platforms/GDK/Config/OSS/*", StagedFileType.UFS)
```

<a id="sym-1970"></a>

## PlayFabParty

Plugins/Online/Microsoft/PlayFabParty/Source/PlayFabParty.build.cs, строка 8 · method

```
PlayFabParty(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–63

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Sockets", "OnlineSubsystemUtils", "OnlineSubsystem", "GRDK", "GDKRuntime", "Json", "Engine", "CoreUObject", "ApplicationCore", } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
32 Объявляет — bool bHasPlayFabParty = false;
33 Если GRDK.IsValid(Target)
35   Если GRDK.IsLegacyFolderStructure()
37     Вызывает GRDK.AddLegacyExtensionDependency(Target, this, "PlayFab.Party.Cpp", "Party")
38     Вызывает GRDK.AddLegacyExtensionDependency(Target, this, "PlayFab.PartyXboxLive.Cpp", "PartyXboxLive")
39     Если GRDK.GetGDKEdition() >= 251000
41       Вызывает GRDK.AddLegacyExtensionDependency(Target, this, "PlayFab.Services.C", "PlayFabCore.GDK")
45   Иначе
46     Вызывает GRDK.AddDependency(Target, this, "Party", IncludeSubPath:"playfab/party")
47     Вызывает GRDK.AddDependency(Target, this, "PartyXboxLive", IncludeSubPath:"playfab/party")
48     Вызывает GRDK.AddDependency(Target, this, "PlayFabCore", IncludeSubPath:"playfab/core")
51   Записывает в bHasPlayFabParty значение true
53 Вызывает PublicDefinitions.Add("WITH_PLAYFAB_PARTY=" + (bHasPlayFabParty ? "1" : "0"))
55 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
57   Вызывает PublicDefinitions.Add("_GAMING_DESKTOP")
61 Вызывает PublicDefinitions.Add("GDK_SUBSYSTEM=FName(TEXT(\"GDK\"))")
```

<a id="sym-1971"></a>

## OnlineBase

Plugins/Online/OnlineBase/Source/OnlineBase.Build.cs, строка 9 · method

```
OnlineBase(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–24

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Sockets" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
```

<a id="sym-1972"></a>

## Hotfix

Plugins/Online/OnlineFramework/Source/Hotfix/Hotfix.Build.cs, строка 8 · method

```
Hotfix(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–31

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AssetRegistry", "MoviePlayerProxy", "OnlineSubsystemUtils", "Json", } )
24 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "PatchCheck", "InstallBundleManager", "OnlineSubsystem", } )
```

<a id="sym-1973"></a>

## Lobby

Plugins/Online/OnlineFramework/Source/Lobby/Lobby.Build.cs, строка 7 · method

```
Lobby(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PublicDefinitions.Add("LOBBY_PACKAGE=1")
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "CoreUObject", "NetCore", "Engine", "OnlineSubsystem", "OnlineSubsystemUtils", } )
29 Если Target.Platform == UnrealTargetPlatform.Win64
32 Иначе
32   Если Target.Platform == UnrealTargetPlatform.Mac
36 Вызывает SetupIrisSupport(Target)
```

<a id="sym-1974"></a>

## LoginFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/LoginFlow.Build.cs, строка 7 · method

```
LoginFlow(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "CoreUObject", "InputCore", "Slate", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "WebBrowser", "OnlineSubsystem", } )
31 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Analytics", "AnalyticsET", } )
38 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
```

<a id="sym-1975"></a>

## Party

Plugins/Online/OnlineFramework/Source/Party/Party.Build.cs, строка 11 · method

```
Party(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–45

```
13 Вызывает ConfigCache.ReadSettings(DirectoryReference.FromFile(Target.ProjectFile), Target.Platform, this, Target.CustomConfig)
15 Вызывает PublicDefinitions.Add("PARTY_PLATFORM_SESSIONS_PSN=" + (bUsesPSNSessions ? "1" : "0"))
16 Вызывает PublicDefinitions.Add("PARTY_PLATFORM_SESSIONS_XBL=" + (bUsesXBLSessions ? "1" : "0"))
17 Вызывает PublicDefinitions.Add("PARTY_PLATFORM_INVITE_PERMISSIONS=" + (bUsesPlatformInvitePermissions? "1" : "0"))
18 Вызывает PublicDefinitions.Add("PARTY_PLATFORM_XBL_INVITE_PERMISSIONS=" + (bUsesXblInvitePermissions ? "1" : "0"))
20 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreOnline", "OnlineSubsystem", "OnlineSubsystemUtils", } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "OnlineFrameworkCommon", "OnlineServicesInterface", "OnlineServicesOSSAdapter" } )
41 Если bUseXbl
43   Вызывает PrivateDependencyModuleNames.Add("OnlineSubsystemGDK")
```

<a id="sym-1976"></a>

## PatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/PatchCheck.build.cs, строка 9 · method

```
PatchCheck(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–28

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "OnlineSubsystem", } )
20 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "OnlineSubsystem", } )
26 Вызывает PublicDefinitions.Add("PATCH_CHECK_PLATFORM_ENVIRONMENT_DETECTION=" + (bPlatformEnvironmentDetection ? "1" : "0"))
27 Вызывает PrivateDefinitions.Add("PATCH_CHECK_PRIVILEGE_MUST_BE_LOGGED_IN=" + (bCanCheckPlayOnlinePrivilegeMustBeLoggedIn ? "1" : "0"))
```

<a id="sym-1977"></a>

## PlayTimeLimit

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/PlayTimeLimit.Build.cs, строка 7 · method

```
PlayTimeLimit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "CoreUObject", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "OnlineSubsystem", } )
```

<a id="sym-1978"></a>

## Qos

Plugins/Online/OnlineFramework/Source/Qos/Qos.Build.cs, строка 7 · method

```
Qos(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PrivateDefinitions.Add("QOS_PACKAGE=1")
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Json", "Icmp", "OnlineSubsystem", "OnlineSubsystemUtils" } )
23 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Analytics", "AnalyticsET" } )
30 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Analytics" } )
36 Если Target.Platform == UnrealTargetPlatform.Win64
39 Иначе
39   Если Target.Platform == UnrealTargetPlatform.Mac
```

<a id="sym-1979"></a>

## Rejoin

Plugins/Online/OnlineFramework/Source/Rejoin/Rejoin.Build.cs, строка 7 · method

```
Rejoin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "OnlineSubsystem", "OnlineSubsystemUtils", } )
```

<a id="sym-1980"></a>

## OnlineFrameworkCommon

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/OnlineFrameworkCommon.Build.cs, строка 7 · method

```
OnlineFrameworkCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "CoreUObject", })
19 Если Target.bCompileAgainstEngine
21   Вызывает PublicDependencyModuleNames.Add("Engine")
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "OnlineServicesCommonEngineUtils", "OnlineServicesInterface", "OnlineServicesNull", "OnlineServicesOSSAdapter", "OnlineSubsystem", })
```

<a id="sym-1981"></a>

## OnlineServicesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/OnlineServicesCommon.Build.cs, строка 7 · method

```
OnlineServicesCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в NumIncludedBytesPerUnityCPPOverride значение 136608
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreOnline", "OnlineBase", "OnlineServicesInterface" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" // CoreUObject temporary dependency } )
```

<a id="sym-1982"></a>

## OnlineServicesCommonEngineUtils

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/OnlineServicesCommonEngineUtils.Build.cs, строка 7 · method

```
OnlineServicesCommonEngineUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Если Target.bCompileAgainstEngine
13   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "CoreUObject", "OnlineServicesInterface", "OnlineServicesCommon", "OnlineBase", "Sockets" } )
```

<a id="sym-1983"></a>

## OnlineServicesInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/OnlineServicesInterface.Build.cs, строка 7 · method

```
OnlineServicesInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreOnline", "OnlineBase" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
```

<a id="sym-1984"></a>

## OnlineServicesEOS

Plugins/Online/OnlineServicesEOS/Source/OnlineServicesEOS.Build.cs, строка 8 · method

```
OnlineServicesEOS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "OnlineServicesInterface", "OnlineServicesCommon", "OnlineServicesEOSGS" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreOnline", "CoreUObject", "EOSSDK", "EOSShared", "OnlineServicesEpicCommon" } )
```

<a id="sym-1985"></a>

## OnlineServicesEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/OnlineServicesEOSGS.Build.cs, строка 8 · method

```
OnlineServicesEOSGS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–47

```
10 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "EOSSDK", "OnlineServicesInterface", "OnlineServicesEpicCommon", "OnlineServicesCommon", "OnlineServicesCommonEngineUtils", "OnlineBase", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreOnline", "CoreUObject", "EOSShared", "Sockets" } )
32 Если Target.bCompileAgainstEngine
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SocketSubsystemEOS" } )
42 Если Target.Platform == UnrealTargetPlatform.IOS
44   Вызывает PublicWeakFrameworks.Add("AuthenticationServices")
45   Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
```

<a id="sym-1986"></a>

## OnlineServicesEpicCommon

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/OnlineServicesEpicCommon.Build.cs, строка 8 · method

```
OnlineServicesEpicCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–24

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "OnlineServicesCommon" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EOSSDK", "EOSShared", "OnlineServicesInterface" } )
```

<a id="sym-1987"></a>

## OnlineServicesNull

Plugins/Online/OnlineServicesNull/Source/OnlineServicesNull.Build.cs, строка 8 · method

```
OnlineServicesNull(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–32

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "Sockets", "OnlineServicesInterface", "OnlineServicesCommon", "OnlineSubsystem" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "OnlineBase", "OnlineServicesCommonEngineUtils" } )
28 Если Target.bCompileAgainstApplicationCore
30   Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
```

<a id="sym-1988"></a>

## OnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/OnlineServicesOSSAdapter.Build.cs, строка 8 · method

```
OnlineServicesOSSAdapter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–25

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "OnlineServicesInterface", "OnlineServicesCommon", "OnlineSubsystem", "Json" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreOnline", } )
```

<a id="sym-1989"></a>

## OnlineSubsystem

Plugins/Online/OnlineSubsystem/Source/OnlineSubsystem.Build.cs, строка 8 · method

```
OnlineSubsystem(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicIncludePaths.Add(Path.Join(ModuleDirectory, "Test"))
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Json", "CoreOnline", "OnlineBase", "SignalProcessing" } )
24 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "CoreOnline", } )
30 Вызывает PublicDefinitions.Add("ONLINESUBSYSTEM_PACKAGE=1")
31 Вызывает PublicDefinitions.Add("DEBUG_LAN_BEACON=0")
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "JsonUtilities", } )
```

<a id="sym-1990"></a>

## OnlineSubsystemAmazon

Plugins/Online/OnlineSubsystemAmazon/Source/OnlineSubsystemAmazon.Build.cs, строка 8 · method

```
OnlineSubsystemAmazon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–23

```
10 Вызывает PublicDefinitions.Add("ONLINESUBSYSTEMAMAZON_PACKAGE=1")
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "HTTP", "Json", "OnlineSubsystem", } )
```

<a id="sym-1991"></a>

## OnlineSubsystemApple

Plugins/Online/OnlineSubsystemApple/Source/OnlineSubsystemApple.Build.cs, строка 10 · method

```
OnlineSubsystemApple(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–44

```
12 Записывает в bRequiresPlatformSDK значение true
14 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
16 Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
18   Объявляет — ConfigHierarchy PlatformGameConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, DirectoryReference.FromFile(Target.ProjectFile), UnrealTargetPlatform.IOS);
19   Вызывает PlatformGameConfig.GetBool("/Script/IOSRuntimeSettings.IOSRuntimeSettings", "bEnableSignInWithAppleSupport", out bSignInWithAppleSupported)
21 Иначе
21   Если Target.Platform == UnrealTargetPlatform.Mac
26 Вызывает PublicDefinitions.Add("ONLINESUBSYSTEMAPPLE_PACKAGE=1")
27 Вызывает PublicDefinitions.Add("ONLINESUBSYSTEMAPPLE_IDENTITY_ENABLE_SIWA=" + (bSignInWithAppleSupported ? "1" : "0"))
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "OnlineSubsystem", })
37 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
39   Если bSignInWithAppleSupported
41     Вызывает PublicWeakFrameworks.Add("AuthenticationServices")
```

<a id="sym-1992"></a>

## OnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/OnlineSubsystemEOS.Build.cs, строка 8 · method

```
OnlineSubsystemEOS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
10 Вызывает PrivateDefinitions.Add("ONLINESUBSYSTEMEOS_PACKAGE=1")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EOSSDK", "EOSShared" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "CoreUObject", "Engine", "EOSVoiceChat", "Json", "NetCore", "OnlineBase", "OnlineSubsystem", "OnlineSubsystemUtils", "Sockets", "SocketSubsystemEOS", "VoiceChat" } )
37 Вызывает PrivateDefinitions.Add("USE_XBL_XSTS_TOKEN=" + (bUseXblXstsToken ? "1" : "0"))
38 Вызывает PrivateDefinitions.Add("USE_PSN_ID_TOKEN=" + (bUsePsnIdToken ? "1" : "0"))
39 Вызывает PrivateDefinitions.Add("ADD_USER_LOGIN_INFO=" + (bAddUserLoginInfo ? "1" : "0"))
40 Вызывает PrivateDefinitions.Add("EOS_AUTH_TOKEN_SAVEGAME_STORAGE=" + (bAuthTokenSavegameStorage ? "1" : "0"))
```

<a id="sym-1993"></a>

## OnlineSubsystemFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/OnlineSubsystemFacebook.Build.cs, строка 21 · method

```
OnlineSubsystemFacebook(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 21–94

```
23 Записывает в bRequiresPlatformSDK значение true
25 Вызывает PrivateDefinitions.Add("ONLINESUBSYSTEMFACEBOOK_PACKAGE=1")
26 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "CoreUObject", "ApplicationCore", "HTTP", "ImageCore", "Json", "OnlineSubsystem", } )
41 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Facebook")
43 Если Target.Platform == UnrealTargetPlatform.IOS
45   Записывает в bEnableObjCAutomaticReferenceCounting значение true
46   Записывает в PCHUsage значение ModuleRules.PCHUsageMode.NoPCHs
48   Вызывает PublicDefinitions.Add("WITH_FACEBOOK=1")
49   Вызывает PrivateIncludePaths.Add("Private/IOS")
51   Вызывает ConfigCache.ReadSettings(DirectoryReference.FromFile(Target.ProjectFile), Target.Platform, this)
53   Если bUseClassicLogin
56     Вызывает PublicDefinitions.Add("UE_WITH_CLASSIC_FACEBOOK_LOGIN=1")
57     Вызывает PublicFrameworks.Add("AppTrackingTransparency")
60   Иначе
61     Вызывает PublicDefinitions.Add("UE_WITH_CLASSIC_FACEBOOK_LOGIN=0")
64   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
65   Вызывает AdditionalPropertiesForReceipt.Add("IOSPlugin", Path.Combine(PluginPath, "OnlineSubsystemFacebookIOS_UPL.xml"))
67 Иначе
67   Если Target.Platform == UnrealTargetPlatform.Android
69     Вызывает PublicDefinitions.Add("WITH_FACEBOOK=1")
70     Вызывает PrivateIncludePaths.Add("Private/Android")
72     Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Launch", } )
78     Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
79     Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "OnlineSubsystemFacebookAndroid_UPL.xml"))
81   Иначе
81     Если bUsesRestfulImpl
83       Вызывает PublicDefinitions.Add("WITH_FACEBOOK=1")
84       Вызывает PrivateIncludePaths.Add("Private/Rest")
87     Иначе
88       Вызывает PublicDefinitions.Add("WITH_FACEBOOK=0")
90       Записывает в PrecompileForTargets значение PrecompileTargetsType.None
93 Вызывает PublicDefinitions.Add("USES_RESTFUL_FACEBOOK=" + (bUsesRestfulImpl ? "1" : "0"))
```

<a id="sym-1994"></a>

## OnlineSubsystemGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/OnlineSubsystemGoogle.Build.cs, строка 16 · method

```
OnlineSubsystemGoogle(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 16–109

```
18 Записывает в bRequiresPlatformSDK значение true
20 Вызывает PrivateDefinitions.Add("ONLINESUBSYSTEMGOOGLE_PACKAGE=1")
21 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "ApplicationCore", "HTTP", "Json", "OnlineSubsystem", } )
34 Если Target.Platform == UnrealTargetPlatform.IOS
36   Вызывает PublicDefinitions.Add("WITH_GOOGLE=1")
37   Вызывает PrivateIncludePaths.Add("Private/IOS")
40   Вызывает PublicFrameworks.AddRange( new string[] { "CoreGraphics", "CoreText", "Foundation", "LocalAuthentication", "SafariServices", "Security", })
50   Вызывает PublicWeakFrameworks.Add("AuthenticationServices")
52   Записывает в PCHUsage значение ModuleRules.PCHUsageMode.NoPCHs
53   Записывает в bEnableObjCAutomaticReferenceCounting значение true
55   Вызывает PublicAdditionalFrameworks.Add( new Framework( "GoogleSignIn", "ThirdParty/IOS/GoogleSignInSDK/GoogleSignIn.embeddedframework.zip", Framework.FrameworkMode.LinkAndCopy) )
62   Вызывает PublicAdditionalFrameworks.Add( new Framework( "AppAuth", "ThirdParty/IOS/GoogleSignInSDK/AppAuth.embeddedframework.zip", Framework.FrameworkMode.LinkAndCopy) )
69   Вызывает PublicAdditionalFrameworks.Add( new Framework( "GTMAppAuth", "ThirdParty/IOS/GoogleSignInSDK/GTMAppAuth.embeddedframework.zip", Framework.FrameworkMode.LinkAndCopy) )
76   Вызывает PublicAdditionalFrameworks.Add( new Framework( "GTMSessionFetcher", "ThirdParty/IOS/GoogleSignInSDK/GTMSessionFetcher.embeddedframework.zip", Framework.FrameworkMode.LinkAndCopy) )
83   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
84   Вызывает AdditionalPropertiesForReceipt.Add("IOSPlugin", Path.Combine(PluginPath, "OnlineSubsystemGoogle_IOS_UPL.xml"))
86 Иначе
86   Если Target.Platform == UnrealTargetPlatform.Android
88     Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Launch", } )
94     Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
95     Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "OnlineSubsystemGoogle_Android_UPL.xml"))
97     Вызывает PrivateIncludePaths.Add("Private/Android")
99   Иначе
99     Если bUsesRestfulImpl
101       Вызывает PrivateIncludePaths.Add("Private/Rest")
104     Иначе
105       Записывает в PrecompileForTargets значение PrecompileTargetsType.None
108 Вызывает PublicDefinitions.Add("USES_RESTFUL_GOOGLE=" + (bUsesRestfulImpl ? "1" : "0"))
```

<a id="sym-1995"></a>

## OnlineSubsystemNull

Plugins/Online/OnlineSubsystemNull/Source/OnlineSubsystemNull.Build.cs, строка 8 · method

```
OnlineSubsystemNull(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Вызывает PrivateDefinitions.Add("ONLINESUBSYSTEMNULL_PACKAGE=1")
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bCompileAgainstEngine
16   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine" } )
22   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "OnlineSubsystemUtils" } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Sockets", "CoreUObject", "OnlineBase", "OnlineSubsystem", "Json" } )
```

<a id="sym-1996"></a>

## OnlineSubsystemSteam

Plugins/Online/OnlineSubsystemSteam/Source/OnlineSubsystemSteam.Build.cs, строка 8 · method

```
OnlineSubsystemSteam(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–49

```
10 Вызывает PrivateDefinitions.Add("ONLINESUBSYSTEMSTEAM_PACKAGE=1")
11 Вызывает PrivateDefinitions.Add("STEAMSHARED_PACKAGE=1")
13 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NetCore", "OnlineBase", "OnlineSubsystem", "Json", "Projects", "SteamShared", "PacketHandler", "Sockets", } )
30 Если Target.bCompileAgainstEngine
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Voice", "AudioMixer" } )
40   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "OnlineSubsystemUtils" } )
48 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Steamworks")
```

<a id="sym-1997"></a>

## OnlineSubsystemTencent

Plugins/Online/OnlineSubsystemTencent/Source/OnlineSubsystemTencent.Build.cs, строка 8 · method

```
OnlineSubsystemTencent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–59

```
10 Вызывает PrivateDefinitions.Add("ONLINESUBSYSTEM_TENCENT_PACKAGE=1")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Sockets", "HTTP", "Json", "OnlineSubsystem", "PacketHandler", "PlayTimeLimit" } )
30 Если Target.bCompileAgainstEngine
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "OnlineSubsystemUtils" } )
40 Если System.IO.Directory.Exists(System.IO.Path.Combine(Target.UEThirdPartySourceDirectory, "Tencent", "WeGame"))
42   Вызывает AddEngineThirdPartyPrivateDynamicDependencies(Target, "WeGame")
43   Вызывает PublicIncludePathModuleNames.Add("WeGame")
44   Вызывает PublicDefinitions.Add("WITH_TENCENTSDK=1")
47 Иначе
48   Вызывает PublicDefinitions.Add("WITH_TENCENTSDK=0")
51 Если System.IO.Directory.Exists(System.IO.Path.Combine(EngineDirectory, "Restricted/NotForLicensees/Source/ThirdParty/Tencent"))
53   Вызывает AddEngineThirdPartyPrivateDynamicDependencies(Target, "Tencent")
54   Вызывает PublicIncludePathModuleNames.Add("Tencent")
58 Записывает в PrecompileForTargets значение PrecompileTargetsType.None
```

<a id="sym-1998"></a>

## OnlineBlueprintSupport

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/OnlineBlueprintSupport.Build.cs, строка 7 · method

```
OnlineBlueprintSupport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Core", "CoreUObject", "Engine", "OnlineSubsystemUtils", } )
```

<a id="sym-1999"></a>

## OnlineSubsystemUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/OnlineSubsystemUtils.Build.cs, строка 8 · method

```
OnlineSubsystemUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–71

```
10 Вызывает PublicDefinitions.Add("ONLINESUBSYSTEMUTILS_PACKAGE=1")
12 Объявляет — bool bIsWindowsPlatformBuild = Target.Platform.IsInGroup(UnrealPlatformGroup.Windows);
14 Если bIsWindowsPlatformBuild
16   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11Audio")
19 Если Target.bCompileAgainstEngine
21   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine" } )
27   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Voice", "AudioMixer" } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ImageCore", "Sockets", "PacketHandler", "Json", "SignalProcessing", "AudioMixerCore", "DeveloperSettings", "OnlineServicesInterface" } )
48 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "CoreUObject", "NetCore" } )
58 Если Target.bBuildEditor
60   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", } )
68 Вызывает PublicDependencyModuleNames.Add("OnlineSubsystem")
70 Вызывает SetupIrisSupport(Target)
```

<a id="sym-2000"></a>

## SocketSubsystemEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/SocketSubsystemEOS.Build.cs, строка 9 · method

```
SocketSubsystemEOS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Записывает в Type значение ModuleType.CPlusPlus
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "EOSShared", "NetCore", "Sockets", "OnlineSubsystemUtils" } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreOnline", "CoreUObject", "EOSShared", "EOSSDK" } )
```

