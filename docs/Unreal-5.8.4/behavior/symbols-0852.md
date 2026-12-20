# Записи 851001–852000

[По модулям](README.md) · [Предыдущий том](symbols-0851.md) · [Следующий том](symbols-0853.md)

<a id="sym-851001"></a>

## FAvaSnapOperation::GetSnappedToLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 138 · function

```
const FVector2f & FAvaSnapOperation::GetSnappedToLocation() const
```

Границы Ctags · строки 138–141

```
140 Возвращает SnappedToLocation
```

<a id="sym-851002"></a>

## FAvaSnapOperation::GetSnapDistances

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 143 · function

```
const FVector2f & FAvaSnapOperation::GetSnapDistances() const
```

Границы Ctags · строки 143–146

```
145 Возвращает SnapDistances
```

<a id="sym-851003"></a>

## FAvaViewportWorldCoordinateConverterProvider::GetViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 18 · function

```
FVector2f FAvaViewportWorldCoordinateConverterProvider::GetViewportSize() const
```

AST · строки 18–18

```
18 Возвращает ViewportSize
```

<a id="sym-851004"></a>

## FAvaViewportWorldCoordinateConverterProvider::GetViewportViewTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 19 · function

```
FTransform FAvaViewportWorldCoordinateConverterProvider::GetViewportViewTransform() const
```

AST · строки 19–19

```
19 Возвращает ViewTransform
```

<a id="sym-851005"></a>

## FAvaViewportWorldCoordinateConverterProvider::FAvaViewportWorldCoordinateConverterProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 26 · prototype

```
FAvaViewportWorldCoordinateConverterProvider::FAvaViewportWorldCoordinateConverterProvider(const FTransform & InViewTransform,const FVector2f & InViewportSize)
```

[Разбор связанной реализации](symbols-0851.md#sym-850630)

<a id="sym-851006"></a>

## FAvaViewportWorldCoordinateConverterProviderPerspective::FAvaViewportWorldCoordinateConverterProviderPerspective

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 31 · prototype

```
FAvaViewportWorldCoordinateConverterProviderPerspective::FAvaViewportWorldCoordinateConverterProviderPerspective(FVector InLocation,FRotator InRotation,FVector2f InViewportSize,float InFieldOfView)
```

[Разбор связанной реализации](symbols-0851.md#sym-850631)

<a id="sym-851007"></a>

## FAvaViewportWorldCoordinateConverterProviderPerspective::GetFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 36 · prototype

```
FVector2D FAvaViewportWorldCoordinateConverterProviderPerspective::GetFrustumSizeAtDistance(double InDistance) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850632)

Комментарий исходника

```
~ Begin IAvaViewportWorldCoordinateConverter
```

<a id="sym-851008"></a>

## FAvaViewportWorldCoordinateConverterProviderPerspective::ViewportPositionToWorldPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 37 · prototype

```
FVector FAvaViewportWorldCoordinateConverterProviderPerspective::ViewportPositionToWorldPosition(const FVector2f & InViewportPosition,double InDistance) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850633)

<a id="sym-851009"></a>

## FAvaViewportWorldCoordinateConverterProviderPerspective::WorldPositionToViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 38 · prototype

```
void FAvaViewportWorldCoordinateConverterProviderPerspective::WorldPositionToViewportPosition(const FVector & InWorldPosition,FVector2f & OutViewportPosition,double & OutDistance) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850634)

<a id="sym-851010"></a>

## FAvaViewportWorldCoordinateConverterProviderOrthographic::FAvaViewportWorldCoordinateConverterProviderOrthographic

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 46 · prototype

```
FAvaViewportWorldCoordinateConverterProviderOrthographic::FAvaViewportWorldCoordinateConverterProviderOrthographic(FVector InLocation,FRotator InRotation,FVector2f InViewportSize,float InOrthographicWidth)
```

[Разбор связанной реализации](symbols-0851.md#sym-850635)

<a id="sym-851011"></a>

## FAvaViewportWorldCoordinateConverterProviderOrthographic::GetFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 51 · prototype

```
FVector2D FAvaViewportWorldCoordinateConverterProviderOrthographic::GetFrustumSizeAtDistance(double InDistance) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850636)

Комментарий исходника

```
~ Begin IAvaViewportWorldCoordinateConverter
```

<a id="sym-851012"></a>

## FAvaViewportWorldCoordinateConverterProviderOrthographic::ViewportPositionToWorldPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 52 · prototype

```
FVector FAvaViewportWorldCoordinateConverterProviderOrthographic::ViewportPositionToWorldPosition(const FVector2f & InViewportPosition,double InDistance) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850637)

<a id="sym-851013"></a>

## FAvaViewportWorldCoordinateConverterProviderOrthographic::WorldPositionToViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Test/AvaViewportWorldCoordinateConverterProvider.h, строка 53 · prototype

```
void FAvaViewportWorldCoordinateConverterProviderOrthographic::WorldPositionToViewportPosition(const FVector & InWorldPosition,FVector2f & OutViewportPosition,double & OutDistance) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850638)

<a id="sym-851014"></a>

## FAvaViewportClientUtilityProvider::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/AvaViewportClientUtilityProvider.h, строка 14 · prototype

```
FAvaViewportClientUtilityProvider::UE_AVA_INHERITS_WITH_SUPER(FAvaViewportClientUtilityProvider,IAvaViewportClient)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-851015"></a>

## FAvaViewportClientUtilityProvider::ViewportPositionToWorldPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/AvaViewportClientUtilityProvider.h, строка 18 · prototype

```
FVector FAvaViewportClientUtilityProvider::ViewportPositionToWorldPosition(const FVector2f & InViewportPosition,double InDistance) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850644)

<a id="sym-851016"></a>

## FAvaViewportClientUtilityProvider::WorldPositionToViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/AvaViewportClientUtilityProvider.h, строка 19 · prototype

```
void FAvaViewportClientUtilityProvider::WorldPositionToViewportPosition(const FVector & InWorldPosition,FVector2f & OutViewportPosition,double & OutDistance) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850645)

<a id="sym-851017"></a>

## FAvaViewportClientUtilityProvider::GetViewportWidgetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/AvaViewportClientUtilityProvider.h, строка 23 · prototype

```
FVector2f FAvaViewportClientUtilityProvider::GetViewportWidgetSize() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850639)

Комментарий исходника

```
~ Begin IAvaViewportClient
```

<a id="sym-851018"></a>

## FAvaViewportClientUtilityProvider::GetVirtualViewportScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/AvaViewportClientUtilityProvider.h, строка 24 · prototype

```
FVector2f FAvaViewportClientUtilityProvider::GetVirtualViewportScale() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850640)

<a id="sym-851019"></a>

## FAvaViewportClientUtilityProvider::GetAverageVirtualViewportScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/AvaViewportClientUtilityProvider.h, строка 25 · prototype

```
float FAvaViewportClientUtilityProvider::GetAverageVirtualViewportScale() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850641)

<a id="sym-851020"></a>

## FAvaViewportClientUtilityProvider::GetZoomedFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/AvaViewportClientUtilityProvider.h, строка 26 · prototype

```
FVector2D FAvaViewportClientUtilityProvider::GetZoomedFrustumSizeAtDistance(double InDistance) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850643)

<a id="sym-851021"></a>

## FAvaViewportClientUtilityProvider::OnCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/AvaViewportClientUtilityProvider.h, строка 27 · prototype

```
void FAvaViewportClientUtilityProvider::OnCameraCut(AActor * InTarget,bool bInJumpCut)
```

[Разбор связанной реализации](symbols-0851.md#sym-850646)

<a id="sym-851022"></a>

## FAvaViewportClientUtilityProvider::NotifyJumpCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/AvaViewportClientUtilityProvider.h, строка 31 · prototype

```
void FAvaViewportClientUtilityProvider::NotifyJumpCut(AActor * InViewTarget)
```

[Разбор связанной реализации](symbols-0851.md#sym-850647)

<a id="sym-851023"></a>

## IAvaViewportClient::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 29 · prototype

```
IAvaViewportClient::UE_AVA_INHERITS(IAvaViewportClient,IAvaViewportWorldCoordinateConverter)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-851024"></a>

## IAvaViewportClient::AsEditorViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 33 · prototype

```
const FEditorViewportClient * IAvaViewportClient::AsEditorViewportClient() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851025"></a>

## IAvaViewportClient::SupportsZoom

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 36 · prototype

```
bool IAvaViewportClient::SupportsZoom() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851026"></a>

## IAvaViewportClient::GetZoomedFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 39 · prototype

```
float IAvaViewportClient::GetZoomedFOV() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851027"></a>

## IAvaViewportClient::GetUnZoomedFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 42 · prototype

```
float IAvaViewportClient::GetUnZoomedFOV() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851028"></a>

## IAvaViewportClient::GetVirtualViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 45 · prototype

```
FIntPoint IAvaViewportClient::GetVirtualViewportSize() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851029"></a>

## IAvaViewportClient::GetVirtualViewportScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 48 · prototype

```
FVector2f IAvaViewportClient::GetVirtualViewportScale() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851030"></a>

## IAvaViewportClient::GetAverageVirtualViewportScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 51 · prototype

```
float IAvaViewportClient::GetAverageVirtualViewportScale() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851031"></a>

## IAvaViewportClient::GetViewportOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 54 · prototype

```
FVector2f IAvaViewportClient::GetViewportOffset() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851032"></a>

## IAvaViewportClient::GetViewportWidgetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 57 · prototype

```
FVector2f IAvaViewportClient::GetViewportWidgetSize() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851033"></a>

## IAvaViewportClient::GetViewportDPIScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 60 · prototype

```
float IAvaViewportClient::GetViewportDPIScale() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851034"></a>

## IAvaViewportClient::GetVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 63 · prototype

```
FAvaVisibleArea IAvaViewportClient::GetVisibleArea() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851035"></a>

## IAvaViewportClient::GetVirtualVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 66 · prototype

```
FAvaVisibleArea IAvaViewportClient::GetVirtualVisibleArea() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851036"></a>

## IAvaViewportClient::GetZoomedVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 69 · prototype

```
FAvaVisibleArea IAvaViewportClient::GetZoomedVisibleArea() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851037"></a>

## IAvaViewportClient::GetVirtualZoomedVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 72 · prototype

```
FAvaVisibleArea IAvaViewportClient::GetVirtualZoomedVisibleArea() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851038"></a>

## IAvaViewportClient::GetZoomedFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 75 · prototype

```
FVector2D IAvaViewportClient::GetZoomedFrustumSizeAtDistance(double InDistance) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851039"></a>

## IAvaViewportClient::GetUnconstrainedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 82 · prototype

```
FVector2f IAvaViewportClient::GetUnconstrainedViewportMousePosition() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851040"></a>

## IAvaViewportClient::GetConstrainedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 88 · prototype

```
FVector2f IAvaViewportClient::GetConstrainedViewportMousePosition() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851041"></a>

## IAvaViewportClient::GetUnconstrainedZoomedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 97 · prototype

```
FVector2f IAvaViewportClient::GetUnconstrainedZoomedViewportMousePosition() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851042"></a>

## IAvaViewportClient::GetConstrainedZoomedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 106 · prototype

```
FVector2f IAvaViewportClient::GetConstrainedZoomedViewportMousePosition() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851043"></a>

## IAvaViewportClient::GetSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 109 · prototype

```
TSharedPtr<FAvaSnapOperation> IAvaViewportClient::GetSnapOperation() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851044"></a>

## IAvaViewportClient::StartSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 112 · prototype

```
TSharedPtr<FAvaSnapOperation> IAvaViewportClient::StartSnapOperation()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851045"></a>

## IAvaViewportClient::EndSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 118 · prototype

```
bool IAvaViewportClient::EndSnapOperation(FAvaSnapOperation * InSnapOperation=nullptr)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851046"></a>

## IAvaViewportClient::OnActorSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 121 · prototype

```
void IAvaViewportClient::OnActorSelectionChanged()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851047"></a>

## IAvaViewportClient::GetZoomController

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 124 · prototype

```
TSharedPtr<FAvaCameraZoomController> IAvaViewportClient::GetZoomController() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851048"></a>

## IAvaViewportClient::GetCameraComponentViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 127 · prototype

```
UCameraComponent * IAvaViewportClient::GetCameraComponentViewTarget() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851049"></a>

## IAvaViewportClient::GetViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 130 · prototype

```
AActor * IAvaViewportClient::GetViewTarget() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851050"></a>

## IAvaViewportClient::SetViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 133 · prototype

```
void IAvaViewportClient::SetViewTarget(TWeakObjectPtr<AActor> InViewTarget)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851051"></a>

## IAvaViewportClient::OnCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 136 · prototype

```
void IAvaViewportClient::OnCameraCut(AActor * InCamera,bool bInJumpCut)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851052"></a>

## IAvaViewportClient::GetViewportWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 138 · prototype

```
UWorld * IAvaViewportClient::GetViewportWorld() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851053"></a>

## IAvaViewportClient::GetPostProcessManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportClient.h, строка 140 · prototype

```
TSharedPtr<FAvaViewportPostProcessManager> IAvaViewportClient::GetPostProcessManager() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851054"></a>

## IAvaViewportWorldCoordinateConverter::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportWorldCoordinateConverter.h, строка 14 · prototype

```
IAvaViewportWorldCoordinateConverter::UE_AVA_INHERITS(IAvaViewportWorldCoordinateConverter,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-851055"></a>

## IAvaViewportWorldCoordinateConverter::GetFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportWorldCoordinateConverter.h, строка 20 · prototype

```
FVector2D IAvaViewportWorldCoordinateConverter::GetFrustumSizeAtDistance(double InDistance) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851056"></a>

## IAvaViewportWorldCoordinateConverter::ViewportPositionToWorldPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportWorldCoordinateConverter.h, строка 26 · prototype

```
FVector IAvaViewportWorldCoordinateConverter::ViewportPositionToWorldPosition(const FVector2f & InViewportPosition,double InDistance) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851057"></a>

## IAvaViewportWorldCoordinateConverter::WorldPositionToViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportWorldCoordinateConverter.h, строка 29 · prototype

```
void IAvaViewportWorldCoordinateConverter::WorldPositionToViewportPosition(const FVector & InWorldPosition,FVector2f & OutViewportPosition,double & OutDistance) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851058"></a>

## IAvaViewportWorldCoordinateConverter::GetViewportViewTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/ViewportClient/IAvaViewportWorldCoordinateConverter.h, строка 32 · prototype

```
FTransform IAvaViewportWorldCoordinateConverter::GetViewportViewTransform() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851059"></a>

## IAvaViewportBoundingBoxVisualizer::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Visualizers/IAvaViewportBoundingBoxVisualizer.h, строка 24 · prototype

```
IAvaViewportBoundingBoxVisualizer::UE_AVA_INHERITS(IAvaViewportBoundingBoxVisualizer,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-851060"></a>

## IAvaViewportBoundingBoxVisualizer::GetOptimizationState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Visualizers/IAvaViewportBoundingBoxVisualizer.h, строка 27 · prototype

```
EAvaViewportBoundingBoxOptimizationState IAvaViewportBoundingBoxVisualizer::GetOptimizationState() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851061"></a>

## IAvaViewportBoundingBoxVisualizer::ResetOptimizationState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Visualizers/IAvaViewportBoundingBoxVisualizer.h, строка 28 · prototype

```
void IAvaViewportBoundingBoxVisualizer::ResetOptimizationState()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851062"></a>

## FAvaViewportBoundingBoxVisualizerProvider::CreateVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Visualizers/IAvaViewportBoundingBoxVisualizer.h, строка 33 · prototype

```
TSharedRef<IAvaViewportBoundingBoxVisualizer> FAvaViewportBoundingBoxVisualizerProvider::CreateVisualizer()
```

[Разбор связанной реализации](symbols-0851.md#sym-850724)

<a id="sym-851063"></a>

## IAvaViewportPostProcessVisualizer::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Visualizers/IAvaViewportPostProcessVisualizer.h, строка 10 · prototype

```
IAvaViewportPostProcessVisualizer::UE_AVA_INHERITS(IAvaViewportPostProcessVisualizer,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-851064"></a>

## SAvaDraggableBoxOverlay::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Widgets/SAvaDraggableBoxOverlay.h, строка 23 · function

```
SAvaDraggableBoxOverlay::SLATE_BEGIN_ARGS(SAvaDraggableBoxOverlay)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-851065"></a>

## SAvaDraggableBoxOverlay::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Widgets/SAvaDraggableBoxOverlay.h, строка 24 · prototype

```
SAvaDraggableBoxOverlay::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-851066"></a>

## SAvaDraggableBoxOverlay::GetBoxAlignmentOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Widgets/SAvaDraggableBoxOverlay.h, строка 30 · prototype

```
FVector2f SAvaDraggableBoxOverlay::GetBoxAlignmentOffset() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850816)

Комментарий исходника

```
Returns the current position of the box on the viewport.
```

<a id="sym-851067"></a>

## SAvaDraggableBoxOverlay::SetBoxAlignmentOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Widgets/SAvaDraggableBoxOverlay.h, строка 33 · prototype

```
void SAvaDraggableBoxOverlay::SetBoxAlignmentOffset(const FVector2f & InOffset,bool bInNormalisePosition=true)
```

[Разбор связанной реализации](symbols-0851.md#sym-850817)

Комментарий исходника

```
Sets the box offset from its alignment side. Bottom offsets from bottom, etc.
```

<a id="sym-851068"></a>

## SAvaDraggableBoxOverlay::GetBoxHorizontalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Widgets/SAvaDraggableBoxOverlay.h, строка 35 · prototype

```
EHorizontalAlignment SAvaDraggableBoxOverlay::GetBoxHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850818)

<a id="sym-851069"></a>

## SAvaDraggableBoxOverlay::SetBoxHorizontalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Widgets/SAvaDraggableBoxOverlay.h, строка 37 · prototype

```
void SAvaDraggableBoxOverlay::SetBoxHorizontalAlignment(EHorizontalAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0851.md#sym-850819)

<a id="sym-851070"></a>

## SAvaDraggableBoxOverlay::GetBoxVerticalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Widgets/SAvaDraggableBoxOverlay.h, строка 39 · prototype

```
EVerticalAlignment SAvaDraggableBoxOverlay::GetBoxVerticalAlignment() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850820)

<a id="sym-851071"></a>

## SAvaDraggableBoxOverlay::SetBoxVerticalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Widgets/SAvaDraggableBoxOverlay.h, строка 41 · prototype

```
void SAvaDraggableBoxOverlay::SetBoxVerticalAlignment(EVerticalAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0851.md#sym-850821)

<a id="sym-851072"></a>

## SAvaDraggableBoxOverlay::SavePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Widgets/SAvaDraggableBoxOverlay.h, строка 43 · prototype

```
void SAvaDraggableBoxOverlay::SavePosition()
```

[Разбор связанной реализации](symbols-0851.md#sym-850822)

<a id="sym-851073"></a>

## SAvaDraggableBoxOverlay::GetPadding

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Widgets/SAvaDraggableBoxOverlay.h, строка 52 · prototype

```
FMargin SAvaDraggableBoxOverlay::GetPadding() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850823)

<a id="sym-851074"></a>

## AAvaDataLinkActor::AAvaDataLinkActor

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkActor.cpp, строка 7 · function

```
AAvaDataLinkActor::AAvaDataLinkActor()
```

Передаёт управление FWorldDelegates::OnWorldCleanup.AddUObject с аргументами this, &AAvaDataLinkActor::OnWorldCleanup. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &AAvaDataLinkActor::OnWorldCleanup)
```

<a id="sym-851075"></a>

## AAvaDataLinkActor::ExecuteDataLinkInstances

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkActor.cpp, строка 12 · function

```
void AAvaDataLinkActor::ExecuteDataLinkInstances()
```

AST · строки 12–21

```
14 Перебор — for (UAvaDataLinkInstance* DataLinkInstance: DataLinkInstances)
16   Если (DataLinkInstance)
18     Вызывает DataLinkInstance->Execute()
```

<a id="sym-851076"></a>

## AAvaDataLinkActor::StopDataLinkInstances

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkActor.cpp, строка 23 · function

```
void AAvaDataLinkActor::StopDataLinkInstances()
```

AST · строки 23–32

```
25 Перебор — for (UAvaDataLinkInstance* DataLinkInstance: DataLinkInstances)
27   Если (DataLinkInstance)
29     Вызывает DataLinkInstance->Stop()
```

<a id="sym-851077"></a>

## AAvaDataLinkActor::BeginPlay

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkActor.cpp, строка 34 · function

```
void AAvaDataLinkActor::BeginPlay()
```

AST · строки 34–42

```
36 Вызывает Super::BeginPlay()
38 Если (bExecuteOnBeginPlay)
40   Вызывает ExecuteDataLinkInstances()
```

<a id="sym-851078"></a>

## AAvaDataLinkActor::GetDefaultActorLabel

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkActor.cpp, строка 45 · function

```
FString AAvaDataLinkActor::GetDefaultActorLabel() const
```

Возвращает результат TEXT с аргументами "Motion Design Data Link Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает TEXT("Motion Design Data Link Actor")
```

<a id="sym-851079"></a>

## AAvaDataLinkActor::BeginDestroy

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkActor.cpp, строка 51 · function

```
void AAvaDataLinkActor::BeginDestroy()
```

AST · строки 51–55

```
53 Вызывает Super::BeginDestroy()
54 Вызывает StopDataLinkInstances()
```

<a id="sym-851080"></a>

## AAvaDataLinkActor::OnWorldCleanup

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkActor.cpp, строка 57 · function

```
void AAvaDataLinkActor::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

AST · строки 57–63

```
59 Если (InWorld == GetWorld())
61   Вызывает StopDataLinkInstances()
```

<a id="sym-851081"></a>

## UAvaDataLinkInstance::Execute

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkInstance.cpp, строка 9 · function

```
void UAvaDataLinkInstance::Execute()
```

AST с фрагментами · строки 9–21

```
11 Вызывает Stop()
13 Записывает в Executor значение FDataLinkExecutor::Create(FDataLinkExecutorArguments(DataLinkInstance) #if WITH_DATALINK_CONTEXT .SetContextName(BuildContextName()) #endif .SetContextObject(this) .SetOutputProcessors(OutputProcessors))
20 Вызывает Executor->Run()
```

<a id="sym-851082"></a>

## UAvaDataLinkInstance::Stop

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkInstance.cpp, строка 23 · function

```
void UAvaDataLinkInstance::Stop()
```

AST · строки 23–30

```
25 Если (Executor.IsValid())
27   Вызывает Executor->Stop()
28   Вызывает Executor.Reset()
```

<a id="sym-851083"></a>

## UAvaDataLinkInstance::DeclareConstructClasses

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkInstance.cpp, строка 33 · function

```
void UAvaDataLinkInstance::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * InSpecificSubclass)
```

AST · строки 33–37

```
35 Вызывает Super::DeclareConstructClasses(OutConstructClasses, InSpecificSubclass)
36 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UAvaDataLinkRCProcessor::StaticClass()))
```

<a id="sym-851084"></a>

## UAvaDataLinkInstance::PostLoad

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkInstance.cpp, строка 40 · function

```
void UAvaDataLinkInstance::PostLoad()
```

AST с фрагментами · строки 40–54

```
42 Вызывает Super::PostLoad()
44 Ветка препроцессора — #if WITH_EDITOR
45   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!ControllerMappings_DEPRECATED.IsEmpty() && OutputProcessors.IsEmpty())
48   Объявляет — UAvaDataLinkRCProcessor* const RCProcessor = NewObject<UAvaDataLinkRCProcessor>(this, NAME_None, GetMaskedFlags(RF_PropagateToSubObjects));
49   Записывает в RCProcessor->ControllerMappings значение ControllerMappings_DEPRECATED
50   Вызывает OutputProcessors.Add(RCProcessor)
52   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-851085"></a>

## UAvaDataLinkInstance::BuildContextName

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkInstance.cpp, строка 57 · function

```
FString UAvaDataLinkInstance::BuildContextName() const
```

AST · строки 57–60

```
59 Возвращает FString::Printf(TEXT("Motion Design Data Link. World: '%s'"), *GetNameSafe(GetTypedOuter<UWorld>()))
```

<a id="sym-851086"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaDataLink,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-851087"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaDataLink)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-851088"></a>

## UAvaDataLinkProcessor::GetSceneInterface

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkProcessor.cpp, строка 8 · function

```
IAvaSceneInterface * UAvaDataLinkProcessor::GetSceneInterface() const
```

AST · строки 8–24

```
10 Объявляет — ULevel* Level = GetTypedOuter<ULevel>();
11 Если (!Level || !Level->OwningWorld)
13   Возвращает nullptr
16 Объявляет — const UAvaSceneSubsystem* SceneSubsystem = Level->OwningWorld->GetSubsystem<UAvaSceneSubsystem>();
17 Если (!SceneSubsystem)
20   Возвращает UAvaSceneSubsystem::FindSceneInterface(Level)
23 Возвращает SceneSubsystem->GetSceneInterface(Level)
```

<a id="sym-851089"></a>

## UAvaDataLinkProcessor::GetSceneInterface

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/AvaDataLinkProcessor.h, строка 16 · prototype

```
IAvaSceneInterface * UAvaDataLinkProcessor::GetSceneInterface() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851088)

<a id="sym-851090"></a>

## UE::AvaDataLink::Private::FPromotionCopy::CopySingle

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.cpp, строка 35 · function

```
bool UE::AvaDataLink::Private::FPromotionCopy::CopySingle(const FCopyInfo & InCopyInfo,const InSourcePropertyType & InSourceProperty)
```

AST · строки 35–48

```
37 Операция — using FSourceCppType = InSourcePropertyType::TCppType;
38 Операция — using FTargetCppType = InTargetPropertyType::TCppType;
40 Операция — static_assert(std::is_convertible_v<FSourceCppType, FTargetCppType>);
42 Если (InTargetPropertyType* TargetProperty = CastField<InTargetPropertyType>(InCopyInfo.TargetProperty))
44   Вызывает TargetProperty->SetPropertyValue(InCopyInfo.TargetMemory, InSourceProperty.GetPropertyValue(InCopyInfo.SourceMemory))
45   Возвращает true
47 Возвращает false
```

<a id="sym-851091"></a>

## UE::AvaDataLink::Private::FPromotionCopy::Copy

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.cpp, строка 53 · function

```
bool UE::AvaDataLink::Private::FPromotionCopy::Copy(const FCopyInfo & InCopyInfo)
```

AST · строки 53–60

```
55 Если (const InSourcePropertyType* SourceProperty = CastField<InSourcePropertyType>(InCopyInfo.SourceProperty))
57   Возвращает (this->CopySingle<InTargetPropertyTypes>(InCopyInfo, *SourceProperty) || ...)
59 Возвращает false
```

<a id="sym-851092"></a>

## UE::AvaDataLink::Private::PromoteCopy

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.cpp, строка 63 · function

```
bool UE::AvaDataLink::Private::PromoteCopy(const FCopyInfo & InCopyInfo)
```

AST · строки 63–78

```
66 Возвращает FPromotionCopy<FBoolProperty>().Copy<FByteProperty, FIntProperty, FUInt32Property, FInt64Property, FFloatProperty, FDoubleProperty>(InCopyInfo) // Byte Promotion || FPromotionCopy<FByteProperty>().Copy<FIntProperty, FUInt32Property, FInt64Property, FFloatProperty, FDoubleProperty>(InCopyInfo) // Int32 Promotions || FPromotionCopy<FIntProperty>().Copy<FInt64Property, FFloatProperty, FDoubleProperty>(InCopyInfo) // Uint32 Promotions || FPromotionCopy<FUInt32Property>().Copy<FInt64Property, FFloatProperty, FDoubleProperty>(InCopyInfo) // Float Promotions || FPromotionCopy<FFloatProperty>().Copy<FIntProperty, FInt64Property, FDoubleProperty>(InCopyInfo) // Double Promotions || FPromotionCopy<FDoubleProperty>().Copy<FIntProperty, FInt64Property, FFloatProperty>(InCopyInfo)
```

<a id="sym-851093"></a>

## UAvaDataLinkRCProcessor::OnProcessOutput

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.cpp, строка 82 · function

```
void UAvaDataLinkRCProcessor::OnProcessOutput(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

AST · строки 82–203

```
84 Если (!InOutputDataView.IsValid())
86   Завершает вызов без значения
89 Объявляет — URemoteControlPreset* const Preset = GetRemoteControlPreset();
90 Если (!Preset)
92   Вызывает UE_LOGF(LogAvaDataLink, Error, "[%.*ls] Data Link execution finished, but Remote Control is invalid!" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData())
95   Завершает вызов без значения
98 Объявляет — URCVirtualPropertyContainerBase* const ControllerContainer = Preset->GetControllerContainer();
99 Если (!ControllerContainer)
101   Вызывает UE_LOGF(LogAvaDataLink, Error, "[%.*ls] Data Link execution finished, but Remote Control '%ls' has invalid Controller Container!" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *Preset->GetName())
105   Завершает вызов без значения
108 Объявляет — const FStructView TargetDataView = ControllerContainer->GetPropertyBagMutableValue();
109 Если (!TargetDataView.IsValid())
111   Вызывает UE_LOGF(LogAvaDataLink, Error, "[%.*ls] Data Link execution finished, but Remote Control '%ls' has invalid Controller Container Data View!" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *Preset->GetName())
115   Завершает вызов без значения
118 Объявляет — TArray<URCController*> ModifiedControllers;
119 Вызывает ModifiedControllers.Reserve(ControllerMappings.Num())
121 Если (const FJsonObjectWrapper* OutputJson = InOutputDataView.GetPtr<const FJsonObjectWrapper>())
123   Если (!OutputJson->JsonObject.IsValid())
125     Вызывает UE_LOGF(LogAvaDataLink, Warning, "[%.*ls] Data Link output could not be applied to controllers. Json Object was not valid!" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData())
128     Завершает вызов без значения
131   Объявляет — TSharedRef<FJsonObject> JsonObject = OutputJson->JsonObject.ToSharedRef();
133   Вызывает ForEachResolvedController(InExecutor, Preset, TargetDataView, [&JsonObject, &ModifiedControllers](const FResolvedController& InResolvedController) { TSharedPtr<FJsonValue> SourceJsonValue = UE::DataLinkJson::FindJsonValue(JsonObject, InResolvedController.Mapping->OutputFieldName); // If property was set, return true to signal that the controller value was modified if (FJsonObjectConverter::JsonValueToUProperty(SourceJsonValue, InResolvedController.TargetProperty, InResolvedController.TargetMemory)) { ModifiedControllers.AddUnique(InResolvedController.Controller); } })
145 Иначе
147   Вызывает ForEachResolvedController(InExecutor, Preset, TargetDataView, [&InOutputDataView, &ModifiedControllers, &InExecutor](const FResolvedController& InResolvedController) { FString ErrorMessage; const UE::DataLink::FConstPropertyView SourceView = UE::DataLink::ResolveConstPropertyView(InOutputDataView, InResolvedController.Mapping->OutputFieldName, &ErrorMessage); if (!SourceView.Property) { UE_LOGF(LogAvaDataLink, Warning, "[%.*ls] Data Link output field name '%ls' could not be applied: %ls" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *InResolvedController.Mapping->OutputFieldName , *ErrorMessage); return; } const UE::PropertyBinding::EPropertyCompatibility Compatibility = UE::PropertyBinding::GetPropertyCompatibility(SourceView.Property, InResolvedController.TargetProperty); if (Compatibility == UE::PropertyBinding::EPropertyCompatibility::Incompatible) { UE_LOGF(LogAvaDataLink, Warning, "[%.*ls] Data Link output '%ls' could not be applied to controller '%ls' as types are incompatible" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *InResolvedController.Mapping->OutputFieldName , *InResolvedController.Mapping->TargetController.Name.ToString()); return; } switch (Compatibility) { case UE::PropertyBinding::EPropertyCompatibility::Compatible: InResolvedController.TargetProperty->CopyCompleteValue(InResolvedController.TargetMemory, SourceView.Memory); ModifiedControllers.AddUnique(InResolvedController.Controller); break; case UE::PropertyBinding::EPropertyCompatibility::Promotable: ensureMsgf(UE::AvaDataLink::Private::PromoteCopy({ .SourceProperty = SourceView.Property, .SourceMemory = SourceView.Memory, .TargetProperty = InResolvedController.TargetProperty, .TargetMemory = InResolvedController.TargetMemory }), TEXT("Promotion failed even though compatibility was deemed as 'promotable'.")); ModifiedControllers.AddUnique(InResolvedController.Controller); break; } })
193 Объявляет — TSet<FGuid> ModifiedControllerIds;
194 Вызывает ModifiedControllerIds.Reserve(ModifiedControllers.Num())
196 Перебор — for (URCController* Controller : ModifiedControllers)
198   Вызывает Controller->OnModifyPropertyValue()
199   Вызывает ModifiedControllerIds.Add(Controller->Id)
202 Вызывает Preset->OnControllerModified().Broadcast(Preset, ModifiedControllerIds)
```

<a id="sym-851094"></a>

## UAvaDataLinkRCProcessor::OnProcessOutput::__anon6271c8d30102

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.cpp, строка 135 · function

```
UAvaDataLinkRCProcessor::OnProcessOutput::__anon6271c8d30102(const FResolvedController& InResolvedController)
```

Лямбда AST · строки 135–143

```
134 Захват лямбды — [&JsonObject, &ModifiedControllers]
136 Объявляет — TSharedPtr<FJsonValue> SourceJsonValue = UE::DataLinkJson::FindJsonValue(JsonObject, InResolvedController.Mapping->OutputFieldName);
139 Если (FJsonObjectConverter::JsonValueToUProperty(SourceJsonValue, InResolvedController.TargetProperty, InResolvedController.TargetMemory))
141   Вызывает ModifiedControllers.AddUnique(InResolvedController.Controller)
```

<a id="sym-851095"></a>

## UAvaDataLinkRCProcessor::OnProcessOutput::__anon6271c8d30202

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.cpp, строка 149 · function

```
UAvaDataLinkRCProcessor::OnProcessOutput::__anon6271c8d30202(const FResolvedController& InResolvedController)
```

Лямбда AST · строки 149–190

```
148 Захват лямбды — [&InOutputDataView, &ModifiedControllers, &InExecutor]
150 Объявляет — FString ErrorMessage;
151 Объявляет — const UE::DataLink::FConstPropertyView SourceView = UE::DataLink::ResolveConstPropertyView(InOutputDataView, InResolvedController.Mapping->OutputFieldName, &ErrorMessage);
152 Если (!SourceView.Property)
154   Вызывает UE_LOGF(LogAvaDataLink, Warning, "[%.*ls] Data Link output field name '%ls' could not be applied: %ls" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *InResolvedController.Mapping->OutputFieldName , *ErrorMessage)
159   Завершает вызов без значения
162 Объявляет — const UE::PropertyBinding::EPropertyCompatibility Compatibility = UE::PropertyBinding::GetPropertyCompatibility(SourceView.Property, InResolvedController.TargetProperty);
163 Если (Compatibility == UE::PropertyBinding::EPropertyCompatibility::Incompatible)
165   Вызывает UE_LOGF(LogAvaDataLink, Warning, "[%.*ls] Data Link output '%ls' could not be applied to controller '%ls' as types are incompatible" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *InResolvedController.Mapping->OutputFieldName , *InResolvedController.Mapping->TargetController.Name.ToString())
170   Завершает вызов без значения
173 Выбор ветви — switch (Compatibility)
175   Ветка UE::PropertyBinding::EPropertyCompatibility::Compatible
176     Вызывает InResolvedController.TargetProperty->CopyCompleteValue(InResolvedController.TargetMemory, SourceView.Memory)
177     Вызывает ModifiedControllers.AddUnique(InResolvedController.Controller)
178     Выходит из ближайшего цикла или switch — break;
180   Ветка UE::PropertyBinding::EPropertyCompatibility::Promotable
181     Вызывает ensureMsgf(UE::AvaDataLink::Private::PromoteCopy({ .SourceProperty = SourceView.Property, .SourceMemory = SourceView.Memory, .TargetProperty = InResolvedController.TargetProperty, .TargetMemory = InResolvedController.TargetMemory }), TEXT("Promotion failed even though compatibility was deemed as 'promotable'."))
187     Вызывает ModifiedControllers.AddUnique(InResolvedController.Controller)
188     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-851096"></a>

## UAvaDataLinkRCProcessor::GetRemoteControlPreset

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.cpp, строка 205 · function

```
URemoteControlPreset * UAvaDataLinkRCProcessor::GetRemoteControlPreset() const
```

AST · строки 205–212

```
207 Если (IAvaSceneInterface* SceneInterface = GetSceneInterface())
209   Возвращает SceneInterface->GetRemoteControlPreset()
211 Возвращает nullptr
```

<a id="sym-851097"></a>

## UAvaDataLinkRCProcessor::ForEachResolvedController

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.cpp, строка 214 · function

```
void UAvaDataLinkRCProcessor::ForEachResolvedController(const FDataLinkExecutor & InExecutor,URemoteControlPreset * InPreset,FStructView InTargetDataView,TFunctionRef<void (const FResolvedController &)> InFunction)
```

AST · строки 214–251

```
216 Перебор — for (const FAvaDataLinkControllerMapping& Mapping : ControllerMappings)
218   Объявляет — FResolvedController ResolvedMapping;
219   Записывает в ResolvedMapping.Mapping значение &Mapping
222   Записывает в ResolvedMapping.Controller значение Cast<URCController>(Mapping.TargetController.FindController(InPreset))
223   Если (!ResolvedMapping.Controller)
225     Вызывает UE_LOGF(LogAvaDataLink, Warning, "[%.*ls] Data Link output '%ls' could not be applied to controller '%ls'. Controller was not found in preset '%ls'!" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *Mapping.OutputFieldName , *Mapping.TargetController.Name.ToString() , *InPreset->GetName())
231     Переходит к следующей итерации — continue;
234   Объявляет — const UE::DataLink::FPropertyView TargetPropertyView = UE::DataLink::ResolvePropertyView(InTargetDataView, ResolvedMapping.Controller->PropertyName.ToString());
235   Если (!TargetPropertyView.Property)
237     Вызывает UE_LOGF(LogAvaDataLink, Warning, "[%.*ls] Data Link output '%ls' could not be applied to controller '%ls'. Controller property '%ls' in preset '%ls' was not found!" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *Mapping.OutputFieldName , *Mapping.TargetController.Name.ToString() , *ResolvedMapping.Controller->PropertyName.ToString() , *InPreset->GetName())
244     Переходит к следующей итерации — continue;
247   Записывает в ResolvedMapping.TargetProperty значение TargetPropertyView.Property
248   Записывает в ResolvedMapping.TargetMemory значение TargetPropertyView.Memory
249   Вызывает InFunction(ResolvedMapping)
```

<a id="sym-851098"></a>

## UAvaDataLinkRCProcessor::OnProcessOutput

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.h, строка 21 · prototype

```
void UAvaDataLinkRCProcessor::OnProcessOutput(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

[Разбор связанной реализации](symbols-0852.md#sym-851093)

Комментарий исходника

```
~ Begin UDataLinkProcessor
```

<a id="sym-851099"></a>

## UAvaDataLinkRCProcessor::GetRemoteControlPreset

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.h, строка 24 · prototype

```
URemoteControlPreset * UAvaDataLinkRCProcessor::GetRemoteControlPreset() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851096)

<a id="sym-851100"></a>

## UAvaDataLinkRCProcessor::ForEachResolvedController

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Private/RemoteControl/AvaDataLinkRCProcessor.h, строка 35 · prototype

```
void UAvaDataLinkRCProcessor::ForEachResolvedController(const FDataLinkExecutor & InExecutor,URemoteControlPreset * InPreset,FStructView InTargetDataView,TFunctionRef<void (const FResolvedController &)> InFunction)
```

[Разбор связанной реализации](symbols-0852.md#sym-851097)

Комментарий исходника

```
Iterates each controller resolved from the controller mappings
```

<a id="sym-851101"></a>

## AAvaDataLinkActor::AAvaDataLinkActor

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkActor.h, строка 16 · prototype

```
AAvaDataLinkActor::AAvaDataLinkActor()
```

[Разбор связанной реализации](symbols-0852.md#sym-851074)

<a id="sym-851102"></a>

## AAvaDataLinkActor::ExecuteDataLinkInstances

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkActor.h, строка 19 · prototype

```
void AAvaDataLinkActor::ExecuteDataLinkInstances()
```

[Разбор связанной реализации](symbols-0852.md#sym-851075)

<a id="sym-851103"></a>

## AAvaDataLinkActor::StopDataLinkInstances

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkActor.h, строка 22 · prototype

```
void AAvaDataLinkActor::StopDataLinkInstances()
```

[Разбор связанной реализации](symbols-0852.md#sym-851076)

<a id="sym-851104"></a>

## AAvaDataLinkActor::BeginPlay

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkActor.h, строка 25 · prototype

```
void AAvaDataLinkActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0852.md#sym-851077)

Комментарий исходника

```
~ Begin AActor
```

<a id="sym-851105"></a>

## AAvaDataLinkActor::GetDefaultActorLabel

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkActor.h, строка 27 · prototype

```
FString AAvaDataLinkActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851078)

<a id="sym-851106"></a>

## AAvaDataLinkActor::BeginDestroy

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkActor.h, строка 32 · prototype

```
void AAvaDataLinkActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0852.md#sym-851079)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-851107"></a>

## AAvaDataLinkActor::OnWorldCleanup

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkActor.h, строка 35 · prototype

```
void AAvaDataLinkActor::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

[Разбор связанной реализации](symbols-0852.md#sym-851080)

<a id="sym-851108"></a>

## UAvaDataLinkInstance::Execute

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkInstance.h, строка 22 · prototype

```
UE_API void UAvaDataLinkInstance::Execute()
```

[Разбор связанной реализации](symbols-0852.md#sym-851081)

Комментарий исходника

```
Starts a new active data link execution, stopping the existing if any
```

<a id="sym-851109"></a>

## UAvaDataLinkInstance::Stop

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkInstance.h, строка 25 · prototype

```
UE_API void UAvaDataLinkInstance::Stop()
```

[Разбор связанной реализации](symbols-0852.md#sym-851082)

Комментарий исходника

```
Stops the active data link execution if any
```

<a id="sym-851110"></a>

## UAvaDataLinkInstance::GetDataLinkInstancePropertyName

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkInstance.h, строка 27 · function

```
FName UAvaDataLinkInstance::GetDataLinkInstancePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UAvaDataLinkInstance, DataLinkInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GET_MEMBER_NAME_CHECKED(UAvaDataLinkInstance, DataLinkInstance)
```

<a id="sym-851111"></a>

## UAvaDataLinkInstance::GetOutputProcessorsPropertyName

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkInstance.h, строка 32 · function

```
FName UAvaDataLinkInstance::GetOutputProcessorsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UAvaDataLinkInstance, OutputProcessors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GET_MEMBER_NAME_CHECKED(UAvaDataLinkInstance, OutputProcessors)
```

<a id="sym-851112"></a>

## UAvaDataLinkInstance::DeclareConstructClasses

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkInstance.h, строка 39 · prototype

```
UE_API void UAvaDataLinkInstance::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * InSpecificSubclass)
```

[Разбор связанной реализации](symbols-0852.md#sym-851083)

<a id="sym-851113"></a>

## UAvaDataLinkInstance::PostLoad

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkInstance.h, строка 41 · prototype

```
UE_API void UAvaDataLinkInstance::PostLoad()
```

[Разбор связанной реализации](symbols-0852.md#sym-851084)

<a id="sym-851114"></a>

## UAvaDataLinkInstance::BuildContextName

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/Public/AvaDataLinkInstance.h, строка 46 · prototype

```
FString UAvaDataLinkInstance::BuildContextName() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851085)

<a id="sym-851115"></a>

## UAvaDataLinkActorTool::UAvaDataLinkActorTool

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkActorTool.cpp, строка 9 · function

```
UAvaDataLinkActorTool::UAvaDataLinkActorTool()
```

AST · строки 9–12

```
11 Записывает в ActorClass значение AAvaDataLinkActor::StaticClass()
```

<a id="sym-851116"></a>

## UAvaDataLinkActorTool::ShouldForceDefaultAction

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkActorTool.cpp, строка 14 · function

```
bool UAvaDataLinkActorTool::ShouldForceDefaultAction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–18

```
17 Возвращает true
```

<a id="sym-851117"></a>

## UAvaDataLinkActorTool::SupportsDefaultAction

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkActorTool.cpp, строка 20 · function

```
bool UAvaDataLinkActorTool::SupportsDefaultAction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-851118"></a>

## UAvaDataLinkActorTool::OnBegin

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkActorTool.cpp, строка 25 · function

```
bool UAvaDataLinkActorTool::OnBegin()
```

AST · строки 25–30

```
28 Вызывает BeginTransaction()
29 Возвращает true
```

<a id="sym-851119"></a>

## UAvaDataLinkActorTool::OnRegisterTool

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkActorTool.cpp, строка 32 · function

```
void UAvaDataLinkActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 32–40

```
34 Вызывает Super::OnRegisterTool(InAITModule)
36 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
37 Записывает в ToolParameters.UICommand значение UE::AvaDataLink::FEditorCommands::Get().DataLinkActorTool
39 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryNameActor, MoveTemp(ToolParameters))
```

<a id="sym-851120"></a>

## UAvaDataLinkActorTool::UAvaDataLinkActorTool

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkActorTool.h, строка 14 · prototype

```
UAvaDataLinkActorTool::UAvaDataLinkActorTool()
```

[Разбор связанной реализации](symbols-0852.md#sym-851115)

<a id="sym-851121"></a>

## UAvaDataLinkActorTool::ShouldForceDefaultAction

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkActorTool.h, строка 17 · prototype

```
bool UAvaDataLinkActorTool::ShouldForceDefaultAction() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851116)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-851122"></a>

## UAvaDataLinkActorTool::SupportsDefaultAction

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkActorTool.h, строка 18 · prototype

```
bool UAvaDataLinkActorTool::SupportsDefaultAction() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851117)

<a id="sym-851123"></a>

## UAvaDataLinkActorTool::OnBegin

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkActorTool.h, строка 19 · prototype

```
bool UAvaDataLinkActorTool::OnBegin()
```

[Разбор связанной реализации](symbols-0852.md#sym-851118)

<a id="sym-851124"></a>

## UAvaDataLinkActorTool::OnRegisterTool

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkActorTool.h, строка 20 · prototype

```
void UAvaDataLinkActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0852.md#sym-851119)

<a id="sym-851125"></a>

## UE::AvaDataLink::FEditorCommands::FEditorCommands

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkEditorCommands.cpp, строка 11 · function

```
UE::AvaDataLink::FEditorCommands::FEditorCommands()
```

AST · строки 11–17

```
12 Инициализирует — : TCommands(TEXT("AvaDataLinkEditor") , LOCTEXT("AvaDataLinkEditor", "Motion Design Data Link Editor") , NAME_None , FAppStyle::GetAppStyleSetName())
16 Пустое тело функции.
```

<a id="sym-851126"></a>

## UE::AvaDataLink::FEditorCommands::RegisterCommands

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkEditorCommands.cpp, строка 19 · function

```
void UE::AvaDataLink::FEditorCommands::RegisterCommands()
```

AST · строки 19–30

```
21 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis(this) , DataLinkActorTool , TEXT("DataLinkActorTool") , LOCTEXT("DataLinkActorTool", "Data Link Actor") , LOCTEXT("DataLinkActorTool_ToolTip", "Create a Motion Design Data Link Actor") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Actor") , EUserInterfaceActionType::ToggleButton , FInputChord() )
```

<a id="sym-851127"></a>

## UE::AvaDataLink::FEditorCommands::FEditorCommands

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkEditorCommands.h, строка 13 · prototype

```
UE::AvaDataLink::FEditorCommands::FEditorCommands()
```

[Разбор связанной реализации](symbols-0852.md#sym-851125)

<a id="sym-851128"></a>

## UE::AvaDataLink::FEditorCommands::RegisterCommands

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkEditorCommands.h, строка 16 · prototype

```
void UE::AvaDataLink::FEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0852.md#sym-851126)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-851129"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkEditorModule.cpp, строка 10 · function

```
IMPLEMENT_MODULE(FAvaDataLinkEditorModule,AvalancheDataLinkEditor)
```

Границы Ctags · строки 10–20

```
14 Вызывает UE::AvaDataLink::FEditorCommands::Register()
16 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
18 Вызывает PropertyEditorModule.RegisterCustomClassLayout(CustomizedClasses.Add_GetRef(UAvaDataLinkInstance::StaticClass()->GetFName()) , FOnGetDetailCustomizationInstance::CreateStatic(&FAvaDataLinkInstanceCustomization::MakeInstance))
```

<a id="sym-851130"></a>

## FAvaDataLinkEditorModule::ShutdownModule

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkEditorModule.cpp, строка 22 · function

```
void FAvaDataLinkEditorModule::ShutdownModule()
```

AST · строки 22–34

```
24 Вызывает UE::AvaDataLink::FEditorCommands::Unregister()
26 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
28   Перебор — for (FName CustomizedClass : CustomizedClasses)
30     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(CustomizedClass)
32   Вызывает CustomizedClasses.Reset()
```

<a id="sym-851131"></a>

## FAvaDataLinkEditorModule::StartupModule

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkEditorModule.h, строка 12 · prototype

```
void FAvaDataLinkEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-851132"></a>

## FAvaDataLinkEditorModule::ShutdownModule

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/AvaDataLinkEditorModule.h, строка 13 · prototype

```
void FAvaDataLinkEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0852.md#sym-851130)

<a id="sym-851133"></a>

## FAvaDataLinkControllerMappingsBuilder::FAvaDataLinkControllerMappingsBuilder

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.cpp, строка 11 · function

```
FAvaDataLinkControllerMappingsBuilder::FAvaDataLinkControllerMappingsBuilder(const TSharedRef<IPropertyHandle> & InControllerMappingsHandle,TWeakPtr<IDetailsView> InDetailsViewWeak)
```

AST · строки 11–16

```
12 Инициализирует — : ControllerMappingsHandle(InControllerMappingsHandle) , ArrayHandle(InControllerMappingsHandle->AsArray().ToSharedRef()) , DetailsViewWeak(InDetailsViewWeak)
15 Пустое тело функции.
```

<a id="sym-851134"></a>

## FAvaDataLinkControllerMappingsBuilder::GetName

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.cpp, строка 18 · function

```
FName FAvaDataLinkControllerMappingsBuilder::GetName() const
```

AST · строки 18–21

```
20 Возвращает ControllerMappingsHandle->GetProperty()->GetFName()
```

<a id="sym-851135"></a>

## FAvaDataLinkControllerMappingsBuilder::SetOnRebuildChildren

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.cpp, строка 23 · function

```
void FAvaDataLinkControllerMappingsBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-851136"></a>

## FAvaDataLinkControllerMappingsBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.cpp, строка 28 · function

```
void FAvaDataLinkControllerMappingsBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

AST · строки 28–47

```
30 Объявляет — FUIAction CopyAction;
31 Объявляет — FUIAction PasteAction;
32 Вызывает ControllerMappingsHandle->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
34 Вызывает InNodeRow .PropertyHandleList({ ControllerMappingsHandle }) .FilterString(ControllerMappingsHandle->GetPropertyDisplayName()) .NameContent() [ ControllerMappingsHandle->CreatePropertyNameWidget() ] .ValueContent() [ ControllerMappingsHandle->CreatePropertyValueWidget() ] .CopyAction(CopyAction) .PasteAction(PasteAction)
```

<a id="sym-851137"></a>

## FAvaDataLinkControllerMappingsBuilder::GenerateChildContent

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.cpp, строка 49 · function

```
void FAvaDataLinkControllerMappingsBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

AST · строки 49–89

```
51 Вызывает ArrayHandle->GetNumElements(CachedNumChildren)
53 Объявляет — TSharedPtr<IDetailsView> DetailsViewShared = DetailsViewWeak.Pin();
54 Объявляет — IDetailsView* DetailsView = DetailsViewShared.Get();
56 Цикл — for (uint32 ChildIndex = 0; ChildIndex < CachedNumChildren; ++ChildIndex)
58   Объявляет — TSharedRef<IPropertyHandle> ElementHandle = ArrayHandle->GetElement(ChildIndex);
60   Объявляет — TSharedPtr<IPropertyHandle> OutputFieldNameHandle = ElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaDataLinkControllerMapping, OutputFieldName));
61   Объявляет — TSharedPtr<IPropertyHandle> TargetControllerHandle = ElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaDataLinkControllerMapping, TargetController));
63   Объявляет — constexpr bool bDisplayDefaultPropertyButtons = false;
65   Операция — InChildrenBuilder .AddProperty(ElementHandle) .CustomWidget() .NameContent() [ ElementHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(300) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ OutputFieldNameHandle->CreatePropertyValueWidget(bDisplayDefaultPropertyButtons) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(5, 0, 0, 0) [ TargetControllerHandle->CreatePropertyValueWidgetWithCustomization(DetailsView) ] ]
```

<a id="sym-851138"></a>

## FAvaDataLinkControllerMappingsBuilder::GetPropertyHandle

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.cpp, строка 91 · function

```
TSharedPtr<IPropertyHandle> FAvaDataLinkControllerMappingsBuilder::GetPropertyHandle() const
```

AST · строки 91–94

```
93 Возвращает ControllerMappingsHandle
```

<a id="sym-851139"></a>

## FAvaDataLinkControllerMappingsBuilder::Tick

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.cpp, строка 96 · function

```
void FAvaDataLinkControllerMappingsBuilder::Tick(float InDeltaTime)
```

AST · строки 96–108

```
98 Объявляет — uint32 NumChildren = 0;
99 Если (ControllerMappingsHandle->GetNumChildren(NumChildren) != FPropertyAccess::Success)
101   Завершает вызов без значения
104 Если (NumChildren != CachedNumChildren)
106   Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-851140"></a>

## FAvaDataLinkControllerMappingsBuilder::FAvaDataLinkControllerMappingsBuilder

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.h, строка 13 · prototype

```
FAvaDataLinkControllerMappingsBuilder::FAvaDataLinkControllerMappingsBuilder(const TSharedRef<IPropertyHandle> & InControllerMappingsHandle,TWeakPtr<IDetailsView> InDetailsViewWeak)
```

[Разбор связанной реализации](symbols-0852.md#sym-851133)

<a id="sym-851141"></a>

## FAvaDataLinkControllerMappingsBuilder::GetName

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.h, строка 16 · prototype

```
FName FAvaDataLinkControllerMappingsBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851134)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder
```

<a id="sym-851142"></a>

## FAvaDataLinkControllerMappingsBuilder::SetOnRebuildChildren

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.h, строка 17 · prototype

```
void FAvaDataLinkControllerMappingsBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-0852.md#sym-851135)

<a id="sym-851143"></a>

## FAvaDataLinkControllerMappingsBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.h, строка 18 · prototype

```
void FAvaDataLinkControllerMappingsBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

[Разбор связанной реализации](symbols-0852.md#sym-851136)

<a id="sym-851144"></a>

## FAvaDataLinkControllerMappingsBuilder::GenerateChildContent

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.h, строка 19 · prototype

```
void FAvaDataLinkControllerMappingsBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

[Разбор связанной реализации](symbols-0852.md#sym-851137)

<a id="sym-851145"></a>

## FAvaDataLinkControllerMappingsBuilder::GetPropertyHandle

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.h, строка 20 · prototype

```
TSharedPtr<IPropertyHandle> FAvaDataLinkControllerMappingsBuilder::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851138)

<a id="sym-851146"></a>

## FAvaDataLinkControllerMappingsBuilder::InitiallyCollapsed

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.h, строка 21 · function

```
bool FAvaDataLinkControllerMappingsBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-851147"></a>

## FAvaDataLinkControllerMappingsBuilder::RequiresTick

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.h, строка 22 · function

```
bool FAvaDataLinkControllerMappingsBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-851148"></a>

## FAvaDataLinkControllerMappingsBuilder::Tick

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkControllerMappingsBuilder.h, строка 23 · prototype

```
void FAvaDataLinkControllerMappingsBuilder::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0852.md#sym-851139)

<a id="sym-851149"></a>

## FAvaDataLinkInstanceCustomization::CustomizeDetails

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkInstanceCustomization.cpp, строка 10 · function

```
void FAvaDataLinkInstanceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 10–21

```
12 Объявляет — TSharedRef<IPropertyHandle> DataLinkInstanceHandle = InDetailBuilder.GetProperty(UAvaDataLinkInstance::GetDataLinkInstancePropertyName());
13 Вызывает DataLinkInstanceHandle->MarkHiddenByCustomization()
15 Объявляет — TSharedRef<IPropertyHandle> OutputProcessorsHandle = InDetailBuilder.GetProperty(UAvaDataLinkInstance::GetOutputProcessorsPropertyName());
16 Вызывает OutputProcessorsHandle->MarkHiddenByCustomization()
18 Объявляет — IDetailCategoryBuilder& Category = InDetailBuilder.EditCategory(DataLinkInstanceHandle->GetDefaultCategoryName(), DataLinkInstanceHandle->GetDefaultCategoryText());
19 Вызывает Category.AddProperty(DataLinkInstanceHandle)
20 Вызывает Category.AddProperty(OutputProcessorsHandle)
```

<a id="sym-851150"></a>

## FAvaDataLinkInstanceCustomization::MakeInstance

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkInstanceCustomization.h, строка 10 · function

```
TSharedRef<IDetailCustomization> FAvaDataLinkInstanceCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FAvaDataLinkInstanceCustomization>()
```

<a id="sym-851151"></a>

## FAvaDataLinkInstanceCustomization::CustomizeDetails

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/Private/DetailsView/AvaDataLinkInstanceCustomization.h, строка 17 · prototype

```
void FAvaDataLinkInstanceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0852.md#sym-851149)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-851152"></a>

## AAvaSceneStateActor::AAvaSceneStateActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 15 · function

```
AAvaSceneStateActor::AAvaSceneStateActor(const FObjectInitializer & InObjectInitializer)
```

AST · строки 15–22

```
16 Инициализирует — : Super(InObjectInitializer.SetDefaultSubobjectClass<UAvaSceneStateComponent>(ASceneStateActor::SceneStateComponentName))
18 Ветка препроцессора — #if WITH_EDITOR
19   Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &AAvaSceneStateActor::OnWorldCleanup)
20   Вызывает FWorldDelegates::OnPostWorldRename.AddUObject(this, &AAvaSceneStateActor::OnWorldRenamed)
```

<a id="sym-851153"></a>

## AAvaSceneStateActor::GetDefaultActorLabel

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 25 · function

```
FString AAvaSceneStateActor::GetDefaultActorLabel() const
```

Возвращает результат TEXT с аргументами "Motion Design Scene State". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TEXT("Motion Design Scene State")
```

<a id="sym-851154"></a>

## AAvaSceneStateActor::PostLoad

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 30 · function

```
void AAvaSceneStateActor::PostLoad()
```

AST · строки 30–35

```
32 Вызывает Super::PostLoad()
33 Записывает в bListedInSceneOutliner значение true
34 Вызывает SetSceneStateBlueprint(Cast<USceneStateBlueprint>(SceneStateBlueprint))
```

<a id="sym-851155"></a>

## AAvaSceneStateActor::PostDuplicate

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 37 · function

```
void AAvaSceneStateActor::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 37–50

```
39 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
41 Если (bInDuplicateForPIE)
43   Вызывает SetSceneStateBlueprint(nullptr)
45 Иначе
47   Вызывает SetSceneStateBlueprint(Cast<USceneStateBlueprint>(SceneStateBlueprint))
48   Вызывает UpdateSceneStateClass()
```

<a id="sym-851156"></a>

## AAvaSceneStateActor::BeginDestroy

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 52 · function

```
void AAvaSceneStateActor::BeginDestroy()
```

AST · строки 52–57

```
54 Вызывает Super::BeginDestroy()
55 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
56 Вызывает FWorldDelegates::OnPostWorldRename.RemoveAll(this)
```

<a id="sym-851157"></a>

## AAvaSceneStateActor::UpdateSceneStateClass

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 59 · function

```
void AAvaSceneStateActor::UpdateSceneStateClass()
```

AST · строки 59–69

```
61 Если (SceneStateBlueprint)
63   Вызывает SetSceneStateClass(Cast<USceneStateGeneratedClass>(SceneStateBlueprint->GeneratedClass))
65 Иначе
67   Вызывает SetSceneStateClass(nullptr)
```

<a id="sym-851158"></a>

## AAvaSceneStateActor::SetSceneStateBlueprint

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 71 · function

```
void AAvaSceneStateActor::SetSceneStateBlueprint(USceneStateBlueprint * InSceneStateBlueprint)
```

AST · строки 71–84

```
73 Если (SceneStateBlueprint)
75   Вызывает SceneStateBlueprint->OnCompiled().RemoveAll(this)
78 Записывает в SceneStateBlueprint значение InSceneStateBlueprint
80 Если (SceneStateBlueprint)
82   Вызывает SceneStateBlueprint->OnCompiled().AddUObject(this, &AAvaSceneStateActor::OnSceneStateRecompiled)
```

<a id="sym-851159"></a>

## AAvaSceneStateActor::OnSceneStateRecompiled

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 86 · function

```
void AAvaSceneStateActor::OnSceneStateRecompiled(UBlueprint * InCompiledBlueprint)
```

AST · строки 86–90

```
88 Вызывает ensure(InCompiledBlueprint == SceneStateBlueprint)
89 Вызывает UpdateSceneStateClass()
```

<a id="sym-851160"></a>

## AAvaSceneStateActor::OnWorldRenamed

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 92 · function

```
void AAvaSceneStateActor::OnWorldRenamed(UWorld * InNewWorld)
```

AST · строки 92–100

```
96 Если (SceneStateBlueprint)
98   Вызывает SceneStateBlueprint->Rename(*SceneStateBlueprint->GetName(), SceneStateBlueprint->GetOuter(), REN_DontCreateRedirectors)
```

<a id="sym-851161"></a>

## AAvaSceneStateActor::OnWorldCleanup

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 102 · function

```
void AAvaSceneStateActor::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

AST · строки 102–116

```
104 Если (!bInCleanupResources || !SceneStateBlueprint)
106   Завершает вызов без значения
110 Если (GetTypedOuter<UWorld>() != InWorld)
112   Завершает вызов без значения
115 Вызывает CleanupSceneState()
```

<a id="sym-851162"></a>

## AAvaSceneStateActor::CleanupSceneState

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateActor.cpp, строка 118 · function

```
void AAvaSceneStateActor::CleanupSceneState()
```

AST · строки 118–133

```
120 Если (SceneStateBlueprint)
122   Объявляет — const FName ObjectName = MakeUniqueObjectName(GetTransientPackage() , SceneStateBlueprint->GetClass() , FName(*FString::Printf(TEXT("%s_Trashed"), *SceneStateBlueprint->GetName())));
126   Вызывает SceneStateBlueprint->Rename(*ObjectName.ToString() , GetTransientPackage() , REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty)
131 Вызывает SetSceneStateBlueprint(nullptr)
132 Вызывает SetSceneStateClass(nullptr)
```

<a id="sym-851163"></a>

## UAvaSceneStateComponent::UAvaSceneStateComponent

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateComponent.cpp, строка 6 · function

```
UAvaSceneStateComponent::UAvaSceneStateComponent(const FObjectInitializer & InObjectInitializer)
```

AST · строки 6–9

```
7 Инициализирует — : Super(InObjectInitializer.SetDefaultSubobjectClass<UAvaSceneStatePlayer>(UAvaSceneStateComponent::SceneStatePlayerName))
8 Пустое тело функции.
```

<a id="sym-851164"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaSceneState,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-851165"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaSceneState)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-851166"></a>

## UAvaSceneStatePlayer::UAvaSceneStatePlayer

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStatePlayer.cpp, строка 5 · function

```
UAvaSceneStatePlayer::UAvaSceneStatePlayer()
```

AST · строки 5–10

```
7 Ветка препроцессора — #if WITH_EDITOR
8   Записывает в bEditableSceneStateClass значение false
```

<a id="sym-851167"></a>

## UAvaSceneStateSchema::OnIsTaskStructAllowed

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateSchema.cpp, строка 12 · function

```
bool UAvaSceneStateSchema::OnIsTaskStructAllowed(TSubScriptStructOf<FSceneStateTask> InTaskStruct) const
```

AST · строки 12–22

```
15 Объявляет — constexpr bool bIncludeSuperStructs = false;
16 Возвращает UE::SceneState::Editor::StructHasAnyMetaData(InTaskStruct, { UE::SceneState::Editor::MD_CoreTask, UE::SceneState::Editor::MD_UtilityTask, UE::AvaSceneState::Editor::MD_MotionDesignTask, }, bIncludeSuperStructs)
```

<a id="sym-851168"></a>

## UE::AvaSceneState::FindSceneInterface

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateUtils.cpp, строка 12 · function

```
IAvaSceneInterface * UE::AvaSceneState::FindSceneInterface(const FSceneStateExecutionContext & InContext)
```

AST · строки 12–35

```
14 Объявляет — UObject* ContextObject = InContext.GetContextObject();
15 Если (!ContextObject)
17   Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] Scene State could not find a valid Context Object", *InContext.GetExecutionContextName())
18   Возвращает nullptr
21 Объявляет — ULevel* ContextLevel = Cast<ULevel>(ContextObject);
22 Если (!ContextLevel)
24   Записывает в ContextLevel значение ContextObject->GetTypedOuter<ULevel>()
27 Объявляет — IAvaSceneInterface* SceneInterface = UAvaSceneSubsystem::FindSceneInterface(ContextLevel);
28 Если (!SceneInterface)
30   Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] Failed to find Motion Design Scene Interface!", *InContext.GetExecutionContextName())
31   Возвращает nullptr
34 Возвращает SceneInterface
```

<a id="sym-851169"></a>

## UE::AvaSceneState::FindSceneInterface

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/AvaSceneStateUtils.h, строка 10 · prototype

```
IAvaSceneInterface * UE::AvaSceneState::FindSceneInterface(const FSceneStateExecutionContext & InContext)
```

[Разбор связанной реализации](symbols-0852.md#sym-851168)

<a id="sym-851170"></a>

## UAvaSceneStateRCEventBehaviorNode::UAvaSceneStateRCEventBehaviorNode

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCEventBehaviorNode.cpp, строка 12 · function

```
UAvaSceneStateRCEventBehaviorNode::UAvaSceneStateRCEventBehaviorNode()
```

AST · строки 12–16

```
14 Записывает в DisplayName значение LOCTEXT("DisplayName", "Broadcast Event")
15 Записывает в BehaviorDescription значение LOCTEXT("Description", "Broadcasts a defined event after applying the actions")
```

<a id="sym-851171"></a>

## UAvaSceneStateRCEventBehaviorNode::Execute

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCEventBehaviorNode.cpp, строка 18 · function

```
bool UAvaSceneStateRCEventBehaviorNode::Execute(URCBehaviour * InBehavior) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–21

```
20 Возвращает true
```

<a id="sym-851172"></a>

## UAvaSceneStateRCEventBehaviorNode::IsSupported

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCEventBehaviorNode.cpp, строка 23 · function

```
bool UAvaSceneStateRCEventBehaviorNode::IsSupported(URCBehaviour * InBehavior) const
```

AST · строки 23–28

```
25 Возвращает InBehavior && InBehavior->IsA<UAvaSceneStateRCEventBehavior>() && UE::SceneState::GetContextWorld(InBehavior)
```

<a id="sym-851173"></a>

## UAvaSceneStateRCEventBehaviorNode::OnPassed

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCEventBehaviorNode.cpp, строка 30 · function

```
void UAvaSceneStateRCEventBehaviorNode::OnPassed(URCBehaviour * InBehavior) const
```

AST с фрагментами · строки 30–40

```
32 Если (const UWorld* World = UE::SceneState::GetContextWorld(InBehavior))
34   Вызывает UE::SceneState::BroadcastEvent(World, Event)
36 Иначе
38   Вызывает UE_LOGF(LogAvaSceneState, Error, "BroadcastEvent failed. Behavior node %ls could not find a valid world.", *GetFullName())
```

<a id="sym-851174"></a>

## UAvaSceneStateRCEventBehaviorNode::GetBehaviourClass

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCEventBehaviorNode.cpp, строка 42 · function

```
UClass * UAvaSceneStateRCEventBehaviorNode::GetBehaviourClass() const
```

Возвращает результат UAvaSceneStateRCEventBehavior::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает UAvaSceneStateRCEventBehavior::StaticClass()
```

<a id="sym-851175"></a>

## UE::AvaSceneState::Private::FPromotionCopy::CopySingle

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTask.cpp, строка 35 · function

```
bool UE::AvaSceneState::Private::FPromotionCopy::CopySingle(const FCopyInfo & InCopyInfo,const InSourcePropertyType & InSourceProperty)
```

AST · строки 35–48

```
37 Операция — using FSourceCppType = InSourcePropertyType::TCppType;
38 Операция — using FTargetCppType = InTargetPropertyType::TCppType;
40 Операция — static_assert(std::is_convertible_v<FSourceCppType, FTargetCppType>);
42 Если (InTargetPropertyType* TargetProperty = CastField<InTargetPropertyType>(InCopyInfo.TargetProperty))
44   Вызывает TargetProperty->SetPropertyValue(InCopyInfo.TargetMemory, InSourceProperty.GetPropertyValue(InCopyInfo.SourceMemory))
45   Возвращает true
47 Возвращает false
```

<a id="sym-851176"></a>

## UE::AvaSceneState::Private::FPromotionCopy::Copy

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTask.cpp, строка 53 · function

```
bool UE::AvaSceneState::Private::FPromotionCopy::Copy(const FCopyInfo & InCopyInfo)
```

AST · строки 53–60

```
55 Если (const InSourcePropertyType* SourceProperty = CastField<InSourcePropertyType>(InCopyInfo.SourceProperty))
57   Возвращает (this->CopySingle<InTargetPropertyTypes>(InCopyInfo, *SourceProperty) || ...)
59 Возвращает false
```

<a id="sym-851177"></a>

## UE::AvaSceneState::Private::PromoteCopy

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTask.cpp, строка 63 · function

```
bool UE::AvaSceneState::Private::PromoteCopy(const FCopyInfo & InCopyInfo)
```

AST · строки 63–78

```
66 Возвращает FPromotionCopy<FBoolProperty>().Copy<FByteProperty, FIntProperty, FUInt32Property, FInt64Property, FFloatProperty, FDoubleProperty>(InCopyInfo) // Byte Promotion || FPromotionCopy<FByteProperty>().Copy<FIntProperty, FUInt32Property, FInt64Property, FFloatProperty, FDoubleProperty>(InCopyInfo) // Int32 Promotions || FPromotionCopy<FIntProperty>().Copy<FInt64Property, FFloatProperty, FDoubleProperty>(InCopyInfo) // Uint32 Promotions || FPromotionCopy<FUInt32Property>().Copy<FInt64Property, FFloatProperty, FDoubleProperty>(InCopyInfo) // Float Promotions || FPromotionCopy<FFloatProperty>().Copy<FIntProperty, FInt64Property, FDoubleProperty>(InCopyInfo) // Double Promotions || FPromotionCopy<FDoubleProperty>().Copy<FIntProperty, FInt64Property, FFloatProperty>(InCopyInfo)
```

<a id="sym-851178"></a>

## FAvaSceneStateRCTask::FAvaSceneStateRCTask

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTask.cpp, строка 82 · function

```
FAvaSceneStateRCTask::FAvaSceneStateRCTask()
```

Передаёт управление SetFlags с аргументами ESceneStateTaskFlags::HasBindingExtension. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает SetFlags(ESceneStateTaskFlags::HasBindingExtension)
```

<a id="sym-851179"></a>

## FAvaSceneStateRCTask::OnGetTaskInstanceType

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTask.cpp, строка 88 · function

```
const UScriptStruct * FAvaSceneStateRCTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-851180"></a>

## FAvaSceneStateRCTask::OnBuildTaskInstance

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTask.cpp, строка 93 · function

```
void FAvaSceneStateRCTask::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

AST · строки 93–101

```
95 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
97 Объявляет — const FGuid OldControllerValuesId = Instance.ControllerValuesId;
98 Записывает в Instance.ControllerValuesId значение FGuid::NewGuid()
100 Вызывает UE::SceneState::HandleStructIdChanged(*InOuter, OldControllerValuesId, Instance.ControllerValuesId)
```

<a id="sym-851181"></a>

## FAvaSceneStateRCTask::OnGetBindingExtension

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTask.cpp, строка 104 · function

```
const FSceneStateTaskBindingExtension * FAvaSceneStateRCTask::OnGetBindingExtension() const
```

Применяет унарный оператор & к Binding и возвращает результат.

AST · строки 104–107

```
106 Возвращает &Binding
```

<a id="sym-851182"></a>

## FAvaSceneStateRCTask::OnStart

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTask.cpp, строка 109 · function

```
void FAvaSceneStateRCTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST с фрагментами · строки 109–218

```
111 Операция — ON_SCOPE_EXIT { Finish(InContext, InTaskInstance); }
116 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
118 Объявляет — const UPropertyBag* SourcePropertyBag = Instance.ControllerValues.GetPropertyBagStruct();
119 Объявляет — const uint8* SourceValuesMemory = Instance.ControllerValues.GetValue().GetMemory();
120 Если (!SourcePropertyBag)
122   Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] No valid source data to copy from!", *InContext.GetExecutionContextName())
123   Завершает вызов без значения
126 Объявляет — URemoteControlPreset* Preset;
127 Объявляет — FStructView TargetControllerDataView;
128 Если (!GetControllerDataView(InContext, TargetControllerDataView, Preset))
130   Завершает вызов без значения
134 Объявляет — TArray<URCController*> ModifiedControllers;
135 Вызывает ModifiedControllers.Reserve(Instance.ControllerValues.GetNumPropertiesInBag())
137 Перебор — for (const FPropertyBagPropertyDesc& SourcePropertyDesc : SourcePropertyBag->GetPropertyDescs())
139   Если (!SourcePropertyDesc.CachedProperty)
141     Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] Property '%ls' was not invalid in the controller values!" , *InContext.GetExecutionContextName() , *SourcePropertyDesc.Name.ToString())
144     Переходит к следующей итерации — continue;
147   Объявляет — const FAvaSceneStateRCControllerMapping* ControllerMapping = Instance.ControllerMappings.FindByKey(SourcePropertyDesc.ID);
148   Если (!ControllerMapping)
150     Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] Property '%ls' was not found in the controller mappings!" , *InContext.GetExecutionContextName() , *SourcePropertyDesc.Name.ToString())
153     Переходит к следующей итерации — continue;
156   Объявляет — URCController* const Controller = Cast<URCController>(ControllerMapping->TargetController.FindController(Preset));
157   Если (!Controller)
159     Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] Controller '%ls' was not found in preset '%ls'!" , *InContext.GetExecutionContextName() , *SourcePropertyDesc.Name.ToString() , *Preset->GetName())
163     Переходит к следующей итерации — continue;
166   Объявляет — FProperty* const TargetProperty = Controller->GetProperty();
167   Если (!TargetProperty)
169     Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] Controller '%ls' has invalid target property in preset '%ls'" , *InContext.GetExecutionContextName() , *Controller->DisplayName.ToString() , *Preset->GetName())
173     Переходит к следующей итерации — continue;
176   Объявляет — const UE::PropertyBinding::EPropertyCompatibility Compatibility = UE::PropertyBinding::GetPropertyCompatibility(SourcePropertyDesc.CachedProperty, TargetProperty);
177   Если (Compatibility == UE::PropertyBinding::EPropertyCompatibility::Incompatible)
179     Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] Controller '%ls' has type incompatibility in preset '%ls'" , *InContext.GetExecutionContextName() , *Controller->DisplayName.ToString() , *Preset->GetName())
183     Переходит к следующей итерации — continue;
186   Объявляет — const uint8* SourceMemory = SourcePropertyDesc.CachedProperty->ContainerPtrToValuePtr<uint8>(SourceValuesMemory);
187   Объявляет — uint8* TargetMemory = TargetProperty->ContainerPtrToValuePtr<uint8>(TargetControllerDataView.GetMemory());
189   Выбор ветви — switch (Compatibility)
191     Ветка UE::PropertyBinding::EPropertyCompatibility::Compatible
192       Вызывает TargetProperty->CopyCompleteValue(TargetMemory, SourceMemory)
193       Вызывает ModifiedControllers.AddUnique(Controller)
194       Выходит из ближайшего цикла или switch — break;
196     Ветка UE::PropertyBinding::EPropertyCompatibility::Promotable
197       Вызывает ensureMsgf(UE::AvaSceneState::Private::PromoteCopy({ .SourceProperty = SourcePropertyDesc.CachedProperty, .SourceMemory = SourceMemory, .TargetProperty = TargetProperty, .TargetMemory = TargetMemory }), TEXT("Promotion failed even though compatibility was deemed as 'promotable'."))
203       Вызывает ModifiedControllers.AddUnique(Controller)
204       Выходит из ближайшего цикла или switch — break;
208 Объявляет — TSet<FGuid> ModifiedControllerIds;
209 Вызывает ModifiedControllerIds.Reserve(ModifiedControllers.Num())
211 Перебор — for (URCController* Controller : ModifiedControllers)
213   Вызывает Controller->OnModifyPropertyValue()
214   Вызывает ModifiedControllerIds.Add(Controller->Id)
217 Вызывает Preset->OnControllerModified().Broadcast(Preset, ModifiedControllerIds)
```

<a id="sym-851183"></a>

## FAvaSceneStateRCTask::GetControllerDataView

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTask.cpp, строка 220 · function

```
bool FAvaSceneStateRCTask::GetControllerDataView(const FSceneStateExecutionContext & InContext,FStructView & OutControllerView,URemoteControlPreset * & OutPreset) const
```

AST · строки 220–244

```
222 Объявляет — const IAvaSceneInterface* const SceneInterface = UE::AvaSceneState::FindSceneInterface(InContext);
223 Если (!SceneInterface)
225   Возвращает false
228 Записывает в OutPreset значение SceneInterface->GetRemoteControlPreset()
229 Если (!OutPreset)
231   Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] Failed to find Remote Control Preset in Scene!", *InContext.GetExecutionContextName())
232   Возвращает false
235 Объявляет — URCVirtualPropertyContainerBase* const ControllerContainer = OutPreset->GetControllerContainer();
236 Если (!ControllerContainer)
238   Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] Failed to find Remote Control Preset in Scene!", *InContext.GetExecutionContextName())
239   Возвращает false
242 Записывает в OutControllerView значение ControllerContainer->GetPropertyBagMutableValue()
243 Возвращает OutControllerView.IsValid()
```

<a id="sym-851184"></a>

## FAvaSceneStateRCTaskBinding::VisitBindingDescs

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTaskBinding.cpp, строка 7 · function

```
void FAvaSceneStateRCTaskBinding::VisitBindingDescs(FStructView InTaskInstance,TFunctionRef<void (const UE::SceneState::FTaskBindingDesc &)> InFunctor) const
```

AST · строки 7–22

```
9 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
11 Если (Instance.ControllerValues.IsValid())
13   Объявляет — UE::SceneState::FTaskBindingDesc BindingDesc;
15   Записывает в BindingDesc.Id значение Instance.ControllerValuesId
16   Записывает в BindingDesc.Name значение TEXT("ControllerValues")
17   Записывает в BindingDesc.DataView значение Instance.ControllerValues.GetMutableValue()
18   Записывает в BindingDesc.DataIndex значение CONTROLLER_VALUES_DATA_INDEX
20   Вызывает InFunctor(BindingDesc)
```

<a id="sym-851185"></a>

## FAvaSceneStateRCTaskBinding::SetBindingBatch

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTaskBinding.cpp, строка 24 · function

```
void FAvaSceneStateRCTaskBinding::SetBindingBatch(uint16 InDataIndex,uint16 InBatchIndex)
```

AST · строки 24–30

```
26 Если (InDataIndex == CONTROLLER_VALUES_DATA_INDEX)
28   Записывает в ControllerValuesBatchIndex значение InBatchIndex
```

<a id="sym-851186"></a>

## FAvaSceneStateRCTaskBinding::FindDataById

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTaskBinding.cpp, строка 32 · function

```
bool FAvaSceneStateRCTaskBinding::FindDataById(FStructView InTaskInstance,const FGuid & InStructId,FStructView & OutDataView,uint16 & OutDataIndex) const
```

AST · строки 32–42

```
34 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
35 Если (Instance.ControllerValuesId == InStructId && Instance.ControllerValues.IsValid())
37   Записывает в OutDataView значение Instance.ControllerValues.GetMutableValue()
38   Записывает в OutDataIndex значение CONTROLLER_VALUES_DATA_INDEX
39   Возвращает true
41 Возвращает false
```

<a id="sym-851187"></a>

## FAvaSceneStateRCTaskBinding::FindDataByIndex

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTaskBinding.cpp, строка 45 · function

```
bool FAvaSceneStateRCTaskBinding::FindDataByIndex(FStructView InTaskInstance,uint16 InDataIndex,FStructView & OutDataView) const
```

AST · строки 45–54

```
47 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
48 Если (InDataIndex == CONTROLLER_VALUES_DATA_INDEX && Instance.ControllerValues.IsValid())
50   Записывает в OutDataView значение Instance.ControllerValues.GetMutableValue()
51   Возвращает true
53 Возвращает false
```

<a id="sym-851188"></a>

## FAvaSceneStateRCTaskBinding::VisitBindingBatches

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/RemoteControl/AvaSceneStateRCTaskBinding.cpp, строка 56 · function

```
void FAvaSceneStateRCTaskBinding::VisitBindingBatches(FStructView InTaskInstance,TFunctionRef<void (uint16,FStructView)> InFunctor) const
```

AST · строки 56–64

```
58 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
60 Если (Instance.ControllerValues.IsValid())
62   Вызывает InFunctor(ControllerValuesBatchIndex, Instance.ControllerValues.GetMutableValue())
```

<a id="sym-851189"></a>

## FAvaSceneStatePlaySequenceTask::OnGetTaskInstanceType

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/Sequence/AvaSceneStatePlaySequenceTask.cpp, строка 15 · function

```
const UScriptStruct * FAvaSceneStatePlaySequenceTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-851190"></a>

## FAvaSceneStatePlaySequenceTask::OnStart

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/Sequence/AvaSceneStatePlaySequenceTask.cpp, строка 21 · function

```
void FAvaSceneStatePlaySequenceTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 21–58

```
23 Объявляет — const IAvaSceneInterface* const SceneInterface = UE::AvaSceneState::FindSceneInterface(InContext);
24 Если (!SceneInterface)
26   Вызывает Finish(InContext, InTaskInstance)
27   Завершает вызов без значения
30 Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = SceneInterface->GetPlaybackObject();
31 Если (!PlaybackObject)
33   Вызывает UE_LOGF(LogAvaSceneState, Warning, "[%ls] Failed to find Playback Object in Scene Interface!", *InContext.GetExecutionContextName())
34   Вызывает Finish(InContext, InTaskInstance)
35   Завершает вызов без значения
38 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
40 Записывает в Instance.OnSequenceFinishedHandle значение UAvaSequencePlayer::OnSequenceFinished() .AddStatic(&FAvaSceneStatePlaySequenceTask::OnSequenceStopped, UE::SceneState::FTaskExecutionContext(*this, InContext))
43 Выбор ветви — switch (Instance.SequenceQueryType)
45   Ветка EAvaTransitionSequenceQueryType::Name
46     Записывает в Instance.SequencePlayers значение PlaybackObject->PlaySequencesByLabel(Instance.SequenceName, Instance.PlaySettings)
47     Выходит из ближайшего цикла или switch — break;
49   Ветка EAvaTransitionSequenceQueryType::Tag
50     Записывает в Instance.SequencePlayers значение PlaybackObject->PlaySequencesByTag(Instance.SequenceTag, /*bPerformExactMatch*/true, Instance.PlaySettings)
51     Выходит из ближайшего цикла или switch — break;
54 Если (Instance.SequencePlayers.IsEmpty() || Instance.WaitType == EAvaTransitionSequenceWaitType::NoWait)
56   Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-851191"></a>

## FAvaSceneStatePlaySequenceTask::OnStop

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/Sequence/AvaSceneStatePlaySequenceTask.cpp, строка 60 · function

```
void FAvaSceneStatePlaySequenceTask::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

AST · строки 60–66

```
62 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
64 Вызывает UAvaSequencePlayer::OnSequenceFinished().Remove(Instance.OnSequenceFinishedHandle)
65 Вызывает Instance.OnSequenceFinishedHandle.Reset()
```

<a id="sym-851192"></a>

## FAvaSceneStatePlaySequenceTask::OnSequenceStopped

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/Sequence/AvaSceneStatePlaySequenceTask.cpp, строка 68 · function

```
void FAvaSceneStatePlaySequenceTask::OnSequenceStopped(UAvaSequencePlayer * InPlayer,UAvaSequence * InSequence,UE::SceneState::FTaskExecutionContext InTaskContext)
```

AST · строки 68–82

```
70 Объявляет — FInstanceDataType* Instance = InTaskContext.GetTaskInstance().GetPtr<FInstanceDataType>();
71 Если (!Instance)
73   Вызывает InTaskContext.FinishTask()
74   Завершает вызов без значения
77 Вызывает Instance->SequencePlayers.Remove(InPlayer)
78 Если (Instance->SequencePlayers.IsEmpty())
80   Вызывает InTaskContext.FinishTask()
```

<a id="sym-851193"></a>

## FAvaSceneStateSpawnerTickerTask::OnGetTaskInstanceType

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/Ticker/AvaSceneStateSpawnerTickerTask.cpp, строка 11 · function

```
const UScriptStruct * FAvaSceneStateSpawnerTickerTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-851194"></a>

## FAvaSceneStateSpawnerTickerTask::ShouldSpawnActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/Ticker/AvaSceneStateSpawnerTickerTask.cpp, строка 17 · function

```
bool FAvaSceneStateSpawnerTickerTask::ShouldSpawnActor(FStructView InTaskInstance,FText & OutErrorMessage) const
```

AST · строки 17–33

```
19 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
20 Если (!Instance.Ticker)
22   Записывает в OutErrorMessage значение LOCTEXT("Error_InvalidTickerActor", "Specified ticker actor is invalid.")
23   Возвращает false
26 Если (!Instance.Ticker->FindComponentByClass<UAvaTickerComponent>())
28   Записывает в OutErrorMessage значение LOCTEXT("Error_NoTickerComponent", "Specified actor does not contain a ticker component.")
29   Возвращает false
32 Возвращает true
```

<a id="sym-851195"></a>

## FAvaSceneStateSpawnerTickerTask::OnActorSpawned

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Private/Ticker/AvaSceneStateSpawnerTickerTask.cpp, строка 35 · function

```
void FAvaSceneStateSpawnerTickerTask::OnActorSpawned(AActor * InActorChecked,FStructView InTaskInstance) const
```

AST · строки 35–54

```
37 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
40 Если (!ensureMsgf(Instance.Ticker, TEXT("Valid ticker actor unexpectedly not found in task instance")))
42   Завершает вызов без значения
45 Объявляет — UAvaTickerComponent* TickerComponent = Instance.Ticker->FindComponentByClass<UAvaTickerComponent>();
48 Если (!ensureMsgf(TickerComponent, TEXT("Ticker actor %s expected to have a ticker component"), *Instance.Ticker->GetActorNameOrLabel()))
50   Завершает вызов без значения
53 Вызывает TickerComponent->QueueActor(InActorChecked)
```

<a id="sym-851196"></a>

## AAvaSceneStateActor::AAvaSceneStateActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 23 · prototype

```
AAvaSceneStateActor::AAvaSceneStateActor(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0852.md#sym-851152)

<a id="sym-851197"></a>

## AAvaSceneStateActor::GetDefaultActorLabel

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 28 · prototype

```
FString AAvaSceneStateActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851153)

Комментарий исходника

```
~ Begin AActor
```

<a id="sym-851198"></a>

## AAvaSceneStateActor::IsUserManaged

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 29 · function

```
bool AAvaSceneStateActor::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-851199"></a>

## AAvaSceneStateActor::SupportsExternalPackaging

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 30 · function

```
bool AAvaSceneStateActor::SupportsExternalPackaging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-851200"></a>

## AAvaSceneStateActor::PostLoad

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 34 · prototype

```
void AAvaSceneStateActor::PostLoad()
```

[Разбор связанной реализации](symbols-0852.md#sym-851154)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-851201"></a>

## AAvaSceneStateActor::PostDuplicate

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 35 · prototype

```
void AAvaSceneStateActor::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0852.md#sym-851155)

<a id="sym-851202"></a>

## AAvaSceneStateActor::BeginDestroy

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 36 · prototype

```
void AAvaSceneStateActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0852.md#sym-851156)

<a id="sym-851203"></a>

## AAvaSceneStateActor::UpdateSceneStateClass

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 40 · prototype

```
UE_API void AAvaSceneStateActor::UpdateSceneStateClass()
```

[Разбор связанной реализации](symbols-0852.md#sym-851157)

Комментарий исходника

```
Updates the scene state class to the latest generated class from the scene state blueprint if valid
```

<a id="sym-851204"></a>

## AAvaSceneStateActor::SetSceneStateBlueprint

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 42 · prototype

```
UE_API void AAvaSceneStateActor::SetSceneStateBlueprint(USceneStateBlueprint * InSceneStateBlueprint)
```

[Разбор связанной реализации](symbols-0852.md#sym-851158)

<a id="sym-851205"></a>

## AAvaSceneStateActor::OnSceneStateRecompiled

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 45 · prototype

```
void AAvaSceneStateActor::OnSceneStateRecompiled(UBlueprint * InCompiledBlueprint)
```

[Разбор связанной реализации](symbols-0852.md#sym-851159)

Комментарий исходника

```
Called when the scene state blueprint is compiled
```

<a id="sym-851206"></a>

## AAvaSceneStateActor::OnWorldRenamed

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 48 · prototype

```
void AAvaSceneStateActor::OnWorldRenamed(UWorld * InNewWorld)
```

[Разбор связанной реализации](symbols-0852.md#sym-851160)

Комментарий исходника

```
Called when the world is renamed
```

<a id="sym-851207"></a>

## AAvaSceneStateActor::OnWorldCleanup

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 51 · prototype

```
void AAvaSceneStateActor::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

[Разбор связанной реализации](symbols-0852.md#sym-851161)

Комментарий исходника

```
Called on World destruction / change to clean up scene state blueprint resources
```

<a id="sym-851208"></a>

## AAvaSceneStateActor::CleanupSceneState

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateActor.h, строка 57 · prototype

```
UE_API void AAvaSceneStateActor::CleanupSceneState()
```

[Разбор связанной реализации](symbols-0852.md#sym-851162)

Комментарий исходника

```
Cleans up scene state resources
```

<a id="sym-851209"></a>

## UAvaSceneStateComponent::UAvaSceneStateComponent

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateComponent.h, строка 13 · prototype

```
UAvaSceneStateComponent::UAvaSceneStateComponent(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0852.md#sym-851163)

<a id="sym-851210"></a>

## UAvaSceneStatePlayer::UAvaSceneStatePlayer

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStatePlayer.h, строка 13 · prototype

```
UAvaSceneStatePlayer::UAvaSceneStatePlayer()
```

[Разбор связанной реализации](symbols-0852.md#sym-851166)

<a id="sym-851211"></a>

## UAvaSceneStateSchema::OnIsTaskStructAllowed

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/AvaSceneStateSchema.h, строка 30 · prototype

```
UE_API bool UAvaSceneStateSchema::OnIsTaskStructAllowed(TSubScriptStructOf<FSceneStateTask> InTaskStruct) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851167)

<a id="sym-851212"></a>

## UAvaSceneStateRCEventBehaviorNode::UAvaSceneStateRCEventBehaviorNode

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCEventBehaviorNode.h, строка 15 · prototype

```
UAvaSceneStateRCEventBehaviorNode::UAvaSceneStateRCEventBehaviorNode()
```

[Разбор связанной реализации](symbols-0852.md#sym-851170)

<a id="sym-851213"></a>

## UAvaSceneStateRCEventBehaviorNode::Execute

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCEventBehaviorNode.h, строка 19 · prototype

```
bool UAvaSceneStateRCEventBehaviorNode::Execute(URCBehaviour * InBehavior) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851171)

Комментарий исходника

```
~ Begin URCBehaviourNode
```

<a id="sym-851214"></a>

## UAvaSceneStateRCEventBehaviorNode::IsSupported

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCEventBehaviorNode.h, строка 20 · prototype

```
bool UAvaSceneStateRCEventBehaviorNode::IsSupported(URCBehaviour * InBehavior) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851172)

<a id="sym-851215"></a>

## UAvaSceneStateRCEventBehaviorNode::OnPassed

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCEventBehaviorNode.h, строка 21 · prototype

```
void UAvaSceneStateRCEventBehaviorNode::OnPassed(URCBehaviour * InBehavior) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851173)

<a id="sym-851216"></a>

## UAvaSceneStateRCEventBehaviorNode::GetBehaviourClass

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCEventBehaviorNode.h, строка 22 · prototype

```
UClass * UAvaSceneStateRCEventBehaviorNode::GetBehaviourClass() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851174)

<a id="sym-851217"></a>

## FAvaSceneStateRCControllerMapping::operator ==

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTask.h, строка 21 · function

```
bool FAvaSceneStateRCControllerMapping::operator ==(const FGuid & InPropertyId) const
```

Результат определяет оператор == для левого операнда SourcePropertyId и правого операнда InPropertyId.

AST · строки 21–24

```
23 Возвращает SourcePropertyId == InPropertyId
```

<a id="sym-851218"></a>

## FAvaSceneStateRCTask::FAvaSceneStateRCTask

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTask.h, строка 64 · prototype

```
FAvaSceneStateRCTask::FAvaSceneStateRCTask()
```

[Разбор связанной реализации](symbols-0852.md#sym-851178)

<a id="sym-851219"></a>

## FAvaSceneStateRCTask::OnGetTaskInstanceType

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTask.h, строка 69 · prototype

```
const UScriptStruct * FAvaSceneStateRCTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851179)

<a id="sym-851220"></a>

## FAvaSceneStateRCTask::OnBuildTaskInstance

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTask.h, строка 70 · prototype

```
void FAvaSceneStateRCTask::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851180)

<a id="sym-851221"></a>

## FAvaSceneStateRCTask::OnGetBindingExtension

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTask.h, строка 72 · prototype

```
const FSceneStateTaskBindingExtension * FAvaSceneStateRCTask::OnGetBindingExtension() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851181)

<a id="sym-851222"></a>

## FAvaSceneStateRCTask::OnStart

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTask.h, строка 73 · prototype

```
void FAvaSceneStateRCTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851182)

<a id="sym-851223"></a>

## FAvaSceneStateRCTask::GetControllerDataView

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTask.h, строка 77 · prototype

```
bool FAvaSceneStateRCTask::GetControllerDataView(const FSceneStateExecutionContext & InContext,FStructView & OutControllerView,URemoteControlPreset * & OutPreset) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851183)

<a id="sym-851224"></a>

## FAvaSceneStateRCTaskBinding::VisitBindingDescs

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTaskBinding.h, строка 23 · prototype

```
void FAvaSceneStateRCTaskBinding::VisitBindingDescs(FStructView InTaskInstance,TFunctionRef<void (const UE::SceneState::FTaskBindingDesc &)> InFunctor) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851184)

<a id="sym-851225"></a>

## FAvaSceneStateRCTaskBinding::SetBindingBatch

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTaskBinding.h, строка 24 · prototype

```
void FAvaSceneStateRCTaskBinding::SetBindingBatch(uint16 InDataIndex,uint16 InBatchIndex)
```

[Разбор связанной реализации](symbols-0852.md#sym-851185)

<a id="sym-851226"></a>

## FAvaSceneStateRCTaskBinding::FindDataById

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTaskBinding.h, строка 25 · prototype

```
bool FAvaSceneStateRCTaskBinding::FindDataById(FStructView InTaskInstance,const FGuid & InStructId,FStructView & OutDataView,uint16 & OutDataIndex) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851186)

<a id="sym-851227"></a>

## FAvaSceneStateRCTaskBinding::FindDataByIndex

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTaskBinding.h, строка 27 · prototype

```
bool FAvaSceneStateRCTaskBinding::FindDataByIndex(FStructView InTaskInstance,uint16 InDataIndex,FStructView & OutDataView) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851187)

<a id="sym-851228"></a>

## FAvaSceneStateRCTaskBinding::VisitBindingBatches

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/RemoteControl/AvaSceneStateRCTaskBinding.h, строка 28 · prototype

```
void FAvaSceneStateRCTaskBinding::VisitBindingBatches(FStructView InTaskInstance,TFunctionRef<void (uint16,FStructView)> InFunctor) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851188)

<a id="sym-851229"></a>

## FAvaSceneStatePlaySequenceTask::OnGetTaskInstanceType

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/Sequence/AvaSceneStatePlaySequenceTask.h, строка 62 · prototype

```
const UScriptStruct * FAvaSceneStatePlaySequenceTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851189)

<a id="sym-851230"></a>

## FAvaSceneStatePlaySequenceTask::OnStart

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/Sequence/AvaSceneStatePlaySequenceTask.h, строка 64 · prototype

```
void FAvaSceneStatePlaySequenceTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851190)

<a id="sym-851231"></a>

## FAvaSceneStatePlaySequenceTask::OnStop

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/Sequence/AvaSceneStatePlaySequenceTask.h, строка 65 · prototype

```
void FAvaSceneStatePlaySequenceTask::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851191)

<a id="sym-851232"></a>

## FAvaSceneStatePlaySequenceTask::OnSequenceStopped

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/Sequence/AvaSceneStatePlaySequenceTask.h, строка 69 · prototype

```
void FAvaSceneStatePlaySequenceTask::OnSequenceStopped(UAvaSequencePlayer * InPlayer,UAvaSequence * InSequence,UE::SceneState::FTaskExecutionContext InTaskContext)
```

[Разбор связанной реализации](symbols-0852.md#sym-851192)

<a id="sym-851233"></a>

## FAvaSceneStateSpawnerTickerTask::OnGetTaskInstanceType

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/Ticker/AvaSceneStateSpawnerTickerTask.h, строка 34 · prototype

```
UE_API const UScriptStruct * FAvaSceneStateSpawnerTickerTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851193)

<a id="sym-851234"></a>

## FAvaSceneStateSpawnerTickerTask::ShouldSpawnActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/Ticker/AvaSceneStateSpawnerTickerTask.h, строка 39 · prototype

```
UE_API bool FAvaSceneStateSpawnerTickerTask::ShouldSpawnActor(FStructView InTaskInstance,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851194)

Комментарий исходника

```
~ Begin FSceneStateSpawnActorTask
```

<a id="sym-851235"></a>

## FAvaSceneStateSpawnerTickerTask::OnActorSpawned

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/Public/Ticker/AvaSceneStateSpawnerTickerTask.h, строка 40 · prototype

```
UE_API void FAvaSceneStateSpawnerTickerTask::OnActorSpawned(AActor * InActorChecked,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851195)

<a id="sym-851236"></a>

## UAvaSceneStateBlueprint::PostLoad

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateBlueprint/Private/AvaSceneStateBlueprint.cpp, строка 7 · function

```
void UAvaSceneStateBlueprint::PostLoad()
```

AST · строки 7–16

```
9 Вызывает Super::PostLoad()
12 Если (GetLinkerCustomVersion(UE::SceneState::FVersion::Guid) < UE::SceneState::FVersion::Schema)
14   Вызывает SetSceneStateSchema(UAvaSceneStateSchema::StaticClass())
```

<a id="sym-851237"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateBlueprint/Private/AvaSceneStateBlueprintModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,AvalancheSceneStateBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-851238"></a>

## UAvaSceneStateBlueprint::PostLoad

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateBlueprint/Public/AvaSceneStateBlueprint.h, строка 17 · prototype

```
UE_API void UAvaSceneStateBlueprint::PostLoad()
```

[Разбор связанной реализации](symbols-0852.md#sym-851236)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-851239"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FAvaSceneStateEditorModule,AvalancheSceneStateEditor)
```

Границы Ctags · строки 14–27

```
18 Вызывает UE::AvaSceneState::Editor::FEditorStyle::Get()
20 Записывает в OnEditorBuildHandle значение FAvaEditorBuilder::OnEditorBuild.AddLambda( [](FAvaEditorBuilder& InBuilder) { InBuilder.AddExtension<FAvaSceneStateExtension>(); })
26 Вызывает RegisterCustomizations()
```

<a id="sym-851240"></a>

## IMPLEMENT_MODULE::__anon2451fc6b0102

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorModule.cpp, строка 22 · function

```
IMPLEMENT_MODULE::__anon2451fc6b0102(FAvaEditorBuilder& InBuilder)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Вызывает InBuilder.AddExtension<FAvaSceneStateExtension>()
```

<a id="sym-851241"></a>

## FAvaSceneStateEditorModule::ShutdownModule

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorModule.cpp, строка 29 · function

```
void FAvaSceneStateEditorModule::ShutdownModule()
```

AST · строки 29–35

```
31 Вызывает FAvaEditorBuilder::OnEditorBuild.Remove(OnEditorBuildHandle)
32 Вызывает OnEditorBuildHandle.Reset()
34 Вызывает UnregisterCustomizations()
```

<a id="sym-851242"></a>

## FAvaSceneStateEditorModule::RegisterCustomizations

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorModule.cpp, строка 37 · function

```
void FAvaSceneStateEditorModule::RegisterCustomizations()
```

AST · строки 37–43

```
39 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
41 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FAvaSceneStateRCTaskInstance::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAvaSceneStateRCTaskDetails::MakeInstance))
```

<a id="sym-851243"></a>

## FAvaSceneStateEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorModule.cpp, строка 45 · function

```
void FAvaSceneStateEditorModule::UnregisterCustomizations()
```

AST · строки 45–55

```
47 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
49   Перебор — for (FName CustomizedType : CustomizedTypes)
51     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(CustomizedType)
53   Вызывает CustomizedTypes.Reset()
```

<a id="sym-851244"></a>

## FAvaSceneStateEditorModule::StartupModule

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorModule.h, строка 13 · prototype

```
void FAvaSceneStateEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-851245"></a>

## FAvaSceneStateEditorModule::ShutdownModule

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorModule.h, строка 14 · prototype

```
void FAvaSceneStateEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0852.md#sym-851241)

<a id="sym-851246"></a>

## FAvaSceneStateEditorModule::RegisterCustomizations

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorModule.h, строка 17 · prototype

```
void FAvaSceneStateEditorModule::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-0852.md#sym-851242)

<a id="sym-851247"></a>

## FAvaSceneStateEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorModule.h, строка 18 · prototype

```
void FAvaSceneStateEditorModule::UnregisterCustomizations()
```

[Разбор связанной реализации](symbols-0852.md#sym-851243)

<a id="sym-851248"></a>

## UE::AvaSceneState::Editor::FEditorStyle::FEditorStyle

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorStyle.cpp, строка 12 · function

```
UE::AvaSceneState::Editor::FEditorStyle::FEditorStyle()
```

AST · строки 12–23

```
13 Инициализирует — : FSlateStyleSet(TEXT("AvaSceneStateEditor"))
15 Записывает в ContentRootDir значение IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir()
16 Записывает в CoreContentRootDir значение FPaths::EngineContentDir() / TEXT("Slate")
19 Вызывает Set("TaskIcon.AvaSceneStatePlaySequenceTask", new IMAGE_BRUSH_SVG("Icons/Tasks/PlaySequence", CoreStyleConstants::Icon16x16))
20 Вызывает Set("TaskIcon.AvaSceneStateRCTask", new IMAGE_BRUSH("Icons/Tasks/RemoteControl", CoreStyleConstants::Icon16x16))
22 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-851249"></a>

## UE::AvaSceneState::Editor::FEditorStyle::~FEditorStyle

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorStyle.cpp, строка 25 · function

```
UE::AvaSceneState::Editor::FEditorStyle::~FEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-851250"></a>

## UE::AvaSceneState::Editor::FEditorStyle::Get

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorStyle.h, строка 13 · function

```
FEditorStyle & UE::AvaSceneState::Editor::FEditorStyle::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FEditorStyle Instance;
16 Возвращает Instance
```

<a id="sym-851251"></a>

## UE::AvaSceneState::Editor::FEditorStyle::FEditorStyle

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateEditorStyle.h, строка 19 · prototype

```
UE::AvaSceneState::Editor::FEditorStyle::FEditorStyle()
```

[Разбор связанной реализации](symbols-0852.md#sym-851248)

<a id="sym-851252"></a>

## FAvaSceneStateExtension::ExtendToolbarMenu

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.cpp, строка 30 · function

```
void FAvaSceneStateExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

AST · строки 30–51

```
32 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(DefaultSectionName);
34 Объявляет — FSlateIcon SceneStateIcon = FSlateIconFinder::FindCustomIconForClass(UAvaSceneStateBlueprint::StaticClass(), TEXT("ClassThumbnail"));
36 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(TEXT("SceneStateButton") , FExecuteAction::CreateSP(this, &FAvaSceneStateExtension::OpenSceneStateBlueprintEditor) , LOCTEXT("SceneStateLabel", "Scene State") , LOCTEXT("SceneStateTooltip", "Opens the Scene State Editor for the given Motion Design Scene") , SceneStateIcon));
42 Записывает в Entry.StyleNameOverride значение TEXT("CalloutToolbar")
44 Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton(TEXT("SceneStateComboButton") , FUIAction() , FNewToolMenuDelegate::CreateSP(this, &FAvaSceneStateExtension::GenerateSceneStateOptions) , LOCTEXT("SceneStateOptionsLabel", "Scene State Options") , LOCTEXT("SceneStateOptionsTooltip", "Scene State Options") , SceneStateIcon , /*bSimpleComboBox*/true))
```

<a id="sym-851253"></a>

## FAvaSceneStateExtension::Cleanup

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.cpp, строка 53 · function

```
void FAvaSceneStateExtension::Cleanup()
```

AST · строки 53–74

```
55 Объявляет — UWorld* const World = GetWorld();
56 Если (!World)
58   Завершает вызов без значения
61 Объявляет — FBlueprintActionDatabase* BlueprintActionDatabase = FBlueprintActionDatabase::TryGet();
62 Если (!BlueprintActionDatabase)
64   Завершает вызов без значения
67 Перебор — for (AAvaSceneStateActor* SceneStateActor : TActorRange<AAvaSceneStateActor>(World))
69   Если (SceneStateActor->SceneStateBlueprint)
71     Вызывает BlueprintActionDatabase->ClearAssetActions(SceneStateActor->SceneStateBlueprint.Get())
```

<a id="sym-851254"></a>

## FAvaSceneStateExtension::GenerateSceneStateOptions

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.cpp, строка 76 · function

```
void FAvaSceneStateExtension::GenerateSceneStateOptions(UToolMenu * InMenu)
```

AST · строки 76–87

```
78 Объявляет — FToolMenuSection& GeneralSection = InMenu->FindOrAddSection(TEXT("GeneralSection"), LOCTEXT("GeneralSectionLabel", "General"));
80 Вызывает GeneralSection.AddMenuEntry(TEXT("DeleteSceneState") , LOCTEXT("DeleteSceneStateLabel", "Delete Scene State") , LOCTEXT("DeleteSceneStateTooltip", "Deletes the existing embedded Scene State") , TAttribute<FSlateIcon>() , FUIAction(FExecuteAction::CreateSP(this, &FAvaSceneStateExtension::DeleteSceneStateActor) , FCanExecuteAction::CreateSP(this, &FAvaSceneStateExtension::CanDeleteSceneStateActor)) , EUserInterfaceActionType::Button)
```

<a id="sym-851255"></a>

## FAvaSceneStateExtension::FindSceneStateActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.cpp, строка 89 · function

```
AAvaSceneStateActor * FAvaSceneStateExtension::FindSceneStateActor() const
```

AST · строки 89–99

```
91 Если (UWorld* const World = GetWorld())
93   Если (TActorIterator<AAvaSceneStateActor>It(World); It)
95     Возвращает *It
98 Возвращает nullptr
```

<a id="sym-851256"></a>

## FAvaSceneStateExtension::FindOrSpawnSceneStateActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.cpp, строка 101 · function

```
AAvaSceneStateActor * FAvaSceneStateExtension::FindOrSpawnSceneStateActor() const
```

AST · строки 101–115

```
103 Объявляет — UWorld* const World = GetWorld();
104 Если (!World)
106   Возвращает nullptr
109 Если (TActorIterator<AAvaSceneStateActor>It(World); It)
111   Возвращает *It
114 Возвращает World->SpawnActor<AAvaSceneStateActor>()
```

<a id="sym-851257"></a>

## FAvaSceneStateExtension::CreateSceneStateBlueprint

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.cpp, строка 117 · function

```
USceneStateBlueprint * FAvaSceneStateExtension::CreateSceneStateBlueprint(AAvaSceneStateActor * InSceneStateActor) const
```

AST · строки 117–139

```
119 Вызывает check(InSceneStateActor)
121 Объявляет — USceneStateBlueprintFactory* Factory = NewObject<USceneStateBlueprintFactory>(GetTransientPackage());
122 Вызывает check(Factory)
123 Записывает в Factory->SchemaClass значение UAvaSceneStateSchema::StaticClass()
125 Объявляет — USceneStateBlueprint* NewSceneStateBlueprint = CastChecked<USceneStateBlueprint>(Factory->FactoryCreateNew(UAvaSceneStateBlueprint::StaticClass() , InSceneStateActor , TEXT("SceneStateBlueprint") , RF_Transactional , nullptr , GWarn));
133 Вызывает NewSceneStateBlueprint->ClearFlags(RF_Standalone)
135 Вызывает InSceneStateActor->SetSceneStateBlueprint(NewSceneStateBlueprint)
136 Вызывает InSceneStateActor->UpdateSceneStateClass()
138 Возвращает NewSceneStateBlueprint
```

<a id="sym-851258"></a>

## FAvaSceneStateExtension::CanDeleteSceneStateActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.cpp, строка 141 · function

```
bool FAvaSceneStateExtension::CanDeleteSceneStateActor() const
```

AST · строки 141–144

```
143 Возвращает !!FindSceneStateActor()
```

<a id="sym-851259"></a>

## FAvaSceneStateExtension::DeleteSceneStateActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.cpp, строка 146 · function

```
void FAvaSceneStateExtension::DeleteSceneStateActor()
```

AST · строки 146–188

```
148 Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo , LOCTEXT("DeleteSceneStateMessage", "Do you wish to delete this Scene State Actor?\nThe embedded scene state blueprint will be destroyed with it.") , LOCTEXT("DeleteSceneStateTitle", "Delete Scene State"));
152 Если (Response != EAppReturnType::Yes)
154   Завершает вызов без значения
157 Объявляет — AAvaSceneStateActor* SceneStateActor = FindSceneStateActor();
158 Если (!SceneStateActor)
160   Завершает вызов без значения
163 Если (SceneStateActor->SceneStateBlueprint)
165   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
166   Вызывает check(AssetEditorSubsystem)
167   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(SceneStateActor->SceneStateBlueprint)
170 Вызывает SceneStateActor->CleanupSceneState()
172 Если (const FEditorModeTools* EditorModeTools = GetEditorModeTools())
174   Если (USelection* SelectedComponents = EditorModeTools->GetSelectedComponents())
176     Если (USceneStateComponent* SceneStateComponent = SceneStateActor->GetSceneStateComponent())
178       Вызывает SelectedComponents->Deselect(SceneStateComponent)
181   Если (USelection* SelectedActors = EditorModeTools->GetSelectedActors())
183     Вызывает SelectedActors->Deselect(SceneStateActor)
187 Вызывает SceneStateActor->Destroy(/*bNetForce*/false, /*bShouldModifyLevel*/false)
```

<a id="sym-851260"></a>

## FAvaSceneStateExtension::OpenSceneStateBlueprintEditor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.cpp, строка 190 · function

```
void FAvaSceneStateExtension::OpenSceneStateBlueprintEditor()
```

AST · строки 190–207

```
192 Объявляет — AAvaSceneStateActor* SceneStateActor = FindOrSpawnSceneStateActor();
193 Если (!SceneStateActor)
195   Завершает вызов без значения
198 Если (!SceneStateActor->SceneStateBlueprint)
200   Вызывает CreateSceneStateBlueprint(SceneStateActor)
202 Вызывает check(SceneStateActor->SceneStateBlueprint)
204 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
205 Вызывает check(AssetEditorSubsystem)
206 Вызывает AssetEditorSubsystem->OpenEditorForAsset(SceneStateActor->SceneStateBlueprint)
```

<a id="sym-851261"></a>

## FAvaSceneStateExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.h, строка 13 · prototype

```
FAvaSceneStateExtension::UE_AVA_INHERITS(FAvaSceneStateExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-851262"></a>

## FAvaSceneStateExtension::ExtendToolbarMenu

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.h, строка 16 · prototype

```
void FAvaSceneStateExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0852.md#sym-851252)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-851263"></a>

## FAvaSceneStateExtension::Cleanup

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.h, строка 17 · prototype

```
void FAvaSceneStateExtension::Cleanup()
```

[Разбор связанной реализации](symbols-0852.md#sym-851253)

<a id="sym-851264"></a>

## FAvaSceneStateExtension::GenerateSceneStateOptions

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.h, строка 21 · prototype

```
void FAvaSceneStateExtension::GenerateSceneStateOptions(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0852.md#sym-851254)

<a id="sym-851265"></a>

## FAvaSceneStateExtension::FindSceneStateActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.h, строка 24 · prototype

```
AAvaSceneStateActor * FAvaSceneStateExtension::FindSceneStateActor() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851255)

Комментарий исходника

```
Finds an existing scene state actor in the current world
```

<a id="sym-851266"></a>

## FAvaSceneStateExtension::FindOrSpawnSceneStateActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.h, строка 27 · prototype

```
AAvaSceneStateActor * FAvaSceneStateExtension::FindOrSpawnSceneStateActor() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851256)

Комментарий исходника

```
Finds or spawns a scene state actor in the current world
```

<a id="sym-851267"></a>

## FAvaSceneStateExtension::CreateSceneStateBlueprint

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.h, строка 30 · prototype

```
USceneStateBlueprint * FAvaSceneStateExtension::CreateSceneStateBlueprint(AAvaSceneStateActor * InSceneStateActor) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851257)

Комментарий исходника

```
Creates a new scene state blueprint and assigns it to the given scene state actor
```

<a id="sym-851268"></a>

## FAvaSceneStateExtension::CanDeleteSceneStateActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.h, строка 33 · prototype

```
bool FAvaSceneStateExtension::CanDeleteSceneStateActor() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851258)

Комментарий исходника

```
Returns whether there's an existing scene state actor that can be destroyed
```

<a id="sym-851269"></a>

## FAvaSceneStateExtension::DeleteSceneStateActor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.h, строка 36 · prototype

```
void FAvaSceneStateExtension::DeleteSceneStateActor()
```

[Разбор связанной реализации](symbols-0852.md#sym-851259)

Комментарий исходника

```
Destroys the existing scene state actor in the current world
```

<a id="sym-851270"></a>

## FAvaSceneStateExtension::OpenSceneStateBlueprintEditor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/AvaSceneStateExtension.h, строка 39 · prototype

```
void FAvaSceneStateExtension::OpenSceneStateBlueprintEditor()
```

[Разбор связанной реализации](symbols-0852.md#sym-851260)

Комментарий исходника

```
Opens the existing scene state blueprint in the current world
```

<a id="sym-851271"></a>

## FAvaSceneStateRCTaskDetails::CustomizeHeader

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCTaskDetails.cpp, строка 11 · function

```
void FAvaSceneStateRCTaskDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 11–15

```
14 Пустое тело функции.
```

<a id="sym-851272"></a>

## FAvaSceneStateRCTaskDetails::CustomizeChildren

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCTaskDetails.cpp, строка 17 · function

```
void FAvaSceneStateRCTaskDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 17–30

```
21 Объявляет — const TSharedRef<IPropertyHandle> ControllerValuesIdHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSceneStateRCTaskInstance, ControllerValuesId)).ToSharedRef();
22 Вызывает ControllerValuesIdHandle->MarkHiddenByCustomization()
26 Объявляет — FGuid ControllerValuesId;
27 Вызывает UE::SceneState::Editor::GetGuid(ControllerValuesIdHandle, ControllerValuesId)
29 Вызывает InChildBuilder.AddCustomBuilder(MakeShared<FAvaSceneStateRCValuesDetails>(InPropertyHandle, ControllerValuesId, InCustomizationUtils.GetPropertyUtilities()))
```

<a id="sym-851273"></a>

## FAvaSceneStateRCTaskDetails::MakeInstance

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCTaskDetails.h, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FAvaSceneStateRCTaskDetails::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FAvaSceneStateRCTaskDetails>()
```

<a id="sym-851274"></a>

## FAvaSceneStateRCTaskDetails::CustomizeHeader

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCTaskDetails.h, строка 17 · prototype

```
void FAvaSceneStateRCTaskDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0852.md#sym-851271)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-851275"></a>

## FAvaSceneStateRCTaskDetails::CustomizeChildren

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCTaskDetails.h, строка 18 · prototype

```
void FAvaSceneStateRCTaskDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0852.md#sym-851272)

<a id="sym-851276"></a>

## UE::AvaSceneStateRCUtils::ForEachControllerSupportedType

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCUtils.cpp, строка 14 · function

```
void UE::AvaSceneStateRCUtils::ForEachControllerSupportedType(TFunctionRef<void (const FEdGraphPinType &)> InFunctor)
```

AST · строки 14–49

```
16 Объявляет — const URemoteControlLogicConfig* RCLogicConfig = GetDefault<URemoteControlLogicConfig>();
17 Если (!ensure(RCLogicConfig))
19   Завершает вызов без значения
22 Перебор — for (EPropertyBagPropertyType ControllerType : RCLogicConfig->SupportedControllerTypes)
25   Если (ControllerType == EPropertyBagPropertyType::Struct || ControllerType == EPropertyBagPropertyType::Object)
27     Переходит к следующей итерации — continue;
30   Вызывает InFunctor(UE::StructUtils::GetPropertyDescAsPin(FPropertyBagPropertyDesc(NAME_None, ControllerType)))
33 Объявляет — constexpr const TCHAR* CoreStructTypePathPrefix = TEXT("/Script/CoreUObject.");
34 Перебор — for (FName ControllerStructType : RCLogicConfig->SupportedControllerStructTypes)
36   Если (UStruct* Struct = FindObject<UScriptStruct>(nullptr, *(CoreStructTypePathPrefix + ControllerStructType.ToString())))
38     Вызывает InFunctor(UE::StructUtils::GetPropertyDescAsPin(FPropertyBagPropertyDesc(NAME_None, EPropertyBagPropertyType::Struct, Struct)))
42 Перебор — for (FName ControllerObjectType : RCLogicConfig->SupportedControllerObjectClassPaths)
44   Если (UObject* Object = FSoftClassPath(ControllerObjectType.ToString()).TryLoad())
46     Вызывает InFunctor(UE::StructUtils::GetPropertyDescAsPin(FPropertyBagPropertyDesc(NAME_None, EPropertyBagPropertyType::Object, Object)))
```

<a id="sym-851277"></a>

## UE::AvaSceneStateRCUtils::GetPinInfo

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCUtils.cpp, строка 51 · function

```
FEdGraphPinType UE::AvaSceneStateRCUtils::GetPinInfo(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 51–62

```
53 Если (!InPropertyHandle->IsValidHandle())
55   Возвращает FEdGraphPinType()
57 Если (const FProperty* ValueProperty = InPropertyHandle->GetProperty())
59   Возвращает UE::StructUtils::GetPropertyDescAsPin(FPropertyBagPropertyDesc(NAME_None, ValueProperty))
61 Возвращает FEdGraphPinType()
```

<a id="sym-851278"></a>

## UE::AvaSceneStateRCUtils::MakeControllerPropertyDesc

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCUtils.cpp, строка 64 · function

```
FPropertyBagPropertyDesc UE::AvaSceneStateRCUtils::MakeControllerPropertyDesc()
```

AST · строки 64–73

```
66 Объявляет — FPropertyBagPropertyDesc PropertyDesc;
67 Записывает в PropertyDesc.ID значение FGuid::NewGuid()
68 Записывает в PropertyDesc.Name значение FName(TEXT("Property_") + PropertyDesc.ID.ToString())
71 Записывает в PropertyDesc.ValueType значение EPropertyBagPropertyType::String
72 Возвращает PropertyDesc
```

<a id="sym-851279"></a>

## UE::AvaSceneStateRCUtils::SyncPropertyDescs

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCUtils.cpp, строка 75 · function

```
bool UE::AvaSceneStateRCUtils::SyncPropertyDescs(TArray<FPropertyBagPropertyDesc> & InOutPropertyDescs,TArrayView<FAvaSceneStateRCControllerMapping> InMappings)
```

AST · строки 75–166

```
78 Вызывает InOutPropertyDescs.RemoveAll( [&InMappings](const FPropertyBagPropertyDesc& InPropertyDesc) { return !InMappings.FindByKey(InPropertyDesc.ID); })
84 Вызывает InOutPropertyDescs.Reserve(InMappings.Num())
88 Если (!ensure(InOutPropertyDescs.Num() <= InMappings.Num()))
90   Возвращает false
94 Перебор — for (TEnumerateRef<FAvaSceneStateRCControllerMapping> Mapping : EnumerateRange(InMappings))
96   Объявляет — const int32 MappingIndex = Mapping.GetIndex();
99   Если (!InOutPropertyDescs.IsValidIndex(MappingIndex) || !Mapping->SourcePropertyId.IsValid())
102     Если (!ensure(!Mapping->SourcePropertyId.IsValid()))
104       Возвращает false
108     Объявляет — FPropertyBagPropertyDesc& Desc = InOutPropertyDescs.Insert_GetRef(UE::AvaSceneStateRCUtils::MakeControllerPropertyDesc(), MappingIndex);
109     Записывает в Mapping->SourcePropertyId значение Desc.ID
110     Переходит к следующей итерации — continue;
114   Если (!ensure(Mapping->SourcePropertyId.IsValid()))
116     Возвращает false
119   Объявляет — int32 PropertyDescIndex = INDEX_NONE;
123   Цикл — for (int32 Index = MappingIndex; Index < InOutPropertyDescs.Num(); ++Index)
125     Если (InOutPropertyDescs[Index].ID == Mapping->SourcePropertyId)
127       Записывает в PropertyDescIndex значение Index
128       Выходит из ближайшего цикла или switch — break;
133   Если (!ensure(PropertyDescIndex != INDEX_NONE))
135     Возвращает false
139   Если (PropertyDescIndex == MappingIndex)
141     Переходит к следующей итерации — continue;
145   Объявляет — FPropertyBagPropertyDesc PropertyDesc = MoveTemp(InOutPropertyDescs[PropertyDescIndex]);
146   Вызывает InOutPropertyDescs.RemoveAt(PropertyDescIndex)
147   Вызывает InOutPropertyDescs.Insert(MoveTemp(PropertyDesc), MappingIndex)
151 Если (!ensure(InOutPropertyDescs.Num() == InMappings.Num()))
153   Возвращает false
157 Цикл — for (int32 Index = 0; Index < InMappings.Num(); ++Index)
159   Если (!ensure(InMappings[Index].SourcePropertyId == InOutPropertyDescs[Index].ID))
161     Возвращает false
165 Возвращает true
```

<a id="sym-851280"></a>

## UE::AvaSceneStateRCUtils::SyncPropertyDescs::__anon3b0b73540102

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCUtils.cpp, строка 80 · function

```
UE::AvaSceneStateRCUtils::SyncPropertyDescs::__anon3b0b73540102(const FPropertyBagPropertyDesc& InPropertyDesc)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [&InMappings]
81 Возвращает !InMappings.FindByKey(InPropertyDesc.ID)
```

<a id="sym-851281"></a>

## UE::AvaSceneStateRCUtils::ForEachControllerSupportedType

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCUtils.h, строка 18 · prototype

```
void UE::AvaSceneStateRCUtils::ForEachControllerSupportedType(TFunctionRef<void (const FEdGraphPinType &)> InFunctor)
```

[Разбор связанной реализации](symbols-0852.md#sym-851276)

Комментарий исходника

```
Calls the given functor for every supported type for Remote Control controllers
```

<a id="sym-851282"></a>

## UE::AvaSceneStateRCUtils::GetPinInfo

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCUtils.h, строка 21 · prototype

```
FEdGraphPinType UE::AvaSceneStateRCUtils::GetPinInfo(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0852.md#sym-851277)

Комментарий исходника

```
Gets the pin type for the property under the given property handle
```

<a id="sym-851283"></a>

## UE::AvaSceneStateRCUtils::MakeControllerPropertyDesc

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCUtils.h, строка 24 · prototype

```
FPropertyBagPropertyDesc UE::AvaSceneStateRCUtils::MakeControllerPropertyDesc()
```

[Разбор связанной реализации](symbols-0852.md#sym-851278)

Комментарий исходника

```
Creates a new generic property desc
```

<a id="sym-851284"></a>

## UE::AvaSceneStateRCUtils::SyncPropertyDescs

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCUtils.h, строка 31 · prototype

```
bool UE::AvaSceneStateRCUtils::SyncPropertyDescs(TArray<FPropertyBagPropertyDesc> & InOutPropertyDescs,TArrayView<FAvaSceneStateRCControllerMapping> InMappings)
```

[Разбор связанной реализации](symbols-0852.md#sym-851279)

Комментарий исходника

```
Returns a copy of property descs (some that could already exist in the property bag) that matches the structure in the given mappings
@param InOutPropertyDescs the array of property descs to sync 
@param InMappings the mappings to match against
```

<a id="sym-851285"></a>

## FAvaSceneStateRCValuesDetails::FAvaSceneStateRCValuesDetails

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 19 · function

```
FAvaSceneStateRCValuesDetails::FAvaSceneStateRCValuesDetails(const TSharedRef<IPropertyHandle> & InStructHandle,const FGuid & InValuesId,TSharedPtr<IPropertyUtilities> InPropUtils)
```

AST · строки 19–31

```
20 Инициализирует — : StructHandle(InStructHandle) , ValuesHandle(InStructHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSceneStateRCTaskInstance, ControllerValues)).ToSharedRef()) , MappingsHandle(InStructHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSceneStateRCTaskInstance, ControllerMappings)).ToSharedRef()) , PropertyUtilities(InPropUtils) , ValuesId(InValuesId)
26 Вызывает ValuesHandle->MarkHiddenByCustomization()
27 Вызывает MappingsHandle->MarkHiddenByCustomization()
29 Вызывает UE::SceneState::Editor::AssignBindingId(MappingsHandle, UE::SceneState::Editor::FindTaskId(InStructHandle))
30 Вызывает UE::SceneState::Editor::AssignBindingId(ValuesHandle, ValuesId)
```

<a id="sym-851286"></a>

## FAvaSceneStateRCValuesDetails::Initialize

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 33 · function

```
void FAvaSceneStateRCValuesDetails::Initialize()
```

AST · строки 33–45

```
35 Записывает в bInitialized значение true
37 Объявляет — TSharedRef<IPropertyHandleArray> ControllerMappingsArray = MappingsHandle->AsArray().ToSharedRef();
40 Вызывает ControllerMappingsArray->SetOnNumElementsChanged(FSimpleDelegate::CreateSP(this, &FAvaSceneStateRCValuesDetails::OnControllerMappingsNumChanged))
44 Вызывает MappingsHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FAvaSceneStateRCValuesDetails::SyncControllerValues))
```

<a id="sym-851287"></a>

## FAvaSceneStateRCValuesDetails::SyncControllerValues

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 47 · function

```
void FAvaSceneStateRCValuesDetails::SyncControllerValues()
```

AST · строки 47–79

```
49 Объявляет — TArray<FAvaSceneStateRCControllerMapping>& Mappings = GetControllerMappings();
51 Объявляет — FInstancedPropertyBag& InstancedPropertyBag = GetInstancedPropertyBag();
54 Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs;
55 Если (const UPropertyBag* PropertyBag = InstancedPropertyBag.GetPropertyBagStruct())
57   Записывает в PropertyDescs значение PropertyBag->GetPropertyDescs()
61 Если (!UE::AvaSceneStateRCUtils::SyncPropertyDescs(/*in/out*/PropertyDescs, Mappings))
63   Завершает вызов без значения
66 Вызывает ValuesHandle->NotifyPreChange()
68 Вызывает InstancedPropertyBag.MigrateToNewBagStruct(UPropertyBag::GetOrCreateFromDescs(PropertyDescs))
70 Вызывает ValuesHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
71 Вызывает ValuesHandle->NotifyFinishedChangingProperties()
73 Если (PropertyUtilities.IsValid())
75   Вызывает PropertyUtilities->RequestForceRefresh()
78 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-851288"></a>

## FAvaSceneStateRCValuesDetails::OnControllerMappingsNumChanged

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 81 · function

```
void FAvaSceneStateRCValuesDetails::OnControllerMappingsNumChanged()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-851289"></a>

## FAvaSceneStateRCValuesDetails::ConfigureMappingRow

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 86 · function

```
void FAvaSceneStateRCValuesDetails::ConfigureMappingRow(const TSharedRef<IPropertyHandle> & InMappingHandle,IDetailPropertyRow & InChildRow)
```

AST · строки 86–112

```
88 Объявляет — FDetailWidgetRow& WidgetRow = InChildRow.CustomWidget(/*bShowChildren*/true);
90 Объявляет — TSharedPtr<SWidget> NameWidget;
91 Объявляет — TSharedPtr<SWidget> ValueWidget;
92 Вызывает InChildRow.GetDefaultWidgets(NameWidget, ValueWidget, WidgetRow)
95 Операция — WidgetRow .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ WidgetRow.ValueWidget.Widget ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4, 1, 0, 1) [ InMappingHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-851290"></a>

## FAvaSceneStateRCValuesDetails::ConfigureValueRow

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 114 · function

```
void FAvaSceneStateRCValuesDetails::ConfigureValueRow(IDetailPropertyRow & InChildRow)
```

AST · строки 114–148

```
116 Объявляет — TSharedRef<IPropertyHandle> ValueHandle = InChildRow.GetPropertyHandle().ToSharedRef();
118 Объявляет — FDetailWidgetRow& WidgetRow = InChildRow.CustomWidget(/*bShowChildren*/true);
120 Объявляет — TSharedPtr<SWidget> NameWidget;
121 Объявляет — TSharedPtr<SWidget> ValueWidget;
122 Вызывает InChildRow.GetDefaultWidgets(NameWidget, ValueWidget, WidgetRow)
125 Вызывает UE::SceneState::Editor::AssignBindingId(ValueHandle, ValuesId)
127 Операция — WidgetRow .NameContent() .HAlign(HAlign_Right) [ SNew(SBox) .WidthOverride(90) .Padding(0, 0, 4, 0) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateSP(this, &FAvaSceneStateRCValuesDetails::GetControllerSupportedTypes)) .TargetPinType_Lambda([ValueHandle]()->FEdGraphPinType { return UE::AvaSceneStateRCUtils::GetPinInfo(ValueHandle); }) .SelectorType(SPinTypeSelector::ESelectorType::Partial) .OnPinTypeChanged(this, &FAvaSceneStateRCValuesDetails::OnPinInfoChanged, ValueHandle) .Schema(GetDefault<UPropertyBagSchema>()) .bAllowArrays(false) .TypeTreeFilter(ETypeTreeFilter::None) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-851291"></a>

## FAvaSceneStateRCValuesDetails::ConfigureValueRow::__anon550acc190102

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 137 · function

```
FEdGraphPinType FAvaSceneStateRCValuesDetails::ConfigureValueRow::__anon550acc190102()
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [ValueHandle]
138 Возвращает UE::AvaSceneStateRCUtils::GetPinInfo(ValueHandle)
```

<a id="sym-851292"></a>

## FAvaSceneStateRCValuesDetails::OnPinInfoChanged

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 150 · function

```
void FAvaSceneStateRCValuesDetails::OnPinInfoChanged(const FEdGraphPinType & InPinType,TSharedRef<IPropertyHandle> InValueHandle)
```

AST · строки 150–190

```
152 Если (!InValueHandle->IsValidHandle())
154   Завершает вызов без значения
157 Объявляет — const FProperty* ValueProperty = InValueHandle->GetProperty();
158 Если (!ValueProperty)
160   Завершает вызов без значения
163 Объявляет — const UPropertyBag* CurrentPropertyBag = GetInstancedPropertyBag().GetPropertyBagStruct();
164 Если (!CurrentPropertyBag)
166   Завершает вызов без значения
169 Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs(CurrentPropertyBag->GetPropertyDescs());
171 Объявляет — FPropertyBagPropertyDesc* const PropertyDesc = PropertyDescs.FindByPredicate( [ValueProperty](const FPropertyBagPropertyDesc& InDesc) { return InDesc.CachedProperty == ValueProperty; });
177 Если (!PropertyDesc)
179   Завершает вызов без значения
182 Объявляет — FScopedTransaction Transaction(LOCTEXT("OnPropertyTypeChanged", "Change Property Type"));
183 Вызывает ValuesHandle->NotifyPreChange()
185 Вызывает UE::StructUtils::SetPropertyDescFromPin(*PropertyDesc, InPinType)
186 Вызывает GetInstancedPropertyBag().MigrateToNewBagStruct(UPropertyBag::GetOrCreateFromDescs(PropertyDescs))
188 Вызывает ValuesHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
189 Вызывает ValuesHandle->NotifyFinishedChangingProperties()
```

<a id="sym-851293"></a>

## FAvaSceneStateRCValuesDetails::OnPinInfoChanged::__anon550acc190202

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 173 · function

```
FAvaSceneStateRCValuesDetails::OnPinInfoChanged::__anon550acc190202(const FPropertyBagPropertyDesc& InDesc)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [ValueProperty]
174 Возвращает InDesc.CachedProperty == ValueProperty
```

<a id="sym-851294"></a>

## FAvaSceneStateRCValuesDetails::GetControllerSupportedTypes

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 192 · function

```
void FAvaSceneStateRCValuesDetails::GetControllerSupportedTypes(TArray<FPinTypeTreeItem> & OutTreeItems,ETypeTreeFilter InTreeFilter)
```

AST · строки 192–220

```
194 Вызывает OutTreeItems.Reset()
196 Объявляет — const UPropertyBagSchema* PropertyBagSchema = GetDefault<UPropertyBagSchema>();
197 Вызывает check(PropertyBagSchema)
199 Вызывает UE::AvaSceneStateRCUtils::ForEachControllerSupportedType( [&OutTreeItems, PropertyBagSchema](const FEdGraphPinType& InPinType) { FPinTypeTreeItem TreeItem; if (UObject* SubCategoryObject = InPinType.PinSubCategoryObject.Get()) { TreeItem = MakeShared<UEdGraphSchema_K2::FPinTypeTreeInfo>(InPinType.PinCategory , SubCategoryObject , FText::GetEmpty()); } else { const FText CategoryText = UPropertyBagSchema::GetCategoryText(InPinType.PinCategory); TreeItem = MakeShared<UEdGraphSchema_K2::FPinTypeTreeInfo>(CategoryText, InPinType.PinCategory, PropertyBagSchema, FText::GetEmpty()); } TreeItem->SetPinSubTypeCategory(InPinType.PinSubCategory); OutTreeItems.Add(MoveTemp(TreeItem)); })
219 Вызывает check(PropertyBagSchema)
```

<a id="sym-851295"></a>

## FAvaSceneStateRCValuesDetails::GetControllerSupportedTypes::__anon550acc190302

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 201 · function

```
FAvaSceneStateRCValuesDetails::GetControllerSupportedTypes::__anon550acc190302(const FEdGraphPinType& InPinType)
```

Лямбда AST · строки 201–217

```
200 Захват лямбды — [&OutTreeItems, PropertyBagSchema]
202 Объявляет — FPinTypeTreeItem TreeItem;
203 Если (UObject* SubCategoryObject = InPinType.PinSubCategoryObject.Get())
205   Записывает в TreeItem значение MakeShared<UEdGraphSchema_K2::FPinTypeTreeInfo>(InPinType.PinCategory , SubCategoryObject , FText::GetEmpty())
209 Иначе
211   Объявляет — const FText CategoryText = UPropertyBagSchema::GetCategoryText(InPinType.PinCategory);
212   Записывает в TreeItem значение MakeShared<UEdGraphSchema_K2::FPinTypeTreeInfo>(CategoryText, InPinType.PinCategory, PropertyBagSchema, FText::GetEmpty())
215 Вызывает TreeItem->SetPinSubTypeCategory(InPinType.PinSubCategory)
216 Вызывает OutTreeItems.Add(MoveTemp(TreeItem))
```

<a id="sym-851296"></a>

## FAvaSceneStateRCValuesDetails::GetName

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 222 · function

```
FName FAvaSceneStateRCValuesDetails::GetName() const
```

Возвращает результат TEXT с аргументами "FAvaSceneStateRCValuesDetails". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает TEXT("FAvaSceneStateRCValuesDetails")
```

<a id="sym-851297"></a>

## FAvaSceneStateRCValuesDetails::GenerateHeaderRowContent

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 227 · function

```
void FAvaSceneStateRCValuesDetails::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

AST · строки 227–245

```
229 Если (!bInitialized)
231   Вызывает Initialize()
234 Вызывает InNodeRow .NameContent() [ MappingsHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ MappingsHandle->CreatePropertyValueWidget(/*bDisplayDefaultPropertyButtons*/true) ] .ShouldAutoExpand(true)
```

<a id="sym-851298"></a>

## FAvaSceneStateRCValuesDetails::GenerateChildContent

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 247 · function

```
void FAvaSceneStateRCValuesDetails::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

AST · строки 247–273

```
250 Объявляет — TSharedRef<IPropertyHandle> ControllerValuesStructHandle = ValuesHandle->GetChildHandle(TEXT("Value")).ToSharedRef();
251 Объявляет — TSharedRef<IStructureDataProvider> ControllerValuesDataProvider = UE::SceneState::Editor::CreateInstancedStructDataProvider(ControllerValuesStructHandle);
253 Вызывает ControllerValuesStructHandle->RemoveChildren()
255 Объявляет — TSharedRef<IPropertyHandleArray> ControllerMappingsArray = MappingsHandle->AsArray().ToSharedRef();
257 Объявляет — uint32 ControllerMappingCount;
258 Вызывает ControllerMappingsArray->GetNumElements(ControllerMappingCount)
260 Объявляет — const TArray<TSharedPtr<IPropertyHandle>> ControllerValueProperties = ControllerValuesStructHandle->AddChildStructure(ControllerValuesDataProvider);
262 Объявляет — const uint32 Count = FMath::Min(static_cast<uint32>(ControllerValueProperties.Num()), ControllerMappingCount);
264 Объявляет — const FName TargetControllerName = GET_MEMBER_NAME_CHECKED(FAvaSceneStateRCControllerMapping, TargetController);
267 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
269   Объявляет — TSharedRef<IPropertyHandle> MappingHandle = ControllerMappingsArray->GetElement(Index);
270   Вызывает ConfigureMappingRow(MappingHandle, InChildrenBuilder.AddProperty(MappingHandle->GetChildHandle(TargetControllerName).ToSharedRef()))
271   Вызывает ConfigureValueRow(InChildrenBuilder.AddProperty(ControllerValueProperties[Index].ToSharedRef()))
```

<a id="sym-851299"></a>

## FAvaSceneStateRCValuesDetails::SetOnRebuildChildren

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 275 · function

```
void FAvaSceneStateRCValuesDetails::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 275–278

```
277 Записывает в OnRebuildChildren значение InOnRebuildChildren
```

<a id="sym-851300"></a>

## FAvaSceneStateRCValuesDetails::GetControllerMappings

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 280 · function

```
TArray<FAvaSceneStateRCControllerMapping> & FAvaSceneStateRCValuesDetails::GetControllerMappings()
```

Границы Ctags · строки 280–286

```
282 Объявляет — TArray<void*> MappingsRawData;
283 Вызывает MappingsHandle->AccessRawData(MappingsRawData)
284 Вызывает check(MappingsRawData.Num() == 1)
285 Возвращает *static_cast<TArray<FAvaSceneStateRCControllerMapping>*>(MappingsRawData[0])
```

<a id="sym-851301"></a>

## FAvaSceneStateRCValuesDetails::GetInstancedPropertyBag

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.cpp, строка 288 · function

```
FInstancedPropertyBag & FAvaSceneStateRCValuesDetails::GetInstancedPropertyBag()
```

Границы Ctags · строки 288–294

```
290 Объявляет — TArray<void*> ValuesRawData;
291 Вызывает ValuesHandle->AccessRawData(ValuesRawData)
292 Вызывает check(ValuesRawData.Num() == 1)
293 Возвращает *static_cast<FInstancedPropertyBag*>(ValuesRawData[0])
```

<a id="sym-851302"></a>

## FAvaSceneStateRCValuesDetails::FAvaSceneStateRCValuesDetails

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 17 · prototype

```
FAvaSceneStateRCValuesDetails::FAvaSceneStateRCValuesDetails(const TSharedRef<IPropertyHandle> & InStructHandle,const FGuid & InValuesId,TSharedPtr<IPropertyUtilities> InPropUtils)
```

[Разбор связанной реализации](symbols-0852.md#sym-851285)

<a id="sym-851303"></a>

## FAvaSceneStateRCValuesDetails::Initialize

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 20 · prototype

```
void FAvaSceneStateRCValuesDetails::Initialize()
```

[Разбор связанной реализации](symbols-0852.md#sym-851286)

Комментарий исходника

```
Called once per instance to bind to delegates
```

<a id="sym-851304"></a>

## FAvaSceneStateRCValuesDetails::SyncControllerValues

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 26 · prototype

```
void FAvaSceneStateRCValuesDetails::SyncControllerValues()
```

[Разбор связанной реализации](symbols-0852.md#sym-851287)

Комментарий исходника

```
Called when mapping has changed, while still during a transaction.
Syncs the value instanced property bag ensuring there's a valid matching value to every mapping entry.
```

<a id="sym-851305"></a>

## FAvaSceneStateRCValuesDetails::OnControllerMappingsNumChanged

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 29 · prototype

```
void FAvaSceneStateRCValuesDetails::OnControllerMappingsNumChanged()
```

[Разбор связанной реализации](symbols-0852.md#sym-851288)

Комментарий исходника

```
Called on rebuild time when the mapping num has changed
```

<a id="sym-851306"></a>

## FAvaSceneStateRCValuesDetails::ConfigureMappingRow

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 32 · prototype

```
void FAvaSceneStateRCValuesDetails::ConfigureMappingRow(const TSharedRef<IPropertyHandle> & InMappingHandle,IDetailPropertyRow & InChildRow)
```

[Разбор связанной реализации](symbols-0852.md#sym-851289)

Комментарий исходника

```
Customizes the controller mapping row
```

<a id="sym-851307"></a>

## FAvaSceneStateRCValuesDetails::ConfigureValueRow

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 35 · prototype

```
void FAvaSceneStateRCValuesDetails::ConfigureValueRow(IDetailPropertyRow & InChildRow)
```

[Разбор связанной реализации](symbols-0852.md#sym-851290)

Комментарий исходника

```
Customizes the value row
```

<a id="sym-851308"></a>

## FAvaSceneStateRCValuesDetails::OnPinInfoChanged

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 38 · prototype

```
void FAvaSceneStateRCValuesDetails::OnPinInfoChanged(const FEdGraphPinType & InPinType,TSharedRef<IPropertyHandle> InValueHandle)
```

[Разбор связанной реализации](symbols-0852.md#sym-851292)

Комментарий исходника

```
Called when the type of the value property has changed
```

<a id="sym-851309"></a>

## FAvaSceneStateRCValuesDetails::GetControllerSupportedTypes

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 41 · prototype

```
void FAvaSceneStateRCValuesDetails::GetControllerSupportedTypes(TArray<FPinTypeTreeItem> & OutTreeItems,ETypeTreeFilter InTreeFilter)
```

[Разбор связанной реализации](symbols-0852.md#sym-851294)

Комментарий исходника

```
Gathers all the supported types for a remote control preset controller
```

<a id="sym-851310"></a>

## FAvaSceneStateRCValuesDetails::GetName

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 44 · prototype

```
FName FAvaSceneStateRCValuesDetails::GetName() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851296)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder
```

<a id="sym-851311"></a>

## FAvaSceneStateRCValuesDetails::InitiallyCollapsed

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 45 · function

```
bool FAvaSceneStateRCValuesDetails::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-851312"></a>

## FAvaSceneStateRCValuesDetails::GenerateHeaderRowContent

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 46 · prototype

```
void FAvaSceneStateRCValuesDetails::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

[Разбор связанной реализации](symbols-0852.md#sym-851297)

<a id="sym-851313"></a>

## FAvaSceneStateRCValuesDetails::GenerateChildContent

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 47 · prototype

```
void FAvaSceneStateRCValuesDetails::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

[Разбор связанной реализации](symbols-0852.md#sym-851298)

<a id="sym-851314"></a>

## FAvaSceneStateRCValuesDetails::SetOnRebuildChildren

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 48 · prototype

```
void FAvaSceneStateRCValuesDetails::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

[Разбор связанной реализации](symbols-0852.md#sym-851299)

<a id="sym-851315"></a>

## FAvaSceneStateRCValuesDetails::GetControllerMappings

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 53 · prototype

```
TArray<FAvaSceneStateRCControllerMapping> & FAvaSceneStateRCValuesDetails::GetControllerMappings()
```

[Разбор связанной реализации](symbols-0852.md#sym-851300)

Комментарий исходника

```
Gets the controller mappings. Expects only one instance to be available
```

<a id="sym-851316"></a>

## FAvaSceneStateRCValuesDetails::GetInstancedPropertyBag

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/Private/DetailsView/AvaSceneStateRCValuesDetails.h, строка 56 · prototype

```
FInstancedPropertyBag & FAvaSceneStateRCValuesDetails::GetInstancedPropertyBag()
```

[Разбор связанной реализации](symbols-0852.md#sym-851301)

Комментарий исходника

```
Gets the instanced property bag from ValuesHandle. Expects only one instance to be available
```

<a id="sym-851317"></a>

## UAssetDefinition_LensFile::GetAssetClass

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.cpp, строка 12 · function

```
TSoftClassPtr<UObject> UAssetDefinition_LensFile::GetAssetClass() const
```

Возвращает результат ULensFile::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает ULensFile::StaticClass()
```

<a id="sym-851318"></a>

## UAssetDefinition_LensFile::GetAssetCategories

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.cpp, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LensFile::GetAssetCategories() const
```

AST · строки 17–21

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(LOCTEXT("LensFileAssetCategory", "Virtual Production")) };
20 Возвращает Categories
```

<a id="sym-851319"></a>

## UAssetDefinition_LensFile::GetAssetDisplayName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.cpp, строка 23 · function

```
FText UAssetDefinition_LensFile::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Lens File". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("AssetDisplayName", "Lens File")
```

<a id="sym-851320"></a>

## UAssetDefinition_LensFile::GetAssetColor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.cpp, строка 28 · function

```
FLinearColor UAssetDefinition_LensFile::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами 0.1f, 1.0f, 0.1f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FLinearColor(0.1f, 1.0f, 0.1f)
```

<a id="sym-851321"></a>

## UAssetDefinition_LensFile::OpenAssets

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.cpp, строка 33 · function

```
EAssetCommandResult UAssetDefinition_LensFile::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 33–42

```
35 Объявляет — const TArray<ULensFile*> ObjectsToOpen = OpenArgs.LoadObjects<ULensFile>();
36 Перебор — for (ULensFile* Object : ObjectsToOpen)
38   Вызывает FCameraCalibrationToolkit::CreateEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Object)
41 Возвращает EAssetCommandResult::Handled
```

<a id="sym-851322"></a>

## UAssetDefinition_LensFile::GetAssetCategories

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.h, строка 17 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LensFile::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851318)

Комментарий исходника

```
Begin UAssetDefinition interface
```

<a id="sym-851323"></a>

## UAssetDefinition_LensFile::CanImport

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.h, строка 18 · function

```
bool UAssetDefinition_LensFile::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-851324"></a>

## UAssetDefinition_LensFile::GetAssetDisplayName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.h, строка 20 · prototype

```
FText UAssetDefinition_LensFile::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851319)

<a id="sym-851325"></a>

## UAssetDefinition_LensFile::GetAssetClass

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.h, строка 21 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_LensFile::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851317)

<a id="sym-851326"></a>

## UAssetDefinition_LensFile::GetAssetColor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.h, строка 22 · prototype

```
FLinearColor UAssetDefinition_LensFile::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851320)

<a id="sym-851327"></a>

## UAssetDefinition_LensFile::OpenAssets

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetDefinition_LensFile.h, строка 23 · prototype

```
EAssetCommandResult UAssetDefinition_LensFile::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851321)

<a id="sym-851328"></a>

## FCameraCalibrationCommands::RegisterCommands

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationCommands.cpp, строка 13 · function

```
void FCameraCalibrationCommands::RegisterCommands()
```

AST · строки 13–17

```
15 Вызывает UI_COMMAND(Edit, "Edit", "Edit the current lens file.", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(ShowMediaPlaybackControls, "Show Media Playback Controls", "Show the media playback control buttons", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-851329"></a>

## FCameraCalibrationCommands::FCameraCalibrationCommands

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationCommands.h, строка 17 · function

```
FCameraCalibrationCommands::FCameraCalibrationCommands()
```

AST · строки 17–19

```
18 Инициализирует — : TCommands<FCameraCalibrationCommands>(TEXT("CameraCalibration"), NSLOCTEXT("CameraCalibrationCommands", "CameraCalibrationCommandsEdit", "CameraCalibration"), NAME_None, FCameraCalibrationEditorStyle::Get().GetStyleSetName())
19 Пустое тело функции.
```

<a id="sym-851330"></a>

## FCameraCalibrationCommands::RegisterCommands

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationCommands.h, строка 24 · prototype

```
void FCameraCalibrationCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0852.md#sym-851328)

Комментарий исходника

```
Initialize commands
```

<a id="sym-851331"></a>

## FCameraCalibrationCurveEditor::FCameraCalibrationCurveEditor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationCurveEditor.cpp, строка 6 · function

```
FCameraCalibrationCurveEditor::FCameraCalibrationCurveEditor()
```

AST · строки 6–11

```
7 Инициализирует — : FCurveEditor()
10 Записывает в InputSnapEnabledAttribute значение false
```

<a id="sym-851332"></a>

## FCameraCalibrationCurveEditor::FCameraCalibrationCurveEditor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationCurveEditor.h, строка 13 · prototype

```
FCameraCalibrationCurveEditor::FCameraCalibrationCurveEditor()
```

[Разбор связанной реализации](symbols-0852.md#sym-851331)

<a id="sym-851333"></a>

## CameraCalibrationStepsController::GetUObjectAssets

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 49 · function

```
TArray<TSoftObjectPtr<TObject>> CameraCalibrationStepsController::GetUObjectAssets()
```

AST · строки 49–79

```
51 Объявляет — TArray<TSoftObjectPtr<TObject>> Assets;
53 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
55 Объявляет — FContentBrowserDataFilter Filter;
56 Записывает в Filter.ItemTypeFilter значение EContentBrowserItemTypeFilter::IncludeFiles
57 Записывает в Filter.ItemCategoryFilter значение EContentBrowserItemCategoryFilter::IncludeAssets | EContentBrowserItemCategoryFilter::IncludeClasses | EContentBrowserItemCategoryFilter::IncludeCollections
58 Записывает в Filter.ItemAttributeFilter значение EContentBrowserItemAttributeFilter::IncludeProject
59 Записывает в Filter.bRecursivePaths значение true
61 Объявляет — FContentBrowserDataClassFilter& ClassFilter = Filter.ExtraFilters.FindOrAddFilter<FContentBrowserDataClassFilter>();
62 Вызывает ClassFilter.ClassNamesToInclude.Add(TObject::StaticClass()->GetClassPathName().ToString())
63 Записывает в ClassFilter.bRecursiveClassNamesToInclude значение true
64 Записывает в ClassFilter.bRecursiveClassNamesToExclude значение false
66 Вызывает ContentBrowserData->EnumerateItemsUnderPath(TEXT("/"), Filter, [&Assets](FContentBrowserItemData&& InItemData) { TSoftObjectPtr<TObject> MediaSourcePtr(FSoftObjectPath(InItemData.GetInternalPath().ToString())); if (MediaSourcePtr.IsValid() || MediaSourcePtr.IsPending()) { Assets.Add(MediaSourcePtr); } return true; })
78 Возвращает Assets
```

<a id="sym-851334"></a>

## CameraCalibrationStepsController::GetUObjectAssets::__anond7e9d42f0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 67 · function

```
CameraCalibrationStepsController::GetUObjectAssets::__anond7e9d42f0102(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 67–76

```
66 Захват лямбды — [&Assets]
68 Объявляет — TSoftObjectPtr<TObject> MediaSourcePtr(FSoftObjectPath(InItemData.GetInternalPath().ToString()));
70 Если (MediaSourcePtr.IsValid() || MediaSourcePtr.IsPending())
72   Вызывает Assets.Add(MediaSourcePtr)
75 Возвращает true
```

<a id="sym-851335"></a>

## FCameraCalibrationStepsController::FCameraCalibrationStepsController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 83 · function

```
FCameraCalibrationStepsController::FCameraCalibrationStepsController(TWeakPtr<FCameraCalibrationToolkit> InCameraCalibrationToolkit,ULensFile * InLensFile)
```

AST · строки 83–92

```
84 Инициализирует — : CameraCalibrationToolkit(InCameraCalibrationToolkit) , LensFile(TWeakObjectPtr<ULensFile>(InLensFile))
87 Вызывает check(CameraCalibrationToolkit.IsValid())
88 Вызывает check(LensFile.IsValid())
90 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateRaw(this, &FCameraCalibrationStepsController::OnTick), 0.0f)
```

<a id="sym-851336"></a>

## FCameraCalibrationStepsController::~FCameraCalibrationStepsController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 94 · function

```
FCameraCalibrationStepsController::~FCameraCalibrationStepsController()
```

AST · строки 94–102

```
96 Если (TickerHandle.IsValid())
98   Вызывает FTSTicker::RemoveTicker(TickerHandle)
101 Вызывает Cleanup()
```

<a id="sym-851337"></a>

## FCameraCalibrationStepsController::CreateSteps

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 104 · function

```
void FCameraCalibrationStepsController::CreateSteps()
```

AST · строки 104–174

```
108 Объявляет — const UCameraCalibrationSubsystem* Subsystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
110 Если (!Subsystem)
112   Вызывает UE_LOGF(LogCameraCalibrationEditor, Error, "Could not find UCameraCalibrationSubsystem")
113   Завершает вызов без значения
116 Объявляет — const TArray<FName> StepNames = Subsystem->GetCameraCalibrationSteps();
120 Перебор — for (const FName& StepName : StepNames)
122   Объявляет — const TSubclassOf<UCameraCalibrationStep> StepClass = Subsystem->GetCameraCalibrationStep(StepName);
124   Объявляет — UCameraCalibrationStep* const Step = NewObject<UCameraCalibrationStep>( GetTransientPackage(), StepClass, MakeUniqueObjectName(GetTransientPackage(), StepClass), RF_Transactional);
130   Вызывает check(Step)
132   Вызывает Step->Initialize(SharedThis(this))
134   Вызывает CalibrationSteps.Add(TStrongObjectPtr<UCameraCalibrationStep>(Step))
142 Цикл — for (int32 StepIdx = 0; StepIdx < CalibrationSteps.Num(); ++StepIdx)
144   Объявляет — int32 InsertIdx = StepIdx;
146   Цикл — for (int32 PrereqIdx = StepIdx+1; PrereqIdx < CalibrationSteps.Num(); ++PrereqIdx)
148     Если (CalibrationSteps[StepIdx]->DependsOnStep(CalibrationSteps[PrereqIdx].Get()))
150       Записывает в InsertIdx значение PrereqIdx + 1
154   Если (InsertIdx != StepIdx)
156     Объявляет — const TStrongObjectPtr<UCameraCalibrationStep> DependentStep = CalibrationSteps[StepIdx];
157     Вызывает CalibrationSteps.Insert(DependentStep, InsertIdx)
160     Вызывает CalibrationSteps[StepIdx].Reset()
166 Цикл — for (int32 StepIdx = 0; StepIdx < CalibrationSteps.Num(); ++StepIdx)
168   Если (!CalibrationSteps[StepIdx].IsValid())
170     Вызывает CalibrationSteps.RemoveAt(StepIdx)
171     Операция — StepIdx--
```

<a id="sym-851338"></a>

## FCameraCalibrationStepsController::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 176 · function

```
TSharedPtr<SWidget> FCameraCalibrationStepsController::BuildUI()
```

AST · строки 176–179

```
178 Возвращает SNew(SCameraCalibrationSteps, SharedThis(this))
```

<a id="sym-851339"></a>

## FCameraCalibrationStepsController::OnTick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 181 · function

```
bool FCameraCalibrationStepsController::OnTick(float DeltaTime)
```

AST · строки 181–230

```
184 Записывает в LensFileEvaluationInputs.bIsValid значение false
185 Если (const ULensComponent* const LensComponent = FindLensComponent())
187   Записывает в LensFileEvaluationInputs значение LensComponent->GetLensFileEvaluationInputs()
190 Объявляет — const FIntPoint MediaOverlayResolution = GetMediaOverlayResolution();
191 Объявляет — bool bMediaOverlayResolutionChanged = false;
192 Если (MediaOverlayResolution != LastMediaOverlayResolution)
194   Записывает в LastMediaOverlayResolution значение MediaOverlayResolution
195   Записывает в bMediaOverlayResolutionChanged значение true
199 Если (ULensFile* const LensFilePtr = GetLensFile())
201   Объявляет — const FIntPoint CameraFeedResolution = LensFilePtr->CameraFeedInfo.GetDimensions();
204   Объявляет — const bool bIsCameraFeedLargerThanMedia = CameraFeedResolution.X > MediaOverlayResolution.X || CameraFeedResolution.Y > MediaOverlayResolution.Y;
205   Если (bIsCameraFeedLargerThanMedia || bMediaOverlayResolutionChanged)
207     Вызывает ResetCameraFeedDimensions()
210   Записывает в LensFilePtr->SimulcamInfo.MediaResolution значение MediaOverlayResolution
211   Записывает в LensFilePtr->SimulcamInfo.MediaPlateAspectRatio значение (MediaOverlayResolution.Y != 0) ? (float)MediaOverlayResolution.X / (float)MediaOverlayResolution.Y : 0.0f
213   Если (CineCameraComponent.IsValid())
215     Объявляет — const float FilmbackAspectRatio = CineCameraComponent.Pin()->AspectRatio;
216     Записывает в LensFilePtr->SimulcamInfo.CGLayerAspectRatio значение FilmbackAspectRatio
221 Перебор — for (TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationSteps)
223   Если (Step.IsValid())
225     Вызывает Step->Tick(DeltaTime)
229 Возвращает true
```

<a id="sym-851340"></a>

## FCameraCalibrationStepsController::SetCameraFeedDimensionsFromMousePosition

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 232 · function

```
void FCameraCalibrationStepsController::SetCameraFeedDimensionsFromMousePosition(FVector2D MousePosition)
```

AST · строки 232–268

```
236 Объявляет — const FIntPoint MediaOverlayResolution = GetMediaOverlayResolution();
238 Объявляет — FIntPoint CameraFeedDimensions = FIntPoint(0, 0);
239 Записывает в CameraFeedDimensions.X значение FMath::Abs((MediaOverlayResolution.X / 2) - FMath::Floor(MousePosition.X)) * 2
240 Записывает в CameraFeedDimensions.Y значение FMath::Abs((MediaOverlayResolution.Y / 2) - FMath::Floor(MousePosition.Y)) * 2
243 Если ((CameraFeedDimensions.X == 0) || (CameraFeedDimensions.Y == 0))
245   Завершает вызов без значения
248 Если (ULensFile* const LensFilePtr = GetLensFile())
251   Если (CineCameraComponent.IsValid())
253     Объявляет — const float CameraFeedAspectRatio = CameraFeedDimensions.X / (float)CameraFeedDimensions.Y;
254     Объявляет — const float CameraAspectRatio = CineCameraComponent->AspectRatio;
257     Объявляет — constexpr float AspectRatioNudgeTolerance = 0.1f;
258     Если (FMath::IsNearlyEqual(CameraAspectRatio, CameraFeedAspectRatio, AspectRatioNudgeTolerance))
260       Вызывает MinimizeAspectRatioError(CameraFeedDimensions, CameraAspectRatio)
264     Объявляет — constexpr bool bMarkAsOverridden = true;
265     Вызывает LensFilePtr->CameraFeedInfo.SetDimensions(CameraFeedDimensions, bMarkAsOverridden)
```

<a id="sym-851341"></a>

## FCameraCalibrationStepsController::SetCameraFeedDimensions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 270 · function

```
void FCameraCalibrationStepsController::SetCameraFeedDimensions(FIntPoint Dimensions,bool bMarkAsOverridden)
```

AST · строки 270–276

```
272 Если (ULensFile* const LensFilePtr = GetLensFile())
274   Вызывает LensFilePtr->CameraFeedInfo.SetDimensions(Dimensions, bMarkAsOverridden)
```

<a id="sym-851342"></a>

## FCameraCalibrationStepsController::ResetCameraFeedDimensions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 278 · function

```
void FCameraCalibrationStepsController::ResetCameraFeedDimensions()
```

AST · строки 278–319

```
280 Объявляет — TStrongObjectPtr<ULensFile> PinnedLensFile = LensFile.Pin();
281 Если (!PinnedLensFile.IsValid())
283   Завершает вызов без значения
286 Объявляет — float CameraAspectRatio = 0.0f;
287 Если (CineCameraComponent.IsValid())
289   Записывает в CameraAspectRatio значение CineCameraComponent->AspectRatio
291 Иначе
291   Если (Camera.IsValid())
293     Записывает в CameraAspectRatio значение Camera->GetCameraComponent()->AspectRatio
296 Если (FMath::IsNearlyZero(CameraAspectRatio))
298   Завершает вызов без значения
302 Объявляет — const FIntPoint MediaResolution = GetMediaOverlayResolution();
303 Объявляет — const float MediaAspectRatio = MediaResolution.Y != 0 ? MediaResolution.X / (float)MediaResolution.Y : 0.0f;
305 Объявляет — FIntPoint CameraFeedDimensions = MediaResolution;
306 Если (CameraAspectRatio > MediaAspectRatio)
308   Записывает в CameraFeedDimensions.Y значение CameraFeedDimensions.X / CameraAspectRatio
310 Иначе
312   Записывает в CameraFeedDimensions.X значение CameraFeedDimensions.Y * CameraAspectRatio
315 Записывает в PinnedLensFile->SimulcamInfo.CGLayerAspectRatio значение CameraAspectRatio
317 Объявляет — constexpr bool bMarkAsOverridden = false;
318 Вызывает PinnedLensFile->CameraFeedInfo.SetDimensions(CameraFeedDimensions, bMarkAsOverridden)
```

<a id="sym-851343"></a>

## FCameraCalibrationStepsController::MinimizeAspectRatioError

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 321 · function

```
void FCameraCalibrationStepsController::MinimizeAspectRatioError(FIntPoint & CameraFeedDimensions,float CameraAspectRatio)
```

AST · строки 321–362

```
323 Объявляет — float CameraFeedAspectRatio = (CameraFeedDimensions.Y > 0) ? CameraFeedDimensions.X / (float)CameraFeedDimensions.Y : 0.0f;
326 Объявляет — int32 NumIterations = 0;
327 Объявляет — constexpr int32 MaxIterations = 20;
329 Объявляет — constexpr float AspectRatioErrorTolerance = 0.001f;
330 Цикл с условием — while ((!FMath::IsNearlyEqual(CameraAspectRatio, CameraFeedAspectRatio, AspectRatioErrorTolerance)) && NumIterations < MaxIterations)
333   Если (CameraFeedAspectRatio < CameraAspectRatio)
336     Если (NumIterations % 2 == 0)
338       Обновляет CameraFeedDimensions.X операцией += с 2
340     Иначе
342       Обновляет CameraFeedDimensions.Y операцией -= с 2
345   Иначе
348     Если (NumIterations % 2 == 0)
350       Обновляет CameraFeedDimensions.X операцией -= с 2
352     Иначе
354       Обновляет CameraFeedDimensions.Y операцией += с 2
358   Записывает в CameraFeedAspectRatio значение (CameraFeedDimensions.Y > 0) ? CameraFeedDimensions.X / (float)CameraFeedDimensions.Y : 0.0f
360   Операция — NumIterations++
```

<a id="sym-851344"></a>

## FCameraCalibrationStepsController::Cleanup

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 364 · function

```
void FCameraCalibrationStepsController::Cleanup()
```

AST · строки 364–386

```
366 Перебор — for (TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationSteps)
368   Если (Step.IsValid())
370     Вызывает Step->Shutdown()
371     Вызывает Step.Reset()
375 Вызывает ClearMedia()
377 Если (InternalMediaPlayer.IsValid())
379   Вызывает InternalMediaPlayer->Close()
380   Вызывает InternalMediaPlayer.Reset()
383 Вызывает Camera.Reset()
385 Вызывает IMediaProfileManager::Get().OnMediaProfileChanged().RemoveAll(this)
```

<a id="sym-851345"></a>

## FCameraCalibrationStepsController::GetWorld

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 388 · function

```
UWorld * FCameraCalibrationStepsController::GetWorld() const
```

AST · строки 388–391

```
390 Возвращает GEditor ? GEditor->GetEditorWorldContext().World() : nullptr
```

<a id="sym-851346"></a>

## FCameraCalibrationStepsController::GetCameraFeedSize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 393 · function

```
FIntPoint FCameraCalibrationStepsController::GetCameraFeedSize() const
```

AST · строки 393–401

```
395 Если (ULensFile* LensFilePtr = GetLensFile())
397   Возвращает LensFilePtr->CameraFeedInfo.GetDimensions()
400 Возвращает FIntPoint(0, 0)
```

<a id="sym-851347"></a>

## FCameraCalibrationStepsController::InitializeMediaPlayer

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 403 · function

```
void FCameraCalibrationStepsController::InitializeMediaPlayer()
```

AST · строки 403–506

```
409 Записывает в InternalMediaPlayer значение TStrongObjectPtr<UMediaPlayer>(NewObject<UMediaPlayer>( GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UMediaPlayer::StaticClass()) ))
414 Если (!InternalMediaPlayer.IsValid())
416   Вызывает UE_LOGF(LogCameraCalibrationEditor, Warning, "Failed to create MediaPlayer")
417   Вызывает Cleanup()
418   Завершает вызов без значения
421 Записывает в InternalMediaPlayer->PlayOnOpen значение true
422 Вызывает InternalMediaPlayer->SetLooping(true)
425 Записывает в MediaTexture значение NewObject<UMediaTexture>(GetTransientPackage(), NAME_None, RF_Transient)
427 Если (MediaTexture.IsValid())
429   Записывает в MediaTexture->AutoClear значение true
430   Вызывает MediaTexture->SetMediaPlayer(InternalMediaPlayer.Get())
431   Вызывает MediaTexture->UpdateResource()
435 Если (const UMediaProfile* MediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile())
437   Объявляет — bool bFoundPreferredMediaSource = false;
439   Цикл — for (int32 MediaSourceIdx = 0; MediaSourceIdx < MediaProfile->NumMediaSources(); ++MediaSourceIdx)
441     Объявляет — UMediaSource* MediaSource = MediaProfile->GetMediaSource(MediaSourceIdx);
443     Если (Cast<UTimeSynchronizableMediaSource>(MediaSource))
445       Записывает в MediaProfileSourceIndex значение MediaSourceIdx
446       Записывает в ExternalMediaTexture значение MediaProfile->GetPlaybackManager()->OpenSourceFromIndex(MediaProfileSourceIndex, this)
447       Записывает в bFoundPreferredMediaSource значение true
450       Выходит из ближайшего цикла или switch — break;
454   Если (!bFoundPreferredMediaSource)
456     Цикл — for (int32 MediaSourceIdx = 0; MediaSourceIdx < MediaProfile->NumMediaSources(); ++MediaSourceIdx)
458       Если (UMediaSource* MediaSource = MediaProfile->GetMediaSource(MediaSourceIdx))
460         Записывает в MediaProfileSourceIndex значение MediaSourceIdx
461         Записывает в ExternalMediaTexture значение MediaProfile->GetPlaybackManager()->OpenSourceFromIndex(MediaProfileSourceIndex, this)
464         Выходит из ближайшего цикла или switch — break;
470 Объявляет — const FIntPoint DefaultResolution(1920, 1080);
471 Если (ULensFile* LensFilePtr = LensFile.Get())
474   Объявляет — const float AspectRatio = (DefaultResolution.Y != 0) ? DefaultResolution.X / (float)DefaultResolution.Y : 1.0f;
475   Записывает в LensFilePtr->SimulcamInfo.CGLayerAspectRatio значение AspectRatio
476   Записывает в LensFilePtr->SimulcamInfo.MediaPlateAspectRatio значение AspectRatio
480   Если (!LensFilePtr->CameraFeedInfo.IsOverridden())
482     Вызывает LensFilePtr->CameraFeedInfo.SetDimensions(DefaultResolution)
487 Если (ACameraActor* CameraGuess = FindFirstCameraWithCurrentLens())
489   Вызывает SetCamera(CameraGuess)
491 Иначе
493   Вызывает SetCamera(FindDefaultCamera())
497 Записывает в CachedMediaRenderTarget значение TStrongObjectPtr<UTextureRenderTarget2D>(NewObject<UTextureRenderTarget2D>( GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UTextureRenderTarget2D::StaticClass())))
501 Записывает в CachedMediaRenderTarget->RenderTargetFormat значение ETextureRenderTargetFormat::RTF_RGBA8
502 Записывает в CachedMediaRenderTarget->ClearColor значение FLinearColor::Black
503 Записывает в CachedMediaRenderTarget->bAutoGenerateMips значение false
504 Вызывает CachedMediaRenderTarget->InitAutoFormat(DefaultResolution.X, DefaultResolution.Y)
505 Вызывает CachedMediaRenderTarget->UpdateResourceImmediate(true)
```

<a id="sym-851348"></a>

## FCameraCalibrationStepsController::GetOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 508 · function

```
UMaterialInterface * FCameraCalibrationStepsController::GetOverlayMaterial(EOverlayPassType OverlayPassType) const
```

AST · строки 508–520

```
510 Если (OverlayPassType == EOverlayPassType::ToolOverlay)
512   Возвращает ToolOverlayMaterial.Get()
514 Иначе
514   Если (OverlayPassType == EOverlayPassType::UserOverlay)
516     Возвращает UserOverlayMaterial.Get()
519 Возвращает nullptr
```

<a id="sym-851349"></a>

## FCameraCalibrationStepsController::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 522 · function

```
bool FCameraCalibrationStepsController::IsOverlayEnabled(EOverlayPassType OverlayPassType) const
```

AST · строки 522–534

```
524 Выбор ветви — switch (OverlayPassType)
526   Ветка EOverlayPassType::ToolOverlay
527     Возвращает bToolOverlayEnabled
529   Ветка EOverlayPassType::UserOverlay
530     Возвращает bUserOverlayEnabled
533 Возвращает false
```

<a id="sym-851350"></a>

## FCameraCalibrationStepsController::SetOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 536 · function

```
void FCameraCalibrationStepsController::SetOverlayEnabled(const bool bEnabled,EOverlayPassType OverlayPassType)
```

AST · строки 536–548

```
538 Выбор ветви — switch (OverlayPassType)
540   Ветка EOverlayPassType::ToolOverlay
541     Записывает в bToolOverlayEnabled значение bEnabled
542     Выходит из ближайшего цикла или switch — break;
544   Ветка EOverlayPassType::UserOverlay
545     Записывает в bUserOverlayEnabled значение bEnabled
546     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-851351"></a>

## FCameraCalibrationStepsController::SetOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 550 · function

```
void FCameraCalibrationStepsController::SetOverlayMaterial(UMaterialInterface * InOverlay,bool bShowOverlay,EOverlayPassType OverlayPassType)
```

AST · строки 550–571

```
552 Если (OverlayPassType == EOverlayPassType::ToolOverlay)
554   Записывает в ToolOverlayMaterial значение InOverlay
556 Иначе
556   Если (OverlayPassType == EOverlayPassType::UserOverlay)
558     Записывает в UserOverlayMaterial значение InOverlay
562 Если (InOverlay)
564   Вызывает SetOverlayEnabled(bShowOverlay, OverlayPassType)
566 Иначе
569   Вызывает SetOverlayEnabled(false, OverlayPassType)
```

<a id="sym-851352"></a>

## FCameraCalibrationStepsController::GetWiperWeight

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 573 · function

```
float FCameraCalibrationStepsController::GetWiperWeight() const
```

AST · строки 573–576

```
575 Возвращает WiperWeight
```

<a id="sym-851353"></a>

## FCameraCalibrationStepsController::SetWiperWeight

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 578 · function

```
void FCameraCalibrationStepsController::SetWiperWeight(float InWeight)
```

Выполняет присваивание WiperWeight из InWeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–581

```
580 Записывает в WiperWeight значение InWeight
```

<a id="sym-851354"></a>

## FCameraCalibrationStepsController::SetCamera

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 583 · function

```
void FCameraCalibrationStepsController::SetCamera(ACameraActor * InCamera)
```

AST · строки 583–599

```
585 Записывает в Camera значение InCamera
587 Если (!InCamera)
589   Завершает вызов без значения
592 Объявляет — TInlineComponentArray<UCineCameraComponent*> CameraComponents;
593 Вызывает InCamera->GetComponents(CameraComponents)
595 Если (CameraComponents.Num() > 0)
597   Записывает в CineCameraComponent значение CameraComponents[0]
```

<a id="sym-851355"></a>

## FCameraCalibrationStepsController::GetCamera

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 601 · function

```
ACameraActor * FCameraCalibrationStepsController::GetCamera() const
```

Возвращает результат Camera.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–604

```
603 Возвращает Camera.Get()
```

<a id="sym-851356"></a>

## FCameraCalibrationStepsController::GetCameraFeedAspectRatio

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 606 · function

```
float FCameraCalibrationStepsController::GetCameraFeedAspectRatio() const
```

AST · строки 606–621

```
608 Объявляет — TStrongObjectPtr<ULensFile> PinnedLensFile = LensFile.Pin();
609 Если (!PinnedLensFile)
611   Возвращает 1.0f
614 Если (PinnedLensFile->CameraFeedInfo.IsValid())
616   Объявляет — const FVector2D CameraFeedDimensions(PinnedLensFile->CameraFeedInfo.GetDimensions());
617   Возвращает CameraFeedDimensions.X / CameraFeedDimensions.Y
620 Возвращает 1.0f
```

<a id="sym-851357"></a>

## FCameraCalibrationStepsController::OnSimulcamViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 623 · function

```
void FCameraCalibrationStepsController::OnSimulcamViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 623–648

```
625 Объявляет — bool bStepHandled = false;
627 Перебор — for (TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationSteps)
629   Если (Step.IsValid() && Step->IsActive())
631     Обновляет bStepHandled операцией |= с Step->OnViewportClicked(MyGeometry, MouseEvent)
632     Выходит из ближайшего цикла или switch — break;
637 Если (bStepHandled)
639   Завершает вызов без значения
643 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
645   Вызывает TogglePlay()
646   Завершает вызов без значения
```

<a id="sym-851358"></a>

## FCameraCalibrationStepsController::OnSimulcamViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 650 · function

```
bool FCameraCalibrationStepsController::OnSimulcamViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

AST · строки 650–664

```
652 Объявляет — bool bStepHandled = false;
654 Перебор — for (TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationSteps)
656   Если (Step.IsValid() && Step->IsActive())
658     Обновляет bStepHandled операцией |= с Step->OnViewportInputKey(InKey, InEvent)
659     Выходит из ближайшего цикла или switch — break;
663 Возвращает bStepHandled
```

<a id="sym-851359"></a>

## FCameraCalibrationStepsController::OnSimulcamViewportMarqueeSelect

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 666 · function

```
void FCameraCalibrationStepsController::OnSimulcamViewportMarqueeSelect(FVector2D StartPosition,FVector2D EndPosition)
```

AST · строки 666–676

```
668 Перебор — for (TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationSteps)
670   Если (Step.IsValid() && Step->IsActive())
672     Вызывает Step->OnViewportMarqueeSelect(StartPosition, EndPosition)
673     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-851360"></a>

## FCameraCalibrationStepsController::OnRewindButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 678 · function

```
FReply FCameraCalibrationStepsController::OnRewindButtonClicked()
```

AST · строки 678–687

```
681 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
683   Вызывает MediaPlayer->Rewind()
686 Возвращает FReply::Handled()
```

<a id="sym-851361"></a>

## FCameraCalibrationStepsController::OnReverseButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 689 · function

```
FReply FCameraCalibrationStepsController::OnReverseButtonClicked()
```

AST · строки 689–698

```
692 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
694   Вызывает MediaPlayer->SetRate(GetFasterReverseRate())
697 Возвращает FReply::Handled()
```

<a id="sym-851362"></a>

## FCameraCalibrationStepsController::OnStepBackButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 700 · function

```
FReply FCameraCalibrationStepsController::OnStepBackButtonClicked()
```

AST · строки 700–734

```
702 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
704   Объявляет — const float DefaultStepRateInMilliseconds = GetDefault<UCameraCalibrationEditorSettings>()->DefaultMediaStepRateInMilliseconds;
705   Объявляет — const bool bForceDefaultStepRate = GetDefault<UCameraCalibrationEditorSettings>()->bForceDefaultMediaStepRate;
708   Объявляет — const float MediaFrameRate = MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
711   Объявляет — float MillisecondsPerStep = 0.0f;
712   Если (FMath::IsNearlyEqual(MediaFrameRate, 0.0f) || bForceDefaultStepRate)
714     Записывает в MillisecondsPerStep значение DefaultStepRateInMilliseconds
716   Иначе
718     Записывает в MillisecondsPerStep значение 1000.0f / MediaFrameRate
722   Объявляет — const FTimespan TicksInOneStep = ETimespan::TicksPerMillisecond * (MillisecondsPerStep);
723   Объявляет — FTimespan PreviousStepTime = MediaPlayer->GetTime() - TicksInOneStep;
724   Если (PreviousStepTime < FTimespan::Zero())
726     Записывает в PreviousStepTime значение FTimespan::Zero()
729   Вызывает MediaPlayer->Seek(PreviousStepTime)
730   Вызывает MediaPlayer->Pause()
733 Возвращает FReply::Handled()
```

<a id="sym-851363"></a>

## FCameraCalibrationStepsController::OnPlayButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 736 · function

```
FReply FCameraCalibrationStepsController::OnPlayButtonClicked()
```

AST · строки 736–744

```
738 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
740   Вызывает MediaPlayer->Play()
743 Возвращает FReply::Handled()
```

<a id="sym-851364"></a>

## FCameraCalibrationStepsController::OnPauseButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 746 · function

```
FReply FCameraCalibrationStepsController::OnPauseButtonClicked()
```

AST · строки 746–754

```
748 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
750   Вызывает MediaPlayer->Pause()
753 Возвращает FReply::Handled()
```

<a id="sym-851365"></a>

## FCameraCalibrationStepsController::OnStepForwardButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 756 · function

```
FReply FCameraCalibrationStepsController::OnStepForwardButtonClicked()
```

AST · строки 756–792

```
758 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
760   Объявляет — const float DefaultStepRateInMilliseconds = GetDefault<UCameraCalibrationEditorSettings>()->DefaultMediaStepRateInMilliseconds;
761   Объявляет — const bool bForceDefaultStepRate = GetDefault<UCameraCalibrationEditorSettings>()->bForceDefaultMediaStepRate;
764   Объявляет — const float MediaFrameRate = MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
767   Объявляет — float MillisecondsPerStep = 0.0f;
768   Если (FMath::IsNearlyEqual(MediaFrameRate, 0.0f) || bForceDefaultStepRate)
770     Записывает в MillisecondsPerStep значение DefaultStepRateInMilliseconds
772   Иначе
774     Записывает в MillisecondsPerStep значение 1000.0f / MediaFrameRate
779   Объявляет — const FTimespan TicksInOneStep = ETimespan::TicksPerMillisecond * (MillisecondsPerStep);
780   Объявляет — const FTimespan NextStepTime = MediaPlayer->GetTime() + TicksInOneStep;
783   Объявляет — const FTimespan Duration = MediaPlayer->GetDuration();
784   Если ((NextStepTime + TicksInOneStep) < Duration)
786     Вызывает MediaPlayer->Seek(NextStepTime)
787     Вызывает MediaPlayer->Pause()
791 Возвращает FReply::Handled()
```

<a id="sym-851366"></a>

## FCameraCalibrationStepsController::OnForwardButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 794 · function

```
FReply FCameraCalibrationStepsController::OnForwardButtonClicked()
```

AST · строки 794–803

```
797 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
799   Вызывает MediaPlayer->SetRate(GetFasterForwardRate())
802 Возвращает FReply::Handled()
```

<a id="sym-851367"></a>

## FCameraCalibrationStepsController::DoesMediaSupportSeeking

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 805 · function

```
bool FCameraCalibrationStepsController::DoesMediaSupportSeeking() const
```

AST · строки 805–813

```
807 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
809   Возвращает MediaPlayer->SupportsSeeking()
812 Возвращает false
```

<a id="sym-851368"></a>

## FCameraCalibrationStepsController::DoesMediaSupportNextReverseRate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 815 · function

```
bool FCameraCalibrationStepsController::DoesMediaSupportNextReverseRate() const
```

AST · строки 815–824

```
817 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
819   Объявляет — constexpr bool Unthinned = false;
820   Возвращает MediaPlayer->SupportsRate(GetFasterReverseRate(), Unthinned)
823 Возвращает false
```

<a id="sym-851369"></a>

## FCameraCalibrationStepsController::DoesMediaSupportNextForwardRate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 826 · function

```
bool FCameraCalibrationStepsController::DoesMediaSupportNextForwardRate() const
```

AST · строки 826–835

```
828 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
830   Объявляет — constexpr bool Unthinned = false;
831   Возвращает MediaPlayer->SupportsRate(GetFasterForwardRate(), Unthinned)
834 Возвращает false
```

<a id="sym-851370"></a>

## FCameraCalibrationStepsController::GetFasterReverseRate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 837 · function

```
float FCameraCalibrationStepsController::GetFasterReverseRate() const
```

AST · строки 837–855

```
839 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
842   Объявляет — float Rate = MediaPlayer->GetRate();
845   Если (Rate > -1.0f)
847     Возвращает -1.0f
851   Возвращает 2.0f * Rate
854 Возвращает -1.0f
```

<a id="sym-851371"></a>

## FCameraCalibrationStepsController::GetFasterForwardRate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 857 · function

```
float FCameraCalibrationStepsController::GetFasterForwardRate() const
```

AST · строки 857–875

```
859 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
862   Объявляет — float Rate = MediaPlayer->GetRate();
865   Если (Rate < 1.0f)
867     Записывает в Rate значение 1.0f
871   Возвращает 2.0f * Rate
874 Возвращает 1.0f
```

<a id="sym-851372"></a>

## FCameraCalibrationStepsController::ToggleShowMediaPlaybackControls

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 877 · function

```
void FCameraCalibrationStepsController::ToggleShowMediaPlaybackControls()
```

AST · строки 877–880

```
879 Записывает в bShowMediaPlaybackButtons значение !bShowMediaPlaybackButtons
```

<a id="sym-851373"></a>

## FCameraCalibrationStepsController::AreMediaPlaybackControlsVisible

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 882 · function

```
bool FCameraCalibrationStepsController::AreMediaPlaybackControlsVisible() const
```

AST · строки 882–885

```
884 Возвращает bShowMediaPlaybackButtons
```

<a id="sym-851374"></a>

## FCameraCalibrationStepsController::FindFirstCameraWithCurrentLens

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 887 · function

```
ACameraActor * FCameraCalibrationStepsController::FindFirstCameraWithCurrentLens() const
```

AST · строки 887–911

```
890 Объявляет — ACineCameraActor* FirstCamera = nullptr;
891 Цикл — for (TActorIterator<ACineCameraActor> CameraItr(GetWorld()); CameraItr; ++CameraItr)
893   Объявляет — ACineCameraActor* CameraActor = *CameraItr;
895   Если (ULensComponent* FoundLensComponent = FindLensComponentOnCamera(CameraActor))
897     Если (FirstCamera == nullptr)
899       Записывает в FirstCamera значение CameraActor
901     Иначе
903       Объявляет — FText ErrorMessage = LOCTEXT("MoreThanOneCameraFoundError", "There are multiple cameras in the scene using this LensFile. When the asset editor opens, be sure to select the correct camera if not already selected.");
904       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
905       Выходит из ближайшего цикла или switch — break;
910 Возвращает FirstCamera
```

<a id="sym-851375"></a>

## FCameraCalibrationStepsController::FindDefaultCamera

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 913 · function

```
ACameraActor * FCameraCalibrationStepsController::FindDefaultCamera() const
```

AST · строки 913–934

```
915 Цикл — for (TActorIterator<ACineCameraActor> CamActorIt(GetWorld()); CamActorIt; ++CamActorIt)
917   Объявляет — ACineCameraActor* FoundActor = *CamActorIt;
918   Если (IsValid(FoundActor))
920     Возвращает FoundActor
924 Цикл — for (TActorIterator<ACameraActor> CamActorIt(GetWorld()); CamActorIt; ++CamActorIt)
926   Объявляет — ACameraActor* FoundActor = *CamActorIt;
927   Если (IsValid(FoundActor))
929     Возвращает FoundActor
933 Возвращает nullptr
```

<a id="sym-851376"></a>

## FCameraCalibrationStepsController::TogglePlay

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 936 · function

```
void FCameraCalibrationStepsController::TogglePlay()
```

AST · строки 936–952

```
940 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
942   Если (MediaPlayer->IsPaused())
944     Вызывает MediaPlayer->Play()
946   Иначе
949     Вызывает MediaPlayer->Pause()
```

<a id="sym-851377"></a>

## FCameraCalibrationStepsController::Play

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 954 · function

```
void FCameraCalibrationStepsController::Play()
```

AST · строки 954–960

```
956 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
958   Вызывает MediaPlayer->Play()
```

<a id="sym-851378"></a>

## FCameraCalibrationStepsController::Pause

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 962 · function

```
void FCameraCalibrationStepsController::Pause()
```

AST · строки 962–968

```
964 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
966   Вызывает MediaPlayer->Pause()
```

<a id="sym-851379"></a>

## FCameraCalibrationStepsController::IsPaused

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 970 · function

```
bool FCameraCalibrationStepsController::IsPaused() const
```

AST · строки 970–978

```
972 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
974   Возвращает MediaPlayer->IsPaused()
977 Возвращает true
```

<a id="sym-851380"></a>

## FCameraCalibrationStepsController::GetLensFileEvaluationInputs

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 980 · function

```
FLensFileEvaluationInputs FCameraCalibrationStepsController::GetLensFileEvaluationInputs() const
```

AST · строки 980–983

```
982 Возвращает LensFileEvaluationInputs
```

<a id="sym-851381"></a>

## FCameraCalibrationStepsController::GetLensFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 985 · function

```
ULensFile * FCameraCalibrationStepsController::GetLensFile() const
```

AST · строки 985–993

```
987 Если (LensFile.IsValid())
989   Возвращает LensFile.Get()
992 Возвращает nullptr
```

<a id="sym-851382"></a>

## FCameraCalibrationStepsController::FindLensComponentOnCamera

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 995 · function

```
ULensComponent * FCameraCalibrationStepsController::FindLensComponentOnCamera(ACameraActor * CineCamera) const
```

AST · строки 995–1013

```
997 Объявляет — const ULensFile* OpenLensFile = GetLensFile();
998 Если (CineCamera && OpenLensFile)
1000   Объявляет — TInlineComponentArray<ULensComponent*> LensComponents;
1001   Вызывает CineCamera->GetComponents(LensComponents)
1003   Перебор — for (ULensComponent* LensComponent : LensComponents)
1005     Если (LensComponent->GetLensFile() == OpenLensFile)
1007       Возвращает LensComponent
1012 Возвращает nullptr
```

<a id="sym-851383"></a>

## FCameraCalibrationStepsController::FindLensComponent

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1015 · function

```
ULensComponent * FCameraCalibrationStepsController::FindLensComponent() const
```

AST · строки 1015–1018

```
1017 Возвращает FindLensComponentOnCamera(GetCamera())
```

<a id="sym-851384"></a>

## FCameraCalibrationStepsController::GetDistortionHandler

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1020 · function

```
const ULensDistortionModelHandlerBase * FCameraCalibrationStepsController::GetDistortionHandler() const
```

AST · строки 1020–1028

```
1022 Если (ULensComponent* LensComponent = FindLensComponent())
1024   Возвращает LensComponent->GetLensDistortionHandler()
1027 Возвращает nullptr
```

<a id="sym-851385"></a>

## FCameraCalibrationStepsController::SetMediaSource

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1030 · function

```
bool FCameraCalibrationStepsController::SetMediaSource(UMediaSource * InMediaSource)
```

AST · строки 1030–1047

```
1032 Вызывает ClearMedia()
1034 Если (!InternalMediaPlayer.IsValid())
1036   Возвращает false
1039 Если (!InMediaSource)
1041   Возвращает true
1044 Вызывает InternalMediaPlayer->OpenSource(InMediaSource)
1045 Вызывает InternalMediaPlayer->Play()
1046 Возвращает false
```

<a id="sym-851386"></a>

## FCameraCalibrationStepsController::SetMediaTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1049 · function

```
bool FCameraCalibrationStepsController::SetMediaTexture(UMediaTexture * InMediaTexture)
```

AST · строки 1049–1055

```
1051 Вызывает ClearMedia()
1053 Записывает в ExternalMediaTexture значение InMediaTexture
1054 Возвращает true
```

<a id="sym-851387"></a>

## FCameraCalibrationStepsController::SetMediaProfileSource

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1057 · function

```
bool FCameraCalibrationStepsController::SetMediaProfileSource(UMediaSource * InMediaProfileSource)
```

AST · строки 1057–1074

```
1059 Вызывает ClearMedia()
1061 Если (UMediaProfile* MediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile())
1063   Записывает в MediaProfileSourceIndex значение MediaProfile->FindMediaSourceIndex(InMediaProfileSource)
1064   Если (MediaProfileSourceIndex == INDEX_NONE)
1066     Возвращает false
1069   Записывает в ExternalMediaTexture значение MediaProfile->GetPlaybackManager()->OpenSourceFromIndex(MediaProfileSourceIndex, this)
1070   Возвращает ExternalMediaTexture.IsValid()
1073 Возвращает false
```

<a id="sym-851388"></a>

## FCameraCalibrationStepsController::ClearMedia

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1076 · function

```
void FCameraCalibrationStepsController::ClearMedia()
```

AST · строки 1076–1092

```
1078 Если (MediaProfileSourceIndex != INDEX_NONE)
1080   Если (UMediaProfile* MediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile())
1082     Объявляет — UMediaProfilePlaybackManager::FCloseSourceArgs Args;
1083     Записывает в Args.Consumer значение this
1085     Вызывает MediaProfile->GetPlaybackManager()->CloseSourceFromIndex(MediaProfileSourceIndex, Args)
1089 Записывает в MediaProfileSourceIndex значение INDEX_NONE
1090 Вызывает InternalMediaPlayer->Close()
1091 Записывает в ExternalMediaTexture значение nullptr
```

<a id="sym-851389"></a>

## FCameraCalibrationStepsController::GetMediaProfileSources

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1094 · function

```
void FCameraCalibrationStepsController::GetMediaProfileSources(TArray<TWeakObjectPtr<UMediaSource>> & OutSources) const
```

AST · строки 1094–1113

```
1096 Объявляет — const UMediaProfile* MediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
1097 Если (!MediaProfile)
1099   Завершает вызов без значения
1102 Цикл — for (int32 MediaSourceIdx = 0; MediaSourceIdx < MediaProfile->NumMediaSources(); ++MediaSourceIdx)
1104   Если (UMediaSource* MediaSource = MediaProfile->GetMediaSource(MediaSourceIdx))
1107     Если (MediaSource->Validate())
1109       Вызывает OutSources.Add(TWeakObjectPtr<UMediaSource>(MediaSource))
```

<a id="sym-851390"></a>

## FCameraCalibrationStepsController::GetMediaSourceAssets

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1115 · function

```
TArray<TSoftObjectPtr<UMediaSource>> FCameraCalibrationStepsController::GetMediaSourceAssets() const
```

AST · строки 1115–1118

```
1117 Возвращает CameraCalibrationStepsController::GetUObjectAssets<UMediaSource>()
```

<a id="sym-851391"></a>

## FCameraCalibrationStepsController::GetMediaTextureAssets

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1120 · function

```
TArray<TSoftObjectPtr<UMediaTexture>> FCameraCalibrationStepsController::GetMediaTextureAssets() const
```

AST · строки 1120–1123

```
1122 Возвращает CameraCalibrationStepsController::GetUObjectAssets<UMediaTexture>()
```

<a id="sym-851392"></a>

## FCameraCalibrationStepsController::GetMediaSourceUrl

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1126 · function

```
FString FCameraCalibrationStepsController::GetMediaSourceUrl() const
```

AST · строки 1126–1134

```
1128 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
1130   Возвращает MediaPlayer->GetUrl()
1133 Возвращает TEXT("")
```

<a id="sym-851393"></a>

## FCameraCalibrationStepsController::GetMediaSource

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1136 · function

```
UMediaSource * FCameraCalibrationStepsController::GetMediaSource() const
```

AST · строки 1136–1144

```
1138 Если (!InternalMediaPlayer.IsValid())
1140   Возвращает nullptr
1143 Возвращает InternalMediaPlayer->GetPlaylist()->Get(InternalMediaPlayer->GetPlaylistIndex())
```

<a id="sym-851394"></a>

## FCameraCalibrationStepsController::GetMediaProfileSource

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1146 · function

```
UMediaSource * FCameraCalibrationStepsController::GetMediaProfileSource() const
```

AST · строки 1146–1157

```
1148 Если (MediaProfileSourceIndex != INDEX_NONE)
1150   Если (UMediaProfile* MediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile())
1152     Возвращает MediaProfile->GetMediaSource(MediaProfileSourceIndex)
1156 Возвращает nullptr
```

<a id="sym-851395"></a>

## FCameraCalibrationStepsController::GetMediaTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1159 · function

```
UMediaTexture * FCameraCalibrationStepsController::GetMediaTexture() const
```

Возвращает результат ExternalMediaTexture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1159–1162

```
1161 Возвращает ExternalMediaTexture.Get()
```

<a id="sym-851396"></a>

## FCameraCalibrationStepsController::GetMediaPlayer

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1164 · function

```
UMediaPlayer * FCameraCalibrationStepsController::GetMediaPlayer() const
```

AST · строки 1164–1177

```
1166 Если (ExternalMediaTexture.IsValid())
1168   Возвращает ExternalMediaTexture->GetMediaPlayer()
1171 Если (InternalMediaPlayer.IsValid())
1173   Возвращает InternalMediaPlayer.Get()
1176 Возвращает nullptr
```

<a id="sym-851397"></a>

## FCameraCalibrationStepsController::GetCalibrationSteps

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1179 · function

```
const TConstArrayView<TStrongObjectPtr<UCameraCalibrationStep>> FCameraCalibrationStepsController::GetCalibrationSteps() const
```

AST · строки 1179–1182

```
1181 Возвращает TConstArrayView<TStrongObjectPtr<UCameraCalibrationStep>>(CalibrationSteps)
```

<a id="sym-851398"></a>

## FCameraCalibrationStepsController::SelectStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1184 · function

```
void FCameraCalibrationStepsController::SelectStep(const FName & Name)
```

AST · строки 1184–1203

```
1186 Перебор — for (TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationSteps)
1188   Если (Step.IsValid())
1190     Если (Name == Step->FriendlyName())
1192       Вызывает Step->Activate()
1195       Вызывает SetOverlayMaterial(Step->GetOverlayMID(), Step->IsOverlayEnabled(), EOverlayPassType::ToolOverlay)
1197     Иначе
1199       Вызывает Step->Deactivate()
```

<a id="sym-851399"></a>

## FCameraCalibrationStepsController::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1205 · function

```
void FCameraCalibrationStepsController::Initialize()
```

AST · строки 1205–1213

```
1209 Вызывает InitializeMediaPlayer()
1210 Вызывает CreateSteps()
1212 Вызывает IMediaProfileManager::Get().OnMediaProfileChanged().AddSP(this, &FCameraCalibrationStepsController::OnActiveMediaProfileChanged)
```

<a id="sym-851400"></a>

## FCameraCalibrationStepsController::GetMediaOverlayTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1215 · function

```
UMediaTexture * FCameraCalibrationStepsController::GetMediaOverlayTexture() const
```

AST · строки 1215–1228

```
1217 Если (ExternalMediaTexture.IsValid())
1219   Возвращает ExternalMediaTexture.Get()
1222 Если (InternalMediaPlayer->IsReady())
1224   Возвращает MediaTexture.IsValid() ? MediaTexture.Get() : nullptr
1227 Возвращает nullptr
```

<a id="sym-851401"></a>

## FCameraCalibrationStepsController::GetMediaOverlayResolution

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1230 · function

```
FIntPoint FCameraCalibrationStepsController::GetMediaOverlayResolution() const
```

AST · строки 1230–1243

```
1232 Если (ExternalMediaTexture.IsValid())
1234   Возвращает FIntPoint(ExternalMediaTexture.Get()->GetSurfaceWidth(), ExternalMediaTexture.Get()->GetSurfaceHeight())
1237 Если (InternalMediaPlayer->IsReady())
1239   Возвращает MediaTexture.IsValid() ? FIntPoint(MediaTexture.Get()->GetSurfaceWidth(), MediaTexture.Get()->GetSurfaceHeight()) : FIntPoint::ZeroValue
1242 Возвращает FIntPoint::ZeroValue
```

<a id="sym-851402"></a>

## FCameraCalibrationStepsController::CalculateNormalizedMouseClickPosition

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1245 · function

```
bool FCameraCalibrationStepsController::CalculateNormalizedMouseClickPosition(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,FVector2f & OutPosition,ESimulcamViewportPortion ViewportPortion) const
```

AST · строки 1245–1302

```
1248 Если (FMath::IsNearlyZero(MyGeometry.Size.X) || FMath::IsNearlyZero(MyGeometry.Size.Y))
1250   Возвращает false
1260 Объявляет — const FVector2f LocalInPixels = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
1262 Объявляет — float XNormalized = LocalInPixels.X / MyGeometry.Size.X;
1263 Объявляет — float YNormalized = LocalInPixels.Y / MyGeometry.Size.Y;
1265 Если (ViewportPortion == ESimulcamViewportPortion::CameraFeed)
1267   Объявляет — FIntRect CropRegion;
1268   Объявляет — FIntPoint CropSize;
1269   Если (!CalculateCameraFeedCropRegion(CropRegion, CropSize))
1271     Возвращает false
1274   Объявляет — const FIntPoint MediaOverlayResolution = GetMediaOverlayResolution();
1277   Объявляет — const float MediaX = XNormalized * MediaOverlayResolution.X;
1278   Объявляет — const float MediaY = YNormalized * MediaOverlayResolution.Y;
1281   Если (MediaX < CropRegion.Min.X || MediaX > CropRegion.Max.X || MediaY < CropRegion.Min.Y || MediaY > CropRegion.Max.Y)
1284     Возвращает false
1288   Записывает в XNormalized значение (MediaX - CropRegion.Min.X) / CropSize.X
1289   Записывает в YNormalized значение (MediaY - CropRegion.Min.Y) / CropSize.Y
1292   Если (XNormalized < 0.0f || XNormalized > 1.0f || YNormalized < 0.0f || YNormalized > 1.0f)
1294     Возвращает false
1299 Записывает в OutPosition значение FVector2f(XNormalized, YNormalized)
1301 Возвращает true
```

<a id="sym-851403"></a>

## FCameraCalibrationStepsController::ReadMediaPixels

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1304 · function

```
bool FCameraCalibrationStepsController::ReadMediaPixels(TArray<FColor> & Pixels,FIntPoint & Size,FText & OutErrorMessage,ESimulcamViewportPortion ViewportPortion) const
```

AST · строки 1304–1412

```
1310 Объявляет — UMediaTexture* MediaOverlayTexture = GetMediaOverlayTexture();
1311 Если (!MediaOverlayTexture)
1313   Записывает в OutErrorMessage значение LOCTEXT("InvalidMediaTexture", "Invalid MediaTexture")
1314   Возвращает false
1317 Объявляет — const FIntPoint MediaTextureSize(MediaOverlayTexture->GetSurfaceWidth(), MediaOverlayTexture->GetSurfaceHeight());
1318 Если (CachedMediaRenderTarget->SizeX != MediaTextureSize.X || CachedMediaRenderTarget->SizeY != MediaTextureSize.Y)
1320   Вызывает CachedMediaRenderTarget->ResizeTarget(MediaTextureSize.X, MediaTextureSize.Y)
1321   Вызывает FlushRenderingCommands()
1324 Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(GetWorld(), CachedMediaRenderTarget.Get(), FLinearColor::Black)
1326 Объявляет — UCanvas* Canvas;
1327 Объявляет — FVector2D CanvasToRenderTargetSize;
1328 Объявляет — FDrawToRenderTargetContext RenderTargetContext;
1329 Вызывает UKismetRenderingLibrary::BeginDrawCanvasToRenderTarget(GetWorld(), CachedMediaRenderTarget.Get(), /*out*/ Canvas, /*out*/ CanvasToRenderTargetSize, /*out*/ RenderTargetContext)
1331 Вызывает Canvas->K2_DrawTexture(MediaOverlayTexture, FVector2D::ZeroVector, MediaTextureSize, FVector2D::ZeroVector)
1333 Вызывает UKismetRenderingLibrary::EndDrawCanvasToRenderTarget(GetWorld(), RenderTargetContext)
1335 Объявляет — FTextureRenderTargetResource* MediaRenderTarget = CachedMediaRenderTarget->GameThread_GetRenderTargetResource();
1336 Если (!MediaRenderTarget)
1338   Записывает в OutErrorMessage значение LOCTEXT("InvalidRenderTargetResource", "Media render target did not have a RenderTarget resource")
1339   Возвращает false
1343 Объявляет — TArray<FColor> MediaPixels;
1344 Объявляет — const bool bReadPixels = MediaRenderTarget->ReadPixels(MediaPixels);
1346 Если (!bReadPixels)
1348   Записывает в OutErrorMessage значение LOCTEXT("ReadPixelsFailed", "ReadPixels from render target failed")
1349   Возвращает false
1352 Объявляет — ULensFile* LensFilePtr = GetLensFile();
1353 Если (!LensFilePtr)
1355   Записывает в OutErrorMessage значение LOCTEXT("InvalidLensFile", "There was no LensFile found.")
1356   Возвращает false
1359 Если ((ViewportPortion == ESimulcamViewportPortion::CameraFeed) && LensFilePtr->CameraFeedInfo.IsValid())
1361   Записывает в Size значение LensFilePtr->CameraFeedInfo.GetDimensions()
1364   Если (Size.X <= 0 || Size.Y <= 0)
1366     Записывает в OutErrorMessage значение LOCTEXT("InvalidCameraFeedDimensions", "Camera feed dimensions are invalid (zero or negative).")
1367     Возвращает false
1370   Вызывает Pixels.SetNumUninitialized(Size.X * Size.Y)
1372   Объявляет — const FIntPoint MediaResolution = MediaRenderTarget->GetSizeXY();
1375   Если (MediaResolution.X <= 0 || MediaResolution.Y <= 0)
1377     Записывает в OutErrorMessage значение LOCTEXT("InvalidMediaResolution", "Media resolution is invalid (zero or negative).")
1378     Возвращает false
1382   Объявляет — FIntRect CropRegion;
1383   Объявляет — FIntPoint CropSize;
1384   Если (!CalculateCameraFeedCropRegion(CropRegion, CropSize))
1386     Записывает в OutErrorMessage значение LOCTEXT("InvalidCropCalculation", "Failed to calculate valid crop region.")
1387     Возвращает false
1391   Цикл — for (int32 YCoordinate = 0; YCoordinate < Size.Y; YCoordinate++)
1393     Цикл — for (int32 XCoordinate = 0; XCoordinate < Size.X; XCoordinate++)
1396       Объявляет — const int32 ScaledX = CropRegion.Min.X + (XCoordinate * CropSize.X) / Size.X;
1397       Объявляет — const int32 ScaledY = CropRegion.Min.Y + (YCoordinate * CropSize.Y) / Size.Y;
1399       Записывает в Pixels[YCoordinate * Size.X + XCoordinate] значение MediaPixels[ScaledY * MediaResolution.X + ScaledX]
1403 Иначе
1405   Записывает в Pixels значение MoveTemp(MediaPixels)
1406   Записывает в Size значение MediaRenderTarget->GetSizeXY()
1409 Вызывает check(Pixels.Num() == Size.X * Size.Y)
1411 Возвращает true
```

<a id="sym-851404"></a>

## FCameraCalibrationStepsController::OnActiveMediaProfileChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1414 · function

```
void FCameraCalibrationStepsController::OnActiveMediaProfileChanged(UMediaProfile * PreviousMediaProfile,UMediaProfile * NewMediaProfile)
```

AST · строки 1414–1429

```
1416 Если (MediaProfileSourceIndex != INDEX_NONE)
1418   Если (PreviousMediaProfile)
1420     Объявляет — UMediaProfilePlaybackManager::FCloseSourceArgs Args;
1421     Записывает в Args.Consumer значение this
1423     Вызывает PreviousMediaProfile->GetPlaybackManager()->CloseSourceFromIndex(MediaProfileSourceIndex, Args)
1425   Записывает в MediaProfileSourceIndex значение INDEX_NONE
1428 Вызывает ClearMedia()
```

<a id="sym-851405"></a>

## FCameraCalibrationStepsController::CalculateCameraFeedCropRegion

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.cpp, строка 1431 · function

```
bool FCameraCalibrationStepsController::CalculateCameraFeedCropRegion(FIntRect & OutCropRegion,FIntPoint & OutCropSize) const
```

AST · строки 1431–1474

```
1433 Объявляет — ULensFile* LensFilePtr = GetLensFile();
1434 Если (!LensFilePtr || !LensFilePtr->CameraFeedInfo.IsValid())
1436   Возвращает false
1439 Объявляет — const FIntPoint CameraFeedDimensions = LensFilePtr->CameraFeedInfo.GetDimensions();
1440 Объявляет — const FIntPoint MediaResolution = GetMediaOverlayResolution();
1443 Если (CameraFeedDimensions.X <= 0 || CameraFeedDimensions.Y <= 0 || MediaResolution.X <= 0 || MediaResolution.Y <= 0)
1446   Возвращает false
1450 Объявляет — const float MediaAspect = (float)MediaResolution.X / (float)MediaResolution.Y;
1451 Объявляет — const float DesiredAspect = (float)CameraFeedDimensions.X / (float)CameraFeedDimensions.Y;
1453 Если (MediaAspect > DesiredAspect)
1456   Записывает в OutCropSize.Y значение MediaResolution.Y
1457   Записывает в OutCropSize.X значение FMath::RoundToInt(MediaResolution.Y * DesiredAspect)
1458   Записывает в OutCropRegion.Min.X значение (MediaResolution.X - OutCropSize.X) / 2
1459   Записывает в OutCropRegion.Min.Y значение 0
1461 Иначе
1464   Записывает в OutCropSize.X значение MediaResolution.X
1465   Записывает в OutCropSize.Y значение FMath::RoundToInt(MediaResolution.X / DesiredAspect)
1466   Записывает в OutCropRegion.Min.X значение 0
1467   Записывает в OutCropRegion.Min.Y значение (MediaResolution.Y - OutCropSize.Y) / 2
1470 Записывает в OutCropRegion.Max значение OutCropRegion.Min + OutCropSize
1473 Возвращает (OutCropSize.X > 0 && OutCropSize.Y > 0)
```

<a id="sym-851406"></a>

## FCameraCalibrationStepsController::FCameraCalibrationStepsController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 53 · prototype

```
FCameraCalibrationStepsController::FCameraCalibrationStepsController(TWeakPtr<FCameraCalibrationToolkit> InCameraCalibrationToolkit,ULensFile * InLensFile)
```

[Разбор связанной реализации](symbols-0852.md#sym-851335)

<a id="sym-851407"></a>

## FCameraCalibrationStepsController::~FCameraCalibrationStepsController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 54 · prototype

```
FCameraCalibrationStepsController::~FCameraCalibrationStepsController()
```

[Разбор связанной реализации](symbols-0852.md#sym-851336)

<a id="sym-851408"></a>

## FCameraCalibrationStepsController::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 57 · prototype

```
void FCameraCalibrationStepsController::Initialize()
```

[Разбор связанной реализации](symbols-0852.md#sym-851399)

Комментарий исходника

```
Initialize resources.
```

<a id="sym-851409"></a>

## FCameraCalibrationStepsController::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 60 · prototype

```
TSharedPtr<SWidget> FCameraCalibrationStepsController::BuildUI()
```

[Разбор связанной реализации](symbols-0852.md#sym-851338)

Комментарий исходника

```
Returns the UI that this object controls
```

<a id="sym-851410"></a>

## FCameraCalibrationStepsController::InitializeMediaPlayer

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 63 · prototype

```
void FCameraCalibrationStepsController::InitializeMediaPlayer()
```

[Разбор связанной реализации](symbols-0852.md#sym-851347)

Комментарий исходника

```
Creates the media player and media texture used to play the media source
```

<a id="sym-851411"></a>

## FCameraCalibrationStepsController::GetMediaOverlayTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 66 · prototype

```
UMediaTexture * FCameraCalibrationStepsController::GetMediaOverlayTexture() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851400)

Комментарий исходника

```
Gets the texture used to display the media overlay
```

<a id="sym-851412"></a>

## FCameraCalibrationStepsController::GetMediaOverlayResolution

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 69 · prototype

```
FIntPoint FCameraCalibrationStepsController::GetMediaOverlayResolution() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851401)

Комментарий исходника

```
Gets the resolution of the media overlay
```

<a id="sym-851413"></a>

## FCameraCalibrationStepsController::GetCameraFeedSize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 72 · prototype

```
FIntPoint FCameraCalibrationStepsController::GetCameraFeedSize() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851346)

Комментарий исходника

```
Returns the size of the camera feed (which may be smaller than the media overlay or the CG render)
```

<a id="sym-851414"></a>

## FCameraCalibrationStepsController::GetCameraFeedAspectRatio

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 75 · prototype

```
float FCameraCalibrationStepsController::GetCameraFeedAspectRatio() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851356)

Комментарий исходника

```
Returns the aspect ratio of the camera feed
```

<a id="sym-851415"></a>

## FCameraCalibrationStepsController::GetWiperWeight

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 78 · prototype

```
float FCameraCalibrationStepsController::GetWiperWeight() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851352)

Комментарий исходника

```
Returns the CG weight that is composited on top of the media
```

<a id="sym-851416"></a>

## FCameraCalibrationStepsController::SetWiperWeight

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 81 · prototype

```
void FCameraCalibrationStepsController::SetWiperWeight(float InWeight)
```

[Разбор связанной реализации](symbols-0852.md#sym-851353)

Комментарий исходника

```
Sets the weight/alpha for that CG that is composited on top of the media. 0 means invisible.
```

<a id="sym-851417"></a>

## FCameraCalibrationStepsController::SetCamera

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 84 · prototype

```
void FCameraCalibrationStepsController::SetCamera(ACameraActor * InCamera)
```

[Разбор связанной реализации](symbols-0852.md#sym-851354)

Комментарий исходника

```
Sets the camera used for the CG
```

<a id="sym-851418"></a>

## FCameraCalibrationStepsController::GetCamera

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 87 · prototype

```
ACameraActor * FCameraCalibrationStepsController::GetCamera() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851355)

Комментарий исходника

```
Returns the camera used for the CG
```

<a id="sym-851419"></a>

## FCameraCalibrationStepsController::TogglePlay

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 90 · prototype

```
void FCameraCalibrationStepsController::TogglePlay()
```

[Разбор связанной реализации](symbols-0852.md#sym-851376)

Комментарий исходника

```
Toggles the play/stop state of the media player
```

<a id="sym-851420"></a>

## FCameraCalibrationStepsController::IsPaused

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 93 · prototype

```
bool FCameraCalibrationStepsController::IsPaused() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851379)

Комментарий исходника

```
Returns true if the media player is paused
```

<a id="sym-851421"></a>

## FCameraCalibrationStepsController::Play

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 96 · prototype

```
void FCameraCalibrationStepsController::Play()
```

[Разбор связанной реализации](symbols-0852.md#sym-851377)

Комментарий исходника

```
Set play on the media player
```

<a id="sym-851422"></a>

## FCameraCalibrationStepsController::Pause

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 99 · prototype

```
void FCameraCalibrationStepsController::Pause()
```

[Разбор связанной реализации](symbols-0852.md#sym-851378)

Комментарий исходника

```
Set pause on the media player
```

<a id="sym-851423"></a>

## FCameraCalibrationStepsController::GetLensFileEvaluationInputs

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 102 · prototype

```
FLensFileEvaluationInputs FCameraCalibrationStepsController::GetLensFileEvaluationInputs() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851380)

Комментарий исходника

```
Returns the latest data used when evaluating the lens
```

<a id="sym-851424"></a>

## FCameraCalibrationStepsController::GetLensFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 105 · prototype

```
ULensFile * FCameraCalibrationStepsController::GetLensFile() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851381)

Комментарий исходника

```
Returns the LensFile that this tool is using
```

<a id="sym-851425"></a>

## FCameraCalibrationStepsController::FindLensComponent

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 108 · prototype

```
ULensComponent * FCameraCalibrationStepsController::FindLensComponent() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851383)

Комментарий исходника

```
Returns the first LensComponent attached to the CG camera whose LensFile matches the open asset
```

<a id="sym-851426"></a>

## FCameraCalibrationStepsController::GetDistortionHandler

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 111 · prototype

```
const ULensDistortionModelHandlerBase * FCameraCalibrationStepsController::GetDistortionHandler() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851384)

Комментарий исходника

```
Returns the distortion handler used to distort the CG being displayed in the simulcam viewport
```

<a id="sym-851427"></a>

## FCameraCalibrationStepsController::SetMediaSource

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 114 · prototype

```
bool FCameraCalibrationStepsController::SetMediaSource(UMediaSource * InMediaSource)
```

[Разбор связанной реализации](symbols-0852.md#sym-851385)

Комментарий исходника

```
Sets the current media source being used in the calibration
```

<a id="sym-851428"></a>

## FCameraCalibrationStepsController::SetMediaTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 117 · prototype

```
bool FCameraCalibrationStepsController::SetMediaTexture(UMediaTexture * InMediaTexture)
```

[Разбор связанной реализации](symbols-0852.md#sym-851386)

Комментарий исходника

```
Sets the current media to a media texture being used in the calibration
```

<a id="sym-851429"></a>

## FCameraCalibrationStepsController::SetMediaProfileSource

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 120 · prototype

```
bool FCameraCalibrationStepsController::SetMediaProfileSource(UMediaSource * InMediaProfileSource)
```

[Разбор связанной реализации](symbols-0852.md#sym-851387)

Комментарий исходника

```
Sets the current media to a media source in the active media profile
```

<a id="sym-851430"></a>

## FCameraCalibrationStepsController::ClearMedia

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 123 · prototype

```
void FCameraCalibrationStepsController::ClearMedia()
```

[Разбор связанной реализации](symbols-0852.md#sym-851388)

Комментарий исходника

```
Clears out any media source or media texture currently being played
```

<a id="sym-851431"></a>

## FCameraCalibrationStepsController::GetMediaProfileSources

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 126 · prototype

```
void FCameraCalibrationStepsController::GetMediaProfileSources(TArray<TWeakObjectPtr<UMediaSource>> & OutSources) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851389)

Комментарий исходника

```
Gets a list of valid media sources from the current media profile
```

<a id="sym-851432"></a>

## FCameraCalibrationStepsController::GetMediaSourceAssets

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 129 · prototype

```
TArray<TSoftObjectPtr<UMediaSource>> FCameraCalibrationStepsController::GetMediaSourceAssets() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851390)

Комментарий исходника

```
Gets all media source assets in the content browser
```

<a id="sym-851433"></a>

## FCameraCalibrationStepsController::GetMediaTextureAssets

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 132 · prototype

```
TArray<TSoftObjectPtr<UMediaTexture>> FCameraCalibrationStepsController::GetMediaTextureAssets() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851391)

Комментарий исходника

```
Gets all media texture assets in the content browser
```

<a id="sym-851434"></a>

## FCameraCalibrationStepsController::GetMediaSourceUrl

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 135 · prototype

```
FString FCameraCalibrationStepsController::GetMediaSourceUrl() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851392)

Комментарий исходника

```
Gets the current media source url being played. Empty if None
```

<a id="sym-851435"></a>

## FCameraCalibrationStepsController::GetMediaSource

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 138 · prototype

```
UMediaSource * FCameraCalibrationStepsController::GetMediaSource() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851393)

Комментарий исходника

```
Gets the current media source being played, or nullptr if nothing is being played
```

<a id="sym-851436"></a>

## FCameraCalibrationStepsController::GetMediaProfileSource

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 141 · prototype

```
UMediaSource * FCameraCalibrationStepsController::GetMediaProfileSource() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851394)

Комментарий исходника

```
Gets the media source from the active media profile currently being played, or nullptr if no media profile source is being played
```

<a id="sym-851437"></a>

## FCameraCalibrationStepsController::GetMediaTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 144 · prototype

```
UMediaTexture * FCameraCalibrationStepsController::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851395)

Комментарий исходника

```
Gets the current media texture being displayed, or nullptr if the media texture is not being overridden
```

<a id="sym-851438"></a>

## FCameraCalibrationStepsController::GetMediaPlayer

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 150 · prototype

```
UMediaPlayer * FCameraCalibrationStepsController::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851396)

Комментарий исходника

```
Gets the active media player being used; if an external media texture is being used,
this returns the player that texture is linked to, otherwise, the internal media player is returned
```

<a id="sym-851439"></a>

## FCameraCalibrationStepsController::GetCalibrationSteps

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 153 · prototype

```
const TConstArrayView<TStrongObjectPtr<UCameraCalibrationStep>> FCameraCalibrationStepsController::GetCalibrationSteps() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851397)

Комментарий исходника

```
Returns the calibration steps
```

<a id="sym-851440"></a>

## FCameraCalibrationStepsController::SelectStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 156 · prototype

```
void FCameraCalibrationStepsController::SelectStep(const FName & Name)
```

[Разбор связанной реализации](symbols-0852.md#sym-851398)

Комментарий исходника

```
Returns the calibration steps
```

<a id="sym-851441"></a>

## FCameraCalibrationStepsController::CalculateNormalizedMouseClickPosition

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 159 · prototype

```
bool FCameraCalibrationStepsController::CalculateNormalizedMouseClickPosition(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,FVector2f & OutPosition,ESimulcamViewportPortion ViewportPortion=ESimulcamViewportPortion::FullViewport) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851402)

Комментарий исходника

```
Calculates the normalized (0~1) coordinates in the simulcam viewport of the given mouse click
```

<a id="sym-851442"></a>

## FCameraCalibrationStepsController::GetWorld

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 162 · prototype

```
UWorld * FCameraCalibrationStepsController::GetWorld() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851345)

Комментарий исходника

```
Finds the world being used by the tool for finding and spawning objects
```

<a id="sym-851443"></a>

## FCameraCalibrationStepsController::ReadMediaPixels

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 165 · prototype

```
bool FCameraCalibrationStepsController::ReadMediaPixels(TArray<FColor> & Pixels,FIntPoint & Size,FText & OutErrorMessage,ESimulcamViewportPortion ViewportPortion=ESimulcamViewportPortion::FullViewport) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851403)

Комментарий исходника

```
Reads the pixels from the open media source
```

<a id="sym-851444"></a>

## FCameraCalibrationStepsController::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 168 · prototype

```
bool FCameraCalibrationStepsController::IsOverlayEnabled(EOverlayPassType OverlayPass=EOverlayPassType::ToolOverlay) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851349)

Комментарий исходника

```
Returns true if the overlay transform pass is currently enabled
```

<a id="sym-851445"></a>

## FCameraCalibrationStepsController::SetOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 171 · prototype

```
void FCameraCalibrationStepsController::SetOverlayEnabled(const bool bEnabled=true,EOverlayPassType OverlayPass=EOverlayPassType::ToolOverlay)
```

[Разбор связанной реализации](symbols-0852.md#sym-851350)

Комментарий исходника

```
Sets the enabled state of the overlay transform pass
```

<a id="sym-851446"></a>

## FCameraCalibrationStepsController::GetOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 174 · prototype

```
UMaterialInterface * FCameraCalibrationStepsController::GetOverlayMaterial(EOverlayPassType OverlayPass) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851348)

Комментарий исходника

```
Returns the overlay material used by the input overlay pass type
```

<a id="sym-851447"></a>

## FCameraCalibrationStepsController::SetOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 177 · prototype

```
void FCameraCalibrationStepsController::SetOverlayMaterial(UMaterialInterface * OverlayMaterial,bool bShowOverlay=true,EOverlayPassType OverlayPass=EOverlayPassType::ToolOverlay)
```

[Разбор связанной реализации](symbols-0852.md#sym-851351)

Комментарий исходника

```
Sets the overlay material to be used by the overlay transform pass
```

<a id="sym-851448"></a>

## FCameraCalibrationStepsController::SetCameraFeedDimensionsFromMousePosition

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 180 · prototype

```
void FCameraCalibrationStepsController::SetCameraFeedDimensionsFromMousePosition(FVector2D MousePosition)
```

[Разбор связанной реализации](symbols-0852.md#sym-851340)

Комментарий исходника

```
Use the input mouse position (representing any corner of the camera feed) and the dimensions of the media source to calculate the new size of the camera feed
```

<a id="sym-851449"></a>

## FCameraCalibrationStepsController::SetCameraFeedDimensions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 183 · prototype

```
void FCameraCalibrationStepsController::SetCameraFeedDimensions(FIntPoint Dimensions,bool bMarkAsOverridden)
```

[Разбор связанной реализации](symbols-0852.md#sym-851341)

Комментарий исходника

```
Set the camera feed dimensions info of the LensFile being edited
```

<a id="sym-851450"></a>

## FCameraCalibrationStepsController::ResetCameraFeedDimensions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 186 · prototype

```
void FCameraCalibrationStepsController::ResetCameraFeedDimensions()
```

[Разбор связанной реализации](symbols-0852.md#sym-851342)

Комментарий исходника

```
Resets the camera feed dimensions by fitting it within the currently playing media source
```

<a id="sym-851451"></a>

## FCameraCalibrationStepsController::OnSimulcamViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 191 · prototype

```
void FCameraCalibrationStepsController::OnSimulcamViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851357)

Комментарий исходника

```
Called by the UI when the Simulcam Viewport is clicked
```

<a id="sym-851452"></a>

## FCameraCalibrationStepsController::OnSimulcamViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 194 · prototype

```
bool FCameraCalibrationStepsController::OnSimulcamViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851358)

Комментарий исходника

```
Called by the UI when the Simulcam Viewport receives keyboard input
```

<a id="sym-851453"></a>

## FCameraCalibrationStepsController::OnSimulcamViewportMarqueeSelect

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 197 · prototype

```
void FCameraCalibrationStepsController::OnSimulcamViewportMarqueeSelect(FVector2D StartPosition,FVector2D EndPosition)
```

[Разбор связанной реализации](symbols-0852.md#sym-851359)

Комментарий исходника

```
Called by the UI when the Simulcam Viewport receives a marquee select event
```

<a id="sym-851454"></a>

## FCameraCalibrationStepsController::OnRewindButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 200 · prototype

```
FReply FCameraCalibrationStepsController::OnRewindButtonClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851360)

Комментарий исходника

```
Called by the UI when the rewind button is clicked
```

<a id="sym-851455"></a>

## FCameraCalibrationStepsController::OnReverseButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 203 · prototype

```
FReply FCameraCalibrationStepsController::OnReverseButtonClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851361)

Комментарий исходника

```
Called by the UI when the reverse button is clicked
```

<a id="sym-851456"></a>

## FCameraCalibrationStepsController::OnStepBackButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 206 · prototype

```
FReply FCameraCalibrationStepsController::OnStepBackButtonClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851362)

Комментарий исходника

```
Called by the UI when the step back button is clicked
```

<a id="sym-851457"></a>

## FCameraCalibrationStepsController::OnPlayButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 209 · prototype

```
FReply FCameraCalibrationStepsController::OnPlayButtonClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851363)

Комментарий исходника

```
Called by the UI when the play button is clicked
```

<a id="sym-851458"></a>

## FCameraCalibrationStepsController::OnPauseButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 212 · prototype

```
FReply FCameraCalibrationStepsController::OnPauseButtonClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851364)

Комментарий исходника

```
Called by the UI when the pause button is clicked
```

<a id="sym-851459"></a>

## FCameraCalibrationStepsController::OnStepForwardButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 215 · prototype

```
FReply FCameraCalibrationStepsController::OnStepForwardButtonClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851365)

Комментарий исходника

```
Called by the UI when the step forward button is clicked
```

<a id="sym-851460"></a>

## FCameraCalibrationStepsController::OnForwardButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 218 · prototype

```
FReply FCameraCalibrationStepsController::OnForwardButtonClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851366)

Комментарий исходника

```
Called by the UI when the forward button is clicked
```

<a id="sym-851461"></a>

## FCameraCalibrationStepsController::DoesMediaSupportSeeking

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 221 · prototype

```
bool FCameraCalibrationStepsController::DoesMediaSupportSeeking() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851367)

Комментарий исходника

```
Returns true if the media player supports seeking
```

<a id="sym-851462"></a>

## FCameraCalibrationStepsController::DoesMediaSupportNextReverseRate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 224 · prototype

```
bool FCameraCalibrationStepsController::DoesMediaSupportNextReverseRate() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851368)

Комментарий исходника

```
Returns true if the media player supports a reverse rate that is faster than its current rate
```

<a id="sym-851463"></a>

## FCameraCalibrationStepsController::DoesMediaSupportNextForwardRate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 227 · prototype

```
bool FCameraCalibrationStepsController::DoesMediaSupportNextForwardRate() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851369)

Комментарий исходника

```
Returns true if the media player supports a forward rate that is faster than its current rate
```

<a id="sym-851464"></a>

## FCameraCalibrationStepsController::GetFasterReverseRate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 230 · prototype

```
float FCameraCalibrationStepsController::GetFasterReverseRate() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851370)

Комментарий исходника

```
Computes the reverse playback rate
```

<a id="sym-851465"></a>

## FCameraCalibrationStepsController::GetFasterForwardRate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 233 · prototype

```
float FCameraCalibrationStepsController::GetFasterForwardRate() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851371)

Комментарий исходника

```
Computes the fast forward playback rate
```

<a id="sym-851466"></a>

## FCameraCalibrationStepsController::ToggleShowMediaPlaybackControls

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 236 · prototype

```
void FCameraCalibrationStepsController::ToggleShowMediaPlaybackControls()
```

[Разбор связанной реализации](symbols-0852.md#sym-851372)

Комментарий исходника

```
Toggle the setting that controls whether the media playback buttons will be visible in the UI
```

<a id="sym-851467"></a>

## FCameraCalibrationStepsController::AreMediaPlaybackControlsVisible

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 239 · prototype

```
bool FCameraCalibrationStepsController::AreMediaPlaybackControlsVisible() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851373)

Комментарий исходника

```
Returns true if the media playback buttons are visible in the UI
```

<a id="sym-851468"></a>

## FCameraCalibrationStepsController::FindLensComponentOnCamera

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 244 · prototype

```
ULensComponent * FCameraCalibrationStepsController::FindLensComponentOnCamera(ACameraActor * CineCamera) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851382)

Комментарий исходника

```
Returns the first lens component with a matching LensFile found on the input camera, or nullptr if none exists
```

<a id="sym-851469"></a>

## FCameraCalibrationStepsController::Cleanup

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 247 · prototype

```
void FCameraCalibrationStepsController::Cleanup()
```

[Разбор связанной реализации](symbols-0852.md#sym-851344)

Комментарий исходника

```
Releases resources used by the tool
```

<a id="sym-851470"></a>

## FCameraCalibrationStepsController::FindFirstCameraWithCurrentLens

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 250 · prototype

```
ACameraActor * FCameraCalibrationStepsController::FindFirstCameraWithCurrentLens() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851374)

Комментарий исходника

```
Convenience function that returns the first camera it finds that is using the lens associated with this object.
```

<a id="sym-851471"></a>

## FCameraCalibrationStepsController::FindDefaultCamera

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 253 · prototype

```
ACameraActor * FCameraCalibrationStepsController::FindDefaultCamera() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851375)

Комментарий исходника

```
When no camera can be found using the current lens file, this function finds a default camera in the level to use
```

<a id="sym-851472"></a>

## FCameraCalibrationStepsController::OnTick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 256 · prototype

```
bool FCameraCalibrationStepsController::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0852.md#sym-851339)

Комментарий исходника

```
Called by the core ticker
```

<a id="sym-851473"></a>

## FCameraCalibrationStepsController::CreateSteps

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 259 · prototype

```
void FCameraCalibrationStepsController::CreateSteps()
```

[Разбор связанной реализации](symbols-0852.md#sym-851337)

Комментарий исходника

```
Finds and creates the available calibration steps
```

<a id="sym-851474"></a>

## FCameraCalibrationStepsController::MinimizeAspectRatioError

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 262 · prototype

```
void FCameraCalibrationStepsController::MinimizeAspectRatioError(FIntPoint & CameraFeedDimensions,float CameraAspectRatio)
```

[Разбор связанной реализации](symbols-0852.md#sym-851343)

Комментарий исходника

```
Iteratively attempt to resize the camera feed until its aspect ratio matches the input camera aspect ratio
```

<a id="sym-851475"></a>

## FCameraCalibrationStepsController::OnActiveMediaProfileChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 265 · prototype

```
void FCameraCalibrationStepsController::OnActiveMediaProfileChanged(UMediaProfile * PreviousMediaProfile,UMediaProfile * NewMediaProfile)
```

[Разбор связанной реализации](symbols-0852.md#sym-851404)

Комментарий исходника

```
Raised when the active media profile is changed
```

<a id="sym-851476"></a>

## FCameraCalibrationStepsController::CalculateCameraFeedCropRegion

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationStepsController.h, строка 268 · prototype

```
bool FCameraCalibrationStepsController::CalculateCameraFeedCropRegion(FIntRect & OutCropRegion,FIntPoint & OutCropSize) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851405)

Комментарий исходника

```
Calculate the crop region for center-fit sampling of camera feed from media texture
```

<a id="sym-851477"></a>

## FCameraCalibrationTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 18 · function

```
FCameraCalibrationTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen(const TRange<double> & InViewInput,const FVector2D & InWidgetSize)
```

AST · строки 18–24

```
20 Объявляет — const float ViewInputRange = InViewInput.Size<double>();
22 Записывает в ViewStart значение InViewInput.GetLowerBoundValue()
23 Записывает в PixelsPerInput значение ViewInputRange > 0 ? ( InWidgetSize.X / ViewInputRange ) : 0
```

<a id="sym-851478"></a>

## FCameraCalibrationTimeSliderController::FScrubRangeToScreen::LocalXToInput

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 27 · function

```
double FCameraCalibrationTimeSliderController::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 27–30

```
29 Возвращает PixelsPerInput > 0 ? (ScreenX/PixelsPerInput) + ViewStart : ViewStart
```

<a id="sym-851479"></a>

## FCameraCalibrationTimeSliderController::FScrubRangeToScreen::InputToLocalX

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 33 · function

```
float FCameraCalibrationTimeSliderController::FScrubRangeToScreen::InputToLocalX(double Input) const
```

AST · строки 33–36

```
35 Возвращает (Input - ViewStart) * PixelsPerInput
```

<a id="sym-851480"></a>

## FCameraCalibrationTimeSliderController::FCameraCalibrationTimeSliderController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 39 · function

```
FCameraCalibrationTimeSliderController::FCameraCalibrationTimeSliderController(const TSharedRef<FCameraCalibrationStepsController> & InCalibrationStepsController,ULensFile * InLensFile)
```

AST · строки 39–50

```
40 Инициализирует — : CalibrationStepsControllerWeakPtr(InCalibrationStepsController) , LensFileWeakPtr(InLensFile)
43 Записывает в ScrubHandleUpBrush значение FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.VanillaScrubHandleUp" ) )
44 Записывает в ScrubHandleDownBrush значение FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.VanillaScrubHandleDown" ) )
46 Записывает в TimeSliderArgs.DisplayRate значение FFrameRate(30, 1)
47 Записывает в TimeSliderArgs.TickResolution значение FFrameRate(30000, 1)
48 Записывает в TimeSliderArgs.ViewRange значение FAnimatedRange(0.0, 1.0)
49 Записывает в TimeSliderArgs.ScrubPosition значение FFrameTime()
```

<a id="sym-851481"></a>

## FCameraCalibrationTimeSliderController::OnPaintTimeSlider

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 52 · function

```
int32 FCameraCalibrationTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 52–136

```
54 Если (!IsVisible())
56   Возвращает LayerId
59 Объявляет — const bool bEnabled = bParentEnabled;
60 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
62 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
63 Объявляет — const float LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
64 Объявляет — const float LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
65 Объявляет — const float LocalSequenceLength = LocalViewRangeMax-LocalViewRangeMin;
67 Если ( LocalSequenceLength > 0)
69   Объявляет — FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.Size );
72   Объявляет — FPaintPlaybackRangeArgs PlaybackRangeArgs( bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_L") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_L"), bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_R") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_R"), 6.f );
79   Объявляет — const float HandleStart = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal()) - 7.0f;
80   Объявляет — const float HandleEnd = HandleStart + 13.0f;
82   Объявляет — const int32 ArrowLayer = LayerId + 2;
83   Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry( FVector2D( HandleEnd - HandleStart, AllottedGeometry.Size.Y ), FSlateLayoutTransform(FVector2D( HandleStart, 0 )) );
84   Объявляет — FLinearColor ScrubColor = InWidgetStyle.GetColorAndOpacityTint();
86   Записывает в ScrubColor.A значение ScrubColor.A * 0.75f
87   Обновляет ScrubColor.B операцией *= с 0.1f
88   Обновляет ScrubColor.G операцией *= с 0.2f
91   Объявляет — const FSlateBrush* Brush = (bMirrorLabels ? ScrubHandleUpBrush : ScrubHandleDownBrush);
92   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ArrowLayer, MyGeometry, Brush, DrawEffects, ScrubColor )
103   Объявляет — FLinearColor TextColor = FLinearColor::White;
104   Если (TimeSliderArgs.ScrubPositionParent.Get() != MovieSceneSequenceID::Invalid)
106     Записывает в TextColor значение FLinearColor::Yellow
109   Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
111   Объявляет — const FString FormattedCategoryString = ScrubInput.GetFormattedCategoryString();
112   Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
113   Объявляет — FVector2D TextSize = FontMeasureService->Measure(FormattedCategoryString, SmallLayoutFont);
116   Объявляет — constexpr float TextOffsetPx = 2.f;
117   Объявляет — bool bDrawLeft = (AllottedGeometry.Size.X - HandleEnd) < (TextSize.X + 14.f) - TextOffsetPx;
118   Объявляет — float TextPosition = bDrawLeft ? HandleStart - TextSize.X - TextOffsetPx : HandleEnd + TextOffsetPx;
119   Объявляет — FVector2D TextOffset( TextPosition, bMirrorLabels ? AllottedGeometry.Size.Y - TextSize.Y : 0.f );
121   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry( TextSize, FSlateLayoutTransform(TextOffset) ), FormattedCategoryString, SmallLayoutFont, DrawEffects, TextColor )
132   Возвращает ArrowLayer
135 Возвращает LayerId
```

<a id="sym-851482"></a>

## FCameraCalibrationTimeSliderController::OnPaintViewArea

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 138 · function

```
int32 FCameraCalibrationTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

AST · строки 138–173

```
140 Если (!IsVisible())
142   Возвращает LayerId
145 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
146 Если ( Args.bDisplayScrubPosition )
148   Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
149   Объявляет — const FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.Size );
152   Объявляет — const float LinePos = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal());
154   Объявляет — TArray<FVector2D> LinePoints;
156   Вызывает LinePoints.AddUninitialized(2)
157   Записывает в LinePoints[0] значение FVector2D( 0.0f, 0.0f )
158   Записывает в LinePoints[1] значение FVector2D( 0.0f, FMath::FloorToFloat( AllottedGeometry.Size.Y ) )
161   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry( FVector2D(1.0f,1.0f), FSlateLayoutTransform(FVector2D(LinePos, 0.0f )) ), LinePoints, DrawEffects, FLinearColor(1.f, 1.f, 1.f, .5f), false )
172 Возвращает LayerId
```

<a id="sym-851483"></a>

## FCameraCalibrationTimeSliderController::SetViewRange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 175 · function

```
void FCameraCalibrationTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

AST · строки 175–196

```
178 Объявляет — const double MinVisibleTimeRange = FFrameNumber(1) / GetTickResolution();
179 Объявляет — const TRange<double> ExistingViewRange = TimeSliderArgs.ViewRange.Get();
181 Если (NewRangeMax == ExistingViewRange.GetUpperBoundValue())
183   Если (NewRangeMin > (NewRangeMax - MinVisibleTimeRange) )
185     Записывает в NewRangeMin значение NewRangeMax - MinVisibleTimeRange
188 Иначе
188   Если (NewRangeMax < (NewRangeMin + MinVisibleTimeRange) )
190     Записывает в NewRangeMax значение NewRangeMin + MinVisibleTimeRange
194 Объявляет — const TRange<double> NewRange = TRange<double>(NewRangeMin, NewRangeMax);
195 Вызывает TimeSliderArgs.ViewRange.Set( NewRange )
```

<a id="sym-851484"></a>

## FCameraCalibrationTimeSliderController::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 198 · function

```
void FCameraCalibrationTimeSliderController::Tick(float DeltaTime)
```

AST · строки 198–252

```
200 Вызывает ScrubInput.Reset()
202 Если (!SelectedCategory.IsSet())
204   Завершает вызов без значения
207 Если (!ensure(LensFileWeakPtr.IsValid()))
209   Завершает вызов без значения
212 Объявляет — const TSharedPtr<FCameraCalibrationStepsController> CalibrationStepsController = CalibrationStepsControllerWeakPtr.Pin();
213 Если (!CalibrationStepsController.IsValid())
215   Завершает вызов без значения
218 Объявляет — const ELensDataCategory SelectedCategoryValue = SelectedCategory.GetValue();
219 Объявляет — const FLensFileEvaluationInputs EvalInputs = CalibrationStepsController->GetLensFileEvaluationInputs();
220 Если (!EvalInputs.bIsValid)
222   Завершает вызов без значения
225 Если (SelectedCategoryValue == ELensDataCategory::Focus)
227   Объявляет — const float RawFocus = EvalInputs.Focus;
228   Вызывает CommitPositionChange(RawFocus, TEXT("Focus"))
230 Иначе
230   Если (SelectedCategoryValue == ELensDataCategory::Zoom || SelectedCategoryValue == ELensDataCategory::Distortion || SelectedCategoryValue == ELensDataCategory::STMap || SelectedCategoryValue == ELensDataCategory::ImageCenter || SelectedCategoryValue == ELensDataCategory::NodalOffset)
236     Если (SelectedFocus.IsSet())
239       Объявляет — const float RawFocus = EvalInputs.Focus;
240       Объявляет — const float RawZoom = EvalInputs.Zoom;
241       Если (LensFileWeakPtr->GetDataTable(SelectedCategoryValue)->IsFocusBetweenNeighbor(SelectedFocus.GetValue(), RawFocus))
243         Вызывает CommitPositionChange(RawZoom, TEXT("Zoom"))
247   Иначе
247     Если (SelectedCategory == ELensDataCategory::Iris)
249       Объявляет — const float RawIris = EvalInputs.Iris;
250       Вызывает CommitPositionChange(RawIris, TEXT("Iris"))
```

<a id="sym-851485"></a>

## FCameraCalibrationTimeSliderController::GetStatId

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 254 · function

```
TStatId FCameraCalibrationTimeSliderController::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCameraCalibrationTimeSliderController, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCameraCalibrationTimeSliderController, STATGROUP_Tickables)
```

<a id="sym-851486"></a>

## FCameraCalibrationTimeSliderController::CommitPositionChange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 259 · function

```
void FCameraCalibrationTimeSliderController::CommitPositionChange(const float InValue,const FString & InCategoryString)
```

AST · строки 259–263

```
261 Записывает в ScrubInput значение { InValue, InCategoryString }
262 Вызывает TimeSliderArgs.ScrubPosition.Set( InValue * GetTickResolution() )
```

<a id="sym-851487"></a>

## FCameraCalibrationTimeSliderController::UpdateSelection

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 265 · function

```
void FCameraCalibrationTimeSliderController::UpdateSelection(const ELensDataCategory InCategory,const TOptional<float> InFloatPoint)
```

AST · строки 265–269

```
267 Записывает в SelectedCategory значение InCategory
268 Записывает в SelectedFocus значение InFloatPoint
```

<a id="sym-851488"></a>

## FCameraCalibrationTimeSliderController::ResetSelection

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 271 · function

```
void FCameraCalibrationTimeSliderController::ResetSelection()
```

AST · строки 271–275

```
273 Записывает в SelectedCategory значение TOptional<ELensDataCategory>()
274 Записывает в SelectedFocus значение TOptional<float>()
```

<a id="sym-851489"></a>

## FCameraCalibrationTimeSliderController::IsVisible

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.cpp, строка 277 · function

```
bool FCameraCalibrationTimeSliderController::IsVisible() const
```

AST · строки 277–282

```
279 Объявляет — const UCameraCalibrationEditorSettings* EditorSettings = GetDefault<UCameraCalibrationEditorSettings>();
281 Возвращает EditorSettings->bEnableTimeSlider && ScrubInput.IsValid()
```

<a id="sym-851490"></a>

## FCameraCalibrationTimeSliderController::FCameraCalibrationTimeSliderController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 25 · prototype

```
FCameraCalibrationTimeSliderController::FCameraCalibrationTimeSliderController(const TSharedRef<FCameraCalibrationStepsController> & InCalibrationStepsController,ULensFile * InLensFile)
```

[Разбор связанной реализации](symbols-0852.md#sym-851480)

<a id="sym-851491"></a>

## FCameraCalibrationTimeSliderController::OnPaintTimeSlider

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 28 · prototype

```
int32 FCameraCalibrationTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851481)

Комментарий исходника

```
~ Begin ITimeSliderController Interface
```

<a id="sym-851492"></a>

## FCameraCalibrationTimeSliderController::OnPaintViewArea

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 29 · prototype

```
int32 FCameraCalibrationTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851482)

<a id="sym-851493"></a>

## FCameraCalibrationTimeSliderController::SetViewRange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 30 · prototype

```
void FCameraCalibrationTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-0852.md#sym-851483)

<a id="sym-851494"></a>

## FCameraCalibrationTimeSliderController::OnCursorQuery

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 32 · function

```
FCursorReply FCameraCalibrationTimeSliderController::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FCursorReply::Unhandled()
```

<a id="sym-851495"></a>

## FCameraCalibrationTimeSliderController::GetDisplayRate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 33 · function

```
FFrameRate FCameraCalibrationTimeSliderController::GetDisplayRate() const
```

Возвращает результат TimeSliderArgs.DisplayRate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TimeSliderArgs.DisplayRate.Get()
```

<a id="sym-851496"></a>

## FCameraCalibrationTimeSliderController::GetTickResolution

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 34 · function

```
FFrameRate FCameraCalibrationTimeSliderController::GetTickResolution() const
```

Возвращает результат TimeSliderArgs.TickResolution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TimeSliderArgs.TickResolution.Get()
```

<a id="sym-851497"></a>

## FCameraCalibrationTimeSliderController::GetScrubPosition

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 35 · function

```
FFrameTime FCameraCalibrationTimeSliderController::GetScrubPosition() const
```

Возвращает результат TimeSliderArgs.ScrubPosition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает TimeSliderArgs.ScrubPosition.Get()
```

<a id="sym-851498"></a>

## FCameraCalibrationTimeSliderController::GetViewRange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 36 · function

```
FAnimatedRange FCameraCalibrationTimeSliderController::GetViewRange() const
```

Возвращает результат TimeSliderArgs.ViewRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает TimeSliderArgs.ViewRange.Get()
```

<a id="sym-851499"></a>

## FCameraCalibrationTimeSliderController::OnMouseButtonDown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 40 · function

```
FReply FCameraCalibrationTimeSliderController::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает FReply::Unhandled()
```

<a id="sym-851500"></a>

## FCameraCalibrationTimeSliderController::OnMouseButtonUp

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 41 · function

```
FReply FCameraCalibrationTimeSliderController::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FReply::Unhandled()
```

<a id="sym-851501"></a>

## FCameraCalibrationTimeSliderController::OnMouseMove

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 42 · function

```
FReply FCameraCalibrationTimeSliderController::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FReply::Unhandled()
```

<a id="sym-851502"></a>

## FCameraCalibrationTimeSliderController::OnMouseWheel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 43 · function

```
FReply FCameraCalibrationTimeSliderController::OnMouseWheel(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FReply::Unhandled()
```

<a id="sym-851503"></a>

## FCameraCalibrationTimeSliderController::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 47 · prototype

```
void FCameraCalibrationTimeSliderController::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0852.md#sym-851484)

Комментарий исходника

```
~ Begin FTickableEditorObject interface
```

<a id="sym-851504"></a>

## FCameraCalibrationTimeSliderController::IsTickable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 48 · function

```
bool FCameraCalibrationTimeSliderController::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-851505"></a>

## FCameraCalibrationTimeSliderController::GetStatId

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 49 · prototype

```
TStatId FCameraCalibrationTimeSliderController::GetStatId() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851485)

<a id="sym-851506"></a>

## FCameraCalibrationTimeSliderController::UpdateSelection

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 57 · prototype

```
void FCameraCalibrationTimeSliderController::UpdateSelection(const ELensDataCategory InCategory,const TOptional<float> InFloatPoint)
```

[Разбор связанной реализации](symbols-0852.md#sym-851487)

Комментарий исходника

```
Handler for category changed
@param InCategory new category
@param InFloatPoint new point value
```

<a id="sym-851507"></a>

## FCameraCalibrationTimeSliderController::ResetSelection

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 60 · prototype

```
void FCameraCalibrationTimeSliderController::ResetSelection()
```

[Разбор связанной реализации](symbols-0852.md#sym-851488)

Комментарий исходника

```
Resets the selection and prevent the displaying
```

<a id="sym-851508"></a>

## FCameraCalibrationTimeSliderController::IsVisible

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 64 · prototype

```
bool FCameraCalibrationTimeSliderController::IsVisible() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851489)

Комментарий исходника

```
Whether time slider should be visible
```

<a id="sym-851509"></a>

## FCameraCalibrationTimeSliderController::FScrubInput::FScrubInput

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 75 · function

```
FCameraCalibrationTimeSliderController::FScrubInput::FScrubInput()
```

AST · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-851510"></a>

## FCameraCalibrationTimeSliderController::FScrubInput::FScrubInput

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 78 · function

```
FCameraCalibrationTimeSliderController::FScrubInput::FScrubInput(const float InValue,const FString & InCategoryString)
```

AST · строки 78–83

```
79 Инициализирует — : Value(InValue) , CategoryString(InCategoryString)
82 Записывает в FormattedCategoryString значение FString::Printf(TEXT("%s: %s"), *CategoryString, *FString::SanitizeFloat(InValue))
```

<a id="sym-851511"></a>

## FCameraCalibrationTimeSliderController::FScrubInput::IsValid

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 86 · function

```
bool FCameraCalibrationTimeSliderController::FScrubInput::IsValid() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает Value.IsSet()
```

<a id="sym-851512"></a>

## FCameraCalibrationTimeSliderController::FScrubInput::GetFormattedCategoryString

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 89 · function

```
const FString & FCameraCalibrationTimeSliderController::FScrubInput::GetFormattedCategoryString() const
```

Границы Ctags · строки 89–89

```
89 Возвращает FormattedCategoryString
```

<a id="sym-851513"></a>

## FCameraCalibrationTimeSliderController::FScrubInput::Reset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 92 · function

```
void FCameraCalibrationTimeSliderController::FScrubInput::Reset()
```

AST · строки 92–95

```
94 Записывает в *this значение FScrubInput()
```

<a id="sym-851514"></a>

## FCameraCalibrationTimeSliderController::FScrubInput::GetValue

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 98 · function

```
TOptional<float> FCameraCalibrationTimeSliderController::FScrubInput::GetValue() const
```

AST · строки 98–101

```
100 Возвращает Value
```

<a id="sym-851515"></a>

## FCameraCalibrationTimeSliderController::CommitPositionChange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationTimeSliderController.h, строка 121 · prototype

```
void FCameraCalibrationTimeSliderController::CommitPositionChange(const float InValue,const FString & InCategoryString)
```

[Разбор связанной реализации](symbols-0852.md#sym-851486)

Комментарий исходника

```
Time scrub line position handler

@param InValue Input scrub value
@param InCategoryString Scrub category name
```

<a id="sym-851516"></a>

## FCameraCalibrationToolkit::CreateEditor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 32 · function

```
TSharedRef<FCameraCalibrationToolkit> FCameraCalibrationToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,ULensFile * InLensFile)
```

AST · строки 32–45

```
34 Объявляет — TSharedRef<FCameraCalibrationToolkit> NewEditor = MakeShared<FCameraCalibrationToolkit>();
35 Вызывает NewEditor->InitCameraCalibrationTool(Mode, InitToolkitHost, InLensFile)
37 Если (FEngineAnalytics::IsAvailable())
39   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
40   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("LensModel"), InLensFile->LensInfo.LensModel ? InLensFile->LensInfo.LensModel->GetName() : TEXT("None")))
41   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Usage.LensFile.EditorOpened"), EventAttributes)
44 Возвращает NewEditor
```

<a id="sym-851517"></a>

## FCameraCalibrationToolkit::InitCameraCalibrationTool

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 47 · function

```
void FCameraCalibrationToolkit::InitCameraCalibrationTool(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,ULensFile * InLensFile)
```

AST · строки 47–107

```
49 Записывает в LensFile значение InLensFile
51 Записывает в CalibrationStepsController значение MakeShared<FCameraCalibrationStepsController>(SharedThis(this), InLensFile)
52 Вызывает check(CalibrationStepsController.IsValid())
54 Вызывает CalibrationStepsController->Initialize()
56 Записывает в LensEvaluationWidget значение SNew(SLensEvaluation, CalibrationStepsController, InLensFile)
57 Записывает в CalibrationStepsTab значение CalibrationStepsController->BuildUI()
58 Записывает в LensEditorTab значение SNew(SLensFilePanel, LensFile, CalibrationStepsController.ToSharedRef()) .CachedFIZData(TAttribute<FCachedFIZData>::Create(TAttribute<FCachedFIZData>::FGetter::CreateSP(LensEvaluationWidget.ToSharedRef(), &SLensEvaluation::GetLastEvaluatedData)))
61 Вызывает BindCommands()
63 Объявляет — TSharedRef<FTabManager::FLayout> NewLayout = FTabManager::NewLayout("CameraCalibrationToolLayout_v0.9") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.85f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(CameraCalibrationToolkitUtils::CalibrationStepsTabId, ETabState::OpenedTab) ->AddTab(CameraCalibrationToolkitUtils::LensTabId, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) ->SetHideTabWell(true) ->AddTab(CameraCalibrationToolkitUtils::LensEvaluationTabId, ETabState::OpenedTab) ) );
89 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
90 Объявляет — constexpr bool bCreateDefaultToolbar = true;
91 Объявляет — constexpr bool bToolbarFocusable = false;
92 Объявляет — constexpr bool bUseSmallIcons = true;
93 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, CameraCalibrationToolkitUtils::CameraCalibrationIdentifier, NewLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InLensFile, bToolbarFocusable, bUseSmallIcons)
104 Вызывает ExtendMenu()
105 Вызывает ExtendToolBar()
106 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-851518"></a>

## FCameraCalibrationToolkit::OpenPopupWindow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 109 · function

```
TSharedPtr<SWindow> FCameraCalibrationToolkit::OpenPopupWindow(const FText & InTitle)
```

AST · строки 109–134

```
111 Объявляет — TSharedPtr<SWindow> PopupWindowPin = PopupWindow.Pin();
112 Если (PopupWindowPin.IsValid())
114   Вызывает PopupWindowPin->BringToFront()
116 Иначе
118   Записывает в PopupWindowPin значение SNew(SWindow) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .ClientSize(FVector2D(480, 720)) .MinWidth(480) .MinHeight(720)
126   Вызывает FSlateApplication::Get().AddWindow(PopupWindowPin.ToSharedRef())
129 Записывает в PopupWindow значение PopupWindowPin
130 Вызывает PopupWindowPin->SetTitle(InTitle)
132 Возвращает PopupWindowPin
```

<a id="sym-851519"></a>

## FCameraCalibrationToolkit::DestroyPopupWindow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 136 · function

```
void FCameraCalibrationToolkit::DestroyPopupWindow()
```

AST · строки 136–144

```
138 Объявляет — TSharedPtr<SWindow> ExistingWindowPin = PopupWindow.Pin();
139 Если (ExistingWindowPin.IsValid())
141   Вызывает ExistingWindowPin->RequestDestroyWindow()
142   Записывает в ExistingWindowPin значение nullptr
```

<a id="sym-851520"></a>

## FCameraCalibrationToolkit::RegisterTabSpawners

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 146 · function

```
void FCameraCalibrationToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 146–166

```
148 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_CameraCalibrationTools", "Camera Calibration Panel"))
150 Вызывает Super::RegisterTabSpawners(InTabManager)
152 Вызывает InTabManager->RegisterTabSpawner(CameraCalibrationToolkitUtils::LensTabId, FOnSpawnTab::CreateSP(this, &FCameraCalibrationToolkit::HandleSpawnLensEditorTab)) .SetDisplayName(LOCTEXT("LensEditorTab", "Lens File Editor")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.GameSettings.Small"))
157 Вызывает InTabManager->RegisterTabSpawner(CameraCalibrationToolkitUtils::CalibrationStepsTabId, FOnSpawnTab::CreateSP(this, &FCameraCalibrationToolkit::HandleSpawnNodalOffsetTab)) .SetDisplayName(LOCTEXT("CalibrationStepsTab", "Calibration Steps")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.GameSettings.Small"))
162 Вызывает InTabManager->RegisterTabSpawner(CameraCalibrationToolkitUtils::LensEvaluationTabId, FOnSpawnTab::CreateSP(this, &FCameraCalibrationToolkit::HandleSpawnLensEvaluationTab)) .SetDisplayName(LOCTEXT("LensEvaluationTab", "Lens Evaluation")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.GameSettings.Small"))
```

<a id="sym-851521"></a>

## FCameraCalibrationToolkit::UnregisterTabSpawners

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 168 · function

```
void FCameraCalibrationToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 168–174

```
170 Вызывает InTabManager->UnregisterTabSpawner(CameraCalibrationToolkitUtils::LensTabId)
171 Вызывает InTabManager->UnregisterTabSpawner(CameraCalibrationToolkitUtils::CalibrationStepsTabId)
172 Вызывает InTabManager->UnregisterTabSpawner(CameraCalibrationToolkitUtils::LensEvaluationTabId)
173 Вызывает Super::UnregisterTabSpawners(InTabManager)
```

<a id="sym-851522"></a>

## FCameraCalibrationToolkit::OnRequestClose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 176 · function

```
bool FCameraCalibrationToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 176–179

```
178 Возвращает true
```

<a id="sym-851523"></a>

## FCameraCalibrationToolkit::GetBaseToolkitName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 181 · function

```
FText FCameraCalibrationToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "PanelToolkitName", "Camera Calibration Tools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает LOCTEXT("PanelToolkitName", "Camera Calibration Tools")
```

<a id="sym-851524"></a>

## FCameraCalibrationToolkit::GetToolkitFName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 186 · function

```
FName FCameraCalibrationToolkit::GetToolkitFName() const
```

AST · строки 186–190

```
188 Объявляет — static const FName PanelName("CameraCalibrationTools");
189 Возвращает PanelName
```

<a id="sym-851525"></a>

## FCameraCalibrationToolkit::GetWorldCentricTabColorScale

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 192 · function

```
FLinearColor FCameraCalibrationToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 1.0, 0.0f, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает FLinearColor(1.0, 0.0f, 0.0f, 1.0f)
```

<a id="sym-851526"></a>

## FCameraCalibrationToolkit::GetWorldCentricTabPrefix

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 197 · function

```
FString FCameraCalibrationToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 197–200

```
199 Возвращает LOCTEXT("CameraCalibrationTabPrefix", "CameraCalibrationTools").ToString()
```

<a id="sym-851527"></a>

## FCameraCalibrationToolkit::HandleSpawnNodalOffsetTab

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 202 · function

```
TSharedRef<SDockTab> FCameraCalibrationToolkit::HandleSpawnNodalOffsetTab(const FSpawnTabArgs & Args) const
```

AST · строки 202–212

```
204 Вызывает check(Args.GetTabId() == CameraCalibrationToolkitUtils::CalibrationStepsTabId)
206 Возвращает SNew(SDockTab) .Label(LOCTEXT("CalibrationStepsPanel", "Calibration Steps")) .TabColorScale(GetTabColorScale()) [ CalibrationStepsTab.ToSharedRef() ]
```

<a id="sym-851528"></a>

## FCameraCalibrationToolkit::HandleSpawnLensEditorTab

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 214 · function

```
TSharedRef<SDockTab> FCameraCalibrationToolkit::HandleSpawnLensEditorTab(const FSpawnTabArgs & Args) const
```

AST · строки 214–224

```
216 Вызывает check(Args.GetTabId() == CameraCalibrationToolkitUtils::LensTabId)
218 Возвращает SNew(SDockTab) .Label(LOCTEXT("LensFilePanelLabel", "Lens File Panel")) .TabColorScale(GetTabColorScale()) [ LensEditorTab.ToSharedRef() ]
```

<a id="sym-851529"></a>

## FCameraCalibrationToolkit::GetFIZData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 226 · function

```
FCachedFIZData FCameraCalibrationToolkit::GetFIZData() const
```

AST · строки 226–234

```
228 Если (LensEvaluationWidget)
230   Возвращает LensEvaluationWidget->GetLastEvaluatedData()
233 Возвращает FCachedFIZData()
```

<a id="sym-851530"></a>

## FCameraCalibrationToolkit::BindCommands

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 236 · function

```
void FCameraCalibrationToolkit::BindCommands()
```

AST · строки 236–245

```
238 Объявляет — const FCameraCalibrationCommands& Commands = FCameraCalibrationCommands::Get();
240 Вызывает ToolkitCommands->MapAction( Commands.ShowMediaPlaybackControls, FExecuteAction::CreateRaw(CalibrationStepsController.Get(), &FCameraCalibrationStepsController::ToggleShowMediaPlaybackControls), FCanExecuteAction(), FIsActionChecked::CreateRaw(CalibrationStepsController.Get(), &FCameraCalibrationStepsController::AreMediaPlaybackControlsVisible))
```

<a id="sym-851531"></a>

## FCameraCalibrationToolkit::ExtendToolBar

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 247 · function

```
void FCameraCalibrationToolkit::ExtendToolBar()
```

AST · строки 247–272

```
249 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, const TSharedRef<FUICommandList> ToolkitCommands) { ToolbarBuilder.BeginSection("PlaybackControls"); { ToolbarBuilder.AddToolBarButton(FCameraCalibrationCommands::Get().ShowMediaPlaybackControls); } ToolbarBuilder.EndSection(); } }
262 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
264 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, GetToolkitCommands()) )
271 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-851532"></a>

## FCameraCalibrationToolkit::ExtendToolBar::Local::FillToolbar

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 251 · function

```
void FCameraCalibrationToolkit::ExtendToolBar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,const TSharedRef<FUICommandList> ToolkitCommands)
```

AST · строки 251–258

```
253 Вызывает ToolbarBuilder.BeginSection("PlaybackControls")
255 Вызывает ToolbarBuilder.AddToolBarButton(FCameraCalibrationCommands::Get().ShowMediaPlaybackControls)
257 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-851533"></a>

## FCameraCalibrationToolkit::ExtendMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 274 · function

```
void FCameraCalibrationToolkit::ExtendMenu()
```

AST · строки 274–324

```
276 Записывает в MenuExtender значение MakeShared<FExtender>()
278 Операция — struct Local { static void ExtendMenu(FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("CameraCalibrationSettings", LOCTEXT("CameraCalibrationSettings", "Plugin Settings")); { const FUIAction OpenSettingsAction ( FExecuteAction::CreateLambda([]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Plugins", "Camera Calibration"); }) ); const FUIAction OpenEditorSettingsAction ( FExecuteAction::CreateLambda([]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "Plugins", "Camera Calibration Editor"); }) ); MenuBuilder.AddMenuEntry( LOCTEXT("OpenCameraCalibrationSettingsLabel", "Open Settings"), LOCTEXT("OpenCameraCalibrationSettingsTooltip", "Open Camera Calibration Settings"), FSlateIcon(), OpenSettingsAction); MenuBuilder.AddMenuEntry( LOCTEXT("OpenCameraCalibrationEditorSettingsLabel", "Open Editor Settings"), LOCTEXT("OpenCameraCalibrationEditorSettingsTooltip", "Open Camera Calibration Editor Settings"), FSlateIcon(), OpenEditorSettingsAction); } MenuBuilder.EndSection(); } }
316 Вызывает MenuExtender->AddMenuExtension( "EditHistory", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateStatic(&Local::ExtendMenu) )
323 Вызывает AddMenuExtender(MenuExtender)
```

<a id="sym-851534"></a>

## FCameraCalibrationToolkit::ExtendMenu::Local::ExtendMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 280 · function

```
void FCameraCalibrationToolkit::ExtendMenu::Local::ExtendMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 280–313

```
282 Вызывает MenuBuilder.BeginSection("CameraCalibrationSettings", LOCTEXT("CameraCalibrationSettings", "Plugin Settings"))
284 Объявляет — const FUIAction OpenSettingsAction ( FExecuteAction::CreateLambda([]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Plugins", "Camera Calibration"); }) );
292 Объявляет — const FUIAction OpenEditorSettingsAction ( FExecuteAction::CreateLambda([]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "Plugins", "Camera Calibration Editor"); }) );
300 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenCameraCalibrationSettingsLabel", "Open Settings"), LOCTEXT("OpenCameraCalibrationSettingsTooltip", "Open Camera Calibration Settings"), FSlateIcon(), OpenSettingsAction)
306 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenCameraCalibrationEditorSettingsLabel", "Open Editor Settings"), LOCTEXT("OpenCameraCalibrationEditorSettingsTooltip", "Open Camera Calibration Editor Settings"), FSlateIcon(), OpenEditorSettingsAction)
312 Вызывает MenuBuilder.EndSection()
```

<a id="sym-851535"></a>

## FCameraCalibrationToolkit::ExtendMenu::Local::ExtendMenu::__anone3bab8220102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 287 · function

```
FCameraCalibrationToolkit::ExtendMenu::Local::ExtendMenu::__anone3bab8220102()
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — []
288 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Plugins", "Camera Calibration")
```

<a id="sym-851536"></a>

## FCameraCalibrationToolkit::ExtendMenu::Local::ExtendMenu::__anone3bab8220202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 295 · function

```
FCameraCalibrationToolkit::ExtendMenu::Local::ExtendMenu::__anone3bab8220202()
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — []
296 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "Plugins", "Camera Calibration Editor")
```

<a id="sym-851537"></a>

## FCameraCalibrationToolkit::HandleSpawnLensEvaluationTab

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.cpp, строка 326 · function

```
TSharedRef<SDockTab> FCameraCalibrationToolkit::HandleSpawnLensEvaluationTab(const FSpawnTabArgs & Args) const
```

AST · строки 326–336

```
328 Вызывает check(Args.GetTabId() == CameraCalibrationToolkitUtils::LensEvaluationTabId)
330 Возвращает SNew(SDockTab) .Label(LOCTEXT("LensEvaluationTabLabel", "Lens Evaluation")) .TabColorScale(GetTabColorScale()) [ LensEvaluationWidget.ToSharedRef() ]
```

<a id="sym-851538"></a>

## FCameraCalibrationToolkit::CreateEditor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 27 · prototype

```
TSharedRef<FCameraCalibrationToolkit> FCameraCalibrationToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,ULensFile * InLensFile)
```

[Разбор связанной реализации](symbols-0852.md#sym-851516)

Комментарий исходника

```
Creates an editor for LensFile assets
```

<a id="sym-851539"></a>

## FCameraCalibrationToolkit::InitCameraCalibrationTool

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 36 · prototype

```
void FCameraCalibrationToolkit::InitCameraCalibrationTool(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,ULensFile * InLensFile)
```

[Разбор связанной реализации](symbols-0852.md#sym-851517)

Комментарий исходника

```
Edits the specified table

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	InLensFile				The LensFile asset to edit
```

<a id="sym-851540"></a>

## FCameraCalibrationToolkit::OpenPopupWindow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 43 · prototype

```
TSharedPtr<SWindow> FCameraCalibrationToolkit::OpenPopupWindow(const FText & InTitle)
```

[Разбор связанной реализации](symbols-0852.md#sym-851518)

Комментарий исходника

```
Creates Popup Toolkit Window or bring it to front if window does exists

@param	InTitle	Window Title
```

<a id="sym-851541"></a>

## FCameraCalibrationToolkit::DestroyPopupWindow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 46 · prototype

```
void FCameraCalibrationToolkit::DestroyPopupWindow()
```

[Разбор связанной реализации](symbols-0852.md#sym-851519)

Комментарий исходника

```
Close the window and release the pointer
```

<a id="sym-851542"></a>

## FCameraCalibrationToolkit::GetBaseToolkitName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 51 · prototype

```
FText FCameraCalibrationToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851523)

Комментарий исходника

```
~ Begin IToolkit interface
```

<a id="sym-851543"></a>

## FCameraCalibrationToolkit::GetToolkitFName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 52 · prototype

```
FName FCameraCalibrationToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851524)

<a id="sym-851544"></a>

## FCameraCalibrationToolkit::GetWorldCentricTabColorScale

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 53 · prototype

```
FLinearColor FCameraCalibrationToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851525)

<a id="sym-851545"></a>

## FCameraCalibrationToolkit::GetWorldCentricTabPrefix

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 54 · prototype

```
FString FCameraCalibrationToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851526)

<a id="sym-851546"></a>

## FCameraCalibrationToolkit::RegisterTabSpawners

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 55 · prototype

```
void FCameraCalibrationToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0852.md#sym-851520)

<a id="sym-851547"></a>

## FCameraCalibrationToolkit::UnregisterTabSpawners

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 56 · prototype

```
void FCameraCalibrationToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0852.md#sym-851521)

<a id="sym-851548"></a>

## FCameraCalibrationToolkit::OnRequestClose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 57 · prototype

```
bool FCameraCalibrationToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0852.md#sym-851522)

<a id="sym-851549"></a>

## FCameraCalibrationToolkit::HandleSpawnLensEditorTab

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 63 · prototype

```
TSharedRef<SDockTab> FCameraCalibrationToolkit::HandleSpawnLensEditorTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851528)

Комментарий исходника

```
Handle spawning the tab that holds the LensFile panel tab.
```

<a id="sym-851550"></a>

## FCameraCalibrationToolkit::HandleSpawnNodalOffsetTab

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 66 · prototype

```
TSharedRef<SDockTab> FCameraCalibrationToolkit::HandleSpawnNodalOffsetTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851527)

Комментарий исходника

```
Handle spawning the tab that holds the NodalOffset panel tab.
```

<a id="sym-851551"></a>

## FCameraCalibrationToolkit::HandleSpawnLensEvaluationTab

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 69 · prototype

```
TSharedRef<SDockTab> FCameraCalibrationToolkit::HandleSpawnLensEvaluationTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851537)

Комментарий исходника

```
Handle spawning the tab that holds the current evaluated data
```

<a id="sym-851552"></a>

## FCameraCalibrationToolkit::GetFIZData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 71 · prototype

```
FCachedFIZData FCameraCalibrationToolkit::GetFIZData() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851529)

<a id="sym-851553"></a>

## FCameraCalibrationToolkit::BindCommands

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 74 · prototype

```
void FCameraCalibrationToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0852.md#sym-851530)

Комментарий исходника

```
Binds the UI commands to delegates.
```

<a id="sym-851554"></a>

## FCameraCalibrationToolkit::ExtendToolBar

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 77 · prototype

```
void FCameraCalibrationToolkit::ExtendToolBar()
```

[Разбор связанной реализации](symbols-0852.md#sym-851531)

Комментарий исходника

```
Builds the toolbar widget for the camera calibration tools editor.
```

<a id="sym-851555"></a>

## FCameraCalibrationToolkit::ExtendMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/CameraCalibrationToolkit.h, строка 80 · prototype

```
void FCameraCalibrationToolkit::ExtendMenu()
```

[Разбор связанной реализации](symbols-0852.md#sym-851533)

Комментарий исходника

```
Extend Toolkit Menu
```

<a id="sym-851556"></a>

## FLensDataCurveModel::FLensDataCurveModel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 11 · function

```
FLensDataCurveModel::FLensDataCurveModel(ULensFile * InOwner)
```

AST · строки 11–19

```
12 Инициализирует — : FRichCurveEditorModel(InOwner) , LensFile(InOwner) , ClampOutputRange(TRange<double>(TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max()))
16 Вызывает check(InOwner)
18 Записывает в SupportedViews значение ViewId
```

<a id="sym-851557"></a>

## FLensDataCurveModel::AddKeys

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 21 · function

```
void FLensDataCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

AST · строки 21–24

```
22 Пустое тело функции.
```

<a id="sym-851558"></a>

## FLensDataCurveModel::RemoveKeys

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 26 · function

```
void FLensDataCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

AST · строки 26–29

```
27 Пустое тело функции.
```

<a id="sym-851559"></a>

## FLensDataCurveModel::SetKeyPositions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 31 · function

```
void FLensDataCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

AST · строки 31–63

```
34 Если (IsReadOnly())
36   Завершает вызов без значения
39 Если (UObject* Owner = GetOwningObject())
41   Если (IsValid())
43     Вызывает Owner->Modify()
45     Объявляет — FRichCurve& RichCurve = GetRichCurve();
46     Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
48       Объявляет — FKeyHandle Handle = InKeys[Index];
49       Если (RichCurve.IsKeyHandleValid(Handle))
51         Объявляет — const TRange<double> OutputRange = ClampOutputRange.Get();
52         Записывает в RichCurve.GetKey(Handle).Value значение FMath::Clamp(InKeyPositions[Index].OutputValue, OutputRange.GetLowerBoundValue(), OutputRange.GetUpperBoundValue())
56     Вызывает RichCurve.AutoSetTangents()
57     Объявляет — FPropertyChangedEvent PropertyChangeStruct(nullptr, ChangeType);
58     Вызывает Owner->PostEditChangeProperty(PropertyChangeStruct)
60     Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-851560"></a>

## FLensDataCurveModel::IsValid

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 65 · function

```
bool FLensDataCurveModel::IsValid() const
```

AST · строки 65–68

```
67 Возвращает bIsCurveValid
```

<a id="sym-851561"></a>

## FLensDataCurveModel::GetRichCurve

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 70 · function

```
FRichCurve & FLensDataCurveModel::GetRichCurve()
```

Границы Ctags · строки 70–73

```
72 Возвращает CurrentCurve
```

<a id="sym-851562"></a>

## FLensDataCurveModel::GetReadOnlyRichCurve

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 75 · function

```
const FRichCurve & FLensDataCurveModel::GetReadOnlyRichCurve() const
```

Границы Ctags · строки 75–78

```
77 Возвращает CurrentCurve
```

<a id="sym-851563"></a>

## FLensDataCurveModel::GetOwningObject

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 80 · function

```
UObject * FLensDataCurveModel::GetOwningObject() const
```

Возвращает результат LensFile.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает LensFile.Get()
```

<a id="sym-851564"></a>

## FLensDataCurveModel::GetKeyLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 85 · function

```
FText FLensDataCurveModel::GetKeyLabel() const
```

Возвращает результат LOCTEXT с аргументами "XAxisLabel", "Raw Zoom". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает LOCTEXT("XAxisLabel", "Raw Zoom")
```

<a id="sym-851565"></a>

## FLensDataCurveModel::GetValueLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 90 · function

```
FText FLensDataCurveModel::GetValueLabel() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FText()
```

<a id="sym-851566"></a>

## FLensDataCurveModel::GetValueUnitPrefixLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 95 · function

```
FText FLensDataCurveModel::GetValueUnitPrefixLabel() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает FText()
```

<a id="sym-851567"></a>

## FLensDataCurveModel::GetValueUnitSuffixLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.cpp, строка 100 · function

```
FText FLensDataCurveModel::GetValueUnitSuffixLabel() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает FText()
```

<a id="sym-851568"></a>

## FLensDataCurveModel::FLensDataCurveModel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 20 · prototype

```
FLensDataCurveModel::FLensDataCurveModel(ULensFile * InOwner)
```

[Разбор связанной реализации](symbols-0852.md#sym-851556)

<a id="sym-851569"></a>

## FLensDataCurveModel::AddKeys

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 23 · prototype

```
void FLensDataCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-0852.md#sym-851557)

Комментарий исходника

```
~ Begin FRichCurveEditorModel
```

<a id="sym-851570"></a>

## FLensDataCurveModel::RemoveKeys

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 24 · prototype

```
void FLensDataCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

[Разбор связанной реализации](symbols-0852.md#sym-851558)

<a id="sym-851571"></a>

## FLensDataCurveModel::SetKeyPositions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 25 · prototype

```
void FLensDataCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0852.md#sym-851559)

<a id="sym-851572"></a>

## FLensDataCurveModel::IsValid

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 26 · prototype

```
bool FLensDataCurveModel::IsValid() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851560)

<a id="sym-851573"></a>

## FLensDataCurveModel::GetRichCurve

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 27 · prototype

```
FRichCurve & FLensDataCurveModel::GetRichCurve()
```

[Разбор связанной реализации](symbols-0852.md#sym-851561)

<a id="sym-851574"></a>

## FLensDataCurveModel::GetReadOnlyRichCurve

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 28 · prototype

```
const FRichCurve & FLensDataCurveModel::GetReadOnlyRichCurve() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851562)

<a id="sym-851575"></a>

## FLensDataCurveModel::GetOwningObject

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 32 · prototype

```
UObject * FLensDataCurveModel::GetOwningObject() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851563)

Комментарий исходника

```
~ Begin FCurveModel
```

<a id="sym-851576"></a>

## FLensDataCurveModel::GetKeyLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 35 · prototype

```
FText FLensDataCurveModel::GetKeyLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851564)

<a id="sym-851577"></a>

## FLensDataCurveModel::GetValueLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 36 · prototype

```
FText FLensDataCurveModel::GetValueLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851565)

<a id="sym-851578"></a>

## FLensDataCurveModel::GetValueUnitPrefixLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 37 · prototype

```
FText FLensDataCurveModel::GetValueUnitPrefixLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851566)

<a id="sym-851579"></a>

## FLensDataCurveModel::GetValueUnitSuffixLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensDataCurveModel.h, строка 38 · prototype

```
FText FLensDataCurveModel::GetValueUnitSuffixLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851567)

<a id="sym-851580"></a>

## FLensEncodersCurveModel::FLensEncodersCurveModel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.cpp, строка 10 · function

```
FLensEncodersCurveModel::FLensEncodersCurveModel(ULensFile * InOwner,EEncoderType InEncoderType)
```

AST · строки 10–28

```
11 Инициализирует — : FLensDataCurveModel(InOwner) , EncoderType(InEncoderType)
14 Вызывает check(InOwner)
16 Если (EncoderType == EEncoderType::Focus)
18   Записывает в CurrentCurve значение LensFile->EncodersTable.Focus
20 Иначе
22   Записывает в CurrentCurve значение LensFile->EncodersTable.Iris
25 Записывает в bIsCurveValid значение true
27 Вызывает OnCurveModified().AddRaw(this, &FLensEncodersCurveModel::OnCurveModifiedCallback)
```

<a id="sym-851581"></a>

## FLensEncodersCurveModel::SetKeyAttributes

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.cpp, строка 30 · function

```
void FLensEncodersCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType)
```

Передаёт управление FRichCurveEditorModel::SetKeyAttributes с аргументами InKeys, InAttributes, ChangeType. Сам вызов записан как отдельная инструкция.

AST · строки 30–34

```
33 Вызывает FRichCurveEditorModel::SetKeyAttributes(InKeys, InAttributes, ChangeType)
```

<a id="sym-851582"></a>

## FLensEncodersCurveModel::OnCurveModifiedCallback

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.cpp, строка 36 · function

```
void FLensEncodersCurveModel::OnCurveModifiedCallback() const
```

AST · строки 36–47

```
39 Если (EncoderType == EEncoderType::Focus)
41   Записывает в LensFile->EncodersTable.Focus значение CurrentCurve
43 Иначе
45   Записывает в LensFile->EncodersTable.Iris значение CurrentCurve
```

<a id="sym-851583"></a>

## FLensEncodersCurveModel::GetKeyLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.cpp, строка 49 · function

```
FText FLensEncodersCurveModel::GetKeyLabel() const
```

AST · строки 49–60

```
51 Если (EncoderType == EEncoderType::Focus)
53   Возвращает LOCTEXT("KeyLabelFocus", "Raw Focus")
55 Иначе
55   Если (EncoderType == EEncoderType::Iris)
57     Возвращает LOCTEXT("KeyLabelIris", "Raw Iris")
59 Возвращает FText()
```

<a id="sym-851584"></a>

## FLensEncodersCurveModel::GetValueLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.cpp, строка 62 · function

```
FText FLensEncodersCurveModel::GetValueLabel() const
```

AST · строки 62–73

```
64 Если (EncoderType == EEncoderType::Focus)
66   Возвращает LOCTEXT("FocusValueLabel", "(cm)")
68 Иначе
68   Если (EncoderType == EEncoderType::Iris)
70     Возвращает LOCTEXT("IrisValueLabel", "(FStop)")
72 Возвращает FText()
```

<a id="sym-851585"></a>

## FLensEncodersCurveModel::GetValueUnitPrefixLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.cpp, строка 75 · function

```
FText FLensEncodersCurveModel::GetValueUnitPrefixLabel() const
```

AST · строки 75–82

```
77 Если (EncoderType == EEncoderType::Iris)
79   Возвращает LOCTEXT("UnitPrefixLabelIris", "f/")
81 Возвращает FText()
```

<a id="sym-851586"></a>

## FLensEncodersCurveModel::GetValueUnitSuffixLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.cpp, строка 84 · function

```
FText FLensEncodersCurveModel::GetValueUnitSuffixLabel() const
```

AST · строки 84–91

```
86 Если (EncoderType == EEncoderType::Focus)
88   Возвращает LOCTEXT("UnitSuffixLabelFocus", "cm")
90 Возвращает FText()
```

<a id="sym-851587"></a>

## FLensEncodersCurveModel::FLensEncodersCurveModel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.h, строка 24 · prototype

```
FLensEncodersCurveModel::FLensEncodersCurveModel(ULensFile * InOwner,EEncoderType InType)
```

[Разбор связанной реализации](symbols-0852.md#sym-851580)

<a id="sym-851588"></a>

## FLensEncodersCurveModel::SetKeyAttributes

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.h, строка 27 · prototype

```
void FLensEncodersCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-0852.md#sym-851581)

Комментарий исходника

```
~ Begin FRichCurveEditorModel
```

<a id="sym-851589"></a>

## FLensEncodersCurveModel::GetKeyLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.h, строка 31 · prototype

```
FText FLensEncodersCurveModel::GetKeyLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851583)

Комментарий исходника

```
~ Begin FLensDataCurveModel interface
```

<a id="sym-851590"></a>

## FLensEncodersCurveModel::GetValueLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.h, строка 32 · prototype

```
FText FLensEncodersCurveModel::GetValueLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851584)

<a id="sym-851591"></a>

## FLensEncodersCurveModel::GetValueUnitPrefixLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.h, строка 33 · prototype

```
FText FLensEncodersCurveModel::GetValueUnitPrefixLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851585)

<a id="sym-851592"></a>

## FLensEncodersCurveModel::GetValueUnitSuffixLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.h, строка 34 · prototype

```
FText FLensEncodersCurveModel::GetValueUnitSuffixLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851586)

<a id="sym-851593"></a>

## FLensEncodersCurveModel::OnCurveModifiedCallback

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensEncodersCurveModel.h, строка 38 · prototype

```
void FLensEncodersCurveModel::OnCurveModifiedCallback() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851582)

<a id="sym-851594"></a>

## FLensDataMultiAxisCurveModel::FLensDataMultiAxisCurveModel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.cpp, строка 7 · function

```
FLensDataMultiAxisCurveModel::FLensDataMultiAxisCurveModel(ULensFile * InOwner,ELensDataCategory InCategory,ELensCurveAxis InCurveAxis,float InCurveValue,int32 InParameterIndex)
```

AST · строки 7–27

```
8 Инициализирует — : FLensDataCurveModel(InOwner) , Category(InCategory) , CurveAxis(InCurveAxis) , CurveValue(InCurveValue) , ParameterIndex(InParameterIndex)
14 Если (const FBaseLensTable* DataTable = LensFile->GetDataTable(Category))
16   Если (CurveAxis == ELensCurveAxis::Zoom)
18     Записывает в bIsCurveValid значение DataTable->BuildParameterCurveAtFocus(InCurveValue, InParameterIndex, CurrentCurve)
20   Иначе
20     Если (CurveAxis == ELensCurveAxis::Focus)
22       Записывает в bIsCurveValid значение DataTable->BuildParameterCurveAtZoom(InCurveValue, InParameterIndex, CurrentCurve)
25   Записывает в ClampOutputRange значение DataTable->GetCurveKeyPositionRange(InParameterIndex)
```

<a id="sym-851595"></a>

## FLensDataMultiAxisCurveModel::SetKeyPositions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.cpp, строка 29 · function

```
void FLensDataMultiAxisCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

AST · строки 29–49

```
31 Если (FBaseLensTable* DataTable = LensFile->GetDataTable(Category))
33   Если (!DataTable->CanEditCurveKeyPositions(ParameterIndex))
35     Завершает вызов без значения
38   Вызывает FLensDataCurveModel::SetKeyPositions(InKeys, InKeyPositions, ChangeType)
40   Если (CurveAxis == ELensCurveAxis::Zoom)
42     Вызывает DataTable->SetParameterCurveKeysAtFocus(CurveValue, ParameterIndex, CurrentCurve, InKeys)
44   Иначе
44     Если (CurveAxis == ELensCurveAxis::Focus)
46       Вызывает DataTable->SetParameterCurveKeysAtZoom(CurveValue, ParameterIndex, CurrentCurve, InKeys)
```

<a id="sym-851596"></a>

## FLensDataMultiAxisCurveModel::SetKeyAttributes

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.cpp, строка 51 · function

```
void FLensDataMultiAxisCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType)
```

AST · строки 51–71

```
53 Если (FBaseLensTable* DataTable = LensFile->GetDataTable(Category))
55   Если (!DataTable->CanEditCurveKeyAttributes(ParameterIndex))
57     Завершает вызов без значения
60   Вызывает FLensDataCurveModel::SetKeyAttributes(InKeys, InAttributes, ChangeType)
62   Если (CurveAxis == ELensCurveAxis::Zoom)
64     Вызывает DataTable->SetParameterCurveKeysAtFocus(CurveValue, ParameterIndex, CurrentCurve, InKeys)
66   Иначе
66     Если (CurveAxis == ELensCurveAxis::Focus)
68       Вызывает DataTable->SetParameterCurveKeysAtZoom(CurveValue, ParameterIndex, CurrentCurve, InKeys)
```

<a id="sym-851597"></a>

## FLensDataMultiAxisCurveModel::GetKeyLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.cpp, строка 73 · function

```
FText FLensDataMultiAxisCurveModel::GetKeyLabel() const
```

AST · строки 73–83

```
75 Если (CurveAxis == ELensCurveAxis::Zoom)
77   Возвращает LOCTEXT("ZoomAxisLabel", "Raw Zoom")
79 Иначе
81   Возвращает LOCTEXT("FocusAxisLabel", "Raw Focus")
```

<a id="sym-851598"></a>

## FLensDataMultiAxisCurveModel::GetValueLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.cpp, строка 85 · function

```
FText FLensDataMultiAxisCurveModel::GetValueLabel() const
```

AST · строки 85–93

```
87 Если (const FBaseLensTable* DataTable = LensFile->GetDataTable(Category))
89   Возвращает DataTable->GetParameterValueLabel(ParameterIndex)
92 Возвращает FText()
```

<a id="sym-851599"></a>

## FLensDataMultiAxisCurveModel::GetValueUnitSuffixLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.cpp, строка 95 · function

```
FText FLensDataMultiAxisCurveModel::GetValueUnitSuffixLabel() const
```

AST · строки 95–103

```
97 Если (const FBaseLensTable* DataTable = LensFile->GetDataTable(Category))
99   Возвращает DataTable->GetParameterValueUnitLabel(ParameterIndex)
102 Возвращает FText()
```

<a id="sym-851600"></a>

## FLensDataMultiAxisCurveModel::FLensDataMultiAxisCurveModel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.h, строка 20 · prototype

```
FLensDataMultiAxisCurveModel::FLensDataMultiAxisCurveModel(ULensFile * InOwner,ELensDataCategory InCategory,ELensCurveAxis InCurveAxis,float InCurveValue,int32 InParameterIndex)
```

[Разбор связанной реализации](symbols-0852.md#sym-851594)

<a id="sym-851601"></a>

## FLensDataMultiAxisCurveModel::SetKeyPositions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.h, строка 23 · prototype

```
void FLensDataMultiAxisCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0852.md#sym-851595)

Комментарий исходника

```
~ Begin FRichCurveEditorModel interface
```

<a id="sym-851602"></a>

## FLensDataMultiAxisCurveModel::SetKeyAttributes

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.h, строка 24 · prototype

```
void FLensDataMultiAxisCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0852.md#sym-851596)

<a id="sym-851603"></a>

## FLensDataMultiAxisCurveModel::GetKeyLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.h, строка 25 · prototype

```
FText FLensDataMultiAxisCurveModel::GetKeyLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851597)

<a id="sym-851604"></a>

## FLensDataMultiAxisCurveModel::GetValueLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.h, строка 26 · prototype

```
FText FLensDataMultiAxisCurveModel::GetValueLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851598)

<a id="sym-851605"></a>

## FLensDataMultiAxisCurveModel::GetValueUnitSuffixLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Curves/LensMultiAxisCurveModel.h, строка 27 · prototype

```
FText FLensDataMultiAxisCurveModel::GetValueUnitSuffixLabel() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851599)

<a id="sym-851606"></a>

## UImageCenterTool::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 18 · function

```
void UImageCenterTool::Initialize(TWeakPtr<FCameraCalibrationStepsController> InCameraCalibrationStepController)
```

AST · строки 18–36

```
20 Записывает в CameraCalibrationStepsController значение InCameraCalibrationStepController
22 Объявляет — UCameraCalibrationSubsystem* Subsystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
23 Вызывает check(Subsystem)
25 Перебор — for (const FName& AlgoName : Subsystem->GetCameraImageCenterAlgos())
27   Объявляет — TSubclassOf<UCameraImageCenterAlgo> AlgoClass = Subsystem->GetCameraImageCenterAlgo(AlgoName);
28   Объявляет — const UCameraImageCenterAlgo* Algo = CastChecked<UCameraImageCenterAlgo>(AlgoClass->GetDefaultObject());
31   Если (UMaterialInterface* OverlayMaterial = Algo->GetOverlayMaterial())
33     Вызывает AlgoOverlayMIDs.Add(Algo->FriendlyName(), UMaterialInstanceDynamic::Create(OverlayMaterial, GetTransientPackage()))
```

<a id="sym-851607"></a>

## UImageCenterTool::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 38 · function

```
void UImageCenterTool::Shutdown()
```

AST · строки 38–45

```
40 Если (CurrentAlgo)
42   Вызывает CurrentAlgo->Shutdown()
43   Записывает в CurrentAlgo значение nullptr
```

<a id="sym-851608"></a>

## UImageCenterTool::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 47 · function

```
void UImageCenterTool::Tick(float DeltaTime)
```

AST · строки 47–53

```
49 Если (CurrentAlgo && CurrentAlgo->IsActive())
51   Вызывает CurrentAlgo->Tick(DeltaTime)
```

<a id="sym-851609"></a>

## UImageCenterTool::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 55 · function

```
bool UImageCenterTool::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 55–63

```
57 Если (IsActive() && CurrentAlgo && CurrentAlgo->IsActive())
59   Возвращает CurrentAlgo->OnViewportClicked(MyGeometry, MouseEvent)
62 Возвращает false
```

<a id="sym-851610"></a>

## UImageCenterTool::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 65 · function

```
bool UImageCenterTool::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

AST · строки 65–73

```
67 Если (IsActive() && CurrentAlgo && CurrentAlgo->IsActive())
69   Возвращает CurrentAlgo->OnViewportInputKey(InKey, InEvent)
72 Возвращает false
```

<a id="sym-851611"></a>

## UImageCenterTool::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 75 · function

```
TSharedRef<SWidget> UImageCenterTool::BuildUI()
```

Возвращает результат SNew с аргументами SImageCenterToolPanel, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает SNew(SImageCenterToolPanel, this)
```

<a id="sym-851612"></a>

## UImageCenterTool::DependsOnStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 80 · function

```
bool UImageCenterTool::DependsOnStep(UCameraCalibrationStep * Step) const
```

AST · строки 80–83

```
82 Возвращает Cast<ULensDistortionTool>(Step) != nullptr
```

<a id="sym-851613"></a>

## UImageCenterTool::Activate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 85 · function

```
void UImageCenterTool::Activate()
```

AST · строки 85–93

```
87 Записывает в bIsActive значение true
89 Если (CurrentAlgo && !CurrentAlgo->IsActive())
91   Вызывает CurrentAlgo->Activate()
```

<a id="sym-851614"></a>

## UImageCenterTool::Deactivate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 95 · function

```
void UImageCenterTool::Deactivate()
```

AST · строки 95–103

```
97 Записывает в bIsActive значение false
99 Если (CurrentAlgo && CurrentAlgo->IsActive())
101   Вызывает CurrentAlgo->Deactivate()
```

<a id="sym-851615"></a>

## UImageCenterTool::IsActive

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 105 · function

```
bool UImageCenterTool::IsActive() const
```

AST · строки 105–108

```
107 Возвращает bIsActive
```

<a id="sym-851616"></a>

## UImageCenterTool::GetCameraCalibrationStepsController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 110 · function

```
FCameraCalibrationStepsController * UImageCenterTool::GetCameraCalibrationStepsController() const
```

AST · строки 110–113

```
112 Возвращает CameraCalibrationStepsController.Pin().Get()
```

<a id="sym-851617"></a>

## UImageCenterTool::GetAlgo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 115 · function

```
UCameraImageCenterAlgo * UImageCenterTool::GetAlgo() const
```

AST · строки 115–118

```
117 Возвращает CurrentAlgo
```

<a id="sym-851618"></a>

## UImageCenterTool::SetAlgo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 120 · function

```
void UImageCenterTool::SetAlgo(const FName & AlgoName)
```

AST · строки 120–163

```
123 Объявляет — UCameraCalibrationSubsystem* Subsystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
124 Вызывает check(Subsystem)
126 Объявляет — TSubclassOf<UCameraImageCenterAlgo> AlgoClass = Subsystem->GetCameraImageCenterAlgo(AlgoName);
129 Если (!CurrentAlgo && !AlgoClass)
131   Завершает вызов без значения
134 Если (CurrentAlgo && (CurrentAlgo->GetClass() == AlgoClass))
136   Завершает вызов без значения
140 Если (CurrentAlgo)
142   Вызывает CurrentAlgo->Shutdown()
143   Записывает в CurrentAlgo значение nullptr
147 Если (!AlgoClass)
149   Завершает вызов без значения
153 Записывает в CurrentAlgo значение NewObject<UCameraImageCenterAlgo>( GetTransientPackage(), AlgoClass, MakeUniqueObjectName(GetTransientPackage(), AlgoClass), RF_Transactional)
159 Если (CurrentAlgo)
161   Вызывает CurrentAlgo->Initialize(this)
```

<a id="sym-851619"></a>

## UImageCenterTool::OnSaveCurrentImageCenter

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 165 · function

```
void UImageCenterTool::OnSaveCurrentImageCenter()
```

AST · строки 165–171

```
167 Если (CurrentAlgo && CurrentAlgo->IsActive() && CurrentAlgo->HasImageCenterChanged())
169   Вызывает CurrentAlgo->OnSavedImageCenter()
```

<a id="sym-851620"></a>

## UImageCenterTool::GetOverlayMID

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 173 · function

```
UMaterialInstanceDynamic * UImageCenterTool::GetOverlayMID() const
```

AST · строки 173–181

```
175 Если (CurrentAlgo)
177   Возвращает AlgoOverlayMIDs.FindRef(CurrentAlgo->FriendlyName()).Get()
180 Возвращает nullptr
```

<a id="sym-851621"></a>

## UImageCenterTool::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.cpp, строка 183 · function

```
bool UImageCenterTool::IsOverlayEnabled() const
```

AST · строки 183–191

```
185 Если (CurrentAlgo)
187   Возвращает CurrentAlgo->IsOverlayEnabled()
190 Возвращает false
```

<a id="sym-851622"></a>

## UImageCenterTool::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 22 · prototype

```
void UImageCenterTool::Initialize(TWeakPtr<FCameraCalibrationStepsController> InCameraCalibrationStepController)
```

[Разбор связанной реализации](symbols-0852.md#sym-851606)

Комментарий исходника

```
~ Begin UCameraCalibrationStep interface
```

<a id="sym-851623"></a>

## UImageCenterTool::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 23 · prototype

```
void UImageCenterTool::Shutdown()
```

[Разбор связанной реализации](symbols-0852.md#sym-851607)

<a id="sym-851624"></a>

## UImageCenterTool::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 24 · prototype

```
void UImageCenterTool::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0852.md#sym-851608)

<a id="sym-851625"></a>

## UImageCenterTool::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 25 · prototype

```
bool UImageCenterTool::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851609)

<a id="sym-851626"></a>

## UImageCenterTool::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 26 · prototype

```
bool UImageCenterTool::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851610)

<a id="sym-851627"></a>

## UImageCenterTool::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 27 · prototype

```
TSharedRef<SWidget> UImageCenterTool::BuildUI()
```

[Разбор связанной реализации](symbols-0852.md#sym-851611)

<a id="sym-851628"></a>

## UImageCenterTool::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 28 · function

```
FName UImageCenterTool::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Image Center". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("Image Center")
```

<a id="sym-851629"></a>

## UImageCenterTool::DependsOnStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 29 · prototype

```
bool UImageCenterTool::DependsOnStep(UCameraCalibrationStep * Step) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851612)

<a id="sym-851630"></a>

## UImageCenterTool::Activate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 30 · prototype

```
void UImageCenterTool::Activate()
```

[Разбор связанной реализации](symbols-0852.md#sym-851613)

<a id="sym-851631"></a>

## UImageCenterTool::Deactivate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 31 · prototype

```
void UImageCenterTool::Deactivate()
```

[Разбор связанной реализации](symbols-0852.md#sym-851614)

<a id="sym-851632"></a>

## UImageCenterTool::IsActive

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 32 · prototype

```
bool UImageCenterTool::IsActive() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851615)

<a id="sym-851633"></a>

## UImageCenterTool::GetOverlayMID

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 33 · prototype

```
UMaterialInstanceDynamic * UImageCenterTool::GetOverlayMID() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851620)

<a id="sym-851634"></a>

## UImageCenterTool::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 34 · prototype

```
bool UImageCenterTool::IsOverlayEnabled() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851621)

<a id="sym-851635"></a>

## UImageCenterTool::GetCameraCalibrationStepsController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 35 · prototype

```
FCameraCalibrationStepsController * UImageCenterTool::GetCameraCalibrationStepsController() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851616)

<a id="sym-851636"></a>

## UImageCenterTool::GetAlgo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 39 · prototype

```
UCameraImageCenterAlgo * UImageCenterTool::GetAlgo() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851617)

Комментарий исходника

```
Returns the currently active algorithm
```

<a id="sym-851637"></a>

## UImageCenterTool::SetAlgo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 42 · prototype

```
void UImageCenterTool::SetAlgo(const FName & AlgoName)
```

[Разбор связанной реализации](symbols-0852.md#sym-851618)

Комментарий исходника

```
Sets the active algorithm by name
```

<a id="sym-851638"></a>

## UImageCenterTool::OnSaveCurrentImageCenter

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/ImageCenterTool.h, строка 47 · prototype

```
void UImageCenterTool::OnSaveCurrentImageCenter()
```

[Разбор связанной реализации](symbols-0852.md#sym-851619)

Комментарий исходника

```
Called by the UI when the user wants to save the calibration data that the current algorithm is providing
```

<a id="sym-851639"></a>

## UE::LensDistortionToolAnalytics::RecordEvent

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 55 · function

```
void UE::LensDistortionToolAnalytics::RecordEvent(FLensCaptureSettings CaptureSettings,FLensSolverSettings SolverSettings,int32 DatasetSize)
```

AST · строки 55–69

```
57 Если (FEngineAnalytics::IsAvailable())
59   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
61   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Pattern"), *UEnum::GetDisplayValueAsText(CaptureSettings.CalibrationPattern).ToString()))
62   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("IsCameraTracked"), FString::Printf(TEXT("%d"), CaptureSettings.bIsCameraTracked ? 1 : 0)))
63   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("IsCalibratorTracked"), FString::Printf(TEXT("%d"), CaptureSettings.bIsCalibratorTracked ? 1 : 0)))
64   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SolveNodalOffset"), FString::Printf(TEXT("%d"), SolverSettings.bSolveNodalOffset ? 1 : 0)))
65   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DatasetSize"), FString::Printf(TEXT("%d"), DatasetSize)))
67   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("CameraCalibration.DistortionCalibrationStarted"), EventAttributes)
```

<a id="sym-851640"></a>

## ULensDistortionTool::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 72 · function

```
void ULensDistortionTool::Initialize(TWeakPtr<FCameraCalibrationStepsController> InCameraCalibrationStepController)
```

AST · строки 72–115

```
74 Записывает в WeakStepsController значение InCameraCalibrationStepController
77 Объявляет — TArray<UClass*> DerivedSolverClasses;
78 Вызывает GetDerivedClasses(ULensDistortionSolver::StaticClass(), DerivedSolverClasses)
80 Если (DerivedSolverClasses.Num() > 0)
82   Записывает в SolverSettings.SolverClass значение DerivedSolverClasses[0]
86 Объявляет — TArray<AActor*> CalibratorActors;
87 Вызывает UE::CameraCalibration::Private::FindActorsWithCalibrationComponents(CalibratorActors)
89 Если (CalibratorActors.Num() > 0)
91   Вызывает SetCalibrator(CalibratorActors[0])
95 Если (TSharedPtr<FCameraCalibrationStepsController> StepsController = WeakStepsController.Pin())
97   Объявляет — UMaterialInterface* OverlayParent = TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibration/Materials/M_Coverage.M_Coverage"))).LoadSynchronous();
98   Записывает в OverlayMID значение UMaterialInstanceDynamic::Create(OverlayParent, GetTransientPackage())
100   Объявляет — FIntPoint OverlayResolution = StepsController->GetMediaOverlayResolution();
101   Если (OverlayResolution == FIntPoint::ZeroValue)
104     Объявляет — static const FIntPoint DefaultSize(1920, 1080);
105     Записывает в OverlayResolution значение DefaultSize
108   Записывает в OverlayTexture значение UTexture2D::CreateTransient(OverlayResolution.X, OverlayResolution.Y, EPixelFormat::PF_B8G8R8A8)
109   Вызывает UE::CameraCalibration::Private::ClearTexture(OverlayTexture)
111   Вызывает OverlayMID->SetTextureParameterValue(FName(TEXT("CoverageTexture")), OverlayTexture)
113   Вызывает StepsController->SetOverlayMaterial(OverlayMID)
```

<a id="sym-851641"></a>

## ULensDistortionTool::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 117 · function

```
void ULensDistortionTool::Shutdown()
```

AST · строки 117–127

```
119 Если (CalibrationTask.IsValid())
121   Вызывает CancelCalibration()
122   Записывает в CalibrationTask значение {}
123   Вызывает DistortionWidget->Shutdown()
126 Вызывает EndCalibrationSession()
```

<a id="sym-851642"></a>

## ULensDistortionTool::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 129 · function

```
TSharedRef<SWidget> ULensDistortionTool::BuildUI()
```

AST · строки 129–133

```
131 Записывает в DistortionWidget значение SNew(SLensDistortionToolPanel, this, WeakStepsController)
132 Возвращает DistortionWidget.ToSharedRef()
```

<a id="sym-851643"></a>

## ULensDistortionTool::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 135 · function

```
void ULensDistortionTool::Tick(float DeltaTime)
```

AST · строки 135–187

```
138 Если (TSharedPtr<FCameraCalibrationStepsController> StepsController = WeakStepsController.Pin())
140   Объявляет — const FIntPoint MediaOverlayResolution = StepsController->GetMediaOverlayResolution();
141   Объявляет — const FIntPoint TextureResolution = OverlayTexture ? FIntPoint(OverlayTexture->GetSizeX(), OverlayTexture->GetSizeY()) : FIntPoint::ZeroValue;
142   Если (MediaOverlayResolution != TextureResolution)
144     Записывает в OverlayTexture значение UTexture2D::CreateTransient(MediaOverlayResolution.X, MediaOverlayResolution.Y, EPixelFormat::PF_B8G8R8A8)
145     Вызывает RefreshCoverage()
150 Если (CalibrationTask.IsValid())
152   Если (CalibrationTask.IsCompleted())
155     Записывает в CalibrationResult значение CalibrationTask.GetResult()
156     Записывает в CalibrationTask значение {}
158     Объявляет — FText TaskCompletionText;
159     Если (CalibrationResult.ErrorMessage.IsEmpty())
161       Объявляет — FNumberFormattingOptions Options;
162       Записывает в Options.MinimumFractionalDigits значение 3
163       Записывает в Options.MaximumFractionalDigits значение 3
165       Записывает в TaskCompletionText значение FText::Format(LOCTEXT("CalibrationResultReprojectionError", "Reprojection Error: {0} pixels"), FText::AsNumber(CalibrationResult.ReprojectionError, &Options))
167     Иначе
169       Записывает в TaskCompletionText значение FText::Format(LOCTEXT("CalibrationResultErrorMessage", "Calibration Error: {0}"), CalibrationResult.ErrorMessage)
172     Вызывает DistortionWidget->UpdateProgressText(TaskCompletionText)
173     Вызывает DistortionWidget->MarkProgressFinished()
175   Иначе
178     Объявляет — FText StatusText = FText::GetEmpty();
179     Объявляет — const bool bIsStatusNew = GetCalibrationStatus(StatusText);
181     Если (bIsStatusNew)
183       Вызывает DistortionWidget->UpdateProgressText(StatusText)
```

<a id="sym-851644"></a>

## ULensDistortionTool::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 189 · function

```
bool ULensDistortionTool::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 189–198

```
192 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
194   Возвращает false
197 Возвращает CaptureCalibrationData(MyGeometry, MouseEvent)
```

<a id="sym-851645"></a>

## ULensDistortionTool::OnViewportMarqueeSelect

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 200 · function

```
bool ULensDistortionTool::OnViewportMarqueeSelect(FVector2D StartPosition,FVector2D EndPosition)
```

AST · строки 200–224

```
203 Если (CaptureSettings.CalibrationPattern != ECalibrationPattern::Checkerboard && CaptureSettings.CalibrationPattern != ECalibrationPattern::Charuco)
206   Возвращает false
210 Объявляет — FIntRect MarqueeSelection;
211 Записывает в MarqueeSelection.Min значение FIntPoint( FMath::Min(FMath::Floor(StartPosition.X), FMath::Floor(EndPosition.X)), FMath::Min(FMath::Floor(StartPosition.Y), FMath::Floor(EndPosition.Y)) )
215 Записывает в MarqueeSelection.Max значение FIntPoint( FMath::Max(FMath::Floor(StartPosition.X), FMath::Floor(EndPosition.X)), FMath::Max(FMath::Floor(StartPosition.Y), FMath::Floor(EndPosition.Y)) )
220 Объявляет — const FGeometry MyGeometryUnused;
221 Объявляет — const FPointerEvent MouseEventUnused;
223 Возвращает CaptureCalibrationData(MyGeometryUnused, MouseEventUnused, MarqueeSelection)
```

<a id="sym-851646"></a>

## ULensDistortionTool::CaptureCalibrationData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 226 · function

```
bool ULensDistortionTool::CaptureCalibrationData(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,FIntRect RegionOfInterest)
```

AST · строки 226–326

```
229 Если (CalibrationTask.IsValid())
231   Возвращает false
234 Объявляет — TSharedPtr<FCameraCalibrationStepsController> StepsController = WeakStepsController.Pin();
235 Если (!StepsController)
237   Возвращает false
241 Объявляет — TSharedPtr<FCalibrationRow> NewRow = MakeShared<FCalibrationRow>();
244 Если (CaptureSettings.CalibrationPattern == ECalibrationPattern::Points)
246   Объявляет — const bool bDetectionResult = DetectPoint(MyGeometry, MouseEvent, NewRow);
247   Если (!bDetectionResult)
249     Возвращает true
252 Иначе
255   Объявляет — FText OutErrorMessage;
257   Объявляет — TArray<FColor> Pixels;
258   Объявляет — FIntPoint ImageSize;
259   Если (!StepsController->ReadMediaPixels(Pixels, ImageSize, OutErrorMessage, ESimulcamViewportPortion::CameraFeed))
261     Вызывает FMessageDialog::Open(EAppMsgType::Ok, OutErrorMessage, LOCTEXT("ErrorReadingMedia", "Media Error"))
262     Возвращает true
266   Объявляет — bool bDetectionResult = false;
267   Если (CaptureSettings.CalibrationPattern == ECalibrationPattern::Checkerboard)
270     Если (RegionOfInterest.IsEmpty())
272       Записывает в RegionOfInterest значение FIntRect(FIntPoint(0), ImageSize)
274     Записывает в bDetectionResult значение DetectCheckerboardPattern(Pixels, ImageSize, RegionOfInterest, NewRow)
276   Иначе
276     Если (CaptureSettings.CalibrationPattern == ECalibrationPattern::Aruco)
278       Записывает в bDetectionResult значение DetectArucoPattern(Pixels, ImageSize, NewRow)
280     Иначе
280       Если (CaptureSettings.CalibrationPattern == ECalibrationPattern::Charuco)
283         Если (RegionOfInterest.IsEmpty())
285           Записывает в RegionOfInterest значение FIntRect(FIntPoint(0), ImageSize)
287         Записывает в bDetectionResult значение DetectCharucoPattern(Pixels, ImageSize, RegionOfInterest, NewRow)
290   Если (!bDetectionResult)
292     Возвращает true
296   Объявляет — FImageView ImageView = FImageView(Pixels.GetData(), ImageSize.X, ImageSize.Y, ERawImageFormat::BGRA8);
297   Вызывает ImageView.CopyTo(NewRow->MediaImage)
300 Записывает в NewRow->Index значение AdvanceSessionRowIndex()
301 Записывает в NewRow->Pattern значение CaptureSettings.CalibrationPattern
303 Записывает в NewRow->CameraPose значение FTransform::Identity
304 Если (const ACameraActor* Camera = StepsController->GetCamera())
306   Если (const UCameraComponent* CameraComponent = Camera->GetCameraComponent())
308     Записывает в NewRow->CameraPose значение CameraComponent->GetComponentToWorld()
312 Вызывает Dataset.CalibrationRows.Add(NewRow)
315 Если (DistortionWidget)
317   Вызывает DistortionWidget->RefreshListView()
321 Вызывает ExportCalibrationRow(NewRow)
323 Вызывает ExportSessionData()
325 Возвращает true
```

<a id="sym-851647"></a>

## ULensDistortionTool::DetectCheckerboardPattern

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 328 · function

```
bool ULensDistortionTool::DetectCheckerboardPattern(TArray<FColor> & Pixels,FIntPoint Size,FIntRect RegionOfInterest,TSharedPtr<FCalibrationRow> OutRow)
```

AST · строки 328–419

```
330 Объявляет — const FText ErrorTitle = LOCTEXT("CaptureError", "Capture Error");
333 Объявляет — ACameraCalibrationCheckerboard* Checkerboard = Cast<ACameraCalibrationCheckerboard>(CaptureSettings.Calibrator.Get());
334 Если (!Checkerboard)
336   Объявляет — const FText ErrorMessage = LOCTEXT("CheckerboardActorRequiredError", "The selected calibrator must be actor must be a Camera Calibration Checkerboard actor.");
337   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, ErrorMessage, ErrorTitle)
338   Возвращает false
341 Объявляет — const FIntPoint CheckerboardDimensions = FIntPoint(Checkerboard->NumCornerCols, Checkerboard->NumCornerRows);
342 Записывает в OutRow->CheckerboardDimensions значение CheckerboardDimensions
345 Объявляет — UE::Tasks::TTask<TArray<FVector2f>> DetectionTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [Pixels, Size, RegionOfInterest, CheckerboardDimensions]() mutable { TArray<FVector2f> Corners; FOpenCVHelper::IdentifyCheckerboard(Pixels, Size, RegionOfInterest, CheckerboardDimensions, Corners); return Corners; });
352 Объявляет — TArray<FVector2f> DetectedCorners;
353 Объявляет — bool bCornersFound = false;
355 Объявляет — const FDateTime StartTime = FDateTime::Now();
357 Объявляет — const float Timeout = GetDefault<UCameraCalibrationSettings>()->GetCheckerboardDetectionTimeout();
360 Цикл с условием — while ((FDateTime::Now() - StartTime).GetSeconds() < Timeout)
362   Если (DetectionTask.IsValid() && DetectionTask.IsCompleted())
365     Записывает в DetectedCorners значение DetectionTask.GetResult()
366     Записывает в bCornersFound значение DetectedCorners.Num() > 0
367     Выходит из ближайшего цикла или switch — break;
372 Записывает в DetectionTask значение {}
374 Если (!bCornersFound || DetectedCorners.IsEmpty())
376   Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("NoCheckerboardError", "Failed to detect a {0}x{1} checkerboard in the image."), Checkerboard->NumCornerCols, Checkerboard->NumCornerRows);
377   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, ErrorMessage, ErrorTitle)
378   Возвращает false
381 Перебор — for (const FVector2f& Corner : DetectedCorners)
383   Вызывает OutRow->ImagePoints.Points.Add(FVector2D(Corner))
387 Объявляет — const FVector TopLeft = Checkerboard->TopLeft->GetComponentLocation();
388 Объявляет — const FVector TopRight = Checkerboard->TopRight->GetComponentLocation();
389 Объявляет — const FVector BottomLeft = Checkerboard->BottomLeft->GetComponentLocation();
391 Объявляет — const FVector RightVector = TopRight - TopLeft;
392 Объявляет — const FVector DownVector = BottomLeft - TopLeft;
394 Объявляет — const float HorizontalStep = (Checkerboard->NumCornerCols > 1) ? (1.0f / (Checkerboard->NumCornerCols - 1)) : 0.0f;
395 Объявляет — const float VerticalStep = (Checkerboard->NumCornerRows > 1) ? (1.0f / (Checkerboard->NumCornerRows - 1)) : 0.0f;
397 Цикл — for (int32 RowIdx = 0; RowIdx < Checkerboard->NumCornerRows; ++RowIdx)
399   Цикл — for (int32 ColIdx = 0; ColIdx < Checkerboard->NumCornerCols; ++ColIdx)
401     Объявляет — const FVector PointLocation = TopLeft + (RightVector * ColIdx * HorizontalStep) + (DownVector * RowIdx * VerticalStep);
402     Вызывает OutRow->ObjectPoints.Points.Add(PointLocation)
407 Объявляет — TArray<FVector2D> CameraFeedAdjustedCorners = OutRow->ImagePoints.Points;
408 Объявляет — const FIntPoint OverlayTextureSize = FIntPoint(OverlayTexture->GetSizeX(), OverlayTexture->GetSizeY());
409 Вызывает RescalePoints(CameraFeedAdjustedCorners, OverlayTextureSize, Size)
411 Вызывает FOpenCVHelper::DrawCheckerboardCorners(CameraFeedAdjustedCorners, OutRow->CheckerboardDimensions, OverlayTexture)
413 Вызывает OutRow->TargetPose.SetLocation(TopLeft)
415 Объявляет — FRotator BoardRotation = FRotationMatrix::MakeFromYZ(TopRight - TopLeft, TopLeft - BottomLeft).Rotator();
416 Вызывает OutRow->TargetPose.SetRotation(BoardRotation.Quaternion())
418 Возвращает true
```

<a id="sym-851648"></a>

## ULensDistortionTool::DetectCheckerboardPattern::__anond9a0914a0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 346 · function

```
ULensDistortionTool::DetectCheckerboardPattern::__anond9a0914a0102()
```

Лямбда AST · строки 346–350

```
345 Захват лямбды — [Pixels, Size, RegionOfInterest, CheckerboardDimensions]
347 Объявляет — TArray<FVector2f> Corners;
348 Вызывает FOpenCVHelper::IdentifyCheckerboard(Pixels, Size, RegionOfInterest, CheckerboardDimensions, Corners)
349 Возвращает Corners
```

<a id="sym-851649"></a>

## ULensDistortionTool::DetectArucoPattern

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 421 · function

```
bool ULensDistortionTool::DetectArucoPattern(TArray<FColor> & Pixels,FIntPoint Size,TSharedPtr<FCalibrationRow> OutRow)
```

AST · строки 421–494

```
423 Объявляет — const FText ErrorTitle = LOCTEXT("CaptureError", "Capture Error");
426 Объявляет — AActor* CalibratorActor = CaptureSettings.Calibrator.Get();
427 Если (!CalibratorActor)
429   Объявляет — const FText ErrorMessage = LOCTEXT("NoCalibratorError", "Please select a valid calibrator actor.");
430   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, ErrorMessage, ErrorTitle)
431   Возвращает false
434 Объявляет — EArucoDictionary Dictionary = UE::CameraCalibration::Private::GetArucoDictionaryForCalibrator(CalibratorActor);
435 Если (Dictionary == EArucoDictionary::None)
437   Объявляет — const FText ErrorMessage = LOCTEXT("NoArucoDictionaryError", "The calibration components of the selected calibrator do not specify a valid Aruco dictionary.");
438   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, ErrorMessage, ErrorTitle)
439   Возвращает false
443 Объявляет — TArray<FArucoMarker> IdentifiedMarkers;
444 Объявляет — bool bResult = FOpenCVHelper::IdentifyArucoMarkers(Pixels, Size, Dictionary, IdentifiedMarkers);
446 Если (!bResult || IdentifiedMarkers.IsEmpty())
448   Объявляет — const FText ErrorMessage = LOCTEXT("NoArucoMarkersFoundError", "Failed to detect any aruco markers in the image belonging to the dictionary of the selected calibrator.");
449   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, ErrorMessage, ErrorTitle)
450   Возвращает false
454 Объявляет — TArray<FArucoCalibrationPoint> ArucoCalibrationPoints;
455 Вызывает ArucoCalibrationPoints.Reserve(IdentifiedMarkers.Num())
457 Вызывает UpdateCalibrationComponents()
459 Перебор — for (const FArucoMarker& Marker : IdentifiedMarkers)
461   Объявляет — FArucoCalibrationPoint ArucoCalibrationPoint;
462   Если (UE::CameraCalibration::Private::FindArucoCalibrationPoint(CalibrationComponents, Dictionary, Marker, ArucoCalibrationPoint))
464     Вызывает ArucoCalibrationPoints.Add(ArucoCalibrationPoint)
468 Если (ArucoCalibrationPoints.Num() > 0)
470   Перебор — for (const FArucoCalibrationPoint& Marker : ArucoCalibrationPoints)
472     Цикл — for (int32 CornerIndex = 0; CornerIndex < 4; ++CornerIndex)
474       Вызывает OutRow->ObjectPoints.Points.Add(Marker.Corners3D[CornerIndex])
475       Вызывает OutRow->ImagePoints.Points.Add(FVector2D(Marker.Corners2D[CornerIndex]))
479   Объявляет — FArucoCalibrationPoint& FirstAruco = ArucoCalibrationPoints[0];
481   Объявляет — FVector TopLeft = FirstAruco.Corners3D[0];
482   Объявляет — FVector TopRight = FirstAruco.Corners3D[1];
483   Объявляет — FVector BottomLeft = FirstAruco.Corners3D[3];
485   Вызывает OutRow->TargetPose.SetLocation(TopLeft)
487   Объявляет — FRotator FirstMarkerRotation = FRotationMatrix::MakeFromYZ(TopRight - TopLeft, TopLeft - BottomLeft).Rotator();
488   Вызывает OutRow->TargetPose.SetRotation(FirstMarkerRotation.Quaternion())
491 Вызывает FOpenCVHelper::DrawArucoMarkers(IdentifiedMarkers, OverlayTexture)
493 Возвращает true
```

<a id="sym-851650"></a>

## ULensDistortionTool::DetectCharucoPattern

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 496 · function

```
bool ULensDistortionTool::DetectCharucoPattern(TArray<FColor> & Pixels,FIntPoint Size,FIntRect RegionOfInterest,TSharedPtr<FCalibrationRow> OutRow)
```

AST · строки 496–658

```
498 Объявляет — const FText ErrorTitle = LOCTEXT("CaptureError", "Capture Error");
500 Объявляет — AActor* CalibratorActor = CaptureSettings.Calibrator.Get();
501 Если (!CalibratorActor)
503   Объявляет — const FText ErrorMessage = LOCTEXT("NoCalibratorError", "Please select a valid calibrator actor.");
504   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, ErrorMessage, ErrorTitle)
505   Возвращает false
508 Объявляет — ACameraCalibrationCharucoBoard* CharucoBoard = Cast<ACameraCalibrationCharucoBoard>(CalibratorActor);
509 Если (!CharucoBoard)
511   Объявляет — const FText ErrorMessage = LOCTEXT("NoCharucoBoardError", "The selected calibrator is not a Charuco board.");
512   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, ErrorMessage, ErrorTitle)
513   Возвращает false
518 Объявляет — FCharucoBoardConfig BoardConfig;
520 Записывает в BoardConfig.SquaresX значение CharucoBoard->NumCornerCols + 1
521 Записывает в BoardConfig.SquaresY значение CharucoBoard->NumCornerRows + 1
522 Записывает в BoardConfig.SquareSize значение CharucoBoard->SquareSideLength
523 Записывает в BoardConfig.MarkerSize значение CharucoBoard->SquareSideLength * CharucoBoard->MarkerSizeRatio
524 Записывает в BoardConfig.Dictionary значение UE::CameraCalibration::Private::ShadowToOpenCV(CharucoBoard->ArucoDictionary)
528 Объявляет — TArray<FColor> ProcessedPixels;
529 Объявляет — FIntPoint ProcessedSize;
530 Объявляет — FVector2D ROIOffset(0, 0);
532 Если (!RegionOfInterest.IsEmpty() && RegionOfInterest != FIntRect(FIntPoint(0), Size))
536   Объявляет — const int32 ROIWidth = RegionOfInterest.Width();
537   Объявляет — const int32 ROIHeight = RegionOfInterest.Height();
539   Вызывает ProcessedPixels.Reserve(ROIWidth * ROIHeight)
541   Цикл — for (int32 Y = RegionOfInterest.Min.Y; Y < RegionOfInterest.Max.Y; ++Y)
543     Цикл — for (int32 X = RegionOfInterest.Min.X; X < RegionOfInterest.Max.X; ++X)
545       Если (X >= 0 && X < Size.X && Y >= 0 && Y < Size.Y)
547         Вызывает ProcessedPixels.Add(Pixels[Y * Size.X + X])
549       Иначе
551         Вызывает ProcessedPixels.Add(FColor::Black)
556   Записывает в ProcessedSize значение FIntPoint(ROIWidth, ROIHeight)
557   Записывает в ROIOffset значение FVector2D(RegionOfInterest.Min.X, RegionOfInterest.Min.Y)
559 Иначе
562   Записывает в ProcessedPixels значение Pixels
563   Записывает в ProcessedSize значение Size
567 Объявляет — FCharucoCorners DetectedCorners;
568 Объявляет — bool bResult = FOpenCVHelper::IdentifyCharucoCorners(ProcessedPixels, ProcessedSize, BoardConfig, DetectedCorners);
571 Если (bResult && ROIOffset != FVector2D::ZeroVector)
573   Перебор — for (FVector2f& Corner : DetectedCorners.Corners)
575     Обновляет Corner.X операцией += с ROIOffset.X
576     Обновляет Corner.Y операцией += с ROIOffset.Y
578   Перебор — for (FArucoMarker& Marker : DetectedCorners.Markers)
580     Цикл — for (int32 CornerIdx = 0; CornerIdx < 4; ++CornerIdx)
582       Обновляет Marker.Corners[CornerIdx].X операцией += с ROIOffset.X
583       Обновляет Marker.Corners[CornerIdx].Y операцией += с ROIOffset.Y
588 Если (!bResult || DetectedCorners.Corners.IsEmpty())
590   Объявляет — const FText ErrorMessage = FText::FromString(FString::Printf(TEXT( "Failed to detect Charuco corners in the image. " "Make sure the board is clearly visible and well-lit. " "Expected board: %dx%d squares with ArUco dictionary %s"), BoardConfig.SquaresX, BoardConfig.SquaresY, *UEnum::GetValueAsString(BoardConfig.Dictionary) ));
598   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, ErrorMessage, ErrorTitle)
600   Возвращает false
607 Если (DetectedCorners.Corners.Num() != DetectedCorners.CornerIds.Num())
609   Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("CornerDataMismatchError", "Charuco detection data is corrupted: {0} corners but {1} corner IDs. Data integrity check failed."), DetectedCorners.Corners.Num(), DetectedCorners.CornerIds.Num());
612   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, ErrorMessage, ErrorTitle)
613   Возвращает false
616 Цикл — for (int32 CornerIdx = 0; CornerIdx < DetectedCorners.Corners.Num(); ++CornerIdx)
618   Объявляет — int32 CornerId = DetectedCorners.CornerIds[CornerIdx];
619   Объявляет — FVector2f ImageCorner = DetectedCorners.Corners[CornerIdx];
622   Объявляет — FVector WorldCorner = CharucoBoard->GetCornerPosition(CornerId);
624   Вызывает OutRow->ObjectPoints.Points.Add(WorldCorner)
625   Вызывает OutRow->ImagePoints.Points.Add(FVector2D(ImageCorner.X, ImageCorner.Y))
629 Записывает в OutRow->TargetPose значение CharucoBoard->GetActorTransform()
632 Если (OverlayTexture)
634   Объявляет — const FIntPoint OverlayTextureSize = FIntPoint(OverlayTexture->GetSizeX(), OverlayTexture->GetSizeY());
635   Объявляет — const FVector2D TopLeftCorner = (OverlayTextureSize - Size) / 2.0f;
638   Объявляет — FCharucoCorners RescaledCorners = DetectedCorners;
639   Перебор — for (FVector2f& Corner : RescaledCorners.Corners)
641     Обновляет Corner.X операцией += с TopLeftCorner.X
642     Обновляет Corner.Y операцией += с TopLeftCorner.Y
644   Перебор — for (FArucoMarker& Marker : RescaledCorners.Markers)
646     Цикл — for (int32 CornerIdx = 0; CornerIdx < 4; ++CornerIdx)
648       Обновляет Marker.Corners[CornerIdx].X операцией += с TopLeftCorner.X
649       Обновляет Marker.Corners[CornerIdx].Y операцией += с TopLeftCorner.Y
654   Вызывает FOpenCVHelper::DrawCharucoCorners(RescaledCorners, OverlayTexture)
657 Возвращает true
```

<a id="sym-851651"></a>

## ULensDistortionTool::DetectPoint

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 660 · function

```
bool ULensDistortionTool::DetectPoint(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TSharedPtr<FCalibrationRow> OutRow)
```

AST · строки 660–707

```
662 Объявляет — TSharedPtr<FCameraCalibrationStepsController> StepsController = WeakStepsController.Pin();
663 Если (!StepsController)
665   Возвращает false
670 Вызывает UpdateCalibrationComponents()
672 Если (CalibrationComponentIndex == 0)
674   Вызывает StepsController->Pause()
677   Вызывает CachedComponentLocations.Reset()
678   Перебор — for (TWeakObjectPtr<UCalibrationPointComponent> Component : CalibrationComponents)
680     Вызывает CachedComponentLocations.Add(Component->GetComponentLocation())
685 Объявляет — FVector2f NormalizedClickPosition;
686 Если (!StepsController->CalculateNormalizedMouseClickPosition(MyGeometry, MouseEvent, NormalizedClickPosition, ESimulcamViewportPortion::CameraFeed))
688   Возвращает false
691 Объявляет — const FIntPoint ImageSize = StepsController->GetCameraFeedSize();
692 Объявляет — const FVector2D ImagePoint = FVector2D(NormalizedClickPosition * ImageSize);
694 Вызывает OutRow->ImagePoints.Points.Add(ImagePoint)
696 Вызывает OutRow->ObjectPoints.Points.Add(CachedComponentLocations[CalibrationComponentIndex])
699 Вызывает SetComponentIndex(CalibrationComponentIndex + 1)
701 Если (CalibrationComponentIndex == 0)
703   Вызывает StepsController->Play()
706 Возвращает true
```

<a id="sym-851652"></a>

## ULensDistortionTool::CalibrateLens

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 709 · function

```
void ULensDistortionTool::CalibrateLens()
```

AST · строки 709–880

```
711 Объявляет — TSharedPtr<FCameraCalibrationStepsController> StepsController = WeakStepsController.Pin();
712 Если (!StepsController)
714   Завершает вызов без значения
717 Объявляет — ULensFile* LensFile = StepsController->GetLensFile();
718 Если (!LensFile)
720   Завершает вызов без значения
723 Объявляет — const FText TitleError = LOCTEXT("CalibrationErrorTitle", "Calibration Error");
725 Если (Dataset.CalibrationRows.Num() < 1)
727   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("EmptyDatasetError", "The calibration dataset is empty. Please select a valid dataset or capture a new one before calibrating."), TitleError)
728   Завершает вызов без значения
731 Объявляет — const float PhysicalSensorWidth = StepsController->GetLensFileEvaluationInputs().Filmback.SensorWidth;
732 Объявляет — const float PixelAspect = LensFile->LensInfo.SqueezeFactor;
734 Объявляет — const float DesqueezedSensorWidth = PhysicalSensorWidth * PixelAspect;
736 Если (FMath::IsNearlyZero(DesqueezedSensorWidth))
738   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("InvalidSensorWidthError", "The sensor width and squeeze factor in the camera settings must both be greater than zero. Please enter a valid value."), TitleError)
739   Завершает вызов без значения
742 Если (!SolverSettings.FocalLengthGuess.IsSet() || FMath::IsNearlyZero(SolverSettings.FocalLengthGuess.GetValue()))
744   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("InvalidFocalLengthError", "Please enter a valid estimate for the focal length of the lens (in mm)."), TitleError)
745   Завершает вызов без значения
748 Вызывает UE::LensDistortionToolAnalytics::RecordEvent(CaptureSettings, SolverSettings, Dataset.CalibrationRows.Num())
750 Объявляет — const FIntPoint ImageSize = LensFile->CameraFeedInfo.GetDimensions();
752 Объявляет — const double FocalLengthEstimateValue = SolverSettings.FocalLengthGuess.GetValue();
753 Объявляет — const double Fx = (FocalLengthEstimateValue / DesqueezedSensorWidth) * ImageSize.X;
756 Объявляет — FVector2D FocalLength = FVector2D(Fx);
757 Объявляет — FVector2D ImageCenter = FVector2D((ImageSize.X - 1) * 0.5, (ImageSize.Y - 1) * 0.5);
759 Объявляет — TArray<FObjectPoints> Samples3d;
760 Вызывает Samples3d.Reserve(Dataset.CalibrationRows.Num())
762 Объявляет — TArray<FImagePoints> Samples2d;
763 Вызывает Samples2d.Reserve(Dataset.CalibrationRows.Num())
765 Объявляет — TArray<FTransform> CameraPoses;
766 Вызывает CameraPoses.Reserve(Dataset.CalibrationRows.Num())
768 Объявляет — TArray<FTransform> TargetPoses;
769 Вызывает TargetPoses.Reserve(Dataset.CalibrationRows.Num())
772 Перебор — for (const TSharedPtr<FCalibrationRow>& Row : Dataset.CalibrationRows)
774   Вызывает Samples3d.Add(Row->ObjectPoints)
775   Вызывает Samples2d.Add(Row->ImagePoints)
776   Вызывает CameraPoses.Add(Row->CameraPose)
777   Вызывает TargetPoses.Add(Row->TargetPose)
780 Объявляет — ECalibrationFlags SolverFlags = ECalibrationFlags::None;
781 Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::UseIntrinsicGuess)
783 Если (CaptureSettings.bIsCameraTracked)
785   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::UseExtrinsicGuess)
787 Иначе
787   Если (CaptureSettings.CalibrationPattern == ECalibrationPattern::Checkerboard)
789     Вызывает GenerateDummyCheckerboardPoints(Samples3d, Dataset.CalibrationRows.Num(), Dataset.CalibrationRows[0]->CheckerboardDimensions)
791   Иначе
791     Если (CaptureSettings.CalibrationPattern == ECalibrationPattern::Charuco)
794       Если (CVarCharucoUseLocalSpaceObjectPoints.GetValueOnGameThread())
796         Вызывает GenerateObjectPointsInLocalSpace(Samples3d)
800 Если (CaptureSettings.bIsCalibratorTracked && CaptureSettings.CalibrationPattern != ECalibrationPattern::Points)
802   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::SolveTargetOffset)
805 Если (CaptureSettings.bIsCameraTracked && CaptureSettings.bIsCalibratorTracked)
807   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::GroupCameraPoses)
810 Если (SolverSettings.bFixFocalLength)
812   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixFocalLength)
815 Если (SolverSettings.bFixImageCenter)
817   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixPrincipalPoint)
820 Если (SolverSettings.bFixDistortion)
822   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixDistortion)
825 Объявляет — const FLensFileEvaluationInputs LensFileEvalInputs = StepsController->GetLensFileEvaluationInputs();
827 Объявляет — FDistortionInfo DistortionGuess;
828 Вызывает LensFile->EvaluateDistortionParameters(LensFileEvalInputs.Focus, LensFileEvalInputs.Zoom, DistortionGuess)
830 Объявляет — const TSubclassOf<ULensModel> Model = LensFile->LensInfo.LensModel;
832 Записывает в Solver значение NewObject<ULensDistortionSolver>(GetTransientPackage(), SolverSettings.SolverClass)
834 Записывает в CalibrationTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [InSolver = this->Solver, Model, Samples3d, Samples2d, ImageSize, FocalLength, ImageCenter, DistortionGuess, CameraPoses, TargetPoses, PixelAspect, SolverFlags, LensFileEvalInputs]() mutable { FDistortionCalibrationResult Result; try { Result = InSolver->Solve( Samples3d, Samples2d, ImageSize, FocalLength, ImageCenter, DistortionGuess.Parameters, CameraPoses, TargetPoses, Model, PixelAspect, SolverFlags ); // CalibrateCamera() returns focal length and image center in pixels, but the result is expected to be normalized by the image size Result.FocalLength.FxFy = Result.FocalLength.FxFy / ImageSize; Result.ImageCenter.PrincipalPoint = Result.ImageCenter.PrincipalPoint / ImageSize; // FZ inputs to LUT Result.EvaluatedFocus = LensFileEvalInputs.Focus; Result.EvaluatedZoom = LensFileEvalInputs.Zoom; } catch (const std::exception& Exception) { Result.ErrorMessage = FText::FromString(FString::Printf(TEXT("Calibration solver reported the error: %s"), ANSI_TO_TCHAR(Exception.what()))); UE_LOGF(LogCameraCalibrationEditor, Error, "LensDistortionTool: Solver crashed with std::exception: %ls", ANSI_TO_TCHAR(Exception.what())); } catch (...) { Result.ErrorMessage = FText::FromString(TEXT("Calibration solver returned with an unspecified error")); UE_LOGF(LogCameraCalibrationEditor, Error, "LensDistortionTool: Solver crashed with unknown exception"); } return Result; })
876 Вызывает DistortionWidget->OpenProgressWindow()
879 Вызывает DistortionWidget->SetEnabled(false)
```

<a id="sym-851653"></a>

## ULensDistortionTool::CalibrateLens::__anond9a0914a0202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 835 · function

```
ULensDistortionTool::CalibrateLens::__anond9a0914a0202()
```

Лямбда AST · строки 835–874

```
834 Захват лямбды — [InSolver = this->Solver, Model, Samples3d, Samples2d, ImageSize, FocalLength, ImageCenter, DistortionGuess, CameraPoses, TargetPoses, PixelAspect, SolverFlags, LensFileEvalInputs]
836 Объявляет — FDistortionCalibrationResult Result;
838 Защищённый блок — try
840   Записывает в Result значение InSolver->Solve( Samples3d, Samples2d, ImageSize, FocalLength, ImageCenter, DistortionGuess.Parameters, CameraPoses, TargetPoses, Model, PixelAspect, SolverFlags )
855   Записывает в Result.FocalLength.FxFy значение Result.FocalLength.FxFy / ImageSize
856   Записывает в Result.ImageCenter.PrincipalPoint значение Result.ImageCenter.PrincipalPoint / ImageSize
859   Записывает в Result.EvaluatedFocus значение LensFileEvalInputs.Focus
860   Записывает в Result.EvaluatedZoom значение LensFileEvalInputs.Zoom
862   Обработчик исключения — catch (const std::exception& Exception)
864     Записывает в Result.ErrorMessage значение FText::FromString(FString::Printf(TEXT("Calibration solver reported the error: %s"), ANSI_TO_TCHAR(Exception.what())))
865     Вызывает UE_LOGF(LogCameraCalibrationEditor, Error, "LensDistortionTool: Solver crashed with std::exception: %ls", ANSI_TO_TCHAR(Exception.what()))
867   Обработчик исключения — catch (...)
869     Записывает в Result.ErrorMessage значение FText::FromString(TEXT("Calibration solver returned with an unspecified error"))
870     Вызывает UE_LOGF(LogCameraCalibrationEditor, Error, "LensDistortionTool: Solver crashed with unknown exception")
873 Возвращает Result
```

<a id="sym-851654"></a>

## ULensDistortionTool::SaveCalibrationResult

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 882 · function

```
void ULensDistortionTool::SaveCalibrationResult()
```

AST · строки 882–954

```
884 Объявляет — TSharedPtr<FCameraCalibrationStepsController> StepsController = WeakStepsController.Pin();
885 Если (!StepsController)
887   Завершает вызов без значения
890 Объявляет — ULensFile* LensFile = StepsController->GetLensFile();
891 Если (!LensFile)
893   Завершает вызов без значения
897 Если (!CalibrationResult.STMap.DistortionMap && !CalibrationResult.STMapFullPath.IsEmpty())
899   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
901   Объявляет — TArray<FString> TextureFileNames;
902   Вызывает TextureFileNames.Add(CalibrationResult.STMapFullPath)
903   Объявляет — TArray<UObject*> ImportedImages = AssetToolsModule.Get().ImportAssets(TextureFileNames, FPaths::ProjectContentDir());
905   Записывает в CalibrationResult.STMap.DistortionMap значение (ImportedImages.Num() > 0) ? Cast<UTexture>(ImportedImages[0]) : nullptr
911 Если (CalibrationResult.Parameters.Parameters.Num() > 0)
913   Если (LensFile->DataMode != ELensDataMode::Parameters)
915     Записывает в LensFile->DataMode значение ELensDataMode::Parameters
916     Вызывает UE_LOGF(LogCameraCalibrationEditor, Log, "The LensFile's data mode was set to ST Map, but the latest calibration result returned distortion parameters. Data mode will change to Parameters.")
919   Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveCurrentDistortionData", "Save Calibrated Distortion to Lens Asset"));
920   Вызывает LensFile->Modify()
922   Вызывает LensFile->AddDistortionPoint(CalibrationResult.EvaluatedFocus, CalibrationResult.EvaluatedZoom, CalibrationResult.Parameters, CalibrationResult.FocalLength)
923   Вызывает LensFile->AddImageCenterPoint(CalibrationResult.EvaluatedFocus, CalibrationResult.EvaluatedZoom, CalibrationResult.ImageCenter)
925 Иначе
925   Если (CalibrationResult.STMap.DistortionMap)
927     Если (LensFile->DataMode != ELensDataMode::STMap)
929       Записывает в LensFile->DataMode значение ELensDataMode::STMap
930       Вызывает UE_LOGF(LogCameraCalibrationEditor, Log, "The LensFile's data mode was set to Parameters, but the latest calibration result returned an ST Map. Data mode will change to ST Map.")
933     Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveCurrentDistortionData", "Save Calibrated Distortion to Lens Asset"));
934     Вызывает LensFile->Modify()
936     Вызывает LensFile->AddSTMapPoint(CalibrationResult.EvaluatedFocus, CalibrationResult.EvaluatedZoom, CalibrationResult.STMap)
937     Вызывает LensFile->AddFocalLengthPoint(CalibrationResult.EvaluatedFocus, CalibrationResult.EvaluatedZoom, CalibrationResult.FocalLength)
938     Вызывает LensFile->AddImageCenterPoint(CalibrationResult.EvaluatedFocus, CalibrationResult.EvaluatedZoom, CalibrationResult.ImageCenter)
942 Если (SolverSettings.bSolveNodalOffset && CaptureSettings.bIsCalibratorTracked && CaptureSettings.bIsCameraTracked)
944   Если (!CalibrationResult.NodalOffset.LocationOffset.Equals(FVector::ZeroVector) || !CalibrationResult.NodalOffset.RotationOffset.Equals(FQuat::Identity))
946     Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveNodalOffsetResult", "Save Calibrated Nodal Offset to Lens Asset"));
947     Вызывает LensFile->Modify()
949     Вызывает LensFile->AddNodalOffsetPoint(CalibrationResult.EvaluatedFocus, CalibrationResult.EvaluatedZoom, CalibrationResult.NodalOffset)
953 Вызывает ClearCalibrationRows()
```

<a id="sym-851655"></a>

## ULensDistortionTool::CancelCalibration

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 956 · function

```
void ULensDistortionTool::CancelCalibration()
```

AST · строки 956–962

```
958 Если (Solver)
960   Вызывает Solver->Cancel()
```

<a id="sym-851656"></a>

## ULensDistortionTool::GetCalibrationStatus

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 964 · function

```
bool ULensDistortionTool::GetCalibrationStatus(FText & StatusText) const
```

AST · строки 964–971

```
966 Если (Solver)
968   Возвращает Solver->GetStatusText(StatusText)
970 Возвращает false
```

<a id="sym-851657"></a>

## ULensDistortionTool::SetCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 973 · function

```
void ULensDistortionTool::SetCalibrator(AActor * InCalibrator)
```

AST · строки 973–989

```
975 Записывает в CaptureSettings.Calibrator значение InCalibrator
977 Если (!InCalibrator)
979   Завершает вызов без значения
982 Вызывает CalibrationComponents.Reset()
983 Вызывает UpdateCalibrationComponents()
986 Вызывает SetComponentIndex(0)
988 Вызывает CachedComponentLocations.Reserve(CalibrationComponents.Num())
```

<a id="sym-851658"></a>

## ULensDistortionTool::UpdateCalibrationComponents

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 991 · function

```
void ULensDistortionTool::UpdateCalibrationComponents()
```

AST · строки 991–1025

```
993 Объявляет — bool bNeedsUpdate = false;
995 Перебор — for (TWeakObjectPtr<UCalibrationPointComponent> Component : CalibrationComponents)
997   Если (!Component.IsValid())
999     Записывает в bNeedsUpdate значение true
1000     Выходит из ближайшего цикла или switch — break;
1004 Если (CalibrationComponents.IsEmpty())
1006   Записывает в bNeedsUpdate значение true
1009 Если (bNeedsUpdate && CaptureSettings.Calibrator.IsValid())
1012   Объявляет — TArray<UCalibrationPointComponent*> CalibrationPoints;
1013   Вызывает CaptureSettings.Calibrator->GetComponents(CalibrationPoints)
1016   Вызывает CalibrationComponents.Reset()
1017   Перебор — for (UCalibrationPointComponent* CalibrationPoint : CalibrationPoints)
1019     Если (CalibrationPoint && CalibrationPoint->GetAttachParent())
1021       Вызывает CalibrationComponents.Add(CalibrationPoint)
```

<a id="sym-851659"></a>

## ULensDistortionTool::ClearCalibrationRows

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1027 · function

```
void ULensDistortionTool::ClearCalibrationRows()
```

AST · строки 1027–1043

```
1029 Вызывает Dataset.CalibrationRows.Empty()
1031 Если (DistortionWidget)
1033   Вызывает DistortionWidget->RefreshListView()
1037 Вызывает SetComponentIndex(0)
1039 Вызывает RefreshCoverage()
1042 Вызывает EndCalibrationSession()
```

<a id="sym-851660"></a>

## ULensDistortionTool::SetComponentIndex

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1045 · function

```
void ULensDistortionTool::SetComponentIndex(int32 Index)
```

AST · строки 1045–1061

```
1047 Записывает в CalibrationComponentIndex значение Index
1050 Если (CalibrationComponentIndex == CalibrationComponents.Num())
1052   Записывает в CalibrationComponentIndex значение 0
1055 Вызывает UpdateCalibrationComponents()
1057 Если (CalibrationComponents.IsValidIndex(CalibrationComponentIndex))
1059   Записывает в CaptureSettings.NextPoint значение FText::FromString(CalibrationComponents[CalibrationComponentIndex]->GetName())
```

<a id="sym-851661"></a>

## ULensDistortionTool::RefreshCoverage

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1063 · function

```
void ULensDistortionTool::RefreshCoverage()
```

AST · строки 1063–1086

```
1065 Вызывает UE::CameraCalibration::Private::ClearTexture(OverlayTexture)
1067 Перебор — for (const TSharedPtr<FCalibrationRow>& Row : Dataset.CalibrationRows)
1069   Если (Row->Pattern == ECalibrationPattern::Checkerboard)
1071     Объявляет — TArray<FVector2D> CameraFeedAdjustedCorners = Row->ImagePoints.Points;
1072     Объявляет — const FIntPoint OverlayTextureSize = FIntPoint(OverlayTexture->GetSizeX(), OverlayTexture->GetSizeY());
1073     Объявляет — const FIntPoint ImageSize = FIntPoint(Row->MediaImage.SizeX, Row->MediaImage.SizeY);
1074     Вызывает RescalePoints(CameraFeedAdjustedCorners, OverlayTextureSize, ImageSize)
1076     Вызывает FOpenCVHelper::DrawCheckerboardCorners(CameraFeedAdjustedCorners, Row->CheckerboardDimensions, OverlayTexture)
1082 Если (OverlayTexture)
1084   Вызывает OverlayMID->SetTextureParameterValue(FName(TEXT("CoverageTexture")), OverlayTexture)
```

<a id="sym-851662"></a>

## ULensDistortionTool::RescalePoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1088 · function

```
void ULensDistortionTool::RescalePoints(TArray<FVector2D> & Points,FIntPoint DebugTextureSize,FIntPoint CameraFeedSize)
```

AST · строки 1088–1098

```
1092 Объявляет — const FVector2D TopLeftCorner = (DebugTextureSize - CameraFeedSize) / 2.0f;
1094 Перебор — for (FVector2D& Point : Points)
1096   Обновляет Point операцией += с TopLeftCorner
```

<a id="sym-851663"></a>

## ULensDistortionTool::GenerateDummyCheckerboardPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1100 · function

```
void ULensDistortionTool::GenerateDummyCheckerboardPoints(TArray<FObjectPoints> & Samples3d,int32 NumImages,FIntPoint CheckerboardDimensions)
```

AST · строки 1100–1120

```
1106 Вызывает Samples3d.Empty()
1107 Цикл — for (int32 ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
1109   Объявляет — FObjectPoints Points3d;
1110   Цикл — for (int32 RowIdx = 0; RowIdx < CheckerboardDimensions.Y; ++RowIdx)
1112     Цикл — for (int32 ColIdx = 0; ColIdx < CheckerboardDimensions.X; ++ColIdx)
1114       Вызывает Points3d.Points.Add(FVector(0, ColIdx, -RowIdx))
1118   Вызывает Samples3d.Add(Points3d)
```

<a id="sym-851664"></a>

## ULensDistortionTool::GenerateObjectPointsInLocalSpace

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1122 · function

```
void ULensDistortionTool::GenerateObjectPointsInLocalSpace(TArray<FObjectPoints> & Samples3d)
```

AST · строки 1122–1145

```
1124 Вызывает Samples3d.Empty()
1126 Перебор — for (const TSharedPtr<FCalibrationRow>& Row : Dataset.CalibrationRows)
1128   Объявляет — FObjectPoints Points3d;
1131   Объявляет — const FTransform InverseTargetPose = Row->TargetPose.Inverse();
1133   Цикл — for (int32 PointIdx = 0; PointIdx < Row->ObjectPoints.Points.Num(); ++PointIdx)
1135     Объявляет — const FVector& WorldPoint = Row->ObjectPoints.Points[PointIdx];
1138     Объявляет — const FVector LocalPoint = InverseTargetPose.TransformPosition(WorldPoint);
1140     Вызывает Points3d.Points.Add(LocalPoint)
1143   Вызывает Samples3d.Add(Points3d)
```

<a id="sym-851665"></a>

## ULensDistortionTool::DependsOnStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1147 · function

```
bool ULensDistortionTool::DependsOnStep(UCameraCalibrationStep * Step) const
```

AST · строки 1147–1150

```
1149 Возвращает Cast<ULensInfoStep>(Step) != nullptr
```

<a id="sym-851666"></a>

## ULensDistortionTool::Activate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1152 · function

```
void ULensDistortionTool::Activate()
```

Выполняет присваивание bIsActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1152–1155

```
1154 Записывает в bIsActive значение true
```

<a id="sym-851667"></a>

## ULensDistortionTool::Deactivate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1157 · function

```
void ULensDistortionTool::Deactivate()
```

Выполняет присваивание bIsActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1157–1160

```
1159 Записывает в bIsActive значение false
```

<a id="sym-851668"></a>

## ULensDistortionTool::IsActive

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1162 · function

```
bool ULensDistortionTool::IsActive() const
```

AST · строки 1162–1165

```
1164 Возвращает bIsActive
```

<a id="sym-851669"></a>

## ULensDistortionTool::GetOverlayMID

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1167 · function

```
UMaterialInstanceDynamic * ULensDistortionTool::GetOverlayMID() const
```

AST · строки 1167–1170

```
1169 Возвращает OverlayMID
```

<a id="sym-851670"></a>

## ULensDistortionTool::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1172 · function

```
bool ULensDistortionTool::IsOverlayEnabled() const
```

AST · строки 1172–1175

```
1174 Возвращает CaptureSettings.bShowOverlay
```

<a id="sym-851671"></a>

## ULensDistortionTool::StartCalibrationSession

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1177 · function

```
void ULensDistortionTool::StartCalibrationSession()
```

AST · строки 1177–1184

```
1179 Если (!SessionInfo.bIsActive)
1181   Записывает в SessionInfo.bIsActive значение true
1182   Записывает в SessionInfo.StartTime значение FDateTime::Now()
```

<a id="sym-851672"></a>

## ULensDistortionTool::EndCalibrationSession

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1186 · function

```
void ULensDistortionTool::EndCalibrationSession()
```

AST · строки 1186–1193

```
1188 Если (SessionInfo.bIsActive)
1190   Записывает в SessionInfo.bIsActive значение false
1191   Записывает в SessionInfo.RowIndex значение -1
```

<a id="sym-851673"></a>

## ULensDistortionTool::AdvanceSessionRowIndex

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1195 · function

```
uint32 ULensDistortionTool::AdvanceSessionRowIndex()
```

AST · строки 1195–1199

```
1197 Обновляет SessionInfo.RowIndex операцией += с 1
1198 Возвращает SessionInfo.RowIndex
```

<a id="sym-851674"></a>

## ULensDistortionTool::GetSessionSaveDir

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1201 · function

```
FString ULensDistortionTool::GetSessionSaveDir() const
```

AST · строки 1201–1212

```
1203 Объявляет — using namespace UE::CameraCalibration::Private;
1205 Объявляет — const FString SessionDateString = SessionInfo.StartTime.ToString(TEXT("%Y-%m-%d"));
1206 Объявляет — const FString SessionTimeString = SessionInfo.StartTime.ToString(TEXT("%H-%M-%S"));
1207 Объявляет — const FString DatasetDir = SessionTimeString;
1209 Объявляет — const FString ProjectSaveDir = FPaths::ProjectSavedDir() / TEXT("CameraCalibration") / TEXT("LensDistortion");
1211 Возвращает ProjectSaveDir / SessionDateString / DatasetDir
```

<a id="sym-851675"></a>

## ULensDistortionTool::GetRowFilename

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1214 · function

```
FString ULensDistortionTool::GetRowFilename(int32 RowIndex) const
```

AST · строки 1214–1218

```
1216 Объявляет — const FString RowNumString = TEXT("Row") + FString::FromInt(RowIndex) + TEXT("-");
1217 Возвращает RowNumString
```

<a id="sym-851676"></a>

## ULensDistortionTool::DeleteExportedRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1220 · function

```
void ULensDistortionTool::DeleteExportedRow(const int32 & RowIndex) const
```

AST · строки 1220–1244

```
1222 Если (!GetDefault<UCameraCalibrationSettings>()->IsCalibrationDatasetImportExportEnabled())
1224   Завершает вызов без значения
1228 Объявляет — const FString PathName = GetSessionSaveDir();
1229 Объявляет — TArray<FString> FoundFiles;
1230 Вызывает IFileManager::Get().FindFiles(FoundFiles, *PathName)
1232 Объявляет — const FString RowNumString = GetRowFilename(RowIndex);
1235 Перебор — for (const FString& File : FoundFiles)
1237   Если (File.Contains(RowNumString))
1239     Объявляет — const FString FullPath = PathName / File;
1240     Вызывает IFileManager::Get().Delete(*FullPath)
1241     Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Lens Distortion Tool removed calibration dataset file: %ls", *FullPath)
```

<a id="sym-851677"></a>

## ULensDistortionTool::ImportCalibrationDataset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1246 · function

```
void ULensDistortionTool::ImportCalibrationDataset()
```

AST · строки 1246–1416

```
1248 Объявляет — using namespace UE::CameraCalibration::Private;
1250 Если (!GetDefault<UCameraCalibrationSettings>()->IsCalibrationDatasetImportExportEnabled())
1252   Завершает вызов без значения
1256 Если (Dataset.CalibrationRows.Num() > 0)
1258   Объявляет — const FText ConfirmationMessage = LOCTEXT( "ImportDatasetConfirmationMessage", "There are existing calibration rows which will be removed during the import process. Do you want to proceed with the import?");
1262   Если (FMessageDialog::Open(EAppMsgType::YesNo, ConfirmationMessage) == EAppReturnType::No)
1264     Завершает вызов без значения
1269 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1270 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
1271 Объявляет — const FString Title = TEXT("Import Camera Calibration Dataset");
1272 Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir() / TEXT("CameraCalibration") / TEXT("LensDistortion");
1272 Операция — ;
1273 Объявляет — const FString DefaultFile = TEXT("");
1274 Объявляет — const FString FileTypes = TEXT("Camera Calibration Dataset|*.ucamcalib");
1275 Объявляет — const uint32 OpenFileFlags = 0;
1278 Объявляет — TArray<FString> SelectedFileNames;
1279 Объявляет — const bool bFileSelected = DesktopPlatform->OpenFileDialog(ParentWindowHandle, Title, DefaultPath, DefaultFile, FileTypes, OpenFileFlags, SelectedFileNames);
1282 Если (!bFileSelected || SelectedFileNames.Num() < 1)
1284   Завершает вызов без значения
1288 Объявляет — const FString SessionFileName = FPaths::GetCleanFilename(SelectedFileNames[0]);
1289 Объявляет — const FString SelectedDirectory = FPaths::GetPath(SelectedFileNames[0]);
1292 Объявляет — TArray<FString> FoundFiles;
1293 Объявляет — const FString FileExtension = TEXT(".json");
1294 Вызывает IFileManager::Get().FindFiles(FoundFiles, *SelectedDirectory, *FileExtension)
1297 Если (FoundFiles.Num() < 1)
1299   Объявляет — const FText ErrorMessage = LOCTEXT("NoJsonFilesFound", "The selected directory has no .json files to import.");
1300   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
1301   Завершает вызов без значения
1305 Объявляет — FDateTime ImportedSessionDateTime = FDateTime::Now();
1306 Объявляет — EDatasetVersion ImportedDatasetVersion = EDatasetVersion::Invalid;
1308 Объявляет — const FString SessionFile = SelectedDirectory / SessionFileName;
1311 Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*SessionFile)))
1313   Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(FileReader.Get());
1316   Объявляет — TSharedPtr<FJsonObject> JsonSessionData = MakeShared<FJsonObject>();
1317   Если (FJsonSerializer::Deserialize(JsonReader, JsonSessionData))
1320     Объявляет — FString SessionDateTimeString;
1321     Если (JsonSessionData->TryGetStringField(LensDistortionTool::SessionDateTimeField, SessionDateTimeString))
1323       Вызывает ensureMsgf(FDateTime::Parse(SessionDateTimeString, ImportedSessionDateTime), TEXT("Failed to parse imported session date and time"))
1325     Иначе
1327       Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Lens Distortion Tool failed to deserialize the date/time from the session file: %ls", *SessionFile)
1330     Объявляет — int32 Version = 0;
1331     Если (JsonSessionData->TryGetNumberField(LensDistortionTool::Version, Version))
1333       Записывает в ImportedDatasetVersion значение (EDatasetVersion)Version
1337     Если (ImportedDatasetVersion == EDatasetVersion::SeparateAlgoClasses)
1339       Объявляет — FString AlgoString;
1340       Если (JsonSessionData->TryGetStringField(TEXT("AlgoName"), AlgoString))
1342         Если (AlgoString.Contains(TEXT("Checkerboard"), ESearchCase::IgnoreCase))
1344           Записывает в CaptureSettings.CalibrationPattern значение ECalibrationPattern::Checkerboard
1346         Иначе
1346           Если (AlgoString.Contains(TEXT("Aruco"), ESearchCase::IgnoreCase))
1348             Записывает в CaptureSettings.CalibrationPattern значение ECalibrationPattern::Aruco
1350           Иначе
1350             Если (AlgoString.Contains(TEXT("Points"), ESearchCase::IgnoreCase))
1352               Записывает в CaptureSettings.CalibrationPattern значение ECalibrationPattern::Points
1357   Иначе
1359     Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Lens Distortion Tool failed to deserialize dataset session file: %ls", *SessionFile)
1364 Вызывает Dataset.CalibrationRows.Empty()
1367 Объявляет — int32 MaxRowIndex = -1;
1369 Перебор — for (const FString& File : FoundFiles)
1371   Объявляет — const FString JsonFileName = SelectedDirectory / File;
1372   Объявляет — const FString ImageFileName = JsonFileName.Replace(TEXT(".json"), TEXT(".png"));
1375   Объявляет — FImage RowImage;
1376   Если (IFileManager::Get().FileExists(*ImageFileName))
1378     Вызывает FImageUtils::LoadImage(*ImageFileName, RowImage)
1382   Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*JsonFileName)))
1384     Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(FileReader.Get());
1387     Объявляет — TSharedPtr<FJsonObject> JsonRowData = MakeShared<FJsonObject>();
1388     Если (FJsonSerializer::Deserialize(JsonReader, JsonRowData))
1390       Объявляет — int32 RowNum = ImportCalibrationRow(JsonRowData.ToSharedRef(), RowImage, ImportedDatasetVersion);
1391       Записывает в MaxRowIndex значение FMath::Max(MaxRowIndex, RowNum)
1393     Иначе
1395       Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Lens Distortion Tool failed to deserialize the dataset row file: %ls", *JsonFileName)
1401 Вызывает Dataset.CalibrationRows.Sort([](const TSharedPtr<FCalibrationRow>& LHS, const TSharedPtr<FCalibrationRow>& RHS) { return LHS->Index < RHS->Index; })
1404 Если (DistortionWidget)
1406   Вызывает DistortionWidget->RefreshListView()
1410 Вызывает RefreshCoverage()
1413 Записывает в SessionInfo.bIsActive значение true
1414 Записывает в SessionInfo.StartTime значение ImportedSessionDateTime
1415 Записывает в SessionInfo.RowIndex значение MaxRowIndex
```

<a id="sym-851678"></a>

## ULensDistortionTool::ImportCalibrationDataset::__anond9a0914a0302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1401 · function

```
ULensDistortionTool::ImportCalibrationDataset::__anond9a0914a0302(const TSharedPtr<FCalibrationRow>& LHS, const TSharedPtr<FCalibrationRow>& RHS)
```

Лямбда AST · строки 1401–1401

```
1401 Захват лямбды — []
1401 Возвращает LHS->Index < RHS->Index
```

<a id="sym-851679"></a>

## ULensDistortionTool::ExportSessionData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1418 · function

```
void ULensDistortionTool::ExportSessionData()
```

AST · строки 1418–1462

```
1420 Если (!GetDefault<UCameraCalibrationSettings>()->IsCalibrationDatasetImportExportEnabled())
1422   Завершает вызов без значения
1425 Объявляет — using namespace UE::CameraCalibration::Private;
1427 Объявляет — TSharedPtr<FJsonObject> JsonSessionData = MakeShared<FJsonObject>();
1429 Объявляет — int32 DatasetVersion = (int32)EDatasetVersion::CurrentVersion;
1430 Вызывает JsonSessionData->SetNumberField(LensDistortionTool::Version, DatasetVersion)
1433 Вызывает StartCalibrationSession()
1436 Объявляет — const FString PathName = GetSessionSaveDir();
1437 Объявляет — const FString FileName = TEXT("SessionData");
1439 Объявляет — const FString SessionFileName = PathName / FileName + TEXT(".ucamcalib");
1442 Если (IFileManager::Get().FileExists(*SessionFileName))
1444   Вызывает IFileManager::Get().Delete(*SessionFileName)
1448 Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*SessionFileName)))
1450   Объявляет — TSharedRef< TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(FileWriter.Get());
1452   Объявляет — const FString SessionDateTimeString = SessionInfo.StartTime.ToString(TEXT("%Y-%m-%d")) + TEXT("-") + SessionInfo.StartTime.ToString(TEXT("%H-%M-%S"));
1454   Вызывает JsonSessionData->SetStringField(LensDistortionTool::SessionDateTimeField, SessionDateTimeString)
1457   Вызывает FJsonSerializer::Serialize(JsonSessionData.ToSharedRef(), JsonWriter)
1458   Вызывает FileWriter->Close()
1460   Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Lens Distortion Tool wrote to dataset session file: %ls", *SessionFileName)
```

<a id="sym-851680"></a>

## ULensDistortionTool::ExportCalibrationRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1464 · function

```
void ULensDistortionTool::ExportCalibrationRow(TSharedPtr<FCalibrationRow> Row)
```

AST · строки 1464–1502

```
1466 Если (!GetDefault<UCameraCalibrationSettings>()->IsCalibrationDatasetImportExportEnabled())
1468   Завершает вызов без значения
1471 Если (const TSharedPtr<FJsonObject>& RowObject = FJsonObjectConverter::UStructToJsonObject<FCalibrationRow>(Row.ToSharedRef().Get()))
1474   Вызывает StartCalibrationSession()
1477   Объявляет — const FString PathName = GetSessionSaveDir();
1478   Объявляет — const FString FileName = GetRowFilename(Row->Index) + FDateTime::Now().ToString(TEXT("%H-%M-%S"));
1480   Объявляет — const FString JsonFileName = PathName / FileName + TEXT(".json");
1481   Объявляет — const FString ImageFileName = PathName / FileName + TEXT(".png");
1484   Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*JsonFileName)))
1486     Объявляет — TSharedRef< TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(FileWriter.Get());
1489     Вызывает FJsonSerializer::Serialize(RowObject.ToSharedRef(), JsonWriter)
1490     Вызывает FileWriter->Close()
1492     Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Lens Distortion Tool wrote to dataset row file: %ls", *JsonFileName)
1496   Объявляет — FImageView ImageView = Row->MediaImage;
1497   Если (ImageView.RawData != nullptr)
1499     Вызывает FImageUtils::SaveImageByExtension(*ImageFileName, ImageView)
```

<a id="sym-851681"></a>

## ULensDistortionTool::ImportCalibrationRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.cpp, строка 1504 · function

```
int32 ULensDistortionTool::ImportCalibrationRow(const TSharedRef<FJsonObject> & CalibrationRowObject,const FImage & RowImage,EDatasetVersion DatasetVersion)
```

AST · строки 1504–1698

```
1507 Объявляет — TSharedPtr<FCalibrationRow> NewRow = MakeShared<FCalibrationRow>();
1509 Если (!RowImage.RawData.IsEmpty())
1511   Записывает в NewRow->MediaImage значение RowImage
1514 Если (DatasetVersion == EDatasetVersion::SeparateAlgoClasses)
1516   Записывает в NewRow->Pattern значение CaptureSettings.CalibrationPattern
1518   Вызывает CalibrationRowObject->TryGetNumberField(TEXT("index"), NewRow->Index)
1520   Если (NewRow->Pattern == ECalibrationPattern::Checkerboard)
1522     Объявляет — const TArray<TSharedPtr<FJsonValue>>* Points3DArray;
1523     Если (CalibrationRowObject->TryGetArrayField(TEXT("points3d"), Points3DArray))
1525       Перебор — for (TSharedPtr<FJsonValue> PointValue : *Points3DArray)
1527         Объявляет — TSharedPtr<FJsonObject> PointObject = PointValue->AsObject();
1528         Объявляет — FVector NewPoint;
1529         Вызывает PointObject->TryGetNumberField(TEXT("x"), NewPoint.X)
1530         Вызывает PointObject->TryGetNumberField(TEXT("y"), NewPoint.Y)
1531         Вызывает PointObject->TryGetNumberField(TEXT("z"), NewPoint.Z)
1533         Вызывает NewRow->ObjectPoints.Points.Add(NewPoint)
1537     Объявляет — const TArray<TSharedPtr<FJsonValue>>* Points2DArray;
1538     Если (CalibrationRowObject->TryGetArrayField(TEXT("points2d"), Points2DArray))
1540       Перебор — for (TSharedPtr<FJsonValue> PointValue : *Points2DArray)
1542         Объявляет — TSharedPtr<FJsonObject> PointObject = PointValue->AsObject();
1543         Объявляет — FVector2D NewPoint;
1544         Вызывает PointObject->TryGetNumberField(TEXT("x"), NewPoint.X)
1545         Вызывает PointObject->TryGetNumberField(TEXT("y"), NewPoint.Y)
1547         Вызывает NewRow->ImagePoints.Points.Add(NewPoint)
1551     Вызывает CalibrationRowObject->TryGetNumberField(TEXT("numCornerCols"), NewRow->CheckerboardDimensions.X)
1552     Вызывает CalibrationRowObject->TryGetNumberField(TEXT("numCornerRows"), NewRow->CheckerboardDimensions.Y)
1554     Если (!NewRow->ObjectPoints.Points.IsEmpty() && NewRow->ObjectPoints.Points.Num() == (NewRow->CheckerboardDimensions.X * NewRow->CheckerboardDimensions.Y))
1556       Объявляет — FVector TopLeft = NewRow->ObjectPoints.Points[0];
1557       Объявляет — FVector TopRight = NewRow->ObjectPoints.Points[NewRow->CheckerboardDimensions.Y - 1];
1558       Объявляет — FVector BottomLeft = NewRow->ObjectPoints.Points[NewRow->CheckerboardDimensions.X * (NewRow->CheckerboardDimensions.Y - 1)];
1560       Вызывает NewRow->TargetPose.SetLocation(TopLeft)
1562       Объявляет — FRotator BoardRotation = FRotationMatrix::MakeFromYZ(TopRight - TopLeft, TopLeft - BottomLeft).Rotator();
1563       Вызывает NewRow->TargetPose.SetRotation(BoardRotation.Quaternion())
1566   Иначе
1566     Если (NewRow->Pattern == ECalibrationPattern::Aruco)
1568       Объявляет — const TArray<TSharedPtr<FJsonValue>>* ArucoPointArray;
1569       Если (CalibrationRowObject->TryGetArrayField(TEXT("arucoPoints"), ArucoPointArray))
1571         Перебор — for (TSharedPtr<FJsonValue> ArucoPointValue : *ArucoPointArray)
1573           Объявляет — TSharedPtr<FJsonObject> ArucoPointObject = ArucoPointValue->AsObject();
1575           Объявляет — const TArray<TSharedPtr<FJsonValue>>* Corners3DArray;
1576           Если (ArucoPointObject->TryGetArrayField(TEXT("corners3D"), Corners3DArray))
1578             Перебор — for (TSharedPtr<FJsonValue> CornerValue : *Corners3DArray)
1580               Объявляет — TSharedPtr<FJsonObject> CornerObject = CornerValue->AsObject();
1582               Объявляет — FVector Corner;
1583               Вызывает CornerObject->TryGetNumberField(TEXT("x"), Corner.X)
1584               Вызывает CornerObject->TryGetNumberField(TEXT("y"), Corner.Y)
1585               Вызывает CornerObject->TryGetNumberField(TEXT("z"), Corner.Z)
1587               Вызывает NewRow->ObjectPoints.Points.Add(Corner)
1591           Объявляет — const TArray<TSharedPtr<FJsonValue>>* Corners2DArray;
1592           Если (ArucoPointObject->TryGetArrayField(TEXT("corners2D"), Corners2DArray))
1594             Перебор — for (TSharedPtr<FJsonValue> CornerValue : *Corners2DArray)
1596               Объявляет — TSharedPtr<FJsonObject> CornerObject = CornerValue->AsObject();
1598               Объявляет — FVector2D Corner;
1599               Вызывает CornerObject->TryGetNumberField(TEXT("x"), Corner.X)
1600               Вызывает CornerObject->TryGetNumberField(TEXT("y"), Corner.Y)
1602               Вызывает NewRow->ImagePoints.Points.Add(Corner)
1606           Если (NewRow->ObjectPoints.Points.Num() >= 4)
1608             Объявляет — FVector TopLeft = NewRow->ObjectPoints.Points[0];
1609             Объявляет — FVector TopRight = NewRow->ObjectPoints.Points[1];
1610             Объявляет — FVector BottomLeft = NewRow->ObjectPoints.Points[3];
1612             Вызывает NewRow->TargetPose.SetLocation(TopLeft)
1614             Объявляет — FRotator FirstMarkerRotation = FRotationMatrix::MakeFromYZ(TopRight - TopLeft, TopLeft - BottomLeft).Rotator();
1615             Вызывает NewRow->TargetPose.SetRotation(FirstMarkerRotation.Quaternion())
1620     Иначе
1620       Если (NewRow->Pattern == ECalibrationPattern::Points)
1622         Объявляет — const TSharedPtr<FJsonObject>* PointDataJsonObject;
1623         Если (CalibrationRowObject->TryGetObjectField(TEXT("calibratorPointData"), PointDataJsonObject))
1625           Объявляет — const TSharedPtr<FJsonObject>* Point3DJsonObject;
1626           Если (PointDataJsonObject->Get()->TryGetObjectField(TEXT("point3d"), Point3DJsonObject))
1628             Объявляет — FVector NewPoint;
1629             Вызывает Point3DJsonObject->Get()->TryGetNumberField(TEXT("x"), NewPoint.X)
1630             Вызывает Point3DJsonObject->Get()->TryGetNumberField(TEXT("y"), NewPoint.Y)
1631             Вызывает Point3DJsonObject->Get()->TryGetNumberField(TEXT("z"), NewPoint.Z)
1633             Вызывает NewRow->ObjectPoints.Points.Add(NewPoint)
1636           Объявляет — const TSharedPtr<FJsonObject>* Point2DJsonObject;
1637           Если (PointDataJsonObject->Get()->TryGetObjectField(TEXT("point2d"), Point2DJsonObject))
1639             Объявляет — FVector2D NewPoint;
1640             Вызывает Point2DJsonObject->Get()->TryGetNumberField(TEXT("x"), NewPoint.X)
1641             Вызывает Point2DJsonObject->Get()->TryGetNumberField(TEXT("y"), NewPoint.Y)
1643             Вызывает NewRow->ImagePoints.Points.Add(NewPoint)
1648   Объявляет — const TSharedPtr<FJsonObject>* CameraDataJsonObject;
1649   Если (CalibrationRowObject->TryGetObjectField(TEXT("cameraData"), CameraDataJsonObject))
1651     Объявляет — const TSharedPtr<FJsonObject>* CameraPoseJsonObject;
1652     Если (CameraDataJsonObject->Get()->TryGetObjectField(TEXT("pose"), CameraPoseJsonObject))
1654       Объявляет — const TSharedPtr<FJsonObject>* RotationJsonObject;
1655       Если (CameraPoseJsonObject->Get()->TryGetObjectField(TEXT("rotation"), RotationJsonObject))
1657         Объявляет — FQuat Rotation;
1658         Вызывает RotationJsonObject->Get()->TryGetNumberField(TEXT("x"), Rotation.X)
1659         Вызывает RotationJsonObject->Get()->TryGetNumberField(TEXT("y"), Rotation.Y)
1660         Вызывает RotationJsonObject->Get()->TryGetNumberField(TEXT("z"), Rotation.Z)
1661         Вызывает RotationJsonObject->Get()->TryGetNumberField(TEXT("w"), Rotation.W)
1662         Вызывает NewRow->CameraPose.SetRotation(Rotation)
1665       Объявляет — const TSharedPtr<FJsonObject>* TranslationJsonObject;
1666       Если (CameraPoseJsonObject->Get()->TryGetObjectField(TEXT("translation"), TranslationJsonObject))
1668         Объявляет — FVector Translation;
1669         Вызывает TranslationJsonObject->Get()->TryGetNumberField(TEXT("x"), Translation.X)
1670         Вызывает TranslationJsonObject->Get()->TryGetNumberField(TEXT("y"), Translation.Y)
1671         Вызывает TranslationJsonObject->Get()->TryGetNumberField(TEXT("z"), Translation.Z)
1672         Вызывает NewRow->CameraPose.SetTranslation(Translation)
1677   Вызывает Dataset.CalibrationRows.Add(NewRow)
1679 Иначе
1679   Если (DatasetVersion == EDatasetVersion::CombinedAlgoClasses)
1683     Объявляет — constexpr int64 CheckFlags = 0;
1684     Объявляет — constexpr int64 SkipFlags = 0;
1685     Объявляет — constexpr bool bStrictMode = true;
1686     Если (FJsonObjectConverter::JsonObjectToUStruct<FCalibrationRow>(CalibrationRowObject, NewRow.Get(), CheckFlags, SkipFlags, bStrictMode))
1688       Записывает в CaptureSettings.CalibrationPattern значение NewRow->Pattern
1689       Вызывает Dataset.CalibrationRows.Add(NewRow)
1691     Иначе
1693       Вызывает UE_LOGF(LogCameraCalibrationEditor, Warning, "Failed to import calibration row because at least one field could not be deserialized from the json file.")
1697 Возвращает NewRow->Index
```

<a id="sym-851682"></a>

## ULensDistortionTool::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 181 · prototype

```
void ULensDistortionTool::Initialize(TWeakPtr<FCameraCalibrationStepsController> InCameraCalibrationStepController)
```

[Разбор связанной реализации](symbols-0852.md#sym-851640)

Комментарий исходника

```
~ Begin UCameraCalibrationStep interface
```

<a id="sym-851683"></a>

## ULensDistortionTool::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 182 · prototype

```
void ULensDistortionTool::Shutdown()
```

[Разбор связанной реализации](symbols-0852.md#sym-851641)

<a id="sym-851684"></a>

## ULensDistortionTool::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 183 · prototype

```
void ULensDistortionTool::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0852.md#sym-851643)

<a id="sym-851685"></a>

## ULensDistortionTool::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 184 · prototype

```
bool ULensDistortionTool::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851644)

<a id="sym-851686"></a>

## ULensDistortionTool::OnViewportMarqueeSelect

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 185 · prototype

```
bool ULensDistortionTool::OnViewportMarqueeSelect(FVector2D StartPosition,FVector2D EndPosition)
```

[Разбор связанной реализации](symbols-0852.md#sym-851645)

<a id="sym-851687"></a>

## ULensDistortionTool::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 186 · prototype

```
TSharedRef<SWidget> ULensDistortionTool::BuildUI()
```

[Разбор связанной реализации](symbols-0852.md#sym-851642)

<a id="sym-851688"></a>

## ULensDistortionTool::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 187 · function

```
FName ULensDistortionTool::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Lens Distortion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает TEXT("Lens Distortion")
```

<a id="sym-851689"></a>

## ULensDistortionTool::DependsOnStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 188 · prototype

```
bool ULensDistortionTool::DependsOnStep(UCameraCalibrationStep * Step) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851665)

<a id="sym-851690"></a>

## ULensDistortionTool::Activate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 189 · prototype

```
void ULensDistortionTool::Activate()
```

[Разбор связанной реализации](symbols-0852.md#sym-851666)

<a id="sym-851691"></a>

## ULensDistortionTool::Deactivate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 190 · prototype

```
void ULensDistortionTool::Deactivate()
```

[Разбор связанной реализации](symbols-0852.md#sym-851667)

<a id="sym-851692"></a>

## ULensDistortionTool::IsActive

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 191 · prototype

```
bool ULensDistortionTool::IsActive() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851668)

<a id="sym-851693"></a>

## ULensDistortionTool::GetOverlayMID

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 192 · prototype

```
UMaterialInstanceDynamic * ULensDistortionTool::GetOverlayMID() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851669)

<a id="sym-851694"></a>

## ULensDistortionTool::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 193 · prototype

```
bool ULensDistortionTool::IsOverlayEnabled() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851670)

<a id="sym-851695"></a>

## ULensDistortionTool::StartCalibrationSession

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 198 · prototype

```
void ULensDistortionTool::StartCalibrationSession()
```

[Разбор связанной реализации](symbols-0852.md#sym-851671)

Комментарий исходника

```
Initiate a new calibration session (if one is not already active)
```

<a id="sym-851696"></a>

## ULensDistortionTool::EndCalibrationSession

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 201 · prototype

```
void ULensDistortionTool::EndCalibrationSession()
```

[Разбор связанной реализации](symbols-0852.md#sym-851672)

Комментарий исходника

```
End the current calibration session
```

<a id="sym-851697"></a>

## ULensDistortionTool::DeleteExportedRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 204 · prototype

```
void ULensDistortionTool::DeleteExportedRow(const int32 & RowIndex) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851676)

Комментарий исходника

```
Deletes the .json file with the input row index that was previously exported for this session.
```

<a id="sym-851698"></a>

## ULensDistortionTool::AdvanceSessionRowIndex

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 207 · prototype

```
uint32 ULensDistortionTool::AdvanceSessionRowIndex()
```

[Разбор связанной реализации](symbols-0852.md#sym-851673)

Комментарий исходника

```
Increments the session index and returns its new value
```

<a id="sym-851699"></a>

## ULensDistortionTool::CalibrateLens

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 210 · prototype

```
void ULensDistortionTool::CalibrateLens()
```

[Разбор связанной реализации](symbols-0852.md#sym-851652)

Комментарий исходника

```
Called by the UI when the user wants to save the calibration data
```

<a id="sym-851700"></a>

## ULensDistortionTool::SaveCalibrationResult

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 213 · prototype

```
void ULensDistortionTool::SaveCalibrationResult()
```

[Разбор связанной реализации](symbols-0852.md#sym-851654)

Комментарий исходника

```
Save the results from a finished distortion calibration to the Lens File
```

<a id="sym-851701"></a>

## ULensDistortionTool::CancelCalibration

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 216 · prototype

```
void ULensDistortionTool::CancelCalibration()
```

[Разбор связанной реализации](symbols-0852.md#sym-851655)

Комментарий исходника

```
Cancel an in-progress async calibration task
```

<a id="sym-851702"></a>

## ULensDistortionTool::GetCalibrationStatus

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 219 · prototype

```
bool ULensDistortionTool::GetCalibrationStatus(FText & StatusText) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851656)

Комментарий исходника

```
Get the latest status from the lens distortion calibration. Returns true if the status has changed.
```

<a id="sym-851703"></a>

## ULensDistortionTool::CaptureCalibrationData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 222 · prototype

```
bool ULensDistortionTool::CaptureCalibrationData(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,FIntRect RegionOfInterest=FIntRect ())
```

[Разбор связанной реализации](symbols-0852.md#sym-851646)

Комментарий исходника

```
Capture a calibration pattern (or raw points) from the media image and collect additional data needed for a full calibration row
```

<a id="sym-851704"></a>

## ULensDistortionTool::DetectCheckerboardPattern

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 225 · prototype

```
bool ULensDistortionTool::DetectCheckerboardPattern(TArray<FColor> & Pixels,FIntPoint Size,FIntRect RegionOfInterest,TSharedPtr<FCalibrationRow> OutRow)
```

[Разбор связанной реализации](symbols-0852.md#sym-851647)

Комментарий исходника

```
Detects a checkerboard pattern in the input array of pixels (supplied by the media image) and fills out the 2D and 3D points in the output calibration row
```

<a id="sym-851705"></a>

## ULensDistortionTool::DetectArucoPattern

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 228 · prototype

```
bool ULensDistortionTool::DetectArucoPattern(TArray<FColor> & Pixels,FIntPoint Size,TSharedPtr<FCalibrationRow> OutRow)
```

[Разбор связанной реализации](symbols-0852.md#sym-851649)

Комментарий исходника

```
Detects an aruco pattern in the input array of pixels (supplied by the media image) and fills out the 2D and 3D points in the output calibration row
```

<a id="sym-851706"></a>

## ULensDistortionTool::DetectCharucoPattern

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 231 · prototype

```
bool ULensDistortionTool::DetectCharucoPattern(TArray<FColor> & Pixels,FIntPoint Size,FIntRect RegionOfInterest,TSharedPtr<FCalibrationRow> OutRow)
```

[Разбор связанной реализации](symbols-0852.md#sym-851650)

Комментарий исходника

```
Detects a charuco pattern in the input array of pixels (supplied by the media image) and fills out the 2D and 3D points in the output calibration row
```

<a id="sym-851707"></a>

## ULensDistortionTool::DetectPoint

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 234 · prototype

```
bool ULensDistortionTool::DetectPoint(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TSharedPtr<FCalibrationRow> OutRow)
```

[Разбор связанной реализации](symbols-0852.md#sym-851651)

Комментарий исходника

```
Captures the mouse position and the 3D world location of the current calibration component and and fills out the output calibration row
```

<a id="sym-851708"></a>

## ULensDistortionTool::ImportCalibrationDataset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 237 · prototype

```
void ULensDistortionTool::ImportCalibrationDataset()
```

[Разбор связанной реализации](symbols-0852.md#sym-851677)

Комментарий исходника

```
Import a saved calibration data set from disk
```

<a id="sym-851709"></a>

## ULensDistortionTool::SetCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 240 · prototype

```
void ULensDistortionTool::SetCalibrator(AActor * InCalibrator)
```

[Разбор связанной реализации](symbols-0852.md#sym-851657)

Комментарий исходника

```
Sets the calibrator object to be used. Updates the selection picker.
```

<a id="sym-851710"></a>

## ULensDistortionTool::UpdateCalibrationComponents

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 243 · prototype

```
void ULensDistortionTool::UpdateCalibrationComponents()
```

[Разбор связанной реализации](symbols-0852.md#sym-851658)

Комментарий исходника

```
Caches the calibration point components of the current calibrator actor, and updates the list if those components become invalid
```

<a id="sym-851711"></a>

## ULensDistortionTool::ClearCalibrationRows

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 246 · prototype

```
void ULensDistortionTool::ClearCalibrationRows()
```

[Разбор связанной реализации](symbols-0852.md#sym-851659)

Комментарий исходника

```
Clears the list of calibration rows
```

<a id="sym-851712"></a>

## ULensDistortionTool::SetComponentIndex

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 249 · prototype

```
void ULensDistortionTool::SetComponentIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0852.md#sym-851660)

Комментарий исходника

```
Updates the calibration point component index (used when the calbration pattern is ECalibrationPattern::Points)
```

<a id="sym-851713"></a>

## ULensDistortionTool::RefreshCoverage

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 252 · prototype

```
void ULensDistortionTool::RefreshCoverage()
```

[Разбор связанной реализации](symbols-0852.md#sym-851661)

Комментарий исходника

```
Clears and redraws the overlay texture with the data from the captured calibration rows
```

<a id="sym-851714"></a>

## ULensDistortionTool::RescalePoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 255 · prototype

```
void ULensDistortionTool::RescalePoints(TArray<FVector2D> & Points,FIntPoint DebugTextureSize,FIntPoint CameraFeedSize)
```

[Разбор связанной реализации](symbols-0852.md#sym-851662)

Комментарий исходника

```
Adjust the 2D location of every input pixel to account for differences between the size of the captured image and the overlay texture
```

<a id="sym-851715"></a>

## ULensDistortionTool::GenerateDummyCheckerboardPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 258 · prototype

```
void ULensDistortionTool::GenerateDummyCheckerboardPoints(TArray<FObjectPoints> & Samples3d,int32 NumImages,FIntPoint CheckerboardDimensions)
```

[Разбор связанной реализации](symbols-0852.md#sym-851663)

Комментарий исходника

```
Replace tracked checkerboard calibration points with a set of dummy 3D points
```

<a id="sym-851716"></a>

## ULensDistortionTool::GenerateObjectPointsInLocalSpace

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 261 · prototype

```
void ULensDistortionTool::GenerateObjectPointsInLocalSpace(TArray<FObjectPoints> & Samples3d)
```

[Разбор связанной реализации](symbols-0852.md#sym-851664)

Комментарий исходника

```
Generates the object points in local space. Available in case the solver requires it.
```

<a id="sym-851717"></a>

## ULensDistortionTool::GetSessionSaveDir

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 264 · prototype

```
FString ULensDistortionTool::GetSessionSaveDir() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851674)

Комментарий исходника

```
Get the directory for the current session
```

<a id="sym-851718"></a>

## ULensDistortionTool::GetRowFilename

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 267 · prototype

```
FString ULensDistortionTool::GetRowFilename(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851675)

Комментарий исходника

```
Get the filename of a row with the input index
```

<a id="sym-851719"></a>

## ULensDistortionTool::ImportCalibrationRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 273 · prototype

```
int32 ULensDistortionTool::ImportCalibrationRow(const TSharedRef<FJsonObject> & CalibrationRowObject,const FImage & RowImage,EDatasetVersion DatasetVersion)
```

[Разбор связанной реализации](symbols-0852.md#sym-851681)

Комментарий исходника

```
Import a JsonObject of calibration data that represents a single calibration row.
Returns the row index of the imported row.
```

<a id="sym-851720"></a>

## ULensDistortionTool::ExportSessionData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 276 · prototype

```
void ULensDistortionTool::ExportSessionData()
```

[Разбор связанной реализации](symbols-0852.md#sym-851679)

Комментарий исходника

```
Export global session data to a .json file
```

<a id="sym-851721"></a>

## ULensDistortionTool::ExportCalibrationRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensDistortionTool.h, строка 279 · prototype

```
void ULensDistortionTool::ExportCalibrationRow(TSharedPtr<FCalibrationRow> Row)
```

[Разбор связанной реализации](symbols-0852.md#sym-851680)

Комментарий исходника

```
Export the row data to a json file
```

<a id="sym-851722"></a>

## ULensInfoStep::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 20 · function

```
void ULensInfoStep::Initialize(TWeakPtr<FCameraCalibrationStepsController> InCameraCalibrationStepController)
```

AST · строки 20–26

```
22 Записывает в CameraCalibrationStepsController значение InCameraCalibrationStepController
24 Объявляет — const ULensFile* LensFile = CameraCalibrationStepsController.Pin()->GetLensFile();
25 Записывает в OriginalLensInfo значение LensFile->LensInfo
```

<a id="sym-851723"></a>

## ULensInfoStep::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 28 · function

```
TSharedRef<SWidget> ULensInfoStep::BuildUI()
```

AST · строки 28–131

```
30 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
32 Объявляет — ULensFile* LensFile = CameraCalibrationStepsController.Pin()->GetLensFile();
34 Объявляет — FStructureDetailsViewArgs LensInfoStructDetailsView;
35 Объявляет — FDetailsViewArgs DetailArgs;
36 Записывает в DetailArgs.bAllowSearch значение false
37 Записывает в DetailArgs.bShowScrollBar значение true
39 Объявляет — TSharedRef<FStructOnScope> LensInfoStructOnScope = MakeShared<FStructOnScope>(FLensInfo::StaticStruct(), reinterpret_cast<uint8*>(&LensFile->LensInfo));
40 Объявляет — TSharedPtr<IStructureDetailsView> LensInfoStructureDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, LensInfoStructDetailsView, LensInfoStructOnScope);
42 Вызывает LensInfoStructureDetailsView->GetDetailsView()->OnFinishedChangingProperties().AddUObject(this, &ULensInfoStep::OnLensInfoChanged)
45 Объявляет — FStructureDetailsViewArgs CameraFeedInfoStructDetailsView;
47 Объявляет — TSharedRef<FStructOnScope> CameraFeedInfoStructOnScope = MakeShared<FStructOnScope>(FCameraFeedInfo::StaticStruct(), reinterpret_cast<uint8*>(&LensFile->CameraFeedInfo));
48 Объявляет — TSharedPtr<IStructureDetailsView> CameraFeedInfoStructureDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, CameraFeedInfoStructDetailsView, CameraFeedInfoStructOnScope);
50 Вызывает CameraFeedInfoStructureDetailsView->GetDetailsView()->OnFinishedChangingProperties().AddUObject(this, &ULensInfoStep::OnCameraFeedInfoChanged)
53 Объявляет — FStructureDetailsViewArgs SimulcamInfoStructDetailsView;
55 Объявляет — TSharedRef<FStructOnScope> SimulcamInfoStructOnScope = MakeShared<FStructOnScope>(FSimulcamInfo::StaticStruct(), reinterpret_cast<uint8*>(&LensFile->SimulcamInfo));
56 Объявляет — TSharedPtr<IStructureDetailsView> SimulcamInfoStructureDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, SimulcamInfoStructDetailsView, SimulcamInfoStructOnScope);
58 Вызывает SimulcamInfoStructureDetailsView->GetDetailsView()->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda([]() { return false; }))
60 Объявляет — TSharedPtr<SWidget> StepWidget = SNew(SVerticalBox) + SVerticalBox::Slot() // Lens information structure .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ LensInfoStructureDetailsView->GetWidget().ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SResetToDefaultMenu) .OnResetToDefault(FSimpleDelegate::CreateUObject(this, &ULensInfoStep::ResetToDefault)) .DiffersFromDefault(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateUObject(this, &ULensInfoStep::DiffersFromDefault))) ] ] + SVerticalBox::Slot() // Text Warning that the camera info does not match the cine camera's settings .AutoHeight() .Padding(0, 10) [ SNew(STextBlock) .Text(LOCTEXT("CameraSettingMismatch", "These filmback settings do not match the settings of the CineCamera.\nIf they are expected to match, set the FilmbackOverride setting on the LensComponent to \"LensFile\".")) .ColorAndOpacity(FSlateColor(FLinearColor::Yellow)) .Justification(ETextJustify::Center) .AutoWrapText(true) .Visibility_UObject(this, &ULensInfoStep::GetFilmbackWarningVisibility) ] + SVerticalBox::Slot() // Camera Feed information structure .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [CameraFeedInfoStructureDetailsView->GetWidget().ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SResetToDefaultMenu) .OnResetToDefault(FSimpleDelegate::CreateUObject(this, &ULensInfoStep::ResetCameraFeedInfoToDefault)) .DiffersFromDefault(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateUObject(this, &ULensInfoStep::CameraFeedInfoDiffersFromDefault))) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(4.0f, 4.0f, 4.0f, 4.0f)) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ControllerWarningToolTip", "The aspect ratios of the camera feed and the CG camera do not match.")) .ColorAndOpacity(FSlateColor(FLinearColor::Yellow)) .Visibility_UObject(this, &ULensInfoStep::HandleAspectRatioWarningVisibility) ] + SVerticalBox::Slot() // Simulcam information structure .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SimulcamInfoStructureDetailsView->GetWidget().ToSharedRef() ] ];
130 Возвращает StepWidget.ToSharedRef()
```

<a id="sym-851724"></a>

## ULensInfoStep::BuildUI::__anonf34245c50102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 58 · function

```
ULensInfoStep::BuildUI::__anonf34245c50102()
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает false
```

<a id="sym-851725"></a>

## ULensInfoStep::DependsOnStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 133 · function

```
bool ULensInfoStep::DependsOnStep(UCameraCalibrationStep * Step) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–136

```
135 Возвращает false
```

<a id="sym-851726"></a>

## ULensInfoStep::Activate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 138 · function

```
void ULensInfoStep::Activate()
```

AST · строки 138–154

```
141 Если (bIsActive)
143   Завершает вызов без значения
146 Объявляет — ULensFile* LensFile = CameraCalibrationStepsController.Pin()->GetLensFile();
147 Если (LensFile)
150   Записывает в CachedLensInfo значение LensFile->LensInfo
153 Записывает в bIsActive значение true
```

<a id="sym-851727"></a>

## ULensInfoStep::Deactivate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 156 · function

```
void ULensInfoStep::Deactivate()
```

Выполняет присваивание bIsActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в bIsActive значение false
```

<a id="sym-851728"></a>

## ULensInfoStep::OnLensInfoChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 161 · function

```
void ULensInfoStep::OnLensInfoChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 161–180

```
164 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::ValueSet)
166   Завершает вызов без значения
169 Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
171 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FLensInfo, LensModel))
173   Если (ULensFile* const LensFile = CameraCalibrationStepsController.Pin()->GetLensFile())
175     Вызывает LensFile->OnLensFileModelChanged().Broadcast(LensFile->LensInfo.LensModel)
179 Вызывает SaveLensInformation()
```

<a id="sym-851729"></a>

## ULensInfoStep::SaveLensInformation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 182 · function

```
void ULensInfoStep::SaveLensInformation()
```

AST · строки 182–244

```
184 Если (!CameraCalibrationStepsController.IsValid())
186   Завершает вызов без значения
189 Объявляет — ULensFile* const LensFile = CameraCalibrationStepsController.Pin()->GetLensFile();
190 Если (!LensFile)
192   Завершает вызов без значения
196 Объявляет — constexpr float MinimumSize = 1.0f;
197 Если (LensFile->LensInfo.SensorDimensions.X < MinimumSize || LensFile->LensInfo.SensorDimensions.Y < MinimumSize)
199   Объявляет — const FText ErrorMessage = LOCTEXT("InvalidSensorDimensions", "Invalid sensor dimensions. Can't have dimensions smaller than 1mm");
200   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
203   Записывает в LensFile->LensInfo.SensorDimensions значение CachedLensInfo.SensorDimensions
204   Завершает вызов без значения
208 Объявляет — const FLensInfo NewLensInfo = LensFile->LensInfo;
209 Записывает в LensFile->LensInfo значение CachedLensInfo
211 Объявляет — FScopedTransaction Transaction(LOCTEXT("ModifyingLensInfo", "Modifying LensFile information"));
212 Вызывает this->Modify()
213 Вызывает LensFile->Modify()
216 Записывает в LensFile->LensInfo значение NewLensInfo
219 Объявляет — const bool bHasModelChanged = CachedLensInfo.LensModel != LensFile->LensInfo.LensModel;
220 Если (bHasModelChanged)
222   Если (LensFile->HasSamples(ELensDataCategory::Distortion) || LensFile->HasSamples(ELensDataCategory::ImageCenter) || LensFile->HasSamples(ELensDataCategory::Zoom))
226     Объявляет — const FText Message = LOCTEXT("DataChangeDataLoss", "Lens model change detected. Distortion, ImageCenter and FocalLength data samples will be lost. Do you wish to continue?");
227     Если (FMessageDialog::Open(EAppMsgType::OkCancel, Message) != EAppReturnType::Ok)
229       Вызывает Transaction.Cancel()
230       Записывает в LensFile->LensInfo.LensModel значение CachedLensInfo.LensModel
231       Завершает вызов без значения
236   Вызывает LensFile->ClearData(ELensDataCategory::Distortion)
237   Вызывает LensFile->ClearData(ELensDataCategory::ImageCenter)
238   Вызывает LensFile->ClearData(ELensDataCategory::Zoom)
242 Записывает в CachedLensInfo значение LensFile->LensInfo
```

<a id="sym-851730"></a>

## ULensInfoStep::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 246 · function

```
bool ULensInfoStep::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 246–260

```
249 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && (MouseEvent.GetModifierKeys().IsControlDown()))
251   Если (TSharedPtr<FCameraCalibrationStepsController> StepsController = CameraCalibrationStepsController.Pin())
253     Объявляет — const FVector2D LocalInPixels = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
254     Вызывает StepsController->SetCameraFeedDimensionsFromMousePosition(LocalInPixels)
255     Возвращает true
259 Возвращает false
```

<a id="sym-851731"></a>

## ULensInfoStep::OnCameraFeedInfoChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 262 · function

```
void ULensInfoStep::OnCameraFeedInfoChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 262–280

```
265 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
267   Если (TSharedPtr<FCameraCalibrationStepsController> StepsController = CameraCalibrationStepsController.Pin())
269     Если (ULensFile* LensFile = StepsController->GetLensFile())
271       Объявляет — FIntPoint CameraFeedDimensions = LensFile->CameraFeedInfo.GetDimensions();
272       Объявляет — const FIntPoint OverlayResolution = StepsController->GetMediaOverlayResolution();
273       Записывает в CameraFeedDimensions.X значение FMath::Clamp(CameraFeedDimensions.X, 0, OverlayResolution.X)
274       Записывает в CameraFeedDimensions.Y значение FMath::Clamp(CameraFeedDimensions.Y, 0, OverlayResolution.Y)
276       Вызывает StepsController->SetCameraFeedDimensions(CameraFeedDimensions, true)
```

<a id="sym-851732"></a>

## ULensInfoStep::ResetCameraFeedInfoToDefault

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 282 · function

```
void ULensInfoStep::ResetCameraFeedInfoToDefault()
```

AST · строки 282–288

```
284 Если (TSharedPtr<FCameraCalibrationStepsController> StepsController = CameraCalibrationStepsController.Pin())
286   Вызывает StepsController->ResetCameraFeedDimensions()
```

<a id="sym-851733"></a>

## ULensInfoStep::CameraFeedInfoDiffersFromDefault

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 290 · function

```
bool ULensInfoStep::CameraFeedInfoDiffersFromDefault() const
```

AST · строки 290–300

```
292 Если (TSharedPtr<FCameraCalibrationStepsController> StepsController = CameraCalibrationStepsController.Pin())
294   Если (ULensFile* LensFile = StepsController->GetLensFile())
296     Возвращает LensFile->CameraFeedInfo.IsOverridden()
299 Возвращает false
```

<a id="sym-851734"></a>

## ULensInfoStep::HandleAspectRatioWarningVisibility

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 302 · function

```
EVisibility ULensInfoStep::HandleAspectRatioWarningVisibility() const
```

AST · строки 302–327

```
304 Если (TSharedPtr<FCameraCalibrationStepsController> StepsController = CameraCalibrationStepsController.Pin())
306   Если (ULensFile* LensFile = CameraCalibrationStepsController.Pin()->GetLensFile())
309     Если (!LensFile->CameraFeedInfo.IsValid())
311       Возвращает EVisibility::Collapsed
314     Объявляет — const float CameraFeedAspectRatio = LensFile->CameraFeedInfo.GetAspectRatio();
315     Объявляет — const float CGCameraAspectRatio = LensFile->SimulcamInfo.CGLayerAspectRatio;
318     Объявляет — constexpr float AspectRatioErrorTolerance = 0.01f;
319     Если (!FMath::IsNearlyEqual(CameraFeedAspectRatio, CGCameraAspectRatio, AspectRatioErrorTolerance))
321       Возвращает EVisibility::Visible
326 Возвращает EVisibility::Collapsed
```

<a id="sym-851735"></a>

## ULensInfoStep::GetFilmbackWarningVisibility

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 329 · function

```
EVisibility ULensInfoStep::GetFilmbackWarningVisibility() const
```

AST · строки 329–360

```
331 Если (TSharedPtr<FCameraCalibrationStepsController> StepsController = CameraCalibrationStepsController.Pin())
333   Объявляет — ULensFile* LensFile = StepsController->GetLensFile();
334   Объявляет — UCineCameraComponent* CineCameraComponent = nullptr;
336   Если (ACameraActor* Camera = StepsController->GetCamera())
338     Объявляет — TInlineComponentArray<UCineCameraComponent*> CameraComponents;
339     Вызывает Camera->GetComponents(CameraComponents)
341     Если (CameraComponents.Num() > 0)
343       Записывает в CineCameraComponent значение CameraComponents[0]
347   Если (LensFile && CineCameraComponent)
349     Объявляет — const FVector2f LensFileFilmback = FVector2f(LensFile->LensInfo.SensorDimensions.X, LensFile->LensInfo.SensorDimensions.Y);
350     Если (!FMath::IsNearlyEqual(LensFileFilmback.X, CineCameraComponent->Filmback.SensorWidth) || !FMath::IsNearlyEqual(LensFileFilmback.Y, CineCameraComponent->Filmback.SensorHeight) || !FMath::IsNearlyEqual(LensFile->LensInfo.SqueezeFactor, CineCameraComponent->LensSettings.SqueezeFactor))
354       Возвращает EVisibility::Visible
359 Возвращает EVisibility::Collapsed
```

<a id="sym-851736"></a>

## ULensInfoStep::IsActive

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 362 · function

```
bool ULensInfoStep::IsActive() const
```

AST · строки 362–365

```
364 Возвращает bIsActive
```

<a id="sym-851737"></a>

## ULensInfoStep::ResetToDefault

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 367 · function

```
void ULensInfoStep::ResetToDefault()
```

AST · строки 367–372

```
369 Объявляет — ULensFile* LensFile = CameraCalibrationStepsController.Pin()->GetLensFile();
370 Записывает в LensFile->LensInfo значение OriginalLensInfo
371 Вызывает SaveLensInformation()
```

<a id="sym-851738"></a>

## ULensInfoStep::DiffersFromDefault

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.cpp, строка 374 · function

```
bool ULensInfoStep::DiffersFromDefault() const
```

AST · строки 374–378

```
376 Объявляет — const ULensFile* LensFile = CameraCalibrationStepsController.Pin()->GetLensFile();
377 Возвращает !(OriginalLensInfo == LensFile->LensInfo)
```

<a id="sym-851739"></a>

## ULensInfoStep::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 23 · prototype

```
void ULensInfoStep::Initialize(TWeakPtr<FCameraCalibrationStepsController> InCameraCalibrationStepController)
```

[Разбор связанной реализации](symbols-0852.md#sym-851722)

Комментарий исходника

```
~ Begin UCameraCalibrationStep interface
```

<a id="sym-851740"></a>

## ULensInfoStep::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 24 · prototype

```
bool ULensInfoStep::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851730)

<a id="sym-851741"></a>

## ULensInfoStep::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 25 · prototype

```
TSharedRef<SWidget> ULensInfoStep::BuildUI()
```

[Разбор связанной реализации](symbols-0852.md#sym-851723)

<a id="sym-851742"></a>

## ULensInfoStep::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 26 · function

```
FName ULensInfoStep::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Lens Information". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("Lens Information")
```

<a id="sym-851743"></a>

## ULensInfoStep::DependsOnStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 27 · prototype

```
bool ULensInfoStep::DependsOnStep(UCameraCalibrationStep * Step) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851725)

<a id="sym-851744"></a>

## ULensInfoStep::Activate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 28 · prototype

```
void ULensInfoStep::Activate()
```

[Разбор связанной реализации](symbols-0852.md#sym-851726)

<a id="sym-851745"></a>

## ULensInfoStep::Deactivate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 29 · prototype

```
void ULensInfoStep::Deactivate()
```

[Разбор связанной реализации](symbols-0852.md#sym-851727)

<a id="sym-851746"></a>

## ULensInfoStep::IsActive

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 30 · prototype

```
bool ULensInfoStep::IsActive() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851736)

<a id="sym-851747"></a>

## ULensInfoStep::OnLensInfoChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 36 · prototype

```
void ULensInfoStep::OnLensInfoChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851728)

Комментарий исходника

```
Triggered when user edits any of the LensInfo properties
```

<a id="sym-851748"></a>

## ULensInfoStep::OnCameraFeedInfoChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 39 · prototype

```
void ULensInfoStep::OnCameraFeedInfoChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851731)

Комментарий исходника

```
Triggered when user edits any of the CameraFeedInfo properties
```

<a id="sym-851749"></a>

## ULensInfoStep::SaveLensInformation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 42 · prototype

```
void ULensInfoStep::SaveLensInformation()
```

[Разбор связанной реализации](symbols-0852.md#sym-851729)

Комментарий исходника

```
Validates the new LensInfo settings and records a transaction for them
```

<a id="sym-851750"></a>

## ULensInfoStep::ResetToDefault

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 45 · prototype

```
void ULensInfoStep::ResetToDefault()
```

[Разбор связанной реализации](symbols-0852.md#sym-851737)

Комментарий исходника

```
Reapply the original LensInfo to the LensFile
```

<a id="sym-851751"></a>

## ULensInfoStep::DiffersFromDefault

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 48 · prototype

```
bool ULensInfoStep::DiffersFromDefault() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851738)

Комментарий исходника

```
Returns true if our LensInfo differs from the original info when the tool was opened
```

<a id="sym-851752"></a>

## ULensInfoStep::ResetCameraFeedInfoToDefault

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 51 · prototype

```
void ULensInfoStep::ResetCameraFeedInfoToDefault()
```

[Разбор связанной реализации](symbols-0852.md#sym-851732)

Комментарий исходника

```
Reset the camera feed dimensions to their default value (recomputed by the Steps Controller)
```

<a id="sym-851753"></a>

## ULensInfoStep::CameraFeedInfoDiffersFromDefault

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 54 · prototype

```
bool ULensInfoStep::CameraFeedInfoDiffersFromDefault() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851733)

Комментарий исходника

```
Returns true if the camera feed info has been overriden by the user
```

<a id="sym-851754"></a>

## ULensInfoStep::HandleAspectRatioWarningVisibility

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 58 · prototype

```
EVisibility ULensInfoStep::HandleAspectRatioWarningVisibility() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851734)

Комментарий исходника

```
Determines the visibility of the aspect ratio warning by comparing the camera feed aspect ratio with that of the camera actor
```

<a id="sym-851755"></a>

## ULensInfoStep::GetFilmbackWarningVisibility

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/LensInfoStep.h, строка 61 · prototype

```
EVisibility ULensInfoStep::GetFilmbackWarningVisibility() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851735)

Комментарий исходника

```
Determines the visibility of the camera settings warning by comparing the filmback and squeeze factor in the LensFile with that of the camera actor
```

<a id="sym-851756"></a>

## UNodalOffsetTool::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 37 · function

```
void UNodalOffsetTool::Initialize(TWeakPtr<FCameraCalibrationStepsController> InCameraCalibrationStepController)
```

AST · строки 37–55

```
39 Записывает в CameraCalibrationStepsController значение InCameraCalibrationStepController
41 Объявляет — UCameraCalibrationSubsystem* Subsystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
42 Вызывает check(Subsystem)
44 Перебор — for (const FName& AlgoName : Subsystem->GetCameraNodalOffsetAlgos())
46   Объявляет — TSubclassOf<UCameraNodalOffsetAlgo> AlgoClass = Subsystem->GetCameraNodalOffsetAlgo(AlgoName);
47   Объявляет — const UCameraNodalOffsetAlgo* Algo = CastChecked<UCameraNodalOffsetAlgo>(AlgoClass->GetDefaultObject());
50   Если (UMaterialInterface* OverlayMaterial = Algo->GetOverlayMaterial())
52     Вызывает AlgoOverlayMIDs.Add(Algo->FriendlyName(), UMaterialInstanceDynamic::Create(OverlayMaterial, GetTransientPackage()))
```

<a id="sym-851757"></a>

## UNodalOffsetTool::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 57 · function

```
void UNodalOffsetTool::Shutdown()
```

AST · строки 57–66

```
59 Если (NodalOffsetAlgo)
61   Вызывает NodalOffsetAlgo->Shutdown()
62   Записывает в NodalOffsetAlgo значение nullptr
64   Вызывает EndCalibrationSession()
```

<a id="sym-851758"></a>

## UNodalOffsetTool::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 68 · function

```
void UNodalOffsetTool::Tick(float DeltaTime)
```

AST · строки 68–74

```
70 Если (NodalOffsetAlgo)
72   Вызывает NodalOffsetAlgo->Tick(DeltaTime)
```

<a id="sym-851759"></a>

## UNodalOffsetTool::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 76 · function

```
bool UNodalOffsetTool::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 76–89

```
78 Если (!bIsActive)
80   Возвращает false
83 Если (!NodalOffsetAlgo)
85   Возвращает false
88 Возвращает NodalOffsetAlgo->OnViewportClicked(MyGeometry, MouseEvent)
```

<a id="sym-851760"></a>

## UNodalOffsetTool::OnViewportMarqueeSelect

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 91 · function

```
bool UNodalOffsetTool::OnViewportMarqueeSelect(FVector2D StartPosition,FVector2D EndPosition)
```

AST · строки 91–100

```
93 Если (!bIsActive || !NodalOffsetAlgo)
95   Возвращает false
99 Возвращает NodalOffsetAlgo->OnViewportMarqueeSelect(StartPosition, EndPosition)
```

<a id="sym-851761"></a>

## UNodalOffsetTool::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 102 · function

```
bool UNodalOffsetTool::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

AST · строки 102–115

```
104 Если (!bIsActive)
106   Возвращает false
109 Если (!NodalOffsetAlgo)
111   Возвращает false
114 Возвращает NodalOffsetAlgo->OnViewportInputKey(InKey, InEvent)
```

<a id="sym-851762"></a>

## UNodalOffsetTool::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 117 · function

```
TSharedRef<SWidget> UNodalOffsetTool::BuildUI()
```

Возвращает результат SNew с аргументами SNodalOffsetToolPanel, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает SNew(SNodalOffsetToolPanel, this)
```

<a id="sym-851763"></a>

## UNodalOffsetTool::DependsOnStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 122 · function

```
bool UNodalOffsetTool::DependsOnStep(UCameraCalibrationStep * Step) const
```

AST · строки 122–125

```
124 Возвращает !!Cast<UImageCenterTool>(Step)
```

<a id="sym-851764"></a>

## UNodalOffsetTool::Activate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 127 · function

```
void UNodalOffsetTool::Activate()
```

AST · строки 127–136

```
130 Если (bIsActive)
132   Завершает вызов без значения
135 Записывает в bIsActive значение true
```

<a id="sym-851765"></a>

## UNodalOffsetTool::Deactivate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 138 · function

```
void UNodalOffsetTool::Deactivate()
```

Выполняет присваивание bIsActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в bIsActive значение false
```

<a id="sym-851766"></a>

## UNodalOffsetTool::SetNodalOffsetAlgo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 143 · function

```
void UNodalOffsetTool::SetNodalOffsetAlgo(const FName & AlgoName)
```

AST · строки 143–200

```
147 Объявляет — UCameraCalibrationSubsystem* Subsystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
148 Вызывает check(Subsystem)
150 Объявляет — TSubclassOf<UCameraNodalOffsetAlgo> AlgoClass = Subsystem->GetCameraNodalOffsetAlgo(AlgoName);
153 Если (!NodalOffsetAlgo && !AlgoClass)
155   Завершает вызов без значения
157 Иначе
157   Если (NodalOffsetAlgo && (NodalOffsetAlgo->GetClass() == AlgoClass))
159     Завершает вызов без значения
163 Если (NodalOffsetAlgo)
165   Вызывает NodalOffsetAlgo->Shutdown()
166   Записывает в NodalOffsetAlgo значение nullptr
168   Вызывает EndCalibrationSession()
172 Если (!AlgoClass)
174   Завершает вызов без значения
178 Записывает в NodalOffsetAlgo значение NewObject<UCameraNodalOffsetAlgo>( GetTransientPackage(), AlgoClass, MakeUniqueObjectName(GetTransientPackage(), AlgoClass), RF_Transactional)
184 Если (NodalOffsetAlgo)
186   Вызывает NodalOffsetAlgo->Initialize(this)
190 Если (CameraCalibrationStepsController.IsValid())
192   Объявляет — TSharedPtr<FCameraCalibrationStepsController> StepsController = CameraCalibrationStepsController.Pin();
193   Вызывает StepsController->SetOverlayEnabled(false)
195   Если (UMaterialInstanceDynamic* OverlayMID = GetOverlayMID())
197     Вызывает StepsController->SetOverlayMaterial(OverlayMID)
```

<a id="sym-851767"></a>

## UNodalOffsetTool::GetNodalOffsetAlgo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 202 · function

```
UCameraNodalOffsetAlgo * UNodalOffsetTool::GetNodalOffsetAlgo() const
```

AST · строки 202–205

```
204 Возвращает NodalOffsetAlgo
```

<a id="sym-851768"></a>

## UNodalOffsetTool::OnSaveCurrentNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 207 · function

```
void UNodalOffsetTool::OnSaveCurrentNodalOffset()
```

AST · строки 207–280

```
209 Если (!CameraCalibrationStepsController.IsValid())
211   Завершает вызов без значения
214 Объявляет — const FText TitleInfo = LOCTEXT("NodalOffsetInfo", "Nodal Offset Calibration Info");
215 Объявляет — const FText TitleError = LOCTEXT("NodalOffsetError", "Nodal Offset Calibration Error");
217 Объявляет — UCameraNodalOffsetAlgo* Algo = GetNodalOffsetAlgo();
219 Если (!Algo)
221   Объявляет — FText ErrorMessage = LOCTEXT("NoAlgoFound", "No algo found");
222   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
223   Завершает вызов без значения
226 Объявляет — FText ErrorMessage;
228 Объявляет — float Focus = 0.0f;
229 Объявляет — float Zoom = 0.0f;
230 Объявляет — FNodalPointOffset NodalOffset;
231 Объявляет — float ReprojectionError;
233 Если (!Algo->GetNodalOffset(NodalOffset, Focus, Zoom, ReprojectionError, ErrorMessage))
235   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
236   Завершает вызов без значения
241 Объявляет — FFormatOrderedArguments Arguments;
242 Вызывает Arguments.Add(FText::FromString(FString::Printf(TEXT("%.2f"), ReprojectionError)))
244 Объявляет — const FText Message = FText::Format(LOCTEXT("ReprojectionError", "RMS Reprojection Error: {0} pixels"), Arguments);
247 Если (FMessageDialog::Open(EAppMsgType::OkCancel, Message, TitleInfo) != EAppReturnType::Ok)
249   Завершает вызов без значения
253 Объявляет — ULensFile* LensFile = CameraCalibrationStepsController.Pin()->GetLensFile();
255 Если (!LensFile)
257   Записывает в ErrorMessage значение LOCTEXT("NoLensFile", "No Lens File")
258   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
259   Завершает вызов без значения
262 Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveCurrentNodalOffset", "Save Current Nodal Offset"));
263 Вызывает LensFile->Modify()
264 Вызывает LensFile->AddNodalOffsetPoint(Focus, Zoom, NodalOffset)
267 Объявляет — TInlineComponentArray<ULensComponent*> LensComponents;
268 Вызывает CameraCalibrationStepsController.Pin()->GetCamera()->GetComponents(LensComponents)
270 Перебор — for (ULensComponent* LensComponent : LensComponents)
272   Если (LensFile == LensComponent->GetLensFile())
274     Вызывает LensComponent->SetApplyNodalOffsetOnTick(true)
275     Выходит из ближайшего цикла или switch — break;
279 Вызывает Algo->OnSavedNodalOffset()
```

<a id="sym-851769"></a>

## UNodalOffsetTool::GetCameraCalibrationStepsController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 282 · function

```
FCameraCalibrationStepsController * UNodalOffsetTool::GetCameraCalibrationStepsController() const
```

AST · строки 282–290

```
284 Если (!CameraCalibrationStepsController.IsValid())
286   Возвращает nullptr
289 Возвращает CameraCalibrationStepsController.Pin().Get()
```

<a id="sym-851770"></a>

## UNodalOffsetTool::IsActive

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 292 · function

```
bool UNodalOffsetTool::IsActive() const
```

AST · строки 292–295

```
294 Возвращает bIsActive
```

<a id="sym-851771"></a>

## UNodalOffsetTool::GetOverlayMID

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 297 · function

```
UMaterialInstanceDynamic * UNodalOffsetTool::GetOverlayMID() const
```

AST · строки 297–300

```
299 Возвращает AlgoOverlayMIDs.FindRef(NodalOffsetAlgo->FriendlyName()).Get()
```

<a id="sym-851772"></a>

## UNodalOffsetTool::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 302 · function

```
bool UNodalOffsetTool::IsOverlayEnabled() const
```

Возвращает результат NodalOffsetAlgo->IsOverlayEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает NodalOffsetAlgo->IsOverlayEnabled()
```

<a id="sym-851773"></a>

## UNodalOffsetTool::StartCalibrationSession

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 307 · function

```
void UNodalOffsetTool::StartCalibrationSession()
```

AST · строки 307–314

```
309 Если (!SessionInfo.bIsActive)
311   Записывает в SessionInfo.bIsActive значение true
312   Записывает в SessionInfo.StartTime значение FDateTime::Now()
```

<a id="sym-851774"></a>

## UNodalOffsetTool::EndCalibrationSession

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 316 · function

```
void UNodalOffsetTool::EndCalibrationSession()
```

AST · строки 316–323

```
318 Если (SessionInfo.bIsActive)
320   Записывает в SessionInfo.bIsActive значение false
321   Записывает в SessionInfo.RowIndex значение -1
```

<a id="sym-851775"></a>

## UNodalOffsetTool::AdvanceSessionRowIndex

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 325 · function

```
uint32 UNodalOffsetTool::AdvanceSessionRowIndex()
```

AST · строки 325–329

```
327 Обновляет SessionInfo.RowIndex операцией += с 1
328 Возвращает SessionInfo.RowIndex
```

<a id="sym-851776"></a>

## UNodalOffsetTool::GetSessionSaveDir

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 331 · function

```
FString UNodalOffsetTool::GetSessionSaveDir() const
```

AST · строки 331–343

```
333 Объявляет — using namespace UE::CameraCalibration::Private;
335 Объявляет — const FString SessionDateString = SessionInfo.StartTime.ToString(TEXT("%Y-%m-%d"));
336 Объявляет — const FString SessionTimeString = SessionInfo.StartTime.ToString(TEXT("%H-%M-%S"));
337 Объявляет — const FString DatasetPrefix = TEXT("Dataset-") + NodalOffsetAlgo->ShortName().ToString() + TEXT("Algorithm-");
338 Объявляет — const FString DatasetDir = DatasetPrefix + SessionTimeString;
340 Объявляет — const FString ProjectSaveDir = FPaths::ProjectSavedDir() / TEXT("CameraCalibration") / TEXT("NodalOffset");
342 Возвращает ProjectSaveDir / SessionDateString / DatasetDir
```

<a id="sym-851777"></a>

## UNodalOffsetTool::GetRowFilename

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 345 · function

```
FString UNodalOffsetTool::GetRowFilename(int32 RowIndex) const
```

AST · строки 345–349

```
347 Объявляет — const FString RowNumString = TEXT("Row") + FString::FromInt(RowIndex) + TEXT("-");
348 Возвращает RowNumString
```

<a id="sym-851778"></a>

## UNodalOffsetTool::DeleteExportedRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 351 · function

```
void UNodalOffsetTool::DeleteExportedRow(const int32 & RowIndex) const
```

AST · строки 351–375

```
353 Если (!GetDefault<UCameraCalibrationSettings>()->IsCalibrationDatasetImportExportEnabled())
355   Завершает вызов без значения
359 Объявляет — const FString PathName = GetSessionSaveDir();
360 Объявляет — TArray<FString> FoundFiles;
361 Вызывает IFileManager::Get().FindFiles(FoundFiles, *PathName)
363 Объявляет — const FString RowNumString = GetRowFilename(RowIndex);
366 Перебор — for (const FString& File : FoundFiles)
368   Если (File.Contains(RowNumString))
370     Объявляет — const FString FullPath = PathName / File;
371     Вызывает IFileManager::Get().Delete(*FullPath)
372     Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Nodal Offset Tool removed calibration dataset file: %ls", *FullPath)
```

<a id="sym-851779"></a>

## UNodalOffsetTool::ExportCalibrationRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 377 · function

```
void UNodalOffsetTool::ExportCalibrationRow(int32 RowIndex,const TSharedRef<FJsonObject> & RowObject,const FImageView & RowImage)
```

AST · строки 377–411

```
379 Если (!GetDefault<UCameraCalibrationSettings>()->IsCalibrationDatasetImportExportEnabled())
381   Завершает вызов без значения
385 Вызывает StartCalibrationSession()
388 Объявляет — const FString PathName = GetSessionSaveDir();
389 Объявляет — const FString FileName = GetRowFilename(RowIndex) + FDateTime::Now().ToString(TEXT("%H-%M-%S"));
391 Объявляет — const FString JsonFileName = PathName / FileName + TEXT(".json");
392 Объявляет — const FString ImageFileName = PathName / FileName + TEXT(".png");
395 Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*JsonFileName)))
397   Объявляет — TSharedRef< TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(FileWriter.Get());
400   Вызывает FJsonSerializer::Serialize(RowObject, JsonWriter)
401   Вызывает FileWriter->Close()
403   Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Nodal Offset Tool wrote to dataset row file: %ls", *JsonFileName)
407 Если (RowImage.RawData != nullptr)
409   Вызывает FImageUtils::SaveImageByExtension(*ImageFileName, RowImage)
```

<a id="sym-851780"></a>

## UNodalOffsetTool::ExportSessionData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 413 · function

```
void UNodalOffsetTool::ExportSessionData(const TSharedRef<FJsonObject> & SessionDataObject)
```

AST · строки 413–453

```
415 Объявляет — using namespace UE::CameraCalibration::Private;
417 Если (!GetDefault<UCameraCalibrationSettings>()->IsCalibrationDatasetImportExportEnabled())
419   Завершает вызов без значения
423 Вызывает StartCalibrationSession()
426 Объявляет — const FString PathName = GetSessionSaveDir();
427 Объявляет — const FString FileName = TEXT("SessionData");
429 Объявляет — const FString SessionFileName = PathName / FileName + TEXT(".ucamcalib");
432 Если (IFileManager::Get().FileExists(*SessionFileName))
434   Вызывает IFileManager::Get().Delete(*SessionFileName)
438 Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*SessionFileName)))
440   Объявляет — TSharedRef< TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(FileWriter.Get());
442   Объявляет — const FString SessionDateTimeString = SessionInfo.StartTime.ToString(TEXT("%Y-%m-%d")) + TEXT("-") + SessionInfo.StartTime.ToString(TEXT("%H-%M-%S"));
444   Вызывает SessionDataObject->SetStringField(NodalOffsetTool::SessionDateTimeField, SessionDateTimeString)
445   Вызывает SessionDataObject->SetStringField(NodalOffsetTool::AlgoNameField, NodalOffsetAlgo->FriendlyName().ToString())
448   Вызывает FJsonSerializer::Serialize(SessionDataObject, JsonWriter)
449   Вызывает FileWriter->Close()
451   Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Nodal Offset Tool wrote to dataset session file: %ls", *SessionFileName)
```

<a id="sym-851781"></a>

## UNodalOffsetTool::ImportCalibrationDataset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.cpp, строка 455 · function

```
void UNodalOffsetTool::ImportCalibrationDataset()
```

AST · строки 455–614

```
457 Объявляет — using namespace UE::CameraCalibration::Private;
459 Если (!GetDefault<UCameraCalibrationSettings>()->IsCalibrationDatasetImportExportEnabled())
461   Завершает вызов без значения
465 Если (NodalOffsetAlgo->HasCalibrationData())
467   Объявляет — const FText ConfirmationMessage = LOCTEXT( "ImportDatasetConfirmationMessage", "There are existing calibration rows which will be removed during the import process. Do you want to proceed with the import?");
471   Если (FMessageDialog::Open(EAppMsgType::YesNo, ConfirmationMessage) == EAppReturnType::No)
473     Завершает вызов без значения
478 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
479 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
480 Объявляет — const FString Title = TEXT("Import Camera Calibration Dataset");
481 Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir() / TEXT("CameraCalibration") / TEXT("NodalOffset");
482 Объявляет — const FString DefaultFile = TEXT("");
483 Объявляет — const FString FileTypes = TEXT("Camera Calibration Dataset|*.ucamcalib");
484 Объявляет — const uint32 OpenFileFlags = 0;
487 Объявляет — TArray<FString> SelectedFileNames;
488 Объявляет — const bool bFileSelected = DesktopPlatform->OpenFileDialog(ParentWindowHandle, Title, DefaultPath, DefaultFile, FileTypes, OpenFileFlags, SelectedFileNames);
491 Если (!bFileSelected || SelectedFileNames.Num() < 1)
493   Завершает вызов без значения
497 Объявляет — const FString SessionFileName = FPaths::GetCleanFilename(SelectedFileNames[0]);
498 Объявляет — const FString SelectedDirectory = FPaths::GetPath(SelectedFileNames[0]);
501 Объявляет — TArray<FString> FoundFiles;
502 Объявляет — const FString FileExtension = TEXT(".json");
503 Вызывает IFileManager::Get().FindFiles(FoundFiles, *SelectedDirectory, *FileExtension)
506 Если (FoundFiles.Num() < 1)
508   Объявляет — const FText ErrorMessage = LOCTEXT("NoJsonFilesFound", "The selected directory has no .json files to import.");
509   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
510   Завершает вызов без значения
514 Объявляет — FDateTime ImportedSessionDateTime = FDateTime::Now();
516 Объявляет — const FString SessionFile = SelectedDirectory / SessionFileName;
519 Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*SessionFile)))
521   Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(FileReader.Get());
524   Объявляет — TSharedPtr<FJsonObject> JsonSessionData = MakeShared<FJsonObject>();
525   Если (FJsonSerializer::Deserialize(JsonReader, JsonSessionData))
528     Объявляет — FString SessionDateTimeString;
529     Если (JsonSessionData->TryGetStringField(NodalOffsetTool::SessionDateTimeField, SessionDateTimeString))
531       Вызывает ensureMsgf(FDateTime::Parse(SessionDateTimeString, ImportedSessionDateTime), TEXT("Failed to parse imported session date and time"))
533     Иначе
535       Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Nodal Offset Tool failed to deserialize the date/time from the session file: %ls", *SessionFile)
539     Объявляет — FString AlgoString;
540     Если (JsonSessionData->TryGetStringField(NodalOffsetTool::AlgoNameField, AlgoString))
543       Объявляет — const FName AlgoName = FName(*AlgoString);
544       Если (UCameraCalibrationSubsystem* Subsystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>())
546         Если (TSubclassOf<UCameraNodalOffsetAlgo> AlgoClass = Subsystem->GetCameraNodalOffsetAlgo(AlgoName))
548           Вызывает SetNodalOffsetAlgo(AlgoName)
550         Иначе
552           Объявляет — const FText ErrorMessage = LOCTEXT("UnknownCalibrationAlgo", "The selected dataset does not represent a nodal offset calibration. Choose a different .ucamcalib dataset file from a nodal offset calibration.");
553           Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
554           Завершает вызов без значения
558     Иначе
560       Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Nodal Offset Tool failed to deserialize the algo name from the session file: %ls", *SessionFile)
563     Вызывает NodalOffsetAlgo->ImportSessionData(JsonSessionData.ToSharedRef())
565   Иначе
567     Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Nodal Offset Tool failed to deserialize dataset session file: %ls", *SessionFile)
572 Вызывает NodalOffsetAlgo->PreImportCalibrationData()
575 Объявляет — int32 MaxRowIndex = -1;
577 Перебор — for (const FString& File : FoundFiles)
579   Объявляет — const FString JsonFileName = SelectedDirectory / File;
580   Объявляет — const FString ImageFileName = JsonFileName.Replace(TEXT(".json"), TEXT(".png"));
583   Объявляет — FImage RowImage;
584   Если (IFileManager::Get().FileExists(*ImageFileName))
586     Вызывает FImageUtils::LoadImage(*ImageFileName, RowImage)
590   Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*JsonFileName)))
592     Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(FileReader.Get());
595     Объявляет — TSharedPtr<FJsonObject> JsonRowData = MakeShared<FJsonObject>();
596     Если (FJsonSerializer::Deserialize(JsonReader, JsonRowData))
598       Объявляет — int32 RowNum = NodalOffsetAlgo->ImportCalibrationRow(JsonRowData.ToSharedRef(), RowImage);
599       Записывает в MaxRowIndex значение FMath::Max(MaxRowIndex, RowNum)
601     Иначе
603       Вызывает UE_LOGF(LogCameraCalibrationEditor, Verbose, "Nodal Offset Tool failed to deserialize the dataset row file: %ls", *JsonFileName)
608 Вызывает NodalOffsetAlgo->PostImportCalibrationData()
611 Записывает в SessionInfo.bIsActive значение true
612 Записывает в SessionInfo.StartTime значение ImportedSessionDateTime
613 Записывает в SessionInfo.RowIndex значение MaxRowIndex
```

<a id="sym-851782"></a>

## UNodalOffsetTool::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 46 · prototype

```
void UNodalOffsetTool::Initialize(TWeakPtr<FCameraCalibrationStepsController> InCameraCalibrationStepController)
```

[Разбор связанной реализации](symbols-0852.md#sym-851756)

Комментарий исходника

```
~ Begin UCameraCalibrationStep interface
```

<a id="sym-851783"></a>

## UNodalOffsetTool::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 47 · prototype

```
void UNodalOffsetTool::Shutdown()
```

[Разбор связанной реализации](symbols-0852.md#sym-851757)

<a id="sym-851784"></a>

## UNodalOffsetTool::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 48 · prototype

```
void UNodalOffsetTool::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0852.md#sym-851758)

<a id="sym-851785"></a>

## UNodalOffsetTool::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 49 · prototype

```
bool UNodalOffsetTool::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851759)

<a id="sym-851786"></a>

## UNodalOffsetTool::OnViewportMarqueeSelect

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 50 · prototype

```
bool UNodalOffsetTool::OnViewportMarqueeSelect(FVector2D StartPosition,FVector2D EndPosition)
```

[Разбор связанной реализации](symbols-0852.md#sym-851760)

<a id="sym-851787"></a>

## UNodalOffsetTool::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 51 · prototype

```
bool UNodalOffsetTool::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851761)

<a id="sym-851788"></a>

## UNodalOffsetTool::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 52 · prototype

```
TSharedRef<SWidget> UNodalOffsetTool::BuildUI()
```

[Разбор связанной реализации](symbols-0852.md#sym-851762)

<a id="sym-851789"></a>

## UNodalOffsetTool::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 53 · function

```
FName UNodalOffsetTool::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Nodal Offset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает TEXT("Nodal Offset")
```

<a id="sym-851790"></a>

## UNodalOffsetTool::DependsOnStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 54 · prototype

```
bool UNodalOffsetTool::DependsOnStep(UCameraCalibrationStep * Step) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851763)

<a id="sym-851791"></a>

## UNodalOffsetTool::Activate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 55 · prototype

```
void UNodalOffsetTool::Activate()
```

[Разбор связанной реализации](symbols-0852.md#sym-851764)

<a id="sym-851792"></a>

## UNodalOffsetTool::Deactivate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 56 · prototype

```
void UNodalOffsetTool::Deactivate()
```

[Разбор связанной реализации](symbols-0852.md#sym-851765)

<a id="sym-851793"></a>

## UNodalOffsetTool::GetCameraCalibrationStepsController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 57 · prototype

```
FCameraCalibrationStepsController * UNodalOffsetTool::GetCameraCalibrationStepsController() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851769)

<a id="sym-851794"></a>

## UNodalOffsetTool::IsActive

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 58 · prototype

```
bool UNodalOffsetTool::IsActive() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851770)

<a id="sym-851795"></a>

## UNodalOffsetTool::GetOverlayMID

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 59 · prototype

```
UMaterialInstanceDynamic * UNodalOffsetTool::GetOverlayMID() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851771)

<a id="sym-851796"></a>

## UNodalOffsetTool::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 60 · prototype

```
bool UNodalOffsetTool::IsOverlayEnabled() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851772)

<a id="sym-851797"></a>

## UNodalOffsetTool::SetNodalOffsetAlgo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 64 · prototype

```
void UNodalOffsetTool::SetNodalOffsetAlgo(const FName & AlgoName)
```

[Разбор связанной реализации](symbols-0852.md#sym-851766)

Комментарий исходника

```
Selects the nodal offset algorithm by name
```

<a id="sym-851798"></a>

## UNodalOffsetTool::GetNodalOffsetAlgo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 67 · prototype

```
UCameraNodalOffsetAlgo * UNodalOffsetTool::GetNodalOffsetAlgo() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851767)

Комментарий исходника

```
Returns the currently selected nodal offset algorithm
```

<a id="sym-851799"></a>

## UNodalOffsetTool::OnSaveCurrentNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 70 · prototype

```
void UNodalOffsetTool::OnSaveCurrentNodalOffset()
```

[Разбор связанной реализации](symbols-0852.md#sym-851768)

Комментарий исходника

```
Called by the UI when the user wants to save the nodal offset that the current algorithm is providing
```

<a id="sym-851800"></a>

## UNodalOffsetTool::StartCalibrationSession

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 73 · prototype

```
void UNodalOffsetTool::StartCalibrationSession()
```

[Разбор связанной реализации](symbols-0852.md#sym-851773)

Комментарий исходника

```
Initiate a new calibration session (if one is not already active)
```

<a id="sym-851801"></a>

## UNodalOffsetTool::EndCalibrationSession

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 76 · prototype

```
void UNodalOffsetTool::EndCalibrationSession()
```

[Разбор связанной реализации](symbols-0852.md#sym-851774)

Комментарий исходника

```
End the current calibration session
```

<a id="sym-851802"></a>

## UNodalOffsetTool::AdvanceSessionRowIndex

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 79 · prototype

```
uint32 UNodalOffsetTool::AdvanceSessionRowIndex()
```

[Разбор связанной реализации](symbols-0852.md#sym-851775)

Комментарий исходника

```
Increments the session index and returns its new value
```

<a id="sym-851803"></a>

## UNodalOffsetTool::ExportSessionData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 82 · prototype

```
void UNodalOffsetTool::ExportSessionData(const TSharedRef<FJsonObject> & SessionDataObject)
```

[Разбор связанной реализации](symbols-0852.md#sym-851780)

Комментарий исходника

```
Intended to be called by one of the algo objects. Exports the data needed by the algo for the current session to a .json file on disk.
```

<a id="sym-851804"></a>

## UNodalOffsetTool::ExportCalibrationRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 85 · prototype

```
void UNodalOffsetTool::ExportCalibrationRow(int32 RowIndex,const TSharedRef<FJsonObject> & RowObject,const FImageView & RowImage=FImageView ())
```

[Разбор связанной реализации](symbols-0852.md#sym-851779)

Комментарий исходника

```
Intended to be called by one of the algo objects. Exports the data associated with a single calibration row to a .json file on disk.
```

<a id="sym-851805"></a>

## UNodalOffsetTool::DeleteExportedRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 88 · prototype

```
void UNodalOffsetTool::DeleteExportedRow(const int32 & RowIndex) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851778)

Комментарий исходника

```
Intended to be called by one of the algo objects. Deletes the .json file with the input row index that was previously exported for this session.
```

<a id="sym-851806"></a>

## UNodalOffsetTool::ImportCalibrationDataset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 91 · prototype

```
void UNodalOffsetTool::ImportCalibrationDataset()
```

[Разбор связанной реализации](symbols-0852.md#sym-851781)

Комментарий исходника

```
Import a saved calibration data set from disk
```

<a id="sym-851807"></a>

## UNodalOffsetTool::GetSessionSaveDir

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 95 · prototype

```
FString UNodalOffsetTool::GetSessionSaveDir() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851776)

Комментарий исходника

```
Get the directory for the current session
```

<a id="sym-851808"></a>

## UNodalOffsetTool::GetRowFilename

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/NodalOffsetTool.h, строка 98 · prototype

```
FString UNodalOffsetTool::GetRowFilename(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851777)

Комментарий исходника

```
Get the filename of a row with the input index
```

<a id="sym-851809"></a>

## SCameraCalibrationCurveEditorPanel::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.cpp, строка 14 · function

```
void SCameraCalibrationCurveEditorPanel::Construct(const FArguments &,TSharedRef<FCurveEditor> InCurveEditor,TWeakPtr<ITimeSliderController> InTimeSliderControllerWeakPtr)
```

AST · строки 14–29

```
17 Вызывает SCurveEditorPanel::Construct( SCurveEditorPanel::FArguments() .ExternalTimeSliderController(InTimeSliderControllerWeakPtr.Pin()), InCurveEditor)
23 Записывает в CurveEditorWeakPtr значение InCurveEditor
26 Объявляет — const TSharedPtr<SCurveKeyDetailPanel> KeyDetailsViewPtr = GetKeyDetailsView();
27 Вызывает check(KeyDetailsViewPtr.IsValid())
28 Вызывает KeyDetailsViewPtr->SetEnabled(false)
```

<a id="sym-851810"></a>

## SCameraCalibrationCurveEditorPanel::MakeViewModeMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.cpp, строка 31 · function

```
TSharedRef<SWidget> SCameraCalibrationCurveEditorPanel::MakeViewModeMenu()
```

AST · строки 31–41

```
34 Объявляет — FMenuBuilder MenuBuilder(true, GetCommands());
36 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetViewModeAbsolute)
37 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetViewModeStacked)
38 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetViewModeNormalized)
40 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-851811"></a>

## SCameraCalibrationCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.cpp, строка 43 · function

```
TSharedRef<SWidget> SCameraCalibrationCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu()
```

AST · строки 43–71

```
45 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPtr = CurveEditorWeakPtr.Pin();
46 Вызывает check(CurveEditorPtr.IsValid())
49 Объявляет — FMenuBuilder MenuBuilder(true, CurveEditorPtr->GetCommands());
51 Вызывает MenuBuilder.BeginSection("TangentVisibility", LOCTEXT("CurveEditorMenuTangentVisibilityHeader", "Tangent Visibility"))
53 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetAllTangentsVisibility)
54 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetSelectedKeysTangentVisibility)
55 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetNoTangentsVisibility)
57 Вызывает MenuBuilder.EndSection()
59 Вызывает MenuBuilder.AddMenuSeparator()
60 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleAutoFrameCurveEditor)
61 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleShowCurveEditorCurveToolTips)
63 Вызывает MenuBuilder.BeginSection("Organize", LOCTEXT("CurveEditorMenuOrganizeHeader", "Organize"))
65 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleExpandCollapseNodes)
66 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleExpandCollapseNodesAndDescendants)
68 Вызывает MenuBuilder.EndSection()
70 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-851812"></a>

## SCameraCalibrationCurveEditorPanel::MakeGridSpacingMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.cpp, строка 73 · function

```
TSharedRef<SWidget> SCameraCalibrationCurveEditorPanel::MakeGridSpacingMenu()
```

AST · строки 73–98

```
75 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPtr = CurveEditorWeakPtr.Pin();
76 Вызывает check(CurveEditorPtr.IsValid())
78 Объявляет — TArray<SGridLineSpacingList::FNamedValue> SpacingAmounts;
79 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(0.1f, LOCTEXT("OneTenth", "0.1"), LOCTEXT("Description_OneTenth", "Set grid spacing to 1/10th")))
80 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(0.5f, LOCTEXT("OneHalf", "0.5"), LOCTEXT("Description_OneHalf", "Set grid spacing to 1/2")))
81 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(1.0f, LOCTEXT("One", "1"), LOCTEXT("Description_One", "Set grid spacing to 1")))
82 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(2.0f, LOCTEXT("Two", "2"), LOCTEXT("Description_Two", "Set grid spacing to 2")))
83 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(5.0f, LOCTEXT("Five", "5"), LOCTEXT("Description_Five", "Set grid spacing to 5")))
84 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(10.0f, LOCTEXT("Ten", "10"), LOCTEXT("Description_Ten", "Set grid spacing to 10")))
85 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(50.0f, LOCTEXT("Fifty", "50"), LOCTEXT("Description_50", "Set grid spacing to 50")))
86 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(100.0f, LOCTEXT("OneHundred", "100"), LOCTEXT("Description_OneHundred", "Set grid spacing to 100")))
87 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(TOptional<float>(), LOCTEXT("Automatic", "Automatic"), LOCTEXT("Description_Automatic", "Set grid spacing to automatic")))
89 Объявляет — TSharedRef<SWidget> OutputSnapWidget = SNew(SGridLineSpacingList) .DropDownValues(SpacingAmounts) .MinDesiredValueWidth(60) .Value_Lambda([CurveEditorPtr]() -> TOptional<float> { return CurveEditorPtr->FixedGridSpacingAttribute.Get(); }) .OnValueChanged_Lambda([CurveEditorPtr](TOptional<float> InNewOutputSnap) { CurveEditorPtr->FixedGridSpacingAttribute = InNewOutputSnap; }) .HeaderText(LOCTEXT("CurveEditorMenuGridSpacingHeader", "Grid Spacing"));
97 Возвращает OutputSnapWidget
```

<a id="sym-851813"></a>

## SCameraCalibrationCurveEditorPanel::MakeGridSpacingMenu::__anona9c265eb0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.cpp, строка 93 · function

```
TOptional<float> SCameraCalibrationCurveEditorPanel::MakeGridSpacingMenu::__anona9c265eb0102()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [CurveEditorPtr]
93 Возвращает CurveEditorPtr->FixedGridSpacingAttribute.Get()
```

<a id="sym-851814"></a>

## SCameraCalibrationCurveEditorPanel::MakeGridSpacingMenu::__anona9c265eb0202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.cpp, строка 94 · function

```
SCameraCalibrationCurveEditorPanel::MakeGridSpacingMenu::__anona9c265eb0202(TOptional<float> InNewOutputSnap)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [CurveEditorPtr]
94 Записывает в CurveEditorPtr->FixedGridSpacingAttribute значение InNewOutputSnap
```

<a id="sym-851815"></a>

## SCameraCalibrationCurveEditorPanel::GetToolbarExtender

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.cpp, строка 100 · function

```
TSharedPtr<FExtender> SCameraCalibrationCurveEditorPanel::GetToolbarExtender()
```

AST · строки 100–216

```
104 Объявляет — ICurveEditorModule& CurveEditorModule = FModuleManager::Get().LoadModuleChecked<ICurveEditorModule>("CurveEditor");
107 Объявляет — TArray<TSharedPtr<FExtender>> ToolbarExtenders;
112 Объявляет — TSharedPtr<FExtender> Extender = FExtender::Combine(ToolbarExtenders);
114 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolBarBuilder, TSharedRef<SCurveKeyDetailPanel> InKeyDetailsPanel, TSharedRef<SCameraCalibrationCurveEditorPanel> InEditorPanel) { ToolBarBuilder.BeginSection("View"); ToolBarBuilder.BeginStyleOverride("AssetEditorToolbar"); { // Dropdown Menu for choosing your viewing mode TAttribute<FSlateIcon> ViewModeIcon; ViewModeIcon.Bind(TAttribute<FSlateIcon>::FGetter::CreateLambda([InEditorPanel] { switch (InEditorPanel->GetViewMode()) { case ECurveEditorViewID::Absolute: return FCurveEditorCommands::Get().SetViewModeAbsolute->GetIcon(); case ECurveEditorViewID::Stacked: return FCurveEditorCommands::Get().SetViewModeStacked->GetIcon(); case ECurveEditorViewID::Normalized: return FCurveEditorCommands::Get().SetViewModeNormalized->GetIcon(); default: // EKeyGroupMode::None return FCurveEditorCommands::Get().SetAxisSnappingNone->GetIcon(); } })); ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(InEditorPanel, &SCameraCalibrationCurveEditorPanel::MakeViewModeMenu), LOCTEXT("ViewModeDropdown", "Curve View Modes"), LOCTEXT("ViewModeDropdownToolTip", "Choose the viewing mode for the curves."), ViewModeIcon); } ToolBarBuilder.EndSection(); ToolBarBuilder.BeginSection("Framing"); { // Framing ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().ZoomToFit); } ToolBarBuilder.EndSection(); ToolBarBuilder.BeginSection("Visibility"); { // Curve Visibility ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(InEditorPanel, &SCameraCalibrationCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu), LOCTEXT("CurveEditorCurveOptions", "Curves Options"), LOCTEXT("CurveEditorCurveOptionsToolTip", "Curve Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCurveEditor.VisibilityOptions")); } ToolBarBuilder.EndSection(); ToolBarBuilder.BeginSection("Key Details"); { ToolBarBuilder.AddWidget(InKeyDetailsPanel); } ToolBarBuilder.EndSection(); ToolBarBuilder.BeginSection("Tools"); { ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().DeactivateCurrentTool); } ToolBarBuilder.EndSection(); ToolBarBuilder.BeginSection("Adjustment"); { // Toggle Button for Value Snapping ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().ToggleOutputSnapping); // Dropdown Menu to choose the snapping scale. ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(InEditorPanel, &SCameraCalibrationCurveEditorPanel::MakeGridSpacingMenu), LOCTEXT("GridSnappingOptions", "Grid Snapping"), LOCTEXT("GridSnappingOptionsToolTip", "Choose the spacing between horizontal grid lines."), TAttribute<FSlateIcon>(), true); } ToolBarBuilder.EndSection(); ToolBarBuilder.BeginSection("Tangents"); { ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationCubicAuto); ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationCubicUser); ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationCubicBreak); ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationLinear); ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationConstant); } ToolBarBuilder.EndSection(); } }
205 Объявляет — const TSharedPtr<SCurveKeyDetailPanel> KeyDetailsViewPtr = GetKeyDetailsView();
206 Вызывает check(KeyDetailsViewPtr.IsValid())
208 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, GetCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, KeyDetailsViewPtr.ToSharedRef(), SharedThis(this)) )
215 Возвращает Extender
```

<a id="sym-851816"></a>

## SCameraCalibrationCurveEditorPanel::GetToolbarExtender::Local::FillToolbar

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.cpp, строка 116 · function

```
void SCameraCalibrationCurveEditorPanel::GetToolbarExtender::Local::FillToolbar(FToolBarBuilder & ToolBarBuilder,TSharedRef<SCurveKeyDetailPanel> InKeyDetailsPanel,TSharedRef<SCameraCalibrationCurveEditorPanel> InEditorPanel)
```

AST · строки 116–202

```
118 Вызывает ToolBarBuilder.BeginSection("View")
119 Вызывает ToolBarBuilder.BeginStyleOverride("AssetEditorToolbar")
122 Объявляет — TAttribute<FSlateIcon> ViewModeIcon;
123 Вызывает ViewModeIcon.Bind(TAttribute<FSlateIcon>::FGetter::CreateLambda([InEditorPanel] { switch (InEditorPanel->GetViewMode()) { case ECurveEditorViewID::Absolute: return FCurveEditorCommands::Get().SetViewModeAbsolute->GetIcon(); case ECurveEditorViewID::Stacked: return FCurveEditorCommands::Get().SetViewModeStacked->GetIcon(); case ECurveEditorViewID::Normalized: return FCurveEditorCommands::Get().SetViewModeNormalized->GetIcon(); default: // EKeyGroupMode::None return FCurveEditorCommands::Get().SetAxisSnappingNone->GetIcon(); } }))
137 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(InEditorPanel, &SCameraCalibrationCurveEditorPanel::MakeViewModeMenu), LOCTEXT("ViewModeDropdown", "Curve View Modes"), LOCTEXT("ViewModeDropdownToolTip", "Choose the viewing mode for the curves."), ViewModeIcon)
144 Вызывает ToolBarBuilder.EndSection()
146 Вызывает ToolBarBuilder.BeginSection("Framing")
149 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().ZoomToFit)
151 Вызывает ToolBarBuilder.EndSection()
153 Вызывает ToolBarBuilder.BeginSection("Visibility")
156 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(InEditorPanel, &SCameraCalibrationCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu), LOCTEXT("CurveEditorCurveOptions", "Curves Options"), LOCTEXT("CurveEditorCurveOptionsToolTip", "Curve Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCurveEditor.VisibilityOptions"))
164 Вызывает ToolBarBuilder.EndSection()
166 Вызывает ToolBarBuilder.BeginSection("Key Details")
168 Вызывает ToolBarBuilder.AddWidget(InKeyDetailsPanel)
170 Вызывает ToolBarBuilder.EndSection()
172 Вызывает ToolBarBuilder.BeginSection("Tools")
174 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().DeactivateCurrentTool)
176 Вызывает ToolBarBuilder.EndSection()
178 Вызывает ToolBarBuilder.BeginSection("Adjustment")
181 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().ToggleOutputSnapping)
184 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(InEditorPanel, &SCameraCalibrationCurveEditorPanel::MakeGridSpacingMenu), LOCTEXT("GridSnappingOptions", "Grid Snapping"), LOCTEXT("GridSnappingOptionsToolTip", "Choose the spacing between horizontal grid lines."), TAttribute<FSlateIcon>(), true)
192 Вызывает ToolBarBuilder.EndSection()
193 Вызывает ToolBarBuilder.BeginSection("Tangents")
195 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationCubicAuto)
196 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationCubicUser)
197 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationCubicBreak)
198 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationLinear)
199 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationConstant)
201 Вызывает ToolBarBuilder.EndSection()
```

<a id="sym-851817"></a>

## SCameraCalibrationCurveEditorPanel::GetToolbarExtender::Local::FillToolbar::__anona9c265eb0302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.cpp, строка 123 · function

```
SCameraCalibrationCurveEditorPanel::GetToolbarExtender::Local::FillToolbar::__anona9c265eb0302
```

Лямбда AST · строки 123–135

```
123 Захват лямбды — [InEditorPanel]
124 Выбор ветви — switch (InEditorPanel->GetViewMode())
126   Ветка ECurveEditorViewID::Absolute
127     Возвращает FCurveEditorCommands::Get().SetViewModeAbsolute->GetIcon()
128   Ветка ECurveEditorViewID::Stacked
129     Возвращает FCurveEditorCommands::Get().SetViewModeStacked->GetIcon()
130   Ветка ECurveEditorViewID::Normalized
131     Возвращает FCurveEditorCommands::Get().SetViewModeNormalized->GetIcon()
132   Ветка default
133     Возвращает FCurveEditorCommands::Get().SetAxisSnappingNone->GetIcon()
```

<a id="sym-851818"></a>

## SCameraCalibrationCurveEditorPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.h, строка 19 · function

```
SCameraCalibrationCurveEditorPanel::SLATE_BEGIN_ARGS(SCameraCalibrationCurveEditorPanel)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-851819"></a>

## SCameraCalibrationCurveEditorPanel::SLATE_END_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.h, строка 20 · prototype

```
SCameraCalibrationCurveEditorPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-851820"></a>

## SCameraCalibrationCurveEditorPanel::GetToolbarExtender

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.h, строка 27 · prototype

```
TSharedPtr<FExtender> SCameraCalibrationCurveEditorPanel::GetToolbarExtender()
```

[Разбор связанной реализации](symbols-0852.md#sym-851815)

Комментарий исходника

```
Copied from SCurveEditorPanel in order to have custom order and custom buttons in toolbar
```

<a id="sym-851821"></a>

## SCameraCalibrationCurveEditorPanel::MakeViewModeMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.h, строка 31 · prototype

```
TSharedRef<SWidget> SCameraCalibrationCurveEditorPanel::MakeViewModeMenu()
```

[Разбор связанной реализации](symbols-0852.md#sym-851810)

Комментарий исходника

```
Generate the View Mode dropdown toolbar widget
```

<a id="sym-851822"></a>

## SCameraCalibrationCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.h, строка 34 · prototype

```
TSharedRef<SWidget> SCameraCalibrationCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu()
```

[Разбор связанной реализации](symbols-0852.md#sym-851811)

Комментарий исходника

```
Generate the Curve View Options dropdown toolbar widget
```

<a id="sym-851823"></a>

## SCameraCalibrationCurveEditorPanel::MakeTimeSnapMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.h, строка 37 · prototype

```
TSharedRef<SWidget> SCameraCalibrationCurveEditorPanel::MakeTimeSnapMenu()
```

Комментарий исходника

```
Generate the Time Snap dropdown toolbar widget
```

<a id="sym-851824"></a>

## SCameraCalibrationCurveEditorPanel::MakeGridSpacingMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorPanel.h, строка 40 · prototype

```
TSharedRef<SWidget> SCameraCalibrationCurveEditorPanel::MakeGridSpacingMenu()
```

[Разбор связанной реализации](symbols-0852.md#sym-851812)

Комментарий исходника

```
Generate the Grid Spacing dropdown toolbar widget
```

<a id="sym-851825"></a>

## FCurveEditorContextMenu::BuildMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 25 · function

```
void FCurveEditorContextMenu::BuildMenu(FMenuBuilder & MenuBuilder,const TSharedRef<FCameraCalibrationCurveEditor> & CurveEditor,TOptional<FCurveModelID> HoveredCurveID)
```

AST · строки 25–131

```
27 Объявляет — int32 NumSelectedKeys = CurveEditor->GetSelection().Count();
29 Объявляет — TSharedPtr<FCameraCalibrationCurveEditor> LocalCurveEditor = CurveEditor;
31 Объявляет — const FCurveModel* HoveredCurve = HoveredCurveID.IsSet() ? CurveEditor->FindCurve(HoveredCurveID.GetValue()) : nullptr;
34 Объявляет — const FUIAction AddButtonAction ( FExecuteAction::CreateLambda([LocalCurveEditor]() { LocalCurveEditor->OnAddDataPointDelegate.ExecuteIfBound(); }) );
46 Если (NumSelectedKeys > 0 && !HoveredCurveID.IsSet())
48   Вызывает MenuBuilder.BeginSection("CurveEditorKeySection", FText::Format(LOCTEXT("CurveEditorKeySection", "{0} Selected {0}|plural(one=Key,other=Keys)"), NumSelectedKeys))
50   Объявляет — bool bIsReadOnly = false;
51   Если (HoveredCurve)
53     Записывает в bIsReadOnly значение HoveredCurve->IsReadOnly()
56   Если (!bIsReadOnly)
58     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().FlattenTangents)
59     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().StraightenTangents)
61     Вызывает MenuBuilder.AddMenuSeparator()
64     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicAuto)
65     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicUser)
66     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicBreak)
67     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationLinear)
68     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationConstant)
70     Вызывает MenuBuilder.AddMenuSeparator()
74   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ZoomToFit)
76   Вызывает MenuBuilder.EndSection()
78 Иначе
80   Объявляет — auto CreateUnselectedKeysMenu = [&MenuBuilder, &AddButtonAction](FName InExtensionHook, const TAttribute< FText >& InHeadingText, const bool bInIsCurveReadOnly) { MenuBuilder.BeginSection(InExtensionHook, InHeadingText); if (!bInIsCurveReadOnly) { // Add Curve Point MenuBuilder.AddMenuEntry( LOCTEXT("AddDataPointLabel", "Add Data Point"), LOCTEXT("AddDataPointTooltip", "Add a new key to all curves at the current time"), FSlateIcon(), AddButtonAction); MenuBuilder.AddMenuSeparator(); // View MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ZoomToFit); } MenuBuilder.EndSection(); };
101   Если (HoveredCurve)
103     Вызывает CreateUnselectedKeysMenu( TEXT("CurveEditorCurveSection"), FText::Format(LOCTEXT("CurveNameFormat", "Curve '{0}'"), HoveredCurve->GetLongDisplayName()), HoveredCurve->IsReadOnly())
108   Иначе
111     Объявляет — bool bIsReadOnly = true;
112     Объявляет — TSet<FCurveModelID> CurvesToAddTo;
113     Перебор — for(const FCurveModelID& CurveModelID : CurveEditor->GetEditedCurves())
115       Если (const FCurveModel* CurveModel = CurveEditor->FindCurve(CurveModelID))
117         Если (!CurveModel->IsReadOnly())
119           Записывает в bIsReadOnly значение false
120           Выходит из ближайшего цикла или switch — break;
125     Вызывает CreateUnselectedKeysMenu( TEXT("CurveEditorAllCurveSections"), LOCTEXT("CurveEditorAllCurveSections", "All Curves"), bIsReadOnly)
```

<a id="sym-851826"></a>

## FCurveEditorContextMenu::BuildMenu::__anon478134760102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 37 · function

```
FCurveEditorContextMenu::BuildMenu::__anon478134760102()
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [LocalCurveEditor]
38 Вызывает LocalCurveEditor->OnAddDataPointDelegate.ExecuteIfBound()
```

<a id="sym-851827"></a>

## FCurveEditorContextMenu::BuildMenu::__anon478134760202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 81 · function

```
FCurveEditorContextMenu::BuildMenu::__anon478134760202(FName InExtensionHook, const TAttribute< FText >& InHeadingText, const bool bInIsCurveReadOnly)
```

Лямбда AST · строки 81–99

```
80 Захват лямбды — [&MenuBuilder, &AddButtonAction]
82 Вызывает MenuBuilder.BeginSection(InExtensionHook, InHeadingText)
83 Если (!bInIsCurveReadOnly)
86   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddDataPointLabel", "Add Data Point"), LOCTEXT("AddDataPointTooltip", "Add a new key to all curves at the current time"), FSlateIcon(), AddButtonAction)
92   Вызывает MenuBuilder.AddMenuSeparator()
95   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ZoomToFit)
98 Вызывает MenuBuilder.EndSection()
```

<a id="sym-851828"></a>

## SCameraCalibrationCurveEditorView::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 134 · function

```
void SCameraCalibrationCurveEditorView::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 134–172

```
136 Объявляет — FArguments ParentArguments;
137 Вызывает ParentArguments.AutoSize(false)
139 Вызывает SCurveEditorViewAbsolute::Construct(ParentArguments, InCurveEditor)
142 Записывает в CameraCalibrationCurveToolTipWidget значение SNew(SToolTip) .BorderImage(FCoreStyle::Get().GetBrush("ToolTip.BrightBackground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SCameraCalibrationCurveEditorView::GetToolTipTitleText) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SCameraCalibrationCurveEditorView::GetToolTipKeyText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SCameraCalibrationCurveEditorView::GetToolTipValueText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] ]
171 Вызывает SetToolTip(CameraCalibrationCurveToolTipWidget)
```

<a id="sym-851829"></a>

## SCameraCalibrationCurveEditorView::GetToolTipTitleText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 174 · function

```
FText SCameraCalibrationCurveEditorView::GetToolTipTitleText() const
```

AST · строки 174–177

```
176 Возвращает CachedToolTipTitleText.IsSet() ? CachedToolTipTitleText.GetValue() : FText()
```

<a id="sym-851830"></a>

## SCameraCalibrationCurveEditorView::GetToolTipKeyText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 179 · function

```
FText SCameraCalibrationCurveEditorView::GetToolTipKeyText() const
```

AST · строки 179–182

```
181 Возвращает CachedToolTipKeyText.IsSet() ? CachedToolTipKeyText.GetValue() : FText()
```

<a id="sym-851831"></a>

## SCameraCalibrationCurveEditorView::GetToolTipValueText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 184 · function

```
FText SCameraCalibrationCurveEditorView::GetToolTipValueText() const
```

AST · строки 184–187

```
186 Возвращает CachedToolTipValueText.IsSet() ? CachedToolTipValueText.GetValue() : FText()
```

<a id="sym-851832"></a>

## SCameraCalibrationCurveEditorView::OnMouseButtonUp

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 189 · function

```
FReply SCameraCalibrationCurveEditorView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 189–207

```
191 Объявляет — FReply Reply = Super::OnMouseButtonUp(MyGeometry, MouseEvent);
193 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
199   Если (FSlateApplication::Get().AnyMenusVisible())
201     Вызывает CreateContextMenu(MyGeometry, MouseEvent)
202     Возвращает FReply::Handled()
206 Возвращает Reply
```

<a id="sym-851833"></a>

## SCameraCalibrationCurveEditorView::OnMouseMove

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 209 · function

```
FReply SCameraCalibrationCurveEditorView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 209–256

```
212 Если (ActiveContextMenu.Pin())
214   Возвращает FReply::Unhandled()
218 Объявляет — TOptional<FCurveModelID> OptionalCurveID = GetHoveredCurve();
219 Если (OptionalCurveID.IsSet())
221   Вызывает CameraCalibrationCurveToolTipWidget->SetVisibility(EVisibility::Visible)
223   Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
224   Объявляет — const FCurveModelID HoveredCurveID = OptionalCurveID.GetValue();
225   Объявляет — const FCurveModel* const HoveredCurve = CurveEditor->FindCurve(HoveredCurveID);
227   Если (HoveredCurve && Cast<ULensFile>(HoveredCurve->GetOwningObject()))
229     Объявляет — const FLensDataCurveModel* const LensDataCurveModel = static_cast<const FLensDataCurveModel* const>(HoveredCurve);
231     Объявляет — const FVector2D MousePixel = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
233     Объявляет — const FCurveEditorScreenSpace CurveSpace = GetCurveSpace(HoveredCurveID);
234     Объявляет — const double MouseTime = CurveSpace.ScreenToSeconds(MousePixel.X) - LensDataCurveModel->GetInputDisplayOffset();
235     Объявляет — const double EvaluatedTime = CurveEditor->GetCurveSnapMetrics(HoveredCurveID).SnapInputSeconds(MouseTime);
237     Объявляет — double EvaluatedValue = 0.0;
238     Вызывает LensDataCurveModel->Evaluate(EvaluatedTime, EvaluatedValue)
240     Записывает в CachedToolTipTitleText значение FText::Format(LOCTEXT("CurveEditorTooltipName", "{0} Curve"), LensDataCurveModel->GetLongDisplayName())
241     Записывает в CachedToolTipKeyText значение FText::Format(LOCTEXT("CurveEditorTime", "{0}: {1}"), LensDataCurveModel->GetKeyLabel(), EvaluatedTime)
242     Записывает в CachedToolTipValueText значение FText::Format(LOCTEXT("CurveEditorValue", "Evaluated Value: {0}{1} {2}"), LensDataCurveModel->GetValueUnitPrefixLabel(), EvaluatedValue, LensDataCurveModel->GetValueUnitSuffixLabel())
245 Иначе
248   Вызывает CameraCalibrationCurveToolTipWidget->SetVisibility(EVisibility::Collapsed)
250   Вызывает CachedToolTipTitleText.Reset()
251   Вызывает CachedToolTipKeyText.Reset()
252   Вызывает CachedToolTipValueText.Reset()
255 Возвращает Super::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-851834"></a>

## SCameraCalibrationCurveEditorView::IsTimeSnapEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 258 · function

```
bool SCameraCalibrationCurveEditorView::IsTimeSnapEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 258–262

```
261 Возвращает false
```

<a id="sym-851835"></a>

## SCameraCalibrationCurveEditorView::PaintView

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 264 · function

```
void SCameraCalibrationCurveEditorView::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 264–298

```
266 Вызывает Super::PaintView(Args, AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, InWidgetStyle, bParentEnabled)
268 Объявляет — TArray<FCurveModelID> CurveIDs;
269 Объявляет — const int NumCurveKeys = CurveInfoByID.GetKeys(CurveIDs);
271 Если (NumCurveKeys > 0)
273   Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
274   Объявляет — const FCurveModel* const Curve = CurveEditor->FindCurve(CurveIDs[0]);
276   Если (Curve && Cast<ULensFile>(Curve->GetOwningObject()))
278     Объявляет — const FLensDataCurveModel* const LensDataCurveModel = static_cast<const FLensDataCurveModel* const>(Curve);
281     Объявляет — const FText AxisDescriptor = FText::Format(LOCTEXT("CurveEditorAxisDescriptor", "X-Axis: {0}   Y-Axis: {1} {2}"), LensDataCurveModel->GetKeyLabel(), LensDataCurveModel->GetLongDisplayName(), LensDataCurveModel->GetValueLabel());
283     Объявляет — const FSlateFontInfo FontInfo = FAppStyle::Get().GetFontStyle("CurveEd.LabelFont");
284     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
285     Объявляет — const ESlateDrawEffect DrawEffects = ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
287     Объявляет — const int32 LabelLayerId = BaseLayerId + CurveViewConstants::ELayerOffset::Labels;
289     Объявляет — const FVector2D ViewSize = GetViewSpace().GetPhysicalSize();
290     Объявляет — const FVector2D LabelSize = FontMeasure->Measure(AxisDescriptor, FontInfo);
291     Объявляет — const FVector2D LabelOffset = FVector2D(20.0f, 5.0f);
292     Объявляет — const FVector2D LabelPosition = ViewSize - LabelSize - LabelOffset;
293     Объявляет — const FPaintGeometry LabelGeometry = AllottedGeometry.ToPaintGeometry(FSlateLayoutTransform(LabelPosition));
295     Вызывает FSlateDrawElement::MakeText(OutDrawElements, LabelLayerId + 1, LabelGeometry, AxisDescriptor, FontInfo, DrawEffects, FLinearColor::White)
```

<a id="sym-851836"></a>

## SCameraCalibrationCurveEditorView::CreateContextMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.cpp, строка 300 · function

```
void SCameraCalibrationCurveEditorView::CreateContextMenu(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 300–322

```
302 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
303 Объявляет — const TSharedPtr<SCurveEditorPanel> EditorPanel = CurveEditor.IsValid() ? CurveEditor->GetPanel() : nullptr;
304 Если (!CurveEditor || !EditorPanel)
306   Завершает вызов без значения
310 Объявляет — const TSharedPtr<FCameraCalibrationCurveEditor> CameraCalibrationCurveEditor = StaticCastSharedPtr<FCameraCalibrationCurveEditor>(CurveEditor);
312 Объявляет — constexpr bool bCloseAfterSelection = true;
313 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, EditorPanel->GetCommands());
315 Вызывает FCurveEditorContextMenu::BuildMenu(MenuBuilder, CameraCalibrationCurveEditor.ToSharedRef(), GetHoveredCurve())
318 Объявляет — const FWidgetPath WidgetPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath();
319 Записывает в ActiveContextMenu значение FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-851837"></a>

## SCameraCalibrationCurveEditorView::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.h, строка 18 · prototype

```
void SCameraCalibrationCurveEditorView::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0852.md#sym-851828)

<a id="sym-851838"></a>

## SCameraCalibrationCurveEditorView::IsTimeSnapEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.h, строка 21 · prototype

```
bool SCameraCalibrationCurveEditorView::IsTimeSnapEnabled() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851834)

Комментарий исходника

```
~ Begin SInteractiveCurveEditorView interface
```

<a id="sym-851839"></a>

## SCameraCalibrationCurveEditorView::PaintView

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.h, строка 26 · prototype

```
void SCameraCalibrationCurveEditorView::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0852.md#sym-851835)

Комментарий исходника

```
~ Begin SCurveEditorView Interface0
```

<a id="sym-851840"></a>

## SCameraCalibrationCurveEditorView::OnMouseButtonUp

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.h, строка 31 · prototype

```
FReply SCameraCalibrationCurveEditorView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851832)

Комментарий исходника

```
~ Begin SInteractiveCurveEditorView interface
```

<a id="sym-851841"></a>

## SCameraCalibrationCurveEditorView::OnMouseMove

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.h, строка 32 · prototype

```
FReply SCameraCalibrationCurveEditorView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851833)

<a id="sym-851842"></a>

## SCameraCalibrationCurveEditorView::CreateContextMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.h, строка 36 · prototype

```
void SCameraCalibrationCurveEditorView::CreateContextMenu(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0852.md#sym-851836)

Комментарий исходника

```
Create context menu for Editor View widget
```

<a id="sym-851843"></a>

## SCameraCalibrationCurveEditorView::GetToolTipTitleText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.h, строка 39 · prototype

```
FText SCameraCalibrationCurveEditorView::GetToolTipTitleText() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851829)

Комментарий исходника

```
Get the title text to use in the curve tooltip
```

<a id="sym-851844"></a>

## SCameraCalibrationCurveEditorView::GetToolTipKeyText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.h, строка 42 · prototype

```
FText SCameraCalibrationCurveEditorView::GetToolTipKeyText() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851830)

Комментарий исходника

```
Get the key text to use in the curve tooltip
```

<a id="sym-851845"></a>

## SCameraCalibrationCurveEditorView::GetToolTipValueText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationCurveEditorView.h, строка 45 · prototype

```
FText SCameraCalibrationCurveEditorView::GetToolTipValueText() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851831)

Комментарий исходника

```
Get the value text to use in the curve tooltip
```

<a id="sym-851846"></a>

## FLinkedTreeItem::FLinkedTreeItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 19 · function

```
FLinkedTreeItem::FLinkedTreeItem(const FLinkedItem & InItem,bool bInIsSelected)
```

AST · строки 19–22

```
20 Инициализирует — : Item(InItem) , bIsSelected(bInIsSelected)
22 Пустое тело функции.
```

<a id="sym-851847"></a>

## FLinkedTreeItem::~FLinkedTreeItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 24 · prototype

```
FLinkedTreeItem::~FLinkedTreeItem()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-851848"></a>

## FLinkedTreeItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 27 · prototype

```
TSharedRef<ITableRow> FLinkedTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-851849"></a>

## FLinkedTreeItem::GetChildren

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 30 · function

```
const TArray<TSharedPtr<FLinkedTreeItem>> & FLinkedTreeItem::GetChildren() const
```

Границы Ctags · строки 30–30

```
30 Возвращает Children
```

<a id="sym-851850"></a>

## FLinkedTreeItem::AddChild

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 32 · function

```
void FLinkedTreeItem::AddChild(const TSharedPtr<FLinkedTreeItem> & InChild)
```

Передаёт управление Children.Add с аргументами InChild. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает Children.Add(InChild)
```

<a id="sym-851851"></a>

## FLinkedTreeItem::IsSelected

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 35 · function

```
bool FLinkedTreeItem::IsSelected() const
```

AST · строки 35–35

```
35 Возвращает bIsSelected
```

<a id="sym-851852"></a>

## FLinkedTreeItem::GetItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 38 · function

```
const FLinkedItem & FLinkedTreeItem::GetItem() const
```

Границы Ctags · строки 38–38

```
38 Возвращает Item
```

<a id="sym-851853"></a>

## FLinkedTreeItem::AddItemToSelectedLinkedItems

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 41 · function

```
void FLinkedTreeItem::AddItemToSelectedLinkedItems(TArray<FLinkedItem> & SelectedLinkedItems)
```

AST · строки 41–52

```
43 Перебор — for (const TSharedPtr<FLinkedTreeItem>& ChildItem : Children)
45   Вызывает ChildItem->AddItemToSelectedLinkedItems(SelectedLinkedItems)
48 Если (bIsSelected)
50   Вызывает SelectedLinkedItems.Add(Item)
```

<a id="sym-851854"></a>

## FLinkedTreeItem::GetIsSelectedCheckState

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 55 · function

```
ECheckBoxState FLinkedTreeItem::GetIsSelectedCheckState() const
```

Выбирает возвращаемое выражение по условию bIsSelected. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 55–55

```
55 Возвращает bIsSelected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-851855"></a>

## FLinkedTreeItem::OnCheckStateChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 56 · function

```
void FLinkedTreeItem::OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 56–56

```
56 Записывает в bIsSelected значение NewState == ECheckBoxState::Checked
```

<a id="sym-851856"></a>

## FLinkedFocusTreeItem::FLinkedFocusTreeItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 77 · function

```
FLinkedFocusTreeItem::FLinkedFocusTreeItem(const FLinkedItem & InItem,bool bInIsSelected)
```

AST · строки 77–79

```
78 Инициализирует — : FLinkedTreeItem(InItem, bInIsSelected)
79 Пустое тело функции.
```

<a id="sym-851857"></a>

## FLinkedFocusTreeItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 81 · function

```
TSharedRef<ITableRow> FLinkedFocusTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 81–108

```
83 Объявляет — const FName PointName = FBaseLensTable::GetFriendlyPointName(Item.Category);
84 Объявляет — const FText FocusLabel = FText::Format(LOCTEXT("FocusLabel", "{0}. Focus: {1}"), FText::FromName(PointName), Item.Focus);
86 Возвращает SNew(STableRow<TSharedPtr<FLinkedTreeItem>>, InOwnerTable) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FLinkedFocusTreeItem::GetIsSelectedCheckState) .OnCheckStateChanged(this, &FLinkedFocusTreeItem::OnCheckStateChanged) ] +SHorizontalBox::Slot() .Padding(5.0f, 5.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FocusLabel) ] ]
```

<a id="sym-851858"></a>

## FLinkedFocusTreeItem::OnCheckStateChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 111 · function

```
void FLinkedFocusTreeItem::OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 111–120

```
113 Вызывает FLinkedTreeItem::OnCheckStateChanged(NewState)
116 Перебор — for (const TSharedPtr<FLinkedTreeItem>& Child : Children)
118   Записывает в Child->bIsSelected значение bIsSelected
```

<a id="sym-851859"></a>

## FLinkedZoomTreeItem::FLinkedZoomTreeItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 126 · function

```
FLinkedZoomTreeItem::FLinkedZoomTreeItem(const FLinkedItem & InItem,bool bInIsSelected,const TSharedPtr<FLinkedTreeItem> & InParent)
```

AST · строки 126–130

```
127 Инициализирует — : FLinkedTreeItem(InItem, bInIsSelected)
129 Записывает в Parent значение InParent
```

<a id="sym-851860"></a>

## FLinkedZoomTreeItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 132 · function

```
TSharedRef<ITableRow> FLinkedZoomTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 132–161

```
134 Объявляет — const FName PointName = FBaseLensTable::GetFriendlyPointName(Item.Category);
135 Объявляет — const FText ZoomLabel = Parent.IsValid() ? FText::Format(LOCTEXT("ZoomLabel", "Zoom: {0}"), Item.Zoom.GetValue()) : FText::Format(LOCTEXT("StandaloneZoomLabel", "{0}. Focus: {1}, Zoom: {2}"), FText::FromName(PointName), Item.Focus, Item.Zoom.GetValue());
139 Возвращает SNew(STableRow<TSharedPtr<FLinkedTreeItem>>, InOwnerTable) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FLinkedZoomTreeItem::GetIsSelectedCheckState) .OnCheckStateChanged(this, &FLinkedZoomTreeItem::OnCheckStateChanged) ] +SHorizontalBox::Slot() .Padding(5.0f, 5.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(ZoomLabel) ] ]
```

<a id="sym-851861"></a>

## SCameraCalibrationLinkedPointsDialog::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 164 · function

```
void SCameraCalibrationLinkedPointsDialog::Construct(const FArguments & InArgs,ULensFile * InLensFile,const FLinkedItem & InInitialItem)
```

AST · строки 164–239

```
166 Записывает в WeakLensFile значение InLensFile
167 Записывает в InitialItem значение InInitialItem
168 Записывает в LinkedItemMode значение InArgs._LinkedItemMode
169 Записывает в OnApplyLinkedAction значение InArgs._OnApplyLinkedAction
171 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SNew(STextBlock).Text(InArgs._DialogText) ] ] +SVerticalBox::Slot() .Padding(5.0f, 5.0f) .FillHeight(1.f) [ SAssignNew(LinkedItemsTree, STreeView<TSharedPtr<FLinkedTreeItem>>) .TreeItemsSource(&LinkedItems) .OnGenerateRow_Lambda([](TSharedPtr<FLinkedTreeItem> InItem, const TSharedRef<STableViewBase>& OwnerTable) { return InItem->MakeTreeRowWidget(OwnerTable); }) .OnGetChildren_Lambda([](TSharedPtr<FLinkedTreeItem> InItem, TArray<TSharedPtr<FLinkedTreeItem>>& OutNodes) { OutNodes = InItem->GetChildren(); }) .ClearSelectionOnClick(false) ] +SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ InArgs._Content.Widget ] +SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SCameraCalibrationLinkedPointsDialog::OnAcceptButtonClicked) .HAlign(HAlign_Center) .Text(InArgs._AcceptButtonText) ] +SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SCameraCalibrationLinkedPointsDialog::OnCancelButtonClicked) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelLabel", "Cancel")) ] ] ] ]
238 Вызывает UpdateLinkedItems()
```

<a id="sym-851862"></a>

## SCameraCalibrationLinkedPointsDialog::Construct::__anon2adcaa730102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 194 · function

```
SCameraCalibrationLinkedPointsDialog::Construct::__anon2adcaa730102(TSharedPtr<FLinkedTreeItem> InItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — []
194 Возвращает InItem->MakeTreeRowWidget(OwnerTable)
```

<a id="sym-851863"></a>

## SCameraCalibrationLinkedPointsDialog::Construct::__anon2adcaa730202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 195 · function

```
SCameraCalibrationLinkedPointsDialog::Construct::__anon2adcaa730202(TSharedPtr<FLinkedTreeItem> InItem, TArray<TSharedPtr<FLinkedTreeItem>>& OutNodes)
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — []
195 Записывает в OutNodes значение InItem->GetChildren()
```

<a id="sym-851864"></a>

## SCameraCalibrationLinkedPointsDialog::OpenWindow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 241 · function

```
void SCameraCalibrationLinkedPointsDialog::OpenWindow(const FText & WindowTitle,const TSharedRef<SCameraCalibrationLinkedPointsDialog> & DialogBox)
```

AST · строки 241–251

```
243 Объявляет — TSharedRef<SWindow> ModalWindow = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(570, 420));
247 Записывает в DialogBox->WindowWeakPtr значение ModalWindow
248 Вызывает ModalWindow->SetContent(DialogBox)
250 Вызывает GEditor->EditorAddModalWindow(ModalWindow)
```

<a id="sym-851865"></a>

## SCameraCalibrationLinkedPointsDialog::UpdateLinkedItems

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 253 · function

```
void SCameraCalibrationLinkedPointsDialog::UpdateLinkedItems()
```

AST · строки 253–339

```
255 Вызывает LinkedItems.Empty()
257 Если (!WeakLensFile.IsValid())
259   Вызывает LinkedItemsTree->RequestTreeRefresh()
260   Завершает вызов без значения
263 Объявляет — const FBaseLensTable* const BaseDataTable = WeakLensFile.Get()->GetDataTable(InitialItem.Category);
264 Если (!ensure(BaseDataTable))
266   Вызывает LinkedItemsTree->RequestTreeRefresh()
267   Завершает вызов без значения
270 Если (LinkedItemMode == ELinkedItemMode::Zoom && InitialItem.Zoom.IsSet())
275   Объявляет — constexpr bool bIsSelected = true;
276   Вызывает LinkedItems.Add(MakeShared<FLinkedZoomTreeItem>(InitialItem, bIsSelected, nullptr))
278   Вызывает BaseDataTable->ForEachLinkedFocusPoint([this, InitialZoom = InitialItem.Zoom.GetValue()](const FBaseFocusPoint& InFocusPoint, ELensDataCategory InCategory, FLinkPointMetadata LinkPointMeta) { for (int32 Index = 0; Index < InFocusPoint.GetNumPoints(); ++Index) { const float Zoom = InFocusPoint.GetZoom(Index); if (!FMath::IsNearlyEqual(Zoom ,InitialZoom, WeakLensFile->InputTolerance)) { continue; } FLinkedItem LinkedZoomItem(InCategory, InFocusPoint.GetFocus(), Zoom); LinkedItems.Add(MakeShared<FLinkedZoomTreeItem>(LinkedZoomItem, LinkPointMeta.bRemoveByDefault, nullptr)); } }, InitialItem.Focus, WeakLensFile->InputTolerance)
293 Иначе
296   Вызывает BaseDataTable->ForEachFocusPoint([this, Category = InitialItem.Category](const FBaseFocusPoint& InFocusPoint) { //Add entry for focus FLinkedItem FocusLinkedItem(Category, InFocusPoint.GetFocus()); constexpr bool bIsSelected = true; const TSharedPtr<FLinkedFocusTreeItem> FocusTreeItem = MakeShared<FLinkedFocusTreeItem>(FocusLinkedItem, bIsSelected); LinkedItems.Add(FocusTreeItem); LinkedItemsTree->SetItemExpansion(FocusTreeItem, true); if (LinkedItemMode == ELinkedItemMode::Both) { for (int32 Index = 0; Index < InFocusPoint.GetNumPoints(); ++Index) { //Add zoom points for this focus FLinkedItem ZoomLinkedItem(Category, InFocusPoint.GetFocus(), InFocusPoint.GetZoom(Index)); FocusTreeItem->AddChild(MakeShared<FLinkedZoomTreeItem>(ZoomLinkedItem, bIsSelected, FocusTreeItem)); } } }, InitialItem.Focus)
318   Вызывает BaseDataTable->ForEachLinkedFocusPoint([this](const FBaseFocusPoint& InFocusPoint, ELensDataCategory InCategory, FLinkPointMetadata LinkPointMeta) { FLinkedItem FocusLinkedItem(InCategory, InFocusPoint.GetFocus()); const TSharedPtr<FLinkedFocusTreeItem> FocusTreeItem = MakeShared<FLinkedFocusTreeItem>(FocusLinkedItem, LinkPointMeta.bRemoveByDefault); LinkedItems.Add(FocusTreeItem); LinkedItemsTree->SetItemExpansion(FocusTreeItem, true); if (LinkedItemMode == ELinkedItemMode::Both) { for(int32 Index = 0; Index < InFocusPoint.GetNumPoints(); ++Index) { //Add zoom points for this focus FLinkedItem ZoomLinkedItem(InCategory, InFocusPoint.GetFocus(), InFocusPoint.GetZoom(Index)); FocusTreeItem->AddChild(MakeShared<FLinkedZoomTreeItem>(ZoomLinkedItem, LinkPointMeta.bRemoveByDefault, FocusTreeItem)); } } }, InitialItem.Focus, WeakLensFile->InputTolerance)
338 Вызывает LinkedItemsTree->RequestTreeRefresh()
```

<a id="sym-851866"></a>

## SCameraCalibrationLinkedPointsDialog::UpdateLinkedItems::__anon2adcaa730302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 279 · function

```
SCameraCalibrationLinkedPointsDialog::UpdateLinkedItems::__anon2adcaa730302(const FBaseFocusPoint& InFocusPoint, ELensDataCategory InCategory, FLinkPointMetadata LinkPointMeta)
```

Лямбда AST · строки 279–291

```
278 Захват лямбды — [this, InitialZoom = InitialItem.Zoom.GetValue()]
280 Цикл — for (int32 Index = 0; Index < InFocusPoint.GetNumPoints(); ++Index)
282   Объявляет — const float Zoom = InFocusPoint.GetZoom(Index);
283   Если (!FMath::IsNearlyEqual(Zoom ,InitialZoom, WeakLensFile->InputTolerance))
285     Переходит к следующей итерации — continue;
288   Объявляет — FLinkedItem LinkedZoomItem(InCategory, InFocusPoint.GetFocus(), Zoom);
289   Вызывает LinkedItems.Add(MakeShared<FLinkedZoomTreeItem>(LinkedZoomItem, LinkPointMeta.bRemoveByDefault, nullptr))
```

<a id="sym-851867"></a>

## SCameraCalibrationLinkedPointsDialog::UpdateLinkedItems::__anon2adcaa730402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 297 · function

```
SCameraCalibrationLinkedPointsDialog::UpdateLinkedItems::__anon2adcaa730402(const FBaseFocusPoint& InFocusPoint)
```

Лямбда AST · строки 297–316

```
296 Захват лямбды — [this, Category = InitialItem.Category]
299 Объявляет — FLinkedItem FocusLinkedItem(Category, InFocusPoint.GetFocus());
301 Объявляет — constexpr bool bIsSelected = true;
302 Объявляет — const TSharedPtr<FLinkedFocusTreeItem> FocusTreeItem = MakeShared<FLinkedFocusTreeItem>(FocusLinkedItem, bIsSelected);
303 Вызывает LinkedItems.Add(FocusTreeItem)
305 Вызывает LinkedItemsTree->SetItemExpansion(FocusTreeItem, true)
307 Если (LinkedItemMode == ELinkedItemMode::Both)
309   Цикл — for (int32 Index = 0; Index < InFocusPoint.GetNumPoints(); ++Index)
312     Объявляет — FLinkedItem ZoomLinkedItem(Category, InFocusPoint.GetFocus(), InFocusPoint.GetZoom(Index));
313     Вызывает FocusTreeItem->AddChild(MakeShared<FLinkedZoomTreeItem>(ZoomLinkedItem, bIsSelected, FocusTreeItem))
```

<a id="sym-851868"></a>

## SCameraCalibrationLinkedPointsDialog::UpdateLinkedItems::__anon2adcaa730502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 319 · function

```
SCameraCalibrationLinkedPointsDialog::UpdateLinkedItems::__anon2adcaa730502(const FBaseFocusPoint& InFocusPoint, ELensDataCategory InCategory, FLinkPointMetadata LinkPointMeta)
```

Лямбда AST · строки 319–335

```
318 Захват лямбды — [this]
320 Объявляет — FLinkedItem FocusLinkedItem(InCategory, InFocusPoint.GetFocus());
321 Объявляет — const TSharedPtr<FLinkedFocusTreeItem> FocusTreeItem = MakeShared<FLinkedFocusTreeItem>(FocusLinkedItem, LinkPointMeta.bRemoveByDefault);
323 Вызывает LinkedItems.Add(FocusTreeItem)
324 Вызывает LinkedItemsTree->SetItemExpansion(FocusTreeItem, true)
326 Если (LinkedItemMode == ELinkedItemMode::Both)
328   Цикл — for(int32 Index = 0; Index < InFocusPoint.GetNumPoints(); ++Index)
331     Объявляет — FLinkedItem ZoomLinkedItem(InCategory, InFocusPoint.GetFocus(), InFocusPoint.GetZoom(Index));
332     Вызывает FocusTreeItem->AddChild(MakeShared<FLinkedZoomTreeItem>(ZoomLinkedItem, LinkPointMeta.bRemoveByDefault, FocusTreeItem))
```

<a id="sym-851869"></a>

## SCameraCalibrationLinkedPointsDialog::OnAcceptButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 341 · function

```
FReply SCameraCalibrationLinkedPointsDialog::OnAcceptButtonClicked()
```

AST · строки 341–358

```
343 Объявляет — TArray<FLinkedItem> SelectedLinkedItems;
345 Перебор — for (const TSharedPtr<FLinkedTreeItem>& TreeItem : LinkedItems)
347   Вызывает TreeItem->AddItemToSelectedLinkedItems(SelectedLinkedItems)
350 Вызывает OnApplyLinkedAction.ExecuteIfBound(SelectedLinkedItems)
352 Если (WindowWeakPtr.IsValid())
354   Вызывает WindowWeakPtr.Pin()->RequestDestroyWindow()
357 Возвращает FReply::Handled()
```

<a id="sym-851870"></a>

## SCameraCalibrationLinkedPointsDialog::OnCancelButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.cpp, строка 360 · function

```
FReply SCameraCalibrationLinkedPointsDialog::OnCancelButtonClicked()
```

AST · строки 360–368

```
362 Если (WindowWeakPtr.IsValid())
364   Вызывает WindowWeakPtr.Pin()->RequestDestroyWindow()
367 Возвращает FReply::Handled()
```

<a id="sym-851871"></a>

## SCameraCalibrationLinkedPointsDialog::FLinkedItem::FLinkedItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.h, строка 24 · function

```
SCameraCalibrationLinkedPointsDialog::FLinkedItem::FLinkedItem(ELensDataCategory InCategory,float InFocus)
```

AST · строки 24–27

```
25 Инициализирует — : Category(InCategory) , Focus(InFocus)
27 Пустое тело функции.
```

<a id="sym-851872"></a>

## SCameraCalibrationLinkedPointsDialog::FLinkedItem::FLinkedItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.h, строка 29 · function

```
SCameraCalibrationLinkedPointsDialog::FLinkedItem::FLinkedItem(ELensDataCategory InCategory,float InFocus,float InZoom)
```

AST · строки 29–33

```
30 Инициализирует — : Category(InCategory) , Focus(InFocus) , Zoom(InZoom)
33 Пустое тело функции.
```

<a id="sym-851873"></a>

## SCameraCalibrationLinkedPointsDialog::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.h, строка 53 · prototype

```
SCameraCalibrationLinkedPointsDialog::DECLARE_DELEGATE_OneParam(FOnApplyLinkedAction,const TArray<FLinkedItem> &)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnApplyLinkedAction,const TArray<FLinkedItem> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-851874"></a>

## SCameraCalibrationLinkedPointsDialog::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.h, строка 55 · function

```
SCameraCalibrationLinkedPointsDialog::SLATE_BEGIN_ARGS(SCameraCalibrationLinkedPointsDialog)
```

AST · строки 55–57

```
56 Инициализирует — : _AcceptButtonText(NSLOCTEXT("SCameraCalibrationLinkedPointsDialog", "AcceptLabel", "Accept"))
57 Пустое тело функции.
```

<a id="sym-851875"></a>

## SCameraCalibrationLinkedPointsDialog::SLATE_ARGUMENT

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.h, строка 58 · prototype

```
SCameraCalibrationLinkedPointsDialog::SLATE_ARGUMENT(ELinkedItemMode,LinkedItemMode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-851876"></a>

## SCameraCalibrationLinkedPointsDialog::OpenWindow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.h, строка 73 · prototype

```
void SCameraCalibrationLinkedPointsDialog::OpenWindow(const FText & WindowTitle,const TSharedRef<SCameraCalibrationLinkedPointsDialog> & DialogBox)
```

[Разбор связанной реализации](symbols-0852.md#sym-851864)

Комментарий исходника

```
Open a new linked points window and block until the window is closed
@param WindowTitle The title of the window
@param DialogBox The dialog widget to display in the window
```

<a id="sym-851877"></a>

## SCameraCalibrationLinkedPointsDialog::UpdateLinkedItems

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.h, строка 77 · prototype

```
void SCameraCalibrationLinkedPointsDialog::UpdateLinkedItems()
```

[Разбор связанной реализации](symbols-0852.md#sym-851865)

Комментарий исходника

```
Rebuilds the list of linked items and refreshes the tree view
```

<a id="sym-851878"></a>

## SCameraCalibrationLinkedPointsDialog::OnAcceptButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.h, строка 80 · prototype

```
FReply SCameraCalibrationLinkedPointsDialog::OnAcceptButtonClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851869)

Комментарий исходника

```
Raised when the accept button is clicked
```

<a id="sym-851879"></a>

## SCameraCalibrationLinkedPointsDialog::OnCancelButtonClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationLinkedPointsDialog.h, строка 83 · prototype

```
FReply SCameraCalibrationLinkedPointsDialog::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851870)

Комментарий исходника

```
Raised when the cancel button is clicked
```

<a id="sym-851880"></a>

## SCameraCalibrationSteps::AddReferencedObjects

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 45 · function

```
void SCameraCalibrationSteps::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 45–59

```
47 Если (CurrentOverlayMID)
49   Вызывает Collector.AddReferencedObject(CurrentOverlayMID)
52 Перебор — for (TPair<FName, TObjectPtr<UMaterialInstanceDynamic>>& Pair : OverlayMIDs)
54   Если (Pair.Value)
56     Вызывает Collector.AddReferencedObject(Pair.Value)
```

<a id="sym-851881"></a>

## SCameraCalibrationSteps::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 61 · function

```
void SCameraCalibrationSteps::Construct(const FArguments & InArgs,TWeakPtr<FCameraCalibrationStepsController> InCalibrationStepsController)
```

AST · строки 61–456

```
63 Записывает в CalibrationStepsController значение InCalibrationStepsController
64 Вызывает check(CalibrationStepsController.IsValid())
68 Записывает в StepWidgetSwitcher значение SNew(SWidgetSwitcher)
70 Перебор — for (const TStrongObjectPtr<UCameraCalibrationStep>& Step: CalibrationStepsController.Pin()->GetCalibrationSteps())
72   Операция — StepWidgetSwitcher->AddSlot() [Step->BuildUI()]
78 Объявляет — TSharedRef<SWidget> RewindButton = SNew(SButton) .ToolTipText(LOCTEXT("RewindButtonTooltip", "Rewind the media to the beginning")) .OnClicked_Lambda([WeakStepsController = CalibrationStepsController]() -> FReply { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->OnRewindButtonClicked(); } return FReply::Unhandled(); }) .IsEnabled_Lambda([WeakStepsController = CalibrationStepsController]() -> bool { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->DoesMediaSupportSeeking(); } return false; }) [ SNew(SImage) .Image(FCameraCalibrationEditorStyle::Get().GetBrush(TEXT("CameraCalibration.RewindMedia.Small"))) ];
101 Объявляет — TSharedRef<SWidget> ReverseButton = SNew(SButton) .ToolTipText(LOCTEXT("ReverseButtonTooltip", "Reverse media playback")) .OnClicked_Lambda([WeakStepsController = CalibrationStepsController]() -> FReply { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->OnReverseButtonClicked(); } return FReply::Unhandled(); }) .IsEnabled_Lambda([WeakStepsController = CalibrationStepsController]() -> bool { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->DoesMediaSupportNextReverseRate(); } return false; }) [ SNew(SImage) .Image(FCameraCalibrationEditorStyle::Get().GetBrush(TEXT("CameraCalibration.ReverseMedia.Small"))) ];
124 Объявляет — TSharedRef<SWidget> StepBackButton = SNew(SButton) .ToolTipText(LOCTEXT("StepBackButtonTooltip", "Step back one frame, or one time interval as set in project settings")) .OnClicked_Lambda([WeakStepsController = CalibrationStepsController]() -> FReply { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->OnStepBackButtonClicked(); } return FReply::Unhandled(); }) .IsEnabled_Lambda([WeakStepsController = CalibrationStepsController]() -> bool { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->DoesMediaSupportSeeking(); } return false; }) [ SNew(SImage) .Image(FCameraCalibrationEditorStyle::Get().GetBrush(TEXT("CameraCalibration.StepBackMedia.Small"))) ];
147 Объявляет — TSharedRef<SWidget> PlayButton = SNew(SButton) .ToolTipText(LOCTEXT("PlayButtonTooltip", "Start media playback")) .OnClicked_Lambda([WeakStepsController = CalibrationStepsController]() -> FReply { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->OnPlayButtonClicked(); } return FReply::Unhandled(); }) [ SNew(SImage) .Image(FCameraCalibrationEditorStyle::Get().GetBrush(TEXT("CameraCalibration.PlayMedia.Small"))) ];
162 Объявляет — TSharedRef<SWidget> PauseButton = SNew(SButton) .ToolTipText(LOCTEXT("PauseButtonTooltip", "Pause media playback")) .OnClicked_Lambda([WeakStepsController = CalibrationStepsController]() -> FReply { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->OnPauseButtonClicked(); } return FReply::Unhandled(); }) [ SNew(SImage) .Image(FCameraCalibrationEditorStyle::Get().GetBrush(TEXT("CameraCalibration.PauseMedia.Small"))) ];
177 Объявляет — TSharedRef<SWidget> StepForwardButton = SNew(SButton) .ToolTipText(LOCTEXT("StepForwardButtonTooltip", "Step forward one frame, or one time interval as set in project settings")) .OnClicked_Lambda([WeakStepsController = CalibrationStepsController]() -> FReply { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->OnStepForwardButtonClicked(); } return FReply::Unhandled(); }) .IsEnabled_Lambda([WeakStepsController = CalibrationStepsController]() -> bool { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->DoesMediaSupportSeeking(); } return false; }) [ SNew(SImage) .Image(FCameraCalibrationEditorStyle::Get().GetBrush(TEXT("CameraCalibration.StepForwardMedia.Small"))) ];
201 Объявляет — TSharedRef<SWidget> ForwardButton = SNew(SButton) .ToolTipText(LOCTEXT("ForwardButtonTooltip", "Fast forward media playback")) .OnClicked_Lambda([WeakStepsController = CalibrationStepsController]() -> FReply { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->OnForwardButtonClicked(); } return FReply::Unhandled(); }) .IsEnabled_Lambda([WeakStepsController = CalibrationStepsController]() -> bool { if (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin()) { return StepsControllerShared->DoesMediaSupportNextForwardRate(); } return false; }) [ SNew(SImage) .Image(FCameraCalibrationEditorStyle::Get().GetBrush(TEXT("CameraCalibration.ForwardMedia.Small"))) ];
225 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.75f) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Steps selection .VAlign(EVerticalAlignment::VAlign_Fill) .AutoHeight() [ BuildStepSelectionWidget() ] + SVerticalBox::Slot() // Simulcam Viewport .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SSimulcamViewport) .ViewActor_Lambda([WeakStepsController = CalibrationStepsController]()->ACameraActor* { if (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin()) { return PinnedStepsController->GetCamera(); } return nullptr; }) .FilmbackAspectRatio_Lambda([WeakStepsController = CalibrationStepsController] { if (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin()) { return PinnedStepsController->GetCameraFeedAspectRatio(); } return 1.0f; }) .MediaOverlayTexture_Lambda([WeakStepsController = CalibrationStepsController]()->UTexture* { if (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin()) { return PinnedStepsController->GetMediaOverlayTexture(); } return nullptr; }) .MediaOverlayOpacity_Lambda([WeakStepsController = CalibrationStepsController] { if (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin()) { return 1.0f - PinnedStepsController->GetWiperWeight(); } return 0.0f; }) .ToolOverlayMaterial_Lambda([WeakStepsController = CalibrationStepsController]()->UMaterialInterface* { if (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin()) { if (PinnedStepsController->IsOverlayEnabled(EOverlayPassType::ToolOverlay)) { return PinnedStepsController->GetOverlayMaterial(EOverlayPassType::ToolOverlay); } } return nullptr; }) .UserOverlayMaterial_Lambda([WeakStepsController = CalibrationStepsController]()->UMaterialInterface* { if (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin()) { if (PinnedStepsController->IsOverlayEnabled(EOverlayPassType::UserOverlay)) { return PinnedStepsController->GetOverlayMaterial(EOverlayPassType::UserOverlay); } } return nullptr; }) .OnSimulcamViewportClicked_Raw(CalibrationStepsController.Pin().Get(), &FCameraCalibrationStepsController::OnSimulcamViewportClicked) .OnSimulcamViewportInputKey_Raw(CalibrationStepsController.Pin().Get(), &FCameraCalibrationStepsController::OnSimulcamViewportInputKey) .OnSimulcamViewportMarqueeSelect_Raw(CalibrationStepsController.Pin().Get(), &FCameraCalibrationStepsController::OnSimulcamViewportMarqueeSelect) ] + SVerticalBox::Slot() // Media playback buttons .AutoHeight() .Padding(5) [ SNew(SUniformWrapPanel) .HAlign(HAlign_Center) .Visibility(this, &SCameraCalibrationSteps::GetMediaPlaybackControlsVisibility) + SUniformWrapPanel::Slot() [RewindButton] + SUniformWrapPanel::Slot() [ReverseButton] + SUniformWrapPanel::Slot() [StepBackButton] + SUniformWrapPanel::Slot() [PlayButton] + SUniformWrapPanel::Slot() [PauseButton] + SUniformWrapPanel::Slot() [StepForwardButton] + SUniformWrapPanel::Slot() [ForwardButton] ] ] + SHorizontalBox::Slot() // Right toolbar .FillWidth(0.25f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() // Viewport Title .Padding(0, 5) .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SBox) .MinDesiredHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) .MaxDesiredHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [ SNew(SBorder) // Background color for title .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor::White) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SOverlay) + SOverlay::Slot() // Used to add left padding to the title .Padding(5,0,0,0) [ SNew(STextBlock) // Title text .Text(LOCTEXT("ViewportSettings", "Viewport Settings")) .TransformPolicy(ETextTransformPolicy::ToUpper) .Font(FAppStyle::Get().GetFontStyle(TEXT("PropertyWindow.BoldFont"))) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] ] ] ] + SVerticalBox::Slot() // Wiper .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [ FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("Transparency", "Transparency"), BuildSimulcamWiperWidget())] + SVerticalBox::Slot() // Camera picker .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [ FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("Camera", "Camera"), BuildCameraPickerWidget())] + SVerticalBox::Slot() .AutoHeight()// Media Source picker [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("MediaSource", "Media Source"), BuildMediaSourceWidget())] + SVerticalBox::Slot() // Overlay picker .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("Overlay", "Overlay"), BuildOverlayWidget())] + SVerticalBox::Slot() // Overlay parameters .AutoHeight() [ OverlayParameterWidget.ToSharedRef() ] + SVerticalBox::Slot() // Step Title .Padding(0, 5) .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SBox) // Constrain the height .MinDesiredHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) .MaxDesiredHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [ SNew(SBorder) // Background color of title .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor::White) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SOverlay) + SOverlay::Slot() // Used to add left padding to the title .Padding(5, 0, 0, 0) [ SNew(STextBlock) // Title text .Text_Lambda([&]() -> FText { for (const TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationStepsController.Pin()->GetCalibrationSteps()) { if (!Step.IsValid() || !Step->IsActive()) { continue; } return FText::FromName(Step->FriendlyName()); } return LOCTEXT("StepSettings", "Step"); }) .TransformPolicy(ETextTransformPolicy::ToUpper) .Font(FAppStyle::Get().GetFontStyle(TEXT("PropertyWindow.BoldFont"))) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] ] ] ] + SVerticalBox::Slot() // Step UI .AutoHeight() [StepWidgetSwitcher.ToSharedRef()] ] ] ]
446 Перебор — for (const TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationStepsController.Pin()->GetCalibrationSteps())
448   Если (!Step.IsValid())
450     Переходит к следующей итерации — continue;
453   Вызывает SelectStep(Step->FriendlyName())
454   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-851882"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 81 · function

```
FReply SCameraCalibrationSteps::Construct::__anon9633865e0102()
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — [WeakStepsController = CalibrationStepsController]
82 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
84   Возвращает StepsControllerShared->OnRewindButtonClicked()
86 Возвращает FReply::Unhandled()
```

<a id="sym-851883"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 89 · function

```
bool SCameraCalibrationSteps::Construct::__anon9633865e0202()
```

Лямбда AST · строки 89–95

```
88 Захват лямбды — [WeakStepsController = CalibrationStepsController]
90 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
92   Возвращает StepsControllerShared->DoesMediaSupportSeeking()
94 Возвращает false
```

<a id="sym-851884"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 104 · function

```
FReply SCameraCalibrationSteps::Construct::__anon9633865e0302()
```

Лямбда AST · строки 104–110

```
103 Захват лямбды — [WeakStepsController = CalibrationStepsController]
105 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
107   Возвращает StepsControllerShared->OnReverseButtonClicked()
109 Возвращает FReply::Unhandled()
```

<a id="sym-851885"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 112 · function

```
bool SCameraCalibrationSteps::Construct::__anon9633865e0402()
```

Лямбда AST · строки 112–118

```
111 Захват лямбды — [WeakStepsController = CalibrationStepsController]
113 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
115   Возвращает StepsControllerShared->DoesMediaSupportNextReverseRate()
117 Возвращает false
```

<a id="sym-851886"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 127 · function

```
FReply SCameraCalibrationSteps::Construct::__anon9633865e0502()
```

Лямбда AST · строки 127–133

```
126 Захват лямбды — [WeakStepsController = CalibrationStepsController]
128 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
130   Возвращает StepsControllerShared->OnStepBackButtonClicked()
132 Возвращает FReply::Unhandled()
```

<a id="sym-851887"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 135 · function

```
bool SCameraCalibrationSteps::Construct::__anon9633865e0602()
```

Лямбда AST · строки 135–141

```
134 Захват лямбды — [WeakStepsController = CalibrationStepsController]
136 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
138   Возвращает StepsControllerShared->DoesMediaSupportSeeking()
140 Возвращает false
```

<a id="sym-851888"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 150 · function

```
FReply SCameraCalibrationSteps::Construct::__anon9633865e0702()
```

Лямбда AST · строки 150–156

```
149 Захват лямбды — [WeakStepsController = CalibrationStepsController]
151 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
153   Возвращает StepsControllerShared->OnPlayButtonClicked()
155 Возвращает FReply::Unhandled()
```

<a id="sym-851889"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0802

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 165 · function

```
FReply SCameraCalibrationSteps::Construct::__anon9633865e0802()
```

Лямбда AST · строки 165–171

```
164 Захват лямбды — [WeakStepsController = CalibrationStepsController]
166 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
168   Возвращает StepsControllerShared->OnPauseButtonClicked()
170 Возвращает FReply::Unhandled()
```

<a id="sym-851890"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0902

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 180 · function

```
FReply SCameraCalibrationSteps::Construct::__anon9633865e0902()
```

Лямбда AST · строки 180–186

```
179 Захват лямбды — [WeakStepsController = CalibrationStepsController]
181 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
183   Возвращает StepsControllerShared->OnStepForwardButtonClicked()
185 Возвращает FReply::Unhandled()
```

<a id="sym-851891"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0a02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 188 · function

```
bool SCameraCalibrationSteps::Construct::__anon9633865e0a02()
```

Лямбда AST · строки 188–194

```
187 Захват лямбды — [WeakStepsController = CalibrationStepsController]
189 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
191   Возвращает StepsControllerShared->DoesMediaSupportSeeking()
193 Возвращает false
```

<a id="sym-851892"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0b02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 204 · function

```
FReply SCameraCalibrationSteps::Construct::__anon9633865e0b02()
```

Лямбда AST · строки 204–210

```
203 Захват лямбды — [WeakStepsController = CalibrationStepsController]
205 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
207   Возвращает StepsControllerShared->OnForwardButtonClicked()
209 Возвращает FReply::Unhandled()
```

<a id="sym-851893"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0c02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 212 · function

```
bool SCameraCalibrationSteps::Construct::__anon9633865e0c02()
```

Лямбда AST · строки 212–218

```
211 Захват лямбды — [WeakStepsController = CalibrationStepsController]
213 Если (TSharedPtr<FCameraCalibrationStepsController> StepsControllerShared = WeakStepsController.Pin())
215   Возвращает StepsControllerShared->DoesMediaSupportNextForwardRate()
217 Возвращает false
```

<a id="sym-851894"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0d02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 244 · function

```
ACameraActor * SCameraCalibrationSteps::Construct::__anon9633865e0d02()
```

Лямбда AST · строки 244–251

```
243 Захват лямбды — [WeakStepsController = CalibrationStepsController]
245 Если (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin())
247   Возвращает PinnedStepsController->GetCamera()
250 Возвращает nullptr
```

<a id="sym-851895"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0e02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 253 · function

```
SCameraCalibrationSteps::Construct::__anon9633865e0e02
```

Лямбда AST · строки 253–260

```
252 Захват лямбды — [WeakStepsController = CalibrationStepsController]
254 Если (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin())
256   Возвращает PinnedStepsController->GetCameraFeedAspectRatio()
259 Возвращает 1.0f
```

<a id="sym-851896"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e0f02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 262 · function

```
UTexture * SCameraCalibrationSteps::Construct::__anon9633865e0f02()
```

Лямбда AST · строки 262–269

```
261 Захват лямбды — [WeakStepsController = CalibrationStepsController]
263 Если (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin())
265   Возвращает PinnedStepsController->GetMediaOverlayTexture()
268 Возвращает nullptr
```

<a id="sym-851897"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e1002

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 271 · function

```
SCameraCalibrationSteps::Construct::__anon9633865e1002
```

Лямбда AST · строки 271–278

```
270 Захват лямбды — [WeakStepsController = CalibrationStepsController]
272 Если (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin())
274   Возвращает 1.0f - PinnedStepsController->GetWiperWeight()
277 Возвращает 0.0f
```

<a id="sym-851898"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e1102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 280 · function

```
UMaterialInterface * SCameraCalibrationSteps::Construct::__anon9633865e1102()
```

Лямбда AST · строки 280–290

```
279 Захват лямбды — [WeakStepsController = CalibrationStepsController]
281 Если (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin())
283   Если (PinnedStepsController->IsOverlayEnabled(EOverlayPassType::ToolOverlay))
285     Возвращает PinnedStepsController->GetOverlayMaterial(EOverlayPassType::ToolOverlay)
289 Возвращает nullptr
```

<a id="sym-851899"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e1202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 292 · function

```
UMaterialInterface * SCameraCalibrationSteps::Construct::__anon9633865e1202()
```

Лямбда AST · строки 292–302

```
291 Захват лямбды — [WeakStepsController = CalibrationStepsController]
293 Если (TSharedPtr<FCameraCalibrationStepsController> PinnedStepsController = WeakStepsController.Pin())
295   Если (PinnedStepsController->IsOverlayEnabled(EOverlayPassType::UserOverlay))
297     Возвращает PinnedStepsController->GetOverlayMaterial(EOverlayPassType::UserOverlay)
301 Возвращает nullptr
```

<a id="sym-851900"></a>

## SCameraCalibrationSteps::Construct::__anon9633865e1302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 417 · function

```
FText SCameraCalibrationSteps::Construct::__anon9633865e1302()
```

Лямбда AST · строки 417–429

```
416 Захват лямбды — [&]
418 Перебор — for (const TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationStepsController.Pin()->GetCalibrationSteps())
420   Если (!Step.IsValid() || !Step->IsActive())
422     Переходит к следующей итерации — continue;
425   Возвращает FText::FromName(Step->FriendlyName())
428 Возвращает LOCTEXT("StepSettings", "Step")
```

<a id="sym-851901"></a>

## SCameraCalibrationSteps::BuildCameraPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 458 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildCameraPickerWidget()
```

AST · строки 458–479

```
460 Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(ACameraActor::StaticClass()) .OnObjectChanged_Lambda([&](const FAssetData& AssetData) { if (AssetData.IsValid()) { CalibrationStepsController.Pin()->SetCamera(Cast<ACameraActor>(AssetData.GetAsset())); } }) .ObjectPath_Lambda([&]() -> FString { if (ACameraActor* Camera = CalibrationStepsController.Pin()->GetCamera()) { FAssetData AssetData(Camera, true); return AssetData.GetObjectPathString(); } return TEXT(""); })
```

<a id="sym-851902"></a>

## SCameraCalibrationSteps::BuildCameraPickerWidget::__anon9633865e1402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 463 · function

```
SCameraCalibrationSteps::BuildCameraPickerWidget::__anon9633865e1402(const FAssetData& AssetData)
```

Лямбда AST · строки 463–468

```
462 Захват лямбды — [&]
464 Если (AssetData.IsValid())
466   Вызывает CalibrationStepsController.Pin()->SetCamera(Cast<ACameraActor>(AssetData.GetAsset()))
```

<a id="sym-851903"></a>

## SCameraCalibrationSteps::BuildCameraPickerWidget::__anon9633865e1502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 470 · function

```
FString SCameraCalibrationSteps::BuildCameraPickerWidget::__anon9633865e1502()
```

Лямбда AST · строки 470–478

```
469 Захват лямбды — [&]
471 Если (ACameraActor* Camera = CalibrationStepsController.Pin()->GetCamera())
473   Объявляет — FAssetData AssetData(Camera, true);
474   Возвращает AssetData.GetObjectPathString()
477 Возвращает TEXT("")
```

<a id="sym-851904"></a>

## SCameraCalibrationSteps::BuildSimulcamWiperWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 481 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildSimulcamWiperWidget()
```

AST · строки 481–493

```
483 Возвращает SNew(SSpinBox<float>) .Value_Lambda([&]() { return CalibrationStepsController.Pin()->GetWiperWeight(); }) .ToolTipText(LOCTEXT("CGWiper", "CG/Media Wiper")) .OnValueChanged_Lambda([&](double InValue) { CalibrationStepsController.Pin()->SetWiperWeight(float(InValue)); }) .MinValue(0.0f) .MaxValue(1.0f) .Delta(0.01f)
```

<a id="sym-851905"></a>

## SCameraCalibrationSteps::BuildSimulcamWiperWidget::__anon9633865e1602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 484 · function

```
SCameraCalibrationSteps::BuildSimulcamWiperWidget::__anon9633865e1602()
```

Лямбда AST · строки 484–484

```
484 Захват лямбды — [&]
484 Возвращает CalibrationStepsController.Pin()->GetWiperWeight()
```

<a id="sym-851906"></a>

## SCameraCalibrationSteps::BuildSimulcamWiperWidget::__anon9633865e1702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 487 · function

```
SCameraCalibrationSteps::BuildSimulcamWiperWidget::__anon9633865e1702(double InValue)
```

Лямбда AST · строки 487–489

```
486 Захват лямбды — [&]
488 Вызывает CalibrationStepsController.Pin()->SetWiperWeight(float(InValue))
```

<a id="sym-851907"></a>

## SCameraCalibrationSteps::BuildMediaSourceTypeWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 495 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaSourceTypeWidget()
```

AST · строки 495–544

```
497 Объявляет — static TArray<TSharedPtr<EMediaSourceType>> MediaSourceTypes = { MakeShared<EMediaSourceType>(EMediaSourceType::MediaSource), MakeShared<EMediaSourceType>(EMediaSourceType::MediaTexture), MakeShared<EMediaSourceType>(EMediaSourceType::MediaProfile), MakeShared<EMediaSourceType>(EMediaSourceType::None), };
505 Объявляет — static auto ToDisplayText = [](EMediaSourceType Type) { switch (Type) { case EMediaSourceType::MediaSource: return LOCTEXT("MediaSourceTypeLabel", "Media Source"); case EMediaSourceType::MediaTexture: return LOCTEXT("MediaTextureTypeLabel", "Media Texture"); case EMediaSourceType::MediaProfile: return LOCTEXT("MediaProfileTypeLabel", "Media Profile"); case EMediaSourceType::None: return LOCTEXT("MediaNoneTypeLabel", "None"); default: return FText::GetEmpty(); } };
517 Возвращает SNew(SComboBox<TSharedPtr<EMediaSourceType>>) .OptionsSource(&MediaSourceTypes) .OnGenerateWidget_Lambda([](TSharedPtr<EMediaSourceType> Type) { return SNew(STextBlock).Text(ToDisplayText(*Type)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<EMediaSourceType> SelectedType, ESelectInfo::Type SelectType) { MediaSourceType = *SelectedType; // Clear out any selected media sources if (MediaSourceType == EMediaSourceType::None) { if (CalibrationStepsController.IsValid()) { CalibrationStepsController.Pin()->ClearMedia(); MediaProfileSourcesComboBox->SetSelectedItem(nullptr); } } }) [ SNew(STextBlock) .Text_Lambda([this]() { return ToDisplayText(MediaSourceType); }) ]
```

<a id="sym-851908"></a>

## SCameraCalibrationSteps::BuildMediaSourceTypeWidget::__anon9633865e1802

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 506 · function

```
SCameraCalibrationSteps::BuildMediaSourceTypeWidget::__anon9633865e1802(EMediaSourceType Type)
```

Лямбда AST · строки 506–515

```
505 Захват лямбды — []
507 Выбор ветви — switch (Type)
509   Ветка EMediaSourceType::MediaSource
509     Возвращает LOCTEXT("MediaSourceTypeLabel", "Media Source")
510   Ветка EMediaSourceType::MediaTexture
510     Возвращает LOCTEXT("MediaTextureTypeLabel", "Media Texture")
511   Ветка EMediaSourceType::MediaProfile
511     Возвращает LOCTEXT("MediaProfileTypeLabel", "Media Profile")
512   Ветка EMediaSourceType::None
512     Возвращает LOCTEXT("MediaNoneTypeLabel", "None")
513   Ветка default
513     Возвращает FText::GetEmpty()
```

<a id="sym-851909"></a>

## SCameraCalibrationSteps::BuildMediaSourceTypeWidget::__anon9633865e1902

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 520 · function

```
SCameraCalibrationSteps::BuildMediaSourceTypeWidget::__anon9633865e1902(TSharedPtr<EMediaSourceType> Type)
```

Лямбда AST · строки 520–522

```
519 Захват лямбды — []
521 Возвращает SNew(STextBlock).Text(ToDisplayText(*Type))
```

<a id="sym-851910"></a>

## SCameraCalibrationSteps::BuildMediaSourceTypeWidget::__anon9633865e1a02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 524 · function

```
SCameraCalibrationSteps::BuildMediaSourceTypeWidget::__anon9633865e1a02(TSharedPtr<EMediaSourceType> SelectedType, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 524–536

```
523 Захват лямбды — [this]
525 Записывает в MediaSourceType значение *SelectedType
528 Если (MediaSourceType == EMediaSourceType::None)
530   Если (CalibrationStepsController.IsValid())
532     Вызывает CalibrationStepsController.Pin()->ClearMedia()
533     Вызывает MediaProfileSourcesComboBox->SetSelectedItem(nullptr)
```

<a id="sym-851911"></a>

## SCameraCalibrationSteps::BuildMediaSourceTypeWidget::__anon9633865e1b02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 540 · function

```
SCameraCalibrationSteps::BuildMediaSourceTypeWidget::__anon9633865e1b02()
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — [this]
541 Возвращает ToDisplayText(MediaSourceType)
```

<a id="sym-851912"></a>

## SCameraCalibrationSteps::BuildMediaSourceWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 546 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaSourceWidget()
```

AST · строки 546–580

```
548 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0, 2.0) [ BuildMediaSourceTypeWidget() ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0, 2.0) [ SNew(SWidgetSwitcher) .Visibility_Lambda([this]() { return MediaSourceType != EMediaSourceType::None ? EVisibility::Visible : EVisibility::Collapsed; }) .WidgetIndex_Lambda([this]() { return (int32)MediaSourceType; }) +SWidgetSwitcher::Slot() [ BuildMediaSourceAssetPicker() ] +SWidgetSwitcher::Slot() [ BuildMediaTextureAssetPicker() ] +SWidgetSwitcher::Slot() [ BuildMediaProfileSourcePicker() ] ]
```

<a id="sym-851913"></a>

## SCameraCalibrationSteps::BuildMediaSourceWidget::__anon9633865e1c02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 562 · function

```
SCameraCalibrationSteps::BuildMediaSourceWidget::__anon9633865e1c02()
```

Лямбда AST · строки 562–562

```
562 Захват лямбды — [this]
562 Возвращает MediaSourceType != EMediaSourceType::None ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-851914"></a>

## SCameraCalibrationSteps::BuildMediaSourceWidget::__anon9633865e1d02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 563 · function

```
SCameraCalibrationSteps::BuildMediaSourceWidget::__anon9633865e1d02()
```

Лямбда AST · строки 563–563

```
563 Захват лямбды — [this]
563 Возвращает (int32)MediaSourceType
```

<a id="sym-851915"></a>

## SCameraCalibrationSteps::BuildMediaSourceAssetPicker

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 582 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaSourceAssetPicker()
```

AST · строки 582–614

```
584 Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(UMediaSource::StaticClass()) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .AllowCreate(false) .AllowClear(true) .ObjectPath_Lambda([this]() { if (!CalibrationStepsController.IsValid()) { return FString(); } UMediaSource* MediaSource = CalibrationStepsController.Pin()->GetMediaSource(); if (!MediaSource) { return FString(); } return MediaSource->GetPathName(); }) .OnObjectChanged_Lambda([this](const FAssetData& InAssetData) { if (!CalibrationStepsController.IsValid()) { return; } CalibrationStepsController.Pin()->SetMediaSource(Cast<UMediaSource>(InAssetData.GetAsset())); MediaProfileSourcesComboBox->SetSelectedItem(nullptr); })
```

<a id="sym-851916"></a>

## SCameraCalibrationSteps::BuildMediaSourceAssetPicker::__anon9633865e1e02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 590 · function

```
SCameraCalibrationSteps::BuildMediaSourceAssetPicker::__anon9633865e1e02()
```

Лямбда AST · строки 590–603

```
589 Захват лямбды — [this]
591 Если (!CalibrationStepsController.IsValid())
593   Возвращает FString()
596 Объявляет — UMediaSource* MediaSource = CalibrationStepsController.Pin()->GetMediaSource();
597 Если (!MediaSource)
599   Возвращает FString()
602 Возвращает MediaSource->GetPathName()
```

<a id="sym-851917"></a>

## SCameraCalibrationSteps::BuildMediaSourceAssetPicker::__anon9633865e1f02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 605 · function

```
SCameraCalibrationSteps::BuildMediaSourceAssetPicker::__anon9633865e1f02(const FAssetData& InAssetData)
```

Лямбда AST · строки 605–613

```
604 Захват лямбды — [this]
606 Если (!CalibrationStepsController.IsValid())
608   Завершает вызов без значения
611 Вызывает CalibrationStepsController.Pin()->SetMediaSource(Cast<UMediaSource>(InAssetData.GetAsset()))
612 Вызывает MediaProfileSourcesComboBox->SetSelectedItem(nullptr)
```

<a id="sym-851918"></a>

## SCameraCalibrationSteps::BuildMediaTextureAssetPicker

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 616 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaTextureAssetPicker()
```

AST · строки 616–648

```
618 Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(UMediaTexture::StaticClass()) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .AllowCreate(false) .AllowClear(true) .ObjectPath_Lambda([this]() { if (!CalibrationStepsController.IsValid()) { return FString(); } UMediaTexture* MediaTexture = CalibrationStepsController.Pin()->GetMediaTexture(); if (!MediaTexture) { return FString(); } return MediaTexture->GetPathName(); }) .OnObjectChanged_Lambda([this](const FAssetData& InAssetData) { if (!CalibrationStepsController.IsValid()) { return; } CalibrationStepsController.Pin()->SetMediaTexture(Cast<UMediaTexture>(InAssetData.GetAsset())); MediaProfileSourcesComboBox->SetSelectedItem(nullptr); })
```

<a id="sym-851919"></a>

## SCameraCalibrationSteps::BuildMediaTextureAssetPicker::__anon9633865e2002

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 624 · function

```
SCameraCalibrationSteps::BuildMediaTextureAssetPicker::__anon9633865e2002()
```

Лямбда AST · строки 624–637

```
623 Захват лямбды — [this]
625 Если (!CalibrationStepsController.IsValid())
627   Возвращает FString()
630 Объявляет — UMediaTexture* MediaTexture = CalibrationStepsController.Pin()->GetMediaTexture();
631 Если (!MediaTexture)
633   Возвращает FString()
636 Возвращает MediaTexture->GetPathName()
```

<a id="sym-851920"></a>

## SCameraCalibrationSteps::BuildMediaTextureAssetPicker::__anon9633865e2102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 639 · function

```
SCameraCalibrationSteps::BuildMediaTextureAssetPicker::__anon9633865e2102(const FAssetData& InAssetData)
```

Лямбда AST · строки 639–647

```
638 Захват лямбды — [this]
640 Если (!CalibrationStepsController.IsValid())
642   Завершает вызов без значения
645 Вызывает CalibrationStepsController.Pin()->SetMediaTexture(Cast<UMediaTexture>(InAssetData.GetAsset()))
646 Вызывает MediaProfileSourcesComboBox->SetSelectedItem(nullptr)
```

<a id="sym-851921"></a>

## SCameraCalibrationSteps::BuildMediaProfileSourcePicker

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 650 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaProfileSourcePicker()
```

AST · строки 650–715

```
652 Возвращает SAssignNew(MediaProfileSourcesComboBox, SComboBox<TWeakObjectPtr<UMediaSource>>) .OptionsSource(&MediaProfileSources) .OnComboBoxOpening_Lambda([this]() { MediaProfileSources.Empty(); if (!CalibrationStepsController.IsValid()) { MediaProfileSourcesComboBox->RefreshOptions(); return; } CalibrationStepsController.Pin()->GetMediaProfileSources(MediaProfileSources); MediaProfileSourcesComboBox->RefreshOptions(); }) .OnSelectionChanged_Lambda([&](TWeakObjectPtr<UMediaSource> NewValue, ESelectInfo::Type Type) -> void { if (Type == ESelectInfo::Direct) { return; } if (!CalibrationStepsController.IsValid() || !NewValue.IsValid()) { return; } CalibrationStepsController.Pin()->SetMediaProfileSource(NewValue.Get()); }) .OnGenerateWidget_Lambda([&](TWeakObjectPtr<UMediaSource> InMediaSource) -> TSharedRef<SWidget> { FText MediaSourceUrl = FText::GetEmpty(); if (InMediaSource.IsValid()) { MediaSourceUrl = FText::FromString(InMediaSource->GetUrl()); } return SNew(STextBlock).Text(MediaSourceUrl); }) [ SNew(STextBlock) .Text_Lambda([&]() -> FText { const FText None = LOCTEXT("NoneComboOption", "None"); if (!CalibrationStepsController.IsValid()) { return None; } UMediaSource* MediaSource = CalibrationStepsController.Pin()->GetMediaProfileSource(); if (!MediaSource) { return None; } if (!MediaSource->GetOuter()->IsA<UMediaProfile>()) { return None; } return FText::FromString(MediaSource->GetUrl()); }) ]
```

<a id="sym-851922"></a>

## SCameraCalibrationSteps::BuildMediaProfileSourcePicker::__anon9633865e2202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 655 · function

```
SCameraCalibrationSteps::BuildMediaProfileSourcePicker::__anon9633865e2202()
```

Лямбда AST · строки 655–666

```
654 Захват лямбды — [this]
656 Вызывает MediaProfileSources.Empty()
658 Если (!CalibrationStepsController.IsValid())
660   Вызывает MediaProfileSourcesComboBox->RefreshOptions()
661   Завершает вызов без значения
664 Вызывает CalibrationStepsController.Pin()->GetMediaProfileSources(MediaProfileSources)
665 Вызывает MediaProfileSourcesComboBox->RefreshOptions()
```

<a id="sym-851923"></a>

## SCameraCalibrationSteps::BuildMediaProfileSourcePicker::__anon9633865e2302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 668 · function

```
void SCameraCalibrationSteps::BuildMediaProfileSourcePicker::__anon9633865e2302(TWeakObjectPtr<UMediaSource> NewValue, ESelectInfo::Type Type)
```

Лямбда AST · строки 668–680

```
667 Захват лямбды — [&]
669 Если (Type == ESelectInfo::Direct)
671   Завершает вызов без значения
674 Если (!CalibrationStepsController.IsValid() || !NewValue.IsValid())
676   Завершает вызов без значения
679 Вызывает CalibrationStepsController.Pin()->SetMediaProfileSource(NewValue.Get())
```

<a id="sym-851924"></a>

## SCameraCalibrationSteps::BuildMediaProfileSourcePicker::__anon9633865e2402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 682 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaProfileSourcePicker::__anon9633865e2402(TWeakObjectPtr<UMediaSource> InMediaSource)
```

Лямбда AST · строки 682–690

```
681 Захват лямбды — [&]
683 Объявляет — FText MediaSourceUrl = FText::GetEmpty();
684 Если (InMediaSource.IsValid())
686   Записывает в MediaSourceUrl значение FText::FromString(InMediaSource->GetUrl())
689 Возвращает SNew(STextBlock).Text(MediaSourceUrl)
```

<a id="sym-851925"></a>

## SCameraCalibrationSteps::BuildMediaProfileSourcePicker::__anon9633865e2502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 694 · function

```
FText SCameraCalibrationSteps::BuildMediaProfileSourcePicker::__anon9633865e2502()
```

Лямбда AST · строки 694–713

```
693 Захват лямбды — [&]
695 Объявляет — const FText None = LOCTEXT("NoneComboOption", "None");
696 Если (!CalibrationStepsController.IsValid())
698   Возвращает None
701 Объявляет — UMediaSource* MediaSource = CalibrationStepsController.Pin()->GetMediaProfileSource();
702 Если (!MediaSource)
704   Возвращает None
707 Если (!MediaSource->GetOuter()->IsA<UMediaProfile>())
709   Возвращает None
712 Возвращает FText::FromString(MediaSource->GetUrl())
```

<a id="sym-851926"></a>

## SCameraCalibrationSteps::BuildOverlayWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 717 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildOverlayWidget()
```

AST · строки 717–768

```
719 Объявляет — const UCameraCalibrationSubsystem* const SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
721 Перебор — for (const FName& Name : SubSystem->GetOverlayMaterialNames())
723   Вызывает SharedOverlayNames.Add(MakeShared<FName>(Name))
725   Если (UMaterialInterface* OverlayMaterial = SubSystem->GetOverlayMaterial(Name))
727     Вызывает OverlayMIDs.Add(Name, UMaterialInstanceDynamic::Create(OverlayMaterial, GetTransientPackage()))
731 Вызывает SharedOverlayNames.Sort([](const TSharedPtr<FName>& LHS, const TSharedPtr<FName>& RHS) { return LHS->Compare(*RHS) <= 0; })
733 Вызывает SharedOverlayNames.Insert(MakeShared<FName>(FName(TEXT("None"))), 0)
735 Записывает в OverlayComboBox значение SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&SharedOverlayNames) .OnSelectionChanged_Lambda([&](TSharedPtr<FName> NewValue, ESelectInfo::Type Type) -> void { if (CalibrationStepsController.IsValid()) { CurrentOverlayMID = OverlayMIDs.FindRef(*NewValue).Get(); CalibrationStepsController.Pin()->SetOverlayMaterial(CurrentOverlayMID, true, EOverlayPassType::UserOverlay); UpdateOverlayMaterialParameterWidget(); } }) .OnGenerateWidget_Lambda([&](TSharedPtr<FName> InOption) -> TSharedRef<SWidget> { return SNew(STextBlock).Text(FText::FromName(*InOption)); }) .InitiallySelectedItem(nullptr) [ SNew(STextBlock) .Text_Lambda([&]() -> FText { if (OverlayComboBox.IsValid() && OverlayComboBox->GetSelectedItem().IsValid()) { return FText::FromName(*OverlayComboBox->GetSelectedItem()); } return LOCTEXT("NoneComboOption", "None"); }) ]
764 Записывает в OverlayParameterWidget значение SNew(SHorizontalBox)
765 Записывает в OverlayParameterListWidget значение SNew(SVerticalBox)
767 Возвращает OverlayComboBox.ToSharedRef()
```

<a id="sym-851927"></a>

## SCameraCalibrationSteps::BuildOverlayWidget::__anon9633865e2602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 731 · function

```
SCameraCalibrationSteps::BuildOverlayWidget::__anon9633865e2602(const TSharedPtr<FName>& LHS, const TSharedPtr<FName>& RHS)
```

Лямбда AST · строки 731–731

```
731 Захват лямбды — []
731 Возвращает LHS->Compare(*RHS) <= 0
```

<a id="sym-851928"></a>

## SCameraCalibrationSteps::BuildOverlayWidget::__anon9633865e2702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 738 · function

```
void SCameraCalibrationSteps::BuildOverlayWidget::__anon9633865e2702(TSharedPtr<FName> NewValue, ESelectInfo::Type Type)
```

Лямбда AST · строки 738–745

```
737 Захват лямбды — [&]
739 Если (CalibrationStepsController.IsValid())
741   Записывает в CurrentOverlayMID значение OverlayMIDs.FindRef(*NewValue).Get()
742   Вызывает CalibrationStepsController.Pin()->SetOverlayMaterial(CurrentOverlayMID, true, EOverlayPassType::UserOverlay)
743   Вызывает UpdateOverlayMaterialParameterWidget()
```

<a id="sym-851929"></a>

## SCameraCalibrationSteps::BuildOverlayWidget::__anon9633865e2802

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 747 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildOverlayWidget::__anon9633865e2802(TSharedPtr<FName> InOption)
```

Лямбда AST · строки 747–749

```
746 Захват лямбды — [&]
748 Возвращает SNew(STextBlock).Text(FText::FromName(*InOption))
```

<a id="sym-851930"></a>

## SCameraCalibrationSteps::BuildOverlayWidget::__anon9633865e2902

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 754 · function

```
FText SCameraCalibrationSteps::BuildOverlayWidget::__anon9633865e2902()
```

Лямбда AST · строки 754–761

```
753 Захват лямбды — [&]
755 Если (OverlayComboBox.IsValid() && OverlayComboBox->GetSelectedItem().IsValid())
757   Возвращает FText::FromName(*OverlayComboBox->GetSelectedItem())
760 Возвращает LOCTEXT("NoneComboOption", "None")
```

<a id="sym-851931"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 770 · function

```
void SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget()
```

AST · строки 770–961

```
772 Вызывает OverlayParameterWidget->ClearChildren()
773 Вызывает OverlayParameterListWidget->ClearChildren()
775 Если (!CalibrationStepsController.IsValid())
777   Завершает вызов без значения
780 Если (CalibrationStepsController.Pin()->IsOverlayEnabled(EOverlayPassType::UserOverlay))
782   Если (CurrentOverlayMID)
784     Объявляет — TMap<FMaterialParameterInfo, FMaterialParameterMetadata> ScalarParams;
785     Вызывает CurrentOverlayMID->GetAllParametersOfType(EMaterialParameterType::Scalar, ScalarParams)
787     Объявляет — TMap<FMaterialParameterInfo, FMaterialParameterMetadata> VectorParams;
788     Вызывает CurrentOverlayMID->GetAllParametersOfType(EMaterialParameterType::Vector, VectorParams)
791     Если (ScalarParams.Num() + VectorParams.Num() == 0)
793       Завершает вызов без значения
796     Перебор — for (const TPair<FMaterialParameterInfo, FMaterialParameterMetadata>& Param : ScalarParams)
798       Объявляет — const FMaterialParameterInfo ParameterInfo = Param.Key;
799       Объявляет — const FMaterialParameterMetadata ParameterData = Param.Value;
801       Операция — OverlayParameterListWidget->AddSlot() .Padding(5, 5) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString(ParameterInfo.Name.ToString())) ] + SHorizontalBox::Slot() [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .Delta(0.0f) .Value_Lambda([this, ParameterInfo]() { float ScalarValue = 0.0f; if (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get()) { Overlay->GetScalarParameterValue(ParameterInfo.Name, ScalarValue); } return ScalarValue; }) .MinSliderValue_Lambda([this, ParameterInfo]() { float MinValue = 0.0f; float MaxValue = 0.0f; if (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get()) { Overlay->GetScalarParameterSliderMinMax(ParameterInfo.Name, MinValue, MaxValue); } return MinValue; }) .MaxSliderValue_Lambda([this, ParameterInfo]() { float MinValue = 0.0f; float MaxValue = 0.0f; if (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get()) { Overlay->GetScalarParameterSliderMinMax(ParameterInfo.Name, MinValue, MaxValue); } return MaxValue; }) .OnValueChanged_Lambda([this, ParameterInfo](float NewValue) { if (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get()) { Overlay->SetScalarParameterValue(ParameterInfo.Name, NewValue); } }) .OnValueCommitted_Lambda([this, ParameterInfo](float NewValue, ETextCommit::Type) { if (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get()) { Overlay->SetScalarParameterValue(ParameterInfo.Name, NewValue); } }) ] ]
873     Перебор — for (const TPair<FMaterialParameterInfo, FMaterialParameterMetadata>& Param : VectorParams)
875       Объявляет — const FMaterialParameterInfo ParameterInfo = Param.Key;
876       Объявляет — const FMaterialParameterMetadata ParameterData = Param.Value;
878       Операция — OverlayParameterListWidget->AddSlot() .Padding(5, 5) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString(ParameterInfo.Name.ToString())) ] + SHorizontalBox::Slot() [ SNew(SComboButton) .ContentPadding(0) .HasDownArrow(false) .CollapseMenuOnParentFocus(true) .ButtonStyle(FAppStyle::Get(), "Sequencer.AnimationOutliner.ColorStrip") // Style matches the button used in cinematic film overlays .OnGetMenuContent_Lambda([this, ParameterInfo]() -> TSharedRef<SWidget> { return SNew(SColorPicker) .UseAlpha(true) .TargetColorAttribute_Lambda([this, ParameterInfo]() { FLinearColor ColorValue = FLinearColor(1.0f, 1.0f, 1.0f, 1.0f); if (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get()) { Overlay->GetVectorParameterValue(ParameterInfo.Name, ColorValue); } return ColorValue; }) .OnColorCommitted_Lambda([this, ParameterInfo](FLinearColor NewColor) { if (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get()) { Overlay->SetVectorParameterValue(ParameterInfo.Name, NewColor); } }); }) .ButtonContent() [ SNew(SColorBlock) .ShowBackgroundForAlpha(true) .Size(FVector2D(10.0f, 20.0f)) .Color_Lambda([this, ParameterInfo]() { FLinearColor ColorValue = FLinearColor(1.0f, 1.0f, 1.0f, 1.0f); if (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get()) { Overlay->GetVectorParameterValue(ParameterInfo.Name, ColorValue); } return ColorValue; }) ] ] ]
942     Операция — OverlayParameterWidget->AddSlot() .VAlign(VAlign_Top) .Padding(5, 10) .FillWidth(0.35f) [ SNew(STextBlock).Text(LOCTEXT("OverlayParams", "Overlay Parameters")) ]
951     Операция — OverlayParameterWidget->AddSlot() .VAlign(VAlign_Center) .Padding(10, 5) .FillWidth(0.65f) [ OverlayParameterListWidget.ToSharedRef() ]
```

<a id="sym-851932"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2a02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 820 · function

```
SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2a02()
```

Лямбда AST · строки 820–829

```
819 Захват лямбды — [this, ParameterInfo]
821 Объявляет — float ScalarValue = 0.0f;
823 Если (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get())
825   Вызывает Overlay->GetScalarParameterValue(ParameterInfo.Name, ScalarValue)
828 Возвращает ScalarValue
```

<a id="sym-851933"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2b02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 831 · function

```
SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2b02()
```

Лямбда AST · строки 831–841

```
830 Захват лямбды — [this, ParameterInfo]
832 Объявляет — float MinValue = 0.0f;
833 Объявляет — float MaxValue = 0.0f;
835 Если (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get())
837   Вызывает Overlay->GetScalarParameterSliderMinMax(ParameterInfo.Name, MinValue, MaxValue)
840 Возвращает MinValue
```

<a id="sym-851934"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2c02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 843 · function

```
SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2c02()
```

Лямбда AST · строки 843–853

```
842 Захват лямбды — [this, ParameterInfo]
844 Объявляет — float MinValue = 0.0f;
845 Объявляет — float MaxValue = 0.0f;
847 Если (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get())
849   Вызывает Overlay->GetScalarParameterSliderMinMax(ParameterInfo.Name, MinValue, MaxValue)
852 Возвращает MaxValue
```

<a id="sym-851935"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2d02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 855 · function

```
SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2d02(float NewValue)
```

Лямбда AST · строки 855–860

```
854 Захват лямбды — [this, ParameterInfo]
856 Если (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get())
858   Вызывает Overlay->SetScalarParameterValue(ParameterInfo.Name, NewValue)
```

<a id="sym-851936"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2e02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 862 · function

```
SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2e02(float NewValue, ETextCommit::Type)
```

Лямбда AST · строки 862–867

```
861 Захват лямбды — [this, ParameterInfo]
863 Если (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get())
865   Вызывает Overlay->SetScalarParameterValue(ParameterInfo.Name, NewValue)
```

<a id="sym-851937"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2f02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 898 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2f02()
```

Лямбда AST · строки 898–919

```
897 Захват лямбды — [this, ParameterInfo]
899 Возвращает SNew(SColorPicker) .UseAlpha(true) .TargetColorAttribute_Lambda([this, ParameterInfo]() { FLinearColor ColorValue = FLinearColor(1.0f, 1.0f, 1.0f, 1.0f); if (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get()) { Overlay->GetVectorParameterValue(ParameterInfo.Name, ColorValue); } return ColorValue; }) .OnColorCommitted_Lambda([this, ParameterInfo](FLinearColor NewColor) { if (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get()) { Overlay->SetVectorParameterValue(ParameterInfo.Name, NewColor); } })
```

<a id="sym-851938"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2f02::__anon9633865e3002

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 902 · function

```
SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2f02::__anon9633865e3002()
```

Лямбда AST · строки 902–911

```
901 Захват лямбды — [this, ParameterInfo]
903 Объявляет — FLinearColor ColorValue = FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
905 Если (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get())
907   Вызывает Overlay->GetVectorParameterValue(ParameterInfo.Name, ColorValue)
910 Возвращает ColorValue
```

<a id="sym-851939"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2f02::__anon9633865e3102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 913 · function

```
SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e2f02::__anon9633865e3102(FLinearColor NewColor)
```

Лямбда AST · строки 913–918

```
912 Захват лямбды — [this, ParameterInfo]
914 Если (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get())
916   Вызывает Overlay->SetVectorParameterValue(ParameterInfo.Name, NewColor)
```

<a id="sym-851940"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e3202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 926 · function

```
SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget::__anon9633865e3202()
```

Лямбда AST · строки 926–935

```
925 Захват лямбды — [this, ParameterInfo]
927 Объявляет — FLinearColor ColorValue = FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
929 Если (UMaterialInstanceDynamic* Overlay = CurrentOverlayMID.Get())
931   Вызывает Overlay->GetVectorParameterValue(ParameterInfo.Name, ColorValue)
934 Возвращает ColorValue
```

<a id="sym-851941"></a>

## SCameraCalibrationSteps::BuildStepSelectionWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 963 · function

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildStepSelectionWidget()
```

AST · строки 963–1070

```
965 Если (!CalibrationStepsController.IsValid())
967   Возвращает SNew(SHorizontalBox)
970 Вызывает StepToggles.Empty()
972 Объявляет — TSharedPtr<SHorizontalBox> ToggleButtonsBox = SNew(SHorizontalBox);
974 Перебор — for (const TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationStepsController.Pin()->GetCalibrationSteps())
976   Если (!Step.IsValid())
978     Переходит к следующей итерации — continue;
981   Объявляет — const FName StepName = Step->FriendlyName();
983   Объявляет — TSharedPtr<SCheckBox> ToggleButton = SNew(SCheckBox) // Toggle buttons are implemented as checkboxes .Style(FAppStyle::Get(), "PlacementBrowser.Tab") .OnCheckStateChanged_Lambda([&, StepName](ECheckBoxState CheckState)->void { SelectStep(StepName); }) .IsChecked_Lambda([&, StepName]() -> ECheckBoxState { // Note: This will be called every tick if (!CalibrationStepsController.IsValid()) { return ECheckBoxState::Unchecked; } // Return checked state only for the active step for (const TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationStepsController.Pin()->GetCalibrationSteps()) { if (!Step.IsValid()) { continue; } if (Step->FriendlyName() == StepName) { return Step->IsActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } } return ECheckBoxState::Unchecked; }) [ SNew(SOverlay) + SOverlay::Slot() .Padding(FMargin(6, 0, 0, 0)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("PlacementBrowser.Tab.Text")) .Text(FText::FromName(Step->FriendlyName())) ] + SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Fill) .Padding(0,0,0,5) // This separates the line from the bottom and makes it more discernible against unpredictable media plate colors. [ SNew(SImage) // Draws line that enforces the indication of the selected step .Image_Lambda([&, StepName]() -> const FSlateBrush* { // Note: This will be called every tick if (!CalibrationStepsController.IsValid()) { return nullptr; } for (const TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationStepsController.Pin()->GetCalibrationSteps()) { if (!Step.IsValid()) { continue; } if (Step->FriendlyName() == StepName) { return Step->IsActive() ? FAppStyle::GetBrush(TEXT("PlacementBrowser.ActiveTabBar")) : nullptr; } } return nullptr; }) ] ];
1060   Вызывает StepToggles.Add(StepName, ToggleButton)
1062   Операция — ToggleButtonsBox->AddSlot() [ToggleButton.ToSharedRef() ]
1066 Возвращает SNew(SBox) .MinDesiredHeight(1.5 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) .MaxDesiredHeight(1.5 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) [ToggleButtonsBox.ToSharedRef()]
```

<a id="sym-851942"></a>

## SCameraCalibrationSteps::BuildStepSelectionWidget::__anon9633865e3302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 986 · function

```
void SCameraCalibrationSteps::BuildStepSelectionWidget::__anon9633865e3302(ECheckBoxState CheckState)
```

Лямбда AST · строки 986–988

```
985 Захват лямбды — [&, StepName]
987 Вызывает SelectStep(StepName)
```

<a id="sym-851943"></a>

## SCameraCalibrationSteps::BuildStepSelectionWidget::__anon9633865e3402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 990 · function

```
ECheckBoxState SCameraCalibrationSteps::BuildStepSelectionWidget::__anon9633865e3402()
```

Лямбда AST · строки 990–1013

```
989 Захват лямбды — [&, StepName]
993 Если (!CalibrationStepsController.IsValid())
995   Возвращает ECheckBoxState::Unchecked
999 Перебор — for (const TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationStepsController.Pin()->GetCalibrationSteps())
1001   Если (!Step.IsValid())
1003     Переходит к следующей итерации — continue;
1006   Если (Step->FriendlyName() == StepName)
1008     Возвращает Step->IsActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1012 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-851944"></a>

## SCameraCalibrationSteps::BuildStepSelectionWidget::__anon9633865e3502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 1034 · function

```
const FSlateBrush * SCameraCalibrationSteps::BuildStepSelectionWidget::__anon9633865e3502()
```

Лямбда AST · строки 1034–1056

```
1033 Захват лямбды — [&, StepName]
1037 Если (!CalibrationStepsController.IsValid())
1039   Возвращает nullptr
1042 Перебор — for (const TStrongObjectPtr<UCameraCalibrationStep>& Step : CalibrationStepsController.Pin()->GetCalibrationSteps())
1044   Если (!Step.IsValid())
1046     Переходит к следующей итерации — continue;
1049   Если (Step->FriendlyName() == StepName)
1051     Возвращает Step->IsActive() ? FAppStyle::GetBrush(TEXT("PlacementBrowser.ActiveTabBar")) : nullptr
1055 Возвращает nullptr
```

<a id="sym-851945"></a>

## SCameraCalibrationSteps::SelectStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 1072 · function

```
void SCameraCalibrationSteps::SelectStep(const FName & StepName)
```

AST · строки 1072–1102

```
1074 Если (!CalibrationStepsController.IsValid() || !StepWidgetSwitcher.IsValid())
1076   Вызывает UE_LOGF(LogCameraCalibrationEditor, Error, "CalibrationStepsController and/or StepWidgetSwitcher were unexpectedly invalid")
1077   Завершает вызов без значения
1081 Вызывает CalibrationStepsController.Pin()->SelectStep(StepName)
1085 Объявляет — int32 StepIdx = 0;
1087 Перебор — for (const TStrongObjectPtr<UCameraCalibrationStep>& Step: CalibrationStepsController.Pin()->GetCalibrationSteps())
1089   Если (!Step.IsValid())
1091     Переходит к следующей итерации — continue;
1094   Если (Step->FriendlyName() == StepName)
1096     Вызывает StepWidgetSwitcher->SetActiveWidgetIndex(StepIdx)
1097     Выходит из ближайшего цикла или switch — break;
1100   Операция — StepIdx++
```

<a id="sym-851946"></a>

## SCameraCalibrationSteps::GetMediaPlaybackControlsVisibility

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.cpp, строка 1104 · function

```
EVisibility SCameraCalibrationSteps::GetMediaPlaybackControlsVisibility() const
```

AST · строки 1104–1112

```
1106 Объявляет — TSharedPtr<FCameraCalibrationStepsController> StepsController = CalibrationStepsController.Pin();
1107 Если (StepsController)
1109   Возвращает StepsController->AreMediaPlaybackControlsVisible() ? EVisibility::Visible : EVisibility::Collapsed
1111 Возвращает EVisibility::Collapsed
```

<a id="sym-851947"></a>

## SCameraCalibrationSteps::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 38 · function

```
SCameraCalibrationSteps::SLATE_BEGIN_ARGS(SCameraCalibrationSteps)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-851948"></a>

## SCameraCalibrationSteps::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 42 · prototype

```
void SCameraCalibrationSteps::Construct(const FArguments & InArgs,TWeakPtr<FCameraCalibrationStepsController> InCalibrationStepsController)
```

[Разбор связанной реализации](symbols-0852.md#sym-851881)

<a id="sym-851949"></a>

## SCameraCalibrationSteps::AddReferencedObjects

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 46 · prototype

```
void SCameraCalibrationSteps::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0852.md#sym-851880)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-851950"></a>

## SCameraCalibrationSteps::GetReferencerName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 47 · function

```
FString SCameraCalibrationSteps::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SCameraCalibrationSteps". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает TEXT("SCameraCalibrationSteps")
```

<a id="sym-851951"></a>

## SCameraCalibrationSteps::BuildCameraPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 56 · prototype

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildCameraPickerWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-851901)

Комментарий исходника

```
Builds the UI used to pick the camera used for the CG layer of the comp
```

<a id="sym-851952"></a>

## SCameraCalibrationSteps::BuildSimulcamWiperWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 59 · prototype

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildSimulcamWiperWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-851904)

Комментарий исходника

```
Builds the UI for the simulcam wiper
```

<a id="sym-851953"></a>

## SCameraCalibrationSteps::BuildMediaSourceTypeWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 62 · prototype

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaSourceTypeWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-851907)

Комментарий исходника

```
Builds the media source type picker
```

<a id="sym-851954"></a>

## SCameraCalibrationSteps::BuildMediaSourceWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 65 · prototype

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaSourceWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-851912)

Комментарий исходника

```
Builds the UI for the media source picker
```

<a id="sym-851955"></a>

## SCameraCalibrationSteps::BuildMediaSourceAssetPicker

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 68 · prototype

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaSourceAssetPicker()
```

[Разбор связанной реализации](symbols-0852.md#sym-851915)

Комментарий исходника

```
Builds an asset picker for media source assets
```

<a id="sym-851956"></a>

## SCameraCalibrationSteps::BuildMediaTextureAssetPicker

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 71 · prototype

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaTextureAssetPicker()
```

[Разбор связанной реализации](symbols-0852.md#sym-851918)

Комментарий исходника

```
Builds an asset picker for media texture assets
```

<a id="sym-851957"></a>

## SCameraCalibrationSteps::BuildMediaProfileSourcePicker

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 74 · prototype

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildMediaProfileSourcePicker()
```

[Разбор связанной реализации](symbols-0852.md#sym-851921)

Комментарий исходника

```
Builds a combo box that displays the media source in the current media profile
```

<a id="sym-851958"></a>

## SCameraCalibrationSteps::BuildOverlayWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 77 · prototype

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildOverlayWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-851926)

Комментарий исходника

```
Builds the UI for the overlay picker
```

<a id="sym-851959"></a>

## SCameraCalibrationSteps::BuildStepSelectionWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 80 · prototype

```
TSharedRef<SWidget> SCameraCalibrationSteps::BuildStepSelectionWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-851941)

Комментарий исходника

```
Builds the UI for the calibration step selection
```

<a id="sym-851960"></a>

## SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 83 · prototype

```
void SCameraCalibrationSteps::UpdateOverlayMaterialParameterWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-851931)

Комментарий исходника

```
Updates the material parameter widget to display the parameters for the currently selected overlay
```

<a id="sym-851961"></a>

## SCameraCalibrationSteps::SelectStep

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 86 · prototype

```
void SCameraCalibrationSteps::SelectStep(const FName & StepName)
```

[Разбор связанной реализации](symbols-0852.md#sym-851945)

Комментарий исходника

```
Expected to be called when user selects a new step via the UI
```

<a id="sym-851962"></a>

## SCameraCalibrationSteps::GetMediaPlaybackControlsVisibility

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SCameraCalibrationSteps.h, строка 89 · prototype

```
EVisibility SCameraCalibrationSteps::GetMediaPlaybackControlsVisibility() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851946)

Комментарий исходника

```
Determines the visibility of the media playback control buttons
```

<a id="sym-851963"></a>

## SImageCenterToolPanel::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.cpp, строка 19 · function

```
void SImageCenterToolPanel::Construct(const FArguments & InArgs,UImageCenterTool * InImageCenterTool)
```

AST · строки 19–61

```
21 Записывает в ImageCenterTool значение InImageCenterTool
24 Записывает в ImageCenterUI значение SNew(SVerticalBox)
26 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() // Right toolbar .FillWidth(0.25f) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Algo picker .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("ImageCenterAlgo", "Image Center Algo"), BuildImageCenterAlgoPickerWidget())] + SVerticalBox::Slot() // Algo UI .AutoHeight() [BuildImageCenterUIWrapper()] + SVerticalBox::Slot() // Save Image Center .AutoHeight() .Padding(0, 20) [ SNew(SButton).Text(LOCTEXT("AddToImageCenterLUT", "Update Image Center Calibration")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([&]() -> FReply { if (ImageCenterTool.IsValid()) { ImageCenterTool->OnSaveCurrentImageCenter(); } return FReply::Handled(); }) ] ] ]
```

<a id="sym-851964"></a>

## SImageCenterToolPanel::Construct::__anon2924dc700102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.cpp, строка 51 · function

```
FReply SImageCenterToolPanel::Construct::__anon2924dc700102()
```

Лямбда AST · строки 51–57

```
50 Захват лямбды — [&]
52 Если (ImageCenterTool.IsValid())
54   Вызывает ImageCenterTool->OnSaveCurrentImageCenter()
56 Возвращает FReply::Handled()
```

<a id="sym-851965"></a>

## SImageCenterToolPanel::BuildImageCenterUIWrapper

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.cpp, строка 63 · function

```
TSharedRef<SWidget> SImageCenterToolPanel::BuildImageCenterUIWrapper()
```

AST · строки 63–70

```
65 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() // Algo's Widget .AutoHeight() [ImageCenterUI.ToSharedRef()]
```

<a id="sym-851966"></a>

## SImageCenterToolPanel::UpdateImageCenterUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.cpp, строка 72 · function

```
void SImageCenterToolPanel::UpdateImageCenterUI()
```

AST · строки 72–105

```
74 Вызывает check(AlgosComboBox.IsValid())
77 Объявляет — const UCameraImageCenterAlgo* OldAlgo = ImageCenterTool->GetAlgo();
80 Объявляет — const FName AlgoName(*AlgosComboBox->GetSelectedItem());
81 Вызывает ImageCenterTool->SetAlgo(AlgoName)
84 Объявляет — UCameraImageCenterAlgo* Algo = ImageCenterTool->GetAlgo();
87 Если (!Algo)
89   Вызывает UpdateAlgosOptions()
90   Завершает вызов без значения
94 Если (Algo == OldAlgo)
96   Завершает вызов без значения
100 Вызывает check(ImageCenterUI.IsValid())
101 Вызывает ImageCenterUI->ClearChildren()
104 Операция — ImageCenterUI->AddSlot()[Algo->BuildUI()]
```

<a id="sym-851967"></a>

## SImageCenterToolPanel::UpdateAlgosOptions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.cpp, строка 107 · function

```
void SImageCenterToolPanel::UpdateAlgosOptions()
```

AST · строки 107–122

```
109 Вызывает CurrentAlgos.Empty()
112 Объявляет — UCameraCalibrationSubsystem* Subsystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
113 Вызывает check(Subsystem)
115 Перебор — for (FName& Name : Subsystem->GetCameraImageCenterAlgos())
117   Вызывает CurrentAlgos.Add(MakeShared<FString>(Name.ToString()))
121 Вызывает AlgosComboBox->RefreshOptions()
```

<a id="sym-851968"></a>

## SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.cpp, строка 124 · function

```
TSharedRef<SWidget> SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget()
```

AST · строки 124–216

```
128 Записывает в AlgosComboBox значение SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&CurrentAlgos) .OnSelectionChanged_Lambda([&](TSharedPtr<FString> NewValue, ESelectInfo::Type Type) -> void { // Replace the custom algo widget UpdateImageCenterUI(); }) .OnGenerateWidget_Lambda([&](TSharedPtr<FString> InOption) -> TSharedRef<SWidget> { return SNew(STextBlock).Text(FText::FromString(*InOption)); }) .InitiallySelectedItem(nullptr) [ SNew(STextBlock) .Text_Lambda([&]() -> FText { if (AlgosComboBox.IsValid() && AlgosComboBox->GetSelectedItem().IsValid()) { return FText::FromString(*AlgosComboBox->GetSelectedItem()); } return LOCTEXT("InvalidComboOption", "Invalid"); }) ]
154 Вызывает UpdateAlgosOptions()
157 Если (CurrentAlgos.Num())
159   Вызывает AlgosComboBox->SetSelectedItem(CurrentAlgos[0])
161 Иначе
163   Вызывает AlgosComboBox->SetSelectedItem(nullptr)
166 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() // algo picker [ AlgosComboBox.ToSharedRef() ] + SHorizontalBox::Slot() // Help button .AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("ShowHelp_Tip", "Help about this algo")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked_Lambda([&]() -> FReply { if (!ImageCenterTool.IsValid()) { return FReply::Handled(); } UCameraImageCenterAlgo* Algo = ImageCenterTool->GetAlgo(); if (!Algo) { return FReply::Handled(); } TSharedRef<SCustomDialog> AlgoHelpWindow = SNew(SCustomDialog) .Title(FText::FromName(ImageCenterTool->FriendlyName())) .Content() [ Algo->BuildHelpWidget() ] .Buttons({ SCustomDialog::FButton(LOCTEXT("Ok", "Ok")) }); AlgoHelpWindow->Show(); return FReply::Handled(); }) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.12")) .Text(FEditorFontGlyphs::Info_Circle) .ColorAndOpacity(FLinearColor::White) ] ]
```

<a id="sym-851969"></a>

## SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget::__anon2924dc700202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.cpp, строка 131 · function

```
void SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget::__anon2924dc700202(TSharedPtr<FString> NewValue, ESelectInfo::Type Type)
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — [&]
133 Вызывает UpdateImageCenterUI()
```

<a id="sym-851970"></a>

## SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget::__anon2924dc700302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.cpp, строка 136 · function

```
TSharedRef<SWidget> SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget::__anon2924dc700302(TSharedPtr<FString> InOption)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [&]
137 Возвращает SNew(STextBlock).Text(FText::FromString(*InOption))
```

<a id="sym-851971"></a>

## SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget::__anon2924dc700402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.cpp, строка 143 · function

```
FText SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget::__anon2924dc700402()
```

Лямбда AST · строки 143–150

```
142 Захват лямбды — [&]
144 Если (AlgosComboBox.IsValid() && AlgosComboBox->GetSelectedItem().IsValid())
146   Возвращает FText::FromString(*AlgosComboBox->GetSelectedItem())
149 Возвращает LOCTEXT("InvalidComboOption", "Invalid")
```

<a id="sym-851972"></a>

## SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget::__anon2924dc700502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.cpp, строка 182 · function

```
FReply SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget::__anon2924dc700502()
```

Лямбда AST · строки 182–207

```
181 Захват лямбды — [&]
183 Если (!ImageCenterTool.IsValid())
185   Возвращает FReply::Handled()
188 Объявляет — UCameraImageCenterAlgo* Algo = ImageCenterTool->GetAlgo();
190 Если (!Algo)
192   Возвращает FReply::Handled()
195 Объявляет — TSharedRef<SCustomDialog> AlgoHelpWindow = SNew(SCustomDialog) .Title(FText::FromName(ImageCenterTool->FriendlyName())) .Content() [ Algo->BuildHelpWidget() ] .Buttons({ SCustomDialog::FButton(LOCTEXT("Ok", "Ok")) });
204 Вызывает AlgoHelpWindow->Show()
206 Возвращает FReply::Handled()
```

<a id="sym-851973"></a>

## SImageCenterToolPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.h, строка 20 · function

```
SImageCenterToolPanel::SLATE_BEGIN_ARGS(SImageCenterToolPanel)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-851974"></a>

## SImageCenterToolPanel::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.h, строка 24 · prototype

```
void SImageCenterToolPanel::Construct(const FArguments & InArgs,UImageCenterTool * InImageCenterTool)
```

[Разбор связанной реализации](symbols-0852.md#sym-851963)

<a id="sym-851975"></a>

## SImageCenterToolPanel::BuildImageCenterUIWrapper

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.h, строка 29 · prototype

```
TSharedRef<SWidget> SImageCenterToolPanel::BuildImageCenterUIWrapper()
```

[Разбор связанной реализации](symbols-0852.md#sym-851965)

Комментарий исходника

```
Builds the wrapper for the currently selected iamge center UI
```

<a id="sym-851976"></a>

## SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.h, строка 32 · prototype

```
TSharedRef<SWidget> SImageCenterToolPanel::BuildImageCenterAlgoPickerWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-851968)

Комментарий исходника

```
Builds the UI for the image center algorithm picker
```

<a id="sym-851977"></a>

## SImageCenterToolPanel::UpdateImageCenterUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.h, строка 35 · prototype

```
void SImageCenterToolPanel::UpdateImageCenterUI()
```

[Разбор связанной реализации](symbols-0852.md#sym-851966)

Комментарий исходника

```
Updates the UI so that it matches the selected image center algorithm (if necessary)
```

<a id="sym-851978"></a>

## SImageCenterToolPanel::UpdateAlgosOptions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SImageCenterToolPanel.h, строка 38 · prototype

```
void SImageCenterToolPanel::UpdateAlgosOptions()
```

[Разбор связанной реализации](symbols-0852.md#sym-851967)

Комментарий исходника

```
Refreshes the list of available image center algorithms shown in the AlgosComboBox
```

<a id="sym-851979"></a>

## UE::LensAddDataAnalytics::RecordEvent

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 30 · function

```
void UE::LensAddDataAnalytics::RecordEvent(ELensDataCategory Category)
```

AST · строки 30–40

```
32 Если (FEngineAnalytics::IsAvailable())
34   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
36   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Category"), *UEnum::GetDisplayValueAsText(Category).ToString()))
38   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("CameraCalibration.AddLensDataPoint"), EventAttributes)
```

<a id="sym-851980"></a>

## FDistortionInfoCustomization::FDistortionInfoCustomization

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 51 · function

```
FDistortionInfoCustomization::FDistortionInfoCustomization(TSubclassOf<ULensModel> InLensModel)
```

AST · строки 51–54

```
52 Инициализирует — : IPropertyTypeCustomization() , CurrentLensModel(MoveTemp(InLensModel))
54 Пустое тело функции.
```

<a id="sym-851981"></a>

## FDistortionInfoCustomization::CustomizeHeader

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 57 · function

```
void FDistortionInfoCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-851982"></a>

## FDistortionInfoCustomization::CustomizeChildren

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 61 · function

```
void FDistortionInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 61–98

```
63 Если (CurrentLensModel)
65   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
66   Объявляет — FDetailsViewArgs DetailArgs;
67   Записывает в DetailArgs.bAllowSearch значение false
68   Записывает в DetailArgs.bShowScrollBar значение true
70   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
72   Записывает в DistortionParameters значение MakeShared<FStructOnScope>(CurrentLensModel.GetDefaultObject()->GetParameterStruct())
73   Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, DistortionParameters);
75   Объявляет — uint32 NumChildren;
76   Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
78   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
80     Объявляет — const TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
81     Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
83     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDistortionInfo, Parameters))
85       Записывает в DistortionParametersArrayHandle значение ChildHandle
86       Объявляет — IDetailPropertyRow* ParametersRow = StructBuilder.AddExternalStructure(DistortionParameters.ToSharedRef());
87       Вызывает ParametersRow->GetPropertyHandle()->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDistortionInfoCustomization::OnDistortionParametersChanged))
89     Иначе
91       Вызывает StructBuilder.AddProperty(ChildHandle).ShowPropertyButtons(false)
96   Вызывает OnDistortionParametersChanged()
```

<a id="sym-851983"></a>

## FDistortionInfoCustomization::OnDistortionParametersChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 102 · function

```
void FDistortionInfoCustomization::OnDistortionParametersChanged() const
```

AST · строки 102–117

```
105 Если (!CurrentLensModel)
107   Завершает вызов без значения
110 Объявляет — TArray<void*> RawData;
111 Вызывает DistortionParametersArrayHandle->AccessRawData(RawData)
112 Если (RawData.Num() == 1 && RawData[0])
114   Объявляет — TArray<float>* RawParametersArray = reinterpret_cast<TArray<float>*>(RawData[0]);
115   Вызывает CurrentLensModel.GetDefaultObject()->ToArray(*DistortionParameters, *RawParametersArray)
```

<a id="sym-851984"></a>

## SLensDataAddPointDialog::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 131 · function

```
void SLensDataAddPointDialog::Construct(const FArguments & InArgs,ULensFile * InLensFile,ELensDataCategory InitialDataCategory)
```

AST · строки 131–228

```
133 Записывает в LensFile значение TStrongObjectPtr<ULensFile>(InLensFile)
134 Записывает в CachedFIZ значение InArgs._CachedFIZData
135 Записывает в OnDataPointAdded значение InArgs._OnDataPointAdded
138 Записывает в FocalLengthData значение MakeShared<TStructOnScope<FFocalLengthInfo>>()
139 Записывает в DistortionInfoData значение MakeShared<TStructOnScope<FDistortionInfoContainer>>()
140 Записывает в ImageCenterData значение MakeShared<TStructOnScope<FImageCenterInfo>>()
141 Записывает в NodalOffsetData значение MakeShared<TStructOnScope<FNodalPointOffset>>()
142 Записывает в STMapData значение MakeShared<TStructOnScope<FSTMapInfo>>()
144 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("DataCategoryLabel", "Data Type")) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .TransformPolicy(ETextTransformPolicy::ToUpper) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SComboButton) .OnGetMenuContent(this, &SLensDataAddPointDialog::MakeDataCategoryMenuWidget) .ContentPadding(FMargin(4.0, 2.0)) .ButtonContent() [ SNew(STextBlock) .Text(MakeAttributeLambda([this] { switch (SelectedCategory) { case ELensDataCategory::Focus: return LOCTEXT("FocusCategory", "Encoder - Focus"); case ELensDataCategory::Iris: return LOCTEXT("IrisCategory", "Encoder - Iris"); case ELensDataCategory::Zoom: return LOCTEXT("ZoomCategory", "Focal Length"); case ELensDataCategory::Distortion: return LOCTEXT("DistortionCategory", "Distortion Parameters"); case ELensDataCategory::ImageCenter: return LOCTEXT("ImageCenterCategory", "Image Center"); case ELensDataCategory::NodalOffset: return LOCTEXT("NodalOffsetCategory", "Nodal offset"); case ELensDataCategory::STMap: return LOCTEXT("STMapCategory", "STMap"); default: return LOCTEXT("InvalidCategory", "Invalid"); } })) ] ] ] ] + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SAssignNew(TrackingDataContainer, SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) ] + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .FillHeight(0.7f) [ SAssignNew(LensDataContainer, SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) ] + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ MakeButtonsWidget() ] ] ]
227 Вызывает SetDataCategory(InitialDataCategory)
```

<a id="sym-851985"></a>

## SLensDataAddPointDialog::Construct::__anon01dede2d0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 178 · function

```
SLensDataAddPointDialog::Construct::__anon01dede2d0102
```

Лямбда AST · строки 178–190

```
177 Захват лямбды — [this]
179 Выбор ветви — switch (SelectedCategory)
181   Ветка ELensDataCategory::Focus
181     Возвращает LOCTEXT("FocusCategory", "Encoder - Focus")
182   Ветка ELensDataCategory::Iris
182     Возвращает LOCTEXT("IrisCategory", "Encoder - Iris")
183   Ветка ELensDataCategory::Zoom
183     Возвращает LOCTEXT("ZoomCategory", "Focal Length")
184   Ветка ELensDataCategory::Distortion
184     Возвращает LOCTEXT("DistortionCategory", "Distortion Parameters")
185   Ветка ELensDataCategory::ImageCenter
185     Возвращает LOCTEXT("ImageCenterCategory", "Image Center")
186   Ветка ELensDataCategory::NodalOffset
186     Возвращает LOCTEXT("NodalOffsetCategory", "Nodal offset")
187   Ветка ELensDataCategory::STMap
187     Возвращает LOCTEXT("STMapCategory", "STMap")
188   Ветка default
188     Возвращает LOCTEXT("InvalidCategory", "Invalid")
```

<a id="sym-851986"></a>

## SLensDataAddPointDialog::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 230 · function

```
void SLensDataAddPointDialog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 230–234

```
232 Вызывает RefreshEvaluationData()
233 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-851987"></a>

## SLensDataAddPointDialog::OpenDialog

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 236 · function

```
void SLensDataAddPointDialog::OpenDialog(ULensFile * InLensFile,ELensDataCategory InitialDataCategory,TAttribute<FCachedFIZData> InCachedFIZData,const FSimpleDelegate & InOnDataPointAdded)
```

AST · строки 236–246

```
238 Объявляет — TSharedPtr<SWindow> PopupWindow = FCameraCalibrationToolkit::OpenPopupWindow(LOCTEXT("LensEditorAddPointDialog", "Add Lens Data Point"));
240 Объявляет — TSharedPtr<SLensDataAddPointDialog> AddPointDialog = SNew(SLensDataAddPointDialog, InLensFile, InitialDataCategory) .CachedFIZData(MoveTemp(InCachedFIZData)) .OnDataPointAdded(InOnDataPointAdded);
245 Вызывает PopupWindow->SetContent(AddPointDialog.ToSharedRef())
```

<a id="sym-851988"></a>

## SLensDataAddPointDialog::OnAddDataPointClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 248 · function

```
FReply SLensDataAddPointDialog::OnAddDataPointClicked()
```

AST · строки 248–261

```
250 Объявляет — const FScopedTransaction MapPointAdded(LOCTEXT("MapPointAdded", "Map Point Added"));
251 Вызывает LensFile->Modify()
253 Вызывает AddDataToLensFile()
255 Вызывает UE::LensAddDataAnalytics::RecordEvent(SelectedCategory)
257 Вызывает OnDataPointAdded.ExecuteIfBound()
259 Вызывает CloseDialog()
260 Возвращает FReply::Handled()
```

<a id="sym-851989"></a>

## SLensDataAddPointDialog::OnCancelDataPointClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 263 · function

```
FReply SLensDataAddPointDialog::OnCancelDataPointClicked()
```

AST · строки 263–267

```
265 Вызывает CloseDialog()
266 Возвращает FReply::Handled()
```

<a id="sym-851990"></a>

## SLensDataAddPointDialog::MakeTrackingDataWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 269 · function

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeTrackingDataWidget()
```

AST · строки 269–338

```
271 Объявляет — TSharedPtr<SWidget> TrackingWidget = SNullWidget::NullWidget;
273 Объявляет — const auto MakeRowWidget = [this](const FString& Label, int32 Index) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 8.f, 0.f, 8.f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(MakeAttributeLambda([this, Index]() { return IsTrackingDataOverrided(Index) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })) .OnCheckStateChanged(this, &SLensDataAddPointDialog::OnOverrideTrackingData, Index) .ToolTipText(LOCTEXT("TrackingDataCheckboxTooltip", "Check to override incoming tracking data for this input")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(Label)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .IsEnabled(MakeAttributeLambda([this, Index]() { return IsTrackingDataOverrided(Index); })) .Value(MakeAttributeLambda([this, Index]() { return TOptional<float>(GetTrackingData(Index)); })) .OnValueChanged(this, &SLensDataAddPointDialog::SetTrackingData, Index) ]; };
304 Выбор ветви — switch (SelectedCategory)
306   Ветка ELensDataCategory::Focus
308     Записывает в TrackingWidget значение MakeRowWidget(TEXT("Input Focus"), 0)
309     Выходит из ближайшего цикла или switch — break;
311   Ветка ELensDataCategory::Iris
313     Записывает в TrackingWidget значение MakeRowWidget(TEXT("Input Iris"), 0)
314     Выходит из ближайшего цикла или switch — break;
316   Ветка ELensDataCategory::Zoom
317   Ветка ELensDataCategory::Distortion
318   Ветка ELensDataCategory::ImageCenter
319   Ветка ELensDataCategory::NodalOffset
320   Ветка ELensDataCategory::STMap
321   Ветка default
323     Записывает в TrackingWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() [ MakeRowWidget(TEXT("Input Focus"), 0) ] + SVerticalBox::Slot() [ MakeRowWidget(TEXT("Input Zoom"), 1) ]
333     Выходит из ближайшего цикла или switch — break;
337 Возвращает TrackingWidget.ToSharedRef()
```

<a id="sym-851991"></a>

## SLensDataAddPointDialog::MakeTrackingDataWidget::__anon01dede2d0202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 274 · function

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeTrackingDataWidget::__anon01dede2d0202(const FString& Label, int32 Index)
```

Лямбда AST · строки 274–301

```
273 Захват лямбды — [this]
275 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 8.f, 0.f, 8.f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(MakeAttributeLambda([this, Index]() { return IsTrackingDataOverrided(Index) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })) .OnCheckStateChanged(this, &SLensDataAddPointDialog::OnOverrideTrackingData, Index) .ToolTipText(LOCTEXT("TrackingDataCheckboxTooltip", "Check to override incoming tracking data for this input")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(Label)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .IsEnabled(MakeAttributeLambda([this, Index]() { return IsTrackingDataOverrided(Index); })) .Value(MakeAttributeLambda([this, Index]() { return TOptional<float>(GetTrackingData(Index)); })) .OnValueChanged(this, &SLensDataAddPointDialog::SetTrackingData, Index) ]
```

<a id="sym-851992"></a>

## SLensDataAddPointDialog::MakeTrackingDataWidget::__anon01dede2d0202::__anon01dede2d0302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 282 · function

```
SLensDataAddPointDialog::MakeTrackingDataWidget::__anon01dede2d0202::__anon01dede2d0302()
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [this, Index]
282 Возвращает IsTrackingDataOverrided(Index) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-851993"></a>

## SLensDataAddPointDialog::MakeTrackingDataWidget::__anon01dede2d0202::__anon01dede2d0402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 297 · function

```
SLensDataAddPointDialog::MakeTrackingDataWidget::__anon01dede2d0202::__anon01dede2d0402()
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — [this, Index]
297 Возвращает IsTrackingDataOverrided(Index)
```

<a id="sym-851994"></a>

## SLensDataAddPointDialog::MakeTrackingDataWidget::__anon01dede2d0202::__anon01dede2d0502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 298 · function

```
SLensDataAddPointDialog::MakeTrackingDataWidget::__anon01dede2d0202::__anon01dede2d0502()
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [this, Index]
298 Возвращает TOptional<float>(GetTrackingData(Index))
```

<a id="sym-851995"></a>

## SLensDataAddPointDialog::OnUnitsChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 340 · function

```
void SLensDataAddPointDialog::OnUnitsChanged()
```

AST · строки 340–344

```
343 Вызывает LensDataContainer->SetContent(MakeLensDataWidget())
```

<a id="sym-851996"></a>

## SLensDataAddPointDialog::GetDefaultFocalLengthValue

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 346 · function

```
FVector2D SLensDataAddPointDialog::GetDefaultFocalLengthValue() const
```

AST · строки 346–365

```
348 Объявляет — const ELensDisplayUnit DisplayUnit = GetDefault<UCameraCalibrationEditorSettings>()->DefaultDisplayUnit;
350 Объявляет — FVector2D DefaultValue;
351 Выбор ветви — switch (DisplayUnit)
353   Ветка ELensDisplayUnit::Millimeters
354     Записывает в DefaultValue значение FVector2D(LensFile->LensInfo.SensorDimensions[0], LensFile->LensInfo.SensorDimensions[0])
355     Выходит из ближайшего цикла или switch — break;
356   Ветка ELensDisplayUnit::Pixels
357     Записывает в DefaultValue значение FVector2D(LensFile->LensInfo.ImageDimensions[0], LensFile->LensInfo.ImageDimensions[0])
358     Выходит из ближайшего цикла или switch — break;
359   Ветка ELensDisplayUnit::Normalized
360   Ветка default
361     Записывает в DefaultValue значение FVector2D(1.0, (16.0 / 9.0))
362     Выходит из ближайшего цикла или switch — break;
364 Возвращает DefaultValue
```

<a id="sym-851997"></a>

## SLensDataAddPointDialog::GetDefaultImageCenterValue

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 367 · function

```
FVector2D SLensDataAddPointDialog::GetDefaultImageCenterValue() const
```

AST · строки 367–386

```
369 Объявляет — const ELensDisplayUnit DisplayUnit = GetDefault<UCameraCalibrationEditorSettings>()->DefaultDisplayUnit;
371 Объявляет — FVector2D DefaultValue;
372 Выбор ветви — switch (DisplayUnit)
374   Ветка ELensDisplayUnit::Millimeters
375     Записывает в DefaultValue значение FVector2D(LensFile->LensInfo.SensorDimensions[0] * 0.5, LensFile->LensInfo.SensorDimensions[1] * 0.5)
376     Выходит из ближайшего цикла или switch — break;
377   Ветка ELensDisplayUnit::Pixels
378     Записывает в DefaultValue значение FVector2D(LensFile->LensInfo.ImageDimensions[0] * 0.5, LensFile->LensInfo.ImageDimensions[1] * 0.5)
379     Выходит из ближайшего цикла или switch — break;
380   Ветка ELensDisplayUnit::Normalized
381   Ветка default
382     Записывает в DefaultValue значение FVector2D(0.5, 0.5)
383     Выходит из ближайшего цикла или switch — break;
385 Возвращает DefaultValue
```

<a id="sym-851998"></a>

## SLensDataAddPointDialog::MakeLensDataWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 388 · function

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeLensDataWidget()
```

AST · строки 388–593

```
390 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
391 Объявляет — FDetailsViewArgs DetailArgs;
392 Записывает в DetailArgs.bAllowSearch значение false
393 Записывает в DetailArgs.bShowScrollBar значение true
395 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
396 Объявляет — TSharedPtr<SWidget> LensDataWidget = SNullWidget::NullWidget;
398 Объявляет — FSinglePropertyParams InitParams;
399 Записывает в InitParams.NamePlacement значение EPropertyNamePlacement::Hidden
400 Объявляет — const TSharedPtr<ISinglePropertyView> UnitWidget = PropertyEditor.CreateSingleProperty( GetMutableDefault<UCameraCalibrationEditorSettings>(), GET_MEMBER_NAME_CHECKED(UCameraCalibrationEditorSettings, DefaultDisplayUnit), InitParams);
405 Объявляет — FSimpleDelegate OnUnitsChangedDelegate = FSimpleDelegate::CreateSP(this, &SLensDataAddPointDialog::OnUnitsChanged);
406 Вызывает UnitWidget->SetOnPropertyValueChanged(OnUnitsChangedDelegate)
408 Выбор ветви — switch (SelectedCategory)
410   Ветка ELensDataCategory::Focus
411   Ветка ELensDataCategory::Iris
413     Записывает в LensDataWidget значение MakeEncoderMappingWidget()
414     Выходит из ближайшего цикла или switch — break;
416   Ветка ELensDataCategory::Zoom
418     Вызывает FocalLengthData->InitializeAs<FFocalLengthInfo>()
419     Объявляет — FFocalLengthInfo* FocalLengthInstanceData = FocalLengthData->Cast<FFocalLengthInfo>();
420     Записывает в FocalLengthInstanceData->FxFy значение GetDefaultFocalLengthValue()
422     Объявляет — TSharedPtr<IStructureDetailsView> FocalLengthStructDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, FocalLengthData);
424     Записывает в LensDataWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f, 5.0f) [ SNew(STextBlock) .Text(LOCTEXT("FxFyDisplayUnitHelpText", "Choose the units that should be used for the value of FxFy below.\n" "If using mm or pixels, check that the sensor and image dimensions are set correctly in the Lens Information." )) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ UnitWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ FocalLengthStructDetailsView->GetWidget().ToSharedRef() ]
450     Выходит из ближайшего цикла или switch — break;
452   Ветка ELensDataCategory::Distortion
454     Вызывает DistortionInfoData->InitializeAs<FDistortionInfoContainer>()
455     Объявляет — TSharedPtr<IStructureDetailsView> DistortionDataStructDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, TSharedPtr<FStructOnScope>());
456     Вызывает DistortionDataStructDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout(FDistortionInfo::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([this]() { return MakeShared<FDistortionInfoCustomization>(LensFile->LensInfo.LensModel); }) )
459     Вызывает DistortionDataStructDetailsView->SetStructureData(DistortionInfoData)
461     Вызывает FocalLengthData->InitializeAs<FFocalLengthInfo>()
462     Объявляет — TSharedPtr<IStructureDetailsView> FocalLengthStructDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, FocalLengthData);
463     Объявляет — FFocalLengthInfo* FocalLengthInstanceData = FocalLengthData->Cast<FFocalLengthInfo>();
464     Записывает в FocalLengthInstanceData->FxFy значение GetDefaultFocalLengthValue()
466     Записывает в LensDataWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f, 5.0f) [ SNew(STextBlock) .Text(LOCTEXT("FxFyDisplayUnitHelpText", "Choose the units that should be used for the value of FxFy below.\n" "If using mm or pixels, check that the sensor and image dimensions are set correctly in the Lens Information." )) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ UnitWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ DistortionDataStructDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ FocalLengthStructDetailsView->GetWidget().ToSharedRef() ]
498     Выходит из ближайшего цикла или switch — break;
500   Ветка ELensDataCategory::ImageCenter
502     Вызывает ImageCenterData->InitializeAs<FImageCenterInfo>()
503     Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, ImageCenterData);
504     Объявляет — FImageCenterInfo* ImageCenterInstanceData = ImageCenterData->Cast<FImageCenterInfo>();
505     Записывает в ImageCenterInstanceData->PrincipalPoint значение GetDefaultImageCenterValue()
507     Записывает в LensDataWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f, 5.0f) [ SNew(STextBlock) .Text(LOCTEXT("ImageCenterDisplayUnitHelpText", "Choose the units that should be used for the value of ImageCenter below.\n" "If using mm or pixels, check that the sensor and image dimensions are set correctly in the Lens Information." )) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ UnitWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ StructureDetailsView->GetWidget().ToSharedRef() ]
533     Выходит из ближайшего цикла или switch — break;
535   Ветка ELensDataCategory::NodalOffset
537     Вызывает NodalOffsetData->InitializeAs<FNodalPointOffset>()
538     Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, NodalOffsetData);
539     Записывает в LensDataWidget значение StructureDetailsView->GetWidget()
540     Выходит из ближайшего цикла или switch — break;
542   Ветка ELensDataCategory::STMap
544     Вызывает STMapData->InitializeAs<FSTMapInfo>()
545     Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, STMapData);
547     Вызывает FocalLengthData->InitializeAs<FFocalLengthInfo>()
548     Объявляет — TSharedPtr<IStructureDetailsView> FocalLengthStructDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, FocalLengthData);
549     Объявляет — FFocalLengthInfo* FocalLengthInstanceData = FocalLengthData->Cast<FFocalLengthInfo>();
550     Записывает в FocalLengthInstanceData->FxFy значение GetDefaultFocalLengthValue()
552     Записывает в LensDataWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f, 5.0f) [ SNew(STextBlock) .Text(LOCTEXT("FxFyDisplayUnitHelpText", "Choose the units that should be used for the value of FxFy below.\n" "If using mm or pixels, check that the sensor and image dimensions are set correctly in the Lens Information." )) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ UnitWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ FocalLengthStructDetailsView->GetWidget().ToSharedRef() ]
584     Выходит из ближайшего цикла или switch — break;
586   Ветка default
588     Выходит из ближайшего цикла или switch — break;
592 Возвращает LensDataWidget.ToSharedRef()
```

<a id="sym-851999"></a>

## SLensDataAddPointDialog::MakeLensDataWidget::__anon01dede2d0602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 457 · function

```
SLensDataAddPointDialog::MakeLensDataWidget::__anon01dede2d0602()
```

Лямбда AST · строки 457–457

```
457 Захват лямбды — [this]
457 Возвращает MakeShared<FDistortionInfoCustomization>(LensFile->LensInfo.LensModel)
```

<a id="sym-852000"></a>

## SLensDataAddPointDialog::MakeButtonsWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 595 · function

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeButtonsWidget()
```

AST · строки 595–614

```
597 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SLensDataAddPointDialog::OnAddDataPointClicked) .HAlign(HAlign_Center) .Text(LOCTEXT("AddDataPoint", "Add")) ] + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SLensDataAddPointDialog::OnCancelDataPointClicked) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelAddingDataPoint", "Cancel")) ]
```

