# Записи 849001–850000

[По модулям](README.md) · [Предыдущий том](symbols-0849.md) · [Следующий том](symbols-0851.md)

<a id="sym-849001"></a>

## FAvaTextVisualizer::DrawEditGradientButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.cpp, строка 1390 · function

```
void FAvaTextVisualizer::DrawEditGradientButton(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

AST · строки 1390–1417

```
1397 Если (!InTextComponent)
1399   Завершает вызов без значения
1403 Объявляет — const UTexture2D* const UVSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::LinearGradientSprite);
1405 Если (!UVSprite || !UVSprite->GetResource())
1407   Завершает вызов без значения
1410 Объявляет — FVector IconLocation;
1411 Объявляет — float IconSize;
1412 Вызывает GetIconMetrics(InView, InIconIndex, IconLocation, IconSize)
1413 Вызывает InPDI->SetHitProxy(new HAvaTextEditGradientProxy(InTextComponent))
1414 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, UVSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
1416 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-849002"></a>

## FAvaTextVisualizer::DrawMaxTextWidthHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.cpp, строка 1419 · function

```
void FAvaTextVisualizer::DrawMaxTextWidthHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,const FLinearColor & InColor) const
```

AST · строки 1419–1446

```
1425 Объявляет — static constexpr float BaseSize = 1.f;
1427 Если (!InTextComponent)
1429   Завершает вызов без значения
1432 Объявляет — const UTexture2D* const UVSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::SizeSprite);
1434 Если (!UVSprite || !UVSprite->GetResource())
1436   Завершает вызов без значения
1439 Объявляет — const FVector IconLocation = GetWidthHandleLocation(InTextComponent);
1440 Объявляет — const float IconSize = BaseSize * GetIconSizeScale(InView, IconLocation);
1442 Вызывает InPDI->SetHitProxy(new HAvaTextMaxTextWidthHandleProxy(InTextComponent))
1443 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, UVSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
1445 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-849003"></a>

## FAvaTextVisualizer::DrawMaxTextHeightHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.cpp, строка 1448 · function

```
void FAvaTextVisualizer::DrawMaxTextHeightHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,const FLinearColor & InColor) const
```

AST · строки 1448–1472

```
1451 Объявляет — static constexpr float BaseSize = 1.f;
1453 Если (!InTextComponent)
1455   Завершает вызов без значения
1458 Объявляет — const UTexture2D* const UVSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::SizeSprite);
1460 Если (!UVSprite || !UVSprite->GetResource())
1462   Завершает вызов без значения
1465 Объявляет — const FVector IconLocation = GetHeightHandleLocation(InTextComponent);
1466 Объявляет — const float IconSize = BaseSize * GetIconSizeScale(InView, IconLocation);
1468 Вызывает InPDI->SetHitProxy(new HAvaTextMaxTextHeightHandleProxy(InTextComponent))
1469 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, UVSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
1471 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-849004"></a>

## FAvaTextVisualizer::DrawGradientLineStartHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.cpp, строка 1474 · function

```
void FAvaTextVisualizer::DrawGradientLineStartHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,const FVector & InLocation,const FLinearColor & InColor) const
```

AST · строки 1474–1503

```
1477 Объявляет — static constexpr float BaseSize = 1.5f;
1479 Если (!InTextComponent)
1481   Завершает вызов без значения
1484 Объявляет — const UTexture2D* const UVSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::ColorSelectionSprite);
1486 Если (!UVSprite || !UVSprite->GetResource())
1488   Завершает вызов без значения
1491 Объявляет — const FVector IconLocation = InLocation;
1492 Объявляет — const float IconSize = BaseSize * GetIconSizeScale(InView, IconLocation);
1495 Если (FVector::Distance(InLocation, GetGradientCenterHandleLocation(InTextComponent)) > BaseSize/2.0)
1497   Вызывает InPDI->SetHitProxy(new HAvaTextGradientLineStartHandleProxy(InTextComponent))
1500 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, UVSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
1502 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-849005"></a>

## FAvaTextVisualizer::DrawGradientLineEndHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.cpp, строка 1505 · function

```
void FAvaTextVisualizer::DrawGradientLineEndHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,const FVector & InLocation,const FLinearColor & InColor) const
```

AST · строки 1505–1534

```
1508 Объявляет — static constexpr float BaseSize = 1.5f;
1510 Если (!InTextComponent)
1512   Завершает вызов без значения
1515 Объявляет — const UTexture2D* const UVSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::ColorSelectionSprite);
1517 Если (!UVSprite || !UVSprite->GetResource())
1519   Завершает вызов без значения
1522 Объявляет — const FVector IconLocation = InLocation;
1523 Объявляет — const float IconSize = BaseSize * GetIconSizeScale(InView, IconLocation);
1526 Если (FVector::Distance(InLocation, GetGradientCenterHandleLocation(InTextComponent)) > BaseSize/2.0)
1528   Вызывает InPDI->SetHitProxy(new HAvaTextGradientLineEndHandleProxy(InTextComponent))
1531 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, UVSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
1533 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-849006"></a>

## FAvaTextVisualizer::DrawCharacterKerningButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.cpp, строка 1536 · function

```
void FAvaTextVisualizer::DrawCharacterKerningButton(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor)
```

AST · строки 1536–1559

```
1539 Если (!InTextComponent)
1541   Завершает вызов без значения
1544 Объявляет — UTexture2D* KerningSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::InnerSizeSprite);
1546 Если (!KerningSprite || !KerningSprite->GetResource())
1548   Завершает вызов без значения
1551 Объявляет — FVector IconLocation;
1552 Объявляет — float IconSize;
1553 Вызывает GetIconMetrics(InView, InIconIndex, IconLocation, IconSize)
1555 Вызывает InPDI->SetHitProxy(new HAvaTextCharacterKerningHandleProxy(InTextComponent, std::numeric_limits<uint16>::max()))
1556 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, KerningSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
1558 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-849007"></a>

## FAvaTextVisualizer::DrawCharacterKerningHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.cpp, строка 1561 · function

```
void FAvaTextVisualizer::DrawCharacterKerningHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,const FVector & InLocation,uint16 InCharacterIndex,const FLinearColor & InColor) const
```

AST · строки 1561–1585

```
1564 Объявляет — static constexpr float BaseSize = 1.f;
1566 Если (!InTextComponent)
1568   Завершает вызов без значения
1571 Объявляет — const UTexture2D* const KerningSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::SizeSprite);
1573 Если (!KerningSprite || !KerningSprite->GetResource())
1575   Завершает вызов без значения
1578 Объявляет — const FVector IconLocation = InLocation;
1579 Объявляет — const float IconSize = BaseSize * GetIconSizeScale(InView, IconLocation);
1581 Вызывает InPDI->SetHitProxy(new HAvaTextCharacterKerningHandleProxy(InTextComponent, InCharacterIndex))
1582 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, KerningSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
1584 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-849008"></a>

## HAvaTextMaxTextHeightProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 13 · prototype

```
HAvaTextMaxTextHeightProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849009"></a>

## HAvaTextMaxTextHeightProxy::HAvaTextMaxTextHeightProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 15 · function

```
HAvaTextMaxTextHeightProxy::HAvaTextMaxTextHeightProxy(const UActorComponent * InComponent)
```

AST · строки 15–17

```
16 Инициализирует — : HAvaHitProxy(InComponent)
17 Пустое тело функции.
```

<a id="sym-849010"></a>

## HAvaTextMaxTextHeightHandleProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 22 · prototype

```
HAvaTextMaxTextHeightHandleProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849011"></a>

## HAvaTextMaxTextHeightHandleProxy::HAvaTextMaxTextHeightHandleProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 24 · function

```
HAvaTextMaxTextHeightHandleProxy::HAvaTextMaxTextHeightHandleProxy(const UActorComponent * InComponent)
```

AST · строки 24–26

```
25 Инициализирует — : HAvaHitProxy(InComponent)
26 Пустое тело функции.
```

<a id="sym-849012"></a>

## HAvaTextMaxTextWidthProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 31 · prototype

```
HAvaTextMaxTextWidthProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849013"></a>

## HAvaTextMaxTextWidthProxy::HAvaTextMaxTextWidthProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 33 · function

```
HAvaTextMaxTextWidthProxy::HAvaTextMaxTextWidthProxy(const UActorComponent * InComponent)
```

AST · строки 33–35

```
34 Инициализирует — : HAvaHitProxy(InComponent)
35 Пустое тело функции.
```

<a id="sym-849014"></a>

## HAvaTextMaxTextWidthHandleProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 40 · prototype

```
HAvaTextMaxTextWidthHandleProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849015"></a>

## HAvaTextMaxTextWidthHandleProxy::HAvaTextMaxTextWidthHandleProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 42 · function

```
HAvaTextMaxTextWidthHandleProxy::HAvaTextMaxTextWidthHandleProxy(const UActorComponent * InComponent)
```

AST · строки 42–44

```
43 Инициализирует — : HAvaHitProxy(InComponent)
44 Пустое тело функции.
```

<a id="sym-849016"></a>

## HAvaTextScaleProportionallyProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 49 · prototype

```
HAvaTextScaleProportionallyProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849017"></a>

## HAvaTextScaleProportionallyProxy::HAvaTextScaleProportionallyProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 51 · function

```
HAvaTextScaleProportionallyProxy::HAvaTextScaleProportionallyProxy(const UActorComponent * InComponent)
```

AST · строки 51–53

```
52 Инициализирует — : HAvaHitProxy(InComponent)
53 Пустое тело функции.
```

<a id="sym-849018"></a>

## HAvaTextEditGradientProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 58 · prototype

```
HAvaTextEditGradientProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849019"></a>

## HAvaTextEditGradientProxy::HAvaTextEditGradientProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 60 · function

```
HAvaTextEditGradientProxy::HAvaTextEditGradientProxy(const UActorComponent * InComponent)
```

AST · строки 60–62

```
61 Инициализирует — : HAvaHitProxy(InComponent)
62 Пустое тело функции.
```

<a id="sym-849020"></a>

## HAvaTextGradientLineStartHandleProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 67 · prototype

```
HAvaTextGradientLineStartHandleProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849021"></a>

## HAvaTextGradientLineStartHandleProxy::HAvaTextGradientLineStartHandleProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 69 · function

```
HAvaTextGradientLineStartHandleProxy::HAvaTextGradientLineStartHandleProxy(const UActorComponent * InComponent)
```

AST · строки 69–71

```
70 Инициализирует — : HAvaHitProxy(InComponent)
71 Пустое тело функции.
```

<a id="sym-849022"></a>

## HAvaTextGradientLineEndHandleProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 76 · prototype

```
HAvaTextGradientLineEndHandleProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849023"></a>

## HAvaTextGradientLineEndHandleProxy::HAvaTextGradientLineEndHandleProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 78 · function

```
HAvaTextGradientLineEndHandleProxy::HAvaTextGradientLineEndHandleProxy(const UActorComponent * InComponent)
```

AST · строки 78–80

```
79 Инициализирует — : HAvaHitProxy(InComponent)
80 Пустое тело функции.
```

<a id="sym-849024"></a>

## HAvaTextGradientCenterHandleProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 85 · prototype

```
HAvaTextGradientCenterHandleProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849025"></a>

## HAvaTextGradientCenterHandleProxy::HAvaTextGradientCenterHandleProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 87 · function

```
HAvaTextGradientCenterHandleProxy::HAvaTextGradientCenterHandleProxy(const UActorComponent * InComponent)
```

AST · строки 87–89

```
88 Инициализирует — : HAvaHitProxy(InComponent)
89 Пустое тело функции.
```

<a id="sym-849026"></a>

## HAvaTextGradientSmoothnessHandleProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 94 · prototype

```
HAvaTextGradientSmoothnessHandleProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849027"></a>

## HAvaTextGradientSmoothnessHandleProxy::HAvaTextGradientSmoothnessHandleProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 96 · function

```
HAvaTextGradientSmoothnessHandleProxy::HAvaTextGradientSmoothnessHandleProxy(const UActorComponent * InComponent)
```

AST · строки 96–98

```
97 Инициализирует — : HAvaHitProxy(InComponent)
98 Пустое тело функции.
```

<a id="sym-849028"></a>

## HAvaTextCharacterKerningHandleProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 103 · prototype

```
HAvaTextCharacterKerningHandleProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-849029"></a>

## HAvaTextCharacterKerningHandleProxy::HAvaTextCharacterKerningHandleProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 105 · function

```
HAvaTextCharacterKerningHandleProxy::HAvaTextCharacterKerningHandleProxy(const UActorComponent * InComponent,uint16 InIndex)
```

AST · строки 105–108

```
106 Инициализирует — : HAvaHitProxy(InComponent) , Index(InIndex)
108 Пустое тело функции.
```

<a id="sym-849030"></a>

## FAvaTextVisualizer::ResetEditingFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 118 · prototype

```
void FAvaTextVisualizer::ResetEditingFlags()
```

[Разбор связанной реализации](symbols-0849.md#sym-848978)

<a id="sym-849031"></a>

## FAvaTextVisualizer::FAvaTextVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 120 · prototype

```
FAvaTextVisualizer::FAvaTextVisualizer()
```

[Разбор связанной реализации](symbols-0849.md#sym-848965)

<a id="sym-849032"></a>

## FAvaTextVisualizer::GetEditedComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 123 · prototype

```
UActorComponent * FAvaTextVisualizer::GetEditedComponent() const
```

[Разбор связанной реализации](symbols-0849.md#sym-848966)

Комментарий исходника

```
~ Begin FAvaVisualizerBase
```

<a id="sym-849033"></a>

## FAvaTextVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 124 · prototype

```
TMap<UObject *,TArray<FProperty * >> FAvaTextVisualizer::GatherEditableProperties(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848967)

<a id="sym-849034"></a>

## FAvaTextVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 125 · prototype

```
bool FAvaTextVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0849.md#sym-848968)

<a id="sym-849035"></a>

## FAvaTextVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 127 · prototype

```
bool FAvaTextVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848970)

<a id="sym-849036"></a>

## FAvaTextVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 128 · prototype

```
bool FAvaTextVisualizer::GetWidgetMode(const FEditorViewportClient * ViewportClient,UE::Widget::EWidgetMode & Mode) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848971)

<a id="sym-849037"></a>

## FAvaTextVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 129 · prototype

```
bool FAvaTextVisualizer::GetWidgetAxisList(const FEditorViewportClient * ViewportClient,UE::Widget::EWidgetMode WidgetMode,EAxisList::Type & AxisList) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848972)

<a id="sym-849038"></a>

## FAvaTextVisualizer::GetWidgetAxisListDragOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 131 · prototype

```
bool FAvaTextVisualizer::GetWidgetAxisListDragOverride(const FEditorViewportClient * ViewportClient,UE::Widget::EWidgetMode WidgetMode,EAxisList::Type & AxisList) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848973)

<a id="sym-849039"></a>

## FAvaTextVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 133 · prototype

```
bool FAvaTextVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-0849.md#sym-848976)

<a id="sym-849040"></a>

## FAvaTextVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 134 · prototype

```
bool FAvaTextVisualizer::IsEditing() const
```

[Разбор связанной реализации](symbols-0849.md#sym-848977)

<a id="sym-849041"></a>

## FAvaTextVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 135 · prototype

```
void FAvaTextVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-0849.md#sym-848979)

<a id="sym-849042"></a>

## FAvaTextVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 178 · prototype

```
void FAvaTextVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0849.md#sym-848988)

<a id="sym-849043"></a>

## FAvaTextVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 181 · prototype

```
void FAvaTextVisualizer::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0849.md#sym-848990)

<a id="sym-849044"></a>

## FAvaTextVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 184 · prototype

```
bool FAvaTextVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

[Разбор связанной реализации](symbols-0849.md#sym-848974)

<a id="sym-849045"></a>

## FAvaTextVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 187 · prototype

```
void FAvaTextVisualizer::StoreInitialValues()
```

[Разбор связанной реализации](symbols-0849.md#sym-848992)

<a id="sym-849046"></a>

## FAvaTextVisualizer::StoreTextMetrics

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 188 · prototype

```
void FAvaTextVisualizer::StoreTextMetrics(const UText3DComponent * InTextComp)
```

[Разбор связанной реализации](symbols-0849.md#sym-848987)

<a id="sym-849047"></a>

## FAvaTextVisualizer::TrackingStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 190 · prototype

```
void FAvaTextVisualizer::TrackingStopped(FEditorViewportClient * InViewportClient,bool bInDidMove)
```

[Разбор связанной реализации](symbols-0849.md#sym-848975)

<a id="sym-849048"></a>

## FAvaTextVisualizer::DrawMaxTextSizeVisualization

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 192 · prototype

```
void FAvaTextVisualizer::DrawMaxTextSizeVisualization(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848993)

<a id="sym-849049"></a>

## FAvaTextVisualizer::DrawGradientCenterHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 194 · prototype

```
bool FAvaTextVisualizer::DrawGradientCenterHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,FVector InGradientCenter)
```

[Разбор связанной реализации](symbols-0849.md#sym-848994)

<a id="sym-849050"></a>

## FAvaTextVisualizer::DrawGradientSmoothnessHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 197 · prototype

```
bool FAvaTextVisualizer::DrawGradientSmoothnessHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,FVector InHandleLocation)
```

[Разбор связанной реализации](symbols-0849.md#sym-848995)

<a id="sym-849051"></a>

## FAvaTextVisualizer::DrawGradientHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 200 · prototype

```
void FAvaTextVisualizer::DrawGradientHandles(const UText3DComponent * InText3DComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848996)

<a id="sym-849052"></a>

## FAvaTextVisualizer::GetBoundsMax

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 202 · prototype

```
FBox FAvaTextVisualizer::GetBoundsMax(const UText3DComponent * InTextComp) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848997)

<a id="sym-849053"></a>

## FAvaTextVisualizer::GetWidthHandleLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 204 · prototype

```
FVector FAvaTextVisualizer::GetWidthHandleLocation(const UText3DComponent * InTextComp) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848980)

<a id="sym-849054"></a>

## FAvaTextVisualizer::GetHeightHandleLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 206 · prototype

```
FVector FAvaTextVisualizer::GetHeightHandleLocation(const UText3DComponent * InTextComp) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848981)

<a id="sym-849055"></a>

## FAvaTextVisualizer::GetTextActorGradientControlsLocations

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 208 · prototype

```
void FAvaTextVisualizer::GetTextActorGradientControlsLocations(const UText3DComponent * InText3DComponent,FVector & OutGradientCenterLocation,FVector & OutGradientStartLocation,FVector & OutGradientEndLocation) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848982)

<a id="sym-849056"></a>

## FAvaTextVisualizer::GetGradientEndHandleLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 211 · prototype

```
FVector FAvaTextVisualizer::GetGradientEndHandleLocation(const UText3DComponent * InTextComponent) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848983)

<a id="sym-849057"></a>

## FAvaTextVisualizer::GetGradientCenterHandleLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 212 · prototype

```
FVector FAvaTextVisualizer::GetGradientCenterHandleLocation(const UText3DComponent * InTextComponent) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848984)

<a id="sym-849058"></a>

## FAvaTextVisualizer::GetGradientStartHandleLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 213 · prototype

```
FVector FAvaTextVisualizer::GetGradientStartHandleLocation(const UText3DComponent * InTextComponent) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848985)

<a id="sym-849059"></a>

## FAvaTextVisualizer::GetGradientSmoothnessHandleLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 214 · prototype

```
FVector FAvaTextVisualizer::GetGradientSmoothnessHandleLocation(const UText3DComponent * InText3DComponent) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848969)

<a id="sym-849060"></a>

## FAvaTextVisualizer::GetKerningHandleLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 215 · prototype

```
FVector FAvaTextVisualizer::GetKerningHandleLocation(const UText3DComponent * InTextComponent,int32 InIndex) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848986)

<a id="sym-849061"></a>

## FAvaTextVisualizer::DrawMaxTextWidthButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 217 · prototype

```
void FAvaTextVisualizer::DrawMaxTextWidthButton(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848998)

<a id="sym-849062"></a>

## FAvaTextVisualizer::DrawMaxTextHeightButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 220 · prototype

```
void FAvaTextVisualizer::DrawMaxTextHeightButton(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0849.md#sym-848999)

<a id="sym-849063"></a>

## FAvaTextVisualizer::DrawScaleProportionallyButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 223 · prototype

```
void FAvaTextVisualizer::DrawScaleProportionallyButton(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0849.md#sym-849000)

<a id="sym-849064"></a>

## FAvaTextVisualizer::DrawEditGradientButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 226 · prototype

```
void FAvaTextVisualizer::DrawEditGradientButton(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849001)

<a id="sym-849065"></a>

## FAvaTextVisualizer::DrawMaxTextWidthHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 229 · prototype

```
void FAvaTextVisualizer::DrawMaxTextWidthHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849002)

<a id="sym-849066"></a>

## FAvaTextVisualizer::DrawMaxTextHeightHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 232 · prototype

```
void FAvaTextVisualizer::DrawMaxTextHeightHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849003)

<a id="sym-849067"></a>

## FAvaTextVisualizer::DrawGradientLineStartHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 235 · prototype

```
void FAvaTextVisualizer::DrawGradientLineStartHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,const FVector & InLocation,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849004)

<a id="sym-849068"></a>

## FAvaTextVisualizer::DrawGradientLineEndHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 238 · prototype

```
void FAvaTextVisualizer::DrawGradientLineEndHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,const FVector & InLocation,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849005)

<a id="sym-849069"></a>

## FAvaTextVisualizer::DrawCharacterKerningButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 241 · prototype

```
void FAvaTextVisualizer::DrawCharacterKerningButton(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0850.md#sym-849006)

<a id="sym-849070"></a>

## FAvaTextVisualizer::DrawCharacterKerningHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/Private/Visualizer/AvaTextVisualizer.h, строка 244 · prototype

```
void FAvaTextVisualizer::DrawCharacterKerningHandle(const UText3DComponent * InTextComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,const FVector & InLocation,uint16 InCharacterIndex,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849007)

<a id="sym-849071"></a>

## UE::AvaTransition::FDefaultTags::FDefaultTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionDefaultLayerTags.cpp, строка 8 · function

```
UE::AvaTransition::FDefaultTags::FDefaultTags()
```

AST · строки 8–12

```
10 Объявляет — TSoftObjectPtr<UAvaTagCollection> TagCollection(FSoftObjectPath(TEXT("/Avalanche/Tags/DefaultTransitionLayerTags.DefaultTransitionLayerTags")));
11 Записывает в DefaultLayer значение FAvaTagSoftHandle(TagCollection, FAvaTagId(FGuid(0x89084F7E, 0x4D80443E, 0xAC48609D, 0x7A348C8A)))
```

<a id="sym-849072"></a>

## UE::AvaTransition::FDefaultTags::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionDefaultLayerTags.cpp, строка 14 · function

```
const FDefaultTags & UE::AvaTransition::FDefaultTags::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static const FDefaultTags DefaultTags;
17 Возвращает DefaultTags
```

<a id="sym-849073"></a>

## FAvaTransitionLayerComparator::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLayer.cpp, строка 6 · function

```
bool FAvaTransitionLayerComparator::Compare(const FAvaTagHandle & InLayer) const
```

AST · строки 6–28

```
8 Выбор ветви — switch (LayerCompareType)
10   Ветка EAvaTransitionLayerCompareType::None
11     Возвращает false
14   Ветка EAvaTransitionLayerCompareType::Same
15   Ветка EAvaTransitionLayerCompareType::MatchingTag
16     Возвращает LayerContext.ContainsTag(InLayer)
18   Ветка EAvaTransitionLayerCompareType::Different
19     Возвращает !LayerContext.ContainsTag(InLayer)
22   Ветка EAvaTransitionLayerCompareType::Any
23     Возвращает true
26 Вызывает checkNoEntry()
27 Возвращает false
```

<a id="sym-849074"></a>

## FAvaTransitionLayerComparator::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLayer.cpp, строка 30 · function

```
bool FAvaTransitionLayerComparator::Compare(const FAvaTransitionBehaviorInstance & InInstance) const
```

AST · строки 30–41

```
35 Если (ExcludedContext == &InInstance.GetTransitionContext())
37   Возвращает false
40 Возвращает Compare(InInstance.GetTransitionLayer())
```

<a id="sym-849075"></a>

## FAvaTransitionLayerUtils::QueryBehaviorInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLayerUtils.cpp, строка 13 · function

```
TArray<const FAvaTransitionBehaviorInstance * > FAvaTransitionLayerUtils::QueryBehaviorInstances(UAvaTransitionSubsystem & InTransitionSubsystem,const FAvaTransitionLayerComparator & InComparator)
```

AST · строки 13–26

```
15 Объявляет — TArray<const FAvaTransitionBehaviorInstance*> BehaviorInstances;
18 Вызывает InTransitionSubsystem.ForEachTransitionExecutor( [&BehaviorInstances, &InComparator](IAvaTransitionExecutor& InExecutor)->EAvaTransitionIterationResult { BehaviorInstances.Append(InExecutor.GetBehaviorInstances(InComparator)); return EAvaTransitionIterationResult::Continue; })
25 Возвращает BehaviorInstances
```

<a id="sym-849076"></a>

## FAvaTransitionLayerUtils::QueryBehaviorInstances::__anon4b8ce30e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLayerUtils.cpp, строка 20 · function

```
EAvaTransitionIterationResult FAvaTransitionLayerUtils::QueryBehaviorInstances::__anon4b8ce30e0102(IAvaTransitionExecutor& InExecutor)
```

Лямбда AST · строки 20–23

```
19 Захват лямбды — [&BehaviorInstances, &InComparator]
21 Вызывает BehaviorInstances.Append(InExecutor.GetBehaviorInstances(InComparator))
22 Возвращает EAvaTransitionIterationResult::Continue
```

<a id="sym-849077"></a>

## FAvaTransitionLayerUtils::BuildComparator

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLayerUtils.cpp, строка 28 · function

```
FAvaTransitionLayerComparator FAvaTransitionLayerUtils::BuildComparator(const FAvaTransitionContext & InTransitionContext,EAvaTransitionLayerCompareType InCompareType,const FAvaTagHandle & InSpecificLayer)
```

AST · строки 28–31

```
30 Возвращает BuildComparator(InTransitionContext, InCompareType, FAvaTagHandleContainer(InSpecificLayer))
```

<a id="sym-849078"></a>

## FAvaTransitionLayerUtils::BuildComparator

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLayerUtils.cpp, строка 33 · function

```
FAvaTransitionLayerComparator FAvaTransitionLayerUtils::BuildComparator(const FAvaTransitionContext & InTransitionContext,EAvaTransitionLayerCompareType InCompareType,const FAvaTagHandleContainer & InSpecificLayers)
```

AST · строки 33–49

```
35 Объявляет — FAvaTransitionLayerComparator LayerComparator;
36 Записывает в LayerComparator.LayerCompareType значение InCompareType
37 Записывает в LayerComparator.ExcludedContext значение &InTransitionContext
39 Если (InCompareType == EAvaTransitionLayerCompareType::MatchingTag)
41   Записывает в LayerComparator.LayerContext значение InSpecificLayers
43 Иначе
45   Записывает в LayerComparator.LayerContext значение FAvaTagHandleContainer(InTransitionContext.GetTransitionLayer())
48 Возвращает LayerComparator
```

<a id="sym-849079"></a>

## FAvaTransitionLayerUtils::GetLayerQueryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLayerUtils.cpp, строка 52 · function

```
FText FAvaTransitionLayerUtils::GetLayerQueryText(FLayerQueryTextParams && InParams,const FGuid & InId,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting)
```

AST · строки 52–79

```
54 Объявляет — FText LayerType = InBindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(InId, InParams.LayerTypePropertyName), InFormatting);
57 Если (!LayerType.IsEmpty() || InParams.LayerType == EAvaTransitionLayerCompareType::MatchingTag)
59   Объявляет — FText SpecificLayer = InBindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(InId, InParams.SpecificLayerPropertyName), InFormatting);
61   Если (SpecificLayer.IsEmpty())
63     Записывает в SpecificLayer значение FText::FromName(InParams.SpecificLayerName)
66   Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("SpecificLayerQueryTextRich", "<s>layer</> '<b>{0}</>'"), SpecificLayer) : FText::Format(LOCTEXT("SpecificLayerQueryText", "layer '{0}'"), SpecificLayer)
71 Если (LayerType.IsEmpty())
73   Записывает в LayerType значение UEnum::GetDisplayValueAsText(InParams.LayerType).ToLower()
76 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("LayerQueryTextRich", "<b>{0}</> <s>layer</>"), LayerType) : FText::Format(LOCTEXT("LayerQueryText", "{0} layer"), LayerType)
```

<a id="sym-849080"></a>

## UE::AvaTransition::Private::GetTransitionTypeFromFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 20 · function

```
EAvaTransitionType UE::AvaTransition::Private::GetTransitionTypeFromFilter(EAvaTransitionTypeFilter InFilterType)
```

AST · строки 20–28

```
22 Выбор ветви — switch (InFilterType)
24   Ветка EAvaTransitionTypeFilter::In
24     Возвращает EAvaTransitionType::In
25   Ветка EAvaTransitionTypeFilter::Out
25     Возвращает EAvaTransitionType::Out
27 Возвращает EAvaTransitionType::None
```

<a id="sym-849081"></a>

## UE::AvaTransition::Private::GetLevelFromContextObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 30 · function

```
ULevel * UE::AvaTransition::Private::GetLevelFromContextObject(UObject * InContextObject)
```

AST · строки 30–49

```
32 Если (!InContextObject)
34   Возвращает nullptr
37 Если (ULevel* ContextLevel = Cast<ULevel>(InContextObject))
39   Возвращает ContextLevel
42 Если (ULevel* ContextLevel = InContextObject->GetTypedOuter<ULevel>())
44   Возвращает ContextLevel
47 Объявляет — UWorld* const World = GEngine ? GEngine->GetWorldFromContextObject(InContextObject, EGetWorldErrorMode::LogAndReturnNull) : nullptr;
48 Возвращает World ? World->PersistentLevel : nullptr
```

<a id="sym-849082"></a>

## UE::AvaTransition::Private::GetSubsystemFromLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 51 · function

```
UAvaTransitionSubsystem * UE::AvaTransition::Private::GetSubsystemFromLevel(ULevel * InLevelChecked)
```

AST · строки 51–62

```
53 Вызывает check(InLevelChecked)
56 Если (ensure(InLevelChecked->OwningWorld))
58   Возвращает InLevelChecked->OwningWorld->GetSubsystem<UAvaTransitionSubsystem>()
61 Возвращает nullptr
```

<a id="sym-849083"></a>

## UE::AvaTransition::Private::GetTransitionContextsFromLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 68 · function

```
TArray<const FAvaTransitionContext *,TInlineAllocator<1>> UE::AvaTransition::Private::GetTransitionContextsFromLevel(ULevel * InLevelChecked)
```

AST · строки 68–100

```
70 Вызывает check(InLevelChecked)
72 Объявляет — UAvaTransitionSubsystem* const TransitionSubsystem = GetSubsystemFromLevel(InLevelChecked);
73 Если (!TransitionSubsystem)
75   Возвращает {}
78 Объявляет — TArray<const FAvaTransitionContext*, TInlineAllocator<1>> TransitionContexts;
81 Вызывает TransitionSubsystem->ForEachTransitionExecutor( [InLevelChecked, &TransitionContexts](IAvaTransitionExecutor& InExecutor)->EAvaTransitionIterationResult { InExecutor.ForEachBehaviorInstance( [InLevelChecked, &TransitionContexts](const FAvaTransitionBehaviorInstance& InBehaviorInstance) { const FAvaTransitionContext& TransitionContext = InBehaviorInstance.GetTransitionContext(); const FAvaTransitionScene* TransitionScene = TransitionContext.GetTransitionScene(); if (TransitionScene && TransitionScene->GetLevel() == InLevelChecked) { TransitionContexts.Add(&TransitionContext); } }); return EAvaTransitionIterationResult::Continue; })
99 Возвращает TransitionContexts
```

<a id="sym-849084"></a>

## UE::AvaTransition::Private::GetTransitionContextsFromLevel::__anon349b4f750102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 83 · function

```
EAvaTransitionIterationResult UE::AvaTransition::Private::GetTransitionContextsFromLevel::__anon349b4f750102(IAvaTransitionExecutor& InExecutor)
```

Лямбда AST · строки 83–97

```
82 Захват лямбды — [InLevelChecked, &TransitionContexts]
84 Вызывает InExecutor.ForEachBehaviorInstance( [InLevelChecked, &TransitionContexts](const FAvaTransitionBehaviorInstance& InBehaviorInstance) { const FAvaTransitionContext& TransitionContext = InBehaviorInstance.GetTransitionContext(); const FAvaTransitionScene* TransitionScene = TransitionContext.GetTransitionScene(); if (TransitionScene && TransitionScene->GetLevel() == InLevelChecked) { TransitionContexts.Add(&TransitionContext); } })
96 Возвращает EAvaTransitionIterationResult::Continue
```

<a id="sym-849085"></a>

## UE::AvaTransition::Private::GetTransitionContextsFromLevel::__anon349b4f750102::__anon349b4f750202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 86 · function

```
UE::AvaTransition::Private::GetTransitionContextsFromLevel::__anon349b4f750102::__anon349b4f750202(const FAvaTransitionBehaviorInstance& InBehaviorInstance)
```

Лямбда AST · строки 86–94

```
85 Захват лямбды — [InLevelChecked, &TransitionContexts]
87 Объявляет — const FAvaTransitionContext& TransitionContext = InBehaviorInstance.GetTransitionContext();
88 Объявляет — const FAvaTransitionScene* TransitionScene = TransitionContext.GetTransitionScene();
90 Если (TransitionScene && TransitionScene->GetLevel() == InLevelChecked)
92   Вызывает TransitionContexts.Add(&TransitionContext)
```

<a id="sym-849086"></a>

## UAvaTransitionLibrary::GetTransitionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 103 · function

```
const FAvaTransitionContext * UAvaTransitionLibrary::GetTransitionContext(UObject * InContextObject)
```

AST · строки 103–129

```
105 Объявляет — using namespace UE::AvaTransition;
107 Если (const IAvaTransitionNodeInterface* NodeInterface = Cast<IAvaTransitionNodeInterface>(InContextObject))
109   Возвращает NodeInterface->GetBehaviorInstanceCache().GetTransitionContext()
112 Если (ULevel* const Level = Private::GetLevelFromContextObject(InContextObject))
114   Объявляет — const TArray<const FAvaTransitionContext*, TInlineAllocator<1>> TransitionContexts = Private::GetTransitionContextsFromLevel(Level);
115   Если (TransitionContexts.IsEmpty())
117     Возвращает nullptr
120   Ветка препроцессора — #if UE_BUILD_DEBUG
123     Вызывает ensure(TransitionContexts.Num() == 1)
125   Возвращает TransitionContexts[0]
128 Возвращает nullptr
```

<a id="sym-849087"></a>

## UAvaTransitionLibrary::IsTransitionActiveInLayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 131 · function

```
bool UAvaTransitionLibrary::IsTransitionActiveInLayers(UObject * InWorldContextObject,EAvaTransitionLayerCompareType InLayerComparisonType,const FAvaTagHandleContainer & InSpecificLayers,EAvaTransitionTypeFilter InTransitionTypeFilter)
```

AST · строки 131–193

```
136 Объявляет — using namespace UE::AvaTransition;
138 Объявляет — const FAvaTransitionContext* TransitionContext = GetTransitionContext(InWorldContextObject);
139 Если (!TransitionContext)
141   Возвращает false
144 Объявляет — const FAvaTransitionScene* TransitionScene = TransitionContext->GetTransitionScene();
145 Если (!TransitionScene)
147   Возвращает false
150 Объявляет — ULevel* TransitionLevel = TransitionScene->GetLevel();
151 Если (!TransitionLevel || !TransitionLevel->OwningWorld)
153   Возвращает false
156 Объявляет — UAvaTransitionSubsystem* TransitionSubsystem = TransitionLevel->OwningWorld->GetSubsystem<UAvaTransitionSubsystem>();
157 Если (!TransitionSubsystem)
159   Возвращает false
162 Объявляет — const FAvaTransitionLayerComparator Comparator = FAvaTransitionLayerUtils::BuildComparator(*TransitionContext , InLayerComparisonType , InSpecificLayers);
166 Объявляет — const TArray<const FAvaTransitionBehaviorInstance*> BehaviorInstances = FAvaTransitionLayerUtils::QueryBehaviorInstances(*TransitionSubsystem, Comparator);
167 Если (BehaviorInstances.IsEmpty())
169   Возвращает false
172 Объявляет — const EAvaTransitionType TransitionType = Private::GetTransitionTypeFromFilter(InTransitionTypeFilter);
174 Объявляет — bool bHasMatchingInstance = BehaviorInstances.ContainsByPredicate( [TransitionScene, TransitionType](const FAvaTransitionBehaviorInstance* InInstance) { // if transition type is set, ensure that the behavior instance matches the given transition type if (TransitionType != EAvaTransitionType::None && TransitionType != InInstance->GetTransitionType()) { return false; } const FAvaTransitionScene* OtherTransitionScene = InInstance->GetTransitionContext().GetTransitionScene(); const EAvaTransitionComparisonResult ComparisonResult = OtherTransitionScene ? TransitionScene->Compare(*OtherTransitionScene) : EAvaTransitionComparisonResult::None; return ComparisonResult != EAvaTransitionComparisonResult::None; });
192 Возвращает bHasMatchingInstance
```

<a id="sym-849088"></a>

## UAvaTransitionLibrary::IsTransitionActiveInLayers::__anon349b4f750302

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 176 · function

```
UAvaTransitionLibrary::IsTransitionActiveInLayers::__anon349b4f750302(const FAvaTransitionBehaviorInstance* InInstance)
```

Лямбда AST · строки 176–190

```
175 Захват лямбды — [TransitionScene, TransitionType]
178 Если (TransitionType != EAvaTransitionType::None && TransitionType != InInstance->GetTransitionType())
180   Возвращает false
183 Объявляет — const FAvaTransitionScene* OtherTransitionScene = InInstance->GetTransitionContext().GetTransitionScene();
185 Объявляет — const EAvaTransitionComparisonResult ComparisonResult = OtherTransitionScene ? TransitionScene->Compare(*OtherTransitionScene) : EAvaTransitionComparisonResult::None;
189 Возвращает ComparisonResult != EAvaTransitionComparisonResult::None
```

<a id="sym-849089"></a>

## UAvaTransitionLibrary::IsTransitionActiveInLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 195 · function

```
bool UAvaTransitionLibrary::IsTransitionActiveInLayer(UObject * InWorldContextObject,EAvaTransitionComparisonResult InSceneComparisonType,EAvaTransitionLayerCompareType InLayerComparisonType,const FAvaTagHandleContainer & InSpecificLayers)
```

Возвращает результат IsTransitionActiveInLayers с аргументами InWorldContextObject , InLayerComparisonType , InSpecificLayers , EAvaTransitionTypeFilter::Any. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–204

```
200 Возвращает IsTransitionActiveInLayers(InWorldContextObject , InLayerComparisonType , InSpecificLayers , EAvaTransitionTypeFilter::Any)
```

<a id="sym-849090"></a>

## UAvaTransitionLibrary::GetTransitionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 206 · function

```
EAvaTransitionType UAvaTransitionLibrary::GetTransitionType(UObject * InContextObject)
```

AST · строки 206–215

```
208 Объявляет — const FAvaTransitionContext* TransitionContext = GetTransitionContext(InContextObject);
209 Если (!TransitionContext)
211   Возвращает EAvaTransitionType::None
214 Возвращает TransitionContext->GetTransitionType()
```

<a id="sym-849091"></a>

## UAvaTransitionLibrary::AreScenesTransitioning

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 217 · function

```
bool UAvaTransitionLibrary::AreScenesTransitioning(UObject * InContextObject,const FAvaTagHandleContainer & InLayers,const TArray<TSoftObjectPtr<UWorld>> & InScenesToIgnore)
```

AST · строки 217–311

```
221 Объявляет — const FAvaTransitionContext* TransitionContext = GetTransitionContext(InContextObject);
222 Если (!TransitionContext)
224   Возвращает false
227 Объявляет — const FAvaTransitionScene* TransitionScene = TransitionContext->GetTransitionScene();
228 Если (!TransitionScene)
230   Возвращает false
233 Объявляет — ULevel* TransitionLevel = TransitionScene->GetLevel();
234 Если (!TransitionLevel || !TransitionLevel->OwningWorld)
236   Возвращает false
239 Объявляет — UAvaTransitionSubsystem* TransitionSubsystem = TransitionLevel->OwningWorld->GetSubsystem<UAvaTransitionSubsystem>();
240 Если (!TransitionSubsystem)
242   Возвращает false
245 Объявляет — const FAvaTransitionLayerComparator Comparator = FAvaTransitionLayerUtils::BuildComparator(*TransitionContext , EAvaTransitionLayerCompareType::Different , FAvaTagHandleContainer());
249 Объявляет — TArray<const FAvaTransitionBehaviorInstance*> BehaviorInstances = FAvaTransitionLayerUtils::QueryBehaviorInstances(*TransitionSubsystem, Comparator);
250 Если (BehaviorInstances.IsEmpty())
252   Возвращает false
255 Объявляет — TSet<FString> ScenesToIgnore;
256 Вызывает ScenesToIgnore.Reserve(InScenesToIgnore.Num())
257 Перебор — for (const TSoftObjectPtr<UWorld>& SceneToIgnore : InScenesToIgnore)
259   Вызывает ScenesToIgnore.Add(SceneToIgnore.GetLongPackageName())
262 Перебор — for (const FAvaTransitionBehaviorInstance* BehaviorInstance : BehaviorInstances)
264   Если (!InLayers.ContainsTag(BehaviorInstance->GetTransitionLayer()))
266     Переходит к следующей итерации — continue;
269   Объявляет — const FAvaTransitionScene* const OtherTransitionScene = BehaviorInstance->GetTransitionContext().GetTransitionScene();
272   Если (!OtherTransitionScene || OtherTransitionScene->HasAnyFlags(EAvaTransitionSceneFlags::NeedsDiscard))
274     Переходит к следующей итерации — continue;
277   Объявляет — const ULevel* const OtherLevel = OtherTransitionScene->GetLevel();
278   Если (!OtherLevel)
280     Переходит к следующей итерации — continue;
283   Объявляет — const UPackage* const OtherPackage = OtherLevel->GetPackage();
284   Если (!OtherPackage)
286     Переходит к следующей итерации — continue;
290   Объявляет — FString PackageName = OtherPackage->GetName();
291   Если (PackageName.StartsWith(TEXT("/Temp")))
293     Вызывает PackageName.RightChopInline(-1 + sizeof(TEXT("/Temp")) / sizeof(TCHAR))
297   Объявляет — const int32 LevelInstancePosition = PackageName.Find(TEXT("_LevelInstance_"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
298   Если (LevelInstancePosition != INDEX_NONE)
300     Вызывает PackageName.LeftChopInline(PackageName.Len() - LevelInstancePosition)
304   Если (!ScenesToIgnore.Contains(PackageName))
306     Возвращает true
310 Возвращает false
```

<a id="sym-849092"></a>

## UAvaTransitionLibrary::GetTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 313 · function

```
TScriptInterface<IAvaTransitionBehavior> UAvaTransitionLibrary::GetTransitionBehavior(UObject * InContextObject)
```

AST · строки 313–336

```
315 Объявляет — using namespace UE::AvaTransition;
317 Если (const IAvaTransitionNodeInterface* NodeInterface = Cast<IAvaTransitionNodeInterface>(InContextObject))
319   Если (IAvaTransitionBehavior* TransitionBehavior = NodeInterface->GetBehaviorInstanceCache().GetTransitionBehavior())
321     Возвращает &TransitionBehavior->AsUObject()
325 Если (ULevel* Level = Private::GetLevelFromContextObject(InContextObject))
327   Если (UAvaTransitionSubsystem* const TransitionSubsystem = Private::GetSubsystemFromLevel(Level))
329     Если (IAvaTransitionBehavior* TransitionBehavior = TransitionSubsystem->GetTransitionBehavior(Level))
331       Возвращает &TransitionBehavior->AsUObject()
335 Возвращает nullptr
```

<a id="sym-849093"></a>

## UAvaTransitionLibrary::GetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionLibrary.cpp, строка 338 · function

```
const UAvaTransitionTree * UAvaTransitionLibrary::GetTransitionTree(UObject * InContextObject)
```

AST · строки 338–345

```
340 Если (const IAvaTransitionBehavior* TransitionBehavior = UAvaTransitionLibrary::GetTransitionBehavior(InContextObject).GetInterface())
342   Возвращает TransitionBehavior->GetTransitionTree()
344 Возвращает nullptr
```

<a id="sym-849094"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaTransition)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-849095"></a>

## FAvaTransitionModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionModule.cpp, строка 10 · function

```
void FAvaTransitionModule::StartupModule()
```

AST · строки 10–13

```
12 Записывает в OnPostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FAvaTransitionModule::PostEngineInit)
```

<a id="sym-849096"></a>

## FAvaTransitionModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionModule.cpp, строка 15 · function

```
void FAvaTransitionModule::ShutdownModule()
```

AST · строки 15–21

```
17 Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(OnPostEngineInitHandle)
18 Вызывает OnPostEngineInitHandle.Reset()
20 Вызывает TransitionSceneViewExtension.Reset()
```

<a id="sym-849097"></a>

## FAvaTransitionModule::GetOnValidateTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionModule.cpp, строка 23 · function

```
IAvaTransitionModule::FOnValidateTransitionTree & FAvaTransitionModule::GetOnValidateTransitionTree()
```

Границы Ctags · строки 23–26

```
25 Возвращает OnValidateStateTree
```

<a id="sym-849098"></a>

## FAvaTransitionModule::PostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionModule.cpp, строка 28 · function

```
void FAvaTransitionModule::PostEngineInit()
```

AST · строки 28–31

```
30 Записывает в TransitionSceneViewExtension значение FSceneViewExtensions::NewExtension<FAvaTransitionSceneViewExtension>()
```

<a id="sym-849099"></a>

## FAvaTransitionModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionModule.h, строка 13 · prototype

```
void FAvaTransitionModule::StartupModule()
```

[Разбор связанной реализации](symbols-0850.md#sym-849095)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-849100"></a>

## FAvaTransitionModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionModule.h, строка 14 · prototype

```
void FAvaTransitionModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0850.md#sym-849096)

<a id="sym-849101"></a>

## FAvaTransitionModule::GetOnValidateTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionModule.h, строка 18 · prototype

```
FOnValidateTransitionTree & FAvaTransitionModule::GetOnValidateTransitionTree()
```

[Разбор связанной реализации](symbols-0850.md#sym-849097)

Комментарий исходника

```
~ Begin IAvaTransitionModule
```

<a id="sym-849102"></a>

## FAvaTransitionModule::PostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionModule.h, строка 21 · prototype

```
void FAvaTransitionModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0850.md#sym-849098)

<a id="sym-849103"></a>

## FAvaTransitionNode::LinkNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionNode.cpp, строка 8 · function

```
bool FAvaTransitionNode::LinkNode(FStateTreeLinker & InLinker)
```

AST · строки 8–13

```
10 Вызывает InLinker.LinkExternalData(TransitionContextHandle)
11 Вызывает InLinker.LinkExternalData(TransitionSubsystemHandle)
12 Возвращает true
```

<a id="sym-849104"></a>

## FAvaTransitionScene::FAvaTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionScene.cpp, строка 5 · function

```
FAvaTransitionScene::FAvaTransitionScene(FStateTreeDataView InDataView)
```

AST · строки 5–8

```
6 Инициализирует — : DataView(InDataView)
7 Пустое тело функции.
```

<a id="sym-849105"></a>

## FAvaTransitionScene::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionScene.cpp, строка 10 · function

```
EAvaTransitionComparisonResult FAvaTransitionScene::Compare(const FAvaTransitionScene & InOther) const
```

AST · строки 10–13

```
12 Возвращает EAvaTransitionComparisonResult::None
```

<a id="sym-849106"></a>

## FAvaTransitionScene::GetLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionScene.cpp, строка 15 · function

```
ULevel * FAvaTransitionScene::GetLevel() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 15–18

```
17 Возвращает nullptr
```

<a id="sym-849107"></a>

## FAvaTransitionScene::SetFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionScene.cpp, строка 20 · function

```
void FAvaTransitionScene::SetFlags(EAvaTransitionSceneFlags InFlags)
```

AST · строки 20–27

```
22 Если (!HasAllFlags(InFlags))
24   Обновляет Flags операцией |= с InFlags
25   Вызывает OnFlagsChanged()
```

<a id="sym-849108"></a>

## FAvaTransitionScene::HasAnyFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionScene.cpp, строка 29 · function

```
bool FAvaTransitionScene::HasAnyFlags(EAvaTransitionSceneFlags InFlags) const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает EnumHasAnyFlags(Flags, InFlags)
```

<a id="sym-849109"></a>

## FAvaTransitionScene::HasAllFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionScene.cpp, строка 34 · function

```
bool FAvaTransitionScene::HasAllFlags(EAvaTransitionSceneFlags InFlags) const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает EnumHasAllFlags(Flags, InFlags)
```

<a id="sym-849110"></a>

## FAvaTransitionScene::GetDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionScene.cpp, строка 39 · function

```
const FStateTreeDataView & FAvaTransitionScene::GetDataView() const
```

Границы Ctags · строки 39–42

```
41 Возвращает DataView
```

<a id="sym-849111"></a>

## UAvaTransitionSubsystem::RegisterTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionSubsystem.cpp, строка 11 · function

```
void UAvaTransitionSubsystem::RegisterTransitionBehavior(const ULevel * InLevel,IAvaTransitionBehavior * InBehavior)
```

AST · строки 11–14

```
13 Вызывает TransitionBehaviors.Add(InLevel, TWeakInterfacePtr<IAvaTransitionBehavior>(InBehavior))
```

<a id="sym-849112"></a>

## UAvaTransitionSubsystem::GetOrCreateTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionSubsystem.cpp, строка 16 · function

```
IAvaTransitionBehavior * UAvaTransitionSubsystem::GetOrCreateTransitionBehavior(ULevel * InLevel)
```

AST · строки 16–50

```
18 Объявляет — UWorld* const World = GetWorld();
19 Если (!World)
21   Возвращает nullptr
25 Если (!InLevel)
27   Записывает в InLevel значение World->PersistentLevel
31 Если (!InLevel || !ensureAlways(InLevel->OwningWorld == World))
33   Возвращает nullptr
37 Если (IAvaTransitionBehavior* ExistingBehavior = GetTransitionBehavior(InLevel))
39   Возвращает ExistingBehavior
43 Объявляет — FActorSpawnParameters SpawnParameters;
44 Записывает в SpawnParameters.OverrideLevel значение InLevel
45 Ветка препроцессора — #if WITH_EDITOR
46   Записывает в SpawnParameters.bHideFromSceneOutliner значение true
49 Возвращает InLevel->OwningWorld->SpawnActor<AAvaTransitionBehaviorActor>(SpawnParameters)
```

<a id="sym-849113"></a>

## UAvaTransitionSubsystem::GetTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionSubsystem.cpp, строка 52 · function

```
IAvaTransitionBehavior * UAvaTransitionSubsystem::GetTransitionBehavior(const ULevel * InLevel) const
```

AST · строки 52–87

```
54 Объявляет — UWorld* const World = GetWorld();
55 Если (!World)
57   Возвращает nullptr
61 Если (!InLevel)
63   Записывает в InLevel значение World->PersistentLevel
67 Если (!InLevel || !ensureAlways(InLevel->OwningWorld == World))
69   Возвращает nullptr
73 Если (const TWeakInterfacePtr<IAvaTransitionBehavior>* FoundInterface = TransitionBehaviors.Find(InLevel))
75   Возвращает FoundInterface->Get()
79 Если (IAvaTransitionBehavior* TransitionBehavior = FindTransitionBehavior(InLevel))
82   Вызывает const_cast<UAvaTransitionSubsystem*>(this)->RegisterTransitionBehavior(InLevel, TransitionBehavior)
83   Возвращает TransitionBehavior
86 Возвращает nullptr
```

<a id="sym-849114"></a>

## UAvaTransitionSubsystem::FindTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionSubsystem.cpp, строка 89 · function

```
IAvaTransitionBehavior * UAvaTransitionSubsystem::FindTransitionBehavior(const ULevel * InLevel)
```

AST · строки 89–98

```
92 Объявляет — AAvaTransitionBehaviorActor* TransitionBehaviorActor;
93 Если (InLevel->Actors.FindItemByClass(&TransitionBehaviorActor))
95   Возвращает TransitionBehaviorActor
97 Возвращает nullptr
```

<a id="sym-849115"></a>

## UAvaTransitionSubsystem::RegisterTransitionExecutor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionSubsystem.cpp, строка 100 · function

```
void UAvaTransitionSubsystem::RegisterTransitionExecutor(const TSharedRef<IAvaTransitionExecutor> & InExecutor)
```

Передаёт управление TransitionExecutors.Add с аргументами InExecutor. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает TransitionExecutors.Add(InExecutor)
```

<a id="sym-849116"></a>

## UAvaTransitionSubsystem::ForEachTransitionExecutor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionSubsystem.cpp, строка 105 · function

```
void UAvaTransitionSubsystem::ForEachTransitionExecutor(TFunctionRef<EAvaTransitionIterationResult (IAvaTransitionExecutor &)> InFunc)
```

AST · строки 105–124

```
107 Цикл — for (TArray<TWeakPtr<IAvaTransitionExecutor>>::TIterator Iter(TransitionExecutors); Iter; ++Iter)
109   Объявляет — TSharedPtr<IAvaTransitionExecutor> Executor = Iter->Pin();
110   Если (Executor.IsValid())
112     Объявляет — EAvaTransitionIterationResult Result = InFunc(*Executor);
113     Если (Result == EAvaTransitionIterationResult::Break)
115       Выходит из ближайшего цикла или switch — break;
117     Вызывает check(Result == EAvaTransitionIterationResult::Continue)
119   Иначе
121     Вызывает Iter.RemoveCurrent()
```

<a id="sym-849117"></a>

## UAvaTransitionSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionSubsystem.cpp, строка 126 · function

```
bool UAvaTransitionSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

AST · строки 126–132

```
128 Возвращает InWorldType == EWorldType::Game || InWorldType == EWorldType::Editor || InWorldType == EWorldType::PIE || InWorldType == EWorldType::GamePreview
```

<a id="sym-849118"></a>

## UAvaTransitionSubsystem::PostInitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionSubsystem.cpp, строка 134 · function

```
void UAvaTransitionSubsystem::PostInitialize()
```

AST · строки 134–155

```
136 Вызывает Super::PostInitialize()
138 Объявляет — UWorld* const World = GetWorld();
139 Если (!World)
141   Завершает вызов без значения
145 Цикл — for (FConstLevelIterator LevelIterator = World->GetLevelIterator(); LevelIterator; ++LevelIterator)
147   Объявляет — ULevel* const Level = *LevelIterator;
149   Объявляет — AAvaTransitionBehaviorActor* TransitionStateActor = nullptr;
150   Если (Level && Level->Actors.FindItemByClass(&TransitionStateActor))
152     Вызывает RegisterTransitionBehavior(Level, TransitionStateActor)
```

<a id="sym-849119"></a>

## UAvaTransitionTree::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTree.cpp, строка 6 · function

```
FAvaTagHandle UAvaTransitionTree::GetTransitionLayer() const
```

AST с фрагментами · строки 6–11

```
8 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return TransitionLayer_DEPRECATED;
10 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-849120"></a>

## UAvaTransitionTree::SetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTree.cpp, строка 13 · function

```
void UAvaTransitionTree::SetTransitionLayer(FAvaTagHandle InTransitionLayer)
```

AST с фрагментами · строки 13–18

```
15 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TransitionLayer_DEPRECATED = InTransitionLayer;
17 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-849121"></a>

## UAvaTransitionTree::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTree.cpp, строка 20 · function

```
bool UAvaTransitionTree::IsEnabled() const
```

AST с фрагментами · строки 20–25

```
22 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bEnabled_DEPRECATED;
24 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-849122"></a>

## UAvaTransitionTree::SetEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTree.cpp, строка 27 · function

```
void UAvaTransitionTree::SetEnabled(bool bInEnabled)
```

AST с фрагментами · строки 27–32

```
29 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bEnabled_DEPRECATED = bInEnabled;
31 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-849123"></a>

## UAvaTransitionTree::ContainsTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTree.cpp, строка 34 · function

```
bool UAvaTransitionTree::ContainsTask(const UScriptStruct * InTaskStruct) const
```

AST · строки 34–60

```
36 Перебор — for (const FCompactStateTreeState& State : GetStates())
38   Если (!State.bEnabled)
40     Переходит к следующей итерации — continue;
43   Цикл — for (int32 TaskIndex = State.TasksBegin; TaskIndex < State.TasksBegin + State.TasksNum; ++TaskIndex)
45     Объявляет — const FConstStructView Node = GetNodes()[TaskIndex];
47     Объявляет — const UScriptStruct* TaskStruct = Node.GetScriptStruct();
48     Если (TaskStruct && TaskStruct->IsChildOf(InTaskStruct))
50       Объявляет — const FStateTreeTaskBase* TaskNode = Node.GetPtr<const FStateTreeTaskBase>();
51       Если (TaskNode && TaskNode->bTaskEnabled)
53         Возвращает true
59 Возвращает false
```

<a id="sym-849124"></a>

## UAvaTransitionTree::SetInstancingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTree.cpp, строка 62 · function

```
void UAvaTransitionTree::SetInstancingMode(EAvaTransitionInstancingMode InInstancingMode)
```

AST с фрагментами · строки 62–67

```
64 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InstancingMode_DEPRECATED = InInstancingMode;
66 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-849125"></a>

## UAvaTransitionTree::GetInstancingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTree.cpp, строка 69 · function

```
EAvaTransitionInstancingMode UAvaTransitionTree::GetInstancingMode() const
```

AST с фрагментами · строки 69–74

```
71 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return InstancingMode_DEPRECATED;
73 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-849126"></a>

## UAvaTransitionTree::GetEnabledPropertyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTree.cpp, строка 76 · function

```
FName UAvaTransitionTree::GetEnabledPropertyName()
```

AST с фрагментами · строки 76–81

```
78 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(UAvaTransitionTree, bEnabled_DEPRECATED);
80 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-849127"></a>

## UAvaTransitionTreeSchema::IsStructAllowed

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTreeSchema.cpp, строка 15 · function

```
bool UAvaTransitionTreeSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

AST · строки 15–20

```
17 Возвращает InScriptStruct->IsChildOf(FAvaTransitionTask::StaticStruct()) || InScriptStruct->IsChildOf(FAvaTransitionCondition::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreePropertyFunctionCommonBase::StaticStruct())
```

<a id="sym-849128"></a>

## UAvaTransitionTreeSchema::IsClassAllowed

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTreeSchema.cpp, строка 22 · function

```
bool UAvaTransitionTreeSchema::IsClassAllowed(const UClass * InClass) const
```

AST · строки 22–26

```
24 Возвращает InClass->IsChildOf<UAvaTransitionTaskBlueprint>() || InClass->IsChildOf<UAvaTransitionConditionBlueprint>()
```

<a id="sym-849129"></a>

## UAvaTransitionTreeSchema::IsExternalItemAllowed

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionTreeSchema.cpp, строка 28 · function

```
bool UAvaTransitionTreeSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

AST · строки 28–32

```
30 Возвращает InStruct.IsChildOf(FAvaTransitionContext::StaticStruct()) || InStruct.IsChildOf(UWorldSubsystem::StaticClass())
```

<a id="sym-849130"></a>

## UE::AvaTransition::GetBehaviorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/AvaTransitionUtils.cpp, строка 10 · function

```
const FAvaTransitionBehaviorInstance * UE::AvaTransition::GetBehaviorInstance(const FStateTreeExecutionContext & InExecutionContext)
```

AST · строки 10–18

```
12 Объявляет — UObject* Owner = InExecutionContext.GetOwner();
13 Если (ensure(Owner && Owner->IsA<AAvaTransitionBehaviorActor>()))
15   Возвращает static_cast<const FAvaTransitionExecutionContext&>(InExecutionContext).GetBehaviorInstance()
17 Возвращает nullptr
```

<a id="sym-849131"></a>

## AAvaTransitionBehaviorActor::AAvaTransitionBehaviorActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 22 · function

```
AAvaTransitionBehaviorActor::AAvaTransitionBehaviorActor()
```

AST · строки 22–29

```
25 Записывает в PrimaryActorTick.bCanEverTick значение false
27 Записывает в TransitionTree значение CreateDefaultSubobject<UAvaTransitionTree>(TEXT("Transition Logic"))
28 Вызывает StateTreeReference.SetStateTree(TransitionTree)
```

<a id="sym-849132"></a>

## AAvaTransitionBehaviorActor::GetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 31 · function

```
UAvaTransitionTree * AAvaTransitionBehaviorActor::GetTransitionTree() const
```

AST · строки 31–34

```
33 Возвращает Cast<UAvaTransitionTree>(StateTreeReference.GetMutableStateTree())
```

<a id="sym-849133"></a>

## AAvaTransitionBehaviorActor::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 36 · function

```
FAvaTagHandle AAvaTransitionBehaviorActor::GetTransitionLayer() const
```

AST · строки 36–39

```
38 Возвращает TransitionLayer
```

<a id="sym-849134"></a>

## AAvaTransitionBehaviorActor::SetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 41 · function

```
void AAvaTransitionBehaviorActor::SetTransitionLayer(FAvaTagHandle InTransitionLayer)
```

Выполняет присваивание TransitionLayer из InTransitionLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в TransitionLayer значение InTransitionLayer
```

<a id="sym-849135"></a>

## AAvaTransitionBehaviorActor::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 46 · function

```
bool AAvaTransitionBehaviorActor::IsEnabled() const
```

AST · строки 46–49

```
48 Возвращает bEnabled
```

<a id="sym-849136"></a>

## AAvaTransitionBehaviorActor::SetEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 51 · function

```
void AAvaTransitionBehaviorActor::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в bEnabled значение bInEnabled
```

<a id="sym-849137"></a>

## AAvaTransitionBehaviorActor::GetInstancingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 56 · function

```
EAvaTransitionInstancingMode AAvaTransitionBehaviorActor::GetInstancingMode() const
```

AST · строки 56–59

```
58 Возвращает InstancingMode
```

<a id="sym-849138"></a>

## AAvaTransitionBehaviorActor::SetInstancingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 61 · function

```
void AAvaTransitionBehaviorActor::SetInstancingMode(EAvaTransitionInstancingMode InInstancingMode)
```

Выполняет присваивание InstancingMode из InInstancingMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в InstancingMode значение InInstancingMode
```

<a id="sym-849139"></a>

## AAvaTransitionBehaviorActor::GetStateTreeReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 66 · function

```
const FStateTreeReference & AAvaTransitionBehaviorActor::GetStateTreeReference() const
```

Границы Ctags · строки 66–69

```
68 Возвращает StateTreeReference
```

<a id="sym-849140"></a>

## AAvaTransitionBehaviorActor::ForEachDetailsEditableProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 72 · function

```
void AAvaTransitionBehaviorActor::ForEachDetailsEditableProperty(TFunctionRef<void (const FPropertyContext &)> InFunc) const
```

AST · строки 72–85

```
74 Объявляет — IAvaTransitionBehavior::FPropertyContext DefaultPropertyContext;
75 Объявляет — auto CallFunc = [&InFunc, &DefaultPropertyContext](FName InPropertyName) { DefaultPropertyContext.Name = InPropertyName; InFunc(DefaultPropertyContext); };
81 Вызывает CallFunc(GET_MEMBER_NAME_CHECKED(AAvaTransitionBehaviorActor, bEnabled))
82 Вызывает CallFunc(GET_MEMBER_NAME_CHECKED(AAvaTransitionBehaviorActor, InstancingMode))
83 Вызывает CallFunc(GET_MEMBER_NAME_CHECKED(AAvaTransitionBehaviorActor, TransitionLayer))
84 Вызывает CallFunc(GET_MEMBER_NAME_CHECKED(AAvaTransitionBehaviorActor, StateTreeReference))
```

<a id="sym-849141"></a>

## AAvaTransitionBehaviorActor::ForEachDetailsEditableProperty::__anona04dca880102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 76 · function

```
AAvaTransitionBehaviorActor::ForEachDetailsEditableProperty::__anona04dca880102(FName InPropertyName)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [&InFunc, &DefaultPropertyContext]
77 Записывает в DefaultPropertyContext.Name значение InPropertyName
78 Вызывает InFunc(DefaultPropertyContext)
```

<a id="sym-849142"></a>

## AAvaTransitionBehaviorActor::PostActorCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 88 · function

```
void AAvaTransitionBehaviorActor::PostActorCreated()
```

AST · строки 88–98

```
90 Вызывает Super::PostActorCreated()
92 Вызывает ValidateTransitionTree()
94 Если (UAvaTransitionSubsystem* const TransitionSubsystem = GetTransitionSubsystem())
96   Вызывает TransitionSubsystem->RegisterTransitionBehavior(GetLevel(), this)
```

<a id="sym-849143"></a>

## AAvaTransitionBehaviorActor::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 100 · function

```
void AAvaTransitionBehaviorActor::Serialize(FArchive & Ar)
```

AST · строки 100–104

```
102 Вызывает Super::Serialize(Ar)
103 Вызывает Ar.UsingCustomVersion(UE::AvaTransition::FBehaviorVersion::Guid)
```

<a id="sym-849144"></a>

## AAvaTransitionBehaviorActor::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 106 · function

```
void AAvaTransitionBehaviorActor::PostLoad()
```

AST с фрагментами · строки 106–123

```
108 Вызывает Super::PostLoad()
110 Если (GetLinkerCustomVersion(UE::AvaTransition::FBehaviorVersion::Guid) < UE::AvaTransition::FBehaviorVersion::InstanceProperties)
112   Если (TransitionTree)
114     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TransitionLayer = TransitionTree->GetTransitionLayer();
116     Записывает в InstancingMode значение TransitionTree->GetInstancingMode()
117     Записывает в bEnabled значение TransitionTree->IsEnabled()
118     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
122 Вызывает ValidateTransitionTree()
```

<a id="sym-849145"></a>

## AAvaTransitionBehaviorActor::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 126 · function

```
void AAvaTransitionBehaviorActor::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 126–130

```
128 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
129 Вызывает UpdateStateTreeReference()
```

<a id="sym-849146"></a>

## AAvaTransitionBehaviorActor::PostEditImport

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 132 · function

```
void AAvaTransitionBehaviorActor::PostEditImport()
```

AST · строки 132–136

```
134 Вызывает Super::PostEditImport()
135 Вызывает UpdateStateTreeReference()
```

<a id="sym-849147"></a>

## AAvaTransitionBehaviorActor::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 138 · function

```
void AAvaTransitionBehaviorActor::PostEditUndo()
```

AST · строки 138–142

```
140 Вызывает Super::PostEditUndo()
141 Вызывает UpdateStateTreeReference()
```

<a id="sym-849148"></a>

## AAvaTransitionBehaviorActor::UpdateStateTreeReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 145 · function

```
void AAvaTransitionBehaviorActor::UpdateStateTreeReference()
```

AST · строки 145–151

```
147 Если (!StateTreeReference.GetStateTree())
149   Вызывает StateTreeReference.SetStateTree(TransitionTree)
```

<a id="sym-849149"></a>

## AAvaTransitionBehaviorActor::IsTransitionTreeOverridden

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 153 · function

```
bool AAvaTransitionBehaviorActor::IsTransitionTreeOverridden() const
```

AST · строки 153–156

```
155 Возвращает GetTransitionTree() != TransitionTree
```

<a id="sym-849150"></a>

## AAvaTransitionBehaviorActor::GetTransitionSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 158 · function

```
UAvaTransitionSubsystem * AAvaTransitionBehaviorActor::GetTransitionSubsystem() const
```

AST · строки 158–162

```
160 Объявляет — UWorld* const World = GetWorld();
161 Возвращает World ? World->GetSubsystem<UAvaTransitionSubsystem>() : nullptr
```

<a id="sym-849151"></a>

## AAvaTransitionBehaviorActor::ValidateTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.cpp, строка 164 · function

```
void AAvaTransitionBehaviorActor::ValidateTransitionTree()
```

AST · строки 164–190

```
166 Если (IsTransitionTreeOverridden())
168   Завершает вызов без значения
171 Если (!ensureAlwaysMsgf(TransitionTree, TEXT("Transition Tree is null. Cannot not validate tree")))
173   Завершает вызов без значения
176 Объявляет — IAvaTransitionModule::FOnValidateTransitionTree& OnValidateTransitionTree = IAvaTransitionModule::Get().GetOnValidateTransitionTree();
178 Если (!OnValidateTransitionTree.IsBound())
180   Ветка препроцессора — #if WITH_EDITOR
181     Если (GEditor)
183       Вызывает ensureAlwaysMsgf(false, TEXT("OnValidateTransitionTree expected to be bound by FAvaTransitionEditorModule"))
186   Завершает вызов без значения
189 Вызывает OnValidateTransitionTree.Execute(TransitionTree)
```

<a id="sym-849152"></a>

## AAvaTransitionBehaviorActor::AAvaTransitionBehaviorActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 23 · prototype

```
AAvaTransitionBehaviorActor::AAvaTransitionBehaviorActor()
```

[Разбор связанной реализации](symbols-0850.md#sym-849131)

<a id="sym-849153"></a>

## AAvaTransitionBehaviorActor::AsUObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 27 · function

```
UObject & AAvaTransitionBehaviorActor::AsUObject()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 27–27

```
27 Возвращает *this
```

<a id="sym-849154"></a>

## AAvaTransitionBehaviorActor::GetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 28 · prototype

```
UAvaTransitionTree * AAvaTransitionBehaviorActor::GetTransitionTree() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849132)

<a id="sym-849155"></a>

## AAvaTransitionBehaviorActor::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 29 · prototype

```
FAvaTagHandle AAvaTransitionBehaviorActor::GetTransitionLayer() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849133)

<a id="sym-849156"></a>

## AAvaTransitionBehaviorActor::SetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 30 · prototype

```
void AAvaTransitionBehaviorActor::SetTransitionLayer(FAvaTagHandle InTransitionLayer)
```

[Разбор связанной реализации](symbols-0850.md#sym-849134)

<a id="sym-849157"></a>

## AAvaTransitionBehaviorActor::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 31 · prototype

```
bool AAvaTransitionBehaviorActor::IsEnabled() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849135)

<a id="sym-849158"></a>

## AAvaTransitionBehaviorActor::SetEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 32 · prototype

```
void AAvaTransitionBehaviorActor::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0850.md#sym-849136)

<a id="sym-849159"></a>

## AAvaTransitionBehaviorActor::GetInstancingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 33 · prototype

```
EAvaTransitionInstancingMode AAvaTransitionBehaviorActor::GetInstancingMode() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849137)

<a id="sym-849160"></a>

## AAvaTransitionBehaviorActor::SetInstancingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 34 · prototype

```
void AAvaTransitionBehaviorActor::SetInstancingMode(EAvaTransitionInstancingMode InInstancingMode)
```

[Разбор связанной реализации](symbols-0850.md#sym-849138)

<a id="sym-849161"></a>

## AAvaTransitionBehaviorActor::GetStateTreeReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 35 · prototype

```
const FStateTreeReference & AAvaTransitionBehaviorActor::GetStateTreeReference() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849139)

<a id="sym-849162"></a>

## AAvaTransitionBehaviorActor::ForEachDetailsEditableProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 37 · prototype

```
void AAvaTransitionBehaviorActor::ForEachDetailsEditableProperty(TFunctionRef<void (const FPropertyContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849140)

<a id="sym-849163"></a>

## AAvaTransitionBehaviorActor::PostActorCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 42 · prototype

```
void AAvaTransitionBehaviorActor::PostActorCreated()
```

[Разбор связанной реализации](symbols-0850.md#sym-849142)

Комментарий исходника

```
~ Begin AActor
```

<a id="sym-849164"></a>

## AAvaTransitionBehaviorActor::IsSelectable

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 44 · function

```
bool AAvaTransitionBehaviorActor::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-849165"></a>

## AAvaTransitionBehaviorActor::SupportsExternalPackaging

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 45 · function

```
bool AAvaTransitionBehaviorActor::SupportsExternalPackaging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-849166"></a>

## AAvaTransitionBehaviorActor::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 50 · prototype

```
void AAvaTransitionBehaviorActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0850.md#sym-849143)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-849167"></a>

## AAvaTransitionBehaviorActor::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 51 · prototype

```
void AAvaTransitionBehaviorActor::PostLoad()
```

[Разбор связанной реализации](symbols-0850.md#sym-849144)

<a id="sym-849168"></a>

## AAvaTransitionBehaviorActor::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 53 · prototype

```
void AAvaTransitionBehaviorActor::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0850.md#sym-849145)

<a id="sym-849169"></a>

## AAvaTransitionBehaviorActor::PostEditImport

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 54 · prototype

```
void AAvaTransitionBehaviorActor::PostEditImport()
```

[Разбор связанной реализации](symbols-0850.md#sym-849146)

<a id="sym-849170"></a>

## AAvaTransitionBehaviorActor::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 55 · prototype

```
void AAvaTransitionBehaviorActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-0850.md#sym-849147)

<a id="sym-849171"></a>

## AAvaTransitionBehaviorActor::UpdateStateTreeReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 60 · prototype

```
void AAvaTransitionBehaviorActor::UpdateStateTreeReference()
```

[Разбор связанной реализации](symbols-0850.md#sym-849148)

Комментарий исходника

```
Updates the underlying state tree reference, setting it to TransitionTree if null.
```

<a id="sym-849172"></a>

## AAvaTransitionBehaviorActor::IsTransitionTreeOverridden

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 63 · prototype

```
bool AAvaTransitionBehaviorActor::IsTransitionTreeOverridden() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849149)

Комментарий исходника

```
Determines whether the transition tree to use in transition logic is the overridden tree instead of the owned one
```

<a id="sym-849173"></a>

## AAvaTransitionBehaviorActor::GetTransitionSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 66 · prototype

```
UAvaTransitionSubsystem * AAvaTransitionBehaviorActor::GetTransitionSubsystem() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849150)

<a id="sym-849174"></a>

## AAvaTransitionBehaviorActor::ValidateTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorActor.h, строка 68 · prototype

```
void AAvaTransitionBehaviorActor::ValidateTransitionTree()
```

[Разбор связанной реализации](symbols-0850.md#sym-849151)

<a id="sym-849175"></a>

## FAvaTransitionBehaviorInstance::SetBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 14 · function

```
FAvaTransitionBehaviorInstance & FAvaTransitionBehaviorInstance::SetBehavior(IAvaTransitionBehavior * InBehavior)
```

Границы Ctags · строки 14–18

```
16 Записывает в BehaviorWeak значение InBehavior
17 Возвращает *this
```

<a id="sym-849176"></a>

## FAvaTransitionBehaviorInstance::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 20 · function

```
bool FAvaTransitionBehaviorInstance::IsEnabled() const
```

AST · строки 20–24

```
22 Объявляет — const IAvaTransitionBehavior* TransitionBehavior = GetBehavior();
23 Возвращает TransitionBehavior && TransitionBehavior->IsEnabled()
```

<a id="sym-849177"></a>

## FAvaTransitionBehaviorInstance::GetBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 26 · function

```
IAvaTransitionBehavior * FAvaTransitionBehaviorInstance::GetBehavior() const
```

Возвращает результат BehaviorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает BehaviorWeak.Get()
```

<a id="sym-849178"></a>

## FAvaTransitionBehaviorInstance::GetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 31 · function

```
const UAvaTransitionTree * FAvaTransitionBehaviorInstance::GetTransitionTree() const
```

AST · строки 31–38

```
33 Если (const IAvaTransitionBehavior* Behavior = GetBehavior())
35   Возвращает Behavior->GetTransitionTree()
37 Возвращает nullptr
```

<a id="sym-849179"></a>

## FAvaTransitionBehaviorInstance::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 40 · function

```
FAvaTagHandle FAvaTransitionBehaviorInstance::GetTransitionLayer() const
```

Возвращает результат TransitionContext.GetTransitionLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TransitionContext.GetTransitionLayer()
```

<a id="sym-849180"></a>

## FAvaTransitionBehaviorInstance::GetTransitionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 45 · function

```
EAvaTransitionType FAvaTransitionBehaviorInstance::GetTransitionType() const
```

Возвращает результат TransitionContext.GetTransitionType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает TransitionContext.GetTransitionType()
```

<a id="sym-849181"></a>

## FAvaTransitionBehaviorInstance::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 50 · function

```
bool FAvaTransitionBehaviorInstance::IsRunning() const
```

Результат определяет оператор == для левого операнда RunStatus и правого операнда EStateTreeRunStatus::Running.

AST · строки 50–53

```
52 Возвращает RunStatus == EStateTreeRunStatus::Running
```

<a id="sym-849182"></a>

## FAvaTransitionBehaviorInstance::GetTransitionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 55 · function

```
const FAvaTransitionContext & FAvaTransitionBehaviorInstance::GetTransitionContext() const
```

Границы Ctags · строки 55–58

```
57 Возвращает TransitionContext
```

<a id="sym-849183"></a>

## FAvaTransitionBehaviorInstance::GetTransitionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 60 · function

```
FAvaTransitionContext & FAvaTransitionBehaviorInstance::GetTransitionContext()
```

Границы Ctags · строки 60–63

```
62 Возвращает TransitionContext
```

<a id="sym-849184"></a>

## FAvaTransitionBehaviorInstance::GetTransitionSceneOwner

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 65 · function

```
FAvaTransitionSceneOwner FAvaTransitionBehaviorInstance::GetTransitionSceneOwner() const
```

AST · строки 65–68

```
67 Возвращает TransitionSceneOwner
```

<a id="sym-849185"></a>

## FAvaTransitionBehaviorInstance::SetTransitionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 70 · function

```
void FAvaTransitionBehaviorInstance::SetTransitionType(EAvaTransitionType InTransitionType)
```

Выполняет присваивание TransitionContext.TransitionType из InTransitionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в TransitionContext.TransitionType значение InTransitionType
```

<a id="sym-849186"></a>

## FAvaTransitionBehaviorInstance::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 75 · function

```
bool FAvaTransitionBehaviorInstance::Setup()
```

AST · строки 75–83

```
79 Записывает в RunStatus значение EStateTreeRunStatus::Running
81 Объявляет — TOptional<FAvaTransitionExecutionContext> Context;
82 Возвращает UpdateContext(Context)
```

<a id="sym-849187"></a>

## FAvaTransitionBehaviorInstance::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 85 · function

```
void FAvaTransitionBehaviorInstance::Start()
```

AST · строки 85–109

```
88 Если (!IsEnabled())
90   Записывает в RunStatus значение EStateTreeRunStatus::Succeeded
91   Завершает вызов без значения
94 Объявляет — TOptional<FAvaTransitionExecutionContext> Context;
95 Если (UpdateContext(Context))
97   Объявляет — const IAvaTransitionBehavior* Behavior = GetBehavior();
98   Вызывает check(Behavior)
99   Объявляет — const FStateTreeReference& StateTreeReference = Behavior->GetStateTreeReference();
101   Записывает в RunStatus значение Context->Start(&StateTreeReference.GetParameters())
103 Иначе
105   Записывает в RunStatus значение EStateTreeRunStatus::Failed
108 Вызывает ConditionallyStop()
```

<a id="sym-849188"></a>

## FAvaTransitionBehaviorInstance::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 111 · function

```
void FAvaTransitionBehaviorInstance::Tick(float InDeltaSeconds)
```

AST · строки 111–129

```
113 Если (RunStatus != EStateTreeRunStatus::Running)
115   Завершает вызов без значения
118 Объявляет — TOptional<FAvaTransitionExecutionContext> Context;
119 Если (UpdateContext(Context))
121   Записывает в RunStatus значение Context->Tick(InDeltaSeconds)
123 Иначе
125   Записывает в RunStatus значение EStateTreeRunStatus::Failed
128 Вызывает ConditionallyStop()
```

<a id="sym-849189"></a>

## FAvaTransitionBehaviorInstance::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 131 · function

```
void FAvaTransitionBehaviorInstance::Stop()
```

AST · строки 131–142

```
133 Объявляет — TOptional<FAvaTransitionExecutionContext> Context;
134 Если (UpdateContext(Context))
136   Записывает в RunStatus значение Context->Stop()
138 Иначе
140   Записывает в RunStatus значение EStateTreeRunStatus::Stopped
```

<a id="sym-849190"></a>

## FAvaTransitionBehaviorInstance::SetOverrideLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 144 · function

```
void FAvaTransitionBehaviorInstance::SetOverrideLayer(const FAvaTagHandle & InOverrideLayer)
```

Выполняет присваивание OverrideLayer из InOverrideLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в OverrideLayer значение InOverrideLayer
```

<a id="sym-849191"></a>

## FAvaTransitionBehaviorInstance::SetLogContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 149 · function

```
void FAvaTransitionBehaviorInstance::SetLogContext(const FString & InContext)
```

Выполняет присваивание LogContext из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в LogContext значение InContext
```

<a id="sym-849192"></a>

## FAvaTransitionBehaviorInstance::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 154 · function

```
void FAvaTransitionBehaviorInstance::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InstanceData.AddStructReferencedObjects с аргументами InCollector. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает InstanceData.AddStructReferencedObjects(InCollector)
```

<a id="sym-849193"></a>

## FAvaTransitionBehaviorInstance::ConditionallyStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 159 · function

```
void FAvaTransitionBehaviorInstance::ConditionallyStop()
```

AST · строки 159–166

```
162 Если (RunStatus != EStateTreeRunStatus::Running)
164   Вызывает Stop()
```

<a id="sym-849194"></a>

## FAvaTransitionBehaviorInstance::UpdateContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 168 · function

```
bool FAvaTransitionBehaviorInstance::UpdateContext(TOptional<FAvaTransitionExecutionContext> & OutContext)
```

AST · строки 168–177

```
170 Если (ValidateTransitionScene())
172   Объявляет — IAvaTransitionBehavior* Behavior = GetBehavior();
173   Вызывает UpdateTransitionLayers(Behavior)
174   Возвращает MakeContext(Behavior, OutContext)
176 Возвращает false
```

<a id="sym-849195"></a>

## FAvaTransitionBehaviorInstance::ValidateTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 179 · function

```
bool FAvaTransitionBehaviorInstance::ValidateTransitionScene()
```

AST · строки 179–200

```
181 Если (!TransitionSceneOwner.IsValid())
184   Вызывает UE_LOGF(LogAvaTransition, Error , "SetContextRequirements failed for '%ls'. Transition Scene Owner is invalid!" , *LogContext)
187   Возвращает false
190 Объявляет — FAvaTransitionScene* TransitionScene = TransitionContext.GetTransitionScene();
191 Если (!TransitionScene)
193   Вызывает UE_LOGF(LogAvaTransition, Error , "SetContextRequirements failed for '%ls'. Transition Scene is null" , *LogContext)
196   Возвращает false
199 Возвращает true
```

<a id="sym-849196"></a>

## FAvaTransitionBehaviorInstance::UpdateTransitionLayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 202 · function

```
void FAvaTransitionBehaviorInstance::UpdateTransitionLayers(const IAvaTransitionBehavior * InBehavior)
```

AST · строки 202–222

```
204 Объявляет — FAvaTransitionScene& TransitionScene = *TransitionContext.GetTransitionScene();
205 Записывает в TransitionContext.TransitionLayer значение InBehavior ? InBehavior->GetTransitionLayer() : FAvaTagHandle()
208 Если (!OverrideLayer.IsSet())
210   Объявляет — FAvaTagHandle TagHandle;
211   Вызывает TransitionScene.GetOverrideTransitionLayer(TagHandle)
212   Если (TagHandle.IsValid())
214     Записывает в OverrideLayer значение TagHandle
218 Если (OverrideLayer.IsSet())
220   Записывает в TransitionContext.TransitionLayer значение *OverrideLayer
```

<a id="sym-849197"></a>

## FAvaTransitionBehaviorInstance::MakeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 224 · function

```
bool FAvaTransitionBehaviorInstance::MakeContext(IAvaTransitionBehavior * InBehavior,TOptional<FAvaTransitionExecutionContext> & OutContext)
```

AST · строки 224–297

```
226 Объявляет — FAvaTransitionScene* TransitionScene = TransitionContext.GetTransitionScene();
227 Если (!InBehavior || !TransitionScene)
229   Возвращает false
232 Объявляет — const ULevel* Level = TransitionScene->GetLevel();
234 Объявляет — const UWorld* World = Level ? Level->OwningWorld.Get() : nullptr;
236 Если (!IsValid(World))
238   Вызывает UE_LOGF(LogAvaTransition, Error , "SetContextRequirements failed for '%ls'. World is invalid" , *LogContext)
241   Возвращает false
244 Объявляет — const FStateTreeReference& StateTreeReference = InBehavior->GetStateTreeReference();
245 Если (!StateTreeReference.GetStateTree())
247   Вызывает UE_LOGF(LogAvaTransition, Error , "SetContextRequirements failed for '%ls'. StateTree is invalid" , *LogContext)
250   Возвращает false
253 Объявляет — FAvaTransitionExecutionContext& Context = OutContext.Emplace(*this, InBehavior->AsUObject(), *StateTreeReference.GetStateTree(), InstanceData);
254 Если (!Context.IsValid())
256   Возвращает false
259 Вызывает Context.SetCollectExternalDataCallback(FOnCollectStateTreeExternalData::CreateLambda( [World, &TransitionContext = TransitionContext] (const FStateTreeExecutionContext& Context, const UStateTree* StateTree, TArrayView<const FStateTreeExternalDataDesc> ExternalDescs, TArrayView<FStateTreeDataView> OutDataViews) { check(ExternalDescs.Num() == OutDataViews.Num()); for (int32 Index = 0; Index < ExternalDescs.Num(); Index++) { const FStateTreeExternalDataDesc& Desc = ExternalDescs[Index]; if (!Desc.Struct) { continue; } if (Desc.Struct->IsChildOf(FAvaTransitionContext::StaticStruct())) { OutDataViews[Index] = FStructView::Make(TransitionContext); } else if (Desc.Struct->IsChildOf(UWorldSubsystem::StaticClass())) { UWorldSubsystem* Subsystem = World->GetSubsystemBase(Cast<UClass>(const_cast<UStruct*>(Desc.Struct.Get()))); OutDataViews[Index] = FStateTreeDataView(Subsystem); } } return true; }) )
287 Если (!Context.AreContextDataViewsValid())
289   Вызывает UE_LOGF(LogAvaTransition, Error , "SetContextRequirements failed for '%ls'. Missing external data requirements. StateTree will not update." , *LogContext)
293   Возвращает false
296 Возвращает true
```

<a id="sym-849198"></a>

## FAvaTransitionBehaviorInstance::MakeContext::__anon5a7cf9040102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionBehaviorInstance.cpp, строка 262 · function

```
FAvaTransitionBehaviorInstance::MakeContext::__anon5a7cf9040102(const FStateTreeExecutionContext& Context, const UStateTree* StateTree, TArrayView<const FStateTreeExternalDataDesc> ExternalDescs, TArrayView<FStateTreeDataView> OutDataViews)
```

Лямбда AST · строки 262–284

```
260 Захват лямбды — [World, &TransitionContext = TransitionContext]
263 Вызывает check(ExternalDescs.Num() == OutDataViews.Num())
264 Цикл — for (int32 Index = 0; Index < ExternalDescs.Num(); Index++)
266   Объявляет — const FStateTreeExternalDataDesc& Desc = ExternalDescs[Index];
267   Если (!Desc.Struct)
269     Переходит к следующей итерации — continue;
272   Если (Desc.Struct->IsChildOf(FAvaTransitionContext::StaticStruct()))
274     Записывает в OutDataViews[Index] значение FStructView::Make(TransitionContext)
276   Иначе
276     Если (Desc.Struct->IsChildOf(UWorldSubsystem::StaticClass()))
278       Объявляет — UWorldSubsystem* Subsystem = World->GetSubsystemBase(Cast<UClass>(const_cast<UStruct*>(Desc.Struct.Get())));
279       Записывает в OutDataViews[Index] значение FStateTreeDataView(Subsystem)
283 Возвращает true
```

<a id="sym-849199"></a>

## FAvaTransitionBehaviorInstanceCache::GetTransitionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionInstanceCache.cpp, строка 7 · function

```
const FAvaTransitionContext * FAvaTransitionBehaviorInstanceCache::GetTransitionContext() const
```

AST · строки 7–14

```
9 Если (CachedBehaviorInstance && CachedSceneOwner.IsValid())
11   Возвращает &CachedBehaviorInstance->GetTransitionContext()
13 Возвращает nullptr
```

<a id="sym-849200"></a>

## FAvaTransitionBehaviorInstanceCache::GetTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionInstanceCache.cpp, строка 16 · function

```
IAvaTransitionBehavior * FAvaTransitionBehaviorInstanceCache::GetTransitionBehavior() const
```

AST · строки 16–23

```
18 Если (CachedBehaviorInstance && CachedSceneOwner.IsValid())
20   Возвращает CachedBehaviorInstance->GetBehavior()
22 Возвращает nullptr
```

<a id="sym-849201"></a>

## FAvaTransitionBehaviorInstanceCache::SetCachedInstanceDataFromContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionInstanceCache.cpp, строка 25 · function

```
void FAvaTransitionBehaviorInstanceCache::SetCachedInstanceDataFromContext(const FStateTreeExecutionContext & InExecutionContext)
```

AST · строки 25–36

```
27 Если (const FAvaTransitionBehaviorInstance* BehaviorInstance = UE::AvaTransition::GetBehaviorInstance(InExecutionContext))
29   Записывает в CachedBehaviorInstance значение BehaviorInstance
30   Записывает в CachedSceneOwner значение BehaviorInstance->GetTransitionSceneOwner()
32 Иначе
34   Вызывает ClearCachedInstanceData()
```

<a id="sym-849202"></a>

## FAvaTransitionBehaviorInstanceCache::ClearCachedInstanceData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Behavior/AvaTransitionInstanceCache.cpp, строка 38 · function

```
void FAvaTransitionBehaviorInstanceCache::ClearCachedInstanceData()
```

AST · строки 38–42

```
40 Записывает в CachedBehaviorInstance значение nullptr
41 Записывает в CachedSceneOwner значение FAvaTransitionSceneOwner(nullptr)
```

<a id="sym-849203"></a>

## UAvaTransitionConditionBlueprint::TestCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionConditionBlueprint.cpp, строка 6 · function

```
bool UAvaTransitionConditionBlueprint::TestCondition(FStateTreeExecutionContext & InContext) const
```

AST с фрагментами · строки 6–18

```
8 Если (bHasTestCondition)
10   Вызывает BehaviorInstanceCache.SetCachedInstanceDataFromContext(InContext)
11   Операция — ON_SCOPE_EXIT { BehaviorInstanceCache.ClearCachedInstanceData(); }
15   Возвращает Super::TestCondition(InContext)
17 Возвращает false
```

<a id="sym-849204"></a>

## UAvaTransitionConditionBlueprint::GetBehaviorInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionConditionBlueprint.cpp, строка 20 · function

```
const FAvaTransitionBehaviorInstanceCache & UAvaTransitionConditionBlueprint::GetBehaviorInstanceCache() const
```

Границы Ctags · строки 20–23

```
22 Возвращает BehaviorInstanceCache
```

<a id="sym-849205"></a>

## FAvaTransitionLayerCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionLayerCondition.cpp, строка 13 · function

```
FText FAvaTransitionLayerCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 13–24

```
15 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
17 Объявляет — FAvaTransitionLayerUtils::FLayerQueryTextParams Params;
18 Записывает в Params.LayerType значение InstanceData.LayerType
19 Записывает в Params.SpecificLayerName значение InstanceData.SpecificLayer.ToName()
20 Записывает в Params.LayerTypePropertyName значение GET_MEMBER_NAME_CHECKED(FInstanceDataType, LayerType)
21 Записывает в Params.SpecificLayerPropertyName значение GET_MEMBER_NAME_CHECKED(FInstanceDataType, SpecificLayer)
23 Возвращает FAvaTransitionLayerUtils::GetLayerQueryText(MoveTemp(Params), InId, InBindingLookup, InFormatting)
```

<a id="sym-849206"></a>

## FAvaTransitionLayerCondition::QueryBehaviorInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionLayerCondition.cpp, строка 27 · function

```
TArray<const FAvaTransitionBehaviorInstance * > FAvaTransitionLayerCondition::QueryBehaviorInstances(const FStateTreeExecutionContext & InContext) const
```

AST · строки 27–36

```
29 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
31 Объявляет — UAvaTransitionSubsystem& TransitionSubsystem = InContext.GetExternalData(TransitionSubsystemHandle);
32 Объявляет — const FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
33 Объявляет — const FAvaTransitionLayerComparator Comparator = FAvaTransitionLayerUtils::BuildComparator(TransitionContext, InstanceData.LayerType, InstanceData.SpecificLayer);
35 Возвращает FAvaTransitionLayerUtils::QueryBehaviorInstances(TransitionSubsystem, Comparator)
```

<a id="sym-849207"></a>

## FAvaTransitionLayerMatchCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionLayerMatchCondition.cpp, строка 12 · function

```
FText FAvaTransitionLayerMatchCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 12–19

```
14 Объявляет — const FText LayerDesc = Super::GetDescription(InId, InInstanceDataView, InBindingLookup, InFormatting);
16 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "<s>scenes transitioning in</> {0}"), LayerDesc) : FText::Format(LOCTEXT("Desc", "scenes transitioning in {0}"), LayerDesc)
```

<a id="sym-849208"></a>

## FAvaTransitionLayerMatchCondition::TestCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionLayerMatchCondition.cpp, строка 22 · function

```
bool FAvaTransitionLayerMatchCondition::TestCondition(FStateTreeExecutionContext & InContext) const
```

AST · строки 22–37

```
24 Объявляет — const FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
25 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
27 Если (InstanceData.LayerType == EAvaTransitionLayerCompareType::Same && TransitionContext.GetTransitionType() == EAvaTransitionType::In)
29   Возвращает true
32 Объявляет — TArray<const FAvaTransitionBehaviorInstance*> BehaviorInstances = QueryBehaviorInstances(InContext);
33 Возвращает BehaviorInstances.ContainsByPredicate([](const FAvaTransitionBehaviorInstance* InInstance) { return InInstance && InInstance->GetTransitionType() == EAvaTransitionType::In; })
```

<a id="sym-849209"></a>

## FAvaTransitionLayerMatchCondition::TestCondition::__anon3247da9a0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionLayerMatchCondition.cpp, строка 34 · function

```
FAvaTransitionLayerMatchCondition::TestCondition::__anon3247da9a0102(const FAvaTransitionBehaviorInstance* InInstance)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — []
35 Возвращает InInstance && InInstance->GetTransitionType() == EAvaTransitionType::In
```

<a id="sym-849210"></a>

## FAvaTransitionSceneMatchCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionSceneMatchCondition.cpp, строка 14 · function

```
FText FAvaTransitionSceneMatchCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 14–24

```
16 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
18 Объявляет — const FText ComparisonType = UEnum::GetDisplayValueAsText(InstanceData.SceneComparisonType).ToLower();
19 Объявляет — const FText LayerDesc = Super::GetDescription(InId, InInstanceDataView, InBindingLookup, InFormatting);
21 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "<b>{0}</> <s>scene in</> {1}"), ComparisonType, LayerDesc) : FText::Format(LOCTEXT("Desc", "{0} scene in {1}"), ComparisonType, LayerDesc)
```

<a id="sym-849211"></a>

## FAvaTransitionSceneMatchCondition::TestCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionSceneMatchCondition.cpp, строка 27 · function

```
bool FAvaTransitionSceneMatchCondition::TestCondition(FStateTreeExecutionContext & InContext) const
```

AST · строки 27–58

```
29 Объявляет — const FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
31 Объявляет — const FAvaTransitionScene* TransitionScene = TransitionContext.GetTransitionScene();
32 Если (!TransitionScene)
34   Возвращает false
37 Объявляет — TArray<const FAvaTransitionBehaviorInstance*> BehaviorInstances = QueryBehaviorInstances(InContext);
38 Если (BehaviorInstances.IsEmpty())
40   Возвращает false
43 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
45 Объявляет — bool bHasMatchingInstance = BehaviorInstances.ContainsByPredicate( [TransitionScene, &InstanceData](const FAvaTransitionBehaviorInstance* InInstance) { const FAvaTransitionScene* OtherTransitionScene = InInstance->GetTransitionContext().GetTransitionScene(); const EAvaTransitionComparisonResult ComparisonResult = OtherTransitionScene ? TransitionScene->Compare(*OtherTransitionScene) : EAvaTransitionComparisonResult::None; return ComparisonResult == InstanceData.SceneComparisonType; });
57 Возвращает bHasMatchingInstance
```

<a id="sym-849212"></a>

## FAvaTransitionSceneMatchCondition::TestCondition::__anon6e5da52b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionSceneMatchCondition.cpp, строка 47 · function

```
FAvaTransitionSceneMatchCondition::TestCondition::__anon6e5da52b0102(const FAvaTransitionBehaviorInstance* InInstance)
```

Лямбда AST · строки 47–55

```
46 Захват лямбды — [TransitionScene, &InstanceData]
48 Объявляет — const FAvaTransitionScene* OtherTransitionScene = InInstance->GetTransitionContext().GetTransitionScene();
50 Объявляет — const EAvaTransitionComparisonResult ComparisonResult = OtherTransitionScene ? TransitionScene->Compare(*OtherTransitionScene) : EAvaTransitionComparisonResult::None;
54 Возвращает ComparisonResult == InstanceData.SceneComparisonType
```

<a id="sym-849213"></a>

## FAvaTransitionStateMatchCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionStateMatchCondition.cpp, строка 12 · function

```
FText FAvaTransitionStateMatchCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 12–22

```
14 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
16 Объявляет — const FText TransitionState = UEnum::GetDisplayValueAsText(InstanceData.TransitionState).ToLower();
17 Объявляет — const FText LayerDesc = Super::GetDescription(InId, InInstanceDataView, InBindingLookup, InFormatting);
19 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "<b>{0}</> <s>scene in</> {1}"), TransitionState, LayerDesc) : FText::Format(LOCTEXT("Desc", "{0} scene in {1}"), TransitionState, LayerDesc)
```

<a id="sym-849214"></a>

## FAvaTransitionStateMatchCondition::TestCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionStateMatchCondition.cpp, строка 25 · function

```
bool FAvaTransitionStateMatchCondition::TestCondition(FStateTreeExecutionContext & InContext) const
```

AST · строки 25–49

```
27 Объявляет — TArray<const FAvaTransitionBehaviorInstance*> BehaviorInstances = QueryBehaviorInstances(InContext);
29 Объявляет — bool bIsLayerRunning = BehaviorInstances.ContainsByPredicate( [](const FAvaTransitionBehaviorInstance* InInstance) { check(InInstance); return InInstance->IsRunning(); });
36 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
38 Выбор ветви — switch (InstanceData.TransitionState)
40   Ветка EAvaTransitionRunState::Running
41     Возвращает bIsLayerRunning
43   Ветка EAvaTransitionRunState::Finished
44     Возвращает !bIsLayerRunning
47 Вызывает checkNoEntry()
48 Возвращает false
```

<a id="sym-849215"></a>

## FAvaTransitionStateMatchCondition::TestCondition::__anon9085c61e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionStateMatchCondition.cpp, строка 31 · function

```
FAvaTransitionStateMatchCondition::TestCondition::__anon9085c61e0102(const FAvaTransitionBehaviorInstance* InInstance)
```

Лямбда AST · строки 31–34

```
30 Захват лямбды — []
32 Вызывает check(InInstance)
33 Возвращает InInstance->IsRunning()
```

<a id="sym-849216"></a>

## FAvaTransitionTypeMatchCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionTypeMatchCondition.cpp, строка 11 · function

```
FText FAvaTransitionTypeMatchCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 11–20

```
13 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
15 Объявляет — const FText TransitionTypeDesc = UEnum::GetDisplayValueAsText(InstanceData.TransitionType).ToLower();
17 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "<s>transitioning</> <b>{0}</>"), TransitionTypeDesc) : FText::Format(LOCTEXT("Desc", "transitioning {0}"), TransitionTypeDesc)
```

<a id="sym-849217"></a>

## FAvaTransitionTypeMatchCondition::TestCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Conditions/AvaTransitionTypeMatchCondition.cpp, строка 23 · function

```
bool FAvaTransitionTypeMatchCondition::TestCondition(FStateTreeExecutionContext & InContext) const
```

AST · строки 23–29

```
25 Объявляет — const FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
26 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
28 Возвращает TransitionContext.GetTransitionType() == InstanceData.TransitionType
```

<a id="sym-849218"></a>

## FAvaTransitionExecutionExtension::GetInstanceDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutionContext.cpp, строка 8 · function

```
FString FAvaTransitionExecutionExtension::GetInstanceDescription(const FContextParameters & Context) const
```

AST · строки 8–15

```
10 Если (!SceneDescription.IsEmpty())
12   Возвращает SceneDescription
14 Возвращает FStateTreeExecutionExtension::GetInstanceDescription(Context)
```

<a id="sym-849219"></a>

## FAvaTransitionExecutionContext::FAvaTransitionExecutionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutionContext.cpp, строка 17 · function

```
FAvaTransitionExecutionContext::FAvaTransitionExecutionContext(const FAvaTransitionBehaviorInstance & InBehaviorInstance,UObject & InOwner,const UStateTree & InStateTree,FStateTreeInstanceData & InInstanceData)
```

AST · строки 17–21

```
18 Инициализирует — : FStateTreeExecutionContext(InOwner, InStateTree, InInstanceData) , BehaviorInstance(InBehaviorInstance)
20 Пустое тело функции.
```

<a id="sym-849220"></a>

## FAvaTransitionExecutionContext::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutionContext.cpp, строка 23 · function

```
EStateTreeRunStatus FAvaTransitionExecutionContext::Start(const FInstancedPropertyBag * InitialParameters)
```

AST · строки 23–42

```
25 Объявляет — FAvaTransitionExecutionExtension Extension;
26 Объявляет — const FAvaTransitionContext& TransitionContext = BehaviorInstance.GetTransitionContext();
29 Записывает в Extension.SceneDescription значение *UEnum::GetDisplayValueAsText(TransitionContext.GetTransitionType()).ToString()
32 Если (TransitionContext.GetTransitionScene())
34   Вызывает TransitionContext.GetTransitionScene()->UpdateSceneDescription(Extension.SceneDescription)
37 Возвращает FStateTreeExecutionContext::Start(FStateTreeExecutionContext::FStartParameters { .InitialGlobalParameters = InitialParameters ? InitialParameters->GetValue() : FConstStructView(), .ExecutionExtension = TInstancedStruct<FAvaTransitionExecutionExtension>::Make(MoveTemp(Extension)) })
```

<a id="sym-849221"></a>

## FAvaTransitionExecutionExtension::GetInstanceDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutionContext.h, строка 16 · prototype

```
FString FAvaTransitionExecutionExtension::GetInstanceDescription(const FContextParameters & Context) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849218)

<a id="sym-849222"></a>

## FAvaTransitionExecutionContext::FAvaTransitionExecutionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutionContext.h, строка 24 · prototype

```
FAvaTransitionExecutionContext::FAvaTransitionExecutionContext(const FAvaTransitionBehaviorInstance & InBehaviorInstance,UObject & InOwner,const UStateTree & InStateTree,FStateTreeInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-0850.md#sym-849219)

<a id="sym-849223"></a>

## FAvaTransitionExecutionContext::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutionContext.h, строка 27 · prototype

```
EStateTreeRunStatus FAvaTransitionExecutionContext::Start(const FInstancedPropertyBag * InitialParameters)
```

[Разбор связанной реализации](symbols-0850.md#sym-849220)

Комментарий исходника

```
Start executing.
```

<a id="sym-849224"></a>

## FAvaTransitionExecutionContext::GetBehaviorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutionContext.h, строка 29 · function

```
const FAvaTransitionBehaviorInstance * FAvaTransitionExecutionContext::GetBehaviorInstance() const
```

Применяет унарный оператор & к BehaviorInstance и возвращает результат.

AST · строки 29–32

```
31 Возвращает &BehaviorInstance
```

<a id="sym-849225"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaTransitionExecutor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-849226"></a>

## FAvaTransitionExecutor::FAvaTransitionExecutor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 21 · function

```
FAvaTransitionExecutor::FAvaTransitionExecutor(FAvaTransitionExecutorBuilder & InBuilder)
```

AST · строки 21–30

```
22 Инициализирует — : NullInstance(MoveTemp(InBuilder.NullInstance)) , ContextName(MoveTemp(InBuilder.ContextName)) , OnFinished(MoveTemp(InBuilder.OnFinished))
27 Вызывает Instances.Reserve(InBuilder.ExitInstances.Num() + InBuilder.EnterInstances.Num())
28 Вызывает Instances.Append(MoveTemp(InBuilder.ExitInstances))
29 Вызывает Instances.Append(MoveTemp(InBuilder.EnterInstances))
```

<a id="sym-849227"></a>

## FAvaTransitionExecutor::~FAvaTransitionExecutor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 32 · function

```
FAvaTransitionExecutor::~FAvaTransitionExecutor()
```

AST · строки 32–43

```
34 Если (IsRunning())
38   Вызывает UE_LOGF(LogAvaTransitionExecutor, Warning , "FAvaTransitionExecutor '%p' (in Context %ls) has been destroyed while still running Behaviors!" , this , *ContextName)
```

<a id="sym-849228"></a>

## FAvaTransitionExecutor::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 45 · function

```
void FAvaTransitionExecutor::Setup()
```

AST · строки 45–152

```
48 Вызывает ForEachInstance( [this](FAvaTransitionBehaviorInstance& InInstance) { InInstance.SetLogContext(ContextName); InInstance.Setup(); })
55 Вызывает DetermineTickWorld()
57 Операция — struct FLayerInfo { // Enter Instances found for a given Layer TArray<int32, TInlineAllocator<1>> EnterInstances; // Exit Instances found for a given Layer TArray<int32, TInlineAllocator<1>> ExitInstances; // The accumulated Transition Type for a given Layer (e.g. combinations could be In, Out or In | Out) EAvaTransitionType TransitionType; FAvaTagHandle TransitionLayer; }
72 Объявляет — TMap<FAvaTag, FLayerInfo> TagLayerInfo;
75 Вызывает TagLayerInfo.Reserve(Instances.Num())
78 Перебор — for (TEnumerateRef<FAvaTransitionBehaviorInstance> Instance : EnumerateRange(Instances))
80   Перебор — for (const FAvaTag* Tag : Instance->GetTransitionLayer().GetTags())
82     Объявляет — FLayerInfo& LayerInfo = TagLayerInfo.FindOrAdd(*Tag);
83     Обновляет LayerInfo.TransitionType операцией |= с Instance->GetTransitionType()
84     Записывает в LayerInfo.TransitionLayer значение Instance->GetTransitionLayer()
86     Выбор ветви — switch (Instance->GetTransitionType())
88       Ветка EAvaTransitionType::In
89         Вызывает LayerInfo.EnterInstances.AddUnique(Instance.GetIndex())
90         Выходит из ближайшего цикла или switch — break;
92       Ветка EAvaTransitionType::Out
93         Вызывает LayerInfo.ExitInstances.AddUnique(Instance.GetIndex())
94         Выходит из ближайшего цикла или switch — break;
101 Перебор — for (const TPair<FAvaTag, FLayerInfo>& Pair : TagLayerInfo)
103   Объявляет — const FLayerInfo& LayerInfo = Pair.Value;
104   Если (LayerInfo.TransitionType == EAvaTransitionType::In && !EnumHasAnyFlags(LayerInfo.TransitionType, EAvaTransitionType::Out))
106     Объявляет — FAvaTransitionBehaviorInstance& NullInstanceCopy = Instances.Add_GetRef(NullInstance);
107     Вызывает NullInstanceCopy.SetTransitionType(EAvaTransitionType::Out)
108     Вызывает NullInstanceCopy.SetOverrideLayer(LayerInfo.TransitionLayer)
109     Вызывает NullInstanceCopy.Setup()
115 Перебор — for (const TPair<FAvaTag, FLayerInfo>& Pair : TagLayerInfo)
118   Если (!EnumHasAnyFlags(Pair.Value.TransitionType, EAvaTransitionType::In))
120     Переходит к следующей итерации — continue;
123   Перебор — for (int32 ExitInstanceIndex : Pair.Value.ExitInstances)
125     Объявляет — FAvaTransitionBehaviorInstance& ExitInstance = Instances[ExitInstanceIndex];
126     Вызывает check(ExitInstance.GetTransitionType() == EAvaTransitionType::Out)
128     Если (FAvaTransitionScene* TransitionScene = ExitInstance.GetTransitionContext().GetTransitionScene())
130       Объявляет — bool bSceneReused = false;
132       Объявляет — const IAvaTransitionBehavior* TransitionBehavior = ExitInstance.GetBehavior();
133       Если (TransitionBehavior && TransitionBehavior->GetInstancingMode() == EAvaTransitionInstancingMode::Reuse)
136         Обновляет bSceneReused операцией |= с Pair.Value.EnterInstances.ContainsByPredicate( [TransitionBehavior, &Instances = Instances](int32 InEnterInstanceIndex) { const FAvaTransitionBehaviorInstance& EnterInstance = Instances[InEnterInstanceIndex]; return EnterInstance.GetBehavior() == TransitionBehavior; })
145       Если (!bSceneReused)
147         Вызывает TransitionScene->SetFlags(EAvaTransitionSceneFlags::NeedsDiscard)
```

<a id="sym-849229"></a>

## FAvaTransitionExecutor::Setup::__anon055698320102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 50 · function

```
FAvaTransitionExecutor::Setup::__anon055698320102(FAvaTransitionBehaviorInstance& InInstance)
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [this]
51 Вызывает InInstance.SetLogContext(ContextName)
52 Вызывает InInstance.Setup()
```

<a id="sym-849230"></a>

## FAvaTransitionExecutor::Setup::__anon055698320202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 138 · function

```
FAvaTransitionExecutor::Setup::__anon055698320202(int32 InEnterInstanceIndex)
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — [TransitionBehavior, &Instances = Instances]
139 Объявляет — const FAvaTransitionBehaviorInstance& EnterInstance = Instances[InEnterInstanceIndex];
140 Возвращает EnterInstance.GetBehavior() == TransitionBehavior
```

<a id="sym-849231"></a>

## FAvaTransitionExecutor::DetermineTickWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 154 · function

```
void FAvaTransitionExecutor::DetermineTickWorld()
```

AST · строки 154–199

```
156 Вызывает WorldWeak.Reset()
158 Объявляет — TArray<UWorld*, TInlineAllocator<1>> CandidateWorlds;
161 Вызывает ForEachInstance( [&CandidateWorlds](FAvaTransitionBehaviorInstance& InInstance) { const FAvaTransitionScene* const TransitionScene = InInstance.GetTransitionContext().GetTransitionScene(); if (!TransitionScene) { return; } const ULevel* const Level = TransitionScene->GetLevel(); if (!Level) { return; } if (UWorld* const World = Level->GetWorld()) { CandidateWorlds.AddUnique(World); } })
180 Если (CandidateWorlds.IsEmpty())
182   Завершает вызов без значения
185 Если (GEngine)
187   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
189     Если (CandidateWorlds.Contains(WorldContext.World()))
191       Записывает в WorldWeak значение WorldContext.World()
192       Завершает вызов без значения
198 Записывает в WorldWeak значение CandidateWorlds[0]
```

<a id="sym-849232"></a>

## FAvaTransitionExecutor::DetermineTickWorld::__anon055698320302

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 163 · function

```
FAvaTransitionExecutor::DetermineTickWorld::__anon055698320302(FAvaTransitionBehaviorInstance& InInstance)
```

Лямбда AST · строки 163–178

```
162 Захват лямбды — [&CandidateWorlds]
164 Объявляет — const FAvaTransitionScene* const TransitionScene = InInstance.GetTransitionContext().GetTransitionScene();
165 Если (!TransitionScene)
167   Завершает вызов без значения
169 Объявляет — const ULevel* const Level = TransitionScene->GetLevel();
170 Если (!Level)
172   Завершает вызов без значения
174 Если (UWorld* const World = Level->GetWorld())
176   Вызывает CandidateWorlds.AddUnique(World)
```

<a id="sym-849233"></a>

## FAvaTransitionExecutor::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 201 · function

```
void FAvaTransitionExecutor::Start()
```

AST · строки 201–224

```
203 Если (!ensureAlways(!IsRunning()))
205   Вызывает UE_LOGF(LogAvaTransitionExecutor, Error , "Trying to start an already-running FAvaTransitionExecutor '%p' (in Context %ls)!" , this , *ContextName)
209   Завершает вызов без значения
212 Вызывает Setup()
214 Вызывает GetOnTransitionStart().Broadcast(*this)
216 Вызывает ForEachInstance( [](FAvaTransitionBehaviorInstance& InInstance) { InInstance.Start(); })
223 Вызывает ConditionallyFinishBehaviors()
```

<a id="sym-849234"></a>

## FAvaTransitionExecutor::Start::__anon055698320402

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 218 · function

```
FAvaTransitionExecutor::Start::__anon055698320402(FAvaTransitionBehaviorInstance& InInstance)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — []
219 Вызывает InInstance.Start()
```

<a id="sym-849235"></a>

## FAvaTransitionExecutor::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 226 · function

```
bool FAvaTransitionExecutor::IsRunning() const
```

AST · строки 226–233

```
228 Возвращает Instances.ContainsByPredicate( [](const FAvaTransitionBehaviorInstance& InInstance) { return InInstance.IsRunning(); })
```

<a id="sym-849236"></a>

## FAvaTransitionExecutor::IsRunning::__anon055698320502

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 230 · function

```
FAvaTransitionExecutor::IsRunning::__anon055698320502(const FAvaTransitionBehaviorInstance& InInstance)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — []
231 Возвращает InInstance.IsRunning()
```

<a id="sym-849237"></a>

## FAvaTransitionExecutor::GetBehaviorInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 235 · function

```
TArray<const FAvaTransitionBehaviorInstance * > FAvaTransitionExecutor::GetBehaviorInstances(const FAvaTransitionLayerComparator & InComparator) const
```

AST · строки 235–250

```
237 Объявляет — TArray<const FAvaTransitionBehaviorInstance*> OutInstances;
238 Вызывает OutInstances.Reserve(Instances.Num())
240 Вызывает ForEachInstance( [&OutInstances, &InComparator](const FAvaTransitionBehaviorInstance& InBehaviorInstance) { if (InComparator.Compare(InBehaviorInstance)) { OutInstances.Add(&InBehaviorInstance); } })
249 Возвращает OutInstances
```

<a id="sym-849238"></a>

## FAvaTransitionExecutor::GetBehaviorInstances::__anon055698320602

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 242 · function

```
FAvaTransitionExecutor::GetBehaviorInstances::__anon055698320602(const FAvaTransitionBehaviorInstance& InBehaviorInstance)
```

Лямбда AST · строки 242–247

```
241 Захват лямбды — [&OutInstances, &InComparator]
243 Если (InComparator.Compare(InBehaviorInstance))
245   Вызывает OutInstances.Add(&InBehaviorInstance)
```

<a id="sym-849239"></a>

## FAvaTransitionExecutor::ForEachBehaviorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 252 · function

```
void FAvaTransitionExecutor::ForEachBehaviorInstance(TFunctionRef<void (const FAvaTransitionBehaviorInstance &)> InCallable) const
```

Передаёт управление ForEachInstance с аргументами InCallable. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает ForEachInstance(InCallable)
```

<a id="sym-849240"></a>

## FAvaTransitionExecutor::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 257 · function

```
void FAvaTransitionExecutor::Stop()
```

AST · строки 257–267

```
259 Вызывает ForEachInstance( [](FAvaTransitionBehaviorInstance& InInstance) { InInstance.Stop(); })
265 Вызывает ensureAlways(!IsRunning())
266 Вызывает ConditionallyFinishBehaviors()
```

<a id="sym-849241"></a>

## FAvaTransitionExecutor::Stop::__anon055698320702

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 261 · function

```
FAvaTransitionExecutor::Stop::__anon055698320702(FAvaTransitionBehaviorInstance& InInstance)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — []
262 Вызывает InInstance.Stop()
```

<a id="sym-849242"></a>

## FAvaTransitionExecutor::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 269 · function

```
TStatId FAvaTransitionExecutor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAvaTransitionExecutor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAvaTransitionExecutor, STATGROUP_Tickables)
```

<a id="sym-849243"></a>

## FAvaTransitionExecutor::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 274 · function

```
void FAvaTransitionExecutor::Tick(float InDeltaSeconds)
```

AST · строки 274–283

```
276 Вызывает ForEachInstance( [InDeltaSeconds](FAvaTransitionBehaviorInstance& InInstance) { InInstance.Tick(InDeltaSeconds); })
282 Вызывает ConditionallyFinishBehaviors()
```

<a id="sym-849244"></a>

## FAvaTransitionExecutor::Tick::__anon055698320802

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 278 · function

```
FAvaTransitionExecutor::Tick::__anon055698320802(FAvaTransitionBehaviorInstance& InInstance)
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [InDeltaSeconds]
279 Вызывает InInstance.Tick(InDeltaSeconds)
```

<a id="sym-849245"></a>

## FAvaTransitionExecutor::IsTickable

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 285 · function

```
bool FAvaTransitionExecutor::IsTickable() const
```

Возвращает результат IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает IsRunning()
```

<a id="sym-849246"></a>

## FAvaTransitionExecutor::GetTickableGameObjectWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 290 · function

```
UWorld * FAvaTransitionExecutor::GetTickableGameObjectWorld() const
```

Возвращает результат WorldWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает WorldWeak.Get()
```

<a id="sym-849247"></a>

## FAvaTransitionExecutor::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 295 · function

```
FString FAvaTransitionExecutor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAvaTransitionExecutor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает TEXT("FAvaTransitionExecutor")
```

<a id="sym-849248"></a>

## FAvaTransitionExecutor::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 300 · function

```
void FAvaTransitionExecutor::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 300–307

```
302 Вызывает ForEachInstance( [&InCollector](FAvaTransitionBehaviorInstance& InInstance) { InInstance.AddReferencedObjects(InCollector); })
```

<a id="sym-849249"></a>

## FAvaTransitionExecutor::AddReferencedObjects::__anon055698320902

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 304 · function

```
FAvaTransitionExecutor::AddReferencedObjects::__anon055698320902(FAvaTransitionBehaviorInstance& InInstance)
```

Лямбда AST · строки 304–306

```
303 Захват лямбды — [&InCollector]
305 Вызывает InInstance.AddReferencedObjects(InCollector)
```

<a id="sym-849250"></a>

## FAvaTransitionExecutor::ForEachInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 309 · function

```
void FAvaTransitionExecutor::ForEachInstance(TFunctionRef<void (FAvaTransitionBehaviorInstance &)> InFunc)
```

AST · строки 309–315

```
311 Перебор — for (FAvaTransitionBehaviorInstance& Instance : Instances)
313   Вызывает InFunc(Instance)
```

<a id="sym-849251"></a>

## FAvaTransitionExecutor::ForEachInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 317 · function

```
void FAvaTransitionExecutor::ForEachInstance(TFunctionRef<void (const FAvaTransitionBehaviorInstance &)> InFunc) const
```

AST · строки 317–323

```
319 Перебор — for (const FAvaTransitionBehaviorInstance& Instance : Instances)
321   Вызывает InFunc(Instance)
```

<a id="sym-849252"></a>

## FAvaTransitionExecutor::ConditionallyFinishBehaviors

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.cpp, строка 325 · function

```
void FAvaTransitionExecutor::ConditionallyFinishBehaviors()
```

AST · строки 325–331

```
327 Если (!IsRunning())
329   Вызывает OnFinished.ExecuteIfBound()
```

<a id="sym-849253"></a>

## FAvaTransitionExecutor::FAvaTransitionExecutor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 22 · prototype

```
FAvaTransitionExecutor::FAvaTransitionExecutor(FAvaTransitionExecutorBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-0850.md#sym-849226)

<a id="sym-849254"></a>

## FAvaTransitionExecutor::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 26 · prototype

```
bool FAvaTransitionExecutor::IsRunning() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849235)

<a id="sym-849255"></a>

## FAvaTransitionExecutor::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 29 · prototype

```
void FAvaTransitionExecutor::Setup()
```

[Разбор связанной реализации](symbols-0850.md#sym-849228)

<a id="sym-849256"></a>

## FAvaTransitionExecutor::DetermineTickWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 32 · prototype

```
void FAvaTransitionExecutor::DetermineTickWorld()
```

[Разбор связанной реализации](symbols-0850.md#sym-849231)

Комментарий исходника

```
Gets the world to tick with from the behavior instances
```

<a id="sym-849257"></a>

## FAvaTransitionExecutor::GetBehaviorInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 35 · prototype

```
TArray<const FAvaTransitionBehaviorInstance * > FAvaTransitionExecutor::GetBehaviorInstances(const FAvaTransitionLayerComparator & InComparator) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849237)

Комментарий исходника

```
~ Begin IAvaTransitionExecutor
```

<a id="sym-849258"></a>

## FAvaTransitionExecutor::ForEachBehaviorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 36 · prototype

```
void FAvaTransitionExecutor::ForEachBehaviorInstance(TFunctionRef<void (const FAvaTransitionBehaviorInstance &)> InCallable) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849239)

<a id="sym-849259"></a>

## FAvaTransitionExecutor::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 37 · prototype

```
void FAvaTransitionExecutor::Start()
```

[Разбор связанной реализации](symbols-0850.md#sym-849233)

<a id="sym-849260"></a>

## FAvaTransitionExecutor::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 38 · prototype

```
void FAvaTransitionExecutor::Stop()
```

[Разбор связанной реализации](symbols-0850.md#sym-849240)

<a id="sym-849261"></a>

## FAvaTransitionExecutor::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 42 · prototype

```
TStatId FAvaTransitionExecutor::GetStatId() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849242)

Комментарий исходника

```
~ Begin FTickableGameObject
```

<a id="sym-849262"></a>

## FAvaTransitionExecutor::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 43 · prototype

```
void FAvaTransitionExecutor::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0850.md#sym-849243)

<a id="sym-849263"></a>

## FAvaTransitionExecutor::IsTickable

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 44 · prototype

```
bool FAvaTransitionExecutor::IsTickable() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849245)

<a id="sym-849264"></a>

## FAvaTransitionExecutor::IsTickableInEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 45 · function

```
bool FAvaTransitionExecutor::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-849265"></a>

## FAvaTransitionExecutor::GetTickableTickType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 46 · function

```
ETickableTickType FAvaTransitionExecutor::GetTickableTickType() const
```

AST · строки 46–46

```
46 Возвращает ETickableTickType::Conditional
```

<a id="sym-849266"></a>

## FAvaTransitionExecutor::GetTickableGameObjectWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 47 · prototype

```
UWorld * FAvaTransitionExecutor::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849246)

<a id="sym-849267"></a>

## FAvaTransitionExecutor::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 51 · prototype

```
FString FAvaTransitionExecutor::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849247)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-849268"></a>

## FAvaTransitionExecutor::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 52 · prototype

```
void FAvaTransitionExecutor::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0850.md#sym-849248)

<a id="sym-849269"></a>

## FAvaTransitionExecutor::ForEachInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 56 · prototype

```
void FAvaTransitionExecutor::ForEachInstance(TFunctionRef<void (FAvaTransitionBehaviorInstance &)> InFunc)
```

[Разбор связанной реализации](symbols-0850.md#sym-849250)

<a id="sym-849270"></a>

## FAvaTransitionExecutor::ForEachInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 57 · prototype

```
void FAvaTransitionExecutor::ForEachInstance(TFunctionRef<void (const FAvaTransitionBehaviorInstance &)> InFunc) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849251)

<a id="sym-849271"></a>

## FAvaTransitionExecutor::ConditionallyFinishBehaviors

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutor.h, строка 59 · prototype

```
void FAvaTransitionExecutor::ConditionallyFinishBehaviors()
```

[Разбор связанной реализации](symbols-0850.md#sym-849252)

<a id="sym-849272"></a>

## FAvaTransitionExecutorBuilder::FAvaTransitionExecutorBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutorBuilder.cpp, строка 9 · function

```
FAvaTransitionExecutorBuilder::FAvaTransitionExecutorBuilder()
```

AST · строки 9–14

```
10 Инициализирует — : NullInstance(FAvaTransitionBehaviorInstance() .SetBehavior(nullptr) .CreateScene<FAvaTransitionScene>({}))
13 Пустое тело функции.
```

<a id="sym-849273"></a>

## FAvaTransitionExecutorBuilder::SetContextName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutorBuilder.cpp, строка 16 · function

```
FAvaTransitionExecutorBuilder & FAvaTransitionExecutorBuilder::SetContextName(const FString & InContextName)
```

Границы Ctags · строки 16–20

```
18 Записывает в ContextName значение InContextName
19 Возвращает *this
```

<a id="sym-849274"></a>

## FAvaTransitionExecutorBuilder::AddEnterInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutorBuilder.cpp, строка 22 · function

```
FAvaTransitionExecutorBuilder & FAvaTransitionExecutorBuilder::AddEnterInstance(FAvaTransitionBehaviorInstance & InInstance)
```

Границы Ctags · строки 22–27

```
24 Вызывает InInstance.SetTransitionType(EAvaTransitionType::In)
25 Вызывает EnterInstances.Add(InInstance)
26 Возвращает *this
```

<a id="sym-849275"></a>

## FAvaTransitionExecutorBuilder::AddExitInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutorBuilder.cpp, строка 29 · function

```
FAvaTransitionExecutorBuilder & FAvaTransitionExecutorBuilder::AddExitInstance(FAvaTransitionBehaviorInstance & InInstance)
```

Границы Ctags · строки 29–34

```
31 Вызывает InInstance.SetTransitionType(EAvaTransitionType::Out)
32 Вызывает ExitInstances.Add(InInstance)
33 Возвращает *this
```

<a id="sym-849276"></a>

## FAvaTransitionExecutorBuilder::SetNullInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutorBuilder.cpp, строка 36 · function

```
FAvaTransitionExecutorBuilder & FAvaTransitionExecutorBuilder::SetNullInstance(FAvaTransitionBehaviorInstance & InInstance)
```

Границы Ctags · строки 36–40

```
38 Записывает в NullInstance значение InInstance
39 Возвращает *this
```

<a id="sym-849277"></a>

## FAvaTransitionExecutorBuilder::SetOnFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutorBuilder.cpp, строка 42 · function

```
FAvaTransitionExecutorBuilder & FAvaTransitionExecutorBuilder::SetOnFinished(FSimpleDelegate InDelegate)
```

Границы Ctags · строки 42–46

```
44 Записывает в OnFinished значение InDelegate
45 Возвращает *this
```

<a id="sym-849278"></a>

## FAvaTransitionExecutorBuilder::Build

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Execution/AvaTransitionExecutorBuilder.cpp, строка 48 · function

```
TSharedRef<IAvaTransitionExecutor> FAvaTransitionExecutorBuilder::Build(UAvaTransitionSubsystem & InTransitionSubsystem)
```

AST · строки 48–53

```
50 Объявляет — TSharedRef<FAvaTransitionExecutor> Executor = MakeShared<FAvaTransitionExecutor>(*this);
51 Вызывает InTransitionSubsystem.RegisterTransitionExecutor(Executor)
52 Возвращает Executor
```

<a id="sym-849279"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaTransitionPreview,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-849280"></a>

## AAvaTransitionPreviewManager::AAvaTransitionPreviewManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 24 · function

```
AAvaTransitionPreviewManager::AAvaTransitionPreviewManager()
```

AST · строки 24–30

```
26 Если (!IsTemplate())
28   Вызывает FLevelStreamingDelegates::OnLevelStreamingStateChanged.AddUObject(this, &AAvaTransitionPreviewManager::OnLevelStreamingStateChanged)
```

<a id="sym-849281"></a>

## AAvaTransitionPreviewManager::TakeNext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 32 · function

```
void AAvaTransitionPreviewManager::TakeNext()
```

AST · строки 32–78

```
35 Если (bTransitionInProgress)
37   Завершает вызов без значения
40 Записывает в bTransitionInProgress значение true
43 Если (NextLevelAsset.IsNull())
45   Записывает в NextLevelState.LevelStreaming значение nullptr
46   Вызывает StartTransition()
47   Завершает вызов без значения
51 Если (bReuseLevel && TryReuseLevel())
53   Вызывает StartTransition()
54   Завершает вызов без значения
57 Объявляет — ULevelStreamingDynamic::FLoadLevelInstanceParams LevelInstanceParams = MakeLevelInstanceParams();
59 Объявляет — constexpr bool bInitiallyVisible = false;
61 Записывает в LevelInstanceParams.bLoadAsTempPackage значение true
62 Записывает в LevelInstanceParams.bInitiallyVisible значение bInitiallyVisible
64 Объявляет — bool bSuccess = false;
65 Записывает в NextLevelState.LevelStreaming значение ULevelStreamingDynamic::LoadLevelInstance(LevelInstanceParams, bSuccess)
67 Если (!bSuccess || !NextLevelState.LevelStreaming)
69   Вызывает UE_LOGF(LogAvaTransitionPreview, Error , "[%ls]: Failed to load level instance `%ls`." , *GetPathNameSafe(this) , *NextLevelAsset.ToString())
73   Завершает вызов без значения
76 Вызывает NextLevelState.LevelStreaming->SetShouldBeLoaded(true)
77 Вызывает NextLevelState.LevelStreaming->SetShouldBeVisible(bInitiallyVisible)
```

<a id="sym-849282"></a>

## AAvaTransitionPreviewManager::TakeOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 80 · function

```
void AAvaTransitionPreviewManager::TakeOut()
```

AST · строки 80–114

```
82 Если (bTransitionInProgress)
84   Завершает вызов без значения
87 Объявляет — const FAvaTransitionPreviewLevelState* ExistingLevelState = FindExistingLevelStateForNextLevel();
88 Объявляет — UAvaTransitionSubsystem* TransitionSubsystem = GetTransitionSubsystem();
90 Если (!TransitionSubsystem || !ExistingLevelState || !ExistingLevelState->LevelStreaming)
92   Завершает вызов без значения
95 Объявляет — IAvaTransitionBehavior* TransitionBehavior = GetBehavior(ExistingLevelState->LevelStreaming, *TransitionSubsystem);
96 Если (!TransitionBehavior)
98   Завершает вызов без значения
101 Записывает в bTransitionInProgress значение true
102 Записывает в NextLevelState.LevelStreaming значение nullptr
103 Записывает в NextLevelState.bEnableOverrideTransitionLayer значение true
104 Записывает в NextLevelState.OverrideTransitionLayer значение TransitionBehavior->GetTransitionLayer()
106 Если (UAvaTransitionTree* TransitionTree = TransitionBehavior->GetTransitionTree())
108   Вызывает StartTransition()
110 Иначе
112   Вызывает OnTransitionEnded()
```

<a id="sym-849283"></a>

## AAvaTransitionPreviewManager::TransitionStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 116 · function

```
void AAvaTransitionPreviewManager::TransitionStop()
```

AST · строки 116–129

```
118 Если (TransitionExecutor.IsValid())
120   Вызывает TransitionExecutor->Stop()
123 Если (!ensureAlways(!bTransitionInProgress))
125   Вызывает UE_LOGF(LogAvaTransitionPreview, Error , "Transition Executor %ls, but transition is marked as still in progress!" , TransitionExecutor.IsValid() ? TEXT("was stopped") : TEXT("is invalid"))
```

<a id="sym-849284"></a>

## AAvaTransitionPreviewManager::MakeLevelInstanceParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 131 · function

```
ULevelStreamingDynamic::FLoadLevelInstanceParams AAvaTransitionPreviewManager::MakeLevelInstanceParams() const
```

AST · строки 131–136

```
133 Возвращает ULevelStreamingDynamic::FLoadLevelInstanceParams(GetWorld() , NextLevelAsset.GetLongPackageName() , FTransform::Identity)
```

<a id="sym-849285"></a>

## AAvaTransitionPreviewManager::FindExistingLevelStateForNextLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 138 · function

```
const FAvaTransitionPreviewLevelState * AAvaTransitionPreviewManager::FindExistingLevelStateForNextLevel() const
```

AST · строки 138–158

```
140 Объявляет — ULevelStreamingDynamic::FLoadLevelInstanceParams LevelInstanceParams = MakeLevelInstanceParams();
142 Объявляет — FString ShortPackageName = FPackageName::GetShortName(LevelInstanceParams.LongPackageName);
143 Если (ShortPackageName.StartsWith(LevelInstanceParams.World->StreamingLevelsPrefix))
145   Вызывает ShortPackageName.RightChopInline(LevelInstanceParams.World->StreamingLevelsPrefix.Len(), EAllowShrinking::No)
148 Объявляет — const FName PackageName = *(FPackageName::GetLongPackagePath(LevelInstanceParams.LongPackageName) + TEXT("/") + ShortPackageName);
152 Возвращает LevelStates.FindByPredicate( [PackageName](const FAvaTransitionPreviewLevelState& InState) { return InState.LevelStreaming && InState.LevelStreaming->PackageNameToLoad == PackageName; })
```

<a id="sym-849286"></a>

## AAvaTransitionPreviewManager::FindExistingLevelStateForNextLevel::__anone1ce7f4e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 154 · function

```
AAvaTransitionPreviewManager::FindExistingLevelStateForNextLevel::__anone1ce7f4e0102(const FAvaTransitionPreviewLevelState& InState)
```

Лямбда AST · строки 154–157

```
153 Захват лямбды — [PackageName]
155 Возвращает InState.LevelStreaming && InState.LevelStreaming->PackageNameToLoad == PackageName
```

<a id="sym-849287"></a>

## AAvaTransitionPreviewManager::TryReuseLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 160 · function

```
bool AAvaTransitionPreviewManager::TryReuseLevel()
```

AST · строки 160–171

```
162 Если (const FAvaTransitionPreviewLevelState* FoundLevelState = FindExistingLevelStateForNextLevel())
167   Записывает в NextLevelState.LevelStreaming значение FoundLevelState->LevelStreaming
168   Возвращает true
170 Возвращает false
```

<a id="sym-849288"></a>

## AAvaTransitionPreviewManager::GetBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 173 · function

```
IAvaTransitionBehavior * AAvaTransitionPreviewManager::GetBehavior(ULevelStreaming * InLevelStreaming,const UAvaTransitionSubsystem & InTransitionSubsystem)
```

AST · строки 173–186

```
175 Если (!InLevelStreaming)
177   Возвращает nullptr
180 Если (ULevel* const Level = InLevelStreaming->GetLoadedLevel())
182   Возвращает InTransitionSubsystem.GetTransitionBehavior(Level)
185 Возвращает nullptr
```

<a id="sym-849289"></a>

## AAvaTransitionPreviewManager::GetTransitionSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 188 · function

```
UAvaTransitionSubsystem * AAvaTransitionPreviewManager::GetTransitionSubsystem() const
```

AST · строки 188–195

```
190 Если (UWorld* const World = GetWorld())
192   Возвращает World->GetSubsystem<UAvaTransitionSubsystem>()
194 Возвращает nullptr
```

<a id="sym-849290"></a>

## AAvaTransitionPreviewManager::StartTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 197 · function

```
void AAvaTransitionPreviewManager::StartTransition()
```

AST · строки 197–229

```
199 Объявляет — UAvaTransitionSubsystem* const TransitionSubsystem = GetTransitionSubsystem();
200 Если (!TransitionSubsystem)
202   Завершает вызов без значения
206 Записывает в NextLevelState.bShouldUnload значение false
208 Объявляет — FAvaTransitionExecutorBuilder ExecutorBuilder;
211 Вызывает ExecutorBuilder.AddEnterInstance(FAvaTransitionBehaviorInstance() .SetBehavior(GetBehavior(NextLevelState.LevelStreaming, *TransitionSubsystem)) .CreateScene<FAvaTransitionPreviewScene>(this, &NextLevelState))
216 Перебор — for (FAvaTransitionPreviewLevelState& State : LevelStates)
218   Вызывает ExecutorBuilder.AddExitInstance(FAvaTransitionBehaviorInstance() .SetBehavior(GetBehavior(State.LevelStreaming, *TransitionSubsystem)) .CreateScene<FAvaTransitionPreviewScene>(this, &State))
223 Записывает в TransitionExecutor значение ExecutorBuilder .SetContextName(GetFullName()) .SetOnFinished(FSimpleDelegate::CreateUObject(this, &AAvaTransitionPreviewManager::OnTransitionEnded)) .Build(*TransitionSubsystem)
228 Вызывает TransitionExecutor->Start()
```

<a id="sym-849291"></a>

## AAvaTransitionPreviewManager::OnTransitionEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 231 · function

```
void AAvaTransitionPreviewManager::OnTransitionEnded()
```

AST · строки 231–251

```
233 Если (!bTransitionInProgress)
235   Завершает вызов без значения
238 Вызывает UnloadDiscardedLevels()
240 Вызывает LevelStates.Add(NextLevelState)
243 Записывает в NextLevelState.LevelStreaming значение nullptr
244 Записывает в NextLevelState.bEnableOverrideTransitionLayer значение false
245 Записывает в NextLevelState.OverrideTransitionLayer значение FAvaTagHandle()
246 Записывает в NextLevelState.bShouldUnload значение false
248 Записывает в bTransitionInProgress значение false
250 Вызывает TransitionExecutor.Reset()
```

<a id="sym-849292"></a>

## AAvaTransitionPreviewManager::OnLevelStreamingStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 253 · function

```
void AAvaTransitionPreviewManager::OnLevelStreamingStateChanged(UWorld * InWorld,const ULevelStreaming * InLevelStreaming,ULevel * InLevelIfLoaded,ELevelStreamingState InPreviousState,ELevelStreamingState InNewState)
```

AST · строки 253–288

```
260 Если (NextLevelState.LevelStreaming != InLevelStreaming)
262   Завершает вызов без значения
265 Выбор ветви — switch (InNewState)
267   Ветка ELevelStreamingState::FailedToLoad
268     Вызывает UE_LOGF(LogAvaTransitionPreview, Error , "Level \"%ls\" failed to load." , *InLevelStreaming->PackageNameToLoad.ToString())
271     Выходит из ближайшего цикла или switch — break;
273   Ветка ELevelStreamingState::LoadedNotVisible
274     Если (!NextLevelState.LevelStreaming->GetShouldBeVisibleFlag())
276       Вызывает NextLevelState.LevelStreaming->SetShouldBeVisible(true)
278     Выходит из ближайшего цикла или switch — break;
280   Ветка ELevelStreamingState::LoadedVisible
282     Вызывает StartTransition()
283     Выходит из ближайшего цикла или switch — break;
285   Ветка default
286     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-849293"></a>

## AAvaTransitionPreviewManager::UnloadDiscardedLevels

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 290 · function

```
void AAvaTransitionPreviewManager::UnloadDiscardedLevels()
```

AST · строки 290–317

```
293 Объявляет — TArray<ULevelStreaming*> InstancesToUnload;
294 Вызывает InstancesToUnload.Reserve(LevelStates.Num())
296 Цикл — for (TArray<FAvaTransitionPreviewLevelState>::TIterator Iter(LevelStates); Iter; ++Iter)
299   Если (!Iter->bShouldUnload)
301     Переходит к следующей итерации — continue;
306   Если (Iter->LevelStreaming == NextLevelState.LevelStreaming && !NextLevelState.bShouldUnload)
308     Вызывает Iter.RemoveCurrent()
309     Переходит к следующей итерации — continue;
312   Вызывает InstancesToUnload.Add(Iter->LevelStreaming)
313   Вызывает Iter.RemoveCurrent()
316 Вызывает UnloadLevelStreamingInstances(InstancesToUnload)
```

<a id="sym-849294"></a>

## AAvaTransitionPreviewManager::UnloadLevelStreamingInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 319 · function

```
void AAvaTransitionPreviewManager::UnloadLevelStreamingInstances(TConstArrayView<ULevelStreaming * > InInstancesToUnload)
```

AST с фрагментами · строки 319–383

```
321 Если (InInstancesToUnload.IsEmpty())
323   Завершает вызов без значения
326 Объявляет — UWorld* const World = GetWorld();
327 Если (!World)
329   Завершает вызов без значения
332 Если (World->IsGameWorld())
334   Перебор — for (ULevelStreaming* LevelStreaming : InInstancesToUnload)
336     Если (LevelStreaming)
338       Вызывает LevelStreaming->SetShouldBeLoaded(false)
339       Вызывает LevelStreaming->SetShouldBeVisible(false)
340       Вызывает LevelStreaming->SetIsRequestingUnloadAndRemoval(true)
344 Ветка препроцессора — #if WITH_EDITOR
345   Операция — else { TArray<TWeakObjectPtr<ULevel>> LevelsToUnloadWeak
348   Вызывает LevelsToUnloadWeak.Reserve(InInstancesToUnload.Num())
349   Перебор — for (ULevelStreaming* InstanceToUnload : InInstancesToUnload)
351     Если (InstanceToUnload)
353       Вызывает LevelsToUnloadWeak.Add(InstanceToUnload->GetLoadedLevel())
357   Если (LevelsToUnloadWeak.IsEmpty())
359     Завершает вызов без значения
362   Объявляет — bool bResetTransactionBuffer = ShouldResetTransactionBuffer(InInstancesToUnload);
364   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [LevelsToUnloadWeak, bResetTransactionBuffer](float)->bool { TArray<ULevel*> LevelsToUnload; LevelsToUnload.Reserve(LevelsToUnloadWeak.Num()); for (const TWeakObjectPtr<ULevel>& LevelWeak : LevelsToUnloadWeak) { if (ULevel* Level = LevelWeak.Get()) { LevelsToUnload.Add(Level); } } // No need to clear the whole editor selection since actor of this level will be removed from the selection by: UEditorEngine::OnLevelRemovedFromWorld UEditorLevelUtils::RemoveLevelsFromWorld(LevelsToUnload, /*bClearSelection*/false, bResetTransactionBuffer); return false; }))
381   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-849295"></a>

## AAvaTransitionPreviewManager::UnloadLevelStreamingInstances::__anone1ce7f4e0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 366 · function

```
bool AAvaTransitionPreviewManager::UnloadLevelStreamingInstances::__anone1ce7f4e0202(float)
```

Лямбда AST · строки 366–380

```
365 Захват лямбды — [LevelsToUnloadWeak, bResetTransactionBuffer]
367 Объявляет — TArray<ULevel*> LevelsToUnload;
368 Вызывает LevelsToUnload.Reserve(LevelsToUnloadWeak.Num())
369 Перебор — for (const TWeakObjectPtr<ULevel>& LevelWeak : LevelsToUnloadWeak)
371   Если (ULevel* Level = LevelWeak.Get())
373     Вызывает LevelsToUnload.Add(Level)
378 Вызывает UEditorLevelUtils::RemoveLevelsFromWorld(LevelsToUnload, /*bClearSelection*/false, bResetTransactionBuffer)
379 Возвращает false
```

<a id="sym-849296"></a>

## AAvaTransitionPreviewManager::ShouldResetTransactionBuffer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 386 · function

```
bool AAvaTransitionPreviewManager::ShouldResetTransactionBuffer(TConstArrayView<ULevelStreaming * > InInstancesToUnload) const
```

AST · строки 386–429

```
388 Перебор — for (ULevelStreaming* InstanceToUnload : InInstancesToUnload)
390   Если (!InstanceToUnload)
392     Переходит к следующей итерации — continue;
395   Объявляет — ULevel* Level = InstanceToUnload->GetLoadedLevel();
396   Если (!Level)
398     Переходит к следующей итерации — continue;
402   Объявляет — UWorld* OuterWorld = Level->GetTypedOuter<UWorld>();
404   Объявляет — bool bResetTransactionBuffer = false;
406   Вызывает ForEachObjectWithOuterBreakable(OuterWorld, [&bResetTransactionBuffer](UObject* InObject) { if (InObject && InObject->HasAnyFlags(RF_Transactional)) { bResetTransactionBuffer = true; UE_LOGF(LogAvaTransitionPreview , Warning , "Found RF_Transactional object '%ls' while unloading Level Instance." , *InObject->GetPathName()); return false; } return true; } , EGetObjectsFlags::IncludeNestedObjects)
422   Если (bResetTransactionBuffer)
424     Возвращает true
428 Возвращает false
```

<a id="sym-849297"></a>

## AAvaTransitionPreviewManager::ShouldResetTransactionBuffer::__anone1ce7f4e0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.cpp, строка 408 · function

```
AAvaTransitionPreviewManager::ShouldResetTransactionBuffer::__anone1ce7f4e0302(UObject* InObject)
```

Лямбда AST · строки 408–419

```
407 Захват лямбды — [&bResetTransactionBuffer]
409 Если (InObject && InObject->HasAnyFlags(RF_Transactional))
411   Записывает в bResetTransactionBuffer значение true
412   Вызывает UE_LOGF(LogAvaTransitionPreview , Warning , "Found RF_Transactional object '%ls' while unloading Level Instance." , *InObject->GetPathName())
416   Возвращает false
418 Возвращает true
```

<a id="sym-849298"></a>

## AAvaTransitionPreviewManager::AAvaTransitionPreviewManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 30 · prototype

```
AAvaTransitionPreviewManager::AAvaTransitionPreviewManager()
```

[Разбор связанной реализации](symbols-0850.md#sym-849280)

<a id="sym-849299"></a>

## AAvaTransitionPreviewManager::TakeNext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 33 · prototype

```
void AAvaTransitionPreviewManager::TakeNext()
```

[Разбор связанной реализации](symbols-0850.md#sym-849281)

<a id="sym-849300"></a>

## AAvaTransitionPreviewManager::TakeOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 36 · prototype

```
void AAvaTransitionPreviewManager::TakeOut()
```

[Разбор связанной реализации](symbols-0850.md#sym-849282)

<a id="sym-849301"></a>

## AAvaTransitionPreviewManager::TransitionStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 39 · prototype

```
void AAvaTransitionPreviewManager::TransitionStop()
```

[Разбор связанной реализации](symbols-0850.md#sym-849283)

<a id="sym-849302"></a>

## AAvaTransitionPreviewManager::MakeLevelInstanceParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 42 · prototype

```
ULevelStreamingDynamic::FLoadLevelInstanceParams AAvaTransitionPreviewManager::MakeLevelInstanceParams() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849284)

<a id="sym-849303"></a>

## AAvaTransitionPreviewManager::FindExistingLevelStateForNextLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 44 · prototype

```
const FAvaTransitionPreviewLevelState * AAvaTransitionPreviewManager::FindExistingLevelStateForNextLevel() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849285)

<a id="sym-849304"></a>

## AAvaTransitionPreviewManager::TryReuseLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 46 · prototype

```
bool AAvaTransitionPreviewManager::TryReuseLevel()
```

[Разбор связанной реализации](symbols-0850.md#sym-849287)

<a id="sym-849305"></a>

## AAvaTransitionPreviewManager::GetBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 48 · prototype

```
IAvaTransitionBehavior * AAvaTransitionPreviewManager::GetBehavior(ULevelStreaming * InLevelStreaming,const UAvaTransitionSubsystem & InTransitionSubsystem)
```

[Разбор связанной реализации](symbols-0850.md#sym-849288)

<a id="sym-849306"></a>

## AAvaTransitionPreviewManager::GetTransitionSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 50 · prototype

```
UAvaTransitionSubsystem * AAvaTransitionPreviewManager::GetTransitionSubsystem() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849289)

<a id="sym-849307"></a>

## AAvaTransitionPreviewManager::StartTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 52 · prototype

```
void AAvaTransitionPreviewManager::StartTransition()
```

[Разбор связанной реализации](symbols-0850.md#sym-849290)

<a id="sym-849308"></a>

## AAvaTransitionPreviewManager::OnTransitionEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 54 · prototype

```
void AAvaTransitionPreviewManager::OnTransitionEnded()
```

[Разбор связанной реализации](symbols-0850.md#sym-849291)

<a id="sym-849309"></a>

## AAvaTransitionPreviewManager::OnLevelStreamingStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 56 · prototype

```
void AAvaTransitionPreviewManager::OnLevelStreamingStateChanged(UWorld * InWorld,const ULevelStreaming * InLevelStreaming,ULevel * InLevelIfLoaded,ELevelStreamingState InPreviousState,ELevelStreamingState InNewState)
```

[Разбор связанной реализации](symbols-0850.md#sym-849292)

<a id="sym-849310"></a>

## AAvaTransitionPreviewManager::UnloadDiscardedLevels

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 62 · prototype

```
void AAvaTransitionPreviewManager::UnloadDiscardedLevels()
```

[Разбор связанной реализации](symbols-0850.md#sym-849293)

<a id="sym-849311"></a>

## AAvaTransitionPreviewManager::UnloadLevelStreamingInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 64 · prototype

```
void AAvaTransitionPreviewManager::UnloadLevelStreamingInstances(TConstArrayView<ULevelStreaming * > InInstancesToUnload)
```

[Разбор связанной реализации](symbols-0850.md#sym-849294)

<a id="sym-849312"></a>

## AAvaTransitionPreviewManager::ShouldResetTransactionBuffer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewManager.h, строка 67 · prototype

```
bool AAvaTransitionPreviewManager::ShouldResetTransactionBuffer(TConstArrayView<ULevelStreaming * > InInstancesToUnload) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849296)

<a id="sym-849313"></a>

## FAvaTransitionPreviewScene::FAvaTransitionPreviewScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.cpp, строка 7 · function

```
FAvaTransitionPreviewScene::FAvaTransitionPreviewScene(FAvaTransitionPreviewLevelState * InLevelState)
```

AST · строки 7–14

```
8 Инициализирует — : FAvaTransitionScene(InLevelState)
10 Если (InLevelState && InLevelState->bEnableOverrideTransitionLayer)
12   Записывает в OverrideTransitionLayer значение InLevelState->OverrideTransitionLayer
```

<a id="sym-849314"></a>

## FAvaTransitionPreviewScene::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.cpp, строка 16 · function

```
EAvaTransitionComparisonResult FAvaTransitionPreviewScene::Compare(const FAvaTransitionScene & InOther) const
```

AST · строки 16–29

```
18 Объявляет — const FAvaTransitionPreviewLevelState& LevelState = GetDataView().Get<FAvaTransitionPreviewLevelState>();
19 Объявляет — const FAvaTransitionPreviewLevelState* OtherLevelState = InOther.GetDataView().GetPtr<FAvaTransitionPreviewLevelState>();
21 Если (!OtherLevelState || !LevelState.LevelStreaming || !OtherLevelState->LevelStreaming)
23   Возвращает EAvaTransitionComparisonResult::None
26 Возвращает LevelState.LevelStreaming->PackageNameToLoad == OtherLevelState->LevelStreaming->PackageNameToLoad ? EAvaTransitionComparisonResult::Same : EAvaTransitionComparisonResult::Different
```

<a id="sym-849315"></a>

## FAvaTransitionPreviewScene::GetLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.cpp, строка 31 · function

```
ULevel * FAvaTransitionPreviewScene::GetLevel() const
```

AST · строки 31–36

```
33 Объявляет — const FAvaTransitionPreviewLevelState& LevelState = GetDataView().Get<FAvaTransitionPreviewLevelState>();
35 Возвращает LevelState.LevelStreaming ? LevelState.LevelStreaming->GetLoadedLevel() : nullptr
```

<a id="sym-849316"></a>

## FAvaTransitionPreviewScene::GetOverrideTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.cpp, строка 38 · function

```
void FAvaTransitionPreviewScene::GetOverrideTransitionLayer(FAvaTagHandle & OutTransitionLayer) const
```

AST · строки 38–44

```
40 Если (OverrideTransitionLayer.IsSet())
42   Записывает в OutTransitionLayer значение *OverrideTransitionLayer
```

<a id="sym-849317"></a>

## FAvaTransitionPreviewScene::OnFlagsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.cpp, строка 46 · function

```
void FAvaTransitionPreviewScene::OnFlagsChanged()
```

AST · строки 46–52

```
48 Объявляет — FAvaTransitionPreviewLevelState& LevelState = GetDataView().GetMutable<FAvaTransitionPreviewLevelState>();
51 Записывает в LevelState.bShouldUnload значение HasAnyFlags(EAvaTransitionSceneFlags::NeedsDiscard)
```

<a id="sym-849318"></a>

## FAvaTransitionPreviewScene::FAvaTransitionPreviewScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.h, строка 20 · prototype

```
FAvaTransitionPreviewScene::FAvaTransitionPreviewScene()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-849319"></a>

## FAvaTransitionPreviewScene::FAvaTransitionPreviewScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.h, строка 22 · prototype

```
FAvaTransitionPreviewScene::FAvaTransitionPreviewScene(FAvaTransitionPreviewLevelState * InLevelState)
```

[Разбор связанной реализации](symbols-0850.md#sym-849313)

<a id="sym-849320"></a>

## FAvaTransitionPreviewScene::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.h, строка 25 · prototype

```
EAvaTransitionComparisonResult FAvaTransitionPreviewScene::Compare(const FAvaTransitionScene & InOther) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849314)

Комментарий исходника

```
~ Begin FAvaTransitionScene
```

<a id="sym-849321"></a>

## FAvaTransitionPreviewScene::GetLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.h, строка 26 · prototype

```
ULevel * FAvaTransitionPreviewScene::GetLevel() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849315)

<a id="sym-849322"></a>

## FAvaTransitionPreviewScene::GetOverrideTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.h, строка 27 · prototype

```
void FAvaTransitionPreviewScene::GetOverrideTransitionLayer(FAvaTagHandle & OutTransitionLayer) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849316)

<a id="sym-849323"></a>

## FAvaTransitionPreviewScene::OnFlagsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Preview/AvaTransitionPreviewScene.h, строка 28 · prototype

```
void FAvaTransitionPreviewScene::OnFlagsChanged()
```

[Разбор связанной реализации](symbols-0850.md#sym-849317)

<a id="sym-849324"></a>

## UAvaTransitionRenderingSubsystem::ShowLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Rendering/AvaTransitionRenderingSubsystem.cpp, строка 9 · function

```
void UAvaTransitionRenderingSubsystem::ShowLevel(TObjectKey<ULevel> InLevel)
```

AST · строки 9–18

```
12 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this, InLevel](float)->bool { HiddenLevels.RemoveSingle(InLevel); return false; }))
```

<a id="sym-849325"></a>

## UAvaTransitionRenderingSubsystem::ShowLevel::__anonec0a9e3a0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Rendering/AvaTransitionRenderingSubsystem.cpp, строка 14 · function

```
bool UAvaTransitionRenderingSubsystem::ShowLevel::__anonec0a9e3a0102(float)
```

Лямбда AST · строки 14–17

```
13 Захват лямбды — [this, InLevel]
15 Вызывает HiddenLevels.RemoveSingle(InLevel)
16 Возвращает false
```

<a id="sym-849326"></a>

## UAvaTransitionRenderingSubsystem::HideLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Rendering/AvaTransitionRenderingSubsystem.cpp, строка 20 · function

```
void UAvaTransitionRenderingSubsystem::HideLevel(TObjectKey<ULevel> InLevel)
```

Передаёт управление HiddenLevels.Add с аргументами InLevel. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает HiddenLevels.Add(InLevel)
```

<a id="sym-849327"></a>

## UAvaTransitionRenderingSubsystem::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Rendering/AvaTransitionRenderingSubsystem.cpp, строка 25 · function

```
void UAvaTransitionRenderingSubsystem::SetupView(FSceneView & InView)
```

AST · строки 25–65

```
27 Вызывает HiddenPrimitives.Reset()
28 Вызывает ProcessedLevels.Reset()
30 Перебор — for (const TObjectKey<ULevel>& LevelKey : HiddenLevels)
32   Объявляет — bool bAlreadyProcessedLevel;
33   Вызывает ProcessedLevels.Add(LevelKey, &bAlreadyProcessedLevel)
35   Если (bAlreadyProcessedLevel)
37     Переходит к следующей итерации — continue;
40   Объявляет — const ULevel* Level = LevelKey.ResolveObjectPtr();
41   Если (!Level)
43     Переходит к следующей итерации — continue;
46   Перебор — for (AActor* Actor : Level->Actors)
48     Если (!Actor)
50       Переходит к следующей итерации — continue;
53     Вызывает Actor->ForEachComponent<UPrimitiveComponent>(/*bIncludeFromChildActors*/false, [&HiddenPrimitives = HiddenPrimitives](UPrimitiveComponent* InComponent) { if (InComponent->IsRegistered()) { HiddenPrimitives.Add(InComponent->GetPrimitiveSceneId()); } })
64 Вызывает InView.HiddenPrimitives.Append(HiddenPrimitives)
```

<a id="sym-849328"></a>

## UAvaTransitionRenderingSubsystem::SetupView::__anonec0a9e3a0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Rendering/AvaTransitionRenderingSubsystem.cpp, строка 55 · function

```
UAvaTransitionRenderingSubsystem::SetupView::__anonec0a9e3a0202(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 55–60

```
54 Захват лямбды — [&HiddenPrimitives = HiddenPrimitives]
56 Если (InComponent->IsRegistered())
58   Вызывает HiddenPrimitives.Add(InComponent->GetPrimitiveSceneId())
```

<a id="sym-849329"></a>

## FAvaTransitionSceneViewExtension::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Rendering/AvaTransitionSceneViewExtension.cpp, строка 7 · function

```
void FAvaTransitionSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 7–27

```
9 Если (!InViewFamily.Scene)
11   Завершает вызов без значения
14 Объявляет — const UWorld* World = InViewFamily.Scene->GetWorld();
15 Если (!World)
17   Завершает вызов без значения
20 Объявляет — UAvaTransitionRenderingSubsystem* RenderingSubsystem = World->GetSubsystem<UAvaTransitionRenderingSubsystem>();
21 Если (!RenderingSubsystem)
23   Завершает вызов без значения
26 Вызывает RenderingSubsystem->SetupView(InView)
```

<a id="sym-849330"></a>

## FAvaTransitionSceneViewExtension::FAvaTransitionSceneViewExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Rendering/AvaTransitionSceneViewExtension.h, строка 10 · function

```
FAvaTransitionSceneViewExtension::FAvaTransitionSceneViewExtension(const FAutoRegister & InAutoRegister)
```

AST · строки 10–13

```
11 Инициализирует — : FSceneViewExtensionBase(InAutoRegister)
12 Пустое тело функции.
```

<a id="sym-849331"></a>

## FAvaTransitionSceneViewExtension::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Rendering/AvaTransitionSceneViewExtension.h, строка 16 · prototype

```
void FAvaTransitionSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0850.md#sym-849329)

Комментарий исходника

```
~ Begin FSceneViewExtensionBase
```

<a id="sym-849332"></a>

## FAvaTransitionDelayTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionDelayTask.cpp, строка 16 · function

```
FText FAvaTransitionDelayTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 16–25

```
18 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
20 Объявляет — const FText DurationDesc = FText::AsNumber(InstanceData.Duration);
22 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "Delay <b>{0}</> <s>seconds</>"), DurationDesc) : FText::Format(LOCTEXT("Desc", "Delay {0} seconds"), DurationDesc)
```

<a id="sym-849333"></a>

## FAvaTransitionDelayTask::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionDelayTask.cpp, строка 28 · function

```
bool FAvaTransitionDelayTask::Link(FStateTreeLinker & InLinker)
```

AST · строки 28–33

```
30 Вызывает Super::Link(InLinker)
31 Вызывает InLinker.LinkExternalData(RenderingSubsystemHandle)
32 Возвращает true
```

<a id="sym-849334"></a>

## FAvaTransitionDelayTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionDelayTask.cpp, строка 35 · function

```
EStateTreeRunStatus FAvaTransitionDelayTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

AST · строки 35–40

```
37 Объявляет — FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
38 Записывает в InstanceData.RemainingTime значение InstanceData.Duration
39 Возвращает WaitForDelayCompletion(InContext, InstanceData)
```

<a id="sym-849335"></a>

## FAvaTransitionDelayTask::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionDelayTask.cpp, строка 42 · function

```
EStateTreeRunStatus FAvaTransitionDelayTask::Tick(FStateTreeExecutionContext & InContext,const float InDeltaTime) const
```

AST · строки 42–47

```
44 Объявляет — FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
45 Обновляет InstanceData.RemainingTime операцией -= с InDeltaTime
46 Возвращает WaitForDelayCompletion(InContext, InstanceData)
```

<a id="sym-849336"></a>

## FAvaTransitionDelayTask::WaitForDelayCompletion

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionDelayTask.cpp, строка 49 · function

```
EStateTreeRunStatus FAvaTransitionDelayTask::WaitForDelayCompletion(FStateTreeExecutionContext & InContext,FInstanceDataType & InInstanceData) const
```

AST · строки 49–70

```
51 Объявляет — UAvaTransitionRenderingSubsystem& RenderingSubsystem = InContext.GetExternalData(RenderingSubsystemHandle);
53 Если (InInstanceData.RemainingTime <= 0.f)
56   Вызывает RenderingSubsystem.ShowLevel(InInstanceData.HiddenLevel)
57   Возвращает EStateTreeRunStatus::Succeeded
60 Если (ShouldHideLevel(InContext, InInstanceData))
62   Если (const FAvaTransitionScene* TransitionScene = InContext.GetExternalData(TransitionContextHandle).GetTransitionScene())
64     Записывает в InInstanceData.HiddenLevel значение TransitionScene->GetLevel()
65     Вызывает RenderingSubsystem.HideLevel(InInstanceData.HiddenLevel)
69 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-849337"></a>

## FAvaTransitionDelayTask::ShouldHideLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionDelayTask.cpp, строка 72 · function

```
bool FAvaTransitionDelayTask::ShouldHideLevel(const FStateTreeExecutionContext & InContext,const FInstanceDataType & InInstanceData) const
```

AST · строки 72–93

```
74 Если (InInstanceData.HideMode == EAvaTransitionLevelHideMode::NoHide)
76   Возвращает false
80 Если (InInstanceData.HiddenLevel != nullptr)
82   Возвращает false
86 Объявляет — const IAvaTransitionBehavior* TransitionBehavior = Cast<IAvaTransitionBehavior>(InContext.GetOwner());
87 Если (TransitionBehavior && TransitionBehavior->GetInstancingMode() == EAvaTransitionInstancingMode::Reuse)
89   Возвращает InInstanceData.HideMode == EAvaTransitionLevelHideMode::AlwaysHide
92 Возвращает true
```

<a id="sym-849338"></a>

## FAvaTransitionDiscardSceneTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionDiscardSceneTask.cpp, строка 7 · function

```
EStateTreeRunStatus FAvaTransitionDiscardSceneTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

AST · строки 7–18

```
9 Объявляет — FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
11 Если (FAvaTransitionScene* TransitionScene = TransitionContext.GetTransitionScene())
13   Вызывает TransitionScene->SetFlags(EAvaTransitionSceneFlags::NeedsDiscard)
14   Возвращает EStateTreeRunStatus::Succeeded
17 Возвращает EStateTreeRunStatus::Failed
```

<a id="sym-849339"></a>

## FAvaTransitionLayerTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionLayerTask.cpp, строка 13 · function

```
FText FAvaTransitionLayerTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 13–24

```
15 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
17 Объявляет — FAvaTransitionLayerUtils::FLayerQueryTextParams Params;
18 Записывает в Params.LayerType значение InstanceData.LayerType
19 Записывает в Params.SpecificLayerName значение InstanceData.SpecificLayer.ToName()
20 Записывает в Params.LayerTypePropertyName значение GET_MEMBER_NAME_CHECKED(FInstanceDataType, LayerType)
21 Записывает в Params.SpecificLayerPropertyName значение GET_MEMBER_NAME_CHECKED(FInstanceDataType, SpecificLayer)
23 Возвращает FAvaTransitionLayerUtils::GetLayerQueryText(MoveTemp(Params), InId, InBindingLookup, InFormatting)
```

<a id="sym-849340"></a>

## FAvaTransitionLayerTask::QueryBehaviorInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionLayerTask.cpp, строка 27 · function

```
TArray<const FAvaTransitionBehaviorInstance * > FAvaTransitionLayerTask::QueryBehaviorInstances(const FStateTreeExecutionContext & InContext) const
```

AST · строки 27–36

```
29 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
31 Объявляет — UAvaTransitionSubsystem& TransitionSubsystem = InContext.GetExternalData(TransitionSubsystemHandle);
32 Объявляет — const FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
33 Объявляет — const FAvaTransitionLayerComparator Comparator = FAvaTransitionLayerUtils::BuildComparator(TransitionContext, InstanceData.LayerType, InstanceData.SpecificLayer);
35 Возвращает FAvaTransitionLayerUtils::QueryBehaviorInstances(TransitionSubsystem, Comparator)
```

<a id="sym-849341"></a>

## UAvaTransitionTaskBlueprint::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionTaskBlueprint.cpp, строка 5 · function

```
EStateTreeRunStatus UAvaTransitionTaskBlueprint::EnterState(FStateTreeExecutionContext & InExecutionContext,const FStateTreeTransitionResult & InTransition)
```

AST · строки 5–9

```
7 Вызывает BehaviorInstanceCache.SetCachedInstanceDataFromContext(InExecutionContext)
8 Возвращает Super::EnterState(InExecutionContext, InTransition)
```

<a id="sym-849342"></a>

## UAvaTransitionTaskBlueprint::ExitState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionTaskBlueprint.cpp, строка 11 · function

```
void UAvaTransitionTaskBlueprint::ExitState(FStateTreeExecutionContext & InExecutionContext,const FStateTreeTransitionResult & InTransition)
```

AST · строки 11–15

```
13 Вызывает Super::ExitState(InExecutionContext, InTransition)
14 Вызывает BehaviorInstanceCache.ClearCachedInstanceData()
```

<a id="sym-849343"></a>

## UAvaTransitionTaskBlueprint::GetBehaviorInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionTaskBlueprint.cpp, строка 17 · function

```
const FAvaTransitionBehaviorInstanceCache & UAvaTransitionTaskBlueprint::GetBehaviorInstanceCache() const
```

Границы Ctags · строки 17–20

```
19 Возвращает BehaviorInstanceCache
```

<a id="sym-849344"></a>

## FAvaTransitionWaitForLayerTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionWaitForLayerTask.cpp, строка 15 · function

```
FText FAvaTransitionWaitForLayerTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 15–22

```
17 Объявляет — const FText LayerDesc = Super::GetDescription(InId, InInstanceDataView, InBindingLookup, InFormatting);
19 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "Wait <s>for others in</> {0} <s>to finish</>"), LayerDesc) : FText::Format(LOCTEXT("Desc", "Wait for others in {0} to finish"), LayerDesc)
```

<a id="sym-849345"></a>

## FAvaTransitionWaitForLayerTask::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionWaitForLayerTask.cpp, строка 25 · function

```
bool FAvaTransitionWaitForLayerTask::Link(FStateTreeLinker & InLinker)
```

AST · строки 25–30

```
27 Вызывает Super::Link(InLinker)
28 Вызывает InLinker.LinkExternalData(RenderingSubsystemHandle)
29 Возвращает true
```

<a id="sym-849346"></a>

## FAvaTransitionWaitForLayerTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionWaitForLayerTask.cpp, строка 32 · function

```
EStateTreeRunStatus FAvaTransitionWaitForLayerTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

Возвращает результат WaitForLayer с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает WaitForLayer(InContext)
```

<a id="sym-849347"></a>

## FAvaTransitionWaitForLayerTask::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionWaitForLayerTask.cpp, строка 37 · function

```
EStateTreeRunStatus FAvaTransitionWaitForLayerTask::Tick(FStateTreeExecutionContext & InContext,const float InDeltaTime) const
```

Возвращает результат WaitForLayer с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает WaitForLayer(InContext)
```

<a id="sym-849348"></a>

## FAvaTransitionWaitForLayerTask::WaitForLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionWaitForLayerTask.cpp, строка 42 · function

```
EStateTreeRunStatus FAvaTransitionWaitForLayerTask::WaitForLayer(FStateTreeExecutionContext & InContext) const
```

AST · строки 42–74

```
44 Объявляет — TArray<const FAvaTransitionBehaviorInstance*> BehaviorInstances = QueryBehaviorInstances(InContext);
46 Объявляет — bool bIsLayerRunning = BehaviorInstances.ContainsByPredicate( [](const FAvaTransitionBehaviorInstance* InInstance) { check(InInstance); return InInstance->IsRunning(); });
53 Объявляет — FAvaTransitionWaitForLayerTask::FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
55 Объявляет — UAvaTransitionRenderingSubsystem& RenderingSubsystem = InContext.GetExternalData(RenderingSubsystemHandle);
57 Если (bIsLayerRunning)
59   Если (ShouldHideLevel(InContext, InstanceData))
61     Если (const FAvaTransitionScene* TransitionScene = InContext.GetExternalData(TransitionContextHandle).GetTransitionScene())
63       Записывает в InstanceData.HiddenLevel значение TransitionScene->GetLevel()
64       Вызывает RenderingSubsystem.HideLevel(InstanceData.HiddenLevel)
68   Возвращает EStateTreeRunStatus::Running
72 Вызывает RenderingSubsystem.ShowLevel(InstanceData.HiddenLevel)
73 Возвращает EStateTreeRunStatus::Succeeded
```

<a id="sym-849349"></a>

## FAvaTransitionWaitForLayerTask::WaitForLayer::__anon167d68210102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionWaitForLayerTask.cpp, строка 48 · function

```
FAvaTransitionWaitForLayerTask::WaitForLayer::__anon167d68210102(const FAvaTransitionBehaviorInstance* InInstance)
```

Лямбда AST · строки 48–51

```
47 Захват лямбды — []
49 Вызывает check(InInstance)
50 Возвращает InInstance->IsRunning()
```

<a id="sym-849350"></a>

## FAvaTransitionWaitForLayerTask::ShouldHideLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Private/Tasks/AvaTransitionWaitForLayerTask.cpp, строка 76 · function

```
bool FAvaTransitionWaitForLayerTask::ShouldHideLevel(const FStateTreeExecutionContext & InContext,const FAvaTransitionWaitForLayerTask::FInstanceDataType & InInstanceData) const
```

AST · строки 76–97

```
78 Если (InInstanceData.HideMode == EAvaTransitionLevelHideMode::NoHide)
80   Возвращает false
84 Если (InInstanceData.HiddenLevel != nullptr)
86   Возвращает false
90 Объявляет — const IAvaTransitionBehavior* TransitionBehavior = Cast<IAvaTransitionBehavior>(InContext.GetOwner());
91 Если (TransitionBehavior && TransitionBehavior->GetInstancingMode() == EAvaTransitionInstancingMode::Reuse)
93   Возвращает InInstanceData.HideMode == EAvaTransitionLevelHideMode::AlwaysHide
96 Возвращает true
```

<a id="sym-849351"></a>

## FAvaTransitionContext::GetTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionContext.h, строка 21 · function

```
const FAvaTransitionScene * FAvaTransitionContext::GetTransitionScene() const
```

AST · строки 21–24

```
23 Возвращает TransitionScene.GetPtr<FAvaTransitionScene>()
```

<a id="sym-849352"></a>

## FAvaTransitionContext::GetTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionContext.h, строка 26 · function

```
FAvaTransitionScene * FAvaTransitionContext::GetTransitionScene()
```

AST · строки 26–29

```
28 Возвращает TransitionScene.GetMutablePtr<FAvaTransitionScene>()
```

<a id="sym-849353"></a>

## FAvaTransitionContext::GetTransitionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionContext.h, строка 31 · function

```
EAvaTransitionType FAvaTransitionContext::GetTransitionType() const
```

AST · строки 31–34

```
33 Возвращает TransitionType
```

<a id="sym-849354"></a>

## FAvaTransitionContext::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionContext.h, строка 36 · function

```
FAvaTagHandle FAvaTransitionContext::GetTransitionLayer() const
```

AST · строки 36–39

```
38 Возвращает TransitionLayer
```

<a id="sym-849355"></a>

## UE::AvaTransition::FDefaultTags::FDefaultTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionDefaultLayerTags.h, строка 12 · prototype

```
UE::AvaTransition::FDefaultTags::FDefaultTags()
```

[Разбор связанной реализации](symbols-0850.md#sym-849071)

<a id="sym-849356"></a>

## UE::AvaTransition::FDefaultTags::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionDefaultLayerTags.h, строка 15 · prototype

```
const FDefaultTags & UE::AvaTransition::FDefaultTags::Get()
```

[Разбор связанной реализации](symbols-0850.md#sym-849072)

<a id="sym-849357"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionEnums.h, строка 12 · prototype

```
ENUM_CLASS_FLAGS(EAvaTransitionSceneFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-849358"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionEnums.h, строка 28 · prototype

```
ENUM_CLASS_FLAGS(EAvaTransitionType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-849359"></a>

## FAvaTransitionLayerComparator::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLayer.h, строка 15 · prototype

```
bool FAvaTransitionLayerComparator::Compare(const FAvaTagHandle & InLayer) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849073)

<a id="sym-849360"></a>

## FAvaTransitionLayerComparator::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLayer.h, строка 17 · prototype

```
bool FAvaTransitionLayerComparator::Compare(const FAvaTransitionBehaviorInstance & InInstance) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849074)

<a id="sym-849361"></a>

## FAvaTransitionLayerUtils::QueryBehaviorInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLayerUtils.h, строка 22 · prototype

```
TArray<const FAvaTransitionBehaviorInstance * > FAvaTransitionLayerUtils::QueryBehaviorInstances(UAvaTransitionSubsystem & InTransitionSubsystem,const FAvaTransitionLayerComparator & InComparator)
```

[Разбор связанной реализации](symbols-0850.md#sym-849075)

Комментарий исходника

```
Gets all the Behavior Instances that match the Comparator
```

<a id="sym-849362"></a>

## FAvaTransitionLayerUtils::BuildComparator

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLayerUtils.h, строка 25 · prototype

```
FAvaTransitionLayerComparator FAvaTransitionLayerUtils::BuildComparator(const FAvaTransitionContext & InTransitionContext,EAvaTransitionLayerCompareType InCompareType,const FAvaTagHandle & InSpecificLayer)
```

[Разбор связанной реализации](symbols-0850.md#sym-849077)

Комментарий исходника

```
Builds a Comparator for the given Context (and optionally Layer), excluding the provided Transition Context (assumes it's the transition context calling this)
```

<a id="sym-849363"></a>

## FAvaTransitionLayerUtils::BuildComparator

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLayerUtils.h, строка 28 · prototype

```
FAvaTransitionLayerComparator FAvaTransitionLayerUtils::BuildComparator(const FAvaTransitionContext & InTransitionContext,EAvaTransitionLayerCompareType InCompareType,const FAvaTagHandleContainer & InSpecificLayers)
```

[Разбор связанной реализации](symbols-0850.md#sym-849078)

Комментарий исходника

```
Builds a Comparator for the given Context and specific layers, excluding the provided Transition Context (assumes it's the transition context calling this)
```

<a id="sym-849364"></a>

## FAvaTransitionLayerUtils::GetLayerQueryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLayerUtils.h, строка 38 · prototype

```
FText FAvaTransitionLayerUtils::GetLayerQueryText(FLayerQueryTextParams && InParams,const FGuid & InId,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting)
```

[Разбор связанной реализации](symbols-0850.md#sym-849079)

<a id="sym-849365"></a>

## UAvaTransitionLibrary::GetTransitionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLibrary.h, строка 23 · prototype

```
UE_API const FAvaTransitionContext * UAvaTransitionLibrary::GetTransitionContext(UObject * InContextObject)
```

[Разбор связанной реализации](symbols-0850.md#sym-849086)

Комментарий исходника

```
Retrieves the transition context from
```

<a id="sym-849366"></a>

## UAvaTransitionLibrary::IsTransitionActiveInLayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLibrary.h, строка 37 · prototype

```
UE_API bool UAvaTransitionLibrary::IsTransitionActiveInLayers(UObject * InContextObject,EAvaTransitionLayerCompareType InLayerComparisonType,const FAvaTagHandleContainer & InSpecificLayers,EAvaTransitionTypeFilter InTransitionTypeFilter=EAvaTransitionTypeFilter::Any)
```

[Разбор связанной реализации](symbols-0850.md#sym-849087)

Комментарий исходника

```
Determines whether a transition is currently taking place at a given layer
@param InContextObject the context to retrieve the active transition relating to the context.
@param InLayerComparisonType the type of layer to filter.
     "Same": the same layer as this context's.
     "Other": a layer different from this context's.
     "Specific Layers": layers specified by "InSpecificLayers".
     "Any": any layer found.
@param InSpecificLayers the specific layers to filter. InLayerComparisonType should be set to "Specific Layers" for this to be considered.
@param InTransitionTypeFilter the transition type to filter (whether it should only consider Ins or Outs, or any type is allowed)
```

<a id="sym-849367"></a>

## UAvaTransitionLibrary::IsTransitionActiveInLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLibrary.h, строка 44 · prototype

```
bool UAvaTransitionLibrary::IsTransitionActiveInLayer(UObject * InContextObject,EAvaTransitionComparisonResult InSceneComparisonType,EAvaTransitionLayerCompareType InLayerComparisonType,const FAvaTagHandleContainer & InSpecificLayers)
```

[Разбор связанной реализации](symbols-0850.md#sym-849089)

<a id="sym-849368"></a>

## UAvaTransitionLibrary::GetTransitionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLibrary.h, строка 51 · prototype

```
UE_API EAvaTransitionType UAvaTransitionLibrary::GetTransitionType(UObject * InContextObject)
```

[Разбор связанной реализации](symbols-0850.md#sym-849090)

Комментарий исходника

```
Returns the transition type of the current transition taking place if any
```

<a id="sym-849369"></a>

## UAvaTransitionLibrary::AreScenesTransitioning

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLibrary.h, строка 62 · prototype

```
UE_API bool UAvaTransitionLibrary::AreScenesTransitioning(UObject * InContextObject,const FAvaTagHandleContainer & InLayers,const TArray<TSoftObjectPtr<UWorld>> & InScenesToIgnore)
```

[Разбор связанной реализации](symbols-0850.md#sym-849091)

Комментарий исходника

```
Determines whether there are scenes/levels (other than the one from this context) transitioning.
Note: this ignores scenes that are transitioning out and to be discarded.
@param InContextObject the context to retrieve the active transition relating to the context.
@param InLayers the layers to consider
@param InScenesToIgnore the world assets to ignore
@return true if the given layers have assets that are involved in a transition.
```

<a id="sym-849370"></a>

## UAvaTransitionLibrary::GetTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLibrary.h, строка 70 · prototype

```
UE_API TScriptInterface<IAvaTransitionBehavior> UAvaTransitionLibrary::GetTransitionBehavior(UObject * InContextObject)
```

[Разбор связанной реализации](symbols-0850.md#sym-849092)

Комментарий исходника

```
Retrieves the transition behavior from this context
```

<a id="sym-849371"></a>

## UAvaTransitionLibrary::GetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLibrary.h, строка 76 · prototype

```
UE_API const UAvaTransitionTree * UAvaTransitionLibrary::GetTransitionTree(UObject * InContextObject)
```

[Разбор связанной реализации](symbols-0850.md#sym-849093)

Комментарий исходника

```
Retrieves the transition tree from this context
```

<a id="sym-849372"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaTransition,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-849373"></a>

## FAvaTransitionNode::LinkNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionNode.h, строка 14 · prototype

```
bool FAvaTransitionNode::LinkNode(FStateTreeLinker & InLinker)
```

[Разбор связанной реализации](symbols-0850.md#sym-849103)

<a id="sym-849374"></a>

## FAvaTransitionSceneOwner::FAvaTransitionSceneOwner

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 20 · function

```
FAvaTransitionSceneOwner::FAvaTransitionSceneOwner()
```

AST · строки 20–23

```
22 Вызывает SceneOwner.Set<bool>(true)
```

<a id="sym-849375"></a>

## FAvaTransitionSceneOwner::FAvaTransitionSceneOwner

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 25 · function

```
FAvaTransitionSceneOwner::FAvaTransitionSceneOwner(UObject * InSceneOwner)
```

AST · строки 25–28

```
27 Вызывает SceneOwner.Set<FWeakObjectPtr>(InSceneOwner)
```

<a id="sym-849376"></a>

## FAvaTransitionSceneOwner::FAvaTransitionSceneOwner

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 31 · function

```
FAvaTransitionSceneOwner::FAvaTransitionSceneOwner(TWeakPtr<T,InMode> InSceneOwner)
```

AST · строки 31–34

```
33 Вызывает SceneOwner.Set<TWeakPtr<void, InMode>>(InSceneOwner)
```

<a id="sym-849377"></a>

## FAvaTransitionSceneOwner::FAvaTransitionSceneOwner

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 37 · function

```
FAvaTransitionSceneOwner::FAvaTransitionSceneOwner(TSharedPtr<T,InMode> InSceneOwner)
```

AST · строки 37–40

```
39 Вызывает SceneOwner.Set<TWeakPtr<void, InMode>>(InSceneOwner)
```

<a id="sym-849378"></a>

## FAvaTransitionSceneOwner::FAvaTransitionSceneOwner

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 43 · function

```
FAvaTransitionSceneOwner::FAvaTransitionSceneOwner(TSharedRef<T,InMode> InSceneOwner)
```

AST · строки 43–46

```
45 Вызывает SceneOwner.Set<TWeakPtr<void, InMode>>(InSceneOwner)
```

<a id="sym-849379"></a>

## FAvaTransitionSceneOwner::operator ()

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 48 · function

```
bool FAvaTransitionSceneOwner::operator ()(bool InSceneOwner) const
```

AST · строки 48–51

```
50 Возвращает InSceneOwner
```

<a id="sym-849380"></a>

## FAvaTransitionSceneOwner::operator ()

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 53 · function

```
bool FAvaTransitionSceneOwner::operator ()(const FWeakObjectPtr & InSceneOwner) const
```

Возвращает результат InSceneOwner.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает InSceneOwner.IsValid()
```

<a id="sym-849381"></a>

## FAvaTransitionSceneOwner::operator ()

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 59 · function

```
bool FAvaTransitionSceneOwner::operator ()(const TWeakPtr<void,InMode> & InSceneOwner) const
```

Возвращает результат InSceneOwner.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает InSceneOwner.IsValid()
```

<a id="sym-849382"></a>

## FAvaTransitionSceneOwner::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 64 · function

```
bool FAvaTransitionSceneOwner::IsValid() const
```

Возвращает результат Visit с аргументами *this, SceneOwner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Visit(*this, SceneOwner)
```

<a id="sym-849383"></a>

## FAvaTransitionScene::FAvaTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 115 · prototype

```
FAvaTransitionScene::FAvaTransitionScene()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-849384"></a>

## FAvaTransitionScene::~FAvaTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 117 · prototype

```
FAvaTransitionScene::~FAvaTransitionScene()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-849385"></a>

## FAvaTransitionScene::FAvaTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 121 · function

```
requires (!std::is_const_v<InStructType> && TModels_V<CStaticStructProvider,InStructType>) FAvaTransitionScene::FAvaTransitionScene(InStructType * InStruct)
```

AST · строки 121–124

```
122 Инициализирует — : DataView(InStructType::StaticStruct(), reinterpret_cast<uint8*>(InStruct))
123 Пустое тело функции.
```

<a id="sym-849386"></a>

## FAvaTransitionScene::FAvaTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 126 · prototype

```
FAvaTransitionScene::FAvaTransitionScene(FStateTreeDataView InDataView)
```

[Разбор связанной реализации](symbols-0850.md#sym-849104)

<a id="sym-849387"></a>

## FAvaTransitionScene::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 129 · prototype

```
EAvaTransitionComparisonResult FAvaTransitionScene::Compare(const FAvaTransitionScene & InOther) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849105)

Комментарий исходника

```
Determines whether this Transition Scene is the same as another
```

<a id="sym-849388"></a>

## FAvaTransitionScene::GetLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 132 · prototype

```
ULevel * FAvaTransitionScene::GetLevel() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849106)

Комментарий исходника

```
Retrieves the underling Level of the Scene
```

<a id="sym-849389"></a>

## FAvaTransitionScene::GetOverrideTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 135 · function

```
void FAvaTransitionScene::GetOverrideTransitionLayer(FAvaTagHandle & OutTransitionLayer) const
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-849390"></a>

## FAvaTransitionScene::OnFlagsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 138 · function

```
void FAvaTransitionScene::OnFlagsChanged()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-849391"></a>

## FAvaTransitionScene::UpdateSceneDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 141 · function

```
void FAvaTransitionScene::UpdateSceneDescription(FString & InOutDescription) const
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-849392"></a>

## FAvaTransitionScene::SetFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 143 · prototype

```
void FAvaTransitionScene::SetFlags(EAvaTransitionSceneFlags InFlags)
```

[Разбор связанной реализации](symbols-0850.md#sym-849107)

<a id="sym-849393"></a>

## FAvaTransitionScene::HasAnyFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 145 · prototype

```
bool FAvaTransitionScene::HasAnyFlags(EAvaTransitionSceneFlags InFlags) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849108)

<a id="sym-849394"></a>

## FAvaTransitionScene::HasAllFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 147 · prototype

```
bool FAvaTransitionScene::HasAllFlags(EAvaTransitionSceneFlags InFlags) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849109)

<a id="sym-849395"></a>

## FAvaTransitionScene::GetDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 149 · prototype

```
const FStateTreeDataView & FAvaTransitionScene::GetDataView() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849110)

<a id="sym-849396"></a>

## FAvaTransitionScene::FindExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 152 · function

```
InExtensionType * FAvaTransitionScene::FindExtension() const
```

AST · строки 152–159

```
154 Если (const TSharedRef<IAvaTransitionExtension>* Extension = Extensions.Find(InExtensionType::ExtensionIdentifier))
156   Возвращает static_cast<InExtensionType*>(&Extension->Get())
158 Возвращает nullptr
```

<a id="sym-849397"></a>

## FAvaTransitionScene::AddExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionScene.h, строка 163 · function

```
InExtensionType & FAvaTransitionScene::AddExtension()
```

Границы Ctags · строки 163–168

```
165 Объявляет — TSharedRef<InExtensionType> Extension = MakeShared<InExtensionType>();
166 Вызывает Extensions.Add(InExtensionType::ExtensionIdentifier, Extension)
167 Возвращает Extension.Get()
```

<a id="sym-849398"></a>

## UAvaTransitionSubsystem::RegisterTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionSubsystem.h, строка 28 · prototype

```
void UAvaTransitionSubsystem::RegisterTransitionBehavior(const ULevel * InLevel,IAvaTransitionBehavior * InBehavior)
```

[Разбор связанной реализации](symbols-0850.md#sym-849111)

<a id="sym-849399"></a>

## UAvaTransitionSubsystem::GetOrCreateTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionSubsystem.h, строка 35 · prototype

```
IAvaTransitionBehavior * UAvaTransitionSubsystem::GetOrCreateTransitionBehavior(ULevel * InLevel=nullptr)
```

[Разбор связанной реализации](symbols-0850.md#sym-849112)

Комментарий исходника

```
Gets or Creates a Transition Behavior for the given Level in this Subsystem's World
@param InLevel the level to get or create the transition behavior. if null, will default to the persistent level of the world
@return the behavior for the provided level
```

<a id="sym-849400"></a>

## UAvaTransitionSubsystem::GetTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionSubsystem.h, строка 42 · prototype

```
IAvaTransitionBehavior * UAvaTransitionSubsystem::GetTransitionBehavior(const ULevel * InLevel=nullptr) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849113)

Комментарий исходника

```
Gets the Transition Behavior for the given Level in this Subsystem's World
@param InLevel the level containing the transition behavior. if null, will default to the persistent level of the world
@return the behavior for the provided level
```

<a id="sym-849401"></a>

## UAvaTransitionSubsystem::FindTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionSubsystem.h, строка 44 · prototype

```
IAvaTransitionBehavior * UAvaTransitionSubsystem::FindTransitionBehavior(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0850.md#sym-849114)

<a id="sym-849402"></a>

## UAvaTransitionSubsystem::RegisterTransitionExecutor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionSubsystem.h, строка 46 · prototype

```
void UAvaTransitionSubsystem::RegisterTransitionExecutor(const TSharedRef<IAvaTransitionExecutor> & InExecutor)
```

[Разбор связанной реализации](symbols-0850.md#sym-849115)

<a id="sym-849403"></a>

## UAvaTransitionSubsystem::ForEachTransitionExecutor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionSubsystem.h, строка 52 · prototype

```
void UAvaTransitionSubsystem::ForEachTransitionExecutor(TFunctionRef<EAvaTransitionIterationResult (IAvaTransitionExecutor &)> InFunc)
```

[Разбор связанной реализации](symbols-0850.md#sym-849116)

Комментарий исходника

```
Executes the provided function for each Registered valid Transition Executor
@param InFunc the function to execute for each executor reference with option to break iteration
```

<a id="sym-849404"></a>

## UAvaTransitionSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionSubsystem.h, строка 56 · prototype

```
bool UAvaTransitionSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849117)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-849405"></a>

## UAvaTransitionSubsystem::PostInitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionSubsystem.h, строка 57 · prototype

```
void UAvaTransitionSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0850.md#sym-849118)

<a id="sym-849406"></a>

## UAvaTransitionTree::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTree.h, строка 25 · prototype

```
UE_API FAvaTagHandle UAvaTransitionTree::GetTransitionLayer() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849119)

<a id="sym-849407"></a>

## UAvaTransitionTree::SetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTree.h, строка 28 · prototype

```
UE_API void UAvaTransitionTree::SetTransitionLayer(FAvaTagHandle InTransitionLayer)
```

[Разбор связанной реализации](symbols-0850.md#sym-849120)

<a id="sym-849408"></a>

## UAvaTransitionTree::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTree.h, строка 31 · prototype

```
UE_API bool UAvaTransitionTree::IsEnabled() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849121)

<a id="sym-849409"></a>

## UAvaTransitionTree::SetEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTree.h, строка 34 · prototype

```
UE_API void UAvaTransitionTree::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0850.md#sym-849122)

<a id="sym-849410"></a>

## UAvaTransitionTree::ContainsTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTree.h, строка 37 · prototype

```
UE_API bool UAvaTransitionTree::ContainsTask(const UScriptStruct * InTaskStruct) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849123)

Комментарий исходника

```
Returns whether a Task of a given type exists and is enabled within an enabled state in the Transition Tree
```

<a id="sym-849411"></a>

## UAvaTransitionTree::ContainsTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTree.h, строка 41 · function

```
bool UAvaTransitionTree::ContainsTask() const
```

AST · строки 41–44

```
43 Возвращает ContainsTask(InTaskType::StaticStruct())
```

<a id="sym-849412"></a>

## UAvaTransitionTree::SetInstancingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTree.h, строка 47 · prototype

```
UE_API void UAvaTransitionTree::SetInstancingMode(EAvaTransitionInstancingMode InInstancingMode)
```

[Разбор связанной реализации](symbols-0850.md#sym-849124)

<a id="sym-849413"></a>

## UAvaTransitionTree::GetInstancingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTree.h, строка 51 · prototype

```
UE_API EAvaTransitionInstancingMode UAvaTransitionTree::GetInstancingMode() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849125)

<a id="sym-849414"></a>

## UAvaTransitionTree::GetEnabledPropertyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTree.h, строка 54 · prototype

```
UE_API FName UAvaTransitionTree::GetEnabledPropertyName()
```

[Разбор связанной реализации](symbols-0850.md#sym-849126)

<a id="sym-849415"></a>

## UAvaTransitionTreeSchema::UAvaTransitionTreeSchema

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTreeSchema.h, строка 15 · prototype

```
UAvaTransitionTreeSchema::UAvaTransitionTreeSchema()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-849416"></a>

## UAvaTransitionTreeSchema::IsStructAllowed

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTreeSchema.h, строка 19 · prototype

```
bool UAvaTransitionTreeSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849127)

Комментарий исходника

```
~ Begin UStateTreeSchema
```

<a id="sym-849417"></a>

## UAvaTransitionTreeSchema::IsClassAllowed

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTreeSchema.h, строка 20 · prototype

```
bool UAvaTransitionTreeSchema::IsClassAllowed(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849128)

<a id="sym-849418"></a>

## UAvaTransitionTreeSchema::IsExternalItemAllowed

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTreeSchema.h, строка 21 · prototype

```
bool UAvaTransitionTreeSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849129)

<a id="sym-849419"></a>

## UAvaTransitionTreeSchema::AllowEnterConditions

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTreeSchema.h, строка 23 · function

```
bool UAvaTransitionTreeSchema::AllowEnterConditions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-849420"></a>

## UAvaTransitionTreeSchema::AllowEvaluators

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTreeSchema.h, строка 24 · function

```
bool UAvaTransitionTreeSchema::AllowEvaluators() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-849421"></a>

## UAvaTransitionTreeSchema::AllowMultipleTasks

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionTreeSchema.h, строка 25 · function

```
bool UAvaTransitionTreeSchema::AllowMultipleTasks() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-849422"></a>

## UE::AvaTransition::TryGetInstanceData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionUtils.h, строка 14 · function

```
InNodeType::FInstanceDataType * UE::AvaTransition::TryGetInstanceData(const InNodeType & InNode,FStateTreeDataView InInstanceDataView)
```

AST · строки 14–23

```
17 Объявляет — const UStruct* InstanceDataType = InInstanceDataView.GetStruct();
18 Если (InstanceDataType && InstanceDataType->IsChildOf(InNodeType::FInstanceDataType::StaticStruct()))
20   Возвращает InInstanceDataView.GetMutablePtr<typename InNodeType::FInstanceDataType>()
22 Возвращает nullptr
```

<a id="sym-849423"></a>

## UE::AvaTransition::GetBehaviorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionUtils.h, строка 29 · prototype

```
const FAvaTransitionBehaviorInstance * UE::AvaTransition::GetBehaviorInstance(const FStateTreeExecutionContext & InExecutionContext)
```

[Разбор связанной реализации](symbols-0850.md#sym-849130)

Комментарий исходника

```
Retrieves the Behavior Instance from the Execution Context
The Execution Context *must* have originated from Motion Design to return a valid pointer
```

<a id="sym-849424"></a>

## UE::AvaTransition::FBehaviorVersion::FBehaviorVersion

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/AvaTransitionVersion.h, строка 16 · prototype

```
UE::AvaTransition::FBehaviorVersion::FBehaviorVersion()
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-849425"></a>

## FAvaTransitionBehaviorInstance::FAvaTransitionBehaviorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 20 · function

```
FAvaTransitionBehaviorInstance::FAvaTransitionBehaviorInstance()
```

AST · строки 20–23

```
21 Инициализирует — : TransitionSceneOwner(nullptr)
22 Пустое тело функции.
```

<a id="sym-849426"></a>

## FAvaTransitionBehaviorInstance::SetBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 25 · prototype

```
FAvaTransitionBehaviorInstance & FAvaTransitionBehaviorInstance::SetBehavior(IAvaTransitionBehavior * InBehavior)
```

[Разбор связанной реализации](symbols-0850.md#sym-849175)

<a id="sym-849427"></a>

## FAvaTransitionBehaviorInstance::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 27 · prototype

```
bool FAvaTransitionBehaviorInstance::IsEnabled() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849176)

<a id="sym-849428"></a>

## FAvaTransitionBehaviorInstance::CreateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 31 · function

```
FAvaTransitionBehaviorInstance & FAvaTransitionBehaviorInstance::CreateScene(FAvaTransitionSceneOwner InTransitionSceneOwner,InArgTypes &&...InArgs)
```

Границы Ctags · строки 31–37

```
33 Вызывает checkf(InTransitionSceneOwner.IsValid(), TEXT("Scene Instance Owner must be valid/alive when Creating Scene"))
34 Записывает в TransitionSceneOwner значение MoveTemp(InTransitionSceneOwner)
35 Записывает в TransitionContext.TransitionScene значение FInstancedStruct::Make<InTransitionSceneType>(Forward<InArgTypes>(InArgs)...)
36 Возвращает *this
```

<a id="sym-849429"></a>

## FAvaTransitionBehaviorInstance::GetBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 40 · prototype

```
IAvaTransitionBehavior * FAvaTransitionBehaviorInstance::GetBehavior() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849177)

Комментарий исходника

```
Gets the Behavior this Instance is based on
```

<a id="sym-849430"></a>

## FAvaTransitionBehaviorInstance::GetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 42 · prototype

```
const UAvaTransitionTree * FAvaTransitionBehaviorInstance::GetTransitionTree() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849178)

<a id="sym-849431"></a>

## FAvaTransitionBehaviorInstance::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 44 · prototype

```
FAvaTagHandle FAvaTransitionBehaviorInstance::GetTransitionLayer() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849179)

<a id="sym-849432"></a>

## FAvaTransitionBehaviorInstance::GetTransitionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 46 · prototype

```
EAvaTransitionType FAvaTransitionBehaviorInstance::GetTransitionType() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849180)

<a id="sym-849433"></a>

## FAvaTransitionBehaviorInstance::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 48 · prototype

```
bool FAvaTransitionBehaviorInstance::IsRunning() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849181)

<a id="sym-849434"></a>

## FAvaTransitionBehaviorInstance::GetTransitionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 51 · prototype

```
const FAvaTransitionContext & FAvaTransitionBehaviorInstance::GetTransitionContext() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849182)

Комментарий исходника

```
Gets the Transition Context of this instance
```

<a id="sym-849435"></a>

## FAvaTransitionBehaviorInstance::GetTransitionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 53 · prototype

```
FAvaTransitionContext & FAvaTransitionBehaviorInstance::GetTransitionContext()
```

[Разбор связанной реализации](symbols-0850.md#sym-849183)

<a id="sym-849436"></a>

## FAvaTransitionBehaviorInstance::GetTransitionSceneOwner

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 55 · prototype

```
FAvaTransitionSceneOwner FAvaTransitionBehaviorInstance::GetTransitionSceneOwner() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849184)

<a id="sym-849437"></a>

## FAvaTransitionBehaviorInstance::SetTransitionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 57 · prototype

```
void FAvaTransitionBehaviorInstance::SetTransitionType(EAvaTransitionType InTransitionType)
```

[Разбор связанной реализации](symbols-0850.md#sym-849185)

<a id="sym-849438"></a>

## FAvaTransitionBehaviorInstance::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 59 · prototype

```
bool FAvaTransitionBehaviorInstance::Setup()
```

[Разбор связанной реализации](symbols-0850.md#sym-849186)

<a id="sym-849439"></a>

## FAvaTransitionBehaviorInstance::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 61 · prototype

```
void FAvaTransitionBehaviorInstance::Start()
```

[Разбор связанной реализации](symbols-0850.md#sym-849187)

<a id="sym-849440"></a>

## FAvaTransitionBehaviorInstance::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 63 · prototype

```
void FAvaTransitionBehaviorInstance::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0850.md#sym-849188)

<a id="sym-849441"></a>

## FAvaTransitionBehaviorInstance::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 65 · prototype

```
void FAvaTransitionBehaviorInstance::Stop()
```

[Разбор связанной реализации](symbols-0850.md#sym-849189)

<a id="sym-849442"></a>

## FAvaTransitionBehaviorInstance::SetOverrideLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 67 · prototype

```
void FAvaTransitionBehaviorInstance::SetOverrideLayer(const FAvaTagHandle & InOverrideLayer)
```

[Разбор связанной реализации](symbols-0850.md#sym-849190)

<a id="sym-849443"></a>

## FAvaTransitionBehaviorInstance::SetLogContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 69 · prototype

```
void FAvaTransitionBehaviorInstance::SetLogContext(const FString & InContext)
```

[Разбор связанной реализации](symbols-0850.md#sym-849191)

<a id="sym-849444"></a>

## FAvaTransitionBehaviorInstance::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 71 · prototype

```
void FAvaTransitionBehaviorInstance::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0850.md#sym-849192)

<a id="sym-849445"></a>

## FAvaTransitionBehaviorInstance::ConditionallyStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 75 · prototype

```
void FAvaTransitionBehaviorInstance::ConditionallyStop()
```

[Разбор связанной реализации](symbols-0850.md#sym-849193)

Комментарий исходника

```
Stops Execution if the Tree is no longer running
```

<a id="sym-849446"></a>

## FAvaTransitionBehaviorInstance::UpdateContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 77 · prototype

```
bool FAvaTransitionBehaviorInstance::UpdateContext(TOptional<FAvaTransitionExecutionContext> & OutContext)
```

[Разбор связанной реализации](symbols-0850.md#sym-849194)

<a id="sym-849447"></a>

## FAvaTransitionBehaviorInstance::ValidateTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 79 · prototype

```
bool FAvaTransitionBehaviorInstance::ValidateTransitionScene()
```

[Разбор связанной реализации](symbols-0850.md#sym-849195)

<a id="sym-849448"></a>

## FAvaTransitionBehaviorInstance::UpdateTransitionLayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 81 · prototype

```
void FAvaTransitionBehaviorInstance::UpdateTransitionLayers(const IAvaTransitionBehavior * InBehavior)
```

[Разбор связанной реализации](symbols-0850.md#sym-849196)

<a id="sym-849449"></a>

## FAvaTransitionBehaviorInstance::MakeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstance.h, строка 83 · prototype

```
bool FAvaTransitionBehaviorInstance::MakeContext(IAvaTransitionBehavior * InBehavior,TOptional<FAvaTransitionExecutionContext> & OutContext)
```

[Разбор связанной реализации](symbols-0850.md#sym-849197)

<a id="sym-849450"></a>

## FAvaTransitionBehaviorInstanceCache::GetTransitionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstanceCache.h, строка 14 · prototype

```
const FAvaTransitionContext * FAvaTransitionBehaviorInstanceCache::GetTransitionContext() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849199)

<a id="sym-849451"></a>

## FAvaTransitionBehaviorInstanceCache::GetTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstanceCache.h, строка 16 · prototype

```
IAvaTransitionBehavior * FAvaTransitionBehaviorInstanceCache::GetTransitionBehavior() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849200)

<a id="sym-849452"></a>

## FAvaTransitionBehaviorInstanceCache::SetCachedInstanceDataFromContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstanceCache.h, строка 18 · prototype

```
void FAvaTransitionBehaviorInstanceCache::SetCachedInstanceDataFromContext(const FStateTreeExecutionContext & InExecutionContext)
```

[Разбор связанной реализации](symbols-0850.md#sym-849201)

<a id="sym-849453"></a>

## FAvaTransitionBehaviorInstanceCache::ClearCachedInstanceData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/AvaTransitionBehaviorInstanceCache.h, строка 20 · prototype

```
void FAvaTransitionBehaviorInstanceCache::ClearCachedInstanceData()
```

[Разбор связанной реализации](symbols-0850.md#sym-849202)

<a id="sym-849454"></a>

## IAvaTransitionBehavior::AsUObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/IAvaTransitionBehavior.h, строка 31 · prototype

```
UObject & IAvaTransitionBehavior::AsUObject()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849455"></a>

## IAvaTransitionBehavior::GetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/IAvaTransitionBehavior.h, строка 34 · prototype

```
UAvaTransitionTree * IAvaTransitionBehavior::GetTransitionTree() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849456"></a>

## IAvaTransitionBehavior::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/IAvaTransitionBehavior.h, строка 38 · prototype

```
FAvaTagHandle IAvaTransitionBehavior::GetTransitionLayer() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849457"></a>

## IAvaTransitionBehavior::SetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/IAvaTransitionBehavior.h, строка 41 · prototype

```
void IAvaTransitionBehavior::SetTransitionLayer(FAvaTagHandle InTransitionLayer)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849458"></a>

## IAvaTransitionBehavior::SetEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/IAvaTransitionBehavior.h, строка 44 · prototype

```
void IAvaTransitionBehavior::SetEnabled(bool bInEnabled)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849459"></a>

## IAvaTransitionBehavior::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/IAvaTransitionBehavior.h, строка 47 · prototype

```
bool IAvaTransitionBehavior::IsEnabled() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849460"></a>

## IAvaTransitionBehavior::GetInstancingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/IAvaTransitionBehavior.h, строка 51 · prototype

```
EAvaTransitionInstancingMode IAvaTransitionBehavior::GetInstancingMode() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849461"></a>

## IAvaTransitionBehavior::SetInstancingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/IAvaTransitionBehavior.h, строка 54 · prototype

```
void IAvaTransitionBehavior::SetInstancingMode(EAvaTransitionInstancingMode InInstancingMode)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849462"></a>

## IAvaTransitionBehavior::GetStateTreeReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/IAvaTransitionBehavior.h, строка 57 · prototype

```
const FStateTreeReference & IAvaTransitionBehavior::GetStateTreeReference() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849463"></a>

## IAvaTransitionBehavior::ForEachDetailsEditableProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Behavior/IAvaTransitionBehavior.h, строка 66 · prototype

```
void IAvaTransitionBehavior::ForEachDetailsEditableProperty(TFunctionRef<void (const FPropertyContext &)> InFunc) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849464"></a>

## FAvaTransitionCondition::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionCondition.h, строка 19 · function

```
bool FAvaTransitionCondition::Link(FStateTreeLinker & InLinker)
```

Возвращает результат LinkNode с аргументами InLinker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает LinkNode(InLinker)
```

<a id="sym-849465"></a>

## UAvaTransitionConditionBlueprint::TestCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionConditionBlueprint.h, строка 17 · prototype

```
bool UAvaTransitionConditionBlueprint::TestCondition(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849203)

Комментарий исходника

```
~ Begin UStateTreeConditionBlueprintBase
```

<a id="sym-849466"></a>

## UAvaTransitionConditionBlueprint::GetBehaviorInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionConditionBlueprint.h, строка 21 · prototype

```
const FAvaTransitionBehaviorInstanceCache & UAvaTransitionConditionBlueprint::GetBehaviorInstanceCache() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849204)

Комментарий исходника

```
~ Begin IAvaTransitionNodeInterface
```

<a id="sym-849467"></a>

## FAvaTransitionLayerCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionLayerCondition.h, строка 33 · prototype

```
FText FAvaTransitionLayerCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849205)

<a id="sym-849468"></a>

## FAvaTransitionLayerCondition::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionLayerCondition.h, строка 35 · function

```
const UStruct * FAvaTransitionLayerCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-849469"></a>

## FAvaTransitionLayerCondition::QueryBehaviorInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionLayerCondition.h, строка 39 · prototype

```
TArray<const FAvaTransitionBehaviorInstance * > FAvaTransitionLayerCondition::QueryBehaviorInstances(const FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849206)

Комментарий исходника

```
Gets all the Behavior Instances that match the Layer Query. Always excludes the Instance belonging to this Transition
```

<a id="sym-849470"></a>

## FAvaTransitionLayerMatchCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionLayerMatchCondition.h, строка 23 · prototype

```
FText FAvaTransitionLayerMatchCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849207)

<a id="sym-849471"></a>

## FAvaTransitionLayerMatchCondition::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionLayerMatchCondition.h, строка 25 · function

```
const UStruct * FAvaTransitionLayerMatchCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-849472"></a>

## FAvaTransitionLayerMatchCondition::TestCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionLayerMatchCondition.h, строка 29 · prototype

```
bool FAvaTransitionLayerMatchCondition::TestCondition(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849208)

Комментарий исходника

```
~ Begin FStateTreeConditionBase
```

<a id="sym-849473"></a>

## FAvaTransitionSceneMatchCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionSceneMatchCondition.h, строка 27 · prototype

```
FText FAvaTransitionSceneMatchCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849210)

<a id="sym-849474"></a>

## FAvaTransitionSceneMatchCondition::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionSceneMatchCondition.h, строка 29 · function

```
const UStruct * FAvaTransitionSceneMatchCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-849475"></a>

## FAvaTransitionSceneMatchCondition::TestCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionSceneMatchCondition.h, строка 33 · prototype

```
bool FAvaTransitionSceneMatchCondition::TestCondition(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849211)

Комментарий исходника

```
~ Begin FStateTreeConditionBase
```

<a id="sym-849476"></a>

## FAvaTransitionStateMatchCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionStateMatchCondition.h, строка 27 · prototype

```
FText FAvaTransitionStateMatchCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849213)

<a id="sym-849477"></a>

## FAvaTransitionStateMatchCondition::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionStateMatchCondition.h, строка 29 · function

```
const UStruct * FAvaTransitionStateMatchCondition::GetInstanceDataType() const
```

Возвращает результат FAvaTransitionStateMatchConditionInstanceData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FAvaTransitionStateMatchConditionInstanceData::StaticStruct()
```

<a id="sym-849478"></a>

## FAvaTransitionStateMatchCondition::TestCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionStateMatchCondition.h, строка 33 · prototype

```
bool FAvaTransitionStateMatchCondition::TestCondition(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849214)

Комментарий исходника

```
~ Begin FStateTreeConditionBase
```

<a id="sym-849479"></a>

## FAvaTransitionTypeMatchCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionTypeMatchCondition.h, строка 27 · prototype

```
FText FAvaTransitionTypeMatchCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849216)

<a id="sym-849480"></a>

## FAvaTransitionTypeMatchCondition::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionTypeMatchCondition.h, строка 29 · function

```
const UStruct * FAvaTransitionTypeMatchCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-849481"></a>

## FAvaTransitionTypeMatchCondition::TestCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Conditions/AvaTransitionTypeMatchCondition.h, строка 33 · prototype

```
bool FAvaTransitionTypeMatchCondition::TestCondition(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849217)

Комментарий исходника

```
~ Begin FStateTreeConditionBase
```

<a id="sym-849482"></a>

## FAvaTransitionExecutorBuilder::FAvaTransitionExecutorBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/AvaTransitionExecutorBuilder.h, строка 19 · prototype

```
FAvaTransitionExecutorBuilder::FAvaTransitionExecutorBuilder()
```

[Разбор связанной реализации](symbols-0850.md#sym-849272)

<a id="sym-849483"></a>

## FAvaTransitionExecutorBuilder::SetContextName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/AvaTransitionExecutorBuilder.h, строка 21 · prototype

```
FAvaTransitionExecutorBuilder & FAvaTransitionExecutorBuilder::SetContextName(const FString & InContextName)
```

[Разбор связанной реализации](symbols-0850.md#sym-849273)

<a id="sym-849484"></a>

## FAvaTransitionExecutorBuilder::AddEnterInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/AvaTransitionExecutorBuilder.h, строка 23 · prototype

```
FAvaTransitionExecutorBuilder & FAvaTransitionExecutorBuilder::AddEnterInstance(FAvaTransitionBehaviorInstance & InInstance)
```

[Разбор связанной реализации](symbols-0850.md#sym-849274)

<a id="sym-849485"></a>

## FAvaTransitionExecutorBuilder::AddExitInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/AvaTransitionExecutorBuilder.h, строка 25 · prototype

```
FAvaTransitionExecutorBuilder & FAvaTransitionExecutorBuilder::AddExitInstance(FAvaTransitionBehaviorInstance & InInstance)
```

[Разбор связанной реализации](symbols-0850.md#sym-849275)

<a id="sym-849486"></a>

## FAvaTransitionExecutorBuilder::SetNullInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/AvaTransitionExecutorBuilder.h, строка 33 · prototype

```
FAvaTransitionExecutorBuilder & FAvaTransitionExecutorBuilder::SetNullInstance(FAvaTransitionBehaviorInstance & InInstance)
```

[Разбор связанной реализации](symbols-0850.md#sym-849276)

Комментарий исходника

```
Optional: Sets a null instance to use as "no transition"
This is used as filler if there are missing behavior instances in a layer.
For example if there is an Enter Instance for a layer, but there was no Exit Instance added for that layer,
a Null Instance is created for that Layer
```

<a id="sym-849487"></a>

## FAvaTransitionExecutorBuilder::SetOnFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/AvaTransitionExecutorBuilder.h, строка 36 · prototype

```
FAvaTransitionExecutorBuilder & FAvaTransitionExecutorBuilder::SetOnFinished(FSimpleDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0850.md#sym-849277)

Комментарий исходника

```
Set the delegate to call when the Transition finishes
```

<a id="sym-849488"></a>

## FAvaTransitionExecutorBuilder::Build

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/AvaTransitionExecutorBuilder.h, строка 38 · prototype

```
TSharedRef<IAvaTransitionExecutor> FAvaTransitionExecutorBuilder::Build(UAvaTransitionSubsystem & InTransitionSubsystem)
```

[Разбор связанной реализации](symbols-0850.md#sym-849278)

<a id="sym-849489"></a>

## IAvaTransitionExecutor::~IAvaTransitionExecutor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/IAvaTransitionExecutor.h, строка 17 · prototype

```
IAvaTransitionExecutor::~IAvaTransitionExecutor()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-849490"></a>

## IAvaTransitionExecutor::GetBehaviorInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/IAvaTransitionExecutor.h, строка 20 · prototype

```
TArray<const FAvaTransitionBehaviorInstance * > IAvaTransitionExecutor::GetBehaviorInstances(const FAvaTransitionLayerComparator & InComparator) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849491"></a>

## IAvaTransitionExecutor::ForEachBehaviorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/IAvaTransitionExecutor.h, строка 23 · prototype

```
void IAvaTransitionExecutor::ForEachBehaviorInstance(TFunctionRef<void (const FAvaTransitionBehaviorInstance &)> InCallable) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849492"></a>

## IAvaTransitionExecutor::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/IAvaTransitionExecutor.h, строка 26 · prototype

```
void IAvaTransitionExecutor::Start()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849493"></a>

## IAvaTransitionExecutor::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/IAvaTransitionExecutor.h, строка 29 · prototype

```
void IAvaTransitionExecutor::Stop()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849494"></a>

## IAvaTransitionExecutor::GetOnTransitionStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Execution/IAvaTransitionExecutor.h, строка 31 · function

```
TMulticastDelegate<void (const IAvaTransitionExecutor &)> & IAvaTransitionExecutor::GetOnTransitionStart()
```

Границы Ctags · строки 31–34

```
33 Возвращает OnTransitionStart
```

<a id="sym-849495"></a>

## IAvaTransitionExtension::CTransitionExtensionProvider::Requires

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/IAvaTransitionExtension.h, строка 32 · prototype

```
decltype(OutIdentifier=T::ExtensionIdentifier) IAvaTransitionExtension::CTransitionExtensionProvider::Requires(FName & OutIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-849496"></a>

## IAvaTransitionModule::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/IAvaTransitionModule.h, строка 16 · function

```
bool IAvaTransitionModule::IsLoaded()
```

AST · строки 16–19

```
18 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-849497"></a>

## IAvaTransitionModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/IAvaTransitionModule.h, строка 21 · function

```
IAvaTransitionModule & IAvaTransitionModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IAvaTransitionModule>(ModuleName)
```

<a id="sym-849498"></a>

## IAvaTransitionModule::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/IAvaTransitionModule.h, строка 27 · prototype

```
IAvaTransitionModule::DECLARE_DELEGATE_OneParam(FOnValidateTransitionTree,UAvaTransitionTree *)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValidateTransitionTree,UAvaTransitionTree *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-849499"></a>

## IAvaTransitionModule::GetOnValidateTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/IAvaTransitionModule.h, строка 28 · prototype

```
FOnValidateTransitionTree & IAvaTransitionModule::GetOnValidateTransitionTree()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849500"></a>

## IAvaTransitionNodeInterface::GetBehaviorInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/IAvaTransitionNodeInterface.h, строка 22 · prototype

```
const FAvaTransitionBehaviorInstanceCache & IAvaTransitionNodeInterface::GetBehaviorInstanceCache() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849501"></a>

## UAvaTransitionRenderingSubsystem::ShowLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Rendering/AvaTransitionRenderingSubsystem.h, строка 21 · prototype

```
void UAvaTransitionRenderingSubsystem::ShowLevel(TObjectKey<ULevel> InLevel)
```

[Разбор связанной реализации](symbols-0850.md#sym-849324)

<a id="sym-849502"></a>

## UAvaTransitionRenderingSubsystem::HideLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Rendering/AvaTransitionRenderingSubsystem.h, строка 22 · prototype

```
void UAvaTransitionRenderingSubsystem::HideLevel(TObjectKey<ULevel> InLevel)
```

[Разбор связанной реализации](symbols-0850.md#sym-849326)

<a id="sym-849503"></a>

## UAvaTransitionRenderingSubsystem::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Rendering/AvaTransitionRenderingSubsystem.h, строка 24 · prototype

```
void UAvaTransitionRenderingSubsystem::SetupView(FSceneView & InView)
```

[Разбор связанной реализации](symbols-0850.md#sym-849327)

<a id="sym-849504"></a>

## FAvaTransitionDelayTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionDelayTask.h, строка 41 · prototype

```
FText FAvaTransitionDelayTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849332)

<a id="sym-849505"></a>

## FAvaTransitionDelayTask::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionDelayTask.h, строка 43 · function

```
const UStruct * FAvaTransitionDelayTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-849506"></a>

## FAvaTransitionDelayTask::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionDelayTask.h, строка 44 · prototype

```
bool FAvaTransitionDelayTask::Link(FStateTreeLinker & InLinker)
```

[Разбор связанной реализации](symbols-0850.md#sym-849333)

<a id="sym-849507"></a>

## FAvaTransitionDelayTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionDelayTask.h, строка 48 · prototype

```
EStateTreeRunStatus FAvaTransitionDelayTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849334)

Комментарий исходника

```
~ Begin FStateTreeTaskBase
```

<a id="sym-849508"></a>

## FAvaTransitionDelayTask::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionDelayTask.h, строка 49 · prototype

```
EStateTreeRunStatus FAvaTransitionDelayTask::Tick(FStateTreeExecutionContext & InContext,const float InDeltaTime) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849335)

<a id="sym-849509"></a>

## FAvaTransitionDelayTask::WaitForDelayCompletion

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionDelayTask.h, строка 52 · prototype

```
EStateTreeRunStatus FAvaTransitionDelayTask::WaitForDelayCompletion(FStateTreeExecutionContext & InContext,FInstanceDataType & InInstanceData) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849336)

<a id="sym-849510"></a>

## FAvaTransitionDelayTask::ShouldHideLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionDelayTask.h, строка 54 · prototype

```
bool FAvaTransitionDelayTask::ShouldHideLevel(const FStateTreeExecutionContext & InContext,const FInstanceDataType & InInstanceData) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849337)

<a id="sym-849511"></a>

## FAvaTransitionDiscardSceneTask::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionDiscardSceneTask.h, строка 22 · function

```
const UStruct * FAvaTransitionDiscardSceneTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-849512"></a>

## FAvaTransitionDiscardSceneTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionDiscardSceneTask.h, строка 26 · prototype

```
EStateTreeRunStatus FAvaTransitionDiscardSceneTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849338)

Комментарий исходника

```
~ Begin FStateTreeTaskBase
```

<a id="sym-849513"></a>

## FAvaTransitionLayerTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionLayerTask.h, строка 31 · prototype

```
FText FAvaTransitionLayerTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849339)

<a id="sym-849514"></a>

## FAvaTransitionLayerTask::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionLayerTask.h, строка 33 · function

```
const UStruct * FAvaTransitionLayerTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-849515"></a>

## FAvaTransitionLayerTask::QueryBehaviorInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionLayerTask.h, строка 37 · prototype

```
TArray<const FAvaTransitionBehaviorInstance * > FAvaTransitionLayerTask::QueryBehaviorInstances(const FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849340)

Комментарий исходника

```
Gets all the Behavior Instances that match the Layer Query. Always excludes the Instance belonging to this Transition
```

<a id="sym-849516"></a>

## FAvaTransitionTask::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionTask.h, строка 19 · function

```
bool FAvaTransitionTask::Link(FStateTreeLinker & InLinker)
```

Возвращает результат LinkNode с аргументами InLinker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает LinkNode(InLinker)
```

<a id="sym-849517"></a>

## UAvaTransitionTaskBlueprint::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionTaskBlueprint.h, строка 17 · prototype

```
EStateTreeRunStatus UAvaTransitionTaskBlueprint::EnterState(FStateTreeExecutionContext & InExecutionContext,const FStateTreeTransitionResult & InTransition)
```

[Разбор связанной реализации](symbols-0850.md#sym-849341)

Комментарий исходника

```
~ Begin UStateTreeTaskBlueprintBase
```

<a id="sym-849518"></a>

## UAvaTransitionTaskBlueprint::ExitState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionTaskBlueprint.h, строка 18 · prototype

```
void UAvaTransitionTaskBlueprint::ExitState(FStateTreeExecutionContext & InExecutionContext,const FStateTreeTransitionResult & InTransition)
```

[Разбор связанной реализации](symbols-0850.md#sym-849342)

<a id="sym-849519"></a>

## UAvaTransitionTaskBlueprint::GetBehaviorInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionTaskBlueprint.h, строка 22 · prototype

```
const FAvaTransitionBehaviorInstanceCache & UAvaTransitionTaskBlueprint::GetBehaviorInstanceCache() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849343)

Комментарий исходника

```
~ Begin IAvaTransitionNodeInterface
```

<a id="sym-849520"></a>

## FAvaTransitionWaitForLayerTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionWaitForLayerTask.h, строка 33 · prototype

```
FText FAvaTransitionWaitForLayerTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849344)

<a id="sym-849521"></a>

## FAvaTransitionWaitForLayerTask::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionWaitForLayerTask.h, строка 35 · function

```
const UStruct * FAvaTransitionWaitForLayerTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-849522"></a>

## FAvaTransitionWaitForLayerTask::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionWaitForLayerTask.h, строка 36 · prototype

```
bool FAvaTransitionWaitForLayerTask::Link(FStateTreeLinker & InLinker)
```

[Разбор связанной реализации](symbols-0850.md#sym-849345)

<a id="sym-849523"></a>

## FAvaTransitionWaitForLayerTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionWaitForLayerTask.h, строка 40 · prototype

```
EStateTreeRunStatus FAvaTransitionWaitForLayerTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849346)

Комментарий исходника

```
~ Begin FStateTreeTaskBase
```

<a id="sym-849524"></a>

## FAvaTransitionWaitForLayerTask::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionWaitForLayerTask.h, строка 41 · prototype

```
EStateTreeRunStatus FAvaTransitionWaitForLayerTask::Tick(FStateTreeExecutionContext & InContext,const float InDeltaTime) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849347)

<a id="sym-849525"></a>

## FAvaTransitionWaitForLayerTask::WaitForLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionWaitForLayerTask.h, строка 44 · prototype

```
EStateTreeRunStatus FAvaTransitionWaitForLayerTask::WaitForLayer(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849348)

<a id="sym-849526"></a>

## FAvaTransitionWaitForLayerTask::ShouldHideLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/Public/Tasks/AvaTransitionWaitForLayerTask.h, строка 46 · prototype

```
bool FAvaTransitionWaitForLayerTask::ShouldHideLevel(const FStateTreeExecutionContext & InContext,const FAvaTransitionWaitForLayerTask::FInstanceDataType & InInstanceData) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849350)

<a id="sym-849527"></a>

## FAvaTransitionActions::FAvaTransitionActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionActions.cpp, строка 7 · function

```
FAvaTransitionActions::FAvaTransitionActions(FAvaTransitionEditorViewModel & InOwner)
```

AST · строки 7–10

```
8 Инициализирует — : Owner(InOwner)
9 Пустое тело функции.
```

<a id="sym-849528"></a>

## FAvaTransitionActions::IsEditMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionActions.cpp, строка 12 · function

```
bool FAvaTransitionActions::IsEditMode() const
```

AST · строки 12–15

```
14 Возвращает !Owner.GetSharedData()->IsReadOnly()
```

<a id="sym-849529"></a>

## FAvaTransitionActions::FAvaTransitionActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionActions.h, строка 13 · prototype

```
FAvaTransitionActions::FAvaTransitionActions(FAvaTransitionEditorViewModel & InOwner)
```

[Разбор связанной реализации](symbols-0850.md#sym-849527)

<a id="sym-849530"></a>

## FAvaTransitionActions::~FAvaTransitionActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionActions.h, строка 15 · prototype

```
FAvaTransitionActions::~FAvaTransitionActions()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-849531"></a>

## FAvaTransitionActions::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionActions.h, строка 17 · prototype

```
void FAvaTransitionActions::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849532"></a>

## FAvaTransitionActions::IsEditMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionActions.h, строка 19 · prototype

```
bool FAvaTransitionActions::IsEditMode() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849528)

<a id="sym-849533"></a>

## UE::AvaTransitionEditor::Private::RemoveNestedStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 25 · function

```
void UE::AvaTransitionEditor::Private::RemoveNestedStates(TArray<UStateTreeState * > & InStates)
```

AST · строки 25–46

```
27 Объявляет — TSet<UStateTreeState*> UniqueStates(InStates);
29 Цикл — for (TArray<UStateTreeState*>::TIterator StateIterator(InStates); StateIterator; ++StateIterator)
31   Объявляет — UStateTreeState* State = *StateIterator;
32   Вызывает check(State)
35   Объявляет — UStateTreeState* StateParent = State->Parent;
36   Цикл с условием — while (StateParent)
38     Если (UniqueStates.Contains(StateParent))
40       Вызывает StateIterator.RemoveCurrent()
41       Выходит из ближайшего цикла или switch — break;
43     Записывает в StateParent значение StateParent->Parent
```

<a id="sym-849534"></a>

## UE::AvaTransitionEditor::Private::IsStateDescendantOf

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 48 · function

```
bool UE::AvaTransitionEditor::Private::IsStateDescendantOf(const UStateTreeState * InState,const UStateTreeState * InParentState)
```

AST · строки 48–63

```
50 Объявляет — TArray<const UStateTreeState*> States = { InParentState };
51 Цикл с условием — while (!States.IsEmpty())
53   Если (const UStateTreeState* CurrentState = States.Pop(EAllowShrinking::No))
55     Если (CurrentState == InState)
57       Возвращает true
59     Вызывает States.Append(CurrentState->Children)
62 Возвращает false
```

<a id="sym-849535"></a>

## UE::AvaTransitionEditor::Private::ModifyObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 65 · function

```
TSet<UObject * > UE::AvaTransitionEditor::Private::ModifyObjects(UStateTreeEditorData * InEditorData,UStateTreeState * InParentState,TConstArrayView<UStateTreeState * > InStates)
```

AST · строки 65–108

```
67 Объявляет — TSet<UObject*> ModifiedObjects;
68 Вызывает ModifiedObjects.Reserve(InStates.Num() + 1)
70 Объявляет — auto ModifyObject = [&ModifiedObjects](UObject* InObjectChecked) { bool bIsAlreadyInSet = false; ModifiedObjects.Add(InObjectChecked, &bIsAlreadyInSet); if (!bIsAlreadyInSet) { InObjectChecked->Modify(); } };
81 Объявляет — TArray<TObjectPtr<UStateTreeState>>* TargetChildren;
82 Если (InParentState)
84   Вызывает ModifyObject(InParentState)
85   Записывает в TargetChildren значение &InParentState->Children
87 Иначе
89   Вызывает ModifyObject(InEditorData)
90   Записывает в TargetChildren значение &InEditorData->SubTrees
93 Перебор — for (UStateTreeState* State : InStates)
95   Вызывает check(State)
96   Вызывает State->Modify()
97   Если (State->Parent)
99     Вызывает ModifyObject(State->Parent)
101   Иначе
103     Вызывает ModifyObject(InEditorData)
107 Возвращает ModifiedObjects
```

<a id="sym-849536"></a>

## UE::AvaTransitionEditor::Private::ModifyObjects::__anon5840c1790102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 71 · function

```
UE::AvaTransitionEditor::Private::ModifyObjects::__anon5840c1790102(UObject* InObjectChecked)
```

Лямбда AST · строки 71–79

```
70 Захват лямбды — [&ModifiedObjects]
72 Объявляет — bool bIsAlreadyInSet = false;
73 Вызывает ModifiedObjects.Add(InObjectChecked, &bIsAlreadyInSet)
75 Если (!bIsAlreadyInSet)
77   Вызывает InObjectChecked->Modify()
```

<a id="sym-849537"></a>

## UE::AvaTransitionEditor::Private::RefreshViewModels

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 110 · function

```
void UE::AvaTransitionEditor::Private::RefreshViewModels(FAvaTransitionEditorViewModel & InEditorViewModel,const TSet<UObject * > & InObjects)
```

AST · строки 110–133

```
112 Объявляет — TSharedRef<FAvaTransitionViewModelRegistryCollection> RegistryCollection = InEditorViewModel.GetSharedData()->GetRegistryCollection();
114 Объявляет — TArray<TSharedRef<FAvaTransitionViewModel>> ViewModels;
115 Вызывает ViewModels.Reserve(InObjects.Num())
117 Перебор — for (UObject* Object : InObjects)
119   Если (TSharedPtr<FAvaTransitionViewModel> ViewModel = RegistryCollection->FindViewModel(Object))
121     Вызывает ViewModels.Add(ViewModel.ToSharedRef())
126 Вызывает UE::AvaTransitionEditor::RemoveNestedViewModels(ViewModels)
128 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& ViewModel : ViewModels)
131   Вызывает ViewModel->Refresh()
```

<a id="sym-849538"></a>

## UE::AvaTransitionEditor::Private::OnStatesAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 135 · function

```
void UE::AvaTransitionEditor::Private::OnStatesAdded(FAvaTransitionEditorViewModel & InEditorViewModel,TConstArrayView<UStateTreeState * > InStates)
```

AST · строки 135–154

```
137 Объявляет — TArray<TSharedPtr<FAvaTransitionViewModel>> StateViewModels;
138 Вызывает StateViewModels.Reserve(InStates.Num())
140 Объявляет — TSharedRef<FAvaTransitionViewModelRegistryCollection> RegistryCollection = InEditorViewModel.GetSharedData()->GetRegistryCollection();
142 Перебор — for (UStateTreeState* State : InStates)
145   Если (TSharedPtr<FAvaTransitionViewModel> StateViewModel = RegistryCollection->FindViewModel(State))
147     Вызывает StateViewModels.Add(StateViewModel)
151 Вызывает InEditorViewModel.GetSelection()->SetSelectedItems(StateViewModels)
152 Вызывает InEditorViewModel.UpdateTree()
153 Вызывает InEditorViewModel.RefreshTreeView()
```

<a id="sym-849539"></a>

## FAvaTransitionStateActions::CanAddStatesFromDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 157 · function

```
bool FAvaTransitionStateActions::CanAddStatesFromDrop(const TSharedRef<FAvaTransitionViewModel> & InTarget,const FAvaTransitionStateDragDropOp & InStateDragDropOp)
```

AST · строки 157–181

```
159 Объявляет — TConstArrayView<TSharedRef<FAvaTransitionStateViewModel>> StateViewModels = InStateDragDropOp.GetStateViewModels();
160 Если (StateViewModels.IsEmpty())
162   Возвращает false
166 Если (InStateDragDropOp.ShouldDuplicateStates())
168   Возвращает true
171 Перебор — for (const TSharedRef<FAvaTransitionStateViewModel>& StateViewModel : StateViewModels)
174   Если (UE::AvaTransitionEditor::IsDescendantOf(InTarget, StateViewModel))
176     Возвращает false
180 Возвращает true
```

<a id="sym-849540"></a>

## FAvaTransitionStateActions::AddStatesFromDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 183 · function

```
bool FAvaTransitionStateActions::AddStatesFromDrop(const TSharedRef<FAvaTransitionViewModel> & InTarget,EItemDropZone InDropZone,const FAvaTransitionStateDragDropOp & InStateDragDropOp)
```

AST · строки 183–225

```
185 Объявляет — TConstArrayView<TSharedRef<FAvaTransitionStateViewModel>> StateViewModels = InStateDragDropOp.GetStateViewModels();
186 Если (StateViewModels.IsEmpty())
188   Возвращает false
191 Объявляет — TArray<UStateTreeState*> States;
192 Вызывает States.Reserve(StateViewModels.Num())
194 Объявляет — const bool bDuplicateStates = InStateDragDropOp.ShouldDuplicateStates();
196 Перебор — for (const TSharedRef<FAvaTransitionStateViewModel>& StateViewModel : StateViewModels)
198   Если (!bDuplicateStates && UE::AvaTransitionEditor::IsDescendantOf(InTarget, StateViewModel))
200     Переходит к следующей итерации — continue;
203   Если (UStateTreeState* State = StateViewModel->GetState())
205     Вызывает States.Add(State)
209 Если (States.IsEmpty())
211   Возвращает false
214 Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveStates", "Move States"));
216 Если (bDuplicateStates)
218   Перебор — for (UStateTreeState*& State : States)
220     Записывает в State значение DuplicateObject<UStateTreeState>(State, State->GetOuter())
224 Возвращает AddStates(InTarget, InDropZone, MoveTemp(States))
```

<a id="sym-849541"></a>

## FAvaTransitionStateActions::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 227 · function

```
void FAvaTransitionStateActions::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 227–277

```
229 Объявляет — const FAvaTransitionEditorCommands& Commands = FAvaTransitionEditorCommands::Get();
231 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
233 Вызывает InCommandList->MapAction(Commands.AddComment , FExecuteAction::CreateSP(this, &FAvaTransitionStateActions::AddStateComment) , FCanExecuteAction::CreateSP(this, &FAvaTransitionStateActions::CanAddStateComment) , FGetActionCheckState() , FIsActionButtonVisible::CreateSP(this, &FAvaTransitionStateActions::CanAddStateComment))
239 Вызывает InCommandList->MapAction(Commands.RemoveComment , FExecuteAction::CreateSP(this, &FAvaTransitionStateActions::RemoveStateComment) , FCanExecuteAction::CreateSP(this, &FAvaTransitionStateActions::CanRemoveStateComment) , FGetActionCheckState() , FIsActionButtonVisible::CreateSP(this, &FAvaTransitionStateActions::CanRemoveStateComment))
245 Вызывает InCommandList->MapAction(Commands.AddSiblingState , FExecuteAction::CreateSP(this, &FAvaTransitionStateActions::AddState, EItemDropZone::BelowItem) , FCanExecuteAction::CreateSP(this, &FAvaTransitionActions::IsEditMode))
249 Вызывает InCommandList->MapAction(Commands.AddChildState , FExecuteAction::CreateSP(this, &FAvaTransitionStateActions::AddState, EItemDropZone::OntoItem) , FCanExecuteAction::CreateSP(this, &FAvaTransitionActions::IsEditMode))
253 Вызывает InCommandList->MapAction(Commands.EnableStates , FExecuteAction::CreateSP(this, &FAvaTransitionStateActions::ToggleEnableStates) , FCanExecuteAction::CreateSP(this, &FAvaTransitionStateActions::CanEditSelectedStates) , FIsActionChecked::CreateSP(this, &FAvaTransitionStateActions::AreStatesEnabled))
258 Вызывает InCommandList->MapAction(GenericCommands.Cut , FExecuteAction::CreateSP(this, &FAvaTransitionStateActions::CopyStates, /*bDeleteStatesAfterCopy*/true) , FCanExecuteAction::CreateSP(this, &FAvaTransitionStateActions::CanEditSelectedStates))
263 Вызывает InCommandList->MapAction(GenericCommands.Copy , FExecuteAction::CreateSP(this, &FAvaTransitionStateActions::CopyStates, /*bDeleteStatesAfterCopy*/false) , FCanExecuteAction::CreateSP(this, &FAvaTransitionStateActions::HasSelectedStates))
267 Вызывает InCommandList->MapAction(GenericCommands.Paste , FExecuteAction::CreateSP(this, &FAvaTransitionStateActions::PasteStates))
270 Вызывает InCommandList->MapAction(GenericCommands.Duplicate , FExecuteAction::CreateSP(this, &FAvaTransitionStateActions::DuplicateStates) , FCanExecuteAction::CreateSP(this, &FAvaTransitionStateActions::CanEditSelectedStates))
274 Вызывает InCommandList->MapAction(GenericCommands.Delete , FExecuteAction::CreateSP(this, &FAvaTransitionStateActions::DeleteStates) , FCanExecuteAction::CreateSP(this, &FAvaTransitionStateActions::CanEditSelectedStates))
```

<a id="sym-849542"></a>

## FAvaTransitionStateActions::GetSelectedViewModels

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 279 · function

```
TConstArrayView<TSharedRef<FAvaTransitionViewModel>> FAvaTransitionStateActions::GetSelectedViewModels() const
```

AST · строки 279–282

```
281 Возвращает Owner.GetSelection()->GetSelectedItems()
```

<a id="sym-849543"></a>

## FAvaTransitionStateActions::GetSelectedStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 284 · function

```
TArray<UStateTreeState * > FAvaTransitionStateActions::GetSelectedStates() const
```

AST · строки 284–305

```
286 Объявляет — TConstArrayView<TSharedRef<FAvaTransitionViewModel>> SelectedItems = GetSelectedViewModels();
288 Объявляет — TArray<UStateTreeState*> States;
289 Вызывает States.Reserve(SelectedItems.Num())
291 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& SelectedViewModel : SelectedItems)
293   Если (IAvaTransitionObjectExtension* ObjectExtension = SelectedViewModel->CastTo<IAvaTransitionObjectExtension>())
295     Если (UStateTreeState* State = Cast<UStateTreeState>(ObjectExtension->GetObject()))
297       Вызывает States.Add(State)
302 Вызывает UE::AvaTransitionEditor::Private::RemoveNestedStates(States)
304 Возвращает States
```

<a id="sym-849544"></a>

## FAvaTransitionStateActions::GetLastSelectedStateViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 307 · function

```
TSharedPtr<FAvaTransitionStateViewModel> FAvaTransitionStateActions::GetLastSelectedStateViewModel() const
```

AST · строки 307–320

```
309 Объявляет — TConstArrayView<TSharedRef<FAvaTransitionViewModel>> SelectedViewModels = GetSelectedViewModels();
311 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& ViewModel : ReverseIterate(SelectedViewModels))
313   Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = UE::AvaCore::CastSharedPtr<FAvaTransitionStateViewModel>(ViewModel))
315     Возвращает StateViewModel
319 Возвращает nullptr
```

<a id="sym-849545"></a>

## FAvaTransitionStateActions::HasSelectedStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 322 · function

```
bool FAvaTransitionStateActions::HasSelectedStates() const
```

AST · строки 322–325

```
324 Возвращает GetLastSelectedStateViewModel().IsValid()
```

<a id="sym-849546"></a>

## FAvaTransitionStateActions::CanEditSelectedStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 327 · function

```
bool FAvaTransitionStateActions::CanEditSelectedStates() const
```

AST · строки 327–330

```
329 Возвращает IsEditMode() && HasSelectedStates()
```

<a id="sym-849547"></a>

## FAvaTransitionStateActions::CanAddStateComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 332 · function

```
bool FAvaTransitionStateActions::CanAddStateComment() const
```

AST · строки 332–349

```
334 Если (!IsEditMode())
336   Возвращает false
339 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& ViewModel : GetSelectedViewModels())
341   Объявляет — TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = UE::AvaCore::CastSharedPtr<FAvaTransitionStateViewModel>(ViewModel);
342   Если (StateViewModel && StateViewModel->GetComment().IsEmpty())
344     Возвращает true
348 Возвращает false
```

<a id="sym-849548"></a>

## FAvaTransitionStateActions::AddStateComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 351 · function

```
void FAvaTransitionStateActions::AddStateComment()
```

AST · строки 351–367

```
353 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddStateComment", "Add State Comment"));
355 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& ViewModel : GetSelectedViewModels())
357   Объявляет — TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = UE::AvaCore::CastSharedPtr<FAvaTransitionStateViewModel>(ViewModel);
358   Если (StateViewModel && StateViewModel->GetComment().IsEmpty())
360     Объявляет — FString StateDescription = StateViewModel->GetStateDescription().ToString();
362     Вызывает StateViewModel->SetComment(StateDescription.IsEmpty() ? TEXT("Default comment") : StateDescription)
```

<a id="sym-849549"></a>

## FAvaTransitionStateActions::CanRemoveStateComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 369 · function

```
bool FAvaTransitionStateActions::CanRemoveStateComment() const
```

AST · строки 369–386

```
371 Если (!IsEditMode())
373   Возвращает false
376 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& ViewModel : GetSelectedViewModels())
378   Объявляет — TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = UE::AvaCore::CastSharedPtr<FAvaTransitionStateViewModel>(ViewModel);
379   Если (StateViewModel && !StateViewModel->GetComment().IsEmpty())
381     Возвращает true
385 Возвращает false
```

<a id="sym-849550"></a>

## FAvaTransitionStateActions::RemoveStateComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 388 · function

```
void FAvaTransitionStateActions::RemoveStateComment()
```

AST · строки 388–401

```
390 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveStateComment", "Remove State Comment"));
392 Объявляет — FString EmptyString;
394 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& ViewModel : GetSelectedViewModels())
396   Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = UE::AvaCore::CastSharedPtr<FAvaTransitionStateViewModel>(ViewModel))
398     Возвращает StateViewModel->SetComment(EmptyString)
```

<a id="sym-849551"></a>

## FAvaTransitionStateActions::AddState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 403 · function

```
void FAvaTransitionStateActions::AddState(EItemDropZone InDropZone)
```

AST · строки 403–434

```
405 Объявляет — TSharedPtr<FAvaTransitionViewModel> TargetViewModel;
407 Объявляет — UObject* Outer = nullptr;
409 Если (TSharedPtr<FAvaTransitionStateViewModel> SelectedStateViewModel = GetLastSelectedStateViewModel())
411   Записывает в Outer значение SelectedStateViewModel->GetParentState()
412   Записывает в TargetViewModel значение SelectedStateViewModel
414 Иначе
416   Записывает в TargetViewModel значение Owner.AsShared()
419 Если (!Outer)
421   Записывает в Outer значение Owner.GetEditorData()
424 Если (!ensureAlwaysMsgf(Outer, TEXT("Failed to add add new state. Editor Data was unexpectedly null, and could not be used as outer")))
426   Завершает вызов без значения
429 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddState", "Add State"));
431 Объявляет — UStateTreeState* NewState = NewObject<UStateTreeState>(Outer, NAME_None, RF_Transactional);
433 Вызывает AddStates(TargetViewModel.ToSharedRef(), InDropZone, { NewState })
```

<a id="sym-849552"></a>

## FAvaTransitionStateActions::AreStatesEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 436 · function

```
bool FAvaTransitionStateActions::AreStatesEnabled() const
```

AST · строки 436–454

```
438 Объявляет — bool bStateViewModelFound = false;
440 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& ViewModel : GetSelectedViewModels())
442   Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = UE::AvaCore::CastSharedPtr<FAvaTransitionStateViewModel>(ViewModel))
444     Если (!StateViewModel->IsStateEnabled())
446       Возвращает false
449     Записывает в bStateViewModelFound значение true
453 Возвращает bStateViewModelFound
```

<a id="sym-849553"></a>

## FAvaTransitionStateActions::ToggleEnableStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 456 · function

```
void FAvaTransitionStateActions::ToggleEnableStates()
```

AST · строки 456–475

```
458 Объявляет — TConstArrayView<TSharedRef<FAvaTransitionViewModel>> SelectedViewModels = GetSelectedViewModels();
459 Если (SelectedViewModels.IsEmpty())
461   Завершает вызов без значения
464 Объявляет — bool bEnableState = !AreStatesEnabled();
466 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleEnableStates", "Toggle Enable States"));
468 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& ViewModel : SelectedViewModels)
470   Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = UE::AvaCore::CastSharedPtr<FAvaTransitionStateViewModel>(ViewModel))
472     Вызывает StateViewModel->SetStateEnabled(bEnableState)
```

<a id="sym-849554"></a>

## FAvaTransitionStateActions::CopyStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 477 · function

```
void FAvaTransitionStateActions::CopyStates(bool bInDeleteStatesAfterCopy)
```

AST · строки 477–496

```
479 Объявляет — UAvaTransitionTreeEditorData* EditorData = Owner.GetEditorData();
480 Если (!EditorData)
482   Завершает вызов без значения
485 Объявляет — TArray<UStateTreeState*> States = GetSelectedStates();
487 Объявляет — FString ExportedText = FAvaTransitionStateSerializer::ExportText(*EditorData, States);
489 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
491 Если (bInDeleteStatesAfterCopy)
493   Объявляет — FScopedTransaction Transaction(LOCTEXT("CutStates", "Cut States"));
494   Вызывает DeleteStates(*EditorData, States)
```

<a id="sym-849555"></a>

## FAvaTransitionStateActions::PasteStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 498 · function

```
void FAvaTransitionStateActions::PasteStates()
```

AST · строки 498–524

```
500 Объявляет — UAvaTransitionTreeEditorData* EditorData = Owner.GetEditorData();
501 Если (!EditorData)
503   Завершает вызов без значения
506 Объявляет — UStateTreeState* SelectedState = nullptr;
507 Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = GetLastSelectedStateViewModel())
509   Записывает в SelectedState значение StateViewModel->GetState()
512 Объявляет — FString ImportedText;
513 Вызывает FPlatformApplicationMisc::ClipboardPaste(ImportedText)
515 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteStates", "Paste States"));
517 Объявляет — UObject* Outer = nullptr;
518 Объявляет — TArray<UStateTreeState*> NewStates;
519 Если (FAvaTransitionStateSerializer::ImportText(ImportedText, *EditorData, SelectedState, NewStates, Outer))
521   Вызывает UE::AvaTransitionEditor::Private::RefreshViewModels(Owner, { Outer })
522   Вызывает UE::AvaTransitionEditor::Private::OnStatesAdded(Owner, NewStates)
```

<a id="sym-849556"></a>

## FAvaTransitionStateActions::DuplicateStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 526 · function

```
void FAvaTransitionStateActions::DuplicateStates()
```

AST · строки 526–551

```
528 Объявляет — UAvaTransitionTreeEditorData* EditorData = Owner.GetEditorData();
529 Если (!EditorData)
531   Завершает вызов без значения
534 Объявляет — TArray<UStateTreeState*> States = GetSelectedStates();
535 Если (States.IsEmpty())
537   Завершает вызов без значения
540 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateStates", "Duplicate States"));
542 Объявляет — FString ExportedText = FAvaTransitionStateSerializer::ExportText(*EditorData, States);
544 Объявляет — UObject* Outer = nullptr;
545 Объявляет — TArray<UStateTreeState*> NewStates;
546 Если (FAvaTransitionStateSerializer::ImportText(ExportedText, *EditorData, States.Last(), NewStates, Outer))
548   Вызывает UE::AvaTransitionEditor::Private::RefreshViewModels(Owner, { Outer })
549   Вызывает UE::AvaTransitionEditor::Private::OnStatesAdded(Owner, NewStates)
```

<a id="sym-849557"></a>

## FAvaTransitionStateActions::DeleteStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 553 · function

```
void FAvaTransitionStateActions::DeleteStates()
```

AST · строки 553–569

```
555 Объявляет — UAvaTransitionTreeEditorData* EditorData = Owner.GetEditorData();
556 Если (!EditorData)
558   Завершает вызов без значения
561 Объявляет — TArray<UStateTreeState*> States = GetSelectedStates();
562 Если (States.IsEmpty())
564   Завершает вызов без значения
567 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteStates", "Delete States"));
568 Вызывает DeleteStates(*EditorData, States)
```

<a id="sym-849558"></a>

## FAvaTransitionStateActions::AddStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 571 · function

```
bool FAvaTransitionStateActions::AddStates(const TSharedRef<FAvaTransitionViewModel> & InTarget,EItemDropZone InDropZone,TArray<UStateTreeState * > InStates)
```

AST · строки 571–683

```
574 Вызывает InStates.RemoveAll( [](UStateTreeState* InState) { return !IsValid(InState); })
581 Вызывает UE::AvaTransitionEditor::Private::RemoveNestedStates(InStates)
583 Если (InStates.IsEmpty())
585   Возвращает false
588 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = InTarget->GetSharedData()->GetEditorViewModel();
589 Если (!EditorViewModel.IsValid())
591   Возвращает false
594 Объявляет — UAvaTransitionTreeEditorData* EditorData = EditorViewModel->GetEditorData();
595 Если (!EditorData)
597   Возвращает false
600 Объявляет — UStateTreeState* TargetParentState = nullptr;
601 Объявляет — UStateTreeState* TargetSiblingState = nullptr;
603 Если (TSharedPtr<FAvaTransitionStateViewModel> TargetStateViewModel = UE::AvaCore::CastSharedPtr<FAvaTransitionStateViewModel>(InTarget))
605   Выбор ветви — switch (InDropZone)
607     Ветка EItemDropZone::AboveItem
608     Ветка EItemDropZone::BelowItem
609       Записывает в TargetParentState значение TargetStateViewModel->GetParentState()
610       Записывает в TargetSiblingState значение TargetStateViewModel->GetState()
611       Выходит из ближайшего цикла или switch — break;
613     Ветка EItemDropZone::OntoItem
614       Записывает в TargetParentState значение TargetStateViewModel->GetState()
615       Записывает в TargetSiblingState значение nullptr
616       Выходит из ближайшего цикла или switch — break;
621 Если (TargetParentState)
623   Вызывает InStates.RemoveAll( [TargetParentState](const UStateTreeState* InState) { return UE::AvaTransitionEditor::Private::IsStateDescendantOf(TargetParentState, InState); })
629   Если (InStates.IsEmpty())
631     Возвращает false
635 Объявляет — TSet<UObject*> ModifiedObjects = UE::AvaTransitionEditor::Private::ModifyObjects(EditorData, TargetParentState, InStates);
637 Объявляет — TArray<TObjectPtr<UStateTreeState>>& TargetChildren = TargetParentState ? TargetParentState->Children : EditorData->SubTrees;
642 Перебор — for (UStateTreeState* State : ReverseIterate(InStates))
644   Если (!State)
646     Переходит к следующей итерации — continue;
649   Если (State->Parent)
651     Вызывает State->Parent->Children.Remove(State)
653   Иначе
655     Вызывает EditorData->SubTrees.Remove(State)
658   Записывает в State->Parent значение TargetParentState
660   Объявляет — int32 InsertIndex = INDEX_NONE;
662   Если (InDropZone != EItemDropZone::OntoItem && TargetSiblingState)
664     Записывает в InsertIndex значение TargetChildren.Find(TargetSiblingState)
666     Если (InDropZone == EItemDropZone::BelowItem)
668       Операция — ++InsertIndex
672   Если (InsertIndex == INDEX_NONE)
674     Записывает в InsertIndex значение 0
677   Вызывает TargetChildren.Insert(State, InsertIndex)
680 Вызывает UE::AvaTransitionEditor::Private::RefreshViewModels(*EditorViewModel, ModifiedObjects)
681 Вызывает UE::AvaTransitionEditor::Private::OnStatesAdded(*EditorViewModel, InStates)
682 Возвращает true
```

<a id="sym-849559"></a>

## FAvaTransitionStateActions::AddStates::__anon5840c1790202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 576 · function

```
FAvaTransitionStateActions::AddStates::__anon5840c1790202(UStateTreeState* InState)
```

Лямбда AST · строки 576–578

```
575 Захват лямбды — []
577 Возвращает !IsValid(InState)
```

<a id="sym-849560"></a>

## FAvaTransitionStateActions::AddStates::__anon5840c1790302

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 625 · function

```
FAvaTransitionStateActions::AddStates::__anon5840c1790302(const UStateTreeState* InState)
```

Лямбда AST · строки 625–627

```
624 Захват лямбды — [TargetParentState]
626 Возвращает UE::AvaTransitionEditor::Private::IsStateDescendantOf(TargetParentState, InState)
```

<a id="sym-849561"></a>

## FAvaTransitionStateActions::DeleteStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.cpp, строка 685 · function

```
void FAvaTransitionStateActions::DeleteStates(UAvaTransitionTreeEditorData & InEditorData,TConstArrayView<UStateTreeState * > InStates)
```

AST · строки 685–716

```
687 Перебор — for (UStateTreeState* StateToRemove : InStates)
689   Если (!StateToRemove)
691     Переходит к следующей итерации — continue;
694   Вызывает StateToRemove->Modify()
696   Объявляет — UStateTreeState* ParentState = StateToRemove->Parent;
697   Объявляет — TArray<TObjectPtr<UStateTreeState>>* ChildStates;
699   Если (ParentState)
701     Вызывает ParentState->Modify()
702     Записывает в ChildStates значение &ParentState->Children
704   Иначе
706     Вызывает InEditorData.Modify()
707     Записывает в ChildStates значение &InEditorData.SubTrees
710   Вызывает ChildStates->Remove(StateToRemove)
711   Записывает в StateToRemove->Parent значение nullptr
714 Вызывает Owner.GetSelection()->ClearSelectedItems()
715 Вызывает Owner.Refresh()
```

<a id="sym-849562"></a>

## FAvaTransitionStateActions::FAvaTransitionStateActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 18 · function

```
FAvaTransitionStateActions::FAvaTransitionStateActions(FAvaTransitionEditorViewModel & InOwner)
```

AST · строки 18–21

```
19 Инициализирует — : FAvaTransitionActions(InOwner)
20 Пустое тело функции.
```

<a id="sym-849563"></a>

## FAvaTransitionStateActions::CanAddStatesFromDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 23 · prototype

```
bool FAvaTransitionStateActions::CanAddStatesFromDrop(const TSharedRef<FAvaTransitionViewModel> & InTarget,const FAvaTransitionStateDragDropOp & InStateDragDropOp)
```

[Разбор связанной реализации](symbols-0850.md#sym-849539)

<a id="sym-849564"></a>

## FAvaTransitionStateActions::AddStatesFromDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 25 · prototype

```
bool FAvaTransitionStateActions::AddStatesFromDrop(const TSharedRef<FAvaTransitionViewModel> & InTarget,EItemDropZone InDropZone,const FAvaTransitionStateDragDropOp & InStateDragDropOp)
```

[Разбор связанной реализации](symbols-0850.md#sym-849540)

<a id="sym-849565"></a>

## FAvaTransitionStateActions::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 29 · prototype

```
void FAvaTransitionStateActions::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0850.md#sym-849541)

Комментарий исходника

```
~ Begin FAvaTransitionActions
```

<a id="sym-849566"></a>

## FAvaTransitionStateActions::GetSelectedViewModels

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 32 · prototype

```
TConstArrayView<TSharedRef<FAvaTransitionViewModel>> FAvaTransitionStateActions::GetSelectedViewModels() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849542)

<a id="sym-849567"></a>

## FAvaTransitionStateActions::GetSelectedStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 34 · prototype

```
TArray<UStateTreeState * > FAvaTransitionStateActions::GetSelectedStates() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849543)

<a id="sym-849568"></a>

## FAvaTransitionStateActions::GetLastSelectedStateViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 36 · prototype

```
TSharedPtr<FAvaTransitionStateViewModel> FAvaTransitionStateActions::GetLastSelectedStateViewModel() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849544)

<a id="sym-849569"></a>

## FAvaTransitionStateActions::HasSelectedStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 38 · prototype

```
bool FAvaTransitionStateActions::HasSelectedStates() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849545)

<a id="sym-849570"></a>

## FAvaTransitionStateActions::CanEditSelectedStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 40 · prototype

```
bool FAvaTransitionStateActions::CanEditSelectedStates() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849546)

<a id="sym-849571"></a>

## FAvaTransitionStateActions::CanAddStateComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 42 · prototype

```
bool FAvaTransitionStateActions::CanAddStateComment() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849547)

<a id="sym-849572"></a>

## FAvaTransitionStateActions::AddStateComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 43 · prototype

```
void FAvaTransitionStateActions::AddStateComment()
```

[Разбор связанной реализации](symbols-0850.md#sym-849548)

<a id="sym-849573"></a>

## FAvaTransitionStateActions::CanRemoveStateComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 45 · prototype

```
bool FAvaTransitionStateActions::CanRemoveStateComment() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849549)

<a id="sym-849574"></a>

## FAvaTransitionStateActions::RemoveStateComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 46 · prototype

```
void FAvaTransitionStateActions::RemoveStateComment()
```

[Разбор связанной реализации](symbols-0850.md#sym-849550)

<a id="sym-849575"></a>

## FAvaTransitionStateActions::AddState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 48 · prototype

```
void FAvaTransitionStateActions::AddState(EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0850.md#sym-849551)

<a id="sym-849576"></a>

## FAvaTransitionStateActions::AreStatesEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 50 · prototype

```
bool FAvaTransitionStateActions::AreStatesEnabled() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849552)

<a id="sym-849577"></a>

## FAvaTransitionStateActions::ToggleEnableStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 51 · prototype

```
void FAvaTransitionStateActions::ToggleEnableStates()
```

[Разбор связанной реализации](symbols-0850.md#sym-849553)

<a id="sym-849578"></a>

## FAvaTransitionStateActions::CopyStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 53 · prototype

```
void FAvaTransitionStateActions::CopyStates(bool bInDeleteStatesAfterCopy)
```

[Разбор связанной реализации](symbols-0850.md#sym-849554)

<a id="sym-849579"></a>

## FAvaTransitionStateActions::PasteStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 55 · prototype

```
void FAvaTransitionStateActions::PasteStates()
```

[Разбор связанной реализации](symbols-0850.md#sym-849555)

<a id="sym-849580"></a>

## FAvaTransitionStateActions::DuplicateStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 57 · prototype

```
void FAvaTransitionStateActions::DuplicateStates()
```

[Разбор связанной реализации](symbols-0850.md#sym-849556)

<a id="sym-849581"></a>

## FAvaTransitionStateActions::DeleteStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 59 · prototype

```
void FAvaTransitionStateActions::DeleteStates()
```

[Разбор связанной реализации](symbols-0850.md#sym-849557)

<a id="sym-849582"></a>

## FAvaTransitionStateActions::AddStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 62 · prototype

```
bool FAvaTransitionStateActions::AddStates(const TSharedRef<FAvaTransitionViewModel> & InTarget,EItemDropZone InDropZone,TArray<UStateTreeState * > InStates)
```

[Разбор связанной реализации](symbols-0850.md#sym-849558)

<a id="sym-849583"></a>

## FAvaTransitionStateActions::DeleteStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionStateActions.h, строка 64 · prototype

```
void FAvaTransitionStateActions::DeleteStates(UAvaTransitionTreeEditorData & InEditorData,TConstArrayView<UStateTreeState * > InStates)
```

[Разбор связанной реализации](symbols-0850.md#sym-849561)

<a id="sym-849584"></a>

## FAvaTransitionTreeActions::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.cpp, строка 21 · function

```
void FAvaTransitionTreeActions::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 21–55

```
23 Объявляет — const FAvaTransitionEditorCommands& Commands = FAvaTransitionEditorCommands::Get();
25 Вызывает InCommandList->MapAction(Commands.ImportTransitionTree , FExecuteAction::CreateSP(this, &FAvaTransitionTreeActions::ImportTransitionTree) , FCanExecuteAction::CreateSP(this, &FAvaTransitionActions::IsEditMode))
29 Вызывает InCommandList->MapAction(Commands.ExportTransitionTree , FExecuteAction::CreateSP(this, &FAvaTransitionTreeActions::ExportTransitionTree) , FCanExecuteAction() , FGetActionCheckState() , FIsActionButtonVisible::CreateSP(this, &FAvaTransitionTreeActions::CanShowExportTransitionTree))
35 Вызывает InCommandList->MapAction(Commands.Compile , FExecuteAction::CreateSP(&Owner, &FAvaTransitionEditorViewModel::Compile) , FCanExecuteAction::CreateSP(&Owner, &FAvaTransitionEditorViewModel::CanCompile))
39 Вызывает InCommandList->MapAction(Commands.SaveOnCompile_Never , FExecuteAction::CreateStatic(&FAvaTransitionCompiler::SetSaveOnCompile, EStateTreeSaveOnCompile::Never) , FCanExecuteAction() , FIsActionChecked::CreateStatic(&FAvaTransitionCompiler::HasSaveOnCompile, EStateTreeSaveOnCompile::Never))
44 Вызывает InCommandList->MapAction(Commands.SaveOnCompile_SuccessOnly , FExecuteAction::CreateStatic(&FAvaTransitionCompiler::SetSaveOnCompile, EStateTreeSaveOnCompile::SuccessOnly) , FCanExecuteAction() , FIsActionChecked::CreateStatic(&FAvaTransitionCompiler::HasSaveOnCompile, EStateTreeSaveOnCompile::SuccessOnly))
49 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
50   Вызывает InCommandList->MapAction(Commands.ToggleDebug , FExecuteAction::CreateSP(this, &FAvaTransitionTreeActions::ToggleDebugger) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &FAvaTransitionTreeActions::IsDebuggerActive))
```

<a id="sym-849585"></a>

## FAvaTransitionTreeActions::CanShowExportTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.cpp, строка 57 · function

```
bool FAvaTransitionTreeActions::CanShowExportTransitionTree() const
```

AST · строки 57–61

```
59 Объявляет — UAvaTransitionTree* TransitionTree = Owner.GetTransitionTree();
60 Возвращает TransitionTree && !TransitionTree->IsAsset()
```

<a id="sym-849586"></a>

## FAvaTransitionTreeActions::ExportTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.cpp, строка 63 · function

```
void FAvaTransitionTreeActions::ExportTransitionTree()
```

AST · строки 63–81

```
65 Объявляет — UAvaTransitionTree* TransitionTree = Owner.GetTransitionTree();
66 Если (!TransitionTree)
68   Завершает вызов без значения
71 Объявляет — UPackage* Package = TransitionTree->GetPackage();
72 Вызывает check(Package)
74 Объявляет — IAssetTools& AssetTools = IAssetTools::Get();
76 Объявляет — FString TargetName;
77 Объявляет — FString TargetPackageName;
79 Вызывает AssetTools.CreateUniqueAssetName(Package->GetName(), TEXT("_TransitionTree"), TargetPackageName, TargetName)
80 Вызывает AssetTools.DuplicateAssetWithDialog(TargetName, TargetPackageName, TransitionTree)
```

<a id="sym-849587"></a>

## FAvaTransitionTreeActions::ImportTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.cpp, строка 83 · function

```
void FAvaTransitionTreeActions::ImportTransitionTree()
```

AST · строки 83–98

```
85 Объявляет — UAvaTransitionTree* TransitionTree = Owner.GetTransitionTree();
86 Если (!TransitionTree)
88   Завершает вызов без значения
91 Объявляет — using namespace UE::AvaTransitionEditor;
93 Объявляет — UAvaTransitionTree* TemplateTree;
94 Если (PickTransitionTreeAsset(LOCTEXT("ImportTransitionTreeTitle", "Import TransitionTree"), TemplateTree))
96   Вызывает ImportTransitionTree(TemplateTree)
```

<a id="sym-849588"></a>

## FAvaTransitionTreeActions::ImportTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.cpp, строка 100 · function

```
void FAvaTransitionTreeActions::ImportTransitionTree(UAvaTransitionTree * InTemplateTree)
```

AST · строки 100–131

```
102 Если (!InTemplateTree)
104   Вызывает UE_LOGF(LogAvaEditorTransition, Error, "Failed to Import Transition Tree. Template Tree is null")
105   Завершает вызов без значения
108 Объявляет — UAvaTransitionTree* TransitionTree = Owner.GetTransitionTree();
109 Если (!TransitionTree)
111   Вызывает UE_LOGF(LogAvaEditorTransition, Error, "Failed to Import Transition Tree. Target Tree is null")
112   Завершает вызов без значения
115 Объявляет — UAvaTransitionTreeEditorData* TemplateEditorData = Cast<UAvaTransitionTreeEditorData>(InTemplateTree->EditorData);
116 Если (!TemplateEditorData)
118   Вызывает UE_LOGF(LogAvaEditorTransition, Error, "Failed to Import Transition Tree. Editor Data is null in Template '%ls'.", *InTemplateTree->GetFullName())
119   Завершает вызов без значения
122 Объявляет — FScopedTransaction Transaction(LOCTEXT("ImportTransitionTree", "Import Tree"));
123 Вызывает TransitionTree->Modify()
125 Если (UAvaTransitionTreeEditorData* NewEditorData = DuplicateObject<UAvaTransitionTreeEditorData>(TemplateEditorData, TransitionTree))
127   Записывает в TransitionTree->EditorData значение NewEditorData
128   Вызывает Owner.UpdateEditorData()
129   Вызывает Owner.Refresh()
```

<a id="sym-849589"></a>

## FAvaTransitionTreeActions::ToggleDebugger

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.cpp, строка 134 · function

```
void FAvaTransitionTreeActions::ToggleDebugger()
```

AST · строки 134–145

```
136 Объявляет — TSharedRef<FAvaTransitionDebugger> Debugger = Owner.GetSharedData()->GetDebugger();
137 Если (Debugger->IsActive())
139   Вызывает Debugger->Stop()
141 Иначе
143   Вызывает Debugger->Start()
```

<a id="sym-849590"></a>

## FAvaTransitionTreeActions::IsDebuggerActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.cpp, строка 147 · function

```
bool FAvaTransitionTreeActions::IsDebuggerActive() const
```

AST · строки 147–151

```
149 Объявляет — TSharedRef<FAvaTransitionDebugger> Debugger = Owner.GetSharedData()->GetDebugger();
150 Возвращает Debugger->IsActive()
```

<a id="sym-849591"></a>

## FAvaTransitionTreeActions::FAvaTransitionTreeActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.h, строка 13 · function

```
FAvaTransitionTreeActions::FAvaTransitionTreeActions(FAvaTransitionEditorViewModel & InOwner)
```

AST · строки 13–16

```
14 Инициализирует — : FAvaTransitionActions(InOwner)
15 Пустое тело функции.
```

<a id="sym-849592"></a>

## FAvaTransitionTreeActions::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.h, строка 20 · prototype

```
void FAvaTransitionTreeActions::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0850.md#sym-849584)

Комментарий исходника

```
~ Begin FAvaTransitionActions
```

<a id="sym-849593"></a>

## FAvaTransitionTreeActions::CanShowExportTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.h, строка 23 · prototype

```
bool FAvaTransitionTreeActions::CanShowExportTransitionTree() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849585)

<a id="sym-849594"></a>

## FAvaTransitionTreeActions::ExportTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.h, строка 25 · prototype

```
void FAvaTransitionTreeActions::ExportTransitionTree()
```

[Разбор связанной реализации](symbols-0850.md#sym-849586)

<a id="sym-849595"></a>

## FAvaTransitionTreeActions::ImportTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.h, строка 27 · prototype

```
void FAvaTransitionTreeActions::ImportTransitionTree()
```

[Разбор связанной реализации](symbols-0850.md#sym-849587)

<a id="sym-849596"></a>

## FAvaTransitionTreeActions::ImportTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.h, строка 29 · prototype

```
void FAvaTransitionTreeActions::ImportTransitionTree(UAvaTransitionTree * InTemplateTree)
```

[Разбор связанной реализации](symbols-0850.md#sym-849588)

<a id="sym-849597"></a>

## FAvaTransitionTreeActions::ToggleDebugger

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.h, строка 32 · prototype

```
void FAvaTransitionTreeActions::ToggleDebugger()
```

[Разбор связанной реализации](symbols-0850.md#sym-849589)

<a id="sym-849598"></a>

## FAvaTransitionTreeActions::IsDebuggerActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Actions/AvaTransitionTreeActions.h, строка 34 · prototype

```
bool FAvaTransitionTreeActions::IsDebuggerActive() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849590)

<a id="sym-849599"></a>

## FAvaTransitionAdvancedMode::FAvaTransitionAdvancedMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAdvancedMode.cpp, строка 11 · function

```
FAvaTransitionAdvancedMode::FAvaTransitionAdvancedMode(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

AST · строки 11–59

```
12 Инициализирует — : FAvaTransitionAppMode(InEditor, EAvaTransitionEditorMode::Advanced)
14 Вызывает RegisterDefaultTabFactories()
16 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenuCategory", "Motion Design Transition Advanced"))
18 Записывает в TabLayout значение FTabManager::NewLayout("AvaTransitionEditor_Advanced_Layout_V0_1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FAvaTransitionTreeDetailsTabFactory::TabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.6f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(FAvaTransitionTreeTabFactory::TabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FAvaTransitionCompilerResultsTabFactory::TabId, ETabState::ClosedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FAvaTransitionSelectionDetailsTabFactory::TabId, ETabState::OpenedTab) ) ) )
```

<a id="sym-849600"></a>

## FAvaTransitionAdvancedMode::FAvaTransitionAdvancedMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAdvancedMode.h, строка 10 · prototype

```
FAvaTransitionAdvancedMode::FAvaTransitionAdvancedMode(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0850.md#sym-849599)

<a id="sym-849601"></a>

## UE::AvaTransitionEditor::Private::GetLocalizedMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.cpp, строка 31 · function

```
FText UE::AvaTransitionEditor::Private::GetLocalizedMode(FName InModeName)
```

Возвращает результат индексирования GLocalizedModeNames значением InModeName. Проверка допустимости индекса внутри оператора [] зависит от типа GLocalizedModeNames.

AST · строки 31–34

```
33 Возвращает GLocalizedModeNames[InModeName]
```

<a id="sym-849602"></a>

## FAvaTransitionAppMode::StaticGetModeName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.cpp, строка 37 · function

```
FName FAvaTransitionAppMode::StaticGetModeName(EAvaTransitionEditorMode InEditorMode)
```

Возвращает результат индексирования UE::AvaTransitionEditor::Private::GModeNames значением InEditorMode. Проверка допустимости индекса внутри оператора [] зависит от типа UE::AvaTransitionEditor::Private::GModeNames.

AST · строки 37–40

```
39 Возвращает UE::AvaTransitionEditor::Private::GModeNames[InEditorMode]
```

<a id="sym-849603"></a>

## FAvaTransitionAppMode::FAvaTransitionAppMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.cpp, строка 42 · function

```
FAvaTransitionAppMode::FAvaTransitionAppMode(const TSharedRef<FAvaTransitionEditor> & InEditor,EAvaTransitionEditorMode InEditorMode)
```

AST · строки 42–47

```
43 Инициализирует — : FApplicationMode(FAvaTransitionAppMode::StaticGetModeName(InEditorMode), &UE::AvaTransitionEditor::Private::GetLocalizedMode) , EditorWeak(InEditor) , EditorMode(InEditorMode)
46 Пустое тело функции.
```

<a id="sym-849604"></a>

## FAvaTransitionAppMode::AddToToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.cpp, строка 49 · function

```
void FAvaTransitionAppMode::AddToToolbar(const TSharedRef<FExtender> & InToolbarExtender)
```

AST · строки 49–56

```
51 Записывает в ToolbarExtender значение InToolbarExtender
52 Вызывает InToolbarExtender->AddToolBarExtension("Asset" , EExtensionHook::After , nullptr , FToolBarExtensionDelegate::CreateSP(this, &FAvaTransitionAppMode::ExtendToolbar))
```

<a id="sym-849605"></a>

## FAvaTransitionAppMode::RegisterDefaultTabFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.cpp, строка 58 · function

```
void FAvaTransitionAppMode::RegisterDefaultTabFactories()
```

AST · строки 58–66

```
60 Объявляет — TSharedRef<FAvaTransitionEditor> Editor = EditorWeak.Pin().ToSharedRef();
62 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaTransitionTreeTabFactory>(Editor))
63 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaTransitionCompilerResultsTabFactory>(Editor))
64 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaTransitionTreeDetailsTabFactory>(Editor))
65 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaTransitionSelectionDetailsTabFactory>(Editor, EditorMode))
```

<a id="sym-849606"></a>

## FAvaTransitionAppMode::ExtendToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.cpp, строка 68 · function

```
void FAvaTransitionAppMode::ExtendToolbar(FToolBarBuilder & InToolbarBuilder)
```

AST · строки 68–96

```
70 Если (!EditorWeak.IsValid())
72   Завершает вызов без значения
75 Объявляет — TSharedRef<FAvaTransitionEditor> Editor = EditorWeak.Pin().ToSharedRef();
77 Объявляет — FText LocalizedModeName = UE::AvaTransitionEditor::Private::GetLocalizedMode(ModeName);
79 Вызывает Editor->AddToolbarWidget( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(1) [ SNew(SBox) .MinDesiredHeight(24.f) [ SNew(SModeWidget, LocalizedModeName, ModeName) .OnGetActiveMode(Editor, &FAvaTransitionEditor::GetCurrentMode) .OnSetActiveMode(FOnModeChangeRequested::CreateSP(Editor, &FAvaTransitionEditor::SetCurrentMode)) .ToolTipText(FText::Format(LOCTEXT("ModeButtonTooltip", "Switch to {0} Mode"), LocalizedModeName)) .IconImage(ModeIcon) .AddMetaData<FTagMetaData>(FTagMetaData(ModeName)) ] ] )
```

<a id="sym-849607"></a>

## FAvaTransitionAppMode::RegisterTabFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.cpp, строка 98 · function

```
void FAvaTransitionAppMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 98–104

```
100 Объявляет — TSharedPtr<FAvaTransitionEditor> Editor = EditorWeak.Pin();
101 Вызывает check(Editor.IsValid())
102 Вызывает Editor->SetEditorMode(EditorMode)
103 Вызывает Editor->PushTabFactories(TabFactories)
```

<a id="sym-849608"></a>

## FAvaTransitionAppMode::StaticGetModeName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.h, строка 17 · prototype

```
FName FAvaTransitionAppMode::StaticGetModeName(EAvaTransitionEditorMode InEditorMode)
```

[Разбор связанной реализации](symbols-0850.md#sym-849602)

<a id="sym-849609"></a>

## FAvaTransitionAppMode::FAvaTransitionAppMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.h, строка 19 · prototype

```
FAvaTransitionAppMode::FAvaTransitionAppMode(const TSharedRef<FAvaTransitionEditor> & InEditor,EAvaTransitionEditorMode InEditorMode)
```

[Разбор связанной реализации](symbols-0850.md#sym-849603)

<a id="sym-849610"></a>

## FAvaTransitionAppMode::AddToToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.h, строка 21 · prototype

```
void FAvaTransitionAppMode::AddToToolbar(const TSharedRef<FExtender> & InToolbarExtender)
```

[Разбор связанной реализации](symbols-0850.md#sym-849604)

<a id="sym-849611"></a>

## FAvaTransitionAppMode::RegisterDefaultTabFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.h, строка 24 · prototype

```
void FAvaTransitionAppMode::RegisterDefaultTabFactories()
```

[Разбор связанной реализации](symbols-0850.md#sym-849605)

<a id="sym-849612"></a>

## FAvaTransitionAppMode::ExtendToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.h, строка 26 · prototype

```
void FAvaTransitionAppMode::ExtendToolbar(FToolBarBuilder & InToolbarBuilder)
```

[Разбор связанной реализации](symbols-0850.md#sym-849606)

<a id="sym-849613"></a>

## FAvaTransitionAppMode::RegisterTabFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionAppMode.h, строка 29 · prototype

```
void FAvaTransitionAppMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0850.md#sym-849607)

Комментарий исходника

```
~ Begin FApplicationMode
```

<a id="sym-849614"></a>

## FAvaTransitionParameterMode::FAvaTransitionParameterMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionParameterMode.cpp, строка 8 · function

```
FAvaTransitionParameterMode::FAvaTransitionParameterMode(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

AST · строки 8–27

```
9 Инициализирует — : FAvaTransitionAppMode(InEditor, EAvaTransitionEditorMode::Parameter)
11 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenuCategory", "Motion Design Transition Parameter"))
13 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaTransitionParameterTabFactory>(InEditor))
15 Записывает в TabLayout значение FTabManager::NewLayout("AvaTransitionEditor_Parameter_Layout_V0_1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.f) ->AddTab(FAvaTransitionParameterTabFactory::TabId, ETabState::OpenedTab) ) )
```

<a id="sym-849615"></a>

## FAvaTransitionParameterMode::FAvaTransitionParameterMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionParameterMode.h, строка 10 · prototype

```
FAvaTransitionParameterMode::FAvaTransitionParameterMode(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0850.md#sym-849614)

<a id="sym-849616"></a>

## FAvaTransitionSimpleMode::FAvaTransitionSimpleMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionSimpleMode.cpp, строка 11 · function

```
FAvaTransitionSimpleMode::FAvaTransitionSimpleMode(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

AST · строки 11–59

```
12 Инициализирует — : FAvaTransitionAppMode(InEditor, EAvaTransitionEditorMode::Default)
14 Вызывает RegisterDefaultTabFactories()
16 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenuCategory", "Motion Design Transition Simple"))
18 Записывает в TabLayout значение FTabManager::NewLayout("AvaTransitionEditor_Simple_Layout_V0_2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FAvaTransitionTreeDetailsTabFactory::TabId, ETabState::ClosedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.6f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(FAvaTransitionTreeTabFactory::TabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FAvaTransitionCompilerResultsTabFactory::TabId, ETabState::ClosedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FAvaTransitionSelectionDetailsTabFactory::TabId, ETabState::OpenedTab) ) ) )
```

<a id="sym-849617"></a>

## FAvaTransitionSimpleMode::FAvaTransitionSimpleMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AppModes/AvaTransitionSimpleMode.h, строка 10 · prototype

```
FAvaTransitionSimpleMode::FAvaTransitionSimpleMode(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0850.md#sym-849616)

<a id="sym-849618"></a>

## UAssetDefinition_AvaTransitionTree::GetAssetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AssetDefinition_AvaTransitionTree.cpp, строка 19 · function

```
FText UAssetDefinition_AvaTransitionTree::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "FAssetTypeActions_AvaTransitionTree", "Motion Design Transition Tree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает NSLOCTEXT("AssetTypeActions", "FAssetTypeActions_AvaTransitionTree", "Motion Design Transition Tree")
```

<a id="sym-849619"></a>

## UAssetDefinition_AvaTransitionTree::GetAssetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AssetDefinition_AvaTransitionTree.cpp, строка 24 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AvaTransitionTree::GetAssetClass() const
```

Возвращает результат UAvaTransitionTree::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UAvaTransitionTree::StaticClass()
```

<a id="sym-849620"></a>

## UAssetDefinition_AvaTransitionTree::GetAssetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AssetDefinition_AvaTransitionTree.cpp, строка 29 · function

```
FLinearColor UAssetDefinition_AvaTransitionTree::GetAssetColor() const
```

Возвращает результат FColor с аргументами 201, 185, 29. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FColor(201, 185, 29)
```

<a id="sym-849621"></a>

## UAssetDefinition_AvaTransitionTree::OpenAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AssetDefinition_AvaTransitionTree.cpp, строка 34 · function

```
EAssetCommandResult UAssetDefinition_AvaTransitionTree::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 34–55

```
36 Если (UE::AvaTransitionEditor::Private::GUseAvaTransitionEditor)
38   Объявляет — const FAvaTransitionEditorInitSettings InitSettings(InOpenArgs);
39   Перебор — for (UAvaTransitionTree* TransitionTree : InOpenArgs.LoadObjects<UAvaTransitionTree>())
41     Объявляет — TSharedRef<FAvaTransitionEditor> Editor = MakeShared<FAvaTransitionEditor>();
42     Вызывает Editor->InitEditor(TransitionTree, InitSettings)
45 Иначе
47   Объявляет — FStateTreeEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FStateTreeEditorModule>("StateTreeEditorModule");
48   Перебор — for (UAvaTransitionTree* TransitionTree : InOpenArgs.LoadObjects<UAvaTransitionTree>())
50     Вызывает EditorModule.CreateStateTreeEditor(EToolkitMode::Standalone, InOpenArgs.ToolkitHost, TransitionTree)
54 Возвращает EAssetCommandResult::Handled
```

<a id="sym-849622"></a>

## UAssetDefinition_AvaTransitionTree::GetAssetOpenSupport

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AssetDefinition_AvaTransitionTree.cpp, строка 57 · function

```
FAssetOpenSupport UAssetDefinition_AvaTransitionTree::GetAssetOpenSupport(const FAssetOpenSupportArgs & InOpenSupportArgs) const
```

AST · строки 57–61

```
59 Объявляет — constexpr bool bIsOpenMethodSupported = true;
60 Возвращает FAssetOpenSupport(InOpenSupportArgs.OpenMethod, bIsOpenMethodSupported)
```

<a id="sym-849623"></a>

## UAssetDefinition_AvaTransitionTree::GetAssetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AssetDefinition_AvaTransitionTree.h, строка 15 · prototype

```
FText UAssetDefinition_AvaTransitionTree::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849618)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-849624"></a>

## UAssetDefinition_AvaTransitionTree::GetAssetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AssetDefinition_AvaTransitionTree.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_AvaTransitionTree::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849619)

<a id="sym-849625"></a>

## UAssetDefinition_AvaTransitionTree::GetAssetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AssetDefinition_AvaTransitionTree.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_AvaTransitionTree::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849620)

<a id="sym-849626"></a>

## UAssetDefinition_AvaTransitionTree::OpenAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AssetDefinition_AvaTransitionTree.h, строка 18 · prototype

```
EAssetCommandResult UAssetDefinition_AvaTransitionTree::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849621)

<a id="sym-849627"></a>

## UAssetDefinition_AvaTransitionTree::GetAssetOpenSupport

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AssetDefinition_AvaTransitionTree.h, строка 19 · prototype

```
FAssetOpenSupport UAssetDefinition_AvaTransitionTree::GetAssetOpenSupport(const FAssetOpenSupportArgs & InOpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849622)

<a id="sym-849628"></a>

## FAvaTransitionEditorCommands::FAvaTransitionEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionCommands.cpp, строка 9 · function

```
FAvaTransitionEditorCommands::FAvaTransitionEditorCommands()
```

AST · строки 9–15

```
10 Инициализирует — : TCommands(TEXT("AvaTransitionEditor") , LOCTEXT("MotionDesignTransitionEditor", "Motion Design Transition Logic Editor") , NAME_None , FAvaTransitionEditorStyle::Get().GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-849629"></a>

## FAvaTransitionEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionCommands.cpp, строка 17 · function

```
void FAvaTransitionEditorCommands::RegisterCommands()
```

AST · строки 17–92

```
19 Вызывает UI_COMMAND(AddComment , "Add Comment" , "Adds a comment to each state selected" , EUserInterfaceActionType::Button , FInputChord())
25 Вызывает UI_COMMAND(RemoveComment , "Remove Comment" , "Removes the comments on the selected states" , EUserInterfaceActionType::Button , FInputChord())
31 Вызывает UI_COMMAND(AddSiblingState , "Add Sibling State" , "Creates a new state next to the selected state, or at the topmost level if nothing is selected" , EUserInterfaceActionType::Button , FInputChord())
37 Вызывает UI_COMMAND(AddChildState , "Add Child State" , "Creates a new state as child of the selected state, or at the topmost level if nothing is selected" , EUserInterfaceActionType::Button , FInputChord())
43 Вызывает UI_COMMAND(EnableStates , "State Enabled" , "Enables Selected States" , EUserInterfaceActionType::Check , FInputChord())
49 Вызывает UI_COMMAND(ImportTransitionTree , "Import Tree" , "Imports a Transition Tree asset as an Instance" , EUserInterfaceActionType::Button , FInputChord())
55 Вызывает UI_COMMAND(ExportTransitionTree , "Export Tree" , "Exports the existing Transition Tree as an asset. Only available if it isn't an asset already." , EUserInterfaceActionType::Button , FInputChord())
61 Вызывает UI_COMMAND(Compile , "Compile" , "Compile the current Transition Tree." , EUserInterfaceActionType::Button , FInputChord())
67 Вызывает UI_COMMAND(SaveOnCompile_Never , "Never" , "Sets the save-on-compile option to 'Never', meaning that your Transition Tree will not be saved when they are compiled" , EUserInterfaceActionType::RadioButton , FInputChord())
73 Вызывает UI_COMMAND(SaveOnCompile_SuccessOnly , "On Success Only" , "Sets the save-on-compile option to 'Success Only', meaning that the Transition Tree will be saved whenever they are successfully compiled" , EUserInterfaceActionType::RadioButton , FInputChord())
79 Вызывает UI_COMMAND(SaveOnCompile_Always , "Always" , "Sets the save-on-compile option to 'Always', meaning that the Transition Tree will be saved whenever they are compiled (even if there were errors)" , EUserInterfaceActionType::RadioButton , FInputChord())
85 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
86   Вызывает UI_COMMAND(ToggleDebug , "Debug" , "Enables the debugger to analyze how each instance of the State Tree is run" , EUserInterfaceActionType::ToggleButton , FInputChord())
```

<a id="sym-849630"></a>

## FAvaTransitionEditorCommands::FAvaTransitionEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionCommands.h, строка 11 · prototype

```
FAvaTransitionEditorCommands::FAvaTransitionEditorCommands()
```

[Разбор связанной реализации](symbols-0850.md#sym-849628)

<a id="sym-849631"></a>

## FAvaTransitionEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionCommands.h, строка 14 · prototype

```
void FAvaTransitionEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0850.md#sym-849629)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-849632"></a>

## FAvaTransitionEditor::FAvaTransitionEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 20 · function

```
FAvaTransitionEditor::FAvaTransitionEditor()
```

AST · строки 20–23

```
21 Инициализирует — : ToolbarExtender(MakeShared<FExtender>())
22 Пустое тело функции.
```

<a id="sym-849633"></a>

## FAvaTransitionEditor::InitEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 25 · function

```
void FAvaTransitionEditor::InitEditor(UAvaTransitionTree * InTransitionTree,const FAvaTransitionEditorInitSettings & InInitSettings)
```

AST · строки 25–49

```
27 Вызывает check(IsValid(InTransitionTree))
29 Записывает в bReadOnly значение InInitSettings.OpenMethod == EAssetOpenMethod::View
31 Записывает в EditorViewModel значение MakeShared<FAvaTransitionEditorViewModel>(InTransitionTree, SharedThis(this))
32 Вызывает EditorViewModel->Initialize(/*Parent*/nullptr)
33 Вызывает EditorViewModel->BindCommands(ToolkitCommands)
35 Вызывает ExtendMenus()
37 Вызывает InitAssetEditor(InInitSettings.ToolkitMode , InInitSettings.ToolkitHost , TEXT("AvaTransitionEditorApp") , FTabManager::FLayout::NullLayout , /*bCreateDefaultStandaloneMenu*/true , /*bCreateDefaultToolbar*/true , InTransitionTree , /*bToolbarFocusable*/false , /*bUseSmallToolbarIcons*/false , InInitSettings.OpenMethod)
48 Вызывает RegisterApplicationModes()
```

<a id="sym-849634"></a>

## FAvaTransitionEditor::SetEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 51 · function

```
void FAvaTransitionEditor::SetEditorMode(EAvaTransitionEditorMode InEditorMode)
```

AST · строки 51–62

```
53 Если (EditorViewModel.IsValid())
55   Объявляет — TSharedRef<FAvaTransitionViewModelSharedData> SharedData = EditorViewModel->GetSharedData();
56   Если (InEditorMode != SharedData->GetEditorMode())
58     Вызывает SharedData->SetEditorMode(InEditorMode)
59     Вызывает EditorViewModel->Refresh()
```

<a id="sym-849635"></a>

## FAvaTransitionEditor::RegisterApplicationModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 64 · function

```
void FAvaTransitionEditor::RegisterApplicationModes()
```

AST · строки 64–83

```
66 Объявляет — TSharedRef<FAvaTransitionEditor> This = SharedThis(this);
68 Объявляет — const TArray<TSharedRef<FAvaTransitionAppMode>, TFixedAllocator<3>> AppModes = { MakeShared<FAvaTransitionParameterMode>(This), MakeShared<FAvaTransitionSimpleMode>(This), MakeShared<FAvaTransitionAdvancedMode>(This), };
75 Перебор — for (const TSharedRef<FAvaTransitionAppMode>& AppMode : AppModes)
77   Вызывает AddApplicationMode(AppMode->GetModeName(), AppMode)
78   Вызывает AppMode->AddToToolbar(ToolbarExtender)
82 Вызывает SetCurrentMode(FAvaTransitionAppMode::StaticGetModeName(EAvaTransitionEditorMode::Default))
```

<a id="sym-849636"></a>

## FAvaTransitionEditor::ExtendMenus

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 85 · function

```
void FAvaTransitionEditor::ExtendMenus()
```

AST · строки 85–123

```
87 Если (!EditorViewModel.IsValid())
89   Завершает вызов без значения
92 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
93 Если (!ToolMenus)
95   Завершает вызов без значения
99 Если (UToolMenu* ToolbarMenu = ToolMenus->ExtendMenu(FAssetEditorToolkit::GetToolMenuToolbarName()))
101   Вызывает ToolbarMenu->AddDynamicSection("PopulateToolbar", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InToolMenu)->void { if (!InToolMenu) { return; } UAssetEditorToolkitMenuContext* ToolbarContext = InToolMenu->FindContext<UAssetEditorToolkitMenuContext>(); if (!ToolbarContext) { return; } TSharedPtr<FAssetEditorToolkit> Toolkit = ToolbarContext->Toolkit.Pin(); if (Toolkit.IsValid() && Toolkit->GetToolkitFName() == FAvaTransitionEditor::ToolkitName) { StaticCastSharedPtr<FAvaTransitionEditor>(Toolkit)->ExtendToolbar(InToolMenu); } }) )
```

<a id="sym-849637"></a>

## FAvaTransitionEditor::ExtendMenus::__anon3509e0ae0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 103 · function

```
void FAvaTransitionEditor::ExtendMenus::__anon3509e0ae0102(UToolMenu* InToolMenu)
```

Лямбда AST · строки 103–120

```
102 Захват лямбды — []
104 Если (!InToolMenu)
106   Завершает вызов без значения
109 Объявляет — UAssetEditorToolkitMenuContext* ToolbarContext = InToolMenu->FindContext<UAssetEditorToolkitMenuContext>();
110 Если (!ToolbarContext)
112   Завершает вызов без значения
115 Объявляет — TSharedPtr<FAssetEditorToolkit> Toolkit = ToolbarContext->Toolkit.Pin();
116 Если (Toolkit.IsValid() && Toolkit->GetToolkitFName() == FAvaTransitionEditor::ToolkitName)
118   Вызывает StaticCastSharedPtr<FAvaTransitionEditor>(Toolkit)->ExtendToolbar(InToolMenu)
```

<a id="sym-849638"></a>

## FAvaTransitionEditor::ExtendToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 125 · function

```
void FAvaTransitionEditor::ExtendToolbar(UToolMenu * InToolMenu)
```

AST · строки 125–131

```
127 Если (EditorViewModel.IsValid())
129   Вызывает EditorViewModel->GetToolbar()->ExtendEditorToolbar(InToolMenu)
```

<a id="sym-849639"></a>

## FAvaTransitionEditor::SetupReadOnlyMenuProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 133 · function

```
void FAvaTransitionEditor::SetupReadOnlyMenuProfiles(FReadOnlyAssetEditorCustomization & InReadOnlyCustomization)
```

AST · строки 133–144

```
135 Вызывает FWorkflowCentricApplication::SetupReadOnlyMenuProfiles(InReadOnlyCustomization)
136 Если (!EditorViewModel.IsValid())
138   Завершает вызов без значения
141 Объявляет — TSharedRef<FAvaTransitionToolbar> ViewModelToolbar = EditorViewModel->GetToolbar();
142 Вызывает ViewModelToolbar->SetReadOnlyProfileName(FAssetEditorToolkit::GetToolMenuToolbarName(), GetReadOnlyMenuProfileName())
143 Вызывает ViewModelToolbar->SetupReadOnlyCustomization(InReadOnlyCustomization)
```

<a id="sym-849640"></a>

## FAvaTransitionEditor::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 146 · function

```
FName FAvaTransitionEditor::GetToolkitFName() const
```

AST · строки 146–149

```
148 Возвращает FAvaTransitionEditor::ToolkitName
```

<a id="sym-849641"></a>

## FAvaTransitionEditor::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 151 · function

```
FText FAvaTransitionEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "Motion Design Transition Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает LOCTEXT("ToolkitName", "Motion Design Transition Editor")
```

<a id="sym-849642"></a>

## FAvaTransitionEditor::GetWorldCentricTabPrefix

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 156 · function

```
FString FAvaTransitionEditor::GetWorldCentricTabPrefix() const
```

AST · строки 156–159

```
158 Возвращает LOCTEXT("WorldCentricTabPrefix_LevelScript", "Script ").ToString()
```

<a id="sym-849643"></a>

## FAvaTransitionEditor::GetWorldCentricTabColorScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.cpp, строка 161 · function

```
FLinearColor FAvaTransitionEditor::GetWorldCentricTabColorScale() const
```

AST · строки 161–164

```
163 Возвращает FLinearColor::White
```

<a id="sym-849644"></a>

## FAvaTransitionEditorInitSettings::FAvaTransitionEditorInitSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 16 · function

```
FAvaTransitionEditorInitSettings::FAvaTransitionEditorInitSettings(const FAssetOpenArgs & InOpenArgs)
```

AST · строки 16–21

```
17 Инициализирует — : ToolkitHost(InOpenArgs.ToolkitHost) , ToolkitMode(InOpenArgs.GetToolkitMode()) , OpenMethod(InOpenArgs.OpenMethod)
20 Пустое тело функции.
```

<a id="sym-849645"></a>

## FAvaTransitionEditor::FAvaTransitionEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 35 · prototype

```
FAvaTransitionEditor::FAvaTransitionEditor()
```

[Разбор связанной реализации](symbols-0850.md#sym-849632)

<a id="sym-849646"></a>

## FAvaTransitionEditor::InitEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 37 · prototype

```
void FAvaTransitionEditor::InitEditor(UAvaTransitionTree * InTransitionTree,const FAvaTransitionEditorInitSettings & InInitSettings)
```

[Разбор связанной реализации](symbols-0850.md#sym-849633)

<a id="sym-849647"></a>

## FAvaTransitionEditor::GetEditorViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 39 · function

```
TSharedPtr<FAvaTransitionEditorViewModel> FAvaTransitionEditor::GetEditorViewModel() const
```

AST · строки 39–42

```
41 Возвращает EditorViewModel
```

<a id="sym-849648"></a>

## FAvaTransitionEditor::SetEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 44 · prototype

```
void FAvaTransitionEditor::SetEditorMode(EAvaTransitionEditorMode InEditorMode)
```

[Разбор связанной реализации](symbols-0850.md#sym-849634)

<a id="sym-849649"></a>

## FAvaTransitionEditor::IsReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 46 · function

```
bool FAvaTransitionEditor::IsReadOnly() const
```

AST · строки 46–49

```
48 Возвращает bReadOnly
```

<a id="sym-849650"></a>

## FAvaTransitionEditor::RegisterApplicationModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 52 · prototype

```
void FAvaTransitionEditor::RegisterApplicationModes()
```

[Разбор связанной реализации](symbols-0850.md#sym-849635)

<a id="sym-849651"></a>

## FAvaTransitionEditor::ExtendMenus

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 54 · prototype

```
void FAvaTransitionEditor::ExtendMenus()
```

[Разбор связанной реализации](symbols-0850.md#sym-849636)

<a id="sym-849652"></a>

## FAvaTransitionEditor::ExtendToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 56 · prototype

```
void FAvaTransitionEditor::ExtendToolbar(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0850.md#sym-849638)

<a id="sym-849653"></a>

## FAvaTransitionEditor::SetupReadOnlyMenuProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 59 · prototype

```
void FAvaTransitionEditor::SetupReadOnlyMenuProfiles(FReadOnlyAssetEditorCustomization & InReadOnlyCustomization)
```

[Разбор связанной реализации](symbols-0850.md#sym-849639)

Комментарий исходника

```
~ Begin FAssetEditorToolkit
```

<a id="sym-849654"></a>

## FAvaTransitionEditor::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 63 · prototype

```
FName FAvaTransitionEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849640)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-849655"></a>

## FAvaTransitionEditor::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 64 · prototype

```
FText FAvaTransitionEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849641)

<a id="sym-849656"></a>

## FAvaTransitionEditor::GetWorldCentricTabPrefix

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 65 · prototype

```
FString FAvaTransitionEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849642)

<a id="sym-849657"></a>

## FAvaTransitionEditor::GetWorldCentricTabColorScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditor.h, строка 66 · prototype

```
FLinearColor FAvaTransitionEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849643)

<a id="sym-849658"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaEditorTransition,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-849659"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorModule.cpp, строка 25 · function

```
LogAvaEditorTransition IMPLEMENT_MODULE(FAvaTransitionEditorModule,AvalancheTransitionEditor)
```

Границы Ctags · строки 25–32

```
29 Вызывает FAvaTransitionEditorCommands::Register()
31 Вызывает IAvaTransitionModule::Get().GetOnValidateTransitionTree().BindRaw(this, &FAvaTransitionEditorModule::ValidateStateTree)
```

<a id="sym-849660"></a>

## FAvaTransitionEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorModule.cpp, строка 34 · function

```
void FAvaTransitionEditorModule::ShutdownModule()
```

AST · строки 34–39

```
36 Вызывает FAvaTransitionEditorCommands::Unregister()
38 Вызывает IAvaTransitionModule::Get().GetOnValidateTransitionTree().Unbind()
```

<a id="sym-849661"></a>

## FAvaTransitionEditorModule::GetOnBuildDefaultTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorModule.cpp, строка 41 · function

```
IAvaTransitionEditorModule::FOnBuildDefaultTransitionTree & FAvaTransitionEditorModule::GetOnBuildDefaultTransitionTree()
```

Границы Ctags · строки 41–44

```
43 Возвращает OnBuildDefaultTransitionTree
```

<a id="sym-849662"></a>

## FAvaTransitionEditorModule::GenerateTransitionTreeOptionsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorModule.cpp, строка 46 · function

```
void FAvaTransitionEditorModule::GenerateTransitionTreeOptionsMenu(UToolMenu * InMenu,IAvaTransitionBehavior * InTransitionBehavior)
```

AST · строки 46–100

```
48 Если (!InMenu || !InTransitionBehavior)
50   Завершает вызов без значения
53 Объявляет — UAvaTransitionTree* TransitionTree = InTransitionBehavior->GetTransitionTree();
54 Если (!TransitionTree)
56   Завершает вызов без значения
59 Объявляет — TWeakInterfacePtr<IAvaTransitionBehavior> TransitionBehaviorWeak = InTransitionBehavior;
61 Объявляет — FToolMenuSection& GeneralSection = InMenu->FindOrAddSection(TEXT("GeneralSection"), LOCTEXT("GeneralSectionLabel", "General"));
63 Вызывает GeneralSection.AddMenuEntry(TEXT("TransitionTreeEnabled") , LOCTEXT("TransitionTreeEnabledLabel", "Enabled") , LOCTEXT("TransitionTreeEnabledTooltip", "Determines whether Transition Tree is Enabled") , TAttribute<FSlateIcon>() , FUIAction(FExecuteAction::CreateStatic(&UE::AvaTransitionEditor::ToggleTransitionTreeEnabled, TransitionBehaviorWeak) , FCanExecuteAction() , FIsActionChecked::CreateStatic(&UE::AvaTransitionEditor::IsTransitionTreeEnabled, TransitionBehaviorWeak)) , EUserInterfaceActionType::ToggleButton)
72 Если (const TSharedPtr<SWidget> ModeSelector = UE::AvaTransitionEditor::CreateTransitionInstancingModeSelector(InTransitionBehavior))
74   Вызывает GeneralSection.AddEntry(FToolMenuEntry::InitWidget(TEXT("TransitionModeSelector") , SNew(SBox) [ ModeSelector.ToSharedRef() ] , FText::GetEmpty() , /*bNoIndent*/true , /*bSearchable*/false , /*bNoPadding*/true))
85 Если (TSharedPtr<SWidget> LayerPicker = UE::AvaTransitionEditor::CreateTransitionLayerPicker(InTransitionBehavior))
87   Объявляет — FToolMenuSection& LayerSection = InMenu->FindOrAddSection(TEXT("LayerSection"), LOCTEXT("LayerSectionLabel", "Layer"));
89   Вызывает LayerSection.AddEntry(FToolMenuEntry::InitWidget(TEXT("TransitionLayerPicker") , SNew(SBox) .HeightOverride(40.f) [ LayerPicker.ToSharedRef() ] , FText::GetEmpty() , /*bNoIndent*/true , /*bSearchable*/false , /*bNoPadding*/true))
```

<a id="sym-849663"></a>

## FAvaTransitionEditorModule::ValidateStateTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorModule.cpp, строка 102 · function

```
void FAvaTransitionEditorModule::ValidateStateTree(UAvaTransitionTree * InTransitionTree)
```

AST · строки 102–143

```
105 Если (!InTransitionTree || InTransitionTree->EditorData)
107   Завершает вызов без значения
110 Объявляет — UAvaTransitionTreeEditorData* EditorData;
112 Объявляет — const UAvaTransitionEditorSettings* TransitionEditorSettings = GetDefault<UAvaTransitionEditorSettings>();
113 Вызывает check(TransitionEditorSettings)
115 Если (UAvaTransitionTreeEditorData* TemplateEditorData = TransitionEditorSettings->LoadDefaultTemplateEditorData())
117   Записывает в EditorData значение DuplicateObject<UAvaTransitionTreeEditorData>(TemplateEditorData, InTransitionTree)
118   Вызывает check(EditorData)
120 Иначе
122   Записывает в EditorData значение NewObject<UAvaTransitionTreeEditorData>(InTransitionTree, NAME_None, RF_Transactional)
123   Вызывает check(EditorData)
125   Записывает в EditorData->Schema значение NewObject<UAvaTransitionTreeSchema>(EditorData)
127   Если (OnBuildDefaultTransitionTree.IsBound())
129     Вызывает OnBuildDefaultTransitionTree.Execute(*EditorData)
131   Иначе
133     Вызывает EditorData->AddRootState()
137 Записывает в InTransitionTree->EditorData значение EditorData
140 Объявляет — FAvaTransitionCompiler Compiler;
141 Вызывает Compiler.SetTransitionTree(InTransitionTree)
142 Вызывает Compiler.Compile(EAvaTransitionEditorMode::Advanced)
```

<a id="sym-849664"></a>

## FAvaTransitionEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorModule.h, строка 13 · prototype

```
void FAvaTransitionEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-849665"></a>

## FAvaTransitionEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorModule.h, строка 14 · prototype

```
void FAvaTransitionEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0850.md#sym-849660)

<a id="sym-849666"></a>

## FAvaTransitionEditorModule::GetOnBuildDefaultTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorModule.h, строка 18 · prototype

```
FOnBuildDefaultTransitionTree & FAvaTransitionEditorModule::GetOnBuildDefaultTransitionTree()
```

[Разбор связанной реализации](symbols-0850.md#sym-849661)

Комментарий исходника

```
~ Begin IAvaTransitionEditorModule
```

<a id="sym-849667"></a>

## FAvaTransitionEditorModule::GenerateTransitionTreeOptionsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorModule.h, строка 19 · prototype

```
void FAvaTransitionEditorModule::GenerateTransitionTreeOptionsMenu(UToolMenu * InMenu,IAvaTransitionBehavior * InTransitionBehavior)
```

[Разбор связанной реализации](symbols-0850.md#sym-849662)

<a id="sym-849668"></a>

## FAvaTransitionEditorModule::ValidateStateTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorModule.h, строка 22 · prototype

```
void FAvaTransitionEditorModule::ValidateStateTree(UAvaTransitionTree * InTransitionTree)
```

[Разбор связанной реализации](symbols-0850.md#sym-849663)

<a id="sym-849669"></a>

## UE::AvaTransitionEditor::CreateTransitionStatusWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 28 · function

```
TSharedPtr<SWidget> UE::AvaTransitionEditor::CreateTransitionStatusWidget(IAvaTransitionBehavior * InTransitionBehavior)
```

AST · строки 28–35

```
30 Если (!InTransitionBehavior)
32   Возвращает nullptr
34 Возвращает SNew(SAvaTransitionTreeStatus, InTransitionBehavior)
```

<a id="sym-849670"></a>

## UE::AvaTransitionEditor::CreateTransitionLayerPicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 37 · function

```
TSharedPtr<SWidget> UE::AvaTransitionEditor::CreateTransitionLayerPicker(IAvaTransitionBehavior * InTransitionBehavior)
```

AST · строки 37–73

```
39 Если (!InTransitionBehavior)
41   Возвращает nullptr
44 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
46 Объявляет — FSinglePropertyParams SinglePropertyParams;
47 Записывает в SinglePropertyParams.NamePlacement значение EPropertyNamePlacement::Hidden
49 Объявляет — TSharedPtr<ISinglePropertyView> PropertyView = PropertyEditorModule.CreateSingleProperty(&InTransitionBehavior->AsUObject() , TEXT("TransitionLayer") , SinglePropertyParams);
53 Если (PropertyView.IsValid())
55   Возвращает SNew(SBox) .Padding(0.f, -6.f) .HeightOverride(28.f) .MaxDesiredWidth(200.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ // Scale down the widget so as to fit the Toolbar without making the Toolbar Bigger SNew(SScaleBox) .Stretch(EStretch::ScaleToFitY) .StretchDirection(EStretchDirection::DownOnly) .HAlign(HAlign_Fill) [ PropertyView.ToSharedRef() ] ]
72 Возвращает nullptr
```

<a id="sym-849671"></a>

## UE::AvaTransitionEditor::CreateTransitionInstancingModeSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 75 · function

```
TSharedPtr<SWidget> UE::AvaTransitionEditor::CreateTransitionInstancingModeSelector(IAvaTransitionBehavior * InTransitionBehavior)
```

AST · строки 75–96

```
77 Объявляет — const FMargin PropertyPadding(2.0f, 0.0f, 2.0f, 0.0f);
79 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("TransitionInstancingModeLabel", "Mode")) ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SAvaTransitionTreeInstancingModeSelector, InTransitionBehavior) ]
```

<a id="sym-849672"></a>

## UE::AvaTransitionEditor::ValidateTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 98 · function

```
void UE::AvaTransitionEditor::ValidateTree(UAvaTransitionTree & InTransitionTree)
```

AST · строки 98–232

```
100 Объявляет — UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(InTransitionTree.EditorData);
101 Если (!EditorData || !EditorData->Schema)
103   Завершает вызов без значения
106 Объявляет — const FString TreeDebugName = InTransitionTree.GetName();
108 Вызывает EditorData->ReparentStates()
111 Если (!EditorData->Evaluators.IsEmpty() && !EditorData->Schema->AllowEvaluators())
113   Вызывает UE_LOGF(LogAvaEditorTransition, Warning , "%ls: Resetting Evaluators due to current schema restrictions." , *TreeDebugName)
117   Вызывает EditorData->Evaluators.Reset()
121 Вызывает EditorData->VisitHierarchy([&TreeDebugName, EditorData](UStateTreeState& State, UStateTreeState*) { // Clear enter conditions if not allowed. if (!State.EnterConditions.IsEmpty() && !EditorData->Schema->AllowEnterConditions()) { UE_LOGF(LogAvaEditorTransition, Warning , "%ls: Resetting Enter Conditions in state %ls due to current schema restrictions." , *TreeDebugName , *State.GetName()); State.EnterConditions.Reset(); } // Keep single and many tasks based on what is allowed. if (!EditorData->Schema->AllowMultipleTasks()) { if (!State.Tasks.IsEmpty()) { State.Tasks.Reset(); UE_LOGF(LogAvaEditorTransition, Warning , "%ls: Resetting Tasks in state %ls due to current schema restrictions." , *TreeDebugName , *State.GetName()); } // Task name is the same as state name. if (FStateTreeTaskBase* Task = State.SingleTask.Node.GetMutablePtr<FStateTreeTaskBase>()) { Task->Name = State.Name; } } else { if (State.SingleTask.Node.IsValid()) { State.SingleTask.Reset(); UE_LOGF(LogAvaEditorTransition, Warning , "%ls: Resetting Single Task in state %ls due to current schema restrictions." , *TreeDebugName , *State.GetName()); } } return EStateTreeVisitor::Continue; })
169 Объявляет — TMap<FGuid, const FPropertyBindingDataView> AllStructValues;
170 Вызывает EditorData->GetAllStructValues(AllStructValues)
171 Вызывает EditorData->GetPropertyEditorBindings()->RemoveInvalidBindings(AllStructValues)
178 Объявляет — TMap<FGuid, FName> IdToName;
180 Вызывает EditorData->VisitHierarchy([&IdToName](const UStateTreeState& State, UStateTreeState* /*ParentState*/) { IdToName.Add(State.ID, State.Name); return EStateTreeVisitor::Continue; })
186 Объявляет — static auto FixChangedStateLinkName = [](FStateTreeStateLink& StateLink, const TMap<FGuid, FName>& IDToName) { if (StateLink.ID.IsValid()) { const FName* Name = IDToName.Find(StateLink.ID); if (Name == nullptr) { // Missing link, we'll show these in the UI return false; } if (StateLink.Name != *Name) { // Name changed, fix! StateLink.Name = *Name; return true; } } return false; };
207 Вызывает EditorData->VisitHierarchy([&IdToName](UStateTreeState& State, UStateTreeState* /*ParentState*/) { if (State.Type == EStateTreeStateType::Linked) { FixChangedStateLinkName(State.LinkedSubtree, IdToName); } for (FStateTreeTransition& Transition : State.Transitions) { FixChangedStateLinkName(Transition.State, IdToName); } return EStateTreeVisitor::Continue; })
224 Вызывает EditorData->VisitHierarchy([](UStateTreeState& State, UStateTreeState* /*ParentState*/) { if (State.Type == EStateTreeStateType::Linked) { State.UpdateParametersFromLinkedSubtree(); } return EStateTreeVisitor::Continue; })
```

<a id="sym-849673"></a>

## UE::AvaTransitionEditor::ValidateTree::__anon2f7b7b1f0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 122 · function

```
UE::AvaTransitionEditor::ValidateTree::__anon2f7b7b1f0102(UStateTreeState& State, UStateTreeState*)
```

Лямбда AST · строки 122–165

```
121 Захват лямбды — [&TreeDebugName, EditorData]
124 Если (!State.EnterConditions.IsEmpty() && !EditorData->Schema->AllowEnterConditions())
126   Вызывает UE_LOGF(LogAvaEditorTransition, Warning , "%ls: Resetting Enter Conditions in state %ls due to current schema restrictions." , *TreeDebugName , *State.GetName())
131   Вызывает State.EnterConditions.Reset()
135 Если (!EditorData->Schema->AllowMultipleTasks())
137   Если (!State.Tasks.IsEmpty())
139     Вызывает State.Tasks.Reset()
140     Вызывает UE_LOGF(LogAvaEditorTransition, Warning , "%ls: Resetting Tasks in state %ls due to current schema restrictions." , *TreeDebugName , *State.GetName())
147   Если (FStateTreeTaskBase* Task = State.SingleTask.Node.GetMutablePtr<FStateTreeTaskBase>())
149     Записывает в Task->Name значение State.Name
152 Иначе
154   Если (State.SingleTask.Node.IsValid())
156     Вызывает State.SingleTask.Reset()
157     Вызывает UE_LOGF(LogAvaEditorTransition, Warning , "%ls: Resetting Single Task in state %ls due to current schema restrictions." , *TreeDebugName , *State.GetName())
164 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-849674"></a>

## UE::AvaTransitionEditor::ValidateTree::__anon2f7b7b1f0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 181 · function

```
UE::AvaTransitionEditor::ValidateTree::__anon2f7b7b1f0202(const UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 181–184

```
180 Захват лямбды — [&IdToName]
182 Вызывает IdToName.Add(State.ID, State.Name)
183 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-849675"></a>

## UE::AvaTransitionEditor::ValidateTree::__anon2f7b7b1f0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 187 · function

```
UE::AvaTransitionEditor::ValidateTree::__anon2f7b7b1f0302(FStateTreeStateLink& StateLink, const TMap<FGuid, FName>& IDToName)
```

Лямбда AST · строки 187–204

```
186 Захват лямбды — []
188 Если (StateLink.ID.IsValid())
190   Объявляет — const FName* Name = IDToName.Find(StateLink.ID);
191   Если (Name == nullptr)
194     Возвращает false
196   Если (StateLink.Name != *Name)
199     Записывает в StateLink.Name значение *Name
200     Возвращает true
203 Возвращает false
```

<a id="sym-849676"></a>

## UE::AvaTransitionEditor::ValidateTree::__anon2f7b7b1f0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 208 · function

```
UE::AvaTransitionEditor::ValidateTree::__anon2f7b7b1f0402(UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 208–220

```
207 Захват лямбды — [&IdToName]
209 Если (State.Type == EStateTreeStateType::Linked)
211   Вызывает FixChangedStateLinkName(State.LinkedSubtree, IdToName)
214 Перебор — for (FStateTreeTransition& Transition : State.Transitions)
216   Вызывает FixChangedStateLinkName(Transition.State, IdToName)
219 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-849677"></a>

## UE::AvaTransitionEditor::ValidateTree::__anon2f7b7b1f0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 225 · function

```
UE::AvaTransitionEditor::ValidateTree::__anon2f7b7b1f0502(UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 225–231

```
224 Захват лямбды — []
226 Если (State.Type == EStateTreeStateType::Linked)
228   Вызывает State.UpdateParametersFromLinkedSubtree()
230 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-849678"></a>

## UE::AvaTransitionEditor::CalculateTreeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 234 · function

```
uint32 UE::AvaTransitionEditor::CalculateTreeHash(UAvaTransitionTree & InTransitionTree)
```

AST · строки 234–255

```
236 Если (!InTransitionTree.EditorData)
238   Возвращает 0
241 Объявляет — static const FName MD_ExcludeFromHash(TEXT("ExcludeFromHash"));
243 Объявляет — class : public FArchiveObjectCrc32 { virtual bool ShouldSkipProperty(const FProperty* InProperty) const override { return !InProperty || FArchiveObjectCrc32::ShouldSkipProperty(InProperty) || InProperty->HasAllPropertyFlags(CPF_Transient) || InProperty->HasMetaData(MD_ExcludeFromHash); } } Archive;
254 Возвращает Archive.Crc32(InTransitionTree.EditorData, 0)
```

<a id="sym-849679"></a>

## UE::AvaTransitionEditor::CalculateTreeHash::__anon2f7b7b1f0610::ShouldSkipProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 245 · function

```
bool UE::AvaTransitionEditor::CalculateTreeHash::__anon2f7b7b1f0610::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 245–251

```
247 Возвращает !InProperty || FArchiveObjectCrc32::ShouldSkipProperty(InProperty) || InProperty->HasAllPropertyFlags(CPF_Transient) || InProperty->HasMetaData(MD_ExcludeFromHash)
```

<a id="sym-849680"></a>

## UE::AvaTransitionEditor::PickTransitionTreeAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 257 · function

```
bool UE::AvaTransitionEditor::PickTransitionTreeAsset(const FText & InDialogTitle,UAvaTransitionTree * & OutTransitionTree)
```

AST · строки 257–276

```
259 Объявляет — FOpenAssetDialogConfig SelectAssetConfig;
260 Записывает в SelectAssetConfig.DialogTitleOverride значение InDialogTitle
261 Записывает в SelectAssetConfig.bAllowMultipleSelection значение false
262 Записывает в SelectAssetConfig.DefaultPath значение TEXT("/Game")
263 Вызывает SelectAssetConfig.AssetClassNames.Add(UAvaTransitionTree::StaticClass()->GetClassPathName())
265 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
267 Объявляет — TArray<FAssetData> AssetData = ContentBrowserModule.Get().CreateModalOpenAssetDialog(SelectAssetConfig);
268 Если (AssetData.IsEmpty())
271   Возвращает false
274 Записывает в OutTransitionTree значение Cast<UAvaTransitionTree>(AssetData[0].GetAsset())
275 Возвращает true
```

<a id="sym-849681"></a>

## UE::AvaTransitionEditor::ToggleTransitionTreeEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 278 · function

```
void UE::AvaTransitionEditor::ToggleTransitionTreeEnabled(TWeakInterfacePtr<IAvaTransitionBehavior> InTransitionBehaviorWeak)
```

AST · строки 278–286

```
280 Если (IAvaTransitionBehavior* const TransitionBehavior = InTransitionBehaviorWeak.Get())
282   Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleTransitionTreeEnabled", "Toggle Transition Tree Enabled"));
283   Вызывает TransitionBehavior->AsUObject().Modify()
284   Вызывает TransitionBehavior->SetEnabled(!TransitionBehavior->IsEnabled())
```

<a id="sym-849682"></a>

## UE::AvaTransitionEditor::IsTransitionTreeEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.cpp, строка 288 · function

```
bool UE::AvaTransitionEditor::IsTransitionTreeEnabled(TWeakInterfacePtr<IAvaTransitionBehavior> InTransitionBehaviorWeak)
```

AST · строки 288–292

```
290 Объявляет — IAvaTransitionBehavior* const TransitionBehavior = InTransitionBehaviorWeak.Get();
291 Возвращает TransitionBehavior && TransitionBehavior->IsEnabled()
```

<a id="sym-849683"></a>

## UE::AvaTransitionEditor::CreateTransitionStatusWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.h, строка 15 · prototype

```
TSharedPtr<SWidget> UE::AvaTransitionEditor::CreateTransitionStatusWidget(IAvaTransitionBehavior * InTransitionBehavior)
```

[Разбор связанной реализации](symbols-0850.md#sym-849669)

<a id="sym-849684"></a>

## UE::AvaTransitionEditor::CreateTransitionLayerPicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.h, строка 17 · prototype

```
TSharedPtr<SWidget> UE::AvaTransitionEditor::CreateTransitionLayerPicker(IAvaTransitionBehavior * InTransitionBehavior)
```

[Разбор связанной реализации](symbols-0850.md#sym-849670)

<a id="sym-849685"></a>

## UE::AvaTransitionEditor::CreateTransitionInstancingModeSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.h, строка 19 · prototype

```
TSharedPtr<SWidget> UE::AvaTransitionEditor::CreateTransitionInstancingModeSelector(IAvaTransitionBehavior * InTransitionBehavior)
```

[Разбор связанной реализации](symbols-0850.md#sym-849671)

<a id="sym-849686"></a>

## UE::AvaTransitionEditor::ValidateTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.h, строка 21 · prototype

```
void UE::AvaTransitionEditor::ValidateTree(UAvaTransitionTree & InTransitionTree)
```

[Разбор связанной реализации](symbols-0850.md#sym-849672)

<a id="sym-849687"></a>

## UE::AvaTransitionEditor::CalculateTreeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.h, строка 23 · prototype

```
uint32 UE::AvaTransitionEditor::CalculateTreeHash(UAvaTransitionTree & InTransitionTree)
```

[Разбор связанной реализации](symbols-0850.md#sym-849678)

<a id="sym-849688"></a>

## UE::AvaTransitionEditor::PickTransitionTreeAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.h, строка 25 · prototype

```
bool UE::AvaTransitionEditor::PickTransitionTreeAsset(const FText & InDialogTitle,UAvaTransitionTree * & OutTransitionTree)
```

[Разбор связанной реализации](symbols-0850.md#sym-849680)

<a id="sym-849689"></a>

## UE::AvaTransitionEditor::ToggleTransitionTreeEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.h, строка 27 · prototype

```
void UE::AvaTransitionEditor::ToggleTransitionTreeEnabled(TWeakInterfacePtr<IAvaTransitionBehavior> InTransitionBehaviorWeak)
```

[Разбор связанной реализации](symbols-0850.md#sym-849681)

<a id="sym-849690"></a>

## UE::AvaTransitionEditor::IsTransitionTreeEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionEditorUtils.h, строка 29 · prototype

```
bool UE::AvaTransitionEditor::IsTransitionTreeEnabled(TWeakInterfacePtr<IAvaTransitionBehavior> InTransitionBehaviorWeak)
```

[Разбор связанной реализации](symbols-0850.md#sym-849682)

<a id="sym-849691"></a>

## FAvaTransitionSelection::SetSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionSelection.cpp, строка 8 · function

```
void FAvaTransitionSelection::SetSelectedItems(TConstArrayView<TSharedPtr<FAvaTransitionViewModel>> InSelectedItems)
```

AST · строки 8–55

```
11 Объявляет — TArray<TSharedRef<FAvaTransitionViewModel>> ItemsToDeselect = MoveTemp(SelectedViewModels);
12 Объявляет — TArray<TSharedRef<FAvaTransitionViewModel>> ItemsToSelect;
14 Вызывает SelectedViewModels.Empty(InSelectedItems.Num())
17 Вызывает ItemsToSelect.Reserve(InSelectedItems.Num())
19 Перебор — for (TSharedPtr<FAvaTransitionViewModel> Item : InSelectedItems)
21   Если (Item->IsA<IAvaTransitionSelectableExtension>())
23     Объявляет — TSharedRef<FAvaTransitionViewModel> ItemRef = Item.ToSharedRef();
25     Вызывает SelectedViewModels.Add(ItemRef)
30     Если (ItemsToDeselect.Remove(ItemRef) == 0)
32       Вызывает ItemsToSelect.Add(ItemRef)
37 Объявляет — auto SetSelection = [](const TSharedRef<FAvaTransitionViewModel>& InItem, bool bInSelected) { IAvaTransitionSelectableExtension* Selectable = InItem->CastTo<IAvaTransitionSelectableExtension>(); check(Selectable); Selectable->SetSelected(bInSelected); };
44 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& Item : ItemsToDeselect)
46   Вызывает SetSelection(Item, false)
49 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& Item : ItemsToSelect)
51   Вызывает SetSelection(Item, true)
54 Вызывает OnSelectionChangedDelegate.Broadcast(SelectedViewModels)
```

<a id="sym-849692"></a>

## FAvaTransitionSelection::SetSelectedItems::__anon974c62ed0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionSelection.cpp, строка 38 · function

```
FAvaTransitionSelection::SetSelectedItems::__anon974c62ed0102(const TSharedRef<FAvaTransitionViewModel>& InItem, bool bInSelected)
```

Лямбда AST · строки 38–42

```
37 Захват лямбды — []
39 Объявляет — IAvaTransitionSelectableExtension* Selectable = InItem->CastTo<IAvaTransitionSelectableExtension>();
40 Вызывает check(Selectable)
41 Вызывает Selectable->SetSelected(bInSelected)
```

<a id="sym-849693"></a>

## FAvaTransitionSelection::ClearSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionSelection.cpp, строка 57 · function

```
void FAvaTransitionSelection::ClearSelectedItems()
```

Передаёт управление SetSelectedItems с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает SetSelectedItems({})
```

<a id="sym-849694"></a>

## FAvaTransitionSelection::SetSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionSelection.h, строка 16 · prototype

```
void FAvaTransitionSelection::SetSelectedItems(TConstArrayView<TSharedPtr<FAvaTransitionViewModel>> InSelectedItems)
```

[Разбор связанной реализации](symbols-0850.md#sym-849691)

<a id="sym-849695"></a>

## FAvaTransitionSelection::ClearSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionSelection.h, строка 18 · prototype

```
void FAvaTransitionSelection::ClearSelectedItems()
```

[Разбор связанной реализации](symbols-0850.md#sym-849693)

<a id="sym-849696"></a>

## FAvaTransitionSelection::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionSelection.h, строка 20 · prototype

```
FAvaTransitionSelection::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSelectionChanged,TConstArrayView<TSharedRef<FAvaTransitionViewModel>>)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged,TConstArrayView<TSharedRef<FAvaTransitionViewModel>>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-849697"></a>

## FAvaTransitionSelection::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionSelection.h, строка 21 · function

```
FOnSelectionChanged & FAvaTransitionSelection::OnSelectionChanged()
```

Границы Ctags · строки 21–24

```
23 Возвращает OnSelectionChangedDelegate
```

<a id="sym-849698"></a>

## FAvaTransitionSelection::GetSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionSelection.h, строка 26 · function

```
TConstArrayView<TSharedRef<FAvaTransitionViewModel>> FAvaTransitionSelection::GetSelectedItems() const
```

AST · строки 26–29

```
28 Возвращает SelectedViewModels
```

<a id="sym-849699"></a>

## UAvaTransitionTreeEditorData::UAvaTransitionTreeEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeEditorData.cpp, строка 6 · function

```
UAvaTransitionTreeEditorData::UAvaTransitionTreeEditorData()
```

AST с фрагментами · строки 6–31

```
8 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TransitionLayer_DEPRECATED = UE::AvaTransition::FDefaultTags::Get().DefaultLayer.MakeTagHandle();
10 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FStateTreeEditorColor DefaultColor;
13 Записывает в DefaultColor.ColorRef значение FStateTreeEditorColorRef(UE::AvaTransitionEditor::ColorId_Default)
14 Записывает в DefaultColor.Color значение FLinearColor(0, 0.15f, 0.2f)
15 Записывает в DefaultColor.DisplayName значение TEXT("Default Color")
17 Объявляет — FStateTreeEditorColor InColor;
18 Записывает в InColor.ColorRef значение FStateTreeEditorColorRef(UE::AvaTransitionEditor::ColorId_In)
19 Записывает в InColor.Color значение FLinearColor(0, 0.2f, 0)
20 Записывает в InColor.DisplayName значение TEXT("In Color")
22 Объявляет — FStateTreeEditorColor OutColor;
23 Записывает в OutColor.ColorRef значение FStateTreeEditorColorRef(UE::AvaTransitionEditor::ColorId_Out)
24 Записывает в OutColor.Color значение FLinearColor(0.2f, 0, 0.15f)
25 Записывает в OutColor.DisplayName значение TEXT("Out Color")
27 Вызывает Colors.Empty(3)
28 Вызывает Colors.Add(MoveTemp(DefaultColor))
29 Вызывает Colors.Add(MoveTemp(InColor))
30 Вызывает Colors.Add(MoveTemp(OutColor))
```

<a id="sym-849700"></a>

## UAvaTransitionTreeEditorData::CreateState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeEditorData.cpp, строка 33 · function

```
UStateTreeState & UAvaTransitionTreeEditorData::CreateState(const UStateTreeState & InSiblingState,bool bInAfter)
```

Границы Ctags · строки 33–61

```
35 Объявляет — UObject* Outer = this;
36 Если (InSiblingState.Parent)
38   Записывает в Outer значение InSiblingState.Parent
41 Вызывает check(Outer)
42 Объявляет — UStateTreeState* State = NewObject<UStateTreeState>(Outer, NAME_None, RF_Transactional);
43 Вызывает check(State)
45 Записывает в State->Parent значение InSiblingState.Parent
47 Объявляет — TArray<TObjectPtr<UStateTreeState>>& Children = State->Parent ? State->Parent->Children : SubTrees;
51 Объявляет — int32 ChildIndex = Children.IndexOfByKey(&InSiblingState);
52 Записывает в ChildIndex значение FMath::Clamp(ChildIndex, 0, Children.Num() - 1)
54 Если (bInAfter)
56   Операция — ++ChildIndex
59 Вызывает Children.Insert(State, ChildIndex)
60 Возвращает *State
```

<a id="sym-849701"></a>

## UAvaTransitionTreeEditorData::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeEditorData.cpp, строка 63 · function

```
bool UAvaTransitionTreeEditorData::Compare(const UAvaTransitionTreeEditorData * InEditorData) const
```

AST · строки 63–68

```
67 Возвращает InEditorData && (this == InEditorData || GetRootParametersGuid() == InEditorData->GetRootParametersGuid())
```

<a id="sym-849702"></a>

## UAvaTransitionTreeEditorData::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeEditorData.cpp, строка 70 · function

```
FAvaTagHandle UAvaTransitionTreeEditorData::GetTransitionLayer() const
```

AST с фрагментами · строки 70–75

```
72 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return TransitionLayer_DEPRECATED;
74 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-849703"></a>

## UAvaTransitionTreeEditorData::SetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeEditorData.cpp, строка 77 · function

```
void UAvaTransitionTreeEditorData::SetTransitionLayer(const FAvaTagHandle & InTransitionLayer)
```

AST с фрагментами · строки 77–82

```
79 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TransitionLayer_DEPRECATED = InTransitionLayer;
81 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-849704"></a>

## UAvaTransitionTreeEditorData::GetTransitionLayerPropertyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeEditorData.cpp, строка 84 · function

```
FName UAvaTransitionTreeEditorData::GetTransitionLayerPropertyName()
```

AST · строки 84–87

```
86 Возвращает NAME_None
```

<a id="sym-849705"></a>

## UAvaTransitionTreeFactory::UAvaTransitionTreeFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeFactory.cpp, строка 9 · function

```
UAvaTransitionTreeFactory::UAvaTransitionTreeFactory()
```

AST · строки 9–15

```
11 Записывает в SupportedClass значение UAvaTransitionTree::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditorImport значение false
14 Записывает в bEditAfterNew значение true
```

<a id="sym-849706"></a>

## UAvaTransitionTreeFactory::GetMenuCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeFactory.cpp, строка 17 · function

```
uint32 UAvaTransitionTreeFactory::GetMenuCategories() const
```

AST · строки 17–21

```
19 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
20 Возвращает AssetTools.FindAdvancedAssetCategory(TEXT("MotionDesignCategory"))
```

<a id="sym-849707"></a>

## UAvaTransitionTreeFactory::FactoryCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeFactory.cpp, строка 23 · function

```
UObject * UAvaTransitionTreeFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 23–35

```
25 Если (ensure(SupportedClass == InClass))
27   Объявляет — UAvaTransitionTree* TransitionTree = NewObject<UAvaTransitionTree>(InParent, InName, InFlags);
28   Если (TransitionTree)
30     Вызывает IAvaTransitionModule::Get().GetOnValidateTransitionTree().ExecuteIfBound(TransitionTree)
32   Возвращает TransitionTree
34 Возвращает nullptr
```

<a id="sym-849708"></a>

## UAvaTransitionTreeFactory::UAvaTransitionTreeFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeFactory.h, строка 14 · prototype

```
UAvaTransitionTreeFactory::UAvaTransitionTreeFactory()
```

[Разбор связанной реализации](symbols-0850.md#sym-849705)

<a id="sym-849709"></a>

## UAvaTransitionTreeFactory::GetMenuCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeFactory.h, строка 17 · prototype

```
uint32 UAvaTransitionTreeFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849706)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-849710"></a>

## UAvaTransitionTreeFactory::FactoryCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/AvaTransitionTreeFactory.h, строка 18 · prototype

```
UObject * UAvaTransitionTreeFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0850.md#sym-849707)

<a id="sym-849711"></a>

## UE::AvaTransitionEditor::Private::CreateCompilerResultsListing

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 30 · function

```
TSharedRef<IMessageLogListing> UE::AvaTransitionEditor::Private::CreateCompilerResultsListing()
```

AST · строки 30–42

```
32 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
35 Объявляет — FMessageLogInitializationOptions LogOptions;
36 Записывает в LogOptions.bShowPages значение false
37 Записывает в LogOptions.bShowFilters значение false
38 Записывает в LogOptions.bAllowClear значение false
39 Записывает в LogOptions.MaxPageCount значение 1
41 Возвращает MessageLogModule.CreateLogListing("AvaTransitionTreeCompiler", LogOptions)
```

<a id="sym-849712"></a>

## FAvaTransitionCompiler::FAvaTransitionCompiler

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 45 · function

```
FAvaTransitionCompiler::FAvaTransitionCompiler()
```

AST · строки 45–48

```
46 Инициализирует — : CompilerResultsListing(UE::AvaTransitionEditor::Private::CreateCompilerResultsListing())
47 Пустое тело функции.
```

<a id="sym-849713"></a>

## FAvaTransitionCompiler::SetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 50 · function

```
void FAvaTransitionCompiler::SetTransitionTree(UAvaTransitionTree * InTransitionTree)
```

Выполняет присваивание TransitionTreeWeak из InTransitionTree. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в TransitionTreeWeak значение InTransitionTree
```

<a id="sym-849714"></a>

## FAvaTransitionCompiler::GetCompilerResultsListing

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 55 · function

```
IMessageLogListing & FAvaTransitionCompiler::GetCompilerResultsListing()
```

Возвращает результат CompilerResultsListing.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–58

```
57 Возвращает CompilerResultsListing.Get()
```

<a id="sym-849715"></a>

## FAvaTransitionCompiler::GetOnCompileFailed

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 60 · function

```
FSimpleDelegate & FAvaTransitionCompiler::GetOnCompileFailed()
```

Границы Ctags · строки 60–63

```
62 Возвращает OnCompileFail
```

<a id="sym-849716"></a>

## FAvaTransitionCompiler::Compile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 65 · function

```
bool FAvaTransitionCompiler::Compile(EAvaTransitionEditorMode InCompileMode)
```

AST · строки 65–119

```
67 Объявляет — UAvaTransitionTree* TransitionTree = TransitionTreeWeak.Get();
68 Если (!TransitionTree)
70   Возвращает false
73 Если (UAvaTransitionTreeEditorData* EditorData = Cast<UAvaTransitionTreeEditorData>(TransitionTree->EditorData))
76   Вызывает EditorData->SubTrees.RemoveAll( [](const UStateTreeState* InState) { return !IsValid(InState); })
83 Вызывает UpdateTree()
85 Объявляет — FStateTreeCompilerLog Log;
86 Объявляет — FStateTreeCompiler Compiler(Log);
88 Записывает в bLastCompileSucceeded значение Compiler.Compile(*TransitionTree)
90 Вызывает CompilerResultsListing->ClearMessages()
91 Вызывает Log.AppendToLog(&CompilerResultsListing.Get())
93 Если (bLastCompileSucceeded)
96   Записывает в TransitionTree->LastCompiledEditorDataHash значение EditorDataHash
97   Вызывает UE::StateTree::Delegates::OnPostCompile.Broadcast(*TransitionTree)
99 Иначе
102   Вызывает TransitionTree->ResetCompiled()
103   Вызывает OnCompileFail.ExecuteIfBound()
106 Объявляет — const UStateTreeEditorSettings* Settings = GetMutableDefault<UStateTreeEditorSettings>();
108 Объявляет — const bool bShouldSaveOnCompile = Settings->SaveOnCompile == EStateTreeSaveOnCompile::Always || (Settings->SaveOnCompile == EStateTreeSaveOnCompile::SuccessOnly && bLastCompileSucceeded);
111 Если (bShouldSaveOnCompile)
113   Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ TransitionTree->GetPackage() } , /*bCheckDirty*/true , /*bPromptToSave*/false)
118 Возвращает true
```

<a id="sym-849717"></a>

## FAvaTransitionCompiler::Compile::__anond4a6970c0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 78 · function

```
FAvaTransitionCompiler::Compile::__anond4a6970c0102(const UStateTreeState* InState)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — []
79 Возвращает !IsValid(InState)
```

<a id="sym-849718"></a>

## FAvaTransitionCompiler::UpdateTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 121 · function

```
void FAvaTransitionCompiler::UpdateTree()
```

AST · строки 121–132

```
123 Объявляет — UAvaTransitionTree* TransitionTree = TransitionTreeWeak.Get();
124 Если (!TransitionTree)
126   Завершает вызов без значения
129 Вызывает UE::AvaTransitionEditor::ValidateTree(*TransitionTree)
131 Записывает в EditorDataHash значение UE::AvaTransitionEditor::CalculateTreeHash(*TransitionTree)
```

<a id="sym-849719"></a>

## FAvaTransitionCompiler::GetCompileStatusIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 134 · function

```
FSlateIcon FAvaTransitionCompiler::GetCompileStatusIcon() const
```

AST · строки 134–157

```
136 Объявляет — static const FName CompileStatusBackground("Blueprint.CompileStatus.Background");
137 Объявляет — static const FName CompileStatusUnknown("Blueprint.CompileStatus.Overlay.Unknown");
138 Объявляет — static const FName CompileStatusError("Blueprint.CompileStatus.Overlay.Error");
139 Объявляет — static const FName CompileStatusGood("Blueprint.CompileStatus.Overlay.Good");
141 Объявляет — UAvaTransitionTree* TransitionTree = TransitionTreeWeak.Get();
142 Если (!TransitionTree)
144   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown)
147 Если (TransitionTree->IsEditorDataDirty())
149   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown)
151 Иначе
151   Если (!TransitionTree->IsReadyToRun())
153     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusError)
156 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusGood)
```

<a id="sym-849720"></a>

## FAvaTransitionCompiler::CreateCompilerResultsWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 159 · function

```
TSharedRef<SWidget> FAvaTransitionCompiler::CreateCompilerResultsWidget() const
```

AST · строки 159–163

```
161 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
162 Возвращает MessageLogModule.CreateLogListingWidget(CompilerResultsListing)
```

<a id="sym-849721"></a>

## FAvaTransitionCompiler::SetSaveOnCompile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 165 · function

```
void FAvaTransitionCompiler::SetSaveOnCompile(EStateTreeSaveOnCompile InSaveOnCompileType)
```

AST · строки 165–171

```
167 Объявляет — UStateTreeEditorSettings* Settings = GetMutableDefault<UStateTreeEditorSettings>();
168 Вызывает check(Settings)
169 Записывает в Settings->SaveOnCompile значение InSaveOnCompileType
170 Вызывает Settings->SaveConfig()
```

<a id="sym-849722"></a>

## FAvaTransitionCompiler::HasSaveOnCompile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 173 · function

```
bool FAvaTransitionCompiler::HasSaveOnCompile(EStateTreeSaveOnCompile InSaveOnCompileType)
```

AST · строки 173–178

```
175 Объявляет — const UStateTreeEditorSettings* Settings = GetDefault<UStateTreeEditorSettings>();
176 Вызывает check(Settings)
177 Возвращает Settings->SaveOnCompile == InSaveOnCompileType
```

<a id="sym-849723"></a>

## FAvaTransitionCompiler::GenerateCompileOptionsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 180 · function

```
void FAvaTransitionCompiler::GenerateCompileOptionsMenu(UToolMenu * InMenu)
```

AST · строки 180–197

```
182 Объявляет — auto MakeSaveOnCompileMenu = [](UToolMenu* InSubMenu) { FToolMenuSection& Section = InSubMenu->AddSection("CompileOptions"); const FAvaTransitionEditorCommands& Commands = FAvaTransitionEditorCommands::Get(); Section.AddMenuEntry(Commands.SaveOnCompile_Never); Section.AddMenuEntry(Commands.SaveOnCompile_SuccessOnly); Section.AddMenuEntry(Commands.SaveOnCompile_Always); };
192 Объявляет — FToolMenuSection& Section = InMenu->AddSection(TEXT("CompileOptions"));
193 Вызывает Section.AddSubMenu("SaveOnCompile" , LOCTEXT("SaveOnCompileSubMenu", "Save on Compile") , LOCTEXT("SaveOnCompileSubMenu_ToolTip", "Determines how the StateTree is saved whenever you compile it.") , FNewToolMenuDelegate::CreateLambda(MakeSaveOnCompileMenu))
```

<a id="sym-849724"></a>

## FAvaTransitionCompiler::GenerateCompileOptionsMenu::__anond4a6970c0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.cpp, строка 183 · function

```
FAvaTransitionCompiler::GenerateCompileOptionsMenu::__anond4a6970c0202(UToolMenu* InSubMenu)
```

Лямбда AST · строки 183–190

```
182 Захват лямбды — []
184 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection("CompileOptions");
186 Объявляет — const FAvaTransitionEditorCommands& Commands = FAvaTransitionEditorCommands::Get();
187 Вызывает Section.AddMenuEntry(Commands.SaveOnCompile_Never)
188 Вызывает Section.AddMenuEntry(Commands.SaveOnCompile_SuccessOnly)
189 Вызывает Section.AddMenuEntry(Commands.SaveOnCompile_Always)
```

<a id="sym-849725"></a>

## FAvaTransitionCompiler::FAvaTransitionCompiler

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 20 · prototype

```
FAvaTransitionCompiler::FAvaTransitionCompiler()
```

[Разбор связанной реализации](symbols-0850.md#sym-849712)

<a id="sym-849726"></a>

## FAvaTransitionCompiler::SetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 22 · prototype

```
void FAvaTransitionCompiler::SetTransitionTree(UAvaTransitionTree * InTransitionTree)
```

[Разбор связанной реализации](symbols-0850.md#sym-849713)

<a id="sym-849727"></a>

## FAvaTransitionCompiler::GetCompilerResultsListing

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 24 · prototype

```
IMessageLogListing & FAvaTransitionCompiler::GetCompilerResultsListing()
```

[Разбор связанной реализации](symbols-0850.md#sym-849714)

<a id="sym-849728"></a>

## FAvaTransitionCompiler::GetOnCompileFailed

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 26 · prototype

```
FSimpleDelegate & FAvaTransitionCompiler::GetOnCompileFailed()
```

[Разбор связанной реализации](symbols-0850.md#sym-849715)

<a id="sym-849729"></a>

## FAvaTransitionCompiler::Compile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 28 · prototype

```
bool FAvaTransitionCompiler::Compile(EAvaTransitionEditorMode InCompileMode)
```

[Разбор связанной реализации](symbols-0850.md#sym-849716)

<a id="sym-849730"></a>

## FAvaTransitionCompiler::UpdateTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 30 · prototype

```
void FAvaTransitionCompiler::UpdateTree()
```

[Разбор связанной реализации](symbols-0850.md#sym-849718)

<a id="sym-849731"></a>

## FAvaTransitionCompiler::GetCompileStatusIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 32 · prototype

```
FSlateIcon FAvaTransitionCompiler::GetCompileStatusIcon() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849719)

<a id="sym-849732"></a>

## FAvaTransitionCompiler::CreateCompilerResultsWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 34 · prototype

```
TSharedRef<SWidget> FAvaTransitionCompiler::CreateCompilerResultsWidget() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849720)

<a id="sym-849733"></a>

## FAvaTransitionCompiler::SetSaveOnCompile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 36 · prototype

```
void FAvaTransitionCompiler::SetSaveOnCompile(EStateTreeSaveOnCompile InSaveOnCompileType)
```

[Разбор связанной реализации](symbols-0850.md#sym-849721)

<a id="sym-849734"></a>

## FAvaTransitionCompiler::HasSaveOnCompile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 38 · prototype

```
bool FAvaTransitionCompiler::HasSaveOnCompile(EStateTreeSaveOnCompile InSaveOnCompileType)
```

[Разбор связанной реализации](symbols-0850.md#sym-849722)

<a id="sym-849735"></a>

## FAvaTransitionCompiler::GenerateCompileOptionsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Compiler/AvaTransitionCompiler.h, строка 40 · prototype

```
void FAvaTransitionCompiler::GenerateCompileOptionsMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0850.md#sym-849723)

<a id="sym-849736"></a>

## FAvaStateTreeStateCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaStateTreeStateCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FAvaStateTreeStateCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FAvaStateTreeStateCustomization>()
```

<a id="sym-849737"></a>

## FAvaStateTreeStateCustomization::IsPropertyVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaStateTreeStateCustomization.cpp, строка 20 · function

```
bool FAvaStateTreeStateCustomization::IsPropertyVisible(const FPropertyAndParent & InPropertyAndParent)
```

AST · строки 20–26

```
22 Объявляет — const FName PropertyName = InPropertyAndParent.Property.GetFName();
24 Возвращает PropertyName != GET_MEMBER_NAME_CHECKED(UStateTreeState, bCheckPrerequisitesWhenActivatingChildDirectly) && PropertyName != GET_MEMBER_NAME_CHECKED(UStateTreeState, RequiredEventToEnter)
```

<a id="sym-849738"></a>

## FAvaStateTreeStateCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaStateTreeStateCustomization.cpp, строка 28 · function

```
void FAvaStateTreeStateCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 28–69

```
30 Если (TSharedPtr<IDetailCustomization> Customization = GetDefaultCustomization())
32   Вызывает Customization->CustomizeDetails(InDetailBuilder)
35 Вызывает InDetailBuilder.HideCategory(TEXT("State"))
36 Вызывает InDetailBuilder.HideCategory(TEXT("Transitions"))
37 Вызывает InDetailBuilder.HideCategory(TEXT("Parameters"))
38 Вызывает InDetailBuilder.HideCategory(TEXT("Selection Utility"))
40 Вызывает InDetailBuilder.EditCategory(TEXT("Enter Conditions")).InitiallyCollapsed(false)
41 Вызывает InDetailBuilder.EditCategory(TEXT("Task")).InitiallyCollapsed(false)
42 Вызывает InDetailBuilder.EditCategory(TEXT("Tasks")).InitiallyCollapsed(false)
44 Объявляет — IDetailCategoryBuilder& GeneralCategory = InDetailBuilder.EditCategory(TEXT("General"), LOCTEXT("GeneralCategory", "General"), ECategoryPriority::Important);
45 Вызывает GeneralCategory.SetSortOrder(0)
46 Вызывает GeneralCategory.AddProperty(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, ColorRef)))
48 Объявляет — IDetailCategoryBuilder& TransitionCategory = InDetailBuilder.EditCategory(TEXT("Transition"), LOCTEXT("TransitionCategory", "Transition"), ECategoryPriority::Important);
49 Вызывает TransitionCategory.SetSortOrder(10)
51 Объявляет — TSharedPtr<IPropertyHandleArray> TransitionArrayHandle;
52 Если (TSharedPtr<IPropertyHandle> TransitionsHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, Transitions)))
54   Записывает в TransitionArrayHandle значение TransitionsHandle->AsArray()
57 Объявляет — const FText TransitionType = LOCTEXT("TransitionType", "Transition Type");
58 Операция — TransitionCategory.AddCustomRow(TransitionType) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(TransitionType) ] .ValueContent() [ SNew(SAvaTransitionTransitionType, TransitionArrayHandle) ]
```

<a id="sym-849739"></a>

## FAvaStateTreeStateCustomization::GetDefaultCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaStateTreeStateCustomization.cpp, строка 71 · function

```
TSharedPtr<IDetailCustomization> FAvaStateTreeStateCustomization::GetDefaultCustomization() const
```

AST · строки 71–84

```
73 Объявляет — const FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
75 Объявляет — const FCustomDetailLayoutNameMap& CustomizationMap = PropertyModule.GetClassNameToDetailLayoutNameMap();
76 Объявляет — const FDetailLayoutCallback* DefaultLayoutCallback = CustomizationMap.Find(UStateTreeState::StaticClass()->GetFName());
78 Если (DefaultLayoutCallback && DefaultLayoutCallback->DetailLayoutDelegate.IsBound())
80   Возвращает DefaultLayoutCallback->DetailLayoutDelegate.Execute()
83 Возвращает nullptr
```

<a id="sym-849740"></a>

## FAvaStateTreeStateCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaStateTreeStateCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FAvaStateTreeStateCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0850.md#sym-849736)

<a id="sym-849741"></a>

## FAvaStateTreeStateCustomization::IsPropertyVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaStateTreeStateCustomization.h, строка 15 · prototype

```
bool FAvaStateTreeStateCustomization::IsPropertyVisible(const FPropertyAndParent & InPropertyAndParent)
```

[Разбор связанной реализации](symbols-0850.md#sym-849737)

<a id="sym-849742"></a>

## FAvaStateTreeStateCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaStateTreeStateCustomization.h, строка 19 · prototype

```
void FAvaStateTreeStateCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0850.md#sym-849738)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-849743"></a>

## FAvaStateTreeStateCustomization::GetDefaultCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaStateTreeStateCustomization.h, строка 23 · prototype

```
TSharedPtr<IDetailCustomization> FAvaStateTreeStateCustomization::GetDefaultCustomization() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849739)

<a id="sym-849744"></a>

## FAvaTransitionTreeEditorDataCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FAvaTransitionTreeEditorDataCustomization::MakeInstance(TWeakPtr<FAvaTransitionViewModelSharedData> InSharedDataWeak)
```

AST · строки 13–16

```
15 Возвращает MakeShared<FAvaTransitionTreeEditorDataCustomization>(InSharedDataWeak)
```

<a id="sym-849745"></a>

## FAvaTransitionTreeEditorDataCustomization::FAvaTransitionTreeEditorDataCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.cpp, строка 18 · function

```
FAvaTransitionTreeEditorDataCustomization::FAvaTransitionTreeEditorDataCustomization(const TWeakPtr<FAvaTransitionViewModelSharedData> & InSharedDataWeak)
```

AST · строки 18–21

```
19 Инициализирует — : SharedDataWeak(InSharedDataWeak)
20 Пустое тело функции.
```

<a id="sym-849746"></a>

## FAvaTransitionTreeEditorDataCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.cpp, строка 23 · function

```
void FAvaTransitionTreeEditorDataCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 23–47

```
25 Объявляет — const EAvaTransitionEditorMode EditorMode = GetEditorMode();
28 Если (EditorMode != EAvaTransitionEditorMode::Parameter)
30   Если (TSharedPtr<IDetailCustomization> Customization = GetDefaultCustomization())
32     Вызывает Customization->CustomizeDetails(InDetailBuilder)
36 Если (EditorMode != EAvaTransitionEditorMode::Advanced)
38   Вызывает InDetailBuilder.HideCategory(TEXT("Evaluators"))
39   Вызывает InDetailBuilder.HideCategory(TEXT("Global Tasks"))
42 Если (EditorMode == EAvaTransitionEditorMode::Parameter)
44   Вызывает InDetailBuilder.HideCategory(TEXT("Theme"))
45   Вызывает CustomizeParameters(InDetailBuilder)
```

<a id="sym-849747"></a>

## FAvaTransitionTreeEditorDataCustomization::CustomizeParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.cpp, строка 49 · function

```
void FAvaTransitionTreeEditorDataCustomization::CustomizeParameters(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 49–61

```
51 Объявляет — TSharedPtr<IPropertyHandle> RootParametersHandle = InDetailBuilder.GetProperty(TEXT("RootParameterPropertyBag"));
52 Вызывает check(RootParametersHandle)
53 Вызывает RootParametersHandle->MarkHiddenByCustomization()
55 Объявляет — TSharedRef<FPropertyBagInstanceDataDetails> InstanceDetails = MakeShared<FPropertyBagInstanceDataDetails>(RootParametersHandle , InDetailBuilder.GetPropertyUtilities() , /*bFixedLayout*/true);
59 Вызывает InDetailBuilder.EditCategory(TEXT("Parameters")) .AddCustomBuilder(InstanceDetails)
```

<a id="sym-849748"></a>

## FAvaTransitionTreeEditorDataCustomization::GetEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.cpp, строка 63 · function

```
EAvaTransitionEditorMode FAvaTransitionTreeEditorDataCustomization::GetEditorMode() const
```

AST · строки 63–72

```
65 Если (TSharedPtr<FAvaTransitionViewModelSharedData> SharedData = SharedDataWeak.Pin())
67   Возвращает SharedData->GetEditorMode()
71 Возвращает EAvaTransitionEditorMode::Advanced
```

<a id="sym-849749"></a>

## FAvaTransitionTreeEditorDataCustomization::GetDefaultCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.cpp, строка 74 · function

```
TSharedPtr<IDetailCustomization> FAvaTransitionTreeEditorDataCustomization::GetDefaultCustomization() const
```

AST · строки 74–87

```
76 Объявляет — const FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
78 Объявляет — const FCustomDetailLayoutNameMap& CustomizationMap = PropertyModule.GetClassNameToDetailLayoutNameMap();
79 Объявляет — const FDetailLayoutCallback* DefaultLayoutCallback = CustomizationMap.Find(UStateTreeEditorData::StaticClass()->GetFName());
81 Если (DefaultLayoutCallback && DefaultLayoutCallback->DetailLayoutDelegate.IsBound())
83   Возвращает DefaultLayoutCallback->DetailLayoutDelegate.Execute()
86 Возвращает nullptr
```

<a id="sym-849750"></a>

## FAvaTransitionTreeEditorDataCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FAvaTransitionTreeEditorDataCustomization::MakeInstance(TWeakPtr<FAvaTransitionViewModelSharedData> InSharedDataWeak)
```

[Разбор связанной реализации](symbols-0850.md#sym-849744)

<a id="sym-849751"></a>

## FAvaTransitionTreeEditorDataCustomization::FAvaTransitionTreeEditorDataCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.h, строка 16 · prototype

```
FAvaTransitionTreeEditorDataCustomization::FAvaTransitionTreeEditorDataCustomization(const TWeakPtr<FAvaTransitionViewModelSharedData> & InSharedDataWeak)
```

[Разбор связанной реализации](symbols-0850.md#sym-849745)

<a id="sym-849752"></a>

## FAvaTransitionTreeEditorDataCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.h, строка 20 · prototype

```
void FAvaTransitionTreeEditorDataCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0850.md#sym-849746)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-849753"></a>

## FAvaTransitionTreeEditorDataCustomization::CustomizeParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.h, строка 24 · prototype

```
void FAvaTransitionTreeEditorDataCustomization::CustomizeParameters(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0850.md#sym-849747)

<a id="sym-849754"></a>

## FAvaTransitionTreeEditorDataCustomization::GetEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.h, строка 26 · prototype

```
EAvaTransitionEditorMode FAvaTransitionTreeEditorDataCustomization::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849748)

<a id="sym-849755"></a>

## FAvaTransitionTreeEditorDataCustomization::GetDefaultCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/AvaTransitionTreeEditorDataCustomization.h, строка 28 · prototype

```
TSharedPtr<IDetailCustomization> FAvaTransitionTreeEditorDataCustomization::GetDefaultCustomization() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849749)

<a id="sym-849756"></a>

## SAvaTransitionTransitionType::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.cpp, строка 12 · function

```
void SAvaTransitionTransitionType::Construct(const FArguments & InArgs,const TSharedPtr<IPropertyHandleArray> & InTransitionsHandle)
```

AST · строки 12–47

```
14 Записывает в TransitionArrayHandle значение InTransitionsHandle
16 Вызывает UpdateTransition()
18 Объявляет — TSharedRef<SHorizontalBox> TransitionOptions = SNew(SHorizontalBox);
20 Объявляет — auto AddTransitionType = [&TransitionOptions, this](EStateTreeTransitionType InTransitionType, const FText& InLabel) { TransitionOptions->AddSlot() .Padding(1.f, 1.f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SAvaTransitionTransitionType::SetTransitionType, InTransitionType) .IsChecked(this, &SAvaTransitionTransitionType::GetTransitionCheckState, InTransitionType) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(InLabel) .Justification(ETextJustify::Center) ] ]; };
39 Вызывает AddTransitionType(EStateTreeTransitionType::None, LOCTEXT("TransitionTypeNone", "None"))
40 Вызывает AddTransitionType(EStateTreeTransitionType::NextSelectableState, LOCTEXT("TransitionTypeNextSelectableState", "Next"))
41 Вызывает AddTransitionType(EStateTreeTransitionType::Succeeded, LOCTEXT("TransitionTypeSucceeded", "Succeed"))
43 Операция — ChildSlot [ TransitionOptions ]
```

<a id="sym-849757"></a>

## SAvaTransitionTransitionType::Construct::__anond198f1c80102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.cpp, строка 21 · function

```
SAvaTransitionTransitionType::Construct::__anond198f1c80102(EStateTreeTransitionType InTransitionType, const FText& InLabel)
```

Лямбда AST · строки 21–37

```
20 Захват лямбды — [&TransitionOptions, this]
22 Операция — TransitionOptions->AddSlot() .Padding(1.f, 1.f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SAvaTransitionTransitionType::SetTransitionType, InTransitionType) .IsChecked(this, &SAvaTransitionTransitionType::GetTransitionCheckState, InTransitionType) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(InLabel) .Justification(ETextJustify::Center) ] ]
```

<a id="sym-849758"></a>

## SAvaTransitionTransitionType::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.cpp, строка 49 · function

```
void SAvaTransitionTransitionType::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 49–53

```
51 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
52 Вызывает UpdateTransition()
```

<a id="sym-849759"></a>

## SAvaTransitionTransitionType::UpdateTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.cpp, строка 55 · function

```
void SAvaTransitionTransitionType::UpdateTransition()
```

AST · строки 55–121

```
57 Вызывает TransitionType.Reset()
58 Вызывает TransitionHandle.Reset()
60 Если (!TransitionArrayHandle.IsValid())
62   Завершает вызов без значения
66 Объявляет — uint32 TransitionCount = 0;
67 Если (TransitionArrayHandle->GetNumElements(TransitionCount) != FPropertyAccess::Result::Success)
69   Завершает вызов без значения
73 Если (TransitionCount > 1)
75   Завершает вызов без значения
79 Если (TransitionCount == 0)
81   Записывает в TransitionType значение EStateTreeTransitionType::None
82   Завершает вызов без значения
85 Записывает в TransitionHandle значение TransitionArrayHandle->GetElement(0)
87 Объявляет — TArray<const void*> TransitionRawData;
88 Вызывает TransitionHandle->AccessRawData(TransitionRawData)
91 Если (TransitionRawData.IsEmpty())
93   Записывает в TransitionType значение EStateTreeTransitionType::None
94   Завершает вызов без значения
97 Перебор — for (const void* TransitionRaw : TransitionRawData)
99   Объявляет — const FStateTreeTransition* Transition = static_cast<const FStateTreeTransition*>(TransitionRaw);
100   Если (!Transition || Transition->bDelayTransition || !Transition->Conditions.IsEmpty() || Transition->Trigger != EStateTreeTransitionTrigger::OnStateCompleted || !Transition->bTransitionEnabled)
106     Переходит к следующей итерации — continue;
109   Если (!TransitionType.IsSet())
111     Записывает в TransitionType значение Transition->State.LinkType
115   Если (*TransitionType != Transition->State.LinkType)
117     Вызывает TransitionType.Reset()
118     Завершает вызов без значения
```

<a id="sym-849760"></a>

## SAvaTransitionTransitionType::GetTransitionCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.cpp, строка 123 · function

```
ECheckBoxState SAvaTransitionTransitionType::GetTransitionCheckState(EStateTreeTransitionType InTransitionType) const
```

AST · строки 123–128

```
125 Возвращает TransitionType.IsSet() && *TransitionType == InTransitionType ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-849761"></a>

## SAvaTransitionTransitionType::SetTransitionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.cpp, строка 130 · function

```
void SAvaTransitionTransitionType::SetTransitionType(ECheckBoxState InCheckState,EStateTreeTransitionType InTransitionType)
```

AST · строки 130–174

```
132 Если (InCheckState != ECheckBoxState::Checked)
134   Завершает вызов без значения
138 Если (InTransitionType == EStateTreeTransitionType::None)
140   Если (TransitionArrayHandle.IsValid())
142     Вызывает TransitionArrayHandle->EmptyArray()
143     Вызывает UpdateTransition()
145   Завершает вызов без значения
150 Если (!TransitionHandle.IsValid())
152   Если (TransitionArrayHandle.IsValid())
154     Вызывает TransitionArrayHandle->EmptyArray()
155     Вызывает TransitionArrayHandle->AddItem()
156     Вызывает UpdateTransition()
160   Если (!TransitionHandle.IsValid())
162     Завершает вызов без значения
166 Объявляет — FStateTreeTransition Transition(EStateTreeTransitionTrigger::OnStateCompleted, InTransitionType);
167 Записывает в Transition.ID значение FGuid::NewGuid()
169 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(TransitionHandle->GetProperty());
171 Объявляет — FString TextValue;
172 Вызывает StructProperty->Struct->ExportText(TextValue, &Transition, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
173 Вызывает ensure(TransitionHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-849762"></a>

## SAvaTransitionTransitionType::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.h, строка 16 · function

```
SAvaTransitionTransitionType::SLATE_BEGIN_ARGS(SAvaTransitionTransitionType)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-849763"></a>

## SAvaTransitionTransitionType::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.h, строка 17 · prototype

```
SAvaTransitionTransitionType::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-849764"></a>

## SAvaTransitionTransitionType::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.h, строка 23 · prototype

```
void SAvaTransitionTransitionType::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0850.md#sym-849758)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-849765"></a>

## SAvaTransitionTransitionType::UpdateTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.h, строка 27 · prototype

```
void SAvaTransitionTransitionType::UpdateTransition()
```

[Разбор связанной реализации](symbols-0850.md#sym-849759)

<a id="sym-849766"></a>

## SAvaTransitionTransitionType::GetTransitionCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.h, строка 29 · prototype

```
ECheckBoxState SAvaTransitionTransitionType::GetTransitionCheckState(EStateTreeTransitionType InTransitionType) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849760)

<a id="sym-849767"></a>

## SAvaTransitionTransitionType::SetTransitionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Customizations/Widgets/SAvaTransitionTransitionType.h, строка 31 · prototype

```
void SAvaTransitionTransitionType::SetTransitionType(ECheckBoxState InCheckState,EStateTreeTransitionType InTransitionType)
```

[Разбор связанной реализации](symbols-0850.md#sym-849761)

<a id="sym-849768"></a>

## FAvaTransitionDebugger::FAvaTransitionDebugger

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 19 · function

```
FAvaTransitionDebugger::FAvaTransitionDebugger()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-849769"></a>

## FAvaTransitionDebugger::~FAvaTransitionDebugger

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 23 · function

```
FAvaTransitionDebugger::~FAvaTransitionDebugger()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Stop()
```

<a id="sym-849770"></a>

## FAvaTransitionDebugger::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 28 · function

```
void FAvaTransitionDebugger::Initialize(const TSharedRef<FAvaTransitionEditorViewModel> & InEditorViewModel)
```

Выполняет присваивание EditorViewModelWeak из InEditorViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в EditorViewModelWeak значение InEditorViewModel
```

<a id="sym-849771"></a>

## FAvaTransitionDebugger::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 33 · function

```
void FAvaTransitionDebugger::Start()
```

AST · строки 33–42

```
35 Если (IsActive())
37   Завершает вызов без значения
40 Записывает в bActive значение true
41 Вызывает RegisterDelegates()
```

<a id="sym-849772"></a>

## FAvaTransitionDebugger::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 44 · function

```
void FAvaTransitionDebugger::Stop()
```

AST · строки 44–49

```
46 Вызывает UnregisterDelegates()
47 Вызывает TreeDebugInstances.Reset()
48 Записывает в bActive значение false
```

<a id="sym-849773"></a>

## FAvaTransitionDebugger::IsActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 51 · function

```
bool FAvaTransitionDebugger::IsActive() const
```

AST · строки 51–54

```
53 Возвращает bActive
```

<a id="sym-849774"></a>

## FAvaTransitionDebugger::OnTreeInstanceStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 56 · function

```
void FAvaTransitionDebugger::OnTreeInstanceStarted(const FStateTreeInstanceDebugId & InInstanceDebugId,const FString & InInstanceName)
```

AST · строки 56–64

```
59 Объявляет — const int32 Index = TreeDebugInstances.IndexOfByKey(InInstanceDebugId);
60 Если (Index == INDEX_NONE)
62   Вызывает TreeDebugInstances.Emplace(InInstanceDebugId, InInstanceName)
```

<a id="sym-849775"></a>

## FAvaTransitionDebugger::OnTreeInstanceStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 66 · function

```
void FAvaTransitionDebugger::OnTreeInstanceStopped(const FStateTreeInstanceDebugId & InInstanceDebugId)
```

AST · строки 66–73

```
68 Объявляет — const int32 Index = TreeDebugInstances.IndexOfByKey(InInstanceDebugId);
69 Если (Index != INDEX_NONE)
71   Вызывает TreeDebugInstances.RemoveAt(Index)
```

<a id="sym-849776"></a>

## FAvaTransitionDebugger::OnNodeEntered

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 75 · function

```
void FAvaTransitionDebugger::OnNodeEntered(const FGuid & InNodeId,const FStateTreeInstanceDebugId & InInstanceDebugId)
```

AST · строки 75–82

```
77 Если (FAvaTransitionTreeDebugInstance* TreeDebugInstance = TreeDebugInstances.FindByKey(InInstanceDebugId))
79   Объявляет — TSharedPtr<IAvaTransitionDebuggableExtension> Debuggable = FindDebuggable(InNodeId);
80   Вызывает TreeDebugInstance->EnterDebuggable(Debuggable)
```

<a id="sym-849777"></a>

## FAvaTransitionDebugger::OnNodeExited

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 84 · function

```
void FAvaTransitionDebugger::OnNodeExited(const FGuid & InNodeId,const FStateTreeInstanceDebugId & InInstanceDebugId)
```

AST · строки 84–91

```
86 Если (FAvaTransitionTreeDebugInstance* TreeDebugInstance = TreeDebugInstances.FindByKey(InInstanceDebugId))
88   Объявляет — TSharedPtr<IAvaTransitionDebuggableExtension> Debuggable = FindDebuggable(InNodeId);
89   Вызывает TreeDebugInstance->ExitDebuggable(Debuggable)
```

<a id="sym-849778"></a>

## FAvaTransitionDebugger::RegisterDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 93 · function

```
void FAvaTransitionDebugger::RegisterDelegates()
```

AST · строки 93–98

```
95 Вызывает UnregisterDelegates()
96 Записывает в OnBeginUpdatePhaseHandle значение UE::StateTree::Debug::OnBeginUpdatePhase_AnyThread.AddSP(this, &FAvaTransitionDebugger::OnBeginUpdatePhase)
97 Записывает в OnStateEventHandle значение UE::StateTree::Debug::OnStateEvent_AnyThread.AddSP(this, &FAvaTransitionDebugger::OnStateEvent)
```

<a id="sym-849779"></a>

## FAvaTransitionDebugger::UnregisterDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 100 · function

```
void FAvaTransitionDebugger::UnregisterDelegates()
```

AST · строки 100–107

```
102 Вызывает UE::StateTree::Debug::OnBeginUpdatePhase_AnyThread.Remove(OnBeginUpdatePhaseHandle)
103 Вызывает OnBeginUpdatePhaseHandle.Reset()
105 Вызывает UE::StateTree::Debug::OnStateEvent_AnyThread.Remove(OnStateEventHandle)
106 Вызывает OnStateEventHandle.Reset()
```

<a id="sym-849780"></a>

## FAvaTransitionDebugger::OnBeginUpdatePhase

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 109 · function

```
void FAvaTransitionDebugger::OnBeginUpdatePhase(const FStateTreeExecutionContext & InExecutionContext,EStateTreeUpdatePhase InPhase,FStateTreeStateHandle InStateHandle)
```

AST · строки 109–143

```
111 Объявляет — constexpr EStateTreeUpdatePhase StartTreePhase = EStateTreeUpdatePhase::StartTree;
112 Объявляет — constexpr EStateTreeUpdatePhase StopTreePhase = EStateTreeUpdatePhase::StopTree;
115 Если (InPhase != StartTreePhase && InPhase != StopTreePhase)
117   Завершает вызов без значения
120 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = EditorViewModelWeak.Pin();
121 Если (!EditorViewModel.IsValid())
123   Завершает вызов без значения
127 Объявляет — const UAvaTransitionTreeEditorData* const EditorData = EditorViewModel->GetEditorData();
128 Если (!EditorData || !EditorData->Compare(Cast<UAvaTransitionTreeEditorData>(InExecutionContext.GetStateTree()->EditorData)))
130   Завершает вызов без значения
133 Выбор ветви — switch (InPhase)
135   Ветка StartTreePhase
136     Вызывает OnTreeInstanceStarted(InExecutionContext.GetInstanceDebugId(), InExecutionContext.GetInstanceDebugDescription())
137     Выходит из ближайшего цикла или switch — break;
139   Ветка StopTreePhase
140     Вызывает OnTreeInstanceStopped(InExecutionContext.GetInstanceDebugId())
141     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-849781"></a>

## FAvaTransitionDebugger::OnStateEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 145 · function

```
void FAvaTransitionDebugger::OnStateEvent(const FStateTreeExecutionContext & InExecutionContext,FStateTreeStateHandle InStateHandle,EStateTreeTraceEventType InEventType)
```

AST · строки 145–185

```
147 Объявляет — constexpr EStateTreeTraceEventType EnterEvent = EStateTreeTraceEventType::OnEntering;
148 Объявляет — constexpr EStateTreeTraceEventType ExitEvent = EStateTreeTraceEventType::OnExited;
151 Если (InEventType != EnterEvent && InEventType != ExitEvent)
153   Завершает вызов без значения
156 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = EditorViewModelWeak.Pin();
157 Если (!EditorViewModel.IsValid())
159   Завершает вызов без значения
162 Объявляет — const UAvaTransitionTree* const TransitionTree = EditorViewModel->GetTransitionTree();
163 Если (!TransitionTree)
165   Завершает вызов без значения
169 Объявляет — const UAvaTransitionTreeEditorData* const EditorData = EditorViewModel->GetEditorData();
170 Если (!EditorData || !EditorData->Compare(Cast<UAvaTransitionTreeEditorData>(InExecutionContext.GetStateTree()->EditorData)))
172   Завершает вызов без значения
175 Выбор ветви — switch (InEventType)
177   Ветка EnterEvent
178     Вызывает OnNodeEntered(TransitionTree->GetStateIdFromHandle(InStateHandle), InExecutionContext.GetInstanceDebugId())
179     Выходит из ближайшего цикла или switch — break;
181   Ветка ExitEvent
182     Вызывает OnNodeExited(TransitionTree->GetStateIdFromHandle(InStateHandle), InExecutionContext.GetInstanceDebugId())
183     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-849782"></a>

## FAvaTransitionDebugger::FindDebuggable

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.cpp, строка 187 · function

```
TSharedPtr<IAvaTransitionDebuggableExtension> FAvaTransitionDebugger::FindDebuggable(const FGuid & InNodeId) const
```

AST · строки 187–195

```
189 Если (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = EditorViewModelWeak.Pin())
191   Объявляет — TSharedRef<FAvaTransitionViewModelRegistryCollection> RegistryCollection = EditorViewModel->GetSharedData()->GetRegistryCollection();
192   Возвращает UE::AvaCore::CastSharedPtr<IAvaTransitionDebuggableExtension>(RegistryCollection->FindViewModel(InNodeId))
194 Возвращает nullptr
```

<a id="sym-849783"></a>

## FAvaTransitionDebugger::FAvaTransitionDebugger

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 24 · prototype

```
FAvaTransitionDebugger::FAvaTransitionDebugger()
```

[Разбор связанной реализации](symbols-0850.md#sym-849768)

<a id="sym-849784"></a>

## FAvaTransitionDebugger::~FAvaTransitionDebugger

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 26 · prototype

```
FAvaTransitionDebugger::~FAvaTransitionDebugger()
```

[Разбор связанной реализации](symbols-0850.md#sym-849769)

<a id="sym-849785"></a>

## FAvaTransitionDebugger::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 29 · prototype

```
void FAvaTransitionDebugger::Initialize(const TSharedRef<FAvaTransitionEditorViewModel> & InEditorViewModel)
```

[Разбор связанной реализации](symbols-0850.md#sym-849770)

Комментарий исходника

```
Called once to set the editor view model
```

<a id="sym-849786"></a>

## FAvaTransitionDebugger::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 32 · prototype

```
void FAvaTransitionDebugger::Start()
```

[Разбор связанной реализации](symbols-0850.md#sym-849771)

Комментарий исходника

```
Starts the debugger
```

<a id="sym-849787"></a>

## FAvaTransitionDebugger::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 35 · prototype

```
void FAvaTransitionDebugger::Stop()
```

[Разбор связанной реализации](symbols-0850.md#sym-849772)

Комментарий исходника

```
Stops the debugger
```

<a id="sym-849788"></a>

## FAvaTransitionDebugger::IsActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 38 · prototype

```
bool FAvaTransitionDebugger::IsActive() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849773)

Комментарий исходника

```
Returns whether the debugger is currently active
```

<a id="sym-849789"></a>

## FAvaTransitionDebugger::OnTreeInstanceStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 41 · prototype

```
void FAvaTransitionDebugger::OnTreeInstanceStarted(const FStateTreeInstanceDebugId & InInstanceDebugId,const FString & InInstanceName)
```

[Разбор связанной реализации](symbols-0850.md#sym-849774)

Комментарий исходника

```
Called when an instance of the transition tree has started
```

<a id="sym-849790"></a>

## FAvaTransitionDebugger::OnTreeInstanceStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 44 · prototype

```
void FAvaTransitionDebugger::OnTreeInstanceStopped(const FStateTreeInstanceDebugId & InInstanceDebugId)
```

[Разбор связанной реализации](symbols-0850.md#sym-849775)

Комментарий исходника

```
Called when an instance of the transition tree has stopped
```

<a id="sym-849791"></a>

## FAvaTransitionDebugger::OnNodeEntered

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 47 · prototype

```
void FAvaTransitionDebugger::OnNodeEntered(const FGuid & InNodeId,const FStateTreeInstanceDebugId & InInstanceDebugId)
```

[Разбор связанной реализации](symbols-0850.md#sym-849776)

Комментарий исходника

```
Called when a node with the given id was started / entered
```

<a id="sym-849792"></a>

## FAvaTransitionDebugger::OnNodeExited

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 50 · prototype

```
void FAvaTransitionDebugger::OnNodeExited(const FGuid & InNodeId,const FStateTreeInstanceDebugId & InInstanceDebugId)
```

[Разбор связанной реализации](symbols-0850.md#sym-849777)

Комментарий исходника

```
Called when a node with the given id was stopped / exited
```

<a id="sym-849793"></a>

## FAvaTransitionDebugger::RegisterDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 53 · prototype

```
void FAvaTransitionDebugger::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0850.md#sym-849778)

<a id="sym-849794"></a>

## FAvaTransitionDebugger::UnregisterDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 54 · prototype

```
void FAvaTransitionDebugger::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-0850.md#sym-849779)

<a id="sym-849795"></a>

## FAvaTransitionDebugger::OnBeginUpdatePhase

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 57 · prototype

```
void FAvaTransitionDebugger::OnBeginUpdatePhase(const FStateTreeExecutionContext & InExecutionContext,EStateTreeUpdatePhase InPhase,FStateTreeStateHandle InStateHandle)
```

[Разбор связанной реализации](symbols-0850.md#sym-849780)

Комментарий исходника

```
Called when an update phase has started
```

<a id="sym-849796"></a>

## FAvaTransitionDebugger::OnStateEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 60 · prototype

```
void FAvaTransitionDebugger::OnStateEvent(const FStateTreeExecutionContext & InExecutionContext,FStateTreeStateHandle InStateHandle,EStateTreeTraceEventType InEventType)
```

[Разбор связанной реализации](symbols-0850.md#sym-849781)

Комментарий исходника

```
Called when a state event has triggered
```

<a id="sym-849797"></a>

## FAvaTransitionDebugger::FindDebuggable

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionDebugger.h, строка 63 · prototype

```
TSharedPtr<IAvaTransitionDebuggableExtension> FAvaTransitionDebugger::FindDebuggable(const FGuid & InNodeId) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849782)

Комментарий исходника

```
Finds the view model with the matching id and returns it as debuggable extension, or null if the view model doesn't exist or doesn't have a debuggable extension
```

<a id="sym-849798"></a>

## FAvaTransitionStateDebugInstance::FAvaTransitionStateDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.cpp, строка 14 · function

```
FAvaTransitionStateDebugInstance::FAvaTransitionStateDebugInstance(const FAvaTransitionDebugInfo & InDebugInfo)
```

AST · строки 14–17

```
15 Инициализирует — : DebugInfo(InDebugInfo)
16 Пустое тело функции.
```

<a id="sym-849799"></a>

## FAvaTransitionStateDebugInstance::~FAvaTransitionStateDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.cpp, строка 19 · function

```
FAvaTransitionStateDebugInstance::~FAvaTransitionStateDebugInstance()
```

Передаёт управление SetDebugState с аргументами EAvaTransitionStateDebugStatus::Exited. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает SetDebugState(EAvaTransitionStateDebugStatus::Exited)
```

<a id="sym-849800"></a>

## FAvaTransitionStateDebugInstance::Enter

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.cpp, строка 24 · function

```
void FAvaTransitionStateDebugInstance::Enter()
```

AST · строки 24–28

```
26 Вызывает SetDebugState(EAvaTransitionStateDebugStatus::Entering)
27 Вызывает UpdateActivationState()
```

<a id="sym-849801"></a>

## FAvaTransitionStateDebugInstance::Exit

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.cpp, строка 30 · function

```
void FAvaTransitionStateDebugInstance::Exit()
```

AST · строки 30–34

```
32 Вызывает SetDebugState(EAvaTransitionStateDebugStatus::ExitingGrace)
33 Вызывает UpdateActivationState()
```

<a id="sym-849802"></a>

## FAvaTransitionStateDebugInstance::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.cpp, строка 36 · function

```
void FAvaTransitionStateDebugInstance::Tick(float InDeltaTime)
```

AST · строки 36–40

```
38 Обновляет StatusElapsedTime операцией += с InDeltaTime
39 Вызывает UpdateActivationState()
```

<a id="sym-849803"></a>

## FAvaTransitionStateDebugInstance::GetStatusProgress

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.cpp, строка 42 · function

```
float FAvaTransitionStateDebugInstance::GetStatusProgress() const
```

AST · строки 42–64

```
44 Объявляет — using namespace UE::AvaTransitionEditor;
46 Выбор ветви — switch (DebugStatus)
48   Ветка EAvaTransitionStateDebugStatus::Entering
49     Возвращает FMath::Clamp(FMath::GetRangePct(0.f, Private::DebugEnteringTime, StatusElapsedTime), 0.f, 1.f)
51   Ветка EAvaTransitionStateDebugStatus::Entered
52   Ветка EAvaTransitionStateDebugStatus::ExitingGrace
53     Возвращает 1.f
55   Ветка EAvaTransitionStateDebugStatus::Exiting
56     Возвращает FMath::Clamp(FMath::GetRangePct(0.f, Private::DebugExitingTime, Private::DebugExitingTime - StatusElapsedTime), 0.f, 1.f)
58   Ветка EAvaTransitionStateDebugStatus::Exited
59     Возвращает 0.f
62 Вызывает checkNoEntry()
63 Возвращает 0.f
```

<a id="sym-849804"></a>

## FAvaTransitionStateDebugInstance::UpdateActivationState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.cpp, строка 66 · function

```
void FAvaTransitionStateDebugInstance::UpdateActivationState()
```

AST · строки 66–93

```
68 Объявляет — using namespace UE::AvaTransitionEditor;
70 Выбор ветви — switch (DebugStatus)
72   Ветка EAvaTransitionStateDebugStatus::Entering
73     Если (StatusElapsedTime >= Private::DebugEnteringTime)
75       Вызывает SetDebugState(EAvaTransitionStateDebugStatus::Entered)
77     Выходит из ближайшего цикла или switch — break;
79   Ветка EAvaTransitionStateDebugStatus::ExitingGrace
80     Если (StatusElapsedTime >= Private::DebugGracePeriod)
82       Вызывает SetDebugState(EAvaTransitionStateDebugStatus::Exiting)
84     Выходит из ближайшего цикла или switch — break;
86   Ветка EAvaTransitionStateDebugStatus::Exiting
87     Если (StatusElapsedTime >= Private::DebugExitingTime)
89       Вызывает SetDebugState(EAvaTransitionStateDebugStatus::Exited)
91     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-849805"></a>

## FAvaTransitionStateDebugInstance::SetDebugState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.cpp, строка 95 · function

```
void FAvaTransitionStateDebugInstance::SetDebugState(EAvaTransitionStateDebugStatus InDebugState)
```

AST · строки 95–102

```
97 Если (DebugStatus != InDebugState)
99   Записывает в DebugStatus значение InDebugState
100   Записывает в StatusElapsedTime значение 0.f
```

<a id="sym-849806"></a>

## FAvaTransitionStateDebugInstance::FAvaTransitionStateDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 34 · prototype

```
FAvaTransitionStateDebugInstance::FAvaTransitionStateDebugInstance(const FAvaTransitionDebugInfo & InDebugInfo)
```

[Разбор связанной реализации](symbols-0850.md#sym-849798)

<a id="sym-849807"></a>

## FAvaTransitionStateDebugInstance::~FAvaTransitionStateDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 36 · prototype

```
FAvaTransitionStateDebugInstance::~FAvaTransitionStateDebugInstance()
```

[Разбор связанной реализации](symbols-0850.md#sym-849799)

<a id="sym-849808"></a>

## FAvaTransitionStateDebugInstance::Enter

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 38 · prototype

```
void FAvaTransitionStateDebugInstance::Enter()
```

[Разбор связанной реализации](symbols-0850.md#sym-849800)

<a id="sym-849809"></a>

## FAvaTransitionStateDebugInstance::Exit

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 40 · prototype

```
void FAvaTransitionStateDebugInstance::Exit()
```

[Разбор связанной реализации](symbols-0850.md#sym-849801)

<a id="sym-849810"></a>

## FAvaTransitionStateDebugInstance::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 42 · prototype

```
void FAvaTransitionStateDebugInstance::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0850.md#sym-849802)

<a id="sym-849811"></a>

## FAvaTransitionStateDebugInstance::GetStatusProgress

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 45 · prototype

```
float FAvaTransitionStateDebugInstance::GetStatusProgress() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849803)

Комментарий исходника

```
Returns 0 if Exited, 1 if Entered, or anything in between if switching status
```

<a id="sym-849812"></a>

## FAvaTransitionStateDebugInstance::GetDebugStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 47 · function

```
EAvaTransitionStateDebugStatus FAvaTransitionStateDebugInstance::GetDebugStatus() const
```

AST · строки 47–50

```
49 Возвращает DebugStatus
```

<a id="sym-849813"></a>

## FAvaTransitionStateDebugInstance::GetDebugInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 52 · function

```
const FAvaTransitionDebugInfo & FAvaTransitionStateDebugInstance::GetDebugInfo() const
```

Границы Ctags · строки 52–55

```
54 Возвращает DebugInfo
```

<a id="sym-849814"></a>

## FAvaTransitionStateDebugInstance::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 57 · function

```
bool FAvaTransitionStateDebugInstance::operator ==(const FStateTreeInstanceDebugId & InDebugInstanceId) const
```

Результат определяет оператор == для левого операнда DebugInfo.Id и правого операнда InDebugInstanceId.

AST · строки 57–60

```
59 Возвращает DebugInfo.Id == InDebugInstanceId
```

<a id="sym-849815"></a>

## FAvaTransitionStateDebugInstance::UpdateActivationState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 63 · prototype

```
void FAvaTransitionStateDebugInstance::UpdateActivationState()
```

[Разбор связанной реализации](symbols-0850.md#sym-849804)

<a id="sym-849816"></a>

## FAvaTransitionStateDebugInstance::SetDebugState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionStateDebugInstance.h, строка 65 · prototype

```
void FAvaTransitionStateDebugInstance::SetDebugState(EAvaTransitionStateDebugStatus InDebugState)
```

[Разбор связанной реализации](symbols-0850.md#sym-849805)

<a id="sym-849817"></a>

## UE::AvaTransitionEditor::Private::GenerateDebugColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.cpp, строка 12 · function

```
FLinearColor UE::AvaTransitionEditor::Private::GenerateDebugColor()
```

AST · строки 12–26

```
14 Объявляет — constexpr float DeltaHue = 100.f;
16 Объявляет — static float Hue = -DeltaHue;
17 Обновляет Hue операцией += с DeltaHue
20 Если (Hue >= 360.f)
22   Обновляет Hue операцией -= с 360.f
25 Возвращает FLinearColor(Hue, /*Saturation*/0.7f, /*Value*/0.2f).HSVToLinearRGB()
```

<a id="sym-849818"></a>

## FAvaTransitionTreeDebugInstance::FAvaTransitionTreeDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.cpp, строка 29 · function

```
FAvaTransitionTreeDebugInstance::FAvaTransitionTreeDebugInstance(const FStateTreeInstanceDebugId & InId,const FString & InName)
```

AST · строки 29–34

```
31 Записывает в DebugInfo.Id значение InId
32 Записывает в DebugInfo.Name значение InName
33 Записывает в DebugInfo.Color значение UE::AvaTransitionEditor::Private::GenerateDebugColor()
```

<a id="sym-849819"></a>

## FAvaTransitionTreeDebugInstance::~FAvaTransitionTreeDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.cpp, строка 36 · function

```
FAvaTransitionTreeDebugInstance::~FAvaTransitionTreeDebugInstance()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Reset()
```

<a id="sym-849820"></a>

## FAvaTransitionTreeDebugInstance::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.cpp, строка 41 · function

```
bool FAvaTransitionTreeDebugInstance::operator ==(const FStateTreeInstanceDebugId & InId) const
```

Результат определяет оператор == для левого операнда DebugInfo.Id и правого операнда InId.

AST · строки 41–44

```
43 Возвращает DebugInfo.Id == InId
```

<a id="sym-849821"></a>

## FAvaTransitionTreeDebugInstance::EnterDebuggable

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.cpp, строка 46 · function

```
void FAvaTransitionTreeDebugInstance::EnterDebuggable(const TSharedPtr<IAvaTransitionDebuggableExtension> & InDebuggable)
```

AST · строки 46–53

```
48 Если (InDebuggable.IsValid() && !Debuggables.Contains(InDebuggable))
50   Вызывает Debuggables.Add(InDebuggable)
51   Вызывает InDebuggable->DebugEnter(DebugInfo)
```

<a id="sym-849822"></a>

## FAvaTransitionTreeDebugInstance::ExitDebuggable

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.cpp, строка 55 · function

```
void FAvaTransitionTreeDebugInstance::ExitDebuggable(const TSharedPtr<IAvaTransitionDebuggableExtension> & InDebuggable)
```

AST · строки 55–61

```
57 Если (InDebuggable.IsValid() && Debuggables.Remove(InDebuggable) > 0)
59   Вызывает InDebuggable->DebugExit(DebugInfo)
```

<a id="sym-849823"></a>

## FAvaTransitionTreeDebugInstance::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.cpp, строка 63 · function

```
void FAvaTransitionTreeDebugInstance::Reset()
```

AST · строки 63–74

```
66 Перебор — for (const TWeakPtr<IAvaTransitionDebuggableExtension>& DebuggableWeak : Debuggables)
68   Если (TSharedPtr<IAvaTransitionDebuggableExtension> Debuggable = DebuggableWeak.Pin())
70     Вызывает Debuggable->DebugExit(DebugInfo)
73 Вызывает Debuggables.Reset()
```

<a id="sym-849824"></a>

## FAvaTransitionTreeDebugInstance::FAvaTransitionTreeDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.h, строка 20 · prototype

```
FAvaTransitionTreeDebugInstance::FAvaTransitionTreeDebugInstance(const FStateTreeInstanceDebugId & InId,const FString & InName)
```

[Разбор связанной реализации](symbols-0850.md#sym-849818)

<a id="sym-849825"></a>

## FAvaTransitionTreeDebugInstance::~FAvaTransitionTreeDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.h, строка 22 · prototype

```
FAvaTransitionTreeDebugInstance::~FAvaTransitionTreeDebugInstance()
```

[Разбор связанной реализации](symbols-0850.md#sym-849819)

<a id="sym-849826"></a>

## FAvaTransitionTreeDebugInstance::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.h, строка 24 · prototype

```
bool FAvaTransitionTreeDebugInstance::operator ==(const FStateTreeInstanceDebugId & InId) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849820)

<a id="sym-849827"></a>

## FAvaTransitionTreeDebugInstance::EnterDebuggable

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.h, строка 26 · prototype

```
void FAvaTransitionTreeDebugInstance::EnterDebuggable(const TSharedPtr<IAvaTransitionDebuggableExtension> & InDebuggable)
```

[Разбор связанной реализации](symbols-0850.md#sym-849821)

<a id="sym-849828"></a>

## FAvaTransitionTreeDebugInstance::ExitDebuggable

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.h, строка 28 · prototype

```
void FAvaTransitionTreeDebugInstance::ExitDebuggable(const TSharedPtr<IAvaTransitionDebuggableExtension> & InDebuggable)
```

[Разбор связанной реализации](symbols-0850.md#sym-849822)

<a id="sym-849829"></a>

## FAvaTransitionTreeDebugInstance::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Debugger/AvaTransitionTreeDebugInstance.h, строка 31 · prototype

```
void FAvaTransitionTreeDebugInstance::Reset()
```

[Разбор связанной реализации](symbols-0850.md#sym-849823)

<a id="sym-849830"></a>

## FAvaTransitionStateDragDropOp::New

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/DragDrop/AvaTransitionStateDragDropOp.cpp, строка 15 · function

```
TSharedRef<FAvaTransitionStateDragDropOp> FAvaTransitionStateDragDropOp::New(const TSharedRef<FAvaTransitionStateViewModel> & InStateViewModel,bool bInDuplicateStates)
```

AST · строки 15–20

```
17 Объявляет — TSharedRef<FAvaTransitionStateDragDropOp> DragDropOp = MakeShared<FAvaTransitionStateDragDropOp>();
18 Вызывает DragDropOp->Init(InStateViewModel, bInDuplicateStates)
19 Возвращает DragDropOp
```

<a id="sym-849831"></a>

## FAvaTransitionStateDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/DragDrop/AvaTransitionStateDragDropOp.cpp, строка 22 · function

```
void FAvaTransitionStateDragDropOp::Init(const TSharedRef<FAvaTransitionStateViewModel> & InStateViewModel,bool bInDuplicateStates)
```

AST · строки 22–39

```
24 Объявляет — TConstArrayView<TSharedRef<FAvaTransitionViewModel>> SelectedViewModels = InStateViewModel->GetSharedData()->GetSelection()->GetSelectedItems();
26 Вызывает StateViewModels.Reset(SelectedViewModels.Num() + 1)
27 Вызывает StateViewModels.Append(UE::AvaTransitionEditor::GetViewModelsOfType<FAvaTransitionStateViewModel>(SelectedViewModels))
28 Вызывает StateViewModels.AddUnique(InStateViewModel)
30 Записывает в bDuplicateStates значение bInDuplicateStates
31 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
32 Записывает в CurrentIconBrush значение nullptr
33 Записывает в CurrentHoverText значение FText::Format(LOCTEXT("HoverText", "Dragging {0} states"), StateViewModels.Num())
35 Записывает в CurrentIconColorAndOpacity значение FSlateColor::UseForeground()
37 Вызывает SetupDefaults()
38 Вызывает Construct()
```

<a id="sym-849832"></a>

## FAvaTransitionStateDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/DragDrop/AvaTransitionStateDragDropOp.h, строка 16 · prototype

```
FAvaTransitionStateDragDropOp::DRAG_DROP_OPERATOR_TYPE(FAvaTransitionStateDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-849833"></a>

## FAvaTransitionStateDragDropOp::GetStateViewModels

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/DragDrop/AvaTransitionStateDragDropOp.h, строка 20 · function

```
TConstArrayView<TSharedRef<FAvaTransitionStateViewModel>> FAvaTransitionStateDragDropOp::GetStateViewModels() const
```

AST · строки 20–23

```
22 Возвращает StateViewModels
```

<a id="sym-849834"></a>

## FAvaTransitionStateDragDropOp::ShouldDuplicateStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/DragDrop/AvaTransitionStateDragDropOp.h, строка 25 · function

```
bool FAvaTransitionStateDragDropOp::ShouldDuplicateStates() const
```

AST · строки 25–28

```
27 Возвращает bDuplicateStates
```

<a id="sym-849835"></a>

## FAvaTransitionStateDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/DragDrop/AvaTransitionStateDragDropOp.h, строка 31 · prototype

```
void FAvaTransitionStateDragDropOp::Init(const TSharedRef<FAvaTransitionStateViewModel> & InStateViewModel,bool bInDuplicateStates)
```

[Разбор связанной реализации](symbols-0850.md#sym-849831)

<a id="sym-849836"></a>

## IAvaTransitionDebuggableExtension::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionDebuggableExtension.h, строка 16 · prototype

```
IAvaTransitionDebuggableExtension::UE_AVA_TYPE(IAvaTransitionDebuggableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-849837"></a>

## IAvaTransitionDebuggableExtension::DebugExit

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionDebuggableExtension.h, строка 21 · prototype

```
void IAvaTransitionDebuggableExtension::DebugExit(const FAvaTransitionDebugInfo & InDebugInfo)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849838"></a>

## IAvaTransitionDragDropExtension::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionDragDropExtension.h, строка 18 · prototype

```
IAvaTransitionDragDropExtension::UE_AVA_TYPE(IAvaTransitionDragDropExtension)
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-849839"></a>

## IAvaTransitionDragDropExtension::OnAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionDragDropExtension.h, строка 22 · prototype

```
FReply IAvaTransitionDragDropExtension::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849840"></a>

## IAvaTransitionDragDropExtension::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionDragDropExtension.h, строка 24 · prototype

```
FReply IAvaTransitionDragDropExtension::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849841"></a>

## IAvaTransitionGuidExtension::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionGuidExtension.h, строка 13 · prototype

```
IAvaTransitionGuidExtension::UE_AVA_TYPE(IAvaTransitionGuidExtension) const
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-849842"></a>

## IAvaTransitionObjectExtension::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionObjectExtension.h, строка 14 · prototype

```
IAvaTransitionObjectExtension::UE_AVA_TYPE(IAvaTransitionObjectExtension)
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-849843"></a>

## IAvaTransitionObjectExtension::OnPropertiesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionObjectExtension.h, строка 18 · prototype

```
void IAvaTransitionObjectExtension::OnPropertiesChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849844"></a>

## IAvaTransitionSelectableExtension::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionSelectableExtension.h, строка 11 · prototype

```
IAvaTransitionSelectableExtension::UE_AVA_TYPE(IAvaTransitionSelectableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-849845"></a>

## IAvaTransitionSelectableExtension::IsSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionSelectableExtension.h, строка 15 · prototype

```
bool IAvaTransitionSelectableExtension::IsSelected() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849846"></a>

## IAvaTransitionTickableExtension::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionTickableExtension.h, строка 11 · prototype

```
IAvaTransitionTickableExtension::UE_AVA_TYPE(IAvaTransitionTickableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-849847"></a>

## IAvaTransitionTreeRowExtension::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionTreeRowExtension.h, строка 16 · function

```
IAvaTransitionTreeRowExtension::UE_AVA_TYPE(IAvaTransitionTreeRowExtension)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 16–21

```
20 Возвращает true
```

<a id="sym-849848"></a>

## IAvaTransitionTreeRowExtension::GenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionTreeRowExtension.h, строка 23 · prototype

```
TSharedRef<ITableRow> IAvaTransitionTreeRowExtension::GenerateRow(const TSharedRef<STableViewBase> & InOwningTableView)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849849"></a>

## IAvaTransitionTreeRowExtension::IsExpanded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionTreeRowExtension.h, строка 26 · prototype

```
bool IAvaTransitionTreeRowExtension::IsExpanded() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849850"></a>

## IAvaTransitionTreeRowExtension::SetExpanded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionTreeRowExtension.h, строка 29 · prototype

```
void IAvaTransitionTreeRowExtension::SetExpanded(bool bInIsExpanded)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-849851"></a>

## IAvaTransitionWidgetExtension::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Extensions/IAvaTransitionWidgetExtension.h, строка 14 · prototype

```
IAvaTransitionWidgetExtension::UE_AVA_TYPE(IAvaTransitionWidgetExtension)
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-849852"></a>

## UAvaTransitionMenuContext::UAvaTransitionMenuContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionMenuContext.h, строка 17 · prototype

```
UAvaTransitionMenuContext::UAvaTransitionMenuContext()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-849853"></a>

## UAvaTransitionMenuContext::GetEditorViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionMenuContext.h, строка 19 · function

```
TSharedPtr<FAvaTransitionEditorViewModel> UAvaTransitionMenuContext::GetEditorViewModel() const
```

Возвращает результат EditorViewModelWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает EditorViewModelWeak.Pin()
```

<a id="sym-849854"></a>

## UAvaTransitionMenuContext::SetEditorViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionMenuContext.h, строка 24 · function

```
void UAvaTransitionMenuContext::SetEditorViewModel(const TSharedRef<FAvaTransitionEditorViewModel> & InEditorViewModel)
```

Выполняет присваивание EditorViewModelWeak из InEditorViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в EditorViewModelWeak значение InEditorViewModel
```

<a id="sym-849855"></a>

## UE::AvaTransitionEditor::Private::AddLabelEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 23 · function

```
FToolMenuEntry & UE::AvaTransitionEditor::Private::AddLabelEntry(FToolMenuSection & InSection,FName InEntryName,const FText & InLabel)
```

Границы Ctags · строки 23–34

```
25 Объявляет — TSharedRef<SWidget> LabelWidget = SNew(SBox) .Padding(8.f, 0.f, 2.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InLabel) .Justification(ETextJustify::Right) ];
33 Возвращает InSection.AddEntry(FToolMenuEntry::InitWidget(InEntryName, LabelWidget, FText::GetEmpty()))
```

<a id="sym-849856"></a>

## FAvaTransitionToolbar::FAvaTransitionToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 37 · function

```
FAvaTransitionToolbar::FAvaTransitionToolbar(FAvaTransitionEditorViewModel & InOwner)
```

AST · строки 37–40

```
38 Инициализирует — : Owner(InOwner)
39 Пустое тело функции.
```

<a id="sym-849857"></a>

## FAvaTransitionToolbar::SetReadOnlyProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 42 · function

```
void FAvaTransitionToolbar::SetReadOnlyProfileName(FName InToolMenuToolbarName,FName InReadOnlyProfileName)
```

AST · строки 42–46

```
44 Записывает в ToolMenuToolbarName значение InToolMenuToolbarName
45 Записывает в ReadOnlyProfileName значение InReadOnlyProfileName
```

<a id="sym-849858"></a>

## FAvaTransitionToolbar::ExtendEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 48 · function

```
void FAvaTransitionToolbar::ExtendEditorToolbar(UToolMenu * InToolbarMenu)
```

AST · строки 48–132

```
50 Объявляет — using namespace UE::AvaTransitionEditor;
52 Если (!InToolbarMenu)
54   Завершает вызов без значения
57 Объявляет — const bool bReadOnly = Owner.GetSharedData()->IsReadOnly();
59 Объявляет — const FName PermissionOwner = TEXT("FAvaTransitionToolbar");
61 Объявляет — FNamePermissionList ReadOnlyPermissionList;
63 Объявляет — auto AllowInReadOnly = [&ReadOnlyPermissionList, &PermissionOwner](FToolMenuEntry& InEntry) { ReadOnlyPermissionList.AddAllowListItem(PermissionOwner, InEntry.Name);; };
68 Объявляет — FToolMenuSection& Section = InToolbarMenu->FindOrAddSection(TEXT("TransitionLogic"));
70 Объявляет — const FAvaTransitionEditorCommands& Commands = FAvaTransitionEditorCommands::Get();
72 Объявляет — FToolMenuEntry& CompileButton = Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.Compile , TAttribute<FText>() , TAttribute<FText>() , TAttribute<FSlateIcon>::Create(TAttribute<FSlateIcon>::FGetter::CreateSPLambda(this, [this] { return Owner.GetCompiler().GetCompileStatusIcon(); }))));
81 Объявляет — FToolMenuEntry& CompileOptions = Section.AddEntry(FToolMenuEntry::InitComboButton(TEXT("CompileComboButton") , FUIAction() , FNewToolMenuDelegate::CreateStatic(&FAvaTransitionCompiler::GenerateCompileOptionsMenu) , LOCTEXT("CompileOptions_ToolbarTooltip", "Options to customize how State Trees compile")));
86 Записывает в CompileOptions.ToolBarData.bSimpleComboBox значение true
88 Объявляет — int32 SeparatorIndex = 0;
89 Объявляет — auto MakeSeparator = [&SeparatorIndex](FToolMenuSection& InSection)->FToolMenuEntry& { return InSection.AddSeparator(FName(TEXT("Separator"), SeparatorIndex++)); };
94 Объявляет — UAvaTransitionTree* const TransitionTree = Owner.GetTransitionTree();
96 Объявляет — IAvaTransitionBehavior* const TransitionBehavior = TransitionTree ? TransitionTree->GetImplementingOuter<IAvaTransitionBehavior>() : nullptr;
99 Если (TSharedPtr<SWidget> TreeStatusWidget = CreateTransitionStatusWidget(TransitionBehavior))
101   Вызывает TreeStatusWidget->SetEnabled(!bReadOnly)
103   Вызывает AllowInReadOnly(MakeSeparator(Section))
105   Вызывает AllowInReadOnly(Private::AddLabelEntry(Section, TEXT("TreeStatusLabel"), LOCTEXT("StatusLabel", "Status")))
107   Вызывает AllowInReadOnly(Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("TreeStatusWidget") , TreeStatusWidget.ToSharedRef() , FText::GetEmpty())))
113 Если (TSharedPtr<SWidget> LayerPicker = CreateTransitionLayerPicker(TransitionBehavior))
115   Вызывает LayerPicker->SetEnabled(!bReadOnly)
117   Вызывает AllowInReadOnly(MakeSeparator(Section))
119   Вызывает AllowInReadOnly(Private::AddLabelEntry(Section, TEXT("LayerPickerLabel"), LOCTEXT("LayerLabel", "Layer")))
121   Вызывает AllowInReadOnly(Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("LayerPickerWidget") , LayerPicker.ToSharedRef() , FText::GetEmpty())))
126 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
127   Вызывает AllowInReadOnly(MakeSeparator(Section))
128   Вызывает AllowInReadOnly(Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ToggleDebug)))
131 Вызывает ApplyReadOnlyPermissionList(ReadOnlyPermissionList)
```

<a id="sym-849859"></a>

## FAvaTransitionToolbar::ExtendEditorToolbar::__anon4f15f39e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 64 · function

```
FAvaTransitionToolbar::ExtendEditorToolbar::__anon4f15f39e0102(FToolMenuEntry& InEntry)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&ReadOnlyPermissionList, &PermissionOwner]
65 Вызывает ReadOnlyPermissionList.AddAllowListItem(PermissionOwner, InEntry.Name)
65 Операция — ;
```

<a id="sym-849860"></a>

## FAvaTransitionToolbar::ExtendEditorToolbar::__anon4f15f39e0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 77 · function

```
FAvaTransitionToolbar::ExtendEditorToolbar::__anon4f15f39e0202
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Возвращает Owner.GetCompiler().GetCompileStatusIcon()
```

<a id="sym-849861"></a>

## FAvaTransitionToolbar::ExtendEditorToolbar::__anon4f15f39e0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 90 · function

```
FToolMenuEntry & FAvaTransitionToolbar::ExtendEditorToolbar::__anon4f15f39e0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [&SeparatorIndex]
91 Возвращает InSection.AddSeparator(FName(TEXT("Separator"), SeparatorIndex++))
```

<a id="sym-849862"></a>

## FAvaTransitionToolbar::ExtendTreeToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 134 · function

```
void FAvaTransitionToolbar::ExtendTreeToolbar(UToolMenu * InToolbarMenu)
```

AST · строки 134–157

```
136 Если (!InToolbarMenu)
138   Завершает вызов без значения
141 Объявляет — const bool bReadOnly = Owner.GetSharedData()->IsReadOnly();
143 Объявляет — const FAvaTransitionEditorCommands& Commands = FAvaTransitionEditorCommands::Get();
145 Если (!bReadOnly)
147   Объявляет — FToolMenuSection& StateSection = InToolbarMenu->FindOrAddSection(TEXT("State"), LOCTEXT("StateActions", "State Actions"));
148   Вызывает StateSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddSiblingState, LOCTEXT("AddStateLabel", "Add State")))
151 Объявляет — FToolMenuSection& TreeSection = InToolbarMenu->FindOrAddSection(TEXT("Tree"), LOCTEXT("TreeActions", "Tree Actions"));
152 Если (!bReadOnly)
154   Вызывает TreeSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ImportTransitionTree))
156 Вызывает TreeSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ExportTransitionTree))
```

<a id="sym-849863"></a>

## FAvaTransitionToolbar::SetupReadOnlyCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 159 · function

```
void FAvaTransitionToolbar::SetupReadOnlyCustomization(FReadOnlyAssetEditorCustomization & InReadOnlyCustomization)
```

AST · строки 159–162

```
160 Пустое тело функции.
```

<a id="sym-849864"></a>

## FAvaTransitionToolbar::GenerateTreeToolbarWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 164 · function

```
TSharedRef<SWidget> FAvaTransitionToolbar::GenerateTreeToolbarWidget()
```

AST · строки 164–197

```
166 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
167 Вызывает check(ToolMenus)
169 Объявляет — const FName TreeToolbarName = GetTreeToolbarName();
171 Если (!ToolMenus->IsMenuRegistered(TreeToolbarName))
173   Объявляет — UToolMenu* const Toolbar = ToolMenus->RegisterMenu(TreeToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
174   Записывает в Toolbar->StyleName значение "CalloutToolbar"
175   Вызывает Toolbar->AddDynamicSection("PopulateToolbar", FNewToolMenuDelegate::CreateStatic([](UToolMenu* InToolMenu) { if (InToolMenu) { if (UAvaTransitionMenuContext* MenuContext = InToolMenu->FindContext<UAvaTransitionMenuContext>()) { if (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = MenuContext->GetEditorViewModel()) { EditorViewModel->GetToolbar()->ExtendTreeToolbar(InToolMenu); } } } }))
190 Объявляет — TSharedPtr<FExtender> Extender;
192 Объявляет — UAvaTransitionMenuContext* const ContextObject = NewObject<UAvaTransitionMenuContext>();
193 Вызывает ContextObject->SetEditorViewModel(StaticCastSharedRef<FAvaTransitionEditorViewModel>(Owner.AsShared()))
195 Объявляет — FToolMenuContext Context(Owner.GetCommandList(), Extender, ContextObject);
196 Возвращает ToolMenus->GenerateWidget(TreeToolbarName, Context)
```

<a id="sym-849865"></a>

## FAvaTransitionToolbar::GenerateTreeToolbarWidget::__anon4f15f39e0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 176 · function

```
FAvaTransitionToolbar::GenerateTreeToolbarWidget::__anon4f15f39e0402(UToolMenu* InToolMenu)
```

Лямбда AST · строки 176–187

```
175 Захват лямбды — []
177 Если (InToolMenu)
179   Если (UAvaTransitionMenuContext* MenuContext = InToolMenu->FindContext<UAvaTransitionMenuContext>())
181     Если (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = MenuContext->GetEditorViewModel())
183       Вызывает EditorViewModel->GetToolbar()->ExtendTreeToolbar(InToolMenu)
```

<a id="sym-849866"></a>

## FAvaTransitionToolbar::ApplyReadOnlyPermissionList

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.cpp, строка 199 · function

```
void FAvaTransitionToolbar::ApplyReadOnlyPermissionList(const FNamePermissionList & InPermissionList)
```

AST · строки 199–211

```
201 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
202 Если (!ToolMenus)
204   Завершает вызов без значения
207 Если (FToolMenuProfile* ToolbarProfile = ToolMenus->FindRuntimeMenuProfile(ToolMenuToolbarName, ReadOnlyProfileName))
209   Вызывает ToolbarProfile->MenuPermissions.Append(InPermissionList)
```

<a id="sym-849867"></a>

## FAvaTransitionToolbar::FAvaTransitionToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.h, строка 17 · prototype

```
FAvaTransitionToolbar::FAvaTransitionToolbar(FAvaTransitionEditorViewModel & InOwner)
```

[Разбор связанной реализации](symbols-0850.md#sym-849856)

<a id="sym-849868"></a>

## FAvaTransitionToolbar::GetTreeToolbarName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.h, строка 19 · function

```
FName FAvaTransitionToolbar::GetTreeToolbarName()
```

Возвращает результат TEXT с аргументами "AvaTransitionTreeToolbar". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TEXT("AvaTransitionTreeToolbar")
```

<a id="sym-849869"></a>

## FAvaTransitionToolbar::SetReadOnlyProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.h, строка 24 · prototype

```
void FAvaTransitionToolbar::SetReadOnlyProfileName(FName InToolMenuToolbarName,FName InReadOnlyProfileName)
```

[Разбор связанной реализации](symbols-0850.md#sym-849857)

<a id="sym-849870"></a>

## FAvaTransitionToolbar::ExtendEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.h, строка 26 · prototype

```
void FAvaTransitionToolbar::ExtendEditorToolbar(UToolMenu * InToolbarMenu)
```

[Разбор связанной реализации](symbols-0850.md#sym-849858)

<a id="sym-849871"></a>

## FAvaTransitionToolbar::ExtendTreeToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.h, строка 28 · prototype

```
void FAvaTransitionToolbar::ExtendTreeToolbar(UToolMenu * InToolbarMenu)
```

[Разбор связанной реализации](symbols-0850.md#sym-849862)

<a id="sym-849872"></a>

## FAvaTransitionToolbar::SetupReadOnlyCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.h, строка 30 · prototype

```
void FAvaTransitionToolbar::SetupReadOnlyCustomization(FReadOnlyAssetEditorCustomization & InReadOnlyCustomization)
```

[Разбор связанной реализации](symbols-0850.md#sym-849863)

<a id="sym-849873"></a>

## FAvaTransitionToolbar::GenerateTreeToolbarWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.h, строка 32 · prototype

```
TSharedRef<SWidget> FAvaTransitionToolbar::GenerateTreeToolbarWidget()
```

[Разбор связанной реализации](symbols-0850.md#sym-849864)

<a id="sym-849874"></a>

## FAvaTransitionToolbar::ApplyReadOnlyPermissionList

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionToolbar.h, строка 35 · prototype

```
void FAvaTransitionToolbar::ApplyReadOnlyPermissionList(const FNamePermissionList & InPermissionList)
```

[Разбор связанной реализации](symbols-0850.md#sym-849866)

<a id="sym-849875"></a>

## FAvaTransitionTreeContextMenu::GenerateTreeContextMenuWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionTreeContextMenu.cpp, строка 16 · function

```
TSharedRef<SWidget> FAvaTransitionTreeContextMenu::GenerateTreeContextMenuWidget()
```

AST · строки 16–48

```
18 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
19 Вызывает check(ToolMenus)
21 Объявляет — const FName ContextMenuName = GetTreeContextMenuName();
23 Если (!ToolMenus->IsMenuRegistered(ContextMenuName))
25   Объявляет — UToolMenu* const Menu = ToolMenus->RegisterMenu(ContextMenuName, NAME_None, EMultiBoxType::Menu);
26   Вызывает Menu->AddDynamicSection("PopulateContextMenu", FNewToolMenuDelegate::CreateStatic([](UToolMenu* InToolMenu) { if (InToolMenu) { if (UAvaTransitionMenuContext* MenuContext = InToolMenu->FindContext<UAvaTransitionMenuContext>()) { if (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = MenuContext->GetEditorViewModel()) { EditorViewModel->GetContextMenu()->ExtendTreeContextMenu(InToolMenu); } } } }))
41 Объявляет — TSharedPtr<FExtender> Extender;
43 Объявляет — UAvaTransitionMenuContext* const ContextObject = NewObject<UAvaTransitionMenuContext>();
44 Вызывает ContextObject->SetEditorViewModel(StaticCastSharedRef<FAvaTransitionEditorViewModel>(Owner.AsShared()))
46 Объявляет — FToolMenuContext Context(Owner.GetCommandList(), Extender, ContextObject);
47 Возвращает ToolMenus->GenerateWidget(ContextMenuName, Context)
```

<a id="sym-849876"></a>

## FAvaTransitionTreeContextMenu::GenerateTreeContextMenuWidget::__anon61dcc6b50102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionTreeContextMenu.cpp, строка 27 · function

```
FAvaTransitionTreeContextMenu::GenerateTreeContextMenuWidget::__anon61dcc6b50102(UToolMenu* InToolMenu)
```

Лямбда AST · строки 27–38

```
26 Захват лямбды — []
28 Если (InToolMenu)
30   Если (UAvaTransitionMenuContext* MenuContext = InToolMenu->FindContext<UAvaTransitionMenuContext>())
32     Если (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = MenuContext->GetEditorViewModel())
34       Вызывает EditorViewModel->GetContextMenu()->ExtendTreeContextMenu(InToolMenu)
```

<a id="sym-849877"></a>

## FAvaTransitionTreeContextMenu::ExtendTreeContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionTreeContextMenu.cpp, строка 50 · function

```
void FAvaTransitionTreeContextMenu::ExtendTreeContextMenu(UToolMenu * InContextMenu)
```

AST · строки 50–110

```
52 Если (!InContextMenu)
54   Завершает вызов без значения
57 Объявляет — const bool bReadOnly = Owner.GetSharedData()->IsReadOnly();
59 Объявляет — const FAvaTransitionEditorCommands& TransitionEditorCommands = FAvaTransitionEditorCommands::Get();
62 Если (!bReadOnly)
64   Объявляет — FToolMenuSection& StateActionSection = InContextMenu->FindOrAddSection(TEXT("StateActions"), LOCTEXT("StateActions", "State Actions"));
66   Вызывает StateActionSection.AddMenuEntry(TransitionEditorCommands.AddComment)
67   Вызывает StateActionSection.AddMenuEntry(TransitionEditorCommands.RemoveComment)
69   Вызывает StateActionSection.AddSeparator(NAME_None)
71   Вызывает StateActionSection.AddSubMenu(TEXT("AddState") , LOCTEXT("AddState", "Add State") , FText::GetEmpty() , FNewToolMenuDelegate::CreateSPLambda(this, [this](UToolMenu* InMenu) { if (InMenu) { const FAvaTransitionEditorCommands& TransitionEditorCommands = FAvaTransitionEditorCommands::Get(); FToolMenuSection& AddStateSection = InMenu->FindOrAddSection(TEXT("AddStateSection")); AddStateSection.AddMenuEntry(TransitionEditorCommands.AddSiblingState); AddStateSection.AddMenuEntry(TransitionEditorCommands.AddChildState); } }) , /*bInOpenSubMenuOnClick*/false)
88   Вызывает StateActionSection.AddMenuEntry(TransitionEditorCommands.EnableStates)
91 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
93 Объявляет — FToolMenuSection& GenericActionSection = InContextMenu->FindOrAddSection(TEXT("GenericActions"), LOCTEXT("GenericActions", "Generic Actions"));
95 Если (bReadOnly)
97   Вызывает GenericActionSection.AddMenuEntry(GenericCommands.Copy)
99 Иначе
101   Вызывает GenericActionSection.AddMenuEntry(GenericCommands.Cut)
102   Вызывает GenericActionSection.AddMenuEntry(GenericCommands.Copy)
103   Вызывает GenericActionSection.AddMenuEntry(GenericCommands.Paste)
104   Вызывает GenericActionSection.AddMenuEntry(GenericCommands.Duplicate)
106   Вызывает GenericActionSection.AddSeparator(NAME_None)
108   Вызывает GenericActionSection.AddMenuEntry(GenericCommands.Delete)
```

<a id="sym-849878"></a>

## FAvaTransitionTreeContextMenu::ExtendTreeContextMenu::__anon61dcc6b50202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionTreeContextMenu.cpp, строка 76 · function

```
FAvaTransitionTreeContextMenu::ExtendTreeContextMenu::__anon61dcc6b50202(UToolMenu* InMenu)
```

Лямбда AST · строки 76–85

```
75 Захват лямбды — [this]
77 Если (InMenu)
79   Объявляет — const FAvaTransitionEditorCommands& TransitionEditorCommands = FAvaTransitionEditorCommands::Get();
81   Объявляет — FToolMenuSection& AddStateSection = InMenu->FindOrAddSection(TEXT("AddStateSection"));
82   Вызывает AddStateSection.AddMenuEntry(TransitionEditorCommands.AddSiblingState)
83   Вызывает AddStateSection.AddMenuEntry(TransitionEditorCommands.AddChildState)
```

<a id="sym-849879"></a>

## FAvaTransitionTreeContextMenu::FAvaTransitionTreeContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionTreeContextMenu.h, строка 15 · function

```
FAvaTransitionTreeContextMenu::FAvaTransitionTreeContextMenu(FAvaTransitionEditorViewModel & InOwner)
```

AST · строки 15–18

```
16 Инициализирует — : Owner(InOwner)
17 Пустое тело функции.
```

<a id="sym-849880"></a>

## FAvaTransitionTreeContextMenu::GetTreeContextMenuName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionTreeContextMenu.h, строка 20 · function

```
FName FAvaTransitionTreeContextMenu::GetTreeContextMenuName()
```

Возвращает результат TEXT с аргументами "AvaTransitionTreeContextMenu". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TEXT("AvaTransitionTreeContextMenu")
```

<a id="sym-849881"></a>

## FAvaTransitionTreeContextMenu::GenerateTreeContextMenuWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionTreeContextMenu.h, строка 25 · prototype

```
TSharedRef<SWidget> FAvaTransitionTreeContextMenu::GenerateTreeContextMenuWidget()
```

[Разбор связанной реализации](symbols-0850.md#sym-849875)

<a id="sym-849882"></a>

## FAvaTransitionTreeContextMenu::ExtendTreeContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/AvaTransitionTreeContextMenu.h, строка 28 · prototype

```
void FAvaTransitionTreeContextMenu::ExtendTreeContextMenu(UToolMenu * InContextMenu)
```

[Разбор связанной реализации](symbols-0850.md#sym-849877)

<a id="sym-849883"></a>

## UE::AvaTransitionEditor::Private::SStatusImage::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.cpp, строка 18 · function

```
int32 UE::AvaTransitionEditor::Private::SStatusImage::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 18–22

```
20 Объявляет — constexpr bool bIsParentEnabled = true;
21 Возвращает SImage::OnPaint(InArgs, InAllottedGeometry, InCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bIsParentEnabled)
```

<a id="sym-849884"></a>

## SAvaTransitionTreeStatus::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.cpp, строка 27 · function

```
void SAvaTransitionTreeStatus::Construct(const FArguments & InArgs,IAvaTransitionBehavior * InTransitionBehavior)
```

AST · строки 27–47

```
29 Записывает в TransitionBehaviorWeak значение InTransitionBehavior
31 Операция — ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &SAvaTransitionTreeStatus::IsStatusButtonEnabled) .OnClicked(this, &SAvaTransitionTreeStatus::OnStatusButtonClicked) .ToolTipText(this, &SAvaTransitionTreeStatus::GetStatusTooltipText) .IsFocusable(false) [ SNew(UE::AvaTransitionEditor::Private::SStatusImage) .Image(this, &SAvaTransitionTreeStatus::GetStatusIcon) ] ]
```

<a id="sym-849885"></a>

## SAvaTransitionTreeStatus::IsStatusButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.cpp, строка 49 · function

```
bool SAvaTransitionTreeStatus::IsStatusButtonEnabled() const
```

AST · строки 49–52

```
51 Возвращает GetStatus() == EStatus::Disabled
```

<a id="sym-849886"></a>

## SAvaTransitionTreeStatus::OnStatusButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.cpp, строка 54 · function

```
FReply SAvaTransitionTreeStatus::OnStatusButtonClicked()
```

AST · строки 54–64

```
56 Объявляет — IAvaTransitionBehavior* const TransitionBehavior = TransitionBehaviorWeak.Get();
57 Если (TransitionBehavior && !TransitionBehavior->IsEnabled())
59   Объявляет — FScopedTransaction Transaction(LOCTEXT("EnableTransitionTree", "Enable Transition Tree"));
60   Вызывает TransitionBehavior->AsUObject().Modify()
61   Вызывает TransitionBehavior->SetEnabled(true)
63 Возвращает FReply::Handled()
```

<a id="sym-849887"></a>

## SAvaTransitionTreeStatus::GetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.cpp, строка 66 · function

```
SAvaTransitionTreeStatus::EStatus SAvaTransitionTreeStatus::GetStatus() const
```

AST · строки 66–77

```
68 Объявляет — IAvaTransitionBehavior* const TransitionBehavior = TransitionBehaviorWeak.Get();
69 Если (!TransitionBehavior)
71   Возвращает EStatus::Invalid
74 Возвращает TransitionBehavior->IsEnabled() ? EStatus::Enabled : EStatus::Disabled
```

<a id="sym-849888"></a>

## SAvaTransitionTreeStatus::GetStatusText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.cpp, строка 79 · function

```
FText SAvaTransitionTreeStatus::GetStatusText(EStatus InStatus) const
```

AST с фрагментами · строки 79–95

```
81 Выбор ветви — switch (InStatus)
83   Ветка EStatus::Invalid
84     Возвращает LOCTEXT("InvalidText", "invalid")
86   Ветка EStatus::Disabled
87     Возвращает LOCTEXT("DisabledText", "disabled")
89   Ветка EStatus::Enabled
90     Возвращает LOCTEXT("EnabledText", "enabled")
93 Вызывает checkNoEntry()
94 Возвращает FText::GetEmpty()
```

<a id="sym-849889"></a>

## SAvaTransitionTreeStatus::GetStatusTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.cpp, строка 97 · function

```
FText SAvaTransitionTreeStatus::GetStatusTooltipText() const
```

AST · строки 97–121

```
99 Объявляет — EStatus Status = GetStatus();
101 Объявляет — FFormatNamedArguments Arguments;
102 Вызывает Arguments.Add(TEXT("Status"), GetStatusText(Status))
104 Если (Status == EStatus::Disabled)
106   Если (IsEnabled())
108     Вызывает Arguments.Add(TEXT("Suggestion"), LOCTEXT("DisableSuggestionLabel_ReadWrite", "\nThe tree will never run. Click on this status icon to enable the transition tree."))
110   Иначе
112     Вызывает Arguments.Add(TEXT("Suggestion"), LOCTEXT("DisableSuggestionLabel_ReadOnly", "\nThe tree will never run."))
115 Иначе
117   Вызывает Arguments.Add(TEXT("Suggestion"), FText::GetEmpty())
120 Возвращает FText::Format(LOCTEXT("StatusTooltipTextFormat", "Tree is {Status}.{Suggestion}"), Arguments)
```

<a id="sym-849890"></a>

## SAvaTransitionTreeStatus::GetStatusIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.cpp, строка 123 · function

```
const FSlateBrush * SAvaTransitionTreeStatus::GetStatusIcon() const
```

AST · строки 123–140

```
125 Объявляет — EStatus Status = GetStatus();
126 Выбор ветви — switch (Status)
128   Ветка EStatus::Invalid
129     Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.ErrorWithColor"))
131   Ветка EStatus::Disabled
132     Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.WarningWithColor"))
134   Ветка EStatus::Enabled
135     Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.SuccessWithColor"))
138 Вызывает checkNoEntry()
139 Возвращает nullptr
```

<a id="sym-849891"></a>

## SAvaTransitionTreeStatus::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.h, строка 20 · function

```
SAvaTransitionTreeStatus::SLATE_BEGIN_ARGS(SAvaTransitionTreeStatus)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-849892"></a>

## SAvaTransitionTreeStatus::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.h, строка 21 · prototype

```
SAvaTransitionTreeStatus::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-849893"></a>

## SAvaTransitionTreeStatus::IsStatusButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.h, строка 26 · prototype

```
bool SAvaTransitionTreeStatus::IsStatusButtonEnabled() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849885)

<a id="sym-849894"></a>

## SAvaTransitionTreeStatus::OnStatusButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.h, строка 28 · prototype

```
FReply SAvaTransitionTreeStatus::OnStatusButtonClicked()
```

[Разбор связанной реализации](symbols-0850.md#sym-849886)

<a id="sym-849895"></a>

## SAvaTransitionTreeStatus::GetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.h, строка 30 · prototype

```
EStatus SAvaTransitionTreeStatus::GetStatus() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849887)

<a id="sym-849896"></a>

## SAvaTransitionTreeStatus::GetStatusText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.h, строка 32 · prototype

```
FText SAvaTransitionTreeStatus::GetStatusText(EStatus InStatus) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849888)

<a id="sym-849897"></a>

## SAvaTransitionTreeStatus::GetStatusTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.h, строка 34 · prototype

```
FText SAvaTransitionTreeStatus::GetStatusTooltipText() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849889)

<a id="sym-849898"></a>

## SAvaTransitionTreeStatus::GetStatusIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/AvaTransitionTreeStatus.h, строка 36 · prototype

```
const FSlateBrush * SAvaTransitionTreeStatus::GetStatusIcon() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849890)

<a id="sym-849899"></a>

## SAvaTransitionTreeInstancingModeSelector::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.cpp, строка 11 · function

```
void SAvaTransitionTreeInstancingModeSelector::Construct(const FArguments & InArgs,IAvaTransitionBehavior * InTransitionBehavior)
```

AST · строки 11–28

```
13 Вызывает UpdateItems()
14 Записывает в TransitionBehaviorWeak значение InTransitionBehavior
16 Операция — ChildSlot [ SAssignNew(Combo, SComboBox<FName>) .InitiallySelectedItem(GetItemFromProperty()) .OptionsSource(&Items) .OnGenerateWidget(this, &SAvaTransitionTreeInstancingModeSelector::GenerateWidget) .OnSelectionChanged(this, &SAvaTransitionTreeInstancingModeSelector::HandleSelectionChanged) [ SNew(STextBlock) .Text(this, &SAvaTransitionTreeInstancingModeSelector::GetDisplayTextFromProperty) ] ]
```

<a id="sym-849900"></a>

## SAvaTransitionTreeInstancingModeSelector::GenerateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.cpp, строка 30 · function

```
TSharedRef<SWidget> SAvaTransitionTreeInstancingModeSelector::GenerateWidget(FName InItem) const
```

AST · строки 30–34

```
32 Возвращает SNew(STextBlock) .Text(GetDisplayTextFromItem(InItem))
```

<a id="sym-849901"></a>

## SAvaTransitionTreeInstancingModeSelector::HandleSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.cpp, строка 36 · function

```
void SAvaTransitionTreeInstancingModeSelector::HandleSelectionChanged(FName InProposedSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 36–45

```
38 Если (IAvaTransitionBehavior* TransitionBehavior = TransitionBehaviorWeak.Get())
40   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetTransitionTreeInstancingMode", "Set Transition Tree Instancing Mode"));
41   Вызывает TransitionBehavior->AsUObject().Modify()
42   Объявляет — int64 Value = StaticEnum<EAvaTransitionInstancingMode>()->GetValueByName(InProposedSelection);
43   Вызывает TransitionBehavior->SetInstancingMode(static_cast<EAvaTransitionInstancingMode>(Value))
```

<a id="sym-849902"></a>

## SAvaTransitionTreeInstancingModeSelector::GetDisplayTextFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.cpp, строка 47 · function

```
FText SAvaTransitionTreeInstancingModeSelector::GetDisplayTextFromProperty() const
```

AST · строки 47–54

```
49 Если (const IAvaTransitionBehavior* TransitionBehavior = TransitionBehaviorWeak.Get())
51   Возвращает StaticEnum<EAvaTransitionInstancingMode>()->GetDisplayNameTextByValue(static_cast<int64>(TransitionBehavior->GetInstancingMode()))
53 Возвращает FText::GetEmpty()
```

<a id="sym-849903"></a>

## SAvaTransitionTreeInstancingModeSelector::GetItemFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.cpp, строка 56 · function

```
FName SAvaTransitionTreeInstancingModeSelector::GetItemFromProperty() const
```

AST · строки 56–63

```
58 Если (const IAvaTransitionBehavior* TransitionBehavior = TransitionBehaviorWeak.Get())
60   Возвращает StaticEnum<EAvaTransitionInstancingMode>()->GetNameByValue(static_cast<int64>(TransitionBehavior->GetInstancingMode()))
62 Возвращает NAME_None
```

<a id="sym-849904"></a>

## SAvaTransitionTreeInstancingModeSelector::GetDisplayTextFromItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.cpp, строка 65 · function

```
FText SAvaTransitionTreeInstancingModeSelector::GetDisplayTextFromItem(FName InItem) const
```

AST · строки 65–69

```
67 Объявляет — const int64 Value = StaticEnum<EAvaTransitionInstancingMode>()->GetValueByName(InItem);
68 Возвращает StaticEnum<EAvaTransitionInstancingMode>()->GetDisplayNameTextByValue(Value)
```

<a id="sym-849905"></a>

## SAvaTransitionTreeInstancingModeSelector::UpdateItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.cpp, строка 71 · function

```
void SAvaTransitionTreeInstancingModeSelector::UpdateItems()
```

AST · строки 71–80

```
73 Объявляет — const UEnum* InstancingModeEnum = StaticEnum<EAvaTransitionInstancingMode>();
75 Вызывает Items.Empty(InstancingModeEnum->NumEnums() - 1)
76 Цикл — for (int32 Index = 0; Index < InstancingModeEnum->NumEnums() - 1; ++Index)
78   Вызывает Items.Add(InstancingModeEnum->GetNameByIndex(Index))
```

<a id="sym-849906"></a>

## SAvaTransitionTreeInstancingModeSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.h, строка 14 · function

```
SAvaTransitionTreeInstancingModeSelector::SLATE_BEGIN_ARGS(SAvaTransitionTreeInstancingModeSelector)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-849907"></a>

## SAvaTransitionTreeInstancingModeSelector::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.h, строка 15 · prototype

```
SAvaTransitionTreeInstancingModeSelector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-849908"></a>

## SAvaTransitionTreeInstancingModeSelector::GenerateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.h, строка 20 · prototype

```
TSharedRef<SWidget> SAvaTransitionTreeInstancingModeSelector::GenerateWidget(FName InItem) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849900)

<a id="sym-849909"></a>

## SAvaTransitionTreeInstancingModeSelector::HandleSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.h, строка 21 · prototype

```
void SAvaTransitionTreeInstancingModeSelector::HandleSelectionChanged(FName InProposedSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0850.md#sym-849901)

<a id="sym-849910"></a>

## SAvaTransitionTreeInstancingModeSelector::GetDisplayTextFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.h, строка 22 · prototype

```
FText SAvaTransitionTreeInstancingModeSelector::GetDisplayTextFromProperty() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849902)

<a id="sym-849911"></a>

## SAvaTransitionTreeInstancingModeSelector::GetItemFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.h, строка 23 · prototype

```
FName SAvaTransitionTreeInstancingModeSelector::GetItemFromProperty() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849903)

<a id="sym-849912"></a>

## SAvaTransitionTreeInstancingModeSelector::GetDisplayTextFromItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.h, строка 24 · prototype

```
FText SAvaTransitionTreeInstancingModeSelector::GetDisplayTextFromItem(FName InItem) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849904)

<a id="sym-849913"></a>

## SAvaTransitionTreeInstancingModeSelector::UpdateItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Menu/Widgets/SAvaTransitionTreeInstancingModeSelector.h, строка 25 · prototype

```
void SAvaTransitionTreeInstancingModeSelector::UpdateItems()
```

[Разбор связанной реализации](symbols-0850.md#sym-849905)

<a id="sym-849914"></a>

## UE::AvaTransitionEditor::Private::FAvaStateTreeStateTextFactory::FAvaStateTreeStateTextFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.cpp, строка 17 · function

```
UE::AvaTransitionEditor::Private::FAvaStateTreeStateTextFactory::FAvaStateTreeStateTextFactory()
```

AST · строки 17–20

```
18 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
19 Пустое тело функции.
```

<a id="sym-849915"></a>

## UE::AvaTransitionEditor::Private::FAvaStateTreeStateTextFactory::CanCreateClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.cpp, строка 22 · function

```
bool UE::AvaTransitionEditor::Private::FAvaStateTreeStateTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 22–26

```
24 Возвращает InObjectClass->IsChildOf(UStateTreeState::StaticClass()) || InObjectClass->IsChildOf(UAvaTransitionStateExportData::StaticClass())
```

<a id="sym-849916"></a>

## UE::AvaTransitionEditor::Private::FAvaStateTreeStateTextFactory::ProcessConstructedObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.cpp, строка 28 · function

```
void UE::AvaTransitionEditor::Private::FAvaStateTreeStateTextFactory::ProcessConstructedObject(UObject * InNewObject)
```

AST · строки 28–38

```
30 Если (UStateTreeState* State = Cast<UStateTreeState>(InNewObject))
32   Вызывает States.Add(State)
34 Иначе
34   Если (UAvaTransitionStateExportData* CopyData = Cast<UAvaTransitionStateExportData>(InNewObject))
36     Записывает в StateCopyData значение CopyData
```

<a id="sym-849917"></a>

## UE::AvaTransitionEditor::Private::CollectCopyData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.cpp, строка 44 · function

```
void UE::AvaTransitionEditor::Private::CollectCopyData(UAvaTransitionTreeEditorData & InEditorData,const UStateTreeState * InState,UAvaTransitionStateExportData & InCopyData)
```

AST · строки 44–68

```
46 Если (!InState)
48   Завершает вызов без значения
51 Вызывает InEditorData.VisitStateNodes(*InState, [&InEditorData, &InCopyData](const UStateTreeState*, const FStateTreeBindableStructDesc& InDesc, const FStateTreeDataView) { TArray<const FPropertyBindingBinding*> NodeBindings; InEditorData.GetPropertyEditorBindings()->GetBindingsFor(InDesc.ID, NodeBindings); for (const FPropertyBindingBinding* Binding : NodeBindings) { const FStateTreePropertyPathBinding* StateTreeBinding = static_cast<const FStateTreePropertyPathBinding*>(Binding); InCopyData.Bindings.Add(*StateTreeBinding); } return EStateTreeVisitor::Continue; })
64 Перебор — for (const UStateTreeState* ChildState : InState->Children)
66   Вызывает CollectCopyData(InEditorData, ChildState, InCopyData)
```

<a id="sym-849918"></a>

## UE::AvaTransitionEditor::Private::CollectCopyData::__anoned3e8bef0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.cpp, строка 53 · function

```
UE::AvaTransitionEditor::Private::CollectCopyData::__anoned3e8bef0102(const UStateTreeState*, const FStateTreeBindableStructDesc& InDesc, const FStateTreeDataView)
```

Лямбда AST · строки 53–62

```
52 Захват лямбды — [&InEditorData, &InCopyData]
54 Объявляет — TArray<const FPropertyBindingBinding*> NodeBindings;
55 Вызывает InEditorData.GetPropertyEditorBindings()->GetBindingsFor(InDesc.ID, NodeBindings)
56 Перебор — for (const FPropertyBindingBinding* Binding : NodeBindings)
58   Объявляет — const FStateTreePropertyPathBinding* StateTreeBinding = static_cast<const FStateTreePropertyPathBinding*>(Binding);
59   Вызывает InCopyData.Bindings.Add(*StateTreeBinding)
61 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-849919"></a>

## UE::AvaTransitionEditor::Private::FixPastedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.cpp, строка 70 · function

```
void UE::AvaTransitionEditor::Private::FixPastedNodes(TArrayView<FStateTreeEditorNode> InNodes,TMap<FGuid,FGuid> & InOldToNewIdMap,TArray<FStateTreeStateLink * > & OutLinks)
```

AST · строки 70–103

```
72 Объявляет — auto CollectStateLinks = [](const UStruct* InStruct, void* InStructMemory, TArray<FStateTreeStateLink*>& OutLinks) { UScriptStruct* StateLinkStruct = TBaseStructure<FStateTreeStateLink>::Get(); for (const TPair<const FStructProperty*, const void*>& Pair : TPropertyValueRange<FStructProperty>(InStruct, InStructMemory)) { if (Pair.Key && Pair.Key->Struct == StateLinkStruct) { FStateTreeStateLink* StateLink = static_cast<FStateTreeStateLink*>(const_cast<void*>(Pair.Value)); OutLinks.Add(StateLink); } } };
86 Перебор — for (FStateTreeEditorNode& Node : InNodes)
88   Записывает в Node.ID значение InOldToNewIdMap.Emplace(Node.ID, FGuid::NewGuid())
90   Если (Node.Node.IsValid())
92     Вызывает CollectStateLinks(Node.Node.GetScriptStruct(), Node.Node.GetMutableMemory(), OutLinks)
94   Если (Node.Instance.IsValid())
96     Вызывает CollectStateLinks(Node.Instance.GetScriptStruct(), Node.Instance.GetMutableMemory(), OutLinks)
98   Если (Node.InstanceObject)
100     Вызывает CollectStateLinks(Node.InstanceObject->GetClass(), Node.InstanceObject, OutLinks)
```

<a id="sym-849920"></a>

## UE::AvaTransitionEditor::Private::FixPastedNodes::__anoned3e8bef0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.cpp, строка 73 · function

```
UE::AvaTransitionEditor::Private::FixPastedNodes::__anoned3e8bef0202(const UStruct* InStruct, void* InStructMemory, TArray<FStateTreeStateLink*>& OutLinks)
```

Лямбда AST · строки 73–84

```
72 Захват лямбды — []
74 Объявляет — UScriptStruct* StateLinkStruct = TBaseStructure<FStateTreeStateLink>::Get();
76 Перебор — for (const TPair<const FStructProperty*, const void*>& Pair : TPropertyValueRange<FStructProperty>(InStruct, InStructMemory))
78   Если (Pair.Key && Pair.Key->Struct == StateLinkStruct)
80     Объявляет — FStateTreeStateLink* StateLink = static_cast<FStateTreeStateLink*>(const_cast<void*>(Pair.Value));
81     Вызывает OutLinks.Add(StateLink)
```

<a id="sym-849921"></a>

## FAvaTransitionStateSerializer::ExportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.cpp, строка 106 · function

```
FString FAvaTransitionStateSerializer::ExportText(UAvaTransitionTreeEditorData & InEditorData,TConstArrayView<UStateTreeState * > InStates)
```

AST · строки 106–135

```
108 Если (InStates.IsEmpty())
110   Возвращает FString()
114 Вызывает UnMarkAllObjects(static_cast<EObjectMark>(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
116 Объявляет — FStringOutputDevice StringOutputDevice;
118 Объявляет — const FExportObjectInnerContext Context;
120 Объявляет — UAvaTransitionStateExportData* CopyData = NewObject<UAvaTransitionStateExportData>();
121 Вызывает check(CopyData)
123 Перебор — for (UStateTreeState* State : InStates)
125   Если (State)
127     Объявляет — UObject* ThisOuter = State->GetOuter();
128     Вызывает UExporter::ExportToOutputDevice(&Context, State, nullptr, StringOutputDevice, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, ThisOuter)
129     Вызывает UE::AvaTransitionEditor::Private::CollectCopyData(InEditorData, State, *CopyData)
133 Вызывает UExporter::ExportToOutputDevice(&Context, CopyData, nullptr, StringOutputDevice, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false)
134 Возвращает *StringOutputDevice
```

<a id="sym-849922"></a>

## FAvaTransitionStateSerializer::ImportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.cpp, строка 137 · function

```
bool FAvaTransitionStateSerializer::ImportText(const FString & InText,UAvaTransitionTreeEditorData & InEditorData,UStateTreeState * InState,TArray<UStateTreeState * > & OutNewStates,UObject * & OutParent)
```

AST · строки 137–272

```
143 Объявляет — using namespace UE::AvaTransitionEditor;
145 Если (InText.IsEmpty())
147   Возвращает false
150 Объявляет — TArray<TObjectPtr<UStateTreeState>>* Children;
152 Объявляет — UStateTreeState* const ParentState = InState ? InState->Parent.Get() : nullptr;
156 Если (ParentState)
158   Записывает в OutParent значение ParentState
159   Записывает в Children значение &ParentState->Children
161 Иначе
163   Записывает в OutParent значение &InEditorData
164   Записывает в Children значение &InEditorData.SubTrees
167 Вызывает OutParent->Modify()
169 Объявляет — Private::FAvaStateTreeStateTextFactory Factory;
170 Вызывает Factory.ProcessBuffer(OutParent, RF_Transactional, InText)
172 Объявляет — int32 InsertIndex = INDEX_NONE;
173 Если (InState)
176   Записывает в InsertIndex значение Children->Find(InState)
179 Если (InsertIndex == INDEX_NONE)
181   Записывает в InsertIndex значение Children->Num()
183 Иначе
185   Операция — ++InsertIndex
188 Вызывает Children->Insert(Factory.States, InsertIndex)
190 Объявляет — TArray<FStateTreeStateLink*> Links;
193 Объявляет — TMap<FGuid, FGuid> OldToNewIdMap;
194 Вызывает OldToNewIdMap.Reserve(Factory.States.Num() * 2)
196 Объявляет — TArray<UStateTreeState*> StatesToFix(Factory.States);
199 Цикл с условием — while (!StatesToFix.IsEmpty())
201   Объявляет — UStateTreeState* State = StatesToFix.Pop();
202   Если (!State)
204     Переходит к следующей итерации — continue;
207   Вызывает State->Modify()
208   Записывает в State->Parent значение ParentState
210   Записывает в State->ID значение OldToNewIdMap.Emplace(State->ID, FGuid::NewGuid())
211   Записывает в State->Parameters.ID значение OldToNewIdMap.Emplace(State->Parameters.ID, FGuid::NewGuid())
211   Операция — ;
213   Если (State->Type == EStateTreeStateType::Linked)
215     Вызывает Links.Emplace(&State->LinkedSubtree)
218   Вызывает Private::FixPastedNodes(MakeArrayView(&State->SingleTask, 1), OldToNewIdMap, Links)
219   Вызывает Private::FixPastedNodes(State->Tasks, OldToNewIdMap, Links)
220   Вызывает Private::FixPastedNodes(State->EnterConditions, OldToNewIdMap, Links)
222   Перебор — for (FStateTreeTransition& Transition : State->Transitions)
225     Записывает в Transition.ID значение FGuid::NewGuid()
227     Вызывает Private::FixPastedNodes(Transition.Conditions, OldToNewIdMap, Links)
228     Вызывает Links.Emplace(&Transition.State)
231   Вызывает StatesToFix.Append(State->Children)
234 Если (Factory.StateCopyData)
236   Перебор — for (const TPair<FGuid, FGuid>& OldToNewPair : OldToNewIdMap)
238     Объявляет — const FGuid& OldId = OldToNewPair.Key;
239     Объявляет — const FGuid& NewId = OldToNewPair.Value;
242     Перебор — for (const FStateTreePropertyPathBinding& Binding : Factory.StateCopyData->Bindings)
244       Если (Binding.GetTargetPath().GetStructID() == OldId)
246         Объявляет — FPropertyBindingPath TargetPath(Binding.GetTargetPath());
247         Вызывает TargetPath.SetStructID(NewId)
249         Объявляет — FPropertyBindingPath SourcePath(Binding.GetSourcePath());
250         Если (const FGuid* NewSourceID = OldToNewIdMap.Find(Binding.GetSourcePath().GetStructID()))
252           Вызывает SourcePath.SetStructID(*NewSourceID)
255         Вызывает InEditorData.GetPropertyEditorBindings()->AddBinding(SourcePath, TargetPath)
262 Перебор — for (FStateTreeStateLink* Link : Links)
264   Если (const FGuid* NewId = OldToNewIdMap.Find(Link->ID))
266     Записывает в Link->ID значение *NewId
270 Записывает в OutNewStates значение MoveTemp(Factory.States)
271 Возвращает true
```

<a id="sym-849923"></a>

## FAvaTransitionStateSerializer::ExportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.h, строка 15 · prototype

```
FString FAvaTransitionStateSerializer::ExportText(UAvaTransitionTreeEditorData & InEditorData,TConstArrayView<UStateTreeState * > InStates)
```

[Разбор связанной реализации](symbols-0850.md#sym-849921)

<a id="sym-849924"></a>

## FAvaTransitionStateSerializer::ImportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Serialization/AvaTransitionStateSerializer.h, строка 17 · prototype

```
bool FAvaTransitionStateSerializer::ImportText(const FString & InText,UAvaTransitionTreeEditorData & InEditorData,UStateTreeState * InState,TArray<UStateTreeState * > & OutNewStates,UObject * & OutParent)
```

[Разбор связанной реализации](symbols-0850.md#sym-849922)

<a id="sym-849925"></a>

## UAvaTransitionEditorSettings::UAvaTransitionEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Settings/AvaTransitionEditorSettings.cpp, строка 7 · function

```
UAvaTransitionEditorSettings::UAvaTransitionEditorSettings()
```

AST · строки 7–12

```
9 Записывает в CategoryName значение TEXT("Motion Design")
10 Записывает в SectionName значение TEXT("Transition Logic")
11 Записывает в DefaultTemplate значение FSoftObjectPath(TEXT("/Avalanche/TransitionLogic/TL_TemplateTree.TL_TemplateTree"))
```

<a id="sym-849926"></a>

## UAvaTransitionEditorSettings::LoadDefaultTemplateEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Settings/AvaTransitionEditorSettings.cpp, строка 14 · function

```
UAvaTransitionTreeEditorData * UAvaTransitionEditorSettings::LoadDefaultTemplateEditorData() const
```

AST · строки 14–21

```
16 Если (UAvaTransitionTree* TemplateTree = DefaultTemplate.LoadSynchronous())
18   Возвращает Cast<UAvaTransitionTreeEditorData>(TemplateTree->EditorData)
20 Возвращает nullptr
```

<a id="sym-849927"></a>

## UAvaTransitionEditorSettings::ToggleCreateTransitionLogicDefaultScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Settings/AvaTransitionEditorSettings.cpp, строка 23 · function

```
void UAvaTransitionEditorSettings::ToggleCreateTransitionLogicDefaultScene()
```

AST · строки 23–26

```
25 Записывает в bCreateTransitionLogicDefaultScene значение !bCreateTransitionLogicDefaultScene
```

<a id="sym-849928"></a>

## FAvaTransitionEditorStyle::FAvaTransitionEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionEditorStyle.cpp, строка 18 · function

```
FAvaTransitionEditorStyle::FAvaTransitionEditorStyle()
```

AST · строки 18–56

```
19 Инициализирует — : FSlateStyleSet(TEXT("AvaTransitionEditor"))
21 Записывает в ParentStyleName значение FStateTreeEditorStyle::Get().GetStyleSetName()
23 Объявляет — const FVector2f Icon16(16.f);
24 Объявляет — const FVector2f Icon20(20.f);
25 Объявляет — const FVector2f Icon64(64.f);
27 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
28 Вызывает check(Plugin.IsValid())
30 Записывает в ContentRootDir значение FPaths::EngineContentDir() / TEXT("Editor/Slate")
31 Записывает в CoreContentRootDir значение FPaths::EngineContentDir() / TEXT("Slate")
34 Вызывает Set("ClassIcon.AvaTransitionTree" , new IMAGE_BRUSH("Icons/AssetIcons/BehaviorTree_16x", Icon16))
35 Вызывает Set("ClassThumbnail.AvaTransitionTree", new IMAGE_BRUSH("Icons/AssetIcons/BehaviorTree_64x", Icon64))
37 Вызывает Set("Throbber.CircleChunk", new CORE_IMAGE_BRUSH("Common/Throbber_Piece", FVector2f(1.5f)))
40 Вызывает Set("AvaTransitionEditor.AddSiblingState" , new CORE_IMAGE_BRUSH_SVG("Starship/Common/plus" , Icon20))
41 Вызывает Set("AvaTransitionEditor.AddChildState" , new CORE_IMAGE_BRUSH_SVG("Starship/Common/plus" , Icon20))
42 Вызывает Set("AvaTransitionEditor.ImportTransitionTree" , new CORE_IMAGE_BRUSH_SVG("Starship/Common/import_20", Icon20))
43 Вызывает Set("AvaTransitionEditor.ReimportTransitionTree", new CORE_IMAGE_BRUSH_SVG("Starship/Common/import_20", Icon20))
44 Вызывает Set("AvaTransitionEditor.ExportTransitionTree" , new CORE_IMAGE_BRUSH_SVG("Starship/Common/export_20", Icon20))
45 Вызывает Set("AvaTransitionEditor.ToggleDebug" , new IMAGE_BRUSH_SVG("Starship/Common/Debug" , Icon20))
47 Вызывает Set("DebugIndicatorBorder", new BOX_BRUSH("Images/NamespaceBorder", FMargin(0.25f)))
49 Объявляет — FLinearColor OperandBoxColor = FStyleColors::AccentGreen.GetSpecifiedColor().Desaturate(0.3f);
50 Записывает в OperandBoxColor.A значение 1.f
51 Вызывает Set("OperandBox", new FSlateRoundedBoxBrush(OperandBoxColor, 4.0f))
53 Вызывает SetupFonts()
55 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-849929"></a>

## FAvaTransitionEditorStyle::~FAvaTransitionEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionEditorStyle.cpp, строка 58 · function

```
FAvaTransitionEditorStyle::~FAvaTransitionEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-849930"></a>

## FAvaTransitionEditorStyle::LerpColorSRGB

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionEditorStyle.cpp, строка 63 · function

```
FLinearColor FAvaTransitionEditorStyle::LerpColorSRGB(const FLinearColor & InA,const FLinearColor & InB,float InAlpha)
```

AST · строки 63–73

```
65 Объявляет — const FColor A = InA.ToFColorSRGB();
66 Объявляет — const FColor B = InB.ToFColorSRGB();
68 Возвращает FLinearColor(FColor( static_cast<uint8>(FMath::RoundToInt(static_cast<float>(A.R) * (1.f - InAlpha) + static_cast<float>(B.R) * InAlpha)), static_cast<uint8>(FMath::RoundToInt(static_cast<float>(A.G) * (1.f - InAlpha) + static_cast<float>(B.G) * InAlpha)), static_cast<uint8>(FMath::RoundToInt(static_cast<float>(A.B) * (1.f - InAlpha) + static_cast<float>(B.B) * InAlpha)), static_cast<uint8>(FMath::RoundToInt(static_cast<float>(A.A) * (1.f - InAlpha) + static_cast<float>(B.A) * InAlpha))))
```

<a id="sym-849931"></a>

## FAvaTransitionEditorStyle::ParseIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionEditorStyle.cpp, строка 75 · function

```
FSlateIcon FAvaTransitionEditorStyle::ParseIcon(FName InIconName)
```

AST · строки 75–106

```
77 Объявляет — FString IconPath = InIconName.ToString();
79 Объявляет — constexpr int32 NumOfIconPathNames = 4;
81 Объявляет — FName IconPathNames[NumOfIconPathNames] = { NAME_None, // StyleSetName NAME_None, // StyleName NAME_None, // SmallStyleName NAME_None // StatusOverlayStyleName };
88 Объявляет — int32 NameIndex = 0;
89 Цикл с условием — while (!IconPath.IsEmpty() && NameIndex < NumOfIconPathNames)
91   Объявляет — FString Left;
92   Объявляет — FString Right;
94   Если (!IconPath.Split(TEXT("|"), &Left, &Right))
96     Записывает в Left значение IconPath
99   Записывает в IconPathNames[NameIndex] значение FName(*Left)
101   Операция — NameIndex++
102   Записывает в IconPath значение Right
105 Возвращает FSlateIcon(IconPathNames[0], IconPathNames[1], IconPathNames[2], IconPathNames[3])
```

<a id="sym-849932"></a>

## FAvaTransitionEditorStyle::SetupFonts

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionEditorStyle.cpp, строка 108 · function

```
void FAvaTransitionEditorStyle::SetupFonts()
```

AST · строки 108–127

```
110 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
112 Объявляет — const FTextBlockStyle TitleText = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 12));
115 Вызывает Set("StateTree.State.Title", FTextBlockStyle(TitleText) .SetColorAndOpacity(FLinearColor(FColor(230, 230, 230, 205))))
118 Вызывает Set("StateTree.State.Title.Bold", FTextBlockStyle(TitleText) .SetColorAndOpacity(FLinearColor(FColor(230, 230, 230, 230))))
121 Вызывает Set("StateTree.State.Title.Subdued", FTextBlockStyle(TitleText) .SetColorAndOpacity(FLinearColor(FColor(230, 230, 230, 180))))
124 Вызывает Set("StateTree.State.Operand", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) .SetFontSize(10))
```

<a id="sym-849933"></a>

## FAvaTransitionEditorStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionEditorStyle.h, строка 12 · function

```
FAvaTransitionEditorStyle & FAvaTransitionEditorStyle::Get()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FAvaTransitionEditorStyle Instance;
15 Возвращает Instance
```

<a id="sym-849934"></a>

## FAvaTransitionEditorStyle::FAvaTransitionEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionEditorStyle.h, строка 18 · prototype

```
FAvaTransitionEditorStyle::FAvaTransitionEditorStyle()
```

[Разбор связанной реализации](symbols-0850.md#sym-849928)

<a id="sym-849935"></a>

## FAvaTransitionEditorStyle::LerpColorSRGB

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionEditorStyle.h, строка 21 · prototype

```
FLinearColor FAvaTransitionEditorStyle::LerpColorSRGB(const FLinearColor & InA,const FLinearColor & InB,float InAlpha)
```

[Разбор связанной реализации](symbols-0850.md#sym-849930)

<a id="sym-849936"></a>

## FAvaTransitionEditorStyle::ParseIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionEditorStyle.h, строка 23 · prototype

```
FSlateIcon FAvaTransitionEditorStyle::ParseIcon(FName InIconName)
```

[Разбор связанной реализации](symbols-0850.md#sym-849931)

<a id="sym-849937"></a>

## FAvaTransitionEditorStyle::SetupFonts

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionEditorStyle.h, строка 26 · prototype

```
void FAvaTransitionEditorStyle::SetupFonts()
```

[Разбор связанной реализации](symbols-0850.md#sym-849932)

<a id="sym-849938"></a>

## FAvaTransitionTextStyleDecorator::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionTextStyling.cpp, строка 7 · function

```
TSharedRef<FAvaTransitionTextStyleDecorator> FAvaTransitionTextStyleDecorator::Create(FString InName,const FTextBlockStyle & InTextStyle)
```

AST · строки 7–13

```
9 Объявляет — TSharedRef<FAvaTransitionTextStyleDecorator> TextStyleDecorator = MakeShared<FAvaTransitionTextStyleDecorator>();
10 Записывает в TextStyleDecorator->DecoratorName значение MoveTemp(InName)
11 Записывает в TextStyleDecorator->TextStyle значение InTextStyle
12 Возвращает TextStyleDecorator
```

<a id="sym-849939"></a>

## FAvaTransitionTextStyleDecorator::Supports

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionTextStyling.cpp, строка 15 · function

```
bool FAvaTransitionTextStyleDecorator::Supports(const FTextRunParseResults & InRunInfo,const FString & InText) const
```

Результат определяет оператор == для левого операнда InRunInfo.Name и правого операнда DecoratorName.

AST · строки 15–18

```
17 Возвращает InRunInfo.Name == DecoratorName
```

<a id="sym-849940"></a>

## FAvaTransitionTextStyleDecorator::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionTextStyling.cpp, строка 20 · function

```
TSharedRef<ISlateRun> FAvaTransitionTextStyleDecorator::Create(const TSharedRef<class FTextLayout> & InTextLayout,const FTextRunParseResults & InRunParseResult,const FString & InOriginalText,const TSharedRef<FString> & InModelText,const ISlateStyle * InStyle)
```

AST · строки 20–63

```
22 Объявляет — FRunInfo RunInfo(InRunParseResult.Name);
23 Перебор — for (const TPair<FString, FTextRange>& Pair : InRunParseResult.MetaData)
25   Вызывает RunInfo.MetaData.Add(Pair.Key, InOriginalText.Mid(Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
28 Объявляет — FString Run;
29 Если (!InRunParseResult.ContentRange.IsEmpty())
31   Записывает в Run значение InOriginalText.Mid(InRunParseResult.ContentRange.BeginIndex, InRunParseResult.ContentRange.Len())
33 Иначе
36   Записывает в Run значение InOriginalText.Mid(InRunParseResult.OriginalRange.BeginIndex, InRunParseResult.OriginalRange.Len())
40 Объявляет — int32 TagStartIndex = INDEX_NONE;
41 Цикл — for (int32 Index = 0; Index < Run.Len(); Index++)
43   Если (TagStartIndex == INDEX_NONE)
45     Если (Run[Index] == TEXT('<'))
47       Записывает в TagStartIndex значение Index
50   Иначе
52     Если (Run[Index] == TEXT('>'))
54       Вызывает Run.RemoveAt(TagStartIndex, Index - TagStartIndex + 1)
55       Записывает в Index значение TagStartIndex
56       Записывает в TagStartIndex значение INDEX_NONE
61 Вызывает InModelText->Append(Run)
62 Возвращает FSlateTextRun::Create(RunInfo, InModelText, TextStyle)
```

<a id="sym-849941"></a>

## FAvaTransitionTextStyleDecorator::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionTextStyling.h, строка 17 · prototype

```
TSharedRef<FAvaTransitionTextStyleDecorator> FAvaTransitionTextStyleDecorator::Create(FString InName,const FTextBlockStyle & InTextStyle)
```

[Разбор связанной реализации](symbols-0850.md#sym-849938)

<a id="sym-849942"></a>

## FAvaTransitionTextStyleDecorator::Supports

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionTextStyling.h, строка 20 · prototype

```
bool FAvaTransitionTextStyleDecorator::Supports(const FTextRunParseResults & InRunInfo,const FString & InText) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849939)

Комментарий исходника

```
~ Begin ITextDecorator
```

<a id="sym-849943"></a>

## FAvaTransitionTextStyleDecorator::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionTextStyling.h, строка 21 · prototype

```
TSharedRef<ISlateRun> FAvaTransitionTextStyleDecorator::Create(const TSharedRef<FTextLayout> & InTextLayout,const FTextRunParseResults & InRunParseResult,const FString & InOriginalText,const TSharedRef<FString> & InModelText,const ISlateStyle * InStyle)
```

[Разбор связанной реализации](symbols-0850.md#sym-849940)

<a id="sym-849944"></a>

## FAvaTransitionWidgetStyling::CreateOperandWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionWidgetStyling.cpp, строка 12 · function

```
FSlateWidgetRun::FWidgetRunInfo FAvaTransitionWidgetStyling::CreateOperandWidget(const FTextRunInfo & InRunInfo,const ISlateStyle * InStyle)
```

AST · строки 12–42

```
14 Объявляет — FSlateColor BackgroundColor(FStyleColors::AccentGreen);
15 Если (const FString* ColorString = InRunInfo.MetaData.Find(TEXT("color")))
17   Записывает в BackgroundColor значение FAppStyle::GetSlateColor(**ColorString)
20 Объявляет — const FTextBlockStyle& OperandStyle = FAvaTransitionEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.State.Operand");
21 Объявляет — const FTextBlockStyle& TitleStyle = FAvaTransitionEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.State.Title");
23 Объявляет — constexpr int32 VPadding = 2;
25 Объявляет — TSharedRef<SWidget> Widget = SNew(SBorder) .BorderImage(FAvaTransitionEditorStyle::Get().GetBrush("OperandBox")) .BorderBackgroundColor(BackgroundColor) .Padding(3, VPadding) [ SNew(STextBlock) .Text(InRunInfo.Content) .TextStyle(&OperandStyle) .ColorAndOpacity(FLinearColor::White) ];
36 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
37 Объявляет — int16 Baseline = FontMeasure->GetBaseline(OperandStyle.Font);
38 Объявляет — int16 TitleBaseline = FontMeasure->GetBaseline(TitleStyle.Font);
41 Возвращает FSlateWidgetRun::FWidgetRunInfo(Widget, (TitleBaseline - Baseline) - VPadding)
```

<a id="sym-849945"></a>

## FAvaTransitionWidgetStyling::CreateOperandWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Styling/AvaTransitionWidgetStyling.h, строка 12 · prototype

```
FSlateWidgetRun::FWidgetRunInfo FAvaTransitionWidgetStyling::CreateOperandWidget(const FTextRunInfo & InRunInfo,const ISlateStyle * InStyle)
```

[Разбор связанной реализации](symbols-0850.md#sym-849944)

<a id="sym-849946"></a>

## FAvaTransitionCompilerResultsTabFactory::FAvaTransitionCompilerResultsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionCompilerResultsTabFactory.cpp, строка 12 · function

```
FAvaTransitionCompilerResultsTabFactory::FAvaTransitionCompilerResultsTabFactory(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

AST · строки 12–21

```
13 Инициализирует — : FAvaTransitionTabFactory(TabId, InEditor)
15 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "MessageLog.TabIcon")
16 Записывает в TabLabel значение LOCTEXT("TabLabel", "Compiler Results")
17 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenuTooltip", "Compiler Results")
18 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenuDescription", "Compiler Results")
19 Записывает в bIsSingleton значение true
20 Записывает в ReadOnlyBehavior значение ETabReadOnlyBehavior::Hidden
```

<a id="sym-849947"></a>

## FAvaTransitionCompilerResultsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionCompilerResultsTabFactory.cpp, строка 23 · function

```
TSharedRef<SWidget> FAvaTransitionCompilerResultsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 23–38

```
25 Объявляет — TSharedPtr<FAvaTransitionEditor> Editor = GetEditor();
26 Если (!ensure(Editor.IsValid()))
28   Возвращает SNullWidget::NullWidget
31 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = Editor->GetEditorViewModel();
32 Если (!ensure(EditorViewModel.IsValid()))
34   Возвращает SNullWidget::NullWidget
37 Возвращает EditorViewModel->GetCompiler().CreateCompilerResultsWidget()
```

<a id="sym-849948"></a>

## FAvaTransitionCompilerResultsTabFactory::FAvaTransitionCompilerResultsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionCompilerResultsTabFactory.h, строка 12 · prototype

```
FAvaTransitionCompilerResultsTabFactory::FAvaTransitionCompilerResultsTabFactory(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0850.md#sym-849946)

<a id="sym-849949"></a>

## FAvaTransitionCompilerResultsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionCompilerResultsTabFactory.h, строка 15 · prototype

```
TSharedRef<SWidget> FAvaTransitionCompilerResultsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849947)

Комментарий исходника

```
~ Begin FWorkflowTabFactory
```

<a id="sym-849950"></a>

## FAvaTransitionParameterTabFactory::FAvaTransitionParameterTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionParameterTabFactory.cpp, строка 13 · function

```
FAvaTransitionParameterTabFactory::FAvaTransitionParameterTabFactory(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

AST · строки 13–22

```
14 Инициализирует — : FAvaTransitionTabFactory(TabId, InEditor)
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
17 Записывает в TabLabel значение LOCTEXT("TabLabel", "Parameters")
18 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenuTooltip", "State Tree Parameters")
19 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenuDescription", "State Tree Parameters")
20 Записывает в bIsSingleton значение true
21 Записывает в ReadOnlyBehavior значение ETabReadOnlyBehavior::Custom
```

<a id="sym-849951"></a>

## FAvaTransitionParameterTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionParameterTabFactory.cpp, строка 24 · function

```
TSharedRef<SWidget> FAvaTransitionParameterTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–39

```
26 Объявляет — TSharedPtr<FAvaTransitionEditor> Editor = GetEditor();
27 Если (!ensure(Editor.IsValid()))
29   Возвращает SNullWidget::NullWidget
32 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = Editor->GetEditorViewModel();
33 Если (!ensure(EditorViewModel.IsValid()))
35   Возвращает SNullWidget::NullWidget
38 Возвращает SNew(SAvaTransitionParameterDetails, EditorViewModel.ToSharedRef())
```

<a id="sym-849952"></a>

## FAvaTransitionParameterTabFactory::FAvaTransitionParameterTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionParameterTabFactory.h, строка 12 · prototype

```
FAvaTransitionParameterTabFactory::FAvaTransitionParameterTabFactory(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0850.md#sym-849950)

<a id="sym-849953"></a>

## FAvaTransitionParameterTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionParameterTabFactory.h, строка 15 · prototype

```
TSharedRef<SWidget> FAvaTransitionParameterTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849951)

Комментарий исходника

```
~ Begin FWorkflowTabFactory
```

<a id="sym-849954"></a>

## FAvaTransitionSelectionDetailsTabFactory::FAvaTransitionSelectionDetailsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionSelectionDetailsTabFactory.cpp, строка 15 · function

```
FAvaTransitionSelectionDetailsTabFactory::FAvaTransitionSelectionDetailsTabFactory(const TSharedRef<FAvaTransitionEditor> & InEditor,EAvaTransitionEditorMode InEditorMode)
```

AST · строки 15–25

```
16 Инициализирует — : FAvaTransitionTabFactory(TabId, InEditor) , EditorMode(InEditorMode)
19 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
20 Записывает в TabLabel значение LOCTEXT("TabLabel", "Details")
21 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenuTooltip", "Details")
22 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenuDescription", "Details")
23 Записывает в bIsSingleton значение true
24 Записывает в ReadOnlyBehavior значение ETabReadOnlyBehavior::Custom
```

<a id="sym-849955"></a>

## FAvaTransitionSelectionDetailsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionSelectionDetailsTabFactory.cpp, строка 27 · function

```
TSharedRef<SWidget> FAvaTransitionSelectionDetailsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

AST · строки 27–44

```
29 Объявляет — TSharedPtr<FAvaTransitionEditor> Editor = GetEditor();
30 Если (!ensure(Editor.IsValid()))
32   Возвращает SNullWidget::NullWidget
35 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = Editor->GetEditorViewModel();
36 Если (!ensure(EditorViewModel.IsValid()))
38   Возвращает SNullWidget::NullWidget
41 Возвращает SNew(SAvaTransitionSelectionDetails, EditorViewModel->GetSelection()) .AdvancedView(EditorMode == EAvaTransitionEditorMode::Advanced) .ReadOnly(EditorViewModel->GetSharedData()->IsReadOnly())
```

<a id="sym-849956"></a>

## FAvaTransitionSelectionDetailsTabFactory::FAvaTransitionSelectionDetailsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionSelectionDetailsTabFactory.h, строка 14 · prototype

```
FAvaTransitionSelectionDetailsTabFactory::FAvaTransitionSelectionDetailsTabFactory(const TSharedRef<FAvaTransitionEditor> & InEditor,EAvaTransitionEditorMode InEditorMode)
```

[Разбор связанной реализации](symbols-0850.md#sym-849954)

<a id="sym-849957"></a>

## FAvaTransitionSelectionDetailsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionSelectionDetailsTabFactory.h, строка 17 · prototype

```
TSharedRef<SWidget> FAvaTransitionSelectionDetailsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849955)

Комментарий исходника

```
~ Begin FWorkflowTabFactory
```

<a id="sym-849958"></a>

## FAvaTransitionTabFactory::RegisterTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTabFactory.cpp, строка 5 · function

```
FTabSpawnerEntry & FAvaTransitionTabFactory::RegisterTabSpawner(TSharedRef<FTabManager> InTabManager,const FApplicationMode * InCurrentApplicationMode) const
```

Границы Ctags · строки 5–9

```
7 Возвращает FWorkflowTabFactory::RegisterTabSpawner(InTabManager, InCurrentApplicationMode) .SetReadOnlyBehavior(ReadOnlyBehavior)
```

<a id="sym-849959"></a>

## FAvaTransitionTabFactory::FAvaTransitionTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTabFactory.h, строка 12 · function

```
FAvaTransitionTabFactory::FAvaTransitionTabFactory(FName InTabId,const TSharedRef<FAvaTransitionEditor> & InEditor)
```

AST · строки 12–15

```
13 Инициализирует — : FWorkflowTabFactory(InTabId, InEditor)
14 Пустое тело функции.
```

<a id="sym-849960"></a>

## FAvaTransitionTabFactory::GetEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTabFactory.h, строка 17 · function

```
TSharedPtr<FAvaTransitionEditor> FAvaTransitionTabFactory::GetEditor() const
```

AST · строки 17–20

```
19 Возвращает StaticCastSharedPtr<FAvaTransitionEditor>(HostingApp.Pin())
```

<a id="sym-849961"></a>

## FAvaTransitionTabFactory::RegisterTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTabFactory.h, строка 24 · prototype

```
FTabSpawnerEntry & FAvaTransitionTabFactory::RegisterTabSpawner(TSharedRef<FTabManager> InTabManager,const FApplicationMode * InCurrentApplicationMode) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849958)

Комментарий исходника

```
~ Begin FWorkflowTabFactory
```

<a id="sym-849962"></a>

## FAvaTransitionTreeDetailsTabFactory::FAvaTransitionTreeDetailsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTreeDetailsTabFactory.cpp, строка 12 · function

```
FAvaTransitionTreeDetailsTabFactory::FAvaTransitionTreeDetailsTabFactory(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

AST · строки 12–21

```
13 Инициализирует — : FAvaTransitionTabFactory(TabId, InEditor)
15 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
16 Записывает в TabLabel значение LOCTEXT("TabLabel", "State Tree")
17 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenuTooltip", "State Tree Details")
18 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenuDescription", "State Tree Details")
19 Записывает в bIsSingleton значение true
20 Записывает в ReadOnlyBehavior значение ETabReadOnlyBehavior::Custom
```

<a id="sym-849963"></a>

## FAvaTransitionTreeDetailsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTreeDetailsTabFactory.cpp, строка 23 · function

```
TSharedRef<SWidget> FAvaTransitionTreeDetailsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

AST · строки 23–38

```
25 Объявляет — TSharedPtr<FAvaTransitionEditor> Editor = GetEditor();
26 Если (!ensure(Editor.IsValid()))
28   Возвращает SNullWidget::NullWidget
31 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = Editor->GetEditorViewModel();
32 Если (!ensure(EditorViewModel.IsValid()))
34   Возвращает SNullWidget::NullWidget
37 Возвращает SNew(SAvaTransitionTreeDetails, EditorViewModel.ToSharedRef())
```

<a id="sym-849964"></a>

## FAvaTransitionTreeDetailsTabFactory::FAvaTransitionTreeDetailsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTreeDetailsTabFactory.h, строка 12 · prototype

```
FAvaTransitionTreeDetailsTabFactory::FAvaTransitionTreeDetailsTabFactory(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0850.md#sym-849962)

<a id="sym-849965"></a>

## FAvaTransitionTreeDetailsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTreeDetailsTabFactory.h, строка 15 · prototype

```
TSharedRef<SWidget> FAvaTransitionTreeDetailsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849963)

Комментарий исходника

```
~ Begin FWorkflowTabFactory
```

<a id="sym-849966"></a>

## FAvaTransitionTreeTabFactory::FAvaTransitionTreeTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTreeTabFactory.cpp, строка 14 · function

```
FAvaTransitionTreeTabFactory::FAvaTransitionTreeTabFactory(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

AST · строки 14–23

```
15 Инициализирует — : FAvaTransitionTabFactory(TabId, InEditor)
17 Записывает в TabIcon значение FSlateIconFinder::FindIconForClass(UAvaTransitionTree::StaticClass())
18 Записывает в TabLabel значение LOCTEXT("TabLabel", "Transition Tree")
19 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenuTooltip", "Motion Design Transition Tree")
20 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenuDescription", "Motion Design Transition Tree")
21 Записывает в bIsSingleton значение true
22 Записывает в ReadOnlyBehavior значение ETabReadOnlyBehavior::Custom
```

<a id="sym-849967"></a>

## FAvaTransitionTreeTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTreeTabFactory.cpp, строка 25 · function

```
TSharedRef<SWidget> FAvaTransitionTreeTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 25–40

```
27 Объявляет — TSharedPtr<FAvaTransitionEditor> Editor = GetEditor();
28 Если (!ensure(Editor.IsValid()))
30   Возвращает SNullWidget::NullWidget
33 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = Editor->GetEditorViewModel();
34 Если (!ensure(EditorViewModel.IsValid()))
36   Возвращает SNullWidget::NullWidget
39 Возвращает EditorViewModel->GetTreeWidget()
```

<a id="sym-849968"></a>

## FAvaTransitionTreeTabFactory::FAvaTransitionTreeTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTreeTabFactory.h, строка 12 · prototype

```
FAvaTransitionTreeTabFactory::FAvaTransitionTreeTabFactory(const TSharedRef<FAvaTransitionEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0850.md#sym-849966)

<a id="sym-849969"></a>

## FAvaTransitionTreeTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/TabFactories/AvaTransitionTreeTabFactory.h, строка 15 · prototype

```
TSharedRef<SWidget> FAvaTransitionTreeTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849967)

Комментарий исходника

```
~ Begin FWorkflowTabFactory
```

<a id="sym-849970"></a>

## FAvaTransitionContainerViewModel::FAvaTransitionContainerViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionContainerViewModel.cpp, строка 9 · function

```
FAvaTransitionContainerViewModel::FAvaTransitionContainerViewModel(UStateTreeState * InState)
```

AST · строки 9–12

```
10 Инициализирует — : StateWeak(InState)
11 Пустое тело функции.
```

<a id="sym-849971"></a>

## FAvaTransitionContainerViewModel::GetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionContainerViewModel.cpp, строка 14 · function

```
UStateTreeState * FAvaTransitionContainerViewModel::GetState() const
```

Возвращает результат StateWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает StateWeak.Get()
```

<a id="sym-849972"></a>

## FAvaTransitionContainerViewModel::GetEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionContainerViewModel.cpp, строка 19 · function

```
UAvaTransitionTreeEditorData * FAvaTransitionContainerViewModel::GetEditorData() const
```

AST · строки 19–26

```
21 Если (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = GetSharedData()->GetEditorViewModel())
23   Возвращает EditorViewModel->GetEditorData()
25 Возвращает nullptr
```

<a id="sym-849973"></a>

## FAvaTransitionContainerViewModel::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionContainerViewModel.cpp, строка 28 · function

```
bool FAvaTransitionContainerViewModel::IsValid() const
```

Возвращает результат StateWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает StateWeak.IsValid()
```

<a id="sym-849974"></a>

## FAvaTransitionContainerViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionContainerViewModel.h, строка 15 · prototype

```
FAvaTransitionContainerViewModel::UE_AVA_INHERITS(FAvaTransitionContainerViewModel,FAvaTransitionViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-849975"></a>

## FAvaTransitionContainerViewModel::GetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionContainerViewModel.h, строка 19 · prototype

```
UStateTreeState * FAvaTransitionContainerViewModel::GetState() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849971)

<a id="sym-849976"></a>

## FAvaTransitionContainerViewModel::GetEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionContainerViewModel.h, строка 21 · prototype

```
UAvaTransitionTreeEditorData * FAvaTransitionContainerViewModel::GetEditorData() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849972)

<a id="sym-849977"></a>

## FAvaTransitionContainerViewModel::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionContainerViewModel.h, строка 24 · prototype

```
bool FAvaTransitionContainerViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849973)

Комментарий исходника

```
~ Begin FAvaTransitionViewModel
```

<a id="sym-849978"></a>

## FAvaTransitionEditorViewModel::FAvaTransitionEditorViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 30 · function

```
FAvaTransitionEditorViewModel::FAvaTransitionEditorViewModel(UAvaTransitionTree * InTransitionTree,const TSharedPtr<FAvaTransitionEditor> & InEditor)
```

AST · строки 30–38

```
31 Инициализирует — : Toolbar(MakeShared<FAvaTransitionToolbar>(*this)) , ContextMenu(MakeShared<FAvaTransitionTreeContextMenu>(*this)) , TransitionTreeWeak(InTransitionTree) , EditorWeak(InEditor) , CommandList(MakeShared<FUICommandList>())
37 Вызывает Compiler.SetTransitionTree(InTransitionTree)
```

<a id="sym-849979"></a>

## FAvaTransitionEditorViewModel::~FAvaTransitionEditorViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 40 · function

```
FAvaTransitionEditorViewModel::~FAvaTransitionEditorViewModel()
```

Передаёт управление UnbindDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает UnbindDelegates()
```

<a id="sym-849980"></a>

## FAvaTransitionEditorViewModel::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 45 · function

```
void FAvaTransitionEditorViewModel::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 45–59

```
47 Записывает в Actions значение { MakeShared<FAvaTransitionTreeActions>(*this), MakeShared<FAvaTransitionStateActions>(*this), }
53 Вызывает InCommandList->Append(CommandList)
55 Перебор — for (const TSharedRef<FAvaTransitionActions>& Action : Actions)
57   Вызывает Action->BindCommands(CommandList)
```

<a id="sym-849981"></a>

## FAvaTransitionEditorViewModel::GetCompiler

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 61 · function

```
const FAvaTransitionCompiler & FAvaTransitionEditorViewModel::GetCompiler() const
```

Границы Ctags · строки 61–64

```
63 Возвращает Compiler
```

<a id="sym-849982"></a>

## FAvaTransitionEditorViewModel::CanCompile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 66 · function

```
bool FAvaTransitionEditorViewModel::CanCompile() const
```

AST · строки 66–75

```
68 Объявляет — UAvaTransitionTree* TransitionTree = GetTransitionTree();
70 Объявляет — bool bReadOnly = GetSharedData()->IsReadOnly();
72 Возвращает !bReadOnly && !GEditor->IsPlayingSessionInEditor() && TransitionTree
```

<a id="sym-849983"></a>

## FAvaTransitionEditorViewModel::Compile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 77 · function

```
void FAvaTransitionEditorViewModel::Compile()
```

AST · строки 77–84

```
79 Если (CanCompile())
81   Вызывает UpdateTree()
82   Вызывает Compiler.Compile(GetSharedData()->GetEditorMode())
```

<a id="sym-849984"></a>

## FAvaTransitionEditorViewModel::GetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 86 · function

```
UAvaTransitionTree * FAvaTransitionEditorViewModel::GetTransitionTree() const
```

Возвращает результат TransitionTreeWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает TransitionTreeWeak.Get()
```

<a id="sym-849985"></a>

## FAvaTransitionEditorViewModel::GetEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 91 · function

```
UAvaTransitionTreeEditorData * FAvaTransitionEditorViewModel::GetEditorData() const
```

Возвращает результат EditorDataWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает EditorDataWeak.Get()
```

<a id="sym-849986"></a>

## FAvaTransitionEditorViewModel::UpdateEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 96 · function

```
bool FAvaTransitionEditorViewModel::UpdateEditorData(bool bInCreateIfNotFound)
```

AST · строки 96–117

```
98 Объявляет — UAvaTransitionTree* TransitionTree = GetTransitionTree();
99 Если (!TransitionTree)
101   Возвращает false
104 Объявляет — bool bCreatedNewEditorData = false;
106 Объявляет — UAvaTransitionTreeEditorData* EditorData = Cast<UAvaTransitionTreeEditorData>(TransitionTree->EditorData);
107 Если (!EditorData && bInCreateIfNotFound)
109   Записывает в EditorData значение NewObject<UAvaTransitionTreeEditorData>(TransitionTree, NAME_None, RF_Transactional)
110   Вызывает EditorData->AddRootState()
111   Записывает в TransitionTree->EditorData значение EditorData
112   Записывает в bCreatedNewEditorData значение true
115 Записывает в EditorDataWeak значение EditorData
116 Возвращает bCreatedNewEditorData
```

<a id="sym-849987"></a>

## FAvaTransitionEditorViewModel::UpdateTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 119 · function

```
void FAvaTransitionEditorViewModel::UpdateTree()
```

Передаёт управление Compiler.UpdateTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает Compiler.UpdateTree()
```

<a id="sym-849988"></a>

## FAvaTransitionEditorViewModel::GetEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 124 · function

```
TSharedPtr<FAvaTransitionEditor> FAvaTransitionEditorViewModel::GetEditor() const
```

Возвращает результат EditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает EditorWeak.Pin()
```

<a id="sym-849989"></a>

## FAvaTransitionEditorViewModel::GetSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 129 · function

```
TSharedRef<FAvaTransitionSelection> FAvaTransitionEditorViewModel::GetSelection() const
```

AST · строки 129–132

```
131 Возвращает GetSharedData()->GetSelection()
```

<a id="sym-849990"></a>

## FAvaTransitionEditorViewModel::GetTreeWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 134 · function

```
TSharedRef<SWidget> FAvaTransitionEditorViewModel::GetTreeWidget()
```

AST · строки 134–168

```
136 Если (!TreeView.IsValid())
138   Записывает в TreeView значение SNew(SAvaTransitionTreeView, SharedThis(this))
141 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ Toolbar->GenerateTreeToolbarWidget() ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() .FillSize(1.f) [ TreeView.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() [ TreeView->GetVerticalScrollbar() ] ]
```

<a id="sym-849991"></a>

## FAvaTransitionEditorViewModel::OnInitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 170 · function

```
void FAvaTransitionEditorViewModel::OnInitialize()
```

AST · строки 170–193

```
172 Вызывает FAvaTransitionViewModel::OnInitialize()
174 Вызывает BindDelegates()
176 Если (UpdateEditorData(/*bCreateIfNotFound*/true))
178   Вызывает Compile()
181 Объявляет — TSharedRef<FAvaTransitionEditorViewModel> This = SharedThis(this);
183 Объявляет — TSharedRef<FAvaTransitionViewModelSharedData> ViewModelSharedData = GetSharedData();
185 Вызывает ViewModelSharedData->Initialize(This)
187 Если (TSharedPtr<FAvaTransitionEditor> Editor = GetEditor())
189   Вызывает ViewModelSharedData->SetReadOnly(Editor->IsReadOnly())
192 Вызывает UE::StateTree::Delegates::OnPostCompile.AddSP(This, &FAvaTransitionEditorViewModel::OnPostCompile)
```

<a id="sym-849992"></a>

## FAvaTransitionEditorViewModel::PostRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 195 · function

```
void FAvaTransitionEditorViewModel::PostRefresh()
```

AST · строки 195–203

```
197 Вызывает FAvaTransitionViewModel::PostRefresh()
199 Вызывает RefreshTreeView()
200 Вызывает UpdateTree()
202 Вызывает OnPostRefreshDelegate.Broadcast()
```

<a id="sym-849993"></a>

## FAvaTransitionEditorViewModel::RefreshTreeView

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 205 · function

```
void FAvaTransitionEditorViewModel::RefreshTreeView()
```

AST · строки 205–211

```
207 Если (TreeView.IsValid())
209   Вызывает TreeView->Refresh()
```

<a id="sym-849994"></a>

## FAvaTransitionEditorViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 213 · function

```
void FAvaTransitionEditorViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

AST · строки 213–227

```
215 Объявляет — UAvaTransitionTreeEditorData* EditorData = GetEditorData();
216 Если (!EditorData)
218   Завершает вызов без значения
221 Вызывает OutChildren.Reserve(EditorData->SubTrees.Num())
223 Перебор — for (UStateTreeState* State : EditorData->SubTrees)
225   Вызывает OutChildren.Add<FAvaTransitionStateViewModel>(State)
```

<a id="sym-849995"></a>

## FAvaTransitionEditorViewModel::PostRedo

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 229 · function

```
void FAvaTransitionEditorViewModel::PostRedo(bool bInSuccess)
```

AST · строки 229–233

```
231 Вызывает UpdateEditorData()
232 Вызывает Refresh()
```

<a id="sym-849996"></a>

## FAvaTransitionEditorViewModel::PostUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 235 · function

```
void FAvaTransitionEditorViewModel::PostUndo(bool bInSuccess)
```

AST · строки 235–239

```
237 Вызывает UpdateEditorData()
238 Вызывает Refresh()
```

<a id="sym-849997"></a>

## FAvaTransitionEditorViewModel::GetObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 241 · function

```
UObject * FAvaTransitionEditorViewModel::GetObject() const
```

Возвращает результат GetEditorData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает GetEditorData()
```

<a id="sym-849998"></a>

## FAvaTransitionEditorViewModel::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 246 · function

```
void FAvaTransitionEditorViewModel::BindDelegates()
```

AST · строки 246–260

```
248 Вызывает UnbindDelegates()
250 Если (UAvaTransitionTreeEditorData* EditorData = GetEditorData())
252   Вызывает EditorData->GetOnTreeRequestRefresh().AddSP(this, &FAvaTransitionEditorViewModel::Refresh)
255 Вызывает Compiler.GetCompilerResultsListing().OnMessageTokenClicked().AddSP(this, &FAvaTransitionEditorViewModel::OnMessageTokenClicked)
256 Вызывает Compiler.GetOnCompileFailed().BindSP(this, &FAvaTransitionEditorViewModel::OnCompileFailed)
258 Вызывает UE::StateTree::Delegates::OnIdentifierChanged.AddSP(this, &FAvaTransitionEditorViewModel::OnIdentifierChanged)
259 Вызывает UE::StateTree::Delegates::OnSchemaChanged.AddSP(this, &FAvaTransitionEditorViewModel::OnSchemaChanged)
```

<a id="sym-849999"></a>

## FAvaTransitionEditorViewModel::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 262 · function

```
void FAvaTransitionEditorViewModel::UnbindDelegates()
```

AST · строки 262–273

```
264 Если (UAvaTransitionTreeEditorData* EditorData = GetEditorData())
266   Вызывает EditorData->GetOnTreeRequestRefresh().RemoveAll(this)
269 Вызывает Compiler.GetCompilerResultsListing().OnMessageTokenClicked().RemoveAll(this)
271 Вызывает UE::StateTree::Delegates::OnIdentifierChanged.RemoveAll(this)
272 Вызывает UE::StateTree::Delegates::OnSchemaChanged.RemoveAll(this)
```

<a id="sym-850000"></a>

## FAvaTransitionEditorViewModel::OnPostCompile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 275 · function

```
void FAvaTransitionEditorViewModel::OnPostCompile(const UStateTree & InStateTree)
```

AST · строки 275–282

```
277 Если (&InStateTree == GetTransitionTree())
280   Вызывает Refresh()
```

