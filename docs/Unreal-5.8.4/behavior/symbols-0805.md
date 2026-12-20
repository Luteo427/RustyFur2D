# Записи 804001–805000

[По модулям](README.md) · [Предыдущий том](symbols-0804.md) · [Следующий том](symbols-0806.md)

<a id="sym-804001"></a>

## FDisplayClusterConfigurationICVFX_LightcardSettings::ShouldUseUVLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 459 · prototype

```
bool FDisplayClusterConfigurationICVFX_LightcardSettings::ShouldUseUVLightCard(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803714)

Комментарий исходника

```
Returns true if the use of the UVLightCard is allowed
```

<a id="sym-804002"></a>

## FDisplayClusterConfigurationICVFX_LightcardSettings::GetLightCardRenderMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 462 · prototype

```
EDisplayClusterShaderParametersICVFX_LightCardRenderMode FDisplayClusterConfigurationICVFX_LightcardSettings::GetLightCardRenderMode(const EDisplayClusterConfigurationICVFX_PerLightcardRenderMode InPerLightcardRenderMode,const UDisplayClusterConfigurationViewport * InViewportConfiguration=nullptr) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803716)

Комментарий исходника

```
Get lightcard render mode.
```

<a id="sym-804003"></a>

## FDisplayClusterConfigurationICVFX_LightcardSettings::GetLightCardRenderModeOverride

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 465 · prototype

```
EDisplayClusterShaderParametersICVFX_LightCardRenderMode FDisplayClusterConfigurationICVFX_LightcardSettings::GetLightCardRenderModeOverride(const UDisplayClusterConfigurationViewport * InViewportConfiguration) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803715)

Комментарий исходника

```
Get LC render mode override.
```

<a id="sym-804004"></a>

## FDisplayClusterConfigurationICVFX_CameraRenderSettings::FDisplayClusterConfigurationICVFX_CameraRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 539 · prototype

```
FDisplayClusterConfigurationICVFX_CameraRenderSettings::FDisplayClusterConfigurationICVFX_CameraRenderSettings()
```

[Разбор связанной реализации](symbols-0804.md#sym-803680)

<a id="sym-804005"></a>

## FDisplayClusterConfigurationICVFX_CameraRenderSettings::SetupViewInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 578 · prototype

```
void FDisplayClusterConfigurationICVFX_CameraRenderSettings::SetupViewInfo(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,FMinimalViewInfo & InOutViewInfo) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803681)

Комментарий исходника

```
Propagates general render related settings to the view info.
```

<a id="sym-804006"></a>

## FDisplayClusterConfigurationICVFX_CameraMotionBlur::SetupViewInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 625 · prototype

```
void FDisplayClusterConfigurationICVFX_CameraMotionBlur::SetupViewInfo(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,FMinimalViewInfo & InOutViewInfo) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803722)

Комментарий исходника

```
Propagates Motion Blur related settings to the view info.
```

<a id="sym-804007"></a>

## FDisplayClusterConfigurationICVFX_CameraDepthOfField::GetCompensationLUT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 638 · prototype

```
UTexture2D * FDisplayClusterConfigurationICVFX_CameraDepthOfField::GetCompensationLUT(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803723)

Комментарий исходника

```
Get the CompensationLUT texture corresponding to the current settings.

@param InStageSettings - it can be used for global LUT settings.
```

<a id="sym-804008"></a>

## FDisplayClusterConfigurationICVFX_CameraDepthOfField::UpdateDynamicCompensationLUT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 671 · prototype

```
void FDisplayClusterConfigurationICVFX_CameraDepthOfField::UpdateDynamicCompensationLUT()
```

[Разбор связанной реализации](symbols-0804.md#sym-803718)

Комментарий исходника

```
Processes the compensation LUT by adding any needed DoF gain and writes the result to the dynamic compensation LUT texture
```

<a id="sym-804009"></a>

## FDisplayClusterConfigurationICVFX_CameraCustomFrustum::SetupViewInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 761 · prototype

```
void FDisplayClusterConfigurationICVFX_CameraCustomFrustum::SetupViewInfo(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings,FMinimalViewInfo & InOutViewInfo) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803719)

Комментарий исходника

```
Propagates Custom Frustum related settings to the view info.
```

<a id="sym-804010"></a>

## FDisplayClusterConfigurationICVFX_CameraCustomFrustum::GetCameraFieldOfViewMultiplier

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 764 · prototype

```
float FDisplayClusterConfigurationICVFX_CameraCustomFrustum::GetCameraFieldOfViewMultiplier(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803720)

Комментарий исходника

```
Get camera FOV multiplier.
```

<a id="sym-804011"></a>

## FDisplayClusterConfigurationICVFX_CameraCustomFrustum::GetCameraAdaptResolutionRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 767 · prototype

```
float FDisplayClusterConfigurationICVFX_CameraCustomFrustum::GetCameraAdaptResolutionRatio(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803721)

Комментарий исходника

```
Get camera adapt resolution ratio.
```

<a id="sym-804012"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::IsICVFXEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 784 · prototype

```
bool FDisplayClusterConfigurationICVFX_CameraSettings::IsICVFXEnabled(const class UDisplayClusterConfigurationData & InConfigurationData,const FString & InClusterNodeId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803693)

Комментарий исходника

```
Returns true if this camera is active
@param InConfigurationData - cluster configuration data
@param InClusterNodeId     - current cluster node name

@return - true if this camera can be used
```

<a id="sym-804013"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetExternalCineCameraActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 787 · prototype

```
ACineCameraActor * FDisplayClusterConfigurationICVFX_CameraSettings::GetExternalCineCameraActor() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803691)

Комментарий исходника

```
Returns the CineCameraActor from the 'ExternalCameraActor' parameter.
```

<a id="sym-804014"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetExternalCineCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 790 · prototype

```
UCineCameraComponent * FDisplayClusterConfigurationICVFX_CameraSettings::GetExternalCineCameraComponent() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803692)

Комментарий исходника

```
Returns the CineCameraComponent from the 'ExternalCameraActor' parameter.
```

<a id="sym-804015"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::FDisplayClusterConfigurationICVFX_CameraSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 793 · prototype

```
FDisplayClusterConfigurationICVFX_CameraSettings::FDisplayClusterConfigurationICVFX_CameraSettings()
```

[Разбор связанной реализации](symbols-0804.md#sym-803690)

<a id="sym-804016"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::FindInnerFrustumOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 796 · prototype

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_CameraSettings::FindInnerFrustumOCIOConfiguration(const FString & InClusterNodeId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803694)

Комментарий исходника

```
Return InCamera OCIO configuration for the specified cluster node. Return nullptr if no OCIO.
```

<a id="sym-804017"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::FindChromakeyOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 799 · prototype

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_CameraSettings::FindChromakeyOCIOConfiguration(const FString & InClusterNodeId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803695)

Комментарий исходника

```
Return Chromakey OCIO configuration for the specified cluster node. Return nullptr if no OCIO.
```

<a id="sym-804018"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::IsInnerFrustumViewportSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 801 · prototype

```
bool FDisplayClusterConfigurationICVFX_CameraSettings::IsInnerFrustumViewportSettingsEqual(const FString & InClusterNodeId1,const FString & InClusterNodeId2) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803696)

<a id="sym-804019"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::IsChromakeyViewportSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 802 · prototype

```
bool FDisplayClusterConfigurationICVFX_CameraSettings::IsChromakeyViewportSettingsEqual(const FString & InClusterNodeId1,const FString & InClusterNodeId2) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803697)

<a id="sym-804020"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraSoftEdge

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 806 · function

```
FVector4 FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraSoftEdge(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const UCineCameraComponent & InCineCameraComponent) const
```

Возвращает результат FVector4 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–806

```
806 Возвращает FVector4()
```

<a id="sym-804021"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraBufferRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 809 · prototype

```
float FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraBufferRatio(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803698)

Комментарий исходника

```
Get camera buffer ratio.
```

<a id="sym-804022"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraUpscalerSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 812 · prototype

```
void FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraUpscalerSettings(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,FDisplayClusterUpscalerSettings & OutUpscalerSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803699)

Комментарий исходника

```
Get camera upscale settings.
```

<a id="sym-804023"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraFrameSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 816 · function

```
FIntPoint FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraFrameSize(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const UCineCameraComponent & InCineCameraComponent) const
```

Возвращает результат FIntPoint с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–816

```
816 Возвращает FIntPoint(0, 0)
```

<a id="sym-804024"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraFrameAspectRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 820 · function

```
float FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraFrameAspectRatio(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const UCineCameraComponent & InCineCameraComponent) const
```

AST · строки 820–820

```
820 Возвращает 0.f
```

<a id="sym-804025"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraBorder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 824 · function

```
bool FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraBorder(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,FLinearColor & OutBorderColor,float & OutBorderThickness) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 824–824

```
824 Возвращает false
```

<a id="sym-804026"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::SetupViewInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 827 · prototype

```
void FDisplayClusterConfigurationICVFX_CameraSettings::SetupViewInfo(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,FMinimalViewInfo & InOutViewInfo)
```

[Разбор связанной реализации](symbols-0804.md#sym-803700)

Комментарий исходника

```
Sets up view info for each relevant setting such as render, custom frustrum and motion blur settings.
```

<a id="sym-804027"></a>

## FDisplayClusterConfigurationICVFX_StageSettings::FindViewportOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 916 · prototype

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_StageSettings::FindViewportOCIOConfiguration(const FString & InViewportId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803701)

Комментарий исходника

```
Return OCIO configuration for the specified viewport. Return nullptr if no OCIO.
```

<a id="sym-804028"></a>

## FDisplayClusterConfigurationICVFX_StageSettings::FindLightcardOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 919 · prototype

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_StageSettings::FindLightcardOCIOConfiguration(const FString & InViewportId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803702)

Комментарий исходника

```
Return LightCard OCIO configuration for the specified viewport. Return nullptr if no OCIO.
```

<a id="sym-804029"></a>

## FDisplayClusterConfigurationICVFX_StageSettings::GetCameraOverlappingRenderMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 922 · prototype

```
EDisplayClusterShaderParametersICVFX_CameraOverlappingRenderMode FDisplayClusterConfigurationICVFX_StageSettings::GetCameraOverlappingRenderMode() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803703)

Комментарий исходника

```
Get camera overlapping rendering mode.
```

<a id="sym-804030"></a>

## FDisplayClusterConfigurationMediaNodeBackbuffer::IsMediaOutputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 218 · prototype

```
bool FDisplayClusterConfigurationMediaNodeBackbuffer::IsMediaOutputAssigned() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803724)

Комментарий исходника

```
Returns true if at least one media output assigned
```

<a id="sym-804031"></a>

## FDisplayClusterConfigurationMediaViewport::IsMediaInputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 247 · prototype

```
bool FDisplayClusterConfigurationMediaViewport::IsMediaInputAssigned() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803727)

Комментарий исходника

```
Returns true if a media source assigned
```

<a id="sym-804032"></a>

## FDisplayClusterConfigurationMediaViewport::IsMediaOutputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 250 · prototype

```
bool FDisplayClusterConfigurationMediaViewport::IsMediaOutputAssigned() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803728)

Комментарий исходника

```
Returns true if at least one media output assigned
```

<a id="sym-804033"></a>

## FDisplayClusterConfigurationMediaICVFX::FDisplayClusterConfigurationMediaICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 288 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDisplayClusterConfigurationMediaICVFX::FDisplayClusterConfigurationMediaICVFX()
```

Явное объявление · строки 288–288

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-804034"></a>

## FDisplayClusterConfigurationMediaICVFX::~FDisplayClusterConfigurationMediaICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 289 · prototype

```
FDisplayClusterConfigurationMediaICVFX::~FDisplayClusterConfigurationMediaICVFX()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-804035"></a>

## FDisplayClusterConfigurationMediaICVFX::FDisplayClusterConfigurationMediaICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 290 · prototype

```
FDisplayClusterConfigurationMediaICVFX::FDisplayClusterConfigurationMediaICVFX(const FDisplayClusterConfigurationMediaICVFX &)
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-804036"></a>

## FDisplayClusterConfigurationMediaICVFX::FDisplayClusterConfigurationMediaICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 291 · prototype

```
FDisplayClusterConfigurationMediaICVFX::FDisplayClusterConfigurationMediaICVFX(FDisplayClusterConfigurationMediaICVFX &&)
```

Явное объявление · строки 291–291

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-804037"></a>

## FDisplayClusterConfigurationMediaICVFX::operator =

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 292 · prototype

```
FDisplayClusterConfigurationMediaICVFX & FDisplayClusterConfigurationMediaICVFX::operator =(const FDisplayClusterConfigurationMediaICVFX &)
```

Явное объявление · строки 292–292

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-804038"></a>

## FDisplayClusterConfigurationMediaICVFX::operator =

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 293 · prototype

```
FDisplayClusterConfigurationMediaICVFX & FDisplayClusterConfigurationMediaICVFX::operator =(FDisplayClusterConfigurationMediaICVFX &&)
```

Явное объявление · строки 293–293

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-804039"></a>

## FDisplayClusterConfigurationMediaICVFX::ShouldMediaICVFXSplitIntoTiles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 347 · prototype

```
bool FDisplayClusterConfigurationMediaICVFX::ShouldMediaICVFXSplitIntoTiles() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803730)

Комментарий исходника

```
Returns true if these media settings can be used for tiling.
```

<a id="sym-804040"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaICVFXTileFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 350 · prototype

```
EDisplayClusterViewportTileFlags FDisplayClusterConfigurationMediaICVFX::GetMediaICVFXTileFlags(const FString & NodeId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803731)

Комментарий исходника

```
Returns additional tile settings for the cluster node.
```

<a id="sym-804041"></a>

## FDisplayClusterConfigurationMediaICVFX::HasAnyMediaInputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 353 · prototype

```
bool FDisplayClusterConfigurationMediaICVFX::HasAnyMediaInputAssigned(const FString & NodeId,EDisplayClusterConfigurationMediaSplitType SplitType) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803733)

Комментарий исходника

```
Returns true if any media source of specified split-type is bound
```

<a id="sym-804042"></a>

## FDisplayClusterConfigurationMediaICVFX::HasAnyMediaOutputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 356 · prototype

```
bool FDisplayClusterConfigurationMediaICVFX::HasAnyMediaOutputAssigned(const FString & NodeId,EDisplayClusterConfigurationMediaSplitType SplitType) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803735)

Комментарий исходника

```
Returns true if any media output of specified split-type is bound
```

<a id="sym-804043"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaSource

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 359 · prototype

```
UMediaSource * FDisplayClusterConfigurationMediaICVFX::GetMediaSource(const FString & NodeId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803738)

Комментарий исходника

```
[FullFrame] Returns media source bound to a specific cluster node if configured for full-frame media
```

<a id="sym-804044"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaOutputGroups

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 362 · prototype

```
TArray<FDisplayClusterConfigurationMediaOutputGroup> FDisplayClusterConfigurationMediaICVFX::GetMediaOutputGroups(const FString & NodeId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803741)

Комментарий исходника

```
[FullFrame] Returns media outputs bound to a specific cluster node if configured for full-frame media
```

<a id="sym-804045"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaInputTiles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 365 · prototype

```
bool FDisplayClusterConfigurationMediaICVFX::GetMediaInputTiles(const FString & NodeId,TArray<FDisplayClusterConfigurationMediaUniformTileInput> & OutTiles) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803744)

Комментарий исходника

```
[UniformTiles] Returns all the tiles bound to a specific cluster node.
```

<a id="sym-804046"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaOutputTiles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 368 · prototype

```
bool FDisplayClusterConfigurationMediaICVFX::GetMediaOutputTiles(const FString & NodeId,TArray<FDisplayClusterConfigurationMediaUniformTileOutput> & OutTiles) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803747)

Комментарий исходника

```
[UniformTiles] Returns all the tiles bound to a specific cluster node.
```

<a id="sym-804047"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaOutputs

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 372 · function

```
TArray<UMediaOutput * > FDisplayClusterConfigurationMediaICVFX::GetMediaOutputs(const FString & NodeId) const
```

AST · строки 372–375

```
374 Возвращает {}
```

<a id="sym-804048"></a>

## FDisplayClusterConfigurationMediaICVFX::GetOutputSyncPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 378 · function

```
UDisplayClusterMediaOutputSynchronizationPolicy * FDisplayClusterConfigurationMediaICVFX::GetOutputSyncPolicy(const FString & NodeId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 378–381

```
380 Возвращает nullptr
```

<a id="sym-804049"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 384 · function

```
UMediaOutput * FDisplayClusterConfigurationMediaICVFX::GetMediaOutput(const FString & NodeId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 384–387

```
386 Возвращает nullptr
```

<a id="sym-804050"></a>

## FDisplayClusterConfigurationMediaICVFX::IsMediaSharingNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 390 · function

```
bool FDisplayClusterConfigurationMediaICVFX::IsMediaSharingNode(const FString & InNodeId) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 390–393

```
392 Возвращает false
```

<a id="sym-804051"></a>

## FDisplayClusterConfigurationMediaICVFX::IsMediaInputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 396 · function

```
bool FDisplayClusterConfigurationMediaICVFX::IsMediaInputAssigned(const FString & NodeId) const
```

Возвращает результат HasAnyMediaInputAssigned с аргументами NodeId, EDisplayClusterConfigurationMediaSplitType::FullFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает HasAnyMediaInputAssigned(NodeId, EDisplayClusterConfigurationMediaSplitType::FullFrame)
```

<a id="sym-804052"></a>

## FDisplayClusterConfigurationMediaICVFX::IsMediaOutputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Media.h, строка 402 · function

```
bool FDisplayClusterConfigurationMediaICVFX::IsMediaOutputAssigned(const FString & NodeId) const
```

Возвращает результат HasAnyMediaOutputAssigned с аргументами NodeId, EDisplayClusterConfigurationMediaSplitType::FullFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает HasAnyMediaOutputAssigned(NodeId, EDisplayClusterConfigurationMediaSplitType::FullFrame)
```

<a id="sym-804053"></a>

## IDisplayClusterMediaOutputSynchronizationPolicyHandler::~IDisplayClusterMediaOutputSynchronizationPolicyHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_MediaSync.h, строка 21 · prototype

```
IDisplayClusterMediaOutputSynchronizationPolicyHandler::~IDisplayClusterMediaOutputSynchronizationPolicyHandler()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-804054"></a>

## IDisplayClusterMediaOutputSynchronizationPolicyHandler::IsCaptureTypeSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_MediaSync.h, строка 24 · prototype

```
bool IDisplayClusterMediaOutputSynchronizationPolicyHandler::IsCaptureTypeSupported(UMediaCapture * MediaCapture) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804055"></a>

## IDisplayClusterMediaOutputSynchronizationPolicyHandler::StartSynchronization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_MediaSync.h, строка 27 · prototype

```
bool IDisplayClusterMediaOutputSynchronizationPolicyHandler::StartSynchronization(UMediaCapture * MediaCapture,const FString & MediaId)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804056"></a>

## IDisplayClusterMediaOutputSynchronizationPolicyHandler::StopSynchronization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_MediaSync.h, строка 30 · prototype

```
void IDisplayClusterMediaOutputSynchronizationPolicyHandler::StopSynchronization()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804057"></a>

## IDisplayClusterMediaOutputSynchronizationPolicyHandler::IsRunning

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_MediaSync.h, строка 33 · prototype

```
bool IDisplayClusterMediaOutputSynchronizationPolicyHandler::IsRunning()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804058"></a>

## IDisplayClusterMediaOutputSynchronizationPolicyHandler::GetPolicyClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_MediaSync.h, строка 36 · prototype

```
TSubclassOf<UDisplayClusterMediaOutputSynchronizationPolicy> IDisplayClusterMediaOutputSynchronizationPolicyHandler::GetPolicyClass() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804059"></a>

## UDisplayClusterMediaOutputSynchronizationPolicy::GetHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_MediaSync.h, строка 51 · prototype

```
TSharedPtr<IDisplayClusterMediaOutputSynchronizationPolicyHandler> UDisplayClusterMediaOutputSynchronizationPolicy::GetHandler()
```

Явное объявление · строки 51–51

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-804060"></a>

## FDisplayClusterConfigurationOCIOConfiguration::Serialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_OCIO.h, строка 34 · prototype

```
bool FDisplayClusterConfigurationOCIOConfiguration::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0804.md#sym-803750)

<a id="sym-804061"></a>

## FDisplayClusterConfigurationOCIOConfiguration::PostSerialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_OCIO.h, строка 35 · prototype

```
void FDisplayClusterConfigurationOCIOConfiguration::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0804.md#sym-803751)

<a id="sym-804062"></a>

## FDisplayClusterConfigurationOCIOProfile::Serialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_OCIO.h, строка 75 · prototype

```
bool FDisplayClusterConfigurationOCIOProfile::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0804.md#sym-803752)

<a id="sym-804063"></a>

## FDisplayClusterConfigurationOCIOProfile::PostSerialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_OCIO.h, строка 76 · prototype

```
void FDisplayClusterConfigurationOCIOProfile::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0804.md#sym-803753)

<a id="sym-804064"></a>

## FDisplayClusterConfigurationOCIOProfile::IsEnabledForObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_OCIO.h, строка 79 · prototype

```
bool FDisplayClusterConfigurationOCIOProfile::IsEnabledForObject(const FString & InObjectId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803754)

Комментарий исходника

```
Return true if the configuration is valid for the input object
```

<a id="sym-804065"></a>

## FDisplayClusterConfigurationViewport_ColorGradingSettings::FDisplayClusterConfigurationViewport_ColorGradingSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Postprocess.h, строка 60 · function

```
FDisplayClusterConfigurationViewport_ColorGradingSettings::FDisplayClusterConfigurationViewport_ColorGradingSettings()
```

AST · строки 60–66

```
61 Инициализирует — : bOverride_Saturation(false) , bOverride_Contrast(false) , bOverride_Gamma(false) , bOverride_Gain(false) , bOverride_Offset(false)
66 Пустое тело функции.
```

<a id="sym-804066"></a>

## FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings::FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Postprocess.h, строка 105 · function

```
FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings::FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings()
```

AST · строки 105–109

```
106 Инициализирует — : bOverride_TemperatureType(0) , bOverride_WhiteTemp(0) , bOverride_WhiteTint(0)
109 Пустое тело функции.
```

<a id="sym-804067"></a>

## FDisplayClusterConfigurationViewport_ColorGradingMiscSettings::FDisplayClusterConfigurationViewport_ColorGradingMiscSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Postprocess.h, строка 140 · function

```
FDisplayClusterConfigurationViewport_ColorGradingMiscSettings::FDisplayClusterConfigurationViewport_ColorGradingMiscSettings()
```

AST · строки 140–148

```
141 Инициализирует — : bOverride_BlueCorrection(0) , bOverride_ExpandGamut(0) , bOverride_SceneColorTint(0) , BlueCorrection(0) , ExpandGamut(0) , SceneColorTint(ForceInitToZero)
147 Пустое тело функции.
```

<a id="sym-804068"></a>

## FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings::FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Postprocess.h, строка 175 · function

```
FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings::FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings()
```

AST · строки 175–188

```
176 Инициализирует — : bOverride_AutoExposureBias(0) , bOverride_ColorCorrectionHighlightsMin(0) , bOverride_ColorCorrectionHighlightsMax(0) , bOverride_ColorCorrectionShadowsMax(0) , Global() , Shadows() , ColorCorrectionShadowsMax(0) , Midtones() , Highlights() , ColorCorrectionHighlightsMin(0) , ColorCorrectionHighlightsMax(1)
187 Пустое тело функции.
```

<a id="sym-804069"></a>

## FDisplayClusterConfigurationTile_Settings::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Tile.h, строка 22 · prototype

```
bool FDisplayClusterConfigurationTile_Settings::IsEnabled(const struct FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803755)

Комментарий исходника

```
Return true if tile rendering can be used.
```

<a id="sym-804070"></a>

## FDisplayClusterConfigurationTile_Settings::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Tile.h, строка 25 · prototype

```
bool FDisplayClusterConfigurationTile_Settings::IsValid(const FIntPoint & InTilesLayout)
```

[Разбор связанной реализации](symbols-0804.md#sym-803756)

Комментарий исходника

```
Layout validation.
```

<a id="sym-804071"></a>

## FDisplayClusterConfigurationUpscalerSettings::GetUpscalerSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Upscaler.h, строка 35 · prototype

```
bool FDisplayClusterConfigurationUpscalerSettings::GetUpscalerSettings(const FDisplayClusterConfigurationUpscalerSettings * InDefaultUpscalerSettings,FDisplayClusterUpscalerSettings & OutUpscalerSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803759)

Комментарий исходника

```
Get upscaler settings.
```

<a id="sym-804072"></a>

## FDisplayClusterConfigurationViewport_ICVFX::GetLightCardRenderMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 44 · function

```
EDisplayClusterShaderParametersICVFX_LightCardRenderMode FDisplayClusterConfigurationViewport_ICVFX::GetLightCardRenderMode(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 44–47

```
46 Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::None
```

<a id="sym-804073"></a>

## FDisplayClusterConfigurationViewport_ICVFX::GetViewportICVFXFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 51 · function

```
EDisplayClusterViewportICVFXFlags FDisplayClusterConfigurationViewport_ICVFX::GetViewportICVFXFlags(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 51–54

```
53 Возвращает EDisplayClusterViewportICVFXFlags::None
```

<a id="sym-804074"></a>

## FDisplayClusterConfigurationViewport_ICVFX::GetOverrideChromakeyType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 56 · prototype

```
EDisplayClusterConfigurationICVFX_OverrideChromakeyType FDisplayClusterConfigurationViewport_ICVFX::GetOverrideChromakeyType(const FString & CameraId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803762)

<a id="sym-804075"></a>

## UDisplayClusterConfigurationViewport::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 176 · prototype

```
UDisplayClusterConfigurationViewport::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostEditChangeChainProperty,const FPropertyChangedChainEvent &)
```

Явное объявление · строки 176–176

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostEditChangeChainProperty,const FPropertyChangedChainEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-804076"></a>

## UDisplayClusterConfigurationViewport::UDisplayClusterConfigurationViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 181 · prototype

```
UDisplayClusterConfigurationViewport::UDisplayClusterConfigurationViewport()
```

[Разбор связанной реализации](symbols-0804.md#sym-803644)

<a id="sym-804077"></a>

## UDisplayClusterConfigurationViewport::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 185 · prototype

```
void UDisplayClusterConfigurationViewport::PostLoad()
```

[Разбор связанной реализации](symbols-0804.md#sym-803645)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-804078"></a>

## UDisplayClusterConfigurationViewport::PreEditChange

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 188 · prototype

```
void UDisplayClusterConfigurationViewport::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0804.md#sym-803646)

<a id="sym-804079"></a>

## UDisplayClusterConfigurationViewport::PostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 189 · prototype

```
void UDisplayClusterConfigurationViewport::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0804.md#sym-803647)

<a id="sym-804080"></a>

## UDisplayClusterConfigurationViewport::GetReferencedMeshNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 194 · prototype

```
void UDisplayClusterConfigurationViewport::GetReferencedMeshNames(TArray<FString> & OutMeshNames) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803666)

<a id="sym-804081"></a>

## UDisplayClusterConfigurationViewport::IsViewportEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 197 · function

```
bool UDisplayClusterConfigurationViewport::IsViewportEnabled() const
```

AST · строки 197–200

```
199 Возвращает bAllowRendering
```

<a id="sym-804082"></a>

## UDisplayClusterConfigurationViewport::GetViewportICVFXFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 203 · prototype

```
EDisplayClusterViewportICVFXFlags UDisplayClusterConfigurationViewport::GetViewportICVFXFlags(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803760)

Комментарий исходника

```
Get ICVFX settings flags for viewport
```

<a id="sym-804083"></a>

## UDisplayClusterConfigurationViewport::GetViewportChromakeyType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 206 · prototype

```
EDisplayClusterShaderParametersICVFX_ChromakeySource UDisplayClusterConfigurationViewport::GetViewportChromakeyType(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FString & InCameraId,const struct FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803761)

Комментарий исходника

```
Returns the chromakey type for this viewport used by the specified ICVFX camera.
```

<a id="sym-804084"></a>

## UDisplayClusterConfigurationViewport::EnablePreviewTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 213 · prototype

```
void UDisplayClusterConfigurationViewport::EnablePreviewTexture()
```

[Разбор связанной реализации](symbols-0804.md#sym-803648)

Комментарий исходника

```
Enable the preview texture. Only should be called by the object managing the preview texture state.
```

<a id="sym-804085"></a>

## UDisplayClusterConfigurationViewport::DisablePreviewTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 219 · prototype

```
bool UDisplayClusterConfigurationViewport::DisablePreviewTexture()
```

[Разбор связанной реализации](symbols-0804.md#sym-803649)

Комментарий исходника

```
Signal that the preview texture should be disabled.
@return True if the preview texture was disabled. False if it was already disabled.
```

<a id="sym-804086"></a>

## UDisplayClusterConfigurationViewport::IsPreviewTextureAllowed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 222 · function

```
bool UDisplayClusterConfigurationViewport::IsPreviewTextureAllowed() const
```

AST · строки 222–222

```
222 Возвращает bAllowPreviewTexture
```

<a id="sym-804087"></a>

## UDisplayClusterConfigurationViewport::OnPreCompile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Viewport.h, строка 225 · prototype

```
void UDisplayClusterConfigurationViewport::OnPreCompile(class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0804.md#sym-803650)

<a id="sym-804088"></a>

## FDisplayClusterConfigurationViewport_RemapData::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ViewportRemap.h, строка 46 · prototype

```
bool FDisplayClusterConfigurationViewport_RemapData::IsValid() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803763)

Комментарий исходника

```
Determines if the remap has non-trivial transformations to apply to a viewport
```

<a id="sym-804089"></a>

## FDisplayClusterConfigurationViewport_RemapData::IsRotating

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ViewportRemap.h, строка 49 · prototype

```
bool FDisplayClusterConfigurationViewport_RemapData::IsRotating() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803764)

Комментарий исходника

```
Determines if the remap has a non-trivial rotation to apply to the viewport
```

<a id="sym-804090"></a>

## FDisplayClusterConfigurationViewport_RemapData::IsFlipping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ViewportRemap.h, строка 52 · prototype

```
bool FDisplayClusterConfigurationViewport_RemapData::IsFlipping() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803765)

Комментарий исходника

```
Determines if the remap is applying a flip to the viewport
```

<a id="sym-804091"></a>

## DisplayClusterConfiguration::GetCurrentConfigurationSchemeMarker

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationVersion.h, строка 17 · function

```
const TCHAR * DisplayClusterConfiguration::GetCurrentConfigurationSchemeMarker()
```

Возвращает результат TEXT с аргументами "5.00". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("5.00")
```

<a id="sym-804092"></a>

## IDisplayClusterConfiguration::~IDisplayClusterConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/IDisplayClusterConfiguration.h, строка 23 · prototype

```
IDisplayClusterConfiguration::~IDisplayClusterConfiguration()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-804093"></a>

## IDisplayClusterConfiguration::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/IDisplayClusterConfiguration.h, строка 32 · function

```
IDisplayClusterConfiguration & IDisplayClusterConfiguration::Get()
```

Границы Ctags · строки 32–35

```
34 Возвращает FModuleManager::GetModuleChecked<IDisplayClusterConfiguration>(IDisplayClusterConfiguration::ModuleName)
```

<a id="sym-804094"></a>

## IDisplayClusterConfiguration::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/IDisplayClusterConfiguration.h, строка 42 · function

```
bool IDisplayClusterConfiguration::IsAvailable()
```

AST · строки 42–45

```
44 Возвращает FModuleManager::Get().IsModuleLoaded(IDisplayClusterConfiguration::ModuleName)
```

<a id="sym-804095"></a>

## IDisplayClusterConfiguration::SetIsSnapshotTransacting

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/IDisplayClusterConfiguration.h, строка 52 · prototype

```
void IDisplayClusterConfiguration::SetIsSnapshotTransacting(bool bIsSnapshot)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804096"></a>

## IDisplayClusterConfiguration::IsTransactingSnapshot

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/IDisplayClusterConfiguration.h, строка 57 · prototype

```
bool IDisplayClusterConfiguration::IsTransactingSnapshot() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804097"></a>

## IDisplayClusterConfiguration::GetConfigVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/IDisplayClusterConfiguration.h, строка 66 · prototype

```
EDisplayClusterConfigurationVersion IDisplayClusterConfiguration::GetConfigVersion(const FString & FilePath)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804098"></a>

## IDisplayClusterConfiguration::LoadConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/IDisplayClusterConfiguration.h, строка 76 · prototype

```
UDisplayClusterConfigurationData * IDisplayClusterConfiguration::LoadConfig(const FString & FilePath,UObject * Owner=nullptr)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804099"></a>

## IDisplayClusterConfiguration::SaveConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/IDisplayClusterConfiguration.h, строка 86 · prototype

```
bool IDisplayClusterConfiguration::SaveConfig(const UDisplayClusterConfigurationData * Config,const FString & FilePath)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804100"></a>

## IDisplayClusterConfiguration::ConfigAsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/IDisplayClusterConfiguration.h, строка 96 · prototype

```
bool IDisplayClusterConfiguration::ConfigAsString(const UDisplayClusterConfigurationData * Config,FString & OutString) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-804101"></a>

## UAssetDefinition_DisplayClusterBlueprint::GetAssetDisplayName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.cpp, строка 11 · function

```
FText UAssetDefinition_DisplayClusterBlueprint::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayClusterBlueprint_AssetName", "nDisplay Config". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("DisplayClusterBlueprint_AssetName", "nDisplay Config")
```

<a id="sym-804102"></a>

## UAssetDefinition_DisplayClusterBlueprint::GetAssetColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.cpp, строка 16 · function

```
FLinearColor UAssetDefinition_DisplayClusterBlueprint::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 188, 212. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FColor(0, 188, 212)
```

<a id="sym-804103"></a>

## UAssetDefinition_DisplayClusterBlueprint::GetAssetClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.cpp, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DisplayClusterBlueprint::GetAssetClass() const
```

Возвращает результат UDisplayClusterBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UDisplayClusterBlueprint::StaticClass()
```

<a id="sym-804104"></a>

## UAssetDefinition_DisplayClusterBlueprint::GetAssetCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.cpp, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DisplayClusterBlueprint::GetAssetCategories() const
```

AST · строки 26–34

```
28 Объявляет — static const auto Categories = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("DisplayClusterBlueprint_AssetCategory", "Virtual Production")), LOCTEXT("DisplayClusterBlueprint_CategorySection", "nDisplay"), ECategoryMenuType::Section) };
33 Возвращает Categories
```

<a id="sym-804105"></a>

## UAssetDefinition_DisplayClusterBlueprint::GetSourceFiles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.cpp, строка 36 · function

```
EAssetCommandResult UAssetDefinition_DisplayClusterBlueprint::GetSourceFiles(const FAssetSourceFilesArgs & InArgs,TFunctionRef<bool (const FAssetSourceFilesResult & InSourceFile)> SourceFileFunc) const
```

AST · строки 36–61

```
38 Перебор — for (const FAssetData& AssetData : InArgs.Assets)
40   Если (const UDisplayClusterBlueprint* Asset = Cast<UDisplayClusterBlueprint>(AssetData.GetAsset()))
42     Если (UDisplayClusterConfigurationData* ConfigData = Asset->GetConfig())
44       Объявляет — const FString& Path = ConfigData->ImportedPath;
45       Если (!Path.IsEmpty())
47         Объявляет — FAssetSourceFilesResult Result;
48         Записывает в Result.FilePath значение Path
49         Записывает в Result.DisplayLabel значение Path
51         Если (!SourceFileFunc(Result))
53           Выходит из ближайшего цикла или switch — break;
60 Возвращает EAssetCommandResult::Handled
```

<a id="sym-804106"></a>

## UAssetDefinition_DisplayClusterBlueprint::OpenAssets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.cpp, строка 63 · function

```
EAssetCommandResult UAssetDefinition_DisplayClusterBlueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 63–84

```
65 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
67 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
68 Цикл — for (TArray<UObject*>::TConstIterator ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
70   Если (UDisplayClusterBlueprint* BP = Cast<UDisplayClusterBlueprint>(*ObjIt))
72     Если (BP->bIsNewlyCreated && BP->GetConfig() == nullptr)
75       Вызывает UDisplayClusterConfiguratorFactory::SetupNewBlueprint(BP)
78     Объявляет — TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> BlueprintEditor(new FDisplayClusterConfiguratorBlueprintEditor());
79     Вызывает BlueprintEditor->InitDisplayClusterBlueprintEditor(Mode, OpenArgs.ToolkitHost, BP)
83 Возвращает EAssetCommandResult::Handled
```

<a id="sym-804107"></a>

## UAssetDefinition_DisplayClusterBlueprint::GetAssetDisplayName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.h, строка 15 · prototype

```
FText UAssetDefinition_DisplayClusterBlueprint::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804101)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-804108"></a>

## UAssetDefinition_DisplayClusterBlueprint::GetAssetColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_DisplayClusterBlueprint::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804102)

<a id="sym-804109"></a>

## UAssetDefinition_DisplayClusterBlueprint::GetAssetClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DisplayClusterBlueprint::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804103)

<a id="sym-804110"></a>

## UAssetDefinition_DisplayClusterBlueprint::GetAssetCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DisplayClusterBlueprint::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804104)

<a id="sym-804111"></a>

## UAssetDefinition_DisplayClusterBlueprint::CanImport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.h, строка 19 · function

```
bool UAssetDefinition_DisplayClusterBlueprint::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-804112"></a>

## UAssetDefinition_DisplayClusterBlueprint::GetSourceFiles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_DisplayClusterBlueprint::GetSourceFiles(const FAssetSourceFilesArgs & InArgs,TFunctionRef<bool (const FAssetSourceFilesResult & InSourceFile)> SourceFileFunc) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804105)

<a id="sym-804113"></a>

## UAssetDefinition_DisplayClusterBlueprint::OpenAssets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/AssetDefinition/AssetDefinition_DisplayClusterBlueprint.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_DisplayClusterBlueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804106)

<a id="sym-804114"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::FScopedTemporaryTransactions::FScopedTemporaryTransactions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 41 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::FScopedTemporaryTransactions::FScopedTemporaryTransactions()
```

AST · строки 41–54

```
43 Если (GEditor)
46   Вызывает GEditor->Trans->SetUndoBarrier()
49   Записывает в StartTransactionIdx значение GEditor->Trans->GetCurrentUndoBarrier()
52   Записывает в GEditor->bSuspendBroadcastPostUndoRedo значение true
```

<a id="sym-804115"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::FScopedTemporaryTransactions::~FScopedTemporaryTransactions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 56 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::FScopedTemporaryTransactions::~FScopedTemporaryTransactions()
```

AST · строки 56–88

```
58 Если (GEditor)
60   Записывает в GEditor->bSuspendBroadcastPostUndoRedo значение false
65   Объявляет — UTransBuffer* TransBuffer = CastChecked<UTransBuffer>(GEditor->Trans);
66   Объявляет — const int32 ScopedTransactionsPerformed = TransBuffer->UndoBuffer.Num() - StartTransactionIdx;
68   Если (ScopedTransactionsPerformed > 0 && StartTransactionIdx >= 0 && StartTransactionIdx < TransBuffer->UndoBuffer.Num() && (StartTransactionIdx + ScopedTransactionsPerformed - 1) < TransBuffer->UndoBuffer.Num())
74     Вызывает TransBuffer->UndoBuffer.RemoveAt(StartTransactionIdx, ScopedTransactionsPerformed)
78     Записывает в TransBuffer->UndoCount значение 0
81     Вызывает TransBuffer->OnUndoBufferChanged().Broadcast()
86   Вызывает GEditor->Trans->RemoveUndoBarrier()
```

<a id="sym-804116"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 98 · function

```
UDisplayClusterConfigurationClusterNode * UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & Toolkit,UDisplayClusterConfigurationCluster * Cluster,const FDisplayClusterConfigurationRectangle & PresetRect,TSharedPtr<FScopedTransaction> & OutTransaction,FString PresetHost)
```

Границы Ctags · строки 98–224

```
109 Если (!IsValid(Cluster))
111   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot add a new cluster node: the cluster is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
115   Возвращает nullptr
118 Объявляет — UDisplayClusterConfigurationClusterNode* NodeTemplate = NewObject<UDisplayClusterConfigurationClusterNode>(Toolkit->GetBlueprintObj(), NAME_None, RF_Transactional | RF_ArchetypeObject | RF_Public);
119 Записывает в NodeTemplate->WindowRect значение FDisplayClusterConfigurationRectangle(PresetRect)
120 Записывает в NodeTemplate->Host значение PresetHost
122 Объявляет — TArray<FString> ParentItems;
123 Вызывает ParentItems.Add("Cluster")
125 Объявляет — const FString InitialName = GetUniqueNameForClusterNode(DefaultNewClusterNodeName, Cluster, true);
127 Объявляет — bool bAutoposition = true;
128 Объявляет — bool bAddViewport = true;
129 Объявляет — const TSharedRef<SWidget> ClusterNodeFooter = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SCheckBox) .IsChecked_Lambda([&bAutoposition]() { return bAutoposition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&bAutoposition](ECheckBoxState NewState) { bAutoposition = NewState == ECheckBoxState::Checked; }) .ToolTipText(LOCTEXT("AddNewClusterNode_AutoPositionToolTip", "When checked, auto-positions the new cluster node to prevent overlap with other cluster nodes in the same host")) [ SNew(STextBlock) .Text(LOCTEXT("AddNewClusterNode_AutoPositionLabel", "Adjust Cluster Node Position to Prevent Overlap")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SCheckBox) .IsChecked_Lambda([&bAddViewport]() { return bAddViewport ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&bAddViewport](ECheckBoxState NewState) { bAddViewport = NewState == ECheckBoxState::Checked; }) .ToolTipText(LOCTEXT("AddNewClusterNode_AddViewportToolTip", "When checked, adds a new viewport to the cluster node when created that matches the size of the Node application window")) [ SNew(STextBlock) .Text(LOCTEXT("AddNewClusterNode_AddViewportLabel", "Add Viewport to New Cluster Node")) ] ];
158 Объявляет — const TSharedRef<SDisplayClusterConfiguratorNewClusterItemDialog> DialogContent = SNew(SDisplayClusterConfiguratorNewClusterItemDialog, NodeTemplate) .ParentItemOptions(ParentItems) .InitiallySelectedParentItem("Cluster") .PresetItemOptions(FDisplayClusterConfiguratorPresetSize::CommonPresets) .InitiallySelectedPreset(FDisplayClusterConfiguratorPresetSize::CommonPresets[FDisplayClusterConfiguratorPresetSize::DefaultPreset]) .InitialName(InitialName) .MaxWindowWidth(NewClusterItemDialogSize.X) .MaxWindowHeight(NewClusterItemDialogSize.Y) .FooterContent(ClusterNodeFooter) .OnPresetChanged_Lambda([=](FVector2D Size) { NodeTemplate->WindowRect.W = Size.X; NodeTemplate->WindowRect.H = Size.Y; });
170 Объявляет — UE::DisplayClusterConfiguratorClusterEditorUtils::FScopedTemporaryTransactions ScopedTransactionsForModal;
171 Вызывает ShowNewClusterItemDialogWindow(DialogContent, nullptr, LOCTEXT("AddNewClusterNode_DialogTitle", "Add New Cluster Node"), NewClusterItemDialogSize)
174 Объявляет — UDisplayClusterConfigurationClusterNode* NewNode = nullptr;
176 Если (DialogContent->WasAccepted())
178   Записывает в OutTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("AddClusterNode", "Add Cluster Node"))
180   Объявляет — const FString ItemName = DialogContent->GetItemName();
181   Вызывает NodeTemplate->SetFlags(RF_Transactional)
183   Если (bAutoposition)
185     Объявляет — const FVector2D DesiredPosition = FVector2D(NodeTemplate->WindowRect.X, NodeTemplate->WindowRect.Y);
186     Объявляет — const FVector2D DesiredSize = FVector2D(NodeTemplate->WindowRect.W, NodeTemplate->WindowRect.H);
187     Объявляет — const FVector2D NewPosition = FindNextAvailablePositionForClusterNode(Cluster, NodeTemplate->Host, DesiredPosition, DesiredSize);
189     Записывает в NodeTemplate->WindowRect.X значение NewPosition.X
190     Записывает в NodeTemplate->WindowRect.Y значение NewPosition.Y
196   Записывает в NewNode значение AddClusterNodeToCluster(NodeTemplate, Cluster, ItemName)
200   Объявляет — const bool bHasValidNewNode = NewNode != nullptr && IsValid(NewNode);
203   Если (bHasValidNewNode && Cluster->Nodes.Num() == 1)
205     Вызывает SetClusterNodeAsPrimary(NewNode)
208   Если (bHasValidNewNode && bAddViewport)
210     Объявляет — const FString ViewportName = GetUniqueNameForViewport(DefaultNewViewportName, NewNode, true);
211     Объявляет — UDisplayClusterConfigurationViewport* NewViewport = NewObject<UDisplayClusterConfigurationViewport>(NewNode, NAME_None, RF_Transactional | RF_ArchetypeObject | RF_Public);
212     Записывает в NewViewport->Region.W значение NewNode->WindowRect.W
213     Записывает в NewViewport->Region.H значение NewNode->WindowRect.H
215     Вызывает AddViewportToClusterNode(NewViewport, NewNode, ViewportName)
220 Вызывает NodeTemplate->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors)
221 Вызывает NodeTemplate->SetFlags(RF_Transient)
223 Возвращает NewNode
```

<a id="sym-804117"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog::__anon5d44a81f0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 135 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog::__anon5d44a81f0102()
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [&bAutoposition]
135 Возвращает bAutoposition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-804118"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog::__anon5d44a81f0202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 136 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog::__anon5d44a81f0202(ECheckBoxState NewState)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [&bAutoposition]
136 Записывает в bAutoposition значение NewState == ECheckBoxState::Checked
```

<a id="sym-804119"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog::__anon5d44a81f0302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 149 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog::__anon5d44a81f0302()
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [&bAddViewport]
149 Возвращает bAddViewport ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-804120"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog::__anon5d44a81f0402

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 150 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog::__anon5d44a81f0402(ECheckBoxState NewState)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [&bAddViewport]
150 Записывает в bAddViewport значение NewState == ECheckBoxState::Checked
```

<a id="sym-804121"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog::__anon5d44a81f0502

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 167 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog::__anon5d44a81f0502(FVector2D Size)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [=]
167 Записывает в NodeTemplate->WindowRect.W значение Size.X
167 Записывает в NodeTemplate->WindowRect.H значение Size.Y
```

<a id="sym-804122"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 226 · function

```
UDisplayClusterConfigurationViewport * UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & Toolkit,UDisplayClusterConfigurationClusterNode * ClusterNode,const FDisplayClusterConfigurationRectangle & PresetRect,TSharedPtr<FScopedTransaction> & OutTransaction)
```

Границы Ctags · строки 226–371

```
234 Объявляет — UDisplayClusterConfigurationCluster* Cluster = Toolkit->GetEditorData()->Cluster;
235 Если (!IsValid(Cluster))
237   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot add a new viewport: the cluster is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
241   Возвращает nullptr
244 Объявляет — UDisplayClusterConfigurationViewport* ViewportTemplate = NewObject<UDisplayClusterConfigurationViewport>(Toolkit->GetBlueprintObj(), NAME_None, RF_Transactional | RF_ArchetypeObject | RF_Public);
245 Записывает в ViewportTemplate->Region значение FDisplayClusterConfigurationRectangle(PresetRect)
247 Объявляет — TArray<FString> ParentItems;
248 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : Cluster->Nodes)
252   Если (IsValid(Node.Value) && !Node.Key.IsEmpty())
254     Вызывает ParentItems.Add(Node.Key)
258 Объявляет — FString ClusterNodeName = "";
259 Если (IsValid(ClusterNode))
261   Если (const FString* Key = Cluster->Nodes.FindKey(ClusterNode))
263     Записывает в ClusterNodeName значение *Key
267 Объявляет — const FString InitialName = ClusterNode ? GetUniqueNameForViewport(DefaultNewViewportName, ClusterNode, true) : FString::Printf(TEXT("%s_%d"), *DefaultNewViewportName, 0);
271 Объявляет — bool bAutoposition = true;
272 Объявляет — bool bExpandClusterNode = true;
273 Объявляет — TSharedRef<SWidget> ViewportFooter = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SCheckBox) .IsChecked_Lambda([&bAutoposition]() { return bAutoposition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&bAutoposition](ECheckBoxState NewState) { bAutoposition = NewState == ECheckBoxState::Checked; }) .ToolTipText(LOCTEXT("AddNewViewport_AutoPositionToolTip", "When checked, auto-positions the new Viewport to prevent overlap with other Viewports in the same cluster Node")) [ SNew(STextBlock) .Text(LOCTEXT("AddNewViewport_AutoPositionLabel", "Adjust Viewport Position to Prevent Overlap")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SCheckBox) .IsChecked_Lambda([&bExpandClusterNode]() { return bExpandClusterNode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&bExpandClusterNode](ECheckBoxState NewState) { bExpandClusterNode = NewState == ECheckBoxState::Checked; }) .ToolTipText(LOCTEXT("AddNewViewport_ExpandClusterNodeToolTip", "When checked, expands the parent cluster Node to contain the new Viewport")) [ SNew(STextBlock) .Text(LOCTEXT("AddNewViewport_ExpandClusterNodeLabel", "Expand Cluster Node to Fit New Viewport")) ] ];
302 Объявляет — TSharedRef<SDisplayClusterConfiguratorNewClusterItemDialog> DialogContent = SNew(SDisplayClusterConfiguratorNewClusterItemDialog, ViewportTemplate) .ParentItemOptions(ParentItems) .InitiallySelectedParentItem(ClusterNodeName) .PresetItemOptions(FDisplayClusterConfiguratorPresetSize::CommonPresets) .InitiallySelectedPreset(FDisplayClusterConfiguratorPresetSize::CommonPresets[FDisplayClusterConfiguratorPresetSize::DefaultPreset]) .InitialName(InitialName) .MaxWindowWidth(NewClusterItemDialogSize.X) .MaxWindowHeight(NewClusterItemDialogSize.Y) .FooterContent(ViewportFooter) .OnPresetChanged_Lambda([=](FVector2D Size) { ViewportTemplate->Region.W = Size.X; ViewportTemplate->Region.H = Size.Y; });
314 Объявляет — UE::DisplayClusterConfiguratorClusterEditorUtils::FScopedTemporaryTransactions ScopedTransactionsForModal;
315 Вызывает ShowNewClusterItemDialogWindow(DialogContent, nullptr, LOCTEXT("AddNewViewport_DialogTitle", "Add New Viewport"), NewClusterItemDialogSize)
318 Объявляет — UDisplayClusterConfigurationViewport* NewViewport = nullptr;
320 Если (DialogContent->WasAccepted())
322   Записывает в OutTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("AddViewport", "Add Viewport"))
324   Объявляет — const FString ParentItem = DialogContent->GetSelectedParentItem();
325   Объявляет — const FString ItemName = DialogContent->GetItemName();
331   Объявляет — UDisplayClusterConfigurationClusterNode* ParentNode = Cluster->Nodes.FindRef(ParentItem);
333   Если (bAutoposition)
335     Объявляет — FVector2D DesiredPosition = FVector2D(ViewportTemplate->Region.X, ViewportTemplate->Region.Y);
336     Объявляет — FVector2D DesiredSize = FVector2D(ViewportTemplate->Region.W, ViewportTemplate->Region.H);
337     Объявляет — FVector2D NewPosition = FindNextAvailablePositionForViewport(ParentNode, DesiredPosition, DesiredSize);
339     Записывает в ViewportTemplate->Region.X значение NewPosition.X
340     Записывает в ViewportTemplate->Region.Y значение NewPosition.Y
345   Записывает в NewViewport значение DuplicateObject(ViewportTemplate, ParentNode)
346   Если (NewViewport)
348     Вызывает NewViewport->SetFlags(RF_Transactional)
349     Записывает в NewViewport значение AddViewportToClusterNode(NewViewport, ParentNode, ItemName)
352   Если (bExpandClusterNode && NewViewport)
354     Объявляет — FIntRect ViewportRegion = NewViewport->Region.ToRect();
355     Объявляет — FIntRect ClusterWindowRect = FIntRect(0, 0, ParentNode->WindowRect.W, ParentNode->WindowRect.H);
357     Вызывает ClusterWindowRect.Union(ViewportRegion)
358     Объявляет — FIntPoint WindowSize = ClusterWindowRect.Max;
359     Объявляет — FDisplayClusterConfigurationRectangle NewWindowRect(ParentNode->WindowRect.X, ParentNode->WindowRect.Y, WindowSize.X, WindowSize.Y);
361     Объявляет — FDisplayClusterConfiguratorClusterNodeViewModel ClusterNodeVM(ParentNode);
362     Вызывает ClusterNodeVM.SetWindowRect(NewWindowRect)
367 Вызывает ViewportTemplate->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors)
368 Вызывает ViewportTemplate->SetFlags(RF_Transient)
370 Возвращает NewViewport
```

<a id="sym-804123"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog::__anon5d44a81f0602

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 279 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog::__anon5d44a81f0602()
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — [&bAutoposition]
279 Возвращает bAutoposition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-804124"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog::__anon5d44a81f0702

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 280 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog::__anon5d44a81f0702(ECheckBoxState NewState)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — [&bAutoposition]
280 Записывает в bAutoposition значение NewState == ECheckBoxState::Checked
```

<a id="sym-804125"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog::__anon5d44a81f0802

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 293 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog::__anon5d44a81f0802()
```

Лямбда AST · строки 293–293

```
293 Захват лямбды — [&bExpandClusterNode]
293 Возвращает bExpandClusterNode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-804126"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog::__anon5d44a81f0902

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 294 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog::__anon5d44a81f0902(ECheckBoxState NewState)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — [&bExpandClusterNode]
294 Записывает в bExpandClusterNode значение NewState == ECheckBoxState::Checked
```

<a id="sym-804127"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog::__anon5d44a81f0a02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 311 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog::__anon5d44a81f0a02(FVector2D Size)
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — [=]
311 Записывает в ViewportTemplate->Region.W значение Size.X
311 Записывает в ViewportTemplate->Region.H значение Size.Y
```

<a id="sym-804128"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CanAddNewViewportToToolkit

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 373 · function

```
bool UE::DisplayClusterConfiguratorClusterEditorUtils::CanAddNewViewportToToolkit(const TWeakPtr<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

Границы Ctags · строки 373–379

```
375 Вызывает check(InToolkit.IsValid())
376 Объявляет — const UDisplayClusterConfigurationData* EditorData = InToolkit.Pin()->GetEditorData();
377 Вызывает check(EditorData)
378 Возвращает EditorData->Cluster && EditorData->Cluster->Nodes.Num() > 0
```

<a id="sym-804129"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::ShowNewClusterItemDialogWindow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 381 · function

```
void UE::DisplayClusterConfiguratorClusterEditorUtils::ShowNewClusterItemDialogWindow(TSharedRef<SDisplayClusterConfiguratorNewClusterItemDialog> DialogContent,TSharedPtr<SWidget> ParentElement,FText WindowTitle,FVector2D WindowSize)
```

Границы Ctags · строки 381–416

```
383 Объявляет — TSharedPtr<SWidget> ParentWindow = FSlateApplication::Get().FindBestParentWindowForDialogs(ParentElement);
385 Объявляет — const FSlateRect WorkAreaRect = FSlateApplicationBase::Get().GetPreferredWorkArea();
386 Объявляет — const FVector2D DisplayTopLeft(WorkAreaRect.Left, WorkAreaRect.Top);
387 Объявляет — const FVector2D DisplaySize(WorkAreaRect.Right - WorkAreaRect.Left, WorkAreaRect.Bottom - WorkAreaRect.Top);
389 Объявляет — const float ScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(DisplayTopLeft.X, DisplayTopLeft.Y);
390 Объявляет — const FVector2D DialogWindowSize = WindowSize * ScaleFactor;
392 Объявляет — const FVector2D WindowPosition = (DisplayTopLeft + 0.5f * (DisplaySize - DialogWindowSize)) / ScaleFactor;
399 Ветка препроцессора — #if 1
400   Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .SizingRule(ESizingRule::Autosized);
403   Ветка препроцессора — #else
404     Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::None) .ClientSize(DialogWindowSize) .ScreenPosition(WindowPosition);
412 Вызывает DialogContent->SetParentWindow(Window)
413 Вызывает Window->SetContent(DialogContent)
415 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
```

<a id="sym-804130"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::MakeDragDropOperation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 418 · function

```
TSharedPtr<FDragDropOperation> UE::DisplayClusterConfiguratorClusterEditorUtils::MakeDragDropOperation(const TArray<UObject * > & SelectedObjects)
```

Границы Ctags · строки 418–477

```
420 Объявляет — TArray<UDisplayClusterConfigurationViewport*> Viewports;
421 Объявляет — TArray<UDisplayClusterConfigurationClusterNode*> ClusterNodes;
423 Перебор — for (UObject* SelectedObject : SelectedObjects)
425   Если (UDisplayClusterConfigurationViewport* Viewport = Cast<UDisplayClusterConfigurationViewport>(SelectedObject))
427     Вызывает Viewports.Add(Viewport)
429   Иначе
429     Если (UDisplayClusterConfigurationClusterNode* ClusterNode = Cast<UDisplayClusterConfigurationClusterNode>(SelectedObject))
431       Вызывает ClusterNodes.Add(ClusterNode)
433     Иначе
436       Возвращает TSharedPtr<FDragDropOperation>()
440 Если (Viewports.Num() && !ClusterNodes.Num())
443   Возвращает FDisplayClusterConfiguratorViewportDragDropOp::New(Viewports)
445 Иначе
445   Если (ClusterNodes.Num() && !Viewports.Num())
448     Возвращает FDisplayClusterConfiguratorClusterNodeDragDropOp::New(ClusterNodes)
450   Иначе
453     Объявляет — bool bOnlyChildViewports = true;
454     Перебор — for (UDisplayClusterConfigurationViewport* Viewport : Viewports)
456       Объявляет — bool bIsChild = ClusterNodes.ContainsByPredicate([=](UDisplayClusterConfigurationClusterNode* ClusterNode) { return ClusterNode == Viewport->GetOuter(); });
461       Если (!bIsChild)
463         Записывает в bOnlyChildViewports значение false
464         Выходит из ближайшего цикла или switch — break;
468     Если (bOnlyChildViewports)
470       Возвращает FDisplayClusterConfiguratorClusterNodeDragDropOp::New(ClusterNodes)
472     Иначе
474       Возвращает TSharedPtr<FDragDropOperation>()
```

<a id="sym-804131"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::MakeDragDropOperation::__anon5d44a81f0b02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 457 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::MakeDragDropOperation::__anon5d44a81f0b02(UDisplayClusterConfigurationClusterNode* ClusterNode)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [=]
458 Возвращает ClusterNode == Viewport->GetOuter()
```

<a id="sym-804132"></a>

## __anon5d44a81f0c11::FindAvailableSpace

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 481 · function

```
FVector2D __anon5d44a81f0c11::FindAvailableSpace(const TArray<FBox2D> & OtherBounds,const FBox2D & DesiredBounds)
```

AST · строки 481–530

```
483 Объявляет — FBox2D CurrentBounds(DesiredBounds);
486 Объявляет — auto IntrudesFunc = [](const FBox2D& BoxA, const FBox2D& BoxB) { // Special case if both boxes are directly on top of each other, which is considered an intrusion. if (BoxA == BoxB) { return true; } if ((BoxA.Min.X >= BoxB.Max.X) || (BoxB.Min.X >= BoxA.Max.X)) { return false; } if ((BoxA.Min.Y >= BoxB.Max.Y) || (BoxB.Min.Y >= BoxA.Max.Y)) { return false; } return true; };
508 Объявляет — bool bIntersectsBounds;
509 Тело цикла — do
511   Записывает в bIntersectsBounds значение false
513   Перебор — for (const FBox2D& Bounds : OtherBounds)
515     Если (IntrudesFunc(CurrentBounds, Bounds))
517       Записывает в bIntersectsBounds значение true
519       Объявляет — float Shift = Bounds.GetSize().X;
520       Обновляет CurrentBounds.Min.X операцией += с Shift
521       Обновляет CurrentBounds.Max.X операцией += с Shift
523       Выходит из ближайшего цикла или switch — break;
509 Условие продолжения — (bIntersectsBounds)
529 Возвращает CurrentBounds.Min
```

<a id="sym-804133"></a>

## __anon5d44a81f0c11::FindAvailableSpace::__anon5d44a81f0d02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 487 · function

```
__anon5d44a81f0c11::FindAvailableSpace::__anon5d44a81f0d02(const FBox2D& BoxA, const FBox2D& BoxB)
```

Лямбда AST · строки 487–506

```
486 Захват лямбды — []
490 Если (BoxA == BoxB)
492   Возвращает true
495 Если ((BoxA.Min.X >= BoxB.Max.X) || (BoxB.Min.X >= BoxA.Max.X))
497   Возвращает false
500 Если ((BoxA.Min.Y >= BoxB.Max.Y) || (BoxB.Min.Y >= BoxA.Max.Y))
502   Возвращает false
505 Возвращает true
```

<a id="sym-804134"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::FindNextAvailablePositionForClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 533 · function

```
FVector2D UE::DisplayClusterConfiguratorClusterEditorUtils::FindNextAvailablePositionForClusterNode(UDisplayClusterConfigurationCluster * Cluster,const FString & DesiredHost,const FVector2D & DesiredPosition,const FVector2D & DesiredSize)
```

Границы Ctags · строки 533–559

```
535 Объявляет — TMap<FString, TMap<FString, UDisplayClusterConfigurationClusterNode*>> ClusterNodesByHost;
536 Вызывает SortClusterNodesByHost(Cluster->Nodes, ClusterNodesByHost)
539 Если (!ClusterNodesByHost.Contains(DesiredHost))
541   Возвращает DesiredPosition
544 Объявляет — const TMap<FString, UDisplayClusterConfigurationClusterNode*>& ExistingClusterNodes = ClusterNodesByHost[DesiredHost];
545 Если (!ExistingClusterNodes.Num())
547   Возвращает DesiredPosition
550 Объявляет — FBox2D DesiredBounds = FBox2D(DesiredPosition, DesiredPosition + DesiredSize);
551 Объявляет — TArray<FBox2D> ClusterNodeBounds;
552 Перебор — for (const TPair<FString, UDisplayClusterConfigurationClusterNode*>& ClusterNodeKeyPair : ExistingClusterNodes)
554   Объявляет — const FDisplayClusterConfigurationRectangle& WindowRect = ClusterNodeKeyPair.Value->WindowRect;
555   Вызывает ClusterNodeBounds.Add(FBox2D(FVector2D(WindowRect.X, WindowRect.Y), FVector2D(WindowRect.X + WindowRect.W, WindowRect.Y + WindowRect.H)))
558 Возвращает FindAvailableSpace(ClusterNodeBounds, DesiredBounds)
```

<a id="sym-804135"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::FindNextAvailablePositionForViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 561 · function

```
FVector2D UE::DisplayClusterConfiguratorClusterEditorUtils::FindNextAvailablePositionForViewport(UDisplayClusterConfigurationClusterNode * ClusterNode,const FVector2D & DesiredPosition,const FVector2D & DesiredSize)
```

Границы Ctags · строки 561–584

```
563 Если (!ClusterNode)
565   Возвращает DesiredPosition
568 Объявляет — FBox2D DesiredBounds = FBox2D(DesiredPosition, DesiredPosition + DesiredSize);
569 Объявляет — TArray<FBox2D> ViewportBounds;
570 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportKeyPair : ClusterNode->Viewports)
574   Если (!IsValid(ViewportKeyPair.Value) || ViewportKeyPair.Key.IsEmpty())
576     Переходит к следующей итерации — continue;
579   Объявляет — const FDisplayClusterConfigurationRectangle& Region = ViewportKeyPair.Value->Region;
580   Вызывает ViewportBounds.Add(FBox2D(FVector2D(Region.X, Region.Y), FVector2D(Region.X + Region.W, Region.Y + Region.H)))
583 Возвращает FindAvailableSpace(ViewportBounds, DesiredBounds)
```

<a id="sym-804136"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CopyClusterItemsToClipboard

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 586 · function

```
void UE::DisplayClusterConfiguratorClusterEditorUtils::CopyClusterItemsToClipboard(const TArray<UObject * > & ClusterItemsToCopy)
```

Границы Ctags · строки 586–620

```
588 Объявляет — TSet<UObject*> UniqueItemsToCopy;
590 Перебор — for (UObject* ClusterItem : ClusterItemsToCopy)
593   Если (ClusterItem->IsA<UDisplayClusterConfigurationViewport>())
597     Если (!ClusterItemsToCopy.Contains(ClusterItem->GetOuter()))
599       Вызывает UniqueItemsToCopy.Add(ClusterItem)
602   Иначе
602     Если (ClusterItem->IsA<UDisplayClusterConfigurationClusterNode>())
604       Вызывает UniqueItemsToCopy.Add(ClusterItem)
608 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
610 Объявляет — FStringOutputDevice Archive;
611 Объявляет — const FExportObjectInnerContext Context;
613 Перебор — for (UObject* ClusterItem : UniqueItemsToCopy)
615   Вызывает UExporter::ExportToOutputDevice(&Context, ClusterItem, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, nullptr)
618 Объявляет — FString CopiedText = Archive;
619 Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopiedText)
```

<a id="sym-804137"></a>

## FClusterNodeTextFactory::FClusterNodeTextFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 625 · function

```
FClusterNodeTextFactory::FClusterNodeTextFactory()
```

AST · строки 625–628

```
626 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
627 Пустое тело функции.
```

<a id="sym-804138"></a>

## FClusterNodeTextFactory::CanCreateClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 632 · function

```
bool FClusterNodeTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 632–638

```
634 Объявляет — const bool isClusterNode = ObjectClass->IsChildOf(UDisplayClusterConfigurationClusterNode::StaticClass());
635 Объявляет — const bool isViewportNode = ObjectClass->IsChildOf(UDisplayClusterConfigurationViewport::StaticClass());
637 Возвращает isClusterNode || isViewportNode
```

<a id="sym-804139"></a>

## FClusterNodeTextFactory::ProcessConstructedObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 640 · function

```
void FClusterNodeTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 640–652

```
642 Вызывает check(NewObject)
644 Если (UDisplayClusterConfigurationClusterNode* ClusterNode = Cast<UDisplayClusterConfigurationClusterNode>(NewObject))
646   Вызывает ClusterNodes.Add(ClusterNode)
648 Иначе
648   Если (UDisplayClusterConfigurationViewport* ViewportNode = Cast<UDisplayClusterConfigurationViewport>(NewObject))
650     Вызывает Viewports.Add(ViewportNode)
```

<a id="sym-804140"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 661 · function

```
bool UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard(const TArray<UObject * > & TargetClusterItems,int32 & OutNumItems)
```

Границы Ctags · строки 661–699

```
664 Объявляет — FString ClipboardContent;
665 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
666 Если (!ClipboardContent.IsEmpty())
668   Объявляет — FClusterNodeTextFactory Factory;
669   Вызывает Factory.ProcessBuffer(GetTransientPackage(), RF_Transactional, ClipboardContent)
671   Записывает в OutNumItems значение Factory.ClusterNodes.Num() + Factory.Viewports.Num()
673   Объявляет — bool bCanPaste = false;
674   Если (Factory.ClusterNodes.Num() > 0)
677     Записывает в bCanPaste значение TargetClusterItems.ContainsByPredicate([=](const UObject* Item) { return Item->IsA<UDisplayClusterConfigurationCluster>() || Item->IsA<UDisplayClusterConfigurationClusterNode>() || Item->IsA<UDisplayClusterConfigurationHostDisplayData>(); })
686   Если (Factory.Viewports.Num() > 0)
689     Записывает в bCanPaste значение TargetClusterItems.ContainsByPredicate([=](const UObject* Item) { return Item->IsA<UDisplayClusterConfigurationClusterNode>() || Item->IsA<UDisplayClusterConfigurationViewport>(); })
695   Возвращает bCanPaste
698 Возвращает false
```

<a id="sym-804141"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard::__anon5d44a81f0e02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 678 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard::__anon5d44a81f0e02(const UObject* Item)
```

Лямбда AST · строки 678–683

```
677 Захват лямбды — [=]
679 Возвращает Item->IsA<UDisplayClusterConfigurationCluster>() || Item->IsA<UDisplayClusterConfigurationClusterNode>() || Item->IsA<UDisplayClusterConfigurationHostDisplayData>()
```

<a id="sym-804142"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard::__anon5d44a81f0f02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 690 · function

```
UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard::__anon5d44a81f0f02(const UObject* Item)
```

Лямбда AST · строки 690–692

```
689 Захват лямбды — [=]
691 Возвращает Item->IsA<UDisplayClusterConfigurationClusterNode>() || Item->IsA<UDisplayClusterConfigurationViewport>()
```

<a id="sym-804143"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::PasteClusterItemsFromClipboard

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.cpp, строка 701 · function

```
TArray<UObject * > UE::DisplayClusterConfiguratorClusterEditorUtils::PasteClusterItemsFromClipboard(const TArray<UObject * > & TargetClusterItems,TOptional<FVector2D> PasteLocation)
```

Границы Ctags · строки 701–918

```
703 Объявляет — FString ClipboardContent;
704 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
706 Объявляет — FClusterNodeTextFactory Factory;
707 Вызывает Factory.ProcessBuffer(GetTransientPackage(), RF_Transactional, ClipboardContent)
715 Объявляет — TSet<TTuple<UDisplayClusterConfigurationCluster*, FString>> SelectedRootHosts;
716 Объявляет — TSet<UDisplayClusterConfigurationClusterNode*> SelectedNodes;
718 Перебор — for (UObject* TargetItem : TargetClusterItems)
720   Если (UDisplayClusterConfigurationCluster* ClusterRoot = Cast<UDisplayClusterConfigurationCluster>(TargetItem))
722     Вызывает SelectedRootHosts.Add(TTuple<UDisplayClusterConfigurationCluster*, FString>(ClusterRoot, ""))
724   Иначе
724     Если (UDisplayClusterConfigurationHostDisplayData* Host = Cast<UDisplayClusterConfigurationHostDisplayData>(TargetItem))
728       Если (UDisplayClusterConfigurationCluster* ParentRoot = Cast<UDisplayClusterConfigurationCluster>(TargetItem->GetOuter()))
730         Объявляет — FString HostStr = FString();
731         Если (const FString* Key = ParentRoot->HostDisplayData.FindKey(Host))
733           Записывает в HostStr значение *Key
736         Вызывает SelectedRootHosts.Add(TTuple<UDisplayClusterConfigurationCluster*, FString>(ParentRoot, HostStr))
739     Иначе
739       Если (UDisplayClusterConfigurationClusterNode* ClusterNode = Cast<UDisplayClusterConfigurationClusterNode>(TargetItem))
741         Вызывает SelectedNodes.Add(ClusterNode)
743         Если (UDisplayClusterConfigurationCluster* ParentRoot = Cast<UDisplayClusterConfigurationCluster>(TargetItem->GetOuter()))
746           Вызывает SelectedRootHosts.Add(TTuple<UDisplayClusterConfigurationCluster*, FString>(ParentRoot, ClusterNode->Host))
749       Иначе
749         Если (UDisplayClusterConfigurationViewport* Viewport = Cast<UDisplayClusterConfigurationViewport>(TargetItem))
751           Если (UDisplayClusterConfigurationClusterNode* ParentNode = Cast<UDisplayClusterConfigurationClusterNode>(TargetItem->GetOuter()))
753             Вызывает SelectedNodes.Add(ParentNode)
758 Объявляет — TArray<UObject*> CopiedObjects;
766 Объявляет — TOptional<FVector2D> ReferencePosition = TOptional<FVector2D>();
767 Объявляет — TOptional<FVector2D> ReferenceTargetPosition = TOptional<FVector2D>();
769 Перебор — for (const TTuple<UDisplayClusterConfigurationCluster*, FString>& ClusterRootHost : SelectedRootHosts)
771   Объявляет — UDisplayClusterConfigurationCluster* ClusterRoot = ClusterRootHost.Key;
772   Объявляет — FString HostStr = ClusterRootHost.Value;
774   Перебор — for (UDisplayClusterConfigurationClusterNode* ClusterNode : Factory.ClusterNodes)
776     Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNodeCopy = DuplicateObject(ClusterNode, ClusterRoot);
780     Если (!ClusterNodeCopy)
782       Переходит к следующей итерации — continue;
785     Вызывает ClusterNodeCopy->SetFlags(RF_Transactional)
786     Записывает в ClusterNodeCopy значение AddClusterNodeToCluster(ClusterNodeCopy, ClusterRoot, ClusterNode->GetName())
790     Если (!ClusterNodeCopy)
792       Переходит к следующей итерации — continue;
796     Если (!HostStr.IsEmpty())
798       Записывает в ClusterNodeCopy->Host значение HostStr
801     Если (PasteLocation.IsSet())
803       Объявляет — FVector2D NewLocation = *PasteLocation;
807       Если (UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetHostDisplayDataForClusterNode(ClusterNodeCopy))
810         Если (!ReferenceTargetPosition.IsSet())
812           Записывает в ReferenceTargetPosition значение HostDisplayData->Position
816         Обновляет NewLocation операцией -= с *ReferenceTargetPosition
820       Если (!ReferencePosition.IsSet())
822         Записывает в ReferencePosition значение FVector2D(ClusterNode->WindowRect.X, ClusterNode->WindowRect.Y)
826       Обновляет NewLocation операцией -= с FVector2D(ClusterNode->WindowRect.X, ClusterNode->WindowRect.Y) - *ReferencePosition
828       Записывает в ClusterNodeCopy->WindowRect.X значение NewLocation.X
829       Записывает в ClusterNodeCopy->WindowRect.Y значение NewLocation.Y
834     Объявляет — TArray<typename decltype(ClusterNodeCopy->Viewports)::ValueType> CopiedViewports;
835     Вызывает ClusterNodeCopy->Viewports.GenerateValueArray(CopiedViewports)
837     Перебор — for (UDisplayClusterConfigurationViewport* Viewport : CopiedViewports)
842       Если (!IsValid(Viewport))
844         Переходит к следующей итерации — continue;
847       Вызывает RenameViewport(Viewport, *GetUniqueNameForViewport(*Viewport->GetName(), ClusterNodeCopy))
850     Вызывает CopiedObjects.Add(ClusterNodeCopy)
855 Записывает в ReferencePosition значение TOptional<FVector2D>()
856 Записывает в ReferenceTargetPosition значение TOptional<FVector2D>()
858 Перебор — for (UDisplayClusterConfigurationClusterNode* ClusterNode : SelectedNodes)
860   Перебор — for (UDisplayClusterConfigurationViewport* Viewport : Factory.Viewports)
864     Объявляет — UDisplayClusterConfigurationViewport* ViewportCopy = DuplicateObject(Viewport, ClusterNode);
865     Если (!ViewportCopy)
867       Переходит к следующей итерации — continue;
870     Вызывает ViewportCopy->SetFlags(RF_Transactional)
874     Записывает в ViewportCopy значение AddViewportToClusterNode(ViewportCopy, ClusterNode, Viewport->GetName())
875     Если (!ViewportCopy)
877       Переходит к следующей итерации — continue;
880     Если (PasteLocation.IsSet())
883       Если (!ReferenceTargetPosition.IsSet())
885         Объявляет — FVector2D ClusterNodeLocation = FVector2D(ClusterNode->WindowRect.X, ClusterNode->WindowRect.Y);
888         Если (UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetHostDisplayDataForClusterNode(ClusterNode))
890           Обновляет ClusterNodeLocation операцией += с HostDisplayData->Position
893         Записывает в ReferenceTargetPosition значение ClusterNodeLocation
897       Объявляет — FVector2D NewLocation = *PasteLocation - *ReferenceTargetPosition;
900       Если (!ReferencePosition.IsSet())
902         Записывает в ReferencePosition значение FVector2D(Viewport->Region.X, Viewport->Region.Y)
906       Обновляет NewLocation операцией -= с FVector2D(Viewport->Region.X, Viewport->Region.Y) - *ReferencePosition
909       Записывает в ViewportCopy->Region.X значение FMath::Max(NewLocation.X, 0.0f)
910       Записывает в ViewportCopy->Region.Y значение FMath::Max(NewLocation.Y, 0.0f)
913     Вызывает CopiedObjects.Add(ViewportCopy)
917 Возвращает CopiedObjects
```

<a id="sym-804144"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.h, строка 33 · prototype

```
UDisplayClusterConfigurationClusterNode * UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & Toolkit,UDisplayClusterConfigurationCluster * Cluster,const FDisplayClusterConfigurationRectangle & PresetRect,TSharedPtr<FScopedTransaction> & OutTransaction,FString PresetHost=NDISPLAY_DEFAULT_CLUSTER_HOST)
```

[Разбор связанной реализации](symbols-0805.md#sym-804116)

Комментарий исходника

```
Creates a new cluster node, presenting a dialog box to allow the user to customize its properties, and adds it to the cluster.
@param Toolkit - The blueprint editor toolkit being used.
@param Cluster - The initial cluster the user wants to add the cluster node to.
@param PresetRect - The initial rectangle to configure the new cluster node with in the dialog box.
@param OutTransaction - The transaction created when adding a cluster node. May be null if the user canceled the operation.
@param PresetHost - Optional initial host string to configure the new cluster node with in the dialog box.
@return The newly created cluster node, or null if the user cancelled out of the dialog box.
```

<a id="sym-804145"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.h, строка 46 · prototype

```
UDisplayClusterConfigurationViewport * UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & Toolkit,UDisplayClusterConfigurationClusterNode * ClusterNode,const FDisplayClusterConfigurationRectangle & PresetRect,TSharedPtr<FScopedTransaction> & OutTransaction)
```

[Разбор связанной реализации](symbols-0805.md#sym-804122)

Комментарий исходника

```
Creates a new viewport, presenting a dialog box to allow the user to customize its properties, and adds it to the user chosen cluster node.
@param Toolkit - The blueprint editor toolkit being used.
@param ClusterNode - The initial cluster node the user wants to add the viewport to, or null to use the first cluster node in the cluster.
@param PresetRect - The initial rectangle to configure the new viewport with in the dialog box.
@param OutTransaction - The transaction created when adding a viewport. May be null if the user canceled the operation.
@return The newly created viewport, or null if the user cancelled out of the dialog box.
```

<a id="sym-804146"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CanAddNewViewportToToolkit

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.h, строка 54 · prototype

```
bool UE::DisplayClusterConfiguratorClusterEditorUtils::CanAddNewViewportToToolkit(const TWeakPtr<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0805.md#sym-804128)

Комментарий исходника

```
Checks if a new viewport is allowed to be added by making sure there is a cluster node available.
@param InToolkit The toolkit hosting the viewport.
```

<a id="sym-804147"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::ShowNewClusterItemDialogWindow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.h, строка 63 · prototype

```
void UE::DisplayClusterConfiguratorClusterEditorUtils::ShowNewClusterItemDialogWindow(TSharedRef<SDisplayClusterConfiguratorNewClusterItemDialog> DialogContent,TSharedPtr<SWidget> ParentElement,FText WindowTitle,FVector2D WindowSize)
```

[Разбор связанной реализации](symbols-0805.md#sym-804129)

Комментарий исходника

```
Displays a dialog box used to configure new cluster item properties before adding the new item to the cluster configuration.
@param DialogContent - The widget to display in the dialog box's main section.
@param ParentElement - The UI element to display the dialog box from. If null, will use the active window as a parent.
@param WindowTitle - The title displayed at the top of the dialog box.
@param WindowSize - The size of the dialog box.
```

<a id="sym-804148"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::MakeDragDropOperation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.h, строка 70 · prototype

```
TSharedPtr<FDragDropOperation> UE::DisplayClusterConfiguratorClusterEditorUtils::MakeDragDropOperation(const TArray<UObject * > & SelectedObjects)
```

[Разбор связанной реализации](symbols-0805.md#sym-804130)

Комментарий исходника

```
Attempts to create an appropriate drag and drop operation for the selected objects.
@param SelectedObjects - The objects to create the drag and drop operation for.
@return A valid pointer to the drag and drop operation if an operation could be made, and invalid pointer if not.
```

<a id="sym-804149"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::FindNextAvailablePositionForClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.h, строка 79 · prototype

```
FVector2D UE::DisplayClusterConfiguratorClusterEditorUtils::FindNextAvailablePositionForClusterNode(UDisplayClusterConfigurationCluster * Cluster,const FString & DesiredHost,const FVector2D & DesiredPosition,const FVector2D & DesiredSize)
```

[Разбор связанной реализации](symbols-0805.md#sym-804134)

Комментарий исходника

```
Finds the next available position for a cluster node within a host so that the cluster node doesn't overlap any existing nodes.
@param Cluster - The cluster to find the position within.
@param DesiredHost - The host the cluster node wants to be positioned in.
@param DesiredPosition - The desired position of the cluster node.
@param DesiredSize - The desired size of the cluster node.
```

<a id="sym-804150"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::FindNextAvailablePositionForViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.h, строка 87 · prototype

```
FVector2D UE::DisplayClusterConfiguratorClusterEditorUtils::FindNextAvailablePositionForViewport(UDisplayClusterConfigurationClusterNode * ClusterNode,const FVector2D & DesiredPosition,const FVector2D & DesiredSize)
```

[Разбор связанной реализации](symbols-0805.md#sym-804135)

Комментарий исходника

```
Finds the next available position for a viewport within a cluster node so that the viewport doesn't overlap any existing viewports.
@param ClusterNode - The cluster node to find the position within.
@param DesiredPosition - The desired position of the viewport.
@param DesiredSize - The desired size of the viewport.
```

<a id="sym-804151"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CopyClusterItemsToClipboard

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.h, строка 93 · prototype

```
void UE::DisplayClusterConfiguratorClusterEditorUtils::CopyClusterItemsToClipboard(const TArray<UObject * > & ClusterItemsToCopy)
```

[Разбор связанной реализации](symbols-0805.md#sym-804136)

Комментарий исходника

```
Copies the specified list of cluster items to the clipboard.
@param ClusterItemsToCopy - The list of cluster items to copy.
```

<a id="sym-804152"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.h, строка 100 · prototype

```
bool UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard(const TArray<UObject * > & TargetClusterItems,int32 & OutNumItems)
```

[Разбор связанной реализации](symbols-0805.md#sym-804140)

Комментарий исходника

```
Checks to see if the clipboard contains cluster items that can be pasted into the target cluster items.
@param TargetClusterItems - The cluster items to paste the copied cluster items into.
@param OutNumItems - The number of cluster items that can be pasted from the clipboard.
```

<a id="sym-804153"></a>

## UE::DisplayClusterConfiguratorClusterEditorUtils::PasteClusterItemsFromClipboard

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterEditorUtils.h, строка 108 · prototype

```
TArray<UObject * > UE::DisplayClusterConfiguratorClusterEditorUtils::PasteClusterItemsFromClipboard(const TArray<UObject * > & TargetClusterItems,TOptional<FVector2D> PasteLocation=TOptional<FVector2D> ())
```

[Разбор связанной реализации](symbols-0805.md#sym-804143)

Комментарий исходника

```
Pastes any cluster items in the clipboard into the specified target items, if the target items can accept the pasted items.
@param TargetClusterItems - The cluster items to paste the copied cluster items into, if compatible.
@param PasteLocation - Optional location to paste the cluster items at.
@return The pasted cluster items.
```

<a id="sym-804154"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetUniqueName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 29 · function

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetUniqueName(const FString & InitialName,const TArray<FString> & UsedNames,const UClass * Class,UObject * Parent,bool bAddZero=false)
```

AST · строки 29–78

```
31 Объявляет — FString NewName;
32 Если (!bAddZero && !UsedNames.Contains(InitialName))
35   Записывает в NewName значение InitialName
37 Иначе
39   Объявляет — int32 Counter = bAddZero ? 0 : 1;
42   Объявляет — int32 Index = InitialName.Len();
43   Цикл с условием — while (Index > 0 && InitialName[Index-1] >= '0' && InitialName[Index-1] <= '9')
45     Операция — --Index
48   Объявляет — FString BaseName = InitialName;
49   Если (Index < BaseName.Len())
52     Объявляет — FString NumericSuffix = BaseName.RightChop(Index);
53     Записывает в Counter значение FCString::Atoi(*NumericSuffix)
54     Записывает в NumericSuffix значение FString::FromInt(Counter)
55     Вызывает BaseName.RemoveAt(BaseName.Len() - NumericSuffix.Len(), NumericSuffix.Len(), EAllowShrinking::No)
57   Иначе
60     Обновляет BaseName операцией += с "_"
63   Тело цикла — do
65     Записывает в NewName значение FString::Printf(TEXT("%s%d"), *BaseName, Counter)
66     Операция — ++Counter
63   Условие продолжения — (UsedNames.Contains(NewName))
72 Если (StaticFindObject(nullptr, Parent, *NewName, EFindObjectFlags::ExactClass))
74   Записывает в NewName значение MakeUniqueObjectName(Parent, Class, *NewName).ToString()
77 Возвращает NewName
```

<a id="sym-804155"></a>

## UE::DisplayClusterConfiguratorClusterUtils::FindOrCreateHostDisplayData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 85 · function

```
UDisplayClusterConfigurationHostDisplayData * UE::DisplayClusterConfiguratorClusterUtils::FindOrCreateHostDisplayData(UDisplayClusterConfigurationCluster * Cluster,FString HostIPAddress)
```

Границы Ctags · строки 85–126

```
90 Если (!IsValid(Cluster))
92   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot find or create host display data for '%ls': the cluster is null or pending kill. " "Recompile and save the nDisplay config to clear this.", *HostIPAddress)
96   Возвращает nullptr
101 Объявляет — TArray<FString> PendingKillHostData;
102 Перебор — for (TPair<FString, TObjectPtr<UDisplayClusterConfigurationHostDisplayData>>& HostPair : Cluster->HostDisplayData)
104   Если (!IsValid(HostPair.Value))
106     Вызывает PendingKillHostData.Add(HostPair.Key)
110 Перебор — for (const FString& Host : PendingKillHostData)
112   Вызывает Cluster->HostDisplayData.Remove(Host)
115 Если (!Cluster->HostDisplayData.Contains(HostIPAddress))
117   Объявляет — const FString HostName = GetUniqueNameForHost(DefaultNewHostName, Cluster, true);
118   Объявляет — UDisplayClusterConfigurationHostDisplayData* NewData = NewObject<UDisplayClusterConfigurationHostDisplayData>(Cluster, NAME_None, RF_Transactional);
119   Записывает в NewData->HostName значение FText::FromString(HostName)
120   Записывает в NewData->Color значение FDisplayClusterConfiguratorStyle::Get().GetDefaultColor(Cluster->HostDisplayData.Num()).CopyWithNewOpacity(1.0f)
122   Вызывает Cluster->HostDisplayData.Add(HostIPAddress, NewData)
125 Возвращает Cluster->HostDisplayData[HostIPAddress]
```

<a id="sym-804156"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RemoveUnusedHostDisplayData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 128 · function

```
bool UE::DisplayClusterConfiguratorClusterUtils::RemoveUnusedHostDisplayData(UDisplayClusterConfigurationCluster * Cluster)
```

Границы Ctags · строки 128–195

```
132 Если (!IsValid(Cluster))
134   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot remove unused host display data: the cluster is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
138   Возвращает false
141 Объявляет — bool bHostDataRemoved = false;
143 Объявляет — TArray<FString> UnusedHosts;
144 Вызывает Cluster->HostDisplayData.GetKeys(UnusedHosts)
148 Объявляет — bool bConfigDataIncomplete = false;
150 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& NodePair : Cluster->Nodes)
153   Если (!IsValid(NodePair.Value) || NodePair.Key.IsEmpty())
155     Записывает в bConfigDataIncomplete значение true
156     Переходит к следующей итерации — continue;
159   Вызывает UnusedHosts.Remove(NodePair.Value->Host)
166 Если (bConfigDataIncomplete)
168   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Skipped removing unused host display data: one or more cluster nodes could not be " "resolved, so it is not known which hosts are still in use. " "Recompile and save the nDisplay config to clear this.")
173   Возвращает false
176 Если (UnusedHosts.Num() > 0)
178   Вызывает Cluster->Modify()
180   Перебор — for (const FString& UnusedHost : UnusedHosts)
183     Если (UDisplayClusterConfigurationHostDisplayData* HostData = Cluster->HostDisplayData.FindRef(UnusedHost))
185       Вызывает HostData->MarkAsGarbage()
188     Вызывает Cluster->HostDisplayData.Remove(UnusedHost)
191   Записывает в bHostDataRemoved значение true
194 Возвращает bHostDataRemoved
```

<a id="sym-804157"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 197 · function

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForHost(FString InitialName,UDisplayClusterConfigurationCluster * ParentCluster,bool bAddZero)
```

Границы Ctags · строки 197–224

```
201 Если (!IsValid(ParentCluster))
203   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot make the host name '%ls' unique: the parent cluster is null or pending kill. " "Recompile and save the nDisplay config to clear this.", *InitialName)
207   Возвращает InitialName
210 Объявляет — TArray<FString> UsedNames;
211 Перебор — for (TPair<FString, TObjectPtr<UDisplayClusterConfigurationHostDisplayData>>& HostPair : ParentCluster->HostDisplayData)
215   Если (!HostPair.Value || HostPair.Key.IsEmpty())
217     Переходит к следующей итерации — continue;
220   Вызывает UsedNames.Add(HostPair.Value->HostName.ToString())
223 Возвращает GetUniqueName(InitialName, UsedNames, UDisplayClusterConfigurationClusterNode::StaticClass(), ParentCluster, bAddZero)
```

<a id="sym-804158"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetAddressForHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 226 · function

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetAddressForHost(UDisplayClusterConfigurationHostDisplayData * HostDisplayData)
```

Границы Ctags · строки 226–249

```
230 Если (!IsValid(HostDisplayData))
232   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot get a host address: the host display data is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
236   Возвращает FString()
239 Объявляет — FString HostAddress;
240 Если (UDisplayClusterConfigurationCluster* HostParent = Cast<UDisplayClusterConfigurationCluster>(HostDisplayData->GetOuter()))
242   Если (const FString* HostKey = HostParent->HostDisplayData.FindKey(HostDisplayData))
244     Записывает в HostAddress значение *HostKey
248 Возвращает HostAddress
```

<a id="sym-804159"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RemoveHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 251 · function

```
bool UE::DisplayClusterConfiguratorClusterUtils::RemoveHost(UDisplayClusterConfigurationCluster * Cluster,FString Host)
```

Границы Ctags · строки 251–303

```
255 Если (!IsValid(Cluster))
257   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot remove host '%ls': the cluster is null or pending kill. " "Recompile and save the nDisplay config to clear this.", *Host)
261   Возвращает false
264 Объявляет — bool bDataRemoved = false;
266 Если (Cluster->HostDisplayData.Contains(Host))
268   Вызывает Cluster->Modify()
273   Если (UDisplayClusterConfigurationHostDisplayData* HostData = Cluster->HostDisplayData.FindRef(Host))
275     Вызывает HostData->Modify()
278   Вызывает Cluster->HostDisplayData.Remove(Host)
280   Записывает в bDataRemoved значение true
286 Объявляет — TArray<UDisplayClusterConfigurationClusterNode*> ClusterNodesToRemove;
287 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Pair : Cluster->Nodes)
289   Если (IsValid(Pair.Value) && Pair.Value->Host == Host)
291     Вызывает ClusterNodesToRemove.Add(Pair.Value)
295 Перебор — for (UDisplayClusterConfigurationClusterNode* ClusterNodeToRemove : ClusterNodesToRemove)
297   Вызывает RemoveClusterNodeFromCluster(ClusterNodeToRemove)
300 Вызывает FDisplayClusterConfiguratorUtils::MarkDisplayClusterBlueprintAsModified(Cluster, true)
302 Возвращает bDataRemoved
```

<a id="sym-804160"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetHostDisplayDataForClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 305 · function

```
UDisplayClusterConfigurationHostDisplayData * UE::DisplayClusterConfiguratorClusterUtils::GetHostDisplayDataForClusterNode(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

Границы Ctags · строки 305–331

```
308 Если (!IsValid(ClusterNode))
310   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot get host display data: the cluster node is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
314   Возвращает nullptr
317 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = nullptr;
318 Если (UDisplayClusterConfigurationCluster* ClusterNodeParent = Cast<UDisplayClusterConfigurationCluster>(ClusterNode->GetOuter()))
323   Объявляет — UDisplayClusterConfigurationHostDisplayData* const FoundHostData = ClusterNodeParent->HostDisplayData.FindRef(ClusterNode->Host);
324   Если (IsValid(FoundHostData))
326     Записывает в HostDisplayData значение FoundHostData
330 Возвращает HostDisplayData
```

<a id="sym-804161"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetClusterNodeName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 333 · function

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetClusterNodeName(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

Границы Ctags · строки 333–354

```
336 Если (!IsValid(ClusterNode))
338   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot get a cluster node name: the cluster node is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
342   Возвращает ""
345 Если (UDisplayClusterConfigurationCluster* ClusterNodeParent = Cast<UDisplayClusterConfigurationCluster>(ClusterNode->GetOuter()))
347   Если (const FString* KeyPtr = ClusterNodeParent->Nodes.FindKey(ClusterNode))
349     Возвращает *KeyPtr
353 Возвращает ""
```

<a id="sym-804162"></a>

## UE::DisplayClusterConfiguratorClusterUtils::IsClusterNodePrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 356 · function

```
bool UE::DisplayClusterConfiguratorClusterUtils::IsClusterNodePrimary(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

Границы Ctags · строки 356–378

```
359 Если (!IsValid(ClusterNode))
361   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot determine whether a cluster node is primary: it is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
365   Возвращает false
368 Если (const UDisplayClusterConfigurationCluster* Cluster = Cast<UDisplayClusterConfigurationCluster>(ClusterNode->GetOuter()))
370   Объявляет — const FString PrimaryNodeId = Cluster->PrimaryNode.Id;
371   Если (Cluster->Nodes.Contains(PrimaryNodeId) && Cluster->Nodes[PrimaryNodeId] == ClusterNode)
373     Возвращает true
377 Возвращает false
```

<a id="sym-804163"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 380 · function

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForClusterNode(FString InitialName,UDisplayClusterConfigurationCluster * ParentCluster,bool bAddZero)
```

Границы Ctags · строки 380–399

```
382 Записывает в InitialName значение ObjectTools::SanitizeObjectName(InitialName)
386 Если (!IsValid(ParentCluster))
388   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot make the cluster node name '%ls' unique: the parent cluster is null or pending kill. " "Recompile and save the nDisplay config to clear this.", *InitialName)
392   Возвращает InitialName
395 Объявляет — TArray<FString> UsedNames;
396 Вызывает ParentCluster->Nodes.GenerateKeyArray(UsedNames)
398 Возвращает GetUniqueName(InitialName, UsedNames, UDisplayClusterConfigurationClusterNode::StaticClass(), ParentCluster, bAddZero)
```

<a id="sym-804164"></a>

## UE::DisplayClusterConfiguratorClusterUtils::AddClusterNodeToCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 401 · function

```
UDisplayClusterConfigurationClusterNode * UE::DisplayClusterConfiguratorClusterUtils::AddClusterNodeToCluster(UDisplayClusterConfigurationClusterNode * ClusterNode,UDisplayClusterConfigurationCluster * Cluster,FString NewClusterNodeName)
```

Границы Ctags · строки 401–455

```
405 Если (!IsValid(Cluster) || !IsValid(ClusterNode))
407   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot add cluster node '%ls' because the %ls is null or pending kill. " "Recompile and save the nDisplay config to clear this.", *NewClusterNodeName, !IsValid(Cluster) ? TEXT("parent cluster") : TEXT("cluster node"))
412   Возвращает nullptr
415 Объявляет — FString ClusterNodeName = "";
418 Если (UDisplayClusterConfigurationCluster* ClusterNodeParent = Cast<UDisplayClusterConfigurationCluster>(ClusterNode->GetOuter()))
420   Если (const FString* OldKeyPtr = ClusterNodeParent->Nodes.FindKey(ClusterNode))
422     Записывает в ClusterNodeName значение *OldKeyPtr
424     Вызывает ClusterNodeParent->Modify()
426     Объявляет — const FName FieldName = GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationCluster, Nodes);
427     Вызывает RemoveKeyFromMap(ClusterNodeParent, FieldName, ClusterNodeName)
431 Если (!NewClusterNodeName.IsEmpty())
433   Записывает в ClusterNodeName значение NewClusterNodeName
436 Если (ClusterNodeName.IsEmpty())
438   Записывает в ClusterNodeName значение TEXT("ClusterNode")
441 Записывает в ClusterNodeName значение GetUniqueNameForClusterNode(ClusterNodeName, Cluster)
443 Вызывает Cluster->Modify()
444 Вызывает ClusterNode->Modify()
445 Вызывает ClusterNode->Rename(*ClusterNodeName, Cluster, REN_DontCreateRedirectors)
447 Объявляет — const FName FieldName = GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationCluster, Nodes);
448 Объявляет — UDisplayClusterConfigurationClusterNode* NewClusterNode = CastChecked<UDisplayClusterConfigurationClusterNode>(AddKeyWithInstancedValueToMap(Cluster, FieldName, ClusterNodeName, ClusterNode));
450 Вызывает check(ClusterNode != NewClusterNode)
451 Вызывает ClusterNode->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty)
452 Вызывает ClusterNode->SetFlags(RF_Transient)
454 Возвращает NewClusterNode
```

<a id="sym-804165"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RemoveClusterNodeFromCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 457 · function

```
bool UE::DisplayClusterConfiguratorClusterUtils::RemoveClusterNodeFromCluster(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

Границы Ctags · строки 457–516

```
461 Если (!IsValid(ClusterNode))
463   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot remove a cluster node from its cluster: the node is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
467   Возвращает false
470 Если (UDisplayClusterConfigurationCluster* ClusterNodeParent = Cast<UDisplayClusterConfigurationCluster>(ClusterNode->GetOuter()))
472   Если (const FString* KeyPtr = ClusterNodeParent->Nodes.FindKey(ClusterNode))
474     Объявляет — const FString ClusterNodeName = *KeyPtr;
476     Вызывает ClusterNode->Modify()
478     Вызывает ClusterNodeParent->Modify()
480     Объявляет — const bool bRemovingPrimaryNode = IsClusterNodePrimary(ClusterNode);
481     Если (bRemovingPrimaryNode)
483       Вызывает ClusterNodeParent->PrimaryNode.Id.Empty()
486     Вызывает RemoveKeyFromMap(ClusterNodeParent, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationCluster, Nodes), ClusterNodeName)
487     Вызывает ensure (ClusterNode->GetPackage() == GetTransientPackage())
489     Вызывает ClusterNode->SetFlags(RF_Transient)
491     Если (bRemovingPrimaryNode)
500       Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& NodesKeyVal : ClusterNodeParent->Nodes)
502         Если (IsValid(NodesKeyVal.Value) && SetClusterNodeAsPrimary(NodesKeyVal.Value))
504           Выходит из ближайшего цикла или switch — break;
509     Вызывает FDisplayClusterConfiguratorUtils::MarkDisplayClusterBlueprintAsModified(ClusterNodeParent, true)
511     Возвращает true
515 Возвращает false
```

<a id="sym-804166"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RenameClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 518 · function

```
bool UE::DisplayClusterConfiguratorClusterUtils::RenameClusterNode(UDisplayClusterConfigurationClusterNode * ClusterNode,FString NewClusterNodeName)
```

Границы Ctags · строки 518–571

```
522 Если (!IsValid(ClusterNode))
524   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot rename a cluster node to '%ls': the node is null or pending kill. " "Recompile and save the nDisplay config to clear this.", *NewClusterNodeName)
528   Возвращает false
531 Если (UDisplayClusterConfigurationCluster* ClusterNodeParent = Cast<UDisplayClusterConfigurationCluster>(ClusterNode->GetOuter()))
533   Если (const FString* KeyPtr = ClusterNodeParent->Nodes.FindKey(ClusterNode))
535     Объявляет — const FString OldClusterNodeName = *KeyPtr;
537     Если (KeyPtr->Equals(NewClusterNodeName))
539       Возвращает false
542     Объявляет — const bool bIsPrimary = IsClusterNodePrimary(ClusterNode);
544     Вызывает ClusterNode->Modify()
545     Вызывает ClusterNodeParent->Modify()
547     Объявляет — const FString UniqueName = GetUniqueNameForClusterNode(NewClusterNodeName, ClusterNodeParent);
548     Объявляет — const FName FieldName = GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationCluster, Nodes);
549     Вызывает RemoveKeyFromMap(ClusterNodeParent, FieldName, OldClusterNodeName)
552     Вызывает ClusterNode->Rename(*UniqueName, ClusterNodeParent, REN_DontCreateRedirectors)
554     Объявляет — UDisplayClusterConfigurationClusterNode* NewClusterNode = CastChecked<UDisplayClusterConfigurationClusterNode>(AddKeyWithInstancedValueToMap(ClusterNodeParent, FieldName, UniqueName, ClusterNode));
556     Вызывает check(ClusterNode != NewClusterNode)
557     Вызывает ClusterNode->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty)
558     Вызывает ClusterNode->SetFlags(RF_Transient)
561     Если (bIsPrimary)
563       Вызывает SetClusterNodeAsPrimary(NewClusterNode)
566     Возвращает true
570 Возвращает false
```

<a id="sym-804167"></a>

## UE::DisplayClusterConfiguratorClusterUtils::SetClusterNodeAsPrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 573 · function

```
bool UE::DisplayClusterConfiguratorClusterUtils::SetClusterNodeAsPrimary(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

Границы Ctags · строки 573–599

```
577 Если (!IsValid(ClusterNode))
579   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot set a cluster node as primary: the node is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
583   Возвращает false
586 Если (UDisplayClusterConfigurationCluster* ClusterNodeParent = Cast<UDisplayClusterConfigurationCluster>(ClusterNode->GetOuter()))
588   Объявляет — const FString* NodeIdPtr = ClusterNodeParent->Nodes.FindKey(ClusterNode);
590   Если (NodeIdPtr != nullptr)
592     Вызывает ClusterNodeParent->Modify()
593     Записывает в ClusterNodeParent->PrimaryNode.Id значение *NodeIdPtr
594     Возвращает true
598 Возвращает false
```

<a id="sym-804168"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetViewportName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 601 · function

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetViewportName(UDisplayClusterConfigurationViewport * Viewport)
```

Границы Ctags · строки 601–622

```
604 Если (!IsValid(Viewport))
606   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot get a viewport name: the viewport is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
610   Возвращает ""
613 Если (UDisplayClusterConfigurationClusterNode* ViewportParent = Cast<UDisplayClusterConfigurationClusterNode>(Viewport->GetOuter()))
615   Если (const FString* KeyPtr = ViewportParent->Viewports.FindKey(Viewport))
617     Возвращает *KeyPtr
621 Возвращает ""
```

<a id="sym-804169"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 624 · function

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForViewport(FString InitialName,UDisplayClusterConfigurationClusterNode * ParentClusterNode,bool bAddZero)
```

Границы Ctags · строки 624–666

```
626 Записывает в InitialName значение ObjectTools::SanitizeObjectName(InitialName)
630 Если (!IsValid(ParentClusterNode))
632   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot make the viewport name '%ls' unique: the parent cluster node is null or pending kill. " "Recompile and save the nDisplay config to clear this.", *InitialName)
636   Возвращает InitialName
642 Объявляет — TSet<FString> UsedNames;
643 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportKeyPair : ParentClusterNode->Viewports)
645   Вызывает UsedNames.Add(ViewportKeyPair.Key)
648 Если (UDisplayClusterConfigurationCluster* Cluster = Cast<UDisplayClusterConfigurationCluster>(ParentClusterNode->GetOuter()))
650   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& ClusterNodeKeyPair : Cluster->Nodes)
652     Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = ClusterNodeKeyPair.Value;
653     Если (ClusterNode && ClusterNode != ParentClusterNode)
655       Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportKeyPair : ClusterNode->Viewports)
657         Вызывает UsedNames.Add(ViewportKeyPair.Key)
663 Объявляет — TArray<FString> UsedNamesArray = UsedNames.Array();
665 Возвращает GetUniqueName(InitialName, UsedNamesArray, UDisplayClusterConfigurationViewport::StaticClass(), ParentClusterNode, bAddZero)
```

<a id="sym-804170"></a>

## UE::DisplayClusterConfiguratorClusterUtils::AddViewportToClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 668 · function

```
UDisplayClusterConfigurationViewport * UE::DisplayClusterConfiguratorClusterUtils::AddViewportToClusterNode(UDisplayClusterConfigurationViewport * Viewport,UDisplayClusterConfigurationClusterNode * ClusterNode,FString NewViewportName)
```

Границы Ctags · строки 668–728

```
673 Если (!IsValid(Viewport) || !IsValid(ClusterNode))
675   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot add viewport '%ls' because the %ls is null or pending kill. " "Recompile and save the nDisplay config to clear this.", *NewViewportName, !IsValid(ClusterNode) ? TEXT("parent cluster node") : TEXT("viewport"))
680   Возвращает nullptr
683 Объявляет — FString ViewportName = "";
686 Если (UDisplayClusterConfigurationClusterNode* ParentNode = Cast<UDisplayClusterConfigurationClusterNode>(Viewport->GetOuter()))
688   Если (const FString* ViewportNamePtr = ParentNode->Viewports.FindKey(Viewport))
693     Записывает в ViewportName значение *ViewportNamePtr
695     Вызывает ParentNode->Modify()
698     Вызывает RemoveKeyFromMap(ParentNode, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, Viewports), ViewportName)
702 Если (!NewViewportName.IsEmpty())
704   Записывает в ViewportName значение NewViewportName
707 Если (ViewportName.IsEmpty())
709   Записывает в ViewportName значение TEXT("Viewport")
712 Записывает в ViewportName значение GetUniqueNameForViewport(ViewportName, ClusterNode)
714 Вызывает ClusterNode->Modify()
715 Вызывает Viewport->Modify()
716 Вызывает Viewport->Rename(*ViewportName, ClusterNode, REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
718 Объявляет — const FName FieldName = GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, Viewports);
719 Объявляет — UDisplayClusterConfigurationViewport* NewViewport = CastChecked<UDisplayClusterConfigurationViewport>(AddKeyWithInstancedValueToMap(ClusterNode, FieldName, ViewportName, Viewport));
721 Вызывает check(Viewport != NewViewport)
722 Вызывает Viewport->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty)
723 Вызывает Viewport->SetFlags(RF_Transient)
725 Вызывает FDisplayClusterConfiguratorUtils::MarkDisplayClusterBlueprintAsModified(NewViewport, true)
727 Возвращает NewViewport
```

<a id="sym-804171"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RemoveViewportFromClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 730 · function

```
bool UE::DisplayClusterConfiguratorClusterUtils::RemoveViewportFromClusterNode(UDisplayClusterConfigurationViewport * Viewport)
```

Границы Ctags · строки 730–762

```
734 Если (!IsValid(Viewport))
736   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot remove a viewport from its cluster node: the viewport is null or pending kill. " "Recompile and save the nDisplay config to clear this.")
740   Возвращает false
743 Если (UDisplayClusterConfigurationClusterNode* ViewportParent = Cast<UDisplayClusterConfigurationClusterNode>(Viewport->GetOuter()))
745   Если (const FString* KeyPtr = ViewportParent->Viewports.FindKey(Viewport))
747     Объявляет — const FString ViewportName = *KeyPtr;
749     Вызывает Viewport->Modify()
750     Вызывает ViewportParent->Modify()
752     Вызывает RemoveKeyFromMap(ViewportParent, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, Viewports), ViewportName)
753     Вызывает ensure (Viewport->GetPackage() == GetTransientPackage())
755     Вызывает Viewport->SetFlags(RF_Transient)
757     Возвращает true
761 Возвращает false
```

<a id="sym-804172"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RenameViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 764 · function

```
bool UE::DisplayClusterConfiguratorClusterUtils::RenameViewport(UDisplayClusterConfigurationViewport * Viewport,FString NewViewportName)
```

Границы Ctags · строки 764–815

```
768 Если (!IsValid(Viewport))
770   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot rename a viewport to '%ls': the viewport is null or pending kill. " "Recompile and save the nDisplay config to clear this.", *NewViewportName)
774   Возвращает false
777 Если (UDisplayClusterConfigurationClusterNode* ViewportParent = Cast<UDisplayClusterConfigurationClusterNode>(Viewport->GetOuter()))
779   Если (const FString* KeyPtr = ViewportParent->Viewports.FindKey(Viewport))
781     Объявляет — const FString OldViewportName = *KeyPtr;
783     Если (KeyPtr->Equals(NewViewportName))
785       Возвращает false
788     Объявляет — const FString UniqueName = GetUniqueNameForViewport(NewViewportName, ViewportParent);
790     Вызывает Viewport->Modify()
791     Вызывает ViewportParent->Modify()
793     Объявляет — const FName FieldName = GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, Viewports);
797     Вызывает RemoveKeyFromMap(ViewportParent, FieldName, OldViewportName)
800     Вызывает Viewport->Rename(*UniqueName, ViewportParent, REN_DontCreateRedirectors)
802     Объявляет — UDisplayClusterConfigurationViewport* NewViewport = CastChecked<UDisplayClusterConfigurationViewport>(AddKeyWithInstancedValueToMap(ViewportParent, FieldName, UniqueName, Viewport));
804     Вызывает check(Viewport != NewViewport)
805     Вызывает Viewport->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty)
806     Вызывает Viewport->SetFlags(RF_Transient)
808     Вызывает FDisplayClusterConfiguratorUtils::MarkDisplayClusterBlueprintAsModified(NewViewport, true)
810     Возвращает true
814 Возвращает false
```

<a id="sym-804173"></a>

## UE::DisplayClusterConfiguratorClusterUtils::SortClusterNodesByHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 817 · function

```
void UE::DisplayClusterConfiguratorClusterUtils::SortClusterNodesByHost(const TMap<FString,UDisplayClusterConfigurationClusterNode * > & InClusterNodes,TMap<FString,TMap<FString,UDisplayClusterConfigurationClusterNode * >> & OutSortedNodes)
```

Границы Ctags · строки 817–844

```
819 Перебор — for (const TPair<FString, UDisplayClusterConfigurationClusterNode*>& ClusterNodePair : InClusterNodes)
824   Если (!IsValid(ClusterNodePair.Value) || ClusterNodePair.Key.IsEmpty())
826     Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cluster node '%ls' could not be resolved and will be skipped. " "Recompile and save the nDisplay config to clear this.", *ClusterNodePair.Key)
830     Переходит к следующей итерации — continue;
833   Объявляет — FString Host = ClusterNodePair.Value->Host;
834   Если (!OutSortedNodes.Contains(Host))
836     Вызывает OutSortedNodes.Add(Host, TMap<FString, UDisplayClusterConfigurationClusterNode*>())
839   Вызывает OutSortedNodes[Host].Add(ClusterNodePair)
843 Вызывает OutSortedNodes.KeySort(TLess<FString>())
```

<a id="sym-804174"></a>

## UE::DisplayClusterConfiguratorClusterUtils::SortClusterNodesByHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.cpp, строка 846 · function

```
void UE::DisplayClusterConfiguratorClusterUtils::SortClusterNodesByHost(const TMap<FString,TObjectPtr<UDisplayClusterConfigurationClusterNode>> & InClusterNodes,TMap<FString,TMap<FString,UDisplayClusterConfigurationClusterNode * >> & OutSortedNodes)
```

Границы Ctags · строки 846–873

```
848 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& ClusterNodePair : InClusterNodes)
853   Если (!IsValid(ClusterNodePair.Value) || ClusterNodePair.Key.IsEmpty())
855     Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cluster node '%ls' could not be resolved and will be skipped. " "Recompile and save the nDisplay config to clear this.", *ClusterNodePair.Key)
859     Переходит к следующей итерации — continue;
862   Объявляет — const FString Host = ClusterNodePair.Value->Host;
863   Если (!OutSortedNodes.Contains(Host))
865     Вызывает OutSortedNodes.Add(Host, TMap<FString, UDisplayClusterConfigurationClusterNode*>())
868   Вызывает OutSortedNodes[Host].Add(ClusterNodePair)
872 Вызывает OutSortedNodes.KeySort(TLess<FString>())
```

<a id="sym-804175"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 35 · function

```
void SDisplayClusterConfiguratorNewClusterItemDialog::Construct(const FArguments & InArgs,UObject * InClusterItem)
```

AST · строки 35–298

```
37 Записывает в ParentWindow значение InArgs._ParentWindow
38 Записывает в OnPresetChanged значение InArgs._OnPresetChanged
39 Записывает в FooterContent значение InArgs._FooterContent
40 Записывает в MaxWindowWidth значение InArgs._MaxWindowWidth
41 Записывает в MaxWindowHeight значение InArgs._MaxWindowHeight
43 Если (!FooterContent.IsValid())
45   Записывает в FooterContent значение SNullWidget::NullWidget
48 Объявляет — TSharedPtr<FString> InitiallySelectedParentItem;
49 Перебор — for (const FString& ParentItem : InArgs._ParentItemOptions)
51   Объявляет — TSharedPtr<FString> ParentItemPtr = MakeShared<FString>(ParentItem);
54   Если (!InitiallySelectedParentItem.IsValid() || ParentItem == InArgs._InitiallySelectedParentItem)
56     Записывает в InitiallySelectedParentItem значение ParentItemPtr
59   Вызывает ParentItems.Add(ParentItemPtr)
62 Объявляет — TSharedPtr<FDisplayClusterConfiguratorPresetSize> InitiallySelectedPresetItem;
63 Перебор — for (const FDisplayClusterConfiguratorPresetSize& PresetItem : InArgs._PresetItemOptions)
65   Объявляет — TSharedPtr<FDisplayClusterConfiguratorPresetSize> PresetItemPtr = MakeShared<FDisplayClusterConfiguratorPresetSize>(PresetItem);
68   Если (!InitiallySelectedPresetItem.IsValid() || PresetItem == InArgs._InitiallySelectedPreset)
70     Записывает в InitiallySelectedPresetItem значение PresetItemPtr
73   Вызывает PresetItems.Add(PresetItemPtr)
76 Объявляет — TSharedPtr<SBox> DetailsBox;
77 Операция — ChildSlot [ SNew(SBox) .MaxDesiredHeight(InArgs._MaxWindowHeight) .MaxDesiredWidth(InArgs._MaxWindowWidth) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2) [ SNew(STextBlock) .Text(LOCTEXT("NameTextLabel", "Name")) ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2) [ SNew(SBox) .MinDesiredWidth(128) [ SAssignNew(NameTextBox, SEditableTextBox) .Text(FText::FromString(InArgs._InitialName)) ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2) [ SNew(STextBlock) .Text(LOCTEXT("ParentTextLabel", "Parent")) ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2) [ SNew(SBox) .MinDesiredWidth(128) [ SAssignNew(ParentComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&ParentItems) .InitiallySelectedItem(InitiallySelectedParentItem) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock).Text(Item.IsValid() ? FText::FromString(*Item) : FText::GetEmpty()); }) .Content() [ SNew(STextBlock) .Text(this, &SDisplayClusterConfiguratorNewClusterItemDialog::GetParentComboBoxSelectedText) ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2) [ SNew(STextBlock) .Text(LOCTEXT("PresetsTextLabel", "Preset")) ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2) [ SNew(SBox) .MinDesiredWidth(128) [ SAssignNew(PresetsComboBox, SComboBox<TSharedPtr<FDisplayClusterConfiguratorPresetSize>>) .OptionsSource(&PresetItems) .InitiallySelectedItem(InitiallySelectedPresetItem) .OnSelectionChanged(this, &SDisplayClusterConfiguratorNewClusterItemDialog::OnSelectedPresetChanged) .OnGenerateWidget_Lambda([this](TSharedPtr<FDisplayClusterConfiguratorPresetSize> Item) { return SNew(STextBlock).Text(GetPresetDisplayText(Item)); }) .Content() [ SNew(STextBlock) .Text(this, &SDisplayClusterConfiguratorNewClusterItemDialog::GetPresetsComboBoxSelectedText) ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(2) [ SNew(SVerticalBox) .Visibility_Lambda([this]() { return FooterContent == SNullWidget::NullWidget ? EVisibility::Collapsed : EVisibility::Visible; }) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.0f, 4.0f, 0.0f, 2.0f) [ SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush("Menu.Separator")) .Thickness(1.0f) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ FooterContent.ToSharedRef() ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(DetailsBox, SBox) .MaxDesiredHeight(this, &SDisplayClusterConfiguratorNewClusterItemDialog::GetDetailsMaxDesiredSize) .WidthOverride(InArgs._MaxWindowWidth - 10) ] +SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() .Padding(2) [ SAssignNew(AddCancelButtons, SUniformGridPanel) .MinDesiredSlotHeight(FAppStyle::Get().GetFloat("StandardDialog.MinDesiredSlotHeight")) .MinDesiredSlotWidth(FAppStyle::Get().GetFloat("StandardDialog.MinDesiredSlotWidth")) .SlotPadding(FAppStyle::Get().GetMargin("StandardDialog.SlotPadding")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .ContentPadding(FAppStyle::Get().GetMargin("StandardDialog.ContentPadding")) .HAlign(HAlign_Center) .Text(LOCTEXT("AddItemLabel", "Add")) .OnClicked(this, &SDisplayClusterConfiguratorNewClusterItemDialog::OnAddButtonClicked) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .ContentPadding(FAppStyle::Get().GetMargin("StandardDialog.ContentPadding")) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelLabel", "Cancel")) .OnClicked(this, &SDisplayClusterConfiguratorNewClusterItemDialog::OnCancelButtonClicked) ] ] ] ]
290 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
291 Объявляет — FDetailsViewArgs DetailsViewArgs;
292 Записывает в DetailsViewArgs.bAllowSearch значение false
293 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
294 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
296 Вызывает DetailsBox->SetContent(DetailsView->AsShared())
297 Вызывает DetailsView->SetObject(InClusterItem)
```

<a id="sym-804176"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::Construct::__anona54fe2830102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 164 · function

```
SDisplayClusterConfiguratorNewClusterItemDialog::Construct::__anona54fe2830102(TSharedPtr<FString> Item)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — []
165 Возвращает SNew(STextBlock).Text(Item.IsValid() ? FText::FromString(*Item) : FText::GetEmpty())
```

<a id="sym-804177"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::Construct::__anona54fe2830202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 210 · function

```
SDisplayClusterConfiguratorNewClusterItemDialog::Construct::__anona54fe2830202(TSharedPtr<FDisplayClusterConfiguratorPresetSize> Item)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [this]
211 Возвращает SNew(STextBlock).Text(GetPresetDisplayText(Item))
```

<a id="sym-804178"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::Construct::__anona54fe2830302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 228 · function

```
SDisplayClusterConfiguratorNewClusterItemDialog::Construct::__anona54fe2830302()
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [this]
228 Возвращает FooterContent == SNullWidget::NullWidget ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-804179"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::SetParentWindow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 300 · function

```
void SDisplayClusterConfiguratorNewClusterItemDialog::SetParentWindow(TSharedPtr<SWindow> InParentWindow)
```

Выполняет присваивание ParentWindow из InParentWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–303

```
302 Записывает в ParentWindow значение InParentWindow
```

<a id="sym-804180"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetSelectedParentItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 305 · function

```
FString SDisplayClusterConfiguratorNewClusterItemDialog::GetSelectedParentItem() const
```

AST · строки 305–314

```
307 Объявляет — TSharedPtr<FString> SelectedItem = ParentComboBox->GetSelectedItem();
308 Если (SelectedItem.IsValid())
310   Возвращает *SelectedItem
313 Возвращает ""
```

<a id="sym-804181"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetItemName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 316 · function

```
FString SDisplayClusterConfiguratorNewClusterItemDialog::GetItemName() const
```

AST · строки 316–319

```
318 Возвращает NameTextBox->GetText().ToString()
```

<a id="sym-804182"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::WasAccepted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 321 · function

```
bool SDisplayClusterConfiguratorNewClusterItemDialog::WasAccepted() const
```

AST · строки 321–324

```
323 Возвращает bWasAccepted
```

<a id="sym-804183"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetParentComboBoxSelectedText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 326 · function

```
FText SDisplayClusterConfiguratorNewClusterItemDialog::GetParentComboBoxSelectedText() const
```

AST · строки 326–335

```
328 Объявляет — TSharedPtr<FString> SelectedItem = ParentComboBox->GetSelectedItem();
329 Если (SelectedItem.IsValid())
331   Возвращает FText::FromString(*SelectedItem)
334 Возвращает FText::GetEmpty()
```

<a id="sym-804184"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetPresetsComboBoxSelectedText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 337 · function

```
FText SDisplayClusterConfiguratorNewClusterItemDialog::GetPresetsComboBoxSelectedText() const
```

AST · строки 337–340

```
339 Возвращает GetPresetDisplayText(PresetsComboBox->GetSelectedItem())
```

<a id="sym-804185"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::OnAddButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 342 · function

```
FReply SDisplayClusterConfiguratorNewClusterItemDialog::OnAddButtonClicked()
```

AST · строки 342–352

```
344 Записывает в bWasAccepted значение true
346 Если (ParentWindow.IsValid())
348   Вызывает ParentWindow.Pin()->RequestDestroyWindow()
351 Возвращает FReply::Handled()
```

<a id="sym-804186"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::OnCancelButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 354 · function

```
FReply SDisplayClusterConfiguratorNewClusterItemDialog::OnCancelButtonClicked()
```

AST · строки 354–364

```
356 Записывает в bWasAccepted значение false
358 Если (ParentWindow.IsValid())
360   Вызывает ParentWindow.Pin()->RequestDestroyWindow()
363 Возвращает FReply::Handled()
```

<a id="sym-804187"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetPresetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 366 · function

```
FText SDisplayClusterConfiguratorNewClusterItemDialog::GetPresetDisplayText(const TSharedPtr<FDisplayClusterConfiguratorPresetSize> & Preset) const
```

AST · строки 366–376

```
368 Объявляет — FText DisplayText = FText::GetEmpty();
370 Если (Preset.IsValid())
372   Записывает в DisplayText значение FText::Format(LOCTEXT("PresetDisplayText", "{0} ({1} x {2})"), Preset->DisplayName, Preset->Size.X, Preset->Size.Y)
375 Возвращает DisplayText
```

<a id="sym-804188"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::OnSelectedPresetChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 378 · function

```
void SDisplayClusterConfiguratorNewClusterItemDialog::OnSelectedPresetChanged(TSharedPtr<FDisplayClusterConfiguratorPresetSize> SelectedPreset,ESelectInfo::Type SelectionType)
```

AST · строки 378–384

```
380 Если (SelectionType != ESelectInfo::Type::Direct && SelectedPreset.IsValid())
382   Вызывает OnPresetChanged.ExecuteIfBound(SelectedPreset->Size)
```

<a id="sym-804189"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetDetailsMaxDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.cpp, строка 386 · function

```
FOptionalSize SDisplayClusterConfiguratorNewClusterItemDialog::GetDetailsMaxDesiredSize() const
```

AST · строки 386–391

```
390 Возвращает MaxWindowHeight - 128 - FooterContent->GetTickSpaceGeometry().GetLocalSize().Y - AddCancelButtons->GetTickSpaceGeometry().GetLocalSize().Y
```

<a id="sym-804190"></a>

## FDisplayClusterConfiguratorPresetSize::FDisplayClusterConfiguratorPresetSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 24 · function

```
FDisplayClusterConfiguratorPresetSize::FDisplayClusterConfiguratorPresetSize()
```

AST · строки 24–27

```
24 Инициализирует — : DisplayName(FText::GetEmpty()), Size(FVector2D::ZeroVector)
27 Пустое тело функции.
```

<a id="sym-804191"></a>

## FDisplayClusterConfiguratorPresetSize::FDisplayClusterConfiguratorPresetSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 29 · function

```
FDisplayClusterConfiguratorPresetSize::FDisplayClusterConfiguratorPresetSize(FText InDisplayName,FVector2D InSize)
```

AST · строки 29–32

```
29 Инициализирует — : DisplayName(InDisplayName), Size(InSize)
32 Пустое тело функции.
```

<a id="sym-804192"></a>

## FDisplayClusterConfiguratorPresetSize::operator ==

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 34 · function

```
bool FDisplayClusterConfiguratorPresetSize::operator ==(const FDisplayClusterConfiguratorPresetSize & Other) const
```

AST · строки 34–37

```
36 Возвращает (DisplayName.EqualTo(Other.DisplayName)) && (Size == Other.Size)
```

<a id="sym-804193"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 44 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPresetChanged,FVector2D)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPresetChanged,FVector2D). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-804194"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 49 · function

```
SDisplayClusterConfiguratorNewClusterItemDialog::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorNewClusterItemDialog)
```

AST · строки 49–59

```
50 Инициализирует — : _ParentWindow() , _ParentItemOptions() , _InitiallySelectedParentItem("") , _PresetItemOptions() , _InitiallySelectedPreset() , _InitialName("") , _MaxWindowHeight(0.0f) , _MaxWindowWidth(0.0f) , _FooterContent()
59 Пустое тело функции.
```

<a id="sym-804195"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 60 · prototype

```
SDisplayClusterConfiguratorNewClusterItemDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-804196"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::SetParentWindow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 74 · prototype

```
void SDisplayClusterConfiguratorNewClusterItemDialog::SetParentWindow(TSharedPtr<SWindow> InParentWindow)
```

[Разбор связанной реализации](symbols-0805.md#sym-804179)

<a id="sym-804197"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetSelectedParentItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 76 · prototype

```
FString SDisplayClusterConfiguratorNewClusterItemDialog::GetSelectedParentItem() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804180)

<a id="sym-804198"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetItemName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 77 · prototype

```
FString SDisplayClusterConfiguratorNewClusterItemDialog::GetItemName() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804181)

<a id="sym-804199"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::WasAccepted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 78 · prototype

```
bool SDisplayClusterConfiguratorNewClusterItemDialog::WasAccepted() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804182)

<a id="sym-804200"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetParentComboBoxSelectedText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 81 · prototype

```
FText SDisplayClusterConfiguratorNewClusterItemDialog::GetParentComboBoxSelectedText() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804183)

<a id="sym-804201"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetPresetsComboBoxSelectedText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 82 · prototype

```
FText SDisplayClusterConfiguratorNewClusterItemDialog::GetPresetsComboBoxSelectedText() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804184)

<a id="sym-804202"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::OnAddButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 84 · prototype

```
FReply SDisplayClusterConfiguratorNewClusterItemDialog::OnAddButtonClicked()
```

[Разбор связанной реализации](symbols-0805.md#sym-804185)

<a id="sym-804203"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::OnCancelButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 85 · prototype

```
FReply SDisplayClusterConfiguratorNewClusterItemDialog::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0805.md#sym-804186)

<a id="sym-804204"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetPresetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 87 · prototype

```
FText SDisplayClusterConfiguratorNewClusterItemDialog::GetPresetDisplayText(const TSharedPtr<FDisplayClusterConfiguratorPresetSize> & Preset) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804187)

<a id="sym-804205"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::OnSelectedPresetChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 89 · prototype

```
void SDisplayClusterConfiguratorNewClusterItemDialog::OnSelectedPresetChanged(TSharedPtr<FDisplayClusterConfiguratorPresetSize> SelectedPreset,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0805.md#sym-804188)

<a id="sym-804206"></a>

## SDisplayClusterConfiguratorNewClusterItemDialog::GetDetailsMaxDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/SDisplayClusterConfiguratorNewClusterItemDialog.h, строка 91 · prototype

```
FOptionalSize SDisplayClusterConfiguratorNewClusterItemDialog::GetDetailsMaxDesiredSize() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804189)

<a id="sym-804207"></a>

## FDisplayClusterConfiguratorClusterNodeViewModel::FDisplayClusterConfiguratorClusterNodeViewModel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorClusterNodeViewModel.cpp, строка 8 · function

```
FDisplayClusterConfiguratorClusterNodeViewModel::FDisplayClusterConfiguratorClusterNodeViewModel(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

AST · строки 8–14

```
10 Записывает в ClusterNodePtr значение ClusterNode
12 Вызывает INIT_PROPERTY_HANDLE(UDisplayClusterConfigurationClusterNode, ClusterNode, WindowRect)
13 Вызывает INIT_PROPERTY_HANDLE(UDisplayClusterConfigurationClusterNode, ClusterNode, Host)
```

<a id="sym-804208"></a>

## FDisplayClusterConfiguratorClusterNodeViewModel::SetWindowRect

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorClusterNodeViewModel.cpp, строка 16 · function

```
void FDisplayClusterConfiguratorClusterNodeViewModel::SetWindowRect(const FDisplayClusterConfigurationRectangle & NewWindowRect)
```

AST · строки 16–69

```
18 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = ClusterNodePtr.Get();
19 Вызывает check(ClusterNode)
20 Вызывает ClusterNode->Modify()
22 Объявляет — const FDisplayClusterConfigurationRectangle& CurrentWindowRect = ClusterNode->WindowRect;
23 Объявляет — bool bClusterNodeChanged = false;
25 Если (CurrentWindowRect.X != NewWindowRect.X)
27   Записывает в bClusterNodeChanged значение true
29   Объявляет — TSharedPtr<IPropertyHandle> XHandle = WindowRectHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, X));
30   Вызывает check(XHandle)
32   Вызывает XHandle->SetValue(NewWindowRect.X, EPropertyValueSetFlags::NotTransactable)
35 Если (CurrentWindowRect.Y != NewWindowRect.Y)
37   Записывает в bClusterNodeChanged значение true
39   Объявляет — TSharedPtr<IPropertyHandle> YHandle = WindowRectHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, Y));
40   Вызывает check(YHandle)
42   Вызывает YHandle->SetValue(NewWindowRect.Y, EPropertyValueSetFlags::NotTransactable)
45 Если (CurrentWindowRect.W != NewWindowRect.W)
47   Записывает в bClusterNodeChanged значение true
49   Объявляет — TSharedPtr<IPropertyHandle> WHandle = WindowRectHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, W));
50   Вызывает check(WHandle)
52   Вызывает WHandle->SetValue(NewWindowRect.W, EPropertyValueSetFlags::NotTransactable)
55 Если (CurrentWindowRect.H != NewWindowRect.H)
57   Записывает в bClusterNodeChanged значение true
59   Объявляет — TSharedPtr<IPropertyHandle> HHandle = WindowRectHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, H));
60   Вызывает check(HHandle)
62   Вызывает HHandle->SetValue(NewWindowRect.H, EPropertyValueSetFlags::NotTransactable)
65 Если (bClusterNodeChanged)
67   Вызывает ClusterNode->MarkPackageDirty()
```

<a id="sym-804209"></a>

## FDisplayClusterConfiguratorClusterNodeViewModel::SetHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorClusterNodeViewModel.cpp, строка 71 · function

```
void FDisplayClusterConfiguratorClusterNodeViewModel::SetHost(const FString & NewHost)
```

AST · строки 71–90

```
73 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = ClusterNodePtr.Get();
74 Вызывает check(ClusterNode)
75 Вызывает ClusterNode->Modify()
77 Объявляет — bool bClusterNodeChanged = false;
79 Если (ClusterNode->Host != NewHost)
81   Записывает в bClusterNodeChanged значение true
83   Вызывает HostHandle->SetValue(NewHost)
86 Если (bClusterNodeChanged)
88   Вызывает ClusterNode->MarkPackageDirty()
```

<a id="sym-804210"></a>

## FDisplayClusterConfiguratorClusterNodeViewModel::FDisplayClusterConfiguratorClusterNodeViewModel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorClusterNodeViewModel.h, строка 16 · prototype

```
FDisplayClusterConfiguratorClusterNodeViewModel::FDisplayClusterConfiguratorClusterNodeViewModel(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

[Разбор связанной реализации](symbols-0805.md#sym-804207)

<a id="sym-804211"></a>

## FDisplayClusterConfiguratorClusterNodeViewModel::SetWindowRect

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorClusterNodeViewModel.h, строка 18 · prototype

```
void FDisplayClusterConfiguratorClusterNodeViewModel::SetWindowRect(const FDisplayClusterConfigurationRectangle & NewWindowRect)
```

[Разбор связанной реализации](symbols-0805.md#sym-804208)

<a id="sym-804212"></a>

## FDisplayClusterConfiguratorClusterNodeViewModel::SetHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorClusterNodeViewModel.h, строка 19 · prototype

```
void FDisplayClusterConfiguratorClusterNodeViewModel::SetHost(const FString & NewHost)
```

[Разбор связанной реализации](symbols-0805.md#sym-804209)

<a id="sym-804213"></a>

## FDisplayClusterConfiguratorClusterNodeViewModel::PROPERTY_HANDLE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorClusterNodeViewModel.h, строка 24 · prototype

```
FDisplayClusterConfiguratorClusterNodeViewModel::PROPERTY_HANDLE(WindowRect)
```

[Одноимённые определения макроса](macros.md#macro-1661)

<a id="sym-804214"></a>

## FDisplayClusterConfiguratorClusterNodeViewModel::PROPERTY_HANDLE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorClusterNodeViewModel.h, строка 25 · prototype

```
FDisplayClusterConfiguratorClusterNodeViewModel::PROPERTY_HANDLE(Host)
```

[Одноимённые определения макроса](macros.md#macro-1661)

<a id="sym-804215"></a>

## FDisplayClusterConfiguratorProjectionPolicyViewModel::FDisplayClusterConfiguratorProjectionPolicyViewModel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorProjectionPolicyViewModel.cpp, строка 13 · function

```
FDisplayClusterConfiguratorProjectionPolicyViewModel::FDisplayClusterConfiguratorProjectionPolicyViewModel(UDisplayClusterConfigurationViewport * InViewport)
```

AST · строки 13–19

```
15 Записывает в ViewportPtr значение InViewport
17 Записывает в ProjectionPolicyView значение UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView(InViewport, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, ProjectionPolicy))
18 Записывает в ProjectionPolicyHandle значение ProjectionPolicyView->GetPropertyHandle()
```

<a id="sym-804216"></a>

## FDisplayClusterConfiguratorProjectionPolicyViewModel::SetPolicyType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorProjectionPolicyViewModel.cpp, строка 21 · function

```
void FDisplayClusterConfiguratorProjectionPolicyViewModel::SetPolicyType(const FString & PolicyType)
```

AST · строки 21–36

```
23 Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportPtr.Get();
24 Вызывает check(Viewport)
25 Вызывает Viewport->Modify()
27 Объявляет — FStructProperty* StructProperty = FindFProperty<FStructProperty>(Viewport->GetClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, ProjectionPolicy));
28 Вызывает check(StructProperty)
30 Объявляет — TSharedPtr<IPropertyHandle> TypeHandle = ProjectionPolicyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationProjection, Type));
31 Вызывает check(TypeHandle)
33 Вызывает TypeHandle->SetValue(PolicyType)
35 Вызывает Viewport->MarkPackageDirty()
```

<a id="sym-804217"></a>

## FDisplayClusterConfiguratorProjectionPolicyViewModel::SetIsCustom

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorProjectionPolicyViewModel.cpp, строка 38 · function

```
void FDisplayClusterConfiguratorProjectionPolicyViewModel::SetIsCustom(bool bIsCustom)
```

AST · строки 38–53

```
40 Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportPtr.Get();
41 Вызывает check(Viewport)
42 Вызывает Viewport->Modify()
44 Объявляет — FStructProperty* StructProperty = FindFProperty<FStructProperty>(Viewport->GetClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, ProjectionPolicy));
45 Вызывает check(StructProperty)
47 Объявляет — TSharedPtr<IPropertyHandle> IsCustomHandle = ProjectionPolicyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationProjection, bIsCustom));
48 Вызывает check(IsCustomHandle)
50 Вызывает IsCustomHandle->SetValue(bIsCustom)
52 Вызывает Viewport->MarkPackageDirty()
```

<a id="sym-804218"></a>

## FDisplayClusterConfiguratorProjectionPolicyViewModel::SetParameterValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorProjectionPolicyViewModel.cpp, строка 55 · function

```
void FDisplayClusterConfiguratorProjectionPolicyViewModel::SetParameterValue(const FString & ParameterKey,const FString & ParameterValue)
```

AST · строки 55–71

```
57 Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportPtr.Get();
58 Вызывает check(Viewport)
59 Вызывает Viewport->Modify()
61 Объявляет — FStructProperty* StructProperty = FindFProperty<FStructProperty>(Viewport->GetClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, ProjectionPolicy));
62 Вызывает check(StructProperty)
64 Объявляет — TSharedPtr<IPropertyHandle> ParametersHandle = ProjectionPolicyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationProjection, Parameters));
65 Вызывает check(ParametersHandle)
67 Объявляет — uint8* MapContainer = StructProperty->ContainerPtrToValuePtr<uint8>(Viewport);
68 Вызывает UE::DisplayClusterConfiguratorPropertyUtils::AddKeyValueToMap(MapContainer, ParametersHandle, ParameterKey, ParameterValue)
70 Вызывает Viewport->MarkPackageDirty()
```

<a id="sym-804219"></a>

## FDisplayClusterConfiguratorProjectionPolicyViewModel::ClearParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorProjectionPolicyViewModel.cpp, строка 73 · function

```
void FDisplayClusterConfiguratorProjectionPolicyViewModel::ClearParameters()
```

AST · строки 73–89

```
75 Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportPtr.Get();
76 Вызывает check(Viewport)
77 Вызывает Viewport->Modify()
79 Объявляет — FStructProperty* StructProperty = FindFProperty<FStructProperty>(Viewport->GetClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, ProjectionPolicy));
80 Вызывает check(StructProperty)
82 Объявляет — TSharedPtr<IPropertyHandle> ParametersHandle = ProjectionPolicyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationProjection, Parameters));
83 Вызывает check(ParametersHandle)
85 Объявляет — uint8* MapContainer = StructProperty->ContainerPtrToValuePtr<uint8>(Viewport);
86 Вызывает UE::DisplayClusterConfiguratorPropertyUtils::EmptyMap(MapContainer, ParametersHandle)
88 Вызывает Viewport->MarkPackageDirty()
```

<a id="sym-804220"></a>

## FDisplayClusterConfiguratorProjectionPolicyViewModel::FDisplayClusterConfiguratorProjectionPolicyViewModel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorProjectionPolicyViewModel.h, строка 15 · prototype

```
FDisplayClusterConfiguratorProjectionPolicyViewModel::FDisplayClusterConfiguratorProjectionPolicyViewModel(UDisplayClusterConfigurationViewport * InViewport)
```

[Разбор связанной реализации](symbols-0805.md#sym-804215)

<a id="sym-804221"></a>

## FDisplayClusterConfiguratorProjectionPolicyViewModel::SetPolicyType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorProjectionPolicyViewModel.h, строка 17 · prototype

```
void FDisplayClusterConfiguratorProjectionPolicyViewModel::SetPolicyType(const FString & PolicyType)
```

[Разбор связанной реализации](symbols-0805.md#sym-804216)

<a id="sym-804222"></a>

## FDisplayClusterConfiguratorProjectionPolicyViewModel::SetIsCustom

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorProjectionPolicyViewModel.h, строка 18 · prototype

```
void FDisplayClusterConfiguratorProjectionPolicyViewModel::SetIsCustom(bool bIsCustom)
```

[Разбор связанной реализации](symbols-0805.md#sym-804217)

<a id="sym-804223"></a>

## FDisplayClusterConfiguratorProjectionPolicyViewModel::SetParameterValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorProjectionPolicyViewModel.h, строка 19 · prototype

```
void FDisplayClusterConfiguratorProjectionPolicyViewModel::SetParameterValue(const FString & ParameterKey,const FString & ParameterValue)
```

[Разбор связанной реализации](symbols-0805.md#sym-804218)

<a id="sym-804224"></a>

## FDisplayClusterConfiguratorProjectionPolicyViewModel::ClearParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorProjectionPolicyViewModel.h, строка 20 · prototype

```
void FDisplayClusterConfiguratorProjectionPolicyViewModel::ClearParameters()
```

[Разбор связанной реализации](symbols-0805.md#sym-804219)

<a id="sym-804225"></a>

## FDisplayClusterConfiguratorViewportViewModel::FDisplayClusterConfiguratorViewportViewModel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.cpp, строка 8 · function

```
FDisplayClusterConfiguratorViewportViewModel::FDisplayClusterConfiguratorViewportViewModel(UDisplayClusterConfigurationViewport * Viewport)
```

AST · строки 8–15

```
10 Записывает в ViewportPtr значение Viewport
12 Вызывает INIT_PROPERTY_HANDLE(UDisplayClusterConfigurationViewport, Viewport, Camera)
13 Вызывает INIT_PROPERTY_HANDLE(UDisplayClusterConfigurationViewport, Viewport, Region)
14 Вызывает INIT_PROPERTY_HANDLE(UDisplayClusterConfigurationViewport, Viewport, ViewportRemap)
```

<a id="sym-804226"></a>

## FDisplayClusterConfiguratorViewportViewModel::SetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.cpp, строка 17 · function

```
void FDisplayClusterConfiguratorViewportViewModel::SetCamera(const FString & NewCamera)
```

AST · строки 17–28

```
19 Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportPtr.Get();
20 Вызывает check(Viewport)
21 Вызывает Viewport->Modify()
23 Если (NewCamera != Viewport->Camera)
25   Вызывает CameraHandle->SetValue(NewCamera)
26   Вызывает Viewport->MarkPackageDirty()
```

<a id="sym-804227"></a>

## FDisplayClusterConfiguratorViewportViewModel::SetRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.cpp, строка 30 · function

```
void FDisplayClusterConfiguratorViewportViewModel::SetRegion(const FDisplayClusterConfigurationRectangle & NewRegion)
```

AST · строки 30–83

```
32 Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportPtr.Get();
33 Вызывает check(Viewport)
34 Вызывает Viewport->Modify()
36 Объявляет — const FDisplayClusterConfigurationRectangle& CurrentRegion = Viewport->Region;
37 Объявляет — bool bViewportChanged = false;
39 Если (CurrentRegion.X != NewRegion.X)
41   Записывает в bViewportChanged значение true
43   Объявляет — TSharedPtr<IPropertyHandle> XHandle = RegionHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, X));
44   Вызывает check(XHandle)
46   Вызывает XHandle->SetValue(NewRegion.X, EPropertyValueSetFlags::NotTransactable)
49 Если (CurrentRegion.Y != NewRegion.Y)
51   Записывает в bViewportChanged значение true
53   Объявляет — TSharedPtr<IPropertyHandle> YHandle = RegionHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, Y));
54   Вызывает check(YHandle)
56   Вызывает YHandle->SetValue(NewRegion.Y, EPropertyValueSetFlags::NotTransactable)
59 Если (CurrentRegion.W != NewRegion.W)
61   Записывает в bViewportChanged значение true
63   Объявляет — TSharedPtr<IPropertyHandle> WHandle = RegionHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, W));
64   Вызывает check(WHandle)
66   Вызывает WHandle->SetValue(NewRegion.W, EPropertyValueSetFlags::NotTransactable)
69 Если (CurrentRegion.H != NewRegion.H)
71   Записывает в bViewportChanged значение true
73   Объявляет — TSharedPtr<IPropertyHandle> HHandle = RegionHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, H));
74   Вызывает check(HHandle)
76   Вызывает HHandle->SetValue(NewRegion.H, EPropertyValueSetFlags::NotTransactable)
79 Если (bViewportChanged)
81   Вызывает Viewport->MarkPackageDirty()
```

<a id="sym-804228"></a>

## FDisplayClusterConfiguratorViewportViewModel::SetRemap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.cpp, строка 85 · function

```
void FDisplayClusterConfiguratorViewportViewModel::SetRemap(const FDisplayClusterConfigurationViewport_RemapData & NewRemap)
```

AST · строки 85–131

```
87 Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportPtr.Get();
88 Вызывает check(Viewport)
89 Вызывает Viewport->Modify()
91 Объявляет — TSharedPtr<IPropertyHandle> BaseRemapHandle = ViewportRemapHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_Remap, BaseRemap));
92 Вызывает check(BaseRemapHandle)
94 Объявляет — const FDisplayClusterConfigurationViewport_RemapData& CurrentBaseRemap = Viewport->ViewportRemap.BaseRemap;
95 Объявляет — bool bViewportChanged = false;
97 Если (CurrentBaseRemap.Angle != NewRemap.Angle)
99   Записывает в bViewportChanged значение true
101   Объявляет — TSharedPtr<IPropertyHandle> AngleHandle = BaseRemapHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_RemapData, Angle));
102   Вызывает check(AngleHandle)
104   Вызывает AngleHandle->SetValue(NewRemap.Angle, EPropertyValueSetFlags::NotTransactable)
107 Если (CurrentBaseRemap.bFlipH != NewRemap.bFlipH)
109   Записывает в bViewportChanged значение true
111   Объявляет — TSharedPtr<IPropertyHandle> FlipHHandle = BaseRemapHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_RemapData, bFlipH));
112   Вызывает check(FlipHHandle)
114   Вызывает FlipHHandle->SetValue(NewRemap.bFlipH, EPropertyValueSetFlags::NotTransactable)
117 Если (CurrentBaseRemap.bFlipV != NewRemap.bFlipV)
119   Записывает в bViewportChanged значение true
121   Объявляет — TSharedPtr<IPropertyHandle> FlipVHandle = BaseRemapHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_RemapData, bFlipV));
122   Вызывает check(FlipVHandle)
124   Вызывает FlipVHandle->SetValue(NewRemap.bFlipV, EPropertyValueSetFlags::NotTransactable)
127 Если (bViewportChanged)
129   Вызывает Viewport->MarkPackageDirty()
```

<a id="sym-804229"></a>

## FDisplayClusterConfiguratorViewportViewModel::FDisplayClusterConfiguratorViewportViewModel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.h, строка 19 · prototype

```
FDisplayClusterConfiguratorViewportViewModel::FDisplayClusterConfiguratorViewportViewModel(UDisplayClusterConfigurationViewport * Viewport)
```

[Разбор связанной реализации](symbols-0805.md#sym-804225)

Комментарий исходника

```
Creates a new view model for the specified viewport configuration object
```

<a id="sym-804230"></a>

## FDisplayClusterConfiguratorViewportViewModel::SetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.h, строка 22 · prototype

```
void FDisplayClusterConfiguratorViewportViewModel::SetCamera(const FString & NewCamera)
```

[Разбор связанной реализации](symbols-0805.md#sym-804226)

Комментарий исходника

```
Sets the camera property of the viewport, propagating the change through property handles and marking the viewport's package as dirty
```

<a id="sym-804231"></a>

## FDisplayClusterConfiguratorViewportViewModel::SetRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.h, строка 25 · prototype

```
void FDisplayClusterConfiguratorViewportViewModel::SetRegion(const FDisplayClusterConfigurationRectangle & NewRegion)
```

[Разбор связанной реализации](symbols-0805.md#sym-804227)

Комментарий исходника

```
Sets the region of the viewport,  propagating the change through property handles and marking the viewport's package as dirty
```

<a id="sym-804232"></a>

## FDisplayClusterConfiguratorViewportViewModel::SetRemap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.h, строка 28 · prototype

```
void FDisplayClusterConfiguratorViewportViewModel::SetRemap(const FDisplayClusterConfigurationViewport_RemapData & NewRemap)
```

[Разбор связанной реализации](symbols-0805.md#sym-804228)

Комментарий исходника

```
Sets the base remap configuration of the viewport,  propagating the change through property handles and marking the viewport's package as dirty
```

<a id="sym-804233"></a>

## FDisplayClusterConfiguratorViewportViewModel::PROPERTY_HANDLE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.h, строка 34 · prototype

```
FDisplayClusterConfiguratorViewportViewModel::PROPERTY_HANDLE(Camera)
```

[Одноимённые определения макроса](macros.md#macro-1661)

<a id="sym-804234"></a>

## FDisplayClusterConfiguratorViewportViewModel::PROPERTY_HANDLE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.h, строка 35 · prototype

```
FDisplayClusterConfiguratorViewportViewModel::PROPERTY_HANDLE(Region)
```

[Одноимённые определения макроса](macros.md#macro-1661)

<a id="sym-804235"></a>

## FDisplayClusterConfiguratorViewportViewModel::PROPERTY_HANDLE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/ClusterConfiguration/ViewModels/DisplayClusterConfiguratorViewportViewModel.h, строка 36 · prototype

```
FDisplayClusterConfiguratorViewportViewModel::PROPERTY_HANDLE(ViewportRemap)
```

[Одноимённые определения макроса](macros.md#macro-1661)

<a id="sym-804236"></a>

## FDisplayClusterConfiguratorActorAssetTypeActions::GetSupportedClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorAssetTypeActions.cpp, строка 8 · function

```
UClass * FDisplayClusterConfiguratorActorAssetTypeActions::GetSupportedClass() const
```

Возвращает результат ADisplayClusterRootActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает ADisplayClusterRootActor::StaticClass()
```

<a id="sym-804237"></a>

## FDisplayClusterConfiguratorAssetTypeActions_Base::FDisplayClusterConfiguratorAssetTypeActions_Base

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorAssetTypeActions.h, строка 11 · function

```
FDisplayClusterConfiguratorAssetTypeActions_Base::FDisplayClusterConfiguratorAssetTypeActions_Base(uint32 Categories)
```

AST · строки 11–11

```
11 Инициализирует — : MyAssetCategory(Categories)
11 Пустое тело функции.
```

<a id="sym-804238"></a>

## FDisplayClusterConfiguratorAssetTypeActions_Base::GetCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorAssetTypeActions.h, строка 12 · function

```
uint32 FDisplayClusterConfiguratorAssetTypeActions_Base::GetCategories()
```

AST · строки 12–12

```
12 Возвращает MyAssetCategory
```

<a id="sym-804239"></a>

## FDisplayClusterConfiguratorActorAssetTypeActions::FDisplayClusterConfiguratorActorAssetTypeActions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorAssetTypeActions.h, строка 22 · function

```
FDisplayClusterConfiguratorActorAssetTypeActions::FDisplayClusterConfiguratorActorAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

AST · строки 22–22

```
22 Инициализирует — : FDisplayClusterConfiguratorAssetTypeActions_Base(InAssetCategory)
22 Пустое тело функции.
```

<a id="sym-804240"></a>

## FDisplayClusterConfiguratorActorAssetTypeActions::GetName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorAssetTypeActions.h, строка 25 · function

```
FText FDisplayClusterConfiguratorActorAssetTypeActions::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DisplayClusterConfiguratorActorConfig", "nDisplay Config". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DisplayClusterConfiguratorActorConfig", "nDisplay Config")
```

<a id="sym-804241"></a>

## FDisplayClusterConfiguratorActorAssetTypeActions::GetTypeColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorAssetTypeActions.h, строка 26 · function

```
FColor FDisplayClusterConfiguratorActorAssetTypeActions::GetTypeColor() const
```

Возвращает результат FColor с аргументами 0, 188, 212. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FColor(0, 188, 212)
```

<a id="sym-804242"></a>

## FDisplayClusterConfiguratorActorAssetTypeActions::GetSupportedClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorAssetTypeActions.h, строка 27 · prototype

```
UClass * FDisplayClusterConfiguratorActorAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804236)

<a id="sym-804243"></a>

## FDisplayClusterBlueprintEditorSCSEditorUICustomization::GetInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 88 · function

```
TSharedRef<ISCSEditorUICustomization> FDisplayClusterBlueprintEditorSCSEditorUICustomization::GetInstance()
```

AST · строки 88–95

```
90 Если (!Instance)
92   Записывает в Instance значение MakeShareable(new FDisplayClusterBlueprintEditorSCSEditorUICustomization())
94 Возвращает Instance.ToSharedRef()
```

<a id="sym-804244"></a>

## FDisplayClusterBlueprintEditorSCSEditorUICustomization::HideAddComponentButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 97 · function

```
bool FDisplayClusterBlueprintEditorSCSEditorUICustomization::HideAddComponentButton(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-804245"></a>

## FDisplayClusterBlueprintEditorSCSEditorUICustomization::HideBlueprintButtons

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 98 · function

```
bool FDisplayClusterBlueprintEditorSCSEditorUICustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–98

```
98 Возвращает true
```

<a id="sym-804246"></a>

## FDisplayClusterBlueprintEditorSCSEditorUICustomization::GetChildActorVisualizationMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 99 · function

```
EChildActorComponentTreeViewVisualizationMode FDisplayClusterBlueprintEditorSCSEditorUICustomization::GetChildActorVisualizationMode() const
```

AST · строки 99–99

```
99 Возвращает EChildActorComponentTreeViewVisualizationMode::UseDefault
```

<a id="sym-804247"></a>

## FDisplayClusterBlueprintEditorSCSEditorUICustomization::FDisplayClusterBlueprintEditorSCSEditorUICustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 104 · function

```
FDisplayClusterBlueprintEditorSCSEditorUICustomization::FDisplayClusterBlueprintEditorSCSEditorUICustomization()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-804248"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterPanelExtensionFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 110 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::RegisterPanelExtensionFactory()
```

AST · строки 110–123

```
112 Если (UPanelExtensionSubsystem* PanelExtensionSubsystem = GEditor->GetEditorSubsystem<UPanelExtensionSubsystem>())
114   Если (!PanelExtensionSubsystem->IsPanelFactoryRegistered(UE::DisplayClusterConfiguratorBlueprintEditorConstants::SCSEditorExtensionIdentifier))
116     Объявляет — FPanelExtensionFactory SCSEditorExtensionWidget;
117     Записывает в SCSEditorExtensionWidget.CreateExtensionWidget значение FPanelExtensionFactory::FCreateExtensionWidget::CreateStatic(&FDisplayClusterConfiguratorBlueprintEditor::OnExtendAddComponentButton)
118     Записывает в SCSEditorExtensionWidget.Identifier значение UE::DisplayClusterConfiguratorBlueprintEditorConstants::SCSEditorExtensionIdentifier
120     Вызывает PanelExtensionSubsystem->RegisterPanelFactory(TEXT("SCSEditor.NextToAddComponentButton"), SCSEditorExtensionWidget)
```

<a id="sym-804249"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UnregisterPanelExtensionFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 125 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::UnregisterPanelExtensionFactory()
```

AST · строки 125–132

```
127 Если (UPanelExtensionSubsystem* PanelExtensionSubsystem = GEditor->GetEditorSubsystem<UPanelExtensionSubsystem>())
130   Вызывает PanelExtensionSubsystem->UnregisterPanelFactory(UE::DisplayClusterConfiguratorBlueprintEditorConstants::SCSEditorExtensionIdentifier)
```

<a id="sym-804250"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnExtendAddComponentButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 134 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorBlueprintEditor::OnExtendAddComponentButton(FWeakObjectPtr ExtensionContext)
```

AST · строки 134–151

```
136 Если (const USubobjectEditorExtensionContext* SubobjectEditorExtensionContext = Cast<USubobjectEditorExtensionContext>(ExtensionContext.Get()))
138   Если (const TSharedPtr<SSubobjectEditor> SubobjectEditor = SubobjectEditorExtensionContext->GetSubobjectEditor().Pin())
140     Перебор — for (const TWeakPtr<FDisplayClusterConfiguratorBlueprintEditor>& BlueprintEditor : EditorsRegisteredForPanelExtension)
142       Если (BlueprintEditor.IsValid() && BlueprintEditor.Pin()->SubobjectEditor == SubobjectEditor)
144         Возвращает BlueprintEditor.Pin()->CreateAddComponentButton()
150 Возвращает SNullWidget::NullWidget
```

<a id="sym-804251"></a>

## FDisplayClusterConfiguratorBlueprintEditor::FDisplayClusterConfiguratorBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 153 · function

```
FDisplayClusterConfiguratorBlueprintEditor::FDisplayClusterConfiguratorBlueprintEditor()
```

AST · строки 153–158

```
154 Инициализирует — : Super() , SharedModeTools(MakeShared<FEditorModeTools>())
157 Вызывает SharedModeTools->SetSupportsViewportITF(false)
```

<a id="sym-804252"></a>

## FDisplayClusterConfiguratorBlueprintEditor::~FDisplayClusterConfiguratorBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 160 · function

```
FDisplayClusterConfiguratorBlueprintEditor::~FDisplayClusterConfiguratorBlueprintEditor()
```

AST · строки 160–176

```
162 Если (ViewOutputMapping.IsValid())
164   Вызывает ViewOutputMapping->Cleanup()
166   Если (UpdateOutputMappingHandle.IsValid())
168     Вызывает ViewOutputMapping->UnregisterOnOutputMappingBuilt(UpdateOutputMappingHandle)
172 Вызывает ShutdownDCSCSEditors()
174 Вызывает FBlueprintEditorUtils::OnRenameVariableReferencesEvent.Remove(RenameVariableHandle)
175 Вызывает FSlateApplication::Get().OnFocusChanging().Remove(FocusChangedHandle)
```

<a id="sym-804253"></a>

## FDisplayClusterConfiguratorBlueprintEditor::InitDisplayClusterBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 178 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::InitDisplayClusterBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UDisplayClusterBlueprint * Blueprint)
```

AST · строки 178–248

```
181 Записывает в LoadedBlueprint значение Blueprint
182 Вызывает FDisplayClusterConfiguratorVersionUtils::SetToLatestVersion(Blueprint)
184 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Editor = SharedThis(this);
186 Если (!Toolbar.IsValid())
188   Записывает в Toolbar значение MakeShareable(new FBlueprintEditorToolbar(Editor))
191 Если (!ConfiguratorToolbar.IsValid())
193   Записывает в ConfiguratorToolbar значение MakeShareable(new FDisplayClusterConfiguratorToolbar(Editor))
196 Вызывает GetToolkitCommands()->Append(FPlayWorldCommands::GlobalPlayWorldActions.ToSharedRef())
198 Вызывает LoadedBlueprint->OnCompiled().AddSP(this, &FDisplayClusterConfiguratorBlueprintEditor::OnPostCompiled)
200 Вызывает CreateDefaultCommands()
202 Вызывает BindCommands()
204 Вызывает RegisterMenus()
207 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
208 Объявляет — const bool bCreateDefaultToolbar = true;
210 Вызывает InitAssetEditor( Mode, InitToolkitHost, FDisplayClusterEditorModes::DisplayClusterEditorName, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, Blueprint )
221 Объявляет — TSharedRef<FApplicationMode> ConfigurationMode = MakeShared<FDisplayClusterConfiguratorEditorConfigurationMode>(Editor);
222 Вызывает AddApplicationMode(ConfigurationMode->GetModeName(), ConfigurationMode)
225 Вызывает EditorsRegisteredForPanelExtension.Add(StaticCastWeakPtr<FDisplayClusterConfiguratorBlueprintEditor>(AsWeak()))
227 Объявляет — const TArray<UBlueprint*> Blueprints{ Blueprint };
228 Вызывает CommonInitialization(Blueprints, false)
230 Вызывает SetSubobjectEditorUICustomization(FDisplayClusterBlueprintEditorSCSEditorUICustomization::GetInstance())
232 Вызывает CreateSCSEditorWrapper()
234 Вызывает ExtendMenu()
235 Вызывает ExtendToolbar()
237 Вызывает RegenerateMenusAndToolbars()
239 Вызывает CreateWidgets()
242 Вызывает SetCurrentMode(ConfigurationMode->GetModeName())
244 Вызывает PostLayoutBlueprintEditorInitialization()
246 Записывает в RenameVariableHandle значение FBlueprintEditorUtils::OnRenameVariableReferencesEvent.AddSP(this, &FDisplayClusterConfiguratorBlueprintEditor::OnRenameVariable)
247 Записывает в FocusChangedHandle значение FSlateApplication::Get().OnFocusChanging().AddSP(this, &FDisplayClusterConfiguratorBlueprintEditor::OnFocusChanged)
```

<a id="sym-804254"></a>

## FDisplayClusterConfiguratorBlueprintEditor::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 250 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::PostUndo(bool bSuccess)
```

AST · строки 250–266

```
252 Вызывает FBlueprintEditor::PostUndo(bSuccess)
254 Если (UBlueprint* Blueprint = GetBlueprintObj())
257   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
262 Если (ADisplayClusterRootActor* Actor = Cast<ADisplayClusterRootActor>(GetPreviewActor()))
264   Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Broadcast(Actor->GetClass())
```

<a id="sym-804255"></a>

## FDisplayClusterConfiguratorBlueprintEditor::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 268 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::PostRedo(bool bSuccess)
```

AST · строки 268–284

```
270 Вызывает FBlueprintEditor::PostRedo(bSuccess)
272 Если (UBlueprint* Blueprint = GetBlueprintObj())
275   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
280 Если (ADisplayClusterRootActor* Actor = Cast<ADisplayClusterRootActor>(GetPreviewActor()))
282   Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Broadcast(Actor->GetClass())
```

<a id="sym-804256"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RefreshEditors

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 286 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::RefreshEditors(ERefreshBlueprintEditorReason::Type Reason)
```

AST · строки 286–304

```
288 Вызывает FBlueprintEditor::RefreshEditors(Reason)
290 Если (ViewportTabContent.IsValid())
292   Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> RefreshFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { if (Entity.IsValid()) { TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> Viewport = StaticCastSharedRef<SDisplayClusterConfiguratorSCSEditorViewport>(Entity->AsWidget()); Viewport->RequestRefresh(); } };
302   Вызывает ViewportTabContent->PerformActionOnViewports(RefreshFunc)
```

<a id="sym-804257"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RefreshEditors::__anon72a0ca380102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 294 · function

```
FDisplayClusterConfiguratorBlueprintEditor::RefreshEditors::__anon72a0ca380102(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 294–300

```
293 Захват лямбды — [this]
295 Если (Entity.IsValid())
297   Объявляет — TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> Viewport = StaticCastSharedRef<SDisplayClusterConfiguratorSCSEditorViewport>(Entity->AsWidget());
298   Вызывает Viewport->RequestRefresh()
```

<a id="sym-804258"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetEditorData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 306 · function

```
UDisplayClusterConfigurationData * FDisplayClusterConfiguratorBlueprintEditor::GetEditorData() const
```

AST · строки 306–314

```
308 Если (!LoadedBlueprint.IsValid() || !LoadedBlueprint->GeneratedClass)
310   Возвращает nullptr
313 Возвращает LoadedBlueprint->GetOrLoadConfig()
```

<a id="sym-804259"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterOnConfigReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 316 · function

```
FDelegateHandle FDisplayClusterConfiguratorBlueprintEditor::RegisterOnConfigReloaded(const FOnConfigReloadedDelegate & Delegate)
```

Возвращает результат OnConfigReloaded.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает OnConfigReloaded.Add(Delegate)
```

<a id="sym-804260"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnConfigReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 321 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnConfigReloaded(FDelegateHandle DelegateHandle)
```

Передаёт управление OnConfigReloaded.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает OnConfigReloaded.Remove(DelegateHandle)
```

<a id="sym-804261"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterOnObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 326 · function

```
FDelegateHandle FDisplayClusterConfiguratorBlueprintEditor::RegisterOnObjectSelected(const FOnObjectSelectedDelegate & Delegate)
```

Возвращает результат OnObjectSelected.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает OnObjectSelected.Add(Delegate)
```

<a id="sym-804262"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 331 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnObjectSelected(FDelegateHandle DelegateHandle)
```

Передаёт управление OnObjectSelected.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает OnObjectSelected.Remove(DelegateHandle)
```

<a id="sym-804263"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterOnInvalidateViews

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 336 · function

```
FDelegateHandle FDisplayClusterConfiguratorBlueprintEditor::RegisterOnInvalidateViews(const FOnInvalidateViewsDelegate & Delegate)
```

Возвращает результат OnInvalidateViews.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает OnInvalidateViews.Add(Delegate)
```

<a id="sym-804264"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnInvalidateViews

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 341 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnInvalidateViews(FDelegateHandle DelegateHandle)
```

Передаёт управление OnInvalidateViews.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает OnInvalidateViews.Remove(DelegateHandle)
```

<a id="sym-804265"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterOnClusterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 347 · function

```
FDelegateHandle FDisplayClusterConfiguratorBlueprintEditor::RegisterOnClusterChanged(const FOnClusterChangedDelegate & Delegate)
```

Возвращает результат OnClusterChanged.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает OnClusterChanged.Add(Delegate)
```

<a id="sym-804266"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnClusterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 352 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnClusterChanged(FDelegateHandle DelegateHandle)
```

Передаёт управление OnClusterChanged.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает OnClusterChanged.Remove(DelegateHandle)
```

<a id="sym-804267"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetSelectedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 357 · function

```
TArray<UObject * > FDisplayClusterConfiguratorBlueprintEditor::GetSelectedObjects() const
```

AST · строки 357–371

```
359 Объявляет — TArray<UObject*> OutSelectedObjects;
360 Вызывает OutSelectedObjects.Reserve(SelectedObjects.Num())
362 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
364   Если (SelectedObject.IsValid())
366     Вызывает OutSelectedObjects.Add(SelectedObject.Get())
370 Возвращает OutSelectedObjects
```

<a id="sym-804268"></a>

## FDisplayClusterConfiguratorBlueprintEditor::IsObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 373 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::IsObjectSelected(UObject * Obj) const
```

Возвращает результат SelectedObjects.Contains с аргументами Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает SelectedObjects.Contains(Obj)
```

<a id="sym-804269"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SelectObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 378 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::SelectObjects(TArray<UObject * > & InSelectedObjects,bool bFullRefresh)
```

AST · строки 378–412

```
380 Вызывает SelectedObjects.Empty()
381 Перебор — for (UObject* SelectedObject : InSelectedObjects)
383   Вызывает SelectedObjects.Add(TWeakObjectPtr<UObject>(SelectedObject))
388 Если (CurrentSelectionSource == ESelectionSource::Internal)
392   Если (ViewCluster.IsValid())
394     Вызывает ViewCluster->ClearSelection()
397 Иначе
399   Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditorTreeView = GetSubobjectEditor();
400   Если (SubobjectEditorTreeView.IsValid())
402     Объявляет — const FSelectionScope SelectionScope(this, ESelectionSource::Ancillary);
403     Вызывает SubobjectEditorTreeView->ClearSelection()
406   Объявляет — SKismetInspector::FShowDetailsOptions Options;
407   Записывает в Options.bForceRefresh значение bFullRefresh
408   Вызывает Inspector->ShowDetailsForObjects(InSelectedObjects, Options)
411 Вызывает OnObjectSelected.Broadcast()
```

<a id="sym-804270"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SelectAncillaryComponents

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 414 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::SelectAncillaryComponents(const TArray<FString> & ComponentNames)
```

AST · строки 414–436

```
416 Объявляет — const FSelectionScope SelectionScope(this, ESelectionSource::Ancillary);
417 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetPreviewActor()))
419   Объявляет — TArray<UActorComponent*> ComponentsToSelect;
420   Перебор — for (const FString& ComponentName : ComponentNames)
422     Объявляет — TArray<UActorComponent*> RootActorComponents;
423     Вызывает RootActor->GetComponents(RootActorComponents)
425     Объявляет — UActorComponent** FoundComponentPtr = RootActorComponents.FindByPredicate([&ComponentName](UActorComponent* Component) { return Component->GetName() == ComponentName; });
430     Если (FoundComponentPtr)
432       Вызывает FindAndSelectSubobjectEditorTreeNode(*FoundComponentPtr, true)
```

<a id="sym-804271"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SelectAncillaryComponents::__anon72a0ca380202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 426 · function

```
FDisplayClusterConfiguratorBlueprintEditor::SelectAncillaryComponents::__anon72a0ca380202(UActorComponent* Component)
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [&ComponentName]
427 Возвращает Component->GetName() == ComponentName
```

<a id="sym-804272"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SelectAncillaryViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 438 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::SelectAncillaryViewports(const TArray<FString> & ComponentNames)
```

AST · строки 438–493

```
441 Объявляет — UDisplayClusterConfigurationData* Config = GetConfig();
442 Если (Config && Config->Cluster)
444   Объявляет — TArray<UObject*> ViewportsToSelect;
445   Перебор — for (TPair<FString, UDisplayClusterConfigurationClusterNode*> ClusterNodePair : Config->Cluster->Nodes)
448     Если (ClusterNodePair.Key.IsEmpty() || !ClusterNodePair.Value)
450       Переходит к следующей итерации — continue;
453     Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = ClusterNodePair.Value;
454     Перебор — for (TPair<FString, UDisplayClusterConfigurationViewport*> ViewportPair : ClusterNode->Viewports)
457       Если (ViewportPair.Key.IsEmpty() || !ViewportPair.Value)
459         Переходит к следующей итерации — continue;
462       Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportPair.Value;
464       Объявляет — FString ComponentName;
465       Если (Viewport->ProjectionPolicy.Type.Equals(DisplayClusterProjectionStrings::projection::Mesh, ESearchCase::IgnoreCase) && Viewport->ProjectionPolicy.Parameters.Contains(DisplayClusterProjectionStrings::cfg::mesh::Component))
468         Записывает в ComponentName значение Viewport->ProjectionPolicy.Parameters[DisplayClusterProjectionStrings::cfg::mesh::Component]
470       Иначе
470         Если (Viewport->ProjectionPolicy.Type.Equals(DisplayClusterProjectionStrings::projection::Camera, ESearchCase::IgnoreCase) && Viewport->ProjectionPolicy.Parameters.Contains(DisplayClusterProjectionStrings::cfg::camera::Component))
473           Записывает в ComponentName значение Viewport->ProjectionPolicy.Parameters[DisplayClusterProjectionStrings::cfg::camera::Component]
476       Если (ComponentNames.Contains(ComponentName))
478         Вызывает ViewportsToSelect.Add(Viewport)
483   Если (ViewCluster.IsValid())
485     Вызывает ViewCluster->FindAndSelectObjects(ViewportsToSelect)
488   Если (ViewOutputMapping.IsValid())
490     Вызывает ViewOutputMapping->FindAndSelectObjects(ViewportsToSelect)
```

<a id="sym-804273"></a>

## FDisplayClusterConfiguratorBlueprintEditor::InvalidateViews

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 495 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::InvalidateViews()
```

Передаёт управление OnInvalidateViews.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 495–498

```
497 Вызывает OnInvalidateViews.Broadcast()
```

<a id="sym-804274"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ClusterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 500 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::ClusterChanged(bool bStructureChange)
```

AST · строки 500–514

```
502 Если (LoadedBlueprint.IsValid())
504   Объявляет — const FSelectionScope SelectionScope(this, ESelectionSource::Refresh);
505   Вызывает FDisplayClusterConfiguratorUtils::MarkDisplayClusterBlueprintAsModified(LoadedBlueprint.Get(), bStructureChange)
508 Если (ADisplayClusterRootActor* Actor = Cast<ADisplayClusterRootActor>(GetPreviewActor()))
510   Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Broadcast(Actor->GetClass())
513 Вызывает OnClusterChanged.Broadcast()
```

<a id="sym-804275"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ClearViewportSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 516 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::ClearViewportSelection()
```

Передаёт управление OnClearViewportSelection.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает OnClearViewportSelection.Broadcast()
```

<a id="sym-804276"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 521 · function

```
UDisplayClusterConfigurationData * FDisplayClusterConfiguratorBlueprintEditor::GetConfig() const
```

AST · строки 521–531

```
525 Если (UDisplayClusterConfigurationData* Data = GetEditorData())
527   Возвращает Data
530 Возвращает nullptr
```

<a id="sym-804277"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetDefaultRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 533 · function

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorBlueprintEditor::GetDefaultRootActor() const
```

AST · строки 533–544

```
535 Если (UBlueprint* Blueprint = GetBlueprintObj())
537   Если (Blueprint->GeneratedClass)
539     Возвращает Cast<ADisplayClusterRootActor>(Blueprint->GeneratedClass->GetDefaultObject(false))
543 Возвращает nullptr
```

<a id="sym-804278"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetViewOutputMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 546 · function

```
TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> FDisplayClusterConfiguratorBlueprintEditor::GetViewOutputMapping() const
```

Возвращает результат ViewOutputMapping.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–549

```
548 Возвращает ViewOutputMapping.ToSharedRef()
```

<a id="sym-804279"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetViewCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 551 · function

```
TSharedRef<IDisplayClusterConfiguratorViewTree> FDisplayClusterConfiguratorBlueprintEditor::GetViewCluster() const
```

Возвращает результат ViewCluster.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает ViewCluster.ToSharedRef()
```

<a id="sym-804280"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetModeTools

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 556 · function

```
TSharedRef<FEditorModeTools> FDisplayClusterConfiguratorBlueprintEditor::GetModeTools() const
```

AST · строки 556–559

```
558 Возвращает SharedModeTools
```

<a id="sym-804281"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SyncViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 561 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::SyncViewports()
```

AST · строки 561–574

```
563 Если (ViewportTabContent.IsValid())
565   Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ViewportFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { const TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> Viewport = StaticCastSharedRef<SDisplayClusterConfiguratorSCSEditorViewport>(Entity->AsWidget()); Viewport->GetDisplayClusterViewportClient()->SyncEditorSettings(); };
572   Вызывает ViewportTabContent->PerformActionOnViewports(ViewportFunc)
```

<a id="sym-804282"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SyncViewports::__anon72a0ca380302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 567 · function

```
FDisplayClusterConfiguratorBlueprintEditor::SyncViewports::__anon72a0ca380302(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 567–570

```
566 Захват лямбды — [this]
568 Объявляет — const TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> Viewport = StaticCastSharedRef<SDisplayClusterConfiguratorSCSEditorViewport>(Entity->AsWidget());
569 Вызывает Viewport->GetDisplayClusterViewportClient()->SyncEditorSettings()
```

<a id="sym-804283"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RefreshDisplayClusterPreviewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 576 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::RefreshDisplayClusterPreviewActor()
```

AST · строки 576–590

```
578 Объявляет — AActor* OldPreviewActor = GetPreviewActor();
579 Объявляет — const bool bCreatePreviewActor = OldPreviewActor == nullptr;
581 Вызывает UpdatePreviewActor(GetBlueprintObj(), bCreatePreviewActor)
583 Объявляет — AActor* NewPreviewActor = GetPreviewActor();
587 Вызывает UpdateXformGizmos()
589 Записывает в CurrentPreviewActor значение NewPreviewActor
```

<a id="sym-804284"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RestoreLastEditedState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 592 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::RestoreLastEditedState()
```

AST · строки 592–612

```
594 Вызывает check(IsEditingSingleBlueprint())
596 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
597 Перебор — for (const FEditedDocumentInfo& Document : Blueprint->LastEditedDocuments)
599   Если (UObject* Obj = Document.EditedObjectPath.ResolveObject())
601     Объявляет — TSharedPtr<SDockTab> TabWithGraph = OpenDocument(Obj, FDocumentTracker::RestorePreviousDocument);
607 Если (TabManager->HasTabSpawner(FDisplayClusterConfiguratorBlueprintModeBase::TabID_Viewport) && TabManager->FindExistingLiveTab(FDisplayClusterConfiguratorBlueprintModeBase::TabID_Viewport))
610   Вызывает TabManager->TryInvokeTab(FDisplayClusterConfiguratorBlueprintModeBase::TabID_Viewport)
```

<a id="sym-804285"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UpdateXformGizmos

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 614 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::UpdateXformGizmos()
```

AST · строки 614–631

```
616 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetPreviewActor()))
618   Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
621   Объявляет — TInlineComponentArray<UDisplayClusterXformComponent*> Xforms;
622   Вызывает RootActor->GetComponents(Xforms)
625   Перебор — for (UDisplayClusterXformComponent* Xform : Xforms)
627     Вызывает Xform->SetVisualizationScale(Settings->VisXformScale)
628     Вызывает Xform->SetVisualizationEnabled(Settings->bShowVisXforms)
```

<a id="sym-804286"></a>

## FDisplayClusterConfiguratorBlueprintEditor::LoadWithOpenFileDialog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 633 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::LoadWithOpenFileDialog()
```

AST · строки 633–678

```
635 Объявляет — const FString NDisplayFileDescription = LOCTEXT("NDisplayFileDescription", "nDisplay Config").ToString();
636 Объявляет — const FString NDisplayFileExtension = TEXT("*.ndisplay");
637 Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (%s)|%s"), *NDisplayFileDescription, *NDisplayFileExtension, *NDisplayFileExtension);
640 Объявляет — TArray<FString> OpenFilenames;
641 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
642 Объявляет — bool bFileSelected = false;
643 Объявляет — int32 FilterIndex = -1;
646 Если (DesktopPlatform)
648   Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
650   Записывает в bFileSelected значение DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("ImportDialogTitle", "Import").ToString(), FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT), TEXT(""), FileTypes, EFileDialogFlags::None, OpenFilenames, FilterIndex )
663 Если (bFileSelected)
665   Если (OpenFilenames.Num() > 0)
667     Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_IMPORT, OpenFilenames[0])
671     Объявляет — const FString RelativeFilePath = DisplayClusterHelpers::filesystem::GetRelativePathForConfigResource(FPaths::ConvertRelativePathToFull(OpenFilenames[0]));
673     Возвращает LoadFromFile(RelativeFilePath)
677 Возвращает false
```

<a id="sym-804287"></a>

## FDisplayClusterConfiguratorBlueprintEditor::LoadFromFile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 680 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::LoadFromFile(const FString & FilePath)
```

AST · строки 680–708

```
682 Вызывает check(LoadedBlueprint.IsValid())
683 Если (ADisplayClusterRootActor* NewRootActor = FDisplayClusterConfiguratorUtils::GenerateRootActorFromConfigFile(FilePath))
685   Объявляет — UDisplayClusterBlueprint* const LoadedBlueprintPtr = LoadedBlueprint.Get();
686   Если (!IsValid(LoadedBlueprintPtr))
688     Возвращает false
691   Вызывает LoadedBlueprintPtr->SetConfigData(NewRootActor->GetConfigData(), true)
692   Объявляет — UDisplayClusterConfigurationData* ConfigData = LoadedBlueprintPtr->GetConfig();
693   Вызывает check(ConfigData)
694   Записывает в ConfigData->ImportedPath значение FilePath
696   Вызывает FDisplayClusterConfiguratorUtils::AddRootActorComponentsToBlueprint(LoadedBlueprintPtr, NewRootActor, false)
697   Вызывает ClusterChanged()
698   Вызывает FKismetEditorUtilities::CompileBlueprint(LoadedBlueprintPtr)
699   Вызывает UpdatePreviewActor(LoadedBlueprintPtr, true)
700   Вызывает UpdateSubobjectPreview(true)
701   Вызывает SubobjectEditor->UpdateTree()
702   Вызывает LoadedBlueprintPtr->MarkPackageDirty()
704   Возвращает true
707 Возвращает false
```

<a id="sym-804288"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ExportConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 710 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::ExportConfig()
```

AST · строки 710–730

```
712 Объявляет — UDisplayClusterConfigurationData* EditingObject = GetEditorData();
713 Вызывает check(EditingObject)
714 Если (EditingObject->PathToConfig.IsEmpty())
716   Возвращает false
719 Объявляет — const bool bResult = SaveToFile(EditingObject->PathToConfig);
721 Если (bResult)
724   Объявляет — UDisplayClusterConfigurationData* EditorData = GetEditorData();
725   Вызывает check(EditorData != nullptr)
726   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Log, "Successfully exported config with the path: %ls", *EditorData->PathToConfig)
729 Возвращает bResult
```

<a id="sym-804289"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CanExportConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 732 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::CanExportConfig() const
```

AST · строки 732–736

```
734 Объявляет — UDisplayClusterConfigurationData* EditingObject = GetEditorData();
735 Возвращает FDisplayClusterConfiguratorUtils::IsPrimaryNodeInConfig(EditingObject)
```

<a id="sym-804290"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SaveToFile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 738 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::SaveToFile(const FString & InFilePath)
```

AST · строки 738–757

```
740 Объявляет — UDisplayClusterConfiguratorEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UDisplayClusterConfiguratorEditorSubsystem>();
741 Если (EditorSubsystem && LoadedBlueprint.IsValid())
743   Вызывает LoadedBlueprint->PrepareConfigForExport()
745   Если (UDisplayClusterConfigurationData* Data = GetEditorData())
748     Если (EditorSubsystem->SaveConfig(Data, InFilePath))
750       Вызывает LoadedBlueprint->SetConfigPath(Data->PathToConfig)
751       Возвращает true
756 Возвращает false
```

<a id="sym-804291"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SaveWithOpenFileDialog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 759 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::SaveWithOpenFileDialog()
```

AST · строки 759–804

```
761 Объявляет — const FString NDisplayFileDescription = LOCTEXT("NDisplayFileDescription", "nDisplay Config").ToString();
762 Объявляет — const FString NDisplayFileExtension = TEXT("*.ndisplay");
763 Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (%s)|%s"), *NDisplayFileDescription, *NDisplayFileExtension, *NDisplayFileExtension);
765 Объявляет — UDisplayClusterConfigurationData* EditingObject = GetEditorData();
767 Если (EditingObject && LoadedBlueprint.IsValid())
770   Объявляет — TArray<FString> SaveFilenames;
771   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
772   Объявляет — bool bFileSelected = false;
773   Объявляет — int32 FilterIndex = -1;
776   Если (DesktopPlatform)
778     Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
780     Записывает в bFileSelected значение DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, LOCTEXT("ExportDialogTitle", "Export").ToString(), FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_EXPORT), LoadedBlueprint->GetName(), FileTypes, EFileDialogFlags::None, SaveFilenames )
791   Если (bFileSelected && SaveFilenames.Num() > 0)
793     Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_EXPORT, FPaths::GetPath(SaveFilenames[0]))
795     Объявляет — UDisplayClusterConfiguratorEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UDisplayClusterConfiguratorEditorSubsystem>();
796     Если (EditorSubsystem)
798       Возвращает SaveToFile(SaveFilenames[0])
803 Возвращает false
```

<a id="sym-804292"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnRenameVariable

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 806 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::OnRenameVariable(UBlueprint * Blueprint,UClass * VariableClass,const FName & OldVariableName,const FName & NewVariableName)
```

AST · строки 806–878

```
808 Если (Blueprint != LoadedBlueprint)
810   Завершает вызов без значения
816 Объявляет — const UDisplayClusterConfigurationData* Config = GetConfig();
817 Если (Config && Config->Cluster)
819   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& ClusterNodePair : Config->Cluster->Nodes)
822     Если (ClusterNodePair.Key.IsEmpty() || !ClusterNodePair.Value)
824       Переходит к следующей итерации — continue;
827     Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = ClusterNodePair.Value;
828     Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportPair : ClusterNode->Viewports)
831       Если (ViewportPair.Key.IsEmpty() || !ViewportPair.Value)
833         Переходит к следующей итерации — continue;
836       Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportPair.Value;
840       Если (!Viewport->ProjectionPolicy.bIsCustom)
842         Объявляет — TMap<FString, FString> PolicyCopy = Viewport->ProjectionPolicy.Parameters;
844         Объявляет — const TSharedPtr<ISinglePropertyView> ProjectPolicyView = UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView( Viewport, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, ProjectionPolicy));
847         Вызывает check(ProjectPolicyView)
849         Объявляет — const TSharedPtr<IPropertyHandle> ParametersHandle = ProjectPolicyView->GetPropertyHandle()->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationProjection, Parameters));
850         Вызывает check(ParametersHandle)
852         Объявляет — FStructProperty* StructProperty = FindFProperty<FStructProperty>(Viewport->GetClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, ProjectionPolicy));
853         Вызывает check(StructProperty)
854         Объявляет — uint8* MapContainer = StructProperty->ContainerPtrToValuePtr<uint8>(Viewport);
856         Перебор — for (TPair<FString, FString>& PolicyParameters : PolicyCopy)
858           Если (PolicyParameters.Value == OldVariableName.ToString())
860             Вызывает UE::DisplayClusterConfiguratorPropertyUtils::RemoveKeyFromMap(MapContainer, ParametersHandle, PolicyParameters.Key)
861             Вызывает UE::DisplayClusterConfiguratorPropertyUtils::AddKeyValueToMap(MapContainer, ParametersHandle, PolicyParameters.Key, NewVariableName.ToString())
866       Если (Viewport->Camera == OldVariableName.ToString())
868         Вызывает UE::DisplayClusterConfiguratorPropertyUtils::SetPropertyHandleValue(Viewport, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, Camera), NewVariableName.ToString())
871       Если (Viewport->DisplayDeviceName == OldVariableName.ToString())
873         Вызывает UE::DisplayClusterConfiguratorPropertyUtils::SetPropertyHandleValue(Viewport, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, DisplayDeviceName), NewVariableName.ToString())
```

<a id="sym-804293"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnFocusChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 880 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::OnFocusChanged(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldFocusedWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewFocusedWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

AST · строки 880–943

```
882 Если (NewFocusedWidget.IsValid())
887   Если (NewFocusedWidgetPath.ContainsWidget(SubobjectEditor.Get()))
889     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = SubobjectEditor->GetSelectedNodes();
890     Если (Inspector.IsValid())
893       Объявляет — FText InspectorTitle = FText::GetEmpty();
894       Объявляет — TArray<UObject*> InspectorObjects;
895       Объявляет — bool bShowComponents = true;
896       Вызывает InspectorObjects.Empty(SelectedNodes.Num())
897       Перебор — for (FSubobjectEditorTreeNodePtrType NodePtr : SelectedNodes)
899         Если (NodePtr.IsValid())
901           Объявляет — FSubobjectData* Data = NodePtr->GetDataSource();
902           Если (Data->IsActor())
904             Если (const AActor* DefaultActor = Data->GetObjectForBlueprint<AActor>(GetBlueprintObj()))
906               Вызывает InspectorObjects.Add(const_cast<AActor*>(DefaultActor))
908               Объявляет — FString Title;
909               Вызывает DefaultActor->GetName(Title)
910               Записывает в InspectorTitle значение FText::FromString(Title)
911               Записывает в bShowComponents значение false
913               Вызывает TryInvokingDetailsTab()
916           Иначе
918             Объявляет — const UActorComponent* EditableComponent = Data->GetObjectForBlueprint<UActorComponent>(GetBlueprintObj());
919             Если (EditableComponent)
921               Записывает в InspectorTitle значение FText::FromString(NodePtr->GetDisplayString())
922               Вызывает InspectorObjects.Add(const_cast<UActorComponent*>(EditableComponent))
929       Объявляет — SKismetInspector::FShowDetailsOptions Options(InspectorTitle, true);
930       Записывает в Options.bShowComponents значение bShowComponents
931       Вызывает Inspector->ShowDetailsForObjects(InspectorObjects, Options)
934   Иначе
934     Если (NewFocusedWidgetPath.ContainsWidget(&ViewCluster->GetWidget().Get()))
936       Объявляет — TArray<UObject*> SelectedClusterObjects;
937       Вызывает ViewCluster->GetSelectedObjects(SelectedClusterObjects)
939       Объявляет — SKismetInspector::FShowDetailsOptions Options;
940       Вызывает Inspector->ShowDetailsForObjects(SelectedClusterObjects, Options)
```

<a id="sym-804294"></a>

## FDisplayClusterConfiguratorBlueprintEditor::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 945 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::BindCommands()
```

AST · строки 945–962

```
947 Объявляет — const FDisplayClusterConfiguratorCommands& Commands = IDisplayClusterConfigurator::Get().GetCommands();
949 Вызывает ToolkitCommands->MapAction(Commands.Import, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorBlueprintEditor::ImportConfig_Clicked))
950 Вызывает ToolkitCommands->MapAction(Commands.Export, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorBlueprintEditor::ExportToFile_Clicked), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorBlueprintEditor::CanExportConfig))
952 Вызывает ToolkitCommands->MapAction(Commands.EditConfig, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorBlueprintEditor::EditConfig_Clicked))
954 Вызывает ToolkitCommands->MapAction( Commands.ExportConfigOnSave, FExecuteAction::CreateSP(this, & FDisplayClusterConfiguratorBlueprintEditor::ToggleExportOnSaveSetting), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDisplayClusterConfiguratorBlueprintEditor::IsExportOnSaveSet) )
961 Вызывает ToolkitCommands->MapAction(Commands.ImportMPCDI, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorBlueprintEditor::ImportMPCDI_Clicked))
```

<a id="sym-804295"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateWidgets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 964 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::CreateWidgets()
```

AST · строки 964–983

```
966 Объявляет — TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> ThisRef(SharedThis(this));
968 Записывает в ViewOutputMapping значение MakeShared<FDisplayClusterConfiguratorViewOutputMapping>(ThisRef)
969 Записывает в ViewCluster значение MakeShared<FDisplayClusterConfiguratorViewCluster>(ThisRef)
971 Вызывает ViewOutputMapping->CreateWidget()
972 Вызывает ViewCluster->CreateWidget()
976 Объявляет — bool bReadOnly = false;
978 Вызывает ViewOutputMapping->SetEnabled(!bReadOnly)
979 Вызывает ViewCluster->SetEnabled(!bReadOnly)
982 Вызывает OnConfigReloaded.Broadcast()
```

<a id="sym-804296"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ExtendMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 985 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::ExtendMenu()
```

AST · строки 985–1000

```
987 Если (MenuExtender.IsValid())
989   Вызывает RemoveMenuExtender(MenuExtender)
990   Вызывает MenuExtender.Reset()
993 Записывает в MenuExtender значение MakeShareable(new FExtender)
994 Вызывает AddMenuExtender(MenuExtender)
997 Объявляет — IDisplayClusterConfigurator& DisplayClusterEditorModule = FModuleManager::LoadModuleChecked<IDisplayClusterConfigurator>("DisplayClusterConfigurator");
998 Вызывает AddMenuExtender(DisplayClusterEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-804297"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ExtendToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1002 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::ExtendToolbar()
```

AST · строки 1002–1016

```
1005 Если (ToolbarExtender.IsValid())
1007   Вызывает RemoveToolbarExtender(ToolbarExtender)
1008   Вызывает ToolbarExtender.Reset()
1011 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
1012 Вызывает AddToolbarExtender(ToolbarExtender)
1014 Объявляет — IDisplayClusterConfigurator& DisplayClusterEditorModule = FModuleManager::LoadModuleChecked<IDisplayClusterConfigurator>("DisplayClusterConfigurator");
1015 Вызывает AddToolbarExtender(DisplayClusterEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-804298"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnPostCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1018 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::OnPostCompiled(UBlueprint * InBlueprint)
```

AST · строки 1018–1055

```
1020 Объявляет — TArray<TWeakObjectPtr<UObject>> PrevSelectedObjects = SelectedObjects;
1021 Вызывает OnConfigReloaded.Broadcast()
1023 Объявляет — UDisplayClusterConfigurationData* CurrentConfigData = GetConfig();
1024 Вызывает check(CurrentConfigData)
1026 Объявляет — TArray<UObject*> NewObjects;
1027 Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjects)
1029   Если (!Object.IsValid())
1031     Переходит к следующей итерации — continue;
1034   Если (Object->GetPackage() != GetTransientPackage())
1037     Вызывает NewObjects.Add(Object.Get())
1038     Переходит к следующей итерации — continue;
1042   Если (UDisplayClusterConfigurationData* OuterStop = Object->GetTypedOuter<UDisplayClusterConfigurationData>())
1045     Объявляет — FString FullPathName = Object->GetPathName(OuterStop);
1046     Если (UObject* ReInstancedObject = StaticFindObject(Object->GetClass(), CurrentConfigData, *FullPathName))
1049       Вызывает NewObjects.Add(ReInstancedObject)
1054 Вызывает SelectObjects(NewObjects)
```

<a id="sym-804299"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterTabSpawners

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1057 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление FBlueprintEditor::RegisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 1057–1060

```
1059 Вызывает FBlueprintEditor::RegisterTabSpawners(InTabManager)
```

<a id="sym-804300"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SaveAsset_Execute

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1062 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::SaveAsset_Execute()
```

AST · строки 1062–1070

```
1064 Если (CanExportConfig() && IsExportOnSaveSet())
1066   Вызывает ExportConfig()
1069 Вызывает FBlueprintEditor::SaveAsset_Execute()
```

<a id="sym-804301"></a>

## FDisplayClusterConfiguratorBlueprintEditor::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1072 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::Tick(float DeltaTime)
```

AST · строки 1072–1083

```
1074 Объявляет — AActor* PreviewActor = GetPreviewActor();
1075 Если (CurrentPreviewActor != PreviewActor || CurrentPreviewActor.IsStale() || PreviewActor == nullptr)
1079   Вызывает RefreshDisplayClusterPreviewActor()
1082 Вызывает FBlueprintEditor::Tick(DeltaTime)
```

<a id="sym-804302"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ImportConfig_Clicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1085 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::ImportConfig_Clicked()
```

AST · строки 1085–1096

```
1087 Если (LoadWithOpenFileDialog())
1089   Вызывает OnConfigReloaded.Broadcast()
1092   Объявляет — UDisplayClusterConfigurationData* EditorData = GetEditorData();
1093   Вызывает check(EditorData != nullptr)
1094   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Log, "Successfully imported config with the path: %ls", *EditorData->PathToConfig)
```

<a id="sym-804303"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ExportToFile_Clicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1098 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::ExportToFile_Clicked()
```

AST · строки 1098–1107

```
1100 Если (SaveWithOpenFileDialog())
1103   Объявляет — UDisplayClusterConfigurationData* EditorData = GetEditorData();
1104   Вызывает check(EditorData != nullptr)
1105   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Log, "Successfully exported config with the path: %ls", *EditorData->PathToConfig)
```

<a id="sym-804304"></a>

## FDisplayClusterConfiguratorBlueprintEditor::EditConfig_Clicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1109 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::EditConfig_Clicked()
```

AST · строки 1109–1113

```
1111 Объявляет — UDisplayClusterConfigurationData* EditorData = GetEditorData();
1112 Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*EditorData->PathToConfig, nullptr, ELaunchVerb::Edit)
```

<a id="sym-804305"></a>

## FDisplayClusterConfiguratorBlueprintEditor::IsExportOnSaveSet

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1115 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::IsExportOnSaveSet() const
```

AST · строки 1115–1119

```
1117 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
1118 Возвращает Settings->bExportOnSave
```

<a id="sym-804306"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ToggleExportOnSaveSetting

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1121 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::ToggleExportOnSaveSetting()
```

AST · строки 1121–1126

```
1123 Объявляет — UDisplayClusterConfiguratorEditorSettings* Settings = GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>();
1124 Записывает в Settings->bExportOnSave значение !Settings->bExportOnSave
1125 Вызывает Settings->SaveConfig()
```

<a id="sym-804307"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ImportMPCDI_Clicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1128 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::ImportMPCDI_Clicked()
```

AST · строки 1128–1185

```
1130 Объявляет — const FString MPCDIFileDescription = LOCTEXT("MPCDIFileDescription", "MPCDI file").ToString();
1131 Объявляет — const FString MPCDIFileExtension = TEXT("*.mpcdi");
1132 Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (%s)|%s"), *MPCDIFileDescription, *MPCDIFileExtension, *MPCDIFileExtension);
1134 Объявляет — TArray<FString> OpenFileNames;
1135 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1136 Объявляет — bool bFileSelected = false;
1137 Объявляет — int32 FilterIndex = -1;
1140 Если (DesktopPlatform)
1142   Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
1144   Записывает в bFileSelected значение DesktopPlatform->OpenFileDialog( ParentWindowHandle, LOCTEXT("ImportMPCDIDialogTitle", "Import MPCDI").ToString(), FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT), TEXT(""), FileTypes, EFileDialogFlags::None, OpenFileNames, FilterIndex )
1157 Если (bFileSelected)
1159   Если (OpenFileNames.Num() > 0)
1161     Объявляет — const FString& FileName = OpenFileNames[0];
1162     Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_IMPORT, FileName)
1166     Объявляет — const FString RelativeFilePath = DisplayClusterHelpers::filesystem::GetRelativePathForConfigResource(FPaths::ConvertRelativePathToFull(FileName));
1168     Объявляет — UDisplayClusterBlueprint* Blueprint = LoadedBlueprint.Get();
1170     Объявляет — FDisplayClusterConfiguratorMPCDIImporterParams ImportParams {};
1171     Если (FDisplayClusterConfiguratorMPCDIImporter::ImportMPCDIIntoBlueprint(RelativeFilePath, Blueprint, ImportParams))
1173       Вызывает GetEditorData()->MarkPackageDirty()
1174       Вызывает ClusterChanged()
1179       Вызывает DestroyPreview()
1180       Вызывает UpdateSubobjectPreview(true)
1181       Вызывает SubobjectEditor->UpdateTree()
```

<a id="sym-804308"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetStatId

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1187 · function

```
TStatId FDisplayClusterConfiguratorBlueprintEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDisplayClusterConfiguratorBlueprintEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1187–1190

```
1189 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDisplayClusterConfiguratorBlueprintEditor, STATGROUP_Tickables)
```

<a id="sym-804309"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnRequestClose

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1192 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

Возвращает результат FBlueprintEditor::OnRequestClose с аргументами InCloseReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1192–1195

```
1194 Возвращает FBlueprintEditor::OnRequestClose(InCloseReason)
```

<a id="sym-804310"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnClose

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1197 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::OnClose()
```

AST · строки 1197–1215

```
1202 Объявляет — UDisplayClusterConfigurationData* Config = GetConfig();
1203 Если (Config && Config->Cluster)
1205   Объявляет — bool bIsDirty = LoadedBlueprint->GetOutermost()->IsDirty();
1206   Объявляет — bool bHostDataRemoved = UE::DisplayClusterConfiguratorClusterUtils::RemoveUnusedHostDisplayData(Config->Cluster);
1210   Если (!bIsDirty && CanSaveAsset() && bHostDataRemoved)
1212     Вызывает SaveAsset_Execute()
```

<a id="sym-804311"></a>

## FDisplayClusterConfiguratorBlueprintEditor::Compile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1217 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::Compile()
```

AST · строки 1217–1221

```
1219 Объявляет — const FSelectionScope SelectionScope(this, ESelectionSource::Refresh);
1220 Вызывает FBlueprintEditor::Compile()
```

<a id="sym-804312"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateDefaultTabContents

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1223 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::CreateDefaultTabContents(const TArray<UBlueprint * > & InBlueprints)
```

AST · строки 1223–1234

```
1225 Вызывает Super::CreateDefaultTabContents(InBlueprints)
1227 Записывает в Inspector значение SNew(SKismetInspector) .HideNameArea(true) .ViewIdentifier(FName("BlueprintInspector")) .Kismet2(SharedThis(this)) .OnFinishedChangingProperties(FOnFinishedChangingProperties::FDelegate::CreateSP(this, &FDisplayClusterConfiguratorBlueprintEditor::OnFinishedChangingProperties)) .ShowSectionSelector(true)
```

<a id="sym-804313"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnFinishedChangingProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1236 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::OnFinishedChangingProperties с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1236–1239

```
1238 Вызывает Super::OnFinishedChangingProperties(PropertyChangedEvent)
```

<a id="sym-804314"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnSelectionUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1241 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::OnSelectionUpdated(const TArray<TSharedPtr<class FSubobjectEditorTreeNode>> & SelectedNodes)
```

AST · строки 1241–1396

```
1243 Если (CurrentSelectionSource == ESelectionSource::Refresh)
1245   Завершает вызов без значения
1248 Если (ViewportTabContent.IsValid())
1250   Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> OnCompSelectionChangeFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> Viewport = StaticCastSharedRef<SDisplayClusterConfiguratorSCSEditorViewport>(Entity->AsWidget()); Viewport->OnComponentSelectionChanged(); };
1257   Вызывает ViewportTabContent->PerformActionOnViewports(OnCompSelectionChangeFunc)
1260 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
1261 Вызывает check(Blueprint != nullptr && Blueprint->SimpleConstructionScript != nullptr)
1264 Если (ADisplayClusterRootActor* EditorActorInstance = Cast<ADisplayClusterRootActor>(Blueprint->SimpleConstructionScript->GetComponentEditorActorInstance()))
1266   Объявляет — auto IsComponentSelected = [SelectedNodes, this](UActorComponent* InComponent) -> bool { for (const TSharedPtr<FSubobjectEditorTreeNode>& TreeNode : SelectedNodes) { const FSubobjectData* NodeData = TreeNode ? TreeNode->GetDataSource() : nullptr; if (NodeData) { const UActorComponent* ActorComponent = NodeData->GetObjectForBlueprint<UActorComponent>(GetBlueprintObj()); if (TreeNode.IsValid() && ActorComponent == InComponent) { return true; } } } return false; };
1285   Перебор — for (UActorComponent* Component : EditorActorInstance->GetComponents())
1287     Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
1289       Если (PrimitiveComponent->GetName().EndsWith(FDisplayClusterConfiguratorUtils::GetImplSuffix()))
1295         Если (UActorComponent* OwningComp = Cast<UActorComponent>(PrimitiveComponent->GetOuter()))
1297           Если (IsComponentSelected(OwningComp))
1299             Вызывает EditorActorInstance->SetIsSelectedInEditor(true)
1300             Вызывает PrimitiveComponent->PushSelectionToProxy()
1301             Вызывает EditorActorInstance->SetIsSelectedInEditor(false)
1303             Переходит к следующей итерации — continue;
1309       Вызывает PrimitiveComponent->PushSelectionToProxy()
1314 Если (Inspector.IsValid() && CurrentSelectionSource != ESelectionSource::Ancillary)
1317   Если (SelectedNodes.Num() > 0)
1319     Вызывает SetUISelectionState(FBlueprintEditor::SelectionState_Components)
1323   Объявляет — FText InspectorTitle = FText::GetEmpty();
1324   Объявляет — TArray<UObject*> InspectorObjects;
1325   Объявляет — TArray<FString> SelectedComponentNames;
1326   Объявляет — bool bShowComponents = true;
1327   Вызывает InspectorObjects.Empty(SelectedNodes.Num())
1328   Перебор — for (FSubobjectEditorTreeNodePtrType NodePtr : SelectedNodes)
1330     Объявляет — const FSubobjectData* NodeData = NodePtr ? NodePtr->GetDataSource() : nullptr;
1331     Если (NodeData)
1333       Если (const AActor* Actor = NodeData->GetObject<AActor>())
1335         Если (const AActor* DefaultActor = NodeData->GetObjectForBlueprint<AActor>(GetBlueprintObj()))
1337           Вызывает InspectorObjects.Add(const_cast<AActor*>(DefaultActor))
1339           Объявляет — FString Title;
1340           Вызывает DefaultActor->GetName(Title)
1341           Записывает в InspectorTitle значение FText::FromString(Title)
1342           Записывает в bShowComponents значение false
1344           Вызывает TryInvokingDetailsTab()
1347       Иначе
1349         Объявляет — const UActorComponent* EditableComponent = NodeData->GetObjectForBlueprint<UActorComponent>(GetBlueprintObj());
1350         Если (EditableComponent)
1352           Записывает в InspectorTitle значение FText::FromString(NodePtr->GetDisplayString())
1353           Вызывает InspectorObjects.Add(const_cast<UActorComponent*>(EditableComponent))
1355           Объявляет — FString ComponentName = EditableComponent->GetName();
1356           Вызывает ComponentName.RemoveFromEnd(UActorComponent::ComponentTemplateNameSuffix)
1357           Вызывает SelectedComponentNames.Add(ComponentName)
1360         Если (ViewportTabContent.IsValid())
1362           Объявляет — TSharedPtr<SEditorViewport> FirstViewport = ViewportTabContent->GetFirstViewport();
1363           Вызывает check(FirstViewport.IsValid())
1364           Объявляет — const TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> DCViewport = StaticCastSharedRef< SDisplayClusterConfiguratorSCSEditorViewport>(FirstViewport->AsShared());
1366           Объявляет — TSharedPtr<SDockTab> OwnerTab = DCViewport->GetOwnerTab();
1367           Если (OwnerTab.IsValid())
1369             Вызывает OwnerTab->FlashTab()
1379   Если (SelectedNodes.Num())
1381     Объявляет — const FSelectionScope SelectionScope(this, ESelectionSource::Internal);
1382     Вызывает SelectObjects(InspectorObjects)
1387   Объявляет — SKismetInspector::FShowDetailsOptions Options(InspectorTitle);
1388   Записывает в Options.bShowComponents значение bShowComponents
1389   Вызывает Inspector->ShowDetailsForObjects(InspectorObjects, Options)
1391   Если (SelectedComponentNames.Num())
1393     Вызывает SelectAncillaryViewports(SelectedComponentNames)
```

<a id="sym-804315"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnSelectionUpdated::__anon72a0ca380402

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1252 · function

```
FDisplayClusterConfiguratorBlueprintEditor::OnSelectionUpdated::__anon72a0ca380402(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 1252–1255

```
1251 Захват лямбды — [this]
1253 Объявляет — TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> Viewport = StaticCastSharedRef<SDisplayClusterConfiguratorSCSEditorViewport>(Entity->AsWidget());
1254 Вызывает Viewport->OnComponentSelectionChanged()
```

<a id="sym-804316"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnSelectionUpdated::__anon72a0ca380502

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1267 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::OnSelectionUpdated::__anon72a0ca380502(UActorComponent* InComponent)
```

Лямбда AST · строки 1267–1282

```
1266 Захват лямбды — [SelectedNodes, this]
1268 Перебор — for (const TSharedPtr<FSubobjectEditorTreeNode>& TreeNode : SelectedNodes)
1270   Объявляет — const FSubobjectData* NodeData = TreeNode ? TreeNode->GetDataSource() : nullptr;
1271   Если (NodeData)
1273     Объявляет — const UActorComponent* ActorComponent = NodeData->GetObjectForBlueprint<UActorComponent>(GetBlueprintObj());
1274     Если (TreeNode.IsValid() && ActorComponent == InComponent)
1276       Возвращает true
1281 Возвращает false
```

<a id="sym-804317"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnComponentDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1398 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::OnComponentDoubleClicked(TSharedPtr<class FSubobjectEditorTreeNode> Node)
```

AST · строки 1398–1432

```
1400 Объявляет — TSharedPtr<SDockTab> OwnerTab = Inspector->GetOwnerTab();
1401 Если (OwnerTab.IsValid())
1403   Вызывает GetTabManager()->TryInvokeTab(FDisplayClusterConfiguratorEditorConfigurationMode::TabID_Viewport)
1405   Объявляет — AActor* PreviewActor = GetPreviewActor();
1406   Если (ViewportTabContent.IsValid() && Node.IsValid() && PreviewActor)
1408     Если (const USceneComponent* ComponentTemplate = Cast<USceneComponent>(Node->GetComponentTemplate()))
1410       Объявляет — const bool bIsCamera = ComponentTemplate->IsA<UDisplayClusterCameraComponent>() || ComponentTemplate->IsA<UCameraComponent>();
1411       Если (bIsCamera)
1413         Если (const FSubobjectData* NodeData = Node->GetDataSource())
1415           Если (const USceneComponent* Component = Cast<USceneComponent>(NodeData->FindComponentInstanceInActor(PreviewActor)))
1417             Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ViewportFunc = [this, Component](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { const TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> Viewport = StaticCastSharedRef<SDisplayClusterConfiguratorSCSEditorViewport>(Entity->AsWidget()); Viewport->GetDisplayClusterViewportClient()->SetCameraToComponent(const_cast<USceneComponent*>(Component)); };
1425             Вызывает ViewportTabContent->PerformActionOnViewports(ViewportFunc)
```

<a id="sym-804318"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnComponentDoubleClicked::__anon72a0ca380602

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1419 · function

```
FDisplayClusterConfiguratorBlueprintEditor::OnComponentDoubleClicked::__anon72a0ca380602(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 1419–1423

```
1418 Захват лямбды — [this, Component]
1420 Объявляет — const TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> Viewport = StaticCastSharedRef<SDisplayClusterConfiguratorSCSEditorViewport>(Entity->AsWidget());
1422 Вызывает Viewport->GetDisplayClusterViewportClient()->SetCameraToComponent(const_cast<USceneComponent*>(Component))
```

<a id="sym-804319"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateDCSCSEditors

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1434 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::CreateDCSCSEditors()
```

AST · строки 1434–1447

```
1436 Вызывает SAssignNew(ViewportTab, SDockTab)
1437 Записывает в ViewportTabContent значение MakeShared<FEditorViewportTabContent>()
1439 Объявляет — const FString LayoutId = "nDisplayViewport";
1441 Вызывает ViewportTabContent->Initialize([this](const FAssetEditorViewportConstructionArgs InArgs) { return SNew(SDisplayClusterConfiguratorSCSEditorViewport, InArgs) .BlueprintEditor(SharedThis(this)) .OwningTab(ViewportTab); }, ViewportTab.ToSharedRef(), LayoutId)
```

<a id="sym-804320"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateDCSCSEditors::__anon72a0ca380702

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1442 · function

```
FDisplayClusterConfiguratorBlueprintEditor::CreateDCSCSEditors::__anon72a0ca380702(const FAssetEditorViewportConstructionArgs InArgs)
```

Лямбда AST · строки 1442–1446

```
1441 Захват лямбды — [this]
1443 Возвращает SNew(SDisplayClusterConfiguratorSCSEditorViewport, InArgs) .BlueprintEditor(SharedThis(this)) .OwningTab(ViewportTab)
```

<a id="sym-804321"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ShutdownDCSCSEditors

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1449 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::ShutdownDCSCSEditors()
```

AST · строки 1449–1460

```
1451 Вызывает ViewportTabContent.Reset()
1452 Вызывает ViewportTab.Reset()
1456 Вызывает EditorsRegisteredForPanelExtension.RemoveAll([this](const TWeakPtr<FDisplayClusterConfiguratorBlueprintEditor>& BlueprintEditor) { return !BlueprintEditor.IsValid() || BlueprintEditor.Pin().Get() == this; })
```

<a id="sym-804322"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ShutdownDCSCSEditors::__anon72a0ca380802

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1457 · function

```
FDisplayClusterConfiguratorBlueprintEditor::ShutdownDCSCSEditors::__anon72a0ca380802(const TWeakPtr<FDisplayClusterConfiguratorBlueprintEditor>& BlueprintEditor)
```

Лямбда AST · строки 1457–1459

```
1456 Захват лямбды — [this]
1458 Возвращает !BlueprintEditor.IsValid() || BlueprintEditor.Pin().Get() == this
```

<a id="sym-804323"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateAddComponentButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1462 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorBlueprintEditor::CreateAddComponentButton()
```

AST · строки 1462–1598

```
1464 Объявляет — auto PerformComboAddClass = [this](TSubclassOf<UActorComponent> ComponentClass, EComponentCreateAction::Type ComponentCreateAction, UObject* AssetOverride) -> FSubobjectDataHandle { FSubobjectDataHandle NewComponentHandle = FSubobjectDataHandle::InvalidHandle; UClass* NewClass = ComponentClass; if (NewClass != nullptr) { TUniquePtr<FScopedTransaction> AddTransaction = MakeUnique<FScopedTransaction>(LOCTEXT("AddComponent", "Add Component")); FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast(); USelection* Selection = GEditor->GetSelectedObjects(); bool bAddedComponent = false; // Rename the asset to our display names by creating a template. // Otherwise the DisplayCluster class name is used, not the custom nDisplay display name. if (AssetOverride == nullptr && NewClass->IsClassGroupName(TEXT("DisplayCluster"))) { const FString DisplayName = FDisplayClusterConfiguratorUtils::FormatNDisplayComponentName(NewClass); AssetOverride = NewObject<UActorComponent>(GetTransientPackage(), NewClass, *DisplayName); } USubobjectDataSubsystem* SubobjectSystem = USubobjectDataSubsystem::Get(); FAddNewSubobjectParams AddSubobjectParams; AddSubobjectParams.BlueprintContext = SubobjectEditor->GetBlueprint(); AddSubobjectParams.NewClass = NewClass; // This adds components according to the type selected in the drop down. If the user // has the appropriate objects selected in the content browser then those are added, // else we go down the previous route of adding components by type. // // Furthermore don't try to match up assets for USceneComponent it will match lots of things and doesn't have any nice behavior for asset adds FText OutFailReason; if (Selection->Num() > 0 && !AssetOverride && NewClass != USceneComponent::StaticClass()) { for (FSelectionIterator ObjectIter(*Selection); ObjectIter; ++ObjectIter) { UObject* Object = *ObjectIter; TArray<TSubclassOf<UActorComponent>> ComponentClasses = FComponentAssetBrokerage::GetComponentsForAsset(Object); // if the selected asset supports the selected component type then go ahead and add it for (int32 ComponentIndex = 0; ComponentIndex < ComponentClasses.Num(); ComponentIndex++) { if (ComponentClasses[ComponentIndex]->IsChildOf(NewClass)) { const FSubobjectDataHandle ParentHandle = SubobjectSystem->FindHandleForObject(SubobjectEditor->GetSceneRootNode()->GetDataHandle(), Object); if(ParentHandle.IsValid()) { AddSubobjectParams.AssetOverride = Object; AddSubobjectParams.ParentHandle = ParentHandle; NewComponentHandle = SubobjectSystem->AddNewSubobject(AddSubobjectParams, OutFailReason); bAddedComponent = true; break; } } } } } if (!bAddedComponent) { // Attach this component to the override asset first, but if none is given then use the actor context FSubobjectDataHandle ParentHandle = SubobjectSystem->FindHandleForObject(SubobjectEditor->GetSceneRootNode()->GetDataHandle(), AssetOverride); if(!ParentHandle.IsValid()) { // If we have something selected, then we should attach it to that TArray<FSubobjectEditorTreeNodePtrType> SelectedTreeNodes = SubobjectEditor->GetSelectedNodes(); if(SelectedTreeNodes.Num() > 0) { ParentHandle = SelectedTreeNodes[0]->GetDataHandle(); } // Otherwise fall back to the root node else { const TArray<FSubobjectEditorTreeNodePtrType>& RootNodes = SubobjectEditor->GetRootNodes(); ParentHandle = RootNodes.Num() > 0 ? RootNodes[0]->GetDataHandle() : FSubobjectDataHandle::InvalidHandle; } } if(ParentHandle.IsValid()) { AddSubobjectParams.AssetOverride = AssetOverride; AddSubobjectParams.ParentHandle = ParentHandle; NewComponentHandle = SubobjectSystem->AddNewSubobject(AddSubobjectParams, OutFailReason); } } if(!NewComponentHandle.IsValid()) { if (OutFailReason.IsEmpty()) { OutFailReason = LOCTEXT("AddComponentFailed_Generic", "Failed to add component!"); } FNotificationInfo Info(OutFailReason); Info.Image = FAppStyle::GetBrush(TEXT("Icons.Error")); Info.bFireAndForget = true; Info.bUseSuccessFailIcons = false; Info.ExpireDuration = 5.0f; FSlateNotificationManager::Get().AddNotification(Info); } else { SubobjectEditor->UpdateTree(); // Set focus to the newly created subobject if(const FSubobjectEditorTreeNodePtrType NewNode = SubobjectEditor->FindSlateNodeForHandle(NewComponentHandle)) { SubobjectEditor->GetDragDropTree()->SetSelection(NewNode); SubobjectEditor->GetCommandList()->ExecuteAction(FGenericCommands::Get().Rename.ToSharedRef()); } } } return NewComponentHandle; };
1587 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(3.0f, 3.0f) .AutoWidth() .HAlign(HAlign_Left) [ SNew(SDisplayClusterConfiguratorComponentClassCombo) .OnSubobjectClassSelected(FSubobjectClassSelected::CreateLambda(PerformComboAddClass)) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Actor.AddComponent"))) .ToolTipText(LOCTEXT("AddComponent_Tooltip", "Adds a new component to this actor")) ]
```

<a id="sym-804324"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateAddComponentButton::__anon72a0ca380902

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1466 · function

```
FSubobjectDataHandle FDisplayClusterConfiguratorBlueprintEditor::CreateAddComponentButton::__anon72a0ca380902(TSubclassOf<UActorComponent> ComponentClass, EComponentCreateAction::Type ComponentCreateAction, UObject* AssetOverride)
```

Лямбда AST · строки 1466–1585

```
1464 Захват лямбды — [this]
1467 Объявляет — FSubobjectDataHandle NewComponentHandle = FSubobjectDataHandle::InvalidHandle;
1469 Объявляет — UClass* NewClass = ComponentClass;
1471 Если (NewClass != nullptr)
1473   Объявляет — TUniquePtr<FScopedTransaction> AddTransaction = MakeUnique<FScopedTransaction>(LOCTEXT("AddComponent", "Add Component"));
1475   Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
1476   Объявляет — USelection* Selection = GEditor->GetSelectedObjects();
1478   Объявляет — bool bAddedComponent = false;
1482   Если (AssetOverride == nullptr && NewClass->IsClassGroupName(TEXT("DisplayCluster")))
1484     Объявляет — const FString DisplayName = FDisplayClusterConfiguratorUtils::FormatNDisplayComponentName(NewClass);
1485     Записывает в AssetOverride значение NewObject<UActorComponent>(GetTransientPackage(), NewClass, *DisplayName)
1488   Объявляет — USubobjectDataSubsystem* SubobjectSystem = USubobjectDataSubsystem::Get();
1489   Объявляет — FAddNewSubobjectParams AddSubobjectParams;
1490   Записывает в AddSubobjectParams.BlueprintContext значение SubobjectEditor->GetBlueprint()
1491   Записывает в AddSubobjectParams.NewClass значение NewClass
1499   Объявляет — FText OutFailReason;
1501   Если (Selection->Num() > 0 && !AssetOverride && NewClass != USceneComponent::StaticClass())
1503     Цикл — for (FSelectionIterator ObjectIter(*Selection); ObjectIter; ++ObjectIter)
1505       Объявляет — UObject* Object = *ObjectIter;
1506       Объявляет — TArray<TSubclassOf<UActorComponent>> ComponentClasses = FComponentAssetBrokerage::GetComponentsForAsset(Object);
1509       Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ComponentClasses.Num(); ComponentIndex++)
1511         Если (ComponentClasses[ComponentIndex]->IsChildOf(NewClass))
1513           Объявляет — const FSubobjectDataHandle ParentHandle = SubobjectSystem->FindHandleForObject(SubobjectEditor->GetSceneRootNode()->GetDataHandle(), Object);
1514           Если (ParentHandle.IsValid())
1516             Записывает в AddSubobjectParams.AssetOverride значение Object
1517             Записывает в AddSubobjectParams.ParentHandle значение ParentHandle
1518             Записывает в NewComponentHandle значение SubobjectSystem->AddNewSubobject(AddSubobjectParams, OutFailReason)
1519             Записывает в bAddedComponent значение true
1520             Выходит из ближайшего цикла или switch — break;
1527   Если (!bAddedComponent)
1530     Объявляет — FSubobjectDataHandle ParentHandle = SubobjectSystem->FindHandleForObject(SubobjectEditor->GetSceneRootNode()->GetDataHandle(), AssetOverride);
1532     Если (!ParentHandle.IsValid())
1535       Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedTreeNodes = SubobjectEditor->GetSelectedNodes();
1536       Если (SelectedTreeNodes.Num() > 0)
1538         Записывает в ParentHandle значение SelectedTreeNodes[0]->GetDataHandle()
1541       Иначе
1543         Объявляет — const TArray<FSubobjectEditorTreeNodePtrType>& RootNodes = SubobjectEditor->GetRootNodes();
1544         Записывает в ParentHandle значение RootNodes.Num() > 0 ? RootNodes[0]->GetDataHandle() : FSubobjectDataHandle::InvalidHandle
1550     Если (ParentHandle.IsValid())
1552       Записывает в AddSubobjectParams.AssetOverride значение AssetOverride
1553       Записывает в AddSubobjectParams.ParentHandle значение ParentHandle
1554       Записывает в NewComponentHandle значение SubobjectSystem->AddNewSubobject(AddSubobjectParams, OutFailReason)
1558   Если (!NewComponentHandle.IsValid())
1560     Если (OutFailReason.IsEmpty())
1562       Записывает в OutFailReason значение LOCTEXT("AddComponentFailed_Generic", "Failed to add component!")
1564     Объявляет — FNotificationInfo Info(OutFailReason);
1565     Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("Icons.Error"))
1566     Записывает в Info.bFireAndForget значение true
1567     Записывает в Info.bUseSuccessFailIcons значение false
1568     Записывает в Info.ExpireDuration значение 5.0f
1570     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1572   Иначе
1574     Вызывает SubobjectEditor->UpdateTree()
1576     Если (const FSubobjectEditorTreeNodePtrType NewNode = SubobjectEditor->FindSlateNodeForHandle(NewComponentHandle))
1578       Вызывает SubobjectEditor->GetDragDropTree()->SetSelection(NewNode)
1579       Вызывает SubobjectEditor->GetCommandList()->ExecuteAction(FGenericCommands::Get().Rename.ToSharedRef())
1584 Возвращает NewComponentHandle
```

<a id="sym-804325"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateSCSEditorWrapper

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.cpp, строка 1600 · function

```
void FDisplayClusterConfiguratorBlueprintEditor::CreateSCSEditorWrapper()
```

AST · строки 1600–1618

```
1602 Записывает в SCSEditorWrapper значение SAssignNew(SCSEditorWrapper, SOverlay) +SOverlay::Slot() [ SubobjectEditor.ToSharedRef() ] +SOverlay::Slot() .Padding(10) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "Graph.CornerText") .Text(LOCTEXT("CornerText","STEP 1")) ]
```

<a id="sym-804326"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterPanelExtensionFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 36 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::RegisterPanelExtensionFactory()
```

[Разбор связанной реализации](symbols-0805.md#sym-804248)

Комментарий исходника

```
Registers any panel extension factories needed for the blueprint editor
```

<a id="sym-804327"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UnregisterPanelExtensionFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 39 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::UnregisterPanelExtensionFactory()
```

[Разбор связанной реализации](symbols-0805.md#sym-804249)

Комментарий исходника

```
Unregisters any panel extension factories that were registered for the blueprint editor
```

<a id="sym-804328"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnExtendAddComponentButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 43 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorBlueprintEditor::OnExtendAddComponentButton(FWeakObjectPtr ExtensionContext)
```

[Разбор связанной реализации](symbols-0805.md#sym-804250)

Комментарий исходника

```
Raised when the blueprint editor's subobject editor is creating extensions next to the Add Component button
```

<a id="sym-804329"></a>

## FDisplayClusterConfiguratorBlueprintEditor::FDisplayClusterConfiguratorBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 49 · prototype

```
FDisplayClusterConfiguratorBlueprintEditor::FDisplayClusterConfiguratorBlueprintEditor()
```

[Разбор связанной реализации](symbols-0805.md#sym-804251)

<a id="sym-804330"></a>

## FDisplayClusterConfiguratorBlueprintEditor::~FDisplayClusterConfiguratorBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 50 · prototype

```
FDisplayClusterConfiguratorBlueprintEditor::~FDisplayClusterConfiguratorBlueprintEditor()
```

[Разбор связанной реализации](symbols-0805.md#sym-804252)

<a id="sym-804331"></a>

## FDisplayClusterConfiguratorBlueprintEditor::InitDisplayClusterBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 54 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::InitDisplayClusterBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UDisplayClusterBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0805.md#sym-804253)

<a id="sym-804332"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetSelectedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 57 · prototype

```
TArray<UObject * > FDisplayClusterConfiguratorBlueprintEditor::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804267)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorBlueprintEditor Interface
```

<a id="sym-804333"></a>

## FDisplayClusterConfiguratorBlueprintEditor::IsObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 58 · prototype

```
bool FDisplayClusterConfiguratorBlueprintEditor::IsObjectSelected(UObject * Obj) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804268)

<a id="sym-804334"></a>

## FDisplayClusterConfiguratorBlueprintEditor::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 62 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0805.md#sym-804254)

Комментарий исходника

```
~ Begin FEditorUndoClient interface
```

<a id="sym-804335"></a>

## FDisplayClusterConfiguratorBlueprintEditor::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 63 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0805.md#sym-804255)

<a id="sym-804336"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RefreshEditors

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 64 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::RefreshEditors(ERefreshBlueprintEditorReason::Type Reason)
```

[Разбор связанной реализации](symbols-0805.md#sym-804256)

<a id="sym-804337"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SelectObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 67 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::SelectObjects(TArray<UObject * > & InSelectedObjects,bool bFullRefresh=false)
```

[Разбор связанной реализации](symbols-0805.md#sym-804269)

<a id="sym-804338"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SelectAncillaryComponents

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 68 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::SelectAncillaryComponents(const TArray<FString> & ComponentNames)
```

[Разбор связанной реализации](symbols-0805.md#sym-804270)

<a id="sym-804339"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SelectAncillaryViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 69 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::SelectAncillaryViewports(const TArray<FString> & ComponentNames)
```

[Разбор связанной реализации](symbols-0805.md#sym-804272)

<a id="sym-804340"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetEditorData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 71 · prototype

```
UDisplayClusterConfigurationData * FDisplayClusterConfiguratorBlueprintEditor::GetEditorData() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804258)

<a id="sym-804341"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterOnConfigReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 72 · prototype

```
FDelegateHandle FDisplayClusterConfiguratorBlueprintEditor::RegisterOnConfigReloaded(const FOnConfigReloadedDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0805.md#sym-804259)

<a id="sym-804342"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnConfigReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 73 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnConfigReloaded(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804260)

<a id="sym-804343"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterOnObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 74 · prototype

```
FDelegateHandle FDisplayClusterConfiguratorBlueprintEditor::RegisterOnObjectSelected(const FOnObjectSelectedDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0805.md#sym-804261)

<a id="sym-804344"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 75 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnObjectSelected(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804262)

<a id="sym-804345"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterOnInvalidateViews

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 76 · prototype

```
FDelegateHandle FDisplayClusterConfiguratorBlueprintEditor::RegisterOnInvalidateViews(const FOnInvalidateViewsDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0805.md#sym-804263)

<a id="sym-804346"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnInvalidateViews

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 77 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnInvalidateViews(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804264)

<a id="sym-804347"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterOnClusterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 78 · prototype

```
FDelegateHandle FDisplayClusterConfiguratorBlueprintEditor::RegisterOnClusterChanged(const FOnClusterChangedDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0805.md#sym-804265)

<a id="sym-804348"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnClusterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 79 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::UnregisterOnClusterChanged(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804266)

<a id="sym-804349"></a>

## FDisplayClusterConfiguratorBlueprintEditor::InvalidateViews

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 81 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::InvalidateViews()
```

[Разбор связанной реализации](symbols-0805.md#sym-804273)

<a id="sym-804350"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ClusterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 82 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::ClusterChanged(bool bStructureChange=false)
```

[Разбор связанной реализации](symbols-0805.md#sym-804274)

<a id="sym-804351"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ClearViewportSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 83 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::ClearViewportSelection()
```

[Разбор связанной реализации](symbols-0805.md#sym-804275)

<a id="sym-804352"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 86 · prototype

```
UDisplayClusterConfigurationData * FDisplayClusterConfiguratorBlueprintEditor::GetConfig() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804276)

Комментарий исходника

```
Retrieve the config data from the CDO.
```

<a id="sym-804353"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetDefaultRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 89 · prototype

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorBlueprintEditor::GetDefaultRootActor() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804277)

Комментарий исходника

```
Retrieve the CDO being edited.
```

<a id="sym-804354"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetViewOutputMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 91 · prototype

```
TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> FDisplayClusterConfiguratorBlueprintEditor::GetViewOutputMapping() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804278)

<a id="sym-804355"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetViewCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 92 · prototype

```
TSharedRef<IDisplayClusterConfiguratorViewTree> FDisplayClusterConfiguratorBlueprintEditor::GetViewCluster() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804279)

<a id="sym-804356"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetViewportTab

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 94 · function

```
TSharedPtr<SDockTab> FDisplayClusterConfiguratorBlueprintEditor::GetViewportTab() const
```

AST · строки 94–94

```
94 Возвращает ViewportTab
```

<a id="sym-804357"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetViewportTabContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 95 · function

```
TSharedPtr<FEditorViewportTabContent> FDisplayClusterConfiguratorBlueprintEditor::GetViewportTabContent() const
```

AST · строки 95–95

```
95 Возвращает ViewportTabContent
```

<a id="sym-804358"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetSCSEditorWrapper

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 97 · function

```
TSharedPtr<SWidget> FDisplayClusterConfiguratorBlueprintEditor::GetSCSEditorWrapper() const
```

AST · строки 97–97

```
97 Возвращает SCSEditorWrapper
```

<a id="sym-804359"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetConfiguratorToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 99 · function

```
TSharedPtr<FDisplayClusterConfiguratorToolbar> FDisplayClusterConfiguratorBlueprintEditor::GetConfiguratorToolbar() const
```

AST · строки 99–99

```
99 Возвращает ConfiguratorToolbar
```

<a id="sym-804360"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetModeTools

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 102 · prototype

```
TSharedRef<FEditorModeTools> FDisplayClusterConfiguratorBlueprintEditor::GetModeTools() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804280)

Комментарий исходника

```
Returns mode tools used by this editor instance
```

<a id="sym-804361"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SyncViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 105 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::SyncViewports()
```

[Разбор связанной реализации](symbols-0805.md#sym-804281)

Комментарий исходника

```
Syncs shared properties between viewports.
```

<a id="sym-804362"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RefreshDisplayClusterPreviewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 108 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::RefreshDisplayClusterPreviewActor()
```

[Разбор связанной реализации](symbols-0805.md#sym-804283)

Комментарий исходника

```
Make sure the blueprint preview actor is up to date.
```

<a id="sym-804363"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RestoreLastEditedState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 111 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::RestoreLastEditedState()
```

[Разбор связанной реализации](symbols-0805.md#sym-804284)

Комментарий исходника

```
Restores previously open documents.
```

<a id="sym-804364"></a>

## FDisplayClusterConfiguratorBlueprintEditor::UpdateXformGizmos

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 114 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::UpdateXformGizmos()
```

[Разбор связанной реализации](symbols-0805.md#sym-804285)

Комментарий исходника

```
Updates the root actor's xform components to match the editor settings.
```

<a id="sym-804365"></a>

## FDisplayClusterConfiguratorBlueprintEditor::LoadWithOpenFileDialog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 123 · prototype

```
bool FDisplayClusterConfiguratorBlueprintEditor::LoadWithOpenFileDialog()
```

[Разбор связанной реализации](symbols-0805.md#sym-804286)

Комментарий исходника

```
Load with OpenFileDialog
```

<a id="sym-804366"></a>

## FDisplayClusterConfiguratorBlueprintEditor::LoadFromFile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 126 · prototype

```
bool FDisplayClusterConfiguratorBlueprintEditor::LoadFromFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0805.md#sym-804287)

Комментарий исходника

```
Load from specified file
```

<a id="sym-804367"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ExportConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 129 · prototype

```
bool FDisplayClusterConfiguratorBlueprintEditor::ExportConfig()
```

[Разбор связанной реализации](symbols-0805.md#sym-804288)

Комментарий исходника

```
Save to the same file the config data was read from
```

<a id="sym-804368"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CanExportConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 132 · prototype

```
bool FDisplayClusterConfiguratorBlueprintEditor::CanExportConfig() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804289)

Комментарий исходника

```
Verifies config can be saved.
```

<a id="sym-804369"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SaveToFile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 135 · prototype

```
bool FDisplayClusterConfiguratorBlueprintEditor::SaveToFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0805.md#sym-804290)

Комментарий исходника

```
Save to a specified file
```

<a id="sym-804370"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SaveWithOpenFileDialog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 138 · prototype

```
bool FDisplayClusterConfiguratorBlueprintEditor::SaveWithOpenFileDialog()
```

[Разбор связанной реализации](symbols-0805.md#sym-804291)

Комментарий исходника

```
Save with SaveFileDialog
```

<a id="sym-804371"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetEditorName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 143 · function

```
FName FDisplayClusterConfiguratorBlueprintEditor::GetEditorName() const
```

Возвращает результат TEXT с аргументами "DisplayClusterConfigurator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает TEXT("DisplayClusterConfigurator")
```

<a id="sym-804372"></a>

## FDisplayClusterConfiguratorBlueprintEditor::RegisterTabSpawners

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 147 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0805.md#sym-804299)

Комментарий исходника

```
~ Begin FBlueprintEditor Interface
```

<a id="sym-804373"></a>

## FDisplayClusterConfiguratorBlueprintEditor::SaveAsset_Execute

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 148 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0805.md#sym-804300)

<a id="sym-804374"></a>

## FDisplayClusterConfiguratorBlueprintEditor::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 149 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0805.md#sym-804301)

<a id="sym-804375"></a>

## FDisplayClusterConfiguratorBlueprintEditor::IsTickable

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 150 · function

```
bool FDisplayClusterConfiguratorBlueprintEditor::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–150

```
150 Возвращает true
```

<a id="sym-804376"></a>

## FDisplayClusterConfiguratorBlueprintEditor::GetStatId

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 151 · prototype

```
TStatId FDisplayClusterConfiguratorBlueprintEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804308)

<a id="sym-804377"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnRequestClose

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 152 · prototype

```
bool FDisplayClusterConfiguratorBlueprintEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0805.md#sym-804309)

<a id="sym-804378"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnClose

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 153 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::OnClose()
```

[Разбор связанной реализации](symbols-0805.md#sym-804310)

<a id="sym-804379"></a>

## FDisplayClusterConfiguratorBlueprintEditor::Compile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 154 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::Compile()
```

[Разбор связанной реализации](symbols-0805.md#sym-804311)

<a id="sym-804380"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateDefaultTabContents

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 155 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::CreateDefaultTabContents(const TArray<UBlueprint * > & InBlueprints)
```

[Разбор связанной реализации](symbols-0805.md#sym-804312)

<a id="sym-804381"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnFinishedChangingProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 156 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0805.md#sym-804313)

<a id="sym-804382"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnSelectionUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 161 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::OnSelectionUpdated(const TArray<TSharedPtr<class FSubobjectEditorTreeNode>> & SelectedNodes)
```

[Разбор связанной реализации](symbols-0805.md#sym-804314)

Комментарий исходника

```
Delegate invoked when the selection is changed in the SCS editor widget
```

<a id="sym-804383"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnComponentDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 164 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::OnComponentDoubleClicked(TSharedPtr<class FSubobjectEditorTreeNode> Node)
```

[Разбор связанной реализации](symbols-0805.md#sym-804317)

Комментарий исходника

```
Delegate invoked when an item is double clicked in the SCS editor widget
```

<a id="sym-804384"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateDCSCSEditors

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 167 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::CreateDCSCSEditors()
```

[Разбор связанной реализации](symbols-0805.md#sym-804319)

<a id="sym-804385"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ShutdownDCSCSEditors

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 168 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::ShutdownDCSCSEditors()
```

[Разбор связанной реализации](symbols-0805.md#sym-804321)

<a id="sym-804386"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateAddComponentButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 170 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorBlueprintEditor::CreateAddComponentButton()
```

[Разбор связанной реализации](symbols-0805.md#sym-804323)

<a id="sym-804387"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateSCSEditorWrapper

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 172 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::CreateSCSEditorWrapper()
```

[Разбор связанной реализации](symbols-0805.md#sym-804325)

<a id="sym-804388"></a>

## FDisplayClusterConfiguratorBlueprintEditor::FSelectionScope::FSelectionScope

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 185 · function

```
FDisplayClusterConfiguratorBlueprintEditor::FSelectionScope::FSelectionScope(FDisplayClusterConfiguratorBlueprintEditor * Editor,ESelectionSource ScopedSelectionSource)
```

AST · строки 185–190

```
185 Инициализирует — : SourceProperty(Editor->CurrentSelectionSource), PreviousValue(Editor->CurrentSelectionSource)
189 Записывает в SourceProperty значение ScopedSelectionSource
```

<a id="sym-804389"></a>

## FDisplayClusterConfiguratorBlueprintEditor::FSelectionScope::~FSelectionScope

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 192 · function

```
FDisplayClusterConfiguratorBlueprintEditor::FSelectionScope::~FSelectionScope()
```

Выполняет присваивание SourceProperty из PreviousValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в SourceProperty значение PreviousValue
```

<a id="sym-804390"></a>

## FDisplayClusterConfiguratorBlueprintEditor::CreateWidgets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 208 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::CreateWidgets()
```

[Разбор связанной реализации](symbols-0805.md#sym-804295)

<a id="sym-804391"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ExtendMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 210 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-0805.md#sym-804296)

<a id="sym-804392"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ExtendToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 212 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0805.md#sym-804297)

<a id="sym-804393"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnPostCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 214 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::OnPostCompiled(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0805.md#sym-804298)

<a id="sym-804394"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ImportConfig_Clicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 218 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::ImportConfig_Clicked()
```

[Разбор связанной реализации](symbols-0805.md#sym-804302)

Комментарий исходника

```
~ Begin UI command handlers
```

<a id="sym-804395"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ExportToFile_Clicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 220 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::ExportToFile_Clicked()
```

[Разбор связанной реализации](symbols-0805.md#sym-804303)

<a id="sym-804396"></a>

## FDisplayClusterConfiguratorBlueprintEditor::EditConfig_Clicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 222 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::EditConfig_Clicked()
```

[Разбор связанной реализации](symbols-0805.md#sym-804304)

<a id="sym-804397"></a>

## FDisplayClusterConfiguratorBlueprintEditor::IsExportOnSaveSet

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 224 · prototype

```
bool FDisplayClusterConfiguratorBlueprintEditor::IsExportOnSaveSet() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804305)

<a id="sym-804398"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ToggleExportOnSaveSetting

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 225 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::ToggleExportOnSaveSetting()
```

[Разбор связанной реализации](symbols-0805.md#sym-804306)

<a id="sym-804399"></a>

## FDisplayClusterConfiguratorBlueprintEditor::ImportMPCDI_Clicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 227 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::ImportMPCDI_Clicked()
```

[Разбор связанной реализации](symbols-0805.md#sym-804307)

<a id="sym-804400"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnReadOnlyChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 230 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::OnReadOnlyChanged(bool bReadOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-804401"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnRenameVariable

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 231 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::OnRenameVariable(UBlueprint * Blueprint,UClass * VariableClass,const FName & OldVariableName,const FName & NewVariableName)
```

[Разбор связанной реализации](symbols-0805.md#sym-804292)

<a id="sym-804402"></a>

## FDisplayClusterConfiguratorBlueprintEditor::OnFocusChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 232 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::OnFocusChanged(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldFocusedWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewFocusedWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

[Разбор связанной реализации](symbols-0805.md#sym-804293)

<a id="sym-804403"></a>

## FDisplayClusterConfiguratorBlueprintEditor::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorBlueprintEditor.h, строка 234 · prototype

```
void FDisplayClusterConfiguratorBlueprintEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0805.md#sym-804294)

<a id="sym-804404"></a>

## FDisplayClusterConfiguratorCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCommands.cpp, строка 8 · function

```
void FDisplayClusterConfiguratorCommands::RegisterCommands()
```

AST · строки 8–27

```
10 Вызывает UI_COMMAND(Import, "Import", "Import an nDisplay config. This may overwrite components. If you need to reimport it is recommended to use the reimport options of the asset context menu", EUserInterfaceActionType::Button, FInputChord())
11 Вызывает UI_COMMAND(Export, "Export", "Export to an nDisplay config. Requires a primary cluster node set. This does not export all components and is meant for launching the cluster from the command line", EUserInterfaceActionType::Button, FInputChord())
12 Вызывает UI_COMMAND(EditConfig, "EditConfig", "Edit config file with text editor", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(ExportConfigOnSave, "Export on Save", "Export to nDisplay config automatically on save. Requires a config previously exported", EUserInterfaceActionType::ToggleButton, FInputChord())
14 Вызывает UI_COMMAND(ImportMPCDI, "Import MPCDI", "Import an MPCDI configuration", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(AddNewClusterNode, "Add New Cluster Node", "Adds a new cluster node to the cluster config", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(AddNewViewport, "Add New Viewport", "Adds a new viewport to the cluster node", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(ResetCamera, "Reset Camera", "Resets the camera to focus on the mesh", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(ShowFloor, "Show Floor", "Toggles a ground mesh for collision", EUserInterfaceActionType::ToggleButton, FInputChord())
21 Вызывает UI_COMMAND(ShowGrid, "Show Grid", "Toggles the grid", EUserInterfaceActionType::ToggleButton, FInputChord())
22 Вызывает UI_COMMAND(ShowOrigin, "Show World Origin", "Display the exact world origin for nDisplay", EUserInterfaceActionType::ToggleButton, FInputChord())
23 Вызывает UI_COMMAND(EnableAA, "Enable AA", "Enable anti aliasing in the preview window", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает UI_COMMAND(ShowPreview, "Show Projection Preview", "Show a projection preview when applicable", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND(Show3DViewportNames, "Show Viewport Names", "Shows the viewport names in 3d space", EUserInterfaceActionType::ToggleButton, FInputChord())
26 Вызывает UI_COMMAND(ToggleShowXformGizmos, "Show Xform Gizmos", "Shows the Xform component gizmos", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-804405"></a>

## FDisplayClusterConfiguratorCommands::FDisplayClusterConfiguratorCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCommands.h, строка 14 · function

```
FDisplayClusterConfiguratorCommands::FDisplayClusterConfiguratorCommands()
```

AST · строки 14–17

```
15 Инициализирует — : TCommands<FDisplayClusterConfiguratorCommands>(TEXT("DisplayClusterConfigurator"), NSLOCTEXT("Contexts", "DisplayClusterConfigurator", "Display Cluster Configurator"), NAME_None, FAppStyle::GetAppStyleSetName())
17 Пустое тело функции.
```

<a id="sym-804406"></a>

## FDisplayClusterConfiguratorCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCommands.h, строка 19 · prototype

```
void FDisplayClusterConfiguratorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0805.md#sym-804404)

<a id="sym-804407"></a>

## FDisplayClusterConfiguratorKismetCompiler::CanCompile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 25 · function

```
bool FDisplayClusterConfiguratorKismetCompiler::CanCompile(const UBlueprint * Blueprint)
```

AST · строки 25–28

```
27 Возвращает Blueprint->IsA<UDisplayClusterBlueprint>()
```

<a id="sym-804408"></a>

## FDisplayClusterConfiguratorKismetCompiler::Compile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 30 · function

```
void FDisplayClusterConfiguratorKismetCompiler::Compile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions,FCompilerResultsLog & Results)
```

AST · строки 30–35

```
33 Объявляет — FDisplayClusterConfiguratorKismetCompilerContext Compiler(Blueprint, Results, CompileOptions);
34 Вызывает Compiler.Compile()
```

<a id="sym-804409"></a>

## FDisplayClusterConfiguratorKismetCompiler::GetBlueprintTypesForClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 37 · function

```
bool FDisplayClusterConfiguratorKismetCompiler::GetBlueprintTypesForClass(UClass * ParentClass,UClass * & OutBlueprintClass,UClass * & OutBlueprintGeneratedClass) const
```

AST · строки 37–48

```
40 Если (ParentClass && ParentClass->IsChildOf<ADisplayClusterRootActor>())
42   Записывает в OutBlueprintClass значение UDisplayClusterBlueprint::StaticClass()
43   Записывает в OutBlueprintGeneratedClass значение UDisplayClusterBlueprintGeneratedClass::StaticClass()
44   Возвращает true
47 Возвращает false
```

<a id="sym-804410"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::FDisplayClusterConfiguratorKismetCompilerContext

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 50 · function

```
FDisplayClusterConfiguratorKismetCompilerContext::FDisplayClusterConfiguratorKismetCompilerContext(UBlueprint * InBlueprint,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompilerOptions)
```

AST · строки 50–54

```
51 Инициализирует — : FKismetCompilerContext(InBlueprint, InMessageLog, InCompilerOptions), DCGeneratedBP(nullptr)
53 Пустое тело функции.
```

<a id="sym-804411"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::SpawnNewClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 56 · function

```
void FDisplayClusterConfiguratorKismetCompilerContext::SpawnNewClass(const FString & NewClassName)
```

AST · строки 56–70

```
58 Записывает в DCGeneratedBP значение FindObject<UDisplayClusterBlueprintGeneratedClass>(Blueprint->GetOutermost(), *NewClassName)
60 Если (DCGeneratedBP == nullptr)
62   Записывает в DCGeneratedBP значение NewObject<UDisplayClusterBlueprintGeneratedClass>(Blueprint->GetOutermost(), *NewClassName, RF_Public | RF_Transactional)
64 Иначе
67   Вызывает FBlueprintCompileReinstancer::Create(DCGeneratedBP)
69 Записывает в NewClass значение DCGeneratedBP
```

<a id="sym-804412"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::OnNewClassSet

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 72 · function

```
void FDisplayClusterConfiguratorKismetCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * ClassToUse)
```

AST · строки 72–75

```
74 Записывает в DCGeneratedBP значение CastChecked<UDisplayClusterBlueprintGeneratedClass>(ClassToUse)
```

<a id="sym-804413"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::PreCompile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 77 · function

```
void FDisplayClusterConfiguratorKismetCompilerContext::PreCompile()
```

AST · строки 77–94

```
79 Вызывает Super::PreCompile()
81 Объявляет — const UDisplayClusterBlueprint* DCBlueprint = CastChecked<UDisplayClusterBlueprint>(Blueprint);
82 Если (const UDisplayClusterConfigurationData* ConfigData = DCBlueprint->GetConfig())
84   Вызывает ForEachObjectWithOuter(ConfigData, [this](UObject* Child) { if (UDisplayClusterConfigurationData_Base* BaseNode = Cast<UDisplayClusterConfigurationData_Base>(Child)) { BaseNode->OnPreCompile(MessageLog); } })
93 Вызывает ValidateConfiguration()
```

<a id="sym-804414"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::PreCompile::__anon58d7ccf70102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 85 · function

```
FDisplayClusterConfiguratorKismetCompilerContext::PreCompile::__anon58d7ccf70102(UObject* Child)
```

Лямбда AST · строки 85–90

```
84 Захват лямбды — [this]
86 Если (UDisplayClusterConfigurationData_Base* BaseNode = Cast<UDisplayClusterConfigurationData_Base>(Child))
88   Вызывает BaseNode->OnPreCompile(MessageLog)
```

<a id="sym-804415"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::PostCompile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 96 · function

```
void FDisplayClusterConfiguratorKismetCompilerContext::PostCompile()
```

AST · строки 96–106

```
98 Вызывает Super::PostCompile()
100 Объявляет — UDisplayClusterBlueprint* DCBlueprint = CastChecked<UDisplayClusterBlueprint>(Blueprint);
101 Вызывает check(DCBlueprint->GeneratedClass)
105 Обновляет DCBlueprint->GeneratedClass->ClassFlags операцией &= с ~CLASS_NotPlaceable
```

<a id="sym-804416"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 108 · function

```
void FDisplayClusterConfiguratorKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(FSubobjectCollection & SubObjectsToSave,UBlueprintGeneratedClass * ClassToClean)
```

AST · строки 108–128

```
111 Вызывает OldSubObjects.Empty()
112 Вызывает FKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(SubObjectsToSave, ClassToClean)
114 Объявляет — const UDisplayClusterBlueprint* DCBlueprint = CastChecked<UDisplayClusterBlueprint>(Blueprint);
115 Если (UDisplayClusterConfigurationData* ConfigData = DCBlueprint->GetConfig())
117   Вызывает SubObjectsToSave.AddObject(ConfigData)
121   Вызывает OldSubObjects.AddUnique(ConfigData)
122   Вызывает ForEachObjectWithOuter(ConfigData, [this](UObject* Child) { OldSubObjects.AddUnique(Child); })
```

<a id="sym-804417"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass::__anon58d7ccf70202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 123 · function

```
FDisplayClusterConfiguratorKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass::__anon58d7ccf70202(UObject* Child)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [this]
124 Вызывает OldSubObjects.AddUnique(Child)
```

<a id="sym-804418"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::CopyTermDefaultsToDefaultObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 130 · function

```
void FDisplayClusterConfiguratorKismetCompilerContext::CopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

AST · строки 130–242

```
132 Вызывает Super::CopyTermDefaultsToDefaultObject(DefaultObject)
134 Объявляет — UDisplayClusterBlueprint* DCBlueprint = CastChecked<UDisplayClusterBlueprint>(Blueprint);
135 Если (DCBlueprint->HasAnyFlags(RF_NeedPostLoad | RF_NeedPostLoadSubobjects | RF_NeedInitialization))
137   Завершает вызов без значения
140 Объявляет — ADisplayClusterRootActor* RootActor = CastChecked<ADisplayClusterRootActor>(DefaultObject);
141 Если (Blueprint->bIsNewlyCreated)
143   Записывает в RootActor->PreviewNodeId значение DisplayClusterConfigurationStrings::gui::preview::PreviewNodeNone
149 Если (OldSubObjects.Num() > 0)
151   Объявляет — UDisplayClusterConfigurationData* OldConfigData = CastChecked<UDisplayClusterConfigurationData>(OldSubObjects[0]);
152   Объявляет — UDisplayClusterConfigurationData* NewConfigData = RootActor->CurrentConfigData;
154   Объявляет — TMap<UObject*, UObject*> NewToOldSubObjects;
156   Вызывает NewToOldSubObjects.Reserve(OldSubObjects.Num())
157   Вызывает NewToOldSubObjects.Add(NewConfigData, OldConfigData)
159   Вызывает ForEachObjectWithOuter(NewConfigData, [&](UObject* NewSubObject) { if (UObject** MatchingOldSubObject = OldSubObjects.FindByPredicate([NewSubObject](const UObject* OldSubObject) { return OldSubObject->GetName() == NewSubObject->GetName() && OldSubObject->GetClass() == NewSubObject->GetClass(); })) { NewToOldSubObjects.Add(NewSubObject, *MatchingOldSubObject); NewSubObject->SetFlags(RF_Transient); NewSubObject->ClearFlags(RF_Transactional); FLinkerLoad::InvalidateExport(NewSubObject); } })
175   Объявляет — const ERenameFlags RenFlags = REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty | REN_AllowPackageLinkerMismatch;
179   Вызывает NewConfigData->SetFlags(RF_Transient)
180   Вызывает NewConfigData->ClearFlags(RF_Transactional)
183   Вызывает FLinkerLoad::InvalidateExport(NewConfigData)
184   Вызывает NewConfigData->Rename(nullptr, GetTransientPackage(), RenFlags)
189   Вызывает OldConfigData->Rename(nullptr, DefaultObject, RenFlags)
192   Объявляет — const FObjectProperty* CurrentConfigProperty = CastFieldChecked<FObjectProperty>(RootActor->GetClass()->FindPropertyByName(RootActor->GetCurrentConfigDataMemberName()));
195   Объявляет — void* PropertyAddress = CurrentConfigProperty->ContainerPtrToValuePtr<UObject>(DefaultObject);
196   Вызывает CurrentConfigProperty->SetObjectPropertyValue(PropertyAddress, OldConfigData)
199   Если (GEditor)
201     Вызывает GEditor->NotifyToolsOfObjectReplacement(NewToOldSubObjects)
205   Перебор — for (UObject* OldSubObject : OldSubObjects)
207     Если (OldSubObject->GetTypedOuter(ADisplayClusterRootActor::StaticClass()) != DefaultObject)
209       Вызывает MessageLog.Error(TEXT("Could not preserve original sub-object @@. Transaction history may be lost."), OldSubObject)
226   Перебор — for (UObject* OldSubObject : OldSubObjects)
228     Перебор — for (const FProperty* Property : TFieldRange<FProperty>(OldSubObject->GetClass()))
231       Если (Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>() || Property->IsA<FMapProperty>())
235         Объявляет — FString Value;
236         Вызывает Property->ExportTextItem_InContainer(Value, OldSubObject, nullptr, nullptr, 0, nullptr)
237         Вызывает Property->ImportText_InContainer(*Value, OldSubObject, OldSubObject, 0)
```

<a id="sym-804419"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::CopyTermDefaultsToDefaultObject::__anon58d7ccf70302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 160 · function

```
FDisplayClusterConfiguratorKismetCompilerContext::CopyTermDefaultsToDefaultObject::__anon58d7ccf70302(UObject* NewSubObject)
```

Лямбда AST · строки 160–172

```
159 Захват лямбды — [&]
161 Если (UObject** MatchingOldSubObject = OldSubObjects.FindByPredicate([NewSubObject](const UObject* OldSubObject) { return OldSubObject->GetName() == NewSubObject->GetName() && OldSubObject->GetClass() == NewSubObject->GetClass(); }))
167   Вызывает NewToOldSubObjects.Add(NewSubObject, *MatchingOldSubObject)
168   Вызывает NewSubObject->SetFlags(RF_Transient)
169   Вызывает NewSubObject->ClearFlags(RF_Transactional)
170   Вызывает FLinkerLoad::InvalidateExport(NewSubObject)
```

<a id="sym-804420"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::CopyTermDefaultsToDefaultObject::__anon58d7ccf70302::__anon58d7ccf70402

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 162 · function

```
FDisplayClusterConfiguratorKismetCompilerContext::CopyTermDefaultsToDefaultObject::__anon58d7ccf70302::__anon58d7ccf70402(const UObject* OldSubObject)
```

Лямбда AST · строки 162–165

```
161 Захват лямбды — [NewSubObject]
163 Возвращает OldSubObject->GetName() == NewSubObject->GetName() && OldSubObject->GetClass() == NewSubObject->GetClass()
```

<a id="sym-804421"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::ValidateConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.cpp, строка 244 · function

```
void FDisplayClusterConfiguratorKismetCompilerContext::ValidateConfiguration()
```

AST · строки 244–415

```
246 Объявляет — UDisplayClusterBlueprint* DCBlueprint = CastChecked<UDisplayClusterBlueprint>(Blueprint);
247 Если (Blueprint->bIsNewlyCreated)
249   Завершает вызов без значения
252 Объявляет — UDisplayClusterConfigurationData* BlueprintData = DCBlueprint->GetOrLoadConfig();
253 Если (!BlueprintData)
255   Вызывает MessageLog.Error(*LOCTEXT("NoConfigError", "Critical Error: Configuration data not found!").ToString())
256   Завершает вызов без значения
259 Если (!BlueprintData->Cluster)
261   Вызывает MessageLog.Error(*LOCTEXT("NoClusterError", "No cluster information found!").ToString())
262   Завершает вызов без значения
265 Если (BlueprintData->Cluster->Nodes.Num() == 0)
267   Вызывает MessageLog.Warning(*LOCTEXT("NoClusterNodesWarning", "No cluster nodes found. Please add a cluster node.").ToString())
268   Завершает вызов без значения
271 Если (!FDisplayClusterConfiguratorUtils::IsPrimaryNodeInConfig(BlueprintData))
273   Вызывает MessageLog.Error(*LOCTEXT("NoPrimaryNodeError", "Primary cluster node not set. Please set a primary node.").ToString())
276 Объявляет — TMap<FString, UDisplayClusterConfigurationViewport*> ViewportsByName;
278 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& ClusterNode : BlueprintData->Cluster->Nodes)
282   Если (ClusterNode.Key.IsEmpty() || !ClusterNode.Value)
284     Переходит к следующей итерации — continue;
288   Если (ClusterNode.Value->Viewports.Num() > 0)
290     Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Viewport : ClusterNode.Value->Viewports)
294       Если (Viewport.Key.IsEmpty() || !Viewport.Value)
296         Переходит к следующей итерации — continue;
299       Объявляет — const FString ViewportName = Viewport.Value->GetName();
302       Если (UDisplayClusterConfigurationViewport** ExistingViewport = ViewportsByName.Find(ViewportName))
304         Вызывает MessageLog.Error( *LOCTEXT("DuplicateViewportNameError", "Viewport @@ uses the same name as viewport @@.").ToString(), Viewport.Value, *ExistingViewport )
310       Иначе
312         Вызывает ViewportsByName.Add(ViewportName, Viewport.Value)
315         Если (!Viewport.Value->DisplayDeviceName.IsEmpty())
319           Если (UBlueprintGeneratedClass* GenClass = DCBlueprint->GetGeneratedClass())
321             Если (AActor* ActorOwner = GenClass->SimpleConstructionScript->GetComponentEditorActorInstance())
323               Объявляет — bool bDisplayDeviceFound = false;
325               Если (const USCS_Node* SCSNode = GenClass->SimpleConstructionScript->FindSCSNode(*Viewport.Value->DisplayDeviceName))
327                 Если (Cast<UDisplayClusterDisplayDeviceBaseComponent>(SCSNode->GetActualComponentTemplate(GenClass)))
329                   Записывает в bDisplayDeviceFound значение true
334               Если (!bDisplayDeviceFound && FindObjectFast<UDisplayClusterDisplayDeviceBaseComponent>(ActorOwner, *Viewport.Value->DisplayDeviceName))
337                 Записывает в bDisplayDeviceFound значение true
340               Если (!bDisplayDeviceFound)
342                 Вызывает MessageLog.Error( *LOCTEXT("DisplayDeviceNotFound", "Could not find display device component @@ for viewport @@.").ToString(), *Viewport.Value->DisplayDeviceName, Viewport.Value )
353       Если (Viewport.Value->ProjectionPolicy.Type.IsEmpty())
355         Вызывает MessageLog.Warning(*LOCTEXT("NoPolicyError", "No projection policy assigned to viewport @@.").ToString(), Viewport.Value)
359   Иначе
363     Если (!ClusterNode.Value->bRenderHeadless)
365       Вызывает MessageLog.Warning(*LOCTEXT("NoViewportsError", "Node @@ has no viewports. Please add a viewport.").ToString(), *ClusterNode.Key)
370   Если (ClusterNode.Value->bRenderHeadless && ClusterNode.Value->bIsFullscreen)
372     Вызывает MessageLog.Warning(*LOCTEXT("HeadlessFullscreen", "Node @@ has both 'headless' and 'fullscreen' flags set. It's not forbidden but make sure it's intentional as the backbuffer will have the desktop's size.").ToString(), *ClusterNode.Key)
376 Если (DCBlueprint && DCBlueprint->SimpleConstructionScript)
378   Объявляет — const TArray<USCS_Node*>& SCSNodes = Blueprint->SimpleConstructionScript->GetAllNodes();
381   Перебор — for (const USCS_Node* const SCSNode : SCSNodes)
383     Если (SCSNode && SCSNode->ComponentTemplate)
386       Объявляет — const UActorComponent* const ComponentTemplate = SCSNode->ComponentTemplate;
387       Если (const UDisplayClusterICVFXCameraComponent* const ICVFXCameraComponent = Cast<UDisplayClusterICVFXCameraComponent>(ComponentTemplate))
390         Объявляет — const FDisplayClusterConfigurationMediaICVFX& MediaSettings = ICVFXCameraComponent->CameraSettings.RenderSettings.Media;
391         Если (MediaSettings.bEnable && MediaSettings.SplitType == EDisplayClusterConfigurationMediaSplitType::UniformTiles)
393           Объявляет — const int32 TilesCount = MediaSettings.TiledSplitLayout.X * MediaSettings.TiledSplitLayout.Y;
394           Если (TilesCount < 2)
396             Вызывает MessageLog.Error(*LOCTEXT("MediaInvalidTilesLayout", "Camera @@ has invalid split layout.").ToString(), ICVFXCameraComponent)
398           Иначе
400             Цикл — for (int32 GroupIdx = 0; GroupIdx < MediaSettings.TiledMediaInputGroups.Num(); ++GroupIdx)
402               Объявляет — const FDisplayClusterConfigurationMediaTiledInputGroup& TiledInputGroup = MediaSettings.TiledMediaInputGroups[GroupIdx];
403               Если (TiledInputGroup.Tiles.Num() > TilesCount)
405                 Вызывает MessageLog.Error(*FText::Format(LOCTEXT("MediaInvalidTilesNum", "Camera @@ has invalid amount of tiles in the input group {0}."), FText::AsNumber(GroupIdx)).ToString(), ICVFXCameraComponent)
```

<a id="sym-804422"></a>

## FDisplayClusterConfiguratorKismetCompiler::CanCompile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 13 · prototype

```
bool FDisplayClusterConfiguratorKismetCompiler::CanCompile(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0805.md#sym-804407)

Комментарий исходника

```
IBlueprintCompiler interface
```

<a id="sym-804423"></a>

## FDisplayClusterConfiguratorKismetCompiler::Compile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 14 · prototype

```
void FDisplayClusterConfiguratorKismetCompiler::Compile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions,FCompilerResultsLog & Results)
```

[Разбор связанной реализации](symbols-0805.md#sym-804408)

<a id="sym-804424"></a>

## FDisplayClusterConfiguratorKismetCompiler::GetBlueprintTypesForClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 15 · prototype

```
bool FDisplayClusterConfiguratorKismetCompiler::GetBlueprintTypesForClass(UClass * ParentClass,UClass * & OutBlueprintClass,UClass * & OutBlueprintGeneratedClass) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804409)

<a id="sym-804425"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::FDisplayClusterConfiguratorKismetCompilerContext

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 24 · prototype

```
FDisplayClusterConfiguratorKismetCompilerContext::FDisplayClusterConfiguratorKismetCompilerContext(UBlueprint * InBlueprint,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompilerOptions)
```

[Разбор связанной реализации](symbols-0805.md#sym-804410)

<a id="sym-804426"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::SpawnNewClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 29 · prototype

```
void FDisplayClusterConfiguratorKismetCompilerContext::SpawnNewClass(const FString & NewClassName)
```

[Разбор связанной реализации](symbols-0805.md#sym-804411)

Комментарий исходника

```
FKismetCompilerContext interface
```

<a id="sym-804427"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::OnNewClassSet

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 30 · prototype

```
void FDisplayClusterConfiguratorKismetCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * ClassToUse)
```

[Разбор связанной реализации](symbols-0805.md#sym-804412)

<a id="sym-804428"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::PreCompile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 31 · prototype

```
void FDisplayClusterConfiguratorKismetCompilerContext::PreCompile()
```

[Разбор связанной реализации](symbols-0805.md#sym-804413)

<a id="sym-804429"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::PostCompile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 32 · prototype

```
void FDisplayClusterConfiguratorKismetCompilerContext::PostCompile()
```

[Разбор связанной реализации](symbols-0805.md#sym-804415)

<a id="sym-804430"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 33 · prototype

```
void FDisplayClusterConfiguratorKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(FSubobjectCollection & SubObjectsToSave,UBlueprintGeneratedClass * ClassToClean)
```

[Разбор связанной реализации](symbols-0805.md#sym-804416)

<a id="sym-804431"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::CopyTermDefaultsToDefaultObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 34 · prototype

```
void FDisplayClusterConfiguratorKismetCompilerContext::CopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

[Разбор связанной реализации](symbols-0805.md#sym-804418)

<a id="sym-804432"></a>

## FDisplayClusterConfiguratorKismetCompilerContext::ValidateConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorCompiler.h, строка 40 · prototype

```
void FDisplayClusterConfiguratorKismetCompilerContext::ValidateConfiguration()
```

[Разбор связанной реализации](symbols-0805.md#sym-804421)

Комментарий исходника

```
Preform pre compile time validation on Display Cluster data.
```

<a id="sym-804433"></a>

## FDisplayClusterConfiguratorBlueprintModeBase::FDisplayClusterConfiguratorBlueprintModeBase

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.cpp, строка 29 · function

```
FDisplayClusterConfiguratorBlueprintModeBase::FDisplayClusterConfiguratorBlueprintModeBase(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> EditorIn,FName EditorModeIn)
```

AST · строки 29–34

```
30 Инициализирует — : FBlueprintEditorApplicationMode(EditorIn, EditorModeIn, FDisplayClusterEditorModes::GetLocalizedMode, false)
33 Записывает в Editor значение EditorIn
```

<a id="sym-804434"></a>

## FDisplayClusterConfiguratorEditorConfigurationMode::FDisplayClusterConfiguratorEditorConfigurationMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.cpp, строка 36 · function

```
FDisplayClusterConfiguratorEditorConfigurationMode::FDisplayClusterConfiguratorEditorConfigurationMode(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> EditorIn)
```

AST · строки 36–57

```
37 Инициализирует — : FDisplayClusterConfiguratorBlueprintModeBase(EditorIn, FDisplayClusterEditorModes::DisplayClusterEditorConfigurationMode)
40 Записывает в TabLayout значение BuildDefaultLayout(FString(TEXT("DisplayClusterConfigurator_v1.1")))
42 Вызывает EditorTabFactories.RegisterFactory(MakeShared<FDisplayClusterViewClusterSummoner>(EditorIn))
43 Вызывает EditorTabFactories.RegisterFactory(MakeShared<FDisplayClusterViewOutputMappingSummoner>(EditorIn))
44 Вызывает EditorTabFactories.RegisterFactory(MakeShared<FDisplayClusterSCSViewportSummoner>(EditorIn))
45 Вызывает EditorTabFactories.RegisterFactory(MakeShared<FDisplayClusterSCSSummoner>(EditorIn))
47 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
49 Если (UToolMenu* Toolbar = EditorIn->RegisterModeToolbarIfUnregistered(GetModeName()))
51   Вызывает EditorIn->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
52   Вызывает EditorIn->GetToolbarBuilder()->AddBlueprintGlobalOptionsToolbar(Toolbar)
53   Вызывает EditorIn->GetToolbarBuilder()->AddDebuggingToolbar(Toolbar)
56 Вызывает EditorIn->GetConfiguratorToolbar()->AddModesToolbar(ToolbarExtender)
```

<a id="sym-804435"></a>

## FDisplayClusterConfiguratorEditorConfigurationMode::RegisterTabFactories

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.cpp, строка 59 · function

```
void FDisplayClusterConfiguratorEditorConfigurationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 59–70

```
61 Объявляет — TSharedPtr<FBlueprintEditor> BP = Editor.Pin();
63 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
66 Вызывает BP->PushTabFactories(CoreTabFactories)
67 Вызывает BP->PushTabFactories(EditorTabFactories)
68 Вызывает BP->PushTabFactories(BlueprintEditorOnlyTabFactories)
69 Вызывает BP->PushTabFactories(BlueprintEditorTabFactories)
```

<a id="sym-804436"></a>

## FDisplayClusterConfiguratorEditorConfigurationMode::PostActivateMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.cpp, строка 72 · function

```
void FDisplayClusterConfiguratorEditorConfigurationMode::PostActivateMode()
```

AST · строки 72–80

```
75 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> BP = StaticCastSharedPtr<FDisplayClusterConfiguratorBlueprintEditor>(MyBlueprintEditor.Pin());
76 Вызывает BP->RestoreLastEditedState()
77 Вызывает BP->SetupViewForBlueprintEditingMode()
79 Вызывает FApplicationMode::PostActivateMode()
```

<a id="sym-804437"></a>

## FDisplayClusterConfiguratorEditorConfigurationMode::BuildDefaultLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.cpp, строка 82 · function

```
TSharedPtr<FTabManager::FLayout> FDisplayClusterConfiguratorEditorConfigurationMode::BuildDefaultLayout(const FString & LayoutName)
```

AST · строки 82–154

```
84 Возвращает FTabManager::NewLayout(FName(LayoutName)) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) // Tree ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(.2f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.5f) ->AddTab(TabID_Scene, ETabState::OpenedTab) ->AddTab(FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab) ->SetForegroundTab(TabID_Scene) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.5f) ->AddTab(TabID_Cluster, ETabState::OpenedTab) ->SetHideTabWell(false) ) ) // Viewport and OutputMapping ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(.6f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(TabID_Viewport, ETabState::OpenedTab) ->AddTab("Document", ETabState::ClosedTab) ->SetForegroundTab(TabID_Viewport) ) ->Split ( FTabManager::NewStack() ->AddTab(TabID_OutputMapping, ETabState::OpenedTab) ->SetSizeCoefficient(0.5f) ->SetHideTabWell(false) ) ) // Details and Log ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.7f) ->AddTab(FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab) ->SetForegroundTab(FBlueprintEditorTabs::DetailsID) ->SetHideTabWell(false) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.3f) ->AddTab(FBlueprintEditorTabs::CompilerResultsID, ETabState::OpenedTab) ) ) )
```

<a id="sym-804438"></a>

## FDisplayClusterEditorModes::GetLocalizedMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.h, строка 17 · function

```
FText FDisplayClusterEditorModes::GetLocalizedMode(const FName InMode)
```

AST · строки 17–31

```
19 Объявляет — static TMap< FName, FText > LocModes;
21 Если (LocModes.Num() == 0)
23   Вызывает LocModes.Add(DisplayClusterEditorConfigurationMode, NSLOCTEXT("DisplayClusterEditorModes", "DisplayClusterEditorConfigurationMode", "Configuration"))
24   Вызывает LocModes.Add(DisplayClusterEditorGraphMode, NSLOCTEXT("DisplayClusterEditorModes", "DisplayClusterBlueprintMode", "Graph"))
27 Вызывает check(InMode != NAME_None)
28 Объявляет — const FText* OutDesc = LocModes.Find(InMode);
29 Вызывает check(OutDesc)
30 Возвращает *OutDesc
```

<a id="sym-804439"></a>

## FDisplayClusterEditorModes::FDisplayClusterEditorModes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.h, строка 33 · function

```
FDisplayClusterEditorModes::FDisplayClusterEditorModes()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-804440"></a>

## FDisplayClusterConfiguratorBlueprintModeBase::FDisplayClusterConfiguratorBlueprintModeBase

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.h, строка 46 · prototype

```
FDisplayClusterConfiguratorBlueprintModeBase::FDisplayClusterConfiguratorBlueprintModeBase(TSharedPtr<class FDisplayClusterConfiguratorBlueprintEditor> EditorIn,FName EditorModeIn)
```

[Разбор связанной реализации](symbols-0805.md#sym-804433)

<a id="sym-804441"></a>

## FDisplayClusterConfiguratorEditorConfigurationMode::FDisplayClusterConfiguratorEditorConfigurationMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.h, строка 56 · prototype

```
FDisplayClusterConfiguratorEditorConfigurationMode::FDisplayClusterConfiguratorEditorConfigurationMode(TSharedPtr<class FDisplayClusterConfiguratorBlueprintEditor> EditorIn)
```

[Разбор связанной реализации](symbols-0805.md#sym-804434)

<a id="sym-804442"></a>

## FDisplayClusterConfiguratorEditorConfigurationMode::RegisterTabFactories

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.h, строка 59 · prototype

```
void FDisplayClusterConfiguratorEditorConfigurationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0805.md#sym-804435)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-804443"></a>

## FDisplayClusterConfiguratorEditorConfigurationMode::PostActivateMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.h, строка 60 · prototype

```
void FDisplayClusterConfiguratorEditorConfigurationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-0805.md#sym-804436)

<a id="sym-804444"></a>

## FDisplayClusterConfiguratorEditorConfigurationMode::BuildDefaultLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorMode.h, строка 64 · prototype

```
TSharedPtr<FTabManager::FLayout> FDisplayClusterConfiguratorEditorConfigurationMode::BuildDefaultLayout(const FString & LayoutName)
```

[Разбор связанной реализации](symbols-0805.md#sym-804437)

<a id="sym-804445"></a>

## UDisplayClusterConfiguratorEditorSubsystem::ImportAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.cpp, строка 20 · function

```
UDisplayClusterBlueprint * UDisplayClusterConfiguratorEditorSubsystem::ImportAsset(UObject * InParent,const FName & InName,const FString & InFilename)
```

AST · строки 20–49

```
23 Объявляет — ADisplayClusterRootActor* RootActor = FDisplayClusterConfiguratorUtils::GenerateRootActorFromConfigFile(InFilename);
24 Если (!RootActor)
26   Возвращает nullptr
28 Записывает в RootActor->PreviewNodeId значение DisplayClusterConfigurationStrings::gui::preview::PreviewNodeNone
30 Объявляет — UDisplayClusterBlueprint* NewBlueprint = FDisplayClusterConfiguratorUtils::CreateBlueprintFromRootActor(RootActor, InName, InParent);
31 Если (NewBlueprint == nullptr)
33   Возвращает nullptr
35 Вызывает NewBlueprint->LastEditedDocuments.Reset()
37 Объявляет — const UDisplayClusterConfigurationData* OriginalConfigData = RootActor->GetConfigData();
38 Вызывает check(OriginalConfigData)
40 Объявляет — UDisplayClusterConfigurationData* ConfigData = CastChecked<UDisplayClusterConfigurationData>(StaticDuplicateObject(OriginalConfigData, NewBlueprint));
41 Записывает в ConfigData->ImportedPath значение InFilename
43 Вызывает NewBlueprint->SetConfigData(ConfigData, true)
45 Вызывает FDisplayClusterConfiguratorVersionUtils::SetToLatestVersion(NewBlueprint)
46 Вызывает FKismetEditorUtilities::CompileBlueprint(NewBlueprint)
48 Возвращает NewBlueprint
```

<a id="sym-804446"></a>

## UDisplayClusterConfiguratorEditorSubsystem::ReimportAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.cpp, строка 51 · function

```
bool UDisplayClusterConfiguratorEditorSubsystem::ReimportAsset(UDisplayClusterBlueprint * InBlueprint)
```

AST · строки 51–61

```
53 Если (InBlueprint != nullptr)
55   Объявляет — UDisplayClusterConfigurationData* ConfigData = InBlueprint->GetConfig();
56   Вызывает check(ConfigData)
57   Возвращает ReloadConfig(InBlueprint, ConfigData->ImportedPath) != nullptr
60 Возвращает false
```

<a id="sym-804447"></a>

## UDisplayClusterConfiguratorEditorSubsystem::ReloadConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.cpp, строка 63 · function

```
UDisplayClusterConfigurationData * UDisplayClusterConfiguratorEditorSubsystem::ReloadConfig(UDisplayClusterBlueprint * InBlueprint,const FString & InConfigPath)
```

AST · строки 63–99

```
65 Если (InBlueprint != nullptr)
67   Объявляет — FString ReimportPath = InConfigPath;
69   Объявляет — UDisplayClusterConfigurationData* NewConfig = IDisplayClusterConfiguration::Get().LoadConfig(InConfigPath);
70   Если (NewConfig)
72     Объявляет — bool bIsAssetBeingEdited = false;
73     Если (FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(InBlueprint))
76       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(InBlueprint)
77       Записывает в bIsAssetBeingEdited значение true
80     Записывает в NewConfig->PathToConfig значение ReimportPath
81     Записывает в NewConfig->ImportedPath значение ReimportPath
82     Объявляет — UDisplayClusterConfigurationData* NewConfigData = Cast<UDisplayClusterConfigurationData>(StaticDuplicateObject(NewConfig, InBlueprint));
83     Вызывает InBlueprint->SetConfigData(NewConfigData, true)
86     Вызывает FKismetEditorUtilities::CompileBlueprint(InBlueprint)
88     Если (bIsAssetBeingEdited)
91       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InBlueprint)
94     Возвращает NewConfig
98 Возвращает nullptr
```

<a id="sym-804448"></a>

## UDisplayClusterConfiguratorEditorSubsystem::SaveConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.cpp, строка 101 · function

```
bool UDisplayClusterConfiguratorEditorSubsystem::SaveConfig(UDisplayClusterConfigurationData * InConfiguratorEditorData,const FString & InConfigPath)
```

AST · строки 101–110

```
103 Если (InConfiguratorEditorData)
105   Записывает в InConfiguratorEditorData->PathToConfig значение InConfigPath
106   Возвращает IDisplayClusterConfiguration::Get().SaveConfig(InConfiguratorEditorData, InConfigPath)
109 Возвращает false
```

<a id="sym-804449"></a>

## UDisplayClusterConfiguratorEditorSubsystem::ConfigAsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.cpp, строка 112 · function

```
bool UDisplayClusterConfiguratorEditorSubsystem::ConfigAsString(UDisplayClusterConfigurationData * InConfiguratorEditorData,FString & OutString) const
```

AST · строки 112–115

```
114 Возвращает IDisplayClusterConfiguration::Get().ConfigAsString(InConfiguratorEditorData, OutString)
```

<a id="sym-804450"></a>

## UDisplayClusterConfiguratorEditorSubsystem::RenameAssets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.cpp, строка 117 · function

```
bool UDisplayClusterConfiguratorEditorSubsystem::RenameAssets(const TWeakObjectPtr<UObject> & InAsset,const FString & InNewPackagePath,const FString & InNewName)
```

AST · строки 117–128

```
119 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
121 Объявляет — TArray<FAssetRenameData> RenameData;
123 Вызывает RenameData.Add(FAssetRenameData(InAsset, InNewPackagePath, InNewName))
125 Вызывает AssetToolsModule.Get().RenameAssetsWithDialog(RenameData)
127 Возвращает true
```

<a id="sym-804451"></a>

## UDisplayClusterConfiguratorEditorSubsystem::ImportAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.h, строка 20 · prototype

```
UDisplayClusterBlueprint * UDisplayClusterConfiguratorEditorSubsystem::ImportAsset(UObject * InParent,const FName & InName,const FString & InFilename)
```

[Разбор связанной реализации](symbols-0805.md#sym-804445)

<a id="sym-804452"></a>

## UDisplayClusterConfiguratorEditorSubsystem::ReimportAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.h, строка 22 · prototype

```
bool UDisplayClusterConfiguratorEditorSubsystem::ReimportAsset(UDisplayClusterBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0805.md#sym-804446)

<a id="sym-804453"></a>

## UDisplayClusterConfiguratorEditorSubsystem::ReloadConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.h, строка 24 · prototype

```
UDisplayClusterConfigurationData * UDisplayClusterConfiguratorEditorSubsystem::ReloadConfig(UDisplayClusterBlueprint * InBlueprint,const FString & InConfigPath)
```

[Разбор связанной реализации](symbols-0805.md#sym-804447)

<a id="sym-804454"></a>

## UDisplayClusterConfiguratorEditorSubsystem::RenameAssets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.h, строка 26 · prototype

```
bool UDisplayClusterConfiguratorEditorSubsystem::RenameAssets(const TWeakObjectPtr<UObject> & InAsset,const FString & InNewPackagePath,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0805.md#sym-804450)

<a id="sym-804455"></a>

## UDisplayClusterConfiguratorEditorSubsystem::SaveConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.h, строка 28 · prototype

```
bool UDisplayClusterConfiguratorEditorSubsystem::SaveConfig(UDisplayClusterConfigurationData * InConfiguratorEditorData,const FString & InConfigPath)
```

[Разбор связанной реализации](symbols-0805.md#sym-804448)

<a id="sym-804456"></a>

## UDisplayClusterConfiguratorEditorSubsystem::ConfigAsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorEditorSubsystem.h, строка 31 · prototype

```
bool UDisplayClusterConfiguratorEditorSubsystem::ConfigAsString(UDisplayClusterConfigurationData * InConfiguratorEditorData,FString & OutString) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804449)

Комментарий исходника

```
Convert configuration to string
```

<a id="sym-804457"></a>

## UDisplayClusterConfiguratorFactory::UDisplayClusterConfiguratorFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 33 · function

```
UDisplayClusterConfiguratorFactory::UDisplayClusterConfiguratorFactory()
```

AST · строки 33–49

```
35 Записывает в SupportedClass значение UDisplayClusterBlueprint::StaticClass()
36 Записывает в ParentClass значение ADisplayClusterRootActor::StaticClass()
38 Вызывает Formats.Add(FString(DisplayClusterConfigurationStrings::file::FileExtJson) + TEXT(";Config"))
40 Записывает в bCreateNew значение true
41 Записывает в bEditorImport значение true
42 Записывает в bEditAfterNew значение true
46 Записывает в bIsConfigureNewAssetRequest значение false
47 Записывает в OnConfigureNewAssetRequestHandle значение FEditorDelegates::OnConfigureNewAssetProperties.AddUObject(this, &UDisplayClusterConfiguratorFactory::OnConfigureNewAssetRequest)
```

<a id="sym-804458"></a>

## UDisplayClusterConfiguratorFactory::~UDisplayClusterConfiguratorFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 51 · function

```
UDisplayClusterConfiguratorFactory::~UDisplayClusterConfiguratorFactory()
```

AST · строки 51–57

```
53 Если (OnConfigureNewAssetRequestHandle.IsValid())
55   Вызывает FEditorDelegates::OnConfigureNewAssetProperties.Remove(OnConfigureNewAssetRequestHandle)
```

<a id="sym-804459"></a>

## UDisplayClusterConfiguratorFactory::ConfigureProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 59 · function

```
bool UDisplayClusterConfiguratorFactory::ConfigureProperties()
```

AST · строки 59–88

```
61 Если (!bIsConfigureNewAssetRequest)
64   Возвращает UFactory::ConfigureProperties()
67 Записывает в BlueprintToCopy значение nullptr
69 Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
70 Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame.GetParentWindow();
72 Объявляет — TSharedRef<SDisplayClusterConfiguratorNewBlueprintDialog> NewSystemDialog = SNew(SDisplayClusterConfiguratorNewBlueprintDialog);
73 Вызывает FSlateApplication::Get().AddModalWindow(NewSystemDialog, ParentWindow)
75 Если (NewSystemDialog->GetUserConfirmedSelection() == false)
78   Возвращает false
81 Объявляет — const TOptional<FAssetData> SelectedAsset = NewSystemDialog->GetSelectedSystemAsset();
82 Если (SelectedAsset.IsSet())
84   Записывает в BlueprintToCopy значение Cast<UDisplayClusterBlueprint>(SelectedAsset->GetAsset())
87 Возвращает true
```

<a id="sym-804460"></a>

## UDisplayClusterConfiguratorFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 90 · function

```
UObject * UDisplayClusterConfiguratorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 90–126

```
93 Вызывает check(Class->IsChildOf(UDisplayClusterBlueprint::StaticClass()))
95 Если (!ParentClass || !FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass) || !ParentClass->IsChildOf(ADisplayClusterRootActor::StaticClass()))
97   Объявляет — FFormatNamedArguments Args;
98   Вызывает Args.Add(TEXT("ClassName"), (ParentClass != nullptr) ? FText::FromString(ParentClass->GetName()) : LOCTEXT("Null", "(null)"))
99   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("CannotCreateDisplayClusterBlueprint", "Cannot create a Display Cluster Blueprint based on the class '{ClassName}'."), Args))
100   Возвращает nullptr
103 Объявляет — UDisplayClusterBlueprint* NewBP = nullptr;
105 Если (BlueprintToCopy)
107   Записывает в NewBP значение CastChecked<UDisplayClusterBlueprint>(StaticDuplicateObject(BlueprintToCopy, InParent, Name))
109 Иначе
111   Записывает в NewBP значение CastChecked<UDisplayClusterBlueprint>( FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, EBlueprintType::BPTYPE_Normal, UDisplayClusterBlueprint::StaticClass(), UDisplayClusterBlueprintGeneratedClass::StaticClass(), CallingContext))
120   Вызывает SetupNewBlueprint(NewBP)
123 Вызывает FKismetEditorUtilities::CompileBlueprint(NewBP)
125 Возвращает NewBP
```

<a id="sym-804461"></a>

## UDisplayClusterConfiguratorFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 128 · function

```
UObject * UDisplayClusterConfiguratorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–132

```
131 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-804462"></a>

## UDisplayClusterConfiguratorFactory::DoesSupportClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 134 · function

```
bool UDisplayClusterConfiguratorFactory::DoesSupportClass(UClass * Class)
```

AST · строки 134–137

```
136 Возвращает Class == UDisplayClusterBlueprint::StaticClass()
```

<a id="sym-804463"></a>

## UDisplayClusterConfiguratorFactory::ResolveSupportedClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 139 · function

```
UClass * UDisplayClusterConfiguratorFactory::ResolveSupportedClass()
```

Возвращает результат ADisplayClusterRootActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает ADisplayClusterRootActor::StaticClass()
```

<a id="sym-804464"></a>

## UDisplayClusterConfiguratorFactory::FactoryCreateFile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 144 · function

```
UObject * UDisplayClusterConfiguratorFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const FString & InFilename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 144–151

```
146 Объявляет — UDisplayClusterConfiguratorEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UDisplayClusterConfiguratorEditorSubsystem>();
147 Вызывает check(EditorSubsystem)
149 Объявляет — UDisplayClusterBlueprint* NewBlueprint = EditorSubsystem->ImportAsset(InParent, InName, InFilename);
150 Возвращает NewBlueprint
```

<a id="sym-804465"></a>

## UDisplayClusterConfiguratorFactory::GetDefaultNewAssetName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 153 · function

```
FString UDisplayClusterConfiguratorFactory::GetDefaultNewAssetName() const
```

AST · строки 153–162

```
155 Если (BlueprintToCopy)
157   Объявляет — const FName UniqueName = FDisplayClusterConfiguratorUtils::CreateUniqueName(BlueprintToCopy->GetFName(), BlueprintToCopy->GetClass(), BlueprintToCopy->GetPackage());
158   Возвращает UniqueName.ToString()
161 Возвращает FString(TEXT("nDisplayConfig"))
```

<a id="sym-804466"></a>

## UDisplayClusterConfiguratorFactory::GetMenuCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 164 · function

```
uint32 UDisplayClusterConfiguratorFactory::GetMenuCategories() const
```

AST · строки 164–168

```
166 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
167 Возвращает AssetTools.FindAdvancedAssetCategory("VirtualProduction")
```

<a id="sym-804467"></a>

## UDisplayClusterConfiguratorFactory::SetupNewBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 170 · function

```
void UDisplayClusterConfiguratorFactory::SetupNewBlueprint(UDisplayClusterBlueprint * NewBlueprint)
```

AST · строки 170–209

```
172 Вызывает check(NewBlueprint)
174 Вызывает FDisplayClusterConfiguratorVersionUtils::SetToLatestVersion(NewBlueprint)
176 Объявляет — UDisplayClusterConfigurationData* NewConfigData = UDisplayClusterConfigurationData::CreateNewConfigData();
178 Если (ensure(NewConfigData && NewConfigData->Cluster))
180   Ветка препроцессора — #if PLATFORM_WINDOWS
182     Записывает в NewConfigData->Cluster->Sync.RenderSyncPolicy.Type значение DisplayClusterConfigurationStrings::config::cluster::render_sync::Nvidia
186   Записывает в NewConfigData->RenderFrameSettings.ClusterICVFXOuterViewportBufferRatioMult значение 0.66f
189 Вызывает NewBlueprint->SetConfigData(NewConfigData)
191 Вызывает check(NewBlueprint->GeneratedClass)
192 Объявляет — UClass* SuperClass = NewBlueprint->GeneratedClass->GetSuperClass();
193 Вызывает check(SuperClass)
196 Если (SuperClass == ADisplayClusterRootActor::StaticClass())
200   Объявляет — USCS_Node* NewNode = NewBlueprint->SimpleConstructionScript->CreateNode(UDisplayClusterScreenComponent::StaticClass(), *FDisplayClusterConfiguratorUtils::FormatNDisplayComponentName(UDisplayClusterScreenComponent::StaticClass()));
202   Объявляет — UDisplayClusterScreenComponent* ComponentTemplate = CastChecked<UDisplayClusterScreenComponent>(NewNode->GetActualComponentTemplate(NewBlueprint->GetGeneratedClass()));
203   Вызывает ComponentTemplate->SetRelativeLocation(FVector(100.f, 0.f, 50.f))
204   Вызывает NewBlueprint->SimpleConstructionScript->AddNode(NewNode)
208 Вызывает SetupInitialBlueprintDocuments(NewBlueprint)
```

<a id="sym-804468"></a>

## UDisplayClusterConfiguratorFactory::SetupInitialBlueprintDocuments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 211 · function

```
void UDisplayClusterConfiguratorFactory::SetupInitialBlueprintDocuments(UDisplayClusterBlueprint * NewBlueprint)
```

AST · строки 211–220

```
213 Вызывает NewBlueprint->LastEditedDocuments.Reset()
216 Если (UEdGraph* EventGraph = FindObject<UEdGraph>(NewBlueprint, *UEdGraphSchema_K2::GN_EventGraph.ToString()))
218   Вызывает NewBlueprint->LastEditedDocuments.Add(EventGraph)
```

<a id="sym-804469"></a>

## UDisplayClusterConfiguratorFactory::OnConfigureNewAssetRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 222 · function

```
void UDisplayClusterConfiguratorFactory::OnConfigureNewAssetRequest(UFactory * InFactory)
```

AST · строки 222–228

```
224 Если (InFactory == this)
226   Записывает в bIsConfigureNewAssetRequest значение true
```

<a id="sym-804470"></a>

## UDisplayClusterConfiguratorReimportFactory::UDisplayClusterConfiguratorReimportFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 231 · function

```
UDisplayClusterConfiguratorReimportFactory::UDisplayClusterConfiguratorReimportFactory()
```

AST · строки 231–236

```
233 Записывает в SupportedClass значение UDisplayClusterBlueprint::StaticClass()
235 Записывает в bCreateNew значение false
```

<a id="sym-804471"></a>

## UDisplayClusterConfiguratorReimportFactory::CanReimport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 238 · function

```
bool UDisplayClusterConfiguratorReimportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 238–253

```
240 Если (UDisplayClusterBlueprint* Blueprint = Cast<UDisplayClusterBlueprint>(Obj))
242   Если (UDisplayClusterConfigurationData* ConfigData = Blueprint->GetConfig())
244     Объявляет — const FString& Path = ConfigData->ImportedPath;
245     Если (!Path.IsEmpty())
247       Вызывает OutFilenames.Add(Path)
248       Возвращает true
252 Возвращает false
```

<a id="sym-804472"></a>

## UDisplayClusterConfiguratorReimportFactory::SetReimportPaths

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 255 · function

```
void UDisplayClusterConfiguratorReimportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 255–265

```
257 Если (UDisplayClusterBlueprint* Blueprint = Cast<UDisplayClusterBlueprint>(Obj))
259   Вызывает check(NewReimportPaths.Num() > 0)
260   Вызывает Blueprint->SetConfigPath(NewReimportPaths[0])
261   Объявляет — UDisplayClusterConfigurationData* ConfigData = Blueprint->GetConfig();
262   Вызывает check(ConfigData)
263   Записывает в ConfigData->ImportedPath значение NewReimportPaths[0]
```

<a id="sym-804473"></a>

## UDisplayClusterConfiguratorReimportFactory::Reimport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 267 · function

```
EReimportResult::Type UDisplayClusterConfiguratorReimportFactory::Reimport(UObject * Obj)
```

AST · строки 267–281

```
269 Если (!Obj || !Obj->IsA(UDisplayClusterBlueprint::StaticClass()))
271   Возвращает EReimportResult::Failed
274 Объявляет — UDisplayClusterConfiguratorEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UDisplayClusterConfiguratorEditorSubsystem>();
275 Если (EditorSubsystem != nullptr && EditorSubsystem->ReimportAsset(Cast<UDisplayClusterBlueprint>(Obj)))
277   Возвращает EReimportResult::Succeeded
280 Возвращает EReimportResult::Failed
```

<a id="sym-804474"></a>

## UDisplayClusterConfiguratorReimportFactory::GetPriority

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorFactory.cpp, строка 283 · function

```
int32 UDisplayClusterConfiguratorReimportFactory::GetPriority() const
```

AST · строки 283–286

```
285 Возвращает ImportPriority
```

<a id="sym-804475"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(DisplayClusterConfiguratorLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-804476"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(DisplayClusterConfiguratorLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-804477"></a>

## FDisplayClusterConfiguratorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 82 · function

```
void FDisplayClusterConfiguratorModule::StartupModule()
```

AST · строки 82–133

```
84 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FDisplayClusterConfiguratorModule::OnPostEngineInit)
86 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
95 Объявляет — FProperty* Property = FindFProperty<FProperty>(UDisplayClusterConfigurationCluster::StaticClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationCluster, Nodes));
96 Вызывает Property->ClearPropertyFlags(CPF_EditConst)
100 Объявляет — FProperty* Property = FindFProperty<FProperty>(UDisplayClusterConfigurationClusterNode::StaticClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, Viewports));
101 Вызывает Property->ClearPropertyFlags(CPF_EditConst)
104 Вызывает AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
105 Вызывает RegisterAssetTypeAction(AssetTools, MakeShareable(new FDisplayClusterConfiguratorActorAssetTypeActions(EAssetTypeCategories::None)))
107 Вызывает RegisterCustomLayouts()
108 Вызывает RegisterSettings()
109 Вызывает RegisterSectionMappings()
111 Вызывает FDisplayClusterConfiguratorStyle::Get()
113 Вызывает FDisplayClusterConfiguratorCommands::Register()
114 Вызывает FDisplayClusterConfiguratorOutputMappingCommands::Register()
116 Записывает в ToolbarExtensions значение MakeShared<FDisplayClusterConfiguratorToolbarExtensions>()
117 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
118 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
121 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>(KISMET_COMPILER_MODULENAME);
122 Вызывает KismetCompilerModule.GetCompilers().Add(&BlueprintCompiler)
125 Вызывает FKismetCompilerContext::RegisterCompilerForBP(UDisplayClusterBlueprint::StaticClass(), &FDisplayClusterConfiguratorModule::GetCompilerForDisplayClusterBP)
127 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
128 Если (Settings->bUpdateAssetsOnStartup)
130   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
131   Записывает в FilesLoadedHandle значение AssetRegistryModule.Get().OnFilesLoaded().AddStatic(&FDisplayClusterConfiguratorVersionUtils::UpdateBlueprintsToNewVersion)
```

<a id="sym-804478"></a>

## FDisplayClusterConfiguratorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 135 · function

```
void FDisplayClusterConfiguratorModule::ShutdownModule()
```

AST · строки 135–170

```
137 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
139 Если (FAssetToolsModule* AssetTools = FModuleManager::GetModulePtr<FAssetToolsModule>("AssetTools"))
141   Цикл — for (int32 IndexAction = 0; IndexAction < CreatedAssetTypeActions.Num(); ++IndexAction)
143     Вызывает AssetTools->Get().UnregisterAssetTypeActions(CreatedAssetTypeActions[IndexAction].ToSharedRef())
147 Вызывает UnregisterSettings()
148 Вызывает UnregisterCustomLayouts()
149 Вызывает UnregisterSectionMappings()
151 Вызывает ToolbarExtensions->UnregisterToolbarExtensions()
152 Вызывает ToolbarExtensions.Reset()
154 Вызывает MenuExtensibilityManager.Reset()
155 Вызывает ToolBarExtensibilityManager.Reset()
157 Если (GEditor)
159   Вызывает FDisplayClusterConfiguratorBlueprintEditor::UnregisterPanelExtensionFactory()
162 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::GetModuleChecked<IKismetCompilerInterface>("KismetCompiler");
163 Вызывает KismetCompilerModule.GetCompilers().Remove(&BlueprintCompiler)
165 Если (FilesLoadedHandle.IsValid() && FModuleManager::Get().IsModuleLoaded("AssetRegistry"))
167   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
168   Вызывает AssetRegistryModule.Get().OnFilesLoaded().Remove(FilesLoadedHandle)
```

<a id="sym-804479"></a>

## FDisplayClusterConfiguratorModule::OnPostEngineInit

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 172 · function

```
void FDisplayClusterConfiguratorModule::OnPostEngineInit()
```

AST · строки 172–180

```
174 Если (GEditor)
176   Вызывает FDisplayClusterConfiguratorBlueprintEditor::RegisterPanelExtensionFactory()
179 Вызывает ToolbarExtensions->RegisterToolbarExtensions()
```

<a id="sym-804480"></a>

## FDisplayClusterConfiguratorModule::GetCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 182 · function

```
const FDisplayClusterConfiguratorCommands & FDisplayClusterConfiguratorModule::GetCommands() const
```

Возвращает результат FDisplayClusterConfiguratorCommands::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182–185

```
184 Возвращает FDisplayClusterConfiguratorCommands::Get()
```

<a id="sym-804481"></a>

## FDisplayClusterConfiguratorModule::RegisterAssetTypeAction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 187 · function

```
void FDisplayClusterConfiguratorModule::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

AST · строки 187–192

```
190 Вызывает AssetTools.RegisterAssetTypeActions(Action)
191 Вызывает CreatedAssetTypeActions.Add(Action)
```

<a id="sym-804482"></a>

## FDisplayClusterConfiguratorModule::RegisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 194 · function

```
void FDisplayClusterConfiguratorModule::RegisterSettings()
```

AST · строки 194–203

```
196 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
198   Вызывает SettingsModule->RegisterSettings("Editor", "Plugins", "nDisplayEditor", LOCTEXT("nDisplayEditorName", "nDisplay Editor"), LOCTEXT("nDisplayEditorDescription", "Configure settings for the nDisplay Editor."), GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>())
```

<a id="sym-804483"></a>

## FDisplayClusterConfiguratorModule::UnregisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 205 · function

```
void FDisplayClusterConfiguratorModule::UnregisterSettings()
```

AST · строки 205–211

```
207 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
209   Вызывает SettingsModule->UnregisterSettings("Editor", "Plugins", "nDisplayEditor")
```

<a id="sym-804484"></a>

## FDisplayClusterConfiguratorModule::RegisterCustomLayouts

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 213 · function

```
void FDisplayClusterConfiguratorModule::RegisterCustomLayouts()
```

AST · строки 213–258

```
215 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
220 Вызывает REGISTER_OBJECT_LAYOUT(ADisplayClusterRootActor, FDisplayClusterRootActorDetailsCustomization)
221 Вызывает REGISTER_OBJECT_LAYOUT(UDisplayClusterConfigurationData, FDisplayClusterConfiguratorDataDetailsCustomization)
222 Вызывает REGISTER_OBJECT_LAYOUT(UDisplayClusterConfigurationCluster, FDisplayClusterConfiguratorClusterDetailsCustomization)
223 Вызывает REGISTER_OBJECT_LAYOUT(UDisplayClusterConfigurationClusterNode, FDisplayClusterConfiguratorBaseDetailCustomization)
224 Вызывает REGISTER_OBJECT_LAYOUT(UDisplayClusterConfigurationViewport, FDisplayClusterConfiguratorViewportDetailsCustomization)
225 Вызывает REGISTER_OBJECT_LAYOUT(UDisplayClusterScreenComponent, FDisplayClusterConfiguratorScreenDetailsCustomization)
226 Вызывает REGISTER_OBJECT_LAYOUT(UDisplayClusterCameraComponent, FDisplayClusterCameraComponentDetailsCustomization)
227 Вызывает REGISTER_OBJECT_LAYOUT(UDisplayClusterICVFXCameraComponent, FDisplayClusterICVFXCameraComponentDetailsCustomization)
232 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationICVFX_VisibilityList, FDisplayClusterConfiguratorBaseTypeCustomization)
233 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterEditorPropertyReference, FDisplayClusterEditorPropertyReferenceTypeCustomization)
234 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationProjection, FDisplayClusterConfiguratorProjectionCustomization)
235 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationRenderSyncPolicy, FDisplayClusterConfiguratorRenderSyncPolicyCustomization)
236 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationInputSyncPolicy, FDisplayClusterConfiguratorInputSyncPolicyCustomization)
237 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationExternalImage, FDisplayClusterConfiguratorExternalImageTypeCustomization)
238 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterComponentRef, FDisplayClusterConfiguratorBaseTypeCustomization)
239 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationOCIOProfile, FDisplayClusterConfiguratorOCIOProfileCustomization)
240 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationViewport_PerViewportColorGrading, FDisplayClusterConfiguratorPerViewportColorGradingCustomization)
241 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationViewport_PerNodeColorGrading, FDisplayClusterConfiguratorPerNodeColorGradingCustomization)
242 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationPostRender_GenerateMips, FDisplayClusterConfiguratorGenerateMipsCustomization)
243 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationClusterItemReferenceList, FDisplayClusterConfiguratorClusterReferenceListCustomization)
244 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationViewport_RemapData, FDisplayClusterConfiguratorViewportRemapCustomization)
245 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationRectangle, FDisplayClusterConfiguratorRectangleCustomization)
246 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationMediaICVFX, FDCConfiguratorICVFXMediaCustomization)
247 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationMediaNodeBackbuffer, FDCConfiguratorClusterNodeMediaCustomization)
248 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationMediaViewport, FDCConfiguratorViewportMediaCustomization)
249 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationMediaUniformTileInput, FDisplayClusterConfiguratorMediaInputTileCustomization)
250 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationMediaUniformTileOutput, FDisplayClusterConfiguratorMediaOutputTileCustomization)
251 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationMediaInput, FDisplayClusterConfiguratorMediaFullFrameInputCustomization)
252 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationMediaOutput, FDisplayClusterConfiguratorMediaFullFrameOutputCustomization)
253 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationMediaInputGroup, FDisplayClusterConfiguratorMediaFullFrameInputCustomization)
254 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationMediaOutputGroup, FDisplayClusterConfiguratorMediaFullFrameOutputCustomization)
255 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationViewport_ColorGradingSettings, FDCConfiguratorColorGradingSettingsCustomization)
256 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, FDCConfiguratorWhiteBalanceCustomization)
257 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterConfigurationUpscalerSettings, FDisplayClusterConfigurationUpscalerSettingsDetailCustomization)
```

<a id="sym-804485"></a>

## FDisplayClusterConfiguratorModule::UnregisterCustomLayouts

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 260 · function

```
void FDisplayClusterConfiguratorModule::UnregisterCustomLayouts()
```

AST · строки 260–275

```
262 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
264 Перебор — for (const FName& LayoutName : RegisteredClassLayoutNames)
266   Вызывает PropertyModule.UnregisterCustomClassLayout(LayoutName)
269 Перебор — for (const FName& LayoutName : RegisteredPropertyLayoutNames)
271   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(LayoutName)
274 Вызывает RegisteredPropertyLayoutNames.Empty()
```

<a id="sym-804486"></a>

## FDisplayClusterConfiguratorModule::RegisterSectionMappings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 277 · function

```
void FDisplayClusterConfiguratorModule::RegisterSectionMappings()
```

AST · строки 277–410

```
279 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
283 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ViewportsCategory, LOCTEXT("Viewports", "Viewports"));
285 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ViewportsCategory)
288 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::InCameraVFXCategory, LOCTEXT("InCameraVFXCategoryLabel", "In-Camera VFX"));
290 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::InCameraVFXCategory)
293 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ColorGradingCategory, LOCTEXT("Color Grading", "Color Grading"));
295 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ColorGradingCategory)
298 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::OCIOCategory, LOCTEXT("OCIO", "OCIO"));
300 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::OCIOCategory)
303 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ExposureCategory, LOCTEXT("Exposure", "Exposure"));
305 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ExposureCategory)
308 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::LightcardCategory, LOCTEXT("Light Cards", "Light Cards"));
310 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::LightcardCategory)
313 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::PreviewCategory, LOCTEXT("Preview", "Preview"));
315 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::PreviewCategory)
320 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::InnerFrustumCategory, LOCTEXT("InnerFrustumCategoryLabel", "Inner Frustum"));
322 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::InnerFrustumCategory)
325 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ICVFXCameraCategory, LOCTEXT("InnerFrustumCameraSectionLabel", "Camera"));
327 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ICVFXCameraCategory)
328 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ICVFXCameraCategoryOrig)
331 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::CameraColorGradingCategory, LOCTEXT("InnerFrustumColorGradingLabel", "Color Grading"));
333 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::CameraColorGradingCategory)
334 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::CameraColorGradingCategoryOrig)
337 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::OCIOCategory, LOCTEXT("OCIO", "OCIO"));
339 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::OCIOCategory)
342 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::MediaCategory, LOCTEXT("Media", "Media"));
344 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::MediaCategory)
347 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ChromaKeyCategory, LOCTEXT("Chromakey", "Chromakey"));
349 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ChromaKeyCategory)
354 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ViewPointStereoCategory, LOCTEXT("ViewPointStereoSectionLabel", "Stereo"));
356 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ViewPointStereoCategory)
359 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ViewPointCameraPostProcessCategory, LOCTEXT("ViewPointCameraPostProcessSectionLabel", "Camera Settings"));
361 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ViewPointCameraPostProcessCategory)
366 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterInFrustumFitCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ViewPointInFrustumProjectionCategory, LOCTEXT("ViewPointInFrustumProjectionSectionLabel", "Frustum Fit"));
368 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ViewPointInFrustumProjectionCategory)
373 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterConfigurationClusterNode::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::NetworkCategory, LOCTEXT("ClusterNodeNetworkSectionLabel", "Network"));
375 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::NetworkCategory)
378 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterConfigurationClusterNode::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ConfigurationCategory, LOCTEXT("ClusterNodeConfigurationSectionLabel", "Configuration"));
380 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ConfigurationCategory)
383 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterConfigurationClusterNode::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::MediaCategory, LOCTEXT("ClusterNodeMediaSectionLabel", "Media"));
385 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::MediaCategory)
390 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterConfigurationViewport::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ConfigurationCategory, LOCTEXT("ViewportConfigurationSectionLabel", "Configuration"));
392 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::ConfigurationCategory)
395 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterConfigurationViewport::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::MediaCategory, LOCTEXT("ViewportMediaSectionLabel", "Media"));
397 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::MediaCategory)
400 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterConfigurationViewport::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::PreviewCategory, LOCTEXT("ViewportPreviewSectionLabel", "Preview"));
402 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::PreviewCategory)
405 Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(UDisplayClusterConfigurationViewport::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::RenderingCategory, LOCTEXT("ViewportRenderingSectionLabel", "Rendering"));
407 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::RenderingCategory)
408 Вызывает Section->AddCategory(DisplayClusterConfigurationStrings::categories::StereoCategory)
```

<a id="sym-804487"></a>

## FDisplayClusterConfiguratorModule::UnregisterSectionMappings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 412 · function

```
void FDisplayClusterConfiguratorModule::UnregisterSectionMappings()
```

AST · строки 412–453

```
414 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor") && FSlateApplication::IsInitialized())
416   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
419   Вызывает PropertyModule.RemoveSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ViewportsCategory)
420   Вызывает PropertyModule.RemoveSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::InCameraVFXCategory)
421   Вызывает PropertyModule.RemoveSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ColorGradingCategory)
422   Вызывает PropertyModule.RemoveSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::OCIOCategory)
423   Вызывает PropertyModule.RemoveSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ExposureCategory)
424   Вызывает PropertyModule.RemoveSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::LightcardCategory)
425   Вызывает PropertyModule.RemoveSection(ADisplayClusterRootActor::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::PreviewCategory)
428   Вызывает PropertyModule.RemoveSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::InnerFrustumCategory)
429   Вызывает PropertyModule.RemoveSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ICVFXCameraCategory)
430   Вызывает PropertyModule.RemoveSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::CameraColorGradingCategory)
431   Вызывает PropertyModule.RemoveSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::OCIOCategory)
432   Вызывает PropertyModule.RemoveSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::MediaCategory)
433   Вызывает PropertyModule.RemoveSection(UDisplayClusterICVFXCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ChromaKeyCategory)
436   Вызывает PropertyModule.RemoveSection(UDisplayClusterCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ViewPointStereoCategory)
437   Вызывает PropertyModule.RemoveSection(UDisplayClusterCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ViewPointCameraPostProcessCategory)
440   Вызывает PropertyModule.RemoveSection(UDisplayClusterInFrustumFitCameraComponent::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ViewPointInFrustumProjectionCategory)
443   Вызывает PropertyModule.RemoveSection(UDisplayClusterConfigurationClusterNode::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::NetworkCategory)
444   Вызывает PropertyModule.RemoveSection(UDisplayClusterConfigurationClusterNode::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ConfigurationCategory)
445   Вызывает PropertyModule.RemoveSection(UDisplayClusterConfigurationClusterNode::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::MediaCategory)
448   Вызывает PropertyModule.RemoveSection(UDisplayClusterConfigurationViewport::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::ConfigurationCategory)
449   Вызывает PropertyModule.RemoveSection(UDisplayClusterConfigurationViewport::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::MediaCategory)
450   Вызывает PropertyModule.RemoveSection(UDisplayClusterConfigurationViewport::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::PreviewCategory)
451   Вызывает PropertyModule.RemoveSection(UDisplayClusterConfigurationViewport::StaticClass()->GetFName(), DisplayClusterConfigurationStrings::categories::RenderingCategory)
```

<a id="sym-804488"></a>

## FDisplayClusterConfiguratorModule::GetCompilerForDisplayClusterBP

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 455 · function

```
TSharedPtr<FKismetCompilerContext> FDisplayClusterConfiguratorModule::GetCompilerForDisplayClusterBP(UBlueprint * BP,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompileOptions)
```

AST · строки 455–459

```
458 Возвращает TSharedPtr<FKismetCompilerContext>(new FDisplayClusterConfiguratorKismetCompilerContext(CastChecked<UDisplayClusterBlueprint>(BP), InMessageLog, InCompileOptions))
```

<a id="sym-804489"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.cpp, строка 461 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterConfiguratorModule,DisplayClusterConfigurator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-804490"></a>

## FDisplayClusterConfiguratorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 23 · prototype

```
void FDisplayClusterConfiguratorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0805.md#sym-804477)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-804491"></a>

## FDisplayClusterConfiguratorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 24 · prototype

```
void FDisplayClusterConfiguratorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0805.md#sym-804478)

<a id="sym-804492"></a>

## FDisplayClusterConfiguratorModule::OnPostEngineInit

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 26 · prototype

```
void FDisplayClusterConfiguratorModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0805.md#sym-804479)

<a id="sym-804493"></a>

## FDisplayClusterConfiguratorModule::GetMenuExtensibilityManager

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 29 · function

```
TSharedPtr<FExtensibilityManager> FDisplayClusterConfiguratorModule::GetMenuExtensibilityManager() const
```

AST · строки 29–29

```
29 Возвращает MenuExtensibilityManager
```

<a id="sym-804494"></a>

## FDisplayClusterConfiguratorModule::GetToolBarExtensibilityManager

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 30 · function

```
TSharedPtr<FExtensibilityManager> FDisplayClusterConfiguratorModule::GetToolBarExtensibilityManager() const
```

AST · строки 30–30

```
30 Возвращает ToolBarExtensibilityManager
```

<a id="sym-804495"></a>

## FDisplayClusterConfiguratorModule::GetCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 34 · prototype

```
const FDisplayClusterConfiguratorCommands & FDisplayClusterConfiguratorModule::GetCommands() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804480)

Комментарий исходника

```
~ Begin IDisplayClusterConfigurator Interface
```

<a id="sym-804496"></a>

## FDisplayClusterConfiguratorModule::RegisterAssetTypeAction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 38 · prototype

```
void FDisplayClusterConfiguratorModule::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

[Разбор связанной реализации](symbols-0805.md#sym-804481)

<a id="sym-804497"></a>

## FDisplayClusterConfiguratorModule::RegisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 39 · prototype

```
void FDisplayClusterConfiguratorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0805.md#sym-804482)

<a id="sym-804498"></a>

## FDisplayClusterConfiguratorModule::UnregisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 40 · prototype

```
void FDisplayClusterConfiguratorModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0805.md#sym-804483)

<a id="sym-804499"></a>

## FDisplayClusterConfiguratorModule::RegisterCustomLayouts

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 41 · prototype

```
void FDisplayClusterConfiguratorModule::RegisterCustomLayouts()
```

[Разбор связанной реализации](symbols-0805.md#sym-804484)

<a id="sym-804500"></a>

## FDisplayClusterConfiguratorModule::UnregisterCustomLayouts

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 42 · prototype

```
void FDisplayClusterConfiguratorModule::UnregisterCustomLayouts()
```

[Разбор связанной реализации](symbols-0805.md#sym-804485)

<a id="sym-804501"></a>

## FDisplayClusterConfiguratorModule::RegisterSectionMappings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 43 · prototype

```
void FDisplayClusterConfiguratorModule::RegisterSectionMappings()
```

[Разбор связанной реализации](symbols-0805.md#sym-804486)

<a id="sym-804502"></a>

## FDisplayClusterConfiguratorModule::UnregisterSectionMappings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 44 · prototype

```
void FDisplayClusterConfiguratorModule::UnregisterSectionMappings()
```

[Разбор связанной реализации](symbols-0805.md#sym-804487)

<a id="sym-804503"></a>

## FDisplayClusterConfiguratorModule::GetCompilerForDisplayClusterBP

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorModule.h, строка 46 · prototype

```
TSharedPtr<FKismetCompilerContext> FDisplayClusterConfiguratorModule::GetCompilerForDisplayClusterBP(UBlueprint * BP,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompileOptions)
```

[Разбор связанной реализации](symbols-0805.md#sym-804488)

<a id="sym-804504"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.cpp, строка 9 · function

```
TSharedPtr<ISinglePropertyView> UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView(UObject * Owner,const FName & FieldName)
```

Границы Ctags · строки 9–22

```
12 Вызывает check(Owner)
14 Объявляет — const FSinglePropertyParams InitParams;
15 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
16 Объявляет — const TSharedPtr<ISinglePropertyView> PropView = PropertyEditorModule.CreateSingleProperty( Owner, FieldName, InitParams);
21 Возвращает PropView
```

<a id="sym-804505"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::AddKeyWithInstancedValueToMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.cpp, строка 24 · function

```
UObject * UE::DisplayClusterConfiguratorPropertyUtils::AddKeyWithInstancedValueToMap(UObject * MapOwner,const FName & FieldName,const FString & Key,UObject * Value)
```

Границы Ctags · строки 24–41

```
27 Вызывает check(MapOwner)
29 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = GetPropertyView(MapOwner, FieldName);
30 Объявляет — const TSharedPtr<IPropertyHandle> PropHandle = PropertyView->GetPropertyHandle();
31 Вызывает check(PropHandle.IsValid())
33 Объявляет — const TSharedPtr<IPropertyHandle> PairHandle = AddKeyValueToMap((uint8*)MapOwner, PropHandle, Key, Value ? Value->GetPathName() : TEXT("None"), EPropertyValueSetFlags::InstanceObjects);
34 Вызывает check(PairHandle.IsValid())
37 Объявляет — UObject* NewValue = nullptr;
38 Вызывает PairHandle->GetValue(NewValue)
40 Возвращает NewValue
```

<a id="sym-804506"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::AddKeyValueToMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.cpp, строка 43 · function

```
TSharedPtr<IPropertyHandle> UE::DisplayClusterConfiguratorPropertyUtils::AddKeyValueToMap(uint8 * MapOwner,TSharedPtr<IPropertyHandle> PropertyHandle,const FString & Key,const FString & Value,EPropertyValueSetFlags::Type SetFlags)
```

Границы Ctags · строки 43–124

```
45 Вызывает check(MapOwner)
46 Вызывает check(PropertyHandle.IsValid())
47 Объявляет — FMapProperty* MapProperty = CastFieldChecked<FMapProperty>(PropertyHandle->GetProperty());
49 Объявляет — TSharedPtr<IPropertyHandleMap> MapHandle = PropertyHandle->AsMap();
50 Вызывает check(MapHandle.IsValid())
63 Ветка препроцессора — #if 0
65   Вызывает RemoveKeyFromMap(MapOwner, PropertyHandle, Key)
68   Вызывает RemoveKeyFromMap(MapOwner, PropertyHandle, TEXT(""))
70   Объявляет — const FPropertyAccess::Result Result = MapHandle->AddItem();
71   Вызывает check(Result == FPropertyAccess::Success)
74   Объявляет — void* MapContainer = MapProperty->ContainerPtrToValuePtr<void*>(MapOwner);
75   Объявляет — FScriptMapHelper MapHelper(MapProperty, MapContainer);
77   Объявляет — const int32 IndexToModify = FindMapHandleIndexFromKey(MapHandle, MapHelper, TEXT(""));
78   Вызывает check(IndexToModify >= 0)
79   Ветка препроцессора — #else
87     Объявляет — void* MapContainer = MapProperty->ContainerPtrToValuePtr<void*>(MapOwner);
88     Объявляет — FScriptMapHelper MapHelper(MapProperty, MapContainer);
90     Объявляет — int32 IndexToModify = FindMapHandleIndexFromKey(MapHandle, MapHelper, Key);
91     Если (IndexToModify == INDEX_NONE)
93       Объявляет — const FString DefaultKey = TEXT("");
94       Записывает в IndexToModify значение FindMapHandleIndexFromKey(MapHandle, MapHelper, DefaultKey)
95       Если (IndexToModify == INDEX_NONE)
97         Объявляет — const FPropertyAccess::Result Result = MapHandle->AddItem();
98         Вызывает check(Result == FPropertyAccess::Success)
99         Записывает в IndexToModify значение FindMapHandleIndexFromKey(MapHandle, MapHelper, DefaultKey)
102     Вызывает check(IndexToModify >= 0)
105 Объявляет — TSharedPtr<IPropertyHandle> PairHandle = PropertyHandle->GetChildHandle(IndexToModify);
106 Вызывает check(PairHandle.IsValid())
108 Объявляет — TSharedPtr<IPropertyHandle> KeyPropertyHandle = PairHandle->GetKeyHandle();
109 Вызывает check(KeyPropertyHandle.IsValid())
112 Объявляет — const FPropertyAccess::Result Result = KeyPropertyHandle->SetValue(Key);
113 Вызывает check(Result == FPropertyAccess::Success)
116 Объявляет — const FPropertyAccess::Result Result = PairHandle->SetValueFromFormattedString(Value, SetFlags);
117 Вызывает check(Result == FPropertyAccess::Success)
120 Вызывает MapHelper.Rehash()
123 Возвращает PropertyHandle->GetChildHandle(IndexToModify)
```

<a id="sym-804507"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::RemoveKeyFromMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.cpp, строка 126 · function

```
bool UE::DisplayClusterConfiguratorPropertyUtils::RemoveKeyFromMap(UObject * MapOwner,const FName & FieldName,const FString & Key)
```

Границы Ctags · строки 126–136

```
129 Вызывает check(MapOwner)
131 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = GetPropertyView(MapOwner, FieldName);
132 Объявляет — const TSharedPtr<IPropertyHandle> PropHandle = PropertyView->GetPropertyHandle();
133 Вызывает check(PropHandle.IsValid())
135 Возвращает RemoveKeyFromMap((uint8*)MapOwner, PropHandle, Key)
```

<a id="sym-804508"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::RemoveKeyFromMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.cpp, строка 138 · function

```
bool UE::DisplayClusterConfiguratorPropertyUtils::RemoveKeyFromMap(uint8 * MapOwner,TSharedPtr<IPropertyHandle> PropertyHandle,const FString & Key)
```

Границы Ctags · строки 138–166

```
141 Вызывает check(MapOwner)
142 Вызывает check(PropertyHandle.IsValid())
144 Объявляет — TSharedPtr<IPropertyHandleMap> MapHandle = PropertyHandle->AsMap();
145 Вызывает check(MapHandle.IsValid())
147 Объявляет — FMapProperty* MapProperty = CastFieldChecked<FMapProperty>(PropertyHandle->GetProperty());
149 Объявляет — void* MapContainer = MapProperty->ContainerPtrToValuePtr<void*>(MapOwner);
150 Объявляет — FScriptMapHelper MapHelper(MapProperty, MapContainer);
152 Объявляет — const int32 IndexToDelete = FindMapHandleIndexFromKey(MapHandle, MapHelper, Key);
153 Если (IndexToDelete == INDEX_NONE)
155   Возвращает false
159 Объявляет — const FPropertyAccess::Result Result = MapHandle->DeleteItem(IndexToDelete);
160 Вызывает check(Result == FPropertyAccess::Success)
163 Вызывает MapHelper.Rehash()
165 Возвращает true
```

<a id="sym-804509"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::EmptyMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.cpp, строка 168 · function

```
bool UE::DisplayClusterConfiguratorPropertyUtils::EmptyMap(uint8 * MapOwner,TSharedPtr<IPropertyHandle> PropertyHandle)
```

Границы Ctags · строки 168–189

```
170 Вызывает check(MapOwner)
171 Вызывает check(PropertyHandle.IsValid())
173 Объявляет — TSharedPtr<IPropertyHandleMap> MapHandle = PropertyHandle->AsMap();
174 Вызывает check(MapHandle.IsValid())
176 Объявляет — FMapProperty* MapProperty = CastFieldChecked<FMapProperty>(PropertyHandle->GetProperty());
178 Объявляет — void* MapContainer = MapProperty->ContainerPtrToValuePtr<void*>(MapOwner);
179 Объявляет — FScriptMapHelper MapHelper(MapProperty, MapContainer);
182 Объявляет — const FPropertyAccess::Result Result = MapHandle->Empty();
183 Вызывает check(Result == FPropertyAccess::Success)
186 Вызывает MapHelper.Rehash()
188 Возвращает true
```

<a id="sym-804510"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::FindMapHandleIndexFromKey

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.cpp, строка 191 · function

```
int32 UE::DisplayClusterConfiguratorPropertyUtils::FindMapHandleIndexFromKey(TSharedPtr<IPropertyHandleMap> MapHandle,FScriptMapHelper & MapHelper,const FString & Key)
```

Границы Ctags · строки 191–220

```
194 Вызывает check(MapHandle.IsValid())
196 Объявляет — uint32 NumElements = 0;
198 Объявляет — const FPropertyAccess::Result Result = MapHandle->GetNumElements(NumElements);
199 Вызывает check(Result == FPropertyAccess::Success)
202 Объявляет — int32 Index = INDEX_NONE;
203 Цикл — for (uint32 Idx = 0; Idx < NumElements; ++Idx)
207   Объявляет — const int32 InternalIndex = MapHelper.FindInternalIndex(Idx);
208   Если (InternalIndex != INDEX_NONE)
210     Объявляет — FString* LocalKey = (FString*)MapHelper.GetKeyPtr(InternalIndex);
211     Если (LocalKey && *LocalKey == Key)
213       Записывает в Index значение Idx
214       Выходит из ближайшего цикла или switch — break;
219 Возвращает Index
```

<a id="sym-804511"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.h, строка 25 · prototype

```
TSharedPtr<ISinglePropertyView> UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView(UObject * Owner,const FName & FieldName)
```

[Разбор связанной реализации](symbols-0805.md#sym-804504)

Комментарий исходника

```
Create a temporary property handle for a given property. Call GetPropertyHandle() from here.
The property handle will be valid as long as the property view is valid.

@param Owner UObject owning the property.
@param FieldName The field name of the property.

@return A property handle created for this property.
```

<a id="sym-804512"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::SetPropertyHandleValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.h, строка 35 · function

```
void UE::DisplayClusterConfiguratorPropertyUtils::SetPropertyHandleValue(UObject * Owner,const FName & FieldName,T Value)
```

AST · строки 35–41

```
37 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = GetPropertyView( Owner, FieldName);
39 Вызывает check(PropertyView.IsValid())
40 Вызывает PropertyView->GetPropertyHandle()->SetValue(Value)
```

<a id="sym-804513"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::AddKeyWithInstancedValueToMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.h, строка 56 · prototype

```
UObject * UE::DisplayClusterConfiguratorPropertyUtils::AddKeyWithInstancedValueToMap(UObject * MapOwner,const FName & FieldName,const FString & Key,UObject * Value)
```

[Разбор связанной реализации](symbols-0805.md#sym-804505)

Комментарий исходника

```
Add an instanced object value to a map when the property handle is not available.
A temporary handle will be created.
This will deep copy the object into the map.

@param MapOwner UObject owning the map.
@param FieldName The field name of the map property.
@param Key The Key to add to the map.
@param Value An object instance to add to the map.

@return An updated object instance that was added to the map. This will not be the same
as the original passed in value.
```

<a id="sym-804514"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::AddKeyValueToMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.h, строка 69 · prototype

```
TSharedPtr<IPropertyHandle> UE::DisplayClusterConfiguratorPropertyUtils::AddKeyValueToMap(uint8 * MapOwner,TSharedPtr<IPropertyHandle> PropertyHandle,const FString & Key,const FString & Value,EPropertyValueSetFlags::Type SetFlags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-0805.md#sym-804506)

Комментарий исходника

```
Add a formatted string value to map when the property handle is already available.

@param MapOwner The address of the object owning the map.
@param PropertyHandle The property handle of the map.
@param Key The key value to add.
@param Value The formatted string value to add.
@param SetFlags How the formatted string value should be set.

@return The KeyPair handle added.
```

<a id="sym-804515"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::RemoveKeyFromMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.h, строка 81 · prototype

```
bool UE::DisplayClusterConfiguratorPropertyUtils::RemoveKeyFromMap(UObject * MapOwner,const FName & FieldName,const FString & Key)
```

[Разбор связанной реализации](symbols-0805.md#sym-804507)

Комментарий исходника

```
Remove a key from a map without the property handle.
A temporary handle will be created.

@param MapOwner UObject owning the map.
@param FieldName The field name of the map property.
@param Key The key to remove from the map.

@return True if successfully removed. False otherwise.
```

<a id="sym-804516"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::RemoveKeyFromMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.h, строка 92 · prototype

```
bool UE::DisplayClusterConfiguratorPropertyUtils::RemoveKeyFromMap(uint8 * MapOwner,TSharedPtr<IPropertyHandle> PropertyHandle,const FString & Key)
```

[Разбор связанной реализации](symbols-0805.md#sym-804508)

Комментарий исходника

```
Remove a key from a map.

@param MapOwner Address owning the map.
@param PropertyHandle The map property handle.
@param Key The key to remove from the map.

@return True if successfully removed. False otherwise.
```

<a id="sym-804517"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::EmptyMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.h, строка 100 · prototype

```
bool UE::DisplayClusterConfiguratorPropertyUtils::EmptyMap(uint8 * MapOwner,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804509)

Комментарий исходника

```
Empties a map.
@param MapOwner Address owning the map.
@param PropertyHandle The map property handle.
@return true if successfully emptied; false otherwise.
```

<a id="sym-804518"></a>

## UE::DisplayClusterConfiguratorPropertyUtils::FindMapHandleIndexFromKey

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorPropertyUtils.h, строка 112 · prototype

```
int32 UE::DisplayClusterConfiguratorPropertyUtils::FindMapHandleIndexFromKey(TSharedPtr<IPropertyHandleMap> MapHandle,FScriptMapHelper & MapHelper,const FString & Key)
```

[Разбор связанной реализации](symbols-0805.md#sym-804510)

Комментарий исходника

```
Find the index to use with the handle or INDEX_NONE. O(n)
This is necessary because the ArrayIndex of the handle's internal PropertyNode may not match the index or local index of the map.

@param MapHandle A handle to the map.
@param MapHelper An FScriptMapHelper initialized to the map property for a given instance.
@param Key The key to find the index for.

@return The index as defined by the MapHandle.
```

<a id="sym-804519"></a>

## FDisplayClusterConfiguratorStyle::FDisplayClusterConfiguratorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.cpp, строка 11 · function

```
FDisplayClusterConfiguratorStyle::FDisplayClusterConfiguratorStyle()
```

AST · строки 11–17

```
12 Инициализирует — : FSlateStyleSet(TEXT("DisplayClusterConfiguratorStyle"))
14 Вызывает Initialize()
16 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-804520"></a>

## FDisplayClusterConfiguratorStyle::~FDisplayClusterConfiguratorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.cpp, строка 19 · function

```
FDisplayClusterConfiguratorStyle::~FDisplayClusterConfiguratorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-804521"></a>

## FDisplayClusterConfiguratorStyle::ReloadTextures

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.cpp, строка 24 · function

```
void FDisplayClusterConfiguratorStyle::ReloadTextures()
```

AST · строки 24–27

```
26 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-804522"></a>

## FDisplayClusterConfiguratorStyle::GetDefaultColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.cpp, строка 29 · function

```
const FLinearColor & FDisplayClusterConfiguratorStyle::GetDefaultColor(uint32 Index)
```

Границы Ctags · строки 29–32

```
31 Возвращает DefaultColors[Index % DefaultColors.Num()].Color
```

<a id="sym-804523"></a>

## FDisplayClusterConfiguratorStyle::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.cpp, строка 44 · function

```
void FDisplayClusterConfiguratorStyle::Initialize()
```

AST · строки 44–255

```
46 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("nDisplay"));
47 Вызывает check(Plugin.IsValid())
48 Если (Plugin.IsValid())
50   Вызывает SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Content")))
51   Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
56 Вызывает Set("ClassIcon.DisplayClusterRootActor", new IMAGE_BRUSH_SVG("Icons/RootActor/nDisplay", Icon16x16))
57 Вызывает Set("ClassThumbnail.DisplayClusterRootActor", new IMAGE_BRUSH_SVG("Icons/RootActor/nDisplay_64", Icon64x64))
59 Вызывает Set("ClassIcon.DisplayClusterXformComponent", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayXform", Icon16x16))
60 Вызывает Set("ClassThumbnail.DisplayClusterXformComponent", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayXform", Icon64x64))
62 Вызывает Set("ClassIcon.DisplayClusterScreenComponent", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayScreen", Icon16x16))
63 Вызывает Set("ClassThumbnail.DisplayClusterScreenComponent", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayScreen", Icon64x64))
65 Вызывает Set("ClassIcon.DisplayClusterCameraComponent", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayViewOrigin", Icon16x16))
66 Вызывает Set("ClassThumbnail.DisplayClusterCameraComponent", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayViewOrigin_64", Icon64x64))
68 Вызывает Set("ClassIcon.DisplayClusterICVFXCameraComponent", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayCamera", Icon16x16))
69 Вызывает Set("ClassThumbnail.DisplayClusterICVFXCameraComponent", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayCamera", Icon64x64))
71 Вызывает Set("ClassIcon.DisplayClusterOriginComponent", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayRootComponent", Icon16x16))
72 Вызывает Set("ClassThumbnail.DisplayClusterOriginComponent", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayRootComponent", Icon64x64))
74 Вызывает Set("ClassIcon.DisplayClusterLightCardActor", new IMAGE_BRUSH_SVG("Icons/LightCard/LightCard", Icon16x16))
75 Вызывает Set("ClassThumbnail.DisplayClusterLightCardActor", new IMAGE_BRUSH_SVG("Icons/LightCard/LightCard", Icon64x64))
77 Вызывает Set("ClassIcon.DisplayClusterLightCardActor.UVLightCard", new IMAGE_BRUSH_SVG("Icons/LightCard/LightCardUV", Icon16x16))
78 Вызывает Set("ClassThumbnail.DisplayClusterLightCardActor.UVLightCard", new IMAGE_BRUSH_SVG("Icons/UVLightCard/LightCardUV", Icon64x64))
80 Вызывает Set("ClassIcon.DisplayClusterLightCardActor.Flag", new IMAGE_BRUSH_SVG("Icons/LightCard/LightCardFlag", Icon16x16))
81 Вызывает Set("ClassThumbnail.DisplayClusterLightCardActor.Flag", new IMAGE_BRUSH_SVG("Icons/UVLightCard/LightCardFlag", Icon64x64))
83 Вызывает Set("ClassIcon.DisplayClusterChromakeyCardActor", new IMAGE_BRUSH_SVG("Icons/LightCard/LightCardChromakey", Icon16x16))
84 Вызывает Set("ClassThumbnail.DisplayClusterChromakeyCardActor", new IMAGE_BRUSH_SVG("Icons/UVLightCard/LightCardChromakey", Icon64x64))
89 Вызывает Set("DisplayClusterConfigurator.Tabs.OutputMapping", new IMAGE_BRUSH_SVG("Icons/Tabs/OutputMapping", Icon16x16))
90 Вызывает Set("DisplayClusterConfigurator.Tabs.Cluster", new IMAGE_BRUSH_SVG("Icons/Tabs/Cluster", Icon16x16))
96 Вызывает Set("DisplayClusterConfigurator.Toolbar.Import", new CORE_IMAGE_BRUSH_SVG("Starship/Common/import", Icon20x20))
97 Вызывает Set("DisplayClusterConfigurator.Toolbar.SaveToFile", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Export", Icon20x20))
102 Вызывает Set("DisplayClusterConfigurator.LevelEditor.ViewportsFrozen", new IMAGE_BRUSH_SVG("Icons/Viewport/nDisplayFrozen_16", Icon16x16))
107 Вызывает Set("DisplayClusterConfigurator.TreeItems.Cluster", new IMAGE_BRUSH_SVG("Icons/Cluster/Cluster", Icon16x16))
108 Вызывает Set("DisplayClusterConfigurator.TreeItems.Host", new IMAGE_BRUSH_SVG("Icons/Cluster/Host", Icon16x16))
109 Вызывает Set("DisplayClusterConfigurator.TreeItems.ClusterNode", new IMAGE_BRUSH_SVG("Icons/Cluster/ClusterNode", Icon16x16))
110 Вызывает Set("DisplayClusterConfigurator.TreeItems.Viewport", new IMAGE_BRUSH_SVG("Icons/Cluster/Viewport", Icon16x16))
115 Вызывает Set("DisplayClusterConfigurator.OutputMapping.WindowDisplay", new IMAGE_BRUSH_SVG("Icons/OutputMapping/ToggleWindowInfo", Icon16x16))
116 Вызывает Set("DisplayClusterConfigurator.OutputMapping.ToggleOutsideViewports", new IMAGE_BRUSH_SVG("Icons/OutputMapping/ToggleOutsideViewports", Icon16x16))
117 Вызывает Set("DisplayClusterConfigurator.OutputMapping.ZoomToFit", new IMAGE_BRUSH_SVG("Icons/OutputMapping/ZoomToFit", Icon16x16))
118 Вызывает Set("DisplayClusterConfigurator.OutputMapping.ViewScale", new IMAGE_BRUSH_SVG("Icons/OutputMapping/ViewScale", Icon16x16))
119 Вызывает Set("DisplayClusterConfigurator.OutputMapping.Transform", new IMAGE_BRUSH_SVG("Icons/OutputMapping/Transform", Icon16x16))
120 Вызывает Set("DisplayClusterConfigurator.OutputMapping.Snapping", new IMAGE_BRUSH_SVG("Icons/OutputMapping/Snapping", Icon16x16))
121 Вызывает Set("DisplayClusterConfigurator.OutputMapping.ResizeAreaHandle", new IMAGE_BRUSH("Icons/OutputMapping/ResizeAreaHandle_20x", Icon20x20))
123 Вызывает Set("DisplayClusterConfigurator.OutputMapping.RotateViewport90CW", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Rotate90Clockwise", Icon16x16))
124 Вызывает Set("DisplayClusterConfigurator.OutputMapping.RotateViewport90CCW", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Rotate90CounterClockwise", Icon16x16))
125 Вызывает Set("DisplayClusterConfigurator.OutputMapping.RotateViewport180", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Rotate180", Icon16x16))
126 Вызывает Set("DisplayClusterConfigurator.OutputMapping.FlipViewportHorizontal", new CORE_IMAGE_BRUSH_SVG("Starship/Common/FlipHorizontal", Icon16x16))
127 Вызывает Set("DisplayClusterConfigurator.OutputMapping.FlipViewportVertical", new CORE_IMAGE_BRUSH_SVG("Starship/Common/FlipVertical", Icon16x16))
132 Вызывает Set("DisplayClusterConfigurator.Node.Color.Regular", FLinearColor(FColor(97, 97, 97)))
133 Вызывает Set("DisplayClusterConfigurator.Node.Color.Selected", FLinearColor(FColor(249, 165, 1)))
134 Вызывает Set("DisplayClusterConfigurator.Node.Color.Locked", FLinearColor(FColor(92, 92, 92, 255)))
135 Вызывает Set("DisplayClusterConfigurator.Node.Color.Regular.Opacity_50", FLinearColor(FColor(255, 255, 255, 255 * 0.5f)))
136 Вызывает Set("DisplayClusterConfigurator.Node.Color.Selected.Opacity_50", FLinearColor(FColor(249, 165, 1, 255 * 0.5f)))
138 Вызывает Set("DisplayClusterConfigurator.Node.Text.Color.Regular", FLinearColor(FColor(255, 255, 255)))
139 Вызывает Set("DisplayClusterConfigurator.Node.Text.Color.Selected", FLinearColor(FColor(0, 0, 0)))
141 Вызывает Set("DisplayClusterConfigurator.Node.Host.Inner.Background", FLinearColor(FColor(38, 38, 38)))
143 Вызывает Set("DisplayClusterConfigurator.Node.Window.Inner.Background", FLinearColor(FColor(53, 53, 53)))
144 Вызывает Set("DisplayClusterConfigurator.Node.Window.Corner.Color", FLinearColor(FColor(47, 47, 47, 255)))
146 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.Border.Color.Regular", FLinearColor(FColor(164, 164, 164, 255)))
147 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.Border.Color.Outside", FLinearColor(FColor(247, 129, 91, 255)))
148 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.Text.Background", FLinearColor(FColor(73, 73, 73, 255 * 0.65f)))
149 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.Text.Background.Locked", FLinearColor(FColor(92, 92, 92, 255)))
151 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.BackgroundColor.Regular", FLinearColor(FColor(155, 155, 155, 255 * 0.85f)))
152 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.BackgroundColor.Selected", FLinearColor(FColor(254, 178, 27, 255)))
153 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.BackgroundImage.Selected", FLinearColor(FColor(255, 204, 102)))
154 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.BackgroundImage.Locked", FLinearColor(FColor(128, 128, 128)))
156 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.OutsideBackgroundColor.Regular", FLinearColor(FColor(255, 87, 34, 255 * 0.85f)))
157 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.OutsideBackgroundColor.Selected", FLinearColor(FColor(255, 87, 34, 255)))
162 Объявляет — FTextBlockStyle TilteTextBlockStyle = FAppStyle::GetWidgetStyle< FTextBlockStyle >("NormalText");
163 Вызывает TilteTextBlockStyle.SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 28))
164 Вызывает Set("DisplayClusterConfigurator.Node.Text.Regular", TilteTextBlockStyle)
168 Объявляет — FTextBlockStyle TilteTextBlockStyle = FAppStyle::GetWidgetStyle< FTextBlockStyle >("NormalText");
169 Вызывает TilteTextBlockStyle.SetFont(FCoreStyle::GetDefaultFontStyle("Bold", 28))
170 Вызывает Set("DisplayClusterConfigurator.Node.Text.Bold", TilteTextBlockStyle)
174 Объявляет — FTextBlockStyle TilteTextBlockStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("Graph.StateNode.NodeTitle");
175 Вызывает TilteTextBlockStyle.SetFont(FCoreStyle::GetDefaultFontStyle("Bold", 36))
176 Вызывает TilteTextBlockStyle.SetShadowColorAndOpacity(FLinearColor::Transparent)
177 Вызывает Set("DisplayClusterConfigurator.Host.Text.Title", TilteTextBlockStyle)
181 Объявляет — FTextBlockStyle TilteTextBlockStyle = FAppStyle::GetWidgetStyle< FTextBlockStyle >("NormalText");
182 Вызывает TilteTextBlockStyle.SetFont(FCoreStyle::GetDefaultFontStyle("Italic", 18))
183 Вызывает Set("DisplayClusterConfigurator.Node.Text.Small", TilteTextBlockStyle)
188 Вызывает Set("DisplayClusterConfigurator.Selected.Canvas.Brush", new BORDER_BRUSH(TEXT("Icons/Slate/NonMarchingAnts"), FMargin(0.25f), GetColor("DisplayClusterConfigurator.Node.Color.Selected.Opacity_50")))
189 Вызывает Set("DisplayClusterConfigurator.Regular.Canvas.Brush", new BORDER_BRUSH(TEXT("Icons/Slate/NonMarchingAnts"), FMargin(0.25f), GetColor("DisplayClusterConfigurator.Node.Color.Regular.Opacity_50")))
194 Вызывает Set("DisplayClusterConfigurator.Node.Brush.Corner", new BOX_BRUSH_SVG("Icons/OutputMapping/CornerImage", 4.0f / 16.0f))
196 Объявляет — FSlateBrush* SelectedBrush = new FSlateBrush();
197 Записывает в SelectedBrush->Margin значение FMargin(6.f)
198 Записывает в SelectedBrush->DrawAs значение ESlateBrushDrawType::Border
199 Записывает в SelectedBrush->TintColor значение GetColor("DisplayClusterConfigurator.Node.Color.Selected")
201 Вызывает Set("DisplayClusterConfigurator.Node.Window.Border.Brush.Selected", SelectedBrush)
203 Объявляет — FSlateBrush* RegularBrush = new FSlateBrush();
204 Записывает в RegularBrush->Margin значение FMargin(1.f)
205 Записывает в RegularBrush->DrawAs значение ESlateBrushDrawType::Border
206 Записывает в RegularBrush->TintColor значение GetColor("DisplayClusterConfigurator.Node.Color.Regular")
207 Вызывает Set("DisplayClusterConfigurator.Node.Window.Border.Brush.Regular", RegularBrush)
212 Объявляет — FSlateBrush* SelectedBrush = new FSlateBrush();
213 Записывает в SelectedBrush->Margin значение FMargin(2.f)
214 Записывает в SelectedBrush->DrawAs значение ESlateBrushDrawType::Border
215 Записывает в SelectedBrush->TintColor значение GetColor("DisplayClusterConfigurator.Node.Color.Selected")
217 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.Border.Brush.Selected", SelectedBrush)
219 Объявляет — FSlateBrush* RegularBrush = new FSlateBrush();
220 Записывает в RegularBrush->Margin значение FMargin(1.f)
221 Записывает в RegularBrush->DrawAs значение ESlateBrushDrawType::Border
222 Записывает в RegularBrush->TintColor значение GetColor("DisplayClusterConfigurator.Node.Viewport.Border.Color.Regular")
223 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.Border.Brush.Regular", RegularBrush)
225 Объявляет — FSlateBrush* OutsideBrush = new FSlateBrush();
226 Записывает в OutsideBrush->Margin значение FMargin(1.f)
227 Записывает в OutsideBrush->DrawAs значение ESlateBrushDrawType::Border
228 Записывает в OutsideBrush->TintColor значение GetColor("DisplayClusterConfigurator.Node.Viewport.Border.Color.Outside")
229 Вызывает Set("DisplayClusterConfigurator.Node.Viewport.Border.Brush.Outside", OutsideBrush)
234 Вызывает DefaultColors.Add(FCornerColor("DisplayClusterConfigurator.Node.Corner.Color.0", FLinearColor(FColor(244, 67, 54, 255 * 0.8f))))
235 Вызывает DefaultColors.Add(FCornerColor("DisplayClusterConfigurator.Node.Corner.Color.1", FLinearColor(FColor(156, 39, 176, 255 * 0.8f))))
236 Вызывает DefaultColors.Add(FCornerColor("DisplayClusterConfigurator.Node.Corner.Color.2", FLinearColor(FColor(0, 188, 212, 255 * 0.8f))))
237 Вызывает DefaultColors.Add(FCornerColor("DisplayClusterConfigurator.Node.Corner.Color.3", FLinearColor(FColor(139, 195, 74, 255 * 0.8f))))
238 Вызывает DefaultColors.Add(FCornerColor("DisplayClusterConfigurator.Node.Corner.Color.4", FLinearColor(FColor(255, 235, 59, 255 * 0.8f))))
239 Вызывает DefaultColors.Add(FCornerColor("DisplayClusterConfigurator.Node.Corner.Color.5", FLinearColor(FColor(96, 125, 139, 255 * 0.8f))))
241 Перебор — for (const FCornerColor& Color : DefaultColors)
243   Вызывает Set(Color.Name, Color.Color)
249 Объявляет — const FTextBlockStyle DefaultTextStyle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
251 Вызывает Set("DisplayClusterConfigurator.NewAssetDialog.OptionText", FTextBlockStyle(DefaultTextStyle).SetFont(DEFAULT_FONT("Bold", 11)))
252 Вызывает Set("DisplayClusterConfigurator.NewAssetDialog.SubBorder", new EDITOR_BOX_BRUSH("Common/GroupBorderLight", FMargin(4.0f / 16.0f)))
253 Вызывает Set("DisplayClusterConfigurator.NewAssetDialog.ActiveOptionBorderColor", FLinearColor(FColor(96, 96, 96)))
```

<a id="sym-804524"></a>

## FDisplayClusterConfiguratorStyle::FDisplayClusterConfiguratorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.h, строка 11 · prototype

```
FDisplayClusterConfiguratorStyle::FDisplayClusterConfiguratorStyle()
```

[Разбор связанной реализации](symbols-0805.md#sym-804519)

<a id="sym-804525"></a>

## FDisplayClusterConfiguratorStyle::~FDisplayClusterConfiguratorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.h, строка 12 · prototype

```
FDisplayClusterConfiguratorStyle::~FDisplayClusterConfiguratorStyle()
```

[Разбор связанной реализации](symbols-0805.md#sym-804520)

<a id="sym-804526"></a>

## FDisplayClusterConfiguratorStyle::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.h, строка 14 · function

```
FDisplayClusterConfiguratorStyle & FDisplayClusterConfiguratorStyle::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FDisplayClusterConfiguratorStyle Inst;
17 Возвращает Inst
```

<a id="sym-804527"></a>

## FDisplayClusterConfiguratorStyle::ReloadTextures

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.h, строка 20 · prototype

```
void FDisplayClusterConfiguratorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0805.md#sym-804521)

<a id="sym-804528"></a>

## FDisplayClusterConfiguratorStyle::GetDefaultColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.h, строка 22 · prototype

```
const FLinearColor & FDisplayClusterConfiguratorStyle::GetDefaultColor(uint32 Index)
```

[Разбор связанной реализации](symbols-0805.md#sym-804522)

<a id="sym-804529"></a>

## FDisplayClusterConfiguratorStyle::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.h, строка 25 · prototype

```
void FDisplayClusterConfiguratorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0805.md#sym-804523)

<a id="sym-804530"></a>

## FDisplayClusterConfiguratorStyle::FCornerColor::FCornerColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.h, строка 29 · function

```
FDisplayClusterConfiguratorStyle::FCornerColor::FCornerColor()
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-804531"></a>

## FDisplayClusterConfiguratorStyle::FCornerColor::FCornerColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorStyle.h, строка 32 · function

```
FDisplayClusterConfiguratorStyle::FCornerColor::FCornerColor(const FName & InName,const FLinearColor & InColor)
```

AST · строки 32–35

```
33 Инициализирует — : Name(InName) , Color(InColor)
35 Пустое тело функции.
```

<a id="sym-804532"></a>

## FDisplayClusterViewSummoner::FDisplayClusterViewSummoner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 17 · function

```
FDisplayClusterViewSummoner::FDisplayClusterViewSummoner(const FName & InIdentifier,TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InHostingApp)
```

AST · строки 17–20

```
17 Инициализирует — : FWorkflowTabFactory(InIdentifier, InHostingApp) , BlueprintEditor(InHostingApp)
19 Пустое тело функции.
```

<a id="sym-804533"></a>

## FDisplayClusterViewSummoner::RegisterTabSpawner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 22 · function

```
FTabSpawnerEntry & FDisplayClusterViewSummoner::RegisterTabSpawner(TSharedRef<FTabManager> TabManager,const FApplicationMode * CurrentApplicationMode) const
```

Границы Ctags · строки 22–27

```
25 Объявляет — FTabSpawnerEntry& SpawnerEntry = FWorkflowTabFactory::RegisterTabSpawner(TabManager, nullptr);
26 Возвращает SpawnerEntry
```

<a id="sym-804534"></a>

## FDisplayClusterViewOutputMappingSummoner::FDisplayClusterViewOutputMappingSummoner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 29 · function

```
FDisplayClusterViewOutputMappingSummoner::FDisplayClusterViewOutputMappingSummoner(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InHostingApp)
```

AST · строки 29–37

```
30 Инициализирует — : FDisplayClusterViewSummoner(FDisplayClusterConfiguratorEditorConfigurationMode::TabID_OutputMapping, InHostingApp)
32 Записывает в TabLabel значение LOCTEXT("OutputMappingTabTitle", "OutputMapping")
33 Записывает в TabIcon значение FSlateIcon(FDisplayClusterConfiguratorStyle::Get().GetStyleSetName(), "DisplayClusterConfigurator.Tabs.OutputMapping")
35 Записывает в ViewMenuDescription значение LOCTEXT("OutputMappingTabDescription", "OutputMapping")
36 Записывает в ViewMenuTooltip значение LOCTEXT("OutputMapping_ToolTip", "Shows output mappings")
```

<a id="sym-804535"></a>

## FDisplayClusterViewOutputMappingSummoner::CreateTabBody

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 39 · function

```
TSharedRef<SWidget> FDisplayClusterViewOutputMappingSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 39–43

```
41 Вызывает check(BlueprintEditor.IsValid())
42 Возвращает BlueprintEditor.Pin()->GetViewOutputMapping()->GetWidget()
```

<a id="sym-804536"></a>

## FDisplayClusterViewClusterSummoner::FDisplayClusterViewClusterSummoner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 45 · function

```
FDisplayClusterViewClusterSummoner::FDisplayClusterViewClusterSummoner(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InHostingApp)
```

AST · строки 45–53

```
46 Инициализирует — : FDisplayClusterViewSummoner(FDisplayClusterConfiguratorEditorConfigurationMode::TabID_Cluster, InHostingApp)
48 Записывает в TabLabel значение LOCTEXT("ClusterTabTitle", "Cluster")
49 Записывает в TabIcon значение FSlateIcon(FDisplayClusterConfiguratorStyle::Get().GetStyleSetName(), "DisplayClusterConfigurator.Tabs.Cluster")
51 Записывает в ViewMenuDescription значение LOCTEXT("ClusterTabDescription", "Cluster view")
52 Записывает в ViewMenuTooltip значение LOCTEXT("Cluster_ToolTip", "Shows the cluster view")
```

<a id="sym-804537"></a>

## FDisplayClusterViewClusterSummoner::CreateTabBody

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 55 · function

```
TSharedRef<SWidget> FDisplayClusterViewClusterSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 55–59

```
57 Вызывает check(BlueprintEditor.IsValid())
58 Возвращает BlueprintEditor.Pin()->GetViewCluster()->GetWidget()
```

<a id="sym-804538"></a>

## FDisplayClusterSCSSummoner::FDisplayClusterSCSSummoner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 61 · function

```
FDisplayClusterSCSSummoner::FDisplayClusterSCSSummoner(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InHostingApp)
```

AST · строки 61–70

```
61 Инициализирует — : FDisplayClusterViewSummoner(FDisplayClusterConfiguratorEditorConfigurationMode::TabID_Scene, InHostingApp)
63 Записывает в TabLabel значение LOCTEXT("ComponentsTabLabel", "Components")
64 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Components")
66 Записывает в bIsSingleton значение true
68 Записывает в ViewMenuDescription значение LOCTEXT("ComponentsView", "Components")
69 Записывает в ViewMenuTooltip значение LOCTEXT("ComponentsView_ToolTip", "Show the components view")
```

<a id="sym-804539"></a>

## FDisplayClusterSCSSummoner::CreateTabBody

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 72 · function

```
TSharedRef<SWidget> FDisplayClusterSCSSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 72–76

```
74 Вызывает check(BlueprintEditor.IsValid())
75 Возвращает BlueprintEditor.Pin()->GetSCSEditorWrapper().ToSharedRef()
```

<a id="sym-804540"></a>

## FDisplayClusterSCSViewportSummoner::FDisplayClusterSCSViewportSummoner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 78 · function

```
FDisplayClusterSCSViewportSummoner::FDisplayClusterSCSViewportSummoner(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InHostingApp)
```

AST · строки 78–86

```
79 Инициализирует — : FDisplayClusterViewSummoner(FDisplayClusterConfiguratorEditorConfigurationMode::TabID_Viewport, InHostingApp)
81 Записывает в TabLabel значение LOCTEXT("ViewportTabTitle", "Preview")
82 Записывает в TabIcon значение FSlateIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.Viewports"))
84 Записывает в ViewMenuDescription значение LOCTEXT("ViewportTabDescription", "Viewport")
85 Записывает в ViewMenuTooltip значение LOCTEXT("Viewport_ToolTip", "Shows the viewport")
```

<a id="sym-804541"></a>

## FDisplayClusterSCSViewportSummoner::SpawnTab

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 88 · function

```
TSharedRef<SDockTab> FDisplayClusterSCSViewportSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 88–105

```
90 Вызывает check(BlueprintEditor.IsValid())
91 Вызывает BlueprintEditor.Pin()->CreateDCSCSEditors()
93 Объявляет — auto OnClosed = [this](TSharedRef<SDockTab>) { if (BlueprintEditor.IsValid()) { BlueprintEditor.Pin()->ShutdownDCSCSEditors(); } };
101 Объявляет — TSharedRef<SDockTab> Tab = BlueprintEditor.Pin()->GetViewportTab().ToSharedRef();
102 Вызывает Tab->SetTag(GetIdentifier())
103 Вызывает Tab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda(OnClosed))
104 Возвращает Tab
```

<a id="sym-804542"></a>

## FDisplayClusterSCSViewportSummoner::SpawnTab::__anonf91176660102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.cpp, строка 94 · function

```
FDisplayClusterSCSViewportSummoner::SpawnTab::__anonf91176660102(TSharedRef<SDockTab>)
```

Лямбда AST · строки 94–99

```
93 Захват лямбды — [this]
95 Если (BlueprintEditor.IsValid())
97   Вызывает BlueprintEditor.Pin()->ShutdownDCSCSEditors()
```

<a id="sym-804543"></a>

## FDisplayClusterViewSummoner::FDisplayClusterViewSummoner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.h, строка 11 · prototype

```
FDisplayClusterViewSummoner::FDisplayClusterViewSummoner(const FName & InIdentifier,TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0805.md#sym-804532)

<a id="sym-804544"></a>

## FDisplayClusterViewSummoner::RegisterTabSpawner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.h, строка 13 · prototype

```
FTabSpawnerEntry & FDisplayClusterViewSummoner::RegisterTabSpawner(TSharedRef<FTabManager> TabManager,const FApplicationMode * CurrentApplicationMode) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804533)

<a id="sym-804545"></a>

## FDisplayClusterViewOutputMappingSummoner::FDisplayClusterViewOutputMappingSummoner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.h, строка 20 · prototype

```
FDisplayClusterViewOutputMappingSummoner::FDisplayClusterViewOutputMappingSummoner(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0805.md#sym-804534)

<a id="sym-804546"></a>

## FDisplayClusterViewOutputMappingSummoner::CreateTabBody

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.h, строка 22 · prototype

```
TSharedRef<SWidget> FDisplayClusterViewOutputMappingSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804535)

<a id="sym-804547"></a>

## FDisplayClusterViewClusterSummoner::FDisplayClusterViewClusterSummoner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.h, строка 27 · prototype

```
FDisplayClusterViewClusterSummoner::FDisplayClusterViewClusterSummoner(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0805.md#sym-804536)

<a id="sym-804548"></a>

## FDisplayClusterViewClusterSummoner::CreateTabBody

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.h, строка 29 · prototype

```
TSharedRef<SWidget> FDisplayClusterViewClusterSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804537)

<a id="sym-804549"></a>

## FDisplayClusterSCSSummoner::FDisplayClusterSCSSummoner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.h, строка 34 · prototype

```
FDisplayClusterSCSSummoner::FDisplayClusterSCSSummoner(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0805.md#sym-804538)

<a id="sym-804550"></a>

## FDisplayClusterSCSSummoner::CreateTabBody

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.h, строка 36 · prototype

```
TSharedRef<SWidget> FDisplayClusterSCSSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804539)

<a id="sym-804551"></a>

## FDisplayClusterSCSViewportSummoner::FDisplayClusterSCSViewportSummoner

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.h, строка 41 · prototype

```
FDisplayClusterSCSViewportSummoner::FDisplayClusterSCSViewportSummoner(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0805.md#sym-804540)

<a id="sym-804552"></a>

## FDisplayClusterSCSViewportSummoner::SpawnTab

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorTabSpawners.h, строка 43 · prototype

```
TSharedRef<SDockTab> FDisplayClusterSCSViewportSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804541)

<a id="sym-804553"></a>

## FDisplayClusterConfiguratorToolbarExtensions::RegisterToolbarExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.cpp, строка 13 · function

```
void FDisplayClusterConfiguratorToolbarExtensions::RegisterToolbarExtensions()
```

AST · строки 13–36

```
15 Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScoped(this);
17 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ViewportToolBar.PerformanceAndScalability");
18 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("FreezeNDisplayViewports", LOCTEXT("FreezeNDisplayViewportsSectionLabel", "Freeze nDisplay Viewports"));
19 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateSP(this, &FDisplayClusterConfiguratorToolbarExtensions::CreateFreezeViewportsMenu))
20 Записывает в Section.Visibility значение TAttribute<bool>::CreateLambda([this]() { // Check if there are any nDisplay stages in the level, as the menu section should only show up if there are nDisplay stages if (GEditor) { if (const UWorld* World = GEditor->GetEditorWorldContext().World()) { if (TActorIterator<ADisplayClusterRootActor> It(World); It) { return true; } } } return false; })
```

<a id="sym-804554"></a>

## FDisplayClusterConfiguratorToolbarExtensions::RegisterToolbarExtensions::__anon00acb2df0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.cpp, строка 21 · function

```
FDisplayClusterConfiguratorToolbarExtensions::RegisterToolbarExtensions::__anon00acb2df0102()
```

Лямбда AST · строки 21–35

```
20 Захват лямбды — [this]
23 Если (GEditor)
25   Если (const UWorld* World = GEditor->GetEditorWorldContext().World())
27     Если (TActorIterator<ADisplayClusterRootActor> It(World); It)
29       Возвращает true
34 Возвращает false
```

<a id="sym-804555"></a>

## FDisplayClusterConfiguratorToolbarExtensions::UnregisterToolbarExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.cpp, строка 38 · function

```
void FDisplayClusterConfiguratorToolbarExtensions::UnregisterToolbarExtensions()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-804556"></a>

## FDisplayClusterConfiguratorToolbarExtensions::CreateFreezeViewportsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.cpp, строка 42 · function

```
void FDisplayClusterConfiguratorToolbarExtensions::CreateFreezeViewportsMenu(FToolMenuSection & InSection)
```

AST · строки 42–86

```
44 Если (GEditor)
46   Объявляет — FToolMenuEntry UnfreezeAllEntry = FToolMenuEntry::InitMenuEntry( FName("UnfreezeAllViewports"), LOCTEXT("UnfreezeAllViewportsLabel", "Unfreeze All Viewports"), LOCTEXT("ViewportsFrozenWarningToolTip", "nDisplay viewports are frozen. Click to unfreeze all frozen viewports."), FSlateIcon(FDisplayClusterConfiguratorStyle::Get().GetStyleSetName(), "DisplayClusterConfigurator.LevelEditor.ViewportsFrozen"), FUIAction( FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorToolbarExtensions::UnfreezeAllViewports), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorToolbarExtensions::AreAnyViewportsFrozen)), EUserInterfaceActionType::Button);
56   Вызывает UnfreezeAllEntry.SetShowInToolbarTopLevel(TAttribute<bool>::CreateLambda( [this]() -> bool { return AreAnyViewportsFrozen(); } ))
63   Записывает в UnfreezeAllEntry.StyleNameOverride значение "ViewportToolbarWarning"
64   Вызывает InSection.AddEntry(UnfreezeAllEntry)
66   Если (const UWorld* World = GEditor->GetEditorWorldContext().World())
68     Цикл — for (TActorIterator<ADisplayClusterRootActor> It(World); It; ++It)
70       Объявляет — TWeakObjectPtr<ADisplayClusterRootActor> WeakPtr = *It;
71       Объявляет — FString RootActorLabel = It->GetActorNameOrLabel();
72       Вызывает InSection.AddEntry(FToolMenuEntry::InitMenuEntry( FName("ToggleFreezeViewports_" + RootActorLabel), FText::FromString(RootActorLabel), LOCTEXT("ToggleFreezeViewportsTooltip", "Toggles whether this stage's viewports are frozen or not"), FSlateIconFinder::FindIconForClass(ADisplayClusterRootActor::StaticClass()), FUIAction( FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorToolbarExtensions::ToggleFreezeViewports, WeakPtr), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDisplayClusterConfiguratorToolbarExtensions::AreViewportsFrozen, WeakPtr)), EUserInterfaceActionType::ToggleButton ))
```

<a id="sym-804557"></a>

## FDisplayClusterConfiguratorToolbarExtensions::CreateFreezeViewportsMenu::__anon00acb2df0202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.cpp, строка 58 · function

```
bool FDisplayClusterConfiguratorToolbarExtensions::CreateFreezeViewportsMenu::__anon00acb2df0202()
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [this]
59 Возвращает AreAnyViewportsFrozen()
```

<a id="sym-804558"></a>

## FDisplayClusterConfiguratorToolbarExtensions::UnfreezeAllViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.cpp, строка 88 · function

```
void FDisplayClusterConfiguratorToolbarExtensions::UnfreezeAllViewports()
```

AST · строки 88–99

```
90 Если (GEditor)
92   Объявляет — FScopedTransaction Transaction(LOCTEXT("UnfreezeViewports", "Unfreeze viewports"));
94   Цикл — for (TActorIterator<ADisplayClusterRootActor> It(GEditor->GetEditorWorldContext().World()); It; ++It)
96     Вызывает It->SetFreezeOuterViewports(false)
```

<a id="sym-804559"></a>

## FDisplayClusterConfiguratorToolbarExtensions::AreAnyViewportsFrozen

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.cpp, строка 101 · function

```
bool FDisplayClusterConfiguratorToolbarExtensions::AreAnyViewportsFrozen() const
```

AST · строки 101–119

```
103 Если (GEditor)
105   Если (const UWorld* World = GEditor->GetEditorWorldContext().World())
107     Цикл — for (TActorIterator<ADisplayClusterRootActor> It(World); It; ++It)
109       Объявляет — const UDisplayClusterConfigurationData* ConfigData = It->GetConfigData();
110       Если (ConfigData && ConfigData->StageSettings.bFreezeRenderOuterViewports)
112         Возвращает true
118 Возвращает false
```

<a id="sym-804560"></a>

## FDisplayClusterConfiguratorToolbarExtensions::ToggleFreezeViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.cpp, строка 121 · function

```
void FDisplayClusterConfiguratorToolbarExtensions::ToggleFreezeViewports(TWeakObjectPtr<ADisplayClusterRootActor> InRootActor)
```

AST · строки 121–136

```
123 Если (!InRootActor.IsValid())
125   Завершает вызов без значения
128 Объявляет — const UDisplayClusterConfigurationData* ConfigData = InRootActor->GetConfigData();
129 Если (!ConfigData)
131   Завершает вызов без значения
134 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ToggleFreezeViewportsTransaction", "Toggle Freeze Viewports for stage '{0}'"), FText::FromString(InRootActor->GetActorNameOrLabel())));
135 Вызывает InRootActor->SetFreezeOuterViewports(!ConfigData->StageSettings.bFreezeRenderOuterViewports)
```

<a id="sym-804561"></a>

## FDisplayClusterConfiguratorToolbarExtensions::AreViewportsFrozen

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.cpp, строка 138 · function

```
bool FDisplayClusterConfiguratorToolbarExtensions::AreViewportsFrozen(TWeakObjectPtr<ADisplayClusterRootActor> InRootActor) const
```

AST · строки 138–152

```
140 Если (!InRootActor.IsValid())
142   Возвращает false
145 Объявляет — const UDisplayClusterConfigurationData* ConfigData = InRootActor->GetConfigData();
146 Если (!ConfigData)
148   Возвращает false
151 Возвращает ConfigData->StageSettings.bFreezeRenderOuterViewports
```

<a id="sym-804562"></a>

## FDisplayClusterConfiguratorToolbarExtensions::RegisterToolbarExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.h, строка 17 · prototype

```
void FDisplayClusterConfiguratorToolbarExtensions::RegisterToolbarExtensions()
```

[Разбор связанной реализации](symbols-0805.md#sym-804553)

Комментарий исходника

```
Registers any toolbar extensions with the editor
```

<a id="sym-804563"></a>

## FDisplayClusterConfiguratorToolbarExtensions::UnregisterToolbarExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.h, строка 20 · prototype

```
void FDisplayClusterConfiguratorToolbarExtensions::UnregisterToolbarExtensions()
```

[Разбор связанной реализации](symbols-0805.md#sym-804555)

Комментарий исходника

```
Unregisters all registered toolbar extensions
```

<a id="sym-804564"></a>

## FDisplayClusterConfiguratorToolbarExtensions::CreateFreezeViewportsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.h, строка 23 · prototype

```
void FDisplayClusterConfiguratorToolbarExtensions::CreateFreezeViewportsMenu(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0805.md#sym-804556)

<a id="sym-804565"></a>

## FDisplayClusterConfiguratorToolbarExtensions::UnfreezeAllViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.h, строка 25 · prototype

```
void FDisplayClusterConfiguratorToolbarExtensions::UnfreezeAllViewports()
```

[Разбор связанной реализации](symbols-0805.md#sym-804558)

<a id="sym-804566"></a>

## FDisplayClusterConfiguratorToolbarExtensions::AreAnyViewportsFrozen

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.h, строка 26 · prototype

```
bool FDisplayClusterConfiguratorToolbarExtensions::AreAnyViewportsFrozen() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804559)

<a id="sym-804567"></a>

## FDisplayClusterConfiguratorToolbarExtensions::ToggleFreezeViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.h, строка 28 · prototype

```
void FDisplayClusterConfiguratorToolbarExtensions::ToggleFreezeViewports(TWeakObjectPtr<ADisplayClusterRootActor> InRootActor)
```

[Разбор связанной реализации](symbols-0805.md#sym-804560)

<a id="sym-804568"></a>

## FDisplayClusterConfiguratorToolbarExtensions::AreViewportsFrozen

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorToolbarExtensions.h, строка 29 · prototype

```
bool FDisplayClusterConfiguratorToolbarExtensions::AreViewportsFrozen(TWeakObjectPtr<ADisplayClusterRootActor> InRootActor) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804561)

<a id="sym-804569"></a>

## FDisplayClusterConfiguratorUtils::GenerateRootActorFromConfigFile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 29 · function

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorUtils::GenerateRootActorFromConfigFile(const FString & InFilename)
```

AST · строки 29–38

```
31 Объявляет — UDisplayClusterConfigurationData* NewConfig = IDisplayClusterConfiguration::Get().LoadConfig(InFilename);
32 Если (!NewConfig)
34   Возвращает nullptr
36 Записывает в NewConfig->PathToConfig значение InFilename
37 Возвращает GenerateRootActorFromConfigData(NewConfig)
```

<a id="sym-804570"></a>

## FDisplayClusterConfiguratorUtils::GenerateRootActorFromConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 40 · function

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorUtils::GenerateRootActorFromConfigData(UDisplayClusterConfigurationData * ConfigData)
```

AST · строки 40–47

```
43 Объявляет — ADisplayClusterRootActor* DefaultObject = NewObject<ADisplayClusterRootActor>();
44 Вызывает DefaultObject->InitializeFromConfig(ConfigData)
46 Возвращает DefaultObject
```

<a id="sym-804571"></a>

## FDisplayClusterConfiguratorUtils::CreateBlueprintFromRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 49 · function

```
UDisplayClusterBlueprint * FDisplayClusterConfiguratorUtils::CreateBlueprintFromRootActor(ADisplayClusterRootActor * RootActor,const FName & BlueprintName,UObject * Package)
```

AST · строки 49–88

```
52 Вызывает check(RootActor)
53 Вызывает check(Package)
55 Объявляет — const FString BlueprintNameStr = BlueprintName.ToString();
56 Если (UObject* ExistingObject = FindObject<UObject>(Package, *BlueprintNameStr))
58   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("FileExists", "Cannot create a new nDisplay blueprint with the name '{0}'. The file already exists."), FText::FromName(BlueprintName)));
61   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Error, "Cannot create a new nDisplay blueprint with the name '%ls'. The file already exists. To re-import right click on the file and use the context option instead.", *BlueprintNameStr)
64   Записывает в Info.bUseLargeFont значение false
65   Записывает в Info.ExpireDuration значение 5.0f
67   Объявляет — const TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
68   Если (Notification.IsValid())
70     Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
73   Возвращает nullptr
76 Объявляет — UDisplayClusterBlueprint* Blueprint = CastChecked<UDisplayClusterBlueprint>(FKismetEditorUtilities::CreateBlueprint(ADisplayClusterRootActor::StaticClass(), Package, BlueprintName, EBlueprintType::BPTYPE_Normal, UDisplayClusterBlueprint::StaticClass(), UDisplayClusterBlueprintGeneratedClass::StaticClass(), FName("CreateBlueprintFromRootActor")));
84 Вызывает AddRootActorComponentsToBlueprint(Blueprint, RootActor, false)
85 Вызывает UDisplayClusterConfiguratorFactory::SetupInitialBlueprintDocuments(Blueprint)
87 Возвращает Cast<UDisplayClusterBlueprint>(Blueprint)
```

<a id="sym-804572"></a>

## FDisplayClusterConfiguratorUtils::AddRootActorComponentsToBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 90 · function

```
void FDisplayClusterConfiguratorUtils::AddRootActorComponentsToBlueprint(UDisplayClusterBlueprint * Blueprint,ADisplayClusterRootActor * RootActor,const bool bCompile,USCS_Node * NewRootNode)
```

AST · строки 90–134

```
93 Объявляет — auto RemoveImplComponent = [&](UActorComponent* InComponent, TArray<UActorComponent*>& CompArray) { const FString VisCompName = InComponent->GetName() + GetImplSuffix(); if (UActorComponent* VisComponent = FindObjectFast<UActorComponent>(InComponent, *VisCompName)) { // The visualization component is already a default subobject of the root component. CompArray.Remove(VisComponent); } };
103 Объявляет — TArray<UActorComponent*> AllComponents = RootActor->GetComponents().Array();
104 Объявляет — TArray<UActorComponent*> AllComponentsCopy(AllComponents);
106 Перебор — for (UActorComponent* Comp : AllComponentsCopy)
108   Вызывает RemoveImplComponent(Comp, AllComponents)
112 Вызывает AllComponents.Remove(RootActor->GetRootComponent())
113 Вызывает AllComponents.Remove(RootActor->GetSyncTickComponent())
114 Вызывает AllComponents.Remove(RootActor->GetDefaultCamera())
116 Если (NewRootNode == nullptr)
119   Вызывает RemoveAllComponentsFromBlueprint(Blueprint)
120   Записывает в NewRootNode значение Blueprint->SimpleConstructionScript->GetDefaultSceneRootNode()
123 Объявляет — FKismetEditorUtilities::FAddComponentsToBlueprintParams AddCompParams;
124 Записывает в AddCompParams.bKeepMobility значение true
125 Записывает в AddCompParams.HarvestMode значение FKismetEditorUtilities::EAddComponentToBPHarvestMode::Harvest_UseComponentName
126 Записывает в AddCompParams.OptionalNewRootNode значение NewRootNode
128 Вызывает FKismetEditorUtilities::AddComponentsToBlueprint(Blueprint, AllComponents, AddCompParams)
130 Если (bCompile)
132   Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint)
```

<a id="sym-804573"></a>

## FDisplayClusterConfiguratorUtils::AddRootActorComponentsToBlueprint::__anon8c3e0f6d0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 94 · function

```
FDisplayClusterConfiguratorUtils::AddRootActorComponentsToBlueprint::__anon8c3e0f6d0102(UActorComponent* InComponent, TArray<UActorComponent*>& CompArray)
```

Лямбда AST · строки 94–101

```
93 Захват лямбды — [&]
95 Объявляет — const FString VisCompName = InComponent->GetName() + GetImplSuffix();
96 Если (UActorComponent* VisComponent = FindObjectFast<UActorComponent>(InComponent, *VisCompName))
99   Вызывает CompArray.Remove(VisComponent)
```

<a id="sym-804574"></a>

## FDisplayClusterConfiguratorUtils::RemoveAllComponentsFromBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 136 · function

```
void FDisplayClusterConfiguratorUtils::RemoveAllComponentsFromBlueprint(UBlueprint * Blueprint)
```

AST · строки 136–144

```
138 Объявляет — TArray<USCS_Node*> AllNodes = Blueprint->SimpleConstructionScript->GetAllNodes();
139 Перебор — for (USCS_Node* Node : AllNodes)
141   Вызывает RemoveAllChildrenNodes(Node)
142   Вызывает Blueprint->SimpleConstructionScript->RemoveNode(Node)
```

<a id="sym-804575"></a>

## FDisplayClusterConfiguratorUtils::RemoveAllChildrenNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 146 · function

```
void FDisplayClusterConfiguratorUtils::RemoveAllChildrenNodes(USCS_Node * InNode)
```

AST · строки 146–154

```
148 Объявляет — TArray<USCS_Node*> ChildrenNodes = InNode->GetChildNodes();
149 Перебор — for (USCS_Node* Node : ChildrenNodes)
151   Вызывает RemoveAllChildrenNodes(Node)
152   Вызывает InNode->RemoveChildNode(Node)
```

<a id="sym-804576"></a>

## FDisplayClusterConfiguratorUtils::FindBlueprintFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 156 · function

```
UDisplayClusterBlueprint * FDisplayClusterConfiguratorUtils::FindBlueprintFromObject(UObject * InObject)
```

AST · строки 156–178

```
158 Цикл — for (UObject* Owner = InObject; Owner; Owner = Owner->GetOuter())
160   Если (UDisplayClusterBlueprint* Blueprint = Cast<UDisplayClusterBlueprint>(Owner))
162     Возвращает Blueprint
164   Если (UDisplayClusterBlueprintGeneratedClass* GeneratedClass = Cast<UDisplayClusterBlueprintGeneratedClass>(Owner))
166     Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(GeneratedClass))
168       Возвращает Cast<UDisplayClusterBlueprint>(Blueprint)
171   Иначе
171     Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(Owner->GetClass()))
173       Возвращает Cast<UDisplayClusterBlueprint>(Blueprint)
177 Возвращает nullptr
```

<a id="sym-804577"></a>

## FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 180 · function

```
FDisplayClusterConfiguratorBlueprintEditor * FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(UObject * InObject)
```

AST · строки 180–190

```
183 Если (UDisplayClusterBlueprint* Blueprint = FindBlueprintFromObject(InObject))
185   Возвращает static_cast<FDisplayClusterConfiguratorBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()-> FindEditorForAsset(Blueprint, false))
189 Возвращает nullptr
```

<a id="sym-804578"></a>

## FDisplayClusterConfiguratorUtils::IsPrimaryNodeInConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 192 · function

```
bool FDisplayClusterConfiguratorUtils::IsPrimaryNodeInConfig(UDisplayClusterConfigurationData * ConfigData)
```

AST · строки 192–195

```
194 Возвращает ConfigData && ConfigData->Cluster && ConfigData->Cluster->Nodes.Num() > 0 && !ConfigData->Cluster->PrimaryNode.Id.IsEmpty()
```

<a id="sym-804579"></a>

## FDisplayClusterConfiguratorUtils::MarkDisplayClusterBlueprintAsModified

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 197 · function

```
void FDisplayClusterConfiguratorUtils::MarkDisplayClusterBlueprintAsModified(UObject * InObject,const bool bIsStructuralChange)
```

AST · строки 197–210

```
199 Если (UDisplayClusterBlueprint* Blueprint = FindBlueprintFromObject(InObject))
201   Если (bIsStructuralChange)
203     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
205   Иначе
207     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-804580"></a>

## FDisplayClusterConfiguratorUtils::CreateUniqueName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 212 · function

```
FName FDisplayClusterConfiguratorUtils::CreateUniqueName(const FName & TargetName,UClass * ObjectClass,UObject * ObjectOuter)
```

AST · строки 212–242

```
214 Объявляет — FString CandidateName = TargetName.ToString();
216 Если (StaticFindObject(ObjectClass, ObjectOuter, *CandidateName) == nullptr)
218   Возвращает TargetName
221 Объявляет — FString BaseCandidateName;
222 Объявляет — int32 LastUnderscoreIndex;
223 Объявляет — int32 NameIndex = 0;
224 Если (CandidateName.FindLastChar('_', LastUnderscoreIndex) && LexTryParseString(NameIndex, *CandidateName.RightChop(LastUnderscoreIndex + 1)))
226   Записывает в BaseCandidateName значение CandidateName.Left(LastUnderscoreIndex)
227   Операция — NameIndex++
229 Иначе
231   Записывает в BaseCandidateName значение CandidateName
232   Записывает в NameIndex значение 1
235 Объявляет — FString UniqueCandidateName = FString::Printf(TEXT("%s_%02i"), *BaseCandidateName, NameIndex);
236 Цикл с условием — while (StaticFindObject(ObjectClass, ObjectOuter, *UniqueCandidateName) != nullptr)
238   Операция — NameIndex++
239   Записывает в UniqueCandidateName значение FString::Printf(TEXT("%s_%02i"), *BaseCandidateName, NameIndex)
241 Возвращает *UniqueCandidateName
```

<a id="sym-804581"></a>

## FDisplayClusterConfiguratorUtils::FormatNDisplayComponentName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.cpp, строка 244 · function

```
FString FDisplayClusterConfiguratorUtils::FormatNDisplayComponentName(UClass * ComponentClass)
```

AST · строки 244–248

```
246 Вызывает check(ComponentClass)
247 Возвращает ComponentClass->GetDisplayNameText().ToString().Replace(TEXT(" "), TEXT("")).Replace(TEXT("NDisplay"), TEXT("nDisplay"))
```

<a id="sym-804582"></a>

## FDisplayClusterConfiguratorUtils::GenerateRootActorFromConfigFile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 20 · prototype

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorUtils::GenerateRootActorFromConfigFile(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0805.md#sym-804569)

Комментарий исходника

```
Loads a config file into memory and generates a root actor from it.
```

<a id="sym-804583"></a>

## FDisplayClusterConfiguratorUtils::GenerateRootActorFromConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 23 · prototype

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorUtils::GenerateRootActorFromConfigData(UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0805.md#sym-804570)

Комментарий исходника

```
Assemble a root actor with components generated.
```

<a id="sym-804584"></a>

## FDisplayClusterConfiguratorUtils::CreateBlueprintFromRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 26 · prototype

```
UDisplayClusterBlueprint * FDisplayClusterConfiguratorUtils::CreateBlueprintFromRootActor(ADisplayClusterRootActor * RootActor,const FName & BlueprintName,UObject * Package)
```

[Разбор связанной реализации](symbols-0805.md#sym-804571)

Комментарий исходника

```
Construct a blueprint with components from an assembled root actor.
```

<a id="sym-804585"></a>

## FDisplayClusterConfiguratorUtils::AddRootActorComponentsToBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 29 · prototype

```
void FDisplayClusterConfiguratorUtils::AddRootActorComponentsToBlueprint(UDisplayClusterBlueprint * Blueprint,ADisplayClusterRootActor * RootActor,const bool bCompile=true,USCS_Node * NewRootNode=nullptr)
```

[Разбор связанной реализации](symbols-0805.md#sym-804572)

Комментарий исходника

```
Harvest the root actor's dynamic components into an existing blueprint.
```

<a id="sym-804586"></a>

## FDisplayClusterConfiguratorUtils::RemoveAllComponentsFromBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 32 · prototype

```
void FDisplayClusterConfiguratorUtils::RemoveAllComponentsFromBlueprint(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0805.md#sym-804574)

Комментарий исходника

```
Recursively remove all components from a blueprint.
```

<a id="sym-804587"></a>

## FDisplayClusterConfiguratorUtils::RemoveAllChildrenNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 35 · prototype

```
void FDisplayClusterConfiguratorUtils::RemoveAllChildrenNodes(USCS_Node * InNode)
```

[Разбор связанной реализации](symbols-0805.md#sym-804575)

Комментарий исходника

```
Recursively remove all nodes from a node.
```

<a id="sym-804588"></a>

## FDisplayClusterConfiguratorUtils::FindBlueprintFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 38 · prototype

```
UDisplayClusterBlueprint * FDisplayClusterConfiguratorUtils::FindBlueprintFromObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0805.md#sym-804576)

Комментарий исходника

```
Search up the outer objects for a DisplayCluster Blueprint.
```

<a id="sym-804589"></a>

## FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 41 · prototype

```
FDisplayClusterConfiguratorBlueprintEditor * FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0805.md#sym-804577)

Комментарий исходника

```
Locate an open Blueprint Editor for the object.
```

<a id="sym-804590"></a>

## FDisplayClusterConfiguratorUtils::IsPrimaryNodeInConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 44 · prototype

```
bool FDisplayClusterConfiguratorUtils::IsPrimaryNodeInConfig(UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0805.md#sym-804578)

Комментарий исходника

```
Checks if a primary node is present in a config.
```

<a id="sym-804591"></a>

## FDisplayClusterConfiguratorUtils::MarkDisplayClusterBlueprintAsModified

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 52 · prototype

```
void FDisplayClusterConfiguratorUtils::MarkDisplayClusterBlueprintAsModified(UObject * InObject,const bool bIsStructuralChange)
```

[Разбор связанной реализации](symbols-0805.md#sym-804579)

Комментарий исходника

```
Find the blueprint associated with the object and signal it should be recompiled.

@param InObject An object that is the blueprint or owned by the blueprint.
@param bIsStructuralChange Perform a skeleton recompile of the blueprint.
```

<a id="sym-804592"></a>

## FDisplayClusterConfiguratorUtils::CreateUniqueName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 55 · prototype

```
FName FDisplayClusterConfiguratorUtils::CreateUniqueName(const FName & TargetName,UClass * ObjectClass,UObject * ObjectOuter)
```

[Разбор связанной реализации](symbols-0805.md#sym-804580)

Комментарий исходника

```
Calculate and return a unique name for a given object outer.
```

<a id="sym-804593"></a>

## FDisplayClusterConfiguratorUtils::GetImplSuffix

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 58 · function

```
FString FDisplayClusterConfiguratorUtils::GetImplSuffix()
```

Возвращает результат TEXT с аргументами "_impl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает TEXT("_impl")
```

<a id="sym-804594"></a>

## FDisplayClusterConfiguratorUtils::FormatNDisplayComponentName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorUtils.h, строка 61 · prototype

```
FString FDisplayClusterConfiguratorUtils::FormatNDisplayComponentName(UClass * ComponentClass)
```

[Разбор связанной реализации](symbols-0805.md#sym-804581)

Комментарий исходника

```
Format an nDisplay component name correctly.
```

<a id="sym-804595"></a>

## FDisplayClusterConfiguratorVersionUtils::UpdateBlueprintsToNewVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.cpp, строка 30 · function

```
void FDisplayClusterConfiguratorVersionUtils::UpdateBlueprintsToNewVersion()
```

AST · строки 30–178

```
32 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry")).Get();
34 Объявляет — TArray<FAssetData> OutAssets;
35 Вызывает AssetRegistry.GetAssetsByClass(UDisplayClusterBlueprint::StaticClass()->GetClassPathName(), OutAssets, true)
36 Вызывает AssetRegistry.GetAssetsByClass(UDisplayClusterConfiguratorEditorData::StaticClass()->GetClassPathName(), OutAssets, true)
38 Объявляет — bool bIsAssetVersionNotSupported = false;
40 Объявляет — TArray<FAssetData> AssetsToUpdate;
41 Перебор — for (const FAssetData& Asset : OutAssets)
43   Объявляет — int32 Version;
45   Объявляет — const bool bVersionFound = Asset.GetTagValue(GET_MEMBER_NAME_CHECKED(UDisplayClusterBlueprint, AssetVersion), Version);
46   Если (!bVersionFound || !IsBlueprintUpToDate(Version))
48     Вызывает AssetsToUpdate.Add(Asset)
49     Переходит к следующей итерации — continue;
52   Если (IsBlueprintFromNewerPluginVersion(Version))
55     Записывает в bIsAssetVersionNotSupported значение true
59 Если (bIsAssetVersionNotSupported)
62   Объявляет — FNotificationInfo Info(LOCTEXT("DisplayClusterAssetsFromNewerVersion", "nDisplay assets are from a newer version of the plugin!\nPlease update nDisplay."));
63   Записывает в Info.bFireAndForget значение false
64   Записывает в Info.bUseLargeFont значение false
65   Записывает в Info.bUseThrobber значение false
66   Записывает в Info.FadeOutDuration значение 0.25f
67   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("DisplayClusterWrongVersionDismiss", "Dismiss"), LOCTEXT("DisplayClusterWrongVersionDismissTT", "Dismiss this notification"), FSimpleDelegate::CreateStatic(&FDisplayClusterConfiguratorVersionUtils::DismissWrongVersionNotification)))
70   Записывает в WrongVersionNotification значение FSlateNotificationManager::Get().AddNotification(Info)
71   Вызывает WrongVersionNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
74 Если (AssetsToUpdate.Num() > 0)
76   Объявляет — FScopedSlowTask Feedback(AssetsToUpdate.Num(), NSLOCTEXT("DisplayCluster", "DisplayClusterAssetUpdate", "Updating nDisplay assets to the current version..."));
77   Объявляет — bool bHasErrors = false;
79   Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
80   Если (Settings->bDisplayAssetUpdateProgress)
82     Вызывает Feedback.MakeDialog(true)
85   Перебор — for (FAssetData& Asset : AssetsToUpdate)
87     Объявляет — UDisplayClusterBlueprint* Blueprint = Cast<UDisplayClusterBlueprint>(Asset.GetAsset());
88     Если (Blueprint)
93     Иначе
93       Если (UDisplayClusterConfiguratorEditorData* Data = Cast<UDisplayClusterConfiguratorEditorData>(Asset.GetAsset()))
96         Если (!Data->bConvertedToBlueprint)
98           Объявляет — UDisplayClusterConfiguratorEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UDisplayClusterConfiguratorEditorSubsystem>();
99           Вызывает check(EditorSubsystem)
101           Объявляет — UPackage* Package = Data->GetPackage();
102           Объявляет — FString PackageName = Package->GetName();
103           Объявляет — FName ObjectName = Data->GetFName();
108           Объявляет — FString NewBaseName = PackageName + "_BlueprintConverted";
109           Объявляет — FName NewObjectName = *NewBaseName;
110           Объявляет — FString NewPackageName = NewBaseName;
112           Объявляет — int32 Count = 0;
113           Цикл с условием — while (FindPackage(nullptr, *NewPackageName) != nullptr)
115             Записывает в NewPackageName значение NewBaseName + "_" + FString::FromInt(Count++)
116             Записывает в NewObjectName значение *NewPackageName
119           Записывает в Package значение CreatePackage(*NewPackageName)
120           Вызывает Package->MarkAsFullyLoaded()
122           Объявляет — const FString ConfigPath = Data->PathToConfig;
123           Записывает в Blueprint значение EditorSubsystem->ImportAsset(Package, NewObjectName, ConfigPath)
126           Если (Blueprint)
128             Вызывает FAssetRegistryModule::AssetCreated(Blueprint)
131             Объявляет — const bool bObjectDeleted = ObjectTools::DeleteSingleObject(Data, true);
132             Если (bObjectDeleted)
135               Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
137               Вызывает Package->Rename(*PackageName, nullptr, REN_DontCreateRedirectors)
138               Вызывает Blueprint->Rename(*ObjectName.ToString(), nullptr, REN_DontCreateRedirectors)
140             Иначе
143               Записывает в Data->bConvertedToBlueprint значение true
144               Вызывает Data->MarkPackageDirty()
150     Если (Blueprint)
152       Вызывает SetToLatestVersion(Blueprint)
153       Вызывает Blueprint->MarkPackageDirty()
155     Иначе
157       Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Error, "Could not update asset: %ls", *Asset.AssetName.ToString())
158       Записывает в bHasErrors значение true
161     Обновляет Feedback.CompletedWork операцией += с 1
164   Если (bHasErrors)
166     Объявляет — FNotificationInfo Info(LOCTEXT("DisplayClusterFailedToUpdateAssets", "Failed to update one or more nDisplay assets. See the output log for errors."));
167     Записывает в Info.bFireAndForget значение false
168     Записывает в Info.bUseLargeFont значение false
169     Записывает в Info.bUseThrobber значение false
170     Записывает в Info.FadeOutDuration значение 0.25f
171     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("DisplayClusterUpdateFailedDismiss", "Dismiss"), LOCTEXT("DisplayClusterUpdateFailedTT", "Dismiss this notification"), FSimpleDelegate::CreateStatic(&FDisplayClusterConfiguratorVersionUtils::DismissFailedUpdateNotification)))
174     Записывает в ErrorUpdatingAssetsNotification значение FSlateNotificationManager::Get().AddNotification(Info)
175     Вызывает ErrorUpdatingAssetsNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-804596"></a>

## FDisplayClusterConfiguratorVersionUtils::IsBlueprintUpToDate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.cpp, строка 180 · function

```
bool FDisplayClusterConfiguratorVersionUtils::IsBlueprintUpToDate(int32 CompareVersion)
```

AST · строки 180–183

```
182 Возвращает CompareVersion >= GetCurrentBlueprintVersion()
```

<a id="sym-804597"></a>

## FDisplayClusterConfiguratorVersionUtils::IsBlueprintUpToDate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.cpp, строка 185 · function

```
bool FDisplayClusterConfiguratorVersionUtils::IsBlueprintUpToDate(UDisplayClusterBlueprint * Blueprint)
```

AST · строки 185–189

```
187 Объявляет — const int32 Version = Blueprint->AssetVersion;
188 Возвращает IsBlueprintUpToDate(Version)
```

<a id="sym-804598"></a>

## FDisplayClusterConfiguratorVersionUtils::IsBlueprintFromNewerPluginVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.cpp, строка 191 · function

```
bool FDisplayClusterConfiguratorVersionUtils::IsBlueprintFromNewerPluginVersion(int32 CompareVersion)
```

AST · строки 191–194

```
193 Возвращает CompareVersion > GetCurrentBlueprintVersion()
```

<a id="sym-804599"></a>

## FDisplayClusterConfiguratorVersionUtils::SetToLatestVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.cpp, строка 196 · function

```
void FDisplayClusterConfiguratorVersionUtils::SetToLatestVersion(UBlueprint * Blueprint)
```

AST · строки 196–202

```
198 Если (UDisplayClusterBlueprint* DCBlueprint = Cast<UDisplayClusterBlueprint>(Blueprint))
200   Записывает в DCBlueprint->AssetVersion значение GetCurrentBlueprintVersion()
```

<a id="sym-804600"></a>

## FDisplayClusterConfiguratorVersionUtils::DismissWrongVersionNotification

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.cpp, строка 204 · function

```
void FDisplayClusterConfiguratorVersionUtils::DismissWrongVersionNotification()
```

AST · строки 204–207

```
206 Вызывает WrongVersionNotification.Pin()->ExpireAndFadeout()
```

<a id="sym-804601"></a>

## FDisplayClusterConfiguratorVersionUtils::DismissFailedUpdateNotification

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.cpp, строка 209 · function

```
void FDisplayClusterConfiguratorVersionUtils::DismissFailedUpdateNotification()
```

AST · строки 209–212

```
211 Вызывает ErrorUpdatingAssetsNotification.Pin()->ExpireAndFadeout()
```

<a id="sym-804602"></a>

## UDisplayClusterConfiguratorEditorData::UDisplayClusterConfiguratorEditorData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.h, строка 27 · function

```
UDisplayClusterConfiguratorEditorData::UDisplayClusterConfiguratorEditorData()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-804603"></a>

## FDisplayClusterConfiguratorVersionUtils::GetCurrentBlueprintVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.h, строка 50 · function

```
int32 FDisplayClusterConfiguratorVersionUtils::GetCurrentBlueprintVersion()
```

AST · строки 50–50

```
50 Возвращает DISPLAYCLUSTER_BP_VERSION
```

<a id="sym-804604"></a>

## FDisplayClusterConfiguratorVersionUtils::UpdateBlueprintsToNewVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.h, строка 53 · prototype

```
void FDisplayClusterConfiguratorVersionUtils::UpdateBlueprintsToNewVersion()
```

[Разбор связанной реализации](symbols-0805.md#sym-804595)

Комментарий исходника

```
Check all display cluster blueprints and update to a new version if necessary.
```

<a id="sym-804605"></a>

## FDisplayClusterConfiguratorVersionUtils::IsBlueprintUpToDate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.h, строка 56 · prototype

```
bool FDisplayClusterConfiguratorVersionUtils::IsBlueprintUpToDate(int32 CompareVersion)
```

[Разбор связанной реализации](symbols-0805.md#sym-804596)

Комментарий исходника

```
Checks if the blueprint needs an update.
```

<a id="sym-804606"></a>

## FDisplayClusterConfiguratorVersionUtils::IsBlueprintUpToDate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.h, строка 59 · prototype

```
bool FDisplayClusterConfiguratorVersionUtils::IsBlueprintUpToDate(UDisplayClusterBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0805.md#sym-804597)

Комментарий исходника

```
Checks if a blueprint is up to date.
```

<a id="sym-804607"></a>

## FDisplayClusterConfiguratorVersionUtils::IsBlueprintFromNewerPluginVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.h, строка 62 · prototype

```
bool FDisplayClusterConfiguratorVersionUtils::IsBlueprintFromNewerPluginVersion(int32 CompareVersion)
```

[Разбор связанной реализации](symbols-0805.md#sym-804598)

Комментарий исходника

```
Checks if the blueprint is from a new plugin version than installed.
```

<a id="sym-804608"></a>

## FDisplayClusterConfiguratorVersionUtils::SetToLatestVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.h, строка 65 · prototype

```
void FDisplayClusterConfiguratorVersionUtils::SetToLatestVersion(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0805.md#sym-804599)

Комментарий исходника

```
Sets the version tag of the asset.
```

<a id="sym-804609"></a>

## FDisplayClusterConfiguratorVersionUtils::DismissWrongVersionNotification

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.h, строка 68 · prototype

```
void FDisplayClusterConfiguratorVersionUtils::DismissWrongVersionNotification()
```

[Разбор связанной реализации](symbols-0805.md#sym-804600)

<a id="sym-804610"></a>

## FDisplayClusterConfiguratorVersionUtils::DismissFailedUpdateNotification

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/DisplayClusterConfiguratorVersionUtils.h, строка 69 · prototype

```
void FDisplayClusterConfiguratorVersionUtils::DismissFailedUpdateNotification()
```

[Разбор связанной реализации](symbols-0805.md#sym-804601)

<a id="sym-804611"></a>

## FDisplayClusterConfiguratorMPCDIImporter::ImportMPCDIIntoBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.cpp, строка 22 · function

```
bool FDisplayClusterConfiguratorMPCDIImporter::ImportMPCDIIntoBlueprint(const FString & InFilePath,UDisplayClusterBlueprint * InBlueprint,const FDisplayClusterConfiguratorMPCDIImporterParams & InParams)
```

AST · строки 22–168

```
24 Объявляет — const FString MPCDIFileFullPath = DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(InFilePath);
25 Если (MPCDIFileFullPath.IsEmpty())
27   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Error, "Could not find the MPCDI file '%ls'.", *InFilePath)
28   Возвращает false
31 Объявляет — TMap<FString, TMap<FString, FDisplayClusterWarpMPCDIAttributes>> MPCDIFile;
32 Если (!IDisplayClusterWarp::Get().ReadMPCDFileStructure(InFilePath, MPCDIFile))
34   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Error, "Could not read the data from the MPCDI file '%ls'.", *InFilePath)
35   Возвращает false
40 Объявляет — const FName OriginComponentName = !InParams.OriginComponentName.IsNone() ? InParams.OriginComponentName : TEXT("RootComponent");
42 Объявляет — USCS_Node* OriginNode = nullptr;
43 Объявляет — UDisplayClusterCameraComponent* OriginComponent = Cast<UDisplayClusterCameraComponent>(FindBlueprintSceneComponent(InBlueprint, OriginComponentName, &OriginNode));
48 Объявляет — bool bAnyRegionFailed = false;
50 Объявляет — FIPv4Address CurrentIPAddress = InParams.HostStartingIPAddress;
51 Перебор — for (const TPair<FString, TMap<FString, FDisplayClusterWarpMPCDIAttributes>>& Buffer : MPCDIFile)
53   Перебор — for (const TPair<FString, FDisplayClusterWarpMPCDIAttributes>& Region : Buffer.Value)
55     Если (InParams.bCreateStageGeometryComponents)
58       Если (Region.Value.ProfileType == EDisplayClusterWarpProfileType::warp_2D)
60         Объявляет — bool bFoundExistingScreen = false;
61         Объявляет — USCS_Node* ScreenNode = FindOrCreateScreenNodeForRegion(InBlueprint, Region.Key, bFoundExistingScreen);
62         Если (ScreenNode)
64           Объявляет — UDisplayClusterScreenComponent* ScreenComponent = CastChecked<UDisplayClusterScreenComponent>(ScreenNode->GetActualComponentTemplate(InBlueprint->GetGeneratedClass()));
65           Вызывает ConfigureScreenComponentFrom2DProfileRegion(ScreenComponent, OriginComponent, Region.Value, InParams)
68           Если (!bFoundExistingScreen)
70             Объявляет — USCS_Node* ParentNode = nullptr;
71             Объявляет — USceneComponent* ParentComponent = nullptr;
72             Если (InParams.ParentComponentName.IsNone())
74               Записывает в ParentComponent значение InBlueprint->SimpleConstructionScript->GetSceneRootComponentTemplate(false, &ParentNode)
76             Иначе
78               Записывает в ParentComponent значение FindBlueprintSceneComponent(InBlueprint, InParams.ParentComponentName, &ParentNode)
81             Если (ParentNode && ParentNode->GetSCS() == InBlueprint->SimpleConstructionScript)
83               Вызывает ParentNode->AddChildNode(ScreenNode)
85             Иначе
87               Вызывает ScreenNode->SetParent(ParentComponent)
88               Вызывает InBlueprint->SimpleConstructionScript->AddNode(ScreenNode)
95     Объявляет — bool bFoundExistingViewport = false;
96     Объявляет — UDisplayClusterConfigurationViewport* Viewport = FindOrCreateViewportForRegion(InBlueprint, Region.Key, bFoundExistingViewport);
97     Если (Viewport)
99       Вызывает ConfigureViewportFromRegion(Viewport, Region.Value, InParams)
101       Если (!bFoundExistingViewport)
103         Объявляет — FDisplayClusterConfiguratorProjectionPolicyViewModel ProjectionPolicyViewModel(Viewport);
105         Вызывает ProjectionPolicyViewModel.SetPolicyType(DisplayClusterProjectionStrings::projection::MPCDI)
107         Вызывает ProjectionPolicyViewModel.SetParameterValue(DisplayClusterProjectionStrings::cfg::mpcdi::MPCDITypeKey, DisplayClusterProjectionStrings::cfg::mpcdi::TypeMPCDI)
108         Вызывает ProjectionPolicyViewModel.SetParameterValue(DisplayClusterProjectionStrings::cfg::mpcdi::File, MPCDIFileFullPath)
109         Вызывает ProjectionPolicyViewModel.SetParameterValue(DisplayClusterProjectionStrings::cfg::mpcdi::Buffer, Buffer.Key)
110         Вызывает ProjectionPolicyViewModel.SetParameterValue(DisplayClusterProjectionStrings::cfg::mpcdi::Region, Region.Key)
111         Вызывает ProjectionPolicyViewModel.SetParameterValue(DisplayClusterProjectionStrings::cfg::mpcdi::EnablePreview, TEXT("true"))
114         Объявляет — const FString ProfileName = UE::DisplayClusterProjectionHelpers::MPCDI::ProfileTypeToString(Region.Value.ProfileType);
115         Вызывает ProjectionPolicyViewModel.SetParameterValue(DisplayClusterProjectionStrings::cfg::mpcdi::MPCDIType, ProfileName)
117         Если (Region.Value.ProfileType == EDisplayClusterWarpProfileType::warp_2D && InParams.bCreateStageGeometryComponents)
119           Вызывает ProjectionPolicyViewModel.SetParameterValue(DisplayClusterProjectionStrings::cfg::mpcdi::Component, GetScreenNameForRegion(Region.Key))
122         Если (!InParams.ParentComponentName.IsNone())
124           Вызывает ProjectionPolicyViewModel.SetParameterValue(DisplayClusterProjectionStrings::cfg::mpcdi::Origin, InParams.ParentComponentName.ToString())
127         Если (UDisplayClusterConfigurationClusterNode* ClusterNode = Cast<UDisplayClusterConfigurationClusterNode>(Viewport->GetOuter()))
129           Объявляет — FDisplayClusterConfiguratorClusterNodeViewModel ClusterNodeViewModel(ClusterNode);
130           Вызывает ClusterNodeViewModel.SetHost(CurrentIPAddress.ToString())
137       Объявляет — UDisplayClusterConfigurationData* const ConfigData = InBlueprint->GetOrLoadConfig();
138       Объявляет — UDisplayClusterConfigurationCluster* const Cluster = ConfigData ? ConfigData->Cluster.Get() : nullptr;
142       Если (Cluster != nullptr && IsValid(Cluster))
147         Объявляет — const bool bHasValidPrimaryNode = IsValid(Cluster->Nodes.FindRef(Cluster->PrimaryNode.Id));
148         Если (!bHasValidPrimaryNode)
150           Вызывает Cluster->Modify()
151           Записывает в Cluster->PrimaryNode.Id значение GetClusterNodeNameForRegion(Region.Key)
155       Если (InParams.bIncrementHostIPAddress)
157         Операция — ++CurrentIPAddress.Value
160     Иначе
162       Записывает в bAnyRegionFailed значение true
167 Возвращает !bAnyRegionFailed
```

<a id="sym-804612"></a>

## FDisplayClusterConfiguratorMPCDIImporter::FindOrCreateScreenNodeForRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.cpp, строка 170 · function

```
USCS_Node * FDisplayClusterConfiguratorMPCDIImporter::FindOrCreateScreenNodeForRegion(UDisplayClusterBlueprint * InBlueprint,const FString & RegionId,bool & bOutFoundExistingScreen)
```

AST · строки 170–182

```
172 Записывает в bOutFoundExistingScreen значение false
174 Объявляет — const FString ScreenName = GetScreenNameForRegion(RegionId);
175 Если (USCS_Node* ExistingScreenNode = InBlueprint->SimpleConstructionScript->FindSCSNode(*ScreenName))
177   Записывает в bOutFoundExistingScreen значение true
178   Возвращает ExistingScreenNode
181 Возвращает InBlueprint->SimpleConstructionScript->CreateNode(UDisplayClusterScreenComponent::StaticClass(), *ScreenName)
```

<a id="sym-804613"></a>

## FDisplayClusterConfiguratorMPCDIImporter::ConfigureScreenComponentFrom2DProfileRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.cpp, строка 184 · function

```
void FDisplayClusterConfiguratorMPCDIImporter::ConfigureScreenComponentFrom2DProfileRegion(UDisplayClusterScreenComponent * InScreenComponent,USceneComponent * InOriginComponent,const FDisplayClusterWarpMPCDIAttributes & InAttributes,const FDisplayClusterConfiguratorMPCDIImporterParams & InParams)
```

AST · строки 184–222

```
190 Объявляет — FVector ScreenPosition;
191 Объявляет — FVector2D ScreenSize;
192 Если (!InAttributes.CalcProfile2DScreen(ScreenPosition, ScreenSize))
194   Завершает вызов без значения
197 Если (InOriginComponent)
203   Объявляет — FTransform ViewPointTransform = FTransform::Identity;
204   Цикл — for (const USceneComponent* Comp = InOriginComponent; Comp != nullptr; Comp = Comp->GetAttachParent())
206     Обновляет ViewPointTransform операцией *= с Comp->GetRelativeTransform()
210   Объявляет — FTransform ScreenTransform = FTransform::Identity;
211   Цикл — for (const USceneComponent* Comp = InScreenComponent->GetAttachParent(); Comp != nullptr; Comp = Comp->GetAttachParent())
213     Обновляет ScreenTransform операцией *= с Comp->GetRelativeTransform()
216   Объявляет — FTransform ViewPointToScreen = ViewPointTransform * ScreenTransform.Inverse();
217   Записывает в ScreenPosition значение ViewPointToScreen.TransformPositionNoScale(ScreenPosition)
220 Вызывает InScreenComponent->SetRelativeLocation(ScreenPosition)
221 Вызывает InScreenComponent->SetScreenSize(ScreenSize)
```

<a id="sym-804614"></a>

## FDisplayClusterConfiguratorMPCDIImporter::FindOrCreateViewportForRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.cpp, строка 224 · function

```
UDisplayClusterConfigurationViewport * FDisplayClusterConfiguratorMPCDIImporter::FindOrCreateViewportForRegion(UDisplayClusterBlueprint * InBlueprint,const FString & RegionId,bool & bOutFoundExistingViewport)
```

AST · строки 224–296

```
228 Объявляет — const UDisplayClusterConfigurationData* const ConfigData = InBlueprint ? InBlueprint->GetOrLoadConfig() : nullptr;
229 Если (!ConfigData || !IsValid(ConfigData->Cluster))
231   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Error, "Could not create a viewport for MPCDI region '%ls': the nDisplay config cluster of '%ls' could not be resolved. " "Recompile and save the nDisplay config, then try again.", *RegionId, InBlueprint ? *InBlueprint->GetName() : TEXT("<null blueprint>"))
236   Возвращает nullptr
239 Объявляет — UDisplayClusterConfigurationViewport* Viewport = nullptr;
240 Записывает в bOutFoundExistingViewport значение false
242 Объявляет — const FString ViewportName = GetViewportNameForRegion(RegionId);
243 Объявляет — UDisplayClusterConfigurationCluster* Cluster = ConfigData->Cluster;
244 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& NodePair : Cluster->Nodes)
248   Если (!IsValid(NodePair.Value) || NodePair.Key.IsEmpty())
250     Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cluster node '%ls' could not be resolved and was skipped while looking for viewport '%ls'. " "Recompile and save the nDisplay config to clear this.", *NodePair.Key, *ViewportName)
255     Переходит к следующей итерации — continue;
261   Объявляет — UDisplayClusterConfigurationViewport* const ExistingViewport = NodePair.Value->Viewports.FindRef(ViewportName);
262   Если (IsValid(ExistingViewport))
264     Записывает в Viewport значение ExistingViewport
265     Записывает в bOutFoundExistingViewport значение true
266     Выходит из ближайшего цикла или switch — break;
270 Если (!Viewport)
272   Записывает в bOutFoundExistingViewport значение false
274   Объявляет — const FString NodeName = GetClusterNodeNameForRegion(RegionId);
275   Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNodeTemplate = NewObject<UDisplayClusterConfigurationClusterNode>(InBlueprint, NAME_None, RF_Transactional | RF_ArchetypeObject | RF_Public);
279   Объявляет — UDisplayClusterConfigurationClusterNode* NewClusterNode = UE::DisplayClusterConfiguratorClusterUtils::AddClusterNodeToCluster(ClusterNodeTemplate, Cluster, NodeName);
280   Если (NewClusterNode)
282     Объявляет — UDisplayClusterConfigurationViewport* ViewportTemplate = NewObject<UDisplayClusterConfigurationViewport>(InBlueprint, NAME_None, RF_Transactional | RF_ArchetypeObject | RF_Public);
283     Записывает в Viewport значение UE::DisplayClusterConfiguratorClusterUtils::AddViewportToClusterNode(ViewportTemplate, NewClusterNode, ViewportName)
285   Иначе
290     Вызывает ClusterNodeTemplate->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty)
291     Вызывает ClusterNodeTemplate->SetFlags(RF_Transient)
295 Возвращает Viewport
```

<a id="sym-804615"></a>

## FDisplayClusterConfiguratorMPCDIImporter::ConfigureViewportFromRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.cpp, строка 298 · function

```
void FDisplayClusterConfiguratorMPCDIImporter::ConfigureViewportFromRegion(UDisplayClusterConfigurationViewport * InViewport,const FDisplayClusterWarpMPCDIAttributes & InAttributes,const FDisplayClusterConfiguratorMPCDIImporterParams & InParams)
```

AST · строки 298–313

```
300 Если (UDisplayClusterConfigurationClusterNode* ClusterNode = Cast<UDisplayClusterConfigurationClusterNode>(InViewport->GetOuter()))
302   Объявляет — FDisplayClusterConfiguratorClusterNodeViewModel ClusterNodeViewModel(ClusterNode);
303   Вызывает ClusterNodeViewModel.SetWindowRect(FDisplayClusterConfigurationRectangle(0, 0, InAttributes.Region.Resolution.X, InAttributes.Region.Resolution.Y))
306 Объявляет — FDisplayClusterConfiguratorViewportViewModel ViewportViewModel(InViewport);
307 Вызывает ViewportViewModel.SetRegion(FDisplayClusterConfigurationRectangle(0, 0, InAttributes.Region.Resolution.X, InAttributes.Region.Resolution.Y))
309 Если (InParams.ViewPointComponentName != NAME_None)
311   Вызывает ViewportViewModel.SetCamera(InParams.ViewPointComponentName.ToString())
```

<a id="sym-804616"></a>

## FDisplayClusterConfiguratorMPCDIImporter::FindBlueprintSceneComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.cpp, строка 315 · function

```
USceneComponent * FDisplayClusterConfiguratorMPCDIImporter::FindBlueprintSceneComponent(UDisplayClusterBlueprint * InBlueprint,const FName & ComponentName,USCS_Node ** OutComponentNode)
```

AST · строки 315–369

```
317 Записывает в *OutComponentNode значение nullptr
319 Объявляет — UClass* GeneratedClass = InBlueprint->GetGeneratedClass();
320 Объявляет — UClass* ParentClass = InBlueprint->ParentClass;
322 Объявляет — AActor* CDO = Cast<AActor>(GeneratedClass->GetDefaultObject(false));
323 Если (CDO == nullptr && ParentClass != nullptr)
325   Записывает в CDO значение Cast<AActor>(ParentClass->GetDefaultObject(false))
329 Объявляет — USceneComponent* FoundComponent = nullptr;
330 Если (CDO)
332   Если (ComponentName.IsNone())
334     Возвращает FoundComponent = CDO->GetRootComponent()
337   Перебор — for (UActorComponent* Component : CDO->GetComponents())
339     Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
341       Если (SceneComponent->GetFName() == ComponentName)
343         Записывает в FoundComponent значение SceneComponent
344         Выходит из ближайшего цикла или switch — break;
351 Если (!FoundComponent)
353   Если (ComponentName.IsNone())
355     Возвращает nullptr
358   Если (USCS_Node* FoundNode = InBlueprint->SimpleConstructionScript->FindSCSNode(ComponentName))
360     Если (FoundNode->ComponentTemplate && FoundNode->ComponentTemplate->IsA<USceneComponent>())
362       Записывает в *OutComponentNode значение FoundNode
363       Записывает в FoundComponent значение Cast<USceneComponent>(FoundNode->ComponentTemplate)
368 Возвращает FoundComponent
```

<a id="sym-804617"></a>

## FDisplayClusterConfiguratorMPCDIImporter::GetScreenNameForRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.cpp, строка 371 · function

```
FString FDisplayClusterConfiguratorMPCDIImporter::GetScreenNameForRegion(const FString & RegionId)
```

AST · строки 371–374

```
373 Возвращает FString::Printf(TEXT("%s_Screen"), *RegionId)
```

<a id="sym-804618"></a>

## FDisplayClusterConfiguratorMPCDIImporter::GetClusterNodeNameForRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.cpp, строка 376 · function

```
FString FDisplayClusterConfiguratorMPCDIImporter::GetClusterNodeNameForRegion(const FString & RegionId)
```

AST · строки 376–379

```
378 Возвращает FString::Printf(TEXT("%s_Node"), *RegionId)
```

<a id="sym-804619"></a>

## FDisplayClusterConfiguratorMPCDIImporter::GetViewportNameForRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.cpp, строка 381 · function

```
FString FDisplayClusterConfiguratorMPCDIImporter::GetViewportNameForRegion(const FString & RegionId)
```

AST · строки 381–384

```
383 Возвращает FString::Printf(TEXT("%s_Viewport"), *RegionId)
```

<a id="sym-804620"></a>

## FDisplayClusterConfiguratorMPCDIImporter::ImportMPCDIIntoBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.h, строка 48 · prototype

```
bool FDisplayClusterConfiguratorMPCDIImporter::ImportMPCDIIntoBlueprint(const FString & InFilePath,UDisplayClusterBlueprint * InBlueprint,const FDisplayClusterConfiguratorMPCDIImporterParams & InParams)
```

[Разбор связанной реализации](symbols-0805.md#sym-804611)

Комментарий исходника

```
Imports the specified MPCDI file into the specified nDisplay config blueprint, configurating the blueprint to match the MPCDI file configuration
@param InFilePath - The file path to the MPCDI file to import
@param InBlueprint - The blueprint to write the MPCDI configuration to
@param InParams - The parameters to use when importing the MPCDI config
```

<a id="sym-804621"></a>

## FDisplayClusterConfiguratorMPCDIImporter::FindOrCreateScreenNodeForRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.h, строка 58 · prototype

```
USCS_Node * FDisplayClusterConfiguratorMPCDIImporter::FindOrCreateScreenNodeForRegion(UDisplayClusterBlueprint * InBlueprint,const FString & RegionId,bool & bOutFoundExistingScreen)
```

[Разбор связанной реализации](symbols-0805.md#sym-804612)

Комментарий исходника

```
Attempts to find an existing SCS screen node for the specified region, and if one is not found, creates a new node

@param InBlueprint - The blueprint to find the node on
@param RegionId - The ID of the region to find an existing node for
@param bOutFoundExistingScreen - An out param indicating if an existing node was found or not
```

<a id="sym-804622"></a>

## FDisplayClusterConfiguratorMPCDIImporter::ConfigureScreenComponentFrom2DProfileRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.h, строка 68 · prototype

```
void FDisplayClusterConfiguratorMPCDIImporter::ConfigureScreenComponentFrom2DProfileRegion(UDisplayClusterScreenComponent * InScreenComponent,USceneComponent * InOriginComponent,const FDisplayClusterWarpMPCDIAttributes & InAttributes,const FDisplayClusterConfiguratorMPCDIImporterParams & InParams)
```

[Разбор связанной реализации](symbols-0805.md#sym-804613)

Комментарий исходника

```
Configures a screen component to match the configuration of an MPCDI region

@param InScreenComponent - The component to configure
@param InOriginComponent - The Origin component to configure the screens from
@param InAttributes      - The attributes of the region to configure
@param InParams          - The import parameters
```

<a id="sym-804623"></a>

## FDisplayClusterConfiguratorMPCDIImporter::FindOrCreateViewportForRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.h, строка 77 · prototype

```
UDisplayClusterConfigurationViewport * FDisplayClusterConfiguratorMPCDIImporter::FindOrCreateViewportForRegion(UDisplayClusterBlueprint * InBlueprint,const FString & RegionId,bool & bOutFoundExistingViewport)
```

[Разбор связанной реализации](symbols-0805.md#sym-804614)

Комментарий исходника

```
Attempts to find an existing viewport configuration for the specified region, and if one is not found, creates a new viewport configuration

@param InBlueprint - The blueprint to find the viewport on
@param RegionId - The ID of the region to find an existing viewport for
@param bOutFoundExistingViewport - An out param indicating if an existing viewport was found or not
```

<a id="sym-804624"></a>

## FDisplayClusterConfiguratorMPCDIImporter::ConfigureViewportFromRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.h, строка 86 · prototype

```
void FDisplayClusterConfiguratorMPCDIImporter::ConfigureViewportFromRegion(UDisplayClusterConfigurationViewport * InViewport,const FDisplayClusterWarpMPCDIAttributes & InAttributes,const FDisplayClusterConfiguratorMPCDIImporterParams & InParams)
```

[Разбор связанной реализации](symbols-0805.md#sym-804615)

Комментарий исходника

```
Configures a viewport configuration to match the configuration of an MPCDI region

@param InViewport - The viewport configuration to configure
@param InAttributes - The attributes of the region to configure
@param InParams - The import parameters
```

<a id="sym-804625"></a>

## FDisplayClusterConfiguratorMPCDIImporter::FindBlueprintSceneComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.h, строка 96 · prototype

```
USceneComponent * FDisplayClusterConfiguratorMPCDIImporter::FindBlueprintSceneComponent(UDisplayClusterBlueprint * InBlueprint,const FName & ComponentName,USCS_Node ** OutComponentNode)
```

[Разбор связанной реализации](symbols-0805.md#sym-804616)

Комментарий исходника

```
Attempts to find a specified scene component in the blueprint's component hierarchy

@param InBlueprint - The blueprint to search
@param ComponentName - The name of the component to search for
@param OutComponentNode - The corresponding SCS node of the found component if the component was a non-native component
@return The found scene component, or nullptr if none was found
```

<a id="sym-804626"></a>

## FDisplayClusterConfiguratorMPCDIImporter::GetScreenNameForRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.h, строка 99 · prototype

```
FString FDisplayClusterConfiguratorMPCDIImporter::GetScreenNameForRegion(const FString & RegionId)
```

[Разбор связанной реализации](symbols-0805.md#sym-804617)

Комментарий исходника

```
Creates a screen component name for a region using its ID
```

<a id="sym-804627"></a>

## FDisplayClusterConfiguratorMPCDIImporter::GetClusterNodeNameForRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.h, строка 102 · prototype

```
FString FDisplayClusterConfiguratorMPCDIImporter::GetClusterNodeNameForRegion(const FString & RegionId)
```

[Разбор связанной реализации](symbols-0805.md#sym-804618)

Комментарий исходника

```
Creates a cluster node name for a region using its ID
```

<a id="sym-804628"></a>

## FDisplayClusterConfiguratorMPCDIImporter::GetViewportNameForRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/MPCDI/DisplayClusterConfiguratorMPCDIImporter.h, строка 105 · prototype

```
FString FDisplayClusterConfiguratorMPCDIImporter::GetViewportNameForRegion(const FString & RegionId)
```

[Разбор связанной реализации](symbols-0805.md#sym-804619)

Комментарий исходника

```
Creates a viewport name for a region using its ID
```

<a id="sym-804629"></a>

## UDisplayClusterConfiguratorEditorSettings::UDisplayClusterConfiguratorEditorSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Settings/DisplayClusterConfiguratorSettings.cpp, строка 5 · function

```
UDisplayClusterConfiguratorEditorSettings::UDisplayClusterConfiguratorEditorSettings()
```

AST · строки 5–25

```
7 Записывает в EditorDefaultCameraLocation значение FVector(0.f, -1000.f, 0.f)
8 Записывает в EditorDefaultCameraRotation значение FRotator(0.f, 180.f, 0.f)
10 Записывает в bEditorShowFloor значение true
11 Записывает в bEditorShowGrid значение true
12 Записывает в bEditorShowWorldOrigin значение false
13 Записывает в bEditorShowPreview значение true
14 Записывает в bEditorShow3DViewportNames значение true
15 Записывает в bExportOnSave значение false
16 Записывает в bUpdateAssetsOnStartup значение true
17 Записывает в bDisplayAssetUpdateProgress значение true
19 Записывает в VisXformScale значение 1.0f
20 Записывает в bShowVisXforms значение true
22 Записывает в bEditorEnableAA значение true
24 Записывает в NewAssetIndex значение 0
```

<a id="sym-804630"></a>

## UDisplayClusterConfiguratorEditorSettings::UDisplayClusterConfiguratorEditorSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Settings/DisplayClusterConfiguratorSettings.h, строка 15 · prototype

```
UDisplayClusterConfiguratorEditorSettings::UDisplayClusterConfiguratorEditorSettings()
```

[Разбор связанной реализации](symbols-0805.md#sym-804629)

<a id="sym-804631"></a>

## FDCConfiguratorColorGradingSettingsCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorColorGradingSettingsCustomization.cpp, строка 9 · function

```
void FDCConfiguratorColorGradingSettingsCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 9–27

```
11 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
16 Объявляет — TSharedPtr<IPropertyHandle> CurrentPropertyHandle = InPropertyHandle->GetParentHandle();
17 Цикл с условием — while (CurrentPropertyHandle)
19   Если (CurrentPropertyHandle->AsArray().IsValid())
21     Записывает в bIsArrayMember значение true
22     Выходит из ближайшего цикла или switch — break;
25   Записывает в CurrentPropertyHandle значение CurrentPropertyHandle->GetParentHandle()
```

<a id="sym-804632"></a>

## FDCConfiguratorColorGradingSettingsCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorColorGradingSettingsCustomization.cpp, строка 29 · function

```
void FDCConfiguratorColorGradingSettingsCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 29–75

```
31 Если (!bIsArrayMember)
33   Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::SetChildren(InPropertyHandle, InChildBuilder, CustomizationUtils)
34   Завершает вызов без значения
37 Объявляет — static const TMap<FName, FVector4> ColorPropertyDefaultValues = { { GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, Saturation), FVector4::One() }, { GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, Contrast), FVector4::One() }, { GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, Gamma), FVector4::One() }, { GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, Gain), FVector4::One() }, { GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, Offset), FVector4::Zero() }, };
46 Объявляет — auto ResetPropertyColorValue = [](TSharedPtr<IPropertyHandle> InPropertyHandle, FVector4 InDefaultValue) { // Set the value with an interactive, non-transactable change first to avoid invoking any post edit change events on each component // (Vector properties use property handles to set each component's value), in case the object owning the property becomes invalid // on post edit change events (such as construction script created objects) InPropertyHandle->SetValue(InDefaultValue, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable); // Now update the value normally to invoke the usual notification/transaction pipeline InPropertyHandle->SetValue(InDefaultValue, EPropertyValueSetFlags::ResetToDefault); };
57 Объявляет — uint32 NumChildren = 0;
58 Вызывает InPropertyHandle->GetNumChildren(NumChildren)
59 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
61   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildIndex);
62   Если (ChildHandle && ChildHandle->IsValidHandle() && !ChildHandle->IsCustomized())
64     Объявляет — FText ChildTooltip = ApplySubstitutions(ChildHandle->GetToolTipText());
65     Вызывает ChildHandle->SetToolTipText(ChildTooltip)
67     Объявляет — IDetailPropertyRow& PropertyRow = InChildBuilder.AddProperty(ChildHandle.ToSharedRef());
68     Если (ColorPropertyDefaultValues.Contains(ChildHandle->GetProperty()->GetFName()))
70       Объявляет — const FVector4& DefaultValue = ColorPropertyDefaultValues[ChildHandle->GetProperty()->GetFName()];
71       Вызывает PropertyRow.OverrideResetToDefault(FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda(ResetPropertyColorValue, DefaultValue)))
```

<a id="sym-804633"></a>

## FDCConfiguratorColorGradingSettingsCustomization::SetChildren::__anona9be16130102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorColorGradingSettingsCustomization.cpp, строка 47 · function

```
FDCConfiguratorColorGradingSettingsCustomization::SetChildren::__anona9be16130102(TSharedPtr<IPropertyHandle> InPropertyHandle, FVector4 InDefaultValue)
```

Лямбда AST · строки 47–55

```
46 Захват лямбды — []
51 Вызывает InPropertyHandle->SetValue(InDefaultValue, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable)
54 Вызывает InPropertyHandle->SetValue(InDefaultValue, EPropertyValueSetFlags::ResetToDefault)
```

<a id="sym-804634"></a>

## FDCConfiguratorColorGradingSettingsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorColorGradingSettingsCustomization.h, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FDCConfiguratorColorGradingSettingsCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FDCConfiguratorColorGradingSettingsCustomization>()
```

<a id="sym-804635"></a>

## FDCConfiguratorColorGradingSettingsCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorColorGradingSettingsCustomization.h, строка 18 · prototype

```
void FDCConfiguratorColorGradingSettingsCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804631)

<a id="sym-804636"></a>

## FDCConfiguratorColorGradingSettingsCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorColorGradingSettingsCustomization.h, строка 19 · prototype

```
void FDCConfiguratorColorGradingSettingsCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804632)

<a id="sym-804637"></a>

## FDCConfiguratorWhiteBalanceCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorWhiteBalanceCustomization.cpp, строка 9 · function

```
void FDCConfiguratorWhiteBalanceCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 9–27

```
11 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
16 Объявляет — TSharedPtr<IPropertyHandle> CurrentPropertyHandle = InPropertyHandle->GetParentHandle();
17 Цикл с условием — while (CurrentPropertyHandle)
19   Если (CurrentPropertyHandle->AsArray().IsValid())
21     Записывает в bIsArrayMember значение true
22     Выходит из ближайшего цикла или switch — break;
25   Записывает в CurrentPropertyHandle значение CurrentPropertyHandle->GetParentHandle()
```

<a id="sym-804638"></a>

## FDCConfiguratorWhiteBalanceCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorWhiteBalanceCustomization.cpp, строка 29 · function

```
void FDCConfiguratorWhiteBalanceCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 29–65

```
31 Если (!bIsArrayMember)
33   Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::SetChildren(InPropertyHandle, InChildBuilder, CustomizationUtils)
34   Завершает вызов без значения
37 Объявляет — static const TMap<FName, float> FloatPropertyDefaultValues = { { GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTemp), 6500.0f } };
42 Объявляет — auto ResetPropertyFloatValue = [](TSharedPtr<IPropertyHandle> InPropertyHandle, float InDefaultValue) { InPropertyHandle->SetValue(InDefaultValue, EPropertyValueSetFlags::ResetToDefault); };
47 Объявляет — uint32 NumChildren = 0;
48 Вызывает InPropertyHandle->GetNumChildren(NumChildren)
49 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
51   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildIndex);
52   Если (ChildHandle && ChildHandle->IsValidHandle() && !ChildHandle->IsCustomized())
54     Объявляет — FText ChildTooltip = ApplySubstitutions(ChildHandle->GetToolTipText());
55     Вызывает ChildHandle->SetToolTipText(ChildTooltip)
57     Объявляет — IDetailPropertyRow& PropertyRow = InChildBuilder.AddProperty(ChildHandle.ToSharedRef());
58     Если (FloatPropertyDefaultValues.Contains(ChildHandle->GetProperty()->GetFName()))
60       Объявляет — const float DefaultValue = FloatPropertyDefaultValues[ChildHandle->GetProperty()->GetFName()];
61       Вызывает PropertyRow.OverrideResetToDefault(FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda(ResetPropertyFloatValue, DefaultValue)))
```

<a id="sym-804639"></a>

## FDCConfiguratorWhiteBalanceCustomization::SetChildren::__anon9deb7c4e0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorWhiteBalanceCustomization.cpp, строка 43 · function

```
FDCConfiguratorWhiteBalanceCustomization::SetChildren::__anon9deb7c4e0102(TSharedPtr<IPropertyHandle> InPropertyHandle, float InDefaultValue)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Вызывает InPropertyHandle->SetValue(InDefaultValue, EPropertyValueSetFlags::ResetToDefault)
```

<a id="sym-804640"></a>

## FDCConfiguratorWhiteBalanceCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorWhiteBalanceCustomization.h, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FDCConfiguratorWhiteBalanceCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FDCConfiguratorWhiteBalanceCustomization>()
```

<a id="sym-804641"></a>

## FDCConfiguratorWhiteBalanceCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorWhiteBalanceCustomization.h, строка 18 · prototype

```
void FDCConfiguratorWhiteBalanceCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804637)

<a id="sym-804642"></a>

## FDCConfiguratorWhiteBalanceCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DCConfiguratorWhiteBalanceCustomization.h, строка 19 · prototype

```
void FDCConfiguratorWhiteBalanceCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804638)

<a id="sym-804643"></a>

## FDisplayClusterConfiguratorCameraOrderCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorCameraOrderCustomization.cpp, строка 14 · function

```
void FDisplayClusterConfiguratorCameraOrderCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 14–33

```
16 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
19 Записывает в CameraOrderArrayHandle значение InPropertyHandle
21 Объявляет — FDisplayClusterConfiguratorBlueprintEditor* BlueprintEditor = FindBlueprintEditor();
22 Объявляет — ADisplayClusterRootActor* RootActor = FindRootActor();
24 Если (RootActor != nullptr || BlueprintEditor != nullptr)
27   Записывает в NodeSelectionBuilder значение MakeShared<FDisplayClusterConfiguratorNodeSelection>( FDisplayClusterConfiguratorNodeSelection::EOperationMode::ICVFXCameras, RootActor, BlueprintEditor)
31   Записывает в bCanCustomizeDisplay значение true
```

<a id="sym-804644"></a>

## FDisplayClusterConfiguratorCameraOrderCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorCameraOrderCustomization.cpp, строка 35 · function

```
void FDisplayClusterConfiguratorCameraOrderCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 35–49

```
37 Если (bCanCustomizeDisplay && CameraOrderArrayHandle && CameraOrderArrayHandle->IsValidHandle())
39   Вызывает CameraOrderArrayHandle->SetPropertyDisplayName(InPropertyHandle->GetPropertyDisplayName())
40   Вызывает CameraOrderArrayHandle->SetToolTipText(InPropertyHandle->GetToolTipText())
42   Вызывает NodeSelectionBuilder->IsEnabled(true)
43   Вызывает NodeSelectionBuilder->CreateArrayBuilder(CameraOrderArrayHandle.ToSharedRef(), InChildBuilder)
45 Иначе
47   Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::SetChildren(InPropertyHandle, InChildBuilder, CustomizationUtils)
```

<a id="sym-804645"></a>

## FDisplayClusterConfiguratorCameraOrderCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorCameraOrderCustomization.h, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorCameraOrderCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FDisplayClusterConfiguratorCameraOrderCustomization>()
```

<a id="sym-804646"></a>

## FDisplayClusterConfiguratorCameraOrderCustomization::~FDisplayClusterConfiguratorCameraOrderCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorCameraOrderCustomization.h, строка 24 · function

```
FDisplayClusterConfiguratorCameraOrderCustomization::~FDisplayClusterConfiguratorCameraOrderCustomization()
```

Передаёт управление NodeSelectionBuilder.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает NodeSelectionBuilder.Reset()
```

<a id="sym-804647"></a>

## FDisplayClusterConfiguratorCameraOrderCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorCameraOrderCustomization.h, строка 31 · prototype

```
void FDisplayClusterConfiguratorCameraOrderCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804643)

Комментарий исходника

```
~ FDisplayClusterConfiguratorBaseTypeCustomization overrides begin
```

<a id="sym-804648"></a>

## FDisplayClusterConfiguratorCameraOrderCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorCameraOrderCustomization.h, строка 32 · prototype

```
void FDisplayClusterConfiguratorCameraOrderCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804644)

<a id="sym-804649"></a>

## FDisplayClusterConfiguratorCameraOrderCustomization::ShouldShowHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorCameraOrderCustomization.h, строка 33 · function

```
bool FDisplayClusterConfiguratorCameraOrderCustomization::ShouldShowHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-804650"></a>

## FDisplayClusterConfiguratorClusterDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorClusterDetailsCustomization.cpp, строка 11 · function

```
void FDisplayClusterConfiguratorClusterDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 11–37

```
13 Вызывает FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails(InLayoutBuilder)
15 Если (ToolkitPtr.IsValid())
17   Вызывает check (RootActorPtr.IsValid())
18   Если (RootActorPtr->GetConfigData())
21     Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = InLayoutBuilder.AddObjectPropertyData( { RootActorPtr->GetConfigData() }, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, Info));
24     Вызывает check(PropertyHandle->IsValidHandle())
25     Вызывает InLayoutBuilder.AddPropertyToCategory(PropertyHandle)
29     Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = InLayoutBuilder.AddObjectPropertyData( { RootActorPtr->GetConfigData() }, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, Diagnostics));
32     Вызывает check(PropertyHandle->IsValidHandle())
33     Вызывает InLayoutBuilder.AddPropertyToCategory(PropertyHandle)
```

<a id="sym-804651"></a>

## FDisplayClusterConfiguratorClusterDetailsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorClusterDetailsCustomization.h, строка 10 · function

```
TSharedRef<IDetailCustomization> FDisplayClusterConfiguratorClusterDetailsCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FDisplayClusterConfiguratorClusterDetailsCustomization>()
```

<a id="sym-804652"></a>

## FDisplayClusterConfiguratorClusterDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorClusterDetailsCustomization.h, строка 15 · prototype

```
void FDisplayClusterConfiguratorClusterDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804650)

<a id="sym-804653"></a>

## FDisplayClusterConfiguratorClusterReferenceListCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorClusterReferenceListCustomization.cpp, строка 19 · function

```
void FDisplayClusterConfiguratorClusterReferenceListCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 19–49

```
21 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
23 Записывает в ItemNamesArrayHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationClusterItemReferenceList, ItemNames)
25 Объявляет — FDisplayClusterConfiguratorNodeSelection::EOperationMode Mode = FDisplayClusterConfiguratorNodeSelection::EOperationMode::ClusterNodes;
26 Если (const FString* ClusterItemTypeMetadata = FindMetaData(InPropertyHandle, ClusterItemTypeMetadataKey))
28   Объявляет — FString ClusterItemTypeStr = ClusterItemTypeMetadata->ToLower();
29   Вызывает ClusterItemTypeStr.RemoveSpacesInline()
30   Если (ClusterItemTypeStr == TEXT("viewports"))
32     Записывает в Mode значение FDisplayClusterConfiguratorNodeSelection::EOperationMode::Viewports
34   Иначе
34     Если (ClusterItemTypeStr == TEXT("clusternodes"))
36       Записывает в Mode значение FDisplayClusterConfiguratorNodeSelection::EOperationMode::ClusterNodes
40 Объявляет — FDisplayClusterConfiguratorBlueprintEditor* BlueprintEditor = FindBlueprintEditor();
41 Объявляет — ADisplayClusterRootActor * RootActor = FindRootActor();
43 Если (RootActor != nullptr || BlueprintEditor != nullptr)
45   Записывает в NodeSelectionBuilder значение MakeShared<FDisplayClusterConfiguratorNodeSelection>(Mode, RootActor, BlueprintEditor)
46   Записывает в bCanCustomizeDisplay значение true
```

<a id="sym-804654"></a>

## FDisplayClusterConfiguratorClusterReferenceListCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorClusterReferenceListCustomization.cpp, строка 51 · function

```
void FDisplayClusterConfiguratorClusterReferenceListCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 51–65

```
53 Если (bCanCustomizeDisplay && ItemNamesArrayHandle && ItemNamesArrayHandle->IsValidHandle())
55   Вызывает ItemNamesArrayHandle->SetPropertyDisplayName(InPropertyHandle->GetPropertyDisplayName())
56   Вызывает ItemNamesArrayHandle->SetToolTipText(InPropertyHandle->GetToolTipText())
58   Вызывает NodeSelectionBuilder->IsEnabled(true)
59   Вызывает NodeSelectionBuilder->CreateArrayBuilder(ItemNamesArrayHandle.ToSharedRef(), InChildBuilder)
61 Иначе
63   Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::SetChildren(InPropertyHandle, InChildBuilder, CustomizationUtils)
```

<a id="sym-804655"></a>

## FDisplayClusterConfiguratorClusterReferenceListCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorClusterReferenceListCustomization.h, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorClusterReferenceListCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FDisplayClusterConfiguratorClusterReferenceListCustomization>()
```

<a id="sym-804656"></a>

## FDisplayClusterConfiguratorClusterReferenceListCustomization::~FDisplayClusterConfiguratorClusterReferenceListCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorClusterReferenceListCustomization.h, строка 26 · function

```
FDisplayClusterConfiguratorClusterReferenceListCustomization::~FDisplayClusterConfiguratorClusterReferenceListCustomization()
```

Передаёт управление NodeSelectionBuilder.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает NodeSelectionBuilder.Reset()
```

<a id="sym-804657"></a>

## FDisplayClusterConfiguratorClusterReferenceListCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorClusterReferenceListCustomization.h, строка 33 · prototype

```
void FDisplayClusterConfiguratorClusterReferenceListCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804653)

Комментарий исходника

```
~ FDisplayClusterConfiguratorBaseTypeCustomization overrides begin
```

<a id="sym-804658"></a>

## FDisplayClusterConfiguratorClusterReferenceListCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorClusterReferenceListCustomization.h, строка 34 · prototype

```
void FDisplayClusterConfiguratorClusterReferenceListCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804654)

<a id="sym-804659"></a>

## FDisplayClusterConfiguratorClusterReferenceListCustomization::ShouldShowHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorClusterReferenceListCustomization.h, строка 36 · function

```
bool FDisplayClusterConfiguratorClusterReferenceListCustomization::ShouldShowHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-804660"></a>

## FDisplayClusterConfiguratorDataDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorDataDetailsCustomization.cpp, строка 11 · function

```
void FDisplayClusterConfiguratorDataDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 11–21

```
13 Вызывает FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails(InLayoutBuilder)
16 Если (ToolkitPtr.IsValid())
18   Вызывает InLayoutBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, Info))
19   Вызывает InLayoutBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, Diagnostics))
```

<a id="sym-804661"></a>

## FDisplayClusterConfiguratorDataDetailsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorDataDetailsCustomization.h, строка 10 · function

```
TSharedRef<IDetailCustomization> FDisplayClusterConfiguratorDataDetailsCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FDisplayClusterConfiguratorDataDetailsCustomization>()
```

<a id="sym-804662"></a>

## FDisplayClusterConfiguratorDataDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorDataDetailsCustomization.h, строка 15 · prototype

```
void FDisplayClusterConfiguratorDataDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804660)

<a id="sym-804663"></a>

## FDisplayClusterConfiguratorExternalImageTypeCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorExternalImageTypeCustomization.cpp, строка 11 · function

```
void FDisplayClusterConfiguratorExternalImageTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 11–41

```
13 Записывает в ImagePathHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationExternalImage, ImagePath))
14 Вызывает check(ImagePathHandle->IsValidHandle())
16 Объявляет — FString ImagePath;
17 Вызывает ImagePathHandle->GetValue(ImagePath)
19 Объявляет — TArray<FString> ImageExtensions = { "png", "jpeg", "jpg", "bmp", "ico", "icns", "exr" };
30 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SDisplayClusterConfiguratorExternalImagePicker) .ImagePath(ImagePath) .Extensions(ImageExtensions) .OnImagePathPicked_Lambda([this](const FString& NewImagePath) { ImagePathHandle->SetValue(NewImagePath); }) ]
```

<a id="sym-804664"></a>

## FDisplayClusterConfiguratorExternalImageTypeCustomization::CustomizeHeader::__anonef3b0b800102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorExternalImageTypeCustomization.cpp, строка 39 · function

```
FDisplayClusterConfiguratorExternalImageTypeCustomization::CustomizeHeader::__anonef3b0b800102(const FString& NewImagePath)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [this]
39 Вызывает ImagePathHandle->SetValue(NewImagePath)
```

<a id="sym-804665"></a>

## FDisplayClusterConfiguratorExternalImageTypeCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorExternalImageTypeCustomization.h, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorExternalImageTypeCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FDisplayClusterConfiguratorExternalImageTypeCustomization>()
```

<a id="sym-804666"></a>

## FDisplayClusterConfiguratorExternalImageTypeCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorExternalImageTypeCustomization.h, строка 18 · prototype

```
void FDisplayClusterConfiguratorExternalImageTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804663)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-804667"></a>

## FDisplayClusterConfiguratorExternalImageTypeCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorExternalImageTypeCustomization.h, строка 19 · function

```
void FDisplayClusterConfiguratorExternalImageTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-804668"></a>

## FDisplayClusterConfiguratorGenerateMipsCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorGenerateMipsCustomization.cpp, строка 11 · function

```
void FDisplayClusterConfiguratorGenerateMipsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 11–23

```
13 Если (InPropertyHandle->HasMetaData(SimplifiedMetadataTag))
15   Объявляет — TSharedPtr<IPropertyHandle> MipsAddressUHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationPostRender_GenerateMips, MipsAddressU);
16   Вызывает MipsAddressUHandle->MarkHiddenByCustomization()
18   Объявляет — TSharedPtr<IPropertyHandle> MipsAddressVHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationPostRender_GenerateMips, MipsAddressV);
19   Вызывает MipsAddressVHandle->MarkHiddenByCustomization()
22 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::CustomizeChildren(InPropertyHandle, InChildBuilder, CustomizationUtils)
```

<a id="sym-804669"></a>

## FDisplayClusterConfiguratorGenerateMipsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorGenerateMipsCustomization.h, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorGenerateMipsCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FDisplayClusterConfiguratorGenerateMipsCustomization>()
```

<a id="sym-804670"></a>

## FDisplayClusterConfiguratorGenerateMipsCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorGenerateMipsCustomization.h, строка 27 · prototype

```
void FDisplayClusterConfiguratorGenerateMipsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804668)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-804671"></a>

## FDisplayClusterConfiguratorNodeSelection::FDisplayClusterConfiguratorNodeSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 27 · function

```
FDisplayClusterConfiguratorNodeSelection::FDisplayClusterConfiguratorNodeSelection(EOperationMode InMode,ADisplayClusterRootActor * InRootActor,FDisplayClusterConfiguratorBlueprintEditor * InToolkitPtr)
```

AST · строки 27–40

```
29 Записывает в RootActorPtr значение InRootActor
31 Если (InToolkitPtr)
33   Записывает в ToolkitPtr значение StaticCastSharedRef<FDisplayClusterConfiguratorBlueprintEditor>(InToolkitPtr->AsShared())
36 Записывает в OperationMode значение InMode
38 Вызывает check(RootActorPtr.IsValid() || ToolkitPtr.IsValid())
39 Вызывает ResetOptions()
```

<a id="sym-804672"></a>

## FDisplayClusterConfiguratorNodeSelection::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 42 · function

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorNodeSelection::GetRootActor() const
```

AST · строки 42–58

```
44 Объявляет — ADisplayClusterRootActor* RootActor = nullptr;
46 Если (ToolkitPtr.IsValid())
48   Записывает в RootActor значение Cast<ADisplayClusterRootActor>(ToolkitPtr.Pin()->GetPreviewActor())
50 Иначе
52   Записывает в RootActor значение RootActorPtr.Get()
55 Вызывает ensure(RootActor)
57 Возвращает RootActor
```

<a id="sym-804673"></a>

## FDisplayClusterConfiguratorNodeSelection::GetConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 60 · function

```
UDisplayClusterConfigurationData * FDisplayClusterConfiguratorNodeSelection::GetConfigData() const
```

AST · строки 60–74

```
62 Объявляет — UDisplayClusterConfigurationData* ConfigData = nullptr;
64 Если (ToolkitPtr.IsValid())
66   Записывает в ConfigData значение ToolkitPtr.Pin()->GetConfig()
68 Иначе
68   Если (RootActorPtr.IsValid())
70     Записывает в ConfigData значение RootActorPtr->GetConfigData()
73 Возвращает ConfigData
```

<a id="sym-804674"></a>

## FDisplayClusterConfiguratorNodeSelection::CreateArrayBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 76 · function

```
void FDisplayClusterConfiguratorNodeSelection::CreateArrayBuilder(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 76–84

```
79 Объявляет — TSharedRef<FDetailArrayBuilder> ArrayBuilder = MakeShareable(new FDetailArrayBuilder(InPropertyHandle));
80 Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateRaw(this, &FDisplayClusterConfiguratorNodeSelection::GenerateSelectionWidget))
83 Вызывает InChildBuilder.AddCustomBuilder(ArrayBuilder)
```

<a id="sym-804675"></a>

## FDisplayClusterConfiguratorNodeSelection::GetOperationModeFromProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 86 · function

```
FDisplayClusterConfiguratorNodeSelection::EOperationMode FDisplayClusterConfiguratorNodeSelection::GetOperationModeFromProperty(FProperty * Property)
```

AST · строки 86–108

```
88 Объявляет — EOperationMode ReturnMode = ClusterNodes;
89 Если (Property)
91   Если (const FString* DefinedMode = Property->FindMetaData(TEXT("ConfigurationMode")))
93     Объявляет — FString ModeLower = (*DefinedMode).ToLower();
94     Вызывает ModeLower.RemoveSpacesInline()
95     Если (ModeLower == TEXT("viewports"))
97       Записывает в ReturnMode значение FDisplayClusterConfiguratorNodeSelection::EOperationMode::Viewports
99     Иначе
99       Если (ModeLower == TEXT("clusternodes"))
101         Записывает в ReturnMode значение FDisplayClusterConfiguratorNodeSelection::EOperationMode::ClusterNodes
107 Возвращает ReturnMode
```

<a id="sym-804676"></a>

## FDisplayClusterConfiguratorNodeSelection::GenerateSelectionWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 110 · function

```
void FDisplayClusterConfiguratorNodeSelection::GenerateSelectionWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 110–155

```
113 Объявляет — FText ElementTooltip = FText::GetEmpty();
115 Объявляет — TSharedPtr<IPropertyHandle> ParentArrayHandle = PropertyHandle->GetParentHandle();
116 Если (ParentArrayHandle.IsValid() && ParentArrayHandle->IsValidHandle())
118   Если (const FString* MetaData = ParentArrayHandle->GetInstanceMetaData(NAME_ElementToolTip))
120     Записывает в ElementTooltip значение FText::FromString(*MetaData)
122   Иначе
122     Если (ParentArrayHandle->HasMetaData(NAME_ElementToolTip))
124       Записывает в ElementTooltip значение FText::FromString(ParentArrayHandle->GetMetaData(NAME_ElementToolTip))
126     Иначе
128       Записывает в ElementTooltip значение ParentArrayHandle->GetPropertyDisplayName()
132 Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(PropertyHandle);
133 Операция — PropertyRow.CustomWidget(false) .NameContent() [ PropertyHandle->CreatePropertyNameWidget(FText::GetEmpty(), ElementTooltip) ] .IsEnabled(IsEnabledAttr) .ValueContent() [ SAssignNew(OptionsComboBox, SDisplayClusterConfigurationSearchableComboBox) .OptionsSource(&Options) .OnGenerateWidget(this, &FDisplayClusterConfiguratorNodeSelection::MakeOptionComboWidget) .OnSelectionChanged(this, &FDisplayClusterConfiguratorNodeSelection::OnOptionSelected, PropertyHandle) .ContentPadding(2) .MaxListHeight(200.0f) .IsEnabled(IsEnabledAttr) .Content() [ SNew(STextBlock) .Text(this, &FDisplayClusterConfiguratorNodeSelection::GetSelectedOptionText, PropertyHandle) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-804677"></a>

## FDisplayClusterConfiguratorNodeSelection::ResetOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 157 · function

```
void FDisplayClusterConfiguratorNodeSelection::ResetOptions()
```

AST · строки 157–210

```
159 Вызывает Options.Reset()
161 Если (OperationMode == ICVFXCameras)
164   Если (ADisplayClusterRootActor* RootActor = GetRootActor())
166     Объявляет — TArray<UActorComponent*> CameraComponents;
167     Вызывает RootActor->GetComponents(UDisplayClusterICVFXCameraComponent::StaticClass(), CameraComponents)
169     Перебор — for (UActorComponent* Component : CameraComponents)
171       Если (Component->IsA<UDisplayClusterICVFXCameraComponent>())
173         Вызывает Options.Add(MakeShared<FString>(Component->GetName()))
178 Иначе
178   Если (UDisplayClusterConfigurationData* ConfigData = GetConfigData())
182     Если (!ConfigData->Cluster)
184       Завершает вызов без значения
187     Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : ConfigData->Cluster->Nodes)
189       Если (!IsValid(Node.Value) || Node.Key.IsEmpty())
191         Переходит к следующей итерации — continue;
194       Если (OperationMode == ClusterNodes)
196         Вызывает Options.Add(MakeShared<FString>(Node.Value->GetName()))
197         Переходит к следующей итерации — continue;
199       Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Viewport : Node.Value->Viewports)
201         Если (!IsValid(Viewport.Value) || Viewport.Key.IsEmpty())
203           Переходит к следующей итерации — continue;
206         Вызывает Options.Add(MakeShared<FString>(Viewport.Value->GetName()))
```

<a id="sym-804678"></a>

## FDisplayClusterConfiguratorNodeSelection::MakeOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 212 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorNodeSelection::MakeOptionComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 212–218

```
215 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-804679"></a>

## FDisplayClusterConfiguratorNodeSelection::OnOptionSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 220 · function

```
void FDisplayClusterConfiguratorNodeSelection::OnOptionSelected(TSharedPtr<FString> InValue,ESelectInfo::Type SelectInfo,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 220–231

```
223 Если (InValue.IsValid())
225   Вызывает InPropertyHandle->SetValue(*InValue)
227   Вызывает ResetOptions()
228   Вызывает OptionsComboBox->ResetOptionsSource(&Options)
229   Вызывает OptionsComboBox->SetIsOpen(false)
```

<a id="sym-804680"></a>

## FDisplayClusterConfiguratorNodeSelection::GetSelectedOptionText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 233 · function

```
FText FDisplayClusterConfiguratorNodeSelection::GetSelectedOptionText(TSharedRef<IPropertyHandle> InPropertyHandle) const
```

AST · строки 233–238

```
235 Объявляет — FString Value;
236 Вызывает InPropertyHandle->GetValue(Value)
237 Возвращает FText::FromString(Value)
```

<a id="sym-804681"></a>

## FDisplayClusterConfiguratorOCIOProfileCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 244 · function

```
void FDisplayClusterConfiguratorOCIOProfileCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 244–259

```
246 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
248 Объявляет — ADisplayClusterRootActor* RootActor = FindRootActor();
249 Объявляет — FDisplayClusterConfiguratorBlueprintEditor* BPEditor = FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(EditingObject.Get());
251 Если (RootActor == nullptr && BPEditor == nullptr)
253   Записывает в bIsDefaultDetailsDisplay значение true
254   Завершает вызов без значения
257 Записывает в Mode значение FDisplayClusterConfiguratorNodeSelection::GetOperationModeFromProperty(InPropertyHandle->GetProperty()->GetOwnerProperty())
258 Записывает в NodeSelection значение MakeShared<FDisplayClusterConfiguratorNodeSelection>(Mode, RootActor, BPEditor)
```

<a id="sym-804682"></a>

## FDisplayClusterConfiguratorOCIOProfileCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 261 · function

```
void FDisplayClusterConfiguratorOCIOProfileCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 261–282

```
263 Если (!bIsDefaultDetailsDisplay)
265   Объявляет — FText ElementTooltip = FText::GetEmpty();
267   Объявляет — TSharedPtr<IPropertyHandle> ParentArrayHandle = InPropertyHandle->GetParentHandle();
268   Если (ParentArrayHandle.IsValid() && ParentArrayHandle->IsValidHandle())
270     Записывает в ElementTooltip значение ParentArrayHandle->GetPropertyDisplayName()
273   Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget(FText::GetEmpty(), ElementTooltip) ]
278 Иначе
280   Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::SetHeader(InPropertyHandle, InHeaderRow, CustomizationUtils)
```

<a id="sym-804683"></a>

## FDisplayClusterConfiguratorOCIOProfileCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 284 · function

```
void FDisplayClusterConfiguratorOCIOProfileCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 284–326

```
286 Если (!bIsDefaultDetailsDisplay)
288   Объявляет — TSharedPtr<IPropertyHandle> EnableOCIOHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationOCIOProfile, bIsEnabled);
289   Объявляет — TSharedPtr<IPropertyHandle> OCIOHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationOCIOProfile, ColorConfiguration);
290   Объявляет — TSharedPtr<IPropertyHandle> ArrayHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationOCIOProfile, ApplyOCIOToObjects);
292   Вызывает EnableOCIOHandle->SetPropertyDisplayName(Mode == FDisplayClusterConfiguratorNodeSelection::EOperationMode::Viewports ? LOCTEXT("EnableOCIOViewportsDisplayName", "Enable Per-Viewport OCIO") : LOCTEXT("EnableOCIOClusterDisplayName", "Enable Per-Node OCIO"))
294   Вызывает EnableOCIOHandle->SetToolTipText(Mode == FDisplayClusterConfiguratorNodeSelection::EOperationMode::Viewports ? LOCTEXT("EnableOCIOViewportsTooltip", "Enable the application of an OpenColorIO configuration for the viewport(s) specified.") : LOCTEXT("EnableOCIOClusterNodesTooltip", "Enable the application of an OpenColorIO configuration for the nodes(s) specified."))
297   Вызывает OCIOHandle->SetPropertyDisplayName(Mode == FDisplayClusterConfiguratorNodeSelection::EOperationMode::Viewports ? LOCTEXT("OCIOViewportsModeDisplayName", "Viewport OCIO") : LOCTEXT("OCIOClusterModeDisplayName", "Inner Frustum OCIO"))
299   Вызывает OCIOHandle->SetToolTipText(Mode == FDisplayClusterConfiguratorNodeSelection::EOperationMode::Viewports ? LOCTEXT("OCIOViewportsModeTooltip", "Viewport OCIO") : LOCTEXT("OCIOClusterModeTooltip", "Inner Frustum OCIO"))
302   Вызывает ArrayHandle->SetPropertyDisplayName(Mode == FDisplayClusterConfiguratorNodeSelection::EOperationMode::Viewports ? LOCTEXT("DataViewportsModeDisplayName", "Apply OCIO to Viewports") : LOCTEXT("DataClusterModeDisplayName", "Apply OCIO to Nodes"))
304   Вызывает ArrayHandle->SetToolTipText(Mode == FDisplayClusterConfiguratorNodeSelection::EOperationMode::Viewports ? LOCTEXT("DataViewportsModeToolTip", "Specify the viewports to apply this OpenColorIO configuration.") : LOCTEXT("DataClusterModeToolTip", "Specify the nodes to apply this OpenColorIO configuration."))
307   Вызывает ArrayHandle->SetInstanceMetaData(FDisplayClusterConfiguratorNodeSelection::NAME_ElementToolTip, ArrayHandle->GetPropertyDisplayName().ToString())
309   Объявляет — const TAttribute<bool> OCIOEnabledEditCondition = TAttribute<bool>::Create([this, EnableOCIOHandle]() { bool bCond1 = false; EnableOCIOHandle->GetValue(bCond1); return bCond1; });
316   Вызывает InChildBuilder.AddProperty(EnableOCIOHandle.ToSharedRef())
317   Вызывает InChildBuilder.AddProperty(OCIOHandle.ToSharedRef()).EditCondition(OCIOEnabledEditCondition, nullptr)
319   Вызывает NodeSelection->IsEnabled(OCIOEnabledEditCondition)
320   Вызывает NodeSelection->CreateArrayBuilder(ArrayHandle.ToSharedRef(), InChildBuilder)
322 Иначе
324   Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::SetChildren(InPropertyHandle, InChildBuilder, CustomizationUtils)
```

<a id="sym-804684"></a>

## FDisplayClusterConfiguratorOCIOProfileCustomization::SetChildren::__anon589999640102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 310 · function

```
FDisplayClusterConfiguratorOCIOProfileCustomization::SetChildren::__anon589999640102()
```

Лямбда AST · строки 310–314

```
309 Захват лямбды — [this, EnableOCIOHandle]
311 Объявляет — bool bCond1 = false;
312 Вызывает EnableOCIOHandle->GetValue(bCond1)
313 Возвращает bCond1
```

<a id="sym-804685"></a>

## FDisplayClusterConfiguratorPerViewportColorGradingCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 331 · function

```
void FDisplayClusterConfiguratorPerViewportColorGradingCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 331–336

```
333 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
335 Записывает в NodeSelection значение MakeShared<FDisplayClusterConfiguratorNodeSelection>(FDisplayClusterConfiguratorNodeSelection::EOperationMode::Viewports, FindRootActor(), FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(EditingObject.Get()))
```

<a id="sym-804686"></a>

## FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 338 · function

```
void FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 338–352

```
340 Объявляет — FText ElementTooltip = FText::GetEmpty();
342 Объявляет — TSharedPtr<IPropertyHandle> ParentArrayHandle = InPropertyHandle->GetParentHandle();
343 Если (ParentArrayHandle.IsValid() && ParentArrayHandle->IsValidHandle())
345   Записывает в ElementTooltip значение ParentArrayHandle->GetPropertyDisplayName()
348 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget(FText::GetEmpty(), ElementTooltip) ]
```

<a id="sym-804687"></a>

## FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 354 · function

```
void FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 354–382

```
356 Объявляет — TSharedPtr<IPropertyHandle> NameHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerViewportColorGrading, Name);
357 Объявляет — TSharedPtr<IPropertyHandle> IsEnabledHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerViewportColorGrading, bIsEnabled);
358 Объявляет — TSharedPtr<IPropertyHandle> IsEntireClusterPostProcessHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerViewportColorGrading, bIsEntireClusterEnabled);
359 Объявляет — TSharedPtr<IPropertyHandle> PostProcessSettingsHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerViewportColorGrading, ColorGradingSettings);
360 Объявляет — TSharedPtr<IPropertyHandle> ArrayHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerViewportColorGrading, ApplyPostProcessToObjects);
362 Объявляет — const TAttribute<bool> IsEnabledEditCondition = TAttribute<bool>::Create([this, IsEnabledHandle]() { bool bCond1 = false; IsEnabledHandle->GetValue(bCond1); return bCond1; });
369 Вызывает InChildBuilder.AddProperty(NameHandle.ToSharedRef())
370 Вызывает InChildBuilder.AddProperty(IsEnabledHandle.ToSharedRef())
371 Вызывает InChildBuilder.AddProperty(IsEntireClusterPostProcessHandle.ToSharedRef())
372 Вызывает InChildBuilder.AddProperty(PostProcessSettingsHandle.ToSharedRef()).EditCondition(IsEnabledEditCondition, nullptr)
374 Вызывает ArrayHandle->SetInstanceMetaData(FDisplayClusterConfiguratorNodeSelection::NAME_ElementToolTip, ArrayHandle->GetPropertyDisplayName().ToString())
376 Объявляет — const TAttribute<bool> IsArrayHandleEnabledEditCondition = TAttribute<bool>::Create([this]() { return true; });
380 Вызывает NodeSelection->IsEnabled(IsArrayHandleEnabledEditCondition)
381 Вызывает NodeSelection->CreateArrayBuilder(ArrayHandle.ToSharedRef(), InChildBuilder)
```

<a id="sym-804688"></a>

## FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetChildren::__anon589999640202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 363 · function

```
FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetChildren::__anon589999640202()
```

Лямбда AST · строки 363–367

```
362 Захват лямбды — [this, IsEnabledHandle]
364 Объявляет — bool bCond1 = false;
365 Вызывает IsEnabledHandle->GetValue(bCond1)
366 Возвращает bCond1
```

<a id="sym-804689"></a>

## FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetChildren::__anon589999640302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 377 · function

```
FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetChildren::__anon589999640302()
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [this]
378 Возвращает true
```

<a id="sym-804690"></a>

## FDisplayClusterConfiguratorPerNodeColorGradingCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 387 · function

```
void FDisplayClusterConfiguratorPerNodeColorGradingCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 387–392

```
389 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
391 Записывает в NodeSelection значение MakeShared<FDisplayClusterConfiguratorNodeSelection>(FDisplayClusterConfiguratorNodeSelection::EOperationMode::ClusterNodes, FindRootActor(), FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(EditingObject.Get()))
```

<a id="sym-804691"></a>

## FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 394 · function

```
void FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 394–400

```
396 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-804692"></a>

## FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 402 · function

```
void FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 402–432

```
404 Объявляет — TSharedPtr<IPropertyHandle> NameHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerNodeColorGrading, Name);
405 Объявляет — TSharedPtr<IPropertyHandle> IsEnabledHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerNodeColorGrading, bIsEnabled);
406 Объявляет — TSharedPtr<IPropertyHandle> IsEntireClusterPostProcessHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerNodeColorGrading, bEntireClusterColorGrading);
407 Объявляет — TSharedPtr<IPropertyHandle> IsAllNodesPostProcessHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerNodeColorGrading, bAllNodesColorGrading);
408 Объявляет — TSharedPtr<IPropertyHandle> PostProcessSettingsHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerNodeColorGrading, ColorGradingSettings);
409 Объявляет — TSharedPtr<IPropertyHandle> ArrayHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_PerNodeColorGrading, ApplyPostProcessToObjects);
411 Объявляет — const TAttribute<bool> IsEnabledEditCondition = TAttribute<bool>::Create([this, IsEnabledHandle]() { bool bCond1 = false; IsEnabledHandle->GetValue(bCond1); return bCond1; });
418 Вызывает InChildBuilder.AddProperty(NameHandle.ToSharedRef())
419 Вызывает InChildBuilder.AddProperty(IsEnabledHandle.ToSharedRef())
420 Вызывает InChildBuilder.AddProperty(IsEntireClusterPostProcessHandle.ToSharedRef())
421 Вызывает InChildBuilder.AddProperty(IsAllNodesPostProcessHandle.ToSharedRef())
422 Вызывает InChildBuilder.AddProperty(PostProcessSettingsHandle.ToSharedRef()).EditCondition(IsEnabledEditCondition, nullptr)
424 Вызывает ArrayHandle->SetInstanceMetaData(FDisplayClusterConfiguratorNodeSelection::NAME_ElementToolTip, ArrayHandle->GetPropertyDisplayName().ToString())
426 Объявляет — const TAttribute<bool> IsArrayHandleEnabledEditCondition = TAttribute<bool>::Create([this]() { return true; });
430 Вызывает NodeSelection->IsEnabled(IsArrayHandleEnabledEditCondition)
431 Вызывает NodeSelection->CreateArrayBuilder(ArrayHandle.ToSharedRef(), InChildBuilder)
```

<a id="sym-804693"></a>

## FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetChildren::__anon589999640402

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 412 · function

```
FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetChildren::__anon589999640402()
```

Лямбда AST · строки 412–416

```
411 Захват лямбды — [this, IsEnabledHandle]
413 Объявляет — bool bCond1 = false;
414 Вызывает IsEnabledHandle->GetValue(bCond1)
415 Возвращает bCond1
```

<a id="sym-804694"></a>

## FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetChildren::__anon589999640502

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.cpp, строка 427 · function

```
FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetChildren::__anon589999640502()
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [this]
428 Возвращает true
```

<a id="sym-804695"></a>

## FDisplayClusterConfiguratorNodeSelection::FDisplayClusterConfiguratorNodeSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 33 · prototype

```
FDisplayClusterConfiguratorNodeSelection::FDisplayClusterConfiguratorNodeSelection(EOperationMode InMode,ADisplayClusterRootActor * InRootActor,FDisplayClusterConfiguratorBlueprintEditor * InToolkitPtr)
```

[Разбор связанной реализации](symbols-0805.md#sym-804671)

<a id="sym-804696"></a>

## FDisplayClusterConfiguratorNodeSelection::~FDisplayClusterConfiguratorNodeSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 35 · function

```
FDisplayClusterConfiguratorNodeSelection::~FDisplayClusterConfiguratorNodeSelection()
```

AST · строки 35–39

```
37 Вызывает OptionsComboBox.Reset()
38 Вызывает Options.Reset()
```

<a id="sym-804697"></a>

## FDisplayClusterConfiguratorNodeSelection::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 42 · prototype

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorNodeSelection::GetRootActor() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804672)

Комментарий исходника

```
Gets the DisplayClusterRootActor that is being edited by the current details panel
```

<a id="sym-804698"></a>

## FDisplayClusterConfiguratorNodeSelection::GetConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 45 · prototype

```
UDisplayClusterConfigurationData * FDisplayClusterConfiguratorNodeSelection::GetConfigData() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804673)

Комментарий исходника

```
Gets the cluster configuration data object of the root actor being edited by the current details panel
```

<a id="sym-804699"></a>

## FDisplayClusterConfiguratorNodeSelection::CreateArrayBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 48 · prototype

```
void FDisplayClusterConfiguratorNodeSelection::CreateArrayBuilder(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804674)

Комментарий исходника

```
Creates the child array builder that will be used to construct the cluster item selection array elements for the details panel
```

<a id="sym-804700"></a>

## FDisplayClusterConfiguratorNodeSelection::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 51 · function

```
FDisplayClusterConfiguratorNodeSelection & FDisplayClusterConfiguratorNodeSelection::IsEnabled(const TAttribute<bool> & InIsEnabled)
```

Границы Ctags · строки 51–55

```
53 Записывает в IsEnabledAttr значение InIsEnabled
54 Возвращает *this
```

<a id="sym-804701"></a>

## FDisplayClusterConfiguratorNodeSelection::GetOperationModeFromProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 58 · prototype

```
EOperationMode FDisplayClusterConfiguratorNodeSelection::GetOperationModeFromProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-0805.md#sym-804675)

Комментарий исходника

```
Inspects the specified property's metadata to determine if the node selection array should show cluster nodes or viewports or icvfx cameras in its dropdown lists
```

<a id="sym-804702"></a>

## FDisplayClusterConfiguratorNodeSelection::GenerateSelectionWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 61 · prototype

```
void FDisplayClusterConfiguratorNodeSelection::GenerateSelectionWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804676)

Комментарий исходника

```
Generates a widget to display the currently selected cluster item for the specified element in the array widget and adds it to the details panel
```

<a id="sym-804703"></a>

## FDisplayClusterConfiguratorNodeSelection::ResetOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 66 · prototype

```
void FDisplayClusterConfiguratorNodeSelection::ResetOptions()
```

[Разбор связанной реализации](symbols-0805.md#sym-804677)

Комментарий исходника

```
Resets the list of cluster items to display in the dropdown lists for each element of the array widget
```

<a id="sym-804704"></a>

## FDisplayClusterConfiguratorNodeSelection::MakeOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 69 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorNodeSelection::MakeOptionComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0805.md#sym-804678)

Комментарий исходника

```
Constructs the text widget to display in the dropdown menu for the specified item
```

<a id="sym-804705"></a>

## FDisplayClusterConfiguratorNodeSelection::OnOptionSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 72 · prototype

```
void FDisplayClusterConfiguratorNodeSelection::OnOptionSelected(TSharedPtr<FString> InValue,ESelectInfo::Type SelectInfo,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804679)

Комментарий исходника

```
Raised when an item within the dropdown menu is selected
```

<a id="sym-804706"></a>

## FDisplayClusterConfiguratorNodeSelection::GetSelectedOptionText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 75 · prototype

```
FText FDisplayClusterConfiguratorNodeSelection::GetSelectedOptionText(TSharedRef<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804680)

Комментарий исходника

```
Gets the display text for the currently selected item of the element in the array widget
```

<a id="sym-804707"></a>

## FDisplayClusterConfiguratorOCIOProfileCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 102 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorOCIOProfileCustomization::MakeInstance()
```

AST · строки 102–105

```
104 Возвращает MakeShared<FDisplayClusterConfiguratorOCIOProfileCustomization>()
```

<a id="sym-804708"></a>

## FDisplayClusterConfiguratorOCIOProfileCustomization::~FDisplayClusterConfiguratorOCIOProfileCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 107 · function

```
FDisplayClusterConfiguratorOCIOProfileCustomization::~FDisplayClusterConfiguratorOCIOProfileCustomization()
```

Передаёт управление NodeSelection.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает NodeSelection.Reset()
```

<a id="sym-804709"></a>

## FDisplayClusterConfiguratorOCIOProfileCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 114 · prototype

```
void FDisplayClusterConfiguratorOCIOProfileCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804681)

Комментарий исходника

```
~ FDisplayClusterConfiguratorBaseTypeCustomization overrides begin
```

<a id="sym-804710"></a>

## FDisplayClusterConfiguratorOCIOProfileCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 115 · prototype

```
void FDisplayClusterConfiguratorOCIOProfileCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804682)

<a id="sym-804711"></a>

## FDisplayClusterConfiguratorOCIOProfileCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 116 · prototype

```
void FDisplayClusterConfiguratorOCIOProfileCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804683)

<a id="sym-804712"></a>

## FDisplayClusterConfiguratorPerViewportColorGradingCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 136 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorPerViewportColorGradingCustomization::MakeInstance()
```

AST · строки 136–139

```
138 Возвращает MakeShared<FDisplayClusterConfiguratorPerViewportColorGradingCustomization>()
```

<a id="sym-804713"></a>

## FDisplayClusterConfiguratorPerViewportColorGradingCustomization::~FDisplayClusterConfiguratorPerViewportColorGradingCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 141 · function

```
FDisplayClusterConfiguratorPerViewportColorGradingCustomization::~FDisplayClusterConfiguratorPerViewportColorGradingCustomization()
```

Передаёт управление NodeSelection.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает NodeSelection.Reset()
```

<a id="sym-804714"></a>

## FDisplayClusterConfiguratorPerViewportColorGradingCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 148 · prototype

```
void FDisplayClusterConfiguratorPerViewportColorGradingCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804685)

Комментарий исходника

```
~ FDisplayClusterConfiguratorBaseTypeCustomization overrides begin
```

<a id="sym-804715"></a>

## FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 149 · prototype

```
void FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804686)

<a id="sym-804716"></a>

## FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 150 · prototype

```
void FDisplayClusterConfiguratorPerViewportColorGradingCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804687)

<a id="sym-804717"></a>

## FDisplayClusterConfiguratorPerNodeColorGradingCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 164 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorPerNodeColorGradingCustomization::MakeInstance()
```

AST · строки 164–167

```
166 Возвращает MakeShared<FDisplayClusterConfiguratorPerNodeColorGradingCustomization>()
```

<a id="sym-804718"></a>

## FDisplayClusterConfiguratorPerNodeColorGradingCustomization::~FDisplayClusterConfiguratorPerNodeColorGradingCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 169 · function

```
FDisplayClusterConfiguratorPerNodeColorGradingCustomization::~FDisplayClusterConfiguratorPerNodeColorGradingCustomization()
```

Передаёт управление NodeSelection.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает NodeSelection.Reset()
```

<a id="sym-804719"></a>

## FDisplayClusterConfiguratorPerNodeColorGradingCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 176 · prototype

```
void FDisplayClusterConfiguratorPerNodeColorGradingCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804690)

Комментарий исходника

```
~ FDisplayClusterConfiguratorBaseTypeCustomization overrides begin
```

<a id="sym-804720"></a>

## FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 177 · prototype

```
void FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804691)

<a id="sym-804721"></a>

## FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorNodeSelectionCustomization.h, строка 178 · prototype

```
void FDisplayClusterConfiguratorPerNodeColorGradingCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804692)

<a id="sym-804722"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRatioLockToggled,bool)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRatioLockToggled,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-804723"></a>

## FRectangleCompoundCustomNodeBuilder::FRectangleCompoundCustomNodeBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 28 · function

```
FRectangleCompoundCustomNodeBuilder::FRectangleCompoundCustomNodeBuilder(TSharedPtr<IPropertyHandle> InRectanglePropertyHandle,const FName & XComponentProperty,const FName & YComponentProperty,FText InCompoundLabel)
```

AST · строки 28–34

```
30 Записывает в RectanglePropertyHandle значение InRectanglePropertyHandle
31 Записывает в XComponentPropertyHandle значение RectanglePropertyHandle->GetChildHandle(XComponentProperty)
32 Записывает в YComponentPropertyHandle значение RectanglePropertyHandle->GetChildHandle(YComponentProperty)
33 Записывает в CompoundLabel значение InCompoundLabel
```

<a id="sym-804724"></a>

## FRectangleCompoundCustomNodeBuilder::GenerateHeaderRowContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 36 · function

```
void FRectangleCompoundCustomNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 36–93

```
38 Объявляет — TWeakPtr<IPropertyHandle> WeakRectHandlePtr = RectanglePropertyHandle;
40 Объявляет — FText RatioLockTooltip = FText::GetEmpty();
41 Если (XComponentPropertyHandle.IsValid() && YComponentPropertyHandle.IsValid())
43   Записывает в RatioLockTooltip значение FText::Format( LOCTEXT("RatioLockToolTip", "When locked, maintains the ratio between {0} and {1}"), XComponentPropertyHandle->GetPropertyDisplayName(), YComponentPropertyHandle->GetPropertyDisplayName())
49 Операция — NodeRow .NameContent() [ SNew(STextBlock) .Text(CompoundLabel) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(250.0f) [ SNew(SHorizontalBox) .IsEnabled(this, &FRectangleCompoundCustomNodeBuilder::IsPropertyEnabled, WeakRectHandlePtr) +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ CreateNumericEntryBox(XComponentPropertyHandle.ToSharedRef()) ] +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 0.0f, 2.0f)) [ CreateNumericEntryBox(YComponentPropertyHandle.ToSharedRef()) ] +SHorizontalBox::Slot() .AutoWidth() .MaxWidth(18.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Visibility(this, &FRectangleCompoundCustomNodeBuilder::GetRatioLockVisibility) .IsChecked(this, &FRectangleCompoundCustomNodeBuilder::GetRatioLockCheckState) .OnCheckStateChanged(this, &FRectangleCompoundCustomNodeBuilder::OnRatioLockToggled) .Style(FAppStyle::Get(), "TransparentCheckBox") .ToolTipText(RatioLockTooltip) [ SNew(SImage) .Image(this, &FRectangleCompoundCustomNodeBuilder::GetRatioLockIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-804725"></a>

## FRectangleCompoundCustomNodeBuilder::GenerateChildContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 95 · function

```
void FRectangleCompoundCustomNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 95–99

```
97 Вызывает ChildrenBuilder.AddProperty(XComponentPropertyHandle.ToSharedRef())
98 Вызывает ChildrenBuilder.AddProperty(YComponentPropertyHandle.ToSharedRef())
```

<a id="sym-804726"></a>

## FRectangleCompoundCustomNodeBuilder::GetName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 101 · function

```
FName FRectangleCompoundCustomNodeBuilder::GetName() const
```

AST · строки 101–105

```
103 Объявляет — static const FName Name("DisplayClusterRectanglePositionCustomNodeBuilder");
104 Возвращает Name
```

<a id="sym-804727"></a>

## FRectangleCompoundCustomNodeBuilder::SetAllowLockedRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 108 · function

```
void FRectangleCompoundCustomNodeBuilder::SetAllowLockedRatio(bool bInAllowLockedRatio)
```

Выполняет присваивание bAllowLockedRatio из bInAllowLockedRatio. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в bAllowLockedRatio значение bInAllowLockedRatio
```

<a id="sym-804728"></a>

## FRectangleCompoundCustomNodeBuilder::SetRatioLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 114 · function

```
void FRectangleCompoundCustomNodeBuilder::SetRatioLocked(TAttribute<bool> InRatioLockedAttribute)
```

Выполняет присваивание RatioLockedAttribute из InRatioLockedAttribute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в RatioLockedAttribute значение InRatioLockedAttribute
```

<a id="sym-804729"></a>

## FRectangleCompoundCustomNodeBuilder::OnRatioLockToggled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 120 · function

```
FOnRatioLockToggled & FRectangleCompoundCustomNodeBuilder::OnRatioLockToggled()
```

Границы Ctags · строки 120–123

```
122 Возвращает OnRatioLockToggledHandle
```

<a id="sym-804730"></a>

## FRectangleCompoundCustomNodeBuilder::CreateNumericEntryBox

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 127 · function

```
TSharedRef<SWidget> FRectangleCompoundCustomNodeBuilder::CreateNumericEntryBox(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 127–178

```
129 Объявляет — auto GetMetaData = [&PropertyHandle](const FName& Key) -> const FString& { const FString* InstanceValue = PropertyHandle->GetInstanceMetaData(Key); return (InstanceValue != nullptr) ? *InstanceValue : PropertyHandle->GetMetaData(Key); };
135 Объявляет — const FString& ClampMinString = GetMetaData(TEXT("ClampMin"));
136 Объявляет — const FString& ClampMaxString = GetMetaData(TEXT("ClampMax"));
137 Объявляет — const FString& UIMinString = GetMetaData(TEXT("UIMin"));
138 Объявляет — const FString& UIMaxString = GetMetaData(TEXT("UIMax"));
139 Объявляет — const FString& SliderExponentString = GetMetaData(TEXT("SliderExponent"));
140 Объявляет — const FString& DeltaString = GetMetaData(TEXT("Delta"));
141 Объявляет — const FString& LinearDeltaSensitivityString = GetMetaData(TEXT("LinearDeltaSensitivity"));
142 Объявляет — const FString& ShiftMultiplierString = GetMetaData(TEXT("ShiftMultiplier"));
143 Объявляет — const FString& CtrlMultiplierString = GetMetaData(TEXT("CtrlMultiplier"));
145 Объявляет — TOptional<int32> ClampMin = !ClampMinString.IsEmpty() ? FCString::Atoi(*ClampMinString) : TOptional<int32>();
146 Объявляет — TOptional<int32> ClampMax = !ClampMaxString.IsEmpty() ? FCString::Atoi(*ClampMaxString) : TOptional<int32>();
147 Объявляет — TOptional<int32> UIMin = !UIMinString.IsEmpty() ? FMath::Max(ClampMin.Get(TNumericLimits<int32>::Min()), FCString::Atoi(*UIMinString)) : ClampMin;
148 Объявляет — TOptional<int32> UIMax = !UIMaxString.IsEmpty() ? FMath::Min(ClampMax.Get(TNumericLimits<int32>::Max()), FCString::Atoi(*UIMaxString)) : ClampMax;
149 Объявляет — float SliderExponent = !SliderExponentString.IsEmpty() ? FCString::Atof(*SliderExponentString) : 1.0f;
150 Объявляет — int32 Delta = !DeltaString.IsEmpty() ? FCString::Atoi(*DeltaString) : 0;
151 Объявляет — int32 LinearDeltaSensitivity = !LinearDeltaSensitivityString.IsEmpty() ? FCString::Atoi(*LinearDeltaSensitivityString) : 0;
152 Объявляет — float ShiftMultiplier = !ShiftMultiplierString.IsEmpty() ? FCString::Atof(*ShiftMultiplierString) : 10.f;
153 Объявляет — float CtrlMultiplier = !CtrlMultiplierString.IsEmpty() ? FCString::Atof(*CtrlMultiplierString) : 0.1f;
155 Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = PropertyHandle;
157 Возвращает SNew(SNumericEntryBox<int32>) .IsEnabled(this, &FRectangleCompoundCustomNodeBuilder::IsPropertyEnabled, WeakHandlePtr) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .ToolTipText(this, &FRectangleCompoundCustomNodeBuilder::GetPropertyToolTip, WeakHandlePtr) .Value(this, &FRectangleCompoundCustomNodeBuilder::GetPropertyValue, WeakHandlePtr) .Font(IDetailLayoutBuilder::GetDetailFont()) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .OnValueCommitted(this, &FRectangleCompoundCustomNodeBuilder::OnValueCommitted, WeakHandlePtr) .OnValueChanged(this, &FRectangleCompoundCustomNodeBuilder::OnValueChanged, WeakHandlePtr) .OnBeginSliderMovement(this, &FRectangleCompoundCustomNodeBuilder::OnBeginSliderMovement, WeakHandlePtr) .OnEndSliderMovement(this, &FRectangleCompoundCustomNodeBuilder::OnEndSliderMovement, WeakHandlePtr) .AllowSpin(PropertyHandle->GetNumOuterObjects() < 2) .ShiftMultiplier(ShiftMultiplier) .CtrlMultiplier(CtrlMultiplier) .MinValue(ClampMin) .MaxValue(ClampMax) .MinSliderValue(UIMin) .MaxSliderValue(UIMax) .SliderExponent(SliderExponent) .Delta(Delta) .LinearDeltaSensitivity(LinearDeltaSensitivity != 0 ? LinearDeltaSensitivity : TAttribute<int32>())
```

<a id="sym-804731"></a>

## FRectangleCompoundCustomNodeBuilder::CreateNumericEntryBox::__anon290b612d0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 130 · function

```
const FString & FRectangleCompoundCustomNodeBuilder::CreateNumericEntryBox::__anon290b612d0102(const FName& Key)
```

Лямбда AST · строки 130–133

```
129 Захват лямбды — [&PropertyHandle]
131 Объявляет — const FString* InstanceValue = PropertyHandle->GetInstanceMetaData(Key);
132 Возвращает (InstanceValue != nullptr) ? *InstanceValue : PropertyHandle->GetMetaData(Key)
```

<a id="sym-804732"></a>

## FRectangleCompoundCustomNodeBuilder::IsPropertyEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 181 · function

```
bool FRectangleCompoundCustomNodeBuilder::IsPropertyEnabled(TWeakPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 181–184

```
183 Возвращает PropertyHandle.IsValid() && !PropertyHandle.Pin()->IsEditConst()
```

<a id="sym-804733"></a>

## FRectangleCompoundCustomNodeBuilder::GetPropertyToolTip

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 187 · function

```
FText FRectangleCompoundCustomNodeBuilder::GetPropertyToolTip(TWeakPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 187–199

```
189 Если (PropertyHandle.IsValid())
191   Объявляет — TOptional<int32> Value = GetPropertyValue(PropertyHandle);
192   Если (Value.IsSet())
194     Возвращает FText::Format(LOCTEXT("ValueToolTip", "{0}: {1}"), PropertyHandle.Pin()->GetPropertyDisplayName(), FText::AsNumber(Value.GetValue()))
198 Возвращает FText::GetEmpty()
```

<a id="sym-804734"></a>

## FRectangleCompoundCustomNodeBuilder::GetPropertyValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 202 · function

```
TOptional<int32> FRectangleCompoundCustomNodeBuilder::GetPropertyValue(TWeakPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 202–211

```
204 Объявляет — int32 Value = 0;
205 Если (PropertyHandle.IsValid() && PropertyHandle.Pin()->GetValue(Value) == FPropertyAccess::Success)
207   Возвращает TOptional<int32>(Value)
210 Возвращает TOptional<int32>()
```

<a id="sym-804735"></a>

## FRectangleCompoundCustomNodeBuilder::SetPropertyValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 214 · function

```
void FRectangleCompoundCustomNodeBuilder::SetPropertyValue(int32 NewValue,EPropertyValueSetFlags::Type Flags,TWeakPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 214–241

```
216 Если (PropertyHandle.IsValid())
218   Если (RatioLockedAttribute.Get(false))
220     Объявляет — TSharedPtr<IPropertyHandle> DenominatorHandle = PropertyHandle.Pin() == XComponentPropertyHandle ? YComponentPropertyHandle : XComponentPropertyHandle;
222     Если (DenominatorHandle.IsValid())
224       Объявляет — int32 NumValues = DenominatorHandle->GetNumPerObjectValues();
225       Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
228         Объявляет — float Ratio = CurrentRatios[Index];
229         Если (Ratio != 0)
231           Объявляет — int32 NewDenom = FMath::RoundToInt(NewValue / CurrentRatios[Index]);
232           Вызывает DenominatorHandle->SetPerObjectValue(Index, TTypeToString<int32>::ToSanitizedString(NewDenom), Flags)
239   Вызывает PropertyHandle.Pin()->SetValue(NewValue, Flags)
```

<a id="sym-804736"></a>

## FRectangleCompoundCustomNodeBuilder::GetCurrentAspectRatios

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 244 · function

```
void FRectangleCompoundCustomNodeBuilder::GetCurrentAspectRatios(TSharedPtr<IPropertyHandle> NumeratorHandle,TSharedPtr<IPropertyHandle> DenominatorHandle,TArray<float> & OutRatios)
```

AST · строки 244–270

```
246 Если (NumeratorHandle.IsValid() && DenominatorHandle.IsValid())
248   Вызывает OutRatios.Init(0.0f, NumeratorHandle->GetNumPerObjectValues())
250   Объявляет — TArray<FString> NumStrings;
251   Объявляет — TArray<FString> DenomStrings;
253   Если (NumeratorHandle->GetPerObjectValues(NumStrings) == FPropertyAccess::Success && DenominatorHandle->GetPerObjectValues(DenomStrings) == FPropertyAccess::Success)
255     Цикл — for (int32 Index = 0; Index < NumStrings.Num(); ++Index)
257       Объявляет — int32 Num;
258       Объявляет — int32 Denom;
260       Вызывает TTypeFromString<int32>::FromString(Num, *NumStrings[Index])
261       Вызывает TTypeFromString<int32>::FromString(Denom, *DenomStrings[Index])
263       Если (Denom != 0.0f)
265         Записывает в OutRatios[Index] значение Denom != 0 ? (float)Num / (float)Denom : 0.0
```

<a id="sym-804737"></a>

## FRectangleCompoundCustomNodeBuilder::OnValueCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 273 · function

```
void FRectangleCompoundCustomNodeBuilder::OnValueCommitted(int32 NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 273–286

```
275 Если (RatioLockedAttribute.Get(false))
277   Объявляет — TSharedPtr<IPropertyHandle> NumeratorHandle = PropertyHandle.Pin();
278   Объявляет — TSharedPtr<IPropertyHandle> DenominatorHandle = NumeratorHandle == XComponentPropertyHandle ? YComponentPropertyHandle : XComponentPropertyHandle;
280   Вызывает CurrentRatios.Empty()
281   Вызывает GetCurrentAspectRatios(NumeratorHandle, DenominatorHandle, CurrentRatios)
284 Объявляет — EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::DefaultFlags;
285 Вызывает SetPropertyValue(NewValue, Flags, PropertyHandle)
```

<a id="sym-804738"></a>

## FRectangleCompoundCustomNodeBuilder::OnValueChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 289 · function

```
void FRectangleCompoundCustomNodeBuilder::OnValueChanged(int32 NewValue,TWeakPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 289–296

```
291 Если (bIsUsingSlider)
293   Объявляет — EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::InteractiveChange;
294   Вызывает SetPropertyValue(NewValue, Flags, PropertyHandle)
```

<a id="sym-804739"></a>

## FRectangleCompoundCustomNodeBuilder::OnBeginSliderMovement

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 299 · function

```
void FRectangleCompoundCustomNodeBuilder::OnBeginSliderMovement(TWeakPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 299–314

```
301 Записывает в bIsUsingSlider значение true
303 Если (RatioLockedAttribute.Get(false))
306   Объявляет — TSharedPtr<IPropertyHandle> NumeratorHandle = PropertyHandle.Pin();
307   Объявляет — TSharedPtr<IPropertyHandle> DenominatorHandle = NumeratorHandle == XComponentPropertyHandle ? YComponentPropertyHandle : XComponentPropertyHandle;
309   Вызывает CurrentRatios.Empty()
310   Вызывает GetCurrentAspectRatios(NumeratorHandle, DenominatorHandle, CurrentRatios)
313 Вызывает GEditor->BeginTransaction(LOCTEXT("SetRectangleProperty", "Set Rectangle Property"))
```

<a id="sym-804740"></a>

## FRectangleCompoundCustomNodeBuilder::OnEndSliderMovement

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 317 · function

```
void FRectangleCompoundCustomNodeBuilder::OnEndSliderMovement(int32 NewValue,TWeakPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 317–321

```
319 Записывает в bIsUsingSlider значение false
320 Вызывает GEditor->EndTransaction()
```

<a id="sym-804741"></a>

## FRectangleCompoundCustomNodeBuilder::GetRatioLockVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 324 · function

```
EVisibility FRectangleCompoundCustomNodeBuilder::GetRatioLockVisibility() const
```

Выбирает возвращаемое выражение по условию bAllowLockedRatio. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 324–327

```
326 Возвращает bAllowLockedRatio ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-804742"></a>

## FRectangleCompoundCustomNodeBuilder::GetRatioLockCheckState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 330 · function

```
ECheckBoxState FRectangleCompoundCustomNodeBuilder::GetRatioLockCheckState() const
```

AST · строки 330–333

```
332 Возвращает RatioLockedAttribute.Get(false) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-804743"></a>

## FRectangleCompoundCustomNodeBuilder::OnRatioLockToggled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 336 · function

```
void FRectangleCompoundCustomNodeBuilder::OnRatioLockToggled(ECheckBoxState NewState)
```

AST · строки 336–339

```
338 Вызывает OnRatioLockToggledHandle.ExecuteIfBound(!RatioLockedAttribute.Get(false))
```

<a id="sym-804744"></a>

## FRectangleCompoundCustomNodeBuilder::GetRatioLockIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 342 · function

```
const FSlateBrush * FRectangleCompoundCustomNodeBuilder::GetRatioLockIcon() const
```

AST · строки 342–345

```
344 Возвращает RatioLockedAttribute.Get(false) ? FAppStyle::GetBrush(TEXT("Icons.Lock")) : FAppStyle::GetBrush(TEXT("Icons.Unlock"))
```

<a id="sym-804745"></a>

## FDisplayClusterConfiguratorRectangleCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 379 · function

```
void FDisplayClusterConfiguratorRectangleCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 379–409

```
381 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
383 Записывает в DisplayMode значение EDisplayMode::Default
384 Если (const FString* DisplayModeStr = FindMetaData(InPropertyHandle, DisplayModeMetadataKey))
386   Если (DisplayModeStr->ToLower() == TEXT("compound"))
388     Записывает в DisplayMode значение EDisplayMode::Compound
392 Если (const FString* FixedAspectRatioPropertyStr = FindMetaData(InPropertyHandle, FixedAspectRatioPropertyMetadataKey))
394   Если (!FixedAspectRatioPropertyStr->IsEmpty())
396     Объявляет — TSharedPtr<IPropertyHandle> CurrentPropertyHandle = InPropertyHandle->GetParentHandle();
397     Цикл с условием — while (CurrentPropertyHandle)
399       Если (TSharedPtr<IPropertyHandle> ChildHandle = CurrentPropertyHandle->GetChildHandle(FName(*FixedAspectRatioPropertyStr)))
401         Записывает в FixedAspectRatioProperty значение ChildHandle
402         Выходит из ближайшего цикла или switch — break;
405       Записывает в CurrentPropertyHandle значение CurrentPropertyHandle->GetParentHandle()
```

<a id="sym-804746"></a>

## FDisplayClusterConfiguratorRectangleCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 411 · function

```
void FDisplayClusterConfiguratorRectangleCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 411–454

```
413 Если (DisplayMode == EDisplayMode::Default)
415   Вызывает AddAllChildren(InPropertyHandle, InChildBuilder)
417   Если (FixedAspectRatioProperty && FixedAspectRatioProperty->IsValidHandle())
421     Вызывает FixedAspectRatioProperty->MarkHiddenByCustomization()
422     Вызывает InChildBuilder.AddProperty(FixedAspectRatioProperty.ToSharedRef())
425 Иначе
425   Если (DisplayMode == EDisplayMode::Compound)
427     Объявляет — TSharedRef<FRectangleCompoundCustomNodeBuilder> CompoundPositionBuilder = MakeShareable(new FRectangleCompoundCustomNodeBuilder( InPropertyHandle, GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, X), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, Y), LOCTEXT("CompoundPosition_Label", "Position")));
433     Вызывает InChildBuilder.AddCustomBuilder(CompoundPositionBuilder)
435     Объявляет — TSharedRef<FRectangleCompoundCustomNodeBuilder> CompoundSizeBuilder = MakeShareable(new FRectangleCompoundCustomNodeBuilder( InPropertyHandle, GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, W), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, H), LOCTEXT("CompoundSize_Label", "Size")));
441     Вызывает CompoundSizeBuilder->SetAllowLockedRatio(true)
442     Вызывает CompoundSizeBuilder->SetRatioLocked(TAttribute<bool>(this, &FDisplayClusterConfiguratorRectangleCustomization::GetSizeRatioLocked))
443     Вызывает CompoundSizeBuilder->OnRatioLockToggled().BindSP(this, &FDisplayClusterConfiguratorRectangleCustomization::OnSizeRatioLockToggled)
445     Вызывает InChildBuilder.AddCustomBuilder(CompoundSizeBuilder)
447     Если (FixedAspectRatioProperty && FixedAspectRatioProperty->IsValidHandle())
451       Вызывает FixedAspectRatioProperty->MarkHiddenByCustomization()
```

<a id="sym-804747"></a>

## FDisplayClusterConfiguratorRectangleCustomization::GetSizeRatioLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 456 · function

```
bool FDisplayClusterConfiguratorRectangleCustomization::GetSizeRatioLocked() const
```

AST · строки 456–468

```
458 Если (FixedAspectRatioProperty && FixedAspectRatioProperty->IsValidHandle())
460   Объявляет — bool bCurrentValue = false;
461   Если (FixedAspectRatioProperty->GetValue(bCurrentValue) == FPropertyAccess::Success)
463     Возвращает bCurrentValue
467 Возвращает false
```

<a id="sym-804748"></a>

## FDisplayClusterConfiguratorRectangleCustomization::OnSizeRatioLockToggled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.cpp, строка 470 · function

```
void FDisplayClusterConfiguratorRectangleCustomization::OnSizeRatioLockToggled(bool bNewValue)
```

AST · строки 470–477

```
472 Если (FixedAspectRatioProperty && FixedAspectRatioProperty->IsValidHandle())
474   Объявляет — EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::InteractiveChange;
475   Вызывает FixedAspectRatioProperty->SetValue(bNewValue, Flags)
```

<a id="sym-804749"></a>

## FDisplayClusterConfiguratorRectangleCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.h, строка 29 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorRectangleCustomization::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShared<FDisplayClusterConfiguratorRectangleCustomization>()
```

<a id="sym-804750"></a>

## FDisplayClusterConfiguratorRectangleCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.h, строка 35 · prototype

```
void FDisplayClusterConfiguratorRectangleCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804745)

<a id="sym-804751"></a>

## FDisplayClusterConfiguratorRectangleCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.h, строка 36 · prototype

```
void FDisplayClusterConfiguratorRectangleCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804746)

<a id="sym-804752"></a>

## FDisplayClusterConfiguratorRectangleCustomization::GetSizeRatioLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.h, строка 40 · prototype

```
bool FDisplayClusterConfiguratorRectangleCustomization::GetSizeRatioLocked() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804747)

Комментарий исходника

```
Gets whether the rectangle's aspect ratio is locked
```

<a id="sym-804753"></a>

## FDisplayClusterConfiguratorRectangleCustomization::OnSizeRatioLockToggled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorRectangleCustomization.h, строка 43 · prototype

```
void FDisplayClusterConfiguratorRectangleCustomization::OnSizeRatioLockToggled(bool bNewValue)
```

[Разбор связанной реализации](symbols-0805.md#sym-804748)

Комментарий исходника

```
Raised when the aspect ratio lock is toggled
```

<a id="sym-804754"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.cpp, строка 23 · function

```
void FDisplayClusterConfiguratorViewportDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 23–139

```
25 Вызывает Super::CustomizeDetails(InLayoutBuilder)
27 Записывает в ConfigurationViewportPtr значение nullptr
28 Записывает в DefaultViewPointComponentNameOption значение MakeShared<FString>("DefaultViewPoint")
31 Объявляет — UDisplayClusterConfigurationData* ConfigurationData = GetConfigData();
32 Если (ConfigurationData == nullptr)
34   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Details panel config data invalid.")
35   Завершает вызов без значения
38 Записывает в ConfigurationDataPtr значение ConfigurationData
41 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = InLayoutBuilder.GetSelectedObjects();
42 Если (SelectedObjects.Num())
44   Записывает в ConfigurationViewportPtr значение Cast<UDisplayClusterConfigurationViewport>(SelectedObjects[0])
47 Если (ConfigurationViewportPtr == nullptr)
49   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "No valid viewport selected in details panel.")
50   Завершает вызов без значения
53 Если (!ConfigurationViewportPtr->ProjectionPolicy.ShouldDisplayICVFXCategory())
55   Объявляет — IDetailCategoryBuilder& Category = InLayoutBuilder.EditCategory(DisplayClusterConfigurationStrings::categories::InCameraVFXCategory);
56   Вызывает Category.SetCategoryVisibility(false)
58 Иначе
61   Вызывает CustomizeEnforcedCameraOrder(InLayoutBuilder)
65 Записывает в CameraHandle значение InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, Camera))
66 Вызывает check(CameraHandle->IsValidHandle())
68 Если (ConfigurationViewportPtr->ProjectionPolicy.Type.Equals(DisplayClusterProjectionStrings::projection::Camera, ESearchCase::IgnoreCase))
70   Вызывает CameraHandle->MarkHiddenByCustomization()
72 Иначе
74   Вызывает ResetCameraOptions()
76   Если (IDetailPropertyRow* CameraPropertyRow = InLayoutBuilder.EditDefaultProperty(CameraHandle))
78     Операция — CameraPropertyRow->CustomWidget() .NameContent() [ CameraHandle->CreatePropertyNameWidget() ] .ValueContent() [ CreateCustomCameraWidget() ]
92 Объявляет — TSharedPtr<IPropertyHandle> DisplayDeviceHandle = InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, DisplayDeviceName));
93 Вызывает check(DisplayDeviceHandle->IsValidHandle())
95 Если (IDetailPropertyRow* DisplayDevicePropertyRow = InLayoutBuilder.EditDefaultProperty(DisplayDeviceHandle))
97   Операция — DisplayDevicePropertyRow->CustomWidget() .NameContent() [ DisplayDeviceHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SDisplayClusterConfiguratorComponentPicker, UDisplayClusterDisplayDeviceBaseComponent::StaticClass(), GetRootActor(), DisplayDeviceHandle) .DefaultOptionText(NSLOCTEXT("nDisplayDevicePicker", "DefaultText", "Default")) .DefaultOptionValue(TOptional<FString>("")) ]
117 Объявляет — TSharedRef<IPropertyHandle> RegionPropertyHandle = InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, Region));
119 Объявляет — TSharedPtr<IPropertyHandle> XHandle = RegionPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, X));
120 Объявляет — TSharedPtr<IPropertyHandle> YHandle = RegionPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, Y));
121 Объявляет — TSharedPtr<IPropertyHandle> WidthHandle = RegionPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, W));
122 Объявляет — TSharedPtr<IPropertyHandle> HeightHandle = RegionPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, H));
124 Вызывает XHandle->SetInstanceMetaData(TEXT("ClampMin"), FString::SanitizeFloat(0.0f))
125 Вызывает XHandle->SetInstanceMetaData(TEXT("UIMin"), FString::SanitizeFloat(0.0f))
127 Вызывает YHandle->SetInstanceMetaData(TEXT("ClampMin"), FString::SanitizeFloat(0.0f))
128 Вызывает YHandle->SetInstanceMetaData(TEXT("UIMin"), FString::SanitizeFloat(0.0f))
130 Вызывает WidthHandle->SetInstanceMetaData(TEXT("ClampMin"), FString::SanitizeFloat(UDisplayClusterConfigurationViewport::ViewportMinimumSize))
131 Вызывает WidthHandle->SetInstanceMetaData(TEXT("UIMin"), FString::SanitizeFloat(UDisplayClusterConfigurationViewport::ViewportMinimumSize))
132 Вызывает WidthHandle->SetInstanceMetaData(TEXT("ClampMax"), FString::SanitizeFloat(UDisplayClusterConfigurationViewport::ViewportMaximumSize))
133 Вызывает WidthHandle->SetInstanceMetaData(TEXT("UIMax"), FString::SanitizeFloat(UDisplayClusterConfigurationViewport::ViewportMaximumSize))
135 Вызывает HeightHandle->SetInstanceMetaData(TEXT("ClampMin"), FString::SanitizeFloat(UDisplayClusterConfigurationViewport::ViewportMinimumSize))
136 Вызывает HeightHandle->SetInstanceMetaData(TEXT("UIMin"), FString::SanitizeFloat(UDisplayClusterConfigurationViewport::ViewportMinimumSize))
137 Вызывает HeightHandle->SetInstanceMetaData(TEXT("ClampMax"), FString::SanitizeFloat(UDisplayClusterConfigurationViewport::ViewportMaximumSize))
138 Вызывает HeightHandle->SetInstanceMetaData(TEXT("UIMax"), FString::SanitizeFloat(UDisplayClusterConfigurationViewport::ViewportMaximumSize))
```

<a id="sym-804755"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::ResetCameraOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.cpp, строка 141 · function

```
void FDisplayClusterConfiguratorViewportDetailsCustomization::ResetCameraOptions()
```

AST · строки 141–169

```
143 Вызывает CameraOptions.Reset()
144 Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = ConfigurationViewportPtr.Get();
145 Вызывает check(ConfigurationViewport != nullptr)
147 Объявляет — AActor* RootActor = GetRootActor();
149 Если (!RootActor)
151   Завершает вызов без значения
154 Объявляет — TArray<UActorComponent*> ActorComponents;
155 Вызывает RootActor->GetComponents(UDisplayClusterCameraComponent::StaticClass(), ActorComponents)
157 Перебор — for (UActorComponent* ActorComponent : ActorComponents)
159   Объявляет — const FString ComponentName = ActorComponent->GetName();
160   Вызывает CameraOptions.Add(MakeShared<FString>(ComponentName))
164 Вызывает CameraOptions.Sort([](const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { // Default sort isn't compatible with TSharedPtr<FString>. return *A < *B; })
```

<a id="sym-804756"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::ResetCameraOptions::__anon3c46c91e0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.cpp, строка 165 · function

```
FDisplayClusterConfiguratorViewportDetailsCustomization::ResetCameraOptions::__anon3c46c91e0102(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 165–168

```
164 Захват лямбды — []
167 Возвращает *A < *B
```

<a id="sym-804757"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::CreateCustomCameraWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.cpp, строка 171 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewportDetailsCustomization::CreateCustomCameraWidget()
```

AST · строки 171–190

```
173 Если (CameraComboBox.IsValid())
175   Возвращает CameraComboBox.ToSharedRef()
178 Возвращает SAssignNew(CameraComboBox, SDisplayClusterConfigurationSearchableComboBox) .OptionsSource(&CameraOptions) .OnGenerateWidget(this, &FDisplayClusterConfiguratorViewportDetailsCustomization::MakeCameraOptionComboWidget) .OnSelectionChanged(this, &FDisplayClusterConfiguratorViewportDetailsCustomization::OnCameraSelected) .ContentPadding(2) .MaxListHeight(200.0f) .Content() [ SNew(STextBlock) .Text(this, &FDisplayClusterConfiguratorViewportDetailsCustomization::GetSelectedCameraText) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-804758"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::MakeCameraOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.cpp, строка 192 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewportDetailsCustomization::MakeCameraOptionComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 192–197

```
194 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-804759"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::OnCameraSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.cpp, строка 199 · function

```
void FDisplayClusterConfiguratorViewportDetailsCustomization::OnCameraSelected(TSharedPtr<FString> InCamera,ESelectInfo::Type SelectInfo)
```

AST · строки 199–219

```
201 Если (InCamera.IsValid())
203   Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = ConfigurationViewportPtr.Get();
204   Вызывает check(ConfigurationViewport != nullptr)
206   Если (InCamera->Equals(*DefaultViewPointComponentNameOption.Get()))
208     Вызывает CameraHandle->SetValue(TEXT(""))
210   Иначе
212     Вызывает CameraHandle->SetValue(*InCamera.Get())
215   Вызывает ResetCameraOptions()
216   Вызывает CameraComboBox->ResetOptionsSource(&CameraOptions)
217   Вызывает CameraComboBox->SetIsOpen(false)
```

<a id="sym-804760"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::GetSelectedCameraText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.cpp, строка 221 · function

```
FText FDisplayClusterConfiguratorViewportDetailsCustomization::GetSelectedCameraText() const
```

AST · строки 221–230

```
223 Объявляет — FString SelectedOption = ConfigurationViewportPtr.Get()->Camera;
224 Если (SelectedOption.IsEmpty())
226   Записывает в SelectedOption значение *DefaultViewPointComponentNameOption.Get()
229 Возвращает FText::FromString(SelectedOption)
```

<a id="sym-804761"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::CustomizeEnforcedCameraOrder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.cpp, строка 232 · function

```
void FDisplayClusterConfiguratorViewportDetailsCustomization::CustomizeEnforcedCameraOrder(IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 232–287

```
235 Объявляет — TSharedPtr<IPropertyHandle> ICVFXHandle = InLayoutBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, ICVFX));
238 Если (!ICVFXHandle.IsValid() || !ICVFXHandle->IsValidHandle())
240   Завершает вызов без значения
244 Объявляет — TSharedPtr<IPropertyHandle> EnforcedCameraOrderHandle = ICVFXHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ICVFX, EnforcedCameraOrder));
247 Если (!EnforcedCameraOrderHandle.IsValid() || !EnforcedCameraOrderHandle->IsValidHandle())
249   Завершает вызов без значения
252 Объявляет — ADisplayClusterRootActor* RootActor = GetRootActor();
254 Если (RootActor == nullptr)
256   Завершает вызов без значения
260 Записывает в CameraOrderNodeSelection значение MakeShared<FDisplayClusterConfiguratorNodeSelection>( FDisplayClusterConfiguratorNodeSelection::EOperationMode::ICVFXCameras, RootActor, nullptr /* FDisplayClusterConfiguratorBlueprintEditor */)
265 Вызывает CameraOrderNodeSelection->IsEnabled(true)
268 Объявляет — IDetailPropertyRow* PropertyRow = InLayoutBuilder.EditDefaultProperty(EnforcedCameraOrderHandle);
269 Если (PropertyRow)
271   Вызывает PropertyRow->Visibility(EVisibility::Collapsed)
275 Объявляет — IDetailCategoryBuilder& ICVFXCategory = InLayoutBuilder.EditCategory( DisplayClusterConfigurationStrings::categories::InCameraVFXCategory);
279 Объявляет — TSharedRef<FDetailArrayBuilder> ArrayBuilder = MakeShared<FDetailArrayBuilder>( EnforcedCameraOrderHandle.ToSharedRef());
282 Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP( CameraOrderNodeSelection.Get(), &FDisplayClusterConfiguratorNodeSelection::GenerateSelectionWidget))
286 Вызывает ICVFXCategory.AddCustomBuilder(ArrayBuilder)
```

<a id="sym-804762"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.h, строка 21 · function

```
TSharedRef<IDetailCustomization> FDisplayClusterConfiguratorViewportDetailsCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FDisplayClusterConfiguratorViewportDetailsCustomization>()
```

<a id="sym-804763"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.h, строка 27 · prototype

```
void FDisplayClusterConfiguratorViewportDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804754)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-804764"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::ResetCameraOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.h, строка 32 · prototype

```
void FDisplayClusterConfiguratorViewportDetailsCustomization::ResetCameraOptions()
```

[Разбор связанной реализации](symbols-0805.md#sym-804755)

Комментарий исходника

```
Rebuilds the list of cameras to show in the dropdown menu of the Camera property widget
```

<a id="sym-804765"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::CreateCustomCameraWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.h, строка 35 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewportDetailsCustomization::CreateCustomCameraWidget()
```

[Разбор связанной реализации](symbols-0805.md#sym-804757)

Комментарий исходника

```
Creates a combo box widget to replace the default textbox of the Camera property of the UDisplayClusterConfigurationViewport
```

<a id="sym-804766"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::MakeCameraOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.h, строка 41 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewportDetailsCustomization::MakeCameraOptionComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0805.md#sym-804758)

Комментарий исходника

```
Creates a text block widget to use to display the specified item in the camera dropdown menu
@param InItem - The string item to make the text block for
```

<a id="sym-804767"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::OnCameraSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.h, строка 48 · prototype

```
void FDisplayClusterConfiguratorViewportDetailsCustomization::OnCameraSelected(TSharedPtr<FString> InCamera,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0805.md#sym-804759)

Комментарий исходника

```
Raised when a camera is selected from the camera dropdown menu
@param InCamera - The camera item that was selected
@param SelectionInfo - Flag to indicate through what interface the selection was made
```

<a id="sym-804768"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::GetSelectedCameraText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.h, строка 51 · prototype

```
FText FDisplayClusterConfiguratorViewportDetailsCustomization::GetSelectedCameraText() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804760)

Комментарий исходника

```
Gets the text to display for the currently selected camera
```

<a id="sym-804769"></a>

## FDisplayClusterConfiguratorViewportDetailsCustomization::CustomizeEnforcedCameraOrder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportDetailsCustomization.h, строка 54 · prototype

```
void FDisplayClusterConfiguratorViewportDetailsCustomization::CustomizeEnforcedCameraOrder(IDetailLayoutBuilder & InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804761)

Комментарий исходника

```
Customizes the EnforcedCameraOrder array property with camera name dropdowns
```

<a id="sym-804770"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.cpp, строка 16 · function

```
void FDisplayClusterConfiguratorViewportRemapCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 16–35

```
18 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
20 Записывает в AngleInterval значение 0
21 Если (const FString* AngleIntervalMetadata = FindMetaData(InPropertyHandle, AngleIntervalMetadataKey))
23   Записывает в AngleInterval значение FMath::Clamp(FCString::Atof(*(*AngleIntervalMetadata)), 0.0f, 90.0f)
26 Записывает в bSimplifiedDisplay значение false
27 Если (FindMetaData(InPropertyHandle, SimplifiedMetadataTag))
29   Записывает в bSimplifiedDisplay значение true
32 Записывает в AnglePropertyHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_RemapData, Angle)
34 Вызывает GenerateAnglesList()
```

<a id="sym-804771"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.cpp, строка 37 · function

```
void FDisplayClusterConfiguratorViewportRemapCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 37–70

```
39 Если (!bSimplifiedDisplay)
41   Вызывает InChildBuilder.AddProperty(GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_RemapData, ViewportRegion).ToSharedRef())
42   Вызывает InChildBuilder.AddProperty(GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_RemapData, OutputRegion).ToSharedRef())
45 Объявляет — IDetailPropertyRow& AnglePropertyRow = InChildBuilder.AddProperty(AnglePropertyHandle.ToSharedRef());
46 Если (AngleInterval > 0.0f)
48   Операция — AnglePropertyRow.CustomWidget() .NameContent() [ AnglePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SAssignNew(AnglesComboBox, SComboBox<TSharedPtr<float>>) .OptionsSource(&AnglesList) .OnSelectionChanged(this, &FDisplayClusterConfiguratorViewportRemapCustomization::SelectionChanged) .OnGenerateWidget(this, &FDisplayClusterConfiguratorViewportRemapCustomization::GenerateWidget) .Content() [ SNew(STextBlock) .Text(this, &FDisplayClusterConfiguratorViewportRemapCustomization::GetSelectedAngleText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
68 Вызывает InChildBuilder.AddProperty(GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_RemapData, bFlipH).ToSharedRef())
69 Вызывает InChildBuilder.AddProperty(GET_CHILD_HANDLE(FDisplayClusterConfigurationViewport_RemapData, bFlipV).ToSharedRef())
```

<a id="sym-804772"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::GenerateAnglesList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.cpp, строка 72 · function

```
void FDisplayClusterConfiguratorViewportRemapCustomization::GenerateAnglesList()
```

AST · строки 72–90

```
74 Вызывает AnglesList.Empty()
76 Объявляет — float AnglePropertyValue = 0;
77 Вызывает AnglePropertyHandle->GetValue(AnglePropertyValue)
79 Если (AngleInterval > 0)
81   Объявляет — float CurrentAngle = 0;
82   Цикл с условием — while (CurrentAngle < 360)
84     Объявляет — TSharedPtr<float> Angle = MakeShared<float>(CurrentAngle);
85     Вызывает AnglesList.Add(Angle)
87     Обновляет CurrentAngle операцией += с AngleInterval
```

<a id="sym-804773"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::SelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.cpp, строка 92 · function

```
void FDisplayClusterConfiguratorViewportRemapCustomization::SelectionChanged(TSharedPtr<float> InValue,ESelectInfo::Type SelectInfo)
```

AST · строки 92–98

```
94 Если (InValue.IsValid())
96   Вызывает AnglePropertyHandle->SetValue(*InValue)
```

<a id="sym-804774"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::GenerateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.cpp, строка 100 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewportRemapCustomization::GenerateWidget(TSharedPtr<float> InItem)
```

AST · строки 100–106

```
102 Объявляет — FString AngleString = FString::SanitizeFloat(*InItem);
103 Возвращает SNew(STextBlock) .Text(FText::FromString(*AngleString)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-804775"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::GetSelectedAngleText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.cpp, строка 108 · function

```
FText FDisplayClusterConfiguratorViewportRemapCustomization::GetSelectedAngleText() const
```

AST · строки 108–113

```
110 Объявляет — float CurrentAngle;
111 Вызывает AnglePropertyHandle->GetValue(CurrentAngle)
112 Возвращает FText::FromString(FString::SanitizeFloat(CurrentAngle))
```

<a id="sym-804776"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.h, строка 29 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorViewportRemapCustomization::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShared<FDisplayClusterConfiguratorViewportRemapCustomization>()
```

<a id="sym-804777"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.h, строка 36 · prototype

```
void FDisplayClusterConfiguratorViewportRemapCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804770)

Комментарий исходника

```
~ FDisplayClusterConfiguratorBaseTypeCustomization overrides begin
```

<a id="sym-804778"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.h, строка 37 · prototype

```
void FDisplayClusterConfiguratorViewportRemapCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804771)

<a id="sym-804779"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::GenerateAnglesList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.h, строка 42 · prototype

```
void FDisplayClusterConfiguratorViewportRemapCustomization::GenerateAnglesList()
```

[Разбор связанной реализации](symbols-0805.md#sym-804772)

Комментарий исходника

```
Generates the list of angles to display in the angle dropdown list, based on the angle interval metadata
```

<a id="sym-804780"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::SelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.h, строка 45 · prototype

```
void FDisplayClusterConfiguratorViewportRemapCustomization::SelectionChanged(TSharedPtr<float> InValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0805.md#sym-804773)

Комментарий исходника

```
Raised when an item within the dropdown menu is selected
```

<a id="sym-804781"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::GenerateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.h, строка 48 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewportRemapCustomization::GenerateWidget(TSharedPtr<float> InItem)
```

[Разбор связанной реализации](symbols-0805.md#sym-804774)

Комментарий исходника

```
Constructs the text widget to display in the dropdown menu for the specified item
```

<a id="sym-804782"></a>

## FDisplayClusterConfiguratorViewportRemapCustomization::GetSelectedAngleText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Cluster/DisplayClusterConfiguratorViewportRemapCustomization.h, строка 51 · prototype

```
FText FDisplayClusterConfiguratorViewportRemapCustomization::GetSelectedAngleText() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804775)

Комментарий исходника

```
Gets the display text for the currently selected item of the element in the array widget
```

<a id="sym-804783"></a>

## FDisplayClusterCameraComponentDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.cpp, строка 26 · function

```
void FDisplayClusterCameraComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 26–68

```
28 Вызывает Super::CustomizeDetails(InLayoutBuilder)
30 Записывает в DetailLayout значение &InLayoutBuilder
32 Если (!EditedObject.IsValid())
34   Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
35   Вызывает InLayoutBuilder.GetObjectsBeingCustomized(Objects)
37   Перебор — for (TWeakObjectPtr<UObject> Object : Objects)
39     Если (Object->IsA<UDisplayClusterCameraComponent>())
41       Записывает в EditedObject значение Cast<UDisplayClusterCameraComponent>(Object.Get())
46 Если (EditedObject.IsValid())
48   Записывает в NoneOption значение MakeShared<FString>("None")
50   Записывает в CameraHandle значение InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterCameraComponent, ICVFXCameraComponentName))
51   Вызывает check(CameraHandle->IsValidHandle())
53   Вызывает RebuildCameraOptions()
55   Если (IDetailPropertyRow* CameraPropertyRow = InLayoutBuilder.EditDefaultProperty(CameraHandle))
57     Операция — CameraPropertyRow->CustomWidget() .NameContent() [ CameraHandle->CreatePropertyNameWidget() ] .ValueContent() [ CreateCustomCameraWidget() ]
```

<a id="sym-804784"></a>

## FDisplayClusterCameraComponentDetailsCustomization::GetCameraComponentClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.cpp, строка 70 · function

```
UClass * FDisplayClusterCameraComponentDetailsCustomization::GetCameraComponentClass() const
```

Возвращает результат UDisplayClusterICVFXCameraComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает UDisplayClusterICVFXCameraComponent::StaticClass()
```

<a id="sym-804785"></a>

## FDisplayClusterCameraComponentDetailsCustomization::RebuildCameraOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.cpp, строка 75 · function

```
void FDisplayClusterCameraComponentDetailsCustomization::RebuildCameraOptions()
```

AST · строки 75–115

```
77 Вызывает CameraOptions.Reset()
80 Если (!EditedObject.IsValid())
83   Завершает вызов без значения
86 Объявляет — const UDisplayClusterCameraComponent* DestCameraComponent = EditedObject.Get();
87 Вызывает check(DestCameraComponent != nullptr)
89 Объявляет — const AActor* RootActor = GetRootActor();
90 Если (!IsValid(RootActor))
92   Завершает вызов без значения
95 Объявляет — TArray<UActorComponent*> ActorComponents;
96 Вызывает RootActor->GetComponents(GetCameraComponentClass(), ActorComponents)
97 Перебор — for (UActorComponent* ActorComponent : ActorComponents)
99   Объявляет — const FString ComponentName = ActorComponent->GetName();
100   Вызывает CameraOptions.Add(MakeShared<FString>(ComponentName))
104 Вызывает CameraOptions.Sort([](const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { // Default sort isn't compatible with TSharedPtr<FString>. return *A < *B; })
111 Если (!DestCameraComponent->ICVFXCameraComponentName.IsEmpty())
113   Вызывает CameraOptions.Add(NoneOption)
```

<a id="sym-804786"></a>

## FDisplayClusterCameraComponentDetailsCustomization::RebuildCameraOptions::__anon1526d6ab0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.cpp, строка 105 · function

```
FDisplayClusterCameraComponentDetailsCustomization::RebuildCameraOptions::__anon1526d6ab0102(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 105–108

```
104 Захват лямбды — []
107 Возвращает *A < *B
```

<a id="sym-804787"></a>

## FDisplayClusterCameraComponentDetailsCustomization::CreateCustomCameraWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.cpp, строка 117 · function

```
TSharedRef<SWidget> FDisplayClusterCameraComponentDetailsCustomization::CreateCustomCameraWidget()
```

AST · строки 117–157

```
119 Если (CameraComboBoxWidged.IsValid())
121   Возвращает CameraComboBoxWidged.ToSharedRef()
124 Записывает в CameraComboBoxWidged значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(VAlign_Fill) .FillWidth(1.f) [ SAssignNew(CameraComboBox, SDisplayClusterConfigurationSearchableComboBox) .OptionsSource(&CameraOptions) .OnGenerateWidget(this, &FDisplayClusterCameraComponentDetailsCustomization::MakeCameraOptionComboWidget) .OnSelectionChanged(this, &FDisplayClusterCameraComponentDetailsCustomization::OnCameraSelected) .ContentPadding(2) .MaxListHeight(200.0f) .Content() [ SNew(STextBlock) .Text(this, &FDisplayClusterCameraComponentDetailsCustomization::GetSelectedCameraText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] /* Add browse to component button */ + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(VAlign_Fill) .AutoWidth() [ PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP(this, &FDisplayClusterCameraComponentDetailsCustomization::OnSelectComponentButton) , TAttribute<FText>(this, &FDisplayClusterCameraComponentDetailsCustomization::GetSelectComponentButtonTooltipText) , /** IsEnabled */true , /** IsActor */true) ]
156 Возвращает CameraComboBoxWidged.ToSharedRef()
```

<a id="sym-804788"></a>

## FDisplayClusterCameraComponentDetailsCustomization::GetSelectComponentButtonTooltipText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.cpp, строка 160 · function

```
FText FDisplayClusterCameraComponentDetailsCustomization::GetSelectComponentButtonTooltipText() const
```

AST · строки 160–169

```
162 Объявляет — const FText CameraName = GetSelectedCameraText();
163 Если (!CameraName.ToString().Equals(*NoneOption.Get()))
165   Возвращает FText::Format(LOCTEXT("SelectCameraComponent", "Select '{0}' camera component in the Root Actor"), CameraName)
168 Возвращает FText::GetEmpty()
```

<a id="sym-804789"></a>

## FDisplayClusterCameraComponentDetailsCustomization::OnSelectComponentButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.cpp, строка 171 · function

```
void FDisplayClusterCameraComponentDetailsCustomization::OnSelectComponentButton() const
```

AST · строки 171–211

```
173 Если (!GEditor)
175   Завершает вызов без значения
178 Объявляет — const FText CameraName = GetSelectedCameraText();
179 Если (!CameraName.ToString().Equals(*NoneOption.Get()))
182   Объявляет — UActorComponent* RootActorComponent = nullptr;
184   Объявляет — const AActor* RootActor = GetRootActor();
185   Если (!IsValid(RootActor))
187     Завершает вызов без значения
190   Объявляет — TArray<UActorComponent*> ActorComponents;
191   Вызывает RootActor->GetComponents(GetCameraComponentClass(), ActorComponents)
192   Перебор — for (UActorComponent* ActorComponent : ActorComponents)
194     Объявляет — const FString ComponentName = ActorComponent->GetName();
195     Если (ComponentName == CameraName.ToString())
197       Записывает в RootActorComponent значение ActorComponent
198       Выходит из ближайшего цикла или switch — break;
202   Если (IsValid(RootActorComponent))
204     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClickingOnElements", "Clicking on Elements"));
206     Объявляет — constexpr bool bNotifySelectionChanged = true;
207     Вызывает GEditor->SelectNone(!bNotifySelectionChanged, /** DeselectBSP */true)
208     Вызывает GEditor->SelectComponent(RootActorComponent, /** IsSelected */true, bNotifySelectionChanged)
```

<a id="sym-804790"></a>

## FDisplayClusterCameraComponentDetailsCustomization::MakeCameraOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.cpp, строка 213 · function

```
TSharedRef<SWidget> FDisplayClusterCameraComponentDetailsCustomization::MakeCameraOptionComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 213–218

```
215 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-804791"></a>

## FDisplayClusterCameraComponentDetailsCustomization::OnCameraSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.cpp, строка 220 · function

```
void FDisplayClusterCameraComponentDetailsCustomization::OnCameraSelected(TSharedPtr<FString> InCamera,ESelectInfo::Type SelectInfo)
```

AST · строки 220–239

```
222 Если (InCamera.IsValid())
225   Если (InCamera->Equals(*NoneOption.Get()))
227     Вызывает CameraHandle->SetValue(TEXT(""))
229   Иначе
231     Вызывает CameraHandle->SetValue(*InCamera.Get())
235   Вызывает RebuildCameraOptions()
236   Вызывает CameraComboBox->ResetOptionsSource(&CameraOptions)
237   Вызывает CameraComboBox->SetIsOpen(false)
```

<a id="sym-804792"></a>

## FDisplayClusterCameraComponentDetailsCustomization::GetSelectedCameraText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.cpp, строка 241 · function

```
FText FDisplayClusterCameraComponentDetailsCustomization::GetSelectedCameraText() const
```

AST · строки 241–260

```
244 Если (!EditedObject.IsValid())
247   Возвращает FText::FromString(*NoneOption.Get())
250 Объявляет — const UDisplayClusterCameraComponent* DestCameraComponent = EditedObject.Get();
251 Вызывает check(DestCameraComponent != nullptr)
253 Объявляет — FString SelectedOption = DestCameraComponent->ICVFXCameraComponentName;
254 Если (SelectedOption.IsEmpty())
256   Записывает в SelectedOption значение *NoneOption.Get()
259 Возвращает FText::FromString(SelectedOption)
```

<a id="sym-804793"></a>

## FDisplayClusterCameraComponentDetailsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.h, строка 19 · function

```
TSharedRef<IDetailCustomization> FDisplayClusterCameraComponentDetailsCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FDisplayClusterCameraComponentDetailsCustomization>()
```

<a id="sym-804794"></a>

## FDisplayClusterCameraComponentDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.h, строка 26 · prototype

```
void FDisplayClusterCameraComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804783)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-804795"></a>

## FDisplayClusterCameraComponentDetailsCustomization::RebuildCameraOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.h, строка 31 · prototype

```
void FDisplayClusterCameraComponentDetailsCustomization::RebuildCameraOptions()
```

[Разбор связанной реализации](symbols-0805.md#sym-804785)

Комментарий исходника

```
Rebuilds the list of cameras to show in the dropdown menu of the Camera property widget
```

<a id="sym-804796"></a>

## FDisplayClusterCameraComponentDetailsCustomization::CreateCustomCameraWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.h, строка 34 · prototype

```
TSharedRef<SWidget> FDisplayClusterCameraComponentDetailsCustomization::CreateCustomCameraWidget()
```

[Разбор связанной реализации](symbols-0805.md#sym-804787)

Комментарий исходника

```
Creates a combo box widget to replace the default textbox of the Camera property of the UDisplayClusterCameraComponent
```

<a id="sym-804797"></a>

## FDisplayClusterCameraComponentDetailsCustomization::MakeCameraOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.h, строка 40 · prototype

```
TSharedRef<SWidget> FDisplayClusterCameraComponentDetailsCustomization::MakeCameraOptionComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0805.md#sym-804790)

Комментарий исходника

```
Creates a text block widget to use to display the specified item in the camera dropdown menu
@param InItem - The string item to make the text block for
```

<a id="sym-804798"></a>

## FDisplayClusterCameraComponentDetailsCustomization::OnCameraSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.h, строка 47 · prototype

```
void FDisplayClusterCameraComponentDetailsCustomization::OnCameraSelected(TSharedPtr<FString> InCamera,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0805.md#sym-804791)

Комментарий исходника

```
Raised when a camera is selected from the camera dropdown menu
@param InCamera - The camera item that was selected
@param SelectionInfo - Flag to indicate through what interface the selection was made
```

<a id="sym-804799"></a>

## FDisplayClusterCameraComponentDetailsCustomization::GetSelectedCameraText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.h, строка 50 · prototype

```
FText FDisplayClusterCameraComponentDetailsCustomization::GetSelectedCameraText() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804792)

Комментарий исходника

```
Gets the text to display for the currently selected camera
```

<a id="sym-804800"></a>

## FDisplayClusterCameraComponentDetailsCustomization::OnSelectComponentButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.h, строка 53 · prototype

```
void FDisplayClusterCameraComponentDetailsCustomization::OnSelectComponentButton() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804789)

Комментарий исходника

```
When select component button is pressed.
```

<a id="sym-804801"></a>

## FDisplayClusterCameraComponentDetailsCustomization::GetSelectComponentButtonTooltipText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.h, строка 56 · prototype

```
FText FDisplayClusterCameraComponentDetailsCustomization::GetSelectComponentButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804788)

Комментарий исходника

```
Return select component button tooltip text.
```

<a id="sym-804802"></a>

## FDisplayClusterCameraComponentDetailsCustomization::GetCameraComponentClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterCameraComponentDetailsCustomization.h, строка 59 · prototype

```
UClass * FDisplayClusterCameraComponentDetailsCustomization::GetCameraComponentClass() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804784)

Комментарий исходника

```
Return camera component class.
```

<a id="sym-804803"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.cpp, строка 26 · function

```
void FDisplayClusterConfiguratorScreenDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 26–98

```
29 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = InLayoutBuilder.GetSelectedObjects();
30 Если (SelectedObjects.Num())
32   Записывает в ScreenComponentPtr значение Cast<UDisplayClusterScreenComponent>(SelectedObjects[0])
34 Вызывает check(ScreenComponentPtr != nullptr)
36 Если (!ScreenComponentPtr->IsTemplate())
39   Завершает вызов без значения
42 Перебор — for (const FDisplayClusterConfiguratorAspectRatioPresetSize& PresetItem : FDisplayClusterConfiguratorAspectRatioPresetSize::CommonPresets)
44   Объявляет — TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize> PresetItemPtr = MakeShared<FDisplayClusterConfiguratorAspectRatioPresetSize>(PresetItem);
45   Вызывает PresetItems.Add(PresetItemPtr)
48 Вызывает check(FDisplayClusterConfiguratorAspectRatioPresetSize::DefaultPreset >= 0 && FDisplayClusterConfiguratorAspectRatioPresetSize::DefaultPreset < PresetItems.Num())
49 Объявляет — const TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize> InitiallySelectedPresetItem = PresetItems[FDisplayClusterConfiguratorAspectRatioPresetSize::DefaultPreset];
51 Вызывает GetAspectRatioAndSetDefaultValueForPreset(*InitiallySelectedPresetItem.Get())
53 Объявляет — const FText RowName = LOCTEXT("DisplayClusterConfiguratorResolution", "Aspect Ratio Preset");
55 Записывает в SizeHandlePtr значение InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterScreenComponent, Size))
56 Вызывает SizeHandlePtr->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FDisplayClusterConfiguratorScreenDetailsCustomization::OnSizePropertyChanged))
57 Вызывает SizeHandlePtr->SetOnPropertyResetToDefault(FSimpleDelegate::CreateRaw(this, &FDisplayClusterConfiguratorScreenDetailsCustomization::OnSizePropertyChanged))
60 Вызывает OnSizePropertyChanged()
62 Объявляет — IDetailCategoryBuilder& ScreenSizeCategory = InLayoutBuilder.EditCategory(TEXT("Screen Size"));
64 Операция — ScreenSizeCategory.AddCustomRow(RowName) .NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RowName) ] .ValueWidget [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) [ SAssignNew(PresetsComboBox, SComboBox<TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize>>) .OptionsSource(&PresetItems) .InitiallySelectedItem(InitiallySelectedPresetItem) .OnSelectionChanged(this, &FDisplayClusterConfiguratorScreenDetailsCustomization::OnSelectedPresetChanged) .OnGenerateWidget_Lambda([this](TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize> Item) { return SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetPresetDisplayText(Item)); }) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FDisplayClusterConfiguratorScreenDetailsCustomization::GetPresetsComboBoxSelectedText) ] ] ]
97 Вызывает ScreenSizeCategory.AddProperty(SizeHandlePtr)
```

<a id="sym-804804"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::CustomizeDetails::__anon47b848150102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.cpp, строка 83 · function

```
FDisplayClusterConfiguratorScreenDetailsCustomization::CustomizeDetails::__anon47b848150102(TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize> Item)
```

Лямбда AST · строки 83–87

```
82 Захват лямбды — [this]
84 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetPresetDisplayText(Item))
```

<a id="sym-804805"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::GetPresetsComboBoxSelectedText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.cpp, строка 100 · function

```
FText FDisplayClusterConfiguratorScreenDetailsCustomization::GetPresetsComboBoxSelectedText() const
```

AST · строки 100–103

```
102 Возвращает GetSelectedPresetDisplayText(PresetsComboBox->GetSelectedItem())
```

<a id="sym-804806"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::GetPresetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.cpp, строка 105 · function

```
FText FDisplayClusterConfiguratorScreenDetailsCustomization::GetPresetDisplayText(const TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize> & Preset) const
```

AST · строки 105–115

```
107 Объявляет — FText DisplayText = FText::GetEmpty();
109 Если (Preset.IsValid())
111   Записывает в DisplayText значение FText::Format(LOCTEXT("PresetDisplayText", "{0}"), Preset->DisplayName)
114 Возвращает DisplayText
```

<a id="sym-804807"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::GetSelectedPresetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.cpp, строка 117 · function

```
FText FDisplayClusterConfiguratorScreenDetailsCustomization::GetSelectedPresetDisplayText(const TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize> & Preset) const
```

AST · строки 117–131

```
119 Объявляет — FText DisplayText = FText::GetEmpty();
121 Если (bIsCustomAspectRatio)
123   Записывает в DisplayText значение LOCTEXT("PresetDisplayCustomText", "Custom")
125 Иначе
125   Если (Preset.IsValid())
127     Записывает в DisplayText значение FText::Format(LOCTEXT("PresetDisplayText", "{0}"), Preset->DisplayName)
130 Возвращает DisplayText
```

<a id="sym-804808"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::OnSelectedPresetChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.cpp, строка 133 · function

```
void FDisplayClusterConfiguratorScreenDetailsCustomization::OnSelectedPresetChanged(TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize> SelectedPreset,ESelectInfo::Type SelectionType)
```

AST · строки 133–150

```
135 Если (SelectionType != ESelectInfo::Type::Direct && SelectedPreset.IsValid() && SizeHandlePtr.IsValid())
137   Объявляет — FVector2D NewValue;
138   Вызывает GetAspectRatioAndSetDefaultValueForPreset(*SelectedPreset.Get(), &NewValue)
142   Объявляет — FVector2D OldSize;
143   Вызывает SizeHandlePtr->GetValue(OldSize)
144   Записывает в NewValue.X значение OldSize.X
145   Записывает в NewValue.Y значение (double)NewValue.X / SelectedPreset->GetAspectRatio()
148   Вызывает SizeHandlePtr->SetValue(NewValue)
```

<a id="sym-804809"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::GetAspectRatioAndSetDefaultValueForPreset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.cpp, строка 152 · function

```
void FDisplayClusterConfiguratorScreenDetailsCustomization::GetAspectRatioAndSetDefaultValueForPreset(const FDisplayClusterConfiguratorAspectRatioPresetSize & Preset,FVector2D * OutAspectRatio)
```

AST · строки 152–167

```
154 Если (UDisplayClusterScreenComponent* Archetype = Cast<UDisplayClusterScreenComponent>(ScreenComponentPtr->GetArchetype()))
157   Если (Archetype->GetScreenSize() != Preset.Size)
159     Вызывает Archetype->SetScreenSize(Preset.Size)
163 Если (OutAspectRatio)
165   Записывает в *OutAspectRatio значение Preset.Size
```

<a id="sym-804810"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::OnSizePropertyChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.cpp, строка 169 · function

```
void FDisplayClusterConfiguratorScreenDetailsCustomization::OnSizePropertyChanged()
```

AST · строки 169–191

```
171 Если (SizeHandlePtr.IsValid())
173   Объявляет — FVector2D SizeValue;
174   Вызывает SizeHandlePtr->GetValue(SizeValue)
176   Объявляет — const double AspectRatio = (double)SizeValue.X / (double)SizeValue.Y;
178   Объявляет — const FDisplayClusterConfiguratorAspectRatioPresetSize* FoundPreset = nullptr;
179   Перебор — for (const FDisplayClusterConfiguratorAspectRatioPresetSize& Preset : FDisplayClusterConfiguratorAspectRatioPresetSize::CommonPresets)
181     Объявляет — const double PresetAspectRatio = Preset.GetAspectRatio();
182     Если (FMath::IsNearlyEqual(AspectRatio, PresetAspectRatio, 0.001))
184       Записывает в FoundPreset значение &Preset
185       Выходит из ближайшего цикла или switch — break;
189   Записывает в bIsCustomAspectRatio значение FoundPreset == nullptr
```

<a id="sym-804811"></a>

## FDisplayClusterConfiguratorAspectRatioPresetSize::FDisplayClusterConfiguratorAspectRatioPresetSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 19 · function

```
FDisplayClusterConfiguratorAspectRatioPresetSize::FDisplayClusterConfiguratorAspectRatioPresetSize()
```

AST · строки 19–22

```
19 Инициализирует — : DisplayName(FText::GetEmpty()), Size(FVector2D::ZeroVector)
22 Пустое тело функции.
```

<a id="sym-804812"></a>

## FDisplayClusterConfiguratorAspectRatioPresetSize::FDisplayClusterConfiguratorAspectRatioPresetSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 24 · function

```
FDisplayClusterConfiguratorAspectRatioPresetSize::FDisplayClusterConfiguratorAspectRatioPresetSize(FText InDisplayName,FVector2D InSize)
```

AST · строки 24–27

```
24 Инициализирует — : DisplayName(InDisplayName), Size(InSize)
27 Пустое тело функции.
```

<a id="sym-804813"></a>

## FDisplayClusterConfiguratorAspectRatioPresetSize::operator ==

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 29 · function

```
bool FDisplayClusterConfiguratorAspectRatioPresetSize::operator ==(const FDisplayClusterConfiguratorAspectRatioPresetSize & Other) const
```

AST · строки 29–32

```
31 Возвращает (DisplayName.EqualTo(Other.DisplayName)) && (Size == Other.Size)
```

<a id="sym-804814"></a>

## FDisplayClusterConfiguratorAspectRatioPresetSize::GetAspectRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 35 · function

```
double FDisplayClusterConfiguratorAspectRatioPresetSize::GetAspectRatio() const
```

AST · строки 35–35

```
35 Возвращает (double)Size.X / (double)Size.Y
```

<a id="sym-804815"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 55 · function

```
TSharedRef<IDetailCustomization> FDisplayClusterConfiguratorScreenDetailsCustomization::MakeInstance()
```

AST · строки 55–58

```
57 Возвращает MakeShared<FDisplayClusterConfiguratorScreenDetailsCustomization>()
```

<a id="sym-804816"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 62 · prototype

```
void FDisplayClusterConfiguratorScreenDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804803)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-804817"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::GetPresetsComboBoxSelectedText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 67 · prototype

```
FText FDisplayClusterConfiguratorScreenDetailsCustomization::GetPresetsComboBoxSelectedText() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804805)

Комментарий исходника

```
Gets the text to display for the currently selected size preset of the screen
```

<a id="sym-804818"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::GetPresetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 73 · prototype

```
FText FDisplayClusterConfiguratorScreenDetailsCustomization::GetPresetDisplayText(const TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize> & Preset) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804806)

Комментарий исходника

```
Gets the display text of the specified size preset
@param Preset - The preset to get the display text for
```

<a id="sym-804819"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::GetSelectedPresetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 79 · prototype

```
FText FDisplayClusterConfiguratorScreenDetailsCustomization::GetSelectedPresetDisplayText(const TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize> & Preset) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804807)

Комментарий исходника

```
Gets the text to display for the specified preset when it is the currently selected preset
@param Preset - The preset to get the display text for when it is the selected preset
```

<a id="sym-804820"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::OnSelectedPresetChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 86 · prototype

```
void FDisplayClusterConfiguratorScreenDetailsCustomization::OnSelectedPresetChanged(TSharedPtr<FDisplayClusterConfiguratorAspectRatioPresetSize> SelectedPreset,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0805.md#sym-804808)

Комментарий исходника

```
Raised when the specified preset is selected from the dropdown menu
@param SelectedPreset - The preset that was selected
@param SelectionInfo - Flag to indicate through what interface the selection was made
```

<a id="sym-804821"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::GetAspectRatioAndSetDefaultValueForPreset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 93 · prototype

```
void FDisplayClusterConfiguratorScreenDetailsCustomization::GetAspectRatioAndSetDefaultValueForPreset(const FDisplayClusterConfiguratorAspectRatioPresetSize & Preset,FVector2D * OutAspectRatio=nullptr)
```

[Разбор связанной реализации](symbols-0805.md#sym-804809)

Комментарий исходника

```
Sets the value to default to on the selected object's archetype, and returns the default value's aspect ratio in the form of width and height.
@param Preset - The preset to make the default value on the selected object's archetype
@param OutAspectRatio - The aspect ratio, in the form of width and height, of the preset
```

<a id="sym-804822"></a>

## FDisplayClusterConfiguratorScreenDetailsCustomization::OnSizePropertyChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterConfiguratorScreenComponentDetailsCustomization.h, строка 98 · prototype

```
void FDisplayClusterConfiguratorScreenDetailsCustomization::OnSizePropertyChanged()
```

[Разбор связанной реализации](symbols-0805.md#sym-804810)

Комментарий исходника

```
Raised when the Size property of the selected screen component is changed
```

<a id="sym-804823"></a>

## DisplayClusterICVFXCameraComponentDetailsCustomizationUtils::SortCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterICVFXCameraComponentDetailsCustomization.cpp, строка 24 · function

```
void DisplayClusterICVFXCameraComponentDetailsCustomizationUtils::SortCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategoryMap)
```

AST · строки 24–56

```
26 Объявляет — static const TArray<FName> CategoryOrder = { TEXT("Variable"), TEXT("TransformCommon"), DisplayClusterConfigurationStrings::categories::InnerFrustumCategory, DisplayClusterConfigurationStrings::categories::ICVFXCameraCategory, DisplayClusterConfigurationStrings::categories::CameraColorGradingCategory, DisplayClusterConfigurationStrings::categories::OCIOCategory, DisplayClusterConfigurationStrings::categories::MediaCategory, DisplayClusterConfigurationStrings::categories::ChromaKeyCategory, DisplayClusterConfigurationStrings::categories::OverrideCategory, DisplayClusterConfigurationStrings::categories::ConfigurationCategory };
40 Перебор — for (const TPair<FName, IDetailCategoryBuilder*>& Pair : AllCategoryMap)
42   Объявляет — int32 CurrentSortOrder = Pair.Value->GetSortOrder();
44   Объявляет — int32 DesiredSortOrder = 0;
45   Если (CategoryOrder.Find(Pair.Key, DesiredSortOrder))
47     Записывает в CurrentSortOrder значение DesiredSortOrder
49   Иначе
51     Обновляет CurrentSortOrder операцией += с CategoryOrder.Num()
54   Вызывает Pair.Value->SetSortOrder(CurrentSortOrder)
```

<a id="sym-804824"></a>

## FDisplayClusterICVFXCameraComponentDetailsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterICVFXCameraComponentDetailsCustomization.cpp, строка 59 · function

```
TSharedRef<IDetailCustomization> FDisplayClusterICVFXCameraComponentDetailsCustomization::MakeInstance()
```

AST · строки 59–62

```
61 Возвращает MakeShared<FDisplayClusterICVFXCameraComponentDetailsCustomization>()
```

<a id="sym-804825"></a>

## FDisplayClusterICVFXCameraComponentDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterICVFXCameraComponentDetailsCustomization.cpp, строка 64 · function

```
void FDisplayClusterICVFXCameraComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 64–157

```
66 Записывает в DetailLayout значение &InLayoutBuilder
68 Если (!EditedObject.IsValid())
70   Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
71   Вызывает InLayoutBuilder.GetObjectsBeingCustomized(Objects)
73   Перебор — for (TWeakObjectPtr<UObject> Object : Objects)
75     Если (Object->IsA<UDisplayClusterICVFXCameraComponent>())
77       Записывает в EditedObject значение Cast<UDisplayClusterICVFXCameraComponent>(Object.Get())
83 Если (EditedObject.IsValid() && EditedObject->CameraSettings.ExternalCameraActor.IsValid())
85   Вызывает InLayoutBuilder.HideCategory(TEXT("TransformCommon"))
86   Вызывает InLayoutBuilder.HideCategory(TEXT("Current Camera Settings"))
87   Вызывает InLayoutBuilder.HideCategory(TEXT("CameraOptions"))
88   Вызывает InLayoutBuilder.HideCategory(TEXT("Camera"))
89   Вызывает InLayoutBuilder.HideCategory(TEXT("PostProcess"))
90   Вызывает InLayoutBuilder.HideCategory(TEXT("Lens"))
91   Вызывает InLayoutBuilder.HideCategory(TEXT("LOD"))
92   Вызывает InLayoutBuilder.HideCategory(TEXT("ColorGrading"))
93   Вызывает InLayoutBuilder.HideCategory(TEXT("RenderingFeatures"))
94   Вызывает InLayoutBuilder.HideCategory(TEXT("Color Grading"))
95   Вызывает InLayoutBuilder.HideCategory(TEXT("Rendering Features"))
99 Вызывает InLayoutBuilder.HideCategory(TEXT("Sockets"))
102 Объявляет — IDetailCategoryBuilder& ColorGradingCategory = InLayoutBuilder.EditCategory(DisplayClusterConfigurationStrings::categories::CameraColorGradingCategory, LOCTEXT("ICVFXColorGradingCategoryLabel", "Color Grading"));
105 Операция — ColorGradingCategory.AddCustomRow(NSLOCTEXT("ColorCorrectWindowDetails", "OpenColorGrading", "Open Color Grading")) .RowTag("OpenColorGrading") [ ColorGradingEditorUtil::MakeColorGradingLaunchButton() ]
111 Объявляет — IDetailCategoryBuilder& CameraCategory = InLayoutBuilder.EditCategory(DisplayClusterConfigurationStrings::categories::ICVFXCameraCategory, LOCTEXT("ICVFXCameraCategoryLabel", "Camera"));
114 Вызывает CameraCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, ExternalCameraActorRef))
116 Если (EditedObject.IsValid() && EditedObject->CameraSettings.ExternalCameraActor.IsValid())
118   Объявляет — TArray<UObject*> ExternalCameraComponents = { EditedObject->CameraSettings.ExternalCameraActor.Get()->GetCineCameraComponent() };
119   Вызывает CameraCategory.AddExternalObjectProperty(ExternalCameraComponents, GET_MEMBER_NAME_CHECKED(UCineCameraComponent, FocusSettings))
120   Вызывает CameraCategory.AddExternalObjectProperty(ExternalCameraComponents, GET_MEMBER_NAME_CHECKED(UCineCameraComponent, CurrentFocalLength))
121   Вызывает CameraCategory.AddExternalObjectProperty(ExternalCameraComponents, GET_MEMBER_NAME_CHECKED(UCineCameraComponent, CurrentAperture))
123 Иначе
125   Вызывает CameraCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, FocusSettings), UCineCameraComponent::StaticClass())
126   Вызывает CameraCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CurrentFocalLength), UCineCameraComponent::StaticClass())
127   Вызывает CameraCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CurrentAperture), UCineCameraComponent::StaticClass())
130 Если (EditedObject.IsValid())
132   Объявляет — const FName UpscaleMethodName = EditedObject->CameraSettings.UpscalerSettings.MethodName;
133   Объявляет — bool bIsCustomUpscaleMethod = UpscaleMethodName != NAME_None;
135   Если (const UEnum* EnumClass = StaticEnum<EDisplayClusterConfigurationUpscalingMethod>())
137     Цикл — for (int32 EnumElementIndex = 0; EnumElementIndex < EnumClass->NumEnums(); ++EnumElementIndex)
139       Если (EnumClass->GetNameStringByIndex(EnumElementIndex) == UpscaleMethodName && !EnumClass->HasMetaData(TEXT("Hidden"), EnumElementIndex))
141         Записывает в bIsCustomUpscaleMethod значение false
146   Если (bIsCustomUpscaleMethod)
149     Вызывает InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, BufferRatioRef))->MarkHiddenByCustomization()
153 Вызывает InLayoutBuilder.SortCategories(DisplayClusterICVFXCameraComponentDetailsCustomizationUtils::SortCategories)
156 Вызывает InLayoutBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings))
```

<a id="sym-804826"></a>

## FDisplayClusterICVFXCameraComponentDetailsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterICVFXCameraComponentDetailsCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FDisplayClusterICVFXCameraComponentDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0805.md#sym-804824)

<a id="sym-804827"></a>

## FDisplayClusterICVFXCameraComponentDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Components/DisplayClusterICVFXCameraComponentDetailsCustomization.h, строка 21 · prototype

```
void FDisplayClusterICVFXCameraComponentDetailsCustomization::CustomizeDetails(class IDetailLayoutBuilder & InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804825)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-804828"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.cpp, строка 18 · function

```
void FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 18–78

```
20 Объявляет — UObject* ObjectBeingEdited = nullptr;
23 Объявляет — const TArray<TWeakObjectPtr<UObject>>& ObjectsBeingEdited = InLayoutBuilder.GetSelectedObjects();
24 Вызывает check(ObjectsBeingEdited.Num() > 0)
25 Записывает в ObjectBeingEdited значение ObjectsBeingEdited[0].Get()
27 Цикл — for (UObject* Owner = ObjectBeingEdited; Owner; Owner = Owner->GetOuter())
29   Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(Owner))
31     Записывает в RootActorPtr значение RootActor
32     Выходит из ближайшего цикла или switch — break;
37 Если (!RootActorPtr.IsValid() || (ObjectBeingEdited && ObjectBeingEdited->IsTemplate(RF_ClassDefaultObject)))
39   Если (FDisplayClusterConfiguratorBlueprintEditor* BPEditor = FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(ObjectBeingEdited))
41     Записывает в ToolkitPtr значение StaticCastSharedRef<FDisplayClusterConfiguratorBlueprintEditor>(BPEditor->AsShared())
45 Если (!(RootActorPtr.IsValid() || ToolkitPtr.IsValid()))
48   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Details panel root actor and toolkit invalid.")
49   Завершает вызов без значения
54 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
55 Вызывает InLayoutBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
56 Вызывает check(ObjectsBeingCustomized.Num() > 0)
58 Объявляет — UObject* ObjectBeingCustomized = ObjectsBeingCustomized[0].Get();
60 Если (ObjectBeingCustomized)
62   Объявляет — UClass* ObjectClass = ObjectBeingCustomized->GetClass();
64   Цикл — for (TFieldIterator<FProperty> It(ObjectClass); It; ++It)
66     Если (FProperty* Property = *It)
68       Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = InLayoutBuilder.GetProperty(Property->GetFName());
70       Если (PropertyHandle->IsValidHandle())
72         Вызывает ProcessPropertyMetaData(PropertyHandle, InLayoutBuilder)
```

<a id="sym-804829"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.cpp, строка 80 · function

```
void FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InLayoutBuilder)
```

AST · строки 80–84

```
82 Записывает в DetailLayoutBuilder значение InLayoutBuilder
83 Вызывает CustomizeDetails(*InLayoutBuilder)
```

<a id="sym-804830"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::ProcessPropertyMetaData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.cpp, строка 86 · function

```
void FDisplayClusterConfiguratorBaseDetailCustomization::ProcessPropertyMetaData(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 86–95

```
88 Объявляет — bool bShouldHideProperty = InPropertyHandle->HasMetaData(HidePropertyMetaDataKey) || (InPropertyHandle->HasMetaData(HidePropertyInstanceOnlyMetaDataKey) && !InLayoutBuilder.HasClassDefaultObject());
91 Если (bShouldHideProperty)
93   Вызывает InLayoutBuilder.HideProperty(InPropertyHandle)
```

<a id="sym-804831"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::GetLayoutBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.cpp, строка 97 · function

```
IDetailLayoutBuilder * FDisplayClusterConfiguratorBaseDetailCustomization::GetLayoutBuilder() const
```

AST · строки 97–106

```
99 Объявляет — IDetailLayoutBuilder* LayoutBuilderPtr = nullptr;
100 Если (DetailLayoutBuilder.IsValid())
102   Записывает в LayoutBuilderPtr значение DetailLayoutBuilder.Pin().Get()
105 Возвращает LayoutBuilderPtr
```

<a id="sym-804832"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::GetBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.cpp, строка 108 · function

```
FDisplayClusterConfiguratorBlueprintEditor * FDisplayClusterConfiguratorBaseDetailCustomization::GetBlueprintEditor() const
```

AST · строки 108–117

```
110 Объявляет — FDisplayClusterConfiguratorBlueprintEditor* BlueprintEditorPtr = nullptr;
111 Если (ToolkitPtr.IsValid())
113   Записывает в BlueprintEditorPtr значение ToolkitPtr.Pin().Get()
116 Возвращает BlueprintEditorPtr
```

<a id="sym-804833"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.cpp, строка 119 · function

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorBaseDetailCustomization::GetRootActor() const
```

AST · строки 119–133

```
121 Объявляет — ADisplayClusterRootActor* RootActor = nullptr;
123 Если (ToolkitPtr.IsValid())
125   Записывает в RootActor значение Cast<ADisplayClusterRootActor>(ToolkitPtr.Pin()->GetPreviewActor())
127 Иначе
129   Записывает в RootActor значение RootActorPtr.Get()
132 Возвращает RootActor
```

<a id="sym-804834"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::GetConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.cpp, строка 135 · function

```
UDisplayClusterConfigurationData * FDisplayClusterConfiguratorBaseDetailCustomization::GetConfigData() const
```

AST · строки 135–149

```
137 Объявляет — UDisplayClusterConfigurationData* ConfigData = nullptr;
139 Если (ToolkitPtr.IsValid())
141   Записывает в ConfigData значение ToolkitPtr.Pin()->GetConfig()
143 Иначе
143   Если (RootActorPtr.IsValid())
145     Записывает в ConfigData значение RootActorPtr->GetConfigData()
148 Возвращает ConfigData
```

<a id="sym-804835"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.h, строка 32 · function

```
TSharedRef<IDetailCustomization> FDisplayClusterConfiguratorBaseDetailCustomization::MakeInstance()
```

AST · строки 32–35

```
34 Возвращает MakeShared<FDisplayClusterConfiguratorBaseDetailCustomization>()
```

<a id="sym-804836"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.h, строка 38 · prototype

```
void FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804828)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-804837"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.h, строка 39 · prototype

```
void FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804829)

<a id="sym-804838"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::ProcessPropertyMetaData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.h, строка 50 · prototype

```
void FDisplayClusterConfiguratorBaseDetailCustomization::ProcessPropertyMetaData(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailLayoutBuilder & InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804830)

Комментарий исходника

```
Processes any custom metadata specifiers for the specified property. Called on each child property of the object
this details customization is applied to. Override to add additional processing for the object's child properties.

@param InPropertyHandle - The property handle to process metadata specifiers on.
@param InLayoutBuilder - The detail customization's layout builder.
```

<a id="sym-804839"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::GetLayoutBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.h, строка 53 · prototype

```
IDetailLayoutBuilder * FDisplayClusterConfiguratorBaseDetailCustomization::GetLayoutBuilder() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804831)

Комментарий исходника

```
Gets a pointer to the details layout builder used by this customization
```

<a id="sym-804840"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::GetBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.h, строка 56 · prototype

```
FDisplayClusterConfiguratorBlueprintEditor * FDisplayClusterConfiguratorBaseDetailCustomization::GetBlueprintEditor() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804832)

Комментарий исходника

```
Gets a pointer to the blueprint editor
```

<a id="sym-804841"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.h, строка 59 · prototype

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorBaseDetailCustomization::GetRootActor() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804833)

Комментарий исходника

```
Gets a pointer to the display cluster root actor being edited by the details panel
```

<a id="sym-804842"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::GetConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.h, строка 62 · prototype

```
UDisplayClusterConfigurationData * FDisplayClusterConfiguratorBaseDetailCustomization::GetConfigData() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804834)

Комментарий исходника

```
Gets a pointer to the display cluster configuration data of the root actor being edited by the details panel
```

<a id="sym-804843"></a>

## FDisplayClusterConfiguratorBaseDetailCustomization::IsRunningForBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseDetailCustomization.h, строка 65 · function

```
bool FDisplayClusterConfiguratorBaseDetailCustomization::IsRunningForBlueprintEditor() const
```

Возвращает результат ToolkitPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает ToolkitPtr.IsValid()
```

<a id="sym-804844"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 21 · function

```
void FDisplayClusterConfiguratorBaseTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 21–44

```
23 Вызывает check(InPropertyHandle->IsValidHandle())
25 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
26 Если (PropertyUtilities == nullptr)
29   Завершает вызов без значения
31 Записывает в EditingObjects значение PropertyUtilities.Pin()->GetSelectedObjects()
33 Если (EditingObjects.Num())
35   Записывает в EditingObject значение EditingObjects[0]
38 Вызывает Initialize(InPropertyHandle, CustomizationUtils)
40 Если (ShouldShowHeader(InPropertyHandle))
42   Вызывает SetHeader(InPropertyHandle, InHeaderRow, CustomizationUtils)
```

<a id="sym-804845"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 46 · function

```
void FDisplayClusterConfiguratorBaseTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 46–52

```
48 Если (ShouldShowChildren(InPropertyHandle))
50   Вызывает SetChildren(InPropertyHandle, InChildBuilder, CustomizationUtils)
```

<a id="sym-804846"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::GetChildHandleChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 54 · function

```
TSharedPtr<IPropertyHandle> FDisplayClusterConfiguratorBaseTypeCustomization::GetChildHandleChecked(const TSharedRef<IPropertyHandle> & InPropertyHandle,const FName & ChildPropertyName) const
```

AST · строки 54–61

```
56 Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildPropertyName);
57 Вызывает check(ChildHandle.IsValid())
58 Вызывает check(ChildHandle->IsValidHandle())
60 Возвращает ChildHandle
```

<a id="sym-804847"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 63 · function

```
void FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Передаёт управление FillSubstitutionMap с аргументами InPropertyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает FillSubstitutionMap(InPropertyHandle)
```

<a id="sym-804848"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 68 · function

```
void FDisplayClusterConfiguratorBaseTypeCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 68–78

```
70 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-804849"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 80 · function

```
void FDisplayClusterConfiguratorBaseTypeCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Передаёт управление AddAllChildren с аргументами InPropertyHandle, InChildBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает AddAllChildren(InPropertyHandle, InChildBuilder)
```

<a id="sym-804850"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::AddAllChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 85 · function

```
void FDisplayClusterConfiguratorBaseTypeCustomization::AddAllChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 85–100

```
87 Объявляет — uint32 NumChildren = 0;
88 Вызывает InPropertyHandle->GetNumChildren(NumChildren)
89 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
91   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildIndex);
92   Если (ChildHandle && ChildHandle->IsValidHandle() && !ChildHandle->IsCustomized())
94     Объявляет — FText ChildTooltip = ApplySubstitutions(ChildHandle->GetToolTipText());
95     Вызывает ChildHandle->SetToolTipText(ChildTooltip)
97     Вызывает InChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-804851"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::FillSubstitutionMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 102 · function

```
void FDisplayClusterConfiguratorBaseTypeCustomization::FillSubstitutionMap(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 102–118

```
104 Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle->GetProperty()))
106   Если (StructProperty->Struct->HasMetaData(DefaultSubstitutionsMetadataKey))
108     Объявляет — const FString DefaultSubstitutions = StructProperty->Struct->GetMetaDataText(DefaultSubstitutionsMetadataKey).ToString();
109     Вызывает ParseSubstitutions(SubstitutionsMap, DefaultSubstitutions)
113 Если (InPropertyHandle->HasMetaData(SubstitutionsMetadataKey))
115   Объявляет — const FString Substitutions = InPropertyHandle->GetProperty()->GetMetaDataText(SubstitutionsMetadataKey).ToString();
116   Вызывает ParseSubstitutions(SubstitutionsMap, Substitutions)
```

<a id="sym-804852"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::ParseSubstitutions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 120 · function

```
void FDisplayClusterConfiguratorBaseTypeCustomization::ParseSubstitutions(FFormatNamedArguments & OutSubstitutionsMap,const FString & InSubstitutionsStr) const
```

AST · строки 120–142

```
122 Объявляет — TArray<FString> Substitutions;
123 Вызывает InSubstitutionsStr.ParseIntoArray(Substitutions, TEXT(","))
125 Перебор — for (const FString& Substitution : Substitutions)
127   Если (Substitution.Contains(TEXT("=")))
129     Объявляет — FString Key;
130     Объявляет — FString Value;
131     Вызывает Substitution.Split(TEXT("="), &Key, &Value)
132     Если (!OutSubstitutionsMap.Contains(Key.TrimStartAndEnd()))
134       Вызывает OutSubstitutionsMap.Add(Key.TrimStartAndEnd(), FText::FromString(Value.TrimStartAndEnd()))
136     Иначе
138       Записывает в OutSubstitutionsMap[Key.TrimStartAndEnd()] значение FText::FromString(Value.TrimStartAndEnd())
```

<a id="sym-804853"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::ApplySubstitutions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 144 · function

```
FText FDisplayClusterConfiguratorBaseTypeCustomization::ApplySubstitutions(const FText & InText) const
```

Возвращает результат FText::Format с аргументами InText, SubstitutionsMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает FText::Format(InText, SubstitutionsMap)
```

<a id="sym-804854"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::ShouldShowHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 149 · function

```
bool FDisplayClusterConfiguratorBaseTypeCustomization::ShouldShowHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

AST · строки 149–170

```
151 Если (InPropertyHandle->IsValidHandle())
153   Если (InPropertyHandle->HasMetaData(TEXT("ShowOnlyInnerProperties")) || InPropertyHandle->HasMetaData(NoHeaderMetadataKey))
155     Возвращает false
158   Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle->GetProperty()))
160     Если (StructProperty->Struct->HasMetaData(NoHeaderMetadataKey))
162       Возвращает false
166   Возвращает true
169 Возвращает false
```

<a id="sym-804855"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::ShouldShowChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 172 · function

```
bool FDisplayClusterConfiguratorBaseTypeCustomization::ShouldShowChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

AST · строки 172–193

```
174 Если (InPropertyHandle->IsValidHandle())
176   Если (InPropertyHandle->HasMetaData(HideChildrenMetadataKey))
178     Возвращает false
181   Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle->GetProperty()))
183     Если (StructProperty->Struct->HasMetaData(HideChildrenMetadataKey))
185       Возвращает false
189   Возвращает true
192 Возвращает false
```

<a id="sym-804856"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::RefreshBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 195 · function

```
void FDisplayClusterConfiguratorBaseTypeCustomization::RefreshBlueprint()
```

AST · строки 195–201

```
197 Если (FDisplayClusterConfiguratorBlueprintEditor* BlueprintEditor = FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(EditingObject.Get()))
199   Вызывает BlueprintEditor->RefreshDisplayClusterPreviewActor()
```

<a id="sym-804857"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::ModifyBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 203 · function

```
void FDisplayClusterConfiguratorBaseTypeCustomization::ModifyBlueprint()
```

AST · строки 203–206

```
205 Вызывает FDisplayClusterConfiguratorUtils::MarkDisplayClusterBlueprintAsModified(EditingObject.Get(), false)
```

<a id="sym-804858"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::FindRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 208 · function

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorBaseTypeCustomization::FindRootActor() const
```

AST · строки 208–221

```
210 Если (EditingObject == nullptr)
212   Возвращает nullptr
215 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(EditingObject))
217   Возвращает RootActor
220 Возвращает EditingObject->GetTypedOuter<ADisplayClusterRootActor>()
```

<a id="sym-804859"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::FindBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 223 · function

```
FDisplayClusterConfiguratorBlueprintEditor * FDisplayClusterConfiguratorBaseTypeCustomization::FindBlueprintEditor() const
```

AST · строки 223–231

```
225 Если (EditingObject.IsValid())
227   Возвращает FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(EditingObject.Get())
230 Возвращает nullptr
```

<a id="sym-804860"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::FindMetaData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.cpp, строка 233 · function

```
const FString * FDisplayClusterConfiguratorBaseTypeCustomization::FindMetaData(TSharedPtr<IPropertyHandle> PropertyHandle,const FName & Key) const
```

AST · строки 233–245

```
235 Если (const FString* MetadataValue = PropertyHandle->GetInstanceMetaData(Key))
237   Возвращает MetadataValue
239 Иначе
239   Если (PropertyHandle->HasMetaData(Key))
241     Возвращает &PropertyHandle->GetMetaData(Key)
244 Возвращает nullptr
```

<a id="sym-804861"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 36 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorBaseTypeCustomization::MakeInstance()
```

AST · строки 36–39

```
38 Возвращает MakeShared<FDisplayClusterConfiguratorBaseTypeCustomization>()
```

<a id="sym-804862"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 42 · prototype

```
void FDisplayClusterConfiguratorBaseTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804844)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-804863"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 43 · prototype

```
void FDisplayClusterConfiguratorBaseTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804845)

<a id="sym-804864"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::GetChildHandleChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 48 · prototype

```
TSharedPtr<IPropertyHandle> FDisplayClusterConfiguratorBaseTypeCustomization::GetChildHandleChecked(const TSharedRef<IPropertyHandle> & InPropertyHandle,const FName & ChildPropertyName) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804846)

Комментарий исходника

```
Gets the child property handle from the specified property handle, and performs checks to ensure the child handle is valid.
```

<a id="sym-804865"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 51 · prototype

```
void FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804847)

Комментарий исходника

```
Initializes the type customization just before specifying the type's header, giving the customization the opportunity to initialize anything before generating the customized UI.
```

<a id="sym-804866"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 54 · prototype

```
void FDisplayClusterConfiguratorBaseTypeCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804848)

Комментарий исходника

```
Sets the header of the type customization. By default, sets the header to the property's default name and value widget. Override to customize the type's header.
```

<a id="sym-804867"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 57 · prototype

```
void FDisplayClusterConfiguratorBaseTypeCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804849)

Комментарий исходника

```
Sets the children of the type customization. By default, adds all of the type's children to the customized layout. Override to customize the type's children.
```

<a id="sym-804868"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::AddAllChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 60 · prototype

```
void FDisplayClusterConfiguratorBaseTypeCustomization::AddAllChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804850)

Комментарий исходника

```
Adds all of the type's children to the customization's child builder.
```

<a id="sym-804869"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::FillSubstitutionMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 63 · prototype

```
void FDisplayClusterConfiguratorBaseTypeCustomization::FillSubstitutionMap(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804851)

Комментарий исходника

```
Fills the substitutiom map to use for any text subsitutions using the metadata of the specified property handle
```

<a id="sym-804870"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::ParseSubstitutions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 66 · prototype

```
void FDisplayClusterConfiguratorBaseTypeCustomization::ParseSubstitutions(FFormatNamedArguments & OutSubstitutionsMap,const FString & InSubstitutionsStr) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804852)

Комментарий исходника

```
Parses the specified comma-deliminated substitution string into a list of key-value substitution pairs
```

<a id="sym-804871"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::ApplySubstitutions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 67 · prototype

```
FText FDisplayClusterConfiguratorBaseTypeCustomization::ApplySubstitutions(const FText & InText) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804853)

<a id="sym-804872"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::ShouldShowHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 70 · prototype

```
bool FDisplayClusterConfiguratorBaseTypeCustomization::ShouldShowHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804854)

Комментарий исходника

```
Gets whether the type should display a header when displayed in a details panel. By default, check's the property's metadata for the NoHeader or ShowOnlyInnerProperties specifier.
```

<a id="sym-804873"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::ShouldShowChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 73 · prototype

```
bool FDisplayClusterConfiguratorBaseTypeCustomization::ShouldShowChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804855)

Комментарий исходника

```
Gets whether the type should display its children when displayed in a details panel. By default, check's the property's metadata for the HideChildren specifier.
```

<a id="sym-804874"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::RefreshBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 76 · prototype

```
void FDisplayClusterConfiguratorBaseTypeCustomization::RefreshBlueprint()
```

[Разбор связанной реализации](symbols-0805.md#sym-804856)

Комментарий исходника

```
Forces the currently edited blueprint to recompile and refresh is configuration
```

<a id="sym-804875"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::ModifyBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 79 · prototype

```
void FDisplayClusterConfiguratorBaseTypeCustomization::ModifyBlueprint()
```

[Разбор связанной реализации](symbols-0805.md#sym-804857)

Комментарий исходника

```
Marks the currently edited blueprint as modified
```

<a id="sym-804876"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::FindRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 82 · prototype

```
ADisplayClusterRootActor * FDisplayClusterConfiguratorBaseTypeCustomization::FindRootActor() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804858)

Комментарий исходника

```
Attempts to find the display cluster root actor that owns the type being customized.
```

<a id="sym-804877"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::FindBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 85 · prototype

```
FDisplayClusterConfiguratorBlueprintEditor * FDisplayClusterConfiguratorBaseTypeCustomization::FindBlueprintEditor() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804859)

Комментарий исходника

```
Attempts to find the blueprint editor editing the selected object, if the object is being edited in a blueprint editor.
```

<a id="sym-804878"></a>

## FDisplayClusterConfiguratorBaseTypeCustomization::FindMetaData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterConfiguratorBaseTypeCustomization.h, строка 88 · prototype

```
const FString * FDisplayClusterConfiguratorBaseTypeCustomization::FindMetaData(TSharedPtr<IPropertyHandle> PropertyHandle,const FName & Key) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804860)

Комментарий исходника

```
Searches the specified property's instanced and default metadata maps for metadata using the specified key
```

<a id="sym-804879"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterEditorPropertyReferenceTypeCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FDisplayClusterEditorPropertyReferenceTypeCustomization>()
```

<a id="sym-804880"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 22 · function

```
void FDisplayClusterEditorPropertyReferenceTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 22–82

```
24 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
26 Вызывает check(InPropertyHandle->IsValidHandle())
27 Если (InPropertyHandle->HasMetaData(EditConditionPathMetadataKey))
30   Объявляет — FString EditCondition = InPropertyHandle->GetMetaData(EditConditionPathMetadataKey);
31   Вызывает EditCondition.RemoveSpacesInline()
32   Если (EditCondition.Contains(TEXT(".")) || EditCondition.Contains(TEXT("->")))
36     Объявляет — TArray<FString> PropertyPaths;
37     Вызывает EditCondition.Replace(TEXT("->"), TEXT(".")).ParseIntoArray(PropertyPaths, TEXT("&&"))
39     Перебор — for (const FString& PropertyPath : PropertyPaths)
41       Объявляет — TSharedPtr<IPropertyHandle> EditConditionPropertyHandle = FindPropertyHandle(PropertyPath, InPropertyHandle);
42       Если (EditConditionPropertyHandle && EditConditionPropertyHandle->IsValidHandle())
44         Вызывает EditConditionPropertyHandles.Add(EditConditionPropertyHandle.ToSharedRef())
50 Если (InPropertyHandle->HasMetaData(PropertyPathMetadataKey))
52   Объявляет — const FString PropertyPath = InPropertyHandle->GetMetaData(PropertyPathMetadataKey).Replace(TEXT("->"), TEXT("."));
54   Если (!PropertyPath.IsEmpty())
56     Если (!FindPropertyHandles(PropertyPath, InPropertyHandle))
58       Операция — InHeaderRow.WholeRowContent() [ SNew(STextBlock) .Text(FText::Format(INVTEXT("Could not find property handles at the supplied path: {0}"), FText::FromString(PropertyPath))) ]
65   Иначе
67     Операция — InHeaderRow.WholeRowContent() [ SNew(STextBlock) .Text(INVTEXT("No property path was supplied. Reference a property using the PropertyPath metadata")) ]
74 Иначе
76   Операция — InHeaderRow.WholeRowContent() [ SNew(STextBlock) .Text(INVTEXT("No property path was supplied. Reference a property using the PropertyPath metadata")) ]
```

<a id="sym-804881"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 84 · function

```
void FDisplayClusterEditorPropertyReferenceTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 84–179

```
86 Если (ReferencedPropertyHandles.Num())
88   Если (bIsIteratedList)
90     Объявляет — const FText DisplayName = InPropertyHandle->HasMetaData(TEXT("DisplayName")) ? InPropertyHandle->GetPropertyDisplayName() : ReferencedPropertyHandles[0].Value->GetPropertyDisplayName();
91     Объявляет — const FText ToolTip = InPropertyHandle->HasMetaData(TEXT("ToolTip")) ? InPropertyHandle->GetToolTipText() : ReferencedPropertyHandles[0].Value->GetToolTipText();
92     Объявляет — IDetailGroup& Group = InChildBuilder.AddGroup(InPropertyHandle->GetProperty()->GetFName(), DisplayName);
94     Объявляет — FDetailWidgetRow& GroupHeaderRow = Group.HeaderRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(DisplayName) .ToolTipText(ToolTip) ];
103     Если (EditConditionPropertyHandles.Num())
105       Вызывает GroupHeaderRow.EditCondition(CreateEditConditional(), nullptr)
108     Перебор — for (FPropertyHandlePair& PropertyHandlePair : ReferencedPropertyHandles)
110       Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePair.Value;
111       Если (PropertyHandle && PropertyHandle->IsValidHandle())
113         Вызывает PropertyHandle->SetPropertyDisplayName(PropertyHandlePair.Key)
114         Вызывает PropertyHandle->SetToolTipText(PropertyHandlePair.Key)
116         Объявляет — IDetailPropertyRow& PropertyRow = Group.AddPropertyRow(PropertyHandle.ToSharedRef());
120         Вызывает PropertyHandle->MarkHiddenByCustomization()
122         Если (EditConditionPropertyHandles.Num())
124           Вызывает PropertyRow.EditCondition(CreateEditConditional(), nullptr)
129   Иначе
131     Объявляет — TSharedPtr<IPropertyHandle> ReferencedPropertyHandle = ReferencedPropertyHandles[0].Value;
132     Если (ReferencedPropertyHandle && ReferencedPropertyHandle->IsValidHandle())
134       Если (InPropertyHandle->HasMetaData(TEXT("DisplayName")))
136         Вызывает ReferencedPropertyHandle->SetPropertyDisplayName(InPropertyHandle->GetPropertyDisplayName())
139       Если (InPropertyHandle->HasMetaData(TEXT("ToolTip")))
141         Вызывает ReferencedPropertyHandle->SetToolTipText(InPropertyHandle->GetToolTipText())
144       Вызывает ReferencedPropertyHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP( this, &FDisplayClusterEditorPropertyReferenceTypeCustomization::OnReferencedPropertyValueChanged))
147       Объявляет — const bool bHasShowOnlyInners = InPropertyHandle->HasMetaData(TEXT("ShowOnlyInnerProperties")) || InPropertyHandle->GetInstanceMetaData(TEXT("ShowOnlyInnerProperties"));
148       Если (bHasShowOnlyInners)
151         Объявляет — uint32 NumChildren;
152         Вызывает ReferencedPropertyHandle->GetNumChildren(NumChildren)
154         Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
156           Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = ReferencedPropertyHandle->GetChildHandle(Index);
157           Если (!ChildHandle->IsCustomized())
159             Вызывает InChildBuilder.AddProperty(ChildHandle.ToSharedRef())
163       Иначе
165         Объявляет — IDetailPropertyRow& PropertyRow = InChildBuilder.AddProperty(ReferencedPropertyHandle.ToSharedRef());
167         Если (EditConditionPropertyHandles.Num())
169           Вызывает PropertyRow.EditCondition(CreateEditConditional(), nullptr)
175       Вызывает ReferencedPropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-804882"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::OnReferencedPropertyValueChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 181 · function

```
void FDisplayClusterEditorPropertyReferenceTypeCustomization::OnReferencedPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 181–189

```
184 Объявляет — const bool bIsInteractiveChange = (PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive) != 0;
185 Если (PropertyUtilities.IsValid() && !bIsInteractiveChange)
187   Вызывает PropertyUtilities.Pin()->ForceRefresh()
```

<a id="sym-804883"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::FindPropertyHandles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 191 · function

```
bool FDisplayClusterEditorPropertyReferenceTypeCustomization::FindPropertyHandles(const FString & PropertyPath,TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 191–284

```
193 Записывает в bIsIteratedList значение false
194 Объявляет — TSharedPtr<IPropertyHandle> RootPropertyHandle = FindRootPropertyHandle(PropertyPath, InPropertyHandle);
196 Если (!(RootPropertyHandle && RootPropertyHandle->IsValidHandle()))
198   Возвращает false
201 Объявляет — TArray<FString> Properties;
202 Вызывает PropertyPath.ParseIntoArray(Properties, TEXT("."))
204 Если (Properties.Num())
206   Объявляет — int32 CurrentPropertyIndex = 0;
207   Объявляет — TArray<FPropertyHandlePair> CurrentPropertyHandles;
208   Вызывает CurrentPropertyHandles.Add(FPropertyHandlePair(FText::GetEmpty(), RootPropertyHandle->GetChildHandle(FName(*Properties[0]))))
210   Операция — ++CurrentPropertyIndex
212   Объявляет — TArray<FPropertyHandlePair> NextPropertyHandles;
213   Цикл с условием — while (CurrentPropertyIndex < Properties.Num() && CurrentPropertyHandles.Num())
215     Перебор — for (FPropertyHandlePair& PropertyHandlePair : CurrentPropertyHandles)
217       Объявляет — TSharedPtr<IPropertyHandle>& PropertyHandle = PropertyHandlePair.Value;
218       Если (IsListType(PropertyHandle))
220         Записывает в bIsIteratedList значение true
222         Объявляет — uint32 NumElements = 0;
223         Если (PropertyHandle->GetNumChildren(NumElements) == FPropertyAccess::Success)
225           Цикл — for (uint32 Index = 0; Index < NumElements; ++Index)
227             Объявляет — TSharedPtr<IPropertyHandle> ElementHandle = PropertyHandle->GetChildHandle(Index);
228             Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = GetChildPropertyHandle(Properties[CurrentPropertyIndex], ElementHandle);
230             Если (ChildHandle.IsValid() && ChildHandle->IsValidHandle())
232               Объявляет — FText ElementName = FText::GetEmpty();
233               Если (PropertyHandle->AsMap().IsValid())
235                 Объявляет — TSharedPtr<IPropertyHandle> KeyHandle = ElementHandle->GetKeyHandle();
237                 Объявляет — FText KeyValue;
238                 Если (KeyHandle.IsValid() && KeyHandle->GetValueAsDisplayText(KeyValue) == FPropertyAccess::Success)
240                   Записывает в ElementName значение KeyValue
243               Иначе
245                 Записывает в ElementName значение FText::Format(INVTEXT("{0}[{1}]"), PropertyHandle->GetPropertyDisplayName(), FText::AsNumber(Index))
248               Вызывает NextPropertyHandles.Add(FPropertyHandlePair(ElementName, ChildHandle))
253       Иначе
255         Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = GetChildPropertyHandle(Properties[CurrentPropertyIndex], PropertyHandle);
257         Если (ChildHandle.IsValid() && ChildHandle->IsValidHandle())
259           Вызывает NextPropertyHandles.Add(FPropertyHandlePair(PropertyHandlePair.Key, ChildHandle))
264     Вызывает CurrentPropertyHandles.Empty()
265     Вызывает CurrentPropertyHandles.Append(NextPropertyHandles)
266     Вызывает NextPropertyHandles.Empty()
267     Операция — ++CurrentPropertyIndex
270   Если (CurrentPropertyHandles.Num())
272     Вызывает ReferencedPropertyHandles.Empty()
273     Вызывает ReferencedPropertyHandles.Append(CurrentPropertyHandles)
275     Возвращает true
277   Иначе
279     Возвращает false
283 Возвращает false
```

<a id="sym-804884"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::FindPropertyHandle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 286 · function

```
TSharedPtr<IPropertyHandle> FDisplayClusterEditorPropertyReferenceTypeCustomization::FindPropertyHandle(const FString & PropertyPath,TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 286–314

```
288 Объявляет — TSharedPtr<IPropertyHandle> RootPropertyHandle = FindRootPropertyHandle(PropertyPath, InPropertyHandle);
289 Если (!(RootPropertyHandle && RootPropertyHandle->IsValidHandle()))
291   Возвращает nullptr
294 Объявляет — TArray<FString> Properties;
295 Вызывает PropertyPath.ParseIntoArray(Properties, TEXT("."))
297 Если (Properties.Num())
299   Объявляет — int32 CurrentPropertyIndex = 0;
300   Объявляет — TSharedPtr<IPropertyHandle> CurrentPropertyHandle = RootPropertyHandle->GetChildHandle(FName(*Properties[0]));
302   Операция — ++CurrentPropertyIndex
304   Цикл с условием — while (CurrentPropertyIndex < Properties.Num() && CurrentPropertyHandle)
306     Записывает в CurrentPropertyHandle значение GetChildPropertyHandle(Properties[CurrentPropertyIndex], CurrentPropertyHandle)
307     Операция — ++CurrentPropertyIndex
310   Возвращает CurrentPropertyHandle
313 Возвращает nullptr
```

<a id="sym-804885"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::FindRootPropertyHandle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 316 · function

```
TSharedPtr<IPropertyHandle> FDisplayClusterEditorPropertyReferenceTypeCustomization::FindRootPropertyHandle(const FString & PropertyPath,TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 316–343

```
320 Объявляет — FName FirstProperty;
321 Объявляет — int32 PeriodIndex;
322 Если (PropertyPath.FindChar('.', PeriodIndex))
324   Записывает в FirstProperty значение FName(*PropertyPath.Left(PeriodIndex))
326 Иначе
328   Записывает в FirstProperty значение FName(*PropertyPath)
331 Объявляет — TSharedPtr<IPropertyHandle> CurrentPropertyHandle = InPropertyHandle->GetParentHandle();
332 Цикл с условием — while (CurrentPropertyHandle)
334   Если (CurrentPropertyHandle->GetChildHandle(FirstProperty))
336     Возвращает CurrentPropertyHandle
339   Записывает в CurrentPropertyHandle значение CurrentPropertyHandle->GetParentHandle()
342 Возвращает nullptr
```

<a id="sym-804886"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::GetChildPropertyHandle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 345 · function

```
TSharedPtr<IPropertyHandle> FDisplayClusterEditorPropertyReferenceTypeCustomization::GetChildPropertyHandle(const FString & PropertyName,TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 345–381

```
347 Если (PropertyName.Contains(TEXT("[")) && PropertyName.Contains(TEXT("]")))
349   Объявляет — FString ListPropertyName;
350   Объявляет — FString IndexStr;
351   Вызывает PropertyName.Split(TEXT("["), &ListPropertyName, &IndexStr)
353   Объявляет — int32 Index = FCString::Atoi(*IndexStr);
355   Объявляет — TSharedPtr<IPropertyHandle> ListPropertyHandle = PropertyHandle->GetChildHandle(FName(*ListPropertyName));
356   Если (IsListType(ListPropertyHandle))
358     Объявляет — uint32 NumElements;
359     Вызывает ListPropertyHandle->GetNumChildren(NumElements)
361     Если (Index >= 0 && Index < (int32)NumElements)
363       Если (TSharedPtr<IPropertyHandle> ElementHandle = ListPropertyHandle->GetChildHandle(Index))
365         Возвращает ElementHandle
370   Возвращает nullptr
372 Иначе
374   Если (TSharedPtr<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(FName(*PropertyName)))
376     Возвращает ChildPropertyHandle
379   Возвращает nullptr
```

<a id="sym-804887"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::IsListType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 383 · function

```
bool FDisplayClusterEditorPropertyReferenceTypeCustomization::IsListType(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 383–386

```
385 Возвращает PropertyHandle->AsArray() || PropertyHandle->AsSet() || PropertyHandle->AsMap()
```

<a id="sym-804888"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::CreateEditConditional

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 388 · function

```
TAttribute<bool> FDisplayClusterEditorPropertyReferenceTypeCustomization::CreateEditConditional() const
```

AST · строки 388–391

```
390 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FDisplayClusterEditorPropertyReferenceTypeCustomization::IsEditable))
```

<a id="sym-804889"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::IsEditable

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.cpp, строка 393 · function

```
bool FDisplayClusterEditorPropertyReferenceTypeCustomization::IsEditable() const
```

AST · строки 393–412

```
395 Объявляет — bool bFinalConditionalValue = true;
397 Если (EditConditionPropertyHandles.Num())
399   Перебор — for (const TSharedRef<IPropertyHandle>& EditConditionPropertyHandle : EditConditionPropertyHandles)
401     Если (EditConditionPropertyHandle->IsValidHandle())
403       Объявляет — bool bConditionalValue = true;
404       Вызывает EditConditionPropertyHandle->GetValue(bConditionalValue)
406       Записывает в bFinalConditionalValue значение bFinalConditionalValue && bConditionalValue
411 Возвращает bFinalConditionalValue
```

<a id="sym-804890"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 24 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterEditorPropertyReferenceTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0805.md#sym-804879)

<a id="sym-804891"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 27 · prototype

```
void FDisplayClusterEditorPropertyReferenceTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804880)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-804892"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 28 · prototype

```
void FDisplayClusterEditorPropertyReferenceTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804881)

<a id="sym-804893"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::FindPropertyHandles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 32 · prototype

```
bool FDisplayClusterEditorPropertyReferenceTypeCustomization::FindPropertyHandles(const FString & PropertyPath,TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804883)

<a id="sym-804894"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::FindPropertyHandle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 33 · prototype

```
TSharedPtr<IPropertyHandle> FDisplayClusterEditorPropertyReferenceTypeCustomization::FindPropertyHandle(const FString & PropertyPath,TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804884)

<a id="sym-804895"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::FindRootPropertyHandle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 35 · prototype

```
TSharedPtr<IPropertyHandle> FDisplayClusterEditorPropertyReferenceTypeCustomization::FindRootPropertyHandle(const FString & PropertyPath,TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804885)

<a id="sym-804896"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::GetChildPropertyHandle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 36 · prototype

```
TSharedPtr<IPropertyHandle> FDisplayClusterEditorPropertyReferenceTypeCustomization::GetChildPropertyHandle(const FString & PropertyName,TSharedPtr<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804886)

<a id="sym-804897"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::OnReferencedPropertyValueChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 38 · prototype

```
void FDisplayClusterEditorPropertyReferenceTypeCustomization::OnReferencedPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0805.md#sym-804882)

<a id="sym-804898"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::IsListType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 40 · prototype

```
bool FDisplayClusterEditorPropertyReferenceTypeCustomization::IsListType(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0805.md#sym-804887)

<a id="sym-804899"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::CreateEditConditional

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 42 · prototype

```
TAttribute<bool> FDisplayClusterEditorPropertyReferenceTypeCustomization::CreateEditConditional() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804888)

<a id="sym-804900"></a>

## FDisplayClusterEditorPropertyReferenceTypeCustomization::IsEditable

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterEditorPropertyReferenceTypeCustomization.h, строка 43 · prototype

```
bool FDisplayClusterEditorPropertyReferenceTypeCustomization::IsEditable() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804889)

<a id="sym-804901"></a>

## DisplayClusterRootActorDetailsCustomizationUtils::SortCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 30 · function

```
void DisplayClusterRootActorDetailsCustomizationUtils::SortCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategoryMap)
```

AST · строки 30–66

```
32 Объявляет — static const TArray<FName> CategoryOrder = { TEXT("TransformCommon"), DisplayClusterConfigurationStrings::categories::ViewportsCategory, DisplayClusterConfigurationStrings::categories::InCameraVFXCategory, DisplayClusterConfigurationStrings::categories::ColorGradingCategory, DisplayClusterConfigurationStrings::categories::OCIOCategory, DisplayClusterConfigurationStrings::categories::ExposureCategory, DisplayClusterConfigurationStrings::categories::ChromaKeyCategory, DisplayClusterConfigurationStrings::categories::LightcardCategory, DisplayClusterConfigurationStrings::categories::OverrideCategory, TEXT("Rendering"), TEXT("WorldPartition"), DisplayClusterConfigurationStrings::categories::PreviewCategory, DisplayClusterConfigurationStrings::categories::ConfigurationCategory, DisplayClusterConfigurationStrings::categories::AdvancedCategory, };
50 Перебор — for (const TPair<FName, IDetailCategoryBuilder*>& Pair : AllCategoryMap)
52   Объявляет — int32 CurrentSortOrder = Pair.Value->GetSortOrder();
54   Объявляет — int32 DesiredSortOrder;
55   Если (CategoryOrder.Find(Pair.Key, DesiredSortOrder))
57     Записывает в CurrentSortOrder значение DesiredSortOrder
59   Иначе
61     Обновляет CurrentSortOrder операцией += с CategoryOrder.Num()
64   Вызывает Pair.Value->SetSortOrder(CurrentSortOrder)
```

<a id="sym-804902"></a>

## FDisplayClusterRootActorDetailsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 69 · function

```
TSharedRef<IDetailCustomization> FDisplayClusterRootActorDetailsCustomization::MakeInstance()
```

AST · строки 69–72

```
71 Возвращает MakeShared<FDisplayClusterRootActorDetailsCustomization>()
```

<a id="sym-804903"></a>

## FDisplayClusterRootActorDetailsCustomization::~FDisplayClusterRootActorDetailsCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 74 · function

```
FDisplayClusterRootActorDetailsCustomization::~FDisplayClusterRootActorDetailsCustomization()
```

Передаёт управление FEditorSupportDelegates::ForcePropertyWindowRebuild.Remove с аргументами ForcePropertyWindowRebuildHandle. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Remove(ForcePropertyWindowRebuildHandle)
```

<a id="sym-804904"></a>

## FDisplayClusterRootActorDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 79 · function

```
void FDisplayClusterRootActorDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 79–238

```
81 Вызывает FDisplayClusterConfiguratorBaseDetailCustomization::CustomizeDetails(InLayoutBuilder)
85 Объявляет — IDetailCategoryBuilder& ColorGradingCategory = InLayoutBuilder.EditCategory(DisplayClusterConfigurationStrings::categories::ColorGradingCategory, LOCTEXT("ColorGradingDetails", "Color Grading"));
86 Операция — ColorGradingCategory.AddCustomRow(NSLOCTEXT("ColorCorrectWindowDetails", "OpenColorGrading", "Open Color Grading")) .RowTag("OpenColorGrading") [ ColorGradingEditorUtil::MakeColorGradingLaunchButton() ]
93 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = InLayoutBuilder.GetSelectedObjects();
94 Записывает в bMultipleObjectsSelected значение SelectedObjects.Num() > 1
96 Записывает в ForcePropertyWindowRebuildHandle значение FEditorSupportDelegates::ForcePropertyWindowRebuild.AddSP(this, &FDisplayClusterRootActorDetailsCustomization::OnForcePropertyWindowRebuild)
99 Вызывает InLayoutBuilder.HideCategory(DisplayClusterConfigurationStrings::categories::ViewPointStereoCategory)
100 Вызывает InLayoutBuilder.HideCategory(DisplayClusterConfigurationStrings::categories::ViewPointCameraPostProcessCategory)
101 Вызывает InLayoutBuilder.HideCategory(DisplayClusterConfigurationStrings::categories::ViewPointInFrustumProjectionCategory)
104 Если (!IsRunningForBlueprintEditor())
106   Вызывает InLayoutBuilder.HideCategory(DisplayClusterConfigurationStrings::categories::ConfigurationCategory)
107   Вызывает InLayoutBuilder.HideCategory(DisplayClusterConfigurationStrings::categories::DefaultCategory)
110 Вызывает InLayoutBuilder.SortCategories(DisplayClusterRootActorDetailsCustomizationUtils::SortCategories)
120 Объявляет — TArray<UObject*> RootComponents;
121 Вызывает Algo::Transform(SelectedObjects, RootComponents, [](TWeakObjectPtr<UObject> Obj) { USceneComponent* RootComponent = nullptr; if (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(Obj.Get())) { RootComponent = RootActor->DisplayClusterRootComponent; } return RootComponent; })
132 Вызывает InLayoutBuilder.AddObjectPropertyData(RootComponents, USceneComponent::GetRelativeLocationPropertyName())
133 Вызывает InLayoutBuilder.AddObjectPropertyData(RootComponents, USceneComponent::GetRelativeRotationPropertyName())
134 Вызывает InLayoutBuilder.AddObjectPropertyData(RootComponents, USceneComponent::GetRelativeScale3DPropertyName())
138 Вызывает InLayoutBuilder.EditCategory(DisplayClusterConfigurationStrings::categories::InCameraVFXCategory, LOCTEXT("InCameraVFXCategoryLabel", "In-Camera VFX"))
142 Записывает в PreviewNodeIdHandle значение InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, PreviewNodeId))
143 Вызывает check(PreviewNodeIdHandle->IsValidHandle())
146 Если (!bMultipleObjectsSelected)
148   Если (RebuildNodeIdOptionsList())
150     Если (IDetailPropertyRow* PropertyRow = InLayoutBuilder.EditDefaultProperty(PreviewNodeIdHandle))
152       Операция — PropertyRow->CustomWidget() .NameContent()[PreviewNodeIdHandle->CreatePropertyNameWidget()] .ValueContent()[CreateCustomNodeIdWidget()]
158 Иначе
160   Вызывает PreviewNodeIdHandle->MarkHiddenByCustomization()
166 Объявляет — IDetailCategoryBuilder& RenderingCategory = InLayoutBuilder.EditCategory(TEXT("Rendering"));
168 Объявляет — TArray<TSharedRef<IPropertyHandle>> DefaultProperties;
169 Вызывает RenderingCategory.GetDefaultProperties(DefaultProperties)
171 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : DefaultProperties)
173   Если (const FProperty* Property = PropertyHandle->GetProperty())
175     Если (Property->GetFName() != TEXT("bHidden"))
177       Вызывает PropertyHandle->MarkHiddenByCustomization()
184 Вызывает UpdateNodeIdSelection()
187 Объявляет — TSharedPtr<IPropertyHandle> DisplayDeviceHandle = InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, DefaultDisplayDeviceName));
188 Если (DisplayDeviceHandle.IsValid() && DisplayDeviceHandle->IsValidHandle())
190   Если (IDetailPropertyRow* DisplayDevicePropertyRow = InLayoutBuilder.EditDefaultProperty(DisplayDeviceHandle))
192     Операция — DisplayDevicePropertyRow->CustomWidget() .NameContent() [ DisplayDeviceHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SDisplayClusterConfiguratorComponentPicker, UDisplayClusterDisplayDeviceBaseComponent::StaticClass(), GetRootActor(), DisplayDeviceHandle) ]
207 Если (UDisplayClusterConfigurationData* ConfigData = GetConfigData())
209   Объявляет — const FName UpscaleMethodName = ConfigData->StageSettings.OuterViewportUpscalerSettings.MethodName;
210   Объявляет — bool bIsCustomUpscaleMethod = UpscaleMethodName != NAME_None;
212   Если (const UEnum* EnumClass = StaticEnum<EDisplayClusterConfigurationUpscalingMethod>())
214     Цикл — for (int32 EnumElementIndex = 0; EnumElementIndex < EnumClass->NumEnums(); ++EnumElementIndex)
216       Если (EnumClass->GetNameStringByIndex(EnumElementIndex) == UpscaleMethodName && !EnumClass->HasMetaData(TEXT("Hidden"), EnumElementIndex))
218         Записывает в bIsCustomUpscaleMethod значение false
223   Если (!bIsCustomUpscaleMethod)
226     Вызывает InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, ViewportUpscalerSettingsRef))->MarkHiddenByCustomization()
228   Иначе
231     Вызывает InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, ViewportScreenPercentageMultiplierRef))->MarkHiddenByCustomization()
232     Вызывает InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, ViewportScreenPercentageRef))->MarkHiddenByCustomization()
234     Вызывает InLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, ViewportUpscalerSettingsRef))->SetPropertyDisplayName( FText::Format(LOCTEXT("PerViewportUpscalerSettingOverrides", "Per-Viewport {0} Setting Overrides"), FText::FromName(UpscaleMethodName)))
```

<a id="sym-804905"></a>

## FDisplayClusterRootActorDetailsCustomization::CustomizeDetails::__anon4d1b03b70102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 122 · function

```
FDisplayClusterRootActorDetailsCustomization::CustomizeDetails::__anon4d1b03b70102(TWeakObjectPtr<UObject> Obj)
```

Лямбда AST · строки 122–130

```
121 Захват лямбды — []
123 Объявляет — USceneComponent* RootComponent = nullptr;
124 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(Obj.Get()))
126   Записывает в RootComponent значение RootActor->DisplayClusterRootComponent
129 Возвращает RootComponent
```

<a id="sym-804906"></a>

## FDisplayClusterRootActorDetailsCustomization::CreateCustomNodeIdWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 240 · function

```
TSharedRef<SWidget> FDisplayClusterRootActorDetailsCustomization::CreateCustomNodeIdWidget()
```

AST · строки 240–258

```
242 Если (NodeIdComboBox.IsValid())
244   Возвращает NodeIdComboBox.ToSharedRef()
247 Возвращает SAssignNew(NodeIdComboBox, SSearchableComboBox) .OptionsSource(&NodeIdOptions) .OnGenerateWidget(this, &FDisplayClusterRootActorDetailsCustomization::CreateComboWidget) .OnSelectionChanged(this, &FDisplayClusterRootActorDetailsCustomization::OnNodeIdSelected) .ContentPadding(2) .Content() [ SNew(STextBlock) .Text(this, &FDisplayClusterRootActorDetailsCustomization::GetSelectedNodeIdText) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-804907"></a>

## FDisplayClusterRootActorDetailsCustomization::RebuildNodeIdOptionsList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 260 · function

```
bool FDisplayClusterRootActorDetailsCustomization::RebuildNodeIdOptionsList()
```

AST · строки 260–292

```
263 Объявляет — const UDisplayClusterConfigurationData* ConfigurationData = RootActorPtr->GetConfigData();
264 Если (!ConfigurationData)
266   Возвращает false
270 Записывает в NodeIdOptionNone значение MakeShared<FString>(DisplayClusterConfigurationStrings::gui::preview::PreviewNodeNone)
273 Вызывает NodeIdOptions.Reset()
274 Вызывает NodeIdOptions.Emplace(NodeIdOptionNone)
275 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : ConfigurationData->Cluster->Nodes)
277   Если (!Node.Key.IsEmpty())
279     Вызывает NodeIdOptions.Emplace(MakeShared<FString>(Node.Key))
284 Если (NodeIdComboBox.IsValid())
286   Вызывает NodeIdComboBox->SetSelectedItem(NodeIdOptionNone)
291 Возвращает NodeIdOptions.Num() >= 2
```

<a id="sym-804908"></a>

## FDisplayClusterRootActorDetailsCustomization::UpdateNodeIdSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 294 · function

```
void FDisplayClusterRootActorDetailsCustomization::UpdateNodeIdSelection()
```

AST · строки 294–314

```
296 Если (NodeIdComboBox.IsValid())
298   Объявляет — const FString& CurrentPreviewNode = RootActorPtr->PreviewNodeId;
299   Объявляет — TSharedPtr<FString>* FoundItem = NodeIdOptions.FindByPredicate([CurrentPreviewNode](const TSharedPtr<FString>& Item) { return Item->Equals(CurrentPreviewNode, ESearchCase::IgnoreCase); });
304   Если (FoundItem)
306     Вызывает NodeIdComboBox->SetSelectedItem(*FoundItem)
308   Иначе
311     Вызывает NodeIdComboBox->SetSelectedItem(NodeIdOptionNone)
```

<a id="sym-804909"></a>

## FDisplayClusterRootActorDetailsCustomization::UpdateNodeIdSelection::__anon4d1b03b70202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 300 · function

```
FDisplayClusterRootActorDetailsCustomization::UpdateNodeIdSelection::__anon4d1b03b70202(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [CurrentPreviewNode]
301 Возвращает Item->Equals(CurrentPreviewNode, ESearchCase::IgnoreCase)
```

<a id="sym-804910"></a>

## FDisplayClusterRootActorDetailsCustomization::OnNodeIdSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 316 · function

```
void FDisplayClusterRootActorDetailsCustomization::OnNodeIdSelected(TSharedPtr<FString> PreviewNodeId,ESelectInfo::Type SelectInfo)
```

AST · строки 316–320

```
318 Объявляет — const FString NewValue = (PreviewNodeId.IsValid() ? *PreviewNodeId : *NodeIdOptionNone);
319 Вызывает PreviewNodeIdHandle->SetValue(NewValue)
```

<a id="sym-804911"></a>

## FDisplayClusterRootActorDetailsCustomization::GetSelectedNodeIdText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 322 · function

```
FText FDisplayClusterRootActorDetailsCustomization::GetSelectedNodeIdText() const
```

AST · строки 322–331

```
324 Если (NodeIdComboBox.IsValid())
326   Объявляет — TSharedPtr<FString> CurSelection = NodeIdComboBox->GetSelectedItem();
327   Возвращает FText::FromString(CurSelection.IsValid() ? *CurSelection : *NodeIdOptionNone)
330 Возвращает FText::FromString(*NodeIdOptionNone)
```

<a id="sym-804912"></a>

## FDisplayClusterRootActorDetailsCustomization::CreateComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 333 · function

```
TSharedRef<SWidget> FDisplayClusterRootActorDetailsCustomization::CreateComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 333–338

```
335 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-804913"></a>

## FDisplayClusterRootActorDetailsCustomization::OnForcePropertyWindowRebuild

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.cpp, строка 340 · function

```
void FDisplayClusterRootActorDetailsCustomization::OnForcePropertyWindowRebuild(UObject * Object)
```

AST · строки 340–352

```
342 Если (DetailLayoutBuilder.IsValid() && RootActorPtr.IsValid())
344   Если (RootActorPtr->GetClass() == Object)
346     Если (IDetailLayoutBuilder* LayoutBuilder = GetLayoutBuilder())
348       Вызывает LayoutBuilder->ForceRefreshDetails()
```

<a id="sym-804914"></a>

## FDisplayClusterRootActorDetailsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FDisplayClusterRootActorDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0805.md#sym-804902)

<a id="sym-804915"></a>

## FDisplayClusterRootActorDetailsCustomization::~FDisplayClusterRootActorDetailsCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.h, строка 23 · prototype

```
FDisplayClusterRootActorDetailsCustomization::~FDisplayClusterRootActorDetailsCustomization()
```

[Разбор связанной реализации](symbols-0805.md#sym-804903)

<a id="sym-804916"></a>

## FDisplayClusterRootActorDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.h, строка 27 · prototype

```
void FDisplayClusterRootActorDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804904)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-804917"></a>

## FDisplayClusterRootActorDetailsCustomization::CreateCustomNodeIdWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.h, строка 31 · prototype

```
TSharedRef<SWidget> FDisplayClusterRootActorDetailsCustomization::CreateCustomNodeIdWidget()
```

[Разбор связанной реализации](symbols-0805.md#sym-804906)

<a id="sym-804918"></a>

## FDisplayClusterRootActorDetailsCustomization::RebuildNodeIdOptionsList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.h, строка 32 · prototype

```
bool FDisplayClusterRootActorDetailsCustomization::RebuildNodeIdOptionsList()
```

[Разбор связанной реализации](symbols-0805.md#sym-804907)

<a id="sym-804919"></a>

## FDisplayClusterRootActorDetailsCustomization::UpdateNodeIdSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.h, строка 33 · prototype

```
void FDisplayClusterRootActorDetailsCustomization::UpdateNodeIdSelection()
```

[Разбор связанной реализации](symbols-0805.md#sym-804908)

<a id="sym-804920"></a>

## FDisplayClusterRootActorDetailsCustomization::OnNodeIdSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.h, строка 35 · prototype

```
void FDisplayClusterRootActorDetailsCustomization::OnNodeIdSelected(TSharedPtr<FString> NodeId,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0805.md#sym-804910)

<a id="sym-804921"></a>

## FDisplayClusterRootActorDetailsCustomization::GetSelectedNodeIdText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.h, строка 36 · prototype

```
FText FDisplayClusterRootActorDetailsCustomization::GetSelectedNodeIdText() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804911)

<a id="sym-804922"></a>

## FDisplayClusterRootActorDetailsCustomization::CreateComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.h, строка 37 · prototype

```
TSharedRef<SWidget> FDisplayClusterRootActorDetailsCustomization::CreateComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0805.md#sym-804912)

<a id="sym-804923"></a>

## FDisplayClusterRootActorDetailsCustomization::OnForcePropertyWindowRebuild

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/DisplayClusterRootActorDetailsCustomization.h, строка 39 · prototype

```
void FDisplayClusterRootActorDetailsCustomization::OnForcePropertyWindowRebuild(UObject * Object)
```

[Разбор связанной реализации](symbols-0805.md#sym-804913)

<a id="sym-804924"></a>

## FDCConfiguratorBaseMediaCustomization::AddResetButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorBaseMediaCustomization.cpp, строка 19 · function

```
void FDCConfiguratorBaseMediaCustomization::AddResetButton(IDetailChildrenBuilder & InChildBuilder,const FText & ButtonText)
```

AST · строки 19–37

```
21 Операция — InChildBuilder.AddCustomRow(FText::GetEmpty()) .WholeRowContent() [ SNew(SBox) .Padding(5.f) [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &FDCConfiguratorBaseMediaCustomization::OnResetButtonClicked) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(ButtonText) ] ] ]
```

<a id="sym-804925"></a>

## FDCConfiguratorBaseMediaCustomization::OnResetButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorBaseMediaCustomization.cpp, строка 39 · function

```
FReply FDCConfiguratorBaseMediaCustomization::OnResetButtonClicked()
```

AST · строки 39–54

```
41 Если (EditingObject.IsValid())
43   Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetMediaSettings", "Reset Media Settings"));
44   Вызывает EditingObject->Modify()
47   Вызывает FDisplayClusterConfiguratorMediaUtils::Get().OnMediaResetToDefaults().Broadcast(EditingObject.Get())
50   Вызывает MarkDirty()
53 Возвращает FReply::Handled()
```

<a id="sym-804926"></a>

## FDCConfiguratorBaseMediaCustomization::MarkDirty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorBaseMediaCustomization.cpp, строка 56 · function

```
void FDCConfiguratorBaseMediaCustomization::MarkDirty()
```

AST · строки 56–71

```
58 Если (EditingObject.IsValid())
61   Если (EditingObject->IsInBlueprint())
63     Вызывает ModifyBlueprint()
66   Иначе
68     Вызывает EditingObject->MarkPackageDirty()
```

<a id="sym-804927"></a>

## FDCConfiguratorBaseMediaCustomization::~FDCConfiguratorBaseMediaCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorBaseMediaCustomization.h, строка 19 · prototype

```
FDCConfiguratorBaseMediaCustomization::~FDCConfiguratorBaseMediaCustomization()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-804928"></a>

## FDCConfiguratorBaseMediaCustomization::AddResetButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorBaseMediaCustomization.h, строка 24 · prototype

```
void FDCConfiguratorBaseMediaCustomization::AddResetButton(IDetailChildrenBuilder & ChildBuilder,const FText & ButtonText)
```

[Разбор связанной реализации](symbols-0805.md#sym-804924)

Комментарий исходника

```
Builds reset button widget.
```

<a id="sym-804929"></a>

## FDCConfiguratorBaseMediaCustomization::OnResetButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorBaseMediaCustomization.h, строка 27 · prototype

```
FReply FDCConfiguratorBaseMediaCustomization::OnResetButtonClicked()
```

[Разбор связанной реализации](symbols-0805.md#sym-804925)

Комментарий исходника

```
Handles reset button clicks.
```

<a id="sym-804930"></a>

## FDCConfiguratorBaseMediaCustomization::MarkDirty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorBaseMediaCustomization.h, строка 30 · prototype

```
void FDCConfiguratorBaseMediaCustomization::MarkDirty()
```

[Разбор связанной реализации](symbols-0805.md#sym-804926)

Комментарий исходника

```
Marks package as dirty
```

<a id="sym-804931"></a>

## FDCConfiguratorClusterNodeMediaCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorClusterNodeMediaCustomization.cpp, строка 12 · function

```
void FDCConfiguratorClusterNodeMediaCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 12–19

```
15 Вызывает Super::CustomizeChildren(InPropertyHandle, InChildBuilder, InCustomizationUtils)
18 Вызывает AddResetButton(InChildBuilder, LOCTEXT("ResetToDefaultButtonTitle", "Reset Media Output to Default"))
```

<a id="sym-804932"></a>

## FDCConfiguratorClusterNodeMediaCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorClusterNodeMediaCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FDCConfiguratorClusterNodeMediaCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FDCConfiguratorClusterNodeMediaCustomization>()
```

<a id="sym-804933"></a>

## FDCConfiguratorClusterNodeMediaCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorClusterNodeMediaCustomization.h, строка 28 · prototype

```
void FDCConfiguratorClusterNodeMediaCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804931)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-804934"></a>

## FDCConfiguratorICVFXMediaCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorICVFXMediaCustomization.cpp, строка 36 · function

```
void FDCConfiguratorICVFXMediaCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 36–133

```
39 Объявляет — TSharedPtr<IPropertyHandle> SplitTypeHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaICVFX, SplitType);
40 Вызывает check(SplitTypeHandle && SplitTypeHandle->IsValidHandle())
43 Объявляет — TSharedPtr<IPropertyHandle> TilesLayoutHandle = GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaICVFX, TiledSplitLayout);
44 Вызывает check(TilesLayoutHandle && TilesLayoutHandle->IsValidHandle())
47 Объявляет — TArray<TSharedPtr<IPropertyHandle>> FullFramePropertyHandles;
48 Объявляет — TArray<TSharedPtr<IPropertyHandle>> UniformTilePropertyHandles;
51 Вызывает FullFramePropertyHandles.Add(GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaICVFX, MediaInputGroups))
52 Вызывает FullFramePropertyHandles.Add(GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaICVFX, MediaOutputGroups))
55 Вызывает UniformTilePropertyHandles.Add(GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaICVFX, TiledSplitLayout))
56 Вызывает UniformTilePropertyHandles.Add(GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaICVFX, TileOverscan))
57 Вызывает UniformTilePropertyHandles.Add(GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaICVFX, ClusterNodesToRenderUnboundTiles))
58 Вызывает UniformTilePropertyHandles.Add(GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaICVFX, TiledMediaInputGroups))
59 Вызывает UniformTilePropertyHandles.Add(GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaICVFX, TiledMediaOutputGroups))
62 Объявляет — EDisplayClusterConfigurationMediaSplitType SplitTypeValue = EDisplayClusterConfigurationMediaSplitType::UniformTiles;
63 Вызывает SplitTypeHandle->GetValue((uint8&)SplitTypeValue)
65 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = InCustomizationUtils.GetPropertyUtilities();
66 Вызывает check(PropertyUtils)
69 Вызывает SplitTypeHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateLambda([PropertyUtils]() { if (PropertyUtils) { PropertyUtils->RequestForceRefresh(); } }))
79 Объявляет — TArray<TArray<TSharedPtr<IPropertyHandle>>*> HiddenPropertyHandles;
80 Выбор ветви — switch (SplitTypeValue)
82   Ветка EDisplayClusterConfigurationMediaSplitType::FullFrame
83     Вызывает HiddenPropertyHandles.Add(&UniformTilePropertyHandles)
84     Выходит из ближайшего цикла или switch — break;
86   Ветка EDisplayClusterConfigurationMediaSplitType::UniformTiles
87     Вызывает HiddenPropertyHandles.Add(&FullFramePropertyHandles)
88     Выходит из ближайшего цикла или switch — break;
90   Ветка default
91     Вызывает checkNoEntry()
95 Перебор — for (const TArray<TSharedPtr<IPropertyHandle>>* HiddenGroup : HiddenPropertyHandles)
97   Перебор — for (const TSharedPtr<IPropertyHandle>& PropertyHandle : *HiddenGroup)
99     Вызывает PropertyHandle->MarkHiddenByCustomization()
104 Если (ShouldShowChildren(InPropertyHandle))
106   Объявляет — const bool bUsingTiles = (SplitTypeValue == EDisplayClusterConfigurationMediaSplitType::UniformTiles);
108   Объявляет — uint32 NumChildren = 0;
109   Вызывает InPropertyHandle->GetNumChildren(NumChildren)
112   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
114     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildIndex);
115     Если (ChildHandle && ChildHandle->IsValidHandle() && !ChildHandle->IsCustomized())
117       Объявляет — FText ChildTooltip = ApplySubstitutions(ChildHandle->GetToolTipText());
118       Вызывает ChildHandle->SetToolTipText(ChildTooltip)
120       Вызывает InChildBuilder.AddProperty(ChildHandle.ToSharedRef())
123       Если (bUsingTiles && ChildHandle->IsSamePropertyNode(SplitTypeHandle))
125         Вызывает AddConfigureTilesButton(InChildBuilder)
131   Вызывает AddResetButton(InChildBuilder, LOCTEXT("ResetToDefaultButtonTitle", "Reset Media Input and Output to Default"))
```

<a id="sym-804935"></a>

## FDCConfiguratorICVFXMediaCustomization::CustomizeChildren::__anon0e5490450102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorICVFXMediaCustomization.cpp, строка 71 · function

```
FDCConfiguratorICVFXMediaCustomization::CustomizeChildren::__anon0e5490450102()
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [PropertyUtils]
72 Если (PropertyUtils)
74   Вызывает PropertyUtils->RequestForceRefresh()
```

<a id="sym-804936"></a>

## FDCConfiguratorICVFXMediaCustomization::AddConfigureTilesButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorICVFXMediaCustomization.cpp, строка 135 · function

```
void FDCConfiguratorICVFXMediaCustomization::AddConfigureTilesButton(IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 135–153

```
137 Операция — InChildBuilder.AddCustomRow(FText::GetEmpty()) .WholeRowContent() [ SNew(SBox) .Padding(5.f) [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &FDCConfiguratorICVFXMediaCustomization::OnConfigureTilesButtonClicked) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ConfigureTilesButtonTitle", "Configure Tiles")) ] ] ]
```

<a id="sym-804937"></a>

## FDCConfiguratorICVFXMediaCustomization::OnConfigureTilesButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorICVFXMediaCustomization.cpp, строка 155 · function

```
FReply FDCConfiguratorICVFXMediaCustomization::OnConfigureTilesButtonClicked()
```

AST · строки 155–214

```
158 Объявляет — UDisplayClusterICVFXCameraComponent* ICVFXCamera = Cast<UDisplayClusterICVFXCameraComponent>(EditingObject.Get());
159 Если (!ICVFXCamera)
161   Возвращает FReply::Handled()
165 Объявляет — const UDisplayClusterConfigurationData* ConfigData = GetConfig();
166 Если (!ConfigData)
168   Возвращает FReply::Handled()
172 Если (ConfigData->Cluster->Nodes.Num() < 1)
174   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("MessageNoClusterNodesAvailable", "There are no cluster nodes assigned. Can't configure media."))
175   Возвращает FReply::Handled()
179 Объявляет — FDisplayClusterConfigurationMediaICVFX& MediaSettings = ICVFXCamera->CameraSettings.RenderSettings.Media;
182 Объявляет — FMediaTilesConfigurationDialogParameters Parameters;
183 Записывает в Parameters.Owner значение ICVFXCamera
184 Записывает в Parameters.ConfigData значение ConfigData
185 Записывает в Parameters.SplitLayout значение &MediaSettings.TiledSplitLayout
186 Записывает в Parameters.InputGroups значение &MediaSettings.TiledMediaInputGroups
187 Записывает в Parameters.OutputGroups значение &MediaSettings.TiledMediaOutputGroups
188 Записывает в Parameters.bAutoPreconfigureOutputMapping значение true
191 Объявляет — const TSharedRef<SMediaTilesConfigurationDialog> TilesConfigurationDialog = SNew(SMediaTilesConfigurationDialog, Parameters);
192 Если (GEditor)
194   Вызывает GEditor->EditorAddModalWindow(TilesConfigurationDialog)
198 Если (TilesConfigurationDialog->WasConfigurationCompleted())
201   Если (PropertyUtilities.IsValid())
203     Вызывает PropertyUtilities.Pin()->ForceRefresh()
207   Вызывает FDisplayClusterConfiguratorMediaUtils::Get().OnMediaResetToDefaults().Broadcast(EditingObject.Get())
210   Вызывает MarkDirty()
213 Возвращает FReply::Handled()
```

<a id="sym-804938"></a>

## FDCConfiguratorICVFXMediaCustomization::GetConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorICVFXMediaCustomization.cpp, строка 216 · function

```
UDisplayClusterConfigurationData * FDCConfiguratorICVFXMediaCustomization::GetConfig() const
```

AST · строки 216–233

```
218 Если (UDisplayClusterICVFXCameraComponent* ICVFXCameraComponent = Cast<UDisplayClusterICVFXCameraComponent>(EditingObject))
221   Если (ADisplayClusterRootActor* DCRA = Cast<ADisplayClusterRootActor>(ICVFXCameraComponent->GetOwner()))
223     Возвращает DCRA->GetConfigData()
226   Иначе
226     Если (FDisplayClusterConfiguratorBlueprintEditor* BlueprintEditor = FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(ICVFXCameraComponent))
228       Возвращает BlueprintEditor->GetConfig()
232 Возвращает nullptr
```

<a id="sym-804939"></a>

## FDCConfiguratorICVFXMediaCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorICVFXMediaCustomization.h, строка 26 · function

```
TSharedRef<IPropertyTypeCustomization> FDCConfiguratorICVFXMediaCustomization::MakeInstance()
```

AST · строки 26–29

```
28 Возвращает MakeShared<FDCConfiguratorICVFXMediaCustomization>()
```

<a id="sym-804940"></a>

## FDCConfiguratorICVFXMediaCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorICVFXMediaCustomization.h, строка 34 · prototype

```
void FDCConfiguratorICVFXMediaCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804934)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-804941"></a>

## FDCConfiguratorICVFXMediaCustomization::AddConfigureTilesButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorICVFXMediaCustomization.h, строка 40 · prototype

```
void FDCConfiguratorICVFXMediaCustomization::AddConfigureTilesButton(IDetailChildrenBuilder & ChildBuilder)
```

[Разбор связанной реализации](symbols-0805.md#sym-804936)

Комментарий исходника

```
Builds the button widget for tiles configuration.
```

<a id="sym-804942"></a>

## FDCConfiguratorICVFXMediaCustomization::OnConfigureTilesButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorICVFXMediaCustomization.h, строка 43 · prototype

```
FReply FDCConfiguratorICVFXMediaCustomization::OnConfigureTilesButtonClicked()
```

[Разбор связанной реализации](symbols-0805.md#sym-804937)

Комментарий исходника

```
Handles configure tiles button clicks.
```

<a id="sym-804943"></a>

## FDCConfiguratorICVFXMediaCustomization::GetConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorICVFXMediaCustomization.h, строка 48 · prototype

```
UDisplayClusterConfigurationData * FDCConfiguratorICVFXMediaCustomization::GetConfig() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804938)

Комментарий исходника

```
Returns configuration of a DCRA owning the camera being edited.
```

<a id="sym-804944"></a>

## FDCConfiguratorViewportMediaCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorViewportMediaCustomization.cpp, строка 11 · function

```
void FDCConfiguratorViewportMediaCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 11–18

```
14 Вызывает Super::CustomizeChildren(InPropertyHandle, InChildBuilder, InCustomizationUtils)
17 Вызывает AddResetButton(InChildBuilder, LOCTEXT("ResetToDefaultButtonTitle", "Reset Media Input and Output to Default"))
```

<a id="sym-804945"></a>

## FDCConfiguratorViewportMediaCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorViewportMediaCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FDCConfiguratorViewportMediaCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FDCConfiguratorViewportMediaCustomization>()
```

<a id="sym-804946"></a>

## FDCConfiguratorViewportMediaCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DCConfiguratorViewportMediaCustomization.h, строка 28 · prototype

```
void FDCConfiguratorViewportMediaCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804944)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-804947"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::FDisplayClusterConfiguratorMediaFullFrameCustomizationBase

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 24 · function

```
FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::FDisplayClusterConfiguratorMediaFullFrameCustomizationBase()
```

AST · строки 24–28

```
27 Вызывает FDisplayClusterConfiguratorMediaUtils::Get().OnMediaResetToDefaults().AddRaw(this, &FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::OnAutoConfigureRequested)
```

<a id="sym-804948"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::~FDisplayClusterConfiguratorMediaFullFrameCustomizationBase

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 30 · function

```
FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::~FDisplayClusterConfiguratorMediaFullFrameCustomizationBase()
```

AST · строки 30–34

```
33 Вызывает FDisplayClusterConfiguratorMediaUtils::Get().OnMediaResetToDefaults().RemoveAll(this)
```

<a id="sym-804949"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 36 · function

```
void FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 36–48

```
38 Если (CVarMediaAutoInitializationEnabled.GetValueOnGameThread())
41   Если (MediaObjectHandle->IsValidHandle())
43     Вызывает MediaObjectHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::OnMediaObjectChanged))
47 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::CustomizeChildren(InPropertyHandle, InChildBuilder, InCustomizationUtils)
```

<a id="sym-804950"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::ModifyMediaObjectParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 50 · function

```
void FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::ModifyMediaObjectParameters()
```

AST · строки 50–97

```
53 Если (!CVarMediaAutoInitializationEnabled.GetValueOnGameThread())
55   Завершает вызов без значения
59 Если (!EditingObject.IsValid())
61   Завершает вызов без значения
64 Объявляет — UObject* Owner = EditingObject.Get();
65 Если (!MediaObjectHandle->IsValidHandle() || !Owner)
67   Завершает вызов без значения
71 Объявляет — UObject* NewMediaObject = nullptr;
72 Если (MediaObjectHandle->GetValue(NewMediaObject) != FPropertyAccess::Success)
74   Завершает вызов без значения
77 Если (!NewMediaObject)
79   Завершает вызов без значения
83 Объявляет — const TArray<IDisplayClusterModularFeatureMediaInitializer*> MediaInitializers = FDisplayClusterConfiguratorMediaUtils::Get().GetMediaInitializers();
84 Перебор — for (IDisplayClusterModularFeatureMediaInitializer* Initializer : MediaInitializers)
86   Если (Initializer && Initializer->IsMediaObjectSupported(NewMediaObject))
88     Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetMediaSettings", "Reset Media Settings"));
90     Вызывает NewMediaObject->Modify()
92     Вызывает PerformMediaInitialization(Owner, NewMediaObject, Initializer)
94     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-804951"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::PerformMediaInitialization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 99 · function

```
bool FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::PerformMediaInitialization(UObject * Owner,UObject * MediaObject,IDisplayClusterModularFeatureMediaInitializer * Initializer)
```

AST · строки 99–111

```
101 Объявляет — FMediaObjectOwnerInfo OwnerInfo;
102 Объявляет — const bool bGotOwnerData = GetOwnerData(Owner, OwnerInfo);
104 Если (bGotOwnerData && Initializer)
106   Вызывает Initializer->InitializeMediaObjectForFullFrame(MediaObject, OwnerInfo)
107   Возвращает true
110 Возвращает false
```

<a id="sym-804952"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 113 · function

```
bool FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData(const UObject * Owner,FMediaObjectOwnerInfo & OutOwnerInfo) const
```

AST · строки 113–133

```
115 Если (const UDisplayClusterICVFXCameraComponent* ICVFXCameraComponent = Cast<UDisplayClusterICVFXCameraComponent>(Owner))
117   Возвращает GetOwnerData(ICVFXCameraComponent, OutOwnerInfo)
119 Иначе
119   Если (const UDisplayClusterConfigurationViewport* ViewportCfg = Cast<UDisplayClusterConfigurationViewport>(Owner))
121     Возвращает GetOwnerData(ViewportCfg, OutOwnerInfo)
123   Иначе
123     Если (const UDisplayClusterConfigurationClusterNode* NodeCfg = Cast<UDisplayClusterConfigurationClusterNode>(Owner))
125       Возвращает GetOwnerData(NodeCfg, OutOwnerInfo)
127     Иначе
129       Вызывает checkNoEntry()
132 Возвращает false
```

<a id="sym-804953"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 135 · function

```
bool FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData(const UDisplayClusterICVFXCameraComponent * ICVFXCameraComponent,FMediaObjectOwnerInfo & OutOwnerInfo) const
```

AST · строки 135–171

```
137 Если (const AActor* const OwningActor = GetOwningActor())
140   Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> ICVFXCameras;
141   Вызывает OwningActor->GetComponents(ICVFXCameras)
143   Объявляет — const int32 CamerasAmount = ICVFXCameras.Num();
144   Если (CamerasAmount > 0)
147     Вызывает ICVFXCameras.Sort([](const UDisplayClusterICVFXCameraComponent& LHS, const UDisplayClusterICVFXCameraComponent& RHS) { return LHS.GetName().Compare(RHS.GetName(), ESearchCase::IgnoreCase) < 0; })
152     Объявляет — FString OrigCameraName = ICVFXCameraComponent->GetName();
153     Вызывает OrigCameraName.RemoveFromEnd(TEXT("_GEN_VARIABLE"))
156     Цикл — for (uint8 CameraIdx = 0; CameraIdx < CamerasAmount; ++CameraIdx)
158       Если (ICVFXCameras[CameraIdx]->GetName().Equals(OrigCameraName, ESearchCase::IgnoreCase))
160         Записывает в OutOwnerInfo.OwnerType значение FMediaObjectOwnerInfo::EMediaObjectOwnerType::ICVFXCamera
161         Записывает в OutOwnerInfo.OwnerName значение OrigCameraName
162         Записывает в OutOwnerInfo.OwnerUniqueIdx значение CameraIdx
164         Возвращает true
170 Возвращает false
```

<a id="sym-804954"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData::__anonf48874d10102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 148 · function

```
FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData::__anonf48874d10102(const UDisplayClusterICVFXCameraComponent& LHS, const UDisplayClusterICVFXCameraComponent& RHS)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — []
149 Возвращает LHS.GetName().Compare(RHS.GetName(), ESearchCase::IgnoreCase) < 0
```

<a id="sym-804955"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 173 · function

```
bool FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData(const UDisplayClusterConfigurationViewport * ViewportCfg,FMediaObjectOwnerInfo & OutOwnerInfo) const
```

AST · строки 173–216

```
176 Если (const UDisplayClusterConfigurationClusterNode* const ClusterNodeCfg = ViewportCfg->GetTypedOuter<UDisplayClusterConfigurationClusterNode>())
179   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportIt : ClusterNodeCfg->Viewports)
181     Если (ViewportIt.Value == ViewportCfg)
184       Объявляет — TArray<FString> ViewportIds;
185       Вызывает ClusterNodeCfg->Viewports.GenerateKeyArray(ViewportIds)
186       Вызывает ViewportIds.Sort()
189       Цикл — for (int32 ViewportIdx = 0; ViewportIdx < ViewportIds.Num(); ++ViewportIdx)
191         Если (ViewportIds[ViewportIdx].Equals(ViewportIt.Key, ESearchCase::IgnoreCase))
193           Вызывает checkSlow(ViewportIdx < TNumericLimits<uint8>::Max())
195           Записывает в OutOwnerInfo.OwnerType значение FMediaObjectOwnerInfo::EMediaObjectOwnerType::Viewport
196           Записывает в OutOwnerInfo.OwnerName значение ViewportIt.Key
197           Записывает в OutOwnerInfo.OwnerUniqueIdx значение static_cast<uint8>(ViewportIdx)
201           Объявляет — FMediaObjectOwnerInfo TempNodeInfo;
202           Если (GetOwnerData(ClusterNodeCfg, TempNodeInfo))
204             Записывает в OutOwnerInfo.ClusterNodeUniqueIdx значение TempNodeInfo.ClusterNodeUniqueIdx
208           Возвращает true
215 Возвращает false
```

<a id="sym-804956"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 218 · function

```
bool FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData(const UDisplayClusterConfigurationClusterNode * NodeCfg,FMediaObjectOwnerInfo & OutOwnerInfo) const
```

AST · строки 218–253

```
221 Если (const UDisplayClusterConfigurationCluster* const ClusterCfg = NodeCfg->GetTypedOuter<UDisplayClusterConfigurationCluster>())
224   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& NodeIt : ClusterCfg->Nodes)
226     Если (NodeIt.Value == NodeCfg)
229       Объявляет — TArray<FString> NodeIds;
230       Вызывает ClusterCfg->Nodes.GenerateKeyArray(NodeIds)
231       Вызывает NodeIds.Sort()
234       Цикл — for (int32 NodeIdx = 0; NodeIdx < ClusterCfg->Nodes.Num(); ++NodeIdx)
236         Если (NodeIds[NodeIdx].Equals(NodeIt.Key, ESearchCase::IgnoreCase))
238           Вызывает checkSlow(NodeIdx < TNumericLimits<uint8>::Max())
240           Записывает в OutOwnerInfo.OwnerType значение FMediaObjectOwnerInfo::EMediaObjectOwnerType::Backbuffer
241           Записывает в OutOwnerInfo.OwnerName значение NodeIt.Key
242           Записывает в OutOwnerInfo.OwnerUniqueIdx значение static_cast<uint8>(NodeIdx)
243           Записывает в OutOwnerInfo.ClusterNodeUniqueIdx значение static_cast<uint8>(NodeIdx)
245           Возвращает true
252 Возвращает false
```

<a id="sym-804957"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwningActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 255 · function

```
AActor * FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwningActor() const
```

AST · строки 255–272

```
257 Если (UDisplayClusterICVFXCameraComponent* ICVFXCameraComponent = Cast<UDisplayClusterICVFXCameraComponent>(EditingObject))
260   Если (AActor* Actor = ICVFXCameraComponent->GetOwner())
262     Возвращает Actor
265   Иначе
265     Если (FDisplayClusterConfiguratorBlueprintEditor* BlueprintEditor = FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(ICVFXCameraComponent))
267       Возвращает BlueprintEditor->GetPreviewActor()
271 Возвращает nullptr
```

<a id="sym-804958"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::OnMediaObjectChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 274 · function

```
void FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::OnMediaObjectChanged()
```

Передаёт управление ModifyMediaObjectParameters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает ModifyMediaObjectParameters()
```

<a id="sym-804959"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::OnAutoConfigureRequested

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 279 · function

```
void FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::OnAutoConfigureRequested(UObject * InEditingObject)
```

Передаёт управление ModifyMediaObjectParameters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает ModifyMediaObjectParameters()
```

<a id="sym-804960"></a>

## FDisplayClusterConfiguratorMediaTileCustomizationBase::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 289 · function

```
void FDisplayClusterConfiguratorMediaTileCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 289–302

```
291 Если (CVarMediaAutoInitializationEnabled.GetValueOnGameThread())
294   Если (TilePosHandle->IsValidHandle())
296     Вызывает TilePosHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDisplayClusterConfiguratorMediaTileCustomizationBase::OnTilePositionChanged))
297     Вызывает TilePosHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDisplayClusterConfiguratorMediaTileCustomizationBase::OnTilePositionChanged))
301 Вызывает FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::CustomizeChildren(InPropertyHandle, InChildBuilder, InCustomizationUtils)
```

<a id="sym-804961"></a>

## FDisplayClusterConfiguratorMediaTileCustomizationBase::PerformMediaInitialization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 304 · function

```
bool FDisplayClusterConfiguratorMediaTileCustomizationBase::PerformMediaInitialization(UObject * Owner,UObject * MediaObject,IDisplayClusterModularFeatureMediaInitializer * Initializer)
```

AST · строки 304–324

```
306 Объявляет — FMediaObjectOwnerInfo OwnerInfo;
307 Объявляет — const bool bGotOwnerData = GetOwnerData(Owner, OwnerInfo);
309 Если (bGotOwnerData)
312   Объявляет — const FIntPoint TilePos = GetEditedTilePos();
313   Если (TilePos.X != FIntPoint::NoneValue.X && TilePos.Y != FIntPoint::NoneValue.Y)
315     Если (Initializer)
317       Вызывает Initializer->InitializeMediaObjectForTile(MediaObject, OwnerInfo, TilePos)
318       Возвращает true
323 Возвращает false
```

<a id="sym-804962"></a>

## FDisplayClusterConfiguratorMediaTileCustomizationBase::GetEditedTilePos

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 326 · function

```
FIntPoint FDisplayClusterConfiguratorMediaTileCustomizationBase::GetEditedTilePos() const
```

AST · строки 326–335

```
328 Объявляет — FIntPoint TilePos = FIntPoint::NoneValue;
331 Вызывает TilePosHandle->GetChildHandle(0)->GetValue(TilePos.X)
332 Вызывает TilePosHandle->GetChildHandle(1)->GetValue(TilePos.Y)
334 Возвращает TilePos
```

<a id="sym-804963"></a>

## FDisplayClusterConfiguratorMediaTileCustomizationBase::OnTilePositionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.cpp, строка 337 · function

```
void FDisplayClusterConfiguratorMediaTileCustomizationBase::OnTilePositionChanged()
```

Передаёт управление ModifyMediaObjectParameters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает ModifyMediaObjectParameters()
```

<a id="sym-804964"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::FDisplayClusterConfiguratorMediaFullFrameCustomizationBase

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 22 · prototype

```
FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::FDisplayClusterConfiguratorMediaFullFrameCustomizationBase()
```

[Разбор связанной реализации](symbols-0805.md#sym-804947)

<a id="sym-804965"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::~FDisplayClusterConfiguratorMediaFullFrameCustomizationBase

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 23 · prototype

```
FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::~FDisplayClusterConfiguratorMediaFullFrameCustomizationBase()
```

[Разбор связанной реализации](symbols-0805.md#sym-804948)

<a id="sym-804966"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 28 · prototype

```
void FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804949)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-804967"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::ModifyMediaObjectParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 34 · prototype

```
void FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::ModifyMediaObjectParameters()
```

[Разбор связанной реализации](symbols-0805.md#sym-804950)

Комментарий исходника

```
Entry point to modify media objects.
```

<a id="sym-804968"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::PerformMediaInitialization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 37 · prototype

```
bool FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::PerformMediaInitialization(UObject * Owner,UObject * MediaObject,IDisplayClusterModularFeatureMediaInitializer * Initializer)
```

[Разбор связанной реализации](symbols-0805.md#sym-804951)

Комментарий исходника

```
Virtual media initialization depending on media type (full-frame, split, etc.)
```

<a id="sym-804969"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwningActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 40 · prototype

```
AActor * FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwningActor() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804957)

Комментарий исходника

```
Returns the actor that owns the object being edited.
```

<a id="sym-804970"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 43 · prototype

```
bool FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData(const UObject * Owner,FMediaObjectOwnerInfo & OutOwnerInfo) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804952)

Комментарий исходника

```
Returns the name of media object's owner.
```

<a id="sym-804971"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 48 · prototype

```
bool FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData(const UDisplayClusterICVFXCameraComponent * ICVFXCameraComponent,FMediaObjectOwnerInfo & OutOwnerInfo) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804953)

Комментарий исходника

```
Helper data provider for ICVFX cameras.
```

<a id="sym-804972"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 51 · prototype

```
bool FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData(const UDisplayClusterConfigurationViewport * ViewportCfg,FMediaObjectOwnerInfo & OutOwnerInfo) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804955)

Комментарий исходника

```
Helper data provider for viewports.
```

<a id="sym-804973"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 54 · prototype

```
bool FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::GetOwnerData(const UDisplayClusterConfigurationClusterNode * NodeCfg,FMediaObjectOwnerInfo & OutOwnerInfo) const
```

[Разбор связанной реализации](symbols-0805.md#sym-804956)

Комментарий исходника

```
Helper data provider for cluster nodes.
```

<a id="sym-804974"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::OnMediaObjectChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 59 · prototype

```
void FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::OnMediaObjectChanged()
```

[Разбор связанной реализации](symbols-0805.md#sym-804958)

Комментарий исходника

```
Handles media source/output change callbacks
```

<a id="sym-804975"></a>

## FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::OnAutoConfigureRequested

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 62 · prototype

```
void FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::OnAutoConfigureRequested(UObject * EditingObject)
```

[Разбор связанной реализации](symbols-0805.md#sym-804959)

Комментарий исходника

```
Auto-configuration requests handler
```

<a id="sym-804976"></a>

## FDisplayClusterConfiguratorMediaTileCustomizationBase::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 81 · prototype

```
void FDisplayClusterConfiguratorMediaTileCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804960)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-804977"></a>

## FDisplayClusterConfiguratorMediaTileCustomizationBase::PerformMediaInitialization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 89 · prototype

```
bool FDisplayClusterConfiguratorMediaTileCustomizationBase::PerformMediaInitialization(UObject * Owner,UObject * MediaObject,IDisplayClusterModularFeatureMediaInitializer * Initializer)
```

[Разбор связанной реализации](symbols-0805.md#sym-804961)

Комментарий исходника

```
Virtual media initialization depending on media type (full-frame, split, etc.)
```

<a id="sym-804978"></a>

## FDisplayClusterConfiguratorMediaTileCustomizationBase::GetEditedTilePos

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 96 · prototype

```
FIntPoint FDisplayClusterConfiguratorMediaTileCustomizationBase::GetEditedTilePos() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804962)

Комментарий исходника

```
Returns tile position currently set.
```

<a id="sym-804979"></a>

## FDisplayClusterConfiguratorMediaTileCustomizationBase::OnTilePositionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaCustomizationBase.h, строка 101 · prototype

```
void FDisplayClusterConfiguratorMediaTileCustomizationBase::OnTilePositionChanged()
```

[Разбор связанной реализации](symbols-0805.md#sym-804963)

Комментарий исходника

```
Handles tile position change callbacks
```

<a id="sym-804980"></a>

## FDisplayClusterConfiguratorMediaFullFrameInputCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaFullFrameCustomization.cpp, строка 15 · function

```
void FDisplayClusterConfiguratorMediaFullFrameInputCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 15–22

```
18 Записывает в MediaObjectHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaInput, MediaSource)
19 Вызывает check(MediaObjectHandle->IsValidHandle())
21 Вызывает FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::CustomizeChildren(InPropertyHandle, InChildBuilder, InCustomizationUtils)
```

<a id="sym-804981"></a>

## FDisplayClusterConfiguratorMediaFullFrameOutputCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaFullFrameCustomization.cpp, строка 27 · function

```
void FDisplayClusterConfiguratorMediaFullFrameOutputCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 27–34

```
30 Записывает в MediaObjectHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaOutput, MediaOutput)
31 Вызывает check(MediaObjectHandle->IsValidHandle())
33 Вызывает FDisplayClusterConfiguratorMediaFullFrameCustomizationBase::CustomizeChildren(InPropertyHandle, InChildBuilder, InCustomizationUtils)
```

<a id="sym-804982"></a>

## FDisplayClusterConfiguratorMediaFullFrameInputCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaFullFrameCustomization.h, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorMediaFullFrameInputCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FDisplayClusterConfiguratorMediaFullFrameInputCustomization>()
```

<a id="sym-804983"></a>

## FDisplayClusterConfiguratorMediaFullFrameInputCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaFullFrameCustomization.h, строка 23 · prototype

```
void FDisplayClusterConfiguratorMediaFullFrameInputCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804980)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-804984"></a>

## FDisplayClusterConfiguratorMediaFullFrameOutputCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaFullFrameCustomization.h, строка 35 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorMediaFullFrameOutputCustomization::MakeInstance()
```

AST · строки 35–38

```
37 Возвращает MakeShared<FDisplayClusterConfiguratorMediaFullFrameOutputCustomization>()
```

<a id="sym-804985"></a>

## FDisplayClusterConfiguratorMediaFullFrameOutputCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaFullFrameCustomization.h, строка 42 · prototype

```
void FDisplayClusterConfiguratorMediaFullFrameOutputCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804981)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-804986"></a>

## FDisplayClusterConfiguratorMediaInputTileCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaTileCustomization.cpp, строка 15 · function

```
void FDisplayClusterConfiguratorMediaInputTileCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 15–26

```
18 Записывает в MediaObjectHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaUniformTileInput, MediaSource)
19 Вызывает check(MediaObjectHandle->IsValidHandle())
22 Записывает в TilePosHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaUniformTileInput, Position)
23 Вызывает check(TilePosHandle->IsValidHandle())
25 Вызывает FDisplayClusterConfiguratorMediaTileCustomizationBase::CustomizeChildren(InPropertyHandle, InChildBuilder, InCustomizationUtils)
```

<a id="sym-804987"></a>

## FDisplayClusterConfiguratorMediaOutputTileCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaTileCustomization.cpp, строка 32 · function

```
void FDisplayClusterConfiguratorMediaOutputTileCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 32–43

```
35 Записывает в MediaObjectHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaUniformTileOutput, MediaOutput)
36 Вызывает check(MediaObjectHandle->IsValidHandle())
39 Записывает в TilePosHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationMediaUniformTileOutput, Position)
40 Вызывает check(TilePosHandle->IsValidHandle())
42 Вызывает FDisplayClusterConfiguratorMediaTileCustomizationBase::CustomizeChildren(InPropertyHandle, InChildBuilder, InCustomizationUtils)
```

<a id="sym-804988"></a>

## FDisplayClusterConfiguratorMediaInputTileCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaTileCustomization.h, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorMediaInputTileCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FDisplayClusterConfiguratorMediaInputTileCustomization>()
```

<a id="sym-804989"></a>

## FDisplayClusterConfiguratorMediaInputTileCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaTileCustomization.h, строка 23 · prototype

```
void FDisplayClusterConfiguratorMediaInputTileCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804986)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-804990"></a>

## FDisplayClusterConfiguratorMediaOutputTileCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaTileCustomization.h, строка 35 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorMediaOutputTileCustomization::MakeInstance()
```

AST · строки 35–38

```
37 Возвращает MakeShared<FDisplayClusterConfiguratorMediaOutputTileCustomization>()
```

<a id="sym-804991"></a>

## FDisplayClusterConfiguratorMediaOutputTileCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaTileCustomization.h, строка 42 · prototype

```
void FDisplayClusterConfiguratorMediaOutputTileCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0805.md#sym-804987)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-804992"></a>

## FDisplayClusterConfiguratorMediaUtils::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaUtils.cpp, строка 9 · function

```
FDisplayClusterConfiguratorMediaUtils & FDisplayClusterConfiguratorMediaUtils::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FDisplayClusterConfiguratorMediaUtils Instance;
12 Возвращает Instance
```

<a id="sym-804993"></a>

## FDisplayClusterConfiguratorMediaUtils::FDisplayClusterConfiguratorMediaUtils

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaUtils.cpp, строка 15 · function

```
FDisplayClusterConfiguratorMediaUtils::FDisplayClusterConfiguratorMediaUtils()
```

AST · строки 15–22

```
18 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
19 Вызывает ModularFeatures.LockModularFeatureList()
20 Записывает в MediaInitializers значение ModularFeatures.GetModularFeatureImplementations<IDisplayClusterModularFeatureMediaInitializer>(IDisplayClusterModularFeatureMediaInitializer::ModularFeatureName)
21 Вызывает ModularFeatures.UnlockModularFeatureList()
```

<a id="sym-804994"></a>

## FDisplayClusterConfiguratorMediaUtils::FDisplayClusterConfiguratorMediaUtils

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaUtils.h, строка 15 · prototype

```
FDisplayClusterConfiguratorMediaUtils::FDisplayClusterConfiguratorMediaUtils()
```

[Разбор связанной реализации](symbols-0805.md#sym-804993)

<a id="sym-804995"></a>

## FDisplayClusterConfiguratorMediaUtils::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaUtils.h, строка 20 · prototype

```
FDisplayClusterConfiguratorMediaUtils & FDisplayClusterConfiguratorMediaUtils::Get()
```

[Разбор связанной реализации](symbols-0805.md#sym-804992)

Комментарий исходника

```
Singleton access
```

<a id="sym-804996"></a>

## FDisplayClusterConfiguratorMediaUtils::GetMediaInitializers

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaUtils.h, строка 25 · function

```
const TArray<IDisplayClusterModularFeatureMediaInitializer * > & FDisplayClusterConfiguratorMediaUtils::GetMediaInitializers() const
```

Границы Ctags · строки 25–28

```
27 Возвращает MediaInitializers
```

<a id="sym-804997"></a>

## FDisplayClusterConfiguratorMediaUtils::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaUtils.h, строка 31 · prototype

```
FDisplayClusterConfiguratorMediaUtils::DECLARE_EVENT_OneParam(FDisplayClusterConfiguratorMediaUtils,FResetToDefaultsEvent,UObject *)
```

Явное объявление · строки 31–31

```
Объявляет событие. Аргументы объявления — (FDisplayClusterConfiguratorMediaUtils,FResetToDefaultsEvent,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-804998"></a>

## FDisplayClusterConfiguratorMediaUtils::OnMediaResetToDefaults

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/DisplayClusterConfiguratorMediaUtils.h, строка 32 · function

```
FResetToDefaultsEvent & FDisplayClusterConfiguratorMediaUtils::OnMediaResetToDefaults()
```

Границы Ctags · строки 32–35

```
34 Возвращает MediaResetToDefaultsEvent
```

<a id="sym-804999"></a>

## SMediaTilesConfigurationDialog::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 76 · function

```
void SMediaTilesConfigurationDialog::Construct(const FArguments & InArgs,const FMediaTilesConfigurationDialogParameters & InParameters)
```

AST · строки 76–148

```
78 Вызывает InParameters.Validate()
81 Записывает в Parameters значение InParameters
84 Вызывает InitializeInternals()
87 Вызывает SWindow::Construct(SWindow::FArguments() .Title(UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextDialogTitle) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SVerticalBox) // Current page hint +SVerticalBox::Slot() .Padding(10, 10, 10, 5) .AutoHeight() [ SAssignNew(PageHint, STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] // Page body +SVerticalBox::Slot() .Padding(10, 5, 10, 10) .AutoHeight() [ SAssignNew(Wizard, SWizard) .OnCanceled(this, &SMediaTilesConfigurationDialog::OnCancelButtonClicked) .OnFinished(this, &SMediaTilesConfigurationDialog::OnFinishButtonClicked) .CanFinish(this, &SMediaTilesConfigurationDialog::IsFinishButtonEnabled) .ShowPageList(false) // Page: Layout +SWizard::Page() .CanShow(true) .OnEnter(this, &SMediaTilesConfigurationDialog::PageLayout_OnEnter) [ PageLayout_Build() ] // Page: Media +SWizard::Page() .CanShow(this, &SMediaTilesConfigurationDialog::PageMedia_OnCanShow) .OnEnter(this, &SMediaTilesConfigurationDialog::PageMedia_OnEnter) [ PageMedia_Build() ] // Page: Nodes +SWizard::Page() .CanShow(this, &SMediaTilesConfigurationDialog::PageNodes_OnCanShow) .OnEnter(this, &SMediaTilesConfigurationDialog::PageNodes_OnEnter) [ PageNodes_Build() ] // Page: Finalization +SWizard::Page() .CanShow(this, &SMediaTilesConfigurationDialog::PageFinalization_OnCanShow) .OnEnter(this, &SMediaTilesConfigurationDialog::PageFinalization_OnEnter) [ PageFinalization_Build() ] ] ])
```

<a id="sym-805000"></a>

## SMediaTilesConfigurationDialog::WasConfigurationCompleted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 150 · function

```
bool SMediaTilesConfigurationDialog::WasConfigurationCompleted() const
```

AST · строки 150–153

```
152 Возвращает bConfigurationCompleted
```

