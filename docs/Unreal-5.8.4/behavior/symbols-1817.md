# Записи 1816001–1817000

[По модулям](README.md) · [Предыдущий том](symbols-1816.md) · [Следующий том](symbols-1818.md)

<a id="sym-1816001"></a>

## FbxCachedEffect::GetCategory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 54 · prototype

```
ECategory FbxCachedEffect::GetCategory() const
```

Комментарий исходника

```
! Return the specialization category of this effect attribute.
```

<a id="sym-1816002"></a>

## FbxCachedEffect::SetCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 67 · prototype

```
void FbxCachedEffect::SetCache(FbxCache * pCache,ECategory pCategory=eGeneric)
```

Комментарий исходника

```
Assign a cache object to be used by this attribute.
\param pCache               The cache object.
\param pCategory            The type of this cached effect.
\remarks The cache referenced by the \b pCache pointer can be freely shared among
         multiple FbxCachedEffect (and even the FbxVertexCacheDeformer) therefore
         \b pCategory identifier should really only used as a hint of what this FbxCachedEffect
         represents but it should not be taken for granted that the content of the cache really
         matches the category. Applications should always check the cache files to ensure that
         they are manipulating the desired information.
```

<a id="sym-1816003"></a>

## FbxCachedEffect::GetCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 72 · prototype

```
FbxCache * FbxCachedEffect::GetCache() const
```

Комментарий исходника

```
Get the cache object used by this node attribute.
\return     A pointer to the cache object used by this node attribute, or \c NULL if no cache object is assigned.
```

<a id="sym-1816004"></a>

## FbxCachedEffect::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 81 · prototype

```
FbxObject & FbxCachedEffect::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816005"></a>

## FbxCachedEffect::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 84 · prototype

```
void FbxCachedEffect::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816006"></a>

## FbxCachedEffect::GetTypeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 87 · prototype

```
const char * FbxCachedEffect::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816007"></a>

## FbxCachedEffect::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 88 · prototype

```
FbxStringList FbxCachedEffect::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816008"></a>

## FbxCachedEffect::ClearCacheConnections

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 91 · prototype

```
void FbxCachedEffect::ClearCacheConnections()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816009"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 96 · function

```
EFbxType FbxTypeOf(const FbxCachedEffect::ECategory &)
```

AST · строки 96–96

```
96 Возвращает eFbxEnum
```

<a id="sym-1816010"></a>

## FbxCamera::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 36 · prototype

```
FbxCamera::FBXSDK_OBJECT_DECLARE(FbxCamera,FbxNodeAttribute)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816011"></a>

## FbxCamera::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 40 · prototype

```
FbxNodeAttribute::EType FbxCamera::GetAttributeType() const
```

Комментарий исходника

```
! Return the type of node attribute which is EType::eCamera.
```

<a id="sym-1816012"></a>

## FbxCamera::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 43 · prototype

```
void FbxCamera::Reset()
```

Комментарий исходника

```
! Reset the camera to default values.
```

<a id="sym-1816013"></a>

## FbxCamera::SetFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 90 · prototype

```
void FbxCamera::SetFormat(EFormat pFormat)
```

Комментарий исходника

```
Set the camera format.
\param pFormat     The camera format identifier.
\remarks           Changing the camera format sets the camera aspect
                   ratio mode to eFixedResolution and modifies the aspect width
                   size, height size, and pixel ratio accordingly.
```

<a id="sym-1816014"></a>

## FbxCamera::GetFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 95 · prototype

```
EFormat FbxCamera::GetFormat() const
```

Комментарий исходника

```
Get the camera format.
\return     The current camera format identifier.
```

<a id="sym-1816015"></a>

## FbxCamera::SetAspect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 116 · prototype

```
void FbxCamera::SetAspect(EAspectRatioMode pRatioMode,double pWidth,double pHeight)
```

Комментарий исходника

```
Set the camera's aspect ratio mode.
\param pRatioMode     Camera's aspect ratio mode.
\param pWidth         Camera's aspect width, must be a positive value.
\param pHeight        Camera's aspect height, must be a positive value.
\remarks              Changing the camera aspect sets the camera format to eCustomFormat.
\see EAspectRatioMode.
```

<a id="sym-1816016"></a>

## FbxCamera::GetAspectRatioMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 121 · prototype

```
EAspectRatioMode FbxCamera::GetAspectRatioMode() const
```

Комментарий исходника

```
Get the camera aspect ratio mode.
\return     The current aspect ratio mode.
```

<a id="sym-1816017"></a>

## FbxCamera::SetPixelRatio

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 128 · prototype

```
void FbxCamera::SetPixelRatio(double pRatio)
```

Комментарий исходника

```
Set the pixel ratio.
\param pRatio     The pixel ratio value.
\remarks          The value must be a positive number. Comprised between 0.05 and 20.0. Values
                  outside these limits will be clamped. Changing the pixel ratio sets the camera format to eCustomFormat.
```

<a id="sym-1816018"></a>

## FbxCamera::GetPixelRatio

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 133 · prototype

```
double FbxCamera::GetPixelRatio() const
```

Комментарий исходника

```
Get the pixel ratio.
\return     The current camera's pixel ratio value.
```

<a id="sym-1816019"></a>

## FbxCamera::SetNearPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 142 · prototype

```
void FbxCamera::SetNearPlane(double pDistance)
```

Комментарий исходника

```
Set the near plane distance from the camera.
The near plane is the minimum distance to render a scene on the camera display.
A synonym for the near plane is "front clipping plane".
\param pDistance     The near plane distance value.
\remarks             The near plane value is limited to the range [0.001, 600000.0] and
                     must be inferior to the far plane value.
```

<a id="sym-1816020"></a>

## FbxCamera::GetNearPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 149 · prototype

```
double FbxCamera::GetNearPlane() const
```

Комментарий исходника

```
Get the near plane distance from the camera.
The near plane is the minimum distance to render a scene on the camera display.
A synonym for the near plane is "front clipping plane".
\return     The near plane value.
```

<a id="sym-1816021"></a>

## FbxCamera::SetFarPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 158 · prototype

```
void FbxCamera::SetFarPlane(double pDistance)
```

Комментарий исходника

```
Set the far plane distance from camera.
The far plane is the maximum distance to render a scene on the camera display.
A synonym for the far plane is "back clipping plane".
\param pDistance     The far plane distance value.
\remarks             The far plane value is limited to the range [0.001, 600000.0] and
                     must be superior to the near plane value.
```

<a id="sym-1816022"></a>

## FbxCamera::GetFarPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 165 · prototype

```
double FbxCamera::GetFarPlane() const
```

Комментарий исходника

```
Get the far plane distance from camera.
The far plane is the maximum distance to render a scene on the camera display.
A synonym for the far plane is "back clipping plane".
\return     The far plane value.
```

<a id="sym-1816023"></a>

## FbxCamera::SetApertureFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 204 · prototype

```
void FbxCamera::SetApertureFormat(EApertureFormat pFormat)
```

Комментарий исходника

```
Set the camera aperture format.
\param pFormat     The camera aperture format identifier.
\remarks           Changing the aperture format modifies the aperture width, height, and squeeze ratio accordingly.
```

<a id="sym-1816024"></a>

## FbxCamera::GetApertureFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 209 · prototype

```
EApertureFormat FbxCamera::GetApertureFormat() const
```

Комментарий исходника

```
Get the camera aperture format.
\return     The camera's current aperture format identifier.
```

<a id="sym-1816025"></a>

## FbxCamera::SetApertureMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 227 · prototype

```
void FbxCamera::SetApertureMode(EApertureMode pMode)
```

Комментарий исходника

```
Set the camera aperture mode.
\param pMode     The camera aperture mode identifier.
```

<a id="sym-1816026"></a>

## FbxCamera::GetApertureMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 232 · prototype

```
EApertureMode FbxCamera::GetApertureMode() const
```

Комментарий исходника

```
Get the camera aperture mode.
\return     The camera's current aperture mode identifier.
```

<a id="sym-1816027"></a>

## FbxCamera::SetApertureWidth

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 239 · prototype

```
void FbxCamera::SetApertureWidth(double pWidth)
```

Комментарий исходника

```
Set the camera aperture width in inches.
\param pWidth     The aperture width value.
\remarks          Must be a positive value. The minimum accepted value is 0.0001.
                  Changing the aperture width sets the camera aperture format to eCustomFormat.
```

<a id="sym-1816028"></a>

## FbxCamera::GetApertureWidth

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 244 · prototype

```
double FbxCamera::GetApertureWidth() const
```

Комментарий исходника

```
Get the camera aperture width in inches.
\return     The camera's current aperture width value in inches.
```

<a id="sym-1816029"></a>

## FbxCamera::SetApertureHeight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 251 · prototype

```
void FbxCamera::SetApertureHeight(double pHeight)
```

Комментарий исходника

```
Set the camera aperture height in inches.
\param pHeight     The aperture height value.
\remarks           Must be a positive value. The minimum accepted value is 0.0001.
                   Changing the aperture height sets the camera aperture format to eCustomFormat.
```

<a id="sym-1816030"></a>

## FbxCamera::GetApertureHeight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 256 · prototype

```
double FbxCamera::GetApertureHeight() const
```

Комментарий исходника

```
Get the camera aperture height in inches.
\return     The camera's current aperture height value in inches.
```

<a id="sym-1816031"></a>

## FbxCamera::SetSqueezeRatio

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 263 · prototype

```
void FbxCamera::SetSqueezeRatio(double pRatio)
```

Комментарий исходника

```
Set the squeeze ratio.
\param pRatio      The squeeze ratio value.
\remarks           Must be a positive value. The minimum accepted value is 0.0001.
                   Changing the squeeze ratio sets the camera aperture format to eCustomFormat.
```

<a id="sym-1816032"></a>

## FbxCamera::GetSqueezeRatio

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 268 · prototype

```
double FbxCamera::GetSqueezeRatio() const
```

Комментарий исходника

```
Get the camera squeeze ratio.
\return     The camera's current squeeze ratio value.
```

<a id="sym-1816033"></a>

## FbxCamera::ComputeFieldOfView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 293 · prototype

```
double FbxCamera::ComputeFieldOfView(double pFocalLength) const
```

Комментарий исходника

```
Compute the angle of view based on the given focal length, the aperture width, and aperture height.
\param pFocalLength     The focal length in millimeters.
\return                 The computed angle of view in degrees.
\remark					If aperture mode is not vertical, horizontal is assumed.
```

<a id="sym-1816034"></a>

## FbxCamera::ComputeFocalLength

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 300 · prototype

```
double FbxCamera::ComputeFocalLength(double pAngleOfView) const
```

Комментарий исходника

```
Compute the focal length based on the given angle of view, the aperture width, and aperture height.
\param pAngleOfView     The angle of view in degrees.
\return                 The computed focal length in millimeters.
\remark					If aperture mode is not vertical, horizontal is assumed.
```

<a id="sym-1816035"></a>

## FbxCamera::SetBackgroundFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 334 · prototype

```
void FbxCamera::SetBackgroundFileName(const char * pFileName)
```

Комментарий исходника

```
Set the associated background image file.
\param pFileName     The path of the background image file.
\remarks             The background image file name must be valid.
\remarks             This method is still provided just for legacy files (Fbx version 5.0 and earlier)
                     and must not be used in any other cases.
```

<a id="sym-1816036"></a>

## FbxCamera::GetBackgroundFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 341 · prototype

```
const char * FbxCamera::GetBackgroundFileName() const
```

Комментарий исходника

```
Get the background image file name.
\return     Pointer to the background filename string or \c NULL if not set.
\remarks             This method is still provided just for legacy files (Fbx version 5.0 and earlier)
                     and must not be used in any other cases.
```

<a id="sym-1816037"></a>

## FbxCamera::SetBackgroundMediaName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 349 · prototype

```
void FbxCamera::SetBackgroundMediaName(const char * pFileName)
```

Комментарий исходника

```
Set the media name associated to the background image file.
\param pFileName     The media name of the background image file.
\remarks             The media name is a unique name used to identify the background image file.
\remarks             This method is still provided just for legacy files (Fbx version 5.0 and earlier)
                     and must not be used in any other cases.
```

<a id="sym-1816038"></a>

## FbxCamera::GetBackgroundMediaName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 356 · prototype

```
const char * FbxCamera::GetBackgroundMediaName() const
```

Комментарий исходника

```
Get the media name associated to the background image file.
\return     Pointer to the media name string or \c NULL if not set.
\remarks             This method is still provided just for legacy files (Fbx version 5.0 and earlier)
                     and must not be used in any other cases.
```

<a id="sym-1816039"></a>

## FbxCamera::SetForegroundFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 364 · prototype

```
void FbxCamera::SetForegroundFileName(const char * pFileName)
```

Комментарий исходника

```
Set the associated foreground image file.
\param pFileName     The path of the foreground image file.
\remarks             The foreground image file name must be valid.
\remarks             This method is still provided just for legacy files (Fbx version 5.0 and earlier)
                     and must not be used in any other cases.
```

<a id="sym-1816040"></a>

## FbxCamera::GetForegroundFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 371 · prototype

```
const char * FbxCamera::GetForegroundFileName() const
```

Комментарий исходника

```
Get the foreground image file name.
\return     Pointer to the foreground filename string or \c NULL if not set.
\remarks             This method is still provided just for legacy files (Fbx version 5.0 and earlier)
                     and must not be used in any other cases.
```

<a id="sym-1816041"></a>

## FbxCamera::SetForegroundMediaName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 379 · prototype

```
void FbxCamera::SetForegroundMediaName(const char * pFileName)
```

Комментарий исходника

```
Set the media name associated to the foreground image file.
\param pFileName     The media name of the foreground image file.
\remarks             The media name is a unique name used to identify the foreground image file.
\remarks             This method is still provided just for legacy files (Fbx version 5.0 and earlier)
                     and must not be used in any other cases.
```

<a id="sym-1816042"></a>

## FbxCamera::GetForegroundMediaName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 386 · prototype

```
const char * FbxCamera::GetForegroundMediaName() const
```

Комментарий исходника

```
Get the media name associated to the foreground image file.
\return     Pointer to the media name string or \c NULL if not set.
\remarks             This method is still provided just for legacy files (Fbx version 5.0 and earlier)
                     and must not be used in any other cases.
```

<a id="sym-1816043"></a>

## FbxCamera::SetBackgroundAlphaTreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 402 · prototype

```
void FbxCamera::SetBackgroundAlphaTreshold(double pThreshold)
```

Комментарий исходника

```
Set front plate matte threshold.
\param pThreshold     Threshold value on a range from 0.0 to 1.0.
\remarks              This option is only relevant if the image plate drawing mode is set to ePlateForeground or ePlateBackAndFront.
```

<a id="sym-1816044"></a>

## FbxCamera::GetBackgroundAlphaTreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 408 · prototype

```
double FbxCamera::GetBackgroundAlphaTreshold() const
```

Комментарий исходника

```
Get front plate matte threshold.
\return      Threshold value on a range from 0.0 to 1.0.
\remarks     This option is only relevant if the image plate drawing mode is set to ePlateForeground or ePlateBackAndFront.
```

<a id="sym-1816045"></a>

## FbxCamera::SetBackPlateFitImage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 414 · prototype

```
void FbxCamera::SetBackPlateFitImage(bool pFitImage)
```

Комментарий исходника

```
Change the back plate fit image flag.
If this flag is on, scale the back plate image to fit on the back plane. 
\param pFitImage    New value for the BackPlateFitImage property.
```

<a id="sym-1816046"></a>

## FbxCamera::GetBackPlateFitImage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 420 · prototype

```
bool FbxCamera::GetBackPlateFitImage() const
```

Комментарий исходника

```
Get the current back plate image flag.
If this flag is on, scale the back plate image to fit on the back plane. 
\return             The value of the BackPlateFitImage property.
```

<a id="sym-1816047"></a>

## FbxCamera::SetBackPlateCrop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 427 · prototype

```
void FbxCamera::SetBackPlateCrop(bool pCrop)
```

Комментарий исходника

```
Change the back plate crop flag.
If this flag is on, crop the back plate image to fit on the back plane. 
If the image is smaller than the plane, this flag has no effect.
\param pCrop          New value for the BackPlateCrop property.
```

<a id="sym-1816048"></a>

## FbxCamera::GetBackPlateCrop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 434 · prototype

```
bool FbxCamera::GetBackPlateCrop() const
```

Комментарий исходника

```
Get the current back plate crop flag.
If this flag is on, crop the back plate image to fit on the back plane. 
If the image is smaller than the plane, this flag has no effect.
\return               The value of the BackPlateCrop property.
```

<a id="sym-1816049"></a>

## FbxCamera::SetBackPlateCenter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 440 · prototype

```
void FbxCamera::SetBackPlateCenter(bool pCenter)
```

Комментарий исходника

```
Change the back plate center flag.
If this flag is on, center the back plate image on the back plane.
\param pCenter        New value for the BackPlateCenter property.
```

<a id="sym-1816050"></a>

## FbxCamera::GetBackPlateCenter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 446 · prototype

```
bool FbxCamera::GetBackPlateCenter() const
```

Комментарий исходника

```
Get the current back plate center flag.
If this flag is on, center the back plate image on the back plane.
\return               The value of the BackPlateCenter property.
```

<a id="sym-1816051"></a>

## FbxCamera::SetBackPlateKeepRatio

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 453 · prototype

```
void FbxCamera::SetBackPlateKeepRatio(bool pKeepRatio)
```

Комментарий исходника

```
Change the back plate keep ratio flag.
If this flag is on, keep the aspect ratio of the back plate image. 
Turn on both the keep ration flag and the fit image flag to scale the back plate image proportionately.
\param pKeepRatio     New value for the BackPlateKeepRatio property.
```

<a id="sym-1816052"></a>

## FbxCamera::GetBackPlateKeepRatio

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 460 · prototype

```
bool FbxCamera::GetBackPlateKeepRatio() const
```

Комментарий исходника

```
Get the current back plate keep ratio flag.
If this flag is on, keep the aspect ratio of the back plate image. 
Turn on both the keep ration flag and the fit image flag to scale the back plate image proportionately.
\return               The value of the BackPlateKeepRatio property.
```

<a id="sym-1816053"></a>

## FbxCamera::SetShowFrontPlate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 467 · prototype

```
void FbxCamera::SetShowFrontPlate(bool pEnable)
```

Комментарий исходника

```
Enable or disable the display of the texture without the need to disconnect it from its plate.
\param pEnable     If \c true the texture is displayed, \c false otherwise.
\remarks           It is the responsibility of the client application to perform the required tasks according to the state
                   of this flag.
```

<a id="sym-1816054"></a>

## FbxCamera::GetShowFrontPlate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 474 · prototype

```
bool FbxCamera::GetShowFrontPlate() const
```

Комментарий исходника

```
Get the current state of the flag to display the front plate or not.
\return            \c true if show front plate is enabled, otherwise \c false.
\remarks           It is the responsibility of the client application to perform the required tasks according to the state
                   of this flag.
```

<a id="sym-1816055"></a>

## FbxCamera::SetFrontPlateFitImage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 480 · prototype

```
void FbxCamera::SetFrontPlateFitImage(bool pFrontPlateFitImage)
```

Комментарий исходника

```
Change the front plate fit image flag.
If this flag is on, scale the front plate image to fit on the front plane. 
\param pFrontPlateFitImage	  New value for the FrontPlateFitImage property.
```

<a id="sym-1816056"></a>

## FbxCamera::GetFrontPlateFitImage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 486 · prototype

```
bool FbxCamera::GetFrontPlateFitImage() const
```

Комментарий исходника

```
Get the current front plate fit image flag.
If this flag is on, scale the front plate image to fit on the front plane. 
\return               The value of the BackPlateFitImage property.
```

<a id="sym-1816057"></a>

## FbxCamera::SetFrontPlateCrop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 493 · prototype

```
void FbxCamera::SetFrontPlateCrop(bool pFrontPlateCrop)
```

Комментарий исходника

```
Change the front plate crop flag.
If this flag is on, crop the front plate image to fit on the front plane. 
If the image is smaller than the plane, this flag has no effect.
\param pFrontPlateCrop          New value for the FrontPlateCrop property.
```

<a id="sym-1816058"></a>

## FbxCamera::GetFrontPlateCrop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 500 · prototype

```
bool FbxCamera::GetFrontPlateCrop() const
```

Комментарий исходника

```
Get the current front plate crop flag.
If this flag is on, crop the front plate image to fit on the front plane. 
If the image is smaller than the plane, this flag has no effect.
\return               The value of the FrontPlateCrop property.
```

<a id="sym-1816059"></a>

## FbxCamera::SetFrontPlateCenter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 506 · prototype

```
void FbxCamera::SetFrontPlateCenter(bool pFrontPlateCenter)
```

Комментарий исходника

```
Change the front plate center flag.
If this flag is on, center the front plate image on the front plane.
\param pFrontPlateCenter		  New value for the FrontPlateCenter property.
```

<a id="sym-1816060"></a>

## FbxCamera::GetFrontPlateCenter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 512 · prototype

```
bool FbxCamera::GetFrontPlateCenter() const
```

Комментарий исходника

```
Get the current front plate center flag.
If this flag is on, center the front plate image on the front plane.
\return               The value of the FrontPlateCenter property.
```

<a id="sym-1816061"></a>

## FbxCamera::SetFrontPlateKeepRatio

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 519 · prototype

```
void FbxCamera::SetFrontPlateKeepRatio(bool pFrontPlateKeepRatio)
```

Комментарий исходника

```
Change the front plate keep ratio flag.
If this flag is on, keep the aspect ratio of the front plate image. 
Turn on both the keep ration flag and the fit image flag to scale the front plate image proportionately.
\param pFrontPlateKeepRatio     New value for the FrontPlateKeepRatio property.
```

<a id="sym-1816062"></a>

## FbxCamera::GetFrontPlateKeepRatio

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 526 · prototype

```
bool FbxCamera::GetFrontPlateKeepRatio() const
```

Комментарий исходника

```
Get the current front plate keep ratio flag.
If this flag is on, keep the aspect ratio of the front plate image. 
Turn on both the keep ration flag and the fit image flag to scale the front plate image proportionately.
\return               The value of the FrontPlateKeepRatio property.
```

<a id="sym-1816063"></a>

## FbxCamera::SetForegroundOpacity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 531 · prototype

```
void FbxCamera::SetForegroundOpacity(double pOpacity)
```

Комментарий исходника

```
Set the front plate opacity value.
\param pOpacity       New value for the ForegroundOpacity property.
```

<a id="sym-1816064"></a>

## FbxCamera::GetForegroundOpacity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 536 · prototype

```
double FbxCamera::GetForegroundOpacity() const
```

Комментарий исходника

```
Get the front plate opacity value.
\return               The value of the ForegroundOpacity property.
```

<a id="sym-1816065"></a>

## FbxCamera::SetForegroundTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 541 · prototype

```
void FbxCamera::SetForegroundTexture(FbxTexture * pTexture)
```

Комментарий исходника

```
Attach the texture to the front plate.
\param pTexture       The pointer to the texture to attach.
```

<a id="sym-1816066"></a>

## FbxCamera::GetForegroundTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 546 · prototype

```
FbxTexture * FbxCamera::GetForegroundTexture() const
```

Комментарий исходника

```
Get the texture connected to the front plate.
\return     A pointer to the texture attached to front plate.
```

<a id="sym-1816067"></a>

## FbxCamera::SetBackPlaneDistanceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 560 · prototype

```
void FbxCamera::SetBackPlaneDistanceMode(EFrontBackPlaneDistanceMode pMode)
```

Комментарий исходника

```
Set the back plane distance mode.
\param pMode    The back plane distance mode to set.
```

<a id="sym-1816068"></a>

## FbxCamera::GetBackPlaneDistanceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 565 · prototype

```
EFrontBackPlaneDistanceMode FbxCamera::GetBackPlaneDistanceMode() const
```

Комментарий исходника

```
Get the back plane distance mode.
\return     Return the back plane distance mode.
```

<a id="sym-1816069"></a>

## FbxCamera::SetFrontPlaneDistance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 573 · prototype

```
void FbxCamera::SetFrontPlaneDistance(double pDistance)
```

Комментарий исходника

```
Set the front plane distance from the camera. The the absolute position of the plane must be calculated
by taking into consideration of the FrontPlaneDistanceMode.
\param pDistance    The front plane distance value.
\remarks			It is the responsibility of the client application to ensure that this plane position is 
                    within the frustum boundaries.
```

<a id="sym-1816070"></a>

## FbxCamera::GetFrontPlaneDistance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 578 · prototype

```
double FbxCamera::GetFrontPlaneDistance() const
```

Комментарий исходника

```
Get the front plane distance value.
\return double      The front plane distance value.
```

<a id="sym-1816071"></a>

## FbxCamera::SetFrontPlaneDistanceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 583 · prototype

```
void FbxCamera::SetFrontPlaneDistanceMode(EFrontBackPlaneDistanceMode pMode)
```

Комментарий исходника

```
Set the front plane distance mode.
\param pMode        The front plane distance mode to set.
```

<a id="sym-1816072"></a>

## FbxCamera::GetFrontPlaneDistanceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 588 · prototype

```
EFrontBackPlaneDistanceMode FbxCamera::GetFrontPlaneDistanceMode() const
```

Комментарий исходника

```
Get the front plane distance mode flag.
\return     The front plane distance mode.
```

<a id="sym-1816073"></a>

## FbxCamera::SetViewFrustumFrontPlaneMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 603 · prototype

```
void FbxCamera::SetViewFrustumFrontPlaneMode(EFrontBackPlaneDisplayMode pMode)
```

Комментарий исходника

```
Set the front plane display mode. This mode can be used by the client application to
decide under which circumstance the front plane should be drawn in the viewport.
\param pMode        The front/back plane display mode.
```

<a id="sym-1816074"></a>

## FbxCamera::GetViewFrustumFrontPlaneMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 608 · prototype

```
EFrontBackPlaneDisplayMode FbxCamera::GetViewFrustumFrontPlaneMode() const
```

Комментарий исходника

```
Get the front plane display mode.
\return     The front/back plane display mode.
```

<a id="sym-1816075"></a>

## FbxCamera::SetViewFrustumBackPlaneMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 614 · prototype

```
void FbxCamera::SetViewFrustumBackPlaneMode(EFrontBackPlaneDisplayMode pMode)
```

Комментарий исходника

```
Set the back plane display mode. This mode can be used by the client application to
decide under which circumstance the back plane should be drawn in the viewport.
\param pMode        The front/back plane display mode.
```

<a id="sym-1816076"></a>

## FbxCamera::GetViewFrustumBackPlaneMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 619 · prototype

```
EFrontBackPlaneDisplayMode FbxCamera::GetViewFrustumBackPlaneMode() const
```

Комментарий исходника

```
Get the back plane display mode.
\return     The front/back plane display mode.
```

<a id="sym-1816077"></a>

## FbxCamera::SetViewCameraInterest

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 633 · prototype

```
void FbxCamera::SetViewCameraInterest(bool pEnable)
```

Комментарий исходника

```
Change the camera interest visibility flag.
\param pEnable     Set to \c true if the camera interest is shown, \c false otherwise.
```

<a id="sym-1816078"></a>

## FbxCamera::GetViewCameraInterest

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 638 · prototype

```
bool FbxCamera::GetViewCameraInterest() const
```

Комментарий исходника

```
Get current visibility state of the camera interest.
\return     \c true if the camera interest is shown, or \c false if hidden.
```

<a id="sym-1816079"></a>

## FbxCamera::SetViewNearFarPlanes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 643 · prototype

```
void FbxCamera::SetViewNearFarPlanes(bool pEnable)
```

Комментарий исходника

```
Change the camera near and far planes visibility flag.
\param pEnable      Set to \c true if the near and far planes are shown, \c false otherwise.
```

<a id="sym-1816080"></a>

## FbxCamera::GetViewNearFarPlanes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 648 · prototype

```
bool FbxCamera::GetViewNearFarPlanes() const
```

Комментарий исходника

```
Get current visibility state of the camera near and far planes.
\return     \c true if the near and far planes are shown, \c false otherwise.
```

<a id="sym-1816081"></a>

## FbxCamera::EvaluatePosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 711 · prototype

```
FbxVector4 FbxCamera::EvaluatePosition(const FbxTime & pTime=FBXSDK_TIME_ZERO) const
```

Комментарий исходника

```
Evaluate the camera position (eye).
\param pTime The time at which the camera should be evaluated.
\return The camera position evaluated from property value and animation.
```

<a id="sym-1816082"></a>

## FbxCamera::EvaluateLookAtPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 716 · prototype

```
FbxVector4 FbxCamera::EvaluateLookAtPosition(const FbxTime & pTime=FBXSDK_TIME_ZERO) const
```

Комментарий исходника

```
Evaluate the camera target position (look at).
\param pTime The time at which the camera should be evaluated.
\return The camera target position evaluated from property value and animation.
```

<a id="sym-1816083"></a>

## FbxCamera::EvaluateUpDirection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 723 · prototype

```
FbxVector4 FbxCamera::EvaluateUpDirection(const FbxVector4 & pCameraPosition,const FbxVector4 & pLookAtPosition,const FbxTime & pTime=FBXSDK_TIME_ZERO) const
```

Комментарий исходника

```
Evaluate the camera up direction, taking target up objects into consideration.
\param pCameraPosition The camera current position. You can retrieve this with FbxCamera::EvaluatePosition().
\param pLookAtPosition The camera target position. you can retrieve this with FbxCamera::EvaluateLookAtPosition().
\param pTime The time at which the camera should be evaluated.
\return The camera up direction vector based on provided information.
```

<a id="sym-1816084"></a>

## FbxCamera::ComputeProjectionMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 730 · prototype

```
FbxMatrix FbxCamera::ComputeProjectionMatrix(const int pWidth,const int pHeight,const bool pVerticalFOV=true) const
```

Комментарий исходника

```
Compute the camera projection matrix.
\param pWidth The width of the output frame.
\param pHeight The height of the output frame.
\param pVerticalFOV Calculate FOV vertically (based on height) if true or horizontally (based on width) if false (Note: Only applicable in perspective proj).
\return The camera projection matrix, or the default identity matrix in case of wrong camera parameters.
```

<a id="sym-1816085"></a>

## FbxCamera::IsBoundingBoxInView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 738 · prototype

```
bool FbxCamera::IsBoundingBoxInView(const FbxMatrix & pWorldToScreen,const FbxMatrix & pWorldToCamera,const FbxVector4 pPoints[8]) const
```

Комментарий исходника

```
Determine if the given bounding box is in the camera's view. The input points do not need to be ordered in any particular way.
\param pWorldToScreen The world to screen transformation. Please refer to FbxCamera::ComputeWorldToScreen.
\param pWorldToCamera The world to camera transformation. Inverse of the matrix returned from FbxAnimEvaluator::GetNodeGlobalTransform is suitable.
Please refer to FbxScene::GetEvaluator and FbxAnimEvaluator::GetNodeGlobalTransform.
\param pPoints 8 corners of the bounding box.
\return \c true if any of the given points are in the camera's view, \c false otherwise.
```

<a id="sym-1816086"></a>

## FbxCamera::IsPointInView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 746 · prototype

```
bool FbxCamera::IsPointInView(const FbxMatrix & pWorldToScreen,const FbxMatrix & pWorldToCamera,const FbxVector4 & pPoint) const
```

Комментарий исходника

```
Determine if the given 3d point is in the camera's view. 
\param pWorldToScreen The world to screen transformation. Please refer to FbxCamera::ComputeWorldToScreen.
\param pWorldToCamera The world to camera transformation. Inverse of the matrix returned from FbxAnimEvaluator::GetNodeGlobalTransform is suitable.
Please refer to FbxScene::GetEvaluator and FbxAnimEvaluator::GetNodeGlobalTransform.
\param pPoint World-space point to test.
\return \c true if the given point is in the camera's view, \c false otherwise.
```

<a id="sym-1816087"></a>

## FbxCamera::ComputeWorldToScreen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 753 · prototype

```
FbxMatrix FbxCamera::ComputeWorldToScreen(int pPixelWidth,int pPixelHeight,const FbxAMatrix & pWorldToCamera) const
```

Комментарий исходника

```
Compute world space to screen space transformation matrix.
\param pPixelHeight The pixel height of the output image.
\param pPixelWidth The pixel height of the output image.
\param pWorldToCamera The world to camera affine transformation matrix.
\return The world to screen space matrix, or the identity matrix on error.
```

<a id="sym-1816088"></a>

## FbxCamera::ComputeScreenToWorld

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 762 · prototype

```
FbxVector4 FbxCamera::ComputeScreenToWorld(float pX,float pY,float pWidth,float pHeight,const FbxTime & pTime=FBXSDK_TIME_INFINITE) const
```

Комментарий исходника

```
Compute screen space to world space ray direction.
\param pX The horizontal screen coordinate.
\param pY The vertical screen coordinate.
\param pWidth The width of the viewport in pixels.
\param pHeight The height of the viewport in pixels.
\param pTime The time to use to evaluate the camera's view matrix.
\return a normalized vector corresponding to the ray direction.
```

<a id="sym-1816089"></a>

## FbxCamera::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1859 · prototype

```
FbxObject & FbxCamera::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816090"></a>

## FbxCamera::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1862 · prototype

```
void FbxCamera::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816091"></a>

## FbxCamera::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1863 · prototype

```
FbxStringList FbxCamera::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816092"></a>

## FbxCamera::ComputePixelRatio

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1866 · prototype

```
double FbxCamera::ComputePixelRatio(FbxUInt pWidth,FbxUInt pHeight,double pScreenRatio=1.3333333333)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816093"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1880 · function

```
EFbxType FbxTypeOf(const FbxCamera::EAntialiasingMethod &)
```

AST · строки 1880–1880

```
1880 Возвращает eFbxEnum
```

<a id="sym-1816094"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1881 · function

```
EFbxType FbxTypeOf(const FbxCamera::EApertureFormat &)
```

AST · строки 1881–1881

```
1881 Возвращает eFbxEnum
```

<a id="sym-1816095"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1882 · function

```
EFbxType FbxTypeOf(const FbxCamera::EApertureMode &)
```

AST · строки 1882–1882

```
1882 Возвращает eFbxEnum
```

<a id="sym-1816096"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1883 · function

```
EFbxType FbxTypeOf(const FbxCamera::EAspectRatioMode &)
```

AST · строки 1883–1883

```
1883 Возвращает eFbxEnum
```

<a id="sym-1816097"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1884 · function

```
EFbxType FbxTypeOf(const FbxCamera::EFrontBackPlaneDisplayMode &)
```

AST · строки 1884–1884

```
1884 Возвращает eFbxEnum
```

<a id="sym-1816098"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1885 · function

```
EFbxType FbxTypeOf(const FbxCamera::EFrontBackPlaneDistanceMode &)
```

AST · строки 1885–1885

```
1885 Возвращает eFbxEnum
```

<a id="sym-1816099"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1886 · function

```
EFbxType FbxTypeOf(const FbxCamera::EPlateDrawingMode &)
```

AST · строки 1886–1886

```
1886 Возвращает eFbxEnum
```

<a id="sym-1816100"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1887 · function

```
EFbxType FbxTypeOf(const FbxCamera::EFocusDistanceSource &)
```

AST · строки 1887–1887

```
1887 Возвращает eFbxEnum
```

<a id="sym-1816101"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1888 · function

```
EFbxType FbxTypeOf(const FbxCamera::EFormat &)
```

AST · строки 1888–1888

```
1888 Возвращает eFbxEnum
```

<a id="sym-1816102"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1889 · function

```
EFbxType FbxTypeOf(const FbxCamera::EGateFit &)
```

AST · строки 1889–1889

```
1889 Возвращает eFbxEnum
```

<a id="sym-1816103"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1890 · function

```
EFbxType FbxTypeOf(const FbxCamera::EProjectionType &)
```

AST · строки 1890–1890

```
1890 Возвращает eFbxEnum
```

<a id="sym-1816104"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1891 · function

```
EFbxType FbxTypeOf(const FbxCamera::ERenderOptionsUsageTime &)
```

AST · строки 1891–1891

```
1891 Возвращает eFbxEnum
```

<a id="sym-1816105"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1892 · function

```
EFbxType FbxTypeOf(const FbxCamera::ESafeAreaStyle &)
```

AST · строки 1892–1892

```
1892 Возвращает eFbxEnum
```

<a id="sym-1816106"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1893 · function

```
EFbxType FbxTypeOf(const FbxCamera::ESamplingType &)
```

AST · строки 1893–1893

```
1893 Возвращает eFbxEnum
```

<a id="sym-1816107"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamera.h, строка 1894 · function

```
EFbxType FbxTypeOf(const FbxCamera::EFilmRollOrder &)
```

AST · строки 1894–1894

```
1894 Возвращает eFbxEnum
```

<a id="sym-1816108"></a>

## FbxCameraStereo::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 32 · prototype

```
FbxCameraStereo::FBXSDK_OBJECT_DECLARE(FbxCameraStereo,FbxCamera)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816109"></a>

## FbxCameraStereo::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 36 · prototype

```
FbxNodeAttribute::EType FbxCameraStereo::GetAttributeType() const
```

Комментарий исходника

```
! Return the type of node attribute which is EType::eCameraStereo.
```

<a id="sym-1816110"></a>

## FbxCameraStereo::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 39 · prototype

```
void FbxCameraStereo::Reset()
```

Комментарий исходника

```
! Reset the stereo camera to default values.
```

<a id="sym-1816111"></a>

## FbxCameraStereo::GetLeftCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 56 · prototype

```
FbxCamera * FbxCameraStereo::GetLeftCamera() const
```

Комментарий исходника

```
Get the left camera which connect to property LeftCamera.
\return   A pointer to FbxCamera.
\remarks  Current FbxCameraStereo should work with two FbxCamera, left camera and right camera.
Use this method to get the left camera.
```

<a id="sym-1816112"></a>

## FbxCameraStereo::GetRightCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 63 · prototype

```
FbxCamera * FbxCameraStereo::GetRightCamera() const
```

Комментарий исходника

```
Get the right camera which connect to property RightCamera.
\return   A pointer to FbxCamera.
\remarks  Current FbxCameraStereo should work with two FbxCamera, left camera and right camera.
Use this method to get the right camera.
```

<a id="sym-1816113"></a>

## FbxCameraStereo::SetLeftCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 71 · prototype

```
bool FbxCameraStereo::SetLeftCamera(FbxCamera * pCamera)
```

Комментарий исходника

```
Set the left camera, connect property LeftCamera to pCamera.
\param pCamera The camera to set.
\return        \c true if it's successful, \c false otherwise.
\remarks Current FbxCameraStereo should work with two FbxCamera, left camera and right camera.
Use this method to set the left camera.
```

<a id="sym-1816114"></a>

## FbxCameraStereo::SetRightCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 79 · prototype

```
bool FbxCameraStereo::SetRightCamera(FbxCamera * pCamera)
```

Комментарий исходника

```
Set the right camera, connect property RightCamera to pCamera.
\param pCamera The camera to set.
\return        \c true if it's successful, \c false otherwise.
\remarks Current FbxCameraStereo should work with two FbxCamera, left camera and right camera.
Use this method to set the right camera.
```

<a id="sym-1816115"></a>

## FbxCameraStereo::GetLeftCameraLocalMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 85 · prototype

```
FbxAMatrix FbxCameraStereo::GetLeftCameraLocalMatrix() const
```

Комментарий исходника

```
Get the local transformation matrix of left camera.
\return The local transformation matrix of left camera.
\remarks Use this method to reevaluate the local transformation of left camera.
```

<a id="sym-1816116"></a>

## FbxCameraStereo::GetLeftCameraGlobalMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 91 · prototype

```
FbxAMatrix FbxCameraStereo::GetLeftCameraGlobalMatrix() const
```

Комментарий исходника

```
Get the global matrix of left camera.
\return The global transformation matrix of left camera.
\remarks Use this method to reevaluate the global transformation of left camera.
```

<a id="sym-1816117"></a>

## FbxCameraStereo::GetRightCameraLocalMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 97 · prototype

```
FbxAMatrix FbxCameraStereo::GetRightCameraLocalMatrix() const
```

Комментарий исходника

```
Get the local transformation matrix of right camera.
\return The local transformation matrix of right camera..
\remarks Use this method to reevaluate the local transformation of right camera.
```

<a id="sym-1816118"></a>

## FbxCameraStereo::GetRightCameraGlobalMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 103 · prototype

```
FbxAMatrix FbxCameraStereo::GetRightCameraGlobalMatrix() const
```

Комментарий исходника

```
Get the global transformation matrix of right camera.
\return The global transformation matrix of right camera.
\remarks Use this method to reevaluate the global transformation of right camera.
```

<a id="sym-1816119"></a>

## FbxCameraStereo::ReevaluateLeftCameraFilmOffsetX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 110 · prototype

```
double FbxCameraStereo::ReevaluateLeftCameraFilmOffsetX() const
```

Комментарий исходника

```
Reevaluate the FilmOffsetX of left camera.
It's computed through stereo camera properties.
\return Current FilmOffsetX value.
\remarks This method does not set the FilmOffsetX of left camera.
```

<a id="sym-1816120"></a>

## FbxCameraStereo::ReevaluateRightCameraFilmOffsetX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 117 · prototype

```
double FbxCameraStereo::ReevaluateRightCameraFilmOffsetX() const
```

Комментарий исходника

```
Reevaluate the FilmOffsetX of right camera.
It's computed through stereo camera properties.
\return Current FilmOffsetX value.
\remarks this method does not set the FilmOffsetX of right camera
```

<a id="sym-1816121"></a>

## FbxCameraStereo::ConnectProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 228 · prototype

```
bool FbxCameraStereo::ConnectProperties()
```

Комментарий исходника

```
connect left and right camera property to stereo camera.
\return true if it's successful, otherwise return false.
\remarks It's used to connect the left/right camera property [FocalLength, FarPlane, NearPlane, FilmWidth,
FilmHeight, FilmSqueezeRatio] to stereo camera.
During FBX SDK reevaluating, if ConnectProperties is called, 
to get the newest FocalLength property of left camera, please use lLeft_Camera->FocalLength.GetSrcProperty();
```

<a id="sym-1816122"></a>

## FbxCameraStereo::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 235 · prototype

```
void FbxCameraStereo::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816123"></a>

## FbxCameraStereo::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 237 · prototype

```
FbxStringList FbxCameraStereo::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816124"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcamerastereo.h, строка 241 · function

```
EFbxType FbxTypeOf(const FbxCameraStereo::EStereoType &)
```

AST · строки 241–241

```
241 Возвращает eFbxEnum
```

<a id="sym-1816125"></a>

## FbxCameraSwitcher::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 34 · prototype

```
FbxCameraSwitcher::FBXSDK_OBJECT_DECLARE(FbxCameraSwitcher,FbxNodeAttribute)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816126"></a>

## FbxCameraSwitcher::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 49 · prototype

```
FbxNodeAttribute::EType FbxCameraSwitcher::GetAttributeType() const
```

Комментарий исходника

```
! Return the type of node attribute which is EType::eCameraSwitcher.
```

<a id="sym-1816127"></a>

## FbxCameraSwitcher::GetDefaultCameraIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 66 · prototype

```
int FbxCameraSwitcher::GetDefaultCameraIndex() const
```

Комментарий исходника

```
Get default camera index.
\return Camera index. The return value is an integer between 1 and the number
            of cameras in the scene, or 0 if there are no default camera set in the camera switcher.
```

<a id="sym-1816128"></a>

## FbxCameraSwitcher::SetDefaultCameraIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 74 · prototype

```
void FbxCameraSwitcher::SetDefaultCameraIndex(int pIndex)
```

Комментарий исходника

```
Set default camera index.
\param pIndex The index of the camera to set as default. This parameter has an integer
            scale from 1 to the number of cameras in the scene. Its default value is 1 if
            there is at least one camera in the camera switcher, 0 if there are none.
            No validation checks are made.
```

<a id="sym-1816129"></a>

## FbxCameraSwitcher::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 82 · prototype

```
FbxObject & FbxCameraSwitcher::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816130"></a>

## FbxCameraSwitcher::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 85 · prototype

```
void FbxCameraSwitcher::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816131"></a>

## FbxCameraSwitcher::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 86 · prototype

```
void FbxCameraSwitcher::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816132"></a>

## FbxCameraSwitcher::AddCameraName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 89 · prototype

```
void FbxCameraSwitcher::AddCameraName(const char * pCameraName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816133"></a>

## FbxCameraSwitcher::GetCameraName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 90 · prototype

```
char * FbxCameraSwitcher::GetCameraName(FbxUInt pIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816134"></a>

## FbxCameraSwitcher::GetCameraNameCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 91 · prototype

```
FbxUInt FbxCameraSwitcher::GetCameraNameCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816135"></a>

## FbxCameraSwitcher::ClearCameraNames

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcameraswitcher.h, строка 92 · prototype

```
void FbxCameraSwitcher::ClearCameraNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816136"></a>

## FbxCluster::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 49 · prototype

```
FbxCluster::FBXSDK_OBJECT_DECLARE(FbxCluster,FbxSubDeformer)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816137"></a>

## FbxCluster::GetSubDeformerType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 59 · function

```
EType FbxCluster::GetSubDeformerType() const
```

AST · строки 59–59

```
59 Возвращает eCluster
```

<a id="sym-1816138"></a>

## FbxCluster::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 68 · prototype

```
void FbxCluster::Reset()
```

Комментарий исходника

```
Restore the cluster to its initial state.
Calling this function will clear the following:
\li Pointer to linked node.
\li Pointer to associate model.
\li Control point indices and weights.
\li Transformation matrices.
```

<a id="sym-1816139"></a>

## FbxCluster::SetLinkMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 106 · prototype

```
void FbxCluster::SetLinkMode(ELinkMode pMode)
```

Комментарий исходника

```
Set the link mode.
\param pMode     The link mode.
\remarks         All the links associated to an instance of class FbxGeometry must have the same link mode.
```

<a id="sym-1816140"></a>

## FbxCluster::GetLinkMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 111 · prototype

```
ELinkMode FbxCluster::GetLinkMode() const
```

Комментарий исходника

```
Get the link mode.
\return     The link mode.
```

<a id="sym-1816141"></a>

## FbxCluster::SetLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 117 · prototype

```
void FbxCluster::SetLink(const FbxNode * pNode)
```

Комментарий исходника

```
Set the link node. The link node is the node which influences the displacement
of the control points. Typically, the link node is the bone a skin is attached to.
\param pNode     The link node.
```

<a id="sym-1816142"></a>

## FbxCluster::GetLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 123 · prototype

```
FbxNode * FbxCluster::GetLink()
```

Комментарий исходника

```
Get the link node. The link node is the node which influences the displacement
of the control points. Typically, the link node is the bone a skin is attached to.
\return      The link node or \c NULL if FbxCluster::SetLink() has not been called before.
```

<a id="sym-1816143"></a>

## FbxCluster::GetLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 129 · prototype

```
const FbxNode * FbxCluster::GetLink() const
```

Комментарий исходника

```
Get the link node (as const). The link node is the node which influences the displacement
of the control points. Typically, the link node is the bone a skin is attached to.
\return      The link node or \c NULL if FbxCluster::SetLink() has not been called before.
```

<a id="sym-1816144"></a>

## FbxCluster::SetAssociateModel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 139 · prototype

```
void FbxCluster::SetAssociateModel(FbxNode * pNode)
```

Комментарий исходника

```
Set the associate model.
The associate model is optional. It is only relevant if the link mode
is of type eAdditive. If set, the associate model is the node used as a reference to
measure the relative displacement of the link node. Otherwise, the displacement of 
the link node is measured relative to the node containing the control points. 
Typically, the associate model node is the parent of the bone a skin is attached to.
\param pNode     The associate model node.
```

<a id="sym-1816145"></a>

## FbxCluster::GetAssociateModel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 149 · prototype

```
FbxNode * FbxCluster::GetAssociateModel() const
```

Комментарий исходника

```
Get the associate model.
The associate model is optional. It is only relevant if the link mode is of type
eAdditive. If set, the associate model is the node used as a reference to
measure the relative displacement of the link node. Otherwise, the displacement of 
the link node is measured relative the the node containing the control points. 
Typically, the associate model node is the parent of the bone a skin is attached to.
\return      The associate model node or \c NULL if FbxCluster::SetAssociateModel() has not been called before.
```

<a id="sym-1816146"></a>

## FbxCluster::AddControlPointIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 164 · prototype

```
void FbxCluster::AddControlPointIndex(int pIndex,double pWeight)
```

Комментарий исходника

```
Add an element in both arrays of control point indices and weights.
\param pIndex          The index of the control point.
\param pWeight         The link weight for this control point.
```

<a id="sym-1816147"></a>

## FbxCluster::GetControlPointIndicesCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 170 · prototype

```
int FbxCluster::GetControlPointIndicesCount() const
```

Комментарий исходника

```
Get the length of the arrays of control point indices and weights.
\return     Length of the arrays of control point indices and weights.
            Returns 0 if no control point indices have been added or the arrays have been reset.
```

<a id="sym-1816148"></a>

## FbxCluster::GetControlPointIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 176 · prototype

```
int * FbxCluster::GetControlPointIndices() const
```

Комментарий исходника

```
Get the array of control point indices.
\return     Pointer to the array of control point indices.
            \c NULL if no control point indices have been added or the array has been reset.
```

<a id="sym-1816149"></a>

## FbxCluster::GetControlPointWeights

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 182 · prototype

```
double * FbxCluster::GetControlPointWeights() const
```

Комментарий исходника

```
Get the array of control point weights.
\return     Pointer to the array of control point weights.
            \c NULL if no control point indices have been added or the array has been reset.
```

<a id="sym-1816150"></a>

## FbxCluster::SetControlPointIWCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 190 · prototype

```
void FbxCluster::SetControlPointIWCount(int pCount)
```

Комментарий исходника

```
Set the array size for the three arrays: the array of control point indices, the array of weights
and the array of blend weights.
\param pCount The new count.
```

<a id="sym-1816151"></a>

## FbxCluster::SetTransformMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 209 · prototype

```
void FbxCluster::SetTransformMatrix(const FbxAMatrix & pMatrix)
```

Комментарий исходника

```
Set matrix associated with the node containing the link.
\param pMatrix     Transformation matrix.
```

<a id="sym-1816152"></a>

## FbxCluster::GetTransformMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 215 · prototype

```
FbxAMatrix & FbxCluster::GetTransformMatrix(FbxAMatrix & pMatrix) const
```

Комментарий исходника

```
Get matrix associated with the node containing the link.
\param pMatrix     Transformation matrix to be filled with appropriate data.
\return            Input parameter matrix filled with appropriate data.
```

<a id="sym-1816153"></a>

## FbxCluster::SetTransformLinkMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 220 · prototype

```
void FbxCluster::SetTransformLinkMatrix(const FbxAMatrix & pMatrix)
```

Комментарий исходника

```
Set matrix associated with the link node.
\param pMatrix     Transformation matrix.
```

<a id="sym-1816154"></a>

## FbxCluster::GetTransformLinkMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 226 · prototype

```
FbxAMatrix & FbxCluster::GetTransformLinkMatrix(FbxAMatrix & pMatrix) const
```

Комментарий исходника

```
Get matrix associated with the link node.
\param pMatrix     Transformation matrix to be filled with appropriate data..
\return            Input parameter matrix filled with appropriate data.
```

<a id="sym-1816155"></a>

## FbxCluster::SetTransformAssociateModelMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 231 · prototype

```
void FbxCluster::SetTransformAssociateModelMatrix(const FbxAMatrix & pMatrix)
```

Комментарий исходника

```
Set matrix associated with the associate model.
\param pMatrix     Transformation matrix.
```

<a id="sym-1816156"></a>

## FbxCluster::GetTransformAssociateModelMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 237 · prototype

```
FbxAMatrix & FbxCluster::GetTransformAssociateModelMatrix(FbxAMatrix & pMatrix) const
```

Комментарий исходника

```
Get matrix associated with the associate model.
\param pMatrix     Transformation matrix to be filled with appropriate data..
\return            Input parameter matrix filled with appropriate data.
```

<a id="sym-1816157"></a>

## FbxCluster::SetTransformParentMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 242 · prototype

```
void FbxCluster::SetTransformParentMatrix(const FbxAMatrix & pMatrix)
```

Комментарий исходника

```
Set matrix associated with the parent node.
\param pMatrix     Transformation matrix.
```

<a id="sym-1816158"></a>

## FbxCluster::GetTransformParentMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 248 · prototype

```
FbxAMatrix & FbxCluster::GetTransformParentMatrix(FbxAMatrix & pMatrix) const
```

Комментарий исходника

```
Get matrix associated with the parent node.
\param pMatrix     Transformation matrix to be filled with appropriate data..
\return            Input parameter matrix filled with appropriate data.
```

<a id="sym-1816159"></a>

## FbxCluster::IsTransformParentSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 253 · function

```
bool FbxCluster::IsTransformParentSet() const
```

AST · строки 253–253

```
253 Возвращает mIsTransformParentSet
```

<a id="sym-1816160"></a>

## FbxCluster::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 261 · prototype

```
FbxObject & FbxCluster::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816161"></a>

## FbxCluster::SetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 262 · prototype

```
void FbxCluster::SetUserData(const char * pUserDataID,const char * pUserData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816162"></a>

## FbxCluster::GetUserDataID

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 263 · prototype

```
const char * FbxCluster::GetUserDataID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816163"></a>

## FbxCluster::GetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 264 · prototype

```
const char * FbxCluster::GetUserData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816164"></a>

## FbxCluster::GetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 265 · prototype

```
const char * FbxCluster::GetUserData(const char * pUserDataID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816165"></a>

## FbxCluster::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 273 · prototype

```
void FbxCluster::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816166"></a>

## FbxCluster::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 274 · prototype

```
void FbxCluster::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816167"></a>

## FbxCluster::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcluster.h, строка 276 · prototype

```
FbxStringList FbxCluster::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816168"></a>

## FbxDeformer::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxdeformer.h, строка 40 · prototype

```
FbxDeformer::FBXSDK_OBJECT_DECLARE(FbxDeformer,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816169"></a>

## FbxDeformer::SetMultiLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxdeformer.h, строка 53 · prototype

```
void FbxDeformer::SetMultiLayer(bool pMultiLayer)
```

Комментарий исходника

```
Set multi-layer state flag.
\param pMultiLayer     Set to \c true to enable multi-layering.
```

<a id="sym-1816170"></a>

## FbxDeformer::GetMultiLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxdeformer.h, строка 58 · prototype

```
bool FbxDeformer::GetMultiLayer() const
```

Комментарий исходника

```
Get multi-layer state.
\return     The current state of the multi-layer flag.
```

<a id="sym-1816171"></a>

## FbxDeformer::GetDeformerType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxdeformer.h, строка 78 · function

```
EDeformerType FbxDeformer::GetDeformerType() const
```

AST · строки 78–78

```
78 Возвращает eUnknown
```

<a id="sym-1816172"></a>

## FbxDeformer::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxdeformer.h, строка 86 · prototype

```
void FbxDeformer::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816173"></a>

## FbxDeformer::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxdeformer.h, строка 87 · function

```
FbxStringList FbxDeformer::GetTypeFlags() const
```

Возвращает результат FbxStringList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает FbxStringList()
```

<a id="sym-1816174"></a>

## FbxGenericNode::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgenericnode.h, строка 26 · prototype

```
FbxGenericNode::FBXSDK_OBJECT_DECLARE(FbxGenericNode,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816175"></a>

## FbxGenericNode::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgenericnode.h, строка 33 · prototype

```
void FbxGenericNode::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816176"></a>

## FbxGenericNode::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgenericnode.h, строка 34 · prototype

```
FbxStringList FbxGenericNode::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816177"></a>

## FbxGeometry::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 47 · prototype

```
FbxGeometry::FBXSDK_OBJECT_DECLARE(FbxGeometry,FbxGeometryBase)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816178"></a>

## FbxGeometry::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 56 · prototype

```
FbxNodeAttribute::EType FbxGeometry::GetAttributeType() const
```

Комментарий исходника

```
Returns the node attribute type.
This method is derived in the more high level classes (FbxMesh, FbxNurbs, etc...) and returns the
actual type of the geometry object. 

\return \e eUnknown
```

<a id="sym-1816179"></a>

## FbxGeometry::AddDeformer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 68 · prototype

```
int FbxGeometry::AddDeformer(FbxDeformer * pDeformer)
```

Комментарий исходника

```
Adds a deformer to this geometry (as mentioned in the description of this class, adding a deformer is a synonym
for "connect a deformer").
\param pDeformer     Pointer to the deformer to be added.
\return              Index of the added deformer.
```

<a id="sym-1816180"></a>

## FbxGeometry::RemoveDeformer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 75 · prototype

```
FbxDeformer * FbxGeometry::RemoveDeformer(int pIndex,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Remove a deformer.
\param pIndex  Index of deformer to remove.
\param pStatus The FbxStatus object to hold error codes.
\return Pointer to the removed deformer (or \c NULL if pIndex is out of range).
```

<a id="sym-1816181"></a>

## FbxGeometry::GetDeformerCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 80 · prototype

```
int FbxGeometry::GetDeformerCount() const
```

Комментарий исходника

```
Returns the number of deformers.
\return     The number of deformers that are connected to this geometry.
```

<a id="sym-1816182"></a>

## FbxGeometry::GetDeformer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 87 · prototype

```
FbxDeformer * FbxGeometry::GetDeformer(int pIndex,FbxStatus * pStatus=NULL) const
```

Комментарий исходника

```
Returns the deformer at the specified index.
\param pIndex     The specified deformer index.
\param pStatus    The FbxStatus object to hold error codes.
\return           Pointer to the deformer (or \c NULL if pIndex is out of range).
```

<a id="sym-1816183"></a>

## FbxGeometry::GetDeformerCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 93 · prototype

```
int FbxGeometry::GetDeformerCount(FbxDeformer::EDeformerType pType) const
```

Комментарий исходника

```
Returns the number of deformers of a specified type.
\param pType     The specified deformer type.
\return          The number of deformers of the specified type.
```

<a id="sym-1816184"></a>

## FbxGeometry::GetDeformer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 101 · prototype

```
FbxDeformer * FbxGeometry::GetDeformer(int pIndex,FbxDeformer::EDeformerType pType,FbxStatus * pStatus=NULL) const
```

Комментарий исходника

```
Returns the deformer of a specified type at the specified index.
\param pIndex     The specified deformer index.
\param pType      The specified deformer type.
\param pStatus    The FbxStatus object to hold error codes.
\return           Pointer to the deformer (or \c NULL if pIndex is out of range).
```

<a id="sym-1816185"></a>

## FbxGeometry::GetSourceGeometryWeightedMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 113 · prototype

```
FbxGeometryWeightedMap * FbxGeometry::GetSourceGeometryWeightedMap()
```

Комментарий исходника

```
Returns the source geometry weighted map that is connected to this geometry.
\return     Pointer to the source geometry weighted map that is connected to this geometry if any.
```

<a id="sym-1816186"></a>

## FbxGeometry::GetDestinationGeometryWeightedMapCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 118 · prototype

```
int FbxGeometry::GetDestinationGeometryWeightedMapCount() const
```

Комментарий исходника

```
Returns the number of destination geometry weighted map(s) that are connected to this geometry.
\return     The number of destination geometry weighted map(s) that are connected to this geometry.
```

<a id="sym-1816187"></a>

## FbxGeometry::GetDestinationGeometryWeightedMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 124 · prototype

```
FbxGeometryWeightedMap * FbxGeometry::GetDestinationGeometryWeightedMap(int pIndex)
```

Комментарий исходника

```
Returns the destination geometry weighted map at a specified index.
\param pIndex     The specified index.
\return           Pointer to the destination geometry weighted map at the specified index (if any).
```

<a id="sym-1816188"></a>

## FbxGeometry::AddShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 141 · prototype

```
bool FbxGeometry::AddShape(int pBlendShapeIndex,int pBlendShapeChannelIndex,FbxShape * pShape,double pPercent=100,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Add a shape to the specified blend shape deformer and blend shape channel of this geometry.
\param pBlendShapeIndex           The blend shape deformer index.
\param pBlendShapeChannelIndex    The blend shape channel index.
\param pShape                     Pointer to the shape object to be added.
\param pPercent                   The full deform percentage of this shape.
\param pStatus                    The FbxStatus object to hold error codes.
\return  \c true if success, \c false otherwise.
```

<a id="sym-1816189"></a>

## FbxGeometry::ClearShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 147 · prototype

```
void FbxGeometry::ClearShape()
```

Комментарий исходника

```
Removes all the shapes without destroying them.
If shapes aren't explicitly destroyed before calling this function, they will be
destroyed along with the SDK manager that created them.
```

<a id="sym-1816190"></a>

## FbxGeometry::GetShapeCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 152 · prototype

```
int FbxGeometry::GetShapeCount() const
```

Комментарий исходника

```
Returns the number of shapes.
\return     The number of shapes that have been added to this geometry.
```

<a id="sym-1816191"></a>

## FbxGeometry::GetShapeCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 160 · prototype

```
int FbxGeometry::GetShapeCount(int pBlendShapeIndex,int pBlendShapeChannelIndex,FbxStatus * pStatus=NULL) const
```

Комментарий исходника

```
Returns the number of shapes.
\param pBlendShapeIndex              The blend shape deformer index.
\param pBlendShapeChannelIndex       The blend shape channel index.
\param pStatus                       The FbxStatus object to hold error codes.
\return     The number of shapes that have been added to this blend shape channel of this blend shape deformer.
```

<a id="sym-1816192"></a>

## FbxGeometry::GetShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 169 · prototype

```
FbxShape * FbxGeometry::GetShape(int pBlendShapeIndex,int pBlendShapeChannelIndex,int pShapeIndex,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Returns the shape found at the specified index on a blend shape channel of a blend shape deformer.
\param pBlendShapeIndex              The blend shape deformer index.
\param pBlendShapeChannelIndex       The blend shape channel index.
\param pShapeIndex                   The specified shape index.
\param pStatus                       The FbxStatus object to hold error codes.
\return                              Pointer to the shape (or \c NULL if pIndex is out of range).
```

<a id="sym-1816193"></a>

## FbxGeometry::GetShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 178 · prototype

```
const FbxShape * FbxGeometry::GetShape(int pBlendShapeIndex,int pBlendShapeChannelIndex,int pShapeIndex,FbxStatus * pStatus=NULL) const
```

Комментарий исходника

```
Returns the shape found at the specified index on a blend shape channel of a blend shape deformer.
\param pBlendShapeIndex              The blend shape deformer index.
\param pBlendShapeChannelIndex       The blend shape channel index.
\param pShapeIndex                   The specified shape index.
\param pStatus                       The FbxStatus object to hold error codes.
\return                              Pointer to the shape (or \c NULL if pIndex is out of range).
```

<a id="sym-1816194"></a>

## FbxGeometry::GetShapeChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 191 · prototype

```
FbxAnimCurve * FbxGeometry::GetShapeChannel(int pBlendShapeIndex,int pBlendShapeChannelIndex,FbxAnimLayer * pLayer,bool pCreateAsNeeded=false,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the shape animation curve.
The shape channel is an animatable property with a value range from 0 to 100 (with 100 being full shape deformation).
The default value is 0.
\param pBlendShapeIndex              The blend shape deformer index.
\param pBlendShapeChannelIndex       The blend shape channel index.
\param pLayer                        The animation layer from which we want to get the requested animation curve.
\param pCreateAsNeeded               If \c true, creates the animation curve if it is not already present.
\param pStatus                       The FbxStatus object to hold error codes.
\return Animation curve (or NULL if an error occurred).
\remarks If pLayer is left at NULL, the method will use the first layer of the Animation stack.
```

<a id="sym-1816195"></a>

## FbxGeometry::GetPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 221 · prototype

```
FbxAMatrix & FbxGeometry::GetPivot(FbxAMatrix & pXMatrix) const
```

Комментарий исходника

```
Returns the pivot matrix.
\param pXMatrix     Placeholder for the returned matrix.
\return             Reference to the passed argument.
```

<a id="sym-1816196"></a>

## FbxGeometry::SetPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 226 · prototype

```
void FbxGeometry::SetPivot(FbxAMatrix & pXMatrix)
```

Комментарий исходника

```
Sets the pivot matrix.
\param pXMatrix     The transformation matrix that is assigned to the pivot matrix.
```

<a id="sym-1816197"></a>

## FbxGeometry::ApplyPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 230 · prototype

```
void FbxGeometry::ApplyPivot()
```

Комментарий исходника

```
Applies the pivot matrix to all vertices/normals of the geometry.
```

<a id="sym-1816198"></a>

## FbxGeometry::SetDefaultShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 249 · prototype

```
void FbxGeometry::SetDefaultShape(int pBlendShapeIndex,int pBlendShapeChannelIndex,double pPercent)
```

Комментарий исходника

```
Sets the default deformation for a specified shape.
The default shape property has a value range from 0 to 100 (with 100 being full shape deformation).
The default value is 0.
\param pBlendShapeIndex              The blend shape deformer index.
\param pBlendShapeChannelIndex       The blend shape channel index.
\param pPercent                      Deformation percentage (on a scale ranging from 0 to 100).
\remarks                             This function has no effect if pIndex is out of range.
```

<a id="sym-1816199"></a>

## FbxGeometry::SetDefaultShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 258 · prototype

```
void FbxGeometry::SetDefaultShape(FbxBlendShapeChannel * pBlendShapeChannel,double pPercent)
```

Комментарий исходника

```
Sets the default deformation for a specified channel.
The default shape property has a value range from 0 to 100 (with 100 being full shape deformation).
The default value is 0.
\param pBlendShapeChannel       The blend shape channel.
\param pPercent                 Deformation percentage (on a scale ranging from 0 to 100).
\remarks                        This function has no effect if pShapeName is invalid.
```

<a id="sym-1816200"></a>

## FbxGeometry::GetDefaultShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 267 · prototype

```
double FbxGeometry::GetDefaultShape(int pBlendShapeIndex,int pBlendShapeChannelIndex) const
```

Комментарий исходника

```
Returns the default deformation value for the specified shape.
The default shape property has a value range from 0 to 100 (with 100 being full shape deformation).
The default value is 0.
\param pBlendShapeIndex              The blend shape deformer index.
\param pBlendShapeChannelIndex       The blend shape channel index.
\return           The deformation value for the specified shape, or 0 if pIndex is out of range.
```

<a id="sym-1816201"></a>

## FbxGeometry::GetDefaultShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 275 · prototype

```
double FbxGeometry::GetDefaultShape(FbxBlendShapeChannel * pBlendShapeChannel) const
```

Комментарий исходника

```
Returns the default deformation value for the specified channel.
The default shape property has a value range from 0 to 100 (with 100 being full shape deformation).
The default value is 0.
\param pBlendShapeChannel       The blend shape channel.
\return                         The deformation value for the specified shape, or 0 if pShapeName is invalid.
```

<a id="sym-1816202"></a>

## FbxGeometry::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 283 · prototype

```
FbxObject & FbxGeometry::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816203"></a>

## FbxGeometry::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 284 · prototype

```
FbxObject * FbxGeometry::Clone(FbxObject::ECloneType pCloneType=eDeepClone,FbxObject * pContainer=NULL,void * pSet=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816204"></a>

## FbxGeometry::CleanShapeChannels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 286 · prototype

```
void FbxGeometry::CleanShapeChannels(FbxAnimLayer * pAnimLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816205"></a>

## FbxGeometry::CleanShapeChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 287 · prototype

```
void FbxGeometry::CleanShapeChannel(FbxAnimLayer * pAnimLayer,int pShapeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816206"></a>

## FbxGeometry::CreateShapeChannelProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 288 · prototype

```
void FbxGeometry::CreateShapeChannelProperties(FbxString & pShapeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816207"></a>

## FbxGeometry::ConvertShapeNamesToV5Format

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 289 · prototype

```
void FbxGeometry::ConvertShapeNamesToV5Format(FbxString pTakeNodeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816208"></a>

## FbxGeometry::ConvertShapeNamesToV5Format

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 290 · prototype

```
void FbxGeometry::ConvertShapeNamesToV5Format(FbxString pTakeNodeName,int pShapeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816209"></a>

## FbxGeometry::RevertShapeNamesToV6Format

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 291 · prototype

```
void FbxGeometry::RevertShapeNamesToV6Format(FbxString pTakeNodeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816210"></a>

## FbxGeometry::RevertShapeNamesToV6Format

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 292 · prototype

```
void FbxGeometry::RevertShapeNamesToV6Format(FbxString pTakeNodeName,int pShapeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816211"></a>

## FbxGeometry::ClearTemporaryShapeNames

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 293 · prototype

```
void FbxGeometry::ClearTemporaryShapeNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816212"></a>

## FbxGeometry::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 296 · prototype

```
void FbxGeometry::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816213"></a>

## FbxGeometry::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 297 · prototype

```
void FbxGeometry::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816214"></a>

## FbxGeometry::SetDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 298 · prototype

```
void FbxGeometry::SetDocument(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816215"></a>

## FbxGeometry::CreateShapeChannelName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 300 · prototype

```
FbxString FbxGeometry::CreateShapeChannelName(int pShapeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816216"></a>

## FbxGeometry::CreateShapeChannelName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 301 · prototype

```
FbxString FbxGeometry::CreateShapeChannelName(FbxString pShapeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816217"></a>

## FbxGeometry::CopyDeformers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 303 · prototype

```
void FbxGeometry::CopyDeformers(const FbxGeometry * pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816218"></a>

## FbxGeometry::CopyPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometry.h, строка 304 · prototype

```
void FbxGeometry::CopyPivot(const FbxGeometry * pSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816219"></a>

## FbxGeometryBase::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 45 · prototype

```
FbxGeometryBase::FBXSDK_OBJECT_DECLARE(FbxGeometryBase,FbxLayerContainer)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816220"></a>

## FbxGeometryBase::InitControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 57 · prototype

```
void FbxGeometryBase::InitControlPoints(int pCount)
```

Комментарий исходника

```
Allocates memory space for the array of control points.
\param pCount     The number of control points.
\remarks          Any previously allocated array of control points will be cleared.
```

<a id="sym-1816221"></a>

## FbxGeometryBase::InitNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 66 · prototype

```
void FbxGeometryBase::InitNormals(int pCount=0)
```

Комментарий исходника

```
Allocates memory space for the array of normals.
\param pCount     The desired size for the normal array. If pCount is specified, the array will be the same size as pCount.
                  If pCount is not specified, the array will be the same length as the array of control points.
\remarks          This function must be called after function FbxLayerContainer::InitControlPoints().
\remarks          The normals initialized with this function will have the ReferenceMode set to eDirect. Also,
                  the array will always be defined on layer 0.
```

<a id="sym-1816222"></a>

## FbxGeometryBase::InitNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 73 · prototype

```
void FbxGeometryBase::InitNormals(FbxGeometryBase * pSrc)
```

Комментарий исходника

```
Allocates memory space for the array of normals cloned from the pSrc.
\param pSrc       The source geometry from which the normals information is cloned.
\remarks          This function must be called with the argument, otherwise it does not do anything. Also,
                  it will only process the normals array defined on layer 0 of the pSrc.
```

<a id="sym-1816223"></a>

## FbxGeometryBase::InitTangents

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 83 · prototype

```
void FbxGeometryBase::InitTangents(int pCount=0,const int pLayerIndex=0,const char * pName="")
```

Комментарий исходника

```
Allocates memory space for the array of tangents on specified layer.
\param pCount      The desired size of the tangent array. If pCount is specified, the array will be the same size as pCount.
                   If pCount is not specified, the array will be the same length as the array of control points.
\param pLayerIndex The specified layer index to allocate memory space for the array of tangents.
\param pName       The specified name for the allocated tangents array.
\remarks           This function must be called after function FbxLayerContainer::InitControlPoints().
                   The tangents initialized with this function will have the reference mode set to eDirect.
```

<a id="sym-1816224"></a>

## FbxGeometryBase::InitTangents

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 90 · prototype

```
void FbxGeometryBase::InitTangents(FbxGeometryBase * pSrc,const int pLayerIndex=0)
```

Комментарий исходника

```
Allocates memory space for the array of tangents cloned from the pSrc on the specified layer.
\param pSrc        The source geometry from which the tangents information is cloned.
\param pLayerIndex The specified layer index to allocate memory space for cloned array of tangents from the pSrc.
\remarks           This function must be called with the argument, otherwise it does not do anything.
```

<a id="sym-1816225"></a>

## FbxGeometryBase::InitBinormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 100 · prototype

```
void FbxGeometryBase::InitBinormals(int pCount=0,const int pLayerIndex=0,const char * pName="")
```

Комментарий исходника

```
Allocates memory space for the array of binormals.
\param pCount      The desired size of the binormal array. If pCount is specified, the array will have the same size as pCount.
                   If pCount is not specified, the array will be the same length as the array of control points.
\param pLayerIndex The specified layer index to allocate memory space for the array of binormals.
\param pName       The specified name for the allocated binormals array.
\remarks           This function must be called after function FbxLayerContainer::InitControlPoints().
                   The binormals initialized with this function will have the reference mode set to eDirect.
```

<a id="sym-1816226"></a>

## FbxGeometryBase::InitBinormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 107 · prototype

```
void FbxGeometryBase::InitBinormals(FbxGeometryBase * pSrc,const int pLayerIndex=0)
```

Комментарий исходника

```
Allocates memory space for the array of binormals cloned from the pSrc.
\param pSrc        The source geometry from which the binormals information is cloned.
\param pLayerIndex The specified layer index to allocate memory space for cloned array of binormals from the pSrc.
\remarks           This function must be called with the argument, otherwise it does not do anything.
```

<a id="sym-1816227"></a>

## FbxGeometryBase::SetControlPointAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 120 · prototype

```
void FbxGeometryBase::SetControlPointAt(const FbxVector4 & pCtrlPoint,const FbxVector4 & pNormal,int pIndex,bool pI2DSearch=false)
```

Комментарий исходника

```
Sets the control point and the normal values at the specified index.
\param pCtrlPoint     The value of the control point.
\param pNormal        The value of the normal.
\param pIndex         The specified index of the control point/normal.
\param pI2DSearch     When \c true AND the normals array reference mode is eIndexToDirect, search pNormal in the
                      existing array to avoid inserting if it already exist. NOTE: This feature uses a linear
                      search algorithm, therefore it can be time consuming if the DIRECT array of normals contains
                      a huge number of elements.
\remarks              If the arrays (control points and normals) are not big enough to store the values at the 
                      specified index, they will be automatically resized to accommodate the new entries.
```

<a id="sym-1816228"></a>

## FbxGeometryBase::SetControlPointAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 130 · prototype

```
void FbxGeometryBase::SetControlPointAt(const FbxVector4 & pCtrlPoint,int pIndex)
```

Комментарий исходника

```
Sets the control point at a specified index.
\param pCtrlPoint     The value of the control point.
\param pIndex         The specified index of the control point.

\remarks              If the array is not big enough to store the value at the specified index, it will be 
					automatically resized to accommodate the new entry.
```

<a id="sym-1816229"></a>

## FbxGeometryBase::GetControlPointAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 138 · prototype

```
FbxVector4 FbxGeometryBase::GetControlPointAt(int pIndex) const
```

Комментарий исходника

```
Gets the control point at the specified index.
\param pIndex         The specified index of the control point.
\return               The value of the specific control point.

\remarks              If index is out of range, FbxVector4(0, 0, 0) is returned.
```

<a id="sym-1816230"></a>

## FbxGeometryBase::SetControlPointNormalAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 150 · prototype

```
void FbxGeometryBase::SetControlPointNormalAt(const FbxVector4 & pNormal,int pIndex,bool pI2DSearch=false)
```

Комментарий исходника

```
Sets the control point normal value at the specified index.
\param pNormal        The value of the normal.
\param pIndex         The specified index of the normal.
\param pI2DSearch     When \c true AND the normals array reference mode is eIndexToDirect, search pNormal in the
                      existing array to avoid inserting it if it already exist. NOTE: this feature uses a linear
                      search algorithm, therefore it can be time consuming if the DIRECT array of normals contains
                      a huge number of elements.
\remarks              If the array is not big enough to store the value at the specified index, it will be 
					automatically resized to accommodate the new entry.
```

<a id="sym-1816231"></a>

## FbxGeometryBase::GetControlPointsCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 155 · prototype

```
int FbxGeometryBase::GetControlPointsCount() const
```

Комментарий исходника

```
Returns the number of control points.
\return     The number of control points allocated in the geometry.
```

<a id="sym-1816232"></a>

## FbxGeometryBase::GetControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 163 · prototype

```
FbxVector4 * FbxGeometryBase::GetControlPoints(FbxStatus * pStatus=NULL) const
```

Комментарий исходника

```
Returns a pointer to the array of control points.
\param pStatus  Not used in the implementation of this class.
\return         Pointer to the array of control points, or \c NULL if the array has not been allocated.
\remarks        Use the function FbxGeometryBase::InitControlPoints() to allocate the array.
```

<a id="sym-1816233"></a>

## FbxGeometryBase::SetControlPointCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 169 · prototype

```
void FbxGeometryBase::SetControlPointCount(int pCount)
```

Комментарий исходника

```
Allocates memory space for the array of control points.
\param pCount     The number of control points.
\remarks          Any previously allocated array of control points will NOT be cleared.
```

<a id="sym-1816234"></a>

## FbxGeometryBase::ComputeBBox

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 195 · prototype

```
void FbxGeometryBase::ComputeBBox()
```

Комментарий исходника

```
Computes the control points Bounding box.
```

<a id="sym-1816235"></a>

## FbxGeometryBase::CreateElementNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 212 · prototype

```
FbxGeometryElementNormal * FbxGeometryBase::CreateElementNormal()
```

Комментарий исходника

```
Creates a normal geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816236"></a>

## FbxGeometryBase::RemoveElementNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 218 · prototype

```
bool FbxGeometryBase::RemoveElementNormal(FbxGeometryElementNormal * pElementNormal)
```

Комментарий исходника

```
Remove the normal geometry element from this geometry.
\param pElementNormal   A pointer to the normal element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816237"></a>

## FbxGeometryBase::GetElementNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 224 · prototype

```
FbxGeometryElementNormal * FbxGeometryBase::GetElementNormal(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's normal element.
\param pIndex           The normal geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816238"></a>

## FbxGeometryBase::GetElementNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 230 · prototype

```
const FbxGeometryElementNormal * FbxGeometryBase::GetElementNormal(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's normal element.
\param pIndex           The normal geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816239"></a>

## FbxGeometryBase::GetElementNormalCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 235 · prototype

```
int FbxGeometryBase::GetElementNormalCount() const
```

Комментарий исходника

```
Get the number of this geometry's normal geometry element.
\return                 Total number of normal geometry elements for this geometry.
```

<a id="sym-1816240"></a>

## FbxGeometryBase::CreateElementBinormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 241 · prototype

```
FbxGeometryElementBinormal * FbxGeometryBase::CreateElementBinormal()
```

Комментарий исходника

```
Creates a binormal geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816241"></a>

## FbxGeometryBase::RemoveElementBinormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 247 · prototype

```
bool FbxGeometryBase::RemoveElementBinormal(FbxGeometryElementBinormal * pElementBinormal)
```

Комментарий исходника

```
Remove the binormal geometry element from this geometry.
\param pElementBinormal A pointer to the binormal element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816242"></a>

## FbxGeometryBase::GetElementBinormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 253 · prototype

```
FbxGeometryElementBinormal * FbxGeometryBase::GetElementBinormal(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's binormal element.
\param pIndex           The binormal geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816243"></a>

## FbxGeometryBase::GetElementBinormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 259 · prototype

```
const FbxGeometryElementBinormal * FbxGeometryBase::GetElementBinormal(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's binormal element.
\param pIndex           The binormal geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816244"></a>

## FbxGeometryBase::GetElementBinormalCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 264 · prototype

```
int FbxGeometryBase::GetElementBinormalCount() const
```

Комментарий исходника

```
Get the number of this geometry's binormal geometry element.
\return                 Total number of binormal geometry elements for this geometry.
```

<a id="sym-1816245"></a>

## FbxGeometryBase::CreateElementTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 270 · prototype

```
FbxGeometryElementTangent * FbxGeometryBase::CreateElementTangent()
```

Комментарий исходника

```
Creates a tangent geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816246"></a>

## FbxGeometryBase::RemoveElementTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 276 · prototype

```
bool FbxGeometryBase::RemoveElementTangent(FbxGeometryElementTangent * pElementTangent)
```

Комментарий исходника

```
Remove the tangent geometry element from this geometry.
\param pElementTangent  A pointer to the tangent element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816247"></a>

## FbxGeometryBase::GetElementTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 282 · prototype

```
FbxGeometryElementTangent * FbxGeometryBase::GetElementTangent(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's tangent element.
\param pIndex           The tangent geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816248"></a>

## FbxGeometryBase::GetElementTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 288 · prototype

```
const FbxGeometryElementTangent * FbxGeometryBase::GetElementTangent(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's tangent element.
\param pIndex           The tangent geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816249"></a>

## FbxGeometryBase::GetElementTangentCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 293 · prototype

```
int FbxGeometryBase::GetElementTangentCount() const
```

Комментарий исходника

```
Get the number of this geometry's tangent geometry element.
\return                 Total number of tangent geometry elements for this geometry.
```

<a id="sym-1816250"></a>

## FbxGeometryBase::CreateElementMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 299 · prototype

```
FbxGeometryElementMaterial * FbxGeometryBase::CreateElementMaterial()
```

Комментарий исходника

```
Creates a material geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816251"></a>

## FbxGeometryBase::RemoveElementMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 305 · prototype

```
bool FbxGeometryBase::RemoveElementMaterial(FbxGeometryElementMaterial * pElementMaterial)
```

Комментарий исходника

```
Remove the material geometry element from this geometry.
\param pElementMaterial A pointer to the material element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816252"></a>

## FbxGeometryBase::GetElementMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 311 · prototype

```
FbxGeometryElementMaterial * FbxGeometryBase::GetElementMaterial(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's material element.
\param pIndex           The material geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816253"></a>

## FbxGeometryBase::GetElementMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 317 · prototype

```
const FbxGeometryElementMaterial * FbxGeometryBase::GetElementMaterial(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's material element.
\param pIndex           The material geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816254"></a>

## FbxGeometryBase::GetElementMaterialCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 322 · prototype

```
int FbxGeometryBase::GetElementMaterialCount() const
```

Комментарий исходника

```
Get the number of this geometry's material geometry element.
\return                 Total number of material geometry elements for this geometry.
```

<a id="sym-1816255"></a>

## FbxGeometryBase::CreateElementPolygonGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 328 · prototype

```
FbxGeometryElementPolygonGroup * FbxGeometryBase::CreateElementPolygonGroup()
```

Комментарий исходника

```
Creates a polygon group geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816256"></a>

## FbxGeometryBase::RemoveElementPolygonGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 334 · prototype

```
bool FbxGeometryBase::RemoveElementPolygonGroup(FbxGeometryElementPolygonGroup * pElementPolygonGroup)
```

Комментарий исходника

```
Remove the polygon group geometry element from this geometry.
\param pElementPolygonGroup   A pointer to the polygon group element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816257"></a>

## FbxGeometryBase::GetElementPolygonGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 340 · prototype

```
FbxGeometryElementPolygonGroup * FbxGeometryBase::GetElementPolygonGroup(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's polygon group element.
\param pIndex           The polygon group geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816258"></a>

## FbxGeometryBase::GetElementPolygonGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 346 · prototype

```
const FbxGeometryElementPolygonGroup * FbxGeometryBase::GetElementPolygonGroup(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's polygon group element.
\param pIndex           The polygon group geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816259"></a>

## FbxGeometryBase::GetElementPolygonGroupCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 351 · prototype

```
int FbxGeometryBase::GetElementPolygonGroupCount() const
```

Комментарий исходника

```
Get the number of this geometry's polygon group geometry element.
\return                 Total number of polygon group geometry elements for this geometry.
```

<a id="sym-1816260"></a>

## FbxGeometryBase::CreateElementVertexColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 357 · prototype

```
FbxGeometryElementVertexColor * FbxGeometryBase::CreateElementVertexColor()
```

Комментарий исходника

```
Creates a vertex color geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816261"></a>

## FbxGeometryBase::RemoveElementVertexColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 363 · prototype

```
bool FbxGeometryBase::RemoveElementVertexColor(FbxGeometryElementVertexColor * pElementVertexColor)
```

Комментарий исходника

```
Remove the vertex color geometry element from this geometry.
\param pElementVertexColor   A pointer to the vertex color element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816262"></a>

## FbxGeometryBase::GetElementVertexColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 369 · prototype

```
FbxGeometryElementVertexColor * FbxGeometryBase::GetElementVertexColor(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's vertex color element.
\param pIndex           The vertex color geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816263"></a>

## FbxGeometryBase::GetElementVertexColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 375 · prototype

```
const FbxGeometryElementVertexColor * FbxGeometryBase::GetElementVertexColor(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's vertex color element.
\param pIndex           The vertex color geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816264"></a>

## FbxGeometryBase::GetElementVertexColorCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 380 · prototype

```
int FbxGeometryBase::GetElementVertexColorCount() const
```

Комментарий исходника

```
Get the number of this geometry's vertex color geometry element.
\return                 Total number of vertex color geometry elements for this geometry.
```

<a id="sym-1816265"></a>

## FbxGeometryBase::CreateElementSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 386 · prototype

```
FbxGeometryElementSmoothing * FbxGeometryBase::CreateElementSmoothing()
```

Комментарий исходника

```
Creates a smoothing geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816266"></a>

## FbxGeometryBase::RemoveElementSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 392 · prototype

```
bool FbxGeometryBase::RemoveElementSmoothing(FbxGeometryElementSmoothing * pElementSmoothing)
```

Комментарий исходника

```
Remove the smoothing geometry element from this geometry.
\param pElementSmoothing   A pointer to the smoothing element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816267"></a>

## FbxGeometryBase::GetElementSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 398 · prototype

```
FbxGeometryElementSmoothing * FbxGeometryBase::GetElementSmoothing(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's smoothing element.
\param pIndex           The smoothing geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816268"></a>

## FbxGeometryBase::GetElementSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 404 · prototype

```
const FbxGeometryElementSmoothing * FbxGeometryBase::GetElementSmoothing(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's smoothing element.
\param pIndex           The smoothing geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816269"></a>

## FbxGeometryBase::GetElementSmoothingCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 409 · prototype

```
int FbxGeometryBase::GetElementSmoothingCount() const
```

Комментарий исходника

```
Get the number of this geometry's smoothing geometry element.
\return                 Total number of smoothing geometry elements for this geometry.
```

<a id="sym-1816270"></a>

## FbxGeometryBase::CreateElementVertexCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 415 · prototype

```
FbxGeometryElementCrease * FbxGeometryBase::CreateElementVertexCrease()
```

Комментарий исходника

```
Creates a vertex crease geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816271"></a>

## FbxGeometryBase::RemoveElementVertexCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 421 · prototype

```
bool FbxGeometryBase::RemoveElementVertexCrease(FbxGeometryElementCrease * pElementCrease)
```

Комментарий исходника

```
Remove the vertex crease geometry element from this geometry.
\param pElementCrease   A pointer to the vertex crease element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816272"></a>

## FbxGeometryBase::GetElementVertexCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 427 · prototype

```
FbxGeometryElementCrease * FbxGeometryBase::GetElementVertexCrease(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's vertex crease element.
\param pIndex           The vertex crease geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816273"></a>

## FbxGeometryBase::GetElementVertexCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 433 · prototype

```
const FbxGeometryElementCrease * FbxGeometryBase::GetElementVertexCrease(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's vertex crease element.
\param pIndex           The vertex crease geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816274"></a>

## FbxGeometryBase::GetElementVertexCreaseCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 438 · prototype

```
int FbxGeometryBase::GetElementVertexCreaseCount() const
```

Комментарий исходника

```
Get the number of this geometry's vertex crease geometry element.
\return                 Total number of vertex crease geometry elements for this geometry.
```

<a id="sym-1816275"></a>

## FbxGeometryBase::CreateElementEdgeCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 444 · prototype

```
FbxGeometryElementCrease * FbxGeometryBase::CreateElementEdgeCrease()
```

Комментарий исходника

```
Creates an edge crease geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816276"></a>

## FbxGeometryBase::RemoveElementEdgeCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 450 · prototype

```
bool FbxGeometryBase::RemoveElementEdgeCrease(FbxGeometryElementCrease * pElementCrease)
```

Комментарий исходника

```
Remove the edge crease geometry element from this geometry.
\param pElementCrease   A pointer to the edge crease element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816277"></a>

## FbxGeometryBase::GetElementEdgeCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 456 · prototype

```
FbxGeometryElementCrease * FbxGeometryBase::GetElementEdgeCrease(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's edge crease element.
\param pIndex           The edge crease geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816278"></a>

## FbxGeometryBase::GetElementEdgeCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 462 · prototype

```
const FbxGeometryElementCrease * FbxGeometryBase::GetElementEdgeCrease(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's edge crease element.
\param pIndex           The edge crease geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816279"></a>

## FbxGeometryBase::GetElementEdgeCreaseCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 467 · prototype

```
int FbxGeometryBase::GetElementEdgeCreaseCount() const
```

Комментарий исходника

```
Get the number of this geometry's edge crease geometry element.
\return                 Total number of edge crease geometry elements for this geometry.
```

<a id="sym-1816280"></a>

## FbxGeometryBase::CreateElementHole

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 473 · prototype

```
FbxGeometryElementHole * FbxGeometryBase::CreateElementHole()
```

Комментарий исходника

```
Creates a hole geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816281"></a>

## FbxGeometryBase::RemoveElementHole

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 479 · prototype

```
bool FbxGeometryBase::RemoveElementHole(FbxGeometryElementHole * pElementHole)
```

Комментарий исходника

```
Remove the hole geometry element from this geometry.
\param pElementHole     A pointer to the hole element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816282"></a>

## FbxGeometryBase::GetElementHole

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 485 · prototype

```
FbxGeometryElementHole * FbxGeometryBase::GetElementHole(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's hole element.
\param pIndex           The hole geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816283"></a>

## FbxGeometryBase::GetElementHole

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 491 · prototype

```
const FbxGeometryElementHole * FbxGeometryBase::GetElementHole(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's hole element.
\param pIndex           The hole geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816284"></a>

## FbxGeometryBase::GetElementHoleCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 496 · prototype

```
int FbxGeometryBase::GetElementHoleCount() const
```

Комментарий исходника

```
Get the number of this geometry's hole geometry element.
\return                 Total number of hole geometry elements for this geometry.
```

<a id="sym-1816285"></a>

## FbxGeometryBase::CreateElementUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 502 · prototype

```
FbxGeometryElementUserData * FbxGeometryBase::CreateElementUserData()
```

Комментарий исходника

```
Creates a user data geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816286"></a>

## FbxGeometryBase::RemoveElementUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 508 · prototype

```
bool FbxGeometryBase::RemoveElementUserData(FbxGeometryElementUserData * pElementUserData)
```

Комментарий исходника

```
Remove the user data geometry element from this geometry.
\param pElementUserData A pointer to the user data element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816287"></a>

## FbxGeometryBase::GetElementUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 514 · prototype

```
FbxGeometryElementUserData * FbxGeometryBase::GetElementUserData(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's user data element.
\param pIndex           The user data geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816288"></a>

## FbxGeometryBase::GetElementUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 520 · prototype

```
const FbxGeometryElementUserData * FbxGeometryBase::GetElementUserData(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's user data element.
\param pIndex           The user data geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816289"></a>

## FbxGeometryBase::GetElementUserDataCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 525 · prototype

```
int FbxGeometryBase::GetElementUserDataCount() const
```

Комментарий исходника

```
Get the number of this geometry's user data geometry element.
\return                 Total number of user data geometry elements for this geometry.
```

<a id="sym-1816290"></a>

## FbxGeometryBase::CreateElementVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 531 · prototype

```
FbxGeometryElementVisibility * FbxGeometryBase::CreateElementVisibility()
```

Комментарий исходника

```
Creates a visibility geometry element for this geometry.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816291"></a>

## FbxGeometryBase::RemoveElementVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 537 · prototype

```
bool FbxGeometryBase::RemoveElementVisibility(FbxGeometryElementVisibility * pElementVisibility)
```

Комментарий исходника

```
Remove the visibility geometry element from this geometry.
\param pElementVisibility   A pointer to the visibility element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816292"></a>

## FbxGeometryBase::GetElementVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 543 · prototype

```
FbxGeometryElementVisibility * FbxGeometryBase::GetElementVisibility(int pIndex=0)
```

Комментарий исходника

```
Returns this geometry's visibility element.
\param pIndex           The visibility geometry element index.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816293"></a>

## FbxGeometryBase::GetElementVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 549 · prototype

```
const FbxGeometryElementVisibility * FbxGeometryBase::GetElementVisibility(int pIndex=0) const
```

Комментарий исходника

```
Returns this geometry's visibility element.
\param pIndex           The visibility geometry element index.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
```

<a id="sym-1816294"></a>

## FbxGeometryBase::GetElementVisibilityCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 554 · prototype

```
int FbxGeometryBase::GetElementVisibilityCount() const
```

Комментарий исходника

```
Get the number of this geometry's visibility geometry element.
\return                 Total number of visibility geometry elements for this geometry.
```

<a id="sym-1816295"></a>

## FbxGeometryBase::CreateElementUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 562 · prototype

```
FbxGeometryElementUV * FbxGeometryBase::CreateElementUV(const char * pUVSetName,FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse)
```

Комментарий исходника

```
Creates a UV geometry element for this geometry.
\param pUVSetName       The UV geometry element name.
\param pTypeIdentifier  The texture channel the UVIndex refers to.
\return                 A pointer to the newly created geometry element.
\remarks                The created geometry element is associated with this geometry automatically.
```

<a id="sym-1816296"></a>

## FbxGeometryBase::RemoveElementUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 568 · prototype

```
bool FbxGeometryBase::RemoveElementUV(FbxGeometryElementUV * pElementUV)
```

Комментарий исходника

```
Remove the UV geometry element from this geometry.
\param pElementUV       A pointer to the UV element to be removed.
\return                 \c True if the geometry element is removed, \c false otherwise.
```

<a id="sym-1816297"></a>

## FbxGeometryBase::GetElementUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 577 · prototype

```
FbxGeometryElementUV * FbxGeometryBase::GetElementUV(int pIndex=0,FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eUnknown)
```

Комментарий исходника

```
Returns this geometry's UV element.
\param pIndex           The UV geometry element index.
\param pTypeIdentifier  The texture channel the UVIndex refers to.
\return                 A pointer to the geometry element or \c NULL if \e pIndex is out of range.
\remarks                If \e pTypeIdentifier is not specified, the function will return the geometry element
                        regardless of its texture type.
```

<a id="sym-1816298"></a>

## FbxGeometryBase::GetElementUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 586 · prototype

```
const FbxGeometryElementUV * FbxGeometryBase::GetElementUV(int pIndex=0,FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eUnknown) const
```

Комментарий исходника

```
Returns this geometry's UV element.
\param pIndex           The UV geometry element index.
\param pTypeIdentifier  The texture channel the UVIndex refers to.
\return                 A const pointer to the geometry element or \c NULL if \e pIndex is out of range.
\remarks                If \e pTypeIdentifier is not specified, the function will return the geometry element
                        regardless of its texture type.
```

<a id="sym-1816299"></a>

## FbxGeometryBase::GetElementUVCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 594 · prototype

```
int FbxGeometryBase::GetElementUVCount(FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eUnknown) const
```

Комментарий исходника

```
Get the number of this geometry's UV geometry element.
\param pTypeIdentifier  The texture channel the UVIndex refers to.
\return                 Total number of UV geometry elements for this geometry.
\remarks                If \e pTypeIdentifier is not specified, the function will return the geometry element
                        regardless of its texture type.
```

<a id="sym-1816300"></a>

## FbxGeometryBase::GetElementUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 600 · prototype

```
FbxGeometryElementUV * FbxGeometryBase::GetElementUV(const char * pUVSetName)
```

Комментарий исходника

```
Returns this geometry's UV element.
\param pUVSetName       The UV set name of the UV geometry element.
\return                 A pointer to the UV geometry element or \c NULL if no UV geometry element with this name exists.
```

<a id="sym-1816301"></a>

## FbxGeometryBase::GetElementUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 606 · prototype

```
const FbxGeometryElementUV * FbxGeometryBase::GetElementUV(const char * pUVSetName) const
```

Комментарий исходника

```
Returns this geometry's UV element.
\param pUVSetName       The UV set name of the UV geometry element.
\return                 A const pointer to the UV geometry element or \c NULL if no UV geometry element with this name exists.
```

<a id="sym-1816302"></a>

## FbxGeometryBase::GetUVSetNames

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 611 · prototype

```
void FbxGeometryBase::GetUVSetNames(FbxStringList & pUVSetNameList) const
```

Комментарий исходника

```
Returns this geometry's all UV set names.
\param pUVSetNameList   A reference to \c FbxStringList that will be filled with this geometry's all UV set names.
```

<a id="sym-1816303"></a>

## FbxGeometryBase::ContentWriteTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 630 · prototype

```
bool FbxGeometryBase::ContentWriteTo(FbxStream & pStream) const
```

Комментарий исходника

```
Writes the content of the geometry object to the specified stream.
\param pStream The destination stream.
\return \c True if the content is successfully processed
by the receiving stream, \c false otherwise.
```

<a id="sym-1816304"></a>

## FbxGeometryBase::ContentReadFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 637 · prototype

```
bool FbxGeometryBase::ContentReadFrom(const FbxStream & pStream)
```

Комментарий исходника

```
Reads the content of the geometry object from the specified stream.
\param pStream The source stream.
\return \c True if the geometry object fills itself with the received data
from the stream successfully, \c false otherwise.
```

<a id="sym-1816305"></a>

## FbxGeometryBase::MemoryUsage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 643 · prototype

```
int FbxGeometryBase::MemoryUsage() const
```

Комментарий исходника

```
Calculate the actual amount of memory used by this geometry object. 
\return The memory size in bytes (includes the amount use by the data defined in the layers).
```

<a id="sym-1816306"></a>

## FbxGeometryBase::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 649 · prototype

```
FbxObject & FbxGeometryBase::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816307"></a>

## FbxGeometryBase::Compact

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 650 · prototype

```
void FbxGeometryBase::Compact()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816308"></a>

## FbxGeometryBase::GetNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 654 · prototype

```
bool FbxGeometryBase::GetNormals(FbxLayerElementArrayTemplate<FbxVector4> ** pLockableArray) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816309"></a>

## FbxGeometryBase::GetNormalsIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 655 · prototype

```
bool FbxGeometryBase::GetNormalsIndices(FbxLayerElementArrayTemplate<int> ** pLockableArray) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816310"></a>

## FbxGeometryBase::GetTangents

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 656 · prototype

```
bool FbxGeometryBase::GetTangents(FbxLayerElementArrayTemplate<FbxVector4> ** pLockableArray,const int pLayerIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816311"></a>

## FbxGeometryBase::GetTangentsIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 657 · prototype

```
bool FbxGeometryBase::GetTangentsIndices(FbxLayerElementArrayTemplate<int> ** pLockableArray,const int pLayerIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816312"></a>

## FbxGeometryBase::GetBinormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 658 · prototype

```
bool FbxGeometryBase::GetBinormals(FbxLayerElementArrayTemplate<FbxVector4> ** pLockableArray,const int pLayerIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816313"></a>

## FbxGeometryBase::GetBinormalsIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 659 · prototype

```
bool FbxGeometryBase::GetBinormalsIndices(FbxLayerElementArrayTemplate<int> ** pLockableArray,const int pLayerIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816314"></a>

## FbxGeometryBase::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 662 · prototype

```
void FbxGeometryBase::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816315"></a>

## FbxGeometryBase::ContentClear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometrybase.h, строка 663 · prototype

```
void FbxGeometryBase::ContentClear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816316"></a>

## FbxGeometryWeightedMap::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometryweightedmap.h, строка 42 · prototype

```
FbxGeometryWeightedMap::FBXSDK_OBJECT_DECLARE(FbxGeometryWeightedMap,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816317"></a>

## FbxGeometryWeightedMap::SetValues

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometryweightedmap.h, строка 52 · prototype

```
void FbxGeometryWeightedMap::SetValues(const FbxWeightedMapping * pWeightedMappingTable)
```

Комментарий исходника

```
Set correspondence values.
\param pWeightedMappingTable     Pointer to the table containing values
\remark                          \e pWeightedMappingTable becomes owned by this object and will be destroyed by it
                                 when the object goes out of scope or on the next call to SetValues(). The deletion
                                 uses FbxDelete() so the content of the pointer must have been allocated with FbxNew<>()
```

<a id="sym-1816318"></a>

## FbxGeometryWeightedMap::GetValues

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometryweightedmap.h, строка 57 · prototype

```
FbxWeightedMapping * FbxGeometryWeightedMap::GetValues() const
```

Комментарий исходника

```
Return correspondence values.
\return     Pointer to the correspondence values table.
```

<a id="sym-1816319"></a>

## FbxGeometryWeightedMap::GetSourceGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometryweightedmap.h, строка 62 · prototype

```
FbxGeometry * FbxGeometryWeightedMap::GetSourceGeometry()
```

Комментарий исходника

```
Return source geometry.
\return     Pointer to the source geometry, or \c NULL if there is no connected source geometry
```

<a id="sym-1816320"></a>

## FbxGeometryWeightedMap::GetDestinationGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometryweightedmap.h, строка 67 · prototype

```
FbxGeometry * FbxGeometryWeightedMap::GetDestinationGeometry()
```

Комментарий исходника

```
Return destination geometry.
\return     Pointer to the destination geometry, or \c NULL if there is no connected destination geometry
```

<a id="sym-1816321"></a>

## FbxGeometryWeightedMap::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometryweightedmap.h, строка 73 · prototype

```
FbxObject & FbxGeometryWeightedMap::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816322"></a>

## FbxGeometryWeightedMap::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometryweightedmap.h, строка 76 · prototype

```
void FbxGeometryWeightedMap::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816323"></a>

## FbxGeometryWeightedMap::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxgeometryweightedmap.h, строка 77 · prototype

```
void FbxGeometryWeightedMap::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816324"></a>

## FbxLayerElement::SetMappingMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 174 · function

```
void FbxLayerElement::SetMappingMode(EMappingMode pMappingMode)
```

Выполняет присваивание mMappingMode из pMappingMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–174

```
174 Записывает в mMappingMode значение pMappingMode
```

<a id="sym-1816325"></a>

## FbxLayerElement::SetReferenceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 179 · function

```
void FbxLayerElement::SetReferenceMode(EReferenceMode pReferenceMode)
```

Выполняет присваивание mReferenceMode из pReferenceMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–179

```
179 Записывает в mReferenceMode значение pReferenceMode
```

<a id="sym-1816326"></a>

## FbxLayerElement::GetMappingMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 184 · function

```
EMappingMode FbxLayerElement::GetMappingMode() const
```

AST · строки 184–184

```
184 Возвращает mMappingMode
```

<a id="sym-1816327"></a>

## FbxLayerElement::GetReferenceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 189 · function

```
EReferenceMode FbxLayerElement::GetReferenceMode() const
```

AST · строки 189–189

```
189 Возвращает mReferenceMode
```

<a id="sym-1816328"></a>

## FbxLayerElement::SetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 194 · function

```
void FbxLayerElement::SetName(const char * pName)
```

AST · строки 194–194

```
194 Записывает в mName значение FbxString(pName)
```

<a id="sym-1816329"></a>

## FbxLayerElement::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 199 · function

```
const char * FbxLayerElement::GetName() const
```

AST · строки 199–199

```
199 Возвращает ((FbxLayerElement*)this)->mName.Buffer()
```

<a id="sym-1816330"></a>

## FbxLayerElement::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 205 · function

```
bool FbxLayerElement::operator ==(const FbxLayerElement & pOther) const
```

AST · строки 205–210

```
207 Возвращает (mName == pOther.mName) && (mMappingMode == pOther.mMappingMode) && (mReferenceMode == pOther.mReferenceMode)
```

<a id="sym-1816331"></a>

## FbxLayerElement::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 216 · function

```
FbxLayerElement & FbxLayerElement::operator =(FbxLayerElement const & pOther)
```

Границы Ctags · строки 216–223

```
218 Записывает в mMappingMode значение pOther.mMappingMode
219 Записывает в mReferenceMode значение pOther.mReferenceMode
222 Возвращает *this
```

<a id="sym-1816332"></a>

## FbxLayerElement::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 226 · prototype

```
void FbxLayerElement::Destroy()
```

Комментарий исходника

```
! Removes this layer element from its owner and delete it.
```

<a id="sym-1816333"></a>

## FbxLayerElement::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 229 · function

```
bool FbxLayerElement::Clear()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 229–232

```
231 Возвращает true
```

<a id="sym-1816334"></a>

## FbxLayerElement::SetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 238 · function

```
void FbxLayerElement::SetType(const FbxDataType * pType)
```

Выполняет присваивание mType из pType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–238

```
238 Записывает в mType значение pType
```

<a id="sym-1816335"></a>

## FbxLayerElement::GetOwner

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 239 · function

```
const FbxLayerContainer * FbxLayerElement::GetOwner() const
```

AST · строки 239–239

```
239 Возвращает mOwner
```

<a id="sym-1816336"></a>

## FbxLayerElement::IncRefCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 243 · function

```
void FbxLayerElement::IncRefCount()
```

AST · строки 243–243

```
243 Операция — mRefCount++
```

<a id="sym-1816337"></a>

## FbxLayerElement::DecRefCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 244 · function

```
int FbxLayerElement::DecRefCount()
```

AST · строки 244–244

```
244 Операция — mRefCount--
244 Если (mRefCount < 0)
244   Записывает в mRefCount значение 0
244 Возвращает mRefCount
```

<a id="sym-1816338"></a>

## FbxLayerElement::FbxLayerElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 247 · function

```
FbxLayerElement::FbxLayerElement()
```

AST · строки 247–254

```
248 Инициализирует — : mMappingMode(eNone) , mReferenceMode(eDirect) , mName("") , mOwner(NULL) , mRefCount(0)
253 Пустое тело функции.
```

<a id="sym-1816339"></a>

## FbxLayerElement::~FbxLayerElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 256 · function

```
FbxLayerElement::~FbxLayerElement()
```

AST · строки 256–258

```
257 Пустое тело функции.
```

<a id="sym-1816340"></a>

## FbxLayerElement::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 268 · function

```
void FbxLayerElement::Destruct()
```

AST · строки 268–268

```
268 Если (DecRefCount() == 0)
268   Вызывает FbxDelete(this)
```

<a id="sym-1816341"></a>

## FbxLayerElement::SetOwner

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 269 · prototype

```
void FbxLayerElement::SetOwner(FbxLayerContainer * pOwner,int pInstance=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816342"></a>

## FbxLayerElement::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 271 · prototype

```
FbxLayerElement::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1816343"></a>

## FbxLayerElement::MemorySize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 274 · function

```
int FbxLayerElement::MemorySize() const
```

AST · строки 274–274

```
274 Возвращает 0
```

<a id="sym-1816344"></a>

## FbxLayerElement::ContentWriteTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 275 · prototype

```
bool FbxLayerElement::ContentWriteTo(FbxStream & pStream) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1255](symbols-1817.md#sym-1816444)

<a id="sym-1816345"></a>

## FbxLayerElement::ContentReadFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 276 · prototype

```
bool FbxLayerElement::ContentReadFrom(const FbxStream & pStream)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1291](symbols-1817.md#sym-1816445)

<a id="sym-1816346"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 322 · function

```
EFbxType FbxTypeOf(const FbxRefPtr &)
```

AST · строки 322–322

```
322 Возвращает eFbxReference
```

<a id="sym-1816347"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 323 · function

```
EFbxType FbxTypeOf(const FbxLayerElementArrayPtr &)
```

AST · строки 323–323

```
323 Возвращает eFbxReference
```

<a id="sym-1816348"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 324 · function

```
EFbxType FbxTypeOf(const FbxSurfaceMaterialPtr &)
```

AST · строки 324–324

```
324 Возвращает eFbxReference
```

<a id="sym-1816349"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 325 · function

```
EFbxType FbxTypeOf(const FbxTexturePtr &)
```

AST · строки 325–325

```
325 Возвращает eFbxReference
```

<a id="sym-1816350"></a>

## FbxLayerElementArray::FbxLayerElementArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 343 · prototype

```
FbxLayerElementArray::FbxLayerElementArray(EFbxType pDataType)
```

Комментарий исходника

```
Constructor.
\param pDataType The data type of the items in the data array.
```

<a id="sym-1816351"></a>

## FbxLayerElementArray::~FbxLayerElementArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 346 · prototype

```
FbxLayerElementArray::~FbxLayerElementArray()
```

Комментарий исходника

```
!Destructor.
```

<a id="sym-1816352"></a>

## FbxLayerElementArray::ClearStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 356 · function

```
void FbxLayerElementArray::ClearStatus()
```

Выполняет присваивание mStatus из LockAccessStatus::eSuccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–356

```
356 Записывает в mStatus значение LockAccessStatus::eSuccess
```

<a id="sym-1816353"></a>

## FbxLayerElementArray::GetStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 359 · function

```
LockAccessStatus::ELockAccessStatus FbxLayerElementArray::GetStatus() const
```

AST · строки 359–359

```
359 Возвращает mStatus
```

<a id="sym-1816354"></a>

## FbxLayerElementArray::IsWriteLocked

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 370 · function

```
bool FbxLayerElementArray::IsWriteLocked() const
```

AST · строки 370–370

```
370 Возвращает mWriteLock
```

<a id="sym-1816355"></a>

## FbxLayerElementArray::GetReadLockCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 375 · function

```
int FbxLayerElementArray::GetReadLockCount() const
```

AST · строки 375–375

```
375 Возвращает mReadLockCount
```

<a id="sym-1816356"></a>

## FbxLayerElementArray::IsInUse

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 381 · prototype

```
bool FbxLayerElementArray::IsInUse() const
```

Комментарий исходника

```
Returns whether this Array is accessed in any way.
\return           \c True if it is in use, \c false otherwise.
```

<a id="sym-1816357"></a>

## FbxLayerElementArray::ReadLock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 386 · prototype

```
int FbxLayerElementArray::ReadLock() const
```

Комментарий исходника

```
Increments the number of read locks on this array.
\return           The current number of read locks (including the one just grabbed) or 0 if a write lock is active.
```

<a id="sym-1816358"></a>

## FbxLayerElementArray::ReadUnlock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 391 · prototype

```
int FbxLayerElementArray::ReadUnlock() const
```

Комментарий исходника

```
Releases a read lock on this array.
\return           The remaining read locks or -1 if a write lock is active.
```

<a id="sym-1816359"></a>

## FbxLayerElementArray::WriteLock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 397 · prototype

```
bool FbxLayerElementArray::WriteLock() const
```

Комментарий исходника

```
Locks this array for writing. The data in the array is wiped out.
\return           \c True if a write lock has been successfully granted, \c false if one or more read locks
                  are active.
```

<a id="sym-1816360"></a>

## FbxLayerElementArray::WriteUnlock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 401 · prototype

```
void FbxLayerElementArray::WriteUnlock() const
```

Комментарий исходника

```
Releases the write lock on this array.
```

<a id="sym-1816361"></a>

## FbxLayerElementArray::ReadWriteLock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 407 · prototype

```
bool FbxLayerElementArray::ReadWriteLock() const
```

Комментарий исходника

```
Locks this array for writing. The data that already exists in the array is kept and is valid.
\return           \c True if a write lock has been successfully granted, \c false if one or more read locks
                  are active.
```

<a id="sym-1816362"></a>

## FbxLayerElementArray::ReadWriteUnlock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 411 · prototype

```
void FbxLayerElementArray::ReadWriteUnlock() const
```

Комментарий исходника

```
Releases the write lock on this array.
```

<a id="sym-1816363"></a>

## FbxLayerElementArray::GetLocked

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 438 · prototype

```
void * FbxLayerElementArray::GetLocked(ELockMode pLockMode,EFbxType pDataType)
```

Комментарий исходника

```
Grants a locked access to the data buffer. 
\param pLockMode                 Access mode to the data buffer.
\param pDataType                 If defined, tries to return the data as this type.
\return                          A pointer to the data buffer or NULL if a failure occurs.
\remarks                         In the case of a failure, the Status is updated with the
                                 reason for the failure. Also, when a type conversion occurs, a second buffer 
                                 of the new type is allocated. In this case, the LockMode does not apply to the
                                 returned buffer since it is a copy but it does apply to the internal data of this
                                 object. The returned buffer still remains a property of this object and is
                                 deleted when the pointer is released or the object is destroyed. At the moment of 
                                 release or destruction, the values in this buffer are copied back into this object.
```

<a id="sym-1816364"></a>

## FbxLayerElementArray::GetLocked

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 451 · function

```
void * FbxLayerElementArray::GetLocked(ELockMode pLockMode=eReadWriteLock)
```

Возвращает результат GetLocked с аргументами pLockMode, mDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает GetLocked(pLockMode, mDataType)
```

<a id="sym-1816365"></a>

## FbxLayerElementArray::GetLocked

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 464 · function

```
T * FbxLayerElementArray::GetLocked(T *,ELockMode pLockMode=eReadWriteLock)
```

AST · строки 464–464

```
464 Объявляет — T v;
464 Возвращает (T*)GetLocked(pLockMode, FbxTypeOf(v))
```

<a id="sym-1816366"></a>

## FbxLayerElementArray::Release

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 476 · prototype

```
void FbxLayerElementArray::Release(void ** pDataPtr,EFbxType pDataType)
```

Комментарий исходника

```
Unlock the data buffer.
\param pDataPtr                  The buffer to be released.
\param pDataType                 The data type of the data buffer.
\remarks                         The passed pointer must be the one obtained by the call to GetLocked().
                                 Any other pointer causes this method to fail and the Status is updated with
                                 the reason for the failure. If the passed pointer refers a converted data
                                 buffer (see comment of GetLocked), this method copies the GetCount() items 
                                 of the received buffer back into this object. Any other items that may have been added
                                 using a realloc call are ignored.
```

<a id="sym-1816367"></a>

## FbxLayerElementArray::Release

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 487 · function

```
void FbxLayerElementArray::Release(void ** pDataPtr)
```

Передаёт управление Release с аргументами pDataPtr, mDataType. Сам вызов записан как отдельная инструкция.

AST · строки 487–487

```
487 Вызывает Release(pDataPtr, mDataType)
```

<a id="sym-1816368"></a>

## FbxLayerElementArray::Release

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 499 · function

```
void FbxLayerElementArray::Release(T ** pDataPtr,T * dummy)
```

AST · строки 499–503

```
501 Объявляет — T*** voidPtr = &pDataPtr;
502 Вызывает Release((void**)*voidPtr, FbxTypeOf(*dummy))
```

<a id="sym-1816369"></a>

## FbxLayerElementArray::GetStride

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 507 · prototype

```
size_t FbxLayerElementArray::GetStride() const
```

Комментарий исходника

```
Returns the Stride size which equals the size of the data type of the data buffer.
```

<a id="sym-1816370"></a>

## FbxLayerElementArray::GetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 515 · prototype

```
int FbxLayerElementArray::GetCount() const
```

Комментарий исходника

```
! Returns the count of items in the data buffer.
```

<a id="sym-1816371"></a>

## FbxLayerElementArray::SetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 520 · prototype

```
void FbxLayerElementArray::SetCount(int pCount)
```

Комментарий исходника

```
Sets the count of items in the data buffer.
\param pCount               The count of items to be set.
```

<a id="sym-1816372"></a>

## FbxLayerElementArray::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 523 · prototype

```
void FbxLayerElementArray::Clear()
```

Комментарий исходника

```
! Clears the data buffer.
```

<a id="sym-1816373"></a>

## FbxLayerElementArray::Resize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 528 · prototype

```
void FbxLayerElementArray::Resize(int pItemCount)
```

Комментарий исходника

```
Resizes the data buffer.
\param pItemCount           The new size of the data buffer.
```

<a id="sym-1816374"></a>

## FbxLayerElementArray::AddMultiple

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 533 · prototype

```
void FbxLayerElementArray::AddMultiple(int pItemCount)
```

Комментарий исходника

```
Appends space to the data buffer.
\param pItemCount           The appended space size
```

<a id="sym-1816375"></a>

## FbxLayerElementArray::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 540 · prototype

```
int FbxLayerElementArray::Add(const void * pItem,EFbxType pValueType)
```

Комментарий исходника

```
Appends a new item to the end of the data buffer.
\param pItem                Pointer of the new item to be added
\param pValueType           Data type of the new item 
\return                     The index of the new item
```

<a id="sym-1816376"></a>

## FbxLayerElementArray::InsertAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 549 · prototype

```
int FbxLayerElementArray::InsertAt(int pIndex,const void * pItem,EFbxType pValueType)
```

Комментарий исходника

```
Inserts a new item at the specified position of the data buffer.
\param pIndex               The specified position
\param pItem                Pointer of the new item to be inserted
\param pValueType           Data type of the new item 
\return                     The index of the inserted item
\remarks The input index must be within valid range and no error will be thrown if it is invalid.
```

<a id="sym-1816377"></a>

## FbxLayerElementArray::SetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 557 · prototype

```
void FbxLayerElementArray::SetAt(int pIndex,const void * pItem,EFbxType pValueType)
```

Комментарий исходника

```
Sets the value for the specified item.
\param pIndex               The index of the item to be updated.
\param pItem                Pointer of the item whose value is copied to pIndex'th item
\param pValueType           Data type of the item 
\remarks The input index must be within valid range and no error will be thrown if it is invalid.
```

<a id="sym-1816378"></a>

## FbxLayerElementArray::SetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 564 · prototype

```
void FbxLayerElementArray::SetLast(const void * pItem,EFbxType pValueType)
```

Комментарий исходника

```
Sets the value of the last item.
\param pItem                Pointer of the item whose value is copied to the last item
\param pValueType           Data type of the item 
\remarks The array should contain at least one item and no error will be thrown if it is empty.
```

<a id="sym-1816379"></a>

## FbxLayerElementArray::RemoveAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 572 · prototype

```
void FbxLayerElementArray::RemoveAt(int pIndex,void ** pItem,EFbxType pValueType)
```

Комментарий исходника

```
Removes the specified item from the data buffer.
\param pIndex               The index of the item to be removed               
\param pItem                Place to hold the value of the removed item.
\param pValueType           Data type of the item
\remarks The input index must be within valid range and no error will be thrown if it is invalid.
```

<a id="sym-1816380"></a>

## FbxLayerElementArray::RemoveLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 579 · prototype

```
void FbxLayerElementArray::RemoveLast(void ** pItem,EFbxType pValueType)
```

Комментарий исходника

```
Removes the last item from the data buffer.    
\param pItem                Place to hold the value of the removed item.
\param pValueType           Data type of the item
\remarks The array should contain at least one item and no error will be thrown if it is empty.
```

<a id="sym-1816381"></a>

## FbxLayerElementArray::RemoveIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 586 · prototype

```
bool FbxLayerElementArray::RemoveIt(void ** pItem,EFbxType pValueType)
```

Комментарий исходника

```
Removes one item from the data buffer.    
\param pItem                The first item who equals pItem is to be removed
\param pValueType           Data type of the item 
\return                     \c True if the item is removed successfully, \c false otherwise
```

<a id="sym-1816382"></a>

## FbxLayerElementArray::GetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 595 · prototype

```
bool FbxLayerElementArray::GetAt(int pIndex,void ** pItem,EFbxType pValueType) const
```

Комментарий исходника

```
Returns the specified item's value.  
\param pIndex               Index of the item
\param pItem                Place to hold the item's value
\param pValueType           Data type of the item 
\return                     \c True if the item's value is returned successfully, \c false otherwise 
\remarks                    If the index is invalid, pItem is set to zero.
```

<a id="sym-1816383"></a>

## FbxLayerElementArray::GetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 602 · prototype

```
bool FbxLayerElementArray::GetFirst(void ** pItem,EFbxType pValueType) const
```

Комментарий исходника

```
Returns the first item's value.  
\param pItem                Place to hold the item's value
\param pValueType           Data type of the item 
\return                     \c True if the item's value is returned successfully, \c false otherwise
```

<a id="sym-1816384"></a>

## FbxLayerElementArray::GetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 609 · prototype

```
bool FbxLayerElementArray::GetLast(void ** pItem,EFbxType pValueType) const
```

Комментарий исходника

```
Returns the last item's value.  
\param pItem                Place to hold the item's value
\param pValueType           Data type of the item 
\return                     \c True if the item's value is returned successfully, \c false otherwise
```

<a id="sym-1816385"></a>

## FbxLayerElementArray::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 617 · prototype

```
int FbxLayerElementArray::Find(const void * pItem,EFbxType pValueType) const
```

Комментарий исходника

```
Searches for an item in the data buffer.  
\param pItem                The value of the item for which to search.
\param pValueType           Data type of the item 
\return                     The index of the item found, -1 if not found.
\remarks                    The index of the first item whose value equals pItem is returned.
```

<a id="sym-1816386"></a>

## FbxLayerElementArray::FindAfter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 626 · prototype

```
int FbxLayerElementArray::FindAfter(int pAfterIndex,const void * pItem,EFbxType pValueType) const
```

Комментарий исходника

```
Searches for an item after the specified index in the data buffer.  
\param pAfterIndex          The specified index after which the searching begins
\param pItem                The value of the item for which to search, the searching begins after pAfterIndex.
\param pValueType           Data type of the item 
\return                     The index of the item found, -1 if not found.
\remarks                    The index of the first item whose value equals pItem is returned.
```

<a id="sym-1816387"></a>

## FbxLayerElementArray::FindBefore

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 635 · prototype

```
int FbxLayerElementArray::FindBefore(int pBeforeIndex,const void * pItem,EFbxType pValueType) const
```

Комментарий исходника

```
Searches for an item before the specified index in the data buffer.  
\param pBeforeIndex         The specified index before which the searching begins
\param pItem                The value of the item for which to search, the searching begins before pBeforeIndex.
\param pValueType           The item's data type. 
\return                     The index of the item found, -1 if not found.
\remarks                    The index of the first item whose value equals pItem is returned.
```

<a id="sym-1816388"></a>

## FbxLayerElementArray::IsEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 641 · prototype

```
bool FbxLayerElementArray::IsEqual(const FbxLayerElementArray & pArray) const
```

Комментарий исходника

```
Equivalence operator
\param pArray               Array compared to this one
\return                     \c True if equal. \c false otherwise.
```

<a id="sym-1816389"></a>

## FbxLayerElementArray::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 647 · function

```
int FbxLayerElementArray::Add(T const & pItem)
```

AST · строки 647–647

```
647 Возвращает Add((const void*)&pItem, FbxTypeOf(pItem))
```

<a id="sym-1816390"></a>

## FbxLayerElementArray::InsertAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 655 · function

```
int FbxLayerElementArray::InsertAt(int pIndex,T const & pItem)
```

AST · строки 655–655

```
655 Возвращает InsertAt(pIndex, (const void*)&pItem, FbxTypeOf(pItem))
```

<a id="sym-1816391"></a>

## FbxLayerElementArray::SetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 662 · function

```
void FbxLayerElementArray::SetAt(int pIndex,T const & pItem)
```

AST · строки 662–662

```
662 Вызывает SetAt(pIndex, (const void*)&pItem, FbxTypeOf(pItem))
```

<a id="sym-1816392"></a>

## FbxLayerElementArray::SetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 668 · function

```
void FbxLayerElementArray::SetLast(T const & pItem)
```

AST · строки 668–668

```
668 Вызывает SetLast((const void*)&pItem, FbxTypeOf(pItem))
```

<a id="sym-1816393"></a>

## FbxLayerElementArray::RemoveAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 675 · function

```
void FbxLayerElementArray::RemoveAt(int pIndex,T * pItem)
```

AST · строки 675–679

```
677 Объявляет — T** voidPtr = &pItem;
678 Вызывает RemoveAt(pIndex, (void**)voidPtr, FbxTypeOf(*pItem))
```

<a id="sym-1816394"></a>

## FbxLayerElementArray::RemoveLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 685 · function

```
void FbxLayerElementArray::RemoveLast(T * pItem)
```

AST · строки 685–689

```
687 Объявляет — T** voidPtr = &pItem;
688 Вызывает RemoveLast((void**)voidPtr, FbxTypeOf(*pItem))
```

<a id="sym-1816395"></a>

## FbxLayerElementArray::RemoveIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 695 · function

```
bool FbxLayerElementArray::RemoveIt(T * pItem)
```

AST · строки 695–699

```
697 Объявляет — T** voidPtr = &pItem;
698 Возвращает RemoveIt((void**)voidPtr, FbxTypeOf(*pItem))
```

<a id="sym-1816396"></a>

## FbxLayerElementArray::GetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 707 · function

```
bool FbxLayerElementArray::GetAt(int pIndex,T * pItem) const
```

AST · строки 707–711

```
709 Объявляет — T** voidPtr = &pItem;
710 Возвращает GetAt(pIndex, (void**)voidPtr, FbxTypeOf(*pItem))
```

<a id="sym-1816397"></a>

## FbxLayerElementArray::GetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 717 · function

```
bool FbxLayerElementArray::GetFirst(T * pItem) const
```

AST · строки 717–721

```
719 Объявляет — T** voidPtr = &pItem;
720 Возвращает GetFirst((void**)voidPtr, FbxTypeOf(*pItem))
```

<a id="sym-1816398"></a>

## FbxLayerElementArray::GetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 727 · function

```
bool FbxLayerElementArray::GetLast(T * pItem) const
```

AST · строки 727–731

```
729 Объявляет — T** voidPtr = &pItem;
730 Возвращает GetLast((void**)voidPtr, FbxTypeOf(*pItem))
```

<a id="sym-1816399"></a>

## FbxLayerElementArray::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 738 · function

```
int FbxLayerElementArray::Find(T const & pItem) const
```

AST · строки 738–738

```
738 Возвращает Find((const void*)&pItem, FbxTypeOf(pItem))
```

<a id="sym-1816400"></a>

## FbxLayerElementArray::FindAfter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 746 · function

```
int FbxLayerElementArray::FindAfter(int pAfterIndex,T const & pItem) const
```

AST · строки 746–746

```
746 Возвращает FindAfter(pAfterIndex, (const void*)&pItem, FbxTypeOf(pItem))
```

<a id="sym-1816401"></a>

## FbxLayerElementArray::FindBefore

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 754 · function

```
int FbxLayerElementArray::FindBefore(int pBeforeIndex,T const & pItem) const
```

AST · строки 754–754

```
754 Возвращает FindBefore(pBeforeIndex, (const void*)&pItem, FbxTypeOf(pItem))
```

<a id="sym-1816402"></a>

## FbxLayerElementArray::CopyTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 760 · function

```
void FbxLayerElementArray::CopyTo(FbxArray<T> & pDst)
```

AST · строки 760–781

```
762 Объявляет — T src;
763 Объявляет — T* srcPtr = &src;
765 Вызывает pDst.Clear()
766 Если (mDataType != FbxTypeOf(src))
768   Вызывает SetStatus(LockAccessStatus::eUnsupportedDTConversion)
769   Завершает вызов без значения
772 Вызывает pDst.Resize(GetCount())
773 Цикл — for (int i = 0; i < GetCount(); i++)
775   Если (GetAt(i, (void**)&srcPtr, mDataType))
777     Вызывает pDst.SetAt(i, src)
780 Вызывает SetStatus(LockAccessStatus::eSuccess)
```

<a id="sym-1816403"></a>

## FbxLayerElementArray::GetDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 785 · prototype

```
void * FbxLayerElementArray::GetDataPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816404"></a>

## FbxLayerElementArray::GetReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 786 · prototype

```
void * FbxLayerElementArray::GetReference(int pIndex,EFbxType pValueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816405"></a>

## FbxLayerElementArray::GetReferenceTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 787 · prototype

```
void FbxLayerElementArray::GetReferenceTo(int pIndex,void ** pRef,EFbxType pValueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816406"></a>

## FbxLayerElementArray::SetStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 789 · function

```
void FbxLayerElementArray::SetStatus(LockAccessStatus::ELockAccessStatus pVal) const
```

AST · строки 789–792

```
791 Записывает в const_cast<FbxLayerElementArray*>(this)->mStatus значение pVal
```

<a id="sym-1816407"></a>

## FbxLayerElementArray::SetImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 794 · prototype

```
void FbxLayerElementArray::SetImplementation(void * pImplementation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816408"></a>

## FbxLayerElementArray::GetImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 795 · function

```
void * FbxLayerElementArray::GetImplementation()
```

AST · строки 795–795

```
795 Возвращает mImplementation
```

<a id="sym-1816409"></a>

## FbxLayerElementArray::ConvertDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 796 · prototype

```
void FbxLayerElementArray::ConvertDataType(EFbxType pDataType,void ** pDataPtr,size_t * pStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816410"></a>

## FbxLayerElementArrayReadLock::FbxLayerElementArrayReadLock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 823 · function

```
FbxLayerElementArrayReadLock::FbxLayerElementArrayReadLock(FbxLayerElementArray & pArray)
```

AST · строки 823–826

```
823 Инициализирует — : mArray(pArray)
825 Записывает в mLockedData значение mArray.GetLocked((T*)NULL, FbxLayerElementArray::eReadLock)
```

<a id="sym-1816411"></a>

## FbxLayerElementArrayReadLock::~FbxLayerElementArrayReadLock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 831 · function

```
FbxLayerElementArrayReadLock::~FbxLayerElementArrayReadLock()
```

AST · строки 831–837

```
833 Если ( mLockedData )
835   Вызывает mArray.Release((void **) &mLockedData)
```

<a id="sym-1816412"></a>

## FbxLayerElementArrayReadLock::GetData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 842 · function

```
const T * FbxLayerElementArrayReadLock::GetData() const
```

AST · строки 842–845

```
844 Возвращает mLockedData
```

<a id="sym-1816413"></a>

## FbxLayerElementArrayTemplate::FbxLayerElementArrayTemplate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 865 · function

```
FbxLayerElementArrayTemplate::FbxLayerElementArrayTemplate(EFbxType pDataType)
```

AST · строки 865–868

```
865 Инициализирует — : FbxLayerElementArray(pDataType)
867 Пустое тело функции.
```

<a id="sym-1816414"></a>

## FbxLayerElementArrayTemplate::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 874 · function

```
int FbxLayerElementArrayTemplate::Add(T const & pItem)
```

Возвращает результат FbxLayerElementArray::Add с аргументами pItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–874

```
874 Возвращает FbxLayerElementArray::Add(pItem)
```

<a id="sym-1816415"></a>

## FbxLayerElementArrayTemplate::InsertAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 881 · function

```
int FbxLayerElementArrayTemplate::InsertAt(int pIndex,T const & pItem)
```

Возвращает результат FbxLayerElementArray::InsertAt с аргументами pIndex, pItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–881

```
881 Возвращает FbxLayerElementArray::InsertAt(pIndex, pItem)
```

<a id="sym-1816416"></a>

## FbxLayerElementArrayTemplate::SetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 887 · function

```
void FbxLayerElementArrayTemplate::SetAt(int pIndex,T const & pItem)
```

Передаёт управление FbxLayerElementArray::SetAt с аргументами pIndex, pItem. Сам вызов записан как отдельная инструкция.

AST · строки 887–887

```
887 Вызывает FbxLayerElementArray::SetAt(pIndex, pItem)
```

<a id="sym-1816417"></a>

## FbxLayerElementArrayTemplate::SetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 892 · function

```
void FbxLayerElementArrayTemplate::SetLast(T const & pItem)
```

Передаёт управление FbxLayerElementArray::SetLast с аргументами pItem. Сам вызов записан как отдельная инструкция.

AST · строки 892–892

```
892 Вызывает FbxLayerElementArray::SetLast(pItem)
```

<a id="sym-1816418"></a>

## FbxLayerElementArrayTemplate::RemoveAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 898 · function

```
T FbxLayerElementArrayTemplate::RemoveAt(int pIndex)
```

AST · строки 898–898

```
898 Объявляет — T lValue;
898 Вызывает FbxLayerElementArray::RemoveAt(pIndex, &lValue)
898 Возвращает lValue
```

<a id="sym-1816419"></a>

## FbxLayerElementArrayTemplate::RemoveLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 903 · function

```
T FbxLayerElementArrayTemplate::RemoveLast()
```

AST · строки 903–903

```
903 Объявляет — T lValue;
903 Вызывает FbxLayerElementArray::RemoveLast(&lValue)
903 Возвращает lValue
```

<a id="sym-1816420"></a>

## FbxLayerElementArrayTemplate::RemoveIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 909 · function

```
bool FbxLayerElementArrayTemplate::RemoveIt(T const & pItem)
```

Возвращает результат FbxLayerElementArray::RemoveIt с аргументами &pItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–909

```
909 Возвращает FbxLayerElementArray::RemoveIt(&pItem)
```

<a id="sym-1816421"></a>

## FbxLayerElementArrayTemplate::GetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 916 · function

```
T FbxLayerElementArrayTemplate::GetAt(int pIndex) const
```

AST · строки 916–916

```
916 Объявляет — T lValue;
916 Вызывает FbxLayerElementArray::GetAt(pIndex, &lValue)
916 Возвращает lValue
```

<a id="sym-1816422"></a>

## FbxLayerElementArrayTemplate::GetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 921 · function

```
T FbxLayerElementArrayTemplate::GetFirst() const
```

AST · строки 921–921

```
921 Объявляет — T lValue;
921 Вызывает FbxLayerElementArray::GetFirst(&lValue)
921 Возвращает lValue
```

<a id="sym-1816423"></a>

## FbxLayerElementArrayTemplate::GetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 926 · function

```
T FbxLayerElementArrayTemplate::GetLast() const
```

AST · строки 926–926

```
926 Объявляет — T lValue;
926 Вызывает FbxLayerElementArray::GetLast(&lValue)
926 Возвращает lValue
```

<a id="sym-1816424"></a>

## FbxLayerElementArrayTemplate::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 933 · function

```
int FbxLayerElementArrayTemplate::Find(T const & pItem)
```

Возвращает результат FbxLayerElementArray::Find с аргументами pItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 933–933

```
933 Возвращает FbxLayerElementArray::Find(pItem)
```

<a id="sym-1816425"></a>

## FbxLayerElementArrayTemplate::FindAfter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 941 · function

```
int FbxLayerElementArrayTemplate::FindAfter(int pAfterIndex,T const & pItem)
```

Возвращает результат FbxLayerElementArray::FindAfter с аргументами pAfterIndex, pItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–941

```
941 Возвращает FbxLayerElementArray::FindAfter(pAfterIndex, pItem)
```

<a id="sym-1816426"></a>

## FbxLayerElementArrayTemplate::FindBefore

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 949 · function

```
int FbxLayerElementArrayTemplate::FindBefore(int pBeforeIndex,T const & pItem)
```

Возвращает результат FbxLayerElementArray::FindBefore с аргументами pBeforeIndex, pItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–949

```
949 Возвращает FbxLayerElementArray::FindBefore(pBeforeIndex, pItem)
```

<a id="sym-1816427"></a>

## FbxLayerElementArrayTemplate::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 956 · function

```
T FbxLayerElementArrayTemplate::operator [](int pIndex) const
```

AST · строки 956–956

```
956 Объявляет — T lValue;
956 Вызывает FbxLayerElementArray::GetAt(pIndex, &lValue)
956 Возвращает lValue
```

<a id="sym-1816428"></a>

## FbxLayerElementArrayTemplate::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 961 · function

```
FbxLayerElementArray & FbxLayerElementArrayTemplate::operator =(const FbxArray<T> & pArrayTemplate)
```

Границы Ctags · строки 961–973

```
963 Вызывает SetStatus(LockAccessStatus::eNoWriteLock)
964 Если (WriteLock())
966   Вызывает SetCount(pArrayTemplate.GetCount())
967   Цикл — for (int i = 0; i < pArrayTemplate.GetCount(); i++)
968     Вызывает SetAt(i, pArrayTemplate.GetAt(i))
969   Вызывает WriteUnlock()
970   Вызывает SetStatus(LockAccessStatus::eSuccess)
972 Возвращает *this
```

<a id="sym-1816429"></a>

## FbxLayerElementArrayTemplate::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 978 · function

```
FbxLayerElementArrayTemplate<T> & FbxLayerElementArrayTemplate::operator =(const FbxLayerElementArrayTemplate<T> & pArrayTemplate)
```

Границы Ctags · строки 978–993

```
980 Если ( this != &pArrayTemplate )
982   Вызывает SetStatus(LockAccessStatus::eNoWriteLock)
983   Если (WriteLock())
985     Вызывает SetCount(pArrayTemplate.GetCount())
986     Цикл — for (int i = 0; i < pArrayTemplate.GetCount(); i++)
987       Вызывает SetAt(i, pArrayTemplate.GetAt(i))
988     Вызывает WriteUnlock()
989     Вызывает SetStatus(LockAccessStatus::eSuccess)
992 Возвращает *this
```

<a id="sym-1816430"></a>

## FbxLayerElementArrayTemplate::AsReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1000 · function

```
T & FbxLayerElementArrayTemplate::AsReference(int pIndex)
```

Границы Ctags · строки 1000–1000

```
1000 Объявляет — T* v = (T*)FbxLayerElementArray::GetReference(pIndex, mDataType);
1000 Возвращает (v)?*v:dummy
```

<a id="sym-1816431"></a>

## RemapIndexArrayTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1013 · prototype

```
FBXSDK_DLL int RemapIndexArrayTo(FbxLayerElement * pLayerEl,FbxLayerElement::EMappingMode pNewMapping,FbxLayerElementArrayTemplate<int> * pIndexArray)
```

Комментарий исходника

```
Remap the index array to a new EMappingMode
\param pLayerEl     The layer element to remap
\param pNewMapping  The new mapping mode
\param pIndexArray  The index array to modify
\return return -1 if the layer element is FbxLayerElement::eDirect
        0 if layer element or index array is \c NULL and 1 if the remap is successful
```

<a id="sym-1816432"></a>

## FbxLayerElementTemplate::GetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1030 · function

```
FbxLayerElementArrayTemplate<Type> & FbxLayerElementTemplate::GetDirectArray() const
```

Границы Ctags · строки 1030–1039

```
1032 Вызывает FBX_ASSERT(mReferenceMode == FbxLayerElement::eDirect || mReferenceMode == FbxLayerElement::eIndexToDirect)
1034 Если (mDirectArray == NULL)
1036   Выбрасывает исключение — throw std::runtime_error("FbxLayerElementArrayTemplate - mDirectArray is NULL");
1038 Возвращает *mDirectArray
```

<a id="sym-1816433"></a>

## FbxLayerElementTemplate::GetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1045 · function

```
FbxLayerElementArrayTemplate<Type> & FbxLayerElementTemplate::GetDirectArray()
```

Границы Ctags · строки 1045–1054

```
1047 Вызывает FBX_ASSERT(mReferenceMode == FbxLayerElement::eDirect || mReferenceMode == FbxLayerElement::eIndexToDirect)
1049 Если (mDirectArray == NULL)
1051   Выбрасывает исключение — throw std::runtime_error("FbxLayerElementArrayTemplate - mDirectArray is NULL");
1053 Возвращает *mDirectArray
```

<a id="sym-1816434"></a>

## FbxLayerElementTemplate::GetIndexArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1060 · function

```
FbxLayerElementArrayTemplate<int> & FbxLayerElementTemplate::GetIndexArray() const
```

Границы Ctags · строки 1060–1064

```
1062 Вызывает FBX_ASSERT(mReferenceMode == FbxLayerElement::eIndex || mReferenceMode == FbxLayerElement::eIndexToDirect)
1063 Возвращает *mIndexArray
```

<a id="sym-1816435"></a>

## FbxLayerElementTemplate::GetIndexArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1070 · function

```
FbxLayerElementArrayTemplate<int> & FbxLayerElementTemplate::GetIndexArray()
```

Границы Ctags · строки 1070–1074

```
1072 Вызывает FBX_ASSERT(mReferenceMode == FbxLayerElement::eIndex || mReferenceMode == FbxLayerElement::eIndexToDirect)
1073 Возвращает *mIndexArray
```

<a id="sym-1816436"></a>

## FbxLayerElementTemplate::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1080 · function

```
bool FbxLayerElementTemplate::Clear()
```

AST · строки 1080–1090

```
1082 Объявляет — bool ret = true;
1083 Вызывает mDirectArray->Clear()
1084 Записывает в ret значение (mDirectArray->GetStatus() == LockAccessStatus::eSuccess)
1086 Вызывает mIndexArray->Clear()
1087 Обновляет ret операцией |= с (mIndexArray->GetStatus() == LockAccessStatus::eSuccess)
1089 Возвращает ret
```

<a id="sym-1816437"></a>

## FbxLayerElementTemplate::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1098 · function

```
bool FbxLayerElementTemplate::operator ==(const FbxLayerElementTemplate & pOther) const
```

AST · строки 1098–1143

```
1100 Объявляет — bool ret = true;
1102 Если (pOther.GetReferenceMode() == FbxLayerElement::eDirect || pOther.GetReferenceMode() == FbxLayerElement::eIndexToDirect)
1105   Объявляет — const FbxLayerElementArrayTemplate<Type>& directArray = pOther.GetDirectArray();
1106   Если ( directArray.GetCount() != mDirectArray->GetCount() || !directArray.ReadLock() || !mDirectArray->ReadLock() )
1109     Записывает в ret значение false
1112   Если ( ret && !mDirectArray->IsEqual(directArray) )
1113     Записывает в ret значение false
1115   Вызывает directArray.ReadUnlock()
1116   Вызывает mDirectArray->ReadUnlock()
1119 Если (ret)
1121   Если (pOther.GetReferenceMode() == FbxLayerElement::eIndex || pOther.GetReferenceMode() == FbxLayerElement::eIndexToDirect)
1124     Объявляет — const FbxLayerElementArrayTemplate<int>& indexArray = pOther.GetIndexArray();
1125     Если ( indexArray.GetCount() != mIndexArray->GetCount() || !indexArray.ReadLock() || !mIndexArray->ReadLock() )
1128       Записывает в ret значение false
1131     Если ( ret && !mIndexArray->IsEqual(indexArray) )
1132       Записывает в ret значение false
1134     Вызывает indexArray.ReadUnlock()
1135     Вызывает mIndexArray->ReadUnlock()
1139 Если (ret == false)
1140   Возвращает false
1142 Возвращает FbxLayerElement::operator==(pOther)
```

<a id="sym-1816438"></a>

## FbxLayerElementTemplate::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1148 · function

```
FbxLayerElementTemplate & FbxLayerElementTemplate::operator =(FbxLayerElementTemplate const & pOther)
```

Границы Ctags · строки 1148–1171

```
1150 Вызывает FBX_ASSERT(mDirectArray != NULL)
1151 Вызывает FBX_ASSERT(mIndexArray != NULL)
1153 Если (pOther.GetReferenceMode() == FbxLayerElement::eDirect || pOther.GetReferenceMode() == FbxLayerElement::eIndexToDirect)
1156   Объявляет — const FbxLayerElementArrayTemplate<Type>& directArray = pOther.GetDirectArray();
1157   Записывает в *mDirectArray значение directArray
1160 Если (pOther.GetReferenceMode() == FbxLayerElement::eIndex || pOther.GetReferenceMode() == FbxLayerElement::eIndexToDirect)
1163   Объявляет — const FbxLayerElementArrayTemplate<int>& indexArray = pOther.GetIndexArray();
1164   Записывает в *mIndexArray значение indexArray
1167 Объявляет — FbxLayerElement* myself = (FbxLayerElement*)this;
1168 Объявляет — FbxLayerElement* myOther = (FbxLayerElement*)&pOther;
1169 Записывает в *myself значение *myOther
1170 Возвращает *this
```

<a id="sym-1816439"></a>

## FbxLayerElementTemplate::RemapIndexTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1180 · function

```
int FbxLayerElementTemplate::RemapIndexTo(FbxLayerElement::EMappingMode pNewMapping)
```

Возвращает результат RemapIndexArrayTo с аргументами this, pNewMapping, mIndexArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1180–1183

```
1182 Возвращает RemapIndexArrayTo(this, pNewMapping, mIndexArray)
```

<a id="sym-1816440"></a>

## FbxLayerElementTemplate::FbxLayerElementTemplate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1190 · function

```
FbxLayerElementTemplate::FbxLayerElementTemplate()
```

AST · строки 1190–1194

```
1192 Записывает в mDirectArray значение NULL
1193 Записывает в mIndexArray значение NULL
```

<a id="sym-1816441"></a>

## FbxLayerElementTemplate::~FbxLayerElementTemplate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1196 · function

```
FbxLayerElementTemplate::~FbxLayerElementTemplate()
```

AST · строки 1196–1200

```
1198 Вызывает FbxDelete(mDirectArray)
1199 Вызывает FbxDelete(mIndexArray)
```

<a id="sym-1816442"></a>

## FbxLayerElementTemplate::AllocateArrays

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1202 · function

```
void FbxLayerElementTemplate::AllocateArrays()
```

AST · строки 1202–1206

```
1204 Записывает в mDirectArray значение FbxNew< FbxLayerElementArrayTemplate<Type> >(mType->GetType())
1205 Записывает в mIndexArray значение FbxNew< FbxLayerElementArrayTemplate<int> >(FbxIntDT.GetType())
```

<a id="sym-1816443"></a>

## FbxLayerElementTemplate::MemorySize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1209 · function

```
int FbxLayerElementTemplate::MemorySize() const
```

AST · строки 1209–1215

```
1211 Объявляет — int size = FbxLayerElement::MemorySize();
1212 Обновляет size операцией += с (mDirectArray->GetCount()*sizeof(Type))
1213 Обновляет size операцией += с (mIndexArray->GetCount()*sizeof(int))
1214 Возвращает size
```

<a id="sym-1816444"></a>

## FbxLayerElementTemplate::ContentWriteTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1221 · function

```
bool FbxLayerElementTemplate::ContentWriteTo(FbxStream & pStream) const
```

AST · строки 1221–1256

```
1223 Объявляет — void* a;
1224 Объявляет — int s,v;
1225 Объявляет — int count = 0;
1228 Записывает в count значение mDirectArray->GetCount()
1229 Записывает в s значение pStream.Write(&count, sizeof(int))
1230 Если (s != sizeof(int))
1230   Возвращает false
1231 Если (count > 0)
1233   Записывает в a значение mDirectArray->GetLocked()
1234   Вызывает FBX_ASSERT(a != NULL)
1235   Записывает в v значение count*sizeof(Type)
1236   Записывает в s значение pStream.Write(a, v)
1237   Вызывает mDirectArray->Release(&a)
1238   Если (s != v)
1238     Возвращает false
1242 Записывает в count значение mIndexArray->GetCount()
1243 Записывает в s значение pStream.Write(&count, sizeof(int))
1244 Если (s != sizeof(int))
1244   Возвращает false
1245 Если (count > 0)
1247   Записывает в a значение mIndexArray->GetLocked()
1248   Вызывает FBX_ASSERT(a != NULL)
1249   Записывает в v значение count*sizeof(int)
1250   Записывает в s значение pStream.Write(a, v)
1251   Вызывает mIndexArray->Release(&a)
1252   Если (s != v)
1252     Возвращает false
1255 Возвращает FbxLayerElement::ContentWriteTo(pStream)
```

<a id="sym-1816445"></a>

## FbxLayerElementTemplate::ContentReadFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1258 · function

```
bool FbxLayerElementTemplate::ContentReadFrom(const FbxStream & pStream)
```

AST · строки 1258–1292

```
1260 Объявляет — void* a;
1261 Объявляет — int s,v;
1262 Объявляет — int count = 0;
1265 Записывает в s значение pStream.Read(&count, sizeof(int))
1266 Если (s != sizeof(int))
1266   Возвращает false
1267 Вызывает mDirectArray->Resize(count)
1268 Если (count > 0)
1270   Записывает в a значение mDirectArray->GetLocked()
1271   Вызывает FBX_ASSERT(a != NULL)
1272   Записывает в v значение count*sizeof(Type)
1273   Записывает в s значение pStream.Read(a, v)
1274   Вызывает mDirectArray->Release(&a)
1275   Если (s != v)
1275     Возвращает false
1279 Записывает в s значение pStream.Read(&count, sizeof(int))
1280 Если (s != sizeof(int))
1280   Возвращает false
1281 Вызывает mIndexArray->Resize(count)
1282 Если (count > 0)
1284   Записывает в a значение mIndexArray->GetLocked()
1285   Вызывает FBX_ASSERT(a != NULL)
1286   Записывает в v значение count*sizeof(int)
1287   Записывает в s значение pStream.Read(a, v)
1288   Вызывает mIndexArray->Release(&a)
1289   Если (s != v)
1289     Возвращает false
1291 Возвращает FbxLayerElement::ContentReadFrom(pStream)
```

<a id="sym-1816446"></a>

## FbxLayerElementNormal::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1320 · prototype

```
FbxLayerElementNormal::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE(LayerElementNormal)
```

[Одноимённые определения макроса](macros.md#macro-545)

Комментарий исходника

```
Allocation method.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816447"></a>

## FbxLayerElementNormal::FbxLayerElementNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1323 · prototype

```
FbxLayerElementNormal::FbxLayerElementNormal()
```

Вхождение вызова · строки 1323–1323

```
1323 В теле другой функции вызывается FbxLayerElementNormal(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816448"></a>

## FbxLayerElementNormal::~FbxLayerElementNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1324 · prototype

```
FbxLayerElementNormal::~FbxLayerElementNormal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816449"></a>

## FbxLayerElementBinormal::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1337 · prototype

```
FbxLayerElementBinormal::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE(LayerElementBinormal)
```

[Одноимённые определения макроса](macros.md#macro-545)

Комментарий исходника

```
Allocation method.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816450"></a>

## FbxLayerElementBinormal::FbxLayerElementBinormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1340 · prototype

```
FbxLayerElementBinormal::FbxLayerElementBinormal()
```

Вхождение вызова · строки 1340–1340

```
1340 В теле другой функции вызывается FbxLayerElementBinormal(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816451"></a>

## FbxLayerElementBinormal::~FbxLayerElementBinormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1341 · prototype

```
FbxLayerElementBinormal::~FbxLayerElementBinormal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816452"></a>

## FbxLayerElementTangent::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1354 · prototype

```
FbxLayerElementTangent::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE(LayerElementTangent)
```

[Одноимённые определения макроса](macros.md#macro-545)

Комментарий исходника

```
Allocation method.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816453"></a>

## FbxLayerElementTangent::FbxLayerElementTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1357 · prototype

```
FbxLayerElementTangent::FbxLayerElementTangent()
```

Вхождение вызова · строки 1357–1357

```
1357 В теле другой функции вызывается FbxLayerElementTangent(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816454"></a>

## FbxLayerElementTangent::~FbxLayerElementTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1358 · prototype

```
FbxLayerElementTangent::~FbxLayerElementTangent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816455"></a>

## FbxLayerElementMaterial::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1412 · prototype

```
FbxLayerElementMaterial::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE(LayerElementMaterial)
```

[Одноимённые определения макроса](macros.md#macro-545)

Комментарий исходника

```
Allocation method.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816456"></a>

## FbxLayerElementMaterial::LayerElementArrayProxy::LayerElementArrayProxy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1424 · prototype

```
FbxLayerElementMaterial::LayerElementArrayProxy::LayerElementArrayProxy(EFbxType pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816457"></a>

## FbxLayerElementMaterial::LayerElementArrayProxy::SetContainer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1425 · prototype

```
void FbxLayerElementMaterial::LayerElementArrayProxy::SetContainer(FbxLayerContainer * pContainer,int pInstance=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816458"></a>

## FbxLayerElementMaterial::AllocateArrays

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1432 · prototype

```
void FbxLayerElementMaterial::AllocateArrays()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816459"></a>

## FbxLayerElementMaterial::SetOwner

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1433 · prototype

```
void FbxLayerElementMaterial::SetOwner(FbxLayerContainer * pOwner,int pInstance=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1434](symbols-1817.md#sym-1816460)

<a id="sym-1816460"></a>

## FbxLayerElementMaterial::SetInstance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1434 · function

```
void FbxLayerElementMaterial::SetInstance(int pInstance)
```

Передаёт управление SetOwner с аргументами  mOwner, pInstance . Сам вызов записан как отдельная инструкция.

AST · строки 1434–1434

```
1434 Вызывает SetOwner( mOwner, pInstance )
```

<a id="sym-1816461"></a>

## FbxLayerElementMaterial::FbxLayerElementMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1437 · prototype

```
FbxLayerElementMaterial::FbxLayerElementMaterial()
```

Вхождение вызова · строки 1437–1437

```
1437 В теле другой функции вызывается FbxLayerElementMaterial(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816462"></a>

## FbxLayerElementMaterial::~FbxLayerElementMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1438 · prototype

```
FbxLayerElementMaterial::~FbxLayerElementMaterial()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816463"></a>

## FbxLayerElementMaterial::GetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1441 · function

```
FbxLayerElementArrayTemplate<FbxSurfaceMaterial * > & FbxLayerElementMaterial::GetDirectArray() const
```

Возвращает результат ParentClass::GetDirectArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1441–1444

```
1443 Возвращает ParentClass::GetDirectArray()
```

<a id="sym-1816464"></a>

## FbxLayerElementMaterial::GetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1446 · function

```
FbxLayerElementArrayTemplate<FbxSurfaceMaterial * > & FbxLayerElementMaterial::GetDirectArray()
```

Возвращает результат ParentClass::GetDirectArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1446–1449

```
1448 Возвращает ParentClass::GetDirectArray()
```

<a id="sym-1816465"></a>

## FbxLayerElementPolygonGroup::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1467 · prototype

```
FbxLayerElementPolygonGroup::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE(LayerElementPolygonGroup)
```

[Одноимённые определения макроса](macros.md#macro-545)

Комментарий исходника

```
Allocation method.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816466"></a>

## FbxLayerElementPolygonGroup::FbxLayerElementPolygonGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1470 · prototype

```
FbxLayerElementPolygonGroup::FbxLayerElementPolygonGroup()
```

Вхождение вызова · строки 1470–1470

```
1470 В теле другой функции вызывается FbxLayerElementPolygonGroup(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816467"></a>

## FbxLayerElementPolygonGroup::~FbxLayerElementPolygonGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1471 · prototype

```
FbxLayerElementPolygonGroup::~FbxLayerElementPolygonGroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816468"></a>

## FbxLayerElementUV::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1494 · prototype

```
FbxLayerElementUV::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE(LayerElementUV)
```

[Одноимённые определения макроса](macros.md#macro-545)

Комментарий исходника

```
Allocation method.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816469"></a>

## FbxLayerElementUV::FbxLayerElementUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1497 · prototype

```
FbxLayerElementUV::FbxLayerElementUV()
```

Вхождение вызова · строки 1497–1497

```
1497 В теле другой функции вызывается FbxLayerElementUV(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816470"></a>

## FbxLayerElementUV::~FbxLayerElementUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1498 · prototype

```
FbxLayerElementUV::~FbxLayerElementUV()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816471"></a>

## FbxLayerElementVertexColor::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1511 · prototype

```
FbxLayerElementVertexColor::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE(LayerElementVertexColor)
```

[Одноимённые определения макроса](macros.md#macro-545)

Комментарий исходника

```
Allocation method.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816472"></a>

## FbxLayerElementVertexColor::FbxLayerElementVertexColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1514 · prototype

```
FbxLayerElementVertexColor::FbxLayerElementVertexColor()
```

Вхождение вызова · строки 1514–1514

```
1514 В теле другой функции вызывается FbxLayerElementVertexColor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816473"></a>

## FbxLayerElementVertexColor::~FbxLayerElementVertexColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1515 · prototype

```
FbxLayerElementVertexColor::~FbxLayerElementVertexColor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816474"></a>

## FbxGetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1518 · prototype

```
FbxLayerElementArrayTemplate<T> & FbxGetDirectArray(FbxLayerElementUserData * pLayerElement,int pIndex,bool * pStatus=NULL)
```

[Разбор связанной реализации](symbols-1817.md#sym-1816501)

<a id="sym-1816475"></a>

## FbxGetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1519 · prototype

```
FbxLayerElementArrayTemplate<T> const & FbxGetDirectArray(FbxLayerElementUserData const * pLayerElement,int pIndex,bool * pStatus=NULL)
```

[Разбор связанной реализации](symbols-1817.md#sym-1816502)

<a id="sym-1816476"></a>

## FbxGetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1520 · prototype

```
FbxLayerElementArrayTemplate<T> & FbxGetDirectArray(FbxLayerElementUserData * pLayerElement,const char * pName,bool * pStatus=NULL)
```

[Разбор связанной реализации](symbols-1817.md#sym-1816503)

<a id="sym-1816477"></a>

## FbxGetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1521 · prototype

```
FbxLayerElementArrayTemplate<T> const & FbxGetDirectArray(FbxLayerElementUserData const * pLayerElement,const char * pName,bool * pStatus=NULL)
```

[Разбор связанной реализации](symbols-1817.md#sym-1816504)

<a id="sym-1816478"></a>

## FbxLayerElementUserData::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1531 · prototype

```
FbxLayerElementUserData::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1816479"></a>

## FbxLayerElementUserData::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1542 · prototype

```
FbxLayerElementUserData * FbxLayerElementUserData::Create(FbxLayerContainer * pOwner,const char * pName,int pId,FbxArray<FbxDataType> & pDataTypes,FbxArray<const char * > & pDataNames)
```

Комментарий исходника

```
Allocation method.
\param pOwner       The owner of this layer element.       
\param pName        The layer element name.
\param pId          The layer element ID.
\param pDataTypes   Attribute data types of this layer element, one direct array is allocated for each Attribute data type.
\param pDataNames   Attribute names of this layer element.
\return             A pointer to the layer element or \c NULL if creation fails. 
\remarks            Only "bool", "int", "float" and "double" are supported.
```

<a id="sym-1816480"></a>

## FbxLayerElementUserData::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1549 · prototype

```
FbxLayerElementUserData * FbxLayerElementUserData::Create(FbxLayerContainer * pOwner,FbxLayerElementUserData const & pOther)
```

Комментарий исходника

```
Allocation method.
\param pOwner       The owner of this layer element.        
\param pOther       Other layer element from which to copy. 
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816481"></a>

## FbxLayerElementUserData::GetDirectArrayVoid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1556 · function

```
FbxLayerElementArrayTemplate<void * > * FbxLayerElementUserData::GetDirectArrayVoid(int pIndex,bool * pStatus=NULL)
```

AST · строки 1556–1569

```
1558 Если ( pIndex >= 0 || pIndex < GetDirectArray().GetCount() )
1560   Если (pStatus)
1560     Записывает в *pStatus значение true
1561   Возвращает (FbxLayerElementArrayTemplate<void*>*)GetDirectArray().AsReference(pIndex)
1563 Иначе
1565   Если ( pStatus )
1565     Записывает в *pStatus значение false
1566   Вызывает FBX_ASSERT_NOW("Index out of bounds")
1567   Возвращает (FbxLayerElementArrayTemplate<void*>*)NULL
```

<a id="sym-1816482"></a>

## FbxLayerElementUserData::GetDirectArrayVoid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1576 · function

```
const FbxLayerElementArrayTemplate<void * > * FbxLayerElementUserData::GetDirectArrayVoid(int pIndex,bool * pStatus=NULL) const
```

AST · строки 1576–1589

```
1578 Если ( pIndex >= 0 || pIndex < GetDirectArray().GetCount() )
1580   Если (pStatus)
1580     Записывает в *pStatus значение true
1581   Возвращает (FbxLayerElementArrayTemplate<void*>*)GetDirectArray().AsReference(pIndex)
1583 Иначе
1585   Если ( pStatus )
1585     Записывает в *pStatus значение false
1586   Вызывает FBX_ASSERT_NOW("Index out of bounds")
1587   Возвращает (const FbxLayerElementArrayTemplate<void*>*)NULL
```

<a id="sym-1816483"></a>

## FbxLayerElementUserData::GetDirectArrayVoid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1597 · function

```
FbxLayerElementArrayTemplate<void * > * FbxLayerElementUserData::GetDirectArrayVoid(const char * pName,bool * pStatus=NULL)
```

AST · строки 1597–1608

```
1599 Объявляет — FbxString lName( pName );
1600 Цикл — for( int i = 0; i < mDataNames.GetCount(); ++i )
1602   Если ( *mDataNames[i] == lName )
1603     Возвращает GetDirectArrayVoid(i, pStatus)
1606 Если (pStatus)
1606   Записывает в *pStatus значение false
1607 Возвращает (FbxLayerElementArrayTemplate<void *>*)NULL
```

<a id="sym-1816484"></a>

## FbxLayerElementUserData::GetDirectArrayVoid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1615 · function

```
const FbxLayerElementArrayTemplate<void * > * FbxLayerElementUserData::GetDirectArrayVoid(const char * pName,bool * pStatus=NULL) const
```

AST · строки 1615–1626

```
1617 Объявляет — FbxString lName( pName );
1618 Цикл — for( int i = 0; i < mDataNames.GetCount(); ++i )
1620   Если ( *mDataNames[i] == lName )
1621     Возвращает GetDirectArrayVoid(i, pStatus)
1624 Если (pStatus)
1624   Записывает в *pStatus значение false
1625 Возвращает (const FbxLayerElementArrayTemplate<void*>*)NULL
```

<a id="sym-1816485"></a>

## FbxLayerElementUserData::GetDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1632 · function

```
FbxDataType FbxLayerElementUserData::GetDataType(int pIndex) const
```

AST · строки 1632–1638

```
1634 Если ( pIndex < 0 || pIndex >= mDataTypes.GetCount() )
1635   Возвращает FbxUndefinedDT
1637 Возвращает mDataTypes[pIndex]
```

<a id="sym-1816486"></a>

## FbxLayerElementUserData::GetDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1644 · function

```
FbxDataType FbxLayerElementUserData::GetDataType(const char * pName) const
```

AST · строки 1644–1655

```
1646 Объявляет — FbxString lName( pName );
1648 Цикл — for( int i = 0; i < mDataNames.GetCount(); ++i )
1650   Если ( *mDataNames[i] == lName )
1651     Возвращает mDataTypes[i]
1654 Возвращает FbxUndefinedDT
```

<a id="sym-1816487"></a>

## FbxLayerElementUserData::GetDataName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1661 · function

```
const char * FbxLayerElementUserData::GetDataName(int pIndex) const
```

AST · строки 1661–1667

```
1663 Если ( pIndex >= 0 && pIndex < mDataNames.GetCount() )
1664   Возвращает mDataNames[pIndex]->Buffer()
1666 Возвращает NULL
```

<a id="sym-1816488"></a>

## FbxLayerElementUserData::ResizeAllDirectArrays

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1672 · function

```
void FbxLayerElementUserData::ResizeAllDirectArrays(int pSize)
```

AST · строки 1672–1689

```
1674 Цикл — for( int i = 0; i < GetDirectArray().GetCount(); ++i )
1676   Выбор ветви — switch( mDataTypes[i].GetType() )
1678     Ветка eFbxBool
1678       Вызывает FbxGetDirectArray<bool>(this,i).Resize( pSize )
1678       Выходит из ближайшего цикла или switch — break;
1679     Ветка eFbxInt
1679       Вызывает FbxGetDirectArray<int>(this,i).Resize( pSize )
1679       Выходит из ближайшего цикла или switch — break;
1680     Ветка eFbxFloat
1680       Вызывает FbxGetDirectArray<float>(this,i).Resize( pSize )
1680       Выходит из ближайшего цикла или switch — break;
1681     Ветка eFbxDouble
1681       Вызывает FbxGetDirectArray<double>(this,i).Resize( pSize )
1681       Выходит из ближайшего цикла или switch — break;
1685     Ветка default
1686       Вызывает FBX_ASSERT_NOW("unknown type" )
1686       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1816489"></a>

## FbxLayerElementUserData::RemoveFromAllDirectArrays

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1694 · function

```
void FbxLayerElementUserData::RemoveFromAllDirectArrays(int pIndex)
```

AST · строки 1694–1711

```
1696 Цикл — for( int i = 0; i < GetDirectArray().GetCount(); ++i )
1698   Выбор ветви — switch( mDataTypes[i].GetType() )
1700     Ветка eFbxBool
1700       Вызывает FbxGetDirectArray<bool>(this,i).RemoveAt( pIndex )
1700       Выходит из ближайшего цикла или switch — break;
1701     Ветка eFbxInt
1701       Вызывает FbxGetDirectArray<int>(this,i).RemoveAt( pIndex )
1701       Выходит из ближайшего цикла или switch — break;
1702     Ветка eFbxFloat
1702       Вызывает FbxGetDirectArray<float>(this,i).RemoveAt( pIndex )
1702       Выходит из ближайшего цикла или switch — break;
1703     Ветка eFbxDouble
1703       Вызывает FbxGetDirectArray<double>(this,i).RemoveAt( pIndex )
1703       Выходит из ближайшего цикла или switch — break;
1707     Ветка default
1708       Вызывает FBX_ASSERT_NOW("unknown type" )
1708       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1816490"></a>

## FbxLayerElementUserData::GetArrayCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1717 · function

```
int FbxLayerElementUserData::GetArrayCount(int pIndex) const
```

AST · строки 1717–1736

```
1719 Если ( pIndex >= 0 && pIndex < GetDirectArray().GetCount() )
1721   Выбор ветви — switch( mDataTypes[pIndex].GetType() )
1723     Ветка eFbxBool
1723       Возвращает FbxGetDirectArray<bool>(this,pIndex).GetCount()
1724     Ветка eFbxInt
1724       Возвращает FbxGetDirectArray<int>(this,pIndex).GetCount()
1725     Ветка eFbxFloat
1725       Возвращает FbxGetDirectArray<float>(this,pIndex).GetCount()
1726     Ветка eFbxDouble
1726       Возвращает FbxGetDirectArray<double>(this,pIndex).GetCount()
1730     Ветка default
1731       Вызывает FBX_ASSERT_NOW("Unknown type" )
1731       Выходит из ближайшего цикла или switch — break;
1735 Возвращает -1
```

<a id="sym-1816491"></a>

## FbxLayerElementUserData::GetId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1741 · function

```
int FbxLayerElementUserData::GetId() const
```

AST · строки 1741–1741

```
1741 Возвращает mId
```

<a id="sym-1816492"></a>

## FbxLayerElementUserData::GetDirectArrayCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1747 · function

```
int FbxLayerElementUserData::GetDirectArrayCount() const
```

AST · строки 1747–1747

```
1747 Возвращает GetDirectArray().GetCount()
```

<a id="sym-1816493"></a>

## FbxLayerElementUserData::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1753 · function

```
FbxLayerElementUserData & FbxLayerElementUserData::operator =(FbxLayerElementUserData const & pOther)
```

Границы Ctags · строки 1753–1802

```
1755 Если (this == &pOther)
1756   Возвращает *this
1758 Вызывает Clear()
1760 Записывает в mId значение pOther.mId
1761 Записывает в mDataTypes значение pOther.mDataTypes
1762 Вызывает mDataNames.Resize(pOther.mDataNames.GetCount())
1763 Цикл — for(int i = 0; i < pOther.mDataNames.GetCount(); ++i)
1764   Вызывает mDataNames.SetAt(i, FbxNew< FbxString >( *pOther.mDataNames[i] ) )
1766 Вызывает Init()
1767 Цикл — for(int i = 0; i < pOther.GetDirectArrayCount(); ++i)
1769   Выбор ветви — switch (mDataTypes[i].GetType())
1771     Ветка eFbxBool
1772       Записывает в FbxGetDirectArray<bool>(this, i) значение FbxGetDirectArray<bool>(&pOther, i)
1773       Выходит из ближайшего цикла или switch — break;
1775     Ветка eFbxInt
1776       Записывает в FbxGetDirectArray<int>(this, i) значение FbxGetDirectArray<int>(&pOther, i)
1777       Выходит из ближайшего цикла или switch — break;
1779     Ветка eFbxFloat
1780       Записывает в FbxGetDirectArray<float>(this, i) значение FbxGetDirectArray<float>(&pOther, i)
1781       Выходит из ближайшего цикла или switch — break;
1783     Ветка eFbxDouble
1784       Записывает в FbxGetDirectArray<double>(this, i) значение FbxGetDirectArray<double>(&pOther, i)
1785       Выходит из ближайшего цикла или switch — break;
1787     Ветка default
1788       Вызывает FBX_ASSERT_NOW("Unknown type" )
1789       Выходит из ближайшего цикла или switch — break;
1793 Если ( ( mReferenceMode == FbxLayerElement::eIndex || mReferenceMode == FbxLayerElement::eIndexToDirect) && ( pOther.GetReferenceMode() == FbxLayerElement::eIndex || pOther.GetReferenceMode() == FbxLayerElement::eIndexToDirect))
1798   Записывает в GetIndexArray() значение pOther.GetIndexArray()
1801 Возвращает *this
```

<a id="sym-1816494"></a>

## FbxLayerElementUserData::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1807 · function

```
bool FbxLayerElementUserData::Clear()
```

AST · строки 1807–1830

```
1809 Объявляет — int i;
1810 Объявляет — const int lCount = GetDirectArray().GetCount();
1811 Объявляет — FbxLayerElementArray** directArray = NULL;
1812 Записывает в directArray значение GetDirectArray().GetLocked(directArray)
1813 Цикл — for( i = 0; directArray != NULL && i < lCount; ++i )
1815   Если ( directArray[i] )
1816     Вызывает FbxDelete(directArray[i])
1818 Объявляет — FbxLayerElementArray*** ptr = &directArray;
1819 Вызывает GetDirectArray().Release((void**)ptr)
1820 Цикл — for( i = 0; i < mDataNames.GetCount(); ++i )
1822   Вызывает FBX_SAFE_DELETE(mDataNames[i])
1824 Вызывает mDataNames.Clear()
1825 Вызывает mDataTypes.Clear()
1827 Вызывает FbxLayerElementTemplate<void*>::Clear()
1829 Возвращает true
```

<a id="sym-1816495"></a>

## FbxLayerElementUserData::MemorySize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1836 · function

```
int FbxLayerElementUserData::MemorySize() const
```

AST · строки 1836–1848

```
1838 Объявляет — int size = FbxLayerElementTemplate<void*>::MemorySize();
1839 Обновляет size операцией += с sizeof(mId)
1841 Цикл — for(int i = 0; i < mDataTypes.GetCount(); i++)
1843   Обновляет size операцией += с sizeof(mDataTypes[i])
1845 Обновляет size операцией += с (mDataNames.GetCount() * sizeof(FbxString*))
1847 Возвращает size
```

<a id="sym-1816496"></a>

## FbxLayerElementUserData::FbxLayerElementUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1864 · function

```
FbxLayerElementUserData::FbxLayerElementUserData(int pId,FbxArray<FbxDataType> & pDataTypes,FbxArray<const char * > & pDataNames)
```

AST · строки 1864–1874

```
1865 Инициализирует — : mId( pId ), mDataTypes( pDataTypes )
1869 Вызывает FBX_ASSERT( pDataTypes.GetCount() == pDataNames.GetCount() )
1870 Цикл — for( int i = 0; i < pDataNames.GetCount(); ++i )
1872   Вызывает mDataNames.Add( FbxNew< FbxString >( pDataNames[i] ) )
```

<a id="sym-1816497"></a>

## FbxLayerElementUserData::FbxLayerElementUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1879 · function

```
FbxLayerElementUserData::FbxLayerElementUserData(FbxLayerElementUserData const & pOther)
```

AST · строки 1879–1922

```
1879 Инициализирует — : mId(pOther.mId), mDataTypes(pOther.mDataTypes)
1881 Цикл — for (int lIndex = 0; lIndex < pOther.mDataNames.GetCount(); ++lIndex)
1883   Вызывает mDataNames.Add(FbxNew<FbxString>(*(pOther.mDataNames[lIndex])))
1886 Вызывает SetType(&FbxLayerElementUserDataDT)
1887 Вызывает AllocateArrays()
1889 Цикл — for(int i = 0; i < pOther.GetDirectArrayCount(); ++i)
1891   Выбор ветви — switch (mDataTypes[i].GetType())
1893     Ветка eFbxBool
1894       Записывает в FbxGetDirectArray<bool>(this, i) значение FbxGetDirectArray<bool>(&pOther, i)
1895       Выходит из ближайшего цикла или switch — break;
1897     Ветка eFbxInt
1898       Записывает в FbxGetDirectArray<int>(this, i) значение FbxGetDirectArray<int>(&pOther, i)
1899       Выходит из ближайшего цикла или switch — break;
1901     Ветка eFbxFloat
1902       Записывает в FbxGetDirectArray<float>(this, i) значение FbxGetDirectArray<float>(&pOther, i)
1903       Выходит из ближайшего цикла или switch — break;
1905     Ветка eFbxDouble
1906       Записывает в FbxGetDirectArray<double>(this, i) значение FbxGetDirectArray<double>(&pOther, i)
1907       Выходит из ближайшего цикла или switch — break;
1909     Ветка default
1910       Вызывает FBX_ASSERT_NOW("Unknown type" )
1911       Выходит из ближайшего цикла или switch — break;
1915 Если ( ( mReferenceMode == FbxLayerElement::eIndex || mReferenceMode == FbxLayerElement::eIndexToDirect) && ( pOther.GetReferenceMode() == FbxLayerElement::eIndex || pOther.GetReferenceMode() == FbxLayerElement::eIndexToDirect))
1920   Записывает в GetIndexArray() значение pOther.GetIndexArray()
```

<a id="sym-1816498"></a>

## FbxLayerElementUserData::~FbxLayerElementUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1925 · function

```
FbxLayerElementUserData::~FbxLayerElementUserData()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1925–1928

```
1927 Вызывает Clear()
```

<a id="sym-1816499"></a>

## FbxLayerElementUserData::AllocateArrays

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1931 · function

```
void FbxLayerElementUserData::AllocateArrays()
```

AST · строки 1931–1935

```
1933 Вызывает FbxLayerElementTemplate<void*>::AllocateArrays()
1934 Вызывает Init()
```

<a id="sym-1816500"></a>

## FbxLayerElementUserData::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1940 · function

```
void FbxLayerElementUserData::Init()
```

AST · строки 1940–1965

```
1942 Объявляет — int i;
1943 Вызывает GetDirectArray().Resize( mDataTypes.GetCount() )
1946 Цикл — for( i = 0; i < mDataTypes.GetCount(); ++i )
1948   Объявляет — FbxHandle** dst = NULL;
1949   Записывает в dst значение GetDirectArray().GetLocked(dst)
1950   Если (dst)
1952     Выбор ветви — switch( mDataTypes[i].GetType() )
1954       Ветка eFbxBool
1954         Записывает в dst[i] значение (FbxHandle*)FbxNew< FbxLayerElementArrayTemplate<bool> >(mDataTypes[i].GetType())
1954         Выходит из ближайшего цикла или switch — break;
1955       Ветка eFbxInt
1955         Записывает в dst[i] значение (FbxHandle*)FbxNew< FbxLayerElementArrayTemplate<int> >(mDataTypes[i].GetType())
1955         Выходит из ближайшего цикла или switch — break;
1956       Ветка eFbxFloat
1956         Записывает в dst[i] значение (FbxHandle*)FbxNew< FbxLayerElementArrayTemplate<float> >(mDataTypes[i].GetType())
1956         Выходит из ближайшего цикла или switch — break;
1957       Ветка eFbxDouble
1957         Записывает в dst[i] значение (FbxHandle*)FbxNew< FbxLayerElementArrayTemplate<double> >(mDataTypes[i].GetType())
1957         Выходит из ближайшего цикла или switch — break;
1958       Ветка default
1959         Вызывает FBX_ASSERT_NOW("Trying to assign an unknown type" )
1959         Выходит из ближайшего цикла или switch — break;
1961     Объявляет — FbxHandle*** ptr = &dst;
1962     Вызывает GetDirectArray().Release((void**)ptr)
```

<a id="sym-1816501"></a>

## FbxGetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1981 · function

```
FbxLayerElementArrayTemplate<T> & FbxGetDirectArray(FbxLayerElementUserData * pLayerElement,int pIndex,bool * pStatus)
```

Границы Ctags · строки 1981–1984

```
1983 Возвращает *(FbxLayerElementArrayTemplate<T>*)pLayerElement->GetDirectArrayVoid(pIndex,pStatus)
```

<a id="sym-1816502"></a>

## FbxGetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 1994 · function

```
FbxLayerElementArrayTemplate<T> const & FbxGetDirectArray(FbxLayerElementUserData const * pLayerElement,int pIndex,bool * pStatus)
```

Границы Ctags · строки 1994–1997

```
1996 Возвращает *(const FbxLayerElementArrayTemplate<T>*)pLayerElement->GetDirectArrayVoid(pIndex,pStatus)
```

<a id="sym-1816503"></a>

## FbxGetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2008 · function

```
FbxLayerElementArrayTemplate<T> & FbxGetDirectArray(FbxLayerElementUserData * pLayerElement,const char * pName,bool * pStatus)
```

Границы Ctags · строки 2008–2011

```
2010 Возвращает *(FbxLayerElementArrayTemplate<T>*)pLayerElement->GetDirectArrayVoid(pName,pStatus)
```

<a id="sym-1816504"></a>

## FbxGetDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2021 · function

```
FbxLayerElementArrayTemplate<T> const & FbxGetDirectArray(FbxLayerElementUserData const * pLayerElement,const char * pName,bool * pStatus)
```

Границы Ctags · строки 2021–2024

```
2023 Возвращает *(const FbxLayerElementArrayTemplate<T>*)pLayerElement->GetDirectArrayVoid(pName,pStatus)
```

<a id="sym-1816505"></a>

## FbxLayerElementSmoothing::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2036 · prototype

```
FbxLayerElementSmoothing::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1816506"></a>

## FbxLayerElementSmoothing::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2043 · prototype

```
FbxLayerElementSmoothing * FbxLayerElementSmoothing::Create(FbxLayerContainer * pOwner,const char * pName)
```

Комментарий исходника

```
Allocation method.
\param pOwner       The owner of this layer element.
\param pName        The name of this layer element.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816507"></a>

## FbxLayerElementSmoothing::SetReferenceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2049 · function

```
void FbxLayerElementSmoothing::SetReferenceMode(FbxLayerElement::EReferenceMode pMode)
```

AST · строки 2049–2056

```
2051 Если ( pMode != FbxLayerElement::eDirect )
2053   Вызывает FBX_ASSERT_NOW( "Smoothing layer elements must be direct mapped" )
2054   Завершает вызов без значения
```

<a id="sym-1816508"></a>

## FbxLayerElementSmoothing::FbxLayerElementSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2063 · function

```
FbxLayerElementSmoothing::FbxLayerElementSmoothing()
```

Выполняет присваивание mReferenceMode из FbxLayerElement::eDirect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2063–2066

```
2065 Записывает в mReferenceMode значение FbxLayerElement::eDirect
```

<a id="sym-1816509"></a>

## FbxLayerElementCrease::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2076 · prototype

```
FbxLayerElementCrease::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1816510"></a>

## FbxLayerElementCrease::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2083 · prototype

```
FbxLayerElementCrease * FbxLayerElementCrease::Create(FbxLayerContainer * pOwner,const char * pName)
```

Комментарий исходника

```
Allocation method.
\param pOwner       The owner of this layer element. 
\param pName        The name of this layer element.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816511"></a>

## FbxLayerElementCrease::SetReferenceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2089 · function

```
void FbxLayerElementCrease::SetReferenceMode(FbxLayerElement::EReferenceMode pMode)
```

AST · строки 2089–2096

```
2091 Если ( pMode != FbxLayerElement::eDirect )
2093   Вызывает FBX_ASSERT_NOW( "Crease layer elements must be direct mapped" )
2094   Завершает вызов без значения
```

<a id="sym-1816512"></a>

## FbxLayerElementCrease::FbxLayerElementCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2103 · function

```
FbxLayerElementCrease::FbxLayerElementCrease()
```

Выполняет присваивание mReferenceMode из FbxLayerElement::eDirect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2103–2106

```
2105 Записывает в mReferenceMode значение FbxLayerElement::eDirect
```

<a id="sym-1816513"></a>

## FbxLayerElementHole::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2116 · prototype

```
FbxLayerElementHole::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1816514"></a>

## FbxLayerElementHole::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2123 · prototype

```
FbxLayerElementHole * FbxLayerElementHole::Create(FbxLayerContainer * pOwner,const char * pName)
```

Комментарий исходника

```
Allocation method.
\param pOwner       The owner of this layer element. 
\param pName        The name of this layer element.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816515"></a>

## FbxLayerElementHole::SetReferenceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2129 · function

```
void FbxLayerElementHole::SetReferenceMode(FbxLayerElement::EReferenceMode pMode)
```

AST · строки 2129–2136

```
2131 Если ( pMode != FbxLayerElement::eDirect )
2133   Вызывает FBX_ASSERT_NOW( "hole layer elements must be direct mapped" )
2134   Завершает вызов без значения
```

<a id="sym-1816516"></a>

## FbxLayerElementHole::FbxLayerElementHole

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2143 · function

```
FbxLayerElementHole::FbxLayerElementHole()
```

Выполняет присваивание mReferenceMode из FbxLayerElement::eDirect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2143–2146

```
2145 Записывает в mReferenceMode значение FbxLayerElement::eDirect
```

<a id="sym-1816517"></a>

## FbxLayerElementVisibility::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2159 · prototype

```
FbxLayerElementVisibility::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE(LayerElementVisibility)
```

[Одноимённые определения макроса](macros.md#macro-545)

Комментарий исходника

```
Allocation method.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816518"></a>

## FbxLayerElementVisibility::FbxLayerElementVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2166 · prototype

```
FbxLayerElementVisibility::FbxLayerElementVisibility()
```

Вхождение вызова · строки 2166–2166

```
2166 В теле другой функции вызывается FbxLayerElementVisibility(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816519"></a>

## FbxLayerElementVisibility::~FbxLayerElementVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2167 · prototype

```
FbxLayerElementVisibility::~FbxLayerElementVisibility()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816520"></a>

## FbxLayerElementTexture::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2195 · prototype

```
FbxLayerElementTexture::FBXSDK_LAYER_ELEMENT_CREATE_DECLARE(LayerElementTexture)
```

[Одноимённые определения макроса](macros.md#macro-545)

Комментарий исходника

```
Allocation method.
\return             A pointer to the layer element or \c NULL if creation fails.
```

<a id="sym-1816521"></a>

## FbxLayerElementTexture::SetBlendMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2270 · function

```
void FbxLayerElementTexture::SetBlendMode(EBlendMode pBlendMode)
```

Выполняет присваивание mBlendMode из pBlendMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2270–2270

```
2270 Записывает в mBlendMode значение pBlendMode
```

<a id="sym-1816522"></a>

## FbxLayerElementTexture::SetAlpha

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2276 · function

```
void FbxLayerElementTexture::SetAlpha(double pAlpha)
```

AST · строки 2276–2284

```
2278 Если (pAlpha > 1.0)
2279   Записывает в mAlpha значение 1.0
2280 Иначе
2280   Если (pAlpha < 0.0)
2281     Записывает в mAlpha значение 0.0
2282   Иначе
2283     Записывает в mAlpha значение pAlpha
```

<a id="sym-1816523"></a>

## FbxLayerElementTexture::GetBlendMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2289 · function

```
EBlendMode FbxLayerElementTexture::GetBlendMode() const
```

AST · строки 2289–2289

```
2289 Возвращает mBlendMode
```

<a id="sym-1816524"></a>

## FbxLayerElementTexture::GetAlpha

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2294 · function

```
double FbxLayerElementTexture::GetAlpha() const
```

AST · строки 2294–2294

```
2294 Возвращает mAlpha
```

<a id="sym-1816525"></a>

## FbxLayerElementTexture::MemorySize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2300 · function

```
int FbxLayerElementTexture::MemorySize() const
```

AST · строки 2300–2306

```
2302 Объявляет — int size = FbxLayerElementTemplate<FbxTexture*>::MemorySize();
2303 Обновляет size операцией += с sizeof(mBlendMode)
2304 Обновляет size операцией += с sizeof(mAlpha)
2305 Возвращает size
```

<a id="sym-1816526"></a>

## FbxLayerElementTexture::FbxLayerElementTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2313 · function

```
FbxLayerElementTexture::FbxLayerElementTexture()
```

AST · строки 2313–2317

```
2313 Инициализирует — : mBlendMode(eTranslucent)
2315 Записывает в mReferenceMode значение eIndexToDirect
2316 Записывает в mAlpha значение 1.0
```

<a id="sym-1816527"></a>

## FbxLayer::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2383 · prototype

```
FbxLayer::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1816528"></a>

## FbxLayer::GetNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2394 · prototype

```
FbxLayerElementNormal * FbxLayer::GetNormals()
```

Комментарий исходника

```
Returns this layer's Normals description .
\return      A pointer to the Normals layer element, or \c NULL if no Normals layer element is defined in this layer.
\remarks     FbxNurbs or FbxPatch geometry should not have Normals defined.
```

<a id="sym-1816529"></a>

## FbxLayer::GetNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2400 · prototype

```
const FbxLayerElementNormal * FbxLayer::GetNormals() const
```

Комментарий исходника

```
Returns this layer's Normals description .
\return      A pointer to the Normals layer element, or \c NULL if no Normals layer element is defined in this layer.
\remarks     FbxNurbs or FbxPatch geometry should not have Normals defined.
```

<a id="sym-1816530"></a>

## FbxLayer::GetTangents

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2406 · prototype

```
FbxLayerElementTangent * FbxLayer::GetTangents()
```

Комментарий исходника

```
Returns this layer's Tangents description.
\return      A pointer to the Tangents layer element, or \c NULL if no Tangents layer element is defined in this layer.
\remarks     FbxNurbs or FbxPatch geometry should not have Tangents defined.
```

<a id="sym-1816531"></a>

## FbxLayer::GetTangents

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2412 · prototype

```
const FbxLayerElementTangent * FbxLayer::GetTangents() const
```

Комментарий исходника

```
Returns this layer's Tangents description.
\return      A pointer to the Tangents layer element, or \c NULL if no Tangents layer element is defined in this layer.
\remarks     FbxNurbs or FbxPatch geometry should not have Tangents defined.
```

<a id="sym-1816532"></a>

## FbxLayer::GetBinormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2418 · prototype

```
FbxLayerElementBinormal * FbxLayer::GetBinormals()
```

Комментарий исходника

```
Returns this layer's Binormals description.
\return      A pointer to the Binormals layer element, or \c NULL if no Binormals layer element is defined in this layer.
\remarks     FbxNurbs or FbxPatch geometry should not have Binormals defined.
```

<a id="sym-1816533"></a>

## FbxLayer::GetBinormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2424 · prototype

```
const FbxLayerElementBinormal * FbxLayer::GetBinormals() const
```

Комментарий исходника

```
Returns this layer's Binormals description.
\return      A pointer to the Binormals layer element, or \c NULL if no Binormals layer element is defined in this layer.
\remarks     FbxNurbs or FbxPatch geometry should not have Binormals defined.
```

<a id="sym-1816534"></a>

## FbxLayer::GetMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2429 · prototype

```
FbxLayerElementMaterial * FbxLayer::GetMaterials()
```

Комментарий исходника

```
Returns this layer's Materials description.
\return     A pointer to the Materials layer element, or \c NULL if no Materials layer element is defined in this layer.
```

<a id="sym-1816535"></a>

## FbxLayer::GetMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2434 · prototype

```
const FbxLayerElementMaterial * FbxLayer::GetMaterials() const
```

Комментарий исходника

```
Returns this layer's Materials description.
\return     A pointer to the Materials layer element, or \c NULL if no Materials layer element is defined in this layer.
```

<a id="sym-1816536"></a>

## FbxLayer::GetPolygonGroups

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2439 · prototype

```
FbxLayerElementPolygonGroup * FbxLayer::GetPolygonGroups()
```

Комментарий исходника

```
Returns this layer's Polygon Groups description.
\return     A pointer to the Polygon Groups layer element, or \c NULL if no Polygon Groups layer element is defined in this layer.
```

<a id="sym-1816537"></a>

## FbxLayer::GetPolygonGroups

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2444 · prototype

```
const FbxLayerElementPolygonGroup * FbxLayer::GetPolygonGroups() const
```

Комментарий исходника

```
Returns this layer's Polygon Groups description.
\return     A pointer to the Polygon Groups layer element, or \c NULL if no Polygon Groups layer element is defined in this layer.
```

<a id="sym-1816538"></a>

## FbxLayer::GetUVs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2452 · prototype

```
FbxLayerElementUV * FbxLayer::GetUVs(FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse)
```

Комментарий исходника

```
Returns this layer's UV description.
\param pTypeIdentifier          Layer element type identifier, should be a texture type identifier.  
\return                         A pointer to the UVs layer element, or \c NULL if no UV is defined in this layer.
\remarks                        FbxNurbs or FbxPatch geometry should not have UVs defined. 
                                The NURBS/Patch parameterization is used as UV parameters to map a texture.
```

<a id="sym-1816539"></a>

## FbxLayer::GetUVs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2460 · prototype

```
const FbxLayerElementUV * FbxLayer::GetUVs(FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse) const
```

Комментарий исходника

```
Returns this layer's UV description.
\param pTypeIdentifier          Layer element type identifier, should be a texture type identifier.  
\return                         A pointer to the UVs layer element, or \c NULL if no UV is defined in this layer.
\remarks                        FbxNurbs or FbxPatch geometry should not have UVs defined. 
                                The NURBS/Patch parameterization is used as UV parameters to map a texture.
```

<a id="sym-1816540"></a>

## FbxLayer::GetUVSetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2465 · prototype

```
int FbxLayer::GetUVSetCount() const
```

Комментарий исходника

```
Returns the number of different UV sets in this layer.
```

<a id="sym-1816541"></a>

## FbxLayer::GetUVSetChannels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2469 · prototype

```
FbxArray<FbxLayerElement::EType> FbxLayer::GetUVSetChannels() const
```

Комментарий исходника

```
Returns an array that describes which UV sets are in this layer.
```

<a id="sym-1816542"></a>

## FbxLayer::GetUVSets

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2473 · prototype

```
FbxArray<const FbxLayerElementUV * > FbxLayer::GetUVSets() const
```

Комментарий исходника

```
Returns an array of UV sets in this layer.
```

<a id="sym-1816543"></a>

## FbxLayer::GetVertexColors

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2479 · prototype

```
FbxLayerElementVertexColor * FbxLayer::GetVertexColors()
```

Комментарий исходника

```
Returns this layer's Vertex Colors description.
\return      A pointer to the Vertex Colors layer element, or \c NULL if no Vertex Color layer element is defined in this layer.
\remarks     FbxNurbs or FbxPatch geometry should not have Vertex Colors defined, since no vertex exists.
```

<a id="sym-1816544"></a>

## FbxLayer::GetVertexColors

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2485 · prototype

```
const FbxLayerElementVertexColor * FbxLayer::GetVertexColors() const
```

Комментарий исходника

```
Returns this layer's Vertex Colors description.
\return      A pointer to the Vertex Colors layer element, or \c NULL if no Vertex Color layer element is defined in this layer.
\remarks     FbxNurbs or FbxPatch geometry should not have Vertex Colors defined, since no vertex exists.
```

<a id="sym-1816545"></a>

## FbxLayer::GetSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2491 · prototype

```
FbxLayerElementSmoothing * FbxLayer::GetSmoothing()
```

Комментарий исходника

```
Returns this layer's Smoothing description.
\return      A pointer to the Smoothing layer element, or \c NULL if no Smoothing layer element is defined in this layer.
\remarks     FbxNurbs or FbxPatch geometry should not have Smoothing defined.
```

<a id="sym-1816546"></a>

## FbxLayer::GetSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2497 · prototype

```
const FbxLayerElementSmoothing * FbxLayer::GetSmoothing() const
```

Комментарий исходника

```
Returns this layer's Smoothing description.
\return      A pointer to the Smoothing layer element, or \c NULL if no Smoothing layer element is defined in this layer.
\remarks     FbxNurbs or FbxPatch geometry should not have Smoothing defined.
```

<a id="sym-1816547"></a>

## FbxLayer::GetVertexCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2503 · prototype

```
FbxLayerElementCrease * FbxLayer::GetVertexCrease()
```

Комментарий исходника

```
Returns this layer's vertex crease description.
\return      A pointer to the Crease layer element, or \c NULL if no Crease layer element is defined in this layer.
\remarks     Crease info should only be defined when the geometry is FbxSubDiv.
```

<a id="sym-1816548"></a>

## FbxLayer::GetVertexCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2509 · prototype

```
const FbxLayerElementCrease * FbxLayer::GetVertexCrease() const
```

Комментарий исходника

```
Returns this layer's vertex crease description.
\return      A pointer to the Crease layer element, or \c NULL if no Crease layer element is defined in this layer.
\remarks     Crease info should only be defined when the geometry is FbxSubDiv.
```

<a id="sym-1816549"></a>

## FbxLayer::GetEdgeCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2515 · prototype

```
FbxLayerElementCrease * FbxLayer::GetEdgeCrease()
```

Комментарий исходника

```
Returns this layer's edge crease description.
\return      A pointer to the Crease layer element, or \c NULL if no Crease layer element is defined in this layer.
\remarks     Crease info should only be defined when the geometry is FbxSubDiv.
```

<a id="sym-1816550"></a>

## FbxLayer::GetEdgeCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2521 · prototype

```
const FbxLayerElementCrease * FbxLayer::GetEdgeCrease() const
```

Комментарий исходника

```
Returns this layer's edge crease description.
\return      A pointer to the Crease layer element, or \c NULL if no Crease layer element is defined in this layer.
\remarks     Crease info should only be defined when the geometry is FbxSubDiv.
```

<a id="sym-1816551"></a>

## FbxLayer::GetHole

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2527 · prototype

```
FbxLayerElementHole * FbxLayer::GetHole()
```

Комментарий исходника

```
Returns this layer's Hole description.
\return      A pointer to the Hole layer element, or \c NULL if no Hole layer element is defined in this layer.
\remarks     Hole info should only be defined when the geometry is FbxMesh.
```

<a id="sym-1816552"></a>

## FbxLayer::GetHole

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2533 · prototype

```
const FbxLayerElementHole * FbxLayer::GetHole() const
```

Комментарий исходника

```
Returns this layer's Hole description.
\return      A pointer to the Hole layer element, or \c NULL if no Hole layer element is defined in this layer.
\remarks     Hole info should only be defined when the geometry is FbxMesh.
```

<a id="sym-1816553"></a>

## FbxLayer::GetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2538 · prototype

```
FbxLayerElementUserData * FbxLayer::GetUserData()
```

Комментарий исходника

```
Returns this layer's User Data.
\return     A pointer to the User Data layer element, or \c NULL if no User Data layer element is defined in this layer.
```

<a id="sym-1816554"></a>

## FbxLayer::GetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2543 · prototype

```
const FbxLayerElementUserData * FbxLayer::GetUserData() const
```

Комментарий исходника

```
Returns this layer's User Data.
\return     A pointer to the User Data layer element, or \c NULL if no User Data layer element is defined in this layer.
```

<a id="sym-1816555"></a>

## FbxLayer::GetVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2548 · prototype

```
FbxLayerElementVisibility * FbxLayer::GetVisibility()
```

Комментарий исходника

```
Returns this layer's visibility.
\return     A pointer to the visibility layer element, or \c NULL if no visibility layer element is defined in this layer.
```

<a id="sym-1816556"></a>

## FbxLayer::GetVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2553 · prototype

```
const FbxLayerElementVisibility * FbxLayer::GetVisibility() const
```

Комментарий исходника

```
Returns this layer's visibility.
\return     A pointer to the visibility layer element, or \c NULL if no visibility layer element is defined in this layer.
```

<a id="sym-1816557"></a>

## FbxLayer::GetTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2559 · prototype

```
FbxLayerElementTexture * FbxLayer::GetTextures(FbxLayerElement::EType pType)
```

Комментарий исходника

```
Returns this layer's Textures description.
\param pType            Layer element type, should be a texture type identifier.
\return                 A pointer to the Textures layer element, or \c NULL if no Textures layer element is defined in this layer.
```

<a id="sym-1816558"></a>

## FbxLayer::GetTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2565 · prototype

```
const FbxLayerElementTexture * FbxLayer::GetTextures(FbxLayerElement::EType pType) const
```

Комментарий исходника

```
Returns this layer's Textures description.
\param pType            Layer element type, should be a texture type identifier.
\return                 A pointer to the Textures layer element, or \c NULL if no Textures layer element is defined in this layer.
```

<a id="sym-1816559"></a>

## FbxLayer::SetTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2571 · prototype

```
void FbxLayer::SetTextures(FbxLayerElement::EType pType,FbxLayerElementTexture * pTextures)
```

Комментарий исходника

```
Sets this layer's Textures description.
\param pType            Texture type identifier.
\param pTextures        A pointer to the Textures layer element, or \c NULL to remove the Textures definition.
```

<a id="sym-1816560"></a>

## FbxLayer::GetLayerElementOfType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2591 · prototype

```
FbxLayerElement * FbxLayer::GetLayerElementOfType(FbxLayerElement::EType pType,bool pIsUV=false)
```

Комментарий исходника

```
Returns the specified type of layer element description for this layer.
\param pType            The required Layer element type. 
                            - Calling with eNormal is the equivalent of calling GetNormals().
                            - Calling with eBiNormal is the equivalent of calling GetBinormals().
                            - Calling with eTangent is the equivalent of calling GetTangents().
                            - Calling with eMaterial is the equivalent of calling GetMaterials().
                            - Calling with ePolygonGroup is the equivalent of calling GetPolygonGroups().
                            - Calling with eUV is the equivalent of calling GetUVs().
                            - Calling with eVertexColor is the equivalent of calling GetVertexColors().
                            - Calling with eSmoothing is the equivalent of calling GetSmoothing().
                            - Calling with eVertexCrease is the equivalent of calling GetVertexCrease().
                            - Calling with eEdgeCrease is the equivalent of calling GetEdgeCrease().
                            - Calling with eUserData is the equivalent of calling GetUserData().
                            - Calling with eVisibility is the equivalent of calling GetVisibility().
                            - Calling with texture type is the equivalent of calling GetTextures(FbxLayerElement::EType pType).
\param pIsUV            If \c true, requests the UV layer element that corresponds with the specified texture type.
\return                 A pointer to the requested layer element, or \e NULL if the layer element is not defined in this layer.
```

<a id="sym-1816561"></a>

## FbxLayer::GetLayerElementOfType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2611 · prototype

```
const FbxLayerElement * FbxLayer::GetLayerElementOfType(FbxLayerElement::EType pType,bool pIsUV=false) const
```

Комментарий исходника

```
Returns the specified type of layer element description for this layer.
\param pType            The required Layer element type. 
                            - Calling with eNormal is the equivalent of calling GetNormals().
                            - Calling with eBiNormal is the equivalent of calling GetBinormals().
                            - Calling with eTangent is the equivalent of calling GetTangents().
                            - Calling with eMaterial is the equivalent of calling GetMaterials().
                            - Calling with ePolygonGroup is the equivalent of calling GetPolygonGroups().
                            - Calling with eUV is the equivalent of calling GetUVs().
                            - Calling with eVertexColor is the equivalent of calling GetVertexColors().
                            - Calling with eSmoothing is the equivalent of calling GetSmoothing().
                            - Calling with eVertexCrease is the equivalent of calling GetVertexCrease().
                            - Calling with eEdgeCrease is the equivalent of calling GetEdgeCrease().
                            - Calling with eUserData is the equivalent of calling GetUserData().
                            - Calling with eVisibility is the equivalent of calling GetVisibility().
                            - Calling with texture type is the equivalent of calling GetTextures(FbxLayerElement::EType pType).
\param pIsUV            If \c true, requests the UV layer element that corresponds with the specified texture type.
\return                 A pointer to the requested layer element, or \e NULL if the layer element is not defined in this layer.
```

<a id="sym-1816562"></a>

## FbxLayer::SetNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2617 · prototype

```
void FbxLayer::SetNormals(FbxLayerElementNormal * pNormals)
```

Комментарий исходника

```
Sets this layer's Normals description.
\param pNormals         A pointer to the Normals layer element, or \c NULL to remove the Normals definition.
\remarks                FbxNurbs or FbxPatch geometry should not have Normals defined.
```

<a id="sym-1816563"></a>

## FbxLayer::SetBinormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2623 · prototype

```
void FbxLayer::SetBinormals(FbxLayerElementBinormal * pBinormals)
```

Комментарий исходника

```
Sets this layer's Binormals description.
\param pBinormals       A pointer to the Binormals layer element, or \c NULL to remove the Binormals definition.
\remarks                FbxNurbs or FbxPatch geometry should not have Binormals defined.
```

<a id="sym-1816564"></a>

## FbxLayer::SetTangents

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2629 · prototype

```
void FbxLayer::SetTangents(FbxLayerElementTangent * pTangents)
```

Комментарий исходника

```
Sets this layer's Tangents description.
\param pTangents        A pointer to the Tangents layer element, or \c NULL to remove the Tangents definition.
\remarks                FbxNurbs or FbxPatch geometry should not have Tangents defined.
```

<a id="sym-1816565"></a>

## FbxLayer::SetMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2634 · prototype

```
void FbxLayer::SetMaterials(FbxLayerElementMaterial * pMaterials)
```

Комментарий исходника

```
Sets this layer's Materials description.
\param pMaterials       A pointer to the Materials layer element, or \c NULL to remove the Material definition.
```

<a id="sym-1816566"></a>

## FbxLayer::SetPolygonGroups

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2639 · prototype

```
void FbxLayer::SetPolygonGroups(FbxLayerElementPolygonGroup * pPolygonGroups)
```

Комментарий исходника

```
Sets this layer's Polygon Groups description.
\param pPolygonGroups     A pointer to the Polygon Groups layer element, or \c NULL to remove the Polygon Group definition.
```

<a id="sym-1816567"></a>

## FbxLayer::SetUVs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2647 · prototype

```
void FbxLayer::SetUVs(FbxLayerElementUV * pUVs,FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse)
```

Комментарий исходника

```
Sets this layer's UVs description.
\param pUVs             A pointer to the UVs layer element, or \c NULL to remove the UV definition.
\param pTypeIdentifier  Layer element type, should be texture type.
\remarks                FbxNurbs or FbxPatch geometry should not have UVs defined.
                        The NURBS/Patch parameterization is used as UV parameters to map a texture.
```

<a id="sym-1816568"></a>

## FbxLayer::SetVertexColors

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2653 · prototype

```
void FbxLayer::SetVertexColors(FbxLayerElementVertexColor * pVertexColors)
```

Комментарий исходника

```
Sets this layer's Vertex Colors description.
\param pVertexColors     A pointer to the Vertex Colors layer element, or \c NULL to remove the Vertex Color definition.
\remarks                 FbxNurbs or FbxPatch geometry should not have Vertex Colors defined, since no vertex exists.
```

<a id="sym-1816569"></a>

## FbxLayer::SetSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2659 · prototype

```
void FbxLayer::SetSmoothing(FbxLayerElementSmoothing * pSmoothing)
```

Комментарий исходника

```
Sets this layer's Smoothing description.
\param pSmoothing       A pointer to the Smoothing layer element, or \c NULL to remove the Smoothing definition.
\remarks                FbxNurbs or FbxPatch geometry should not have Smoothing defined.
```

<a id="sym-1816570"></a>

## FbxLayer::SetVertexCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2665 · prototype

```
void FbxLayer::SetVertexCrease(FbxLayerElementCrease * pCrease)
```

Комментарий исходника

```
Sets this layer's Vertex Crease description.
\param pCrease          A pointer to the Vertex Crease layer element, or \c NULL to remove the Crease definition.
\remarks                Crease should only be defined when the geometry is FbxSubDiv.
```

<a id="sym-1816571"></a>

## FbxLayer::SetEdgeCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2671 · prototype

```
void FbxLayer::SetEdgeCrease(FbxLayerElementCrease * pCrease)
```

Комментарий исходника

```
Sets this layer's Edge Crease description.
\param pCrease          A pointer to the Edge Crease layer element, or \c NULL to remove the Crease definition.
\remarks                Crease should only be defined when the geometry is FbxSubDiv.
```

<a id="sym-1816572"></a>

## FbxLayer::SetHole

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2677 · prototype

```
void FbxLayer::SetHole(FbxLayerElementHole * pHole)
```

Комментарий исходника

```
Sets this layer's Hole description.
\param pHole          A pointer to the Hole layer element, or \c NULL to remove the Hole definition.
\remarks                Hole should only be defined when the geometry is FbxMesh.
```

<a id="sym-1816573"></a>

## FbxLayer::SetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2682 · prototype

```
void FbxLayer::SetUserData(FbxLayerElementUserData * pUserData)
```

Комментарий исходника

```
Sets this layer's User Data.
\param pUserData        A pointer to the User Data layer element, or \c NULL to remove the User Data.
```

<a id="sym-1816574"></a>

## FbxLayer::SetVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2687 · prototype

```
void FbxLayer::SetVisibility(FbxLayerElementVisibility * pVisibility)
```

Комментарий исходника

```
Sets  this layer's the visibility.
\param pVisibility      A pointer to the visibility layer element, or \c NULL to remove the visibility.
```

<a id="sym-1816575"></a>

## FbxLayer::SetLayerElementOfType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2707 · prototype

```
void FbxLayer::SetLayerElementOfType(FbxLayerElement * pLayerElement,FbxLayerElement::EType pType,bool pIsUV=false)
```

Комментарий исходника

```
Sets the specified type of layer element description for this layer.
\param pLayerElement    A pointer to the layer element, or \c NULL to remove the layer element.
\param pType            The required Layer element type. 
                            - Calling with eNormal is the equivalent of calling GetNormals().
                            - Calling with eBiNormal is the equivalent of calling GetBinormals().
                            - Calling with eTangent is the equivalent of calling GetTangents().
                            - Calling with eMaterial is the equivalent of calling GetMaterials().
                            - Calling with ePolygonGroup is the equivalent of calling GetPolygonGroups().
                            - Calling with eUV is the equivalent of calling GetUVs().
                            - Calling with eVertexColor is the equivalent of calling GetVertexColors().
                            - Calling with eSmoothing is the equivalent of calling GetSmoothing().
                            - Calling with eVertexCrease is the equivalent of calling GetVertexCrease().
                            - Calling with eEdgeCrease is the equivalent of calling GetEdgeCrease().
                            - Calling with eUserData is the equivalent of calling GetUserData().
                            - Calling with eVisibility is the equivalent of calling GetVisibility().
                            - Calling with texture type is the equivalent of calling GetTextures(FbxLayerElement::EType pType).
\param pIsUV            If \c true, requests the UV layer element that corresponds with the specified texture type.
```

<a id="sym-1816576"></a>

## FbxLayer::CreateLayerElementOfType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2715 · prototype

```
FbxLayerElement * FbxLayer::CreateLayerElementOfType(FbxLayerElement::EType pType,bool pIsUV=false)
```

Комментарий исходника

```
Creates the specified type of layer element description for this layer.
\param pType            The required Layer element type. 
\param pIsUV            When \c true, requests the UV LayerElement that corresponds with the specified Layer Element type (only applies to
                        TEXTURE type layer elements).
\return                 A pointer to the newly created layer element, or \e NULL if the layer element has not been created for this layer.
```

<a id="sym-1816577"></a>

## FbxLayer::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2720 · prototype

```
void FbxLayer::Clone(FbxLayer const & pSrcLayer)
```

Комментарий исходника

```
Clone function.
\param pSrcLayer        The source layer to be cloned.
```

<a id="sym-1816578"></a>

## FbxLayer::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2728 · prototype

```
FbxLayer & FbxLayer::operator =(FbxLayer const & pSrcLayer)
```

Комментарий исходника

```
! Assignment operator.
```

<a id="sym-1816579"></a>

## FbxLayer::FbxLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2732 · prototype

```
FbxLayer::FbxLayer(FbxLayerContainer & pOwner)
```

Вхождение вызова · строки 2732–2732

```
2732 В теле другой функции вызывается FbxLayer(FbxLayerContainer& pOwner). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816580"></a>

## FbxLayer::~FbxLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2733 · prototype

```
FbxLayer::~FbxLayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816581"></a>

## FbxLayer::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2735 · prototype

```
void FbxLayer::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816582"></a>

## FbxLayer::ContentWriteTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2751 · prototype

```
bool FbxLayer::ContentWriteTo(FbxStream & pStream) const
```

Комментарий исходника

```
@{
```

<a id="sym-1816583"></a>

## FbxLayer::ContentReadFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2752 · prototype

```
bool FbxLayer::ContentReadFrom(const FbxStream & pStream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816584"></a>

## FbxLayer::MemoryUsage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayer.h, строка 2754 · prototype

```
int FbxLayer::MemoryUsage() const
```

Комментарий исходника

```
@}
```

<a id="sym-1816585"></a>

## FbxLayerContainer::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 31 · prototype

```
FbxLayerContainer::FBXSDK_OBJECT_DECLARE(FbxLayerContainer,FbxNodeAttribute)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816586"></a>

## FbxLayerContainer::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 36 · prototype

```
FbxNodeAttribute::EType FbxLayerContainer::GetAttributeType() const
```

Комментарий исходника

```
Returns the type of node attribute.
```

<a id="sym-1816587"></a>

## FbxLayerContainer::CreateLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 46 · prototype

```
int FbxLayerContainer::CreateLayer()
```

Комментарий исходника

```
Creates a new layer on top of existing layers.
\return     Index of created layer or -1 if an error occurs.
```

<a id="sym-1816588"></a>

## FbxLayerContainer::ClearLayers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 49 · prototype

```
void FbxLayerContainer::ClearLayers()
```

Комментарий исходника

```
! Deletes all layers.
```

<a id="sym-1816589"></a>

## FbxLayerContainer::GetLayerCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 54 · prototype

```
int FbxLayerContainer::GetLayerCount() const
```

Комментарий исходника

```
Returns the number of layers.
\return     The number of layers.
```

<a id="sym-1816590"></a>

## FbxLayerContainer::GetLayerCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 61 · prototype

```
int FbxLayerContainer::GetLayerCount(FbxLayerElement::EType pType,bool pUVCount=false) const
```

Комментарий исходника

```
Returns the number of layers that contain the specified layer element type.
\param pType     The specified Layer Element type.
\param pUVCount  When \c true, requests the UV layer element corresponding to the specified texture type.
\return          The number of layers containing the specified layer element type.
```

<a id="sym-1816591"></a>

## FbxLayerContainer::GetLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 67 · prototype

```
FbxLayer * FbxLayerContainer::GetLayer(int pIndex)
```

Комментарий исходника

```
Returns the layer at the specified index.
\param pIndex     Layer index.
\return           Pointer to the layer, or \c NULL if pIndex is out of range.
```

<a id="sym-1816592"></a>

## FbxLayerContainer::GetLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 73 · prototype

```
const FbxLayer * FbxLayerContainer::GetLayer(int pIndex) const
```

Комментарий исходника

```
Returns the layer at the specified index.
\param pIndex     Layer index.
\return           Pointer to the layer, or \c NULL if pIndex is out of range.
```

<a id="sym-1816593"></a>

## FbxLayerContainer::GetLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 83 · prototype

```
FbxLayer * FbxLayerContainer::GetLayer(int pIndex,FbxLayerElement::EType pType,bool pIsUV=false)
```

Комментарий исходника

```
Returns the n'th layer as specified by pIndex that contains the specified layer element type. 
If the pType is FbxLayerElement::eUV, this method will return the n'th layer as specified by pIndex that contains the diffuse UV.
For example, GetLayer(int pIndex, FbxLayerElement::eUV) is same as GetLayer(int pIndex, FbxLayerElement::eTextureDiffuse, true).
\param pIndex     Layer index.
\param pType      The specified layer element type.
\param pIsUV      When \c true, requests the UV layer element that corresponds with the specified texture type.
\return           Pointer to the layer, or \c NULL if pIndex is out of range.
```

<a id="sym-1816594"></a>

## FbxLayerContainer::GetLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 93 · prototype

```
const FbxLayer * FbxLayerContainer::GetLayer(int pIndex,FbxLayerElement::EType pType,bool pIsUV=false) const
```

Комментарий исходника

```
Returns the n'th layer as specified by pIndex that contains the specified layer element type.
If the pType is FbxLayerElement::eUV, this method will return the n'th layer as specified by pIndex that contains the diffuse UV.
For example, GetLayer(int pIndex, FbxLayerElement::eUV) is same as GetLayer(int pIndex, FbxLayerElement::eTextureDiffuse, true).
\param pIndex     Layer index.
\param pType      The specified layer element type.
\param pIsUV      When \c true, requests the UV layer element that corresponds with the specified texture type.
\return           Pointer to the layer, or \c NULL if pIndex is out of range.
```

<a id="sym-1816595"></a>

## FbxLayerContainer::GetLayerIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 103 · prototype

```
int FbxLayerContainer::GetLayerIndex(int pIndex,FbxLayerElement::EType pType,bool pIsUV=false) const
```

Комментарий исходника

```
Returns the global index of the n'th layer as specified by pIndex that contains the specified layer element type.
\param pIndex     Layer index of the specified type.
\param pType      The specified layer element type.
\param pIsUV      When \c true, requests the UV layer element that corresponds with the specified texture type.
\return           Global index of the n'th layer as specified by pIndex that contains the specified layer element type, or -1 if the layer is not found.
\remarks          The returned index is the position of the layer in the global array of layers.
                  You can use the returned index to call GetLayer(int pIndex).
```

<a id="sym-1816596"></a>

## FbxLayerContainer::GetLayerTypedIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 111 · prototype

```
int FbxLayerContainer::GetLayerTypedIndex(int pGlobalIndex,FbxLayerElement::EType pType,bool pIsUV=false) const
```

Комментарий исходника

```
Converts the layer's global index to a type-specific index.
\param pGlobalIndex     The index of the layer in the global array of layers.
\param pType            The type upon which the type-specific index will be returned.
\param pIsUV            When \c true, requests the UV layer element that corresponds with the specified texture type.
\return                 Layer index of the specified layer element type, or -1 if the layer element type is not found on the layer.
```

<a id="sym-1816597"></a>

## FbxLayerContainer::ConvertDirectToIndexToDirect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 119 · prototype

```
bool FbxLayerContainer::ConvertDirectToIndexToDirect(int pLayer)
```

Комментарий исходника

```
Converts the reference mode from eDirect to eIndexToDirect.
\param pLayer     The Layer to convert.
\return           \c True if conversion is successful, or \c false otherwise.
\remarks          For the time being, this method only applies to the LayerLementType eMaterial
```

<a id="sym-1816598"></a>

## FbxLayerContainer::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 125 · prototype

```
FbxObject & FbxLayerContainer::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816599"></a>

## FbxLayerContainer::GTC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 127 · prototype

```
int FbxLayerContainer::GTC(FbxUInt i,int j)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816600"></a>

## FbxLayerContainer::GT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 128 · prototype

```
void * FbxLayerContainer::GT(int i,FbxUInt l,int j)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816601"></a>

## FbxLayerContainer::AT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 129 · prototype

```
int FbxLayerContainer::AT(void * t,FbxUInt l,int j)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816602"></a>

## FbxLayerContainer::GTI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 130 · prototype

```
int FbxLayerContainer::GTI(const char * n,FbxUInt l,int j)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816603"></a>

## FbxLayerContainer::GMC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 131 · prototype

```
int FbxLayerContainer::GMC(FbxUInt i,void * n=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816604"></a>

## FbxLayerContainer::GM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 132 · prototype

```
void * FbxLayerContainer::GM(int i,FbxUInt l,void * n=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816605"></a>

## FbxLayerContainer::AM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 133 · prototype

```
int FbxLayerContainer::AM(void * m,FbxUInt l,void * n=NULL,bool b=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816606"></a>

## FbxLayerContainer::GMI

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 134 · prototype

```
int FbxLayerContainer::GMI(const char * n,FbxUInt l,void * d=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816607"></a>

## FbxLayerContainer::AddToLayerElementsList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 136 · prototype

```
int FbxLayerContainer::AddToLayerElementsList(FbxLayerElement * pLEl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816608"></a>

## FbxLayerContainer::RemoveFromLayerElementsList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 137 · prototype

```
void FbxLayerContainer::RemoveFromLayerElementsList(FbxLayerElement * pLEl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816609"></a>

## FbxLayerContainer::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 140 · prototype

```
void FbxLayerContainer::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816610"></a>

## FbxLayerContainer::CopyLayers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 142 · prototype

```
void FbxLayerContainer::CopyLayers(const FbxLayerContainer * pLayerContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816611"></a>

## FbxLayerContainer::SetDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 144 · prototype

```
void FbxLayerContainer::SetDocument(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816612"></a>

## FbxLayerContainer::ConnectNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlayercontainer.h, строка 145 · prototype

```
bool FbxLayerContainer::ConnectNotify(FbxConnectEvent const & pEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816613"></a>

## FbxLight::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlight.h, строка 29 · prototype

```
FbxLight::FBXSDK_OBJECT_DECLARE(FbxLight,FbxNodeAttribute)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816614"></a>

## FbxLight::SetShadowTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlight.h, строка 80 · prototype

```
void FbxLight::SetShadowTexture(FbxTexture * pTexture)
```

Комментарий исходника

```
Set the shadow texture for the light.
\param pTexture     The texture cast by the light shadow.
```

<a id="sym-1816615"></a>

## FbxLight::GetShadowTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlight.h, строка 85 · prototype

```
FbxTexture * FbxLight::GetShadowTexture() const
```

Комментарий исходника

```
Get the light state.
\return     Pointer to the texture cast by the light shadow, or \c NULL if the shadow texture has not been set.
```

<a id="sym-1816616"></a>

## FbxLight::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlight.h, строка 259 · prototype

```
FbxNodeAttribute::EType FbxLight::GetAttributeType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816617"></a>

## FbxLight::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlight.h, строка 262 · prototype

```
void FbxLight::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816618"></a>

## FbxLight::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlight.h, строка 263 · prototype

```
FbxStringList FbxLight::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816619"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlight.h, строка 267 · function

```
EFbxType FbxTypeOf(const FbxLight::EType &)
```

AST · строки 267–267

```
267 Возвращает eFbxEnum
```

<a id="sym-1816620"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlight.h, строка 268 · function

```
EFbxType FbxTypeOf(const FbxLight::EDecayType &)
```

AST · строки 268–268

```
268 Возвращает eFbxEnum
```

<a id="sym-1816621"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlight.h, строка 269 · function

```
EFbxType FbxTypeOf(const FbxLight::EAreaLightShape &)
```

AST · строки 269–269

```
269 Возвращает eFbxEnum
```

<a id="sym-1816622"></a>

## FbxLimitsUtilities::FbxLimitsUtilities

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 63 · prototype

```
FbxLimitsUtilities::FbxLimitsUtilities(FbxNode * pNode)
```

Вхождение вызова · строки 63–63

```
63 В теле другой функции вызывается FbxLimitsUtilities(FbxNode* pNode). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816623"></a>

## FbxLimitsUtilities::SetAuto

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 69 · prototype

```
void FbxLimitsUtilities::SetAuto(EType pType,bool pAuto)
```

Комментарий исходника

```
@{
```

<a id="sym-1816624"></a>

## FbxLimitsUtilities::GetAuto

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 70 · prototype

```
bool FbxLimitsUtilities::GetAuto(EType pType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816625"></a>

## FbxLimitsUtilities::SetEnable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 72 · prototype

```
void FbxLimitsUtilities::SetEnable(EType pType,bool pEnable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816626"></a>

## FbxLimitsUtilities::GetEnable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 73 · prototype

```
bool FbxLimitsUtilities::GetEnable(EType pType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816627"></a>

## FbxLimitsUtilities::SetDefault

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 75 · prototype

```
void FbxLimitsUtilities::SetDefault(EType pType,FbxVector4 pDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816628"></a>

## FbxLimitsUtilities::GetDefault

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 76 · prototype

```
FbxVector4 FbxLimitsUtilities::GetDefault(EType pType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816629"></a>

## FbxLimitsUtilities::SetMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 78 · prototype

```
void FbxLimitsUtilities::SetMin(EType pType,FbxVector4 pMin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816630"></a>

## FbxLimitsUtilities::GetMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 79 · prototype

```
FbxVector4 FbxLimitsUtilities::GetMin(EType pType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816631"></a>

## FbxLimitsUtilities::SetMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 81 · prototype

```
void FbxLimitsUtilities::SetMax(EType pType,FbxVector4 pMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816632"></a>

## FbxLimitsUtilities::GetMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 82 · prototype

```
FbxVector4 FbxLimitsUtilities::GetMax(EType pType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816633"></a>

## FbxLimitsUtilities::SetRotationType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 84 · prototype

```
void FbxLimitsUtilities::SetRotationType(ERotationType pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816634"></a>

## FbxLimitsUtilities::GetRotationType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 85 · prototype

```
ERotationType FbxLimitsUtilities::GetRotationType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816635"></a>

## FbxLimitsUtilities::GetRotationClampType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 87 · prototype

```
ERotationClampType FbxLimitsUtilities::GetRotationClampType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816636"></a>

## FbxLimitsUtilities::SetRotationAxis

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 89 · prototype

```
void FbxLimitsUtilities::SetRotationAxis(FbxVector4 pRotationAxis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816637"></a>

## FbxLimitsUtilities::GetRotationAxis

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 90 · prototype

```
FbxVector4 FbxLimitsUtilities::GetRotationAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816638"></a>

## FbxLimitsUtilities::SetAxisLength

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 92 · prototype

```
void FbxLimitsUtilities::SetAxisLength(double pLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816639"></a>

## FbxLimitsUtilities::GetAxisLength

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 93 · prototype

```
double FbxLimitsUtilities::GetAxisLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816640"></a>

## FbxLimitsUtilities::UpdateAutomatic

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 95 · prototype

```
void FbxLimitsUtilities::UpdateAutomatic(FbxNode * pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816641"></a>

## FbxLimitsUtilities::GetEndPointTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 96 · prototype

```
FbxVector4 FbxLimitsUtilities::GetEndPointTranslation(FbxNode * pNode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816642"></a>

## FbxLimitsUtilities::GetEndSite

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlimitsutilities.h, строка 97 · prototype

```
FbxVector4 FbxLimitsUtilities::GetEndSite(FbxNode * pNode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816643"></a>

## FbxLine::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 36 · prototype

```
FbxLine::FBXSDK_OBJECT_DECLARE(FbxLine,FbxGeometry)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816644"></a>

## FbxLine::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 42 · prototype

```
FbxNodeAttribute::EType FbxLine::GetAttributeType() const
```

Комментарий исходника

```
Return the type of node attribute.
\return Return the type of this node attribute which is \e EType::eLine.
```

<a id="sym-1816645"></a>

## FbxLine::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 47 · prototype

```
void FbxLine::Reset()
```

Комментарий исходника

```
Reset the line to default values.
Frees and set to \c NULL all layers and clear the control point array, the index array and end points array.
```

<a id="sym-1816646"></a>

## FbxLine::SetIndexArraySize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 52 · prototype

```
void FbxLine::SetIndexArraySize(int pCount)
```

Комментарий исходника

```
Sets the size of index array(mPointArray).
\param pCount Specify the size of mPointArray.
```

<a id="sym-1816647"></a>

## FbxLine::GetIndexArraySize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 57 · prototype

```
int FbxLine::GetIndexArraySize() const
```

Комментарий исходника

```
Return the size of index array(mPointArray).
\return The number of points defined for this line.
```

<a id="sym-1816648"></a>

## FbxLine::GetIndexArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 62 · function

```
FbxArray<int> * FbxLine::GetIndexArray()
```

Применяет унарный оператор & к mPointArray и возвращает результат.

AST · строки 62–62

```
62 Возвращает &mPointArray
```

<a id="sym-1816649"></a>

## FbxLine::SetPointIndexAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 70 · prototype

```
bool FbxLine::SetPointIndexAt(int pValue,int pIndex,bool pAsEndPoint=false)
```

Комментарий исходника

```
Sets index array(mPointArray) at a specified index.
\param pValue     An index to a control point. Its range is from 0 to count of control point.
\param pIndex     The specified index to mPointArray. Its range is from 0 to size of mPointArray.
\param pAsEndPoint Mark current point as end point or not. If pAsEndPoint is true, pIndex will be automatically added to mEndPointArray.
\return True on success, false on failure if pIndex is out of range.
```

<a id="sym-1816650"></a>

## FbxLine::GetPointIndexAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 76 · prototype

```
int FbxLine::GetPointIndexAt(int pIndex) const
```

Комментарий исходника

```
Gets the point index(i.e: an index to a control point) at the specified index.
\param pIndex         The specified index to the point index array(mPointArray). Its range is from 0 to size of mPointArray.
\return               Return the index to the table of the control points. If pIndex is out of range, it will return -1.
```

<a id="sym-1816651"></a>

## FbxLine::AddPointIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 83 · prototype

```
bool FbxLine::AddPointIndex(int pValue,bool pAsEndPoint=false)
```

Комментарий исходника

```
Adds a point to the index array (mPointArray).
\param pValue The index to a control point. Its range is from 0 to count of control point.
\param pAsEndPoint Mark current point as end point or not. If pAsEndPoint is true, current point index will be automatically added to mEndPointArray.
\return True on success, false on failure if pValue is out of range.
```

<a id="sym-1816652"></a>

## FbxLine::GetEndPointArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 88 · function

```
FbxArray<int> * FbxLine::GetEndPointArray()
```

Применяет унарный оператор & к mEndPointArray и возвращает результат.

AST · строки 88–88

```
88 Возвращает &mEndPointArray
```

<a id="sym-1816653"></a>

## FbxLine::AddEndPoint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 108 · prototype

```
bool FbxLine::AddEndPoint(int pPointIndex)
```

Комментарий исходника

```
Adds a point index to the end point array (mEndPointArray).
  To mark it as end point, its index to mPointArray will be added to mEndPointArray.
\param pPointIndex The specified index to the point index array(mPointArray). Its range is from 0 to size of mPointArray.
\return True on success, false on failure if pPointIndex is out of range.
\remarks The point index in mEndPointArray should be incremental, otherwise, it will return false.
To add pPointIndex, mEndPointArray will be automatically appended and resized. You never have to set count or resize for mEndPointArray.
Below is the code sample:
\code
int lIndexCount = lLine->GetIndexArraySize();
for(int i = 0; i < lIndexCount; i++)
{
    if(i%2 == 1)
    {
        lLine->AddEndPoint(i);
    }
}
\endcode
```

<a id="sym-1816654"></a>

## FbxLine::GetEndPointAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 125 · prototype

```
int FbxLine::GetEndPointAt(int pEndPointIndex) const
```

Комментарий исходника

```
Gets the point index(an index to the point index array) at the specified index.
\param pEndPointIndex The specified index to the end points array(mEndPointArray). Its range is from 0 to size of mEndPointArray.
\return Return the index to the point index array(mPointArray). If pEndPointIndex is out of range, it will return -1.
\remarks Below is the code sample:
\code
int lEndPointsCount = lLine->GetEndPointCount();
for (int j = 0; j < lEndPointsCount; j++)
{
    //Get the index to the index array. 
    int lEndIndex = lLine->GetEndPointAt(j);
    // to get the control point index of the end point
    int lControlPointIndex = lLine->GetPointIndexAt(lEndIndex);
}
\endcode
```

<a id="sym-1816655"></a>

## FbxLine::GetEndPointCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 130 · prototype

```
int FbxLine::GetEndPointCount() const
```

Комментарий исходника

```
Query the number of end points. 
\return Return the size of end point array(mEndPointArray).
```

<a id="sym-1816656"></a>

## FbxLine::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 141 · prototype

```
FbxObject & FbxLine::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816657"></a>

## FbxLine::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 144 · prototype

```
void FbxLine::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816658"></a>

## FbxLine::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 145 · prototype

```
void FbxLine::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816659"></a>

## FbxLine::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxline.h, строка 146 · prototype

```
void FbxLine::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816660"></a>

## FbxLODGroup::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 87 · prototype

```
FbxLODGroup::FBXSDK_OBJECT_DECLARE(FbxLODGroup,FbxNodeAttribute)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816661"></a>

## FbxLODGroup::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 91 · prototype

```
FbxNodeAttribute::EType FbxLODGroup::GetAttributeType() const
```

Комментарий исходника

```
! Return the type of node attribute which is EType::eLODGroup.
```

<a id="sym-1816662"></a>

## FbxLODGroup::GetNumThresholds

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 185 · prototype

```
int FbxLODGroup::GetNumThresholds() const
```

Комментарий исходника

```
Get the number of elements in the threshold list.
In correct situations, the size of this list is one less than the LOD node
children objects count.
\return The current size of the threshold list.
```

<a id="sym-1816663"></a>

## FbxLODGroup::AddThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 197 · prototype

```
bool FbxLODGroup::AddThreshold(const FbxDistance & pThreshValue)
```

Комментарий исходника

```
Add a new threshold. 
\param pThreshValue Threshold value (distance).
\return true if successful and false otherwise.
\remarks The thresholds list can only expand. Removing items is not
         possible unless a new FbxLODGroup is created to replace this one.
\remarks This method does not check the received value and blindly adds it
         to the list. Identical values can exist in different positions in
         the list.
\remarks This method will fail if ThresholdsUsedAsPercentage=true.
```

<a id="sym-1816664"></a>

## FbxLODGroup::AddThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 209 · prototype

```
bool FbxLODGroup::AddThreshold(FbxDouble pThreshValue)
```

Комментарий исходника

```
Add a new threshold. 
\param pThreshValue Threshold value (percentage).
\return true if successful and false otherwise.
\remarks The thresholds list can only expand. Removing items is not
         possible unless a new FbxLODGroup is created to replace this one.
\remarks This method does not check the received value and blindly adds it
         to the list. Identical values can exist in different positions in
         the list.
\remarks This method will fail if ThresholdsUsedAsPercentage=false.
```

<a id="sym-1816665"></a>

## FbxLODGroup::SetThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 217 · prototype

```
bool FbxLODGroup::SetThreshold(int pEl,const FbxDistance & pThreshValue)
```

Комментарий исходника

```
Replace the value of the specified threshold.
\param pEl Element index in the thresholds list.
\param pThreshValue New threshold value (distance).
\return true if successful and false otherwise.
\remarks This method will fail if ThresholdsUsedAsPercentage=true.
```

<a id="sym-1816666"></a>

## FbxLODGroup::SetThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 225 · prototype

```
bool FbxLODGroup::SetThreshold(int pEl,FbxDouble pThreshValue)
```

Комментарий исходника

```
Replace the value of the specified threshold.
\param pEl Element index in the thresholds list.
\param pThreshValue New threshold value (percentage).
\return true if successful and false otherwise.
\remarks This method will fail if ThresholdsUsedAsPercentage=false.
```

<a id="sym-1816667"></a>

## FbxLODGroup::GetThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 236 · prototype

```
bool FbxLODGroup::GetThreshold(int pEl,FbxDistance & pThreshValue) const
```

Комментарий исходника

```
Get the value of the specified threshold.
\param pEl Element index in the thresholds list.
\param pThreshValue The current threshold value.
\return true if successful and false otherwise.  
\remarks pThreshValue is left unchanged if a bad index is provided, 
         else the value stored in the list is returned in pThreshValue
         but may be irrelevant if ThresholdsUsedAsPercentage=true. In
         this case, the return of this function will also be \c false.
```

<a id="sym-1816668"></a>

## FbxLODGroup::GetThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 247 · prototype

```
bool FbxLODGroup::GetThreshold(int pEl,FbxDouble & pThreshValue) const
```

Комментарий исходника

```
Get the value of the specified threshold.
\param pEl Element index in the thresholds list.
\param pThreshValue The current threshold value.
\return true if successful and false otherwise.
\remarks pThreshValue is left unchanged if a bad index is provided, 
         else the value stored in the list is returned in pThreshValue
         but may be irrelevant if ThresholdsUsedAsPercentage=false. In
         this case, the return of this function will also be \c false.
```

<a id="sym-1816669"></a>

## FbxLODGroup::GetNumDisplayLevels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 254 · prototype

```
int FbxLODGroup::GetNumDisplayLevels() const
```

Комментарий исходника

```
Get the number of elements in the displayLevel list.
In correct situations, the size of this list equals the LOD node
children objects count.
\return The current size of the displayLevel list.
```

<a id="sym-1816670"></a>

## FbxLODGroup::AddDisplayLevel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 274 · prototype

```
bool FbxLODGroup::AddDisplayLevel(FbxLODGroup::EDisplayLevel pValue)
```

Комментарий исходника

```
Add a new displayLevel value to the current list.

The value overrides the display of any level and can force it to hide 
or show the object at that level. For example, if the distance between
the group and the camera is smaller than the first threshold, then the 
object at level 0 is visible. If the display level for the object at 
level 2 is changed to eShow, ie. if the attribute displayLevel[2] is 
set to eShow, then the object at level 2 will show regardless of
the current active level. 

\param pValue Display level value
\return true if successful and false if any error occurred.
\remarks Removing items is not possible unless a new FbxLODGroup is 
         created to replace this one.
\remarks This method does not check the received value and blindly adds it
         to the list. Identical values can exist in different positions in
         the list.
```

<a id="sym-1816671"></a>

## FbxLODGroup::SetDisplayLevel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 281 · prototype

```
bool FbxLODGroup::SetDisplayLevel(int pEl,FbxLODGroup::EDisplayLevel pValue)
```

Комментарий исходника

```
Set the display level value for the specified child object.
\param pEl The index of the object.
\param pValue New display level value.
\return true if successful and false otherwise.
```

<a id="sym-1816672"></a>

## FbxLODGroup::GetDisplayLevel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 289 · prototype

```
bool FbxLODGroup::GetDisplayLevel(int pEl,FbxLODGroup::EDisplayLevel & pValue) const
```

Комментарий исходника

```
Get the display level value for the specified child object.
\param pEl The index of the object.
\param pValue the current display level value.
\return true if successful and false otherwise.
\remarks In case of failure, the pValue is left unchanged.
```

<a id="sym-1816673"></a>

## FbxLODGroup::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 295 · prototype

```
FbxObject & FbxLODGroup::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816674"></a>

## FbxLODGroup::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 298 · prototype

```
void FbxLODGroup::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816675"></a>

## FbxLODGroup::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 299 · prototype

```
void FbxLODGroup::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816676"></a>

## FbxLODGroup::RetrieveThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 305 · prototype

```
bool FbxLODGroup::RetrieveThreshold(int pEl,FbxDistance & pThreshValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816677"></a>

## FbxLODGroup::StoreThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 306 · prototype

```
bool FbxLODGroup::StoreThreshold(int pEl,const FbxDistance & pThreshValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816678"></a>

## FbxLODGroup::DisplayLevel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 311 · prototype

```
bool FbxLODGroup::DisplayLevel(int pEl,FbxLODGroup::EDisplayLevel pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816679"></a>

## FbxLODGroup::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 314 · prototype

```
FbxStringList FbxLODGroup::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816680"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxlodgroup.h, строка 318 · function

```
EFbxType FbxTypeOf(const FbxLODGroup::EDisplayLevel &)
```

AST · строки 318–318

```
318 Возвращает eFbxEnum
```

<a id="sym-1816681"></a>

## FbxMarker::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 28 · prototype

```
FbxMarker::FBXSDK_OBJECT_DECLARE(FbxMarker,FbxNodeAttribute)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816682"></a>

## FbxMarker::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 32 · prototype

```
FbxNodeAttribute::EType FbxMarker::GetAttributeType() const
```

Комментарий исходника

```
! Return the type of node attribute which is EType::eMarker.
```

<a id="sym-1816683"></a>

## FbxMarker::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 35 · prototype

```
void FbxMarker::Reset()
```

Комментарий исходника

```
! Reset the marker to default values.
```

<a id="sym-1816684"></a>

## FbxMarker::SetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 54 · prototype

```
void FbxMarker::SetType(EType pType)
```

Комментарий исходника

```
Set marker type.
\param pType The type of marker.
```

<a id="sym-1816685"></a>

## FbxMarker::GetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 59 · prototype

```
EType FbxMarker::GetType() const
```

Комментарий исходника

```
Get marker type.
\return The type of the marker.
```

<a id="sym-1816686"></a>

## FbxMarker::GetDefaultOcclusion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 103 · prototype

```
double FbxMarker::GetDefaultOcclusion() const
```

Комментарий исходника

```
Get default occlusion.
\return 0.0 if optical marker animation is valid by default, 1.0 if it is occluded by default.
\remarks This function only works if marker type is set to FbxMarker::eOptical.
```

<a id="sym-1816687"></a>

## FbxMarker::SetDefaultOcclusion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 109 · prototype

```
void FbxMarker::SetDefaultOcclusion(double pOcclusion)
```

Комментарий исходника

```
Set default occlusion.
\param pOcclusion 0.0 if optical marker animation is valid by default, 1.0 if it is occluded by default.
\remarks This function only works if marker type is set to FbxMarker::eOptical.
```

<a id="sym-1816688"></a>

## FbxMarker::GetDefaultIKReachTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 115 · prototype

```
double FbxMarker::GetDefaultIKReachTranslation() const
```

Комментарий исходника

```
Get default IK reach translation.
\return A value between 0.0 and 100.0, 100.0 means complete IK reach.
\remarks This function only works if marker type is set to FbxMarker::eEffectorIK.
```

<a id="sym-1816689"></a>

## FbxMarker::SetDefaultIKReachTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 121 · prototype

```
void FbxMarker::SetDefaultIKReachTranslation(double pIKReachTranslation)
```

Комментарий исходника

```
Set default IK reach translation.
\param pIKReachTranslation A value between 0.0 and 100.0, 100.0 means complete IK reach.
\remarks This function only works if marker type is set to FbxMarker::eEffectorIK.
```

<a id="sym-1816690"></a>

## FbxMarker::GetDefaultIKReachRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 127 · prototype

```
double FbxMarker::GetDefaultIKReachRotation() const
```

Комментарий исходника

```
Get default IK reach rotation.
\return A value between 0.0 and 100.0, 100.0 means complete IK reach.
\remarks This function only works if marker type is set to FbxMarker::eEffectorIK.
```

<a id="sym-1816691"></a>

## FbxMarker::SetDefaultIKReachRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 133 · prototype

```
void FbxMarker::SetDefaultIKReachRotation(double pIKReachRotation)
```

Комментарий исходника

```
Set default IK reach rotation.
\param pIKReachRotation A value between 0.0 and 100.0, 100.0 means complete IK reach.
\remarks This function only works if marker type is set to FbxMarker::eEffectorIK.
```

<a id="sym-1816692"></a>

## FbxMarker::GetDefaultIKPull

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 139 · prototype

```
double FbxMarker::GetDefaultIKPull() const
```

Комментарий исходника

```
Get default IK pull.
\return A value between 0.0 and 100.0, 100.0 means complete IK pull.
\remarks This function only works if marker type is set to FbxMarker::eIK_EFFECTOR.
```

<a id="sym-1816693"></a>

## FbxMarker::SetDefaultIKPull

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 145 · prototype

```
void FbxMarker::SetDefaultIKPull(double pIKPull)
```

Комментарий исходника

```
Set default IK pull.
\param pIKPull A value between 0.0 and 100.0, 100.0 means complete IK pull.
\remarks This function only works if marker type is set to FbxMarker::eIK_EFFECTOR.
```

<a id="sym-1816694"></a>

## FbxMarker::GetDefaultIKPullHips

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 151 · prototype

```
double FbxMarker::GetDefaultIKPullHips() const
```

Комментарий исходника

```
Get default IK pull hips.
\return A value between 0.0 and 100.0, 100.0 means complete IK pull.
\remarks This function only works if marker type is set to FbxMarker::eIK_EFFECTOR.
```

<a id="sym-1816695"></a>

## FbxMarker::SetDefaultIKPullHips

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 157 · prototype

```
void FbxMarker::SetDefaultIKPullHips(double pIKPullHips)
```

Комментарий исходника

```
Set default IK pull hips.
\param pIKPullHips A value between 0.0 and 100.0, 100.0 means complete IK pull.
\remarks This function only works if marker type is set to FbxMarker::eIK_EFFECTOR.
```

<a id="sym-1816696"></a>

## FbxMarker::GetDefaultColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 171 · prototype

```
FbxColor & FbxMarker::GetDefaultColor(FbxColor & pColor) const
```

Комментарий исходника

```
Get default color.
\param pColor Filled with appropriate data
\return Input parameter filled with appropriate data.
\remarks Marker color can not be animated anymore.
```

<a id="sym-1816697"></a>

## FbxMarker::SetDefaultColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 177 · prototype

```
void FbxMarker::SetDefaultColor(FbxColor & pColor)
```

Комментарий исходника

```
Set default color.
\param pColor The marker color to be set.
\remarks Marker color can not be animated anymore.
```

<a id="sym-1816698"></a>

## FbxMarker::GetOcclusion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 238 · prototype

```
FbxProperty FbxMarker::GetOcclusion() const
```

Комментарий исходника

```
This method grants access to the occlusion property.
\remarks If the marker is not of type Optical or the property
is invalid, return NULL
```

<a id="sym-1816699"></a>

## FbxMarker::GetIKReachTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 244 · prototype

```
FbxProperty FbxMarker::GetIKReachTranslation() const
```

Комментарий исходника

```
This method grants access to the IKReachTranslation property.
\remarks If the marker is not of type IK Effector or the property
is invalid, return NULL
```

<a id="sym-1816700"></a>

## FbxMarker::GetIKReachRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 250 · prototype

```
FbxProperty FbxMarker::GetIKReachRotation() const
```

Комментарий исходника

```
This method grants access to the IKReachRotation property.
\remarks If the marker is not of type IK Effector or the property
is invalid, return NULL
```

<a id="sym-1816701"></a>

## FbxMarker::GetIKPull

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 256 · prototype

```
FbxProperty FbxMarker::GetIKPull() const
```

Комментарий исходника

```
This method grants access to the IKPull property.
\remarks If the marker is not of type IK Effector or the property
is invalid, return NULL
```

<a id="sym-1816702"></a>

## FbxMarker::GetIKPullHips

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 262 · prototype

```
FbxProperty FbxMarker::GetIKPullHips() const
```

Комментарий исходника

```
This method grants access to the IKPullHips property.
\remarks If the marker is not of type IK Effector or the property
is invalid, return NULL
```

<a id="sym-1816703"></a>

## FbxMarker::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 268 · prototype

```
FbxObject & FbxMarker::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816704"></a>

## FbxMarker::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 271 · prototype

```
void FbxMarker::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816705"></a>

## FbxMarker::GetTypeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 272 · prototype

```
const char * FbxMarker::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816706"></a>

## FbxMarker::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 273 · prototype

```
FbxStringList FbxMarker::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816707"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmarker.h, строка 279 · function

```
EFbxType FbxTypeOf(const FbxMarker::ELook &)
```

AST · строки 279–279

```
279 Возвращает eFbxEnum
```

<a id="sym-1816708"></a>

## FbxMesh::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 34 · prototype

```
FbxMesh::FBXSDK_OBJECT_DECLARE(FbxMesh,FbxGeometry)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816709"></a>

## FbxMesh::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 39 · prototype

```
FbxNodeAttribute::EType FbxMesh::GetAttributeType() const
```

Комментарий исходника

```
Return the type of node attribute.
\return Return the type of this node attribute which is \e EType::eMesh.
```

<a id="sym-1816710"></a>

## FbxMesh::BeginPolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 52 · prototype

```
void FbxMesh::BeginPolygon(int pMaterial=-1,int pTexture=-1,int pGroup=-1,bool pLegacy=true)
```

Комментарий исходника

```
Begins the process of adding a polygon to the mesh. 
Add vertexes to the polygon using AddPolygon. When the polygon is complete call EndPolygon to complete the creation of the polygon.
\param pMaterial Index of material to assign to this polygon if material mapping type is \e eByPolygon. Otherwise it must be \c -1.
\param pTexture Index of texture to assign to this polygon if texture mapping type is \e eByPolygon. Otherwise it must be \c -1.
\param pGroup Group index assigned to polygon.
\param pLegacy When set to \c true, automatically create a LayerElement of type Texture; This was the default behavior of earlier
versions of the FBX SDK. Since version 2010, the textures are connected to the material object.
\remark This function must be called before AddPolygon().
\remark If used, the pTexture index will reference textures assigned to the DIFFUSE channel (FbxLayerElement::eTextureDiffuse).
```

<a id="sym-1816711"></a>

## FbxMesh::BeginPolygonExt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 60 · prototype

```
void FbxMesh::BeginPolygonExt(int pMaterial,int * pTextures)
```

Комментарий исходника

```
Begin writing a polygon.
Add vertexes to the polygon using AddPolygon. When the polygon is complete call EndPolygon to complete the creation of the polygon.
\param pMaterial Index of material to assign to this polygon if material mapping type is \e eByPolygon. Otherwise it must be \c -1.
\param pTextures Array of index of texture (by texture type) to assign to this polygon if texture mapping type is \e eByPolygon.
Otherwise it must be an array of \c -1. This array is expected to be of size: FbxLayerElement::sTypeTextureCount. If one texture
type is not used, the corresponding entry must be left at \c -1.
```

<a id="sym-1816712"></a>

## FbxMesh::AddPolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 66 · prototype

```
void FbxMesh::AddPolygon(int pIndex,int pTextureUVIndex=-1)
```

Комментарий исходника

```
Add a polygon vertex to the current polygon.
\param pIndex Index in the table of the control points. 
\param pTextureUVIndex Index of texture UV coordinates to assign to this polygon if texture UV mapping type is \e eByPolygonVertex. Otherwise it must be \c -1.
\remark After adding all the polygons of the mesh, call function "BuildMeshEdgeArray" to generate edge data for the mesh.
```

<a id="sym-1816713"></a>

## FbxMesh::EndPolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 69 · prototype

```
void FbxMesh::EndPolygon()
```

Комментарий исходника

```
! End writing a polygon, it should be called after adding one polygon.
```

<a id="sym-1816714"></a>

## FbxMesh::GetPolygonCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 73 · function

```
int FbxMesh::GetPolygonCount() const
```

Возвращает результат mPolygons.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает mPolygons.GetCount()
```

<a id="sym-1816715"></a>

## FbxMesh::GetPolygonSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 78 · function

```
int FbxMesh::GetPolygonSize(int pPolygonIndex) const
```

AST · строки 78–81

```
80 Возвращает ( pPolygonIndex >= 0 && pPolygonIndex < mPolygons.GetCount() ) ? mPolygons[pPolygonIndex].mSize : -1
```

<a id="sym-1816716"></a>

## FbxMesh::GetPolygonGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 88 · prototype

```
int FbxMesh::GetPolygonGroup(int pPolygonIndex) const
```

Комментарий исходника

```
Get the current group ID of the specified polygon.
A polygon group can be useful to identify a number of polygons that share the same properties. The FBX SDK does not use this information internally
but guarantee its persistence in the FBX files and in memory.
\param pPolygonIndex Index of the polygon.
\return Group index assigned to the polygon. If the polygon index is out of bounds, return -1.
```

<a id="sym-1816717"></a>

## FbxMesh::SetPolygonGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 95 · function

```
void FbxMesh::SetPolygonGroup(int pPolygonIndex,int pGroup) const
```

AST · строки 95–98

```
97 Если ( pPolygonIndex >= 0 && pPolygonIndex<mPolygons.GetCount() )
97   Записывает в mPolygons[pPolygonIndex].mGroup значение pGroup
```

<a id="sym-1816718"></a>

## FbxMesh::GetPolygonVertex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 104 · function

```
int FbxMesh::GetPolygonVertex(int pPolygonIndex,int pPositionInPolygon) const
```

AST · строки 104–108

```
106 Возвращает ( pPolygonIndex >= 0 && pPolygonIndex < mPolygons.GetCount() && pPositionInPolygon >= 0 && pPositionInPolygon < mPolygons[pPolygonIndex].mSize ) ? mPolygonVertices[mPolygons[pPolygonIndex].mIndex + pPositionInPolygon] : -1
```

<a id="sym-1816719"></a>

## FbxMesh::GetPolygonVertexNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 116 · prototype

```
bool FbxMesh::GetPolygonVertexNormal(int pPolyIndex,int pVertexIndex,FbxVector4 & pNormal) const
```

Комментарий исходника

```
Get the normal associated with the specified polygon vertex.
\param pPolyIndex Index of the polygon.
\param pVertexIndex Index of the vertex in the polygon.
\param pNormal The returned normal.
\return \c True on success, \c false on failure.
\remark \c pNormal remain unchanged if the requested vertex does not exists.
```

<a id="sym-1816720"></a>

## FbxMesh::GetPolygonVertexNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 121 · prototype

```
bool FbxMesh::GetPolygonVertexNormals(FbxArray<FbxVector4> & pNormals) const
```

Комментарий исходника

```
Get the normals associated with the mesh for every polygon vertex.
\param pNormals The returned normals.
\return \c True on success, \c false on failure.
```

<a id="sym-1816721"></a>

## FbxMesh::GetPolygonVertexUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 134 · prototype

```
bool FbxMesh::GetPolygonVertexUV(int pPolyIndex,int pVertexIndex,const char * pUVSetName,FbxVector2 & pUV,bool & pUnmapped) const
```

Комментарий исходника

```
Get the UV associated with the specified polygon vertex.
\param pPolyIndex Index of the polygon.
\param pVertexIndex Index of the vertex in the polygon.
\param pUVSetName The name of the UV set that contains the UV.
\param pUV The returned UV.
\param pUnmapped State flag that indicates if the polygon vertex does not have an associated UV.
\return \c True on success, \c false on failure.
\remark \c pUV remain unchanged if the requested vertex does not exists.
\remark This function return \c true if the specified polygon vertex does not have an associated UV. In this case,
        pUnampped is set to \c true and the content of \c pUV is undefined.
```

<a id="sym-1816722"></a>

## FbxMesh::GetPolygonVertexUVs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 147 · prototype

```
bool FbxMesh::GetPolygonVertexUVs(const char * pUVSetName,FbxArray<FbxVector2> & pUVs,FbxArray<int> * pUnmappedUVId=NULL) const
```

Комментарий исходника

```
Get the UVs associated with the mesh for every polygon vertex.
\param pUVSetName The name of the UV set that contains the UVs.
\param pUVs The returned UVs.
\param pUnmappedUVId If specified, this array will be filled with the indices of the UVs that are not associated to a polygon vertex and thus, 
       have an undefined value. If the array as a size of 0, then all the polygon vertices have an associated UV coordinate and the \c pUVs
       array can be used as is. Otherwise, the calling application may be required to process the invalid UV coordinates to avoid inconsistent
       results. It is strongly suggested to use the FbxLayerElementUV's Direct and Indexed arrays directly (specially if the calling application
       supports indirection of the UVs).
\remark unmapped UV coordinates are set to (0,0)
\return \c True on success, \c false on failure.
```

<a id="sym-1816723"></a>

## FbxMesh::GetPolygonVertices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 153 · prototype

```
int * FbxMesh::GetPolygonVertices() const
```

Комментарий исходника

```
Get the array of polygon vertices (i.e: indices to the control points).
This array is a concatenation of the list of polygon vertices of all the polygons. Example: a mesh made of 2 triangles with vertices [1,2,3]
and vertices [2,3,4] results in [1,2,3,2,3,4]. The first polygon starts at position 0 and the second at position 3.
\return The array of polygon vertices.
```

<a id="sym-1816724"></a>

## FbxMesh::GetPolygonVertexCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 159 · function

```
int FbxMesh::GetPolygonVertexCount() const
```

Возвращает результат mPolygonVertices.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает mPolygonVertices.Size()
```

<a id="sym-1816725"></a>

## FbxMesh::GetPolygonVertexIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 178 · prototype

```
int FbxMesh::GetPolygonVertexIndex(int pPolygonIndex) const
```

Комментарий исходника

```
Gets the start index into the array returned by GetPolygonVertices() for the given polygon. 
This method can be used for a faster access to the polygon vertices indices. If, for example, we want to
access the indices for polygon 3, the following code would do the trick
\code
int lStartIndex = mesh.GetPolygonVertexIndex(3);
if( lStartIndex == -1 ) return;
int* lVertices = mesh.GetPolygonVertices()[lStartIndex];
int lCount = mesh.GetPolygonSize(3);
for( int i = 0; i < lCount; ++i )
{
    int vertexID = lVertices[i];
    ...
}
\endcode
\param pPolygonIndex The polygon of interest.
\return The index into the GetPolygonVertices() array.
\remark If the polygon index is out of bounds, return -1.
```

<a id="sym-1816726"></a>

## FbxMesh::RemovePolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 185 · prototype

```
int FbxMesh::RemovePolygon(int pPolygonIndex)
```

Комментарий исходника

```
Remove the specified polygon from the mesh. 
This method will automatically update the layers accordingly.
\param pPolygonIndex Index of the polygon.
\return Polygon index.
\remark If the polygon index is out of bounds, return -1.
```

<a id="sym-1816727"></a>

## FbxMesh::RemoveDuplicatedEdges

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 192 · prototype

```
int FbxMesh::RemoveDuplicatedEdges(FbxArray<int> & pEdgeIndexList)
```

Комментарий исходника

```
Remove the duplicated edges from the mesh. 
This method will remove duplicated edges. It will not change any vertex and not change the mesh topology.
\param pEdgeIndexList Index list of edges.
\return the count of removed edges.
\remark the edge index list must be ordered. The last one is the max. If the edge index is out of bounds, return -1.
```

<a id="sym-1816728"></a>

## FbxMesh::InitTextureUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 206 · prototype

```
void FbxMesh::InitTextureUV(int pCount,FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse)
```

Комментарий исходника

```
Init texture UV coordinates.
\param pCount Number of texture UV elements.
\param pTypeIdentifier Specifies which texture channel this UV refers to.
\remark \c pCount must equal the number of control points of the Mesh if
the UV mapping mode is \e FbxLayerElement::eByControlPoint.
```

<a id="sym-1816729"></a>

## FbxMesh::AddTextureUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 214 · prototype

```
void FbxMesh::AddTextureUV(FbxVector2 pUV,FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse)
```

Комментарий исходника

```
Add texture UV coordinates.
Appends a new element at the end of the array of texture UV coordinates.
\param pUV Texture UV coordinates, ranging between \c 0 and \c 1.
\param pTypeIdentifier Specifies which texture channel this UV refers to.
\remark The final number of texture UV elements must equal the number of control
points if the UV mapping mode is \e FbxLayerElement::eByControlPoint.
```

<a id="sym-1816730"></a>

## FbxMesh::GetTextureUVCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 218 · prototype

```
int FbxMesh::GetTextureUVCount(FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse)
```

Комментарий исходника

```
Get the number of texture UV coordinates.
\param pTypeIdentifier The texture channel the UV refers to.
```

<a id="sym-1816731"></a>

## FbxMesh::GetUVLayerCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 222 · prototype

```
int FbxMesh::GetUVLayerCount() const
```

Комментарий исходника

```
Get the number of layer containing at least one channel UVMap.
return \e 0 if no UV maps have been defined.
```

<a id="sym-1816732"></a>

## FbxMesh::GetAllChannelUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 232 · prototype

```
FbxArray<FbxLayerElement::EType> FbxMesh::GetAllChannelUV(int pLayer)
```

Комментарий исходника

```
Fills an array describing, for the given layer, which texture channel have UVs associated to it.
\param pLayer Index of the layer.
\return Array with the channel descriptor.
\remark Only the channels that have UVs associated are reported in the array. For example, let's assume that we have defined UVs for the Diffuse,
Ambient and Bump channels on layer 0. The resulting array will have the following three entries:
\li FbxLayerElement::eDIFFUSE_TEXTURE
\li FbxLayerElement::eAMBIENT_TEXTURE
\li FbxLayerElement::eBUMP_TEXTURE
```

<a id="sym-1816733"></a>

## FbxMesh::InitMaterialIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 252 · prototype

```
void FbxMesh::InitMaterialIndices(FbxLayerElement::EMappingMode pMappingMode)
```

Комментарий исходника

```
Initialize material indices.
\param pMappingMode The mapping mode.
This method must be called after FbxGeometryBase::InitControlPoints().
The material indices refer to the position of a material in the FbxLayerElementMaterial's direct array.
See FbxLayerElementMaterial for more details. Supported mapping types are \e eByControlPoint,
\e eByPolygon and \e eALL_SAME.
    - If mapping mode is \e eByControlPoint, there will be as many indices in the material index array
      as there are control points.
    - If mapping mode is \e eByPolygon, there will be as many indices in the material index array
      as there are polygons in the mesh.
    - If mapping mode is \e eALL_SAME, there will be only one index in the material index array.
\remark This function will set the Reference mode of the FbxLayerElementMaterial on layer 0 to \e eIndexToDirect.
```

<a id="sym-1816734"></a>

## FbxMesh::InitTextureIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 265 · prototype

```
void FbxMesh::InitTextureIndices(FbxLayerElement::EMappingMode pMappingMode,FbxLayerElement::EType pTextureType)
```

Комментарий исходника

```
Initialize texture indices.
\param pMappingMode The mapping mode.
The texture indices refer to the texture connection to the material. In older versions of the FBX SDK, the
indices were referring to the entries in the direct array of the FbxLayerElementTexture.
See FbxLayerElementTexture for more details. Supported mapping modes are \e eByPolygon
and \e eALL_SAME.
    - If mapping mode is \e eByPolygon, there will be as many indices in the texture index array
      as there are polygons in the mesh.
    - If mapping mode is \e eALL_SAME, there will be only one index in the texture index array.
\param pTextureType The texture channel identifier.
\remark This function will set the Reference mode of the FbxLayerElementTexture on layer 0 to \e eIndexToDirect.
```

<a id="sym-1816735"></a>

## FbxMesh::InitTextureUVIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 281 · prototype

```
void FbxMesh::InitTextureUVIndices(FbxLayerElement::EMappingMode pMappingMode,FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse)
```

Комментарий исходника

```
Initialize texture UV indices.
\param pMappingMode The mapping mode.
The texture UV indices refer to the index of an element in the FbxLayerElementUV's direct array.
See FbxLayerElementUV for more details. Supported mapping types are \e eByControlPoint , \e eByPolygonVertex
and \e eALL_SAME.
    - If mapping mode is \e eByControlPoint, there will be as many indices in the UV index array
      as there are control points. This will also set the Reference mode of the FbxLayerElementUV on
      layer 0 to \e eDirect.
    - If mapping mode is \e eByPolygonVertex, there will be an index in the UV index array
      for each vertex, for each polygon it is part of. This will also set the Reference mode of the FbxLayerElementUV on
      layer 0 to \e eIndexToDirect.
    - If mapping mode is \e eALL_SAME, there will be no index in the UV index array. This will also set the Reference
      mode of the FbxLayerElementUV on layer 0 to \e eDirect.
\param pTypeIdentifier The texture channel the UVIndices refers to.
```

<a id="sym-1816736"></a>

## FbxMesh::GetTextureUVIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 292 · prototype

```
int FbxMesh::GetTextureUVIndex(int pPolygonIndex,int pPositionInPolygon,FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse)
```

Комментарий исходника

```
Get a texture UV index associated with a polygon vertex (i.e: an index to a control point).
\param pPolygonIndex Index of polygon.
The valid range for this parameter is 0 to FbxMesh::GetPolygonCount().
\param pPositionInPolygon Position of polygon vertex in indexed polygon.
The valid range for this parameter is 0 to FbxMesh::GetPolygonSize(pPolygonIndex).
\param pTypeIdentifier The texture channel the UVIndex refers to.
\return Return a texture UV index.
\remark This function only works if the texture UV mapping mode is set to \e eByPolygonVertex,
otherwise it returns -1.
```

<a id="sym-1816737"></a>

## FbxMesh::SetTextureUVIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 302 · prototype

```
void FbxMesh::SetTextureUVIndex(int pPolygonIndex,int pPositionInPolygon,int pIndex,FbxLayerElement::EType pTypeIdentifier)
```

Комментарий исходника

```
Set a texture UV index associated with a polygon vertex (i.e: an index to a control point).
\param pPolygonIndex Index of polygon.
The valid range for this parameter is 0 to FbxMesh::GetPolygonCount().
\param pPositionInPolygon Position of polygon vertex in indexed polygon.
The valid range for this parameter is 0 to FbxMesh::GetPolygonSize(pPolygonIndex).
\param pIndex The index of the texture UV we want to assign to the polygon vertex.
\param pTypeIdentifier The texture channel the UVIndex refers to.
\remark This function only works if the texture UV mapping type is set to \e eByPolygonVertex.
```

<a id="sym-1816738"></a>

## FbxMesh::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 309 · prototype

```
void FbxMesh::Reset()
```

Комментарий исходника

```
Reset the mesh to default values.
Frees and set to \c NULL all layers and clear the polygon and the control point array.
```

<a id="sym-1816739"></a>

## FbxMesh::GenerateNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 317 · prototype

```
bool FbxMesh::GenerateNormals(bool pOverwrite=false,bool pByCtrlPoint=false,bool pCW=false)
```

Комментарий исходника

```
Generate vertex normals on the mesh.
The normal computation takes into consideration, as much as possible, the smoothing groups.
\param pOverwrite If true, re-generate normals data regardless of availability, otherwise left untouched if exist.
\param pByCtrlPoint If true, the recomputed normals will be defined by control points instead of by polygon vertex.
\param pCW True if the normals are calculated clockwise, false otherwise (counter-clockwise).
\return \c true if successfully generated normals data, or if already available and pOverwrite is false.
```

<a id="sym-1816740"></a>

## FbxMesh::CheckIfVertexNormalsCCW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 322 · prototype

```
bool FbxMesh::CheckIfVertexNormalsCCW()
```

Комментарий исходника

```
Compares the normals calculated by doing cross-products between the polygon vertex and by the ones
stored in the normal array.
\returns \c false if ALL of them are Clockwise. Returns \c true otherwise.
```

<a id="sym-1816741"></a>

## FbxMesh::DuplicateVertex::DuplicateVertex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 328 · function

```
FbxMesh::DuplicateVertex::DuplicateVertex()
```

AST · строки 328–335

```
328 Инициализирует — : lVertexPolyIndex(0), lNewVertexIndex(0), lNormal(0, 0, 0), lUV(0, 0), lEdgeIndex(0)
334 Пустое тело функции.
```

<a id="sym-1816742"></a>

## FbxMesh::VertexNormalInfo::VertexNormalInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 348 · function

```
FbxMesh::VertexNormalInfo::VertexNormalInfo()
```

AST · строки 348–352

```
348 Инициализирует — : mTotalNormal(0, 0, 0), mNumNormal(0)
351 Пустое тело функции.
```

<a id="sym-1816743"></a>

## FbxMesh::CheckSamePointTwice

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 360 · prototype

```
bool FbxMesh::CheckSamePointTwice() const
```

Комментарий исходника

```
Verify if the mesh has polygons that are defined on the same point more than once.
\return true if the mesh has that kind of polygon, false otherwise.
```

<a id="sym-1816744"></a>

## FbxMesh::RemoveBadPolygons

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 366 · prototype

```
int FbxMesh::RemoveBadPolygons()
```

Комментарий исходника

```
Remove bad polygons from a mesh.
Degenerate polygons use a vertex more than once. Remove them from the mesh and
from the layer element indices as needed.
\return Number of polygons removed from the mesh, -1 if an error occurred.
```

<a id="sym-1816745"></a>

## FbxMesh::SplitPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 377 · prototype

```
bool FbxMesh::SplitPoints(FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse)
```

Комментарий исходника

```
Split all the control points of the mesh to obtain detached polygons. 
Normals and selected UVs are updated accordingly.     
\param pTypeIdentifier Specify which UVs are processed.
\return \c true if a split occurred, false otherwise.
\remark This method only processes Uvs & Normals defined on Layer 0.
\remark This method replaces the old BuildSplitList and SplitPointsForHardEdge.
```

<a id="sym-1816746"></a>

## FbxMesh::BuildMergeList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 385 · prototype

```
bool FbxMesh::BuildMergeList(FbxArray<int> & pMergeList)
```

Комментарий исходника

```
Scan the mesh control points and fill the \c pMergeList array. 
When two or more control points have the same 3D coordinate, the same index is inserted in \c pMergeList to indicate
overlapping 3D coordinates. The filled list can be used with the MergePointsForPolygonVerteNormal to "collapse" the 
overlapping control points into a single one.
\param pMergeList The list that will contain the indices of the control points to merge.
\return \c true if overlapping control points have been detected, \c false, otherwise.
```

<a id="sym-1816747"></a>

## FbxMesh::MergePointsForPolygonVerteNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 389 · prototype

```
void FbxMesh::MergePointsForPolygonVerteNormals(FbxArray<int> & pMergeList)
```

Комментарий исходника

```
Merge the control points specified in the list and update the mesh definition accordingly.
\param pMergeList List containing the information on the points that will be merged.
```

<a id="sym-1816748"></a>

## FbxMesh::BuildMeshEdgeArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 395 · prototype

```
void FbxMesh::BuildMeshEdgeArray()
```

Комментарий исходника

```
Automatically generate edge data for the mesh. Clears all previously stored edge information
```

<a id="sym-1816749"></a>

## FbxMesh::GetMeshEdgeCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 399 · prototype

```
int FbxMesh::GetMeshEdgeCount() const
```

Комментарий исходника

```
Query the number of edges defined on this mesh
\return The number of edges defined for this mesh
```

<a id="sym-1816750"></a>

## FbxMesh::GetMeshEdgeIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 408 · prototype

```
int FbxMesh::GetMeshEdgeIndex(int pStartVertexIndex,int pEndVertexIndex,bool & pReversed,int pExistedEdgeCount=-1)
```

Комментарий исходника

```
Get the index for the edge between the given vertices.
Note that the result of this method is the same if pStartVertexIndex and pEndVertexIndex are swapped.
\param pStartVertexIndex The starting point of the edge.
\param pEndVertexIndex The ending point of the edge.
\param pReversed flag will be set to true if the reverse edge is found, false otherwise.
\param pExistedEdgeCount legal edge count in mEdgeArray  
\return -1 if no edge exists for the given pair of vertices.
```

<a id="sym-1816751"></a>

## FbxMesh::BeginGetMeshEdgeIndexForPolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 413 · prototype

```
void FbxMesh::BeginGetMeshEdgeIndexForPolygon()
```

Комментарий исходника

```
Use this method before calling GetMeshEdgeIndexForPolygon if making several calls to that method.
Once done calling GetMeshEdgeIndexForPolygon, call EndGetMeshEdgeIndex. This will optimize access time.
Do not modify the mesh between calls to BeginGetMeshEdgeIndex and EndGetMeshEdgeIndex.
```

<a id="sym-1816752"></a>

## FbxMesh::EndGetMeshEdgeIndexForPolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 418 · prototype

```
void FbxMesh::EndGetMeshEdgeIndexForPolygon()
```

Комментарий исходника

```
Use this method after calling GetMeshEdgeIndexForPolygon if making several calls to that method.
This will optimize access time.
Do not modify the mesh between calls to BeginGetMeshEdgeIndex and EndGetMeshEdgeIndex.
```

<a id="sym-1816753"></a>

## FbxMesh::GetMeshEdgeIndexForPolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 426 · prototype

```
int FbxMesh::GetMeshEdgeIndexForPolygon(int pPolygon,int pPositionInPolygon)
```

Комментарий исходника

```
Get the index for the specific edge of pPolygon.
\param pPolygon The polygon of interest.
\param pPositionInPolygon The specific edge number in the polygon.      
\return -1 if the specific edge does not exist.
\remark To optimize access time when making several calls to this method, enclose these calls 
         between the BeginGetMeshEdgeIndexForPolygon() and EndGetMeshEdgeIndexForPolygon() calls.
```

<a id="sym-1816754"></a>

## FbxMesh::GetMeshEdgeVertices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 432 · prototype

```
void FbxMesh::GetMeshEdgeVertices(int pEdgeIndex,int & pStartVertexIndex,int & pEndVertexIndex) const
```

Комментарий исходника

```
Get the vertices for the given edge. Note that the values returned are indices into the control point array.
\param pEdgeIndex The edge to query.
\param pStartVertexIndex The edge's starting point will be stored here.
\param pEndVertexIndex The edge's starting point will be stored here.
```

<a id="sym-1816755"></a>

## FbxMesh::BeginGetMeshEdgeVertices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 437 · prototype

```
void FbxMesh::BeginGetMeshEdgeVertices()
```

Комментарий исходника

```
Use this method before calling GetMeshEdgeVertices if making several calls to that method.
 Once done calling GetMeshEdgeVertices, call EndGetMeshEdgeVertices. This will optimize access time.
 Do not modify the mesh between calls to BeginGetMeshEdgeVertices and EndGetMeshEdgeVertices.
```

<a id="sym-1816756"></a>

## FbxMesh::EndGetMeshEdgeVertices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 442 · prototype

```
void FbxMesh::EndGetMeshEdgeVertices()
```

Комментарий исходника

```
Use this method after calling GetMeshEdgeVertices if making several calls to that method.
This will optimize access time.
Do not modify the mesh between calls to BeginGetMeshEdgeVertices and EndGetMeshEdgeVertices.
```

<a id="sym-1816757"></a>

## FbxMesh::SetMeshEdgeCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 446 · prototype

```
void FbxMesh::SetMeshEdgeCount(int pEdgeCount)
```

Комментарий исходника

```
Presets the number edge data elements.
\param pEdgeCount The number of edges to allocate.
```

<a id="sym-1816758"></a>

## FbxMesh::SetMeshEdge

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 452 · function

```
bool FbxMesh::SetMeshEdge(int pEdgeIndex,int pValue)
```

AST · строки 452–467

```
454 Если (pEdgeIndex >= 0 && pEdgeIndex < mEdgeArray.GetCount())
456   Вызывает FBX_ASSERT(pValue >= 0 && pValue < mPolygonVertices.GetCount())
458   Если (pValue < 0 || pValue >= mPolygonVertices.GetCount())
460     Записывает в pValue значение 0
461     Возвращает false
464   Записывает в mEdgeArray[pEdgeIndex] значение pValue
466 Возвращает true
```

<a id="sym-1816759"></a>

## FbxMesh::AddMeshEdgeIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 476 · prototype

```
int FbxMesh::AddMeshEdgeIndex(int pStartVertexIndex,int pEndVertexIndex,bool pCheckForDuplicates)
```

Комментарий исходника

```
Add an edge with the given start/end points. Note that the inserted edge
may start at the given end point, and end at the given start point.
\param pStartVertexIndex The starting point of the edge.
\param pEndVertexIndex The ending point of the edge.
\param pCheckForDuplicates Set to true to check if the mesh already contains an edge with these two points.
 Can be set to false to speed up this method, when the incoming edges are known to be consistent.
\return Edge index of the new edge, or -1 on failure (edge/reverse edge already exists, no face using these 2 points consecutively )
```

<a id="sym-1816760"></a>

## FbxMesh::SetMeshEdgeIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 489 · prototype

```
int FbxMesh::SetMeshEdgeIndex(int pEdgeIndex,int pStartVertexIndex,int pEndVertexIndex,bool pCheckForDuplicates,int pExistedEdgeCount=-1)
```

Комментарий исходника

```
Set the index for the edge with the given start/end points. Note that the edge
may start at the given end point, and end at the given start point.
\param pEdgeIndex The edge index of the edge.
\param pStartVertexIndex The starting point of the edge.
\param pEndVertexIndex The ending point of the edge.
\param pCheckForDuplicates Set to true to check if the mesh already contains an edge with these two points.
 Can be set to false to speed up this method, when the incoming edges are known to be consistent.
\param pExistedEdgeCount the valid edge count that we have created in edge array. This parameter only works when pCheckForDuplicates is true.
		                 The default value is -1 which meaning current edge array has been fully filled with valid edges, i.e., 
                         we will search the full edge array for the duplicated edge.
\return Edge index of the edge, or -1 on failure (no face using these 2 points consecutively ), or -2 if edge/reverse edge already exists
```

<a id="sym-1816761"></a>

## FbxMesh::BeginAddMeshEdgeIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 493 · prototype

```
void FbxMesh::BeginAddMeshEdgeIndex()
```

Комментарий исходника

```
Call this before calling AddMeshEdgeIndex or SetMeshEdgeIndex to increase performance.
Once finished adding/setting edges EndAddMeshEdgeIndex should be called.
```

<a id="sym-1816762"></a>

## FbxMesh::EndAddMeshEdgeIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 496 · prototype

```
void FbxMesh::EndAddMeshEdgeIndex()
```

Комментарий исходника

```
After calling AddMeshEdgeIndex or SetMeshEdgeIndex, EndAddMeshEdgeIndex should be called.
```

<a id="sym-1816763"></a>

## FbxMesh::AddMeshEdgeIndexForPolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 502 · prototype

```
int FbxMesh::AddMeshEdgeIndexForPolygon(int pPolygonIndex,int pPositionInPolygon)
```

Комментарий исходника

```
Adds an edge for the specified polygon, and edge number within the polygon. See SetMeshEdgeIndex for notes the the parameters.
\param pPolygonIndex The polygon of interest.
\param pPositionInPolygon The edge within the polygon
\return edge index or -1 if failed.
```

<a id="sym-1816764"></a>

## FbxMesh::SetMeshEdgeIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 513 · prototype

```
bool FbxMesh::SetMeshEdgeIndex(int pEdgeIndex,int pPolygonIndex,int pPositionInPolygon)
```

Комментарий исходника

```
Sets the specified edge to the specified polygon's edge.
Note that the position in the polygon ranges from 0 to GetPolygonSize(pPolygonindex) - 1
and represents the edge from GetPolygonVertex(pPolygonIndex, pPositionInPolygon) to
GetPolygonVertex( pPolygonIndex, pPositionInPolygon + 1 ) or from pPositionInPolygon to
0 if pPositionInPolygon == GetPolygonSize(pPolygonindex) - 1
\param pEdgeIndex The edge.
\param pPolygonIndex The polygon.
\param pPositionInPolygon The specific edge number in the polygon.
\return true on success, false on failure. ( edge for the poly and position already exists )
```

<a id="sym-1816765"></a>

## FbxMesh::IsTriangleMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 517 · prototype

```
bool FbxMesh::IsTriangleMesh() const
```

Комментарий исходника

```
Determines if the mesh is composed entirely of triangles.
\return true if all polygons are triangles, false otherwise
```

<a id="sym-1816766"></a>

## FbxMesh::ReservePolygonCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 522 · function

```
void FbxMesh::ReservePolygonCount(int pCount)
```

Передаёт управление mPolygons.Reserve с аргументами pCount. Сам вызов записан как отдельная инструкция.

AST · строки 522–522

```
522 Вызывает mPolygons.Reserve(pCount)
```

<a id="sym-1816767"></a>

## FbxMesh::ReservePolygonVertexCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 526 · function

```
void FbxMesh::ReservePolygonVertexCount(int pCount)
```

Передаёт управление mPolygonVertices.Reserve с аргументами pCount. Сам вызов записан как отдельная инструкция.

AST · строки 526–526

```
526 Вызывает mPolygonVertices.Reserve(pCount)
```

<a id="sym-1816768"></a>

## FbxMesh::GetTextureUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 528 · prototype

```
bool FbxMesh::GetTextureUV(FbxLayerElementArrayTemplate<FbxVector2> ** pLockableArray,FbxLayerElement::EType pTypeIdentifier=FbxLayerElement::eTextureDiffuse) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816769"></a>

## FbxMesh::GetMaterialIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 529 · prototype

```
bool FbxMesh::GetMaterialIndices(FbxLayerElementArrayTemplate<int> ** pLockableArray) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816770"></a>

## FbxMesh::GetTextureIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 530 · prototype

```
bool FbxMesh::GetTextureIndices(FbxLayerElementArrayTemplate<int> ** pLockableArray,FbxLayerElement::EType pTextureType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816771"></a>

## FbxMesh::GetEdgeCreaseInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 537 · prototype

```
double FbxMesh::GetEdgeCreaseInfo(int pEdgeIndex)
```

Комментарий исходника

```
Get crease weight by edge index.
\param pEdgeIndex Edge index.
\return Crease weight value in the range [0.0 - 1.0].
```

<a id="sym-1816772"></a>

## FbxMesh::GetEdgeCreaseInfoArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 542 · prototype

```
bool FbxMesh::GetEdgeCreaseInfoArray(FbxLayerElementArrayTemplate<double> ** pCreaseArray)
```

Комментарий исходника

```
Get crease edge array.
\param pCreaseArray Edge crease data array.
\return \c true if the pCreaseArray is filled successfully.
```

<a id="sym-1816773"></a>

## FbxMesh::GetVertexCreaseInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 547 · prototype

```
double FbxMesh::GetVertexCreaseInfo(int pVertexIndex)
```

Комментарий исходника

```
Get crease weight by vertex index.
\param pVertexIndex Vertex index.
\return Crease weight value in the range [0.0 - 1.0].
```

<a id="sym-1816774"></a>

## FbxMesh::GetVertexCreaseInfoArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 552 · prototype

```
bool FbxMesh::GetVertexCreaseInfoArray(FbxLayerElementArrayTemplate<double> ** pCreaseArray)
```

Комментарий исходника

```
Get vertex crease array.
\param pCreaseArray Edge vertex data array.
\return \c true if the pCreaseArray is filled successfully.
```

<a id="sym-1816775"></a>

## FbxMesh::SetEdgeCreaseInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 558 · prototype

```
bool FbxMesh::SetEdgeCreaseInfo(int pEdgeIndex,double pWeight)
```

Комментарий исходника

```
Set crease weight by edge index.
\param pEdgeIndex Edge index.
\param pWeight Crease weight value in the range [0.0 - 1.0].
\return \c true if successfully set the crease weight.
```

<a id="sym-1816776"></a>

## FbxMesh::SetEdgeCreaseInfoArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 563 · prototype

```
bool FbxMesh::SetEdgeCreaseInfoArray(FbxArray<double> * pWeightArray)
```

Комментарий исходника

```
Set crease weight data array.
\param pWeightArray Edge crease data.
\return \c true if successfully set the crease weight.
```

<a id="sym-1816777"></a>

## FbxMesh::SetVertexCreaseInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 569 · prototype

```
bool FbxMesh::SetVertexCreaseInfo(int pVertexIndex,double pWeight)
```

Комментарий исходника

```
Set crease weight by vertex index.
\param pVertexIndex Vertex index.
\param pWeight Crease weight value in the range [0.0 - 1.0].
\return \c true if successfully set the crease weight.
```

<a id="sym-1816778"></a>

## FbxMesh::SetVertexCreaseInfoArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 574 · prototype

```
bool FbxMesh::SetVertexCreaseInfoArray(FbxArray<double> * pWeightArray)
```

Комментарий исходника

```
Set crease weight data array.
\param pWeightArray Vertex crease data.
\return \c true if successfully set the crease weight.
```

<a id="sym-1816779"></a>

## FbxMesh::GetMeshSmoothness

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 601 · prototype

```
FbxMesh::ESmoothness FbxMesh::GetMeshSmoothness() const
```

Комментарий исходника

```
Get display smoothness from mesh.
\return Mesh smoothness.
\remark It represents smooth mesh preview mode.
```

<a id="sym-1816780"></a>

## FbxMesh::SetMeshSmoothness

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 606 · prototype

```
void FbxMesh::SetMeshSmoothness(FbxMesh::ESmoothness pSmoothness)
```

Комментарий исходника

```
Set the mesh display smoothness mode.
\param pSmoothness New smoothness factor.
\remark It represents smooth mesh preview mode.
```

<a id="sym-1816781"></a>

## FbxMesh::GetMeshPreviewDivisionLevels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 610 · prototype

```
int FbxMesh::GetMeshPreviewDivisionLevels() const
```

Комментарий исходника

```
Get preview subdivision levels from mesh.
\return Mesh preview subdivision levels.
```

<a id="sym-1816782"></a>

## FbxMesh::SetMeshPreviewDivisionLevels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 614 · prototype

```
void FbxMesh::SetMeshPreviewDivisionLevels(int pPreviewDivisionLevels)
```

Комментарий исходника

```
Set mesh preview subdivision levels.
\param pPreviewDivisionLevels Number of subdivisions levels.
```

<a id="sym-1816783"></a>

## FbxMesh::GetMeshRenderDivisionLevels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 619 · prototype

```
int FbxMesh::GetMeshRenderDivisionLevels() const
```

Комментарий исходника

```
Get render subdivision levels from mesh.
\return Mesh render subdivision levels 
\remark Sometimes, render division level can be the same as preview level.
```

<a id="sym-1816784"></a>

## FbxMesh::SetMeshRenderDivisionLevels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 623 · prototype

```
void FbxMesh::SetMeshRenderDivisionLevels(int pRenderDivisionLevels)
```

Комментарий исходника

```
Set mesh render subdivision levels.
\param pRenderDivisionLevels Number of subdivision levels.
```

<a id="sym-1816785"></a>

## FbxMesh::GetDisplaySubdivisions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 627 · prototype

```
bool FbxMesh::GetDisplaySubdivisions() const
```

Комментарий исходника

```
Query whether to display subdivisions isolines on mesh.
\return The current state of the internal flag.
```

<a id="sym-1816786"></a>

## FbxMesh::SetDisplaySubdivisions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 631 · prototype

```
void FbxMesh::SetDisplaySubdivisions(bool pDisplySubdivisions)
```

Комментарий исходника

```
Set the DisplySubdivisions state.
\param pDisplySubdivisions New value for this flag.
```

<a id="sym-1816787"></a>

## FbxMesh::GetBoundaryRule

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 635 · prototype

```
EBoundaryRule FbxMesh::GetBoundaryRule() const
```

Комментарий исходника

```
Get BoundaryRule from mesh.
\return Current value of the internal state.
```

<a id="sym-1816788"></a>

## FbxMesh::SetBoundaryRule

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 640 · prototype

```
void FbxMesh::SetBoundaryRule(EBoundaryRule pBoundaryRule)
```

Комментарий исходника

```
Set BoundaryRule for this mesh.
\param pBoundaryRule New value for the internal state of this mesh.
\remark BoundaryRule will affect the corners of smooth mesh.
```

<a id="sym-1816789"></a>

## FbxMesh::GetPreserveBorders

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 644 · prototype

```
bool FbxMesh::GetPreserveBorders() const
```

Комментарий исходника

```
Query whether to preserve borders when preview smooth mesh is enabled.
\return The current state of the flag.
```

<a id="sym-1816790"></a>

## FbxMesh::SetPreserveBorders

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 649 · prototype

```
void FbxMesh::SetPreserveBorders(bool pPreserveBorders)
```

Комментарий исходника

```
Set the state of the PreserveBorders flag.
\param pPreserveBorders New value for this flag.
\remark This flag value will affect smooth mesh preview results.
```

<a id="sym-1816791"></a>

## FbxMesh::GetPreserveHardEdges

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 653 · prototype

```
bool FbxMesh::GetPreserveHardEdges() const
```

Комментарий исходника

```
Query whether to preserve hard edges when preview smooth mesh.
\return The current state of the flag.
```

<a id="sym-1816792"></a>

## FbxMesh::SetPreserveHardEdges

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 658 · prototype

```
void FbxMesh::SetPreserveHardEdges(bool pPreserveHardEdges)
```

Комментарий исходника

```
Set the state of the PreserveHardEdges flag.
\param pPreserveHardEdges New value for this flag.
\remark This flag value will affect smooth mesh preview results.
```

<a id="sym-1816793"></a>

## FbxMesh::GetPropagateEdgeHardness

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 662 · prototype

```
bool FbxMesh::GetPropagateEdgeHardness() const
```

Комментарий исходника

```
Query whether to PropagateEdgeHardness when preview smooth mesh.
\return The current state of the flag.
```

<a id="sym-1816794"></a>

## FbxMesh::SetPropagateEdgeHardness

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 667 · prototype

```
void FbxMesh::SetPropagateEdgeHardness(bool pPropagateEdgeHardness)
```

Комментарий исходника

```
Set state of the PropagateEdgeHardness flag.
\param pPropagateEdgeHardness New value for this flag.
\remark This flag will affect smooth mesh preview results.
```

<a id="sym-1816795"></a>

## FbxMesh::GetPolyHoleInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 675 · prototype

```
bool FbxMesh::GetPolyHoleInfo(int pFaceIndex)
```

Комментарий исходника

```
Get hole flag by face index (an index to a polygon).
\param pFaceIndex Index of the queried polygon.
\return The hole flag for the given face.
```

<a id="sym-1816796"></a>

## FbxMesh::GetPolyHoleInfoArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 680 · prototype

```
bool FbxMesh::GetPolyHoleInfoArray(FbxLayerElementArrayTemplate<bool> ** pHoleArray)
```

Комментарий исходника

```
Get hole flags Array.
\param pHoleArray Hole flags array.
\return \c true if the pHoleArray is filled successfully.
```

<a id="sym-1816797"></a>

## FbxMesh::SetPolyHoleInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 686 · prototype

```
bool FbxMesh::SetPolyHoleInfo(int pFaceIndex,bool pIsHole)
```

Комментарий исходника

```
Sets the flag indicating whether the face represents a hole or not.
\param pFaceIndex Index of the processed polygon.
\param pIsHole If \c true, this face represent a hole.
\return \c true if successfully set the hole info.
```

<a id="sym-1816798"></a>

## FbxMesh::SetPolyHoleInfoArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 691 · prototype

```
bool FbxMesh::SetPolyHoleInfoArray(FbxArray<bool> * pHoleArray)
```

Комментарий исходника

```
Set hole flags array.
\param pHoleArray Hole flag array.
\return \c true if successfully set the hole flags.
```

<a id="sym-1816799"></a>

## FbxMesh::GenerateTangentsData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 706 · prototype

```
bool FbxMesh::GenerateTangentsData(const char * pUVSetName=NULL,bool pOverwrite=false,bool pIgnoreTangentFlip=false)
```

Комментарий исходника

```
Generate tangents data for UVSet with specific name.
Note that the UV winding order is stored in the W component of the tangent.
W =  1.0 (right-handed)
W = -1.0 (left-handed)
In the case of a left-handed tangent, this function automatically flips the
resulting binormal to correct for mirrored geometry.
\param pUVSetName The UVSet name to generate tangents data with. The UVSet on the first layer is the the default UVSet to generate.
\param pOverwrite If true, re-generate tangents data regardless of availability, otherwise left untouched if exist.
\param pIgnoreTangentFlip If true, don't test for the tangent flip when deciding which smoothing group to assign.
\return \c true if successfully generated tangents data, or if already available and pOverwrite is false.
```

<a id="sym-1816800"></a>

## FbxMesh::GenerateTangentsData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 718 · prototype

```
bool FbxMesh::GenerateTangentsData(int pUVSetLayerIndex,bool pOverwrite=false,bool pIgnoreTangentFlip=false)
```

Комментарий исходника

```
Generate tangents data for UVSet in specific layer.
Note that the UV winding order is stored in the W component of the tangent.
W =  1.0 (right-handed)
W = -1.0 (left-handed)
In the case of a left-handed tangent, this function automatically flips the
resulting binormal to correct for mirrored geometry.
\param pUVSetLayerIndex The layer to generate tangents data with.
\param pOverwrite If true, re-generate tangents data regardless of availability, otherwise left untouched if exist.
\param pIgnoreTangentFlip If true, don't test for the tangent flip when deciding which smoothing group to assign.
\return \c true if successfully generated tangents data, or if already available and pOverwrite is false.
```

<a id="sym-1816801"></a>

## FbxMesh::GenerateTangentsDataForAllUVSets

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 730 · prototype

```
bool FbxMesh::GenerateTangentsDataForAllUVSets(bool pOverwrite=false,bool pIgnoreTangentFlip=false)
```

Комментарий исходника

```
Generate tangents data for all UVSets in all layers.
Note that the UV winding order is stored in the W component of the tangent:
W =  1.0 (right-handed)
W = -1.0 (left-handed)
In the case of a left-handed tangent, this function automatically flips the
resulting binormal to correct for mirrored geometry.
\param pOverwrite If true, re-generate tangents data regardless of availability, otherwise left untouched if exist.
\param pIgnoreTangentFlip If true, don't test for the tangent flip when deciding which smoothing group to assign.
\return \c true if successfully generated tangents data, or if already available and pOverwrite is false.
```

<a id="sym-1816802"></a>

## FbxMesh::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 737 · prototype

```
FbxObject & FbxMesh::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816803"></a>

## FbxMesh::Compact

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 738 · prototype

```
void FbxMesh::Compact()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816804"></a>

## FbxMesh::ComponentMap::GetDataCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 760 · function

```
int FbxMesh::ComponentMap::GetDataCount(int pIndex)
```

AST · строки 760–760

```
760 Возвращает mOffsets[pIndex + 1] - mOffsets[pIndex]
```

<a id="sym-1816805"></a>

## FbxMesh::ComponentMap::GetData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 761 · function

```
int FbxMesh::ComponentMap::GetData(int pIndex,int pSubIndex)
```

AST · строки 761–761

```
761 Возвращает mData[ mOffsets[pIndex] + pSubIndex ]
```

<a id="sym-1816806"></a>

## FbxMesh::ComponentMap::GetComponentCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 762 · function

```
int FbxMesh::ComponentMap::GetComponentCount()
```

AST · строки 762–762

```
762 Возвращает mOffsets.GetCount() - 1
```

<a id="sym-1816807"></a>

## FbxMesh::ComputeComponentMaps

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 764 · prototype

```
void FbxMesh::ComputeComponentMaps(ComponentMap & pEdgeToPolyMap,ComponentMap & pPolyToEdgeMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816808"></a>

## FbxMesh::ControlPointToVerticesMap::ControlPointToVerticesMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 771 · prototype

```
FbxMesh::ControlPointToVerticesMap::ControlPointToVerticesMap()
```

Вхождение вызова · строки 771–771

```
771 В теле другой функции вызывается ControlPointToVerticesMap(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1816809"></a>

## FbxMesh::ControlPointToVerticesMap::~ControlPointToVerticesMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 772 · prototype

```
FbxMesh::ControlPointToVerticesMap::~ControlPointToVerticesMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816810"></a>

## FbxMesh::ControlPointToVerticesMap::Valid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 773 · prototype

```
bool FbxMesh::ControlPointToVerticesMap::Valid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816811"></a>

## FbxMesh::ControlPointToVerticesMap::Fill

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 775 · prototype

```
void FbxMesh::ControlPointToVerticesMap::Fill(FbxMesh * pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816812"></a>

## FbxMesh::ControlPointToVerticesMap::GetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 777 · prototype

```
int FbxMesh::ControlPointToVerticesMap::GetCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816813"></a>

## FbxMesh::ControlPointToVerticesMap::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 778 · prototype

```
bool FbxMesh::ControlPointToVerticesMap::Init(int pNbEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816814"></a>

## FbxMesh::ControlPointToVerticesMap::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 779 · prototype

```
void FbxMesh::ControlPointToVerticesMap::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816815"></a>

## FbxMesh::ControlPointToVerticesMap::GetVerticesArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 781 · prototype

```
FbxArray<int> * FbxMesh::ControlPointToVerticesMap::GetVerticesArray(int pControlPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816816"></a>

## FbxMesh::ControlPointToVerticesMap::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 782 · prototype

```
FbxArray<int> * FbxMesh::ControlPointToVerticesMap::operator [](int pControlPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816817"></a>

## FbxMesh::ComputeControlPointToVerticesMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 787 · prototype

```
void FbxMesh::ComputeControlPointToVerticesMap(ControlPointToVerticesMap & pMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816818"></a>

## FbxMesh::ConformNormalsTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 791 · prototype

```
bool FbxMesh::ConformNormalsTo(const FbxMesh * pMesh)
```

Комментарий исходника

```
this function will compare the vertex normals with the corresponding ones in pMesh and
make them similar (i.e: if pMesh(NVi) == pMesh(NVj) then make this(NVi) == this(NVj))
```

<a id="sym-1816819"></a>

## FbxMesh::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 794 · prototype

```
void FbxMesh::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816820"></a>

## FbxMesh::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 795 · prototype

```
void FbxMesh::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816821"></a>

## FbxMesh::ContentClear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 796 · prototype

```
void FbxMesh::ContentClear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1816822"></a>

## FbxMesh::InitTextureIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 798 · prototype

```
void FbxMesh::InitTextureIndices(FbxLayerElementTexture * pLayerElementTexture,FbxLayerElement::EMappingMode pMappingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816823"></a>

## FbxMesh::RemoveTextureIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 799 · prototype

```
void FbxMesh::RemoveTextureIndex(FbxLayerElementTexture * pLayerElementTextures,int pPolygonIndex,int pOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816824"></a>

## FbxMesh::RemoveUVIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 800 · prototype

```
void FbxMesh::RemoveUVIndex(FbxLayerElementUV * pLayerElementUV,int pPolygonIndex,int pOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816825"></a>

## FbxMesh::GetBadPolyIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 802 · prototype

```
bool FbxMesh::GetBadPolyIndices(FbxArray<int> & pArrayBadPolyIndices,bool pCheckOne) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816826"></a>

## FbxMesh::FindPolygonIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 834 · prototype

```
int FbxMesh::FindPolygonIndex(int pEdgeIndex)
```

Комментарий исходника

```
Finds the polygon index for the given edge
```

<a id="sym-1816827"></a>

## FbxMesh::PolygonIndexCompare

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 835 · prototype

```
int FbxMesh::PolygonIndexCompare(const void * p1,const void * p2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816828"></a>

## FbxMesh::PolySetTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 836 · prototype

```
void FbxMesh::PolySetTexture(FbxLayer * pLayer,int pTextureIndex,FbxLayerElement::EType pTextureType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816829"></a>

## FbxMesh::GetPolygonVertexLayerElementIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 837 · prototype

```
bool FbxMesh::GetPolygonVertexLayerElementIndex(const FbxLayerElementTemplate<T> * pLayerElement,int pPolyIndex,int pVertexIndex,int & pIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816830"></a>

## FbxMesh::GetPolygonVertexLayerElementValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 838 · prototype

```
bool FbxMesh::GetPolygonVertexLayerElementValue(const FbxLayerElementTemplate<T> * pLayerElement,int pPolyIndex,int pVertexIndex,T & pValue,bool pAllowUnmapped) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816831"></a>

## FbxMesh::GenerateTangentsData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 843 · prototype

```
bool FbxMesh::GenerateTangentsData(FbxLayerElementUV * pUVSet,int pLayerIndex,bool pOverwrite=false,bool pIgnoreTangentFlip=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816832"></a>

## FbxMesh::FillMeshEdgeTable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 844 · prototype

```
void FbxMesh::FillMeshEdgeTable(FbxArray<int> & pTable,int * pValue,void (* FillFct)(FbxArray<int> & pTable,int pIndex,int * pValue))
```

Реализация для этой записи пока не установлена.

<a id="sym-1816833"></a>

## FbxMesh::ComputeNormalsPerCtrlPoint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 845 · prototype

```
void FbxMesh::ComputeNormalsPerCtrlPoint(FbxArray<VertexNormalInfo> & lNormalInfo,bool pCW=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816834"></a>

## FbxMesh::ComputeNormalsPerPolygonVertex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 846 · prototype

```
void FbxMesh::ComputeNormalsPerPolygonVertex(FbxArray<VertexNormalInfo> & lNormalInfo,bool pCW=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816835"></a>

## FbxMesh::GenerateNormalsByCtrlPoint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 847 · prototype

```
void FbxMesh::GenerateNormalsByCtrlPoint(bool pCW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1816836"></a>

## FbxMesh::GetIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxmesh.h, строка 849 · prototype

```
int FbxMesh::GetIndex(int index,int capacity) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816837"></a>

## FbxNode::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 74 · prototype

```
FbxNode::FBXSDK_OBJECT_DECLARE(FbxNode,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816838"></a>

## FbxNode::GetParent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 84 · prototype

```
FbxNode * FbxNode::GetParent()
```

Комментарий исходника

```
Get the parent node.
\return Pointer to parent node or \c NULL if the current node has no parent.
```

<a id="sym-1816839"></a>

## FbxNode::GetParent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 85 · prototype

```
const FbxNode * FbxNode::GetParent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816840"></a>

## FbxNode::AddChild

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 94 · prototype

```
bool FbxNode::AddChild(FbxNode * pNode)
```

Комментарий исходника

```
Add a child node and its underlying node tree.
\param pNode Node we want to make child of \c this.
\return \c true on success, \c false if \e pNode is \c NULL or the system is 
           unable to make the connection.
\remarks If \e pNode already has a parent, first it is removed from current parent and then
         added to this one.
```

<a id="sym-1816841"></a>

## FbxNode::RemoveChild

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 100 · prototype

```
FbxNode * FbxNode::RemoveChild(FbxNode * pNode)
```

Комментарий исходника

```
Remove the child node.
\param pNode The child node to be removed.
\return The removed child node.
```

<a id="sym-1816842"></a>

## FbxNode::GetChildCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 106 · prototype

```
int FbxNode::GetChildCount(bool pRecursive=false) const
```

Комментарий исходника

```
Get the number of children nodes.
\param pRecursive If \c true the method will also count all the descendant children.
\return Total number of children for this node.
```

<a id="sym-1816843"></a>

## FbxNode::GetChild

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 112 · prototype

```
FbxNode * FbxNode::GetChild(int pIndex)
```

Комментарий исходника

```
Get child by index.
\param pIndex The child index.
\return Child node or \c NULL if \e pIndex is out of range (i.e: < 0 or > GetChildCount()).
```

<a id="sym-1816844"></a>

## FbxNode::GetChild

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 118 · prototype

```
const FbxNode * FbxNode::GetChild(int pIndex) const
```

Комментарий исходника

```
Get child by index.
\param pIndex The child index.
\return Child node or \c NULL if \e pIndex is out of range (i.e: < 0 or > GetChildCount()).
```

<a id="sym-1816845"></a>

## FbxNode::FindChild

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 127 · prototype

```
FbxNode * FbxNode::FindChild(const char * pName,bool pRecursive=true,bool pInitial=false)
```

Комментарий исходника

```
Finds a child node by name.
\param pName Name of the searched child node.
\param pRecursive Flag to request recursive calls.
\param pInitial If set to \c true, the search compares the initial name of 
                the node (see the FbxObject class)
\return Found child node or \c NULL if no child node with this name exists.
```

<a id="sym-1816846"></a>

## FbxNode::SetTarget

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 157 · prototype

```
void FbxNode::SetTarget(FbxNode * pNode)
```

Комментарий исходника

```
The target must be part of the same scene and it cannot be itself.
\param pNode The target.
```

<a id="sym-1816847"></a>

## FbxNode::GetTarget

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 162 · prototype

```
FbxNode * FbxNode::GetTarget() const
```

Комментарий исходника

```
Get the target for this node.
\returns \c NULL if target isn't set.
```

<a id="sym-1816848"></a>

## FbxNode::SetPostTargetRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 167 · prototype

```
void FbxNode::SetPostTargetRotation(FbxVector4 pVector)
```

Комментарий исходника

```
Set rotation offset from default relative orientation to target.
\param pVector The rotation offset.
```

<a id="sym-1816849"></a>

## FbxNode::GetPostTargetRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 172 · prototype

```
FbxVector4 FbxNode::GetPostTargetRotation() const
```

Комментарий исходника

```
Get rotation offset from default relative orientation to target.
\return The rotation offset.
```

<a id="sym-1816850"></a>

## FbxNode::SetTargetUp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 177 · prototype

```
void FbxNode::SetTargetUp(FbxNode * pNode)
```

Комментарий исходника

```
The target up node must be part of the same scene and it cannot be itself.
\param pNode The target.
```

<a id="sym-1816851"></a>

## FbxNode::GetTargetUp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 182 · prototype

```
FbxNode * FbxNode::GetTargetUp() const
```

Комментарий исходника

```
Get the target up node.
\return \c NULL if the target up model isn't set.
```

<a id="sym-1816852"></a>

## FbxNode::SetTargetUpVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 187 · prototype

```
void FbxNode::SetTargetUpVector(FbxVector4 pVector)
```

Комментарий исходника

```
Set up vector offset from default relative target up vector.
\param pVector The rotation offset.
```

<a id="sym-1816853"></a>

## FbxNode::GetTargetUpVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 192 · prototype

```
FbxVector4 FbxNode::GetTargetUpVector() const
```

Комментарий исходника

```
Get up vector offset from default relative target up vector.
\return The up vector offset.
```

<a id="sym-1816854"></a>

## FbxNode::SetVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 212 · prototype

```
void FbxNode::SetVisibility(bool pIsVisible)
```

Комментарий исходника

```
Set the node Visibility value from the boolean parameter. 
\param pIsVisible Node is visible in the scene if set to \c true.
\remarks This method checks for the validity of the property before attempting to 
set its value. In fact, the exact same result can be achieved by the following code:
\code
if( Visibility.IsValid() )
{
    Visibility.Set(FbxDouble(pIsVisible));
}
\endcode

\see Visibility property.
```

<a id="sym-1816855"></a>

## FbxNode::GetVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 219 · prototype

```
bool FbxNode::GetVisibility() const
```

Комментарий исходника

```
Get the current value of the Visibility property.
\return \c false if the Visibility property value is 0.0 and \c true for any other value.
\remarks This method expects the Visibility property to exist and to be valid. If this 
         condition is not met, the returned value will be \c false.
```

<a id="sym-1816856"></a>

## FbxNode::SetShadingMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 240 · prototype

```
void FbxNode::SetShadingMode(EShadingMode pShadingMode)
```

Комментарий исходника

```
Set the shading mode.
\param pShadingMode The shading mode.
```

<a id="sym-1816857"></a>

## FbxNode::GetShadingMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 245 · prototype

```
EShadingMode FbxNode::GetShadingMode() const
```

Комментарий исходника

```
Get the shading mode.
\return The currently set shading mode.
```

<a id="sym-1816858"></a>

## FbxNode::SetNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 261 · prototype

```
FbxNodeAttribute * FbxNode::SetNodeAttribute(FbxNodeAttribute * pNodeAttribute)
```

Комментарий исходника

```
Set the node attribute.
\param pNodeAttribute Node attribute object
\return Pointer to previous node attribute object.
\c NULL if the node didn't have a node attribute or if
the new node attribute is equal to the one currently set.
\remarks A node attribute can be shared between nodes.
\remarks If this node has more than one attribute (added via the AddAttribute() method), this call
will destroy all, but the default node attribute.
```

<a id="sym-1816859"></a>

## FbxNode::GetNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 268 · prototype

```
FbxNodeAttribute * FbxNode::GetNodeAttribute()
```

Комментарий исходника

```
Get the default node attribute.
The default node attribute is the attribute that has been set by the call to SetNodeAttribute().
\return Pointer to the default node attribute or \c NULL if the node doesn't
have a node attribute.
```

<a id="sym-1816860"></a>

## FbxNode::GetNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 275 · prototype

```
const FbxNodeAttribute * FbxNode::GetNodeAttribute() const
```

Комментарий исходника

```
Get the default node attribute.
The default node attribute is the attribute that has been set by the call to SetNodeAttribute(...).
\return Pointer to the default node attribute or \c NULL if the node doesn't
have a node attribute.
```

<a id="sym-1816861"></a>

## FbxNode::GetNodeAttributeCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 278 · prototype

```
int FbxNode::GetNodeAttributeCount() const
```

Комментарий исходника

```
! Get the number of node attribute(s) connected to this node.
```

<a id="sym-1816862"></a>

## FbxNode::GetDefaultNodeAttributeIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 284 · prototype

```
int FbxNode::GetDefaultNodeAttributeIndex() const
```

Комментарий исходника

```
Get the index, in the list of connected node attributes, of the node attribute that is set
to be the default one.
\return Index of the default node attribute or \c -1 if there is no default node attribute set.
```

<a id="sym-1816863"></a>

## FbxNode::SetDefaultNodeAttributeIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 292 · prototype

```
bool FbxNode::SetDefaultNodeAttributeIndex(int pIndex,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Set index of the default node attribute.
\param pIndex Identifies which of the connected node attributes is becoming the default one.
              This value represent the connection number of the node.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if the operation succeeds or \c false if the passed index is invalid.
```

<a id="sym-1816864"></a>

## FbxNode::GetNodeAttributeByIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 298 · prototype

```
FbxNodeAttribute * FbxNode::GetNodeAttributeByIndex(int pIndex)
```

Комментарий исходника

```
Get the connected node attribute by specifying its index in the connection list.
\param pIndex The connection number of the node.
\return Pointer to corresponding node attribute or \c NULL if the index is out of range.
```

<a id="sym-1816865"></a>

## FbxNode::GetNodeAttributeByIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 304 · prototype

```
const FbxNodeAttribute * FbxNode::GetNodeAttributeByIndex(int pIndex) const
```

Комментарий исходника

```
Get the connected node attribute by specifying its index in the connection list.
\param pIndex The connection number of the node.
\return Pointer to corresponding node attribute or \c NULL if the index is out of range.
```

<a id="sym-1816866"></a>

## FbxNode::GetNodeAttributeIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 314 · prototype

```
int FbxNode::GetNodeAttributeIndex(FbxNodeAttribute * pNodeAttribute,FbxStatus * pStatus=NULL) const
```

Комментарий исходника

```
Get the connection index of the specified node attribute.
This method will do a linear search of all the connected node attributes (from the last to
the first connection) until it finds \e pNodeAttribue.
\param pNodeAttribute The pointer to the node attribute.
\param pStatus The FbxStatus object to hold error codes.
\return The connection number of the node attribute or \c -1 if pNodeAttribute is \c NULL 
or not connected to this node.
```

<a id="sym-1816867"></a>

## FbxNode::AddNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 327 · prototype

```
bool FbxNode::AddNodeAttribute(FbxNodeAttribute * pNodeAttribute,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Add the new node attribute to this node.
If no other node attribute is already set as the default one, this new node attribute is
automatically set as the default one.
\param pNodeAttribute The pointer to a node attribute.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if the operation succeeded or \c false if the operation failed.
\remarks The failing conditions for this methods are:
     - The received object pointer is \c NULL.
     - The received object is already connected to this node.
     - An internal error prevented the connection to successfully complete.
```

<a id="sym-1816868"></a>

## FbxNode::RemoveNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 333 · prototype

```
FbxNodeAttribute * FbxNode::RemoveNodeAttribute(FbxNodeAttribute * pNodeAttribute)
```

Комментарий исходника

```
Remove the node attribute from the connection list of this node.
\param pNodeAttribute The pointer to a node attribute.
\return Pointer to the removed node attribute or \c NULL if the operation failed.
```

<a id="sym-1816869"></a>

## FbxNode::RemoveNodeAttributeByIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 343 · prototype

```
FbxNodeAttribute * FbxNode::RemoveNodeAttributeByIndex(int pIndex)
```

Комментарий исходника

```
Remove the node attribute, specified by the connection index, from the connection 
list of this node.
\param pIndex Index of the node attribute.
\return Pointer to the removed node attribute or \c NULL if the operation failed.
\remarks If the specified node attribute is also the default one, its predecessor in
         the connection list will become the new default node attribute. And if there 
         are no more predecessors, the node DefaultNodeAttributeIndex is reset to -1.
```

<a id="sym-1816870"></a>

## FbxNode::GetCachedEffect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 350 · prototype

```
FbxCachedEffect * FbxNode::GetCachedEffect()
```

Комментарий исходника

```
Get the default node attribute casted to a FbxCachedEffect pointer.
\return Pointer to the cached effect object. 
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816871"></a>

## FbxNode::GetLodGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 357 · prototype

```
FbxLODGroup * FbxNode::GetLodGroup()
```

Комментарий исходника

```
Get the default node attribute casted to a FbxLODGroup pointer.
\return Pointer to the lod group object. 
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816872"></a>

## FbxNode::GetNull

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 364 · prototype

```
FbxNull * FbxNode::GetNull()
```

Комментарий исходника

```
Get the default node attribute casted to a FbxNull pointer.
\return Pointer to the null object.
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816873"></a>

## FbxNode::GetMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 371 · prototype

```
FbxMarker * FbxNode::GetMarker()
```

Комментарий исходника

```
Get the node attribute casted to a FbxMarker pointer.
\return Pointer to the marker object.
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816874"></a>

## FbxNode::GetSkeleton

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 378 · prototype

```
FbxSkeleton * FbxNode::GetSkeleton()
```

Комментарий исходника

```
Get the node attribute casted to a FbxSkeleton pointer.
\return Pointer to the skeleton object.
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816875"></a>

## FbxNode::GetGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 396 · prototype

```
FbxGeometry * FbxNode::GetGeometry()
```

Комментарий исходника

```
Get the node attribute casted to a FbxGeometry pointer.
\return Pointer to the geometry object.
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
\remarks For this method to succeed, the node attribute's GetAttributeType() must returns one of the 
         following:
         - FbxNodeAttribute::eMesh
         - FbxNodeAttribute::eNurbs
         - FbxNodeAttribute::eNurbsSurface
         - FbxNodeAttribute::ePatch
         - FbxNodeAttribute::eNurbsCurve
         - FbxNodeAttribute::eBoundary
         - FbxNodeAttribute::eTrimNurbsSurface
         - FbxNodeAttribute::eSubDiv
         - FbxNodeAttribute::eLine
```

<a id="sym-1816876"></a>

## FbxNode::GetMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 406 · prototype

```
FbxMesh * FbxNode::GetMesh()
```

Комментарий исходника

```
Get the node attribute casted to a FbxMesh pointer.
\return Pointer to the mesh object.
\remarks This method will try to process the default node attribute first. If it cannot
         find it, it will scan the list of connected node attributes and get the first
         object that is a FbxNodeAttribute::eMesh.
\remarks If the above search failed to get a valid pointer or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816877"></a>

## FbxNode::GetNurbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 416 · prototype

```
FbxNurbs * FbxNode::GetNurbs()
```

Комментарий исходника

```
Get the node attribute casted to a FbxNurbs pointer.
\return Pointer to the nurb object.
\remarks This method will try to process the default node attribute first. If it cannot
         find it, it will scan the list of connected node attributes and get the first
         object that is a FbxNodeAttribute::eNurbs.
\remarks If the above search failed to get a valid pointer or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816878"></a>

## FbxNode::GetNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 426 · prototype

```
FbxNurbsSurface * FbxNode::GetNurbsSurface()
```

Комментарий исходника

```
Get the node attribute casted to a FbxNurbsSurface pointer.
\return Pointer to the nurbs surface object.
\remarks This method will try to process the default node attribute first. If it cannot
         find it, it will scan the list of connected node attributes and get the first
         object that is a FbxNodeAttribute::eNurbsSurface.
\remarks If the above search failed to get a valid pointer or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816879"></a>

## FbxNode::GetNurbsCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 436 · prototype

```
FbxNurbsCurve * FbxNode::GetNurbsCurve()
```

Комментарий исходника

```
Get the node attribute casted to a FbxNurbsCurve pointer.
\return Pointer to the nurbs curve object.
\remarks This method will try to process the default node attribute first. If it cannot
         find it, it will scan the list of connected node attributes and get the first
         object that is a FbxNodeAttribute::eNurbsCurve.
\remarks If the above search failed to get a valid pointer or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816880"></a>

## FbxNode::GetLine

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 446 · prototype

```
FbxLine * FbxNode::GetLine()
```

Комментарий исходника

```
Get the node attribute casted to a FbxLine pointer.
\return Pointer to the line object.
\remarks This method will try to process the default node attribute first. If it cannot
         find it, it will scan the list of connected node attributes and get the first
         object that is a FbxNodeAttribute::eLine.
\remarks If the above search failed to get a valid pointer or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816881"></a>

## FbxNode::GetTrimNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 456 · prototype

```
FbxTrimNurbsSurface * FbxNode::GetTrimNurbsSurface()
```

Комментарий исходника

```
Get the node attribute casted to a FbxTrimNurbsSurface pointer.
\return Pointer to the trim nurbs surface object.
\remarks This method will try to process the default node attribute first. If it cannot
         find it, it will scan the list of connected node attributes and get the first
         object that is a FbxNodeAttribute::eTrimNurbsSurface.
\remarks If the above search failed to get a valid pointer or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816882"></a>

## FbxNode::GetSubdiv

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 466 · prototype

```
FbxSubDiv * FbxNode::GetSubdiv()
```

Комментарий исходника

```
Get the node attribute casted to a FbxSubDiv pointer.
\return Pointer to the subdivision surface object.
\remarks This method will try to process the default node attribute first. If it cannot
         find it, it will scan the list of connected node attributes and get the first
         object that is a FbxNodeAttribute::eSubDiv.
\remarks If the above search failed to get a valid pointer or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816883"></a>

## FbxNode::GetPatch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 476 · prototype

```
FbxPatch * FbxNode::GetPatch()
```

Комментарий исходника

```
Get the node attribute casted to a FbxPatch pointer.
\return Pointer to the patch object.
\remarks This method will try to process the default node attribute first. If it cannot
         find it, it will scan the list of connected node attributes and get the first
         object that is a FbxNodeAttribute::ePatch.
\remarks If the above search failed to get a valid pointer or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816884"></a>

## FbxNode::GetCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 483 · prototype

```
FbxCamera * FbxNode::GetCamera()
```

Комментарий исходника

```
Get the node attribute casted to a FbxCamera pointer.
\return Pointer to the camera object.
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816885"></a>

## FbxNode::GetCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 484 · prototype

```
const FbxCamera * FbxNode::GetCamera() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816886"></a>

## FbxNode::GetCameraStereo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 491 · prototype

```
FbxCameraStereo * FbxNode::GetCameraStereo()
```

Комментарий исходника

```
Get the node attribute casted to a FbxCameraStereo pointer.
\return Pointer to the stereo camera object.
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816887"></a>

## FbxNode::GetCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 498 · prototype

```
FbxCameraSwitcher * FbxNode::GetCameraSwitcher()
```

Комментарий исходника

```
Get the node attribute casted to a FbxCameraSwitcher pointer.
\return Pointer to the camera switcher object.
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816888"></a>

## FbxNode::GetLight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 505 · prototype

```
FbxLight * FbxNode::GetLight()
```

Комментарий исходника

```
Get the node attribute casted to a FbxLight pointer.
\return Pointer to the light object.
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816889"></a>

## FbxNode::GetLight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 506 · prototype

```
const FbxLight * FbxNode::GetLight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1816890"></a>

## FbxNode::GetOpticalReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 513 · prototype

```
FbxOpticalReference * FbxNode::GetOpticalReference()
```

Комментарий исходника

```
Get the node attribute casted to a FbxOpticalReference pointer.
\return Pointer to the optical reference object.
\remarks If the type cast failed because there is not default node attribute set or it cannot
         be successfully casted, this method will return \c NULL.
```

<a id="sym-1816891"></a>

## FbxNode::SetTransformationInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 529 · prototype

```
void FbxNode::SetTransformationInheritType(FbxTransform::EInheritType pInheritType)
```

Комментарий исходника

```
Sets how child transforms are inherited from parent transforms.
\param pInheritType One of the following values eInheritRrSs, eInheritRSrs or eInheritRrs
```

<a id="sym-1816892"></a>

## FbxNode::GetTransformationInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 532 · prototype

```
void FbxNode::GetTransformationInheritType(FbxTransform::EInheritType & pInheritType) const
```

Комментарий исходника

```
! Get transformation inherit type.
```

<a id="sym-1816893"></a>

## FbxNode::SetPivotState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 671 · prototype

```
void FbxNode::SetPivotState(EPivotSet pPivotSet,EPivotState pPivotState)
```

Комментарий исходника

```
Change the state of the pivot context.
\param pPivotSet Specify which pivot context is manipulated.
\param pPivotState The new state of the pivot context.
```

<a id="sym-1816894"></a>

## FbxNode::GetPivotState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 679 · prototype

```
void FbxNode::GetPivotState(EPivotSet pPivotSet,EPivotState & pPivotState) const
```

Комментарий исходника

```
Get the pivot context state.
The returned value tells if this pivot context is used in the
evaluation of the node transform or not. 
\param pPivotSet Specify which pivot context is queried.
\param pPivotState The current state of the pivot set.
```

<a id="sym-1816895"></a>

## FbxNode::SetRotationOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 686 · prototype

```
void FbxNode::SetRotationOrder(EPivotSet pPivotSet,EFbxRotationOrder pRotationOrder)
```

Комментарий исходника

```
Set rotation space
Determine the rotation space (Euler or Spheric) and the rotation order.
\param pPivotSet Specify which pivot context is manipulated.
\param pRotationOrder The new value for the pivot rotation order.
```

<a id="sym-1816896"></a>

## FbxNode::GetRotationOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 692 · prototype

```
void FbxNode::GetRotationOrder(EPivotSet pPivotSet,EFbxRotationOrder & pRotationOrder) const
```

Комментарий исходника

```
Get rotation order
\param pPivotSet Specify which pivot context is queried.
\param pRotationOrder The current value of the pivot rotation order.
```

<a id="sym-1816897"></a>

## FbxNode::SetUseRotationSpaceForLimitOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 703 · prototype

```
void FbxNode::SetUseRotationSpaceForLimitOnly(EPivotSet pPivotSet,bool pUseForLimitOnly)
```

Комментарий исходника

```
Set rotation space for limit only.
\param pPivotSet Specify which pivot context is manipulated.
\param pUseForLimitOnly When set to \c true, the current rotation space 
                        (set with SetRotationOrder) define the rotation space for 
                        the limit only; leaving the rotation animation in 
                        Euler XYZ space. When set to \c false, the current rotation
                        space defines the rotation space for both the limits and the 
                        rotation animation data.
```

<a id="sym-1816898"></a>

## FbxNode::GetUseRotationSpaceForLimitOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 709 · prototype

```
bool FbxNode::GetUseRotationSpaceForLimitOnly(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get rotation space for limit only.
\param pPivotSet Specify which pivot context is queried.
\return The current rotation space limit flag value.
```

<a id="sym-1816899"></a>

## FbxNode::SetRotationActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 716 · prototype

```
void FbxNode::SetRotationActive(bool pVal)
```

Комментарий исходника

```
Set the RotationActive state.
\param pVal The new state of the property.
\remarks When this flag is set to false, the RotationOrder, the Pre/Post rotation values
         and the rotation limits should be ignored.
```

<a id="sym-1816900"></a>

## FbxNode::GetRotationActive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 721 · prototype

```
bool FbxNode::GetRotationActive() const
```

Комментарий исходника

```
Get the RotationActive state.
\return The value of the RotationActive flag.
```

<a id="sym-1816901"></a>

## FbxNode::SetQuaternionInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 729 · prototype

```
void FbxNode::SetQuaternionInterpolation(EPivotSet pPivotSet,EFbxQuatInterpMode pQuatIterp)
```

Комментарий исходника

```
Specify which Quaternion interpolation mode is used on the pivot context.
\param pPivotSet Specify which pivot context is manipulated.
\param pQuatIterp  The new value.
\remarks When the \e pPivotSet is eSourcePivot, this method also updates the value of the 
         QuaternionInterpolate property.
```

<a id="sym-1816902"></a>

## FbxNode::GetQuaternionInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 735 · prototype

```
EFbxQuatInterpMode FbxNode::GetQuaternionInterpolation(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get the Quaternion interpolation mode of the pivot context.
\param pPivotSet Specify which pivot context is queried.
\return The current mode set on the pivot context.
```

<a id="sym-1816903"></a>

## FbxNode::SetRotationStiffness

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 745 · prototype

```
void FbxNode::SetRotationStiffness(FbxVector4 pRotationStiffness)
```

Комментарий исходника

```
Set the rotation stiffness.
The stiffness attribute is used by IK solvers to generate a resistance
to a joint motion. The higher the stiffness the less it will rotate.
Stiffness works in a relative sense: it determines the willingness of
this joint to rotate with respect to the other joint in the IK chain.
\param pRotationStiffness The rotation stiffness values are limited to
the range [0, 100].
```

<a id="sym-1816904"></a>

## FbxNode::GetRotationStiffness

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 750 · prototype

```
FbxVector4 FbxNode::GetRotationStiffness() const
```

Комментарий исходника

```
Get the rotation stiffness
\return The currently set rotation stiffness values.
```

<a id="sym-1816905"></a>

## FbxNode::SetMinDampRange

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 760 · prototype

```
void FbxNode::SetMinDampRange(FbxVector4 pMinDampRange)
```

Комментарий исходника

```
Set the minimum damp range angles.
This attributes apply resistance to a joint rotation as it approaches the
lower boundary of its rotation limits. This functionality allows joint
motion to slow down smoothly until the joint reaches its rotation limits
instead of stopping abruptly. The MinDampRange specifies when the
deceleration should start.
\param pMinDampRange Angle, in degrees, where deceleration should start
```

<a id="sym-1816906"></a>

## FbxNode::GetMinDampRange

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 765 · prototype

```
FbxVector4 FbxNode::GetMinDampRange() const
```

Комментарий исходника

```
Get the minimum damp range angles
\return The currently set minimum damp range angles.
```

<a id="sym-1816907"></a>

## FbxNode::SetMaxDampRange

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 775 · prototype

```
void FbxNode::SetMaxDampRange(FbxVector4 pMaxDampRange)
```

Комментарий исходника

```
Set the maximum damp range angles.
This attributes apply resistance to a joint rotation as it approaches the
upper boundary of its rotation limits. This functionality allows joint
motion to slow down smoothly until the joint reaches its rotation limits
instead of stopping abruptly. The MaxDampRange specifies when the
deceleration should start.
\param pMaxDampRange Angle, in degrees, where deceleration should start
```

<a id="sym-1816908"></a>

## FbxNode::GetMaxDampRange

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 780 · prototype

```
FbxVector4 FbxNode::GetMaxDampRange() const
```

Комментарий исходника

```
Get the maximum damp range angles
\return The currently set maximum damp range angles.
```

<a id="sym-1816909"></a>

## FbxNode::SetMinDampStrength

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 790 · prototype

```
void FbxNode::SetMinDampStrength(FbxVector4 pMinDampStrength)
```

Комментарий исходника

```
Set the minimum damp strength.
This attributes apply resistance to a joint rotation as it approaches the
lower boundary of its rotation limits. This functionality allows joint
motion to slow down smoothly until the joint reaches its rotation limits
instead of stopping abruptly. The MinDampStrength defines the
rate of deceleration.
\param pMinDampStrength Values are limited to the range [0, 100].
```

<a id="sym-1816910"></a>

## FbxNode::GetMinDampStrength

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 795 · prototype

```
FbxVector4 FbxNode::GetMinDampStrength() const
```

Комментарий исходника

```
Get the minimum damp strength
\return The currently set minimum damp strength values.
```

<a id="sym-1816911"></a>

## FbxNode::SetMaxDampStrength

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 805 · prototype

```
void FbxNode::SetMaxDampStrength(FbxVector4 pMaxDampStrength)
```

Комментарий исходника

```
Set the maximum damp strength.
This attributes apply resistance to a joint rotation as it approaches the
upper boundary of its rotation limits. This functionality allows joint
motion to slow down smoothly until the joint reaches its rotation limits
instead of stopping abruptly. The MaxDampStrength defines the
rate of deceleration.
\param pMaxDampStrength Values are limited to the range [0, 100].
```

<a id="sym-1816912"></a>

## FbxNode::GetMaxDampStrength

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 810 · prototype

```
FbxVector4 FbxNode::GetMaxDampStrength() const
```

Комментарий исходника

```
Get the maximum damp strength
\return The currently set maximum damp strength values.
```

<a id="sym-1816913"></a>

## FbxNode::SetPreferedAngle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 817 · prototype

```
void FbxNode::SetPreferedAngle(FbxVector4 pPreferedAngle)
```

Комментарий исходника

```
Set the preferred angle.
The preferredAngle attribute defines the initial joint configuration used
by a single chain IK solver to calculate the inverse kinematic solution.
\param pPreferedAngle Angle in degrees
```

<a id="sym-1816914"></a>

## FbxNode::GetPreferedAngle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 822 · prototype

```
FbxVector4 FbxNode::GetPreferedAngle() const
```

Комментарий исходника

```
Get the preferred angle
\return The currently set preferred angle.
```

<a id="sym-1816915"></a>

## FbxNode::SetRotationOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 829 · prototype

```
void FbxNode::SetRotationOffset(EPivotSet pPivotSet,FbxVector4 pVector)
```

Комментарий исходника

```
Set a translation offset for the rotation pivot.
The translation offset is in coordinates relative to the node's origin.
\param pPivotSet Specify which pivot set to modify.
\param pVector The X,Y and Z translation values (the 4th component of the FbxVector4 is ignored).
```

<a id="sym-1816916"></a>

## FbxNode::GetRotationOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 836 · prototype

```
const FbxVector4 & FbxNode::GetRotationOffset(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get the translation offset for the rotation pivot.
The translation offset is in coordinates relative to the node's origin.
\param pPivotSet Specify which pivot set to to query the value.
\return The X, Y and Z translation offset values (the 4th component of the FbxVector4 is always 1).
```

<a id="sym-1816917"></a>

## FbxNode::SetRotationPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 844 · prototype

```
void FbxNode::SetRotationPivot(EPivotSet pPivotSet,FbxVector4 pVector)
```

Комментарий исходника

```
Set rotation pivot.
The rotation pivot is the center of rotation in coordinates relative to
the node's origin.
\param pPivotSet Specify which pivot set to modify.
\param pVector The new position of the rotation pivot (the 4th component of the FbxVector4 is ignored).
```

<a id="sym-1816918"></a>

## FbxNode::GetRotationPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 852 · prototype

```
const FbxVector4 & FbxNode::GetRotationPivot(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get rotation pivot.
The rotation pivot is the center of rotation in coordinates relative to
the node's origin.
\param pPivotSet Specify which pivot set to query.
\return The current position of the rotation pivot (the 4th component of the FbxVector4 is always 1).
```

<a id="sym-1816919"></a>

## FbxNode::SetPreRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 860 · prototype

```
void FbxNode::SetPreRotation(EPivotSet pPivotSet,FbxVector4 pVector)
```

Комментарий исходника

```
Set pre-rotation in Euler angles.
The pre-rotation is the rotation applied to the node before
rotation animation data.
\param pPivotSet Specify which pivot set to modify.
\param pVector The X,Y,Z rotation values to set (the 4th component of the FbxVector4 is ignored).
```

<a id="sym-1816920"></a>

## FbxNode::GetPreRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 868 · prototype

```
const FbxVector4 & FbxNode::GetPreRotation(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get pre-rotation in Euler angles.
The pre-rotation is the rotation applied to the node before
rotation animation data.
\param pPivotSet Specify which pivot set to query.
\return The X,Y and Z rotation values (the 4th component of the FbxVector4 is always 1).
```

<a id="sym-1816921"></a>

## FbxNode::SetPostRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 876 · prototype

```
void FbxNode::SetPostRotation(EPivotSet pPivotSet,FbxVector4 pVector)
```

Комментарий исходника

```
Set post-rotation in Euler angles.
The post-rotation is the rotation applied to the node after the
rotation animation data.
\param pPivotSet Specify which pivot set to modify.
\param pVector The X,Y,Z rotation values to set (the 4th component of the FbxVector4 is ignored).
```

<a id="sym-1816922"></a>

## FbxNode::GetPostRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 884 · prototype

```
const FbxVector4 & FbxNode::GetPostRotation(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get post-rotation in Euler angles.
The post-rotation is the rotation applied to the node after the
rotation animation data.
\param pPivotSet Specify which pivot set to query.
\return The X,Y and Z rotation values (the 4th component of the FbxVector4 is always 1).
```

<a id="sym-1816923"></a>

## FbxNode::SetScalingOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 891 · prototype

```
void FbxNode::SetScalingOffset(EPivotSet pPivotSet,FbxVector4 pVector)
```

Комментарий исходника

```
Set a translation offset for the scaling pivot.
The translation offset is in coordinates relative to the node's origin.
\param pPivotSet Specify which pivot set to modify.
\param pVector The X,Y and Z translation values (the 4th component of the FbxVector4 is ignored).
```

<a id="sym-1816924"></a>

## FbxNode::GetScalingOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 898 · prototype

```
const FbxVector4 & FbxNode::GetScalingOffset(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get the translation offset for the scaling pivot.
The translation offset is in coordinates relative to the node's origin.
\param pPivotSet Specify which pivot set to query the value.
\return The X, Y and Z translation offset values (the 4th component of the FbxVector4 is always 1).
```

<a id="sym-1816925"></a>

## FbxNode::SetScalingPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 906 · prototype

```
void FbxNode::SetScalingPivot(EPivotSet pPivotSet,FbxVector4 pVector)
```

Комментарий исходника

```
Set scaling pivot.
The scaling pivot is the center of scaling in coordinates relative to
the node's origin.
\param pPivotSet Specify which pivot set to modify.
\param pVector The new position of the scaling pivot (the 4th component of the FbxVector4 is ignored).
```

<a id="sym-1816926"></a>

## FbxNode::GetScalingPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 914 · prototype

```
const FbxVector4 & FbxNode::GetScalingPivot(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get scaling pivot.
The scaling pivot is the center of scaling in coordinates relative to
the node's origin.
\param pPivotSet Specify which pivot set to query.
\return The current position of the rotation pivot (the 4th component of the FbxVector4 is always 1).
```

<a id="sym-1816927"></a>

## FbxNode::SetGeometricTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 924 · prototype

```
void FbxNode::SetGeometricTranslation(EPivotSet pPivotSet,FbxVector4 pVector)
```

Комментарий исходника

```
Set geometric translation
The geometric translation is a local translation that is applied
to a node attribute only. This translation is applied to the node attribute
after the node transformations. This translation is not inherited across the
node hierarchy.
\param pPivotSet Specify which pivot set to modify.
\param pVector The X, Y, and Z translation values (the 4th component of the FbxVector4 is ignored).
```

<a id="sym-1816928"></a>

## FbxNode::GetGeometricTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 930 · prototype

```
FbxVector4 FbxNode::GetGeometricTranslation(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get geometric translation
\param pPivotSet Specify which pivot set to query.
\return The current geometric translation (the 4th component of the FbxVector4 is always 1).
```

<a id="sym-1816929"></a>

## FbxNode::SetGeometricRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 940 · prototype

```
void FbxNode::SetGeometricRotation(EPivotSet pPivotSet,FbxVector4 pVector)
```

Комментарий исходника

```
Set geometric rotation
The geometric rotation is a local rotation that is applied
to a node attribute only. This rotation is applied to the node attribute
after the node transformations. This rotation is not inherited across the
node hierarchy.
\param pPivotSet Specify which pivot set to modify.
\param pVector The X,Y and Z rotation values (the 4th component of the FbxVector4 is ignored).
```

<a id="sym-1816930"></a>

## FbxNode::GetGeometricRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 946 · prototype

```
FbxVector4 FbxNode::GetGeometricRotation(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get geometric rotation
\param pPivotSet Specify which pivot set to query.
\return The current geometric rotation (the 4th component of the FbxVector4 is always 1).
```

<a id="sym-1816931"></a>

## FbxNode::SetGeometricScaling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 956 · prototype

```
void FbxNode::SetGeometricScaling(EPivotSet pPivotSet,FbxVector4 pVector)
```

Комментарий исходника

```
Set geometric scaling
The geometric scaling is a local scaling that is applied
to a node attribute only. This scaling is applied to the node attribute
after the node transformations. This scaling is not inherited across the
node hierarchy.
\param pPivotSet Specify which pivot set to modify.
\param pVector The X,Y and Z scale values (the 4th component of the FbxVector4 is ignored).
```

<a id="sym-1816932"></a>

## FbxNode::GetGeometricScaling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 962 · prototype

```
FbxVector4 FbxNode::GetGeometricScaling(EPivotSet pPivotSet) const
```

Комментарий исходника

```
Get geometric scaling
\param pPivotSet Specify which pivot set to query.
\return The current geometric scaling (the 4th component of the FbxVector4 is always 1).
```

<a id="sym-1816933"></a>

## FbxNode::ResetPivotSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 970 · prototype

```
void FbxNode::ResetPivotSet(FbxNode::EPivotSet pPivotSet)
```

Комментарий исходника

```
Reset a pivot set to the default pivot context.
If the node has a geometry, reset the geometry's pivot to the identity matrix.
\param pPivotSet Pivot set to reset.
\remarks The default pivot context is a context with all the vector attributes
         set to (0,0,0) except the GeometricScaling attribute that is reset to (1,1,1).
```

<a id="sym-1816934"></a>

## FbxNode::ConvertPivotAnimationRecursive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1000 · prototype

```
void FbxNode::ConvertPivotAnimationRecursive(FbxAnimStack * pAnimStack,EPivotSet pConversionTarget,double pFrameRate,bool pKeyReduce=true)
```

Комментарий исходника

```
Fully supports all the attributes defined in the pivot sets and can process animation data defined on different animation
stacks. 
\param pAnimStack The animation stack on which the conversion will take place. If equals \c NULL, convert the animation on all the animation stacks.
\param pConversionTarget If set to EPivotSet::eDestinationPivot,
                         convert animation data from the EPivotSet::eSourcePivot pivot context
                         to the EPivotSet::eDestinationPivot pivot context. Otherwise, the
                         conversion is computed the other way around.
\param pFrameRate Resampling frame rate in frames per second.
\param pKeyReduce Apply or skip key reducing filter.
\remarks Due to the intrinsic properties of the mathematical operations performed,
         sometimes, it is necessary to resample animation curves to maintain the accurate
         conversion. When this resampling is required, the method will use the \e pFrameRate
         value to specify the number of samples. To avoid a huge number of keys in the animation
         curves, a constant key reducer filter (FbxKFCurveFilterConstantKeyReducer) is 
         automatically applied to all the affected curves to remove as much consecutive keys 
         that have the same value. This filter is private and its settings cannot be changed.
         It is possible that, after the filtering pass, the animations curves do not contain keys
         anymore. This is a normal result and does not affect the overall results.
\note    Although it is possible to call this method several times with a different
         AnimStack name, users must be aware that some pivot computation can irreversibly
         modify the geometric nodes with a cumulative effect of the \e GeometricTranslation, 
         \e GeometricRotation and \e GeometricScaling which will produce undesirable results. It is recommended
         to call ConvertPivotAnimationRecursive with \p pAnimStackName = NULL and let the method convert 
         the animation on all the Anim stacks at once. 
         In the case when there are no geometric nodes in the scene tree, specifying the animation stack
         is safe and somewhat faster.
         If any transform limits are active, they are applied during the conversion and disabled.
```

<a id="sym-1816935"></a>

## FbxNode::ResetPivotSetAndConvertAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1015 · prototype

```
void FbxNode::ResetPivotSetAndConvertAnimation(double pFrameRate=30.0,bool pKeyReduce=false,bool pToNodeCenter=true,bool pForceResetLimits=false)
```

Комментарий исходника

```
Reset all the pivot sets to the default pivot context and convert the animation.
\param pFrameRate Resampling frame rate in frames per second.
\param pKeyReduce Apply or skip key reducing filter.
\param pToNodeCenter: Reset pivots to node center if \c true, or retain pivot places if \c false.
\param pForceResetLimits  If \c true, this flag will reset all the Translation, Rotation and Scaling 
                          limits and clears the enabled flags.
\remarks The resulting animation will be visually equivalent and all the pivots will be cleared.
         The conversion is performed on all animation stacks.
\remarks Will recursively convert the animation of all the children nodes.
\remarks The \e pForceResetLimits flag has a destructive behavior and should be used only in very 
         limited cases where the values of the limits are not required after the call to this method.
\remarks Currently, this function just works under RSrs inherit type if pToNodeCenter is set to \c false.
```

<a id="sym-1816936"></a>

## FbxNode::SetRotationPivotAsCenterRecursive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1020 · prototype

```
void FbxNode::SetRotationPivotAsCenterRecursive(FbxVector4 pParentGeometricOffset=FbxVector4 ())
```

Комментарий исходника

```
Set rotation pivot as node center recursively
\param pParentGeometricOffset Offset vector to be applied.
```

<a id="sym-1816937"></a>

## FbxNode::GetAnimationEvaluator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1029 · prototype

```
FbxAnimEvaluator * FbxNode::GetAnimationEvaluator() const
```

Комментарий исходника

```
Retrieve the proper animation evaluator to use for this node.
\return If the object has no scene, returns the default evaluator, otherwise the object's scene evaluator.
```

<a id="sym-1816938"></a>

## FbxNode::EvaluateGlobalTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1039 · prototype

```
FbxAMatrix & FbxNode::EvaluateGlobalTransform(FbxTime pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Returns this node's global transformation matrix at the specified time. The node's translation, rotation and scaling limits are taken into consideration.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account
\param pApplyTarget Applies the necessary transform to align into the target node
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The resulting global transform of the specified node at the specified time.
\remarks This function is the equivalent of calling Scene->GetEvaluator()->GetNodeGlobalTransform().
```

<a id="sym-1816939"></a>

## FbxNode::EvaluateLocalTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1052 · prototype

```
FbxAMatrix & FbxNode::EvaluateLocalTransform(FbxTime pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Returns this node's local transformation matrix at the specified time. The node's translation, rotation and scaling limits are taken into consideration.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account
\param pApplyTarget Applies the necessary transform to align into the target node
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The resulting local transform of the specified node for the specified time.
\remarks The local transform matrix is calculated in this way: ParentGlobal.Inverse * Global, all transforms such as pre/post rotation are taken into consideration.
This will return a different value than LclTranslation, LclRotation and LclScaling at the specified time. To evaluate these properties separately
without taking pre/post rotation, pivots and offsets into consideration, please use GetNodeLocalTranslation(), GetNodeLocalRotation() and GetNodeLocalScaling().
This function is the equivalent of calling Scene->GetEvaluator()->GetNodeLocalTransform().
```

<a id="sym-1816940"></a>

## FbxNode::EvaluateLocalTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1063 · prototype

```
FbxVector4 & FbxNode::EvaluateLocalTranslation(FbxTime pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Returns this node's LclTranslation property at the specified time.
No pivot, offsets, or any other transform is taken into consideration. The translation limit is applied.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account
\param pApplyTarget Applies the necessary transform to align into the target node
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The resulting value of LclTranslation property of the specified node at the specified time.
\remarks This function is the equivalent of calling Scene->GetEvaluator()->GetNodeLocalTranslation().
```

<a id="sym-1816941"></a>

## FbxNode::EvaluateLocalRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1074 · prototype

```
FbxVector4 & FbxNode::EvaluateLocalRotation(FbxTime pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Returns this node's LclRotation property at the specified time.
No pre/post rotation, rotation pivot, rotation offset or any other transform is taken into consideration. The rotation limit is applied.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account
\param pApplyTarget Applies the necessary transform to align into the target node
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The resulting value of LclRotation property of the specified node at the specified time.
\remarks This function is the equivalent of calling Scene->GetEvaluator()->GetNodeLocalRotation().
```

<a id="sym-1816942"></a>

## FbxNode::EvaluateLocalScaling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1085 · prototype

```
FbxVector4 & FbxNode::EvaluateLocalScaling(FbxTime pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Returns this node's LclScaling property at the specified time.
No scaling pivot, scaling offset or any other transform is taken into consideration. The scaling limit is applied.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account
\param pApplyTarget Applies the necessary transform to align into the target node
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The resulting value of LclScaling property of the specified node at the specified time.
\remarks This function is the equivalent of calling Scene->GetEvaluator()->GetNodeLocalScaling().
```

<a id="sym-1816943"></a>

## FbxNode::EvaluateGlobalBoundingBoxMinMaxCenter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1094 · prototype

```
bool FbxNode::EvaluateGlobalBoundingBoxMinMaxCenter(FbxVector4 & pBBoxMin,FbxVector4 & pBBoxMax,FbxVector4 & pBBoxCenter,const FbxTime & pTime=FBXSDK_TIME_INFINITE)
```

Комментарий исходника

```
Compute the node's bounding box and its center in global coordinates.
\param pBBoxMin The minimum value of the bounding box upon successful return.
\param pBBoxMax The maximum value of the bounding box upon successful return.
\param pBBoxCenter The center value of the bounding box upon successful return.
\param pTime If different from FBXSDK_TIME_INFINITE, time used to compute the bounding box for deformed geometry.
\return \c true if successful, otherwise \c false.
\remark If geometry have been unloaded from memory, their bounding box cannot be calculated and will use any value set previously.
```

<a id="sym-1816944"></a>

## FbxNode::EvaluateRayIntersectionPoint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1104 · prototype

```
bool FbxNode::EvaluateRayIntersectionPoint(FbxVector4 & pOut,const FbxVector4 & pRayOrigin,const FbxVector4 & pRayDir,bool pCulling=false,const FbxTime & pTime=FBXSDK_TIME_INFINITE)
```

Комментарий исходника

```
Compute closest ray intersection point with mesh attributes of this node (triangle meshes only!).
\param pOut The closest intersection point from pRayOrigin location in pRayDir direction. Variable is unchanged if return value is \c false.
\param pRayOrigin The origin location to cast the ray from.
\param pRayDir The direction the cast ray to test mesh triangles from.
\param pCulling If \c true, only test triangles that are front facing, otherwise test both sides.
\param pTime The time to use to evaluate mesh deformations.
\return \c true if a triangle intersect with the ray, otherwise \c false.
\remark This function will automatically fail if the node's meshes are not triangulated.
```

<a id="sym-1816945"></a>

## FbxNode::GetCharacterLinkCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1114 · prototype

```
int FbxNode::GetCharacterLinkCount() const
```

Комментарий исходника

```
Get number of character links.
\return The number of character links.
```

<a id="sym-1816946"></a>

## FbxNode::GetCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1128 · prototype

```
bool FbxNode::GetCharacterLink(int pIndex,FbxCharacter ** pCharacter,int * pCharacterLinkType,int * pNodeId,int * pNodeSubId)
```

Комментарий исходника

```
Get character link at given index.
\param pIndex Index of character link.
\param pCharacter Pointer to receive linked character if function succeeds.
\param pCharacterLinkType Pointer to receive character link type if function succeeds,
                          cast to \c FbxCharacterLink::Type.
\param pNodeId Pointer to receive the node ID if function succeeds. This ID should be casted 
               to \c FbxCharacter::ENodeId type when the character link type is \c eCharacterLink or
               \c eControlSetLink  else to the \c FbxEffector::ENodeId type if the character link type is 
               \c eControlSetEffector or \c eControlSetEffectorAux.
\param pNodeSubId For internal use.
\return \c false if the index is out of range or any of the pointer arguments is NULL.
```

<a id="sym-1816947"></a>

## FbxNode::FindCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1141 · prototype

```
int FbxNode::FindCharacterLink(FbxCharacter * pCharacter,int pCharacterLinkType,int pNodeId,int pNodeSubId) const
```

Комментарий исходника

```
Looks if the given character link exists on this node.
\param pCharacter Character searched.
\param pCharacterLinkType Character link type searched. Its value must be one of 
                          the \c FbxCharacterLink::Type symbols..
\param pNodeId Node ID searched. If \e pCharacterLinkType is \c eCharacterLink or \c eControlSetLink
               the \e pNodeId value is casted to the \c FbxCharacter::ENodeId type. If the \e pCharacterLinkType
		       is \c eControlSetEffector or \c eControlSetEffectorAux then the \e pNodeId is casted to the
               \c FbxEffector::ENodeId type.
\param pNodeSubId For internal use.
\return Index of found character link if it exists, -1 otherwise.
```

<a id="sym-1816948"></a>

## FbxNode::GetAnimationInterval

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1157 · prototype

```
bool FbxNode::GetAnimationInterval(FbxTimeSpan & pInterval,FbxAnimStack * pAnimStack=NULL,int pAnimLayerId=0)
```

Комментарий исходника

```
Find out start and end time of the animation curves for this node (and its children).
\param pInterval	This node's animation interval.
\param pAnimStack	Animation stack where to retrieve animation curves. 
\param pAnimLayerId	Specific animation layer on the animStack to use. 
\return \c true if the node (or its children) is animated, \c false otherwise.
\remarks If pAnimStack is left NULL, the function will try to get the first AnimStack that is connected
         to the scene. \e pAnimLayerId represent the index of the connection. For example, the call:
\code
lNode->GetAnimationInterval(span, myStack, 3);
\endcode
will scan all the animation curves of this node, and it's children, that are defined on the third 
animation layer of \c myStack.
```

<a id="sym-1816949"></a>

## FbxNode::AddMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1167 · prototype

```
int FbxNode::AddMaterial(FbxSurfaceMaterial * pMaterial)
```

Комментарий исходника

```
Add a material to this node.
\param pMaterial The material to add.
\return non-negative index of added material, or -1 on error.
```

<a id="sym-1816950"></a>

## FbxNode::RemoveMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1173 · prototype

```
bool FbxNode::RemoveMaterial(FbxSurfaceMaterial * pMaterial)
```

Комментарий исходника

```
Remove a material from this node.
\param pMaterial The material to remove.
\return true on success, false otherwise
```

<a id="sym-1816951"></a>

## FbxNode::GetMaterialCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1181 · prototype

```
int FbxNode::GetMaterialCount() const
```

Комментарий исходника

```
\return The number of materials applied to this node.
\remarks If this node has an instanced node attribute, it is possible
         to have a material applied to this node more than once. The material
         count may not reflect the distinct material count.
```

<a id="sym-1816952"></a>

## FbxNode::GetMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1187 · prototype

```
FbxSurfaceMaterial * FbxNode::GetMaterial(int pIndex) const
```

Комментарий исходника

```
Access a material on this node.
\param pIndex Valid range is [0, GetMaterialCount() - 1]
\return The pIndex-th material, or NULL if pIndex is invalid.
```

<a id="sym-1816953"></a>

## FbxNode::RemoveAllMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1191 · prototype

```
void FbxNode::RemoveAllMaterials()
```

Комментарий исходника

```
Remove all materials applied to this node.
```

<a id="sym-1816954"></a>

## FbxNode::GetMaterialIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1198 · prototype

```
int FbxNode::GetMaterialIndex(const char * pName) const
```

Комментарий исходника

```
Find an applied material with the given name.
\param pName The requested name
\return an index to a material, or -1 if no applied material
has the requested name.
```

<a id="sym-1816955"></a>

## FbxNode::Pivot::Pivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1935 · function

```
FbxNode::Pivot::Pivot()
```

AST · строки 1935–1947

```
1937 Записывает в mRotationOffset значение NULL
1938 Записывает в mRotationPivot значение NULL
1939 Записывает в mPreRotation значение NULL
1940 Записывает в mPostRotation значение NULL
1941 Записывает в mScalingOffset значение NULL
1942 Записывает в mScalingPivot значение NULL
1943 Записывает в mGeometricTranslation значение NULL
1944 Записывает в mGeometricRotation значение NULL
1945 Записывает в mGeometricScaling значение NULL
1946 Вызывает Reset()
```

<a id="sym-1816956"></a>

## FbxNode::Pivot::~Pivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1948 · function

```
FbxNode::Pivot::~Pivot()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1948–1948

```
1948 Вызывает Reset()
```

<a id="sym-1816957"></a>

## FbxNode::Pivot::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1950 · function

```
void FbxNode::Pivot::Reset()
```

AST · строки 1950–1965

```
1952 Вызывает FBX_SAFE_DELETE(mRotationOffset)
1953 Вызывает FBX_SAFE_DELETE(mRotationPivot)
1954 Вызывает FBX_SAFE_DELETE(mPreRotation)
1955 Вызывает FBX_SAFE_DELETE(mPostRotation)
1956 Вызывает FBX_SAFE_DELETE(mScalingOffset)
1957 Вызывает FBX_SAFE_DELETE(mScalingPivot)
1958 Вызывает FBX_SAFE_DELETE(mGeometricTranslation)
1959 Вызывает FBX_SAFE_DELETE(mGeometricRotation)
1960 Вызывает FBX_SAFE_DELETE(mGeometricScaling)
1961 Записывает в mRotationOrder значение eEulerXYZ
1962 Записывает в mRotationSpaceForLimitOnly значение false
1963 Записывает в mPivotState значение FbxNode::ePivotReference
1964 Записывает в mQuaternionInterpolate значение eQuatInterpOff
```

<a id="sym-1816958"></a>

## FbxNode::Pivot::GetRotationOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1967 · function

```
const FbxVector4 & FbxNode::Pivot::GetRotationOffset() const
```

Границы Ctags · строки 1967–1967

```
1967 Возвращает (mRotationOffset) ? *mRotationOffset : sZeroVector
```

<a id="sym-1816959"></a>

## FbxNode::Pivot::SetRotationOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1968 · function

```
void FbxNode::Pivot::SetRotationOffset(const FbxVector4 & pV)
```

AST · строки 1968–1982

```
1970 Если ( !mRotationOffset )
1972   Ветка препроцессора — #if defined(__GNUC__) && (__GNUC__ < 4)
1973     Записывает в mRotationOffset значение FbxNew< FbxVector4 >((FbxVector4&)pV)
1974     Ветка препроцессора — #else
1975       Записывает в mRotationOffset значение FbxNew< FbxVector4 >(pV)
1978 Иначе
1980   Записывает в *mRotationOffset значение pV
```

<a id="sym-1816960"></a>

## FbxNode::Pivot::GetRotationPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1984 · function

```
const FbxVector4 & FbxNode::Pivot::GetRotationPivot() const
```

Границы Ctags · строки 1984–1984

```
1984 Возвращает (mRotationPivot) ? *mRotationPivot : sZeroVector
```

<a id="sym-1816961"></a>

## FbxNode::Pivot::SetRotationPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 1985 · function

```
void FbxNode::Pivot::SetRotationPivot(const FbxVector4 & pV)
```

AST · строки 1985–1999

```
1987 Если ( !mRotationPivot )
1989   Ветка препроцессора — #if defined(__GNUC__) && (__GNUC__ < 4)
1990     Записывает в mRotationPivot значение FbxNew< FbxVector4 >((FbxVector4&)pV)
1991     Ветка препроцессора — #else
1992       Записывает в mRotationPivot значение FbxNew< FbxVector4 >(pV)
1995 Иначе
1997   Записывает в *mRotationPivot значение pV
```

<a id="sym-1816962"></a>

## FbxNode::Pivot::GetPreRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2001 · function

```
const FbxVector4 & FbxNode::Pivot::GetPreRotation() const
```

Границы Ctags · строки 2001–2001

```
2001 Возвращает (mPreRotation) ? *mPreRotation : sZeroVector
```

<a id="sym-1816963"></a>

## FbxNode::Pivot::SetPreRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2002 · function

```
void FbxNode::Pivot::SetPreRotation(const FbxVector4 & pV)
```

AST · строки 2002–2016

```
2004 Если ( !mPreRotation )
2006   Ветка препроцессора — #if defined(__GNUC__) && (__GNUC__ < 4)
2007     Записывает в mPreRotation значение FbxNew< FbxVector4 >((FbxVector4&)pV)
2008     Ветка препроцессора — #else
2009       Записывает в mPreRotation значение FbxNew< FbxVector4 >(pV)
2012 Иначе
2014   Записывает в *mPreRotation значение pV
```

<a id="sym-1816964"></a>

## FbxNode::Pivot::GetPostRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2018 · function

```
const FbxVector4 & FbxNode::Pivot::GetPostRotation() const
```

Границы Ctags · строки 2018–2018

```
2018 Возвращает (mPostRotation) ? *mPostRotation : sZeroVector
```

<a id="sym-1816965"></a>

## FbxNode::Pivot::SetPostRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2019 · function

```
void FbxNode::Pivot::SetPostRotation(const FbxVector4 & pV)
```

AST · строки 2019–2033

```
2021 Если ( !mPostRotation )
2023   Ветка препроцессора — #if defined(__GNUC__) && (__GNUC__ < 4)
2024     Записывает в mPostRotation значение FbxNew< FbxVector4 >((FbxVector4&)pV)
2025     Ветка препроцессора — #else
2026       Записывает в mPostRotation значение FbxNew< FbxVector4 >(pV)
2029 Иначе
2031   Записывает в *mPostRotation значение pV
```

<a id="sym-1816966"></a>

## FbxNode::Pivot::GetScalingOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2035 · function

```
const FbxVector4 & FbxNode::Pivot::GetScalingOffset() const
```

Границы Ctags · строки 2035–2035

```
2035 Возвращает (mScalingOffset) ? *mScalingOffset : sZeroVector
```

<a id="sym-1816967"></a>

## FbxNode::Pivot::SetScalingOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2036 · function

```
void FbxNode::Pivot::SetScalingOffset(const FbxVector4 & pV)
```

AST · строки 2036–2050

```
2038 Если ( !mScalingOffset )
2040   Ветка препроцессора — #if defined(__GNUC__) && (__GNUC__ < 4)
2041     Записывает в mScalingOffset значение FbxNew< FbxVector4 >((FbxVector4&)pV)
2042     Ветка препроцессора — #else
2043       Записывает в mScalingOffset значение FbxNew< FbxVector4 >(pV)
2046 Иначе
2048   Записывает в *mScalingOffset значение pV
```

<a id="sym-1816968"></a>

## FbxNode::Pivot::GetScalingPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2052 · function

```
const FbxVector4 & FbxNode::Pivot::GetScalingPivot() const
```

Границы Ctags · строки 2052–2052

```
2052 Возвращает (mScalingPivot) ? *mScalingPivot : sZeroVector
```

<a id="sym-1816969"></a>

## FbxNode::Pivot::SetScalingPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2053 · function

```
void FbxNode::Pivot::SetScalingPivot(const FbxVector4 & pV)
```

AST · строки 2053–2067

```
2055 Если ( !mScalingPivot )
2057   Ветка препроцессора — #if defined(__GNUC__) && (__GNUC__ < 4)
2058     Записывает в mScalingPivot значение FbxNew< FbxVector4 >((FbxVector4&)pV)
2059     Ветка препроцессора — #else
2060       Записывает в mScalingPivot значение FbxNew< FbxVector4 >(pV)
2063 Иначе
2065   Записывает в *mScalingPivot значение pV
```

<a id="sym-1816970"></a>

## FbxNode::Pivot::GetGeometricTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2069 · function

```
const FbxVector4 & FbxNode::Pivot::GetGeometricTranslation() const
```

Границы Ctags · строки 2069–2069

```
2069 Возвращает (mGeometricTranslation) ? *mGeometricTranslation : sZeroVector
```

<a id="sym-1816971"></a>

## FbxNode::Pivot::SetGeometricTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2070 · function

```
void FbxNode::Pivot::SetGeometricTranslation(const FbxVector4 & pV)
```

AST · строки 2070–2084

```
2072 Если ( !mGeometricTranslation )
2074   Ветка препроцессора — #if defined(__GNUC__) && (__GNUC__ < 4)
2075     Записывает в mGeometricTranslation значение FbxNew< FbxVector4 >((FbxVector4&)pV)
2076     Ветка препроцессора — #else
2077       Записывает в mGeometricTranslation значение FbxNew< FbxVector4 >(pV)
2080 Иначе
2082   Записывает в *mGeometricTranslation значение pV
```

<a id="sym-1816972"></a>

## FbxNode::Pivot::GetGeometricRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2086 · function

```
const FbxVector4 & FbxNode::Pivot::GetGeometricRotation() const
```

Границы Ctags · строки 2086–2086

```
2086 Возвращает (mGeometricRotation) ? *mGeometricRotation : sZeroVector
```

<a id="sym-1816973"></a>

## FbxNode::Pivot::SetGeometricRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2087 · function

```
void FbxNode::Pivot::SetGeometricRotation(const FbxVector4 & pV)
```

AST · строки 2087–2101

```
2089 Если ( !mGeometricRotation )
2091   Ветка препроцессора — #if defined(__GNUC__) && (__GNUC__ < 4)
2092     Записывает в mGeometricRotation значение FbxNew< FbxVector4 >((FbxVector4&)pV)
2093     Ветка препроцессора — #else
2094       Записывает в mGeometricRotation значение FbxNew< FbxVector4 >(pV)
2097 Иначе
2099   Записывает в *mGeometricRotation значение pV
```

<a id="sym-1816974"></a>

## FbxNode::Pivot::GetGeometricScaling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2103 · function

```
const FbxVector4 & FbxNode::Pivot::GetGeometricScaling() const
```

Границы Ctags · строки 2103–2103

```
2103 Возвращает (mGeometricScaling) ? *mGeometricScaling : sOneVector
```

<a id="sym-1816975"></a>

## FbxNode::Pivot::SetGeometricScaling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2104 · function

```
void FbxNode::Pivot::SetGeometricScaling(const FbxVector4 & pV)
```

AST · строки 2104–2118

```
2106 Если ( !mGeometricScaling )
2108   Ветка препроцессора — #if defined(__GNUC__) && (__GNUC__ < 4)
2109     Записывает в mGeometricScaling значение FbxNew< FbxVector4 >((FbxVector4&)pV)
2110     Ветка препроцессора — #else
2111       Записывает в mGeometricScaling значение FbxNew< FbxVector4 >(pV)
2114 Иначе
2116   Записывает в *mGeometricScaling значение pV
```

<a id="sym-1816976"></a>

## FbxNode::Pivot::GetRotationOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2120 · function

```
EFbxRotationOrder FbxNode::Pivot::GetRotationOrder() const
```

AST · строки 2120–2120

```
2120 Возвращает mRotationOrder
```

<a id="sym-1816977"></a>

## FbxNode::Pivot::SetRotationOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2121 · function

```
void FbxNode::Pivot::SetRotationOrder(EFbxRotationOrder pROrder)
```

Выполняет присваивание mRotationOrder из pROrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2121–2121

```
2121 Записывает в mRotationOrder значение pROrder
```

<a id="sym-1816978"></a>

## FbxNode::Pivot::GetRotationSpaceForLimitOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2122 · function

```
bool FbxNode::Pivot::GetRotationSpaceForLimitOnly() const
```

AST · строки 2122–2122

```
2122 Возвращает mRotationSpaceForLimitOnly
```

<a id="sym-1816979"></a>

## FbxNode::Pivot::SetRotationSpaceForLimitOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2123 · function

```
void FbxNode::Pivot::SetRotationSpaceForLimitOnly(bool pVal)
```

Выполняет присваивание mRotationSpaceForLimitOnly из pVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2123–2123

```
2123 Записывает в mRotationSpaceForLimitOnly значение pVal
```

<a id="sym-1816980"></a>

## FbxNode::Pivot::GetQuaternionInterpolate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2124 · function

```
EFbxQuatInterpMode FbxNode::Pivot::GetQuaternionInterpolate() const
```

AST · строки 2124–2124

```
2124 Возвращает mQuaternionInterpolate
```

<a id="sym-1816981"></a>

## FbxNode::Pivot::SetQuaternionInterpolate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2125 · function

```
void FbxNode::Pivot::SetQuaternionInterpolate(EFbxQuatInterpMode pVal)
```

Выполняет присваивание mQuaternionInterpolate из pVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2125–2125

```
2125 Записывает в mQuaternionInterpolate значение pVal
```

<a id="sym-1816982"></a>

## FbxNode::Pivot::GetPivotState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2126 · function

```
FbxNode::EPivotState FbxNode::Pivot::GetPivotState() const
```

AST · строки 2126–2126

```
2126 Возвращает mPivotState
```

<a id="sym-1816983"></a>

## FbxNode::Pivot::SetPivotState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2127 · function

```
void FbxNode::Pivot::SetPivotState(FbxNode::EPivotState pVal)
```

Выполняет присваивание mPivotState из pVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2127–2127

```
2127 Записывает в mPivotState значение pVal
```

<a id="sym-1816984"></a>

## FbxNode::Pivots::Pivots

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2148 · function

```
FbxNode::Pivots::Pivots()
```

AST · строки 2148–2156

```
2150 Цикл — for( int i = 0; i < 2; i++ )
2152   Записывает в mIsDefault[i] значение true
2153   Записывает в mPivotState[i] значение FbxNode::ePivotReference
2154   Записывает в mPivot[i] значение NULL
```

<a id="sym-1816985"></a>

## FbxNode::Pivots::~Pivots

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2158 · function

```
FbxNode::Pivots::~Pivots()
```

AST · строки 2158–2162

```
2160 Вызывает FbxDelete(mPivot[0])
2161 Вызывает FbxDelete(mPivot[1])
```

<a id="sym-1816986"></a>

## FbxNode::Pivots::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2164 · function

```
Pivot & FbxNode::Pivots::Get(int id)
```

Границы Ctags · строки 2164–2181

```
2166 Вызывает FBX_ASSERT(id == 0 || id == 1)
2167 Если (mPivot[id] == NULL && mIsDefault[id])
2169   Вызывает smDefaultPivot.SetPivotState(mPivotState[id])
2170   Возвращает smDefaultPivot
2173 Если (!mPivot[id])
2174   Записывает в mPivot[id] значение FbxNew< Pivot >()
2176 Вызывает FBX_ASSERT(mPivot[id] != NULL)
2177 Если (mPivot[id])
2178   Вызывает mPivot[id]->SetPivotState(mPivotState[id])
2180 Возвращает *mPivot[id]
```

<a id="sym-1816987"></a>

## FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2199 · prototype

```
FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS(RotationOffset,Pivot::sZeroVector)
```

[Одноимённые определения макроса](macros.md#macro-1535)

<a id="sym-1816988"></a>

## FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2200 · prototype

```
FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS(RotationPivot,Pivot::sZeroVector)
```

[Одноимённые определения макроса](macros.md#macro-1535)

<a id="sym-1816989"></a>

## FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2201 · prototype

```
FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS(PreRotation,Pivot::sZeroVector)
```

[Одноимённые определения макроса](macros.md#macro-1535)

<a id="sym-1816990"></a>

## FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2202 · prototype

```
FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS(PostRotation,Pivot::sZeroVector)
```

[Одноимённые определения макроса](macros.md#macro-1535)

<a id="sym-1816991"></a>

## FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2203 · prototype

```
FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS(ScalingOffset,Pivot::sZeroVector)
```

[Одноимённые определения макроса](macros.md#macro-1535)

<a id="sym-1816992"></a>

## FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2204 · prototype

```
FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS(ScalingPivot,Pivot::sZeroVector)
```

[Одноимённые определения макроса](macros.md#macro-1535)

<a id="sym-1816993"></a>

## FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2205 · prototype

```
FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS(GeometricTranslation,Pivot::sZeroVector)
```

[Одноимённые определения макроса](macros.md#macro-1535)

<a id="sym-1816994"></a>

## FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2206 · prototype

```
FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS(GeometricRotation,Pivot::sZeroVector)
```

[Одноимённые определения макроса](macros.md#macro-1535)

<a id="sym-1816995"></a>

## FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2207 · prototype

```
FbxNode::Pivots::MACRO_PIVOT_VECTOR_FCTS(GeometricScaling,Pivot::sOneVector)
```

[Одноимённые определения макроса](macros.md#macro-1535)

<a id="sym-1816996"></a>

## FbxNode::Pivots::MACRO_PIVOT_BOOL_FCTS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2224 · prototype

```
FbxNode::Pivots::MACRO_PIVOT_BOOL_FCTS(RotationSpaceForLimitOnly)
```

[Одноимённые определения макроса](macros.md#macro-1534)

<a id="sym-1816997"></a>

## FbxNode::Pivots::GetQuaternionInterpolate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2226 · function

```
EFbxQuatInterpMode FbxNode::Pivots::GetQuaternionInterpolate(int id) const
```

AST · строки 2226–2232

```
2228 Вызывает FBX_ASSERT(id == 0 || id == 1)
2229 Объявляет — Pivot* p = mPivot[id];
2230 Если (p == NULL)
2230   Записывает в p значение &smDefaultPivot
2231 Возвращает p->GetQuaternionInterpolate()
```

<a id="sym-1816998"></a>

## FbxNode::Pivots::SetQuaternionInterpolate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2234 · function

```
void FbxNode::Pivots::SetQuaternionInterpolate(int id,EFbxQuatInterpMode pV)
```

AST · строки 2234–2242

```
2236 Вызывает FBX_ASSERT(id == 0 || id == 1)
2239 Если (mIsDefault[id] && pV == eQuatInterpOff)
2239   Завершает вызов без значения
2240 Записывает в mIsDefault[id] значение false
2241 Вызывает Get(id).SetQuaternionInterpolate(pV)
```

<a id="sym-1816999"></a>

## FbxNode::Pivots::GetRotationOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2244 · function

```
EFbxRotationOrder FbxNode::Pivots::GetRotationOrder(int id) const
```

AST · строки 2244–2250

```
2246 Вызывает FBX_ASSERT(id == 0 || id == 1)
2247 Объявляет — Pivot* p = mPivot[id];
2248 Если (p == NULL)
2248   Записывает в p значение &smDefaultPivot
2249 Возвращает p->GetRotationOrder()
```

<a id="sym-1817000"></a>

## FbxNode::Pivots::SetRotationOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2252 · function

```
void FbxNode::Pivots::SetRotationOrder(int id,EFbxRotationOrder pROrder)
```

AST · строки 2252–2260

```
2254 Вызывает FBX_ASSERT(id == 0 || id == 1)
2257 Если (mIsDefault[id] && pROrder == eEulerXYZ)
2257   Завершает вызов без значения
2258 Записывает в mIsDefault[id] значение false
2259 Вызывает Get(id).SetRotationOrder(pROrder)
```

