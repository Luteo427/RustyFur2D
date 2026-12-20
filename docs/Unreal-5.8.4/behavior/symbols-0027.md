# Записи 26001–27000

[По модулям](README.md) · [Предыдущий том](symbols-0026.md) · [Следующий том](symbols-0028.md)

<a id="sym-26001"></a>

## FSpriteGeometryEditingHelper::AddPolygonEdgeToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 117 · prototype

```
void FSpriteGeometryEditingHelper::AddPolygonEdgeToSelection(const int32 ShapeIndex,const int32 FirstVertexIndex)
```

[Разбор связанной реализации](symbols-0026.md#sym-25961)

<a id="sym-26002"></a>

## FSpriteGeometryEditingHelper::SetShowNormals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 119 · prototype

```
void FSpriteGeometryEditingHelper::SetShowNormals(bool bShouldShowNormals)
```

[Разбор связанной реализации](symbols-0026.md#sym-25962)

<a id="sym-26003"></a>

## FSpriteGeometryEditingHelper::ToggleShowNormals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 120 · prototype

```
void FSpriteGeometryEditingHelper::ToggleShowNormals()
```

[Разбор связанной реализации](symbols-0026.md#sym-25963)

<a id="sym-26004"></a>

## FSpriteGeometryEditingHelper::IsShowNormalsEnabled

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 121 · function

```
bool FSpriteGeometryEditingHelper::IsShowNormalsEnabled() const
```

AST · строки 121–121

```
121 Возвращает bShowNormals
```

<a id="sym-26005"></a>

## FSpriteGeometryEditingHelper::SetGeometryBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 124 · prototype

```
void FSpriteGeometryEditingHelper::SetGeometryBeingEdited(FSpriteGeometryCollection * NewGeometryBeingEdited,bool bInAllowCircles,bool bInAllowSubtractivePolygons)
```

[Разбор связанной реализации](symbols-0026.md#sym-25964)

Комментарий исходника

```
Changes the geometry being edited (clears the selection set in the process)
```

<a id="sym-26006"></a>

## FSpriteGeometryEditingHelper::GetGeometryBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 125 · prototype

```
FSpriteGeometryCollection * FSpriteGeometryEditingHelper::GetGeometryBeingEdited() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25965)

<a id="sym-26007"></a>

## FSpriteGeometryEditingHelper::AddNewCircleShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 128 · prototype

```
void FSpriteGeometryEditingHelper::AddNewCircleShape(const FVector2D & CircleLocation,float Radius)
```

[Разбор связанной реализации](symbols-0026.md#sym-25966)

Комментарий исходника

```
Adds a new circle shape and selects it
```

<a id="sym-26008"></a>

## FSpriteGeometryEditingHelper::CanAddCircleShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 129 · function

```
bool FSpriteGeometryEditingHelper::CanAddCircleShape() const
```

AST · строки 129–129

```
129 Возвращает bAllowCircles && (GeometryBeingEdited != nullptr)
```

<a id="sym-26009"></a>

## FSpriteGeometryEditingHelper::AddNewBoxShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 132 · prototype

```
void FSpriteGeometryEditingHelper::AddNewBoxShape(const FVector2D & BoxLocation,const FVector2D & BoxSize)
```

[Разбор связанной реализации](symbols-0026.md#sym-25967)

Комментарий исходника

```
Adds a new box shape and selects it
```

<a id="sym-26010"></a>

## FSpriteGeometryEditingHelper::CanAddBoxShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 133 · function

```
bool FSpriteGeometryEditingHelper::CanAddBoxShape() const
```

Результат определяет оператор != для левого операнда GeometryBeingEdited и правого операнда nullptr.

AST · строки 133–133

```
133 Возвращает GeometryBeingEdited != nullptr
```

<a id="sym-26011"></a>

## FSpriteGeometryEditingHelper::ResetAddPolygonMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 135 · prototype

```
void FSpriteGeometryEditingHelper::ResetAddPolygonMode()
```

[Разбор связанной реализации](symbols-0026.md#sym-25968)

<a id="sym-26012"></a>

## FSpriteGeometryEditingHelper::ToggleAddPolygonMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 136 · prototype

```
void FSpriteGeometryEditingHelper::ToggleAddPolygonMode()
```

[Разбор связанной реализации](symbols-0026.md#sym-25969)

<a id="sym-26013"></a>

## FSpriteGeometryEditingHelper::IsAddingPolygon

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 137 · function

```
bool FSpriteGeometryEditingHelper::IsAddingPolygon() const
```

AST · строки 137–137

```
137 Возвращает bIsAddingPolygon
```

<a id="sym-26014"></a>

## FSpriteGeometryEditingHelper::CanAddPolygon

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 138 · function

```
bool FSpriteGeometryEditingHelper::CanAddPolygon() const
```

Результат определяет оператор != для левого операнда GeometryBeingEdited и правого операнда nullptr.

AST · строки 138–138

```
138 Возвращает GeometryBeingEdited != nullptr
```

<a id="sym-26015"></a>

## FSpriteGeometryEditingHelper::CanAddSubtractivePolygon

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 139 · function

```
bool FSpriteGeometryEditingHelper::CanAddSubtractivePolygon() const
```

AST · строки 139–139

```
139 Возвращает CanAddPolygon() && bAllowSubtractivePolygons
```

<a id="sym-26016"></a>

## FSpriteGeometryEditingHelper::AbandonAddPolygonMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 140 · prototype

```
void FSpriteGeometryEditingHelper::AbandonAddPolygonMode()
```

[Разбор связанной реализации](symbols-0026.md#sym-25970)

<a id="sym-26017"></a>

## FSpriteGeometryEditingHelper::SnapAllVerticesToPixelGrid

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 142 · prototype

```
void FSpriteGeometryEditingHelper::SnapAllVerticesToPixelGrid()
```

[Разбор связанной реализации](symbols-0026.md#sym-25971)

<a id="sym-26018"></a>

## FSpriteGeometryEditingHelper::CanSnapVerticesToPixelGrid

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 143 · function

```
bool FSpriteGeometryEditingHelper::CanSnapVerticesToPixelGrid() const
```

Результат определяет оператор != для левого операнда GeometryBeingEdited и правого операнда nullptr.

AST · строки 143–143

```
143 Возвращает GeometryBeingEdited != nullptr
```

<a id="sym-26019"></a>

## FSpriteGeometryEditingHelper::HandleAddPolygonClick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 145 · prototype

```
void FSpriteGeometryEditingHelper::HandleAddPolygonClick(const FVector2D & TexturePoint,bool bWantsSubtractive,const FSceneView & View,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0026.md#sym-25972)

<a id="sym-26020"></a>

## FSpriteGeometryEditingHelper::DeleteLastVertexFromAddPolygonMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 147 · prototype

```
void FSpriteGeometryEditingHelper::DeleteLastVertexFromAddPolygonMode()
```

[Разбор связанной реализации](symbols-0026.md#sym-25973)

<a id="sym-26021"></a>

## FSpriteGeometryEditingHelper::IsEditingGeometry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 149 · function

```
bool FSpriteGeometryEditingHelper::IsEditingGeometry() const
```

Результат определяет оператор != для левого операнда GeometryBeingEdited и правого операнда nullptr.

AST · строки 149–152

```
151 Возвращает GeometryBeingEdited != nullptr
```

<a id="sym-26022"></a>

## FSpriteGeometryEditingHelper::ClosestPointOnLine

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 154 · prototype

```
bool FSpriteGeometryEditingHelper::ClosestPointOnLine(const FVector2D & Point,const FVector2D & LineStart,const FVector2D & LineEnd,FVector2D & OutClosestPoint)
```

[Разбор связанной реализации](symbols-0026.md#sym-25974)

<a id="sym-26023"></a>

## FSpriteGeometryEditingHelper::DeleteVertexInPolygonInternal

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 158 · prototype

```
bool FSpriteGeometryEditingHelper::DeleteVertexInPolygonInternal(FSpriteGeometryCollection & Geometry,const int32 ShapeIndex,const int32 VertexIndex)
```

[Разбор связанной реализации](symbols-0026.md#sym-25975)

Комментарий исходника

```
Be sure to call this with polygonIndex and VertexIndex in descending order
Returns true if the shape went to zero points and should be deleted itself
```

<a id="sym-26024"></a>

## FSpriteGeometryEditingHelper::GetGeometryChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 160 · function

```
FSpriteGeometryCollection & FSpriteGeometryEditingHelper::GetGeometryChecked()
```

Границы Ctags · строки 160–164

```
162 Вызывает check(GeometryBeingEdited)
163 Возвращает *GeometryBeingEdited
```

<a id="sym-26025"></a>

## FSpriteGeometryEditingHelper::TextureSpaceToScreenSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 167 · prototype

```
FVector2D FSpriteGeometryEditingHelper::TextureSpaceToScreenSpace(const FSceneView & View,const FVector2D & SourcePoint) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25976)

Комментарий исходника

```
@TODO: This is needed for the canvas pass, but most of that code should go into the PDI pass
```

<a id="sym-26026"></a>

## FPaperEditorViewportClient::FPaperEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.cpp, строка 14 · function

```
FPaperEditorViewportClient::FPaperEditorViewportClient(const TWeakPtr<SEditorViewport> & InEditorViewportWidget)
```

AST · строки 14–55

```
15 Инициализирует — : FEditorViewportClient(nullptr, nullptr, InEditorViewportWidget) , CheckerboardTexture(nullptr)
18 Записывает в ZoomPos значение FVector2D::ZeroVector
19 Записывает в ZoomAmount значение 1.0f
25 Объявляет — const bool XX = FMath::IsNearlyEqual(PaperAxisX.X, (FVector::FReal)1.0f);
26 Объявляет — const bool XY = FMath::IsNearlyEqual(PaperAxisX.Y, (FVector::FReal)1.0f);
27 Объявляет — const bool YY = FMath::IsNearlyEqual(PaperAxisY.Y, (FVector::FReal)1.0f);
28 Объявляет — const bool YZ = FMath::IsNearlyEqual(PaperAxisY.Z, (FVector::FReal)1.0f);
30 Объявляет — ELevelViewportType NewViewportType = LVT_OrthoXZ;
31 Если (XX && YY)
33   Записывает в NewViewportType значение LVT_OrthoXY
35 Иначе
35   Если (XX && YZ)
37     Записывает в NewViewportType значение LVT_OrthoXZ
39   Иначе
39     Если (XY && YZ)
41       Записывает в NewViewportType значение LVT_OrthoYZ
43     Иначе
47 Вызывает SetViewModes(VMI_Lit, VMI_Lit)
48 Вызывает SetViewportType(NewViewportType)
50 Записывает в bDeferZoomToSprite значение true
51 Записывает в bDeferZoomToSpriteIsInstant значение true
54 Вызывает SetInitialViewTransform(LVT_Perspective, -100.0f * PaperAxisZ, PaperAxisZ.Rotation(), DEFAULT_ORTHOZOOM)
```

<a id="sym-26027"></a>

## FPaperEditorViewportClient::~FPaperEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.cpp, строка 57 · function

```
FPaperEditorViewportClient::~FPaperEditorViewportClient()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-26028"></a>

## FPaperEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.cpp, строка 61 · function

```
FLinearColor FPaperEditorViewportClient::GetBackgroundColor() const
```

Возвращает результат FLinearColor с аргументами 0, 0, 127, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–65

```
64 Возвращает FLinearColor(0, 0, 127, 0)
```

<a id="sym-26029"></a>

## FPaperEditorViewportClient::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.cpp, строка 67 · function

```
void FPaperEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 67–86

```
71 Объявляет — FIntPoint Size = Viewport->GetSizeXY();
72 Если (bDeferZoomToSprite && (Size.X > 0) && (Size.Y > 0))
74   Объявляет — FBox BoundsToFocus = GetDesiredFocusBounds();
75   Если (ViewportType != LVT_Perspective)
77     Объявляет — TGuardValue<ELevelViewportType> SaveViewportType(ViewportType, LVT_Perspective);
78     Вызывает FocusViewportOnBox(BoundsToFocus, bDeferZoomToSpriteIsInstant)
81   Вызывает FocusViewportOnBox(BoundsToFocus, bDeferZoomToSpriteIsInstant)
82   Записывает в bDeferZoomToSprite значение false
85 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
```

<a id="sym-26030"></a>

## FPaperEditorViewportClient::DrawSelectionRectangles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.cpp, строка 88 · function

```
void FPaperEditorViewportClient::DrawSelectionRectangles(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 88–102

```
90 Цикл — for (auto RectangleIt = SelectionRectangles.CreateConstIterator(); RectangleIt; ++RectangleIt)
92   Объявляет — const FViewportSelectionRectangle& Rect = *RectangleIt;
94   Объявляет — const float X = (Rect.TopLeft.X - ZoomPos.X) * ZoomAmount;
95   Объявляет — const float Y = (Rect.TopLeft.Y - ZoomPos.Y) * ZoomAmount;
96   Объявляет — const float W = Rect.Dimensions.X * ZoomAmount;
97   Объявляет — const float H = Rect.Dimensions.Y * ZoomAmount;
98   Объявляет — const bool bAlphaBlend = true;
100   Вызывает Canvas->DrawTile(X, Y, W, H, 0, 0, 1, 1, Rect.Color, GWhiteTexture, bAlphaBlend)
```

<a id="sym-26031"></a>

## FPaperEditorViewportClient::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.cpp, строка 104 · function

```
void FPaperEditorViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 104–109

```
106 Вызывает FEditorViewportClient::AddReferencedObjects(Collector)
108 Вызывает Collector.AddReferencedObject(CheckerboardTexture)
```

<a id="sym-26032"></a>

## FPaperEditorViewportClient::RequestFocusOnSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.cpp, строка 112 · function

```
void FPaperEditorViewportClient::RequestFocusOnSelection(bool bInstant)
```

AST · строки 112–116

```
114 Записывает в bDeferZoomToSprite значение true
115 Записывает в bDeferZoomToSpriteIsInstant значение bInstant
```

<a id="sym-26033"></a>

## FPaperEditorViewportClient::ModifyCheckerboardTextureColors

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.cpp, строка 118 · function

```
void FPaperEditorViewportClient::ModifyCheckerboardTextureColors()
```

AST · строки 118–126

```
120 Объявляет — const FColor ColorOne = FColor(128, 128, 128);
121 Объявляет — const FColor ColorTwo = FColor(64, 64, 64);
122 Объявляет — const int32 CheckerSize = 32;
124 Вызывает DestroyCheckerboardTexture()
125 Вызывает SetupCheckerboardTexture(ColorOne, ColorTwo, CheckerSize)
```

<a id="sym-26034"></a>

## FPaperEditorViewportClient::SetupCheckerboardTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.cpp, строка 128 · function

```
void FPaperEditorViewportClient::SetupCheckerboardTexture(const FColor & ColorOne,const FColor & ColorTwo,int32 CheckerSize)
```

AST · строки 128–134

```
130 Если (CheckerboardTexture == nullptr)
132   Записывает в CheckerboardTexture значение FImageUtils::CreateCheckerboardTexture(ColorOne, ColorTwo, CheckerSize)
```

<a id="sym-26035"></a>

## FPaperEditorViewportClient::DestroyCheckerboardTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.cpp, строка 136 · function

```
void FPaperEditorViewportClient::DestroyCheckerboardTexture()
```

AST · строки 136–147

```
138 Если (CheckerboardTexture)
140   Если (CheckerboardTexture->GetResource())
142     Вызывает CheckerboardTexture->ReleaseResource()
144   Вызывает CheckerboardTexture->MarkAsGarbage()
145   Записывает в CheckerboardTexture значение nullptr
```

<a id="sym-26036"></a>

## FPaperEditorViewportClient::FPaperEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 23 · prototype

```
FPaperEditorViewportClient::FPaperEditorViewportClient(const TWeakPtr<class SEditorViewport> & InEditorViewportWidget=nullptr)
```

[Разбор связанной реализации](symbols-0027.md#sym-26026)

Комментарий исходника

```
Constructor
```

<a id="sym-26037"></a>

## FPaperEditorViewportClient::~FPaperEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 24 · prototype

```
FPaperEditorViewportClient::~FPaperEditorViewportClient()
```

[Разбор связанной реализации](symbols-0027.md#sym-26027)

<a id="sym-26038"></a>

## FPaperEditorViewportClient::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 27 · prototype

```
void FPaperEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0027.md#sym-26029)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-26039"></a>

## FPaperEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 31 · prototype

```
FLinearColor FPaperEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26028)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-26040"></a>

## FPaperEditorViewportClient::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 35 · prototype

```
void FPaperEditorViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0027.md#sym-26031)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-26041"></a>

## FPaperEditorViewportClient::RequestFocusOnSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 39 · prototype

```
void FPaperEditorViewportClient::RequestFocusOnSelection(bool bInstant)
```

[Разбор связанной реализации](symbols-0027.md#sym-26032)

Комментарий исходника

```
Called to request a focus on the current selection
```

<a id="sym-26042"></a>

## FPaperEditorViewportClient::ModifyCheckerboardTextureColors

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 42 · prototype

```
void FPaperEditorViewportClient::ModifyCheckerboardTextureColors()
```

[Разбор связанной реализации](symbols-0027.md#sym-26033)

Комментарий исходника

```
Modifies the checkerboard texture's data
```

<a id="sym-26043"></a>

## FPaperEditorViewportClient::SetZoomPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 44 · function

```
void FPaperEditorViewportClient::SetZoomPos(FVector2D InNewPos,float InNewZoom)
```

AST · строки 44–48

```
46 Записывает в ZoomPos значение InNewPos
47 Записывает в ZoomAmount значение InNewZoom
```

<a id="sym-26044"></a>

## FPaperEditorViewportClient::SetupCheckerboardTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 54 · prototype

```
void FPaperEditorViewportClient::SetupCheckerboardTexture(const FColor & ColorOne,const FColor & ColorTwo,int32 CheckerSize)
```

[Разбор связанной реализации](symbols-0027.md#sym-26034)

Комментарий исходника

```
Initialize the checkerboard texture for the texture preview, if necessary
```

<a id="sym-26045"></a>

## FPaperEditorViewportClient::DestroyCheckerboardTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 57 · prototype

```
void FPaperEditorViewportClient::DestroyCheckerboardTexture()
```

[Разбор связанной реализации](symbols-0027.md#sym-26035)

Комментарий исходника

```
Destroy the checkerboard texture if one exists
```

<a id="sym-26046"></a>

## FPaperEditorViewportClient::DrawSelectionRectangles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 60 · prototype

```
void FPaperEditorViewportClient::DrawSelectionRectangles(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0027.md#sym-26030)

<a id="sym-26047"></a>

## FPaperEditorViewportClient::GetDesiredFocusBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorViewportClient.h, строка 62 · function

```
FBox FPaperEditorViewportClient::GetDesiredFocusBounds() const
```

Возвращает результат FBox с аргументами ForceInitToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FBox(ForceInitToZero)
```

<a id="sym-26048"></a>

## UPaperFlipbookActorFactory::UPaperFlipbookActorFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookActorFactory.cpp, строка 14 · function

```
UPaperFlipbookActorFactory::UPaperFlipbookActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в DisplayName значение NSLOCTEXT("Paper2D", "PaperFlipbookFactoryDisplayName", "Add Animated Sprite")
18 Записывает в NewActorClass значение APaperFlipbookActor::StaticClass()
```

<a id="sym-26049"></a>

## UPaperFlipbookActorFactory::PostSpawnActor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookActorFactory.cpp, строка 21 · function

```
void UPaperFlipbookActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 21–35

```
23 Вызывает Super::PostSpawnActor(Asset, NewActor)
25 Если (UPaperFlipbook* Flipbook = Cast<UPaperFlipbook>(Asset))
27   Объявляет — APaperFlipbookActor* TypedActor = CastChecked<APaperFlipbookActor>(NewActor);
28   Объявляет — UPaperFlipbookComponent* RenderComponent = TypedActor->GetRenderComponent();
29   Вызывает check(RenderComponent)
31   Вызывает RenderComponent->UnregisterComponent()
32   Вызывает RenderComponent->SetFlipbook(Flipbook)
33   Вызывает RenderComponent->RegisterComponent()
```

<a id="sym-26050"></a>

## UPaperFlipbookActorFactory::CanCreateActorFrom

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookActorFactory.cpp, строка 37 · function

```
bool UPaperFlipbookActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 37–48

```
39 Если (AssetData.IsValid() && AssetData.IsInstanceOf(UPaperFlipbook::StaticClass()))
41   Возвращает true
43 Иначе
45   Записывает в OutErrorMsg значение NSLOCTEXT("Paper2D", "CanCreateActorFrom_NoFlipbook", "No flipbook was specified.")
46   Возвращает false
```

<a id="sym-26051"></a>

## FPaperFlipbookAssetBroker::GetSupportedAssetClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookAssetBroker.h, строка 15 · function

```
UClass * FPaperFlipbookAssetBroker::GetSupportedAssetClass()
```

Возвращает результат UPaperFlipbook::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UPaperFlipbook::StaticClass()
```

<a id="sym-26052"></a>

## FPaperFlipbookAssetBroker::AssignAssetToComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookAssetBroker.h, строка 20 · function

```
bool FPaperFlipbookAssetBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

AST · строки 20–34

```
22 Если (UPaperFlipbookComponent* RenderComp = Cast<UPaperFlipbookComponent>(InComponent))
24   Объявляет — UPaperFlipbook* Flipbook = Cast<UPaperFlipbook>(InAsset);
26   Если ((Flipbook != nullptr) || (InAsset == nullptr))
28     Вызывает RenderComp->SetFlipbook(Flipbook)
29     Возвращает true
33 Возвращает false
```

<a id="sym-26053"></a>

## FPaperFlipbookAssetBroker::GetAssetFromComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookAssetBroker.h, строка 36 · function

```
UObject * FPaperFlipbookAssetBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

AST · строки 36–43

```
38 Если (UPaperFlipbookComponent* RenderComp = Cast<UPaperFlipbookComponent>(InComponent))
40   Возвращает RenderComp->GetFlipbook()
42 Возвращает nullptr
```

<a id="sym-26054"></a>

## UPaperFlipbookFactory::UPaperFlipbookFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookFactory.cpp, строка 12 · function

```
UPaperFlipbookFactory::UPaperFlipbookFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
17 Записывает в SupportedClass значение UPaperFlipbook::StaticClass()
```

<a id="sym-26055"></a>

## UPaperFlipbookFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookFactory.cpp, строка 20 · function

```
UObject * UPaperFlipbookFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–28

```
22 Объявляет — UPaperFlipbook* NewFlipbook = NewObject<UPaperFlipbook>(InParent, Class, Name, Flags | RF_Transactional);
24 Объявляет — FScopedFlipbookMutator EditLock(NewFlipbook);
25 Записывает в EditLock.KeyFrames значение KeyFrames
27 Возвращает NewFlipbook
```

<a id="sym-26056"></a>

## FPaperFlipbookHelpers::GetCleanerSpriteName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookHelpers.cpp, строка 10 · function

```
FString FPaperFlipbookHelpers::GetCleanerSpriteName(const FString & Name)
```

AST · строки 10–33

```
12 Объявляет — int32 LastCharacter = Name.Len() - 1;
15 Если (Name.Right(7) == TEXT("_Sprite"))
17   Записывает в LastCharacter значение Name.Len() - 7
20 Цикл с условием — while (LastCharacter >= 0 && FChar::IsPunct(Name[LastCharacter]))
22   Операция — LastCharacter--
25 Если (LastCharacter > 0)
27   Возвращает Name.Left(LastCharacter + 1)
29 Иначе
31   Возвращает Name
```

<a id="sym-26057"></a>

## FPaperFlipbookHelpers::ExtractSpriteNumber

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookHelpers.cpp, строка 35 · function

```
bool FPaperFlipbookHelpers::ExtractSpriteNumber(const FString & String,FString & BareString,int32 & Number)
```

AST · строки 35–87

```
37 Объявляет — bool bExtracted = false;
39 Объявляет — int32 LastCharacter = String.Len() - 1;
40 Если (LastCharacter >= 0)
43   Цикл с условием — while (LastCharacter >= 0 && !FChar::IsDigit(String[LastCharacter]))
45     Операция — LastCharacter--
49   Если (LastCharacter >= 0)
51     Цикл с условием — while (LastCharacter > 0 && FChar::IsDigit(String[LastCharacter - 1]))
53       Операция — LastCharacter--
56     Если (LastCharacter >= 0)
58       Объявляет — const int32 FirstDigit = LastCharacter;
59       Объявляет — int32 EndCharacter = FirstDigit;
60       Цикл с условием — while (EndCharacter > 0 && !FChar::IsAlnum(String[EndCharacter - 1]))
62         Операция — EndCharacter--
65       Если (EndCharacter == 0)
70         Записывает в EndCharacter значение FirstDigit
73       Объявляет — const FString NumberString = String.Mid(FirstDigit);
74       Записывает в BareString значение GetCleanerSpriteName((EndCharacter > 0) ? String.Left(EndCharacter) : String)
75       Записывает в Number значение FCString::Atoi(*NumberString)
76       Записывает в bExtracted значение true
81 Если (!bExtracted)
83   Записывает в BareString значение String
84   Записывает в Number значение -1
86 Возвращает bExtracted
```

<a id="sym-26058"></a>

## FPaperFlipbookHelpers::ExtractFlipbooksFromSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookHelpers.cpp, строка 89 · function

```
void FPaperFlipbookHelpers::ExtractFlipbooksFromSprites(TMap<FString,TArray<UPaperSprite * >> & OutSpriteFlipbookMap,const TArray<UPaperSprite * > & Sprites,const TArray<FString> & InSpriteNames)
```

AST · строки 89–169

```
91 Вызывает OutSpriteFlipbookMap.Reset()
94 Вызывает check((InSpriteNames.Num() == 0) || (InSpriteNames.Num() == Sprites.Num()))
95 Объявляет — TArray<FString> SpriteNames = InSpriteNames;
96 Если (InSpriteNames.Num() == 0)
98   Вызывает SpriteNames.Reset()
99   Цикл — for (int32 SpriteIndex = 0; SpriteIndex < Sprites.Num(); ++SpriteIndex)
101     Вызывает check(Sprites[SpriteIndex] != nullptr)
102     Вызывает SpriteNames.Add(Sprites[SpriteIndex]->GetName())
107 Объявляет — TMap<FString, UPaperSprite*> SpriteNameMap;
108 Объявляет — TArray<UPaperSprite*> RemainingSprites;
110 Цикл — for (int32 SpriteIndex = 0; SpriteIndex < Sprites.Num(); ++SpriteIndex)
112   Объявляет — UPaperSprite* Sprite = Sprites[SpriteIndex];
113   Объявляет — const FString SpriteName = SpriteNames[SpriteIndex];
115   Вызывает SpriteNameMap.Add(SpriteName, Sprite)
117   Объявляет — int32 SpriteNumber = 0;
118   Объявляет — FString SpriteBareString;
119   Если (ExtractSpriteNumber(SpriteName, /*out*/ SpriteBareString, /*out*/ SpriteNumber))
121     Записывает в SpriteBareString значение ObjectTools::SanitizeObjectName(SpriteBareString)
122     Вызывает OutSpriteFlipbookMap.FindOrAdd(SpriteBareString).Add(Sprite)
124   Иначе
126     Вызывает RemainingSprites.Add(Sprite)
131 Операция — struct FSpriteSortPredicate { FSpriteSortPredicate() {} // Sort predicate operator bool operator()(UPaperSprite& LHS, UPaperSprite& RHS) const { FString LeftString; int32 LeftNumber; ExtractSpriteNumber(LHS.GetName(), /*out*/ LeftString, /*out*/ LeftNumber); FString RightString; int32 RightNumber; ExtractSpriteNumber(RHS.GetName(), /*out*/ RightString, /*out*/ RightNumber); return (LeftString == RightString) ? (LeftNumber < RightNumber) : (LeftString < RightString); } }
151 Объявляет — TArray<FString> Keys;
152 Вызывает OutSpriteFlipbookMap.GetKeys(Keys)
153 Перебор — for (auto SpriteName : Keys)
155   Вызывает OutSpriteFlipbookMap[SpriteName].Sort(FSpriteSortPredicate())
160 Если (RemainingSprites.Num() > 0)
162   Вызывает RemainingSprites.Sort(FSpriteSortPredicate())
164   Объявляет — const FString DesiredName = GetCleanerSpriteName(RemainingSprites[0]->GetName()) + TEXT("_Flipbook");
165   Объявляет — const FString SanitizedName = ObjectTools::SanitizeObjectName(DesiredName);
167   Вызывает OutSpriteFlipbookMap.Add(SanitizedName, RemainingSprites)
```

<a id="sym-26059"></a>

## FPaperFlipbookHelpers::ExtractFlipbooksFromSprites::FSpriteSortPredicate::FSpriteSortPredicate

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookHelpers.cpp, строка 133 · function

```
FPaperFlipbookHelpers::ExtractFlipbooksFromSprites::FSpriteSortPredicate::FSpriteSortPredicate()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-26060"></a>

## FPaperFlipbookHelpers::ExtractFlipbooksFromSprites::FSpriteSortPredicate::operator ()

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookHelpers.cpp, строка 136 · function

```
bool FPaperFlipbookHelpers::ExtractFlipbooksFromSprites::FSpriteSortPredicate::operator ()(UPaperSprite & LHS,UPaperSprite & RHS) const
```

AST · строки 136–147

```
138 Объявляет — FString LeftString;
139 Объявляет — int32 LeftNumber;
140 Вызывает ExtractSpriteNumber(LHS.GetName(), /*out*/ LeftString, /*out*/ LeftNumber)
142 Объявляет — FString RightString;
143 Объявляет — int32 RightNumber;
144 Вызывает ExtractSpriteNumber(RHS.GetName(), /*out*/ RightString, /*out*/ RightNumber)
146 Возвращает (LeftString == RightString) ? (LeftNumber < RightNumber) : (LeftString < RightString)
```

<a id="sym-26061"></a>

## UPaperFlipbookThumbnailRenderer::UPaperFlipbookThumbnailRenderer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookThumbnailRenderer.cpp, строка 15 · function

```
UPaperFlipbookThumbnailRenderer::UPaperFlipbookThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-26062"></a>

## UPaperFlipbookThumbnailRenderer::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperFlipbookThumbnailRenderer.cpp, строка 20 · function

```
void UPaperFlipbookThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 20–50

```
22 Если (UPaperFlipbook* Flipbook = Cast<UPaperFlipbook>(Object))
24   Объявляет — const double DeltaTime = FApp::GetCurrentTime() - GStartTime;
25   Объявляет — const double TotalDuration = Flipbook->GetTotalDuration();
26   Объявляет — const float PlayTime = (TotalDuration > 0.0f) ? FMath::Fmod(DeltaTime, TotalDuration) : 0.0f;
28   Если (UPaperSprite* Sprite = Flipbook->GetSpriteAtTime(PlayTime))
30     Объявляет — FBoxSphereBounds FlipbookBounds = Flipbook->GetRenderBounds();
31     Вызывает DrawFrame(Sprite, X, Y, Width, Height, RenderTarget, Canvas, &FlipbookBounds)
32     Завершает вызов без значения
34   Иначе
37     Вызывает DrawGrid(X, Y, Width, Height, Canvas)
40   Если (TotalDuration == 0.0f)
43     Объявляет — const FText ErrorText = NSLOCTEXT("FlipbookEditorApp", "ThumbnailWarningNoFrames", "No frames");
44     Объявляет — FCanvasTextItem TextItem(FVector2D(5.0f, 5.0f), ErrorText, GEngine->GetLargeFont(), FLinearColor::Red);
45     Вызывает TextItem.EnableShadow(FLinearColor::Black)
46     Записывает в TextItem.Scale значение FVector2D(Width / 128.0f, Height / 128.0f)
47     Вызывает TextItem.Draw(Canvas)
```

<a id="sym-26063"></a>

## UPaperImporterSettings::UPaperImporterSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 16 · function

```
UPaperImporterSettings::UPaperImporterSettings()
```

AST · строки 16–40

```
17 Инициализирует — : bPickBestMaterialWhenCreatingSprites(true) , bPickBestMaterialWhenCreatingTileMaps(true) , DefaultPixelsPerUnrealUnit(1.0f) , DefaultSpriteTextureGroup(TEXTUREGROUP_Pixels2D) , bOverrideTextureCompression(true) , DefaultSpriteTextureCompression(TC_EditorIcon)
24 Вызывает NormalMapTextureSuffixes.Add(TEXT("_N"))
25 Вызывает NormalMapTextureSuffixes.Add(TEXT("_Normal"))
27 Вызывает BaseMapTextureSuffixes.Add(TEXT("_D"))
28 Вызывает BaseMapTextureSuffixes.Add(TEXT("_Diffuse"))
30 Если (!IsRunningCommandlet())
32   Записывает в UnlitDefaultMaskedMaterialName значение FSoftObjectPath("/Paper2D/MaskedUnlitSpriteMaterial.MaskedUnlitSpriteMaterial")
33   Записывает в UnlitDefaultTranslucentMaterialName значение FSoftObjectPath("/Paper2D/TranslucentUnlitSpriteMaterial.TranslucentUnlitSpriteMaterial")
34   Записывает в UnlitDefaultOpaqueMaterialName значение FSoftObjectPath("/Paper2D/OpaqueUnlitSpriteMaterial.OpaqueUnlitSpriteMaterial")
36   Записывает в LitDefaultMaskedMaterialName значение FSoftObjectPath("/Paper2D/MaskedLitSpriteMaterial.MaskedLitSpriteMaterial")
37   Записывает в LitDefaultTranslucentMaterialName значение FSoftObjectPath("/Paper2D/TranslucentLitSpriteMaterial.TranslucentLitSpriteMaterial")
38   Записывает в LitDefaultOpaqueMaterialName значение FSoftObjectPath("/Paper2D/OpaqueLitSpriteMaterial.OpaqueLitSpriteMaterial")
```

<a id="sym-26064"></a>

## UPaperImporterSettings::RemoveSuffixFromBaseMapName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 42 · function

```
FString UPaperImporterSettings::RemoveSuffixFromBaseMapName(const FString & InName) const
```

AST · строки 42–55

```
44 Объявляет — FString Result = InName;
46 Перебор — for (const FString& PossibleSuffix : BaseMapTextureSuffixes)
48   Если (Result.RemoveFromEnd(PossibleSuffix))
50     Возвращает Result
54 Возвращает Result
```

<a id="sym-26065"></a>

## UPaperImporterSettings::GenerateNormalMapNamesToTest

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 57 · function

```
void UPaperImporterSettings::GenerateNormalMapNamesToTest(const FString & InRoot,TArray<FString> & InOutNames) const
```

AST · строки 57–63

```
59 Перебор — for (const FString& PossibleSuffix : NormalMapTextureSuffixes)
61   Вызывает InOutNames.Add(InRoot + PossibleSuffix)
```

<a id="sym-26066"></a>

## UPaperImporterSettings::ApplyTextureSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 65 · function

```
void UPaperImporterSettings::ApplyTextureSettings(UTexture2D * Texture) const
```

AST · строки 65–84

```
67 Если (Texture->IsNormalMap())
71 Иначе
73   Вызывает Texture->Modify()
75   Записывает в Texture->LODGroup значение DefaultSpriteTextureGroup
77   Если (bOverrideTextureCompression)
79     Записывает в Texture->CompressionSettings значение DefaultSpriteTextureCompression
82   Вызывает Texture->PostEditChange()
```

<a id="sym-26067"></a>

## UPaperImporterSettings::AnalyzeTextureForDesiredMaterialType

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 86 · function

```
ESpriteInitMaterialType UPaperImporterSettings::AnalyzeTextureForDesiredMaterialType(UTexture * Texture,const FIntPoint & Offset,const FIntPoint & Dimensions) const
```

AST · строки 86–107

```
89 Если (Texture != nullptr)
91   Объявляет — FAlphaBitmap AlphaBitmap(Texture);
92   Объявляет — bool bHasIntermediateValues;
93   Объявляет — bool bHasZeros;
94   Вызывает AlphaBitmap.AnalyzeImage(Offset.X, Offset.Y, Dimensions.X, Dimensions.Y, /*out*/ bHasZeros, /*out*/ bHasIntermediateValues)
96   Если (bAnalysisCanUseOpaque && !bHasIntermediateValues && !bHasZeros)
98     Возвращает ESpriteInitMaterialType::Opaque
100   Иначе
102     Возвращает bHasIntermediateValues ? ESpriteInitMaterialType::Translucent : ESpriteInitMaterialType::Masked
106 Возвращает ESpriteInitMaterialType::Automatic
```

<a id="sym-26068"></a>

## UPaperImporterSettings::ApplySettingsForSpriteInit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 109 · function

```
void UPaperImporterSettings::ApplySettingsForSpriteInit(FSpriteAssetInitParameters & InitParams,ESpriteInitMaterialLightingMode LightingMode,ESpriteInitMaterialType MaterialTypeMode) const
```

AST · строки 109–138

```
111 Вызывает InitParams.SetPixelsPerUnrealUnit(DefaultPixelsPerUnrealUnit)
113 Объявляет — ESpriteInitMaterialType DesiredMaterialType = MaterialTypeMode;
114 Если (DesiredMaterialType == ESpriteInitMaterialType::Automatic)
117   Если (bPickBestMaterialWhenCreatingSprites)
119     Записывает в DesiredMaterialType значение AnalyzeTextureForDesiredMaterialType(InitParams.Texture, InitParams.Offset, InitParams.Dimension)
123 Если (DesiredMaterialType == ESpriteInitMaterialType::Automatic)
126   Записывает в DesiredMaterialType значение ESpriteInitMaterialType::Masked
129 Если (DesiredMaterialType != ESpriteInitMaterialType::LeaveAsIs)
132   Объявляет — const bool bUseLitMaterial = LightingMode == ESpriteInitMaterialLightingMode::ForceLit;
135   Записывает в InitParams.DefaultMaterialOverride значение GetDefaultMaterial(DesiredMaterialType, bUseLitMaterial)
136   Записывает в InitParams.AlternateMaterialOverride значение GetDefaultMaterial(ESpriteInitMaterialType::Opaque, bUseLitMaterial)
```

<a id="sym-26069"></a>

## UPaperImporterSettings::ApplySettingsForTileMapInit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 140 · function

```
void UPaperImporterSettings::ApplySettingsForTileMapInit(UPaperTileMap * TileMap,UPaperTileSet * DefaultTileSet,ESpriteInitMaterialLightingMode LightingMode,ESpriteInitMaterialType MaterialTypeMode,bool bCreateEmptyLayer) const
```

AST · строки 140–204

```
142 Если (DefaultTileSet != nullptr)
144   Объявляет — const FIntPoint TileSetTileSize(DefaultTileSet->GetTileSize());
145   Записывает в TileMap->TileWidth значение TileSetTileSize.X
146   Записывает в TileMap->TileHeight значение TileSetTileSize.Y
147   Записывает в TileMap->SelectedTileSet значение DefaultTileSet
150 Записывает в TileMap->PixelsPerUnrealUnit значение DefaultPixelsPerUnrealUnit
153 Объявляет — const UTileMapEditorSettings* Settings = GetMutableDefault<UTileMapEditorSettings>();
154 Если (!Settings)
156   Записывает в Settings значение GetDefault<UTileMapEditorSettings>()
159 Записывает в TileMap->BackgroundColor значение Settings->DefaultBackgroundColor
160 Записывает в TileMap->TileGridColor значение Settings->DefaultTileGridColor
161 Записывает в TileMap->MultiTileGridColor значение Settings->DefaultMultiTileGridColor
162 Записывает в TileMap->MultiTileGridWidth значение Settings->DefaultMultiTileGridWidth
163 Записывает в TileMap->MultiTileGridHeight значение Settings->DefaultMultiTileGridHeight
164 Записывает в TileMap->MultiTileGridOffsetX значение Settings->DefaultMultiTileGridOffsetX
165 Записывает в TileMap->MultiTileGridOffsetY значение Settings->DefaultMultiTileGridOffsetY
166 Записывает в TileMap->LayerGridColor значение Settings->DefaultLayerGridColor
168 Объявляет — ESpriteInitMaterialType DesiredMaterialType = MaterialTypeMode;
169 Если (DesiredMaterialType == ESpriteInitMaterialType::Automatic)
172   Если (bPickBestMaterialWhenCreatingTileMaps && (DefaultTileSet != nullptr))
174     Если (UTexture2D* TileSheetTexture = DefaultTileSet->GetTileSheetTexture())
176       Записывает в DesiredMaterialType значение AnalyzeTextureForDesiredMaterialType(TileSheetTexture, FIntPoint::ZeroValue, TileSheetTexture->GetImportedSize())
181 Если (DesiredMaterialType == ESpriteInitMaterialType::Automatic)
184   Записывает в DesiredMaterialType значение ESpriteInitMaterialType::Masked
187 Если (DesiredMaterialType != ESpriteInitMaterialType::LeaveAsIs)
190   Объявляет — const bool bUseLitMaterial = LightingMode == ESpriteInitMaterialLightingMode::ForceLit;
193   Если (UMaterialInterface* MaterialOverride = GetDefaultMaterial(DesiredMaterialType, bUseLitMaterial))
195     Записывает в TileMap->Material значение MaterialOverride
199 Если (bCreateEmptyLayer)
202   Вызывает TileMap->AddNewLayer()
```

<a id="sym-26070"></a>

## UPaperImporterSettings::GetDefaultTranslucentMaterial

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 206 · function

```
UMaterialInterface * UPaperImporterSettings::GetDefaultTranslucentMaterial(bool bLit) const
```

AST · строки 206–209

```
208 Возвращает Cast<UMaterialInterface>((bLit ? LitDefaultTranslucentMaterialName : UnlitDefaultTranslucentMaterialName).TryLoad())
```

<a id="sym-26071"></a>

## UPaperImporterSettings::GetDefaultOpaqueMaterial

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 211 · function

```
UMaterialInterface * UPaperImporterSettings::GetDefaultOpaqueMaterial(bool bLit) const
```

AST · строки 211–214

```
213 Возвращает Cast<UMaterialInterface>((bLit ? LitDefaultOpaqueMaterialName : UnlitDefaultOpaqueMaterialName).TryLoad())
```

<a id="sym-26072"></a>

## UPaperImporterSettings::GetDefaultMaskedMaterial

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 216 · function

```
UMaterialInterface * UPaperImporterSettings::GetDefaultMaskedMaterial(bool bLit) const
```

AST · строки 216–219

```
218 Возвращает Cast<UMaterialInterface>((bLit ? LitDefaultMaskedMaterialName : UnlitDefaultMaskedMaterialName).TryLoad())
```

<a id="sym-26073"></a>

## UPaperImporterSettings::GetDefaultMaterial

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperImporterSettings.cpp, строка 221 · function

```
UMaterialInterface * UPaperImporterSettings::GetDefaultMaterial(ESpriteInitMaterialType MaterialType,bool bUseLitMaterial) const
```

AST · строки 221–250

```
223 Объявляет — UMaterialInterface* Result = nullptr;
226 Выбор ветви — switch (MaterialType)
228   Ветка default
229     Вызывает ensureMsgf(false, TEXT("Unexpected material type in UPaperImporterSettings::GetDefaultMaterial"))
231   Ветка ESpriteInitMaterialType::LeaveAsIs
232   Ветка ESpriteInitMaterialType::Automatic
233   Ветка ESpriteInitMaterialType::Masked
234     Записывает в Result значение GetDefaultMaskedMaterial(bUseLitMaterial)
235     Выходит из ближайшего цикла или switch — break;
236   Ветка ESpriteInitMaterialType::Translucent
237     Записывает в Result значение GetDefaultTranslucentMaterial(bUseLitMaterial)
238     Выходит из ближайшего цикла или switch — break;
239   Ветка ESpriteInitMaterialType::Opaque
240     Записывает в Result значение GetDefaultOpaqueMaterial(bUseLitMaterial)
241     Выходит из ближайшего цикла или switch — break;
244 Если (Result == nullptr)
246   Вызывает UE_LOGF(LogPaper2DEditor, Warning, "Failed to load material specified in Paper2D import settings (%ls %d)", bUseLitMaterial ? TEXT("lit") : TEXT("unlit"), (int32)MaterialType)
249 Возвращает Result
```

<a id="sym-26074"></a>

## FPaperJSONHelpers::ReadString

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 11 · function

```
FString FPaperJSONHelpers::ReadString(TSharedPtr<class FJsonObject> Item,const FString & Key,const FString & DefaultValue)
```

AST · строки 11–19

```
13 Объявляет — FString Result;
14 Если (!Item->TryGetStringField(Key, /*out*/ Result))
16   Записывает в Result значение DefaultValue
18 Возвращает Result
```

<a id="sym-26075"></a>

## FPaperJSONHelpers::ReadObject

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 21 · function

```
TSharedPtr<class FJsonObject> FPaperJSONHelpers::ReadObject(TSharedPtr<class FJsonObject> Item,const FString & Key)
```

AST · строки 21–31

```
23 Если (Item->HasTypedField<EJson::Object>(Key))
25   Возвращает Item->GetObjectField(Key)
27 Иначе
29   Возвращает nullptr
```

<a id="sym-26076"></a>

## FPaperJSONHelpers::ReadArray

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 33 · function

```
const TArray<TSharedPtr<FJsonValue>> & FPaperJSONHelpers::ReadArray(TSharedPtr<class FJsonObject> Item,const FString & Key)
```

Границы Ctags · строки 33–43

```
35 Если (Item->HasTypedField<EJson::Array>(Key))
37   Возвращает Item->GetArrayField(Key)
39 Иначе
41   Возвращает EmptyArray
```

<a id="sym-26077"></a>

## FPaperJSONHelpers::ReadBoolean

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 45 · function

```
bool FPaperJSONHelpers::ReadBoolean(const TSharedPtr<class FJsonObject> Item,const FString & Key,bool bDefaultIfMissing)
```

AST · строки 45–53

```
47 Объявляет — bool bResult;
48 Если (!Item->TryGetBoolField(Key, /*out*/ bResult))
50   Записывает в bResult значение bDefaultIfMissing
52 Возвращает bResult
```

<a id="sym-26078"></a>

## FPaperJSONHelpers::ReadFloatNoDefault

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 55 · function

```
bool FPaperJSONHelpers::ReadFloatNoDefault(const TSharedPtr<class FJsonObject> Item,const FString & Key,float & Out_Value)
```

AST · строки 55–61

```
57 Объявляет — double DoubleOutValue;
58 Объявляет — const bool bResult = ReadFloatNoDefault(Item, Key, DoubleOutValue);
59 Записывает в Out_Value значение DoubleOutValue
60 Возвращает bResult
```

<a id="sym-26079"></a>

## FPaperJSONHelpers::ReadFloatNoDefault

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 63 · function

```
bool FPaperJSONHelpers::ReadFloatNoDefault(const TSharedPtr<class FJsonObject> Item,const FString & Key,double & Out_Value)
```

AST · строки 63–76

```
65 Объявляет — double DoubleOutValue;
66 Если (Item->TryGetNumberField(Key, /*out*/ DoubleOutValue))
68   Записывает в Out_Value значение DoubleOutValue
69   Возвращает true
71 Иначе
73   Записывает в Out_Value значение 0.0f
74   Возвращает false
```

<a id="sym-26080"></a>

## FPaperJSONHelpers::ReadIntegerNoDefault

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 79 · function

```
bool FPaperJSONHelpers::ReadIntegerNoDefault(const TSharedPtr<class FJsonObject> Item,const FString & Key,int32 & Out_Value)
```

AST · строки 79–90

```
81 Если (Item->TryGetNumberField(Key, Out_Value))
83   Возвращает true
85 Иначе
87   Записывает в Out_Value значение 0
88   Возвращает false
```

<a id="sym-26081"></a>

## FPaperJSONHelpers::ReadRectangle

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 92 · function

```
bool FPaperJSONHelpers::ReadRectangle(const TSharedPtr<class FJsonObject> Item,const FString & Key,FIntPoint & Out_XY,FIntPoint & Out_WH)
```

AST · строки 92–115

```
94 Объявляет — const TSharedPtr<FJsonObject> Struct = ReadObject(Item, Key);
95 Если (Struct.IsValid())
97   Если (ReadIntegerNoDefault(Struct, TEXT("x"), /*out*/ Out_XY.X) && ReadIntegerNoDefault(Struct, TEXT("y"), /*out*/ Out_XY.Y) && ReadIntegerNoDefault(Struct, TEXT("w"), /*out*/ Out_WH.X) && ReadIntegerNoDefault(Struct, TEXT("h"), /*out*/ Out_WH.Y))
102     Возвращает true
104   Иначе
106     Записывает в Out_XY значение FIntPoint::ZeroValue
107     Записывает в Out_WH значение FIntPoint::ZeroValue
108     Возвращает false
111 Иначе
113   Возвращает false
```

<a id="sym-26082"></a>

## FPaperJSONHelpers::ReadSize

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 117 · function

```
bool FPaperJSONHelpers::ReadSize(const TSharedPtr<class FJsonObject> Item,const FString & Key,FVector2D & Out_WH)
```

AST · строки 117–137

```
119 Объявляет — const TSharedPtr<FJsonObject> Struct = ReadObject(Item, Key);
120 Если (Struct.IsValid())
122   Если (ReadFloatNoDefault(Struct, TEXT("w"), /*out*/ Out_WH.X) && ReadFloatNoDefault(Struct, TEXT("h"), /*out*/ Out_WH.Y))
125     Возвращает true
127   Иначе
129     Записывает в Out_WH значение FVector2D::ZeroVector
130     Возвращает false
133 Иначе
135   Возвращает false
```

<a id="sym-26083"></a>

## FPaperJSONHelpers::ReadXY

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 139 · function

```
bool FPaperJSONHelpers::ReadXY(const TSharedPtr<class FJsonObject> Item,const FString & Key,FVector2D & Out_XY)
```

AST · строки 139–159

```
141 Объявляет — const TSharedPtr<FJsonObject> Struct = ReadObject(Item, Key);
142 Если (Struct.IsValid())
144   Если (ReadFloatNoDefault(Struct, TEXT("x"), /*out*/ Out_XY.X) && ReadFloatNoDefault(Struct, TEXT("y"), /*out*/ Out_XY.Y))
147     Возвращает true
149   Иначе
151     Записывает в Out_XY значение FVector2D::ZeroVector
152     Возвращает false
155 Иначе
157   Возвращает false
```

<a id="sym-26084"></a>

## FPaperJSONHelpers::ReadIntPoint

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperJSONHelpers.cpp, строка 161 · function

```
bool FPaperJSONHelpers::ReadIntPoint(const TSharedPtr<class FJsonObject> Item,const FString & Key,FIntPoint & Out_XY)
```

AST · строки 161–181

```
163 Объявляет — const TSharedPtr<FJsonObject> Struct = ReadObject(Item, Key);
164 Если (Struct.IsValid())
166   Если (ReadIntegerNoDefault(Struct, TEXT("x"), /*out*/ Out_XY.X) && ReadIntegerNoDefault(Struct, TEXT("y"), /*out*/ Out_XY.Y))
169     Возвращает true
171   Иначе
173     Записывает в Out_XY значение FIntPoint::ZeroValue
174     Возвращает false
177 Иначе
179   Возвращает false
```

<a id="sym-26085"></a>

## UPaperSpriteActorFactory::UPaperSpriteActorFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteActorFactory.cpp, строка 15 · function

```
UPaperSpriteActorFactory::UPaperSpriteActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–20

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в DisplayName значение NSLOCTEXT("Paper2D", "PaperSpriteFactoryDisplayName", "Add Sprite")
19 Записывает в NewActorClass значение APaperSpriteActor::StaticClass()
```

<a id="sym-26086"></a>

## UPaperSpriteActorFactory::PostSpawnActor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteActorFactory.cpp, строка 22 · function

```
void UPaperSpriteActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 22–42

```
24 Вызывает Super::PostSpawnActor(Asset, NewActor)
26 Если (UPaperSprite* Sprite = Cast<UPaperSprite>(Asset))
28   Объявляет — APaperSpriteActor* TypedActor = CastChecked<APaperSpriteActor>(NewActor);
29   Объявляет — UPaperSpriteComponent* RenderComponent = TypedActor->GetRenderComponent();
30   Вызывает check(RenderComponent)
32   Вызывает RenderComponent->UnregisterComponent()
33   Вызывает RenderComponent->SetSprite(Sprite)
35   Если (Sprite->BodySetup != nullptr)
37     Вызывает RenderComponent->BodyInstance.CopyBodyInstancePropertiesFrom(&(Sprite->BodySetup->DefaultInstance))
40   Вызывает RenderComponent->RegisterComponent()
```

<a id="sym-26087"></a>

## UPaperSpriteActorFactory::CanCreateActorFrom

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteActorFactory.cpp, строка 44 · function

```
bool UPaperSpriteActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 44–55

```
46 Если (AssetData.IsValid() && AssetData.IsInstanceOf(UPaperSprite::StaticClass()))
48   Возвращает true
50 Иначе
52   Записывает в OutErrorMsg значение NSLOCTEXT("Paper2D", "CanCreateActorFrom_NoSprite", "No sprite was specified.")
53   Возвращает false
```

<a id="sym-26088"></a>

## FPaperSpriteAssetBroker::GetSupportedAssetClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteAssetBroker.h, строка 16 · function

```
UClass * FPaperSpriteAssetBroker::GetSupportedAssetClass()
```

Возвращает результат UPaperSprite::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UPaperSprite::StaticClass()
```

<a id="sym-26089"></a>

## FPaperSpriteAssetBroker::AssignAssetToComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteAssetBroker.h, строка 21 · function

```
bool FPaperSpriteAssetBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

AST · строки 21–41

```
23 Если (UPaperSpriteComponent* RenderComponent = Cast<UPaperSpriteComponent>(InComponent))
25   Объявляет — UPaperSprite* Sprite = Cast<UPaperSprite>(InAsset);
27   Если ((Sprite != nullptr) || (InAsset == nullptr))
29     Вызывает RenderComponent->SetSprite(Sprite)
31     Если (Sprite != nullptr && Sprite->BodySetup != nullptr)
33       Вызывает RenderComponent->BodyInstance.CopyBodyInstancePropertiesFrom(&(Sprite->BodySetup->DefaultInstance))
36     Возвращает true
40 Возвращает false
```

<a id="sym-26090"></a>

## FPaperSpriteAssetBroker::GetAssetFromComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteAssetBroker.h, строка 43 · function

```
UObject * FPaperSpriteAssetBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

AST · строки 43–50

```
45 Если (UPaperSpriteComponent* RenderComponent = Cast<UPaperSpriteComponent>(InComponent))
47   Возвращает RenderComponent->GetSprite()
49 Возвращает nullptr
```

<a id="sym-26091"></a>

## UPaperSpriteFactory::UPaperSpriteFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteFactory.cpp, строка 19 · function

```
UPaperSpriteFactory::UPaperSpriteFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–28

```
20 Инициализирует — : Super(ObjectInitializer) , bUseSourceRegion(false) , InitialSourceUV(0, 0) , InitialSourceDimension(0, 0)
25 Записывает в bCreateNew значение true
26 Записывает в bEditAfterNew значение true
27 Записывает в SupportedClass значение UPaperSprite::StaticClass()
```

<a id="sym-26092"></a>

## UPaperSpriteFactory::ConfigureProperties

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteFactory.cpp, строка 30 · function

```
bool UPaperSpriteFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–34

```
33 Возвращает true
```

<a id="sym-26093"></a>

## UPaperSpriteFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteFactory.cpp, строка 36 · function

```
UObject * UPaperSpriteFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 36–91

```
38 Объявляет — UPaperSprite* NewSprite = NewObject<UPaperSprite>(InParent, Class, Name, Flags | RF_Transactional);
40 Объявляет — FSpriteAssetInitParameters SpriteInitParams;
42 Если (bUseSourceRegion)
44   Записывает в SpriteInitParams.Texture значение InitialTexture
45   Записывает в SpriteInitParams.Offset значение InitialSourceUV
46   Записывает в SpriteInitParams.Dimension значение InitialSourceDimension
48 Иначе
50   Вызывает SpriteInitParams.SetTextureAndFill(InitialTexture)
53 Объявляет — const UPaperImporterSettings* ImporterSettings = GetDefault<UPaperImporterSettings>();
55 Объявляет — bool bFoundNormalMap = false;
56 Если (InitialTexture != nullptr)
59   Объявляет — const FString SanitizedBasePackageName = UPackageTools::SanitizePackageName(InitialTexture->GetOutermost()->GetName());
60   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(SanitizedBasePackageName);
61   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
63   Объявляет — const FString NormalMapNameNoSuffix = ImporterSettings->RemoveSuffixFromBaseMapName(InitialTexture->GetName());
65   Объявляет — TArray<FString> NamesToTest;
66   Вызывает ImporterSettings->GenerateNormalMapNamesToTest(NormalMapNameNoSuffix, /*inout*/ NamesToTest)
67   Вызывает ImporterSettings->GenerateNormalMapNamesToTest(InitialTexture->GetName(), /*inout*/ NamesToTest)
70   Перебор — for (const FString& NameToTest : NamesToTest)
72     Объявляет — const FString ObjectPathToTest = PackagePath / (NameToTest + FString(TEXT(".")) + NameToTest);
73     Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPathToTest));
75     Если (AssetData.IsValid())
77       Если (UTexture2D* NormalMapTexture = Cast<UTexture2D>(AssetData.GetAsset()))
79         Записывает в bFoundNormalMap значение true
80         Вызывает SpriteInitParams.AdditionalTextures.Add(NormalMapTexture)
81         Выходит из ближайшего цикла или switch — break;
87 Вызывает ImporterSettings->ApplySettingsForSpriteInit(/*inout*/ SpriteInitParams, bFoundNormalMap ? ESpriteInitMaterialLightingMode::ForceLit : ESpriteInitMaterialLightingMode::Automatic)
88 Вызывает NewSprite->InitializeSprite(SpriteInitParams)
90 Возвращает NewSprite
```

<a id="sym-26094"></a>

## UPaperSpriteThumbnailRenderer::UPaperSpriteThumbnailRenderer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteThumbnailRenderer.cpp, строка 15 · function

```
UPaperSpriteThumbnailRenderer::UPaperSpriteThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-26095"></a>

## UPaperSpriteThumbnailRenderer::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteThumbnailRenderer.cpp, строка 20 · function

```
void UPaperSpriteThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 20–24

```
22 Объявляет — UPaperSprite* Sprite = Cast<UPaperSprite>(Object);
23 Вызывает DrawFrame(Sprite, X, Y, Width, Height, RenderTarget, Canvas, nullptr)
```

<a id="sym-26096"></a>

## UPaperSpriteThumbnailRenderer::DrawGrid

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteThumbnailRenderer.cpp, строка 26 · function

```
void UPaperSpriteThumbnailRenderer::DrawGrid(int32 X,int32 Y,uint32 Width,uint32 Height,FCanvas * Canvas)
```

AST · строки 26–48

```
28 Объявляет — static UTexture2D* GridTexture = nullptr;
29 Если (GridTexture == nullptr)
31   Записывает в GridTexture значение LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EngineMaterials/DefaultDiffuse_TC_Masks.DefaultDiffuse_TC_Masks"), nullptr, LOAD_None, nullptr)
34 Объявляет — const bool bAlphaBlend = false;
36 Вызывает Canvas->DrawTile( (float)X, (float)Y, (float)Width, (float)Height, 0.0f, 0.0f, 4.0f, 4.0f, FLinearColor::White, GridTexture->GetResource(), bAlphaBlend)
```

<a id="sym-26097"></a>

## UPaperSpriteThumbnailRenderer::DrawFrame

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperSpriteThumbnailRenderer.cpp, строка 50 · function

```
void UPaperSpriteThumbnailRenderer::DrawFrame(class UPaperSprite * Sprite,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,FBoxSphereBounds * OverrideRenderBounds)
```

AST · строки 50–131

```
52 Объявляет — const UTexture2D* SourceTexture = nullptr;
53 Если (Sprite != nullptr)
55   Записывает в SourceTexture значение Sprite->GetBakedTexture() ? Sprite->GetBakedTexture() : Sprite->GetSourceTexture()
58 Если (SourceTexture != nullptr)
60   Объявляет — const bool bUseTranslucentBlend = SourceTexture->HasAlphaChannel();
63   Если (bUseTranslucentBlend)
65     Вызывает DrawGrid(X, Y, Width, Height, Canvas)
71   Объявляет — const TArray<FVector4>& BakedRenderData = Sprite->BakedRenderData;
72   Объявляет — TArray<FVector2D> CanvasPositions;
73   Объявляет — TArray<FVector2D> CanvasUVs;
75   Цикл — for (int Vertex = 0; Vertex < BakedRenderData.Num(); ++Vertex)
77     Операция — new (CanvasPositions) FVector2D(BakedRenderData[Vertex].X, BakedRenderData[Vertex].Y)
78     Операция — new (CanvasUVs) FVector2D(BakedRenderData[Vertex].Z, BakedRenderData[Vertex].W)
82   Объявляет — FBoxSphereBounds* RenderBounds = OverrideRenderBounds;
83   Объявляет — FBoxSphereBounds FrameBounds;
84   Если (RenderBounds == nullptr)
86     Записывает в FrameBounds значение Sprite->GetRenderBounds()
87     Записывает в RenderBounds значение &FrameBounds
90   Объявляет — const FVector MinPoint3D = RenderBounds->GetBoxExtrema(0);
91   Объявляет — const FVector MaxPoint3D = RenderBounds->GetBoxExtrema(1);
92   Объявляет — const FVector2D MinPoint(FVector::DotProduct(MinPoint3D, PaperAxisX), FVector::DotProduct(MinPoint3D, PaperAxisY));
93   Объявляет — const FVector2D MaxPoint(FVector::DotProduct(MaxPoint3D, PaperAxisX), FVector::DotProduct(MaxPoint3D, PaperAxisY));
95   Объявляет — const float UnscaledWidth = MaxPoint.X - MinPoint.X;
96   Объявляет — const float UnscaledHeight = MaxPoint.Y - MinPoint.Y;
97   Объявляет — const FVector2D Origin(X + Width * 0.5f, Y + Height * 0.5f);
98   Объявляет — const bool bIsWider = (UnscaledWidth > 0.0f) && (UnscaledHeight > 0.0f) && (UnscaledWidth > UnscaledHeight);
99   Объявляет — const float ScaleFactor = bIsWider ? (Width / UnscaledWidth) : (Height / UnscaledHeight);
102   Объявляет — const FVector2D CanvasPositionCenter = (MaxPoint + MinPoint) * 0.5f;
103   Цикл — for (int Vertex = 0; Vertex < CanvasPositions.Num(); ++Vertex)
105     Записывает в CanvasPositions[Vertex] значение (CanvasPositions[Vertex] - CanvasPositionCenter) * ScaleFactor + Origin
106     Записывает в CanvasPositions[Vertex].Y значение Height - CanvasPositions[Vertex].Y
110   Если ((CanvasPositions.Num() > 0) && (SourceTexture->GetResource() != nullptr))
112     Объявляет — TArray<FCanvasUVTri> Triangles;
113     Объявляет — const FLinearColor SpriteColor(FLinearColor::White);
114     Цикл — for (int Vertex = 0; Vertex < CanvasPositions.Num(); Vertex += 3)
116       Объявляет — FCanvasUVTri* Triangle = new (Triangles) FCanvasUVTri();
117       Записывает в Triangle->V0_Pos значение CanvasPositions[Vertex + 0]
117       Записывает в Triangle->V0_UV значение CanvasUVs[Vertex + 0]
117       Записывает в Triangle->V0_Color значение SpriteColor
118       Записывает в Triangle->V1_Pos значение CanvasPositions[Vertex + 1]
118       Записывает в Triangle->V1_UV значение CanvasUVs[Vertex + 1]
118       Записывает в Triangle->V1_Color значение SpriteColor
119       Записывает в Triangle->V2_Pos значение CanvasPositions[Vertex + 2]
119       Записывает в Triangle->V2_UV значение CanvasUVs[Vertex + 2]
119       Записывает в Triangle->V2_Color значение SpriteColor
121     Объявляет — FCanvasTriangleItem CanvasTriangle(Triangles, SourceTexture->GetResource());
122     Записывает в CanvasTriangle.BlendMode значение bUseTranslucentBlend ? ESimpleElementBlendMode::SE_BLEND_Translucent : ESimpleElementBlendMode::SE_BLEND_Opaque
123     Вызывает Canvas->DrawItem(CanvasTriangle)
126 Иначе
129   Вызывает DrawGrid(X, Y, Width, Height, Canvas)
```

<a id="sym-26098"></a>

## FPaperStyle::InContent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperStyle.cpp, строка 21 · function

```
FString FPaperStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 21–25

```
23 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("Paper2D"))->GetContentDir();
24 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-26099"></a>

## FPaperStyle::Get

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperStyle.cpp, строка 28 · function

```
TSharedPtr<class ISlateStyle> FPaperStyle::Get()
```

AST · строки 28–28

```
28 Возвращает StyleSet
```

<a id="sym-26100"></a>

## FPaperStyle::GetStyleSetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperStyle.cpp, строка 30 · function

```
FName FPaperStyle::GetStyleSetName()
```

AST · строки 30–34

```
32 Объявляет — static FName PaperStyleName(TEXT("PaperStyle"));
33 Возвращает PaperStyleName
```

<a id="sym-26101"></a>

## FPaperStyle::Initialize

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperStyle.cpp, строка 38 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FPaperStyle::Initialize()
```

AST · строки 38–320

```
41 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
42 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
43 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
44 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
45 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
48 Если (StyleSet.IsValid())
50   Завершает вызов без значения
53 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
54 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
55 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
57 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
61 Вызывает StyleSet->Set("Paper2D.Common.ViewportZoomTextStyle", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("BoldCondensed", 16)) )
65 Вызывает StyleSet->Set("Paper2D.Common.ViewportTitleTextStyle", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 18)) .SetColorAndOpacity(FLinearColor(1.0, 1.0f, 1.0f, 0.5f)) )
70 Вызывает StyleSet->Set("Paper2D.Common.ViewportTitleBackground", new BOX_BRUSH("Old/Graph/GraphTitleBackground", FMargin(0)))
75 Вызывает StyleSet->Set("TileMapEditor.EnterTileMapEditMode", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_TileMapEdModeIcon_40x"), Icon40x40))
77 Вызывает StyleSet->Set("TileMapEditor.RotateSelectionCW", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_RotateCW_40x"), Icon40x40))
78 Вызывает StyleSet->Set("TileMapEditor.RotateSelectionCW.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_RotateCW_40x"), Icon20x20))
79 Вызывает StyleSet->Set("TileMapEditor.RotateSelectionCCW", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_RotateCCW_40x"), Icon40x40))
80 Вызывает StyleSet->Set("TileMapEditor.RotateSelectionCCW.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_RotateCCW_40x"), Icon20x20))
81 Вызывает StyleSet->Set("TileMapEditor.FlipSelectionHorizontally", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_MirrorHorizontal_40x"), Icon40x40))
82 Вызывает StyleSet->Set("TileMapEditor.FlipSelectionHorizontally.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_MirrorHorizontal_40x"), Icon20x20))
83 Вызывает StyleSet->Set("TileMapEditor.FlipSelectionVertically", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_MirrorVertical_40x"), Icon40x40))
84 Вызывает StyleSet->Set("TileMapEditor.FlipSelectionVertically.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_MirrorVertical_40x"), Icon20x20))
86 Вызывает StyleSet->Set("TileMapEditor.SelectPaintTool", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_PaintBrush_40x"), Icon40x40))
87 Вызывает StyleSet->Set("TileMapEditor.SelectPaintTool.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_PaintBrush_40x"), Icon20x20))
88 Вызывает StyleSet->Set("TileMapEditor.SelectEraserTool", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_Eraser_40x"), Icon40x40))
89 Вызывает StyleSet->Set("TileMapEditor.SelectEraserTool.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_Eraser_40x"), Icon20x20))
90 Вызывает StyleSet->Set("TileMapEditor.SelectFillTool", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_PaintBucket_40x"), Icon40x40))
91 Вызывает StyleSet->Set("TileMapEditor.SelectFillTool.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_PaintBucket_40x"), Icon20x20))
92 Вызывает StyleSet->Set("TileMapEditor.SelectEyeDropperTool", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_EyeDropper_40x"), Icon40x40))
93 Вызывает StyleSet->Set("TileMapEditor.SelectEyeDropperTool.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_EyeDropper_40x"), Icon20x20))
94 Вызывает StyleSet->Set("TileMapEditor.SelectTerrainTool", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TerrainPaint_40x"), Icon40x40))
95 Вызывает StyleSet->Set("TileMapEditor.SelectTerrainTool.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TerrainPaint_40x"), Icon20x20))
97 Вызывает StyleSet->Set("TileMapEditor.AddNewLayerAbove", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_AddNewLayerAbove_40x"), Icon40x40))
98 Вызывает StyleSet->Set("TileMapEditor.AddNewLayerAbove.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_AddNewLayerAbove_40x"), Icon20x20))
100 Вызывает StyleSet->Set("TileMapEditor.AddNewLayerBelow", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_AddNewLayerBelow_40x"), Icon40x40))
101 Вызывает StyleSet->Set("TileMapEditor.AddNewLayerBelow.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_AddNewLayerBelow_40x"), Icon20x20))
103 Вызывает StyleSet->Set("TileMapEditor.DeleteLayer", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_DeleteLayer_40x"), Icon40x40))
104 Вызывает StyleSet->Set("TileMapEditor.DeleteLayer.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_DeleteLayer_40x"), Icon20x20))
109 Вызывает StyleSet->Set("TileMapEditor.DuplicateLayer", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_DuplicateLayer_40x"), Icon40x40))
110 Вызывает StyleSet->Set("TileMapEditor.DuplicateLayer.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_DuplicateLayer_40x"), Icon20x20))
112 Вызывает StyleSet->Set("TileMapEditor.MergeLayerDown", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_MergeLayerDown_40x"), Icon40x40))
113 Вызывает StyleSet->Set("TileMapEditor.MergeLayerDown.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_MergeLayerDown_40x"), Icon20x20))
118 Вызывает StyleSet->Set("TileMapEditor.MoveLayerUp", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_MoveLayerUp_40x"), Icon40x40))
119 Вызывает StyleSet->Set("TileMapEditor.MoveLayerUp.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_MoveLayerUp_40x"), Icon20x20))
121 Вызывает StyleSet->Set("TileMapEditor.MoveLayerDown", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_MoveLayerDown_40x"), Icon40x40))
122 Вызывает StyleSet->Set("TileMapEditor.MoveLayerDown.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_TileMapEditor_MoveLayerDown_40x"), Icon20x20))
127 Вызывает StyleSet->Set("TileMapEditor.LayerEyeClosed", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_EyeClosed_40x"), Icon16x16))
128 Вызывает StyleSet->Set("TileMapEditor.LayerEyeOpened", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_EyeOpened_40x"), Icon16x16))
130 Объявляет — const FLinearColor LayerSelectionColor = FLinearColor(0.13f, 0.70f, 1.00f);
133 Объявляет — const FTableRowStyle& NormalTableRowStyle = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
135 Вызывает StyleSet->Set("TileMapEditor.LayerBrowser.TableViewRow", FTableRowStyle(NormalTableRowStyle) .SetActiveBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, LayerSelectionColor)) .SetActiveHoveredBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, LayerSelectionColor)) .SetInactiveBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, LayerSelectionColor)) .SetInactiveHoveredBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, LayerSelectionColor)) )
143 Вызывает StyleSet->Set("TileMapEditor.LayerBrowser.SelectionColor", LayerSelectionColor)
145 Вызывает StyleSet->Set("TileMapEditor.TileSetPalette.NothingSelectedText", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("BoldCondensed", 18)) .SetColorAndOpacity(FLinearColor(0.8f, 0.8f, 0.0f, 0.8f)) .SetShadowOffset(FVector2D(1.0f, 1.0f)) .SetShadowColorAndOpacity(FLinearColor(0.0f, 0.0f, 0.0f, 0.9f)) )
152 Вызывает StyleSet->Set("TileMapEditor.SetShowPivot", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_ShowPivot_40x"), Icon40x40))
153 Вызывает StyleSet->Set("TileMapEditor.SetShowPivot.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_ShowPivot_40x"), Icon20x20))
154 Вызывает StyleSet->Set("TileMapEditor.SetShowGrid", new IMAGE_BRUSH(TEXT("Icons/icon_MatEd_Grid_40x"), Icon40x40))
155 Вызывает StyleSet->Set("TileMapEditor.SetShowGrid.Small", new IMAGE_BRUSH(TEXT("Icons/icon_MatEd_Grid_40x"), Icon20x20))
156 Вызывает StyleSet->Set("TileMapEditor.SetShowTileGrid", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_ShowTileGrid_40x"), Icon40x40))
157 Вызывает StyleSet->Set("TileMapEditor.SetShowTileGrid.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_ShowTileGrid_40x"), Icon20x20))
158 Вызывает StyleSet->Set("TileMapEditor.SetShowLayerGrid", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_ShowLayerGrid_40x"), Icon40x40))
159 Вызывает StyleSet->Set("TileMapEditor.SetShowLayerGrid.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_ShowLayerGrid_40x"), Icon20x20))
160 Вызывает StyleSet->Set("TileMapEditor.SetShowTileMapStats", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_ShowStats_40x"), Icon40x40))
161 Вызывает StyleSet->Set("TileMapEditor.SetShowTileMapStats.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileMapEditor/icon_ShowStats_40x"), Icon20x20))
162 Вызывает StyleSet->Set("TileMapEditor.SetShowBounds", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Bounds_40x"), Icon40x40))
163 Вызывает StyleSet->Set("TileMapEditor.SetShowBounds.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Bounds_40x"), Icon20x20))
164 Вызывает StyleSet->Set("TileMapEditor.SetShowCollision", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Collision_40x"), Icon40x40))
165 Вызывает StyleSet->Set("TileMapEditor.SetShowCollision.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Collision_40x"), Icon20x20))
170 Вызывает StyleSet->Set("TileSetEditor.SetShowGrid", new IMAGE_BRUSH(TEXT("Icons/icon_MatEd_Grid_40x"), Icon40x40))
171 Вызывает StyleSet->Set("TileSetEditor.SetShowGrid.Small", new IMAGE_BRUSH(TEXT("Icons/icon_MatEd_Grid_40x"), Icon20x20))
173 Вызывает StyleSet->Set("TileSetEditor.SetShowTileStats", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileSetEditor/icon_ShowStats_40x"), Icon40x40))
174 Вызывает StyleSet->Set("TileSetEditor.SetShowTileStats.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileSetEditor/icon_ShowStats_40x"), Icon20x20))
176 Вызывает StyleSet->Set("TileSetEditor.SetShowTilesWithCollision", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileSetEditor/icon_ShowTilesWithCollision_40x"), Icon40x40))
177 Вызывает StyleSet->Set("TileSetEditor.SetShowTilesWithCollision.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileSetEditor/icon_ShowTilesWithCollision_40x"), Icon20x20))
178 Вызывает StyleSet->Set("TileSetEditor.SetShowTilesWithMetaData", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileSetEditor/icon_ShowTilesWithMetadata_40x"), Icon40x40))
179 Вызывает StyleSet->Set("TileSetEditor.SetShowTilesWithMetaData.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileSetEditor/icon_ShowTilesWithMetadata_40x"), Icon20x20))
181 Вызывает StyleSet->Set("TileSetEditor.ApplyCollisionEdits", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileSetEditor/icon_TileSet_Refresh_40x"), Icon40x40))
182 Вызывает StyleSet->Set("TileSetEditor.ApplyCollisionEdits.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileSetEditor/icon_TileSet_Refresh_40x"), Icon20x20))
184 Вызывает StyleSet->Set("TileSetEditor.SwapTileSetEditorViewports", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileSetEditor/icon_AlternateView_40x"), Icon40x40))
185 Вызывает StyleSet->Set("TileSetEditor.SwapTileSetEditorViewports.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/TileSetEditor/icon_AlternateView_40x"), Icon20x20))
190 Вызывает StyleSet->Set("SpriteEditor.SetShowGrid", new IMAGE_BRUSH(TEXT("Icons/icon_MatEd_Grid_40x"), Icon40x40))
191 Вызывает StyleSet->Set("SpriteEditor.SetShowGrid.Small", new IMAGE_BRUSH(TEXT("Icons/icon_MatEd_Grid_40x"), Icon20x20))
192 Вызывает StyleSet->Set("SpriteEditor.SetShowSourceTexture", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_ShowSpriteSheetButton_40x"), Icon40x40))
193 Вызывает StyleSet->Set("SpriteEditor.SetShowSourceTexture.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_ShowSpriteSheetButton_40x"), Icon20x20))
194 Вызывает StyleSet->Set("SpriteEditor.SetShowBounds", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Bounds_40x"), Icon40x40))
195 Вызывает StyleSet->Set("SpriteEditor.SetShowBounds.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Bounds_40x"), Icon20x20))
196 Вызывает StyleSet->Set("SpriteEditor.SetShowCollision", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Collision_40x"), Icon40x40))
197 Вызывает StyleSet->Set("SpriteEditor.SetShowCollision.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Collision_40x"), Icon20x20))
199 Вызывает StyleSet->Set("SpriteEditor.ExtractSprites", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/SpriteEditor/icon_ExtractSprites_40x"), Icon40x40))
200 Вызывает StyleSet->Set("SpriteEditor.ExtractSprites.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/SpriteEditor/icon_ExtractSprites_40x"), Icon20x20))
201 Вызывает StyleSet->Set("SpriteEditor.ToggleShowRelatedSprites", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/SpriteEditor/icon_ShowOtherSprites_40x"), Icon40x40))
202 Вызывает StyleSet->Set("SpriteEditor.ToggleShowRelatedSprites.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/SpriteEditor/icon_ShowOtherSprites_40x"), Icon20x20))
203 Вызывает StyleSet->Set("SpriteEditor.ToggleShowSpriteNames", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/SpriteEditor/icon_ShowSpriteNames_40x"), Icon40x40))
204 Вызывает StyleSet->Set("SpriteEditor.ToggleShowSpriteNames.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/SpriteEditor/icon_ShowSpriteNames_40x"), Icon20x20))
206 Вызывает StyleSet->Set("SpriteEditor.SetShowSockets", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_ShowSockets_40x"), Icon40x40))
207 Вызывает StyleSet->Set("SpriteEditor.SetShowSockets.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_ShowSockets_40x"), Icon20x20))
208 Вызывает StyleSet->Set("SpriteEditor.SetShowPivot", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_ShowPivot_40x"), Icon40x40))
209 Вызывает StyleSet->Set("SpriteEditor.SetShowPivot.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_ShowPivot_40x"), Icon20x20))
211 Вызывает StyleSet->Set("SpriteEditor.EnterViewMode", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Paper2D_ViewSprite_40x"), Icon40x40))
212 Вызывает StyleSet->Set("SpriteEditor.EnterViewMode.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Paper2D_ViewSprite_40x"), Icon20x20))
213 Вызывает StyleSet->Set("SpriteEditor.EnterCollisionEditMode", new IMAGE_PLUGIN_BRUSH("Icons/icon_Paper2D_EditCollision_40x", Icon40x40))
214 Вызывает StyleSet->Set("SpriteEditor.EnterCollisionEditMode.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_Paper2D_EditCollision_40x", Icon20x20))
215 Вызывает StyleSet->Set("SpriteEditor.EnterSourceRegionEditMode", new IMAGE_PLUGIN_BRUSH("Icons/icon_Paper2D_EditSourceRegion_40x", Icon40x40))
216 Вызывает StyleSet->Set("SpriteEditor.EnterSourceRegionEditMode.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_Paper2D_EditSourceRegion_40x", Icon20x20))
217 Вызывает StyleSet->Set("SpriteEditor.EnterRenderingEditMode", new IMAGE_PLUGIN_BRUSH("Icons/icon_Paper2D_RenderGeom_40x", Icon40x40))
218 Вызывает StyleSet->Set("SpriteEditor.EnterRenderingEditMode.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_Paper2D_RenderGeom_40x", Icon20x20))
219 Вызывает StyleSet->Set("SpriteEditor.SpriteActions", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Icons/SpriteActions"), Icon16x16))
224 Вызывает StyleSet->Set("SpriteGeometryEditor.AddBoxShape", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Paper2D_AddBoxShape_40x"), Icon40x40))
225 Вызывает StyleSet->Set("SpriteGeometryEditor.AddBoxShape.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Paper2D_AddBoxShape_40x"), Icon20x20))
226 Вызывает StyleSet->Set("SpriteGeometryEditor.AddCircleShape", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Paper2D_AddCircleShape_40x"), Icon40x40))
227 Вызывает StyleSet->Set("SpriteGeometryEditor.AddCircleShape.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Paper2D_AddCircleShape_40x"), Icon20x20))
229 Вызывает StyleSet->Set("SpriteGeometryEditor.ToggleAddPolygonMode", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Paper2D_AddPolygon_40x"), Icon40x40))
230 Вызывает StyleSet->Set("SpriteGeometryEditor.ToggleAddPolygonMode.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Paper2D_AddPolygon_40x"), Icon20x20))
232 Вызывает StyleSet->Set("SpriteGeometryEditor.SnapAllVertices", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Paper2D_SnapToPixelGrid_40x"), Icon40x40))
233 Вызывает StyleSet->Set("SpriteGeometryEditor.SnapAllVertices.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Paper2D_SnapToPixelGrid_40x"), Icon20x20))
235 Вызывает StyleSet->Set("SpriteGeometryEditor.SetShowNormals", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Normals_40x"), Icon40x40))
236 Вызывает StyleSet->Set("SpriteGeometryEditor.SetShowNormals.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Normals_40x"), Icon20x20))
241 Вызывает StyleSet->Set("FlipbookEditor.SetShowGrid", new IMAGE_BRUSH(TEXT("Icons/icon_MatEd_Grid_40x"), Icon40x40))
242 Вызывает StyleSet->Set("FlipbookEditor.SetShowGrid.Small", new IMAGE_BRUSH(TEXT("Icons/icon_MatEd_Grid_40x"), Icon20x20))
243 Вызывает StyleSet->Set("FlipbookEditor.SetShowBounds", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Bounds_40x"), Icon40x40))
244 Вызывает StyleSet->Set("FlipbookEditor.SetShowBounds.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Bounds_40x"), Icon20x20))
245 Вызывает StyleSet->Set("FlipbookEditor.SetShowCollision", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Collision_40x"), Icon40x40))
246 Вызывает StyleSet->Set("FlipbookEditor.SetShowCollision.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_Collision_40x"), Icon20x20))
247 Вызывает StyleSet->Set("FlipbookEditor.SetShowPivot", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_ShowPivot_40x"), Icon40x40))
248 Вызывает StyleSet->Set("FlipbookEditor.SetShowPivot.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_ShowPivot_40x"), Icon20x20))
249 Вызывает StyleSet->Set("FlipbookEditor.SetShowSockets", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_ShowSockets_40x"), Icon40x40))
250 Вызывает StyleSet->Set("FlipbookEditor.SetShowSockets.Small", new IMAGE_BRUSH(TEXT("Icons/icon_StaticMeshEd_ShowSockets_40x"), Icon20x20))
252 Вызывает StyleSet->Set("FlipbookEditor.AddKeyFrame", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/FlipbookEditor/icon_Flipbook_AddKey_40x"), Icon40x40))
253 Вызывает StyleSet->Set("FlipbookEditor.AddKeyFrame.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/FlipbookEditor/icon_Flipbook_AddKey_40x"), Icon20x20))
255 Вызывает StyleSet->Set("FlipbookEditor.RegionGrabHandle", new BOX_BRUSH("Sequencer/ScrubHandleWhole", FMargin(6.f / 13.f, 10 / 24.f, 6 / 13.f, 10 / 24.f)))
256 Вызывает StyleSet->Set("FlipbookEditor.RegionBody", new BOX_BRUSH("Common/Scrollbar_Thumb", FMargin(4.f / 16.f)))
257 Вызывает StyleSet->Set("FlipbookEditor.RegionBorder", new BOX_BRUSH("Common/CurrentCellBorder", FMargin(4.f / 16.f), FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)))
262 Вызывает StyleSet->Set("AssetActions.CreateSprite", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Texture_CreateSprite_16x"), Icon16x16))
263 Вызывает StyleSet->Set("AssetActions.ExtractSprites", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Texture_ExtractSprites_16x"), Icon16x16))
264 Вызывает StyleSet->Set("AssetActions.ConfigureForRetroSprites", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Texture_ConfigureForRetroSprites_16x"), Icon16x16))
265 Вызывает StyleSet->Set("AssetActions.CreateTileSet", new IMAGE_PLUGIN_BRUSH(TEXT("Icons/icon_Texture_CreateTileSet_16x"), Icon16x16))
270 Вызывает StyleSet->Set("ClassIcon.PaperSprite", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperSpriteActor_16", Icon16x16))
271 Вызывает StyleSet->Set("ClassThumbnail.PaperSprite", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperSpriteActor_64", Icon64x64))
272 Вызывает StyleSet->Set("ClassIcon.PaperSpriteComponent", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperSpriteActor_16", Icon16x16))
273 Вызывает StyleSet->Set("ClassThumbnail.PaperSpriteComponent", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperSpriteActor_64", Icon64x64))
274 Вызывает StyleSet->Set("ClassIcon.PaperSpriteActor", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperSpriteActor_16", Icon16x16))
275 Вызывает StyleSet->Set("ClassThumbnail.PaperSpriteActor", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperSpriteActor_64", Icon64x64))
278 Вызывает StyleSet->Set("ClassIcon.PaperFlipbook", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperFlipbookActor_16", Icon16x16))
279 Вызывает StyleSet->Set("ClassThumbnail.PaperFlipbook", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperFlipbookActor_64", Icon64x64))
280 Вызывает StyleSet->Set("ClassIcon.PaperFlipbookComponent", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperFlipbookActor_16", Icon16x16))
281 Вызывает StyleSet->Set("ClassThumbnail.PaperFlipbookComponent", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperFlipbookActor_64", Icon64x64))
282 Вызывает StyleSet->Set("ClassIcon.PaperFlipbookActor", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperFlipbookActor_16", Icon16x16))
283 Вызывает StyleSet->Set("ClassThumbnail.PaperFlipbookActor", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperFlipbookActor_64", Icon64x64))
286 Вызывает StyleSet->Set("ClassIcon.PaperTileMap", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTileMapActor_16", Icon16x16))
287 Вызывает StyleSet->Set("ClassThumbnail.PaperTileMap", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTileMapActor_64", Icon64x64))
288 Вызывает StyleSet->Set("ClassIcon.PaperTileMapComponent", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTileMapActor_16", Icon16x16))
289 Вызывает StyleSet->Set("ClassThumbnail.PaperTileMapComponent", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTileMapActor_64", Icon64x64))
290 Вызывает StyleSet->Set("ClassIcon.PaperTileMapActor", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTileMapActor_16", Icon16x16))
291 Вызывает StyleSet->Set("ClassThumbnail.PaperTileMapActor", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTileMapActor_64", Icon64x64))
295 Вызывает StyleSet->Set("ClassIcon.PaperSpriteAtlas", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperSpriteAtlas_16", Icon16x16))
296 Вызывает StyleSet->Set("ClassThumbnail.PaperSpriteAtlas", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperSpriteAtlas_64", Icon64x64))
301 Вызывает StyleSet->Set("ClassIcon.PaperCharacter", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperCharacter_16", Icon16x16))
302 Вызывает StyleSet->Set("ClassThumbnail.PaperCharacter", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperCharacter_64", Icon64x64))
305 Вызывает StyleSet->Set("ClassIcon.PaperTileSet", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTileMapActor_16", Icon16x16))
306 Вызывает StyleSet->Set("ClassThumbnail.PaperTileSet", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTileMapActor_64", Icon64x64))
309 Вызывает StyleSet->Set("ClassIcon.PaperTerrainMaterial", new IMAGE_PLUGIN_BRUSH("Icons/AssetIcons/PaperTerrainMaterial_16x", Icon16x16))
310 Вызывает StyleSet->Set("ClassThumbnail.PaperTerrainMaterial", new IMAGE_PLUGIN_BRUSH("Icons/AssetIcons/PaperTerrainMaterial_64x", Icon64x64))
313 Вызывает StyleSet->Set("ClassIcon.PaperTerrainComponent", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTerrainActor_16", Icon16x16))
314 Вызывает StyleSet->Set("ClassThumbnail.PaperTerrainComponent", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTerrainActor_16", Icon64x64))
315 Вызывает StyleSet->Set("ClassIcon.PaperTerrainActor", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTerrainActor_16", Icon16x16))
316 Вызывает StyleSet->Set("ClassThumbnail.PaperTerrainActor", new IMAGE_PLUGIN_BRUSH_SVG("Icons/AssetIcons/PaperTerrainActor_64", Icon64x64))
319 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-26102"></a>

## FPaperStyle::Shutdown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperStyle.cpp, строка 329 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FPaperStyle::Shutdown()
```

AST · строки 329–337

```
331 Если (StyleSet.IsValid())
333   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
334   Вызывает ensure(StyleSet.IsUnique())
335   Вызывает StyleSet.Reset()
```

<a id="sym-26103"></a>

## FPaperStyle::Initialize

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperStyle.h, строка 10 · prototype

```
void FPaperStyle::Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 125](symbols-0026.md#sym-25836)

<a id="sym-26104"></a>

## FPaperStyle::Shutdown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperStyle.h, строка 12 · prototype

```
void FPaperStyle::Shutdown()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 277](symbols-0026.md#sym-25837)

<a id="sym-26105"></a>

## FPaperStyle::Get

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperStyle.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FPaperStyle::Get()
```

[Разбор связанной реализации](symbols-0027.md#sym-26099)

<a id="sym-26106"></a>

## FPaperStyle::GetStyleSetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperStyle.h, строка 16 · prototype

```
FName FPaperStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0027.md#sym-26100)

<a id="sym-26107"></a>

## FPaperStyle::InContent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperStyle.h, строка 18 · prototype

```
FString FPaperStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0027.md#sym-26098)

<a id="sym-26108"></a>

## UPaperTileMapFactory::UPaperTileMapFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperTileMapFactory.cpp, строка 14 · function

```
UPaperTileMapFactory::UPaperTileMapFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
19 Записывает в SupportedClass значение UPaperTileMap::StaticClass()
```

<a id="sym-26109"></a>

## UPaperTileMapFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperTileMapFactory.cpp, строка 22 · function

```
UObject * UPaperTileMapFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–29

```
24 Объявляет — UPaperTileMap* NewTileMap = NewObject<UPaperTileMap>(InParent, Class, Name, Flags | RF_Transactional);
26 Вызывает GetDefault<UPaperImporterSettings>()->ApplySettingsForTileMapInit(NewTileMap, InitialTileSet)
28 Возвращает NewTileMap
```

<a id="sym-26110"></a>

## UPaperTileMapPromotionFactory::UPaperTileMapPromotionFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperTileMapPromotionFactory.cpp, строка 13 · function

```
UPaperTileMapPromotionFactory::UPaperTileMapPromotionFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bCreateNew значение false
17 Записывает в bEditAfterNew значение true
18 Записывает в SupportedClass значение UPaperTileMap::StaticClass()
```

<a id="sym-26111"></a>

## UPaperTileMapPromotionFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperTileMapPromotionFactory.cpp, строка 21 · function

```
UObject * UPaperTileMapPromotionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 21–28

```
23 Вызывает AssetToRename->SetFlags(Flags | RF_Transactional)
24 Вызывает AssetToRename->Modify()
25 Вызывает AssetToRename->Rename(*Name.ToString(), InParent)
27 Возвращает AssetToRename
```

<a id="sym-26112"></a>

## UPaperTileSetFactory::UPaperTileSetFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperTileSetFactory.cpp, строка 14 · function

```
UPaperTileSetFactory::UPaperTileSetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
19 Записывает в SupportedClass значение UPaperTileSet::StaticClass()
```

<a id="sym-26113"></a>

## UPaperTileSetFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperTileSetFactory.cpp, строка 22 · function

```
UObject * UPaperTileSetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–31

```
24 Объявляет — UPaperTileSet* NewTileSet = NewObject<UPaperTileSet>(InParent, Class, Name, Flags | RF_Transactional);
25 Вызывает NewTileSet->SetTileSheetTexture(InitialTexture)
26 Вызывает NewTileSet->SetBackgroundColor(GetDefault<UTileSetEditorSettings>()->DefaultBackgroundColor)
28 Вызывает NewTileSet->PostEditChange()
30 Возвращает NewTileSet
```

<a id="sym-26114"></a>

## UPaperTileSetThumbnailRenderer::UPaperTileSetThumbnailRenderer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperTileSetThumbnailRenderer.cpp, строка 14 · function

```
UPaperTileSetThumbnailRenderer::UPaperTileSetThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-26115"></a>

## UPaperTileSetThumbnailRenderer::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperTileSetThumbnailRenderer.cpp, строка 19 · function

```
void UPaperTileSetThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 19–109

```
21 Объявляет — UPaperTileSet* TileSet = Cast<UPaperTileSet>(Object);
22 Если ((TileSet != nullptr) && (TileSet->GetTileSheetTexture() != nullptr))
24   Объявляет — UTexture2D* TileSheetTexture = TileSet->GetTileSheetTexture();
25   Объявляет — const bool bUseTranslucentBlend = TileSheetTexture->HasAlphaChannel();
28   Если (bUseTranslucentBlend)
30     Объявляет — static UTexture2D* GridTexture = nullptr;
31     Если (GridTexture == nullptr)
33       Записывает в GridTexture значение LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EngineMaterials/DefaultWhiteGrid.DefaultWhiteGrid"), nullptr, LOAD_None, nullptr)
36     Объявляет — const bool bAlphaBlend = false;
38     Вызывает Canvas->DrawTile( (float)X, (float)Y, (float)Width, (float)Height, 0.0f, 0.0f, 4.0f, 4.0f, FLinearColor::White, GridTexture->GetResource(), bAlphaBlend)
53   Объявляет — const float TextureWidth = TileSheetTexture->GetSurfaceWidth();
54   Объявляет — const float TextureHeight = TileSheetTexture->GetSurfaceHeight();
56   Объявляет — const FIntMargin Margin = TileSet->GetMargin();
58   Объявляет — float FinalX = (float)X;
59   Объявляет — float FinalY = (float)Y;
60   Объявляет — float FinalWidth = (float)Width;
61   Объявляет — float FinalHeight = (float)Height;
62   Объявляет — const float DesiredWidth = TextureWidth - Margin.GetDesiredSize().X;
63   Объявляет — const float DesiredHeight = TextureHeight - Margin.GetDesiredSize().Y;
65   Объявляет — const FLinearColor BlackBarColor(0.0f, 0.0f, 0.0f, 0.5f);
67   Если (DesiredWidth > DesiredHeight)
69     Объявляет — const float ScaleFactor = Width / DesiredWidth;
70     Записывает в FinalHeight значение ScaleFactor * DesiredHeight
71     Обновляет FinalY операцией += с (Height - FinalHeight) * 0.5f
74     Объявляет — const bool bAlphaBlend = true;
75     Вызывает Canvas->DrawTile(X, Y, Width, FinalY-Y, 0, 0, 1, 1, BlackBarColor, GWhiteTexture, bAlphaBlend)
76     Вызывает Canvas->DrawTile(X, FinalY+FinalHeight, Width, Height-FinalHeight, 0, 0, 1, 1, BlackBarColor, GWhiteTexture, bAlphaBlend)
78   Иначе
80     Объявляет — const float ScaleFactor = Height / DesiredHeight;
81     Записывает в FinalWidth значение ScaleFactor * DesiredWidth
82     Обновляет FinalX операцией += с (Width - FinalWidth) * 0.5f
85     Объявляет — const bool bAlphaBlend = true;
86     Вызывает Canvas->DrawTile(X, Y, FinalX-X, Height, 0, 0, 1, 1, BlackBarColor, GWhiteTexture, bAlphaBlend)
87     Вызывает Canvas->DrawTile(FinalX+FinalWidth, Y, Width-FinalWidth, Height, 0, 0, 1, 1, BlackBarColor, GWhiteTexture, bAlphaBlend)
91   Объявляет — const float InvWidth = 1.0f / TextureWidth;
92   Объявляет — const float InvHeight = 1.0f / TextureHeight;
93   Вызывает Canvas->DrawTile( FinalX, FinalY, FinalWidth, FinalHeight, Margin.Left * InvWidth, Margin.Top * InvHeight, (TextureWidth - Margin.Right) * InvWidth, (TextureHeight - Margin.Bottom) * InvHeight, FLinearColor::White, TileSheetTexture->GetResource(), bUseTranslucentBlend)
```

<a id="sym-26116"></a>

## FZoomLevelEntry::FZoomLevelEntry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 18 · function

```
FZoomLevelEntry::FZoomLevelEntry(float InZoomAmount,const FText & InDisplayText)
```

AST · строки 18–22

```
19 Инициализирует — : DisplayText(FText::Format(NSLOCTEXT("PaperEditor", "Zoom", "Zoom {0}"), InDisplayText)) , ZoomAmount(InZoomAmount)
21 Пустое тело функции.
```

<a id="sym-26117"></a>

## GetZoomLevel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 28 · function

```
const FZoomLevelEntry & GetZoomLevel(int Index)
```

Границы Ctags · строки 28–51

```
30 Объявляет — static const FZoomLevelEntry ZoomLevels[NumZoomLevels] = { FZoomLevelEntry(0.03125f, NSLOCTEXT("PaperEditor", "ZoomLevel_1_32", "1:32")), FZoomLevelEntry(0.0625f, NSLOCTEXT("PaperEditor", "ZoomLevel_1_16", "1:16")), FZoomLevelEntry(0.125f, NSLOCTEXT("PaperEditor", "ZoomLevel_1_8", "1:8")), FZoomLevelEntry(0.250f, NSLOCTEXT("PaperEditor", "ZoomLevel_1_4", "1:4")), FZoomLevelEntry(0.500f, NSLOCTEXT("PaperEditor", "ZoomLevel_1_2", "1:2")), FZoomLevelEntry(0.750f, NSLOCTEXT("PaperEditor", "ZoomLevel_3_4", "3:4")), FZoomLevelEntry(0.875f, NSLOCTEXT("PaperEditor", "ZoomLevel_7_8", "7:8")), FZoomLevelEntry(1.000f, NSLOCTEXT("PaperEditor", "ZoomLevel_1_1", "1:1")), FZoomLevelEntry(2.000f, NSLOCTEXT("PaperEditor", "ZoomLevel_2x", "2x")), FZoomLevelEntry(3.000f, NSLOCTEXT("PaperEditor", "ZoomLevel_3x", "3x")), FZoomLevelEntry(4.500f, NSLOCTEXT("PaperEditor", "ZoomLevel_4x", "4x")), FZoomLevelEntry(5.000f, NSLOCTEXT("PaperEditor", "ZoomLevel_5x", "5x")), FZoomLevelEntry(6.000f, NSLOCTEXT("PaperEditor", "ZoomLevel_6x", "6x")), FZoomLevelEntry(7.000f, NSLOCTEXT("PaperEditor", "ZoomLevel_7x", "7x")), FZoomLevelEntry(8.000f, NSLOCTEXT("PaperEditor", "ZoomLevel_8x", "8x")), FZoomLevelEntry(16.000f, NSLOCTEXT("PaperEditor", "ZoomLevel_16x", "16x")), FZoomLevelEntry(32.000f, NSLOCTEXT("PaperEditor", "ZoomLevel_32x", "32x")) };
50 Возвращает ZoomLevels[Index]
```

<a id="sym-26118"></a>

## SPaperEditorViewport::~SPaperEditorViewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 56 · function

```
SPaperEditorViewport::~SPaperEditorViewport()
```

Передаёт управление PaperViewportClient.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает PaperViewportClient.Reset()
```

<a id="sym-26119"></a>

## SPaperEditorViewport::MakeEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 61 · function

```
TSharedRef<FEditorViewportClient> SPaperEditorViewport::MakeEditorViewportClient()
```

Возвращает результат PaperViewportClient.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает PaperViewportClient.ToSharedRef()
```

<a id="sym-26120"></a>

## SPaperEditorViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 66 · function

```
void SPaperEditorViewport::Construct(const FArguments & InArgs,TSharedRef<FPaperEditorViewportClient> InViewportClient)
```

AST · строки 66–125

```
68 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
70 Записывает в PaperViewportClient значение InViewportClient
71 Вызывает PaperViewportClient->SetRealtime(false)
73 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
76 Операция — ViewportOverlay->AddSlot() .Padding(5) .VAlign(VAlign_Top) [ SNew(STextBlock) .TextStyle(FPaperStyle::Get(), "Paper2D.Common.ViewportZoomTextStyle") .Text(this, &SPaperEditorViewport::GetZoomText) .ColorAndOpacity(this, &SPaperEditorViewport::GetZoomTextColorAndOpacity) ]
87 Операция — ViewportOverlay->AddSlot() .VAlign(VAlign_Top) [ SNew(SBorder) .BorderImage(FPaperStyle::Get()->GetBrush("Paper2D.Common.ViewportTitleBackground")) .HAlign(HAlign_Fill) .Visibility(EVisibility::HitTestInvisible) [ SNew(SVerticalBox) // Title text/icon +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .TextStyle(FPaperStyle::Get(), "Paper2D.Common.ViewportTitleTextStyle") .Text(this, &SPaperEditorViewport::GetTitleText) ] ] ] ]
113 Записывает в ZoomLevel значение DefaultZoomLevel
114 Записывает в PreviousZoomLevel значение DefaultZoomLevel
115 Записывает в ViewOffset значение FVector2D::ZeroVector
116 Записывает в TotalMouseDelta значение 0
118 Записывает в bIsPanning значение false
120 Записывает в ZoomLevelFade значение FCurveSequence( 0.0f, 0.75f )
121 Вызывает ZoomLevelFade.Play(this->AsShared())
123 Записывает в DeferredPanPosition значение FVector2D::ZeroVector
124 Записывает в bRequestDeferredPan значение false
```

<a id="sym-26121"></a>

## SPaperEditorViewport::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 127 · function

```
void SPaperEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 127–171

```
130 Если (bRequestDeferredPan)
132   Записывает в bRequestDeferredPan значение false
133   Вызывает UpdateViewOffset(AllottedGeometry, DeferredPanPosition)
136 Если (!HasMouseCapture())
138   Записывает в bShowSoftwareCursor значение false
139   Записывает в bIsPanning значение false
142 Вызывает PaperViewportClient->SetZoomPos( ViewOffset, GetZoomAmount() )
143 Записывает в PaperViewportClient->bNeedsRedraw значение true
145 Объявляет — bool bSelectionModified = false;
146 Если (Marquee.IsValid())
148   Записывает в bSelectionModified значение true
150   Вызывает OnSelectionChanged.ExecuteIfBound(Marquee, true)
153 Если (bSelectionModified || bIsPanning || FSlateThrottleManager::Get().IsAllowingExpensiveTasks())
156   Вызывает PaperViewportClient->SelectionRectangles.Empty()
158   Если (Marquee.IsValid())
160     Объявляет — FViewportSelectionRectangle& Rect = *(new (PaperViewportClient->SelectionRectangles) FViewportSelectionRectangle);
161     Записывает в Rect.Color значение FColorList::Yellow
162     Записывает в Rect.Color.A значение 0.45f
163     Записывает в Rect.TopLeft значение Marquee.Rect.GetUpperLeft()
164     Записывает в Rect.Dimensions значение Marquee.Rect.GetSize()
168   Вызывает PaperViewportClient->Tick(InDeltaTime)
169   Вызывает GEditor->UpdateSingleViewportClient(PaperViewportClient.Get(), /*bInAllowNonRealtimeViewportToDraw=*/ true, /*bLinkedOrthoMovement=*/ false)
```

<a id="sym-26122"></a>

## SPaperEditorViewport::OnMouseButtonDown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 173 · function

```
FReply SPaperEditorViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 173–207

```
175 Записывает в TotalMouseDelta значение 0
177 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
180   Объявляет — FReply ReplyState = FReply::Handled();
181   Вызывает ReplyState.CaptureMouse( SharedThis(this) )
182   Вызывает ReplyState.UseHighPrecisionMouseMovement( SharedThis(this) )
184   Записывает в SoftwareCursorPosition значение PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) * MyGeometry.Scale )
189   Возвращает ReplyState
191 Иначе
191   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
194     Объявляет — const FVector2D GraphMousePos = PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) * MyGeometry.Scale );
195     Вызывает Marquee.Start( GraphMousePos, FMarqueeOperation::OperationTypeFromMouseEvent(MouseEvent) )
198     Вызывает OnSelectionChanged.ExecuteIfBound(Marquee, true)
199     Вызывает PaperViewportClient->Invalidate()
201     Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
203   Иначе
205     Возвращает FReply::Unhandled()
```

<a id="sym-26123"></a>

## SPaperEditorViewport::OnMouseButtonUp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 209 · function

```
FReply SPaperEditorViewport::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 209–302

```
214 Объявляет — const bool bCursorInDeadZone = TotalMouseDelta <= FSlateApplication::Get().GetDragTriggerDistance();
216 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
218   Объявляет — FReply ReplyState = FReply::Handled();
220   Если (HasMouseCapture())
222     Объявляет — FSlateRect ThisPanelScreenSpaceRect = MyGeometry.GetLayoutBoundingRect();
223     Объявляет — const FVector2D ScreenSpaceCursorPos = MyGeometry.LocalToAbsolute( GraphCoordToPanelCoord( SoftwareCursorPosition ) / MyGeometry.Scale );
225     Объявляет — FIntPoint BestPositionInViewport( FMath::RoundToInt( FMath::Clamp( ScreenSpaceCursorPos.X, ThisPanelScreenSpaceRect.Left, ThisPanelScreenSpaceRect.Right ) ), FMath::RoundToInt( FMath::Clamp( ScreenSpaceCursorPos.Y, ThisPanelScreenSpaceRect.Top, ThisPanelScreenSpaceRect.Bottom ) ) );
230     Если (!bCursorInDeadZone)
232       Вызывает ReplyState.SetMousePos(BestPositionInViewport)
236   Объявляет — TSharedPtr<SWidget> WidgetToFocus;
237   Если (bCursorInDeadZone)
242   Записывает в bShowSoftwareCursor значение false
244   Записывает в bIsPanning значение false
245   Возвращает (WidgetToFocus.IsValid()) ? ReplyState.ReleaseMouseCapture().SetUserFocus(WidgetToFocus.ToSharedRef(), EFocusCause::SetDirectly) : ReplyState.ReleaseMouseCapture()
249 Иначе
249   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
251     Если (OnHandleLeftMouseRelease(MyGeometry, MouseEvent))
255     Иначе
255       Если (bCursorInDeadZone)
269         Если (HasMouseCapture())
278       Иначе
278         Если (Marquee.IsValid())
282           Вызывает OnSelectionChanged.ExecuteIfBound(Marquee, true)
286     Записывает в Marquee значение FMarqueeOperation()
288     Если (bIsPanning)
292       Возвращает FReply::Handled()
294     Иначе
297       Возвращает FReply::Handled().ReleaseMouseCapture()
301 Возвращает FReply::Unhandled()
```

<a id="sym-26124"></a>

## SPaperEditorViewport::OnMouseMove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 304 · function

```
FReply SPaperEditorViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 304–349

```
306 Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
307 Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
309 Если (HasMouseCapture())
312   Объявляет — const FVector2D CursorDelta = MouseEvent.GetCursorDelta();
313   Обновляет TotalMouseDelta операцией += с CursorDelta.Size()
315   Если (bIsRightMouseButtonDown)
317     Объявляет — FReply ReplyState = FReply::Handled();
319     Если (!CursorDelta.IsZero())
321       Записывает в bShowSoftwareCursor значение true
324     Записывает в bIsPanning значение true
325     Обновляет ViewOffset операцией -= с CursorDelta / GetZoomAmount()
327     Возвращает ReplyState
329   Иначе
329     Если (bIsLeftMouseButtonDown)
334       Вызывает UpdateViewOffset(MyGeometry, MouseEvent.GetScreenSpacePosition())
336       Объявляет — const bool bCursorInDeadZone = TotalMouseDelta <= FSlateApplication::Get().GetDragTriggerDistance();
340       Объявляет — const FVector2D GraphMousePos = PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) * MyGeometry.Scale );
341       Вызывает Marquee.Rect.UpdateEndPoint(GraphMousePos)
343       Возвращает FReply::Handled()
348 Возвращает FReply::Unhandled()
```

<a id="sym-26125"></a>

## SPaperEditorViewport::OnMouseWheel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 351 · function

```
FReply SPaperEditorViewport::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 351–380

```
354 Объявляет — const FVector2D WidgetSpaceCursorPos = MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) * MyGeometry.Scale;
355 Объявляет — FVector2D PointToMaintainGraphSpace = PanelCoordToGraphCoord( WidgetSpaceCursorPos );
358 Объявляет — const int32 ZoomLevelDelta = FMath::FloorToInt(MouseEvent.GetWheelDelta());
360 Объявляет — const bool bAllowFullZoomRange = true;
361 Объявляет — const float OldZoomLevel = ZoomLevel;
363 Если (bAllowFullZoomRange)
365   Записывает в ZoomLevel значение FMath::Clamp( ZoomLevel + ZoomLevelDelta, 0, NumZoomLevels-1 )
367 Иначе
370   Записывает в ZoomLevel значение FMath::Clamp( ZoomLevel + ZoomLevelDelta, 0, DefaultZoomLevel )
373 Вызывает ZoomLevelFade.Play(this->AsShared())
377 Записывает в ViewOffset значение PointToMaintainGraphSpace - WidgetSpaceCursorPos / GetZoomAmount()
379 Возвращает FReply::Handled()
```

<a id="sym-26126"></a>

## SPaperEditorViewport::OnCursorQuery

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 382 · function

```
FCursorReply SPaperEditorViewport::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 382–387

```
384 Возвращает bShowSoftwareCursor ? FCursorReply::Cursor( EMouseCursor::None ) : FCursorReply::Cursor( EMouseCursor::Default )
```

<a id="sym-26127"></a>

## SPaperEditorViewport::FindNearestZoomLevel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 389 · function

```
int32 SPaperEditorViewport::FindNearestZoomLevel(float InZoomAmount,bool bRoundDown) const
```

AST · строки 389–419

```
391 Объявляет — bool bFoundItem = false;
392 Объявляет — int32 Result = 0;
394 Цикл — for (int32 ZoomLevelIndex=0; ZoomLevelIndex < NumZoomLevels; ++ZoomLevelIndex)
396   Если (InZoomAmount <= GetZoomLevel(ZoomLevelIndex).ZoomAmount)
398     Записывает в Result значение ZoomLevelIndex
399     Записывает в bFoundItem значение true
400     Выходит из ближайшего цикла или switch — break;
404 Если (!bFoundItem)
406   Возвращает DefaultZoomLevel
408 Иначе
410   Если (bFoundItem && bRoundDown && (Result > 0))
412     Возвращает Result - 1
414   Иначе
416     Возвращает Result
```

<a id="sym-26128"></a>

## SPaperEditorViewport::GetZoomAmount

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 421 · function

```
float SPaperEditorViewport::GetZoomAmount() const
```

AST · строки 421–424

```
423 Возвращает GetZoomLevel(ZoomLevel).ZoomAmount
```

<a id="sym-26129"></a>

## SPaperEditorViewport::GetZoomText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 426 · function

```
FText SPaperEditorViewport::GetZoomText() const
```

AST · строки 426–429

```
428 Возвращает GetZoomLevel(ZoomLevel).DisplayText
```

<a id="sym-26130"></a>

## SPaperEditorViewport::GetZoomTextColorAndOpacity

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 431 · function

```
FSlateColor SPaperEditorViewport::GetZoomTextColorAndOpacity() const
```

AST · строки 431–434

```
433 Возвращает FLinearColor( 1, 1, 1, 1.25f - ZoomLevelFade.GetLerp() * 0.75f )
```

<a id="sym-26131"></a>

## SPaperEditorViewport::GetViewOffset

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 436 · function

```
FVector2D SPaperEditorViewport::GetViewOffset() const
```

AST · строки 436–439

```
438 Возвращает ViewOffset
```

<a id="sym-26132"></a>

## SPaperEditorViewport::ComputeEdgePanAmount

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 441 · function

```
FVector2D SPaperEditorViewport::ComputeEdgePanAmount(const FGeometry & MyGeometry,const FVector2D & TargetPosition)
```

AST · строки 441–477

```
444 Объявляет — static const float EdgePanSpeedCoefficient = 0.1f;
447 Объявляет — static const float MinPanSpeed = 5.0f;
450 Объявляет — static const float EdgePanForgivenessZone = 30.0f;
452 Объявляет — const FVector2D LocalCursorPos = MyGeometry.AbsoluteToLocal( TargetPosition );
457 Объявляет — FVector2D EdgePanThisTick(0,0);
458 Если ( LocalCursorPos.X <= EdgePanForgivenessZone )
460   Обновляет EdgePanThisTick.X операцией += с FMath::Min( -MinPanSpeed, EdgePanSpeedCoefficient * (EdgePanForgivenessZone - LocalCursorPos.X) )
462 Иначе
462   Если ( LocalCursorPos.X >= MyGeometry.Size.X - EdgePanForgivenessZone )
464     Записывает в EdgePanThisTick.X значение FMath::Max( MinPanSpeed, EdgePanSpeedCoefficient * (MyGeometry.Size.X - EdgePanForgivenessZone - LocalCursorPos.X) )
467 Если ( LocalCursorPos.Y <= EdgePanForgivenessZone )
469   Обновляет EdgePanThisTick.Y операцией += с FMath::Min( -MinPanSpeed, EdgePanSpeedCoefficient * (EdgePanForgivenessZone - LocalCursorPos.Y) )
471 Иначе
471   Если ( LocalCursorPos.Y >= MyGeometry.Size.Y - EdgePanForgivenessZone )
473     Записывает в EdgePanThisTick.Y значение FMath::Max( MinPanSpeed, EdgePanSpeedCoefficient * (MyGeometry.Size.Y - EdgePanForgivenessZone - LocalCursorPos.Y) )
476 Возвращает EdgePanThisTick
```

<a id="sym-26133"></a>

## SPaperEditorViewport::UpdateViewOffset

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 479 · function

```
void SPaperEditorViewport::UpdateViewOffset(const FGeometry & MyGeometry,const FVector2D & TargetPosition)
```

AST · строки 479–483

```
481 Объявляет — const FVector2D PanAmount = ComputeEdgePanAmount( MyGeometry, TargetPosition ) / GetZoomAmount();
482 Обновляет ViewOffset операцией += с PanAmount
```

<a id="sym-26134"></a>

## SPaperEditorViewport::RequestDeferredPan

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 485 · function

```
void SPaperEditorViewport::RequestDeferredPan(const FVector2D & UpdatePosition)
```

AST · строки 485–489

```
487 Записывает в bRequestDeferredPan значение true
488 Записывает в DeferredPanPosition значение UpdatePosition
```

<a id="sym-26135"></a>

## SPaperEditorViewport::GraphCoordToPanelCoord

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 491 · function

```
FVector2D SPaperEditorViewport::GraphCoordToPanelCoord(const FVector2D & GraphSpaceCoordinate) const
```

AST · строки 491–494

```
493 Возвращает (GraphSpaceCoordinate - GetViewOffset()) * GetZoomAmount()
```

<a id="sym-26136"></a>

## SPaperEditorViewport::PanelCoordToGraphCoord

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 496 · function

```
FVector2D SPaperEditorViewport::PanelCoordToGraphCoord(const FVector2D & PanelSpaceCoordinate) const
```

AST · строки 496–499

```
498 Возвращает PanelSpaceCoordinate / GetZoomAmount() + GetViewOffset()
```

<a id="sym-26137"></a>

## SPaperEditorViewport::PanelRectToGraphRect

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 501 · function

```
FSlateRect SPaperEditorViewport::PanelRectToGraphRect(const FSlateRect & PanelSpaceRect) const
```

AST · строки 501–509

```
503 Объявляет — FVector2D UpperLeft = PanelCoordToGraphCoord( FVector2D(PanelSpaceRect.Left, PanelSpaceRect.Top) );
504 Объявляет — FVector2D LowerRight = PanelCoordToGraphCoord( FVector2D(PanelSpaceRect.Right, PanelSpaceRect.Bottom) );
506 Возвращает FSlateRect( UpperLeft.X, UpperLeft.Y, LowerRight.X, LowerRight.Y )
```

<a id="sym-26138"></a>

## SPaperEditorViewport::PaintSoftwareCursor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 511 · function

```
void SPaperEditorViewport::PaintSoftwareCursor(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId) const
```

AST · строки 511–524

```
513 Если (bShowSoftwareCursor)
515   Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush(TEXT("SoftwareCursor_Grab"));
516   Объявляет — const FVector2D CursorSize = Brush->ImageSize / AllottedGeometry.Scale;
518   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId, AllottedGeometry.ToPaintGeometry( CursorSize, FSlateLayoutTransform(GraphCoordToPanelCoord(SoftwareCursorPosition) / AllottedGeometry.Scale - ( CursorSize * .5f )) ), Brush)
```

<a id="sym-26139"></a>

## SPaperEditorViewport::OnPaint

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 526 · function

```
int32 SPaperEditorViewport::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 526–534

```
528 Объявляет — int32 MaxLayerId = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
530 Операция — ++MaxLayerId
531 Вызывает PaintSoftwareCursor(AllottedGeometry, MyCullingRect, OutDrawElements, MaxLayerId)
533 Возвращает MaxLayerId
```

<a id="sym-26140"></a>

## SPaperEditorViewport::GetTitleText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.cpp, строка 536 · function

```
FText SPaperEditorViewport::GetTitleText() const
```

Возвращает результат NSLOCTEXT с аргументами "PaperEditor", "TileSetPaletteTitle", "tile set palette". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает NSLOCTEXT("PaperEditor", "TileSetPaletteTitle", "tile set palette")
```

<a id="sym-26141"></a>

## FMarqueeOperation::FMarqueeOperation

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 17 · function

```
FMarqueeOperation::FMarqueeOperation()
```

AST · строки 17–20

```
18 Инициализирует — : Operation(Add)
19 Пустое тело функции.
```

<a id="sym-26142"></a>

## FMarqueeOperation::IsValid

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 32 · function

```
bool FMarqueeOperation::IsValid() const
```

Возвращает результат Rect.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Rect.IsValid()
```

<a id="sym-26143"></a>

## FMarqueeOperation::Start

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 37 · function

```
void FMarqueeOperation::Start(const FVector2D & InStartLocation,FMarqueeOperation::Type InOperationType)
```

AST · строки 37–41

```
39 Записывает в Rect значение FMarqueeRect(InStartLocation)
40 Записывает в Operation значение InOperationType
```

<a id="sym-26144"></a>

## FMarqueeOperation::End

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 43 · function

```
void FMarqueeOperation::End()
```

AST · строки 43–46

```
45 Записывает в Rect значение FMarqueeRect()
```

<a id="sym-26145"></a>

## FMarqueeOperation::OperationTypeFromMouseEvent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 50 · function

```
FMarqueeOperation::Type FMarqueeOperation::OperationTypeFromMouseEvent(const FPointerEvent & MouseEvent)
```

AST · строки 50–64

```
52 Если (MouseEvent.IsControlDown())
54   Возвращает FMarqueeOperation::Toggle
56 Иначе
56   Если (MouseEvent.IsShiftDown())
58     Возвращает FMarqueeOperation::Add
60   Иначе
62     Возвращает FMarqueeOperation::Replace
```

<a id="sym-26146"></a>

## SPaperEditorViewport::DECLARE_DELEGATE_TwoParams

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 80 · prototype

```
SPaperEditorViewport::DECLARE_DELEGATE_TwoParams(FOnSelectionChanged,FMarqueeOperation,bool)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,FMarqueeOperation,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-26147"></a>

## SPaperEditorViewport::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 82 · function

```
SPaperEditorViewport::SLATE_BEGIN_ARGS(SPaperEditorViewport)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-26148"></a>

## SPaperEditorViewport::SLATE_EVENT

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 83 · prototype

```
SPaperEditorViewport::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-26149"></a>

## SPaperEditorViewport::~SPaperEditorViewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 87 · prototype

```
SLATE_END_ARGS () SPaperEditorViewport::~SPaperEditorViewport()
```

Комментарий исходника

```
Destructor
```

<a id="sym-26150"></a>

## SPaperEditorViewport::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 90 · prototype

```
void SPaperEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0027.md#sym-26121)

Комментарий исходника

```
SWidget interface
```

<a id="sym-26151"></a>

## SPaperEditorViewport::OnMouseButtonDown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 91 · prototype

```
FReply SPaperEditorViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0027.md#sym-26122)

<a id="sym-26152"></a>

## SPaperEditorViewport::OnMouseButtonUp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 92 · prototype

```
FReply SPaperEditorViewport::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0027.md#sym-26123)

<a id="sym-26153"></a>

## SPaperEditorViewport::OnMouseMove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 93 · prototype

```
FReply SPaperEditorViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0027.md#sym-26124)

<a id="sym-26154"></a>

## SPaperEditorViewport::OnMouseWheel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 94 · prototype

```
FReply SPaperEditorViewport::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0027.md#sym-26125)

<a id="sym-26155"></a>

## SPaperEditorViewport::OnCursorQuery

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 95 · prototype

```
FCursorReply SPaperEditorViewport::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26126)

<a id="sym-26156"></a>

## SPaperEditorViewport::OnPaint

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 96 · prototype

```
int32 SPaperEditorViewport::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26139)

<a id="sym-26157"></a>

## SPaperEditorViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 99 · prototype

```
void SPaperEditorViewport::Construct(const FArguments & InArgs,TSharedRef<class FPaperEditorViewportClient> InViewportClient)
```

[Разбор связанной реализации](symbols-0027.md#sym-26120)

<a id="sym-26158"></a>

## SPaperEditorViewport::GetZoomAmount

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 101 · prototype

```
float SPaperEditorViewport::GetZoomAmount() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26128)

<a id="sym-26159"></a>

## SPaperEditorViewport::GetZoomText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 102 · prototype

```
FText SPaperEditorViewport::GetZoomText() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26129)

<a id="sym-26160"></a>

## SPaperEditorViewport::GetZoomTextColorAndOpacity

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 103 · prototype

```
FSlateColor SPaperEditorViewport::GetZoomTextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26130)

<a id="sym-26161"></a>

## SPaperEditorViewport::GetViewOffset

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 104 · prototype

```
FVector2D SPaperEditorViewport::GetViewOffset() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26131)

<a id="sym-26162"></a>

## SPaperEditorViewport::MakeEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 109 · prototype

```
TSharedRef<FEditorViewportClient> SPaperEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0027.md#sym-26119)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-26163"></a>

## SPaperEditorViewport::FindNearestZoomLevel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 113 · prototype

```
int32 SPaperEditorViewport::FindNearestZoomLevel(float InZoomAmount,bool bRoundDown) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26127)

<a id="sym-26164"></a>

## SPaperEditorViewport::ComputeEdgePanAmount

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 116 · prototype

```
FVector2D SPaperEditorViewport::ComputeEdgePanAmount(const FGeometry & MyGeometry,const FVector2D & TargetPosition)
```

[Разбор связанной реализации](symbols-0027.md#sym-26132)

<a id="sym-26165"></a>

## SPaperEditorViewport::UpdateViewOffset

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 117 · prototype

```
void SPaperEditorViewport::UpdateViewOffset(const FGeometry & MyGeometry,const FVector2D & TargetPosition)
```

[Разбор связанной реализации](symbols-0027.md#sym-26133)

<a id="sym-26166"></a>

## SPaperEditorViewport::RequestDeferredPan

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 118 · prototype

```
void SPaperEditorViewport::RequestDeferredPan(const FVector2D & UpdatePosition)
```

[Разбор связанной реализации](symbols-0027.md#sym-26134)

<a id="sym-26167"></a>

## SPaperEditorViewport::GraphCoordToPanelCoord

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 119 · prototype

```
FVector2D SPaperEditorViewport::GraphCoordToPanelCoord(const FVector2D & GraphSpaceCoordinate) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26135)

<a id="sym-26168"></a>

## SPaperEditorViewport::PanelCoordToGraphCoord

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 120 · prototype

```
FVector2D SPaperEditorViewport::PanelCoordToGraphCoord(const FVector2D & PanelSpaceCoordinate) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26136)

<a id="sym-26169"></a>

## SPaperEditorViewport::PanelRectToGraphRect

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 121 · prototype

```
FSlateRect SPaperEditorViewport::PanelRectToGraphRect(const FSlateRect & PanelSpaceRect) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26137)

<a id="sym-26170"></a>

## SPaperEditorViewport::OnHandleLeftMouseRelease

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 122 · function

```
bool SPaperEditorViewport::OnHandleLeftMouseRelease(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–122

```
122 Возвращает false
```

<a id="sym-26171"></a>

## SPaperEditorViewport::PaintSoftwareCursor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 124 · prototype

```
void SPaperEditorViewport::PaintSoftwareCursor(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26138)

<a id="sym-26172"></a>

## SPaperEditorViewport::GetTitleText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SPaperEditorViewport.h, строка 126 · prototype

```
FText SPaperEditorViewport::GetTitleText() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26140)

<a id="sym-26173"></a>

## FSpriteAssetTypeActions::FSpriteAssetTypeActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.cpp, строка 20 · function

```
FSpriteAssetTypeActions::FSpriteAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

AST · строки 20–23

```
21 Инициализирует — : MyAssetCategory(InAssetCategory)
22 Пустое тело функции.
```

<a id="sym-26174"></a>

## FSpriteAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.cpp, строка 25 · function

```
FText FSpriteAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "FSpriteAssetTypeActionsName", "Sprite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("FSpriteAssetTypeActionsName", "Sprite")
```

<a id="sym-26175"></a>

## FSpriteAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.cpp, строка 30 · function

```
FColor FSpriteAssetTypeActions::GetTypeColor() const
```

AST · строки 30–33

```
32 Возвращает FColor::Cyan
```

<a id="sym-26176"></a>

## FSpriteAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.cpp, строка 35 · function

```
UClass * FSpriteAssetTypeActions::GetSupportedClass() const
```

Возвращает результат UPaperSprite::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает UPaperSprite::StaticClass()
```

<a id="sym-26177"></a>

## FSpriteAssetTypeActions::OpenAssetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.cpp, строка 40 · function

```
void FSpriteAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 40–52

```
42 Объявляет — const EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
44 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
46   Если (UPaperSprite* Sprite = Cast<UPaperSprite>(*ObjIt))
48     Объявляет — TSharedRef<FSpriteEditor> NewSpriteEditor(new FSpriteEditor());
49     Вызывает NewSpriteEditor->InitSpriteEditor(Mode, EditWithinLevelEditor, Sprite)
```

<a id="sym-26178"></a>

## FSpriteAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.cpp, строка 54 · function

```
uint32 FSpriteAssetTypeActions::GetCategories()
```

AST · строки 54–57

```
56 Возвращает MyAssetCategory
```

<a id="sym-26179"></a>

## FSpriteAssetTypeActions::GetActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.cpp, строка 59 · function

```
void FSpriteAssetTypeActions::GetActions(const TArray<UObject * > & InObjects,FToolMenuSection & Section)
```

AST · строки 59–73

```
61 Объявляет — auto Sprites = GetTypedWeakObjectPtrs<UPaperSprite>(InObjects);
63 Вызывает Section.AddMenuEntry( "Sprite_CreateFlipbook", LOCTEXT("Sprite_CreateFlipbook", "Create Flipbook"), LOCTEXT("Sprite_CreateFlipbookTooltip", "Creates flipbooks from the selected sprites."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.PaperFlipbook"), FUIAction( FExecuteAction::CreateSP(this, &FSpriteAssetTypeActions::ExecuteCreateFlipbook, Sprites), FCanExecuteAction() ) )
```

<a id="sym-26180"></a>

## FSpriteAssetTypeActions::ExecuteCreateFlipbook

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.cpp, строка 78 · function

```
void FSpriteAssetTypeActions::ExecuteCreateFlipbook(TArray<TWeakObjectPtr<UPaperSprite>> Objects)
```

AST · строки 78–158

```
80 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
81 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
82 Объявляет — TArray<UPaperSprite*> AllSprites;
84 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
86   Объявляет — UPaperSprite* Object = (*ObjIt).Get();
87   Если (Object && Object->IsValidLowLevel())
89     Вызывает AllSprites.Add(Object)
93 Объявляет — TMap<FString, TArray<UPaperSprite*> > SpriteFlipbookMap;
94 Вызывает FPaperFlipbookHelpers::ExtractFlipbooksFromSprites(/*out*/SpriteFlipbookMap, AllSprites, TArray<FString>())
95 Объявляет — TArray<UObject*> ObjectsToSync;
97 Если (SpriteFlipbookMap.Num() > 0)
99   Вызывает GWarn->BeginSlowTask(NSLOCTEXT("Paper2D", "Paper2D_CreateFlipbooks", "Creating flipbooks from selection"), true, true)
101   Объявляет — int Progress = 0;
102   Объявляет — int TotalProgress = SpriteFlipbookMap.Num();
105   Объявляет — bool bOneFlipbookCreated = SpriteFlipbookMap.Num() == 1;
106   Перебор — for (auto Iter : SpriteFlipbookMap)
108     Вызывает GWarn->UpdateProgress(Progress++, TotalProgress)
110     Объявляет — const FString& FlipbookName = Iter.Key;
111     Объявляет — TArray<UPaperSprite*> Sprites = Iter.Value;
113     Объявляет — const FString SpritePathName = AllSprites[0]->GetOutermost()->GetPathName();
114     Объявляет — const FString LongPackagePath = FPackageName::GetLongPackagePath(AllSprites[0]->GetOutermost()->GetPathName());
116     Объявляет — const FString NewFlipBookDefaultPath = LongPackagePath + TEXT("/") + FlipbookName;
117     Объявляет — FString DefaultSuffix;
118     Объявляет — FString AssetName;
119     Объявляет — FString PackageName;
121     Объявляет — UPaperFlipbookFactory* FlipbookFactory = NewObject<UPaperFlipbookFactory>();
122     Цикл — for (int32 SpriteIndex = 0; SpriteIndex < Sprites.Num(); ++SpriteIndex)
124       Объявляет — UPaperSprite* Sprite = Sprites[SpriteIndex];
125       Объявляет — FPaperFlipbookKeyFrame* KeyFrame = new (FlipbookFactory->KeyFrames) FPaperFlipbookKeyFrame();
126       Записывает в KeyFrame->Sprite значение Sprite
127       Записывает в KeyFrame->FrameRun значение 1
130     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(NewFlipBookDefaultPath, DefaultSuffix, /*out*/ PackageName, /*out*/ AssetName)
131     Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
132     Если (bOneFlipbookCreated)
134       Вызывает ContentBrowserModule.Get().CreateNewAsset(AssetName, PackagePath, UPaperFlipbook::StaticClass(), FlipbookFactory)
136     Иначе
138       Если (UObject* NewAsset = AssetToolsModule.Get().CreateAsset(AssetName, PackagePath, UPaperFlipbook::StaticClass(), FlipbookFactory))
140         Вызывает ObjectsToSync.Add(NewAsset)
144     Если (GWarn->ReceivedUserCancel())
146       Выходит из ближайшего цикла или switch — break;
150   Вызывает GWarn->EndSlowTask()
152   Если (ObjectsToSync.Num() > 0)
154     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-26181"></a>

## FSpriteAssetTypeActions::FSpriteAssetTypeActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.h, строка 12 · prototype

```
FSpriteAssetTypeActions::FSpriteAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

[Разбор связанной реализации](symbols-0027.md#sym-26173)

<a id="sym-26182"></a>

## FSpriteAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.h, строка 15 · prototype

```
FText FSpriteAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26174)

Комментарий исходника

```
IAssetTypeActions interface
```

<a id="sym-26183"></a>

## FSpriteAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.h, строка 16 · prototype

```
FColor FSpriteAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26175)

<a id="sym-26184"></a>

## FSpriteAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.h, строка 17 · prototype

```
UClass * FSpriteAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26176)

<a id="sym-26185"></a>

## FSpriteAssetTypeActions::GetActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.h, строка 18 · prototype

```
void FSpriteAssetTypeActions::GetActions(const TArray<UObject * > & InObjects,struct FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0027.md#sym-26179)

<a id="sym-26186"></a>

## FSpriteAssetTypeActions::OpenAssetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.h, строка 19 · prototype

```
void FSpriteAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0027.md#sym-26177)

<a id="sym-26187"></a>

## FSpriteAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.h, строка 20 · prototype

```
uint32 FSpriteAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0027.md#sym-26178)

<a id="sym-26188"></a>

## FSpriteAssetTypeActions::ExecuteCreateFlipbook

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteAssetTypeActions.h, строка 28 · prototype

```
void FSpriteAssetTypeActions::ExecuteCreateFlipbook(TArray<TWeakObjectPtr<UPaperSprite>> Objects)
```

[Разбор связанной реализации](symbols-0027.md#sym-26180)

Комментарий исходника

```
Handler for "Create Flipbook"
```

<a id="sym-26189"></a>

## SSpriteEditorViewportToolbar::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteEditorViewportToolbar.cpp, строка 14 · function

```
void SSpriteEditorViewportToolbar::Construct(const FArguments & InArgs,TSharedPtr<class ICommonEditorViewportToolbarInfoProvider> InInfoProvider)
```

AST · строки 14–17

```
16 Вызывает SCommonEditorViewportToolbarBase::Construct(SCommonEditorViewportToolbarBase::FArguments(), InInfoProvider)
```

<a id="sym-26190"></a>

## SSpriteEditorViewportToolbar::GenerateShowMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteEditorViewportToolbar.cpp, строка 19 · function

```
TSharedRef<SWidget> SSpriteEditorViewportToolbar::GenerateShowMenu() const
```

AST · строки 19–44

```
21 Вызывает GetInfoProvider().OnFloatingButtonClicked()
23 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
25 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
26 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
28 Вызывает ShowMenuBuilder.AddMenuEntry(FSpriteEditorCommands::Get().SetShowSockets)
29 Вызывает ShowMenuBuilder.AddMenuEntry(FSpriteEditorCommands::Get().SetShowPivot)
31 Вызывает ShowMenuBuilder.AddMenuSeparator()
33 Вызывает ShowMenuBuilder.AddMenuEntry(FSpriteEditorCommands::Get().SetShowGrid)
34 Вызывает ShowMenuBuilder.AddMenuEntry(FSpriteEditorCommands::Get().SetShowBounds)
35 Вызывает ShowMenuBuilder.AddMenuEntry(FSpriteGeometryEditCommands::Get().SetShowNormals)
37 Вызывает ShowMenuBuilder.AddMenuSeparator()
39 Вызывает ShowMenuBuilder.AddMenuEntry(FSpriteEditorCommands::Get().SetShowCollision)
40 Вызывает ShowMenuBuilder.AddMenuEntry(FSpriteEditorCommands::Get().SetShowMeshEdges)
43 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-26191"></a>

## SSpriteEditorViewportToolbar::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteEditorViewportToolbar.h, строка 11 · function

```
SSpriteEditorViewportToolbar::SLATE_BEGIN_ARGS(SSpriteEditorViewportToolbar)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-26192"></a>

## SSpriteEditorViewportToolbar::SLATE_END_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteEditorViewportToolbar.h, строка 12 · prototype

```
SSpriteEditorViewportToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-26193"></a>

## SSpriteEditorViewportToolbar::GenerateShowMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteEditorViewportToolbar.h, строка 17 · prototype

```
TSharedRef<SWidget> SSpriteEditorViewportToolbar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26190)

Комментарий исходника

```
SCommonEditorViewportToolbarBase interface
```

<a id="sym-26194"></a>

## SSpriteList::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.cpp, строка 12 · function

```
void SSpriteList::Construct(const FArguments & InArgs,TSharedPtr<FSpriteEditor> InSpriteEditor)
```

AST · строки 12–20

```
14 Записывает в SpriteEditorPtr значение InSpriteEditor
16 Объявляет — UTexture2D* CurrentTexture = InSpriteEditor->GetSourceTexture();
17 Записывает в SourceTexturePtr значение CurrentTexture
19 Вызывает RebuildWidget(CurrentTexture)
```

<a id="sym-26195"></a>

## SSpriteList::RebuildWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.cpp, строка 22 · function

```
void SSpriteList::RebuildWidget(UTexture2D * NewTextureFilter)
```

AST · строки 22–61

```
24 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
27 Объявляет — FAssetPickerConfig Config;
30 Вызывает Config.Filter.ClassPaths.Add(UPaperSprite::StaticClass()->GetClassPathName())
32 Записывает в Config.InitialAssetViewType значение EAssetViewType::Tile
33 Вызывает Config.SyncToAssetsDelegates.Add(&SyncToAssetsDelegate)
35 Если (NewTextureFilter != nullptr)
37   Объявляет — const FName SourceTexturePropName(TEXT("SourceTexture"));
38   Вызывает Config.Filter.TagsAndValues.Add(SourceTexturePropName, TSoftObjectPtr<UTexture2D>(NewTextureFilter).ToString())
40   Вызывает Config.Filter.TagsAndValues.Add(SourceTexturePropName, FAssetData(NewTextureFilter).GetExportTextName())
43   Вызывает AssetRegistryTagsToIgnore.Add(SourceTexturePropName)
45 Иначе
47   Вызывает AssetRegistryTagsToIgnore.Empty()
51 Записывает в Config.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SSpriteList::OnSpriteSelected)
52 Записывает в Config.OnAssetDoubleClicked значение FOnAssetDoubleClicked::CreateSP(this, &SSpriteList::OnSpriteDoubleClicked)
54 Записывает в Config.OnAssetTagWantsToBeDisplayed значение FOnShouldDisplayAssetTag::CreateSP(this, &SSpriteList::CanShowColumnForAssetRegistryTag)
55 Записывает в Config.bFocusSearchBoxWhenOpened значение false
57 Операция — this->ChildSlot [ ContentBrowserModule.Get().CreateAssetPicker(Config) ]
```

<a id="sym-26196"></a>

## SSpriteList::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.cpp, строка 63 · function

```
void SSpriteList::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 63–76

```
65 Объявляет — TSharedPtr<FSpriteEditor> SpriteEditor = SpriteEditorPtr.Pin();
66 Если (SpriteEditor.IsValid())
69   Объявляет — UTexture2D* CurrentTexture = SpriteEditor->GetSourceTexture();
70   Если (CurrentTexture != SourceTexturePtr.Get())
72     Записывает в SourceTexturePtr значение CurrentTexture
73     Вызывает RebuildWidget(CurrentTexture)
```

<a id="sym-26197"></a>

## SSpriteList::OnSpriteSelected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.cpp, строка 78 · function

```
void SSpriteList::OnSpriteSelected(const FAssetData & AssetData)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-26198"></a>

## SSpriteList::OnSpriteDoubleClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.cpp, строка 82 · function

```
void SSpriteList::OnSpriteDoubleClicked(const FAssetData & AssetData)
```

AST · строки 82–92

```
84 Объявляет — TSharedPtr<FSpriteEditor> SpriteEditor = SpriteEditorPtr.Pin();
85 Если (SpriteEditor.IsValid())
87   Если (UPaperSprite* NewSpriteToEdit = Cast<UPaperSprite>(AssetData.GetAsset()))
89     Вызывает SpriteEditor->SetSpriteBeingEdited(NewSpriteToEdit)
```

<a id="sym-26199"></a>

## SSpriteList::CanShowColumnForAssetRegistryTag

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.cpp, строка 94 · function

```
bool SSpriteList::CanShowColumnForAssetRegistryTag(FName AssetType,FName TagName) const
```

AST · строки 94–97

```
96 Возвращает !AssetRegistryTagsToIgnore.Contains(TagName)
```

<a id="sym-26200"></a>

## SSpriteList::SelectAsset

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.cpp, строка 99 · function

```
void SSpriteList::SelectAsset(UObject * Asset)
```

AST · строки 99–110

```
101 Объявляет — FAssetData AssetData(Asset);
103 Если (AssetData.IsValid())
105   Объявляет — TArray<FAssetData> AssetsToSelect;
106   Вызывает AssetsToSelect.Add(AssetData)
108   Вызывает SyncToAssetsDelegate.Execute(AssetsToSelect)
```

<a id="sym-26201"></a>

## SSpriteList::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.h, строка 16 · function

```
SSpriteList::SLATE_BEGIN_ARGS(SSpriteList)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-26202"></a>

## SSpriteList::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.h, строка 19 · prototype

```
void SSpriteList::Construct(const FArguments & InArgs,TSharedPtr<class FSpriteEditor> InSpriteEditor)
```

[Разбор связанной реализации](symbols-0027.md#sym-26194)

<a id="sym-26203"></a>

## SSpriteList::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.h, строка 22 · prototype

```
void SSpriteList::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0027.md#sym-26196)

Комментарий исходника

```
SWidget interface
```

<a id="sym-26204"></a>

## SSpriteList::SelectAsset

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.h, строка 25 · prototype

```
void SSpriteList::SelectAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0027.md#sym-26200)

<a id="sym-26205"></a>

## SSpriteList::RebuildWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.h, строка 28 · prototype

```
void SSpriteList::RebuildWidget(UTexture2D * NewTextureFilter)
```

[Разбор связанной реализации](symbols-0027.md#sym-26195)

<a id="sym-26206"></a>

## SSpriteList::OnSpriteSelected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.h, строка 30 · prototype

```
void SSpriteList::OnSpriteSelected(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0027.md#sym-26197)

<a id="sym-26207"></a>

## SSpriteList::OnSpriteDoubleClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.h, строка 31 · prototype

```
void SSpriteList::OnSpriteDoubleClicked(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0027.md#sym-26198)

<a id="sym-26208"></a>

## SSpriteList::CanShowColumnForAssetRegistryTag

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SSpriteList.h, строка 32 · prototype

```
bool SSpriteList::CanShowColumnForAssetRegistryTag(FName AssetType,FName TagName) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26199)

<a id="sym-26209"></a>

## FSpriteComponentDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteComponentDetailsCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FSpriteComponentDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSpriteComponentDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FSpriteComponentDetailsCustomization)
```

<a id="sym-26210"></a>

## FSpriteComponentDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteComponentDetailsCustomization.cpp, строка 20 · function

```
void FSpriteComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–48

```
23 Объявляет — IDetailCategoryBuilder& SpriteCategory = DetailBuilder.EditCategory("Sprite", FText::GetEmpty(), ECategoryPriority::Important);
25 Вызывает ObjectsBeingCustomized.Empty()
26 Вызывает DetailBuilder.GetObjectsBeingCustomized(/*out*/ ObjectsBeingCustomized)
28 Если (ObjectsBeingCustomized.Num() > 1)
31   Объявляет — FDetailWidgetRow& MergeRow = SpriteCategory.AddCustomRow(LOCTEXT("MergeSearchText", "Merge")) .WholeRowContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .Text(LOCTEXT("MergeSprites", "Merge Sprites")) .ToolTipText(LOCTEXT("MergeSprites_Tooltip", "Merges all selected sprite components into entries on a single grouped sprite component")) .OnClicked(this, &FSpriteComponentDetailsCustomization::MergeSprites) ] ];
```

<a id="sym-26211"></a>

## FSpriteComponentDetailsCustomization::MergeSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteComponentDetailsCustomization.cpp, строка 50 · function

```
FReply FSpriteComponentDetailsCustomization::MergeSprites()
```

AST · строки 50–58

```
52 Объявляет — TArray<UObject*> StrongObjects;
53 Вызывает CopyFromWeakArray(StrongObjects, ObjectsBeingCustomized)
55 Вызывает FPaperGroupedSpriteUtilities::MergeSprites(StrongObjects)
57 Возвращает FReply::Handled()
```

<a id="sym-26212"></a>

## FSpriteComponentDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteComponentDetailsCustomization.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FSpriteComponentDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0027.md#sym-26209)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-26213"></a>

## FSpriteComponentDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteComponentDetailsCustomization.h, строка 22 · prototype

```
void FSpriteComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0027.md#sym-26210)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-26214"></a>

## FSpriteComponentDetailsCustomization::MergeSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteComponentDetailsCustomization.h, строка 26 · prototype

```
FReply FSpriteComponentDetailsCustomization::MergeSprites()
```

[Разбор связанной реализации](symbols-0027.md#sym-26211)

<a id="sym-26215"></a>

## FSpriteDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 25 · function

```
TSharedRef<IDetailCustomization> FSpriteDetailsCustomization::MakeInstance()
```

AST · строки 25–29

```
27 Объявляет — TAttribute<ESpriteEditorMode::Type> DummyEditMode(ESpriteEditorMode::ViewMode);
28 Возвращает MakeInstanceForSpriteEditor(DummyEditMode)
```

<a id="sym-26216"></a>

## FSpriteDetailsCustomization::MakeInstanceForSpriteEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 31 · function

```
TSharedRef<IDetailCustomization> FSpriteDetailsCustomization::MakeInstanceForSpriteEditor(TAttribute<ESpriteEditorMode::Type> InEditMode)
```

AST · строки 31–34

```
33 Возвращает MakeShareable(new FSpriteDetailsCustomization(InEditMode))
```

<a id="sym-26217"></a>

## FSpriteDetailsCustomization::FSpriteDetailsCustomization

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 36 · function

```
FSpriteDetailsCustomization::FSpriteDetailsCustomization(TAttribute<ESpriteEditorMode::Type> InEditMode)
```

Выполняет присваивание SpriteEditMode из InEditMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в SpriteEditMode значение InEditMode
```

<a id="sym-26218"></a>

## FSpriteDetailsCustomization::GenerateWarningRow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 41 · function

```
FDetailWidgetRow & FSpriteDetailsCustomization::GenerateWarningRow(IDetailCategoryBuilder & WarningCategory,bool bExperimental,const FText & WarningText,const FText & Tooltip,const FString & ExcerptLink,const FString & ExcerptName)
```

Границы Ctags · строки 41–73

```
43 Объявляет — const FText SearchString = WarningText;
44 Объявляет — const FSlateBrush* WarningIcon = FAppStyle::GetBrush(bExperimental ? "PropertyEditor.ExperimentalClass" : "PropertyEditor.EarlyAccessClass");
46 Объявляет — FDetailWidgetRow& WarningRow = WarningCategory.AddCustomRow(SearchString) .WholeRowContent() [ SNew(SHorizontalBox) .ToolTip(IDocumentation::Get()->CreateToolTip(Tooltip, nullptr, ExcerptLink, ExcerptName)) .Visibility(EVisibility::Visible) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image(WarningIcon) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(WarningText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ];
72 Возвращает WarningRow
```

<a id="sym-26219"></a>

## FSpriteDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 75 · function

```
void FSpriteDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 75–94

```
78 Объявляет — IDetailCategoryBuilder& SpriteCategory = DetailLayout.EditCategory("Sprite", FText::GetEmpty(), ECategoryPriority::Important);
79 Вызывает BuildSpriteSection(SpriteCategory, DetailLayout)
83 Объявляет — IDetailCategoryBuilder& SocketCategory = DetailLayout.EditCategory("Sockets");
84 Вызывает SocketCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, Sockets))
88 Объявляет — IDetailCategoryBuilder& CollisionCategory = DetailLayout.EditCategory("Collision");
89 Вызывает BuildCollisionSection(CollisionCategory, DetailLayout)
92 Объявляет — IDetailCategoryBuilder& RenderingCategory = DetailLayout.EditCategory("Rendering");
93 Вызывает BuildRenderingSection(RenderingCategory, DetailLayout)
```

<a id="sym-26220"></a>

## FSpriteDetailsCustomization::BuildSpriteSection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 96 · function

```
void FSpriteDetailsCustomization::BuildSpriteSection(IDetailCategoryBuilder & SpriteCategory,IDetailLayoutBuilder & DetailLayout)
```

AST · строки 96–117

```
99 Вызывает SpriteCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, SourceUV))
100 Вызывает SpriteCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, SourceDimension))
101 Вызывает BuildTextureSection(SpriteCategory, DetailLayout)
103 Вызывает SpriteCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, DefaultMaterial))
104 Вызывает SpriteCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, PixelsPerUnrealUnit))
107 Объявляет — TSharedPtr<IPropertyHandle> AtlasGroupProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, AtlasGroup));
108 Объявляет — TAttribute<EVisibility> AtlasGroupPropertyVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FSpriteDetailsCustomization::GetAtlasGroupVisibility));
109 Вызывает SpriteCategory.AddProperty(AtlasGroupProperty, EPropertyLocation::Advanced).Visibility(AtlasGroupPropertyVisibility)
112 Объявляет — TSharedPtr<IPropertyHandle> PivotModeProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, PivotMode));
113 Объявляет — TSharedPtr<IPropertyHandle> CustomPivotPointProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, CustomPivotPoint));
114 Объявляет — TAttribute<EVisibility> CustomPivotPointVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSpriteDetailsCustomization::GetCustomPivotVisibility, PivotModeProperty));
115 Вызывает SpriteCategory.AddProperty(PivotModeProperty)
116 Вызывает SpriteCategory.AddProperty(CustomPivotPointProperty).Visibility(CustomPivotPointVisibility)
```

<a id="sym-26221"></a>

## FSpriteDetailsCustomization::BuildRenderingSection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 119 · function

```
void FSpriteDetailsCustomization::BuildRenderingSection(IDetailCategoryBuilder & RenderingCategory,IDetailLayoutBuilder & DetailLayout)
```

AST · строки 119–189

```
121 Объявляет — TAttribute<EVisibility> HideWhenInCollisionMode = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSpriteDetailsCustomization::EditorModeIsNot, ESpriteEditorMode::EditCollisionMode));
122 Объявляет — TAttribute<EVisibility> ShowWhenInCollisionMode = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSpriteDetailsCustomization::EditorModeMatches, ESpriteEditorMode::EditCollisionMode));
124 Объявляет — static const FText EditRenderingInRenderingMode = LOCTEXT("RenderingPropertiesHiddenInCollisionMode", "Switch to 'Edit RenderGeom' mode\nto edit Rendering settings");
125 Операция — RenderingCategory.AddCustomRow(EditRenderingInRenderingMode) .Visibility(ShowWhenInCollisionMode) .WholeRowContent() .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(DetailLayout.GetDetailFontItalic()) .Justification(ETextJustify::Center) .Text(EditRenderingInRenderingMode) ]
136 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
137 Вызывает DetailLayout.GetObjectsBeingCustomized(/*out*/ ObjectsBeingCustomized)
139 Если (ObjectsBeingCustomized.Num() > 0)
141   Если (UPaperSprite* SpriteBeingEdited = Cast<UPaperSprite>(ObjectsBeingCustomized[0].Get()))
143     Объявляет — static const FText TypesOfMaterialsTooltip = LOCTEXT("TypesOfMaterialsTooltip", "Translucent materials can have smooth alpha edges, blending with the background\nMasked materials have on or off alpha, useful for cutouts\nOpaque materials have no transparency but render faster");
145     Вызывает RenderingCategory.HeaderContent ( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(5.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("TinyText")) .Text(this, &FSpriteDetailsCustomization::GetRenderingHeaderContentText, MakeWeakObjectPtr(SpriteBeingEdited)) .ToolTipText(TypesOfMaterialsTooltip) ] ] )
167 Объявляет — const FString RenderGeometryTypePropertyPath = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UPaperSprite, RenderGeometry), GET_MEMBER_NAME_STRING_CHECKED(FSpriteGeometryCollection, GeometryType));
168 Объявляет — TSharedPtr<IPropertyHandle> RenderGeometryTypeProperty = DetailLayout.GetProperty(*RenderGeometryTypePropertyPath);
169 Вызывает RenderingCategory.AddProperty(RenderGeometryTypeProperty) .DisplayName(LOCTEXT("RenderGeometryType", "Render Geometry Type")) .Visibility(HideWhenInCollisionMode)
174 Объявляет — TAttribute<EVisibility> ShowWhenModeIsDiced = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSpriteDetailsCustomization::PolygonModeMatches, RenderGeometryTypeProperty, ESpritePolygonMode::Diced));
175 Объявляет — TSharedPtr<IPropertyHandle> AlternateMaterialProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, AlternateMaterial));
176 Вызывает RenderingCategory.AddProperty(AlternateMaterialProperty) .Visibility(ShowWhenModeIsDiced)
180 Объявляет — TSharedRef<IPropertyHandle> RenderGeometry = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, RenderGeometry));
181 Объявляет — IDetailPropertyRow& RenderGeometryProperty = RenderingCategory.AddProperty(RenderGeometry) .Visibility(HideWhenInCollisionMode);
185 Объявляет — const FString RenderGeometryPolygonsPropertyPath = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UPaperSprite, RenderGeometry), GET_MEMBER_NAME_STRING_CHECKED(FSpriteGeometryCollection, Shapes));
186 Вызывает RenderingCategory.AddProperty(DetailLayout.GetProperty(*RenderGeometryPolygonsPropertyPath), EPropertyLocation::Advanced) .DisplayName(LOCTEXT("RenderShapes", "Render Shapes")) .Visibility(HideWhenInCollisionMode)
```

<a id="sym-26222"></a>

## FSpriteDetailsCustomization::BuildCollisionSection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 191 · function

```
void FSpriteDetailsCustomization::BuildCollisionSection(IDetailCategoryBuilder & CollisionCategory,IDetailLayoutBuilder & DetailLayout)
```

AST · строки 191–290

```
193 Объявляет — TSharedPtr<IPropertyHandle> SpriteCollisionDomainProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, SpriteCollisionDomain));
195 Вызывает CollisionCategory.HeaderContent ( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(5.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("TinyText")) .Text(this, &FSpriteDetailsCustomization::GetCollisionHeaderContentText, SpriteCollisionDomainProperty) ] ] )
212 Объявляет — TAttribute<EVisibility> ParticipatesInPhysics = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP( this, &FSpriteDetailsCustomization::AnyPhysicsMode, SpriteCollisionDomainProperty));
213 Объявляет — TAttribute<EVisibility> ParticipatesInPhysics3D = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSpriteDetailsCustomization::PhysicsModeMatches, SpriteCollisionDomainProperty, ESpriteCollisionMode::Use3DPhysics));
214 Объявляет — TAttribute<EVisibility> HideWhenInRenderingMode = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSpriteDetailsCustomization::EditorModeIsNot, ESpriteEditorMode::EditRenderingGeomMode));
215 Объявляет — TAttribute<EVisibility> ShowWhenInRenderingMode = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSpriteDetailsCustomization::EditorModeMatches, ESpriteEditorMode::EditRenderingGeomMode));
217 Объявляет — static const FText EditCollisionInCollisionMode = LOCTEXT("CollisionPropertiesHiddenInRenderingMode", "Switch to 'Edit Collsion' mode\nto edit Collision settings");
218 Операция — CollisionCategory.AddCustomRow(EditCollisionInCollisionMode) .Visibility(ShowWhenInRenderingMode) .WholeRowContent() .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(DetailLayout.GetDetailFontItalic()) .Justification(ETextJustify::Center) .Text(EditCollisionInCollisionMode) ]
229 Вызывает CollisionCategory.AddProperty(SpriteCollisionDomainProperty).Visibility(HideWhenInRenderingMode)
234 Объявляет — TSharedPtr<FPropertyRestriction> PreventDicedRestriction = MakeShareable(new FPropertyRestriction(LOCTEXT("CollisionGeometryDoesNotSupportDiced", "Collision geometry can not be set to Diced")));
235 Объявляет — const UEnum* const SpritePolygonModeEnum = StaticEnum<ESpritePolygonMode::Type>();
236 Вызывает PreventDicedRestriction->AddDisabledValue(SpritePolygonModeEnum->GetNameStringByValue((uint8)ESpritePolygonMode::Diced))
239 Объявляет — const FString CollisionGeometryTypePropertyPath = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UPaperSprite, CollisionGeometry), GET_MEMBER_NAME_STRING_CHECKED(FSpriteGeometryCollection, GeometryType));
240 Объявляет — TSharedPtr<IPropertyHandle> CollisionGeometryTypeProperty = DetailLayout.GetProperty(*CollisionGeometryTypePropertyPath);
242 Вызывает CollisionGeometryTypeProperty->AddRestriction(PreventDicedRestriction.ToSharedRef())
244 Вызывает CollisionCategory.AddProperty(CollisionGeometryTypeProperty) .DisplayName(LOCTEXT("CollisionGeometryType", "Collision Geometry Type")) .Visibility(ParticipatesInPhysics)
250 Вызывает CollisionCategory.AddProperty( DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, CollisionThickness)) ) .Visibility(ParticipatesInPhysics3D)
254 Вызывает DetailLayout.HideProperty("BodySetup")
255 Объявляет — IDetailPropertyRow& BodySetupDefaultInstance = CollisionCategory.AddProperty("BodySetup.DefaultInstance");
257 Объявляет — TArray<TWeakObjectPtr<UObject>> SpritesBeingEdited;
258 Вызывает DetailLayout.GetObjectsBeingCustomized(/*out*/ SpritesBeingEdited)
260 Объявляет — TArray<UObject*> BodySetupList;
261 Перебор — for (auto WeakSpritePtr : SpritesBeingEdited)
263   Если (UPaperSprite* Sprite = Cast<UPaperSprite>(WeakSpritePtr.Get()))
265     Если (UBodySetup* BodySetup = Sprite->BodySetup)
267       Вызывает BodySetupList.Add(BodySetup)
272 Если (BodySetupList.Num() > 0)
274   Объявляет — IDetailPropertyRow* DefaultInstanceRow = CollisionCategory.AddExternalObjectProperty(BodySetupList, GET_MEMBER_NAME_CHECKED(UBodySetup, DefaultInstance));
275   Если (DefaultInstanceRow != nullptr)
277     Вызывает DefaultInstanceRow->Visibility(ParticipatesInPhysics)
282 Вызывает CollisionCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, CollisionGeometry))) .Visibility(ParticipatesInPhysics)
286 Объявляет — const FString CollisionGeometryPolygonsPropertyPath = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UPaperSprite, CollisionGeometry), GET_MEMBER_NAME_STRING_CHECKED(FSpriteGeometryCollection, Shapes));
287 Вызывает CollisionCategory.AddProperty(DetailLayout.GetProperty(*CollisionGeometryPolygonsPropertyPath), EPropertyLocation::Advanced) .DisplayName(LOCTEXT("CollisionShapes", "Collision Shapes")) .Visibility(ParticipatesInPhysics)
```

<a id="sym-26223"></a>

## FSpriteDetailsCustomization::BuildTextureSection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 292 · function

```
void FSpriteDetailsCustomization::BuildTextureSection(IDetailCategoryBuilder & SpriteCategory,IDetailLayoutBuilder & DetailLayout)
```

AST · строки 292–350

```
295 Объявляет — TSharedPtr<IPropertyHandle> DefaultMaterialProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, DefaultMaterial));
297 Объявляет — FText SourceTextureOverrideLabel;
298 Если (DefaultMaterialProperty.IsValid())
300   Объявляет — UObject* DefaultMaterialAsObject;
301   Если (DefaultMaterialProperty->GetValue(/*out*/ DefaultMaterialAsObject) == FPropertyAccess::Success)
303     Если (UMaterialInterface* DefaultMaterialInterface = Cast<UMaterialInterface>(DefaultMaterialAsObject))
305       Если (UMaterial* DefaultMaterial = DefaultMaterialInterface->GetMaterial())
308         Объявляет — TArray<const UMaterialExpressionSpriteTextureSampler*> SpriteSamplerExpressions;
309         Вызывает DefaultMaterial->GetAllExpressionsOfType(/*inout*/ SpriteSamplerExpressions)
312         Перебор — for (const UMaterialExpressionSpriteTextureSampler* Sampler : SpriteSamplerExpressions)
314           Если (!Sampler->SlotDisplayName.IsEmpty())
316             Если (Sampler->bSampleAdditionalTextures)
318               Записывает в AdditionalTextureLabels.FindOrAdd(Sampler->AdditionalSlotIndex) значение Sampler->SlotDisplayName
320             Иначе
322               Записывает в SourceTextureOverrideLabel значение Sampler->SlotDisplayName
332 Объявляет — TSharedPtr<IPropertyHandle> SourceTextureProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, SourceTexture));
333 Вызывает DetailLayout.HideProperty(SourceTextureProperty)
334 Операция — SpriteCategory.AddCustomRow(SourceTextureProperty->GetPropertyDisplayName()) .NameContent() [ CreateTextureNameWidget(SourceTextureProperty, SourceTextureOverrideLabel) ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ SourceTextureProperty->CreatePropertyValueWidget() ]
346 Объявляет — TSharedPtr<IPropertyHandle> AdditionalSourceTexturesProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperSprite, AdditionalSourceTextures));
347 Объявляет — TSharedRef<FDetailArrayBuilder> AdditionalSourceTexturesBuilder = MakeShareable(new FDetailArrayBuilder(AdditionalSourceTexturesProperty.ToSharedRef()));
348 Вызывает AdditionalSourceTexturesBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FSpriteDetailsCustomization::GenerateAdditionalTextureWidget))
349 Вызывает SpriteCategory.AddCustomBuilder(AdditionalSourceTexturesBuilder)
```

<a id="sym-26224"></a>

## FSpriteDetailsCustomization::GenerateAdditionalTextureWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 352 · function

```
void FSpriteDetailsCustomization::GenerateAdditionalTextureWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 352–380

```
354 Объявляет — IDetailPropertyRow& TextureRow = ChildrenBuilder.AddProperty(PropertyHandle);
356 Объявляет — FText ExtraText;
357 Если (FText* pExtraText = AdditionalTextureLabels.Find(ArrayIndex))
359   Записывает в ExtraText значение *pExtraText
362 Объявляет — FNumberFormattingOptions NoCommas;
363 Записывает в NoCommas.UseGrouping значение false
364 Объявляет — const FText SlotDesc = FText::Format(LOCTEXT("AdditionalTextureSlotIndex", "Slot #{0}"), FText::AsNumber(ArrayIndex, &NoCommas));
366 Вызывает TextureRow.DisplayName(SlotDesc)
368 Вызывает TextureRow.ShowPropertyButtons(false)
370 Операция — TextureRow.CustomWidget(false) .NameContent() [ CreateTextureNameWidget(PropertyHandle, ExtraText) ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-26225"></a>

## FSpriteDetailsCustomization::CreateTextureNameWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 382 · function

```
TSharedRef<SWidget> FSpriteDetailsCustomization::CreateTextureNameWidget(TSharedPtr<IPropertyHandle> PropertyHandle,const FText & OverrideText)
```

AST · строки 382–404

```
384 Объявляет — TSharedRef<SWidget> PropertyNameWidget = PropertyHandle->CreatePropertyNameWidget();
385 Если (OverrideText.IsEmpty())
387   Возвращает PropertyNameWidget
389 Иначе
391   Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() [ PropertyNameWidget ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 4.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(OverrideText) ]
```

<a id="sym-26226"></a>

## FSpriteDetailsCustomization::EditorModeMatches

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 406 · function

```
EVisibility FSpriteDetailsCustomization::EditorModeMatches(ESpriteEditorMode::Type DesiredMode) const
```

AST · строки 406–409

```
408 Возвращает (SpriteEditMode.Get() == DesiredMode) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-26227"></a>

## FSpriteDetailsCustomization::EditorModeIsNot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 411 · function

```
EVisibility FSpriteDetailsCustomization::EditorModeIsNot(ESpriteEditorMode::Type DesiredMode) const
```

AST · строки 411–414

```
413 Возвращает (SpriteEditMode.Get() != DesiredMode) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-26228"></a>

## FSpriteDetailsCustomization::PhysicsModeMatches

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 416 · function

```
EVisibility FSpriteDetailsCustomization::PhysicsModeMatches(TSharedPtr<IPropertyHandle> Property,ESpriteCollisionMode::Type DesiredMode) const
```

AST · строки 416–436

```
418 Если (SpriteEditMode.Get() == ESpriteEditorMode::EditRenderingGeomMode)
420   Возвращает EVisibility::Collapsed
423 Если (Property.IsValid())
425   Объявляет — uint8 ValueAsByte;
426   Объявляет — FPropertyAccess::Result Result = Property->GetValue(/*out*/ ValueAsByte);
428   Если (Result == FPropertyAccess::Success)
430     Возвращает (((ESpriteCollisionMode::Type)ValueAsByte) == DesiredMode) ? EVisibility::Visible : EVisibility::Collapsed
435 Возвращает EVisibility::Visible
```

<a id="sym-26229"></a>

## FSpriteDetailsCustomization::AnyPhysicsMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 438 · function

```
EVisibility FSpriteDetailsCustomization::AnyPhysicsMode(TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 438–458

```
440 Если (SpriteEditMode.Get() == ESpriteEditorMode::EditRenderingGeomMode)
442   Возвращает EVisibility::Collapsed
445 Если (Property.IsValid())
447   Объявляет — uint8 ValueAsByte;
448   Объявляет — FPropertyAccess::Result Result = Property->GetValue(/*out*/ ValueAsByte);
450   Если (Result == FPropertyAccess::Success)
452     Возвращает (((ESpriteCollisionMode::Type)ValueAsByte) != ESpriteCollisionMode::None) ? EVisibility::Visible : EVisibility::Collapsed
457 Возвращает EVisibility::Visible
```

<a id="sym-26230"></a>

## FSpriteDetailsCustomization::GetCollisionHeaderContentText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 460 · function

```
FText FSpriteDetailsCustomization::GetCollisionHeaderContentText(TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 460–484

```
462 Объявляет — FText CollisionContentText;
464 Если (Property.IsValid())
466   Объявляет — uint8 ValueAsByte;
467   Если (Property->GetValue(/*out*/ ValueAsByte) == FPropertyAccess::Success)
469     Объявляет — ESpriteCollisionMode::Type CollisionMode = ((ESpriteCollisionMode::Type)ValueAsByte);
471     Выбор ветви — switch (CollisionMode)
473       Ветка ESpriteCollisionMode::None
474         Записывает в CollisionContentText значение LOCTEXT("CollisionHeader_NoCollision", "(no collision)")
475         Выходит из ближайшего цикла или switch — break;
476       Ветка ESpriteCollisionMode::Use3DPhysics
477         Записывает в CollisionContentText значение LOCTEXT("CollisionHeader_Use3D", "Uses 3D Physics")
478         Выходит из ближайшего цикла или switch — break;
483 Возвращает CollisionContentText
```

<a id="sym-26231"></a>

## FSpriteDetailsCustomization::GetRenderingHeaderContentText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 487 · function

```
FText FSpriteDetailsCustomization::GetRenderingHeaderContentText(TWeakObjectPtr<UPaperSprite> WeakSprite) const
```

AST · строки 487–556

```
489 Объявляет — FText HeaderDisplayText;
491 Если (UPaperSprite* SpriteBeingEdited = WeakSprite.Get())
493   Объявляет — int32 NumOpaqueTriangles = 0;
494   Объявляет — int32 NumMaskedTriangles = 0;
495   Объявляет — int32 NumTranslucentTriangles = 0;
496   Вызывает FSpriteEditorViewportClient::AnalyzeSpriteMaterialType(SpriteBeingEdited, /*out*/ NumOpaqueTriangles, /*out*/ NumMaskedTriangles, /*out*/ NumTranslucentTriangles)
498   Объявляет — FText MaterialType;
499   Если (UMaterialInterface* Material = SpriteBeingEdited->GetDefaultMaterial())
501     Объявляет — FMaterialShadingModelField ShadingModels = Material->GetShadingModels();
502     Если (ShadingModels.IsUnlit())
504       Записывает в MaterialType значение LOCTEXT("Unlit", "Unlit")
506     Иначе
506       Если (ShadingModels.HasOnlyShadingModel(MSM_DefaultLit))
508         Записывает в MaterialType значение LOCTEXT("Lit", "Lit")
510       Иначе
512         Записывает в MaterialType значение LOCTEXT("Exotic", "Exotic")
516   Объявляет — static const FText Opaque = LOCTEXT("OpaqueMaterial", "Opaque");
517   Объявляет — static const FText Translucent = LOCTEXT("TranslucentMaterial", "Translucent");
518   Объявляет — static const FText Masked = LOCTEXT("MaskedMaterial", "Masked");
519   Объявляет — static const FText OneMaterial = LOCTEXT("SpriteWithOneMaterialRenderHeaderText", "{0} - {1}");
520   Объявляет — static const FText TwoMaterials = LOCTEXT("SpriteWithTwoMaterialsRenderHeaderText", "{0} - {1} and {2}");
521   Объявляет — static const FText ThreeMaterials = LOCTEXT("SpriteWithThreeMaterialsRenderHeaderText", "{0} - {1}, {2}, {3}");
523   Объявляет — TArray<const FText*, TInlineAllocator<3>> MaterialTypes;
524   Если (NumOpaqueTriangles > 0)
526     Вызывает MaterialTypes.Add(&Opaque)
529   Если (NumMaskedTriangles > 0)
531     Вызывает MaterialTypes.Add(&Masked)
534   Если (NumTranslucentTriangles > 0)
536     Вызывает MaterialTypes.Add(&Translucent)
539   Выбор ветви — switch (MaterialTypes.Num())
541     Ветка 0
542       Выходит из ближайшего цикла или switch — break;
543     Ветка 1
544       Записывает в HeaderDisplayText значение FText::Format(OneMaterial, MaterialType, *MaterialTypes[0])
545       Выходит из ближайшего цикла или switch — break;
546     Ветка 2
547       Записывает в HeaderDisplayText значение FText::Format(TwoMaterials, MaterialType, *MaterialTypes[0], *MaterialTypes[1])
548       Выходит из ближайшего цикла или switch — break;
549     Ветка 3
550       Записывает в HeaderDisplayText значение FText::Format(ThreeMaterials, MaterialType, *MaterialTypes[0], *MaterialTypes[1], *MaterialTypes[2])
551       Выходит из ближайшего цикла или switch — break;
552   Операция — ;
555 Возвращает HeaderDisplayText
```

<a id="sym-26232"></a>

## FSpriteDetailsCustomization::GetAtlasGroupVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 558 · function

```
EVisibility FSpriteDetailsCustomization::GetAtlasGroupVisibility()
```

AST · строки 558–561

```
560 Возвращает GetDefault<UPaperRuntimeSettings>()->bEnableSpriteAtlasGroups ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-26233"></a>

## FSpriteDetailsCustomization::GetCustomPivotVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 563 · function

```
EVisibility FSpriteDetailsCustomization::GetCustomPivotVisibility(TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 563–578

```
565 Если (Property.IsValid())
567   Объявляет — uint8 ValueAsByte;
568   Объявляет — FPropertyAccess::Result Result = Property->GetValue(/*out*/ ValueAsByte);
570   Если (Result == FPropertyAccess::Success)
572     Возвращает (((ESpritePivotMode::Type)ValueAsByte) == ESpritePivotMode::Custom) ? EVisibility::Visible : EVisibility::Collapsed
577 Возвращает EVisibility::Visible
```

<a id="sym-26234"></a>

## FSpriteDetailsCustomization::PolygonModeMatches

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.cpp, строка 580 · function

```
EVisibility FSpriteDetailsCustomization::PolygonModeMatches(TSharedPtr<IPropertyHandle> Property,ESpritePolygonMode::Type DesiredMode) const
```

AST · строки 580–603

```
582 Если (DesiredMode == ESpritePolygonMode::Diced)
584   Если (SpriteEditMode.Get() == ESpriteEditorMode::EditCollisionMode)
586     Возвращает EVisibility::Collapsed
590 Если (Property.IsValid())
592   Объявляет — uint8 ValueAsByte;
593   Объявляет — FPropertyAccess::Result Result = Property->GetValue(/*out*/ ValueAsByte);
595   Если (Result == FPropertyAccess::Success)
597     Возвращает (((ESpritePolygonMode::Type)ValueAsByte) == DesiredMode) ? EVisibility::Visible : EVisibility::Collapsed
602 Возвращает EVisibility::Visible
```

<a id="sym-26235"></a>

## FSpriteDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 24 · prototype

```
TSharedRef<IDetailCustomization> FSpriteDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0027.md#sym-26215)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-26236"></a>

## FSpriteDetailsCustomization::MakeInstanceForSpriteEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 27 · prototype

```
TSharedRef<IDetailCustomization> FSpriteDetailsCustomization::MakeInstanceForSpriteEditor(TAttribute<ESpriteEditorMode::Type> InEditMode)
```

[Разбор связанной реализации](symbols-0027.md#sym-26216)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-26237"></a>

## FSpriteDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 30 · prototype

```
void FSpriteDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0027.md#sym-26219)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-26238"></a>

## FSpriteDetailsCustomization::FSpriteDetailsCustomization

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 34 · prototype

```
FSpriteDetailsCustomization::FSpriteDetailsCustomization(TAttribute<ESpriteEditorMode::Type> InEditMode)
```

[Разбор связанной реализации](symbols-0027.md#sym-26217)

<a id="sym-26239"></a>

## FSpriteDetailsCustomization::EditorModeMatches

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 36 · prototype

```
EVisibility FSpriteDetailsCustomization::EditorModeMatches(ESpriteEditorMode::Type DesiredMode) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26226)

<a id="sym-26240"></a>

## FSpriteDetailsCustomization::EditorModeIsNot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 37 · prototype

```
EVisibility FSpriteDetailsCustomization::EditorModeIsNot(ESpriteEditorMode::Type DesiredMode) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26227)

<a id="sym-26241"></a>

## FSpriteDetailsCustomization::PhysicsModeMatches

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 38 · prototype

```
EVisibility FSpriteDetailsCustomization::PhysicsModeMatches(TSharedPtr<IPropertyHandle> Property,ESpriteCollisionMode::Type DesiredMode) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26228)

<a id="sym-26242"></a>

## FSpriteDetailsCustomization::AnyPhysicsMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 39 · prototype

```
EVisibility FSpriteDetailsCustomization::AnyPhysicsMode(TSharedPtr<IPropertyHandle> Property) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26229)

<a id="sym-26243"></a>

## FSpriteDetailsCustomization::GetCustomPivotVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 40 · prototype

```
EVisibility FSpriteDetailsCustomization::GetCustomPivotVisibility(TSharedPtr<IPropertyHandle> Property) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26233)

<a id="sym-26244"></a>

## FSpriteDetailsCustomization::PolygonModeMatches

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 42 · prototype

```
EVisibility FSpriteDetailsCustomization::PolygonModeMatches(TSharedPtr<IPropertyHandle> Property,ESpritePolygonMode::Type DesiredMode) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26234)

<a id="sym-26245"></a>

## FSpriteDetailsCustomization::GetCollisionHeaderContentText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 44 · prototype

```
FText FSpriteDetailsCustomization::GetCollisionHeaderContentText(TSharedPtr<IPropertyHandle> Property) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26230)

<a id="sym-26246"></a>

## FSpriteDetailsCustomization::GetRenderingHeaderContentText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 45 · prototype

```
FText FSpriteDetailsCustomization::GetRenderingHeaderContentText(TWeakObjectPtr<class UPaperSprite> WeakSprite) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26231)

<a id="sym-26247"></a>

## FSpriteDetailsCustomization::GetAtlasGroupVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 47 · prototype

```
EVisibility FSpriteDetailsCustomization::GetAtlasGroupVisibility()
```

[Разбор связанной реализации](symbols-0027.md#sym-26232)

<a id="sym-26248"></a>

## FSpriteDetailsCustomization::GenerateWarningRow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 49 · prototype

```
FDetailWidgetRow & FSpriteDetailsCustomization::GenerateWarningRow(IDetailCategoryBuilder & WarningCategory,bool bExperimental,const FText & WarningText,const FText & Tooltip,const FString & ExcerptLink,const FString & ExcerptName)
```

[Разбор связанной реализации](symbols-0027.md#sym-26218)

<a id="sym-26249"></a>

## FSpriteDetailsCustomization::BuildSpriteSection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 51 · prototype

```
void FSpriteDetailsCustomization::BuildSpriteSection(IDetailCategoryBuilder & SpriteCategory,IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0027.md#sym-26220)

<a id="sym-26250"></a>

## FSpriteDetailsCustomization::BuildCollisionSection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 52 · prototype

```
void FSpriteDetailsCustomization::BuildCollisionSection(IDetailCategoryBuilder & CollisionCategory,IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0027.md#sym-26222)

<a id="sym-26251"></a>

## FSpriteDetailsCustomization::BuildRenderingSection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 53 · prototype

```
void FSpriteDetailsCustomization::BuildRenderingSection(IDetailCategoryBuilder & RenderingCategory,IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0027.md#sym-26221)

<a id="sym-26252"></a>

## FSpriteDetailsCustomization::BuildTextureSection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 55 · prototype

```
void FSpriteDetailsCustomization::BuildTextureSection(IDetailCategoryBuilder & SpriteCategory,IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0027.md#sym-26223)

<a id="sym-26253"></a>

## FSpriteDetailsCustomization::GenerateAdditionalTextureWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 56 · prototype

```
void FSpriteDetailsCustomization::GenerateAdditionalTextureWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0027.md#sym-26224)

<a id="sym-26254"></a>

## FSpriteDetailsCustomization::CreateTextureNameWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteDetailsCustomization.h, строка 59 · prototype

```
TSharedRef<SWidget> FSpriteDetailsCustomization::CreateTextureNameWidget(TSharedPtr<IPropertyHandle> PropertyHandle,const FText & OverrideText)
```

[Разбор связанной реализации](symbols-0027.md#sym-26225)

Комментарий исходника

```
Creates a name widget with optional captioning label
```

<a id="sym-26255"></a>

## SSpriteEditorViewport::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 52 · function

```
SSpriteEditorViewport::SLATE_BEGIN_ARGS(SSpriteEditorViewport)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-26256"></a>

## SSpriteEditorViewport::SLATE_END_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 53 · prototype

```
SSpriteEditorViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-26257"></a>

## SSpriteEditorViewport::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 58 · prototype

```
void SSpriteEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0027.md#sym-26270)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-26258"></a>

## SSpriteEditorViewport::MakeEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 59 · prototype

```
TSharedRef<FEditorViewportClient> SSpriteEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0027.md#sym-26271)

<a id="sym-26259"></a>

## SSpriteEditorViewport::BuildViewportToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 60 · prototype

```
TSharedPtr<SWidget> SSpriteEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0027.md#sym-26272)

<a id="sym-26260"></a>

## SSpriteEditorViewport::GetTransformToolbarVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 61 · prototype

```
EVisibility SSpriteEditorViewport::GetTransformToolbarVisibility() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26273)

<a id="sym-26261"></a>

## SSpriteEditorViewport::OnFocusViewportToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 62 · prototype

```
void SSpriteEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0027.md#sym-26274)

<a id="sym-26262"></a>

## SSpriteEditorViewport::GetViewportWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 66 · prototype

```
TSharedRef<class SEditorViewport> SSpriteEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0027.md#sym-26275)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-26263"></a>

## SSpriteEditorViewport::GetExtenders

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 67 · prototype

```
TSharedPtr<FExtender> SSpriteEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26276)

<a id="sym-26264"></a>

## SSpriteEditorViewport::OnFloatingButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 68 · prototype

```
void SSpriteEditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0027.md#sym-26277)

<a id="sym-26265"></a>

## SSpriteEditorViewport::NotifySpriteBeingEditedHasChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 72 · function

```
void SSpriteEditorViewport::NotifySpriteBeingEditedHasChanged()
```

Передаёт управление EditorViewportClient->NotifySpriteBeingEditedHasChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает EditorViewportClient->NotifySpriteBeingEditedHasChanged()
```

<a id="sym-26266"></a>

## SSpriteEditorViewport::GetCurrentMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 77 · function

```
ESpriteEditorMode::Type SSpriteEditorViewport::GetCurrentMode() const
```

Возвращает результат EditorViewportClient->GetCurrentMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает EditorViewportClient->GetCurrentMode()
```

<a id="sym-26267"></a>

## SSpriteEditorViewport::ActivateEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 82 · function

```
void SSpriteEditorViewport::ActivateEditMode()
```

Передаёт управление EditorViewportClient->ActivateEditMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает EditorViewportClient->ActivateEditMode()
```

<a id="sym-26268"></a>

## SSpriteEditorViewport::ShowExtractSpritesDialog

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 87 · prototype

```
void SSpriteEditorViewport::ShowExtractSpritesDialog()
```

[Разбор связанной реализации](symbols-0027.md#sym-26278)

<a id="sym-26269"></a>

## SSpriteEditorViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 97 · function

```
void SSpriteEditorViewport::Construct(const FArguments & InArgs,TSharedPtr<FSpriteEditor> InSpriteEditor)
```

AST · строки 97–102

```
99 Записывает в SpriteEditorPtr значение InSpriteEditor
101 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
```

<a id="sym-26270"></a>

## SSpriteEditorViewport::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 104 · function

```
void SSpriteEditorViewport::BindCommands()
```

AST · строки 104–197

```
106 Вызывает SEditorViewport::BindCommands()
108 Объявляет — const FSpriteEditorCommands& Commands = FSpriteEditorCommands::Get();
110 Объявляет — TSharedRef<FSpriteEditorViewportClient> EditorViewportClientRef = EditorViewportClient.ToSharedRef();
113 Вызывает CommandList->MapAction( Commands.SetShowGrid, FExecuteAction::CreateSP(EditorViewportClientRef, &FEditorViewportClient::SetShowGrid), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FEditorViewportClient::IsSetShowGridChecked))
119 Вызывает CommandList->MapAction( Commands.SetShowSourceTexture, FExecuteAction::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::ToggleShowSourceTexture), FCanExecuteAction::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::CanShowSourceTexture), FIsActionChecked::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::IsShowSourceTextureChecked))
125 Вызывает CommandList->MapAction( Commands.ExtractSprites, FExecuteAction::CreateSP(this, &SSpriteEditorViewport::ShowExtractSpritesDialog), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::IsInSourceRegionEditMode))
132 Вызывает CommandList->MapAction( Commands.ToggleShowRelatedSprites, FExecuteAction::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::ToggleShowRelatedSprites), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::IsShowRelatedSpritesChecked), FIsActionButtonVisible::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::IsInSourceRegionEditMode))
139 Вызывает CommandList->MapAction( Commands.ToggleShowSpriteNames, FExecuteAction::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::ToggleShowSpriteNames), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::IsShowSpriteNamesChecked), FIsActionButtonVisible::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::IsInSourceRegionEditMode))
146 Вызывает CommandList->MapAction( Commands.SetShowBounds, FExecuteAction::CreateSP( EditorViewportClientRef, &FEditorViewportClient::ToggleShowBounds ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FEditorViewportClient::IsSetShowBoundsChecked ) )
152 Вызывает CommandList->MapAction( Commands.SetShowCollision, FExecuteAction::CreateSP( EditorViewportClientRef, &FEditorViewportClient::SetShowCollision ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FEditorViewportClient::IsSetShowCollisionChecked ) )
158 Вызывает CommandList->MapAction( Commands.SetShowMeshEdges, FExecuteAction::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::ToggleShowMeshEdges), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::IsShowMeshEdgesChecked))
164 Вызывает CommandList->MapAction( Commands.SetShowSockets, FExecuteAction::CreateSP( EditorViewportClientRef, &FSpriteEditorViewportClient::ToggleShowSockets ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FSpriteEditorViewportClient::IsShowSocketsChecked ) )
170 Вызывает CommandList->MapAction( Commands.SetShowPivot, FExecuteAction::CreateSP( EditorViewportClientRef, &FSpriteEditorViewportClient::ToggleShowPivot ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FSpriteEditorViewportClient::IsShowPivotChecked ) )
177 Вызывает CommandList->MapAction( Commands.EnterViewMode, FExecuteAction::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::EnterViewMode), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::IsInViewMode))
182 Вызывает CommandList->MapAction( Commands.EnterSourceRegionEditMode, FExecuteAction::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::EnterSourceRegionEditMode), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FSpriteEditorViewportClient::IsInSourceRegionEditMode))
187 Вызывает CommandList->MapAction( Commands.EnterCollisionEditMode, FExecuteAction::CreateSP( EditorViewportClientRef, &FSpriteEditorViewportClient::EnterCollisionEditMode ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FSpriteEditorViewportClient::IsInCollisionEditMode ) )
192 Вызывает CommandList->MapAction( Commands.EnterRenderingEditMode, FExecuteAction::CreateSP( EditorViewportClientRef, &FSpriteEditorViewportClient::EnterRenderingEditMode ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FSpriteEditorViewportClient::IsInRenderingEditMode ) )
```

<a id="sym-26271"></a>

## SSpriteEditorViewport::MakeEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 199 · function

```
TSharedRef<FEditorViewportClient> SSpriteEditorViewport::MakeEditorViewportClient()
```

AST · строки 199–204

```
201 Записывает в EditorViewportClient значение MakeShareable(new FSpriteEditorViewportClient(SpriteEditorPtr, SharedThis(this)))
203 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-26272"></a>

## SSpriteEditorViewport::BuildViewportToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 206 · function

```
TSharedPtr<SWidget> SSpriteEditorViewport::BuildViewportToolbar()
```

AST · строки 206–209

```
208 Возвращает SNew(SSpriteEditorViewportToolbar, SharedThis(this))
```

<a id="sym-26273"></a>

## SSpriteEditorViewport::GetTransformToolbarVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 211 · function

```
EVisibility SSpriteEditorViewport::GetTransformToolbarVisibility() const
```

AST · строки 211–214

```
213 Возвращает EVisibility::Visible
```

<a id="sym-26274"></a>

## SSpriteEditorViewport::OnFocusViewportToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 216 · function

```
void SSpriteEditorViewport::OnFocusViewportToSelection()
```

Передаёт управление EditorViewportClient->RequestFocusOnSelection с аргументами /*bInstant=*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает EditorViewportClient->RequestFocusOnSelection(/*bInstant=*/ false)
```

<a id="sym-26275"></a>

## SSpriteEditorViewport::GetViewportWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 221 · function

```
TSharedRef<class SEditorViewport> SSpriteEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает SharedThis(this)
```

<a id="sym-26276"></a>

## SSpriteEditorViewport::GetExtenders

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 226 · function

```
TSharedPtr<FExtender> SSpriteEditorViewport::GetExtenders() const
```

AST · строки 226–230

```
228 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
229 Возвращает Result
```

<a id="sym-26277"></a>

## SSpriteEditorViewport::OnFloatingButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 232 · function

```
void SSpriteEditorViewport::OnFloatingButtonClicked()
```

AST · строки 232–234

```
233 Пустое тело функции.
```

<a id="sym-26278"></a>

## SSpriteEditorViewport::ShowExtractSpritesDialog

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 236 · function

```
void SSpriteEditorViewport::ShowExtractSpritesDialog()
```

AST · строки 236–245

```
238 Если (UPaperSprite* Sprite = SpriteEditorPtr.Pin()->GetSpriteBeingEdited())
240   Если (UTexture2D* SourceTexture = Sprite->GetSourceTexture())
242     Вызывает SPaperExtractSpritesDialog::ShowWindow(SourceTexture)
```

<a id="sym-26279"></a>

## SSpritePropertiesTabBody::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 254 · function

```
SSpritePropertiesTabBody::SLATE_BEGIN_ARGS(SSpritePropertiesTabBody)
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-26280"></a>

## SSpritePropertiesTabBody::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 261 · function

```
void SSpritePropertiesTabBody::Construct(const FArguments & InArgs,TSharedPtr<FSpriteEditor> InSpriteEditor)
```

AST · строки 261–271

```
263 Записывает в SpriteEditorPtr значение InSpriteEditor
265 Вызывает SSingleObjectDetailsPanel::Construct(SSingleObjectDetailsPanel::FArguments().HostCommandList(InSpriteEditor->GetToolkitCommands()).HostTabManager(InSpriteEditor->GetTabManager()), /*bAutomaticallyObserveViaGetObjectToObserve=*/ true, /*bAllowSearch=*/ true)
267 Объявляет — TAttribute<ESpriteEditorMode::Type> SpriteEditorMode = TAttribute<ESpriteEditorMode::Type>::Create( TAttribute<ESpriteEditorMode::Type>::FGetter::CreateSP(InSpriteEditor.ToSharedRef(), &FSpriteEditor::GetCurrentMode));
269 Объявляет — FOnGetDetailCustomizationInstance CustomizeSpritesForEditor = FOnGetDetailCustomizationInstance::CreateStatic(&FSpriteDetailsCustomization::MakeInstanceForSpriteEditor, SpriteEditorMode);
270 Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UPaperSprite::StaticClass(), CustomizeSpritesForEditor)
```

<a id="sym-26281"></a>

## SSpritePropertiesTabBody::GetObjectToObserve

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 274 · function

```
UObject * SSpritePropertiesTabBody::GetObjectToObserve() const
```

AST · строки 274–277

```
276 Возвращает SpriteEditorPtr.Pin()->GetSpriteBeingEdited()
```

<a id="sym-26282"></a>

## SSpritePropertiesTabBody::PopulateSlot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 279 · function

```
TSharedRef<SWidget> SSpritePropertiesTabBody::PopulateSlot(TSharedRef<SWidget> PropertyEditorWidget)
```

AST · строки 279–287

```
281 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ PropertyEditorWidget ]
```

<a id="sym-26283"></a>

## FSpriteEditor::FSpriteEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 294 · function

```
FSpriteEditor::FSpriteEditor()
```

AST · строки 294–297

```
295 Инициализирует — : SpriteBeingEdited(nullptr)
296 Пустое тело функции.
```

<a id="sym-26284"></a>

## FSpriteEditor::SpawnTab_Viewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 299 · function

```
TSharedRef<SDockTab> FSpriteEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 299–324

```
301 Возвращает SNew(SDockTab) .Label(LOCTEXT("ViewportTab_Title", "Viewport")) [ SNew(SOverlay) // The sprite editor viewport +SOverlay::Slot() [ ViewportPtr.ToSharedRef() ] // Bottom-right corner text indicating the preview nature of the sprite editor +SOverlay::Slot() .Padding(10) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "Graph.CornerText") .Text(this, &FSpriteEditor::GetCurrentModeCornerText) ] ]
```

<a id="sym-26285"></a>

## FSpriteEditor::SpawnTab_Details

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 326 · function

```
TSharedRef<SDockTab> FSpriteEditor::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 326–336

```
328 Объявляет — TSharedPtr<FSpriteEditor> SpriteEditorPtr = SharedThis(this);
331 Возвращает SNew(SDockTab) .Label(LOCTEXT("DetailsTab_Title", "Details")) [ SNew(SSpritePropertiesTabBody, SpriteEditorPtr) ]
```

<a id="sym-26286"></a>

## FSpriteEditor::SpawnTab_SpriteList

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 338 · function

```
TSharedRef<SDockTab> FSpriteEditor::SpawnTab_SpriteList(const FSpawnTabArgs & Args)
```

AST · строки 338–346

```
341 Возвращает SNew(SDockTab) .Label(LOCTEXT("SpriteListTab_Title", "Sprite List")) [ SpriteListPtr.ToSharedRef() ]
```

<a id="sym-26287"></a>

## FSpriteEditor::RegisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 348 · function

```
void FSpriteEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 348–369

```
350 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_SpriteEditor", "Sprite Editor"))
351 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
353 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
355 Вызывает InTabManager->RegisterTabSpawner(FSpriteEditorTabs::ViewportID, FOnSpawnTab::CreateSP(this, &FSpriteEditor::SpawnTab_Viewport)) .SetDisplayName( LOCTEXT("ViewportTab", "Viewport") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
360 Вызывает InTabManager->RegisterTabSpawner(FSpriteEditorTabs::DetailsID, FOnSpawnTab::CreateSP(this, &FSpriteEditor::SpawnTab_Details)) .SetDisplayName( LOCTEXT("DetailsTabLabel", "Details") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
365 Вызывает InTabManager->RegisterTabSpawner(FSpriteEditorTabs::SpriteListID, FOnSpawnTab::CreateSP(this, &FSpriteEditor::SpawnTab_SpriteList)) .SetDisplayName( LOCTEXT("SpriteListTabLabel", "Sprite List") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.ContentBrowser"))
```

<a id="sym-26288"></a>

## FSpriteEditor::UnregisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 371 · function

```
void FSpriteEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 371–378

```
373 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
375 Вызывает InTabManager->UnregisterTabSpawner(FSpriteEditorTabs::ViewportID)
376 Вызывает InTabManager->UnregisterTabSpawner(FSpriteEditorTabs::DetailsID)
377 Вызывает InTabManager->UnregisterTabSpawner(FSpriteEditorTabs::SpriteListID)
```

<a id="sym-26289"></a>

## FSpriteEditor::InitSpriteEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 380 · function

```
void FSpriteEditor::InitSpriteEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UPaperSprite * InitSprite)
```

AST · строки 380–442

```
382 Записывает в SpriteBeingEdited значение InitSprite
384 Вызывает FSpriteEditorCommands::Register()
385 Вызывает FSpriteGeometryEditCommands::Register()
387 Вызывает BindCommands()
389 Объявляет — TSharedPtr<FSpriteEditor> SpriteEditorPtr = SharedThis(this);
390 Записывает в ViewportPtr значение SNew(SSpriteEditorViewport, SpriteEditorPtr)
391 Записывает в SpriteListPtr значение SNew(SSpriteList, SpriteEditorPtr)
394 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_SpriteEditor_Layout_v7") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(true) ->AddTab(FSpriteEditorTabs::ViewportID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.75f) ->SetHideTabWell(true) ->AddTab(FSpriteEditorTabs::DetailsID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(FSpriteEditorTabs::SpriteListID, ETabState::OpenedTab) ) ) ) );
434 Вызывает InitAssetEditor(Mode, InitToolkitHost, SpriteEditorAppName, StandaloneDefaultLayout, /*bCreateDefaultStandaloneMenu=*/ true, /*bCreateDefaultToolbar=*/ true, InitSprite)
436 Вызывает ViewportPtr->ActivateEditMode()
439 Вызывает ExtendMenu()
440 Вызывает ExtendToolbar()
441 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-26290"></a>

## FSpriteEditor::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 444 · function

```
void FSpriteEditor::BindCommands()
```

AST · строки 444–446

```
445 Пустое тело функции.
```

<a id="sym-26291"></a>

## FSpriteEditor::GetToolkitFName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 448 · function

```
FName FSpriteEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "SpriteEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает FName("SpriteEditor")
```

<a id="sym-26292"></a>

## FSpriteEditor::GetBaseToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 453 · function

```
FText FSpriteEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "SpriteEditorAppLabel", "Sprite Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает LOCTEXT("SpriteEditorAppLabel", "Sprite Editor")
```

<a id="sym-26293"></a>

## FSpriteEditor::GetToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 458 · function

```
FText FSpriteEditor::GetToolkitName() const
```

AST · строки 458–461

```
460 Возвращает FText::FromString(SpriteBeingEdited->GetName())
```

<a id="sym-26294"></a>

## FSpriteEditor::GetToolkitToolTipText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 463 · function

```
FText FSpriteEditor::GetToolkitToolTipText() const
```

Возвращает результат FAssetEditorToolkit::GetToolTipTextForObject с аргументами SpriteBeingEdited. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает FAssetEditorToolkit::GetToolTipTextForObject(SpriteBeingEdited)
```

<a id="sym-26295"></a>

## FSpriteEditor::GetWorldCentricTabPrefix

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 468 · function

```
FString FSpriteEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "SpriteEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–471

```
470 Возвращает TEXT("SpriteEditor")
```

<a id="sym-26296"></a>

## FSpriteEditor::GetDocumentationLink

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 473 · function

```
FString FSpriteEditor::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "AnimatingObjects/Paper2D/Sprites". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает TEXT("AnimatingObjects/Paper2D/Sprites")
```

<a id="sym-26297"></a>

## FSpriteEditor::OnToolkitHostingStarted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 478 · function

```
void FSpriteEditor::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 478–486

```
479 Пустое тело функции.
```

<a id="sym-26298"></a>

## FSpriteEditor::OnToolkitHostingFinished

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 488 · function

```
void FSpriteEditor::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 488–492

```
489 Пустое тело функции.
```

<a id="sym-26299"></a>

## FSpriteEditor::GetWorldCentricTabColorScale

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 494 · function

```
FLinearColor FSpriteEditor::GetWorldCentricTabColorScale() const
```

AST · строки 494–497

```
496 Возвращает FLinearColor::White
```

<a id="sym-26300"></a>

## FSpriteEditor::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 499 · function

```
void FSpriteEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами SpriteBeingEdited. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает Collector.AddReferencedObject(SpriteBeingEdited)
```

<a id="sym-26301"></a>

## FSpriteEditor::GetSourceTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 504 · function

```
UTexture2D * FSpriteEditor::GetSourceTexture() const
```

Возвращает результат SpriteBeingEdited->GetSourceTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает SpriteBeingEdited->GetSourceTexture()
```

<a id="sym-26302"></a>

## FSpriteEditor::ExtendMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 509 · function

```
void FSpriteEditor::ExtendMenu()
```

AST · строки 509–511

```
510 Пустое тело функции.
```

<a id="sym-26303"></a>

## FSpriteEditor::ExtendToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 513 · function

```
void FSpriteEditor::ExtendToolbar()
```

AST · строки 513–561

```
515 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder) { const FSpriteEditorCommands& SpriteCommands = FSpriteEditorCommands::Get(); const FSpriteGeometryEditCommands& GeometryCommands = FSpriteGeometryEditCommands::Get(); ToolbarBuilder.BeginSection("Command"); { ToolbarBuilder.AddToolBarButton(SpriteCommands.SetShowSourceTexture); ToolbarBuilder.AddToolBarButton(SpriteCommands.ToggleShowRelatedSprites); ToolbarBuilder.AddToolBarButton(SpriteCommands.ToggleShowSpriteNames); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Tools"); { ToolbarBuilder.AddToolBarButton(SpriteCommands.ExtractSprites); ToolbarBuilder.AddToolBarButton(GeometryCommands.AddBoxShape); ToolbarBuilder.AddToolBarButton(GeometryCommands.ToggleAddPolygonMode); ToolbarBuilder.AddToolBarButton(GeometryCommands.AddCircleShape); ToolbarBuilder.AddToolBarButton(GeometryCommands.SnapAllVertices); } ToolbarBuilder.EndSection(); } }
542 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
544 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, ViewportPtr->GetCommandList(), FToolBarExtensionDelegate::CreateStatic( &Local::FillToolbar ) )
551 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, ViewportPtr->GetCommandList(), FToolBarExtensionDelegate::CreateSP(this, &FSpriteEditor::CreateModeToolbarWidgets))
557 Вызывает AddToolbarExtender(ToolbarExtender)
559 Объявляет — IPaper2DEditorModule* Paper2DEditorModule = &FModuleManager::LoadModuleChecked<IPaper2DEditorModule>("Paper2DEditor");
560 Вызывает AddToolbarExtender(Paper2DEditorModule->GetSpriteEditorToolBarExtensibilityManager()->GetAllExtenders())
```

<a id="sym-26304"></a>

## FSpriteEditor::ExtendToolbar::Local::FillToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 517 · function

```
void FSpriteEditor::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 517–539

```
519 Объявляет — const FSpriteEditorCommands& SpriteCommands = FSpriteEditorCommands::Get();
520 Объявляет — const FSpriteGeometryEditCommands& GeometryCommands = FSpriteGeometryEditCommands::Get();
522 Вызывает ToolbarBuilder.BeginSection("Command")
524 Вызывает ToolbarBuilder.AddToolBarButton(SpriteCommands.SetShowSourceTexture)
525 Вызывает ToolbarBuilder.AddToolBarButton(SpriteCommands.ToggleShowRelatedSprites)
526 Вызывает ToolbarBuilder.AddToolBarButton(SpriteCommands.ToggleShowSpriteNames)
528 Вызывает ToolbarBuilder.EndSection()
530 Вызывает ToolbarBuilder.BeginSection("Tools")
532 Вызывает ToolbarBuilder.AddToolBarButton(SpriteCommands.ExtractSprites)
533 Вызывает ToolbarBuilder.AddToolBarButton(GeometryCommands.AddBoxShape)
534 Вызывает ToolbarBuilder.AddToolBarButton(GeometryCommands.ToggleAddPolygonMode)
535 Вызывает ToolbarBuilder.AddToolBarButton(GeometryCommands.AddCircleShape)
536 Вызывает ToolbarBuilder.AddToolBarButton(GeometryCommands.SnapAllVertices)
538 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-26305"></a>

## FSpriteEditor::CreateEditorModeManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 563 · function

```
void FSpriteEditor::CreateEditorModeManager()
```

AST с фрагментами · строки 563–577

```
565 Вызывает check(ViewportPtr.IsValid())
566 Объявляет — TSharedPtr<FEditorViewportClient> ViewportClient = ViewportPtr->GetViewportClient();
567 Вызывает check(ViewportClient.IsValid())
568 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ViewportClient->TakeOwnershipOfModeManager(EditorModeManager);
570 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-26306"></a>

## FSpriteEditor::SetSpriteBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 579 · function

```
void FSpriteEditor::SetSpriteBeingEdited(UPaperSprite * NewSprite)
```

AST · строки 579–596

```
581 Если ((NewSprite != SpriteBeingEdited) && (NewSprite != nullptr))
583   Объявляет — UPaperSprite* OldSprite = SpriteBeingEdited;
584   Записывает в SpriteBeingEdited значение NewSprite
587   Вызывает ViewportPtr->NotifySpriteBeingEditedHasChanged()
590   Вызывает RemoveEditingObject(OldSprite)
591   Вызывает AddEditingObject(NewSprite)
594   Вызывает SpriteListPtr->SelectAsset(NewSprite)
```

<a id="sym-26307"></a>

## FSpriteEditor::GetCurrentMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 598 · function

```
ESpriteEditorMode::Type FSpriteEditor::GetCurrentMode() const
```

Возвращает результат ViewportPtr->GetCurrentMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает ViewportPtr->GetCurrentMode()
```

<a id="sym-26308"></a>

## FSpriteEditor::CreateModeToolbarWidgets

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 603 · function

```
void FSpriteEditor::CreateModeToolbarWidgets(FToolBarBuilder & IgnoredBuilder)
```

AST · строки 603–611

```
605 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(ViewportPtr->GetCommandList(), FMultiBoxCustomization::None);
606 Вызывает ToolbarBuilder.AddToolBarButton(FSpriteEditorCommands::Get().EnterViewMode)
607 Вызывает ToolbarBuilder.AddToolBarButton(FSpriteEditorCommands::Get().EnterSourceRegionEditMode)
608 Вызывает ToolbarBuilder.AddToolBarButton(FSpriteEditorCommands::Get().EnterCollisionEditMode)
609 Вызывает ToolbarBuilder.AddToolBarButton(FSpriteEditorCommands::Get().EnterRenderingEditMode)
610 Вызывает AddToolbarWidget(ToolbarBuilder.MakeWidget())
```

<a id="sym-26309"></a>

## FSpriteEditor::GetCurrentModeCornerText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.cpp, строка 613 · function

```
FText FSpriteEditor::GetCurrentModeCornerText() const
```

AST · строки 613–626

```
615 Выбор ветви — switch (GetCurrentMode())
617   Ветка ESpriteEditorMode::EditCollisionMode
618     Возвращает LOCTEXT("EditCollisionGeometry_CornerText", "Edit Collision")
619   Ветка ESpriteEditorMode::EditRenderingGeomMode
620     Возвращает LOCTEXT("EditRenderGeometry_CornerText", "Edit Render Geometry")
621   Ветка ESpriteEditorMode::EditSourceRegionMode
622     Возвращает LOCTEXT("EditSourceRegion_CornerText", "Edit Source Region")
623   Ветка default
624     Возвращает FText::GetEmpty()
```

<a id="sym-26310"></a>

## FSpriteEditor::FSpriteEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 35 · prototype

```
FSpriteEditor::FSpriteEditor()
```

[Разбор связанной реализации](symbols-0027.md#sym-26283)

<a id="sym-26311"></a>

## FSpriteEditor::RegisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 38 · prototype

```
void FSpriteEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0027.md#sym-26287)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-26312"></a>

## FSpriteEditor::UnregisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 39 · prototype

```
void FSpriteEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0027.md#sym-26288)

<a id="sym-26313"></a>

## FSpriteEditor::GetToolkitFName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 43 · prototype

```
FName FSpriteEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26291)

Комментарий исходника

```
FAssetEditorToolkit
```

<a id="sym-26314"></a>

## FSpriteEditor::GetBaseToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 44 · prototype

```
FText FSpriteEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26292)

<a id="sym-26315"></a>

## FSpriteEditor::GetToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 45 · prototype

```
FText FSpriteEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26293)

<a id="sym-26316"></a>

## FSpriteEditor::GetToolkitToolTipText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 46 · prototype

```
FText FSpriteEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26294)

<a id="sym-26317"></a>

## FSpriteEditor::GetWorldCentricTabColorScale

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 47 · prototype

```
FLinearColor FSpriteEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26299)

<a id="sym-26318"></a>

## FSpriteEditor::GetWorldCentricTabPrefix

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 48 · prototype

```
FString FSpriteEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26295)

<a id="sym-26319"></a>

## FSpriteEditor::GetDocumentationLink

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 49 · prototype

```
FString FSpriteEditor::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26296)

<a id="sym-26320"></a>

## FSpriteEditor::OnToolkitHostingStarted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 50 · prototype

```
void FSpriteEditor::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0027.md#sym-26297)

<a id="sym-26321"></a>

## FSpriteEditor::OnToolkitHostingFinished

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 51 · prototype

```
void FSpriteEditor::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0027.md#sym-26298)

<a id="sym-26322"></a>

## FSpriteEditor::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 55 · prototype

```
void FSpriteEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0027.md#sym-26300)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-26323"></a>

## FSpriteEditor::GetReferencerName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 56 · function

```
FString FSpriteEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSpriteEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает TEXT("FSpriteEditor")
```

<a id="sym-26324"></a>

## FSpriteEditor::GetSourceTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 63 · prototype

```
UTexture2D * FSpriteEditor::GetSourceTexture() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26301)

Комментарий исходника

```
Get the source texture for the current sprite being edited
```

<a id="sym-26325"></a>

## FSpriteEditor::InitSpriteEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 65 · prototype

```
void FSpriteEditor::InitSpriteEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UPaperSprite * InitSprite)
```

[Разбор связанной реализации](symbols-0027.md#sym-26289)

<a id="sym-26326"></a>

## FSpriteEditor::GetSpriteBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 67 · function

```
UPaperSprite * FSpriteEditor::GetSpriteBeingEdited() const
```

AST · строки 67–67

```
67 Возвращает SpriteBeingEdited
```

<a id="sym-26327"></a>

## FSpriteEditor::SetSpriteBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 68 · prototype

```
void FSpriteEditor::SetSpriteBeingEdited(UPaperSprite * NewSprite)
```

[Разбор связанной реализации](symbols-0027.md#sym-26306)

<a id="sym-26328"></a>

## FSpriteEditor::GetCurrentMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 70 · prototype

```
ESpriteEditorMode::Type FSpriteEditor::GetCurrentMode() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26307)

<a id="sym-26329"></a>

## FSpriteEditor::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 78 · prototype

```
void FSpriteEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0027.md#sym-26290)

<a id="sym-26330"></a>

## FSpriteEditor::ExtendMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 79 · prototype

```
void FSpriteEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-0027.md#sym-26302)

<a id="sym-26331"></a>

## FSpriteEditor::ExtendToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 80 · prototype

```
void FSpriteEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0027.md#sym-26303)

<a id="sym-26332"></a>

## FSpriteEditor::CreateEditorModeManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 81 · prototype

```
void FSpriteEditor::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-0027.md#sym-26305)

<a id="sym-26333"></a>

## FSpriteEditor::SpawnTab_Viewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 83 · prototype

```
TSharedRef<SDockTab> FSpriteEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0027.md#sym-26284)

<a id="sym-26334"></a>

## FSpriteEditor::SpawnTab_Details

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 84 · prototype

```
TSharedRef<SDockTab> FSpriteEditor::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0027.md#sym-26285)

<a id="sym-26335"></a>

## FSpriteEditor::SpawnTab_SpriteList

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 85 · prototype

```
TSharedRef<SDockTab> FSpriteEditor::SpawnTab_SpriteList(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0027.md#sym-26286)

<a id="sym-26336"></a>

## FSpriteEditor::CreateModeToolbarWidgets

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 87 · prototype

```
void FSpriteEditor::CreateModeToolbarWidgets(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0027.md#sym-26308)

<a id="sym-26337"></a>

## FSpriteEditor::GetCurrentModeCornerText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditor.h, строка 89 · prototype

```
FText FSpriteEditor::GetCurrentModeCornerText() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26309)

<a id="sym-26338"></a>

## FSpriteEditorCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorCommands.cpp, строка 10 · function

```
void FSpriteEditorCommands::RegisterCommands()
```

AST · строки 10–33

```
13 Вызывает UI_COMMAND(SetShowGrid, "Grid", "Displays the viewport grid.", EUserInterfaceActionType::ToggleButton, FInputChord())
14 Вызывает UI_COMMAND(SetShowSourceTexture, "Src Tex", "Toggles display of the source texture (useful when it is an atlas).", EUserInterfaceActionType::ToggleButton, FInputChord())
15 Вызывает UI_COMMAND(SetShowBounds, "Bounds", "Toggles display of the bounds of the static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord())
16 Вызывает UI_COMMAND(SetShowCollision, "Collision", "Toggles display of the simplified collision mesh of the static mesh, if one has been assigned.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::C, EModifierKey::Alt))
18 Вызывает UI_COMMAND(SetShowSockets, "Sockets", "Displays the sprite sockets.", EUserInterfaceActionType::ToggleButton, FInputChord())
20 Вызывает UI_COMMAND(SetShowPivot, "Pivot", "Display the pivot location of the sprite.", EUserInterfaceActionType::ToggleButton, FInputChord())
21 Вызывает UI_COMMAND(SetShowMeshEdges, "Mesh Edges", "Overlays the mesh edges on top of the view.", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает UI_COMMAND(ExtractSprites, "Extract Sprites", "Triggers the Extract Sprites dialog on the source texture.", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(ToggleShowRelatedSprites, "Other Sprites", "Toggles display of the source region bounds for other sprites that share the same source texture.", EUserInterfaceActionType::ToggleButton, FInputChord())
26 Вызывает UI_COMMAND(ToggleShowSpriteNames, "Sprite Names", "Toggles display of the name of each sprite that shares the same source texture.", EUserInterfaceActionType::ToggleButton, FInputChord())
29 Вызывает UI_COMMAND(EnterViewMode, "View", "View the sprite.", EUserInterfaceActionType::ToggleButton, FInputChord())
30 Вызывает UI_COMMAND(EnterSourceRegionEditMode, "Edit Source Region", "Edit the sprite source region.", EUserInterfaceActionType::ToggleButton, FInputChord())
31 Вызывает UI_COMMAND(EnterCollisionEditMode, "Edit Collision", "Edit the collision geometry.", EUserInterfaceActionType::ToggleButton, FInputChord())
32 Вызывает UI_COMMAND(EnterRenderingEditMode, "Edit RenderGeom", "Edit the rendering geometry (useful to reduce overdraw).", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-26339"></a>

## FSpriteEditorCommands::FSpriteEditorCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorCommands.h, строка 12 · function

```
FSpriteEditorCommands::FSpriteEditorCommands()
```

AST · строки 12–20

```
13 Инициализирует — : TCommands<FSpriteEditorCommands>( TEXT("SpriteEditor"), // Context name for fast lookup NSLOCTEXT("Contexts", "SpriteEditor", "Sprite Editor"), // Localized context name for displaying NAME_None, // Parent FPaperStyle::Get()->GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-26340"></a>

## FSpriteEditorCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorCommands.h, строка 23 · prototype

```
void FSpriteEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0027.md#sym-26338)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-26341"></a>

## FSelectionTypes::FSelectionTypes

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 21 · function

```
FSelectionTypes::FSelectionTypes()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-26342"></a>

## ISpriteSelectionContext::SelectedItemConvertWorldSpaceDeltaToLocalSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 30 · prototype

```
FVector2D ISpriteSelectionContext::SelectedItemConvertWorldSpaceDeltaToLocalSpace(const FVector & WorldSpaceDelta) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-26343"></a>

## ISpriteSelectionContext::WorldSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 31 · prototype

```
FVector2D ISpriteSelectionContext::WorldSpaceToTextureSpace(const FVector & SourcePoint) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-26344"></a>

## ISpriteSelectionContext::TextureSpaceToWorldSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 32 · prototype

```
FVector ISpriteSelectionContext::TextureSpaceToWorldSpace(const FVector2D & SourcePoint) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-26345"></a>

## ISpriteSelectionContext::SelectedItemGetUnitsPerPixel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 33 · prototype

```
float ISpriteSelectionContext::SelectedItemGetUnitsPerPixel() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-26346"></a>

## ISpriteSelectionContext::BeginTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 34 · prototype

```
void ISpriteSelectionContext::BeginTransaction(const FText & SessionName)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-26347"></a>

## ISpriteSelectionContext::MarkTransactionAsDirty

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 35 · prototype

```
void ISpriteSelectionContext::MarkTransactionAsDirty()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-26348"></a>

## ISpriteSelectionContext::EndTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 36 · prototype

```
void ISpriteSelectionContext::EndTransaction()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-26349"></a>

## ISpriteSelectionContext::InvalidateViewportAndHitProxies

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 37 · prototype

```
void ISpriteSelectionContext::InvalidateViewportAndHitProxies()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-26350"></a>

## FSpriteSelectedSourceRegion::FSpriteSelectedSourceRegion

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 50 · function

```
FSpriteSelectedSourceRegion::FSpriteSelectedSourceRegion()
```

AST · строки 50–54

```
51 Инициализирует — : FSelectedItem(FSelectionTypes::SourceRegion) , VertexIndex(0)
53 Пустое тело функции.
```

<a id="sym-26351"></a>

## FSpriteSelectedSourceRegion::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 56 · function

```
uint32 FSpriteSelectedSourceRegion::GetTypeHash() const
```

AST · строки 56–59

```
58 Возвращает VertexIndex
```

<a id="sym-26352"></a>

## FSpriteSelectedSourceRegion::Equals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 61 · function

```
bool FSpriteSelectedSourceRegion::Equals(const FSelectedItem & OtherItem) const
```

AST · строки 61–74

```
63 Если (OtherItem.IsA(FSelectionTypes::SourceRegion))
65   Объявляет — const FSpriteSelectedSourceRegion& V1 = *this;
66   Объявляет — const FSpriteSelectedSourceRegion& V2 = *(FSpriteSelectedSourceRegion*)(&OtherItem);
68   Возвращает (V1.VertexIndex == V2.VertexIndex) && (V1.SpritePtr == V2.SpritePtr)
70 Иначе
72   Возвращает false
```

<a id="sym-26353"></a>

## FSpriteSelectedSourceRegion::ApplyDeltaIndexed

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 76 · function

```
void FSpriteSelectedSourceRegion::ApplyDeltaIndexed(const FVector2D & WorldSpaceDelta,int32 TargetVertexIndex)
```

AST · строки 76–144

```
78 Если (UPaperSprite* Sprite = SpritePtr.Get())
80   Объявляет — UTexture2D* SourceTexture = Sprite->GetSourceTexture();
81   Объявляет — const FVector2D SourceDims = (SourceTexture != nullptr) ? FVector2D(SourceTexture->GetSurfaceWidth(), SourceTexture->GetSurfaceHeight()) : FVector2D::ZeroVector;
83   Объявляет — int32 XAxis = 0;
84   Объявляет — int32 YAxis = 0;
86   Выбор ветви — switch (VertexIndex)
88     Ветка 0
89       Записывает в XAxis значение -1
90       Записывает в YAxis значение -1
91       Выходит из ближайшего цикла или switch — break;
92     Ветка 1
93       Записывает в XAxis значение 1
94       Записывает в YAxis значение -1
95       Выходит из ближайшего цикла или switch — break;
96     Ветка 2
97       Записывает в XAxis значение 1
98       Записывает в YAxis значение 1
99       Выходит из ближайшего цикла или switch — break;
100     Ветка 3
101       Записывает в XAxis значение -1
102       Записывает в YAxis значение 1
103       Выходит из ближайшего цикла или switch — break;
104     Ветка 4
105       Записывает в YAxis значение -1
106       Выходит из ближайшего цикла или switch — break;
107     Ветка 5
108       Записывает в XAxis значение 1
109       Выходит из ближайшего цикла или switch — break;
110     Ветка 6
111       Записывает в YAxis значение 1
112       Выходит из ближайшего цикла или switch — break;
113     Ветка 7
114       Записывает в XAxis значение -1
115       Выходит из ближайшего цикла или switch — break;
116     Ветка default
117       Выходит из ближайшего цикла или switch — break;
120   Объявляет — const FVector2D TextureSpaceDelta = Sprite->ConvertWorldSpaceDeltaToTextureSpace(PaperAxisX * WorldSpaceDelta.X + PaperAxisY * WorldSpaceDelta.Y, /*bIgnoreRotation=*/ true);
122   Если (XAxis == -1)
124     Объявляет — const float AllowedDelta = FMath::Clamp(TextureSpaceDelta.X, -Sprite->SourceUV.X, Sprite->SourceDimension.X - 1);
125     Обновляет Sprite->SourceUV.X операцией += с AllowedDelta
126     Обновляет Sprite->SourceDimension.X операцией -= с AllowedDelta
128   Иначе
128     Если (XAxis == 1)
130       Записывает в Sprite->SourceDimension.X значение FMath::Clamp(Sprite->SourceDimension.X + TextureSpaceDelta.X, 1.0f, SourceDims.X - Sprite->SourceUV.X)
133   Если (YAxis == -1)
135     Объявляет — const float AllowedDelta = FMath::Clamp(TextureSpaceDelta.Y, -Sprite->SourceUV.Y, Sprite->SourceDimension.Y - 1);
136     Обновляет Sprite->SourceUV.Y операцией += с AllowedDelta
137     Обновляет Sprite->SourceDimension.Y операцией -= с AllowedDelta
139   Иначе
139     Если (YAxis == 1)
141       Записывает в Sprite->SourceDimension.Y значение FMath::Clamp(Sprite->SourceDimension.Y + TextureSpaceDelta.Y, 1.0f, SourceDims.Y - Sprite->SourceUV.Y)
```

<a id="sym-26354"></a>

## FSpriteSelectedSourceRegion::GetWorldPosIndexed

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 146 · function

```
FVector FSpriteSelectedSourceRegion::GetWorldPosIndexed(int32 TargetVertexIndex) const
```

AST · строки 146–192

```
148 Объявляет — FVector Result = FVector::ZeroVector;
150 Если (UPaperSprite* Sprite = SpritePtr.Get())
152   Объявляет — UTexture2D* SourceTexture = Sprite->GetSourceTexture();
153   Объявляет — const FVector2D SourceDims = (SourceTexture != nullptr) ? FVector2D(SourceTexture->GetSurfaceWidth(), SourceTexture->GetSurfaceHeight()) : FVector2D::ZeroVector;
154   Объявляет — FVector2D BoundsVertex = Sprite->SourceUV;
155   Выбор ветви — switch (VertexIndex)
157     Ветка 0
158       Выходит из ближайшего цикла или switch — break;
159     Ветка 1
160       Обновляет BoundsVertex.X операцией += с Sprite->SourceDimension.X
161       Выходит из ближайшего цикла или switch — break;
162     Ветка 2
163       Обновляет BoundsVertex.X операцией += с Sprite->SourceDimension.X
164       Обновляет BoundsVertex.Y операцией += с Sprite->SourceDimension.Y
165       Выходит из ближайшего цикла или switch — break;
166     Ветка 3
167       Обновляет BoundsVertex.Y операцией += с Sprite->SourceDimension.Y
168       Выходит из ближайшего цикла или switch — break;
169     Ветка 4
170       Обновляет BoundsVertex.X операцией += с Sprite->SourceDimension.X * 0.5f
171       Выходит из ближайшего цикла или switch — break;
172     Ветка 5
173       Обновляет BoundsVertex.X операцией += с Sprite->SourceDimension.X
174       Обновляет BoundsVertex.Y операцией += с Sprite->SourceDimension.Y * 0.5f
175       Выходит из ближайшего цикла или switch — break;
176     Ветка 6
177       Обновляет BoundsVertex.X операцией += с Sprite->SourceDimension.X * 0.5f
178       Обновляет BoundsVertex.Y операцией += с Sprite->SourceDimension.Y
179       Выходит из ближайшего цикла или switch — break;
180     Ветка 7
181       Обновляет BoundsVertex.Y операцией += с Sprite->SourceDimension.Y * 0.5f
182       Выходит из ближайшего цикла или switch — break;
183     Ветка default
184       Выходит из ближайшего цикла или switch — break;
187   Объявляет — const FVector PixelSpaceResult = BoundsVertex.X * PaperAxisX + (SourceDims.Y - BoundsVertex.Y) * PaperAxisY;
188   Записывает в Result значение PixelSpaceResult * Sprite->GetUnrealUnitsPerPixel()
191 Возвращает Result
```

<a id="sym-26355"></a>

## FSpriteSelectedSourceRegion::ApplyDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 194 · function

```
void FSpriteSelectedSourceRegion::ApplyDelta(const FVector2D & Delta,const FRotator & Rotation,const FVector & Scale3D,UE::Widget::EWidgetMode MoveMode)
```

AST · строки 194–200

```
196 Если (MoveMode == UE::Widget::WM_Translate)
198   Вызывает ApplyDeltaIndexed(Delta, VertexIndex)
```

<a id="sym-26356"></a>

## FSpriteSelectedSourceRegion::GetWorldPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 202 · function

```
FVector FSpriteSelectedSourceRegion::GetWorldPos() const
```

Возвращает результат GetWorldPosIndexed с аргументами VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает GetWorldPosIndexed(VertexIndex)
```

<a id="sym-26357"></a>

## FSpriteSelectedShape::FSpriteSelectedShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 229 · prototype

```
FSpriteSelectedShape::FSpriteSelectedShape(ISpriteSelectionContext * InEditorContext,FSpriteGeometryCollection & InGeometry,int32 InShapeIndex,bool bInIsBackground=false)
```

[Разбор связанной реализации](symbols-0026.md#sym-25939)

<a id="sym-26358"></a>

## FSpriteSelectedShape::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 232 · prototype

```
uint32 FSpriteSelectedShape::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25940)

Комментарий исходника

```
FSelectedItem interface
```

<a id="sym-26359"></a>

## FSpriteSelectedShape::GetMouseCursor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 233 · prototype

```
EMouseCursor::Type FSpriteSelectedShape::GetMouseCursor() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25941)

<a id="sym-26360"></a>

## FSpriteSelectedShape::Equals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 234 · prototype

```
bool FSpriteSelectedShape::Equals(const FSelectedItem & OtherItem) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25942)

<a id="sym-26361"></a>

## FSpriteSelectedShape::IsBackgroundObject

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 235 · prototype

```
bool FSpriteSelectedShape::IsBackgroundObject() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25943)

<a id="sym-26362"></a>

## FSpriteSelectedShape::ApplyDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 236 · prototype

```
void FSpriteSelectedShape::ApplyDelta(const FVector2D & Delta,const FRotator & Rotation,const FVector & Scale3D,UE::Widget::EWidgetMode MoveMode)
```

[Разбор связанной реализации](symbols-0026.md#sym-25944)

<a id="sym-26363"></a>

## FSpriteSelectedShape::GetWorldPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 237 · prototype

```
FVector FSpriteSelectedShape::GetWorldPos() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25945)

<a id="sym-26364"></a>

## FSpriteSelectedVertex::FSpriteSelectedVertex

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 257 · function

```
FSpriteSelectedVertex::FSpriteSelectedVertex(ISpriteSelectionContext * InEditorContext,FSpriteGeometryCollection & InGeometry,int32 InShapeIndex,int32 InVertexIndex)
```

AST · строки 257–264

```
258 Инициализирует — : FSelectedItem(FSelectionTypes::Vertex) , EditorContext(InEditorContext) , Geometry(InGeometry) , ShapeIndex(InShapeIndex) , VertexIndex(InVertexIndex)
263 Пустое тело функции.
```

<a id="sym-26365"></a>

## FSpriteSelectedVertex::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 266 · function

```
uint32 FSpriteSelectedVertex::GetTypeHash() const
```

AST · строки 266–269

```
268 Возвращает VertexIndex + (ShapeIndex * 311)
```

<a id="sym-26366"></a>

## FSpriteSelectedVertex::Equals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 271 · function

```
bool FSpriteSelectedVertex::Equals(const FSelectedItem & OtherItem) const
```

AST · строки 271–284

```
273 Если (OtherItem.IsA(FSelectionTypes::Vertex))
275   Объявляет — const FSpriteSelectedVertex& V1 = *this;
276   Объявляет — const FSpriteSelectedVertex& V2 = *(FSpriteSelectedVertex*)(&OtherItem);
278   Возвращает (V1.VertexIndex == V2.VertexIndex) && (V1.ShapeIndex == V2.ShapeIndex) && (&(V1.Geometry) == &(V2.Geometry))
280 Иначе
282   Возвращает false
```

<a id="sym-26367"></a>

## FSpriteSelectedVertex::ApplyDeltaIndexed

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 286 · function

```
void FSpriteSelectedVertex::ApplyDeltaIndexed(const FVector2D & Delta,int32 TargetVertexIndex)
```

AST · строки 286–306

```
288 Если (Geometry.Shapes.IsValidIndex(ShapeIndex))
290   Объявляет — FSpriteGeometryShape& Shape = Geometry.Shapes[ShapeIndex];
291   Объявляет — TArray<FVector2D>& Vertices = Shape.Vertices;
292   Записывает в TargetVertexIndex значение (Vertices.Num() > 0) ? (TargetVertexIndex % Vertices.Num()) : 0
293   Если (Vertices.IsValidIndex(TargetVertexIndex))
295     Объявляет — FVector2D& ShapeSpaceVertex = Vertices[TargetVertexIndex];
297     Объявляет — const FVector WorldSpaceDelta = PaperAxisX * Delta.X + PaperAxisY * Delta.Y;
298     Объявляет — const FVector2D TextureSpaceDelta = EditorContext->SelectedItemConvertWorldSpaceDeltaToLocalSpace(WorldSpaceDelta);
299     Объявляет — const FVector2D NewTextureSpacePos = Shape.ConvertShapeSpaceToTextureSpace(ShapeSpaceVertex) + TextureSpaceDelta;
300     Записывает в ShapeSpaceVertex значение Shape.ConvertTextureSpaceToShapeSpace(NewTextureSpacePos)
302     Записывает в Geometry.GeometryType значение ESpritePolygonMode::FullyCustom
303     Записывает в Shape.ShapeType значение ESpriteShapeType::Polygon
```

<a id="sym-26368"></a>

## FSpriteSelectedVertex::GetWorldPosIndexed

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 308 · function

```
FVector FSpriteSelectedVertex::GetWorldPosIndexed(int32 TargetVertexIndex) const
```

AST · строки 308–326

```
310 Объявляет — FVector Result = FVector::ZeroVector;
312 Если (Geometry.Shapes.IsValidIndex(ShapeIndex))
314   Объявляет — const FSpriteGeometryShape& Shape = Geometry.Shapes[ShapeIndex];
315   Объявляет — const TArray<FVector2D>& Vertices = Shape.Vertices;
316   Записывает в TargetVertexIndex значение (Vertices.Num() > 0) ? (TargetVertexIndex % Vertices.Num()) : 0
317   Если (Vertices.IsValidIndex(TargetVertexIndex))
319     Объявляет — const FVector2D& ShapeSpacePos = Vertices[TargetVertexIndex];
320     Объявляет — const FVector2D TextureSpacePos = Shape.ConvertShapeSpaceToTextureSpace(ShapeSpacePos);
321     Записывает в Result значение EditorContext->TextureSpaceToWorldSpace(TextureSpacePos)
325 Возвращает Result
```

<a id="sym-26369"></a>

## FSpriteSelectedVertex::ApplyDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 328 · function

```
void FSpriteSelectedVertex::ApplyDelta(const FVector2D & Delta,const FRotator & Rotation,const FVector & Scale3D,UE::Widget::EWidgetMode MoveMode)
```

AST · строки 328–334

```
330 Если (MoveMode == UE::Widget::WM_Translate)
332   Вызывает ApplyDeltaIndexed(Delta, VertexIndex)
```

<a id="sym-26370"></a>

## FSpriteSelectedVertex::GetWorldPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 336 · function

```
FVector FSpriteSelectedVertex::GetWorldPos() const
```

Возвращает результат GetWorldPosIndexed с аргументами VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает GetWorldPosIndexed(VertexIndex)
```

<a id="sym-26371"></a>

## FSpriteSelectedEdge::FSpriteSelectedEdge

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 350 · function

```
FSpriteSelectedEdge::FSpriteSelectedEdge(ISpriteSelectionContext * InEditorContext,FSpriteGeometryCollection & InGeometry,int32 InShapeIndex,int32 InVertexIndex)
```

AST · строки 350–354

```
351 Инициализирует — : FSpriteSelectedVertex(InEditorContext, InGeometry, InShapeIndex, InVertexIndex)
353 Записывает в TypeName значение FSelectionTypes::Edge
```

<a id="sym-26372"></a>

## FSpriteSelectedEdge::IsA

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 356 · function

```
bool FSpriteSelectedEdge::IsA(FName TestType) const
```

AST · строки 356–359

```
358 Возвращает (TestType == TypeName) || (TestType == FSelectionTypes::Vertex)
```

<a id="sym-26373"></a>

## FSpriteSelectedEdge::Equals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 361 · function

```
bool FSpriteSelectedEdge::Equals(const FSelectedItem & OtherItem) const
```

AST · строки 361–374

```
363 Если (OtherItem.IsA(FSelectionTypes::Edge))
365   Объявляет — const FSpriteSelectedEdge& E1 = *this;
366   Объявляет — const FSpriteSelectedEdge& E2 = *(FSpriteSelectedEdge*)(&OtherItem);
368   Возвращает (E1.VertexIndex == E2.VertexIndex) && (E1.ShapeIndex == E2.ShapeIndex) && (&(E1.Geometry) == &(E2.Geometry))
370 Иначе
372   Возвращает false
```

<a id="sym-26374"></a>

## FSpriteSelectedEdge::ApplyDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 376 · function

```
void FSpriteSelectedEdge::ApplyDelta(const FVector2D & Delta,const FRotator & Rotation,const FVector & Scale3D,UE::Widget::EWidgetMode MoveMode)
```

AST · строки 376–380

```
378 Вызывает ApplyDeltaIndexed(Delta, VertexIndex)
379 Вызывает ApplyDeltaIndexed(Delta, VertexIndex+1)
```

<a id="sym-26375"></a>

## FSpriteSelectedEdge::GetWorldPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSelections.h, строка 382 · function

```
FVector FSpriteSelectedEdge::GetWorldPos() const
```

AST · строки 382–388

```
384 Объявляет — const FVector Pos1 = GetWorldPosIndexed(VertexIndex);
385 Объявляет — const FVector Pos2 = GetWorldPosIndexed(VertexIndex+1);
387 Возвращает (Pos1 + Pos2) * 0.5f
```

<a id="sym-26376"></a>

## USpriteEditorSettings::USpriteEditorSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSettings.cpp, строка 10 · function

```
USpriteEditorSettings::USpriteEditorSettings()
```

AST · строки 10–14

```
11 Инициализирует — : BackgroundColor(55, 55, 55) , bShowGridByDefault(false)
13 Пустое тело функции.
```

<a id="sym-26377"></a>

## USpriteEditorSettings::USpriteEditorSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorSettings.h, строка 14 · prototype

```
USpriteEditorSettings::USpriteEditorSettings()
```

[Разбор связанной реализации](symbols-0027.md#sym-26376)

<a id="sym-26378"></a>

## FSpriteEditorViewportClient::FSpriteEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 73 · function

```
FSpriteEditorViewportClient::FSpriteEditorViewportClient(TWeakPtr<FSpriteEditor> InSpriteEditor,TWeakPtr<class SEditorViewport> InSpriteEditorViewportPtr)
```

AST · строки 73–129

```
74 Инициализирует — : CurrentMode(ESpriteEditorMode::ViewMode) , SpriteEditorPtr(InSpriteEditor) , SpriteEditorViewportPtr(InSpriteEditorViewportPtr)
78 Вызывает check(SpriteEditorPtr.IsValid() && SpriteEditorViewportPtr.IsValid())
81 Вызывает Widget->SetUsesEditorModeTools(ModeTools.Get())
83 Записывает в PreviewScene значение &OwnedPreviewScene
84 Вызывает ((FAssetEditorModeManager*)ModeTools.Get())->SetPreviewScene(PreviewScene)
86 Вызывает SetRealtime(true)
88 Записывает в bManipulating значение false
89 Записывает в bManipulationDirtiedSomething значение false
90 Записывает в ScopedTransaction значение nullptr
92 Записывает в bShowSourceTexture значение false
93 Записывает в bShowSockets значение true
94 Записывает в bShowPivot значение true
95 Записывает в bShowRelatedSprites значение true
96 Записывает в bShowNamesForSprites значение true
98 Записывает в DrawHelper.bDrawGrid значение GetDefault<USpriteEditorSettings>()->bShowGridByDefault
100 Вызывает EngineShowFlags.DisableAdvancedFeatures()
101 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
105 Записывает в RenderSpriteComponent значение NewObject<UPaperSpriteComponent>()
106 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
107 Вызывает RenderSpriteComponent->SetSprite(Sprite)
109 Вызывает PreviewScene->AddComponent(RenderSpriteComponent, FTransform::Identity)
114 Объявляет — UPaperSprite* DummySprite = NewObject<UPaperSprite>();
115 Записывает в DummySprite->SpriteCollisionDomain значение ESpriteCollisionMode::None
116 Записывает в DummySprite->PivotMode значение ESpritePivotMode::Bottom_Left
117 Записывает в DummySprite->CollisionGeometry.GeometryType значение ESpritePolygonMode::SourceBoundingBox
118 Записывает в DummySprite->RenderGeometry.GeometryType значение ESpritePolygonMode::SourceBoundingBox
120 Записывает в SourceTextureViewComponent значение NewObject<UPaperSpriteComponent>()
121 Вызывает SourceTextureViewComponent->SetSprite(DummySprite)
122 Вызывает UpdateSourceTextureSpriteFromSprite(GetSpriteBeingEdited())
125 Объявляет — const FTransform Transform(-1.0f * PaperAxisZ);
126 Вызывает SourceTextureViewComponent->SetVisibleFlag(false)
127 Вызывает PreviewScene->AddComponent(SourceTextureViewComponent, Transform)
```

<a id="sym-26379"></a>

## FSpriteEditorViewportClient::ActivateEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 131 · function

```
void FSpriteEditorViewportClient::ActivateEditMode()
```

AST · строки 131–142

```
134 Вызывает ModeTools->SetDefaultMode(FSpriteGeometryEditMode::EM_SpriteGeometry)
135 Вызывает ModeTools->ActivateDefaultMode()
137 Объявляет — FSpriteGeometryEditMode* GeometryEditMode = ModeTools->GetActiveModeTyped<FSpriteGeometryEditMode>(FSpriteGeometryEditMode::EM_SpriteGeometry);
138 Вызывает check(GeometryEditMode)
139 Вызывает GeometryEditMode->SetEditorContext(this)
140 Вызывает GeometryEditMode->BindCommands(SpriteEditorViewportPtr.Pin()->GetCommandList())
141 Вызывает ModeTools->SetWidgetMode(UE::Widget::WM_Translate)
```

<a id="sym-26380"></a>

## FSpriteEditorViewportClient::UpdateSourceTextureSpriteFromSprite

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 144 · function

```
void FSpriteEditorViewportClient::UpdateSourceTextureSpriteFromSprite(UPaperSprite * SourceSprite)
```

AST · строки 144–211

```
146 Объявляет — UPaperSprite* TargetSprite = SourceTextureViewComponent->GetSprite();
147 Вызывает check(TargetSprite)
149 Если (SourceSprite != nullptr)
151   Если ((SourceSprite->GetSourceTexture() != TargetSprite->GetSourceTexture()) || (TargetSprite->PixelsPerUnrealUnit != SourceSprite->PixelsPerUnrealUnit))
153     Объявляет — FComponentReregisterContext ReregisterSprite(SourceTextureViewComponent);
155     Объявляет — FSpriteAssetInitParameters SpriteReinitParams;
157     Вызывает SpriteReinitParams.SetTextureAndFill(SourceSprite->GetSourceTexture())
158     Записывает в SpriteReinitParams.DefaultMaterialOverride значение SourceSprite->DefaultMaterial
159     Записывает в SpriteReinitParams.AlternateMaterialOverride значение SourceSprite->AlternateMaterial
160     Вызывает SpriteReinitParams.SetPixelsPerUnrealUnit(SourceSprite->PixelsPerUnrealUnit)
161     Вызывает TargetSprite->InitializeSprite(SpriteReinitParams)
163     Вызывает RequestFocusOnSelection(/*bInstant=*/ true)
168   Объявляет — FVector2D CurrentPivotPosition;
169   Объявляет — ESpritePivotMode::Type CurrentPivotMode = TargetSprite->GetPivotMode(/*out*/CurrentPivotPosition);
171   Объявляет — FVector Translation(1.0f * PaperAxisZ);
172   Если (IsInSourceRegionEditMode())
174     Если (CurrentPivotMode != ESpritePivotMode::Bottom_Left)
176       Вызывает TargetSprite->SetPivotMode(ESpritePivotMode::Bottom_Left, FVector2D::ZeroVector)
177       Вызывает TargetSprite->PostEditChange()
179     Вызывает SourceTextureViewComponent->SetSpriteColor(FLinearColor::White)
180     Вызывает SourceTextureViewComponent->SetWorldTransform(FTransform(Translation))
182   Иначе
184     Объявляет — const FVector2D PivotPosition = SourceSprite->GetPivotPosition();
185     Если (CurrentPivotMode != ESpritePivotMode::Custom || CurrentPivotPosition != PivotPosition)
187       Вызывает TargetSprite->SetPivotMode(ESpritePivotMode::Custom, PivotPosition)
188       Вызывает TargetSprite->PostEditChange()
192     Вызывает SourceTextureViewComponent->SetSpriteColor(SpriteEditingConstants::SourceTextureDarkTintColor)
194     Объявляет — const bool bRotated = SourceSprite->IsRotatedInSourceImage();
195     Если (bRotated)
197       Объявляет — FQuat Rotation(PaperAxisZ, FMath::DegreesToRadians(90.0f));
198       Вызывает SourceTextureViewComponent->SetWorldTransform(FTransform(Rotation, Translation))
200     Иначе
202       Вызывает SourceTextureViewComponent->SetWorldTransform(FTransform(Translation))
206 Иначе
209   Записывает в TargetSprite->SourceTexture значение nullptr
```

<a id="sym-26381"></a>

## FSpriteEditorViewportClient::SourceTextureSpaceToScreenSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 213 · function

```
FVector2D FSpriteEditorViewportClient::SourceTextureSpaceToScreenSpace(const FSceneView & View,const FVector2D & SourcePoint) const
```

AST · строки 213–220

```
215 Объявляет — const FVector WorldSpacePoint = SourceTextureSpaceToWorldSpace(SourcePoint);
217 Объявляет — FVector2D PixelLocation;
218 Вызывает View.WorldToPixel(WorldSpacePoint, /*out*/ PixelLocation)
219 Возвращает PixelLocation
```

<a id="sym-26382"></a>

## FSpriteEditorViewportClient::SourceTextureSpaceToWorldSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 222 · function

```
FVector FSpriteEditorViewportClient::SourceTextureSpaceToWorldSpace(const FVector2D & SourcePoint) const
```

AST · строки 222–226

```
224 Объявляет — UPaperSprite* Sprite = SourceTextureViewComponent->GetSprite();
225 Возвращает Sprite->ConvertTextureSpaceToWorldSpace(SourcePoint)
```

<a id="sym-26383"></a>

## FSpriteEditorViewportClient::DrawRelatedSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 228 · function

```
void FSpriteEditorViewportClient::DrawRelatedSprites(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,const FLinearColor & BoundsColor,const FLinearColor & NameColor)
```

AST · строки 228–269

```
230 Объявляет — const FLinearColor ShadowColor = FLinearColor::Black;
232 Цикл — for (int32 SpriteIndex = 0; SpriteIndex < RelatedSprites.Num(); ++SpriteIndex)
234   Объявляет — FRelatedSprite& RelatedSprite = RelatedSprites[SpriteIndex];
235   Объявляет — const FVector2D& SourceUV = RelatedSprite.SourceUV;
236   Объявляет — const FVector2D& SourceDimension = RelatedSprite.SourceDimension;
238   Если (bShowNamesForSprites)
240     Объявляет — const FVector2D TextPos = SourceTextureSpaceToScreenSpace(View, SourceUV + SourceDimension*0.5f);
242     Объявляет — const FText AssetNameText = FText::AsCultureInvariant(RelatedSprite.AssetData.AssetName.ToString());
243     Объявляет — FCanvasTextItem TextItem(TextPos, AssetNameText, GEngine->GetSmallFont(), NameColor);
244     Вызывает TextItem.EnableShadow(ShadowColor)
245     Записывает в TextItem.bCentreX значение true
246     Записывает в TextItem.bCentreY значение true
248     Вызывает TextItem.Draw(&Canvas)
251   Если (bShowRelatedSprites)
253     Объявляет — FVector2D BoundsVertices[4];
254     Записывает в BoundsVertices[0] значение SourceTextureSpaceToScreenSpace(View, SourceUV)
255     Записывает в BoundsVertices[1] значение SourceTextureSpaceToScreenSpace(View, SourceUV + FVector2D(SourceDimension.X, 0))
256     Записывает в BoundsVertices[2] значение SourceTextureSpaceToScreenSpace(View, SourceUV + FVector2D(SourceDimension.X, SourceDimension.Y))
257     Записывает в BoundsVertices[3] значение SourceTextureSpaceToScreenSpace(View, SourceUV + FVector2D(0, SourceDimension.Y))
259     Цикл — for (int32 VertexIndex = 0; VertexIndex < 4; ++VertexIndex)
261       Объявляет — const int32 NextVertexIndex = (VertexIndex + 1) % 4;
263       Объявляет — FCanvasLineItem LineItem(BoundsVertices[VertexIndex], BoundsVertices[NextVertexIndex]);
264       Вызывает LineItem.SetColor(BoundsColor)
265       Вызывает Canvas.DrawItem(LineItem)
```

<a id="sym-26384"></a>

## FSpriteEditorViewportClient::DrawSourceRegion

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 271 · function

```
void FSpriteEditorViewportClient::DrawSourceRegion(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,const FLinearColor & GeometryVertexColor)
```

AST · строки 271–353

```
273 Объявляет — const bool bIsHitTesting = Canvas.IsHitTesting();
274 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
276 Объявляет — const float CornerCollisionVertexSize = 8.0f;
277 Объявляет — const float EdgeCollisionVertexSize = 6.0f;
279 Объявляет — const FLinearColor GeometryLineColor(GeometryVertexColor.R, GeometryVertexColor.G, GeometryVertexColor.B, 0.5f * GeometryVertexColor.A);
281 Объявляет — const bool bDrawEdgeHitProxies = true;
282 Объявляет — const bool bDrawCornerHitProxies = true;
284 Объявляет — FVector2D BoundsVertices[4];
285 Записывает в BoundsVertices[0] значение SourceTextureSpaceToScreenSpace(View, Sprite->SourceUV)
286 Записывает в BoundsVertices[1] значение SourceTextureSpaceToScreenSpace(View, Sprite->SourceUV + FVector2D(Sprite->SourceDimension.X, 0))
287 Записывает в BoundsVertices[2] значение SourceTextureSpaceToScreenSpace(View, Sprite->SourceUV + FVector2D(Sprite->SourceDimension.X, Sprite->SourceDimension.Y))
288 Записывает в BoundsVertices[3] значение SourceTextureSpaceToScreenSpace(View, Sprite->SourceUV + FVector2D(0, Sprite->SourceDimension.Y))
290 Если (bShowNamesForSprites)
292   Объявляет — const FVector2D TextPos = SourceTextureSpaceToScreenSpace(View, Sprite->SourceUV + FVector2D(Sprite->SourceDimension.X*0.5f, Sprite->SourceDimension.Y*0.5f));
294   Объявляет — const FText AssetNameText = FText::AsCultureInvariant(Sprite->GetName());
295   Объявляет — FCanvasTextItem TextItem(TextPos, AssetNameText, GEngine->GetSmallFont(), FLinearColor::White);
296   Вызывает TextItem.EnableShadow(FLinearColor::Black)
297   Записывает в TextItem.bCentreX значение true
298   Записывает в TextItem.bCentreY значение true
300   Вызывает TextItem.Draw(&Canvas)
303 Цикл — for (int32 VertexIndex = 0; VertexIndex < 4; ++VertexIndex)
305   Объявляет — const int32 NextVertexIndex = (VertexIndex + 1) % 4;
308   Если (bIsHitTesting)
310     Объявляет — TSharedPtr<FSpriteSelectedSourceRegion> Data = MakeShareable(new FSpriteSelectedSourceRegion());
311     Записывает в Data->SpritePtr значение Sprite
312     Записывает в Data->VertexIndex значение 4 + VertexIndex
313     Вызывает Canvas.SetHitProxy(new HSpriteSelectableObjectHitProxy(Data))
316   Объявляет — FCanvasLineItem LineItem(BoundsVertices[VertexIndex], BoundsVertices[NextVertexIndex]);
317   Вызывает LineItem.SetColor(GeometryVertexColor)
318   Вызывает Canvas.DrawItem(LineItem)
321   Если (bDrawEdgeHitProxies)
323     Объявляет — const FVector2D MidPoint = (BoundsVertices[VertexIndex] + BoundsVertices[NextVertexIndex]) * 0.5f;
324     Вызывает Canvas.DrawTile(MidPoint.X - EdgeCollisionVertexSize*0.5f, MidPoint.Y - EdgeCollisionVertexSize*0.5f, EdgeCollisionVertexSize, EdgeCollisionVertexSize, 0.f, 0.f, 1.f, 1.f, GeometryVertexColor, GWhiteTexture)
327   Если (bIsHitTesting)
329     Вызывает Canvas.SetHitProxy(nullptr)
333   Если (bDrawCornerHitProxies)
335     Объявляет — const FVector2D CornerPoint = BoundsVertices[VertexIndex];
337     Если (bIsHitTesting)
339       Объявляет — TSharedPtr<FSpriteSelectedSourceRegion> Data = MakeShareable(new FSpriteSelectedSourceRegion());
340       Записывает в Data->SpritePtr значение Sprite
341       Записывает в Data->VertexIndex значение VertexIndex
342       Вызывает Canvas.SetHitProxy(new HSpriteSelectableObjectHitProxy(Data))
345     Вызывает Canvas.DrawTile(CornerPoint.X - CornerCollisionVertexSize * 0.5f, CornerPoint.Y - CornerCollisionVertexSize * 0.5f, CornerCollisionVertexSize, CornerCollisionVertexSize, 0.f, 0.f, 1.f, 1.f, GeometryVertexColor, GWhiteTexture)
347     Если (bIsHitTesting)
349       Вызывает Canvas.SetHitProxy(nullptr)
```

<a id="sym-26385"></a>

## FSpriteEditorViewportClient::AnalyzeSpriteMaterialType

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 355 · function

```
void FSpriteEditorViewportClient::AnalyzeSpriteMaterialType(UPaperSprite * Sprite,int32 & OutNumOpaque,int32 & OutNumMasked,int32 & OutNumTranslucent)
```

AST · строки 355–398

```
357 Операция — struct Local { static void AttributeTrianglesByMaterialType(int32 NumTriangles, UMaterialInterface* Material, int32& NumOpaqueTriangles, int32& NumMaskedTriangles, int32& NumTranslucentTriangles) { if (Material != nullptr) { if (IsOpaqueBlendMode(*Material)) { NumOpaqueTriangles += NumTriangles; } else if (IsMaskedBlendMode(*Material)) { NumMaskedTriangles += NumTriangles; } else { NumTranslucentTriangles += NumTriangles; } } } }
379 Записывает в OutNumOpaque значение 0
380 Записывает в OutNumMasked значение 0
381 Записывает в OutNumTranslucent значение 0
383 Объявляет — int32 NumVerts = Sprite->BakedRenderData.Num();
384 Объявляет — int32 DefaultTriangles = 0;
385 Объявляет — int32 AlternateTriangles = 0;
386 Если (Sprite->AlternateMaterialSplitIndex != INDEX_NONE)
388   Записывает в DefaultTriangles значение Sprite->AlternateMaterialSplitIndex / 3
389   Записывает в AlternateTriangles значение (NumVerts - Sprite->AlternateMaterialSplitIndex) / 3
391 Иначе
393   Записывает в DefaultTriangles значение NumVerts / 3
396 Вызывает Local::AttributeTrianglesByMaterialType(DefaultTriangles, Sprite->GetDefaultMaterial(), /*inout*/ OutNumOpaque, /*inout*/ OutNumMasked, /*inout*/ OutNumTranslucent)
397 Вызывает Local::AttributeTrianglesByMaterialType(AlternateTriangles, Sprite->GetAlternateMaterial(), /*inout*/ OutNumOpaque, /*inout*/ OutNumMasked, /*inout*/ OutNumTranslucent)
```

<a id="sym-26386"></a>

## FSpriteEditorViewportClient::AnalyzeSpriteMaterialType::Local::AttributeTrianglesByMaterialType

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 359 · function

```
void FSpriteEditorViewportClient::AnalyzeSpriteMaterialType::Local::AttributeTrianglesByMaterialType(int32 NumTriangles,UMaterialInterface * Material,int32 & NumOpaqueTriangles,int32 & NumMaskedTriangles,int32 & NumTranslucentTriangles)
```

AST · строки 359–376

```
361 Если (Material != nullptr)
363   Если (IsOpaqueBlendMode(*Material))
365     Обновляет NumOpaqueTriangles операцией += с NumTriangles
367   Иначе
367     Если (IsMaskedBlendMode(*Material))
369       Обновляет NumMaskedTriangles операцией += с NumTriangles
371     Иначе
373       Обновляет NumTranslucentTriangles операцией += с NumTriangles
```

<a id="sym-26387"></a>

## FSpriteEditorViewportClient::DrawRenderStats

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 400 · function

```
void FSpriteEditorViewportClient::DrawRenderStats(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,class UPaperSprite * Sprite,int32 & YPos)
```

AST · строки 400–453

```
402 Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), LOCTEXT("RenderGeomBaked", "Render Geometry (baked)"), GEngine->GetSmallFont(), FLinearColor::White);
403 Вызывает TextItem.EnableShadow(FLinearColor::Black)
405 Вызывает TextItem.Draw(&Canvas)
406 Обновляет TextItem.Position операцией += с FVector2D(6.0f, 18.0f)
408 Объявляет — int32 NumOpaqueTriangles = 0;
409 Объявляет — int32 NumMaskedTriangles = 0;
410 Объявляет — int32 NumTranslucentTriangles = 0;
411 Вызывает AnalyzeSpriteMaterialType(Sprite, /*out*/ NumOpaqueTriangles, /*out*/ NumMaskedTriangles, /*out*/ NumTranslucentTriangles)
413 Объявляет — int32 NumSections = (Sprite->AlternateMaterialSplitIndex != INDEX_NONE) ? 2 : 1;
414 Если (NumSections > 1)
416   Записывает в TextItem.Text значение FText::Format(LOCTEXT("SectionCount", "Sections: {0}"), FText::AsNumber(NumSections))
417   Вызывает TextItem.Draw(&Canvas)
418   Обновляет TextItem.Position.Y операцией += с 18.0f
422 Если (NumOpaqueTriangles > 0)
424   Записывает в TextItem.Text значение FText::Format(LOCTEXT("OpaqueTriangleCount", "Triangles: {0} (opaque)"), FText::AsNumber(NumOpaqueTriangles))
425   Вызывает TextItem.Draw(&Canvas)
426   Обновляет TextItem.Position.Y операцией += с 18.0f
429 Если (NumMaskedTriangles > 0)
431   Записывает в TextItem.Text значение FText::Format(LOCTEXT("MaskedTriangleCount", "Triangles: {0} (masked)"), FText::AsNumber(NumMaskedTriangles))
432   Вызывает TextItem.Draw(&Canvas)
433   Обновляет TextItem.Position.Y операцией += с 18.0f
436 Если (NumTranslucentTriangles > 0)
438   Записывает в TextItem.Text значение FText::Format(LOCTEXT("TranslucentTriangleCount", "Triangles: {0} (translucent)"), FText::AsNumber(NumTranslucentTriangles))
439   Вызывает TextItem.Draw(&Canvas)
440   Обновляет TextItem.Position.Y операцией += с 18.0f
443 Если ((NumOpaqueTriangles + NumMaskedTriangles + NumTranslucentTriangles) == 0)
445   Объявляет — static const FText NoShapesPrompt = LOCTEXT("NoRenderDataWarning", "Warning: No rendering triangles (create a new shape using the toolbar)");
446   Записывает в TextItem.Text значение NoShapesPrompt
447   Вызывает TextItem.SetColor(FLinearColor::Yellow)
448   Вызывает TextItem.Draw(&Canvas)
449   Обновляет TextItem.Position.Y операцией += с 18.0f
452 Записывает в YPos значение (int32)TextItem.Position.Y
```

<a id="sym-26388"></a>

## FSpriteEditorViewportClient::DrawBoundsAsText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 455 · function

```
void FSpriteEditorViewportClient::DrawBoundsAsText(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,int32 & YPos)
```

AST · строки 455–475

```
457 Объявляет — FNumberFormattingOptions NoDigitGroupingFormat;
458 Записывает в NoDigitGroupingFormat.UseGrouping значение false
460 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
461 Объявляет — FBoxSphereBounds Bounds = Sprite->GetRenderBounds();
463 Объявляет — const FText DisplaySizeText = FText::Format(LOCTEXT("BoundsSize", "Approx. Size: {0}x{1}x{2}"), FText::AsNumber((int32)(Bounds.BoxExtent.X * 2.0f), &NoDigitGroupingFormat), FText::AsNumber((int32)(Bounds.BoxExtent.Y * 2.0f), &NoDigitGroupingFormat), FText::AsNumber((int32)(Bounds.BoxExtent.Z * 2.0f), &NoDigitGroupingFormat));
468 Вызывает Canvas.DrawShadowedString( 6, YPos, *DisplaySizeText.ToString(), GEngine->GetSmallFont(), FLinearColor::White)
474 Обновляет YPos операцией += с 18
```

<a id="sym-26389"></a>

## FSpriteEditorViewportClient::DrawCanvas

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 477 · function

```
void FSpriteEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 477–580

```
479 Объявляет — const bool bIsHitTesting = Canvas.IsHitTesting();
480 Если (!bIsHitTesting)
482   Вызывает Canvas.SetHitProxy(nullptr)
485 Если (!SpriteEditorPtr.IsValid())
487   Завершает вызов без значения
490 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
492 Объявляет — int32 YPos = 42;
494 Объявляет — static const FText SourceRegionHelpStr = LOCTEXT("SourceRegionHelp", "Drag handles to adjust source region\nDouble-click on an image region to select all connected pixels (Ctrl creates a new sprite)\nHold down Ctrl and drag a rectangle to create a new sprite at that position\nClick on other sprite rectangles to change the active sprite");
496 Выбор ветви — switch (CurrentMode)
498   Ветка ESpriteEditorMode::ViewMode
499   Ветка default
503     Объявляет — FNumberFormattingOptions NoDigitGroupingFormat;
504     Записывает в NoDigitGroupingFormat.UseGrouping значение false
505     Объявляет — const FText PivotStr = FText::Format(LOCTEXT("PivotPosition", "Pivot: ({0}, {1})"), FText::AsNumber(Sprite->CustomPivotPoint.X, &NoDigitGroupingFormat), FText::AsNumber(Sprite->CustomPivotPoint.Y, &NoDigitGroupingFormat));
506     Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), PivotStr, GEngine->GetSmallFont(), FLinearColor::White);
507     Вызывает TextItem.EnableShadow(FLinearColor::Black)
508     Вызывает TextItem.Draw(&Canvas)
509     Обновляет YPos операцией += с 18
513     Если (Sprite->BodySetup != nullptr)
515       Вызывает FSpriteGeometryEditMode::DrawCollisionStats(InViewport, View, Canvas, Sprite->BodySetup, /*inout*/ YPos)
519     Вызывает DrawRenderStats(InViewport, View, Canvas, Sprite, /*inout*/ YPos)
522     Вызывает DrawBoundsAsText(InViewport, View, Canvas, /*inout*/ YPos)
524     Выходит из ближайшего цикла или switch — break;
525   Ветка ESpriteEditorMode::EditCollisionMode
528     Обновляет YPos операцией += с 60
529     Если (Sprite->BodySetup != nullptr)
531       Вызывает FSpriteGeometryEditMode::DrawGeometryStats(InViewport, View, Canvas, Sprite->CollisionGeometry, false, /*inout*/ YPos)
532       Вызывает FSpriteGeometryEditMode::DrawCollisionStats(InViewport, View, Canvas, Sprite->BodySetup, /*inout*/ YPos)
534     Иначе
536       Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), LOCTEXT("NoCollisionDataMainScreen", "No collision data"), GEngine->GetSmallFont(), FLinearColor::White);
537       Вызывает TextItem.EnableShadow(FLinearColor::Black)
538       Вызывает TextItem.Draw(&Canvas)
541     Выходит из ближайшего цикла или switch — break;
542   Ветка ESpriteEditorMode::EditRenderingGeomMode
545     Обновляет YPos операцией += с 60
546     Вызывает FSpriteGeometryEditMode::DrawGeometryStats(InViewport, View, Canvas, Sprite->RenderGeometry, true, /*inout*/ YPos)
547     Вызывает DrawRenderStats(InViewport, View, Canvas, Sprite, /*inout*/ YPos)
550     Вызывает DrawBoundsAsText(InViewport, View, Canvas, /*inout*/ YPos)
552     Выходит из ближайшего цикла или switch — break;
553   Ветка ESpriteEditorMode::EditSourceRegionMode
557     Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), SourceRegionHelpStr, GEngine->GetSmallFont(), FLinearColor::White);
558     Вызывает TextItem.EnableShadow(FLinearColor::Black)
559     Вызывает TextItem.Draw(&Canvas)
560     Обновляет YPos операцией += с 18
563     Если (bShowRelatedSprites)
565       Вызывает DrawRelatedSprites(InViewport, View, Canvas, SpriteEditingConstants::SourceRegionRelatedBoundsColor, SpriteEditingConstants::SourceRegionRelatedSpriteNameColor)
568     Вызывает DrawSourceRegion(InViewport, View, Canvas, SpriteEditingConstants::SourceRegionBoundsColor)
570     Выходит из ближайшего цикла или switch — break;
573 Если (bShowSockets && !IsInSourceRegionEditMode())
575   Объявляет — FSpriteGeometryEditMode* GeometryEditMode = ModeTools->GetActiveModeTyped<FSpriteGeometryEditMode>(FSpriteGeometryEditMode::EM_SpriteGeometry);
576   Вызывает FSocketEditingHelper::DrawSocketNames(GeometryEditMode, RenderSpriteComponent, InViewport, View, Canvas)
579 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
```

<a id="sym-26390"></a>

## FSpriteEditorViewportClient::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 582 · function

```
void FSpriteEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 582–600

```
584 Вызывает FEditorViewportClient::Draw(View, PDI)
588 Если (bShowPivot && !bShowSourceTexture && !IsInSourceRegionEditMode())
590   Объявляет — const bool bCanSelectPivot = false;
591   Объявляет — const bool bHitTestingForPivot = PDI->IsHitTesting() && bCanSelectPivot;
592   Вызывает FUnrealEdUtils::DrawWidget(View, PDI, RenderSpriteComponent->GetComponentTransform().ToMatrixWithScale(), 0, 0, EAxisList::XZ, EWidgetMovementMode::WMM_Translate, bHitTestingForPivot)
595 Если (bShowSockets && !IsInSourceRegionEditMode())
597   Объявляет — FSpriteGeometryEditMode* GeometryEditMode = ModeTools->GetActiveModeTyped<FSpriteGeometryEditMode>(FSpriteGeometryEditMode::EM_SpriteGeometry);
598   Вызывает FSocketEditingHelper::DrawSockets(GeometryEditMode, RenderSpriteComponent, View, PDI)
```

<a id="sym-26391"></a>

## FSpriteEditorViewportClient::GetDesiredFocusBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 602 · function

```
FBox FSpriteEditorViewportClient::GetDesiredFocusBounds() const
```

AST · строки 602–606

```
604 Объявляет — UPaperSpriteComponent* ComponentToFocusOn = SourceTextureViewComponent->IsVisible() ? SourceTextureViewComponent : RenderSpriteComponent;
605 Возвращает ComponentToFocusOn->Bounds.GetBox()
```

<a id="sym-26392"></a>

## FSpriteEditorViewportClient::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 608 · function

```
void FSpriteEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 608–651

```
610 Если (UPaperSprite* Sprite = GetSpriteBeingEdited())
615   Вызывает UpdateSourceTextureSpriteFromSprite(Sprite)
618   Объявляет — const FVector2D PivotInTextureSpace = Sprite->ConvertPivotSpaceToTextureSpace(FVector2D::ZeroVector);
619   Объявляет — const FVector PivotInWorldSpace = TextureSpaceToWorldSpace(PivotInTextureSpace);
620   Вызывает RenderSpriteComponent->SetRelativeLocation(PivotInWorldSpace)
622   Объявляет — bool bSourceTextureViewComponentVisibility = bShowSourceTexture || IsInSourceRegionEditMode();
623   Если (bSourceTextureViewComponentVisibility != SourceTextureViewComponent->IsVisible())
625     Вызывает RequestFocusOnSelection(/*bInstant=*/ true)
626     Вызывает SourceTextureViewComponent->SetVisibility(bSourceTextureViewComponentVisibility)
629   Объявляет — bool bRenderTextureViewComponentVisibility = !IsInSourceRegionEditMode();
630   Если (bRenderTextureViewComponentVisibility != RenderSpriteComponent->IsVisible())
632     Вызывает RequestFocusOnSelection(/*bInstant=*/ true)
633     Вызывает RenderSpriteComponent->SetVisibility(bRenderTextureViewComponentVisibility)
636   Объявляет — const FVector2D BoxSize(Sprite->GetSourceSize());
637   Объявляет — const FVector2D BoxLocation(Sprite->GetSourceUV());
638   Объявляет — FBox2D SpriteBounds(ForceInitToZero);
639   Записывает в SpriteBounds.Min значение BoxLocation
640   Записывает в SpriteBounds.Max значение BoxLocation + BoxSize
642   Если (FSpriteGeometryEditMode* GeometryEditMode = ModeTools->GetActiveModeTyped<FSpriteGeometryEditMode>(FSpriteGeometryEditMode::EM_SpriteGeometry))
644     Вызывает GeometryEditMode->SetNewGeometryPreferredBounds(SpriteBounds)
648 Вызывает FPaperEditorViewportClient::Tick(DeltaSeconds)
650 Вызывает OwnedPreviewScene.GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-26393"></a>

## FSpriteEditorViewportClient::ToggleShowSourceTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 653 · function

```
void FSpriteEditorViewportClient::ToggleShowSourceTexture()
```

AST · строки 653–659

```
655 Записывает в bShowSourceTexture значение !bShowSourceTexture
656 Вызывает SourceTextureViewComponent->SetVisibility(bShowSourceTexture)
658 Вызывает Invalidate()
```

<a id="sym-26394"></a>

## FSpriteEditorViewportClient::ToggleShowRelatedSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 661 · function

```
void FSpriteEditorViewportClient::ToggleShowRelatedSprites()
```

AST · строки 661–665

```
663 Записывает в bShowRelatedSprites значение !bShowRelatedSprites
664 Вызывает Invalidate()
```

<a id="sym-26395"></a>

## FSpriteEditorViewportClient::ToggleShowSpriteNames

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 667 · function

```
void FSpriteEditorViewportClient::ToggleShowSpriteNames()
```

AST · строки 667–671

```
669 Записывает в bShowNamesForSprites значение !bShowNamesForSprites
670 Вызывает Invalidate()
```

<a id="sym-26396"></a>

## FSpriteEditorViewportClient::ToggleShowMeshEdges

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 673 · function

```
void FSpriteEditorViewportClient::ToggleShowMeshEdges()
```

AST · строки 673–677

```
675 Вызывает EngineShowFlags.SetMeshEdges(!EngineShowFlags.MeshEdges)
676 Вызывает Invalidate()
```

<a id="sym-26397"></a>

## FSpriteEditorViewportClient::IsShowMeshEdgesChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 679 · function

```
bool FSpriteEditorViewportClient::IsShowMeshEdgesChecked() const
```

AST · строки 679–682

```
681 Возвращает EngineShowFlags.MeshEdges
```

<a id="sym-26398"></a>

## FSpriteEditorViewportClient::UpdateRelatedSpritesList

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 685 · function

```
void FSpriteEditorViewportClient::UpdateRelatedSpritesList()
```

AST · строки 685–731

```
687 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
688 Объявляет — UTexture2D* Texture = Sprite->GetSourceTexture();
689 Если (Texture != nullptr)
691   Объявляет — FARFilter Filter;
692   Вызывает Filter.ClassPaths.Add(UPaperSprite::StaticClass()->GetClassPathName())
693   Объявляет — const FName SourceTexturePropName(TEXT("SourceTexture"));
694   Вызывает Filter.TagsAndValues.Add(SourceTexturePropName, TSoftObjectPtr<UTexture2D>(Texture).ToString())
696   Вызывает Filter.TagsAndValues.Add(SourceTexturePropName, FAssetData(Texture).GetExportTextName())
698   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
699   Объявляет — TArray<FAssetData> SpriteAssetData;
700   Вызывает AssetRegistryModule.Get().GetAssets(Filter, SpriteAssetData)
702   Объявляет — FAssetData CurrentAssetData(Sprite);
704   Вызывает RelatedSprites.Empty()
705   Цикл — for (int32 i = 0; i < SpriteAssetData.Num(); ++i)
707     Объявляет — FAssetData& SpriteAsset = SpriteAssetData[i];
708     Если (SpriteAsset == Sprite)
710       Переходит к следующей итерации — continue;
713     Объявляет — const FString SourceUVString = SpriteAsset.GetTagValueRef<FString>("SourceUV");
714     Объявляет — const FString SourceDimensionString = SpriteAsset.GetTagValueRef<FString>("SourceDimension");
715     Если (!SourceUVString.IsEmpty() && !SourceDimensionString.IsEmpty())
717       Объявляет — FVector2D SourceUV = FVector2D::ZeroVector;
718       Объявляет — FVector2D SourceDimension = FVector2D::ZeroVector;
719       Если (SourceUV.InitFromString(*SourceUVString) && SourceDimension.InitFromString(*SourceDimensionString))
721         Объявляет — FRelatedSprite RelatedSprite;
722         Записывает в RelatedSprite.AssetData значение SpriteAsset
723         Записывает в RelatedSprite.SourceUV значение SourceUV
724         Записывает в RelatedSprite.SourceDimension значение SourceDimension
726         Вызывает RelatedSprites.Add(RelatedSprite)
```

<a id="sym-26399"></a>

## FSpriteEditorViewportClient::ProcessClick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 733 · function

```
void FSpriteEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 733–798

```
735 Объявляет — const FViewportClick Click(&View, this, Key, Event, HitX, HitY);
736 Объявляет — const bool bIsCtrlKeyDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
737 Объявляет — const bool bIsShiftKeyDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
738 Объявляет — const bool bIsAltKeyDown = Viewport->KeyState(EKeys::LeftAlt) || Viewport->KeyState(EKeys::RightAlt);
739 Объявляет — bool bHandled = false;
741 Объявляет — HSpriteSelectableObjectHitProxy* SelectedItemProxy = HitProxyCast<HSpriteSelectableObjectHitProxy>(HitProxy);
743 Если (IsInSourceRegionEditMode())
745   Если ((Event == EInputEvent::IE_DoubleClick) && (Key == EKeys::LeftMouseButton))
747     Объявляет — FVector4 WorldPoint = View.PixelToWorld(HitX, HitY, 0);
748     Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
749     Объявляет — FVector2D TexturePoint = SourceTextureViewComponent->GetSprite()->ConvertWorldSpaceToTextureSpace(WorldPoint);
750     Если (bIsCtrlKeyDown)
752       Объявляет — const FVector2D StartingUV = Sprite->GetSourceUV();
753       Объявляет — const FVector2D StartingSize = Sprite->GetSourceSize();
755       Если (UPaperSprite* NewSprite = CreateNewSprite(FIntPoint((int32)StartingUV.X, (int32)StartingUV.Y), FIntPoint((int32)StartingSize.X, (int32)StartingSize.Y)))
757         Вызывает NewSprite->ExtractSourceRegionFromTexturePoint(TexturePoint)
758         Записывает в bHandled значение true
761     Иначе
763       Вызывает Sprite->ExtractSourceRegionFromTexturePoint(TexturePoint)
764       Записывает в bHandled значение true
767   Иначе
767     Если ((Event == EInputEvent::IE_Released) && (Key == EKeys::LeftMouseButton))
769       Объявляет — FVector4 WorldPoint = View.PixelToWorld(HitX, HitY, 0);
770       Объявляет — FVector2D TexturePoint = SourceTextureViewComponent->GetSprite()->ConvertWorldSpaceToTextureSpace(WorldPoint);
771       Цикл — for (int32 RelatedSpriteIndex = 0; RelatedSpriteIndex < RelatedSprites.Num(); ++RelatedSpriteIndex)
773         Объявляет — FRelatedSprite& RelatedSprite = RelatedSprites[RelatedSpriteIndex];
774         Если ((TexturePoint.X >= RelatedSprite.SourceUV.X) && (TexturePoint.Y >= RelatedSprite.SourceUV.Y) && (TexturePoint.X < (RelatedSprite.SourceUV.X + RelatedSprite.SourceDimension.X)) && (TexturePoint.Y < (RelatedSprite.SourceUV.Y + RelatedSprite.SourceDimension.Y)))
778           Записывает в bHandled значение true
781           Если (UPaperSprite* LoadedSprite = Cast<UPaperSprite>(RelatedSprite.AssetData.GetAsset()))
783             Если (SpriteEditorPtr.IsValid())
785               Вызывает SpriteEditorPtr.Pin()->SetSpriteBeingEdited(LoadedSprite)
786               Выходит из ближайшего цикла или switch — break;
794 Если (!bHandled)
796   Вызывает FPaperEditorViewportClient::ProcessClick(View, HitProxy, Key, Event, HitX, HitY)
```

<a id="sym-26400"></a>

## FSpriteEditorViewportClient::CreateNewSprite

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 802 · function

```
UPaperSprite * FSpriteEditorViewportClient::CreateNewSprite(const FIntPoint & TopLeft,const FIntPoint & Dimensions)
```

AST · строки 802–838

```
804 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
805 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
807 Объявляет — UPaperSprite* CurrentSprite = GetSpriteBeingEdited();
808 Объявляет — UPaperSprite* CreatedSprite = nullptr;
811 Объявляет — UPaperSpriteFactory* SpriteFactory = NewObject<UPaperSpriteFactory>();
812 Записывает в SpriteFactory->InitialTexture значение CurrentSprite->GetSourceTexture()
813 Записывает в SpriteFactory->bUseSourceRegion значение true
814 Записывает в SpriteFactory->InitialSourceUV значение TopLeft
815 Записывает в SpriteFactory->InitialSourceDimension значение Dimensions
819 Объявляет — FString Name, PackageName;
820 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(CurrentSprite->GetOutermost()->GetName(), TEXT(""), /*out*/ PackageName, /*out*/ Name)
821 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
822 Если (UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, PackagePath, UPaperSprite::StaticClass(), SpriteFactory))
824   Объявляет — TArray<UObject*> Objects;
825   Вызывает Objects.Add(NewAsset)
826   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Objects)
828   Объявляет — UPaperSprite* NewSprite = Cast<UPaperSprite>(NewAsset);
829   Если (SpriteEditorPtr.IsValid() && (NewSprite != nullptr))
831     Вызывает SpriteEditorPtr.Pin()->SetSpriteBeingEdited(NewSprite)
834   Записывает в CreatedSprite значение NewSprite
837 Возвращает CreatedSprite
```

<a id="sym-26401"></a>

## FSpriteEditorViewportClient::InputKey

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 840 · function

```
bool FSpriteEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 840–866

```
842 Объявляет — bool bHandled = false;
843 Объявляет — FInputEventState InputState(EventArgs.Viewport, EventArgs.Key, EventArgs.Event);
846 Если (IsInSourceRegionEditMode())
848   Объявляет — FSpriteGeometryEditMode* GeometryEditMode = ModeTools->GetActiveModeTyped<FSpriteGeometryEditMode>(FSpriteGeometryEditMode::EM_SpriteGeometry);
849   Вызывает check(GeometryEditMode)
851   Объявляет — const bool bMarqueeStartModifier = InputState.IsCtrlButtonPressed();
852   Если (GeometryEditMode->ProcessMarquee(EventArgs.Viewport, EventArgs.Key, EventArgs.Event, bMarqueeStartModifier))
854     Объявляет — FIntPoint TextureSpaceStartPos;
855     Объявляет — FIntPoint TextureSpaceDimensions;
856     Если (ConvertMarqueeToSourceTextureSpace(/*out*/TextureSpaceStartPos, /*out*/TextureSpaceDimensions))
859       Вызывает CreateNewSprite(TextureSpaceStartPos, TextureSpaceDimensions)
865 Возвращает (bHandled) ? true : FEditorViewportClient::InputKey(EventArgs)
```

<a id="sym-26402"></a>

## FSpriteEditorViewportClient::TrackingStarted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 868 · function

```
void FSpriteEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

AST · строки 868–880

```
872 Объявляет — const bool bTrackingHandledExternally = ModeTools->StartTracking(this, Viewport);
874 Если (!bManipulating && bIsDragging && !bTrackingHandledExternally)
876   Вызывает BeginTransaction(LOCTEXT("ModificationInViewportTransaction", "Modification in Viewport"))
877   Записывает в bManipulating значение true
878   Записывает в bManipulationDirtiedSomething значение false
```

<a id="sym-26403"></a>

## FSpriteEditorViewportClient::TrackingStopped

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 882 · function

```
void FSpriteEditorViewportClient::TrackingStopped()
```

AST · строки 882–892

```
885 Объявляет — const bool bTransactingHandledByEditorMode = ModeTools->EndTracking(this, Viewport);
887 Если (bManipulating && !bTransactingHandledByEditorMode)
889   Вызывает EndTransaction()
890   Записывает в bManipulating значение false
```

<a id="sym-26404"></a>

## FSpriteEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 894 · function

```
FLinearColor FSpriteEditorViewportClient::GetBackgroundColor() const
```

AST · строки 894–897

```
896 Возвращает GetDefault<USpriteEditorSettings>()->BackgroundColor
```

<a id="sym-26405"></a>

## FSpriteEditorViewportClient::SelectedItemConvertWorldSpaceDeltaToLocalSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 899 · function

```
FVector2D FSpriteEditorViewportClient::SelectedItemConvertWorldSpaceDeltaToLocalSpace(const FVector & WorldSpaceDelta) const
```

AST · строки 899–903

```
901 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
902 Возвращает Sprite->ConvertWorldSpaceDeltaToTextureSpace(WorldSpaceDelta)
```

<a id="sym-26406"></a>

## FSpriteEditorViewportClient::WorldSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 905 · function

```
FVector2D FSpriteEditorViewportClient::WorldSpaceToTextureSpace(const FVector & SourcePoint) const
```

AST · строки 905–909

```
907 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
908 Возвращает Sprite->ConvertWorldSpaceToTextureSpace(SourcePoint)
```

<a id="sym-26407"></a>

## FSpriteEditorViewportClient::TextureSpaceToWorldSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 911 · function

```
FVector FSpriteEditorViewportClient::TextureSpaceToWorldSpace(const FVector2D & SourcePoint) const
```

AST · строки 911–915

```
913 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
914 Возвращает Sprite->ConvertTextureSpaceToWorldSpace(SourcePoint)
```

<a id="sym-26408"></a>

## FSpriteEditorViewportClient::SelectedItemGetUnitsPerPixel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 917 · function

```
float FSpriteEditorViewportClient::SelectedItemGetUnitsPerPixel() const
```

AST · строки 917–921

```
919 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
920 Возвращает Sprite->GetUnrealUnitsPerPixel()
```

<a id="sym-26409"></a>

## FSpriteEditorViewportClient::BeginTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 923 · function

```
void FSpriteEditorViewportClient::BeginTransaction(const FText & SessionName)
```

AST · строки 923–932

```
925 Если (ScopedTransaction == nullptr)
927   Записывает в ScopedTransaction значение new FScopedTransaction(SessionName)
929   Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
930   Вызывает Sprite->Modify()
```

<a id="sym-26410"></a>

## FSpriteEditorViewportClient::MarkTransactionAsDirty

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 934 · function

```
void FSpriteEditorViewportClient::MarkTransactionAsDirty()
```

AST · строки 934–940

```
936 Записывает в bManipulationDirtiedSomething значение true
937 Вызывает Invalidate()
```

<a id="sym-26411"></a>

## FSpriteEditorViewportClient::EndTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 942 · function

```
void FSpriteEditorViewportClient::EndTransaction()
```

AST · строки 942–967

```
944 Если (bManipulationDirtiedSomething)
946   Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
948   Если (IsInSourceRegionEditMode())
951     Записывает в Sprite->SourceUV.X значение FMath::Max(FMath::RoundToFloat(Sprite->SourceUV.X), 0.0f)
952     Записывает в Sprite->SourceUV.Y значение FMath::Max(FMath::RoundToFloat(Sprite->SourceUV.Y), 0.0f)
953     Записывает в Sprite->SourceDimension.X значение FMath::Max(FMath::RoundToFloat(Sprite->SourceDimension.X), 0.0f)
954     Записывает в Sprite->SourceDimension.Y значение FMath::Max(FMath::RoundToFloat(Sprite->SourceDimension.Y), 0.0f)
957   Вызывает Sprite->PostEditChange()
960 Записывает в bManipulationDirtiedSomething значение false
962 Если (ScopedTransaction != nullptr)
964   Операция — delete ScopedTransaction
965   Записывает в ScopedTransaction значение nullptr
```

<a id="sym-26412"></a>

## FSpriteEditorViewportClient::InvalidateViewportAndHitProxies

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 969 · function

```
void FSpriteEditorViewportClient::InvalidateViewportAndHitProxies()
```

Передаёт управление Viewport->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 969–972

```
971 Вызывает Viewport->Invalidate()
```

<a id="sym-26413"></a>

## FSpriteEditorViewportClient::NotifySpriteBeingEditedHasChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 974 · function

```
void FSpriteEditorViewportClient::NotifySpriteBeingEditedHasChanged()
```

AST · строки 974–1001

```
977 Вызывает EndTransaction()
980 Вызывает Invalidate()
983 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
985 Вызывает RenderSpriteComponent->SetSprite(Sprite)
986 Вызывает UpdateSourceTextureSpriteFromSprite(Sprite)
988 Вызывает InternalActivateNewMode(CurrentMode)
991 Вызывает RequestFocusOnSelection(/*bInstant=*/ true)
993 Если (Sprite != nullptr)
996   Объявляет — const FText NotificationErrorText = FText::Format(LOCTEXT("SwitchingToSprite", "Editing {0}"), FText::AsCultureInvariant(Sprite->GetName()));
997   Объявляет — FNotificationInfo Info(NotificationErrorText);
998   Записывает в Info.ExpireDuration значение 2.0f
999   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-26414"></a>

## FSpriteEditorViewportClient::InternalActivateNewMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 1003 · function

```
void FSpriteEditorViewportClient::InternalActivateNewMode(ESpriteEditorMode::Type NewMode)
```

AST · строки 1003–1039

```
1005 Записывает в CurrentMode значение NewMode
1006 Вызывает Viewport->InvalidateHitProxy()
1008 Объявляет — UPaperSprite* Sprite = GetSpriteBeingEdited();
1010 Объявляет — FSpriteGeometryEditMode* GeometryEditMode = ModeTools->GetActiveModeTyped<FSpriteGeometryEditMode>(FSpriteGeometryEditMode::EM_SpriteGeometry);
1011 Вызывает check(GeometryEditMode)
1015 Вызывает GeometryEditMode->SetGeometryBeingEdited(nullptr, /*bAllowCircles=*/ false, /*bAllowSubtractivePolygons=*/ false)
1017 Выбор ветви — switch (CurrentMode)
1019   Ветка ESpriteEditorMode::ViewMode
1020     Выходит из ближайшего цикла или switch — break;
1021   Ветка ESpriteEditorMode::EditSourceRegionMode
1022     Вызывает UpdateRelatedSpritesList()
1023     Выходит из ближайшего цикла или switch — break;
1024   Ветка ESpriteEditorMode::EditCollisionMode
1025     Вызывает GeometryEditMode->SetGeometryColors(SpriteEditingConstants::CollisionShapeColor, FLinearColor::White)
1026     Если (Sprite != nullptr)
1028       Вызывает GeometryEditMode->SetGeometryBeingEdited(&(Sprite->CollisionGeometry), /*bAllowCircles=*/ true, /*bAllowSubtractivePolygons=*/ false)
1030     Выходит из ближайшего цикла или switch — break;
1031   Ветка ESpriteEditorMode::EditRenderingGeomMode
1032     Вызывает GeometryEditMode->SetGeometryColors(SpriteEditingConstants::RenderShapeColor, SpriteEditingConstants::SubtractiveRenderShapeColor)
1033     Если (Sprite != nullptr)
1035       Вызывает GeometryEditMode->SetGeometryBeingEdited(&(Sprite->RenderGeometry), /*bAllowCircles=*/ false, /*bAllowSubtractivePolygons=*/ true)
1037     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-26415"></a>

## FSpriteEditorViewportClient::ConvertMarqueeToSourceTextureSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.cpp, строка 1041 · function

```
bool FSpriteEditorViewportClient::ConvertMarqueeToSourceTextureSpace(FIntPoint & OutStartPos,FIntPoint & OutDimension)
```

AST · строки 1041–1094

```
1043 Объявляет — FSpriteGeometryEditMode* GeometryEditMode = ModeTools->GetActiveModeTyped<FSpriteGeometryEditMode>(FSpriteGeometryEditMode::EM_SpriteGeometry);
1044 Вызывает check(GeometryEditMode)
1045 Объявляет — const FVector2D MarqueeStartPos = GeometryEditMode->GetMarqueeStartPos();
1046 Объявляет — const FVector2D MarqueeEndPos = GeometryEditMode->GetMarqueeEndPos();
1048 Объявляет — bool bSuccessful = false;
1049 Объявляет — UPaperSprite* Sprite = SourceTextureViewComponent->GetSprite();
1050 Объявляет — UTexture2D* SpriteSourceTexture = Sprite->GetSourceTexture();
1051 Если (SpriteSourceTexture != nullptr)
1054   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(Viewport, GetScene(), EngineShowFlags));
1055   Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
1056   Объявляет — const FVector StartPos = View->PixelToWorld(MarqueeStartPos.X, MarqueeStartPos.Y, 0);
1057   Объявляет — const FVector EndPos = View->PixelToWorld(MarqueeEndPos.X, MarqueeEndPos.Y, 0);
1060   Объявляет — FVector2D TextureSpaceStartPos = Sprite->ConvertWorldSpaceToTextureSpace(StartPos);
1061   Объявляет — FVector2D TextureSpaceEndPos = Sprite->ConvertWorldSpaceToTextureSpace(EndPos);
1063   Если (TextureSpaceStartPos.X > TextureSpaceEndPos.X)
1065     Вызывает Swap(TextureSpaceStartPos.X, TextureSpaceEndPos.X)
1067   Если (TextureSpaceStartPos.Y > TextureSpaceEndPos.Y)
1069     Вызывает Swap(TextureSpaceStartPos.Y, TextureSpaceEndPos.Y)
1072   Объявляет — const FIntPoint SourceTextureSize(SpriteSourceTexture->GetImportedSize());
1073   Объявляет — const int32 SourceTextureWidth = SourceTextureSize.X;
1074   Объявляет — const int32 SourceTextureHeight = SourceTextureSize.Y;
1076   Объявляет — FIntPoint TSStartPos;
1077   Записывает в TSStartPos.X значение FMath::Clamp<int32>((int32)TextureSpaceStartPos.X, 0, SourceTextureWidth - 1)
1078   Записывает в TSStartPos.Y значение FMath::Clamp<int32>((int32)TextureSpaceStartPos.Y, 0, SourceTextureHeight - 1)
1080   Объявляет — FIntPoint TSEndPos;
1081   Записывает в TSEndPos.X значение FMath::Clamp<int32>((int32)TextureSpaceEndPos.X, 0, SourceTextureWidth - 1)
1082   Записывает в TSEndPos.Y значение FMath::Clamp<int32>((int32)TextureSpaceEndPos.Y, 0, SourceTextureHeight - 1)
1084   Объявляет — const FIntPoint TextureSpaceDimensions = TSEndPos - TSStartPos;
1085   Если ((TextureSpaceDimensions.X > 0) || (TextureSpaceDimensions.Y > 0))
1087     Записывает в OutStartPos значение TSStartPos
1088     Записывает в OutDimension значение TextureSpaceDimensions
1089     Записывает в bSuccessful значение true
1093 Возвращает bSuccessful
```

<a id="sym-26416"></a>

## FSpriteEditorViewportClient::FSpriteEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 30 · prototype

```
FSpriteEditorViewportClient::FSpriteEditorViewportClient(TWeakPtr<FSpriteEditor> InSpriteEditor,TWeakPtr<class SEditorViewport> InSpriteEditorViewportPtr)
```

[Разбор связанной реализации](symbols-0027.md#sym-26378)

Комментарий исходника

```
Constructor
```

<a id="sym-26417"></a>

## FSpriteEditorViewportClient::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 33 · prototype

```
void FSpriteEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0027.md#sym-26390)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-26418"></a>

## FSpriteEditorViewportClient::DrawCanvas

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 34 · prototype

```
void FSpriteEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0027.md#sym-26389)

<a id="sym-26419"></a>

## FSpriteEditorViewportClient::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 35 · prototype

```
void FSpriteEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0027.md#sym-26392)

<a id="sym-26420"></a>

## FSpriteEditorViewportClient::ProcessClick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 39 · prototype

```
void FSpriteEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-0027.md#sym-26399)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-26421"></a>

## FSpriteEditorViewportClient::InputKey

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 40 · prototype

```
bool FSpriteEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0027.md#sym-26401)

<a id="sym-26422"></a>

## FSpriteEditorViewportClient::TrackingStarted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 41 · prototype

```
void FSpriteEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-0027.md#sym-26402)

<a id="sym-26423"></a>

## FSpriteEditorViewportClient::TrackingStopped

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 42 · prototype

```
void FSpriteEditorViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0027.md#sym-26403)

<a id="sym-26424"></a>

## FSpriteEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 43 · prototype

```
FLinearColor FSpriteEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26404)

<a id="sym-26425"></a>

## FSpriteEditorViewportClient::SelectedItemConvertWorldSpaceDeltaToLocalSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 47 · prototype

```
FVector2D FSpriteEditorViewportClient::SelectedItemConvertWorldSpaceDeltaToLocalSpace(const FVector & WorldSpaceDelta) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26405)

Комментарий исходника

```
ISpriteSelectionContext interface
```

<a id="sym-26426"></a>

## FSpriteEditorViewportClient::WorldSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 48 · prototype

```
FVector2D FSpriteEditorViewportClient::WorldSpaceToTextureSpace(const FVector & SourcePoint) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26406)

<a id="sym-26427"></a>

## FSpriteEditorViewportClient::TextureSpaceToWorldSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 49 · prototype

```
FVector FSpriteEditorViewportClient::TextureSpaceToWorldSpace(const FVector2D & SourcePoint) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26407)

<a id="sym-26428"></a>

## FSpriteEditorViewportClient::SelectedItemGetUnitsPerPixel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 50 · prototype

```
float FSpriteEditorViewportClient::SelectedItemGetUnitsPerPixel() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26408)

<a id="sym-26429"></a>

## FSpriteEditorViewportClient::BeginTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 51 · prototype

```
void FSpriteEditorViewportClient::BeginTransaction(const FText & SessionName)
```

[Разбор связанной реализации](symbols-0027.md#sym-26409)

<a id="sym-26430"></a>

## FSpriteEditorViewportClient::MarkTransactionAsDirty

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 52 · prototype

```
void FSpriteEditorViewportClient::MarkTransactionAsDirty()
```

[Разбор связанной реализации](symbols-0027.md#sym-26410)

<a id="sym-26431"></a>

## FSpriteEditorViewportClient::EndTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 53 · prototype

```
void FSpriteEditorViewportClient::EndTransaction()
```

[Разбор связанной реализации](symbols-0027.md#sym-26411)

<a id="sym-26432"></a>

## FSpriteEditorViewportClient::InvalidateViewportAndHitProxies

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 54 · prototype

```
void FSpriteEditorViewportClient::InvalidateViewportAndHitProxies()
```

[Разбор связанной реализации](symbols-0027.md#sym-26412)

<a id="sym-26433"></a>

## FSpriteEditorViewportClient::ActivateEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 57 · prototype

```
void FSpriteEditorViewportClient::ActivateEditMode()
```

[Разбор связанной реализации](symbols-0027.md#sym-26379)

<a id="sym-26434"></a>

## FSpriteEditorViewportClient::ToggleShowSockets

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 59 · function

```
void FSpriteEditorViewportClient::ToggleShowSockets()
```

AST · строки 59–59

```
59 Записывает в bShowSockets значение !bShowSockets
59 Вызывает Invalidate()
```

<a id="sym-26435"></a>

## FSpriteEditorViewportClient::IsShowSocketsChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 60 · function

```
bool FSpriteEditorViewportClient::IsShowSocketsChecked() const
```

AST · строки 60–60

```
60 Возвращает bShowSockets
```

<a id="sym-26436"></a>

## FSpriteEditorViewportClient::ToggleShowPivot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 62 · function

```
void FSpriteEditorViewportClient::ToggleShowPivot()
```

AST · строки 62–62

```
62 Записывает в bShowPivot значение !bShowPivot
62 Вызывает Invalidate()
```

<a id="sym-26437"></a>

## FSpriteEditorViewportClient::IsShowPivotChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 63 · function

```
bool FSpriteEditorViewportClient::IsShowPivotChecked() const
```

AST · строки 63–63

```
63 Возвращает bShowPivot
```

<a id="sym-26438"></a>

## FSpriteEditorViewportClient::ToggleShowMeshEdges

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 65 · prototype

```
void FSpriteEditorViewportClient::ToggleShowMeshEdges()
```

[Разбор связанной реализации](symbols-0027.md#sym-26396)

<a id="sym-26439"></a>

## FSpriteEditorViewportClient::IsShowMeshEdgesChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 66 · prototype

```
bool FSpriteEditorViewportClient::IsShowMeshEdgesChecked() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26397)

<a id="sym-26440"></a>

## FSpriteEditorViewportClient::EnterViewMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 68 · function

```
void FSpriteEditorViewportClient::EnterViewMode()
```

Передаёт управление InternalActivateNewMode с аргументами ESpriteEditorMode::ViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает InternalActivateNewMode(ESpriteEditorMode::ViewMode)
```

<a id="sym-26441"></a>

## FSpriteEditorViewportClient::EnterSourceRegionEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 69 · function

```
void FSpriteEditorViewportClient::EnterSourceRegionEditMode()
```

Передаёт управление InternalActivateNewMode с аргументами ESpriteEditorMode::EditSourceRegionMode. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает InternalActivateNewMode(ESpriteEditorMode::EditSourceRegionMode)
```

<a id="sym-26442"></a>

## FSpriteEditorViewportClient::EnterCollisionEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 70 · function

```
void FSpriteEditorViewportClient::EnterCollisionEditMode()
```

Передаёт управление InternalActivateNewMode с аргументами ESpriteEditorMode::EditCollisionMode. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает InternalActivateNewMode(ESpriteEditorMode::EditCollisionMode)
```

<a id="sym-26443"></a>

## FSpriteEditorViewportClient::EnterRenderingEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 71 · function

```
void FSpriteEditorViewportClient::EnterRenderingEditMode()
```

Передаёт управление InternalActivateNewMode с аргументами ESpriteEditorMode::EditRenderingGeomMode. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает InternalActivateNewMode(ESpriteEditorMode::EditRenderingGeomMode)
```

<a id="sym-26444"></a>

## FSpriteEditorViewportClient::IsInViewMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 73 · function

```
bool FSpriteEditorViewportClient::IsInViewMode() const
```

Результат определяет оператор == для левого операнда CurrentMode и правого операнда ESpriteEditorMode::ViewMode.

AST · строки 73–73

```
73 Возвращает CurrentMode == ESpriteEditorMode::ViewMode
```

<a id="sym-26445"></a>

## FSpriteEditorViewportClient::IsInSourceRegionEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 74 · function

```
bool FSpriteEditorViewportClient::IsInSourceRegionEditMode() const
```

Результат определяет оператор == для левого операнда CurrentMode и правого операнда ESpriteEditorMode::EditSourceRegionMode.

AST · строки 74–74

```
74 Возвращает CurrentMode == ESpriteEditorMode::EditSourceRegionMode
```

<a id="sym-26446"></a>

## FSpriteEditorViewportClient::IsInCollisionEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 75 · function

```
bool FSpriteEditorViewportClient::IsInCollisionEditMode() const
```

Результат определяет оператор == для левого операнда CurrentMode и правого операнда ESpriteEditorMode::EditCollisionMode.

AST · строки 75–75

```
75 Возвращает CurrentMode == ESpriteEditorMode::EditCollisionMode
```

<a id="sym-26447"></a>

## FSpriteEditorViewportClient::IsInRenderingEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 76 · function

```
bool FSpriteEditorViewportClient::IsInRenderingEditMode() const
```

Результат определяет оператор == для левого операнда CurrentMode и правого операнда ESpriteEditorMode::EditRenderingGeomMode.

AST · строки 76–76

```
76 Возвращает CurrentMode == ESpriteEditorMode::EditRenderingGeomMode
```

<a id="sym-26448"></a>

## FSpriteEditorViewportClient::IsEditingGeometry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 79 · function

```
bool FSpriteEditorViewportClient::IsEditingGeometry() const
```

AST · строки 79–79

```
79 Возвращает IsInCollisionEditMode() || IsInRenderingEditMode()
```

<a id="sym-26449"></a>

## FSpriteEditorViewportClient::ToggleShowSourceTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 81 · prototype

```
void FSpriteEditorViewportClient::ToggleShowSourceTexture()
```

[Разбор связанной реализации](symbols-0027.md#sym-26393)

<a id="sym-26450"></a>

## FSpriteEditorViewportClient::IsShowSourceTextureChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 82 · function

```
bool FSpriteEditorViewportClient::IsShowSourceTextureChecked() const
```

AST · строки 82–82

```
82 Возвращает bShowSourceTexture
```

<a id="sym-26451"></a>

## FSpriteEditorViewportClient::CanShowSourceTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 83 · function

```
bool FSpriteEditorViewportClient::CanShowSourceTexture() const
```

AST · строки 83–83

```
83 Возвращает !IsInSourceRegionEditMode()
```

<a id="sym-26452"></a>

## FSpriteEditorViewportClient::ToggleShowRelatedSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 85 · prototype

```
void FSpriteEditorViewportClient::ToggleShowRelatedSprites()
```

[Разбор связанной реализации](symbols-0027.md#sym-26394)

<a id="sym-26453"></a>

## FSpriteEditorViewportClient::IsShowRelatedSpritesChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 86 · function

```
bool FSpriteEditorViewportClient::IsShowRelatedSpritesChecked() const
```

AST · строки 86–86

```
86 Возвращает bShowRelatedSprites
```

<a id="sym-26454"></a>

## FSpriteEditorViewportClient::ToggleShowSpriteNames

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 88 · prototype

```
void FSpriteEditorViewportClient::ToggleShowSpriteNames()
```

[Разбор связанной реализации](symbols-0027.md#sym-26395)

<a id="sym-26455"></a>

## FSpriteEditorViewportClient::IsShowSpriteNamesChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 89 · function

```
bool FSpriteEditorViewportClient::IsShowSpriteNamesChecked() const
```

AST · строки 89–89

```
89 Возвращает bShowNamesForSprites
```

<a id="sym-26456"></a>

## FSpriteEditorViewportClient::NotifySpriteBeingEditedHasChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 92 · prototype

```
void FSpriteEditorViewportClient::NotifySpriteBeingEditedHasChanged()
```

[Разбор связанной реализации](symbols-0027.md#sym-26413)

Комментарий исходника

```
Invalidate any references to the sprite being edited; it has changed
```

<a id="sym-26457"></a>

## FSpriteEditorViewportClient::UpdateRelatedSpritesList

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 94 · prototype

```
void FSpriteEditorViewportClient::UpdateRelatedSpritesList()
```

[Разбор связанной реализации](symbols-0027.md#sym-26398)

<a id="sym-26458"></a>

## FSpriteEditorViewportClient::CreateNewSprite

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 96 · prototype

```
UPaperSprite * FSpriteEditorViewportClient::CreateNewSprite(const FIntPoint & TopLeft,const FIntPoint & Dimensions)
```

[Разбор связанной реализации](symbols-0027.md#sym-26400)

<a id="sym-26459"></a>

## FSpriteEditorViewportClient::GetCurrentMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 98 · function

```
ESpriteEditorMode::Type FSpriteEditorViewportClient::GetCurrentMode() const
```

AST · строки 98–101

```
100 Возвращает CurrentMode
```

<a id="sym-26460"></a>

## FSpriteEditorViewportClient::AnalyzeSpriteMaterialType

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 103 · prototype

```
void FSpriteEditorViewportClient::AnalyzeSpriteMaterialType(UPaperSprite * Sprite,int32 & OutNumOpaque,int32 & OutNumMasked,int32 & OutNumTranslucent)
```

[Разбор связанной реализации](symbols-0027.md#sym-26385)

<a id="sym-26461"></a>

## FSpriteEditorViewportClient::GetDesiredFocusBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 107 · prototype

```
FBox FSpriteEditorViewportClient::GetDesiredFocusBounds() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26391)

Комментарий исходника

```
FPaperEditorViewportClient interface
```

<a id="sym-26462"></a>

## FSpriteEditorViewportClient::GetSpriteBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 160 · function

```
UPaperSprite * FSpriteEditorViewportClient::GetSpriteBeingEdited() const
```

AST · строки 160–163

```
162 Возвращает SpriteEditorPtr.Pin()->GetSpriteBeingEdited()
```

<a id="sym-26463"></a>

## FSpriteEditorViewportClient::SourceTextureSpaceToScreenSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 166 · prototype

```
FVector2D FSpriteEditorViewportClient::SourceTextureSpaceToScreenSpace(const FSceneView & View,const FVector2D & SourcePoint) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26381)

Комментарий исходника

```
Position relative to source texture (ignoring rotation and other transformations applied to extract the sprite)
```

<a id="sym-26464"></a>

## FSpriteEditorViewportClient::SourceTextureSpaceToWorldSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 167 · prototype

```
FVector FSpriteEditorViewportClient::SourceTextureSpaceToWorldSpace(const FVector2D & SourcePoint) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26382)

<a id="sym-26465"></a>

## FSpriteEditorViewportClient::DrawBoundsAsText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 169 · prototype

```
void FSpriteEditorViewportClient::DrawBoundsAsText(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,int32 & YPos)
```

[Разбор связанной реализации](symbols-0027.md#sym-26388)

<a id="sym-26466"></a>

## FSpriteEditorViewportClient::DrawRenderStats

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 171 · prototype

```
void FSpriteEditorViewportClient::DrawRenderStats(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,class UPaperSprite * Sprite,int32 & YPos)
```

[Разбор связанной реализации](symbols-0027.md#sym-26387)

<a id="sym-26467"></a>

## FSpriteEditorViewportClient::DrawSourceRegion

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 172 · prototype

```
void FSpriteEditorViewportClient::DrawSourceRegion(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,const FLinearColor & GeometryVertexColor)
```

[Разбор связанной реализации](symbols-0027.md#sym-26384)

<a id="sym-26468"></a>

## FSpriteEditorViewportClient::DrawRelatedSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 173 · prototype

```
void FSpriteEditorViewportClient::DrawRelatedSprites(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,const FLinearColor & BoundsColor,const FLinearColor & NameColor)
```

[Разбор связанной реализации](symbols-0027.md#sym-26383)

<a id="sym-26469"></a>

## FSpriteEditorViewportClient::UpdateSourceTextureSpriteFromSprite

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 175 · prototype

```
void FSpriteEditorViewportClient::UpdateSourceTextureSpriteFromSprite(UPaperSprite * SourceSprite)
```

[Разбор связанной реализации](symbols-0027.md#sym-26380)

<a id="sym-26470"></a>

## FSpriteEditorViewportClient::ConvertMarqueeToSourceTextureSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 177 · prototype

```
bool FSpriteEditorViewportClient::ConvertMarqueeToSourceTextureSpace(FIntPoint & OutStartPos,FIntPoint & OutDimension)
```

[Разбор связанной реализации](symbols-0027.md#sym-26415)

<a id="sym-26471"></a>

## FSpriteEditorViewportClient::InternalActivateNewMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpriteEditorViewportClient.h, строка 180 · prototype

```
void FSpriteEditorViewportClient::InternalActivateNewMode(ESpriteEditorMode::Type NewMode)
```

[Разбор связанной реализации](symbols-0027.md#sym-26414)

Комментарий исходника

```
Activates a new mode, clearing selection set, etc...
```

<a id="sym-26472"></a>

## FSpritePolygonCollectionCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpritePolygonCollectionCustomization.cpp, строка 9 · function

```
TSharedRef<IPropertyTypeCustomization> FSpritePolygonCollectionCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSpritePolygonCollectionCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает MakeShareable(new FSpritePolygonCollectionCustomization)
```

<a id="sym-26473"></a>

## FSpritePolygonCollectionCustomization::CustomizeHeader

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpritePolygonCollectionCustomization.cpp, строка 14 · function

```
void FSpritePolygonCollectionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-26474"></a>

## FSpritePolygonCollectionCustomization::CustomizeChildren

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpritePolygonCollectionCustomization.cpp, строка 18 · function

```
void FSpritePolygonCollectionCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-26475"></a>

## FSpritePolygonCollectionCustomization::PolygonModeMatches

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpritePolygonCollectionCustomization.cpp, строка 47 · function

```
EVisibility FSpritePolygonCollectionCustomization::PolygonModeMatches(TSharedPtr<IPropertyHandle> Property,ESpritePolygonMode::Type DesiredMode) const
```

AST · строки 47–62

```
49 Если (Property.IsValid())
51   Объявляет — uint8 ValueAsByte;
52   Объявляет — FPropertyAccess::Result Result = Property->GetValue(/*out*/ ValueAsByte);
54   Если (Result == FPropertyAccess::Success)
56     Возвращает (((ESpritePolygonMode::Type)ValueAsByte) == DesiredMode) ? EVisibility::Visible : EVisibility::Collapsed
61 Возвращает EVisibility::Visible
```

<a id="sym-26476"></a>

## FSpritePolygonCollectionCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpritePolygonCollectionCustomization.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSpritePolygonCollectionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0027.md#sym-26472)

Комментарий исходника

```
Makes a new instance of this customization
```

<a id="sym-26477"></a>

## FSpritePolygonCollectionCustomization::CustomizeHeader

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpritePolygonCollectionCustomization.h, строка 20 · prototype

```
void FSpritePolygonCollectionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0027.md#sym-26473)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-26478"></a>

## FSpritePolygonCollectionCustomization::CustomizeChildren

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpritePolygonCollectionCustomization.h, строка 21 · prototype

```
void FSpritePolygonCollectionCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0027.md#sym-26474)

<a id="sym-26479"></a>

## FSpritePolygonCollectionCustomization::PolygonModeMatches

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/SpriteEditor/SpritePolygonCollectionCustomization.h, строка 25 · prototype

```
EVisibility FSpritePolygonCollectionCustomization::PolygonModeMatches(TSharedPtr<IPropertyHandle> Property,ESpritePolygonMode::Type DesiredMode) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26475)

<a id="sym-26480"></a>

## UTerrainSplineActorFactory::UTerrainSplineActorFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TerrainSplineEditing/TerrainSplineActorFactory.cpp, строка 15 · function

```
UTerrainSplineActorFactory::UTerrainSplineActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–20

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в DisplayName значение NSLOCTEXT("Paper2D", "TerrainSplineFactoryDisplayName", "Paper2D Terrain Spline")
19 Записывает в NewActorClass значение APaperTerrainActor::StaticClass()
```

<a id="sym-26481"></a>

## UTerrainSplineActorFactory::PostSpawnActor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TerrainSplineEditing/TerrainSplineActorFactory.cpp, строка 22 · function

```
void UTerrainSplineActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 22–36

```
24 Вызывает Super::PostSpawnActor(Asset, NewActor)
26 Если (UPaperTerrainMaterial* TerrainMaterial = Cast<UPaperTerrainMaterial>(Asset))
28   Объявляет — APaperTerrainActor* TypedActor = CastChecked<APaperTerrainActor>(NewActor);
29   Объявляет — UPaperTerrainComponent* RenderComponent = TypedActor->GetRenderComponent();
30   Вызывает check(RenderComponent)
32   Вызывает RenderComponent->UnregisterComponent()
33   Записывает в RenderComponent->TerrainMaterial значение TerrainMaterial
34   Вызывает RenderComponent->RegisterComponent()
```

<a id="sym-26482"></a>

## UTerrainSplineActorFactory::CanCreateActorFrom

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TerrainSplineEditing/TerrainSplineActorFactory.cpp, строка 38 · function

```
bool UTerrainSplineActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 38–55

```
40 Если (GetDefault<UPaperRuntimeSettings>()->bEnableTerrainSplineEditing)
42   Если (AssetData.IsValid() && AssetData.IsInstanceOf(UPaperTerrainMaterial::StaticClass()))
44     Возвращает true
46   Иначе
48     Возвращает Super::CanCreateActorFrom(AssetData, OutErrorMsg)
51 Иначе
53   Возвращает false
```

<a id="sym-26483"></a>

## FTileMapDirtyRegion::FTileMapDirtyRegion

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 34 · function

```
FTileMapDirtyRegion::FTileMapDirtyRegion(UPaperTileMapComponent * InComponent,const FBox & DirtyRegionInTileSpace)
```

AST · строки 34–52

```
35 Инициализирует — : ComponentPtr(InComponent) , DirtyRegionInWorldSpace(ForceInitToZero)
38 Если (DirtyRegionInTileSpace.IsValid)
40   Если (UPaperTileMap* TileMap = InComponent->TileMap)
42     Объявляет — const FTransform ComponentToWorld = InComponent->GetComponentTransform();
43     Объявляет — const FVector MinCoordLS = TileMap->GetTilePositionInLocalSpace(DirtyRegionInTileSpace.Min.X, DirtyRegionInTileSpace.Min.Y, (int32)DirtyRegionInTileSpace.Min.Z);
44     Объявляет — const FVector MaxCoordLS = TileMap->GetTilePositionInLocalSpace(DirtyRegionInTileSpace.Max.X + 1.0f, DirtyRegionInTileSpace.Max.Y + 1.0f, (int32)DirtyRegionInTileSpace.Max.Z);
46     Обновляет DirtyRegionInWorldSpace операцией += с ComponentToWorld.TransformPosition(MinCoordLS - TileMap->GetCollisionThickness() * PaperAxisZ)
47     Обновляет DirtyRegionInWorldSpace операцией += с ComponentToWorld.TransformPosition(MaxCoordLS + TileMap->GetCollisionThickness() * PaperAxisZ)
```

<a id="sym-26484"></a>

## FTileMapDirtyRegion::PushToNavSystem

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 54 · function

```
void FTileMapDirtyRegion::PushToNavSystem() const
```

AST · строки 54–66

```
56 Если (UPaperTileMapComponent* Component = ComponentPtr.Get())
58   Если (Component->IsNavigationRelevant())
60     Если (UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Component))
62       Вызывает NavSys->AddDirtyArea(DirtyRegionInWorldSpace, ENavigationDirtyFlag::All)
```

<a id="sym-26485"></a>

## FHorizontalSpan::FHorizontalSpan

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 77 · function

```
FHorizontalSpan::FHorizontalSpan(int32 InX,int32 InY)
```

AST · строки 77–82

```
78 Инициализирует — : X0(InX) , X1(InX) , Y(InY)
81 Пустое тело функции.
```

<a id="sym-26486"></a>

## FHorizontalSpan::Reach

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 85 · function

```
FBitReference FHorizontalSpan::Reach(UPaperTileLayer * Layer,TBitArray<> & Reachability,int32 X,int32 Y)
```

AST · строки 85–89

```
87 Объявляет — const int32 Index = (Layer->GetLayerWidth() * Y) + X;
88 Возвращает Reachability[Index]
```

<a id="sym-26487"></a>

## FHorizontalSpan::GrowSpan

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 92 · function

```
void FHorizontalSpan::GrowSpan(const FPaperTileInfo & RequiredInk,UPaperTileLayer * Layer,TBitArray<> & Reachability)
```

AST · строки 92–129

```
95 Цикл — for (int32 TestX = X0 - 1; TestX >= 0; --TestX)
97   Объявляет — const FPaperTileInfo ExistingCell = Layer->GetCell(TestX, Y);
98   Объявляет — const bool bCellMatches = (ExistingCell == RequiredInk) || (!ExistingCell.IsValid() && !RequiredInk.IsValid());
99   Если (bCellMatches && !Reach(Layer, Reachability, TestX, Y))
101     Записывает в X0 значение TestX
103   Иначе
105     Выходит из ближайшего цикла или switch — break;
110 Цикл — for (int32 TestX = X1 + 1; TestX < Layer->GetLayerWidth(); ++TestX)
112   Объявляет — const FPaperTileInfo ExistingCell = Layer->GetCell(TestX, Y);
113   Объявляет — const bool bCellMatches = (ExistingCell == RequiredInk) || (!ExistingCell.IsValid() && !RequiredInk.IsValid());
114   Если (bCellMatches && !Reach(Layer, Reachability, TestX, Y))
116     Записывает в X1 значение TestX
118   Иначе
120     Выходит из ближайшего цикла или switch — break;
125 Цикл — for (int32 X = X0; X <= X1; ++X)
127   Записывает в Reach(Layer, Reachability, X, Y) значение true
```

<a id="sym-26488"></a>

## FEdModeTileMap::FEdModeTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 137 · function

```
FEdModeTileMap::FEdModeTileMap()
```

AST · строки 137–150

```
138 Инициализирует — : bWasPainting(false) , bIsPainting(false) , bHasValidInkSource(false) , bWasHoldingSelectWhenPaintingStarted(false) , bIsLastCursorValid(false) , DrawPreviewDimensionsLS(0.0f, 0.0f, 0.0f) , EraseBrushSize(1) , TimeUntilNavMeshRebuild(TileMapEditorConstants::IntervalBetweenNavMeshRebuilds) , ActiveTool(ETileMapEditorTool::Paintbrush)
148 Записывает в bDrawPivot значение false
149 Записывает в bDrawGrid значение false
```

<a id="sym-26489"></a>

## FEdModeTileMap::~FEdModeTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 152 · function

```
FEdModeTileMap::~FEdModeTileMap()
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-26490"></a>

## FEdModeTileMap::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 156 · function

```
void FEdModeTileMap::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление FEdMode::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает FEdMode::AddReferencedObjects(Collector)
```

<a id="sym-26491"></a>

## FEdModeTileMap::UsesToolkits

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 161 · function

```
bool FEdModeTileMap::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–164

```
163 Возвращает true
```

<a id="sym-26492"></a>

## FEdModeTileMap::Enter

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 166 · function

```
void FEdModeTileMap::Enter()
```

AST · строки 166–193

```
168 Вызывает FEdMode::Enter()
170 Объявляет — UWorld* World = GetWorld();
172 Записывает в CursorPreviewComponent значение NewObject<UPaperTileMapComponent>()
173 Вызывает CursorPreviewComponent->TileMap->InitializeNewEmptyTileMap()
174 Записывает в CursorPreviewComponent->TranslucencySortPriority значение 99999
175 Записывает в CursorPreviewComponent->bShowPerTileGridWhenSelected значение false
176 Записывает в CursorPreviewComponent->bShowPerTileGridWhenUnselected значение false
177 Записывает в CursorPreviewComponent->bShowPerLayerGridWhenSelected значение false
178 Записывает в CursorPreviewComponent->bShowPerLayerGridWhenUnselected значение false
179 Записывает в CursorPreviewComponent->bShowOutlineWhenUnselected значение false
180 Вызывает CursorPreviewComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
181 Вызывает CursorPreviewComponent->UpdateBounds()
182 Вызывает CursorPreviewComponent->AddToRoot()
183 Вызывает CursorPreviewComponent->RegisterComponentWithWorld(World)
184 Вызывает CursorPreviewComponent->SetMobility(EComponentMobility::Static)
186 Вызывает SetActiveTool(ETileMapEditorTool::Paintbrush)
188 Если (!Toolkit.IsValid())
190   Записывает в Toolkit значение MakeShareable(new FTileMapEdModeToolkit(this))
191   Вызывает Toolkit->Init(Owner->GetToolkitHost())
```

<a id="sym-26493"></a>

## FEdModeTileMap::Exit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 195 · function

```
void FEdModeTileMap::Exit()
```

AST · строки 195–211

```
197 Вызывает FlushPendingDirtyRegions()
199 Если (Toolkit.IsValid())
201   Вызывает FToolkitManager::Get().CloseToolkit(Toolkit.ToSharedRef())
202   Вызывает Toolkit.Reset()
205 Вызывает CursorPreviewComponent->RemoveFromRoot()
206 Вызывает CursorPreviewComponent->UnregisterComponent()
207 Записывает в CursorPreviewComponent значение nullptr
210 Вызывает FEdMode::Exit()
```

<a id="sym-26494"></a>

## FEdModeTileMap::FlushPendingDirtyRegions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 213 · function

```
void FEdModeTileMap::FlushPendingDirtyRegions()
```

AST · строки 213–244

```
215 Объявляет — TSet<UPaperTileMapComponent*> ComponentsToInvalidate;
217 Перебор — for (const FTileMapDirtyRegion& DirtyRegion : PendingDirtyRegions)
219   Если (UPaperTileMapComponent* Component = DirtyRegion.GetComponent())
221     Если (Component->IsNavigationRelevant())
223       Если (TileMapEditorConstants::bFlushEntireComponentWhenNavMeshIsDirty)
225         Вызывает ComponentsToInvalidate.Add(Component)
227       Иначе
229         Вызывает DirtyRegion.PushToNavSystem()
235 Перебор — for (UPaperTileMapComponent* Component : ComponentsToInvalidate)
237   Если (Component)
239     Вызывает FNavigationSystem::UpdateComponentData(*Component)
243 Вызывает PendingDirtyRegions.Empty()
```

<a id="sym-26495"></a>

## FEdModeTileMap::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 246 · function

```
void FEdModeTileMap::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 246–259

```
248 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
250 Если (PendingDirtyRegions.Num() > 0)
252   Обновляет TimeUntilNavMeshRebuild операцией -= с DeltaTime
253   Если (TimeUntilNavMeshRebuild <= 0.0f)
255     Записывает в TimeUntilNavMeshRebuild значение TileMapEditorConstants::IntervalBetweenNavMeshRebuilds
256     Вызывает FlushPendingDirtyRegions()
```

<a id="sym-26496"></a>

## FEdModeTileMap::ActorSelectionChangeNotify

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 261 · function

```
void FEdModeTileMap::ActorSelectionChangeNotify()
```

AST · строки 261–267

```
263 Если (FindSelectedComponent() == nullptr)
265   Вызывает Owner->DeactivateMode(FEdModeTileMap::EM_TileMap)
```

<a id="sym-26497"></a>

## FEdModeTileMap::MouseEnter

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 269 · function

```
bool FEdModeTileMap::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 269–280

```
271 Если (ViewportClient->EngineShowFlags.ModeWidgets)
273   Объявляет — const FViewportCursorLocation Ray = CalculateViewRay(ViewportClient, Viewport);
274   Вызывает UpdatePreviewCursor(Ray)
277 Вызывает RefreshBrushSize()
279 Возвращает FEdMode::MouseEnter(ViewportClient, Viewport, x, y)
```

<a id="sym-26498"></a>

## FEdModeTileMap::MouseLeave

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 282 · function

```
bool FEdModeTileMap::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 282–290

```
284 Записывает в DrawPreviewDimensionsLS значение FVector::ZeroVector
285 Записывает в bIsLastCursorValid значение false
286 Вызывает LastCursorTileMap.Reset()
288 Вызывает CursorPreviewComponent->SetVisibility(false)
289 Возвращает FEdMode::MouseLeave(ViewportClient, Viewport)
```

<a id="sym-26499"></a>

## FEdModeTileMap::MouseMove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 292 · function

```
bool FEdModeTileMap::MouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 x,int32 y)
```

AST · строки 292–302

```
294 Если (InViewportClient->EngineShowFlags.ModeWidgets)
296   Объявляет — const FViewportCursorLocation Ray = CalculateViewRay(InViewportClient, InViewport);
297   Вызывает UpdatePreviewCursor(Ray)
301 Возвращает false
```

<a id="sym-26500"></a>

## FEdModeTileMap::CapturedMouseMove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 304 · function

```
bool FEdModeTileMap::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

AST · строки 304–324

```
306 Если (InViewportClient->EngineShowFlags.ModeWidgets)
308   Объявляет — const FViewportCursorLocation Ray = CalculateViewRay(InViewportClient, InViewport);
310   Вызывает UpdatePreviewCursor(Ray)
312   Если (bIsPainting)
314     Вызывает UseActiveToolAtLocation(Ray)
315     Возвращает true
317   Иначе
319     Возвращает false
323 Возвращает false
```

<a id="sym-26501"></a>

## FEdModeTileMap::StartTracking

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 326 · function

```
bool FEdModeTileMap::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 326–329

```
328 Возвращает true
```

<a id="sym-26502"></a>

## FEdModeTileMap::EndTracking

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 331 · function

```
bool FEdModeTileMap::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 331–334

```
333 Возвращает true
```

<a id="sym-26503"></a>

## FEdModeTileMap::InputKey

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 336 · function

```
bool FEdModeTileMap::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 336–384

```
338 Объявляет — bool bHandled = false;
340 Объявляет — const bool bIsLeftButtonDown = ( InKey == EKeys::LeftMouseButton && InEvent != IE_Released ) || InViewport->KeyState( EKeys::LeftMouseButton );
341 Объявляет — const bool bIsCtrlDown = ( ( InKey == EKeys::LeftControl || InKey == EKeys::RightControl ) && InEvent != IE_Released ) || InViewport->KeyState( EKeys::LeftControl ) || InViewport->KeyState( EKeys::RightControl );
342 Объявляет — const bool bIsShiftDown = ( ( InKey == EKeys::LeftShift || InKey == EKeys::RightShift ) && InEvent != IE_Released ) || InViewport->KeyState( EKeys::LeftShift ) || InViewport->KeyState( EKeys::RightShift );
345 Вызывает RefreshBrushSize()
347 Если (InViewportClient->EngineShowFlags.ModeWidgets)
350   Записывает в bWasPainting значение bIsPainting
351   Объявляет — const bool bUserWantsPaint = bIsLeftButtonDown;
352   Объявляет — bool bAnyPaintAbleActorsUnderCursor = false;
353   Записывает в bIsPainting значение bUserWantsPaint
355   Если (!bWasPainting && bIsPainting)
358     Записывает в bWasHoldingSelectWhenPaintingStarted значение bIsShiftDown
360   Иначе
360     Если (bWasPainting && !bIsPainting)
363       Вызывает InViewportClient->Viewport->SetPreCaptureMousePosFromSlateCursor()
366   Объявляет — const FViewportCursorLocation Ray = CalculateViewRay(InViewportClient, InViewport);
368   Вызывает UpdatePreviewCursor(Ray)
370   Если (bIsPainting)
372     Записывает в bHandled значение true
373     Записывает в bAnyPaintAbleActorsUnderCursor значение UseActiveToolAtLocation(Ray)
375   Записывает в bWasPainting значение bIsPainting
378 Если (!bHandled)
380   Записывает в bHandled значение FEdMode::InputKey(InViewportClient, InViewport, InKey, InEvent)
383 Возвращает bHandled
```

<a id="sym-26504"></a>

## FEdModeTileMap::InputDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 386 · function

```
bool FEdModeTileMap::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 386–389

```
388 Возвращает false
```

<a id="sym-26505"></a>

## FEdModeTileMap::Render

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 391 · function

```
void FEdModeTileMap::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 391–447

```
393 Вызывает FEdMode::Render(View, Viewport, PDI)
398 Объявляет — FEditorViewportClient* ViewportClient = (FEditorViewportClient*)Viewport->GetClient();
399 Если ((ViewportClient != nullptr) && !ViewportClient->EngineShowFlags.ModeWidgets)
401   Завершает вызов без значения
405 Объявляет — const bool bToolIsReadyToDraw = IsToolReadyToBeUsed();
408 Если (bIsLastCursorValid)
410   Если (UPaperTileMap* TileMap = LastCursorTileMap.Get())
413     Объявляет — const float DepthBias = 0.0001f;
414     Объявляет — const FLinearColor CursorWireColor = bToolIsReadyToDraw ? FLinearColor::White : FLinearColor::Red;
416     Объявляет — const int32 CursorWidth = GetCursorWidth();
417     Объявляет — const int32 CursorHeight = GetCursorHeight();
419     Объявляет — FIntRect CursorRange(LastCursorTileX, LastCursorTileY, LastCursorTileX + CursorWidth, LastCursorTileY + CursorHeight);
421     Если ((GetActiveTool() == ETileMapEditorTool::EyeDropper) && bIsPainting)
423       Записывает в CursorRange значение LastEyeDropperBounds
427     Объявляет — TArray<FVector> TilePolygon;
428     Вызывает TilePolygon.Empty(6)
429     Цикл — for (int32 CY = CursorRange.Min.Y; CY < CursorRange.Max.Y; ++CY)
431       Цикл — for (int32 CX = CursorRange.Min.X; CX < CursorRange.Max.X; ++CX)
433         Вызывает TilePolygon.Reset()
434         Вызывает TileMap->GetTilePolygon(CX, CY, LastCursorTileZ, /*out*/ TilePolygon)
436         Объявляет — FVector LastPositionWS = ComponentToWorld.TransformPosition(TilePolygon[TilePolygon.Num()-1]);
437         Цикл — for (int32 VertexIndex = 0; VertexIndex < TilePolygon.Num(); ++VertexIndex)
439           Объявляет — const FVector ThisPositionWS = ComponentToWorld.TransformPosition(TilePolygon[VertexIndex]);
440           Вызывает PDI->DrawLine(LastPositionWS, ThisPositionWS, CursorWireColor, SDPG_Foreground, 0.0f, DepthBias)
441           Записывает в LastPositionWS значение ThisPositionWS
```

<a id="sym-26506"></a>

## FEdModeTileMap::DrawHUD

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 449 · function

```
void FEdModeTileMap::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 449–569

```
451 Объявляет — const FIntRect CanvasRect = Canvas->GetViewRect();
454 Если (GetModeManager() == &GLevelEditorModeTools())
456   Объявляет — static const FText EdModeHelp = LOCTEXT("TileMapEditorModeHelp", "Editing a tile map, press Escape to exit this mode");
457   Объявляет — static const FString EdModeHelpAsString = EdModeHelp.ToString();
459   Объявляет — int32 XL;
460   Объявляет — int32 YL;
461   Вызывает StringSize(GEngine->GetLargeFont(), XL, YL, *EdModeHelpAsString)
463   Объявляет — const float DrawX = FMath::FloorToFloat(CanvasRect.Min.X + (CanvasRect.Width() - XL) * 0.5f);
464   Объявляет — const float DrawY = 30.0f;
465   Вызывает Canvas->DrawShadowedString(DrawX, DrawY, *EdModeHelpAsString, GEngine->GetLargeFont(), FLinearColor::White)
468 Объявляет — bool bDrawToolDescription = false;
470 Объявляет — static const FText UnknownTool = LOCTEXT("NoTool", "No tool selected");
471 Объявляет — static const FText NoTilesForTool = LOCTEXT("NoInkToolDesc", "No tile selected");
473 Объявляет — FText ToolDescription = UnknownTool;
474 Выбор ветви — switch (GetActiveTool())
476   Ветка ETileMapEditorTool::Eraser
477     Записывает в ToolDescription значение LOCTEXT("EraserTool", "Erase")
478     Записывает в bDrawToolDescription значение true
479     Выходит из ближайшего цикла или switch — break;
480   Ветка ETileMapEditorTool::Paintbrush
481     Записывает в ToolDescription значение bHasValidInkSource ? LOCTEXT("BrushTool", "Paint") : NoTilesForTool
482     Записывает в bDrawToolDescription значение true
483     Выходит из ближайшего цикла или switch — break;
484   Ветка ETileMapEditorTool::PaintBucket
485     Записывает в ToolDescription значение bHasValidInkSource ? LOCTEXT("PaintBucketTool", "Fill") : NoTilesForTool
486     Записывает в bDrawToolDescription значение true
487     Выходит из ближайшего цикла или switch — break;
488   Ветка ETileMapEditorTool::EyeDropper
489     Записывает в ToolDescription значение LOCTEXT("EyeDropperTool", "Select")
490     Записывает в bDrawToolDescription значение true
491     Выходит из ближайшего цикла или switch — break;
492   Ветка ETileMapEditorTool::TerrainBrush
493     Записывает в ToolDescription значение LOCTEXT("TerrainTool", "Terrain")
494     Записывает в bDrawToolDescription значение true
495     Выходит из ближайшего цикла или switch — break;
498 Если (bDrawToolDescription && !DrawPreviewDimensionsLS.IsNearlyZero())
500   Объявляет — const FString ToolDescriptionString = FString::Printf(TEXT("(%d, %d) %s"), LastCursorTileX, LastCursorTileY, *ToolDescription.ToString());
502   Объявляет — FVector2D ScreenSpacePreviewLocation;
503   Если (View->WorldToPixel(DrawPreviewTopLeft, /*out*/ ScreenSpacePreviewLocation))
505     Объявляет — const bool bToolIsReadyToDraw = IsToolReadyToBeUsed();
506     Объявляет — const FLinearColor ToolPromptColor = bToolIsReadyToDraw ? FLinearColor::White : FLinearColor::Red;
508     Объявляет — int32 XL;
509     Объявляет — int32 YL;
510     Вызывает StringSize(GEngine->GetLargeFont(), XL, YL, *ToolDescriptionString)
511     Объявляет — const float DrawX = FMath::FloorToFloat(ScreenSpacePreviewLocation.X);
512     Объявляет — const float DrawY = FMath::FloorToFloat(ScreenSpacePreviewLocation.Y - YL);
513     Вызывает Canvas->DrawShadowedString(DrawX, DrawY, *ToolDescriptionString, GEngine->GetLargeFont(), ToolPromptColor)
519 Если (UPaperTileMap* LastMap = LastCursorTileMap.Get())
521   Если (bIsLastCursorValid && LastMap->TileLayers.IsValidIndex(LastCursorTileZ))
523     Объявляет — UPaperTileLayer* LastLayer = LastMap->TileLayers[LastCursorTileZ];
525     Объявляет — FNumberFormattingOptions NoCommas;
526     Записывает в NoCommas.UseGrouping значение false
528     Объявляет — const FPaperTileInfo Cell = LastLayer->GetCell(LastCursorTileX, LastCursorTileY);
529     Объявляет — const bool bInBounds = LastLayer->InBounds(LastCursorTileX, LastCursorTileY);
531     Объявляет — FText TileIndexDescription;
532     Если (!bInBounds)
534       Записывает в TileIndexDescription значение LOCTEXT("OutOfBoundsCell", "(outside map)")
536     Иначе
536       Если (Cell.IsValid())
538         Записывает в TileIndexDescription значение FText::AsCultureInvariant(FString::Printf(TEXT("%s #%d %c%c%c"), *Cell.TileSet->GetName(), Cell.GetTileIndex(), Cell.HasFlag(EPaperTileFlags::FlipHorizontal) ? TEXT('H') : TEXT('_'), Cell.HasFlag(EPaperTileFlags::FlipVertical) ? TEXT('V') : TEXT('_'), Cell.HasFlag(EPaperTileFlags::FlipDiagonal) ? TEXT('D') : TEXT('_')))
545       Иначе
547         Записывает в TileIndexDescription значение LOCTEXT("EmptyCell", "(empty)")
550     Объявляет — FFormatNamedArguments Args;
551     Вызывает Args.Add(TEXT("X"), FText::AsNumber(LastCursorTileX, &NoCommas))
552     Вызывает Args.Add(TEXT("Y"), FText::AsNumber(LastCursorTileY, &NoCommas))
553     Вызывает Args.Add(TEXT("TileIndex"), TileIndexDescription)
554     Вызывает Args.Add(TEXT("LayerName"), LastLayer->LayerName)
556     Объявляет — const static FText FormatString = LOCTEXT("TileCursorStatusMessage", "({X}, {Y}) [{TileIndex}]   Current Layer: {LayerName}");
557     Объявляет — const FText CursorDescriptionText = FText::Format(FormatString, Args);
558     Объявляет — const FString CursorDescriptionString = CursorDescriptionText.ToString();
560     Объявляет — int32 XL;
561     Объявляет — int32 YL;
562     Вызывает StringSize(GEngine->GetLargeFont(), XL, YL, *CursorDescriptionString)
564     Объявляет — const float DrawX = FMath::FloorToFloat(CanvasRect.Min.X + (CanvasRect.Width() - XL) * 0.5f);
565     Объявляет — const float DrawY = FMath::FloorToFloat(CanvasRect.Max.Y - 10.0f - YL);
566     Вызывает Canvas->DrawShadowedString(DrawX, DrawY, *CursorDescriptionString, GEngine->GetLargeFont(), FLinearColor::White)
```

<a id="sym-26507"></a>

## FEdModeTileMap::AllowWidgetMove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 571 · function

```
bool FEdModeTileMap::AllowWidgetMove()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 571–574

```
573 Возвращает false
```

<a id="sym-26508"></a>

## FEdModeTileMap::ShouldDrawWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 576 · function

```
bool FEdModeTileMap::ShouldDrawWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 576–579

```
578 Возвращает false
```

<a id="sym-26509"></a>

## FEdModeTileMap::UsesTransformWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 581 · function

```
bool FEdModeTileMap::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 581–584

```
583 Возвращает false
```

<a id="sym-26510"></a>

## FEdModeTileMap::FindSelectedComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 586 · function

```
UPaperTileMapComponent * FEdModeTileMap::FindSelectedComponent() const
```

AST · строки 586–618

```
588 Объявляет — UPaperTileMapComponent* TileMapComponent = nullptr;
590 Объявляет — USelection* SelectedActors = Owner->GetSelectedActors();
591 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
593   Объявляет — AActor* Actor = CastChecked<AActor>(*Iter);
595   Записывает в TileMapComponent значение Actor->FindComponentByClass<UPaperTileMapComponent>()
596   Если (TileMapComponent != nullptr)
598     Выходит из ближайшего цикла или switch — break;
602 Если (TileMapComponent == nullptr)
604   Объявляет — USelection* SelectedObjects = Owner->GetSelectedObjects();
605   Цикл — for (FSelectionIterator Iter(*SelectedObjects); Iter; ++Iter)
607     Объявляет — UObject* Foo = *Iter;
608     Записывает в TileMapComponent значение Cast<UPaperTileMapComponent>(Foo)
610     Если (TileMapComponent != nullptr)
612       Выходит из ближайшего цикла или switch — break;
617 Возвращает TileMapComponent
```

<a id="sym-26511"></a>

## FEdModeTileMap::GetSourceInkLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 620 · function

```
UPaperTileLayer * FEdModeTileMap::GetSourceInkLayer() const
```

Возвращает результат индексирования CursorPreviewComponent->TileMap->TileLayers значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа CursorPreviewComponent->TileMap->TileLayers.

AST · строки 620–623

```
622 Возвращает CursorPreviewComponent->TileMap->TileLayers[0]
```

<a id="sym-26512"></a>

## FEdModeTileMap::GetSelectedLayerUnderCursor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 625 · function

```
UPaperTileLayer * FEdModeTileMap::GetSelectedLayerUnderCursor(const FViewportCursorLocation & Ray,int32 & OutTileX,int32 & OutTileY,bool bAllowOutOfBounds) const
```

AST · строки 625–673

```
627 Объявляет — const FVector TraceStart = Ray.GetOrigin();
628 Объявляет — const FVector TraceDir = Ray.GetDirection();
629 Объявляет — const int32 BrushWidth = GetBrushWidth();
630 Объявляет — const int32 BrushHeight = GetBrushHeight();
632 Объявляет — UPaperTileMapComponent* TileMapComponent = FindSelectedComponent();
634 Если (TileMapComponent != nullptr)
636   Если (UPaperTileMap* TileMap = TileMapComponent->TileMap)
639     Объявляет — int32 LayerIndex = TileMap->SelectedLayerIndex;
642     Если (TileMap->TileLayers.IsValidIndex(LayerIndex))
644       Объявляет — UPaperTileLayer* Layer = TileMap->TileLayers[LayerIndex];
646       Записывает в ComponentToWorld значение TileMapComponent->GetComponentTransform()
647       Объявляет — const FVector LocalStart = ComponentToWorld.InverseTransformPosition(TraceStart);
648       Объявляет — const FVector LocalDirection = ComponentToWorld.InverseTransformVector(TraceDir);
649       Объявляет — const FVector LocalEnd = LocalStart + (LocalDirection * HALF_WORLD_MAX);
651       Объявляет — const FVector LSPlaneCorner = PaperAxisZ * TileMap->SeparationPerLayer;
653       Объявляет — const FPlane LayerPlane(LSPlaneCorner + PaperAxisX, LSPlaneCorner, LSPlaneCorner + PaperAxisY);
655       Объявляет — FVector Intersection;
656       Если (FMath::SegmentPlaneIntersection(LocalStart, LocalEnd, LayerPlane, /*out*/ Intersection))
658         Вызывает TileMap->GetTileCoordinatesFromLocalSpacePosition(Intersection, /*out*/ OutTileX, /*out*/ OutTileY)
660         Объявляет — const bool bInBounds = (OutTileX > -BrushWidth) && (OutTileX < TileMap->MapWidth) && (OutTileY > -BrushHeight) && (OutTileY < TileMap->MapHeight);
661         Если (bInBounds || bAllowOutOfBounds)
663           Возвращает Layer
670 Записывает в OutTileX значение 0
671 Записывает в OutTileY значение 0
672 Возвращает nullptr
```

<a id="sym-26513"></a>

## FEdModeTileMap::UseActiveToolAtLocation

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 676 · function

```
bool FEdModeTileMap::UseActiveToolAtLocation(const FViewportCursorLocation & Ray)
```

AST · строки 676–694

```
678 Выбор ветви — switch (GetActiveTool())
680   Ветка ETileMapEditorTool::EyeDropper
681     Возвращает SelectTiles(Ray)
682   Ветка ETileMapEditorTool::Paintbrush
683     Возвращает PaintTiles(Ray)
684   Ветка ETileMapEditorTool::Eraser
685     Возвращает EraseTiles(Ray)
686   Ветка ETileMapEditorTool::PaintBucket
687     Возвращает FloodFillTiles(Ray)
688   Ветка ETileMapEditorTool::TerrainBrush
689     Возвращает PaintTilesWithTerrain(Ray)
690   Ветка default
691     Вызывает check(false)
692     Возвращает false
693 Операция — ;
```

<a id="sym-26514"></a>

## FEdModeTileMap::BlitLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 696 · function

```
bool FEdModeTileMap::BlitLayer(UPaperTileLayer * SourceLayer,UPaperTileLayer * TargetLayer,FBox & OutDirtyRect,int32 OffsetX,int32 OffsetY,bool bBlitEmptyTiles)
```

AST · строки 696–753

```
698 Объявляет — FScopedTransaction Transaction(LOCTEXT("TileMapPaintActionTransaction", "Tile Painting"));
700 Объявляет — const int32 LayerCoord = TargetLayer->GetLayerIndex();
702 Объявляет — bool bPaintedOnSomething = false;
703 Объявляет — bool bChangedSomething = false;
705 Цикл — for (int32 SourceY = 0; SourceY < SourceLayer->GetLayerHeight(); ++SourceY)
707   Объявляет — const int32 TargetY = OffsetY + SourceY;
709   Если ((TargetY < 0) || (TargetY >= TargetLayer->GetLayerHeight()))
711     Переходит к следующей итерации — continue;
714   Цикл — for (int32 SourceX = 0; SourceX < SourceLayer->GetLayerWidth(); ++SourceX)
716     Объявляет — const int32 TargetX = OffsetX + SourceX;
718     Если ((TargetX < 0) || (TargetX >= TargetLayer->GetLayerWidth()))
720       Переходит к следующей итерации — continue;
723     Объявляет — const FPaperTileInfo Ink = SourceLayer->GetCell(SourceX, SourceY);
725     Если ((Ink.IsValid() || bBlitEmptyTiles) && (TargetLayer->GetCell(TargetX, TargetY) != Ink))
727       Если (!bChangedSomething)
729         Вызывает TargetLayer->SetFlags(RF_Transactional)
730         Вызывает TargetLayer->Modify()
731         Записывает в bChangedSomething значение true
734       Обновляет OutDirtyRect операцией += с FVector(TargetX, TargetY, LayerCoord)
735       Вызывает TargetLayer->SetCell(TargetX, TargetY, Ink)
738     Записывает в bPaintedOnSomething значение true
742 Если (bChangedSomething)
744   Вызывает TargetLayer->GetTileMap()->PostEditChange()
747 Если (!bChangedSomething)
749   Вызывает Transaction.Cancel()
752 Возвращает bPaintedOnSomething
```

<a id="sym-26515"></a>

## FEdModeTileMap::SelectTiles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 755 · function

```
bool FEdModeTileMap::SelectTiles(const FViewportCursorLocation & Ray)
```

AST · строки 755–785

```
757 Объявляет — bool bPaintedOnSomething = false;
759 Объявляет — int32 DestTileX;
760 Объявляет — int32 DestTileY;
762 Если (UPaperTileLayer* TargetLayer = GetSelectedLayerUnderCursor(Ray, /*out*/ DestTileX, /*out*/ DestTileY))
764   Объявляет — FIntPoint EyeDropperEnd = FIntPoint(DestTileX, DestTileY);
765   Если (!bWasPainting)
767     Записывает в EyeDropperStart значение EyeDropperEnd
770   Объявляет — FIntRect SelectionBounds(EyeDropperStart, EyeDropperStart);
771   Вызывает SelectionBounds.Include(EyeDropperEnd)
772   Обновляет SelectionBounds.Max.X операцией += с 1
773   Обновляет SelectionBounds.Max.Y операцией += с 1
775   Если (!bWasPainting || (SelectionBounds != LastEyeDropperBounds))
777     Вызывает SetActivePaintFromLayer(TargetLayer, SelectionBounds.Min, SelectionBounds.Size())
780   Записывает в LastEyeDropperBounds значение SelectionBounds
781   Записывает в bPaintedOnSomething значение true
784 Возвращает bPaintedOnSomething
```

<a id="sym-26516"></a>

## FEdModeTileMap::PaintTiles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 787 · function

```
bool FEdModeTileMap::PaintTiles(const FViewportCursorLocation & Ray)
```

AST · строки 787–812

```
789 Объявляет — bool bPaintedOnSomething = false;
792 Если (!HasValidSelection())
794   Возвращает false
797 Объявляет — int32 DestTileX;
798 Объявляет — int32 DestTileY;
800 Если (UPaperTileLayer* TargetLayer = GetSelectedLayerUnderCursor(Ray, /*out*/ DestTileX, /*out*/ DestTileY))
802   Объявляет — FBox DirtyRect(ForceInitToZero);
803   Записывает в bPaintedOnSomething значение BlitLayer(GetSourceInkLayer(), TargetLayer, /*out*/ DirtyRect, DestTileX, DestTileY)
805   Если (DirtyRect.IsValid)
807     Операция — new (PendingDirtyRegions) FTileMapDirtyRegion(FindSelectedComponent(), DirtyRect)
811 Возвращает bPaintedOnSomething
```

<a id="sym-26517"></a>

## FEdModeTileMap::EraseTiles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 814 · function

```
bool FEdModeTileMap::EraseTiles(const FViewportCursorLocation & Ray)
```

AST · строки 814–887

```
816 Объявляет — bool bPaintedOnSomething = false;
817 Объявляет — bool bChangedSomething = false;
818 Объявляет — FBox DirtyRect(ForceInitToZero);
820 Объявляет — const int32 BrushWidth = GetBrushWidth();
821 Объявляет — const int32 BrushHeight = GetBrushHeight();
823 Объявляет — const FPaperTileInfo EmptyCellValue;
825 Объявляет — int32 DestTileX;
826 Объявляет — int32 DestTileY;
828 Если (UPaperTileLayer* Layer = GetSelectedLayerUnderCursor(Ray, /*out*/ DestTileX, /*out*/ DestTileY))
830   Объявляет — UPaperTileMap* TileMap = Layer->GetTileMap();
831   Объявляет — const int32 LayerCoord = Layer->GetLayerIndex();
833   Объявляет — FScopedTransaction Transaction( LOCTEXT("TileMapEraseActionTransaction", "Tile Erasing") );
835   Цикл — for (int32 Y = 0; Y < BrushWidth; ++Y)
837     Объявляет — const int DY = DestTileY + Y;
839     Если ((DY < 0) || (DY >= TileMap->MapHeight))
841       Переходит к следующей итерации — continue;
844     Цикл — for (int32 X = 0; X < BrushHeight; ++X)
846       Объявляет — const int DX = DestTileX + X;
848       Если ((DX < 0) || (DX >= TileMap->MapWidth))
850         Переходит к следующей итерации — continue;
853       Если (Layer->GetCell(DX, DY).IsValid())
855         Если (!bChangedSomething)
857           Вызывает Layer->SetFlags(RF_Transactional)
858           Вызывает Layer->Modify()
859           Записывает в bChangedSomething значение true
861         Вызывает Layer->SetCell(DX, DY, EmptyCellValue)
862         Обновляет DirtyRect операцией += с FVector(DX, DY, LayerCoord)
865       Записывает в bPaintedOnSomething значение true
869   Если (bChangedSomething)
871     Если (DirtyRect.IsValid)
873       Объявляет — UPaperTileMapComponent* TileMapComponent = FindSelectedComponent();
874       Операция — new (PendingDirtyRegions) FTileMapDirtyRegion(TileMapComponent, DirtyRect)
877     Вызывает TileMap->PostEditChange()
880   Если (!bChangedSomething)
882     Вызывает Transaction.Cancel()
886 Возвращает bPaintedOnSomething
```

<a id="sym-26518"></a>

## FEdModeTileMap::FloodFillTiles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 889 · function

```
bool FEdModeTileMap::FloodFillTiles(const FViewportCursorLocation & Ray)
```

AST · строки 889–1021

```
891 Объявляет — bool bPaintedOnSomething = false;
892 Объявляет — bool bChangedSomething = false;
895 Если (!HasValidSelection())
897   Возвращает false
900 Объявляет — int DestTileX;
901 Объявляет — int DestTileY;
903 Если (UPaperTileLayer* TargetLayer = GetSelectedLayerUnderCursor(Ray, /*out*/ DestTileX, /*out*/ DestTileY))
906   Если ((DestTileX < 0) || (DestTileY < 0))
908     Возвращает false
911   Объявляет — FBox DirtyRect(ForceInitToZero);
914   Объявляет — const FPaperTileInfo RequiredInk = TargetLayer->GetCell(DestTileX, DestTileY);
915   Объявляет — const int32 LayerIndex = TargetLayer->GetLayerIndex();
917   Объявляет — UPaperTileMap* TileMap = TargetLayer->GetTileMap();
920   Объявляет — const int32 NumTiles = TileMap->MapWidth * TileMap->MapHeight;
923   Объявляет — TBitArray<> TileReachability;
924   Вызывает TileReachability.Init(false, NumTiles)
927   Объявляет — TArray<FHorizontalSpan> OutstandingSpans;
930   Объявляет — FHorizontalSpan& InitialSpan = *(new (OutstandingSpans) FHorizontalSpan(DestTileX, DestTileY));
931   Вызывает InitialSpan.GrowSpan(RequiredInk, TargetLayer, TileReachability)
934   Цикл с условием — while (OutstandingSpans.Num())
936     Объявляет — FHorizontalSpan Span = OutstandingSpans.Pop(EAllowShrinking::No);
939     Цикл — for (int32 DY = -1; DY <= 1; DY += 2)
941       Объявляет — const int32 Y = Span.Y + DY;
942       Если ((Y < 0) || (Y >= TargetLayer->GetLayerHeight()))
944         Переходит к следующей итерации — continue;
947       Цикл — for (int32 X = Span.X0; X <= Span.X1; ++X)
950         Объявляет — FPaperTileInfo ExistingCell = TargetLayer->GetCell(X, Y);
951         Объявляет — const bool bCellMatches = (ExistingCell == RequiredInk) || (!ExistingCell.IsValid() && !RequiredInk.IsValid());
953         Если (bCellMatches && !FHorizontalSpan::Reach(TargetLayer, TileReachability, X, Y))
955           Объявляет — FHorizontalSpan& NewSpan = *(new (OutstandingSpans) FHorizontalSpan(X, Y));
956           Вызывает NewSpan.GrowSpan(RequiredInk, TargetLayer, TileReachability)
963   Объявляет — FScopedTransaction Transaction( LOCTEXT("TileMapFloodFillActionTransaction", "Tile Paint Bucket") );
966   Объявляет — UPaperTileLayer* SourceLayer = GetSourceInkLayer();
967   Объявляет — const int32 BrushWidth = SourceLayer->GetLayerWidth();
968   Объявляет — const int32 BrushHeight = SourceLayer->GetLayerHeight();
970   Объявляет — int32 BrushPatternOffsetX = (BrushWidth - ((DestTileX + BrushWidth) % BrushWidth));
971   Объявляет — int32 BrushPatternOffsetY = (BrushHeight - ((DestTileY + BrushHeight) % BrushHeight));
972   Объявляет — int32 ReachIndex = 0;
973   Цикл — for (int32 DY = 0; DY < TileMap->MapHeight; ++DY)
975     Объявляет — const int32 InsideBrushY = (DY + BrushPatternOffsetY) % BrushHeight;
977     Цикл — for (int32 DX = 0; DX < TileMap->MapWidth; ++DX)
979       Если (TileReachability[ReachIndex++])
981         Объявляет — const int32 InsideBrushX = (DX + BrushPatternOffsetX) % BrushWidth;
983         Объявляет — FPaperTileInfo NewInk = SourceLayer->GetCell(InsideBrushX, InsideBrushY);
985         Если (TargetLayer->GetCell(DX, DY) != NewInk)
987           Если (!bChangedSomething)
989             Вызывает TargetLayer->SetFlags(RF_Transactional)
990             Вызывает TargetLayer->Modify()
991             Записывает в bChangedSomething значение true
994           Обновляет DirtyRect операцией += с FVector(DX, DY, LayerIndex)
996           Вызывает TargetLayer->SetCell(DX, DY, NewInk)
999         Записывает в bPaintedOnSomething значение true
1004   Если (bChangedSomething)
1006     Если (DirtyRect.IsValid)
1008       Операция — new (PendingDirtyRegions) FTileMapDirtyRegion(FindSelectedComponent(), DirtyRect)
1011     Вызывает TileMap->PostEditChange()
1014   Если (!bChangedSomething)
1016     Вызывает Transaction.Cancel()
1020 Возвращает bPaintedOnSomething
```

<a id="sym-26519"></a>

## FEdModeTileMap::PaintTilesWithTerrain

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1023 · function

```
bool FEdModeTileMap::PaintTilesWithTerrain(const FViewportCursorLocation & Ray)
```

AST · строки 1023–1093

```
1025 Объявляет — bool bPaintedOnSomething = false;
1026 Объявляет — bool bChangedSomething = false;
1029 Если (!HasValidSelection())
1031   Возвращает false
1034 Объявляет — int DestTileX;
1035 Объявляет — int DestTileY;
1037 Если (UPaperTileLayer* TargetLayer = GetSelectedLayerUnderCursor(Ray, /*out*/ DestTileX, /*out*/ DestTileY))
1039   Объявляет — UPaperTileMap* TileMap = TargetLayer->GetTileMap();
1040   Объявляет — const int32 LayerIndex = TargetLayer->GetLayerIndex();
1042   Объявляет — FBox DirtyRect(ForceInitToZero);
1044   Если ((DestTileX >= 0) && (DestTileY >= 0) && (DestTileX < TileMap->MapWidth) & (DestTileY < TileMap->MapHeight))
1046     Объявляет — FScopedTransaction Transaction(LOCTEXT("TileMapTerrainBrushActionTransaction", "Terrain Brush"));
1048     Цикл — for (int32 OY = -1; OY <= 1; ++OY)
1050       Цикл — for (int32 OX = -1; OX <= 1; ++OX)
1052         Объявляет — const int32 DX = DestTileX + OX;
1053         Объявляет — const int32 DY = DestTileY + OY;
1054         Объявляет — FPaperTileInfo PreviousTileInfo = TargetLayer->GetCell(DX, DY);
1057         Объявляет — FPaperTileInfo NewInk = PreviousTileInfo;
1059         Если (PreviousTileInfo != NewInk)
1061           Если (!bChangedSomething)
1063             Вызывает TargetLayer->SetFlags(RF_Transactional)
1064             Вызывает TargetLayer->Modify()
1065             Записывает в bChangedSomething значение true
1068           Обновляет DirtyRect операцией += с FVector(DX, DY, LayerIndex)
1070           Вызывает TargetLayer->SetCell(DX, DY, NewInk)
1075     Если (bChangedSomething)
1077       Если (DirtyRect.IsValid)
1079         Операция — new (PendingDirtyRegions) FTileMapDirtyRegion(FindSelectedComponent(), DirtyRect)
1082       Вызывает TileMap->PostEditChange()
1085     Если (!bChangedSomething)
1087       Вызывает Transaction.Cancel()
1092 Возвращает bPaintedOnSomething
```

<a id="sym-26520"></a>

## FEdModeTileMap::DestructiveResizePreviewComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1095 · function

```
void FEdModeTileMap::DestructiveResizePreviewComponent(int32 NewWidth,int32 NewHeight)
```

AST · строки 1095–1104

```
1097 Объявляет — UPaperTileMap* PreviewMap = CursorPreviewComponent->TileMap;
1098 Записывает в PreviewMap->MapWidth значение FMath::Max<int32>(NewWidth, 1)
1099 Записывает в PreviewMap->MapHeight значение FMath::Max<int32>(NewHeight, 1)
1100 Объявляет — FPropertyChangedEvent EditedMapSizeEvent(UPaperTileMap::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPaperTileMap, MapWidth)));
1101 Вызывает PreviewMap->PostEditChangeProperty(EditedMapSizeEvent)
1103 Вызывает CursorPreviewComponent->MarkRenderStateDirty()
```

<a id="sym-26521"></a>

## FEdModeTileMap::SetActivePaint

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1106 · function

```
void FEdModeTileMap::SetActivePaint(UPaperTileSet * TileSet,FIntPoint TopLeft,FIntPoint Dimensions)
```

AST · строки 1106–1162

```
1108 Если ((TileSet == nullptr) || (Dimensions.X == 0) || (Dimensions.Y == 0))
1110   Записывает в bHasValidInkSource значение false
1112 Иначе
1114   Записывает в bHasValidInkSource значение true
1117 Объявляет — FIntPoint Scale(1, 1);
1118 Если (TileSet != nullptr)
1120   Записывает в Scale.X значение FMath::Max(1, TileSet->GetTileSize().X / CursorPreviewComponent->TileMap->TileWidth)
1121   Записывает в Scale.Y значение FMath::Max(1, TileSet->GetTileSize().Y / CursorPreviewComponent->TileMap->TileHeight)
1124 Вызывает DestructiveResizePreviewComponent(Dimensions.X * Scale.X, Dimensions.Y * Scale.Y)
1126 Объявляет — UPaperTileMap* PreviewMap = CursorPreviewComponent->TileMap;
1127 Объявляет — UPaperTileLayer* PreviewLayer = GetSourceInkLayer();
1130 Объявляет — FPaperTileInfo EmptyCell;
1131 Цикл — for (int32 Y = 0; Y < PreviewLayer->GetLayerHeight(); ++Y)
1133   Цикл — for (int32 X = 0; X < PreviewLayer->GetLayerWidth(); ++X)
1135     Вызывает PreviewLayer->SetCell(X, Y, EmptyCell)
1140 Цикл — for (int32 Y = 0; Y < FMath::Max(1, Dimensions.Y); ++Y)
1142   Цикл — for (int32 X = 0; X < FMath::Max(1, Dimensions.X); ++X)
1144     Объявляет — FPaperTileInfo TileInfo;
1146     Объявляет — const int32 SourceX = X + TopLeft.X;
1147     Объявляет — const int32 SourceY = Y + TopLeft.Y;
1149     Если ((TileSet != nullptr) && (SourceX < TileSet->GetTileCountX()) && (SourceY < TileSet->GetTileCountY()))
1151       Записывает в TileInfo.PackedTileIndex значение SourceX + (SourceY * TileSet->GetTileCountX())
1152       Записывает в TileInfo.TileSet значение TileSet
1155     Вызывает PreviewLayer->SetCell(X * Scale.X, Y * Scale.Y + Scale.Y - 1, TileInfo)
1159 Вызывает CursorPreviewComponent->MarkRenderStateDirty()
1161 Вызывает RefreshBrushSize()
```

<a id="sym-26522"></a>

## FEdModeTileMap::SetActivePaintFromLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1164 · function

```
void FEdModeTileMap::SetActivePaintFromLayer(UPaperTileLayer * SourceLayer,FIntPoint TopLeft,FIntPoint Dimensions)
```

AST · строки 1164–1195

```
1166 Если ((Dimensions.X == 0) || (Dimensions.Y == 0))
1168   Записывает в bHasValidInkSource значение false
1170 Иначе
1172   Записывает в bHasValidInkSource значение true
1175 Вызывает DestructiveResizePreviewComponent(Dimensions.X, Dimensions.Y)
1177 Объявляет — UPaperTileMap* PreviewMap = CursorPreviewComponent->TileMap;
1178 Объявляет — UPaperTileLayer* PreviewLayer = GetSourceInkLayer();
1179 Цикл — for (int32 Y = 0; Y < PreviewMap->MapHeight; ++Y)
1181   Цикл — for (int32 X = 0; X < PreviewMap->MapWidth; ++X)
1183     Объявляет — const int32 SourceX = X + TopLeft.X;
1184     Объявляет — const int32 SourceY = Y + TopLeft.Y;
1186     Объявляет — FPaperTileInfo TileInfo = SourceLayer->GetCell(SourceX, SourceY);
1188     Вызывает PreviewLayer->SetCell(X, Y, TileInfo)
1192 Вызывает CursorPreviewComponent->MarkRenderStateDirty()
1194 Вызывает RefreshBrushSize()
```

<a id="sym-26523"></a>

## FEdModeTileMap::FlipSelectionHorizontally

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1197 · function

```
void FEdModeTileMap::FlipSelectionHorizontally()
```

AST · строки 1197–1226

```
1199 Объявляет — UPaperTileMap* PreviewMap = CursorPreviewComponent->TileMap;
1200 Объявляет — UPaperTileLayer* PreviewLayer = GetSourceInkLayer();
1201 Цикл — for (int32 Y = 0; Y < PreviewMap->MapHeight; ++Y)
1204   Цикл — for (int32 X = 0; X < PreviewMap->MapWidth; ++X)
1206     Объявляет — FPaperTileInfo Cell = PreviewLayer->GetCell(X, Y);
1207     Если (Cell.IsValid())
1209       Вызывает Cell.ToggleFlag(EPaperTileFlags::FlipHorizontal)
1211     Вызывает PreviewLayer->SetCell(X, Y, Cell)
1215   Цикл — for (int32 X = 0; X < PreviewMap->MapWidth / 2; ++X)
1217     Объявляет — const int32 MirrorX = PreviewMap->MapWidth - 1 - X;
1218     Объявляет — FPaperTileInfo LeftCell = PreviewLayer->GetCell(X, Y);
1219     Объявляет — FPaperTileInfo RightCell = PreviewLayer->GetCell(MirrorX, Y);
1220     Вызывает PreviewLayer->SetCell(X, Y, RightCell)
1221     Вызывает PreviewLayer->SetCell(MirrorX, Y, LeftCell)
1225 Вызывает CursorPreviewComponent->MarkRenderStateDirty()
```

<a id="sym-26524"></a>

## FEdModeTileMap::FlipSelectionVertically

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1228 · function

```
void FEdModeTileMap::FlipSelectionVertically()
```

AST · строки 1228–1257

```
1230 Объявляет — UPaperTileMap* PreviewMap = CursorPreviewComponent->TileMap;
1231 Объявляет — UPaperTileLayer* PreviewLayer = GetSourceInkLayer();
1232 Цикл — for (int32 X = 0; X < PreviewMap->MapWidth; ++X)
1235   Цикл — for (int32 Y = 0; Y < PreviewMap->MapHeight; ++Y)
1237     Объявляет — FPaperTileInfo Cell = PreviewLayer->GetCell(X, Y);
1238     Если (Cell.IsValid())
1240       Вызывает Cell.ToggleFlag(EPaperTileFlags::FlipVertical)
1242     Вызывает PreviewLayer->SetCell(X, Y, Cell)
1246   Цикл — for (int32 Y = 0; Y < PreviewMap->MapHeight / 2; ++Y)
1248     Объявляет — const int32 MirrorY = PreviewMap->MapHeight - 1 - Y;
1249     Объявляет — FPaperTileInfo TopCell = PreviewLayer->GetCell(X, Y);
1250     Объявляет — FPaperTileInfo BottomCell = PreviewLayer->GetCell(X, MirrorY);
1251     Вызывает PreviewLayer->SetCell(X, Y, BottomCell)
1252     Вызывает PreviewLayer->SetCell(X, MirrorY, TopCell)
1256 Вызывает CursorPreviewComponent->MarkRenderStateDirty()
```

<a id="sym-26525"></a>

## FEdModeTileMap::RotateTilesInSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1259 · function

```
void FEdModeTileMap::RotateTilesInSelection(bool bIsClockwise)
```

AST · строки 1259–1303

```
1261 Объявляет — UPaperTileLayer* PreviewLayer = GetSourceInkLayer();
1263 Объявляет — static const uint8 ClockwiseRotationMap[8] = { 5, 4, 1, 0, 7, 6, 3, 2 };
1264 Объявляет — static const uint8 CounterclockwiseRotationMap[8] = { 3, 2, 7, 6, 1, 0, 5, 4 };
1265 Объявляет — const uint8* RotationTable = bIsClockwise ? ClockwiseRotationMap : CounterclockwiseRotationMap;
1267 Объявляет — const int32 OldWidth = PreviewLayer->GetLayerWidth();
1268 Объявляет — const int32 OldHeight = PreviewLayer->GetLayerHeight();
1271 Объявляет — TArray<FPaperTileInfo> OldTiles;
1272 Вызывает OldTiles.Empty(PreviewLayer->GetLayerWidth() * PreviewLayer->GetLayerHeight())
1273 Цикл — for (int32 Y = 0; Y < PreviewLayer->GetLayerHeight(); ++Y)
1275   Цикл — for (int32 X = 0; X < PreviewLayer->GetLayerWidth(); ++X)
1277     Объявляет — FPaperTileInfo Cell = PreviewLayer->GetCell(X, Y);
1278     Если (Cell.IsValid())
1280       Объявляет — uint8 NewFlags = RotationTable[Cell.GetFlagsAsIndex()];
1281       Вызывает Cell.SetFlagsAsIndex(NewFlags)
1283     Вызывает OldTiles.Add(Cell)
1288 Вызывает DestructiveResizePreviewComponent(PreviewLayer->GetLayerHeight(), PreviewLayer->GetLayerWidth())
1291 Цикл — for (int32 NewY = 0; NewY < PreviewLayer->GetLayerHeight(); ++NewY)
1293   Цикл — for (int32 NewX = 0; NewX < PreviewLayer->GetLayerWidth(); ++NewX)
1295     Объявляет — const int32 OldX = bIsClockwise ? NewY : (OldWidth - 1 - NewY);
1296     Объявляет — const int32 OldY = bIsClockwise ? (OldHeight - 1 - NewX) : NewX;
1298     Объявляет — FPaperTileInfo Cell = OldTiles[OldY*OldWidth + OldX];
1300     Вызывает PreviewLayer->SetCell(NewX, NewY, Cell)
```

<a id="sym-26526"></a>

## FEdModeTileMap::IsToolReadyToBeUsed

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1305 · function

```
bool FEdModeTileMap::IsToolReadyToBeUsed() const
```

AST · строки 1305–1331

```
1307 Объявляет — bool bToolIsReadyToDraw = false;
1308 Выбор ветви — switch (GetActiveTool())
1310   Ветка ETileMapEditorTool::EyeDropper
1311     Записывает в bToolIsReadyToDraw значение true
1312     Выходит из ближайшего цикла или switch — break;
1313   Ветка ETileMapEditorTool::Paintbrush
1314     Записывает в bToolIsReadyToDraw значение bHasValidInkSource
1315     Выходит из ближайшего цикла или switch — break;
1316   Ветка ETileMapEditorTool::Eraser
1317     Записывает в bToolIsReadyToDraw значение true
1318     Выходит из ближайшего цикла или switch — break;
1319   Ветка ETileMapEditorTool::PaintBucket
1320     Записывает в bToolIsReadyToDraw значение bHasValidInkSource
1321     Выходит из ближайшего цикла или switch — break;
1322   Ветка ETileMapEditorTool::TerrainBrush
1323     Записывает в bToolIsReadyToDraw значение bHasValidInkSource
1324     Выходит из ближайшего цикла или switch — break;
1325   Ветка default
1326     Вызывает check(false)
1327     Выходит из ближайшего цикла или switch — break;
1330 Возвращает bToolIsReadyToDraw
```

<a id="sym-26527"></a>

## FEdModeTileMap::RotateSelectionCW

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1333 · function

```
void FEdModeTileMap::RotateSelectionCW()
```

Передаёт управление RotateTilesInSelection с аргументами /*bIsClockwise=*/ true. Сам вызов записан как отдельная инструкция.

AST · строки 1333–1336

```
1335 Вызывает RotateTilesInSelection(/*bIsClockwise=*/ true)
```

<a id="sym-26528"></a>

## FEdModeTileMap::RotateSelectionCCW

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1338 · function

```
void FEdModeTileMap::RotateSelectionCCW()
```

Передаёт управление RotateTilesInSelection с аргументами /*bIsClockwise=*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 1338–1341

```
1340 Вызывает RotateTilesInSelection(/*bIsClockwise=*/ false)
```

<a id="sym-26529"></a>

## FEdModeTileMap::HasValidSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1343 · function

```
bool FEdModeTileMap::HasValidSelection() const
```

AST · строки 1343–1347

```
1345 Объявляет — UPaperTileLayer* PreviewLayer = GetSourceInkLayer();
1346 Возвращает (PreviewLayer->GetLayerWidth() > 0) && (PreviewLayer->GetLayerHeight() > 0) && bHasValidInkSource
```

<a id="sym-26530"></a>

## FEdModeTileMap::SynchronizePreviewWithTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1349 · function

```
void FEdModeTileMap::SynchronizePreviewWithTileMap(UPaperTileMap * NewTileMap)
```

AST · строки 1349–1377

```
1351 Объявляет — UPaperTileMap* PreviewTileMap = CursorPreviewComponent->TileMap;
1353 Объявляет — bool bPreviewComponentDirty = false;
1355 Операция — #define UE_CHANGE_IF_DIFFERENT(PropertyName) \ if (PreviewTileMap->PropertyName != NewTileMap->PropertyName) \ { \ PreviewTileMap->PropertyName = NewTileMap->PropertyName; \ bPreviewComponentDirty = true; \ }
1362 Вызывает UE_CHANGE_IF_DIFFERENT(TileWidth)
1363 Вызывает UE_CHANGE_IF_DIFFERENT(TileHeight)
1364 Вызывает UE_CHANGE_IF_DIFFERENT(PixelsPerUnrealUnit)
1365 Вызывает UE_CHANGE_IF_DIFFERENT(SeparationPerTileX)
1366 Вызывает UE_CHANGE_IF_DIFFERENT(SeparationPerTileY)
1367 Вызывает UE_CHANGE_IF_DIFFERENT(SeparationPerLayer)
1368 Вызывает UE_CHANGE_IF_DIFFERENT(Material)
1369 Вызывает UE_CHANGE_IF_DIFFERENT(ProjectionMode)
1371 Операция — #undef UE_CHANGE_IF_DIFFERENT
1373 Если (bPreviewComponentDirty)
1375   Вызывает CursorPreviewComponent->MarkRenderStateDirty()
```

<a id="sym-26531"></a>

## FEdModeTileMap::UpdatePreviewCursor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1379 · function

```
void FEdModeTileMap::UpdatePreviewCursor(const FViewportCursorLocation & Ray)
```

AST · строки 1379–1429

```
1381 Записывает в DrawPreviewDimensionsLS значение FVector::ZeroVector
1382 Записывает в bIsLastCursorValid значение false
1383 Вызывает LastCursorTileMap.Reset()
1387 Объявляет — int32 LocalTileX0;
1388 Объявляет — int32 LocalTileY0;
1389 Если (UPaperTileLayer* TileLayer = GetSelectedLayerUnderCursor(Ray, /*out*/ LocalTileX0, /*out*/ LocalTileY0, /*bAllowOutOfBounds=*/ true))
1391   Объявляет — UPaperTileMap* TileMap = TileLayer->GetTileMap();
1392   Объявляет — int32 LayerIndex;
1393   Вызывает ensure(TileMap->TileLayers.Find(TileLayer, LayerIndex))
1395   Записывает в LastCursorTileX значение LocalTileX0
1396   Записывает в LastCursorTileY значение LocalTileY0
1397   Записывает в LastCursorTileZ значение LayerIndex
1398   Записывает в bIsLastCursorValid значение true
1399   Записывает в LastCursorTileMap значение TileMap
1401   Объявляет — const int32 CursorWidth = GetCursorWidth();
1402   Объявляет — const int32 CursorHeight = GetCursorHeight();
1404   Объявляет — const int32 LocalTileX1 = LocalTileX0 + CursorWidth;
1405   Объявляет — const int32 LocalTileY1 = LocalTileY0 + CursorHeight;
1407   Записывает в DrawPreviewTopLeft значение ComponentToWorld.TransformPosition(TileMap->GetTilePositionInLocalSpace(LocalTileX0, LocalTileY0, LayerIndex))
1408   Объявляет — const FVector WorldPosition = DrawPreviewTopLeft;
1409   Объявляет — const FVector WorldPositionBR = ComponentToWorld.TransformPosition(TileMap->GetTilePositionInLocalSpace(LocalTileX1, LocalTileY1, LayerIndex));
1411   Записывает в DrawPreviewSpace значение ComponentToWorld
1412   Записывает в DrawPreviewLocation значение (WorldPosition + WorldPositionBR) * 0.5f
1414   Записывает в DrawPreviewDimensionsLS значение 0.5f*((PaperAxisX * CursorWidth * TileMap->TileWidth) + (PaperAxisY * -CursorHeight * TileMap->TileHeight))
1417   Объявляет — const float AbsoluteSeparation = FMath::Abs(TileMap->SeparationPerLayer);
1418   Объявляет — const float DepthBiasNudge = -FMath::Min(FMath::Max(1.0f, AbsoluteSeparation * 0.05f), AbsoluteSeparation * 0.5f);
1420   Объявляет — const FVector ComponentPreviewLocationNoNudge = ComponentToWorld.TransformPosition(TileMap->GetTileCenterInLocalSpace(LocalTileX0, LocalTileY0, LayerIndex));
1421   Объявляет — const FVector ComponentPreviewLocation = ComponentPreviewLocationNoNudge + (PaperAxisZ * DepthBiasNudge);
1423   Вызывает CursorPreviewComponent->SetWorldLocation(ComponentPreviewLocation)
1424   Вызывает CursorPreviewComponent->SetWorldRotation(FRotator(ComponentToWorld.GetRotation()))
1425   Вызывает CursorPreviewComponent->SetWorldScale3D(ComponentToWorld.GetScale3D())
1426   Вызывает SynchronizePreviewWithTileMap(TileMap)
```

<a id="sym-26532"></a>

## FEdModeTileMap::CalculateViewRay

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1431 · function

```
FViewportCursorLocation FEdModeTileMap::CalculateViewRay(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 1431–1443

```
1433 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( InViewportClient->Viewport, InViewportClient->GetScene(), InViewportClient->EngineShowFlags ) .SetRealtimeUpdate( InViewportClient->IsRealtime() ));
1439 Объявляет — FSceneView* View = InViewportClient->CalcSceneView( &ViewFamily );
1440 Объявляет — FViewportCursorLocation MouseViewportRay( View, InViewportClient, InViewport->GetMouseX(), InViewport->GetMouseY() );
1442 Возвращает MouseViewportRay
```

<a id="sym-26533"></a>

## FEdModeTileMap::SetActiveTool

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1445 · function

```
void FEdModeTileMap::SetActiveTool(ETileMapEditorTool::Type NewTool)
```

AST · строки 1445–1449

```
1447 Записывает в ActiveTool значение NewTool
1448 Вызывает RefreshBrushSize()
```

<a id="sym-26534"></a>

## FEdModeTileMap::GetActiveTool

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1451 · function

```
ETileMapEditorTool::Type FEdModeTileMap::GetActiveTool() const
```

AST · строки 1451–1458

```
1454 Объявляет — const bool bHoldingShift = !bIsPainting && FSlateApplication::Get().GetModifierKeys().IsShiftDown();
1455 Объявляет — const bool bWasHoldingShift = bIsPainting && bWasHoldingSelectWhenPaintingStarted;
1457 Возвращает (bHoldingShift || bWasHoldingShift) ? ETileMapEditorTool::EyeDropper : ActiveTool
```

<a id="sym-26535"></a>

## FEdModeTileMap::GetBrushWidth

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1460 · function

```
int32 FEdModeTileMap::GetBrushWidth() const
```

AST · строки 1460–1487

```
1462 Объявляет — int32 BrushWidth = 1;
1464 Выбор ветви — switch (GetActiveTool())
1466   Ветка ETileMapEditorTool::EyeDropper
1467     Записывает в BrushWidth значение FMath::Max<int32>(LastEyeDropperBounds.Width(), 1)
1468     Выходит из ближайшего цикла или switch — break;
1469   Ветка ETileMapEditorTool::Paintbrush
1470     Записывает в BrushWidth значение GetSourceInkLayer()->GetLayerWidth()
1471     Выходит из ближайшего цикла или switch — break;
1472   Ветка ETileMapEditorTool::Eraser
1473     Записывает в BrushWidth значение EraseBrushSize
1474     Выходит из ближайшего цикла или switch — break;
1475   Ветка ETileMapEditorTool::PaintBucket
1476     Записывает в BrushWidth значение GetSourceInkLayer()->GetLayerWidth()
1477     Выходит из ближайшего цикла или switch — break;
1478   Ветка ETileMapEditorTool::TerrainBrush
1479     Записывает в BrushWidth значение 1
1480     Выходит из ближайшего цикла или switch — break;
1481   Ветка default
1482     Вызывает check(false)
1483     Выходит из ближайшего цикла или switch — break;
1486 Возвращает BrushWidth
```

<a id="sym-26536"></a>

## FEdModeTileMap::GetBrushHeight

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1489 · function

```
int32 FEdModeTileMap::GetBrushHeight() const
```

AST · строки 1489–1516

```
1491 Объявляет — int32 BrushHeight = 1;
1493 Выбор ветви — switch (GetActiveTool())
1495   Ветка ETileMapEditorTool::EyeDropper
1496     Записывает в BrushHeight значение FMath::Max<int32>(LastEyeDropperBounds.Height(), 1)
1497     Выходит из ближайшего цикла или switch — break;
1498   Ветка ETileMapEditorTool::Paintbrush
1499     Записывает в BrushHeight значение GetSourceInkLayer()->GetLayerHeight()
1500     Выходит из ближайшего цикла или switch — break;
1501   Ветка ETileMapEditorTool::Eraser
1502     Записывает в BrushHeight значение EraseBrushSize
1503     Выходит из ближайшего цикла или switch — break;
1504   Ветка ETileMapEditorTool::PaintBucket
1505     Записывает в BrushHeight значение GetSourceInkLayer()->GetLayerHeight()
1506     Выходит из ближайшего цикла или switch — break;
1507   Ветка ETileMapEditorTool::TerrainBrush
1508     Записывает в BrushHeight значение 1
1509     Выходит из ближайшего цикла или switch — break;
1510   Ветка default
1511     Вызывает check(false)
1512     Выходит из ближайшего цикла или switch — break;
1515 Возвращает BrushHeight
```

<a id="sym-26537"></a>

## FEdModeTileMap::GetCursorWidth

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1518 · function

```
int32 FEdModeTileMap::GetCursorWidth() const
```

AST · строки 1518–1522

```
1520 Объявляет — const int32 CursorWidth = ((GetActiveTool() == ETileMapEditorTool::PaintBucket) || !bHasValidInkSource) ? 1 : GetBrushWidth();
1521 Возвращает CursorWidth
```

<a id="sym-26538"></a>

## FEdModeTileMap::GetCursorHeight

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1524 · function

```
int32 FEdModeTileMap::GetCursorHeight() const
```

AST · строки 1524–1528

```
1526 Объявляет — const int32 CursorHeight = ((GetActiveTool() == ETileMapEditorTool::PaintBucket) || !bHasValidInkSource) ? 1 : GetBrushHeight();
1527 Возвращает CursorHeight
```

<a id="sym-26539"></a>

## FEdModeTileMap::RefreshBrushSize

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.cpp, строка 1530 · function

```
void FEdModeTileMap::RefreshBrushSize()
```

AST · строки 1530–1555

```
1532 Объявляет — const bool bShowPreviewDesired = !DrawPreviewDimensionsLS.IsNearlyZero();
1534 Выбор ветви — switch (GetActiveTool())
1536   Ветка ETileMapEditorTool::EyeDropper
1537     Вызывает CursorPreviewComponent->SetVisibility(!bIsPainting)
1538     Выходит из ближайшего цикла или switch — break;
1539   Ветка ETileMapEditorTool::Paintbrush
1540     Вызывает CursorPreviewComponent->SetVisibility(bShowPreviewDesired)
1541     Выходит из ближайшего цикла или switch — break;
1542   Ветка ETileMapEditorTool::Eraser
1543     Вызывает CursorPreviewComponent->SetVisibility(false)
1544     Выходит из ближайшего цикла или switch — break;
1545   Ветка ETileMapEditorTool::PaintBucket
1546     Вызывает CursorPreviewComponent->SetVisibility(false)
1547     Выходит из ближайшего цикла или switch — break;
1548   Ветка ETileMapEditorTool::TerrainBrush
1549     Вызывает CursorPreviewComponent->SetVisibility(bShowPreviewDesired)
1550     Выходит из ближайшего цикла или switch — break;
1551   Ветка default
1552     Вызывает check(false)
1553     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-26540"></a>

## FTileMapDirtyRegion::FTileMapDirtyRegion

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 39 · function

```
FTileMapDirtyRegion::FTileMapDirtyRegion()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-26541"></a>

## FTileMapDirtyRegion::FTileMapDirtyRegion

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 43 · prototype

```
FTileMapDirtyRegion::FTileMapDirtyRegion(UPaperTileMapComponent * InComponent,const FBox & DirtyRegionInTileSpace)
```

[Разбор связанной реализации](symbols-0027.md#sym-26483)

<a id="sym-26542"></a>

## FTileMapDirtyRegion::PushToNavSystem

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 45 · prototype

```
void FTileMapDirtyRegion::PushToNavSystem() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26484)

<a id="sym-26543"></a>

## FTileMapDirtyRegion::GetComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 47 · function

```
UPaperTileMapComponent * FTileMapDirtyRegion::GetComponent() const
```

Возвращает результат ComponentPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает ComponentPtr.Get()
```

<a id="sym-26544"></a>

## FEdModeTileMap::FEdModeTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 62 · prototype

```
FEdModeTileMap::FEdModeTileMap()
```

[Разбор связанной реализации](symbols-0027.md#sym-26488)

<a id="sym-26545"></a>

## FEdModeTileMap::~FEdModeTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 63 · prototype

```
FEdModeTileMap::~FEdModeTileMap()
```

[Разбор связанной реализации](symbols-0027.md#sym-26489)

<a id="sym-26546"></a>

## FEdModeTileMap::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 66 · prototype

```
void FEdModeTileMap::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0027.md#sym-26490)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-26547"></a>

## FEdModeTileMap::UsesToolkits

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 70 · prototype

```
bool FEdModeTileMap::UsesToolkits() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26491)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-26548"></a>

## FEdModeTileMap::Enter

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 71 · prototype

```
void FEdModeTileMap::Enter()
```

[Разбор связанной реализации](symbols-0027.md#sym-26492)

<a id="sym-26549"></a>

## FEdModeTileMap::Exit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 72 · prototype

```
void FEdModeTileMap::Exit()
```

[Разбор связанной реализации](symbols-0027.md#sym-26493)

<a id="sym-26550"></a>

## FEdModeTileMap::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 73 · prototype

```
void FEdModeTileMap::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0027.md#sym-26495)

<a id="sym-26551"></a>

## FEdModeTileMap::MouseEnter

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 74 · prototype

```
bool FEdModeTileMap::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-0027.md#sym-26497)

<a id="sym-26552"></a>

## FEdModeTileMap::MouseLeave

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 75 · prototype

```
bool FEdModeTileMap::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0027.md#sym-26498)

<a id="sym-26553"></a>

## FEdModeTileMap::MouseMove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 76 · prototype

```
bool FEdModeTileMap::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-0027.md#sym-26499)

<a id="sym-26554"></a>

## FEdModeTileMap::CapturedMouseMove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 77 · prototype

```
bool FEdModeTileMap::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

[Разбор связанной реализации](symbols-0027.md#sym-26500)

<a id="sym-26555"></a>

## FEdModeTileMap::StartTracking

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 78 · prototype

```
bool FEdModeTileMap::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0027.md#sym-26501)

<a id="sym-26556"></a>

## FEdModeTileMap::EndTracking

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 79 · prototype

```
bool FEdModeTileMap::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0027.md#sym-26502)

<a id="sym-26557"></a>

## FEdModeTileMap::InputKey

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 80 · prototype

```
bool FEdModeTileMap::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-0027.md#sym-26503)

<a id="sym-26558"></a>

## FEdModeTileMap::InputDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 81 · prototype

```
bool FEdModeTileMap::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0027.md#sym-26504)

<a id="sym-26559"></a>

## FEdModeTileMap::Render

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 82 · prototype

```
void FEdModeTileMap::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0027.md#sym-26505)

<a id="sym-26560"></a>

## FEdModeTileMap::DrawHUD

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 83 · prototype

```
void FEdModeTileMap::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0027.md#sym-26506)

<a id="sym-26561"></a>

## FEdModeTileMap::ActorSelectionChangeNotify

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 84 · prototype

```
void FEdModeTileMap::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-0027.md#sym-26496)

<a id="sym-26562"></a>

## FEdModeTileMap::AllowWidgetMove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 85 · prototype

```
bool FEdModeTileMap::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-0027.md#sym-26507)

<a id="sym-26563"></a>

## FEdModeTileMap::ShouldDrawWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 86 · prototype

```
bool FEdModeTileMap::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26508)

<a id="sym-26564"></a>

## FEdModeTileMap::UsesTransformWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 87 · prototype

```
bool FEdModeTileMap::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26509)

<a id="sym-26565"></a>

## FEdModeTileMap::SetActiveTool

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 90 · prototype

```
void FEdModeTileMap::SetActiveTool(ETileMapEditorTool::Type NewTool)
```

[Разбор связанной реализации](symbols-0027.md#sym-26533)

<a id="sym-26566"></a>

## FEdModeTileMap::GetActiveTool

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 91 · prototype

```
ETileMapEditorTool::Type FEdModeTileMap::GetActiveTool() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26534)

<a id="sym-26567"></a>

## FEdModeTileMap::SetActivePaint

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 93 · prototype

```
void FEdModeTileMap::SetActivePaint(UPaperTileSet * TileSet,FIntPoint TopLeft,FIntPoint Dimensions)
```

[Разбор связанной реализации](symbols-0027.md#sym-26521)

<a id="sym-26568"></a>

## FEdModeTileMap::SetActivePaintFromLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 94 · prototype

```
void FEdModeTileMap::SetActivePaintFromLayer(UPaperTileLayer * SourceLayer,FIntPoint TopLeft,FIntPoint Dimensions)
```

[Разбор связанной реализации](symbols-0027.md#sym-26522)

<a id="sym-26569"></a>

## FEdModeTileMap::DestructiveResizePreviewComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 96 · prototype

```
void FEdModeTileMap::DestructiveResizePreviewComponent(int32 NewWidth,int32 NewHeight)
```

[Разбор связанной реализации](symbols-0027.md#sym-26520)

<a id="sym-26570"></a>

## FEdModeTileMap::FlipSelectionHorizontally

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 98 · prototype

```
void FEdModeTileMap::FlipSelectionHorizontally()
```

[Разбор связанной реализации](symbols-0027.md#sym-26523)

<a id="sym-26571"></a>

## FEdModeTileMap::FlipSelectionVertically

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 99 · prototype

```
void FEdModeTileMap::FlipSelectionVertically()
```

[Разбор связанной реализации](symbols-0027.md#sym-26524)

<a id="sym-26572"></a>

## FEdModeTileMap::RotateSelectionCW

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 100 · prototype

```
void FEdModeTileMap::RotateSelectionCW()
```

[Разбор связанной реализации](symbols-0027.md#sym-26527)

<a id="sym-26573"></a>

## FEdModeTileMap::RotateSelectionCCW

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 101 · prototype

```
void FEdModeTileMap::RotateSelectionCCW()
```

[Разбор связанной реализации](symbols-0027.md#sym-26528)

<a id="sym-26574"></a>

## FEdModeTileMap::HasValidSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 102 · prototype

```
bool FEdModeTileMap::HasValidSelection() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26529)

<a id="sym-26575"></a>

## FEdModeTileMap::RefreshBrushSize

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 104 · prototype

```
void FEdModeTileMap::RefreshBrushSize()
```

[Разбор связанной реализации](symbols-0027.md#sym-26539)

<a id="sym-26576"></a>

## FEdModeTileMap::UseActiveToolAtLocation

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 107 · prototype

```
bool FEdModeTileMap::UseActiveToolAtLocation(const FViewportCursorLocation & Ray)
```

[Разбор связанной реализации](symbols-0027.md#sym-26513)

<a id="sym-26577"></a>

## FEdModeTileMap::SelectTiles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 109 · prototype

```
bool FEdModeTileMap::SelectTiles(const FViewportCursorLocation & Ray)
```

[Разбор связанной реализации](symbols-0027.md#sym-26515)

<a id="sym-26578"></a>

## FEdModeTileMap::PaintTiles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 110 · prototype

```
bool FEdModeTileMap::PaintTiles(const FViewportCursorLocation & Ray)
```

[Разбор связанной реализации](symbols-0027.md#sym-26516)

<a id="sym-26579"></a>

## FEdModeTileMap::EraseTiles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 111 · prototype

```
bool FEdModeTileMap::EraseTiles(const FViewportCursorLocation & Ray)
```

[Разбор связанной реализации](symbols-0027.md#sym-26517)

<a id="sym-26580"></a>

## FEdModeTileMap::FloodFillTiles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 112 · prototype

```
bool FEdModeTileMap::FloodFillTiles(const FViewportCursorLocation & Ray)
```

[Разбор связанной реализации](symbols-0027.md#sym-26518)

<a id="sym-26581"></a>

## FEdModeTileMap::PaintTilesWithTerrain

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 113 · prototype

```
bool FEdModeTileMap::PaintTilesWithTerrain(const FViewportCursorLocation & Ray)
```

[Разбор связанной реализации](symbols-0027.md#sym-26519)

<a id="sym-26582"></a>

## FEdModeTileMap::UpdatePreviewCursor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 116 · prototype

```
void FEdModeTileMap::UpdatePreviewCursor(const FViewportCursorLocation & Ray)
```

[Разбор связанной реализации](symbols-0027.md#sym-26531)

<a id="sym-26583"></a>

## FEdModeTileMap::GetSelectedLayerUnderCursor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 120 · prototype

```
UPaperTileLayer * FEdModeTileMap::GetSelectedLayerUnderCursor(const FViewportCursorLocation & Ray,int32 & OutTileX,int32 & OutTileY,bool bAllowOutOfBounds=false) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26512)

Комментарий исходника

```
Returns the selected layer under the cursor, and the intersection tile coordinates
Note: The tile coordinates can be negative if the brush is off the top or left of the tile map, but still overlaps the map!!!
```

<a id="sym-26584"></a>

## FEdModeTileMap::CalculateViewRay

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 123 · prototype

```
FViewportCursorLocation FEdModeTileMap::CalculateViewRay(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0027.md#sym-26532)

Комментарий исходника

```
Compute a world space ray from the screen space mouse coordinates
```

<a id="sym-26585"></a>

## FEdModeTileMap::AddCreationModeExtender

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 125 · prototype

```
TSharedRef<FExtender> FEdModeTileMap::AddCreationModeExtender(const TSharedRef<FUICommandList> InCommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-26586"></a>

## FEdModeTileMap::EnableTileMapEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 127 · prototype

```
void FEdModeTileMap::EnableTileMapEditMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-26587"></a>

## FEdModeTileMap::IsTileMapEditModeActive

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 128 · prototype

```
bool FEdModeTileMap::IsTileMapEditModeActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-26588"></a>

## FEdModeTileMap::SynchronizePreviewWithTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 130 · prototype

```
void FEdModeTileMap::SynchronizePreviewWithTileMap(UPaperTileMap * NewTileMap)
```

[Разбор связанной реализации](symbols-0027.md#sym-26530)

<a id="sym-26589"></a>

## FEdModeTileMap::RotateTilesInSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 132 · prototype

```
void FEdModeTileMap::RotateTilesInSelection(bool bIsClockwise)
```

[Разбор связанной реализации](symbols-0027.md#sym-26525)

<a id="sym-26590"></a>

## FEdModeTileMap::IsToolReadyToBeUsed

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 134 · prototype

```
bool FEdModeTileMap::IsToolReadyToBeUsed() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26526)

<a id="sym-26591"></a>

## FEdModeTileMap::BlitLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 136 · prototype

```
bool FEdModeTileMap::BlitLayer(UPaperTileLayer * SourceLayer,UPaperTileLayer * TargetLayer,FBox & OutDirtyRect,int32 OffsetX=0,int32 OffsetY=0,bool bBlitEmptyTiles=false)
```

[Разбор связанной реализации](symbols-0027.md#sym-26514)

<a id="sym-26592"></a>

## FEdModeTileMap::FlushPendingDirtyRegions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 138 · prototype

```
void FEdModeTileMap::FlushPendingDirtyRegions()
```

[Разбор связанной реализации](symbols-0027.md#sym-26494)

<a id="sym-26593"></a>

## FEdModeTileMap::FindSelectedComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 140 · prototype

```
UPaperTileMapComponent * FEdModeTileMap::FindSelectedComponent() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26510)

<a id="sym-26594"></a>

## FEdModeTileMap::GetSourceInkLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 142 · prototype

```
UPaperTileLayer * FEdModeTileMap::GetSourceInkLayer() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26511)

<a id="sym-26595"></a>

## FEdModeTileMap::GetBrushWidth

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 144 · prototype

```
int32 FEdModeTileMap::GetBrushWidth() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26535)

<a id="sym-26596"></a>

## FEdModeTileMap::GetBrushHeight

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 145 · prototype

```
int32 FEdModeTileMap::GetBrushHeight() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26536)

<a id="sym-26597"></a>

## FEdModeTileMap::GetCursorWidth

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 147 · prototype

```
int32 FEdModeTileMap::GetCursorWidth() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26537)

<a id="sym-26598"></a>

## FEdModeTileMap::GetCursorHeight

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/EdModeTileMap.h, строка 148 · prototype

```
int32 FEdModeTileMap::GetCursorHeight() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26538)

<a id="sym-26599"></a>

## FPaperTileMapAssetBroker::GetSupportedAssetClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapAssetBroker.h, строка 15 · function

```
UClass * FPaperTileMapAssetBroker::GetSupportedAssetClass()
```

Возвращает результат UPaperTileMap::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UPaperTileMap::StaticClass()
```

<a id="sym-26600"></a>

## FPaperTileMapAssetBroker::AssignAssetToComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapAssetBroker.h, строка 20 · function

```
bool FPaperTileMapAssetBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

AST · строки 20–34

```
22 Если (UPaperTileMapComponent* RenderComp = Cast<UPaperTileMapComponent>(InComponent))
24   Объявляет — UPaperTileMap* TileMap = Cast<UPaperTileMap>(InAsset);
26   Если ((TileMap != nullptr) || (InAsset == nullptr))
28     Записывает в RenderComp->TileMap значение TileMap
29     Возвращает true
33 Возвращает false
```

<a id="sym-26601"></a>

## FPaperTileMapAssetBroker::GetAssetFromComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapAssetBroker.h, строка 36 · function

```
UObject * FPaperTileMapAssetBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

AST · строки 36–47

```
38 Если (UPaperTileMapComponent* RenderComp = Cast<UPaperTileMapComponent>(InComponent))
40   Если ((RenderComp->TileMap != nullptr) && (RenderComp->TileMap->IsAsset()))
42     Возвращает RenderComp->TileMap
46 Возвращает nullptr
```

<a id="sym-26602"></a>

## FPaperTileMapDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 37 · function

```
TSharedRef<IDetailCustomization> FPaperTileMapDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPaperTileMapDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает MakeShareable(new FPaperTileMapDetailsCustomization)
```

<a id="sym-26603"></a>

## FPaperTileMapDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 42 · function

```
void FPaperTileMapDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 42–313

```
44 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout.GetSelectedObjects();
45 Записывает в MyDetailLayout значение nullptr
47 Объявляет — FNotifyHook* NotifyHook = DetailLayout.GetPropertyUtilities()->GetNotifyHook();
49 Объявляет — bool bEditingActor = false;
51 Объявляет — UPaperTileMap* TileMap = nullptr;
52 Объявляет — UPaperTileMapComponent* TileComponent = nullptr;
53 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex)
55   Объявляет — UObject* TestObject = SelectedObjects[ObjectIndex].Get();
56   Если (AActor* CurrentActor = Cast<AActor>(TestObject))
58     Если (UPaperTileMapComponent* CurrentComponent = CurrentActor->FindComponentByClass<UPaperTileMapComponent>())
60       Записывает в bEditingActor значение true
61       Записывает в TileComponent значение CurrentComponent
62       Записывает в TileMap значение CurrentComponent->TileMap
63       Выходит из ближайшего цикла или switch — break;
66   Иначе
66     Если (UPaperTileMapComponent* TestComponent = Cast<UPaperTileMapComponent>(TestObject))
68       Записывает в TileComponent значение TestComponent
69       Записывает в TileMap значение TestComponent->TileMap
70       Выходит из ближайшего цикла или switch — break;
72     Иначе
72       Если (UPaperTileMap* TestTileMap = Cast<UPaperTileMap>(TestObject))
74         Записывает в TileMap значение TestTileMap
75         Выходит из ближайшего цикла или switch — break;
78 Записывает в TileMapPtr значение TileMap
79 Записывает в TileMapComponentPtr значение TileComponent
82 Объявляет — IDetailCategoryBuilder& TileMapCategory = DetailLayout.EditCategory("Tile Map", LOCTEXT("TileMapDetailCategory", "Tile Map"), ECategoryPriority::Important);
85 Вызывает TileMapCategory.HeaderContent ( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(5.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("TinyText")) .Text_Lambda([this] { return IsInstanced() ? LOCTEXT("Instanced", "Instanced") : LOCTEXT("Asset", "Asset"); }) .ToolTipText(LOCTEXT("InstancedVersusAssetTooltip", "Tile map components can either own a unique tile map instance, or reference a shareable tile map asset")) ] ] )
104 Объявляет — TAttribute<EVisibility> InternalInstanceVis = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FPaperTileMapDetailsCustomization::GetVisibilityForInstancedOnlyProperties));
106 Объявляет — TSharedRef<SWrapBox> ButtonBox = SNew(SWrapBox).UseAllottedSize(true);
108 Объявляет — const float MinButtonSize = 120.0f;
109 Объявляет — const FMargin ButtonPadding(0.0f, 2.0f, 2.0f, 0.0f);
112 Операция — ButtonBox->AddSlot() .Padding(ButtonPadding) [ SNew(SBox) .MinDesiredWidth(MinButtonSize) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(this, &FPaperTileMapDetailsCustomization::EnterTileMapEditingMode) .Visibility(this, &FPaperTileMapDetailsCustomization::GetNonEditModeVisibility) .IsEnabled(this, &FPaperTileMapDetailsCustomization::GetIsEditModeEnabled) .Text(LOCTEXT("EditAsset", "Edit Map")) .ToolTipText(LOCTEXT("EditAssetToolTip", "Edit this tile map")) ] ]
130 Операция — ButtonBox->AddSlot() .Padding(ButtonPadding) [ SNew(SBox) .MinDesiredWidth(MinButtonSize) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(this, &FPaperTileMapDetailsCustomization::OnNewButtonClicked) .Visibility(this, &FPaperTileMapDetailsCustomization::GetNewButtonVisiblity) .Text(LOCTEXT("CreateNewInstancedMap", "New Empty Map")) .ToolTipText(LOCTEXT("CreateNewInstancedMapToolTip", "Create a new (instanced) tile map")) ] ]
147 Операция — ButtonBox->AddSlot() .Padding(ButtonPadding) [ SNew(SBox) .MinDesiredWidth(MinButtonSize) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(this, &FPaperTileMapDetailsCustomization::OnPromoteToAssetButtonClicked) .Visibility(InternalInstanceVis) .Text(LOCTEXT("PromoteToAsset", "Promote To Asset")) .ToolTipText(LOCTEXT("PromoteToAssetToolTip", "Save this tile map as a reusable asset")) ] ]
164 Операция — ButtonBox->AddSlot() .Padding(ButtonPadding) [ SNew(SBox) .MinDesiredWidth(MinButtonSize) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(this, &FPaperTileMapDetailsCustomization::OnMakeInstanceFromAssetButtonClicked) .Visibility(this, &FPaperTileMapDetailsCustomization::GetVisibilityForMakeIntoInstance) .Text(LOCTEXT("ConvertToInstance", "Convert To Instance")) .ToolTipText(LOCTEXT("ConvertToInstanceToolTip", "Copy the asset referenced by this tile map component into a unique instance that can be locally edited")) ] ]
180 Если (TileComponent != nullptr)
182   Операция — TileMapCategory .AddCustomRow(LOCTEXT( "TileMapInstancingControlsSearchText", "Edit Map New Empty Map Promote Asset")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ ButtonBox ] ]
193   Вызывает TileMapCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UPaperTileMapComponent, TileMap))
197 Объявляет — TSharedPtr<FUICommandList> CommandList;
198 Если (TSharedPtr<IDetailsView> DetailsView = DetailLayout.GetDetailsViewSharedPtr())
200   Записывает в CommandList значение DetailsView->GetHostCommandList()
202 Если (!CommandList.IsValid())
204   Записывает в CommandList значение MakeShareable(new FUICommandList)
208 Если (TileMap != nullptr)
210   Объявляет — TAttribute<EVisibility> LayerBrowserVis;
211   Вызывает LayerBrowserVis.Set(EVisibility::Visible)
212   Если (TileComponent != nullptr)
214     Записывает в LayerBrowserVis значение InternalInstanceVis
217   Объявляет — FText TileLayerListText = LOCTEXT("TileLayerList", "Tile layer list");
218   Операция — TileMapCategory.AddCustomRow(TileLayerListText) .Visibility(LayerBrowserVis) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(DetailLayout.GetDetailFont()) .Text(TileLayerListText) ] +SVerticalBox::Slot() [ SNew(STileLayerList, TileMap, NotifyHook, CommandList) .OnSelectedLayerChanged(this, &FPaperTileMapDetailsCustomization::OnSelectedLayerChanged) ] ]
238 Объявляет — TSharedRef<IPropertyHandle> TileLayersProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPaperTileMap, TileLayers));
239 Вызывает DetailLayout.HideProperty(TileLayersProperty)
242 Если ((TileMap != nullptr) && ((TileComponent == nullptr) || (TileComponent->OwnsTileMap())))
244   Если (TileMap->TileLayers.IsValidIndex(TileMap->SelectedLayerIndex))
246     Объявляет — UPaperTileLayer* SelectedLayer = TileMap->TileLayers[TileMap->SelectedLayerIndex];
248     Объявляет — const FText LayerCategoryDisplayName = LOCTEXT("LayerCategoryHeading", "Selected Layer");
249     Объявляет — IDetailCategoryBuilder& LayerCategory = DetailLayout.EditCategory(TEXT("SelectedLayer"), LayerCategoryDisplayName, ECategoryPriority::Important);
251     Вызывает LayerCategory.HeaderContent ( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(5.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("TinyText")) .Text(this, &FPaperTileMapDetailsCustomization::GetLayerSettingsHeadingText) .ToolTipText(LOCTEXT("LayerSettingsTooltip", "Properties specific to the currently selected layer")) ] ] )
269     Объявляет — TArray<UObject*> ListOfSelectedLayers;
270     Вызывает ListOfSelectedLayers.Add(SelectedLayer)
272     Перебор — for (const FProperty* TestProperty : TFieldRange<FProperty>(SelectedLayer->GetClass()))
274       Если (TestProperty->HasAnyPropertyFlags(CPF_Edit))
276         Объявляет — const bool bAdvancedDisplay = TestProperty->HasAnyPropertyFlags(CPF_AdvancedDisplay);
277         Объявляет — const EPropertyLocation::Type PropertyLocation = bAdvancedDisplay ? EPropertyLocation::Advanced : EPropertyLocation::Common;
279         Вызывает LayerCategory.AddExternalObjectProperty(ListOfSelectedLayers, TestProperty->GetFName(), PropertyLocation)
286 Объявляет — IDetailCategoryBuilder& SetupCategory = DetailLayout.EditCategory("Setup", FText::GetEmpty(), ECategoryPriority::Important);
289 Если ((TileComponent != nullptr) && (TileComponent->OwnsTileMap()))
291   Объявляет — TArray<UObject*> ListOfTileMaps;
292   Вызывает ListOfTileMaps.Add(TileMap)
294   Перебор — for (const FProperty* TestProperty : TFieldRange<FProperty>(TileMap->GetClass()))
296     Если (TestProperty->HasAnyPropertyFlags(CPF_Edit))
298       Объявляет — const bool bAdvancedDisplay = TestProperty->HasAnyPropertyFlags(CPF_AdvancedDisplay);
299       Объявляет — const EPropertyLocation::Type PropertyLocation = bAdvancedDisplay ? EPropertyLocation::Advanced : EPropertyLocation::Common;
301       Объявляет — const FName CategoryName(*TestProperty->GetMetaData(TEXT("Category")));
302       Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory(CategoryName);
304       Если (IDetailPropertyRow* ExternalRow = Category.AddExternalObjectProperty(ListOfTileMaps, TestProperty->GetFName(), PropertyLocation))
306         Вызывает ExternalRow->Visibility(InternalInstanceVis)
312 Записывает в MyDetailLayout значение &DetailLayout
```

<a id="sym-26604"></a>

## FPaperTileMapDetailsCustomization::CustomizeDetails::__anon96dbcd190102

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 97 · function

```
FPaperTileMapDetailsCustomization::CustomizeDetails::__anon96dbcd190102
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [this]
97 Возвращает IsInstanced() ? LOCTEXT("Instanced", "Instanced") : LOCTEXT("Asset", "Asset")
```

<a id="sym-26605"></a>

## FPaperTileMapDetailsCustomization::EnterTileMapEditingMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 315 · function

```
FReply FPaperTileMapDetailsCustomization::EnterTileMapEditingMode()
```

AST · строки 315–329

```
317 Если (UPaperTileMapComponent* TileMapComponent = TileMapComponentPtr.Get())
319   Если (TileMapComponent->OwnsTileMap())
321     Вызывает GLevelEditorModeTools().ActivateMode(FEdModeTileMap::EM_TileMap)
323   Иначе
325     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(TileMapComponent->TileMap)
328 Возвращает FReply::Handled()
```

<a id="sym-26606"></a>

## FPaperTileMapDetailsCustomization::OnNewButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 331 · function

```
FReply FPaperTileMapDetailsCustomization::OnNewButtonClicked()
```

AST · строки 331–348

```
333 Если (UPaperTileMapComponent* TileMapComponent = TileMapComponentPtr.Get())
335   Объявляет — UPaperTileSet* OldTileSet = (TileMapComponent->TileMap != nullptr) ? TileMapComponent->TileMap->SelectedTileSet.Get() : nullptr;
337   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateNewTileMapTransaction", "New Tile Map"));
338   Вызывает TileMapComponent->Modify()
339   Вызывает TileMapComponent->CreateNewOwnedTileMap()
342   Вызывает GetDefault<UPaperImporterSettings>()->ApplySettingsForTileMapInit(TileMapComponent->TileMap, OldTileSet)
344   Вызывает MyDetailLayout->ForceRefreshDetails()
347 Возвращает FReply::Handled()
```

<a id="sym-26607"></a>

## FPaperTileMapDetailsCustomization::OnPromoteToAssetButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 350 · function

```
FReply FPaperTileMapDetailsCustomization::OnPromoteToAssetButtonClicked()
```

AST · строки 350–378

```
352 Если (UPaperTileMapComponent* TileMapComponent = TileMapComponentPtr.Get())
354   Если (TileMapComponent->OwnsTileMap())
356     Если (TileMapComponent->TileMap != nullptr)
358       Объявляет — const FScopedTransaction Transaction(LOCTEXT("PromoteToAssetTransactionTransaction", "Convert Tile Map instance to an asset"));
361       Объявляет — UPaperTileMapPromotionFactory* PromotionFactory = NewObject<UPaperTileMapPromotionFactory>();
362       Записывает в PromotionFactory->AssetToRename значение TileMapComponent->TileMap
364       Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
365       Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAssetWithDialog(PromotionFactory->GetSupportedClass(), PromotionFactory);
368       Объявляет — TArray<UObject*> ObjectsToSync;
369       Вызывает ObjectsToSync.Add(NewAsset)
370       Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
375 Вызывает MyDetailLayout->ForceRefreshDetails()
377 Возвращает FReply::Handled()
```

<a id="sym-26608"></a>

## FPaperTileMapDetailsCustomization::OnMakeInstanceFromAssetButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 380 · function

```
FReply FPaperTileMapDetailsCustomization::OnMakeInstanceFromAssetButtonClicked()
```

AST · строки 380–396

```
382 Если (UPaperTileMapComponent* TileMapComponent = TileMapComponentPtr.Get())
384   Если (!TileMapComponent->OwnsTileMap())
386     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConvertToInstanceTransactionTransaction", "Convert Tile Map asset to unique instance"));
388     Вызывает TileMapComponent->Modify()
389     Вызывает TileMapComponent->MakeTileMapEditable()
393 Вызывает MyDetailLayout->ForceRefreshDetails()
395 Возвращает FReply::Handled()
```

<a id="sym-26609"></a>

## FPaperTileMapDetailsCustomization::GetIsEditModeEnabled

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 398 · function

```
bool FPaperTileMapDetailsCustomization::GetIsEditModeEnabled() const
```

AST · строки 398–406

```
400 Если (UPaperTileMapComponent* TileMapComponent = TileMapComponentPtr.Get())
402   Возвращает (TileMapComponent->TileMap != nullptr)
405 Возвращает false
```

<a id="sym-26610"></a>

## FPaperTileMapDetailsCustomization::GetNonEditModeVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 408 · function

```
EVisibility FPaperTileMapDetailsCustomization::GetNonEditModeVisibility() const
```

AST · строки 408–411

```
410 Возвращает InLevelEditorContext() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-26611"></a>

## FPaperTileMapDetailsCustomization::GetNewButtonVisiblity

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 413 · function

```
EVisibility FPaperTileMapDetailsCustomization::GetNewButtonVisiblity() const
```

AST · строки 413–416

```
415 Возвращает (TileMapComponentPtr.Get() != nullptr) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-26612"></a>

## FPaperTileMapDetailsCustomization::GetVisibilityForInstancedOnlyProperties

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 418 · function

```
EVisibility FPaperTileMapDetailsCustomization::GetVisibilityForInstancedOnlyProperties() const
```

AST · строки 418–421

```
420 Возвращает IsInstanced() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-26613"></a>

## FPaperTileMapDetailsCustomization::GetVisibilityForMakeIntoInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 423 · function

```
EVisibility FPaperTileMapDetailsCustomization::GetVisibilityForMakeIntoInstance() const
```

AST · строки 423–426

```
425 Возвращает (!IsInstanced() && InLevelEditorContext()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-26614"></a>

## FPaperTileMapDetailsCustomization::InLevelEditorContext

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 428 · function

```
bool FPaperTileMapDetailsCustomization::InLevelEditorContext() const
```

AST · строки 428–439

```
430 Если (UPaperTileMapComponent* TileMapComponent = TileMapComponentPtr.Get())
432   Возвращает TileMapComponent->GetOwner() != nullptr
435 Возвращает false
```

<a id="sym-26615"></a>

## FPaperTileMapDetailsCustomization::IsInstanced

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 441 · function

```
bool FPaperTileMapDetailsCustomization::IsInstanced() const
```

AST · строки 441–449

```
443 Если (UPaperTileMapComponent* TileMapComponent = TileMapComponentPtr.Get())
445   Возвращает TileMapComponent->OwnsTileMap()
448 Возвращает false
```

<a id="sym-26616"></a>

## FPaperTileMapDetailsCustomization::OnSelectedLayerChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 451 · function

```
void FPaperTileMapDetailsCustomization::OnSelectedLayerChanged()
```

AST · строки 451–460

```
453 Если (MyDetailLayout != nullptr)
455   Объявляет — IDetailLayoutBuilder* OldLayout = MyDetailLayout;
456   Записывает в MyDetailLayout значение nullptr
458   Вызывает OldLayout->ForceRefreshDetails()
```

<a id="sym-26617"></a>

## FPaperTileMapDetailsCustomization::GetLayerSettingsHeadingText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.cpp, строка 462 · function

```
FText FPaperTileMapDetailsCustomization::GetLayerSettingsHeadingText() const
```

AST · строки 462–474

```
464 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
466   Если (TileMap->TileLayers.IsValidIndex(TileMap->SelectedLayerIndex))
468     Объявляет — UPaperTileLayer* SelectedLayer = TileMap->TileLayers[TileMap->SelectedLayerIndex];
469     Возвращает SelectedLayer->LayerName
473 Возвращает FText::GetEmpty()
```

<a id="sym-26618"></a>

## FPaperTileMapDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FPaperTileMapDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0027.md#sym-26602)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-26619"></a>

## FPaperTileMapDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 23 · prototype

```
void FPaperTileMapDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0027.md#sym-26603)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-26620"></a>

## FPaperTileMapDetailsCustomization::EnterTileMapEditingMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 33 · prototype

```
FReply FPaperTileMapDetailsCustomization::EnterTileMapEditingMode()
```

[Разбор связанной реализации](symbols-0027.md#sym-26605)

<a id="sym-26621"></a>

## FPaperTileMapDetailsCustomization::OnNewButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 34 · prototype

```
FReply FPaperTileMapDetailsCustomization::OnNewButtonClicked()
```

[Разбор связанной реализации](symbols-0027.md#sym-26606)

<a id="sym-26622"></a>

## FPaperTileMapDetailsCustomization::OnPromoteToAssetButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 35 · prototype

```
FReply FPaperTileMapDetailsCustomization::OnPromoteToAssetButtonClicked()
```

[Разбор связанной реализации](symbols-0027.md#sym-26607)

<a id="sym-26623"></a>

## FPaperTileMapDetailsCustomization::OnMakeInstanceFromAssetButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 36 · prototype

```
FReply FPaperTileMapDetailsCustomization::OnMakeInstanceFromAssetButtonClicked()
```

[Разбор связанной реализации](symbols-0027.md#sym-26608)

<a id="sym-26624"></a>

## FPaperTileMapDetailsCustomization::GetNonEditModeVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 38 · prototype

```
EVisibility FPaperTileMapDetailsCustomization::GetNonEditModeVisibility() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26610)

<a id="sym-26625"></a>

## FPaperTileMapDetailsCustomization::GetVisibilityForInstancedOnlyProperties

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 40 · prototype

```
EVisibility FPaperTileMapDetailsCustomization::GetVisibilityForInstancedOnlyProperties() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26612)

<a id="sym-26626"></a>

## FPaperTileMapDetailsCustomization::GetVisibilityForMakeIntoInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 42 · prototype

```
EVisibility FPaperTileMapDetailsCustomization::GetVisibilityForMakeIntoInstance() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26613)

<a id="sym-26627"></a>

## FPaperTileMapDetailsCustomization::GetNewButtonVisiblity

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 44 · prototype

```
EVisibility FPaperTileMapDetailsCustomization::GetNewButtonVisiblity() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26611)

<a id="sym-26628"></a>

## FPaperTileMapDetailsCustomization::GetIsEditModeEnabled

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 46 · prototype

```
bool FPaperTileMapDetailsCustomization::GetIsEditModeEnabled() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26609)

<a id="sym-26629"></a>

## FPaperTileMapDetailsCustomization::InLevelEditorContext

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 48 · prototype

```
bool FPaperTileMapDetailsCustomization::InLevelEditorContext() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26614)

<a id="sym-26630"></a>

## FPaperTileMapDetailsCustomization::IsInstanced

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 49 · prototype

```
bool FPaperTileMapDetailsCustomization::IsInstanced() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26615)

<a id="sym-26631"></a>

## FPaperTileMapDetailsCustomization::OnSelectedLayerChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 51 · prototype

```
void FPaperTileMapDetailsCustomization::OnSelectedLayerChanged()
```

[Разбор связанной реализации](symbols-0027.md#sym-26616)

<a id="sym-26632"></a>

## FPaperTileMapDetailsCustomization::GetLayerSettingsHeadingText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/PaperTileMapDetailsCustomization.h, строка 53 · prototype

```
FText FPaperTileMapDetailsCustomization::GetLayerSettingsHeadingText() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26617)

<a id="sym-26633"></a>

## STileLayerItem::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.cpp, строка 17 · function

```
void STileLayerItem::Construct(const FArguments & InArgs,int32 Index,class UPaperTileMap * InMap,FIsSelected InIsSelectedDelegate)
```

AST · строки 17–62

```
19 Записывает в MyMap значение InMap
20 Записывает в MyIndex значение Index
22 Объявляет — static const FName EyeClosedBrushName("TileMapEditor.LayerEyeClosed");
23 Объявляет — static const FName EyeOpenedBrushName("TileMapEditor.LayerEyeOpened");
24 Записывает в EyeClosed значение FPaperStyle::Get()->GetBrush(EyeClosedBrushName)
25 Записывает в EyeOpened значение FPaperStyle::Get()->GetBrush(EyeOpenedBrushName)
27 Записывает в LayerNameWidget значение SNew(SInlineEditableTextBlock) .Text(this, &STileLayerItem::GetLayerDisplayName) .ToolTipText(this, &STileLayerItem::GetLayerDisplayName) .OnTextCommitted(this, &STileLayerItem::OnLayerNameCommitted) .IsSelected(InIsSelectedDelegate)
33 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew( VisibilityButton, SButton ) .ContentPadding(FMargin(4.0f, 4.0f, 4.0f, 4.0f)) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked( this, &STileLayerItem::OnToggleVisibility ) .ToolTipText( LOCTEXT("LayerVisibilityButtonToolTip", "Toggle Layer Visibility") ) .ForegroundColor( FSlateColor::UseForeground() ) .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) .Content() [ SNew(SImage) .Image(this, &STileLayerItem::GetVisibilityBrushForLayer) .ColorAndOpacity(this, &STileLayerItem::GetForegroundColorForVisibilityButton) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 4.0f, 4.0f, 4.0f)) [ LayerNameWidget.ToSharedRef() ] ]
```

<a id="sym-26634"></a>

## STileLayerItem::BeginEditingName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.cpp, строка 64 · function

```
void STileLayerItem::BeginEditingName()
```

Передаёт управление LayerNameWidget->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает LayerNameWidget->EnterEditingMode()
```

<a id="sym-26635"></a>

## STileLayerItem::GetLayerDisplayName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.cpp, строка 69 · function

```
FText STileLayerItem::GetLayerDisplayName() const
```

AST · строки 69–74

```
71 Объявляет — const FText UnnamedText = LOCTEXT("NoLayerName", "(unnamed)");
73 Возвращает GetMyLayer()->LayerName.IsEmpty() ? UnnamedText : GetMyLayer()->LayerName
```

<a id="sym-26636"></a>

## STileLayerItem::OnLayerNameCommitted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.cpp, строка 76 · function

```
void STileLayerItem::OnLayerNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 76–83

```
78 Объявляет — const FScopedTransaction Transaction( LOCTEXT("TileMapRenameLayerTransaction", "Rename Layer") );
79 Объявляет — UPaperTileLayer* MyLayer = GetMyLayer();
80 Вызывает MyLayer->SetFlags(RF_Transactional)
81 Вызывает MyLayer->Modify()
82 Записывает в MyLayer->LayerName значение NewText
```

<a id="sym-26637"></a>

## STileLayerItem::OnToggleVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.cpp, строка 85 · function

```
FReply STileLayerItem::OnToggleVisibility()
```

AST · строки 85–94

```
87 Объявляет — const FScopedTransaction Transaction( LOCTEXT("ToggleVisibilityTransaction", "Toggle Layer Visibility") );
88 Объявляет — UPaperTileLayer* MyLayer = GetMyLayer();
89 Вызывает MyLayer->SetFlags(RF_Transactional)
90 Вызывает MyLayer->Modify()
91 Вызывает MyLayer->SetShouldRenderInEditor(!MyLayer->ShouldRenderInEditor())
92 Вызывает MyLayer->PostEditChange()
93 Возвращает FReply::Handled()
```

<a id="sym-26638"></a>

## STileLayerItem::GetVisibilityBrushForLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.cpp, строка 96 · function

```
const FSlateBrush * STileLayerItem::GetVisibilityBrushForLayer() const
```

AST · строки 96–99

```
98 Возвращает GetMyLayer()->ShouldRenderInEditor() ? EyeOpened : EyeClosed
```

<a id="sym-26639"></a>

## STileLayerItem::GetForegroundColorForVisibilityButton

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.cpp, строка 101 · function

```
FSlateColor STileLayerItem::GetForegroundColorForVisibilityButton() const
```

AST · строки 101–105

```
103 Объявляет — static const FName InvertedForeground("InvertedForeground");
104 Возвращает FAppStyle::GetSlateColor(InvertedForeground)
```

<a id="sym-26640"></a>

## STileLayerItem::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.h, строка 21 · function

```
STileLayerItem::SLATE_BEGIN_ARGS(STileLayerItem)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-26641"></a>

## STileLayerItem::SLATE_END_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.h, строка 22 · prototype

```
STileLayerItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-26642"></a>

## STileLayerItem::BeginEditingName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.h, строка 26 · prototype

```
void STileLayerItem::BeginEditingName()
```

[Разбор связанной реализации](symbols-0027.md#sym-26634)

<a id="sym-26643"></a>

## STileLayerItem::GetMyLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.h, строка 31 · function

```
UPaperTileLayer * STileLayerItem::GetMyLayer() const
```

Возвращает результат индексирования MyMap->TileLayers значением MyIndex. Проверка допустимости индекса внутри оператора [] зависит от типа MyMap->TileLayers.

AST · строки 31–31

```
31 Возвращает MyMap->TileLayers[MyIndex]
```

<a id="sym-26644"></a>

## STileLayerItem::GetLayerDisplayName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.h, строка 41 · prototype

```
FText STileLayerItem::GetLayerDisplayName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26635)

<a id="sym-26645"></a>

## STileLayerItem::OnLayerNameCommitted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.h, строка 42 · prototype

```
void STileLayerItem::OnLayerNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0027.md#sym-26636)

<a id="sym-26646"></a>

## STileLayerItem::GetVisibilityBrushForLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.h, строка 44 · prototype

```
const FSlateBrush * STileLayerItem::GetVisibilityBrushForLayer() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26638)

<a id="sym-26647"></a>

## STileLayerItem::GetForegroundColorForVisibilityButton

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.h, строка 45 · prototype

```
FSlateColor STileLayerItem::GetForegroundColorForVisibilityButton() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26639)

<a id="sym-26648"></a>

## STileLayerItem::OnToggleVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerItem.h, строка 46 · prototype

```
FReply STileLayerItem::OnToggleVisibility()
```

[Разбор связанной реализации](symbols-0027.md#sym-26637)

<a id="sym-26649"></a>

## FLayerTextFactory::FLayerTextFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 36 · function

```
FLayerTextFactory::FLayerTextFactory()
```

AST · строки 36–39

```
37 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
38 Пустое тело функции.
```

<a id="sym-26650"></a>

## FLayerTextFactory::CanCreateClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 42 · function

```
bool FLayerTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 42–46

```
45 Возвращает ObjectClass->IsChildOf(UPaperTileLayer::StaticClass())
```

<a id="sym-26651"></a>

## FLayerTextFactory::ProcessConstructedObject

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 48 · function

```
void FLayerTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 48–51

```
50 Вызывает CreatedLayers.Add(CastChecked<UPaperTileLayer>(NewObject))
```

<a id="sym-26652"></a>

## STileLayerList::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 58 · function

```
void STileLayerList::Construct(const FArguments & InArgs,UPaperTileMap * InTileMap,FNotifyHook * InNotifyHook,TSharedPtr<class FUICommandList> InParentCommandList)
```

AST · строки 58–196

```
60 Записывает в OnSelectedLayerChanged значение InArgs._OnSelectedLayerChanged
61 Записывает в TileMapPtr значение InTileMap
62 Записывает в NotifyHook значение InNotifyHook
64 Вызывает FTileMapEditorCommands::Register()
65 Вызывает FGenericCommands::Register()
66 Объявляет — const FTileMapEditorCommands& TileMapCommands = FTileMapEditorCommands::Get();
67 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
69 Записывает в CommandList значение MakeShareable(new FUICommandList)
70 Вызывает InParentCommandList->Append(CommandList.ToSharedRef())
72 Вызывает CommandList->MapAction( TileMapCommands.AddNewLayerAbove, FExecuteAction::CreateSP(this, &STileLayerList::AddNewLayerAbove))
76 Вызывает CommandList->MapAction( TileMapCommands.AddNewLayerBelow, FExecuteAction::CreateSP(this, &STileLayerList::AddNewLayerBelow))
80 Вызывает CommandList->MapAction( GenericCommands.Cut, FExecuteAction::CreateSP(this, &STileLayerList::CutLayer), FCanExecuteAction::CreateSP(this, &STileLayerList::CanExecuteActionNeedingSelectedLayer))
85 Вызывает CommandList->MapAction( GenericCommands.Copy, FExecuteAction::CreateSP(this, &STileLayerList::CopyLayer), FCanExecuteAction::CreateSP(this, &STileLayerList::CanExecuteActionNeedingSelectedLayer))
90 Вызывает CommandList->MapAction( GenericCommands.Paste, FExecuteAction::CreateSP(this, &STileLayerList::PasteLayerAbove), FCanExecuteAction::CreateSP(this, &STileLayerList::CanPasteLayer))
95 Вызывает CommandList->MapAction( GenericCommands.Duplicate, FExecuteAction::CreateSP(this, &STileLayerList::DuplicateLayer), FCanExecuteAction::CreateSP(this, &STileLayerList::CanExecuteActionNeedingSelectedLayer))
100 Вызывает CommandList->MapAction( GenericCommands.Delete, FExecuteAction::CreateSP(this, &STileLayerList::DeleteLayer), FCanExecuteAction::CreateSP(this, &STileLayerList::CanExecuteActionNeedingSelectedLayer))
105 Вызывает CommandList->MapAction( GenericCommands.Rename, FExecuteAction::CreateSP(this, &STileLayerList::RenameLayer), FCanExecuteAction::CreateSP(this, &STileLayerList::CanExecuteActionNeedingSelectedLayer))
110 Вызывает CommandList->MapAction( TileMapCommands.MergeLayerDown, FExecuteAction::CreateSP(this, &STileLayerList::MergeLayerDown), FCanExecuteAction::CreateSP(this, &STileLayerList::CanExecuteActionNeedingLayerBelow))
115 Вызывает CommandList->MapAction( TileMapCommands.MoveLayerUp, FExecuteAction::CreateSP(this, &STileLayerList::MoveLayerUp, /*bForceToTop=*/ false), FCanExecuteAction::CreateSP(this, &STileLayerList::CanExecuteActionNeedingLayerAbove))
120 Вызывает CommandList->MapAction( TileMapCommands.MoveLayerDown, FExecuteAction::CreateSP(this, &STileLayerList::MoveLayerDown, /*bForceToBottom=*/ false), FCanExecuteAction::CreateSP(this, &STileLayerList::CanExecuteActionNeedingLayerBelow))
125 Вызывает CommandList->MapAction( TileMapCommands.MoveLayerToTop, FExecuteAction::CreateSP(this, &STileLayerList::MoveLayerUp, /*bForceToTop=*/ true), FCanExecuteAction::CreateSP(this, &STileLayerList::CanExecuteActionNeedingLayerAbove))
130 Вызывает CommandList->MapAction( TileMapCommands.MoveLayerToBottom, FExecuteAction::CreateSP(this, &STileLayerList::MoveLayerDown, /*bForceToBottom=*/ true), FCanExecuteAction::CreateSP(this, &STileLayerList::CanExecuteActionNeedingLayerBelow))
135 Вызывает CommandList->MapAction( TileMapCommands.SelectLayerAbove, FExecuteAction::CreateSP(this, &STileLayerList::SelectLayerAbove, /*bTopmost=*/ false))
139 Вызывает CommandList->MapAction( TileMapCommands.SelectLayerBelow, FExecuteAction::CreateSP(this, &STileLayerList::SelectLayerBelow, /*bBottommost=*/ false))
144 Объявляет — FToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization("TileLayerBrowserToolbar"), TSharedPtr<FExtender>(), /*InForceSmallIcons=*/ true);
145 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
147 Вызывает ToolbarBuilder.AddToolBarButton(TileMapCommands.AddNewLayerAbove)
148 Вызывает ToolbarBuilder.AddToolBarButton(TileMapCommands.MoveLayerUp)
149 Вызывает ToolbarBuilder.AddToolBarButton(TileMapCommands.MoveLayerDown)
151 Объявляет — FSlateIcon DuplicateIcon(FPaperStyle::GetStyleSetName(), "TileMapEditor.DuplicateLayer");
152 Вызывает ToolbarBuilder.AddToolBarButton(GenericCommands.Duplicate, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DuplicateIcon)
154 Объявляет — FSlateIcon DeleteIcon(FPaperStyle::GetStyleSetName(), "TileMapEditor.DeleteLayer");
155 Вызывает ToolbarBuilder.AddToolBarButton(GenericCommands.Delete, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DeleteIcon)
157 Объявляет — TSharedRef<SWidget> Toolbar = ToolbarBuilder.MakeWidget();
159 Записывает в ListViewWidget значение SNew(SPaperLayerListView) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) .ListItemsSource(&MirrorList) .OnSelectionChanged(this, &STileLayerList::OnSelectionChanged) .OnGenerateRow(this, &STileLayerList::OnGenerateLayerListRow) .OnContextMenuOpening(this, &STileLayerList::OnConstructContextMenu)
167 Вызывает RefreshMirrorList()
170 Вызывает InTileMap->ValidateSelectedLayerIndex()
171 Если (InTileMap->TileLayers.IsValidIndex(InTileMap->SelectedLayerIndex))
173   Объявляет — UPaperTileLayer* SelectedLayer = InTileMap->TileLayers[InTileMap->SelectedLayerIndex];
174   Вызывает SetSelectedLayer(SelectedLayer)
177 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SBox) .HeightOverride(115.0f) [ ListViewWidget.ToSharedRef() ] ] +SVerticalBox::Slot() .AutoHeight() [ Toolbar ] ]
195 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-26653"></a>

## STileLayerList::OnGenerateLayerListRow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 198 · function

```
TSharedRef<ITableRow> STileLayerList::OnGenerateLayerListRow(FMirrorEntry Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 198–209

```
200 Операция — typedef STableRow<FMirrorEntry> RowType;
202 Объявляет — TSharedRef<RowType> NewRow = SNew(RowType, OwnerTable) .Style(&FPaperStyle::Get()->GetWidgetStyle<FTableRowStyle>("TileMapEditor.LayerBrowser.TableViewRow"));
205 Объявляет — FIsSelected IsSelectedDelegate = FIsSelected::CreateSP(NewRow, &RowType::IsSelectedExclusively);
206 Вызывает NewRow->SetContent(SNew(STileLayerItem, *Item, TileMapPtr.Get(), IsSelectedDelegate))
208 Возвращает NewRow
```

<a id="sym-26654"></a>

## STileLayerList::GetSelectedLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 211 · function

```
UPaperTileLayer * STileLayerList::GetSelectedLayer() const
```

AST · строки 211–227

```
213 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
215   Если (ListViewWidget->GetNumItemsSelected() > 0)
217     Объявляет — FMirrorEntry SelectedItem = ListViewWidget->GetSelectedItems()[0];
218     Объявляет — const int32 SelectedIndex = *SelectedItem;
219     Если (TileMap->TileLayers.IsValidIndex(SelectedIndex))
221       Возвращает TileMap->TileLayers[SelectedIndex]
226 Возвращает nullptr
```

<a id="sym-26655"></a>

## STileLayerList::GenerateDuplicatedLayerName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 229 · function

```
FText STileLayerList::GenerateDuplicatedLayerName(const FString & InputNameRaw,UPaperTileMap * TileMap)
```

AST · строки 229–294

```
232 Объявляет — bool bFoundName = false;
233 Объявляет — TSet<FString> ExistingNames;
234 Перебор — for (UPaperTileLayer* ExistingLayer : TileMap->TileLayers)
236   Объявляет — const FString LayerName = ExistingLayer->LayerName.ToString();
237   Вызывает ExistingNames.Add(LayerName)
239   Если (LayerName == InputNameRaw)
241     Записывает в bFoundName значение true
246 Если (!bFoundName)
248   Возвращает FText::FromString(InputNameRaw)
251 Объявляет — FString BaseName = InputNameRaw;
252 Объявляет — int32 TestIndex = 0;
253 Объявляет — bool bAddNumber = false;
256 Объявляет — int32 SpaceIndex;
257 Если (InputNameRaw.FindLastChar(' ', /*out*/ SpaceIndex))
259   Объявляет — FString PossibleDuplicationSuffix = InputNameRaw.Mid(SpaceIndex + 1);
261   Если (PossibleDuplicationSuffix == TEXT("copy"))
263     Записывает в bAddNumber значение true
264     Записывает в BaseName значение InputNameRaw.Left(SpaceIndex)
265     Записывает в TestIndex значение 2
267   Иначе
269     Объявляет — int32 ExistingIndex = FCString::Atoi(*PossibleDuplicationSuffix);
271     Объявляет — const FString TestSuffix = FString::Printf(TEXT(" copy %d"), ExistingIndex);
273     Если (InputNameRaw.EndsWith(TestSuffix))
275       Записывает в bAddNumber значение true
276       Записывает в BaseName значение InputNameRaw.Left(InputNameRaw.Len() - TestSuffix.Len())
277       Записывает в TestIndex значение ExistingIndex + 1
283 Объявляет — FString TestLayerName = BaseName + TEXT(" copy");
285 Если (bAddNumber || ExistingNames.Contains(TestLayerName))
287   Тело цикла — do
289     Записывает в TestLayerName значение FString::Printf(TEXT("%s copy %d"), *BaseName, TestIndex++)
287   Условие продолжения — (ExistingNames.Contains(TestLayerName))
293 Возвращает FText::FromString(TestLayerName)
```

<a id="sym-26656"></a>

## STileLayerList::AddLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 296 · function

```
UPaperTileLayer * STileLayerList::AddLayer(int32 InsertionIndex)
```

AST · строки 296–315

```
298 Объявляет — UPaperTileLayer* NewLayer = nullptr;
300 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
302   Объявляет — const FScopedTransaction Transaction(LOCTEXT("TileMapAddLayerTransaction", "Add New Layer"));
303   Вызывает TileMap->SetFlags(RF_Transactional)
304   Вызывает TileMap->Modify()
306   Записывает в NewLayer значение TileMap->AddNewLayer(InsertionIndex)
308   Вызывает PostEditNotfications()
311   Вызывает SetSelectedLayer(NewLayer)
314 Возвращает NewLayer
```

<a id="sym-26657"></a>

## STileLayerList::ChangeLayerOrdering

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 317 · function

```
void STileLayerList::ChangeLayerOrdering(int32 OldIndex,int32 NewIndex)
```

AST · строки 317–340

```
319 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
321   Если (TileMap->TileLayers.IsValidIndex(OldIndex) && TileMap->TileLayers.IsValidIndex(NewIndex))
323     Объявляет — const FScopedTransaction Transaction(LOCTEXT("TileMapReorderLayerTransaction", "Reorder Layer"));
324     Вызывает TileMap->SetFlags(RF_Transactional)
325     Вызывает TileMap->Modify()
327     Объявляет — UPaperTileLayer* LayerToMove = TileMap->TileLayers[OldIndex];
328     Вызывает TileMap->TileLayers.RemoveAt(OldIndex)
329     Вызывает TileMap->TileLayers.Insert(LayerToMove, NewIndex)
331     Если (TileMap->SelectedLayerIndex == OldIndex)
333       Записывает в TileMap->SelectedLayerIndex значение NewIndex
334       Вызывает SetSelectedLayer(LayerToMove)
337     Вызывает PostEditNotfications()
```

<a id="sym-26658"></a>

## STileLayerList::AddNewLayerAbove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 342 · function

```
void STileLayerList::AddNewLayerAbove()
```

AST · строки 342–345

```
344 Вызывает AddLayer(GetSelectionIndex())
```

<a id="sym-26659"></a>

## STileLayerList::AddNewLayerBelow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 347 · function

```
void STileLayerList::AddNewLayerBelow()
```

AST · строки 347–350

```
349 Вызывает AddLayer(GetSelectionIndex() + 1)
```

<a id="sym-26660"></a>

## STileLayerList::GetSelectionIndex

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 352 · function

```
int32 STileLayerList::GetSelectionIndex() const
```

AST · строки 352–369

```
354 Объявляет — int32 SelectionIndex = INDEX_NONE;
356 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
358   Если (UPaperTileLayer* SelectedLayer = GetSelectedLayer())
360     Вызывает TileMap->TileLayers.Find(SelectedLayer, /*out*/ SelectionIndex)
362   Иначе
364     Записывает в SelectionIndex значение TileMap->TileLayers.Num() - 1
368 Возвращает SelectionIndex
```

<a id="sym-26661"></a>

## STileLayerList::DeleteSelectedLayerWithNoTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 371 · function

```
void STileLayerList::DeleteSelectedLayerWithNoTransaction()
```

AST · строки 371–390

```
373 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
375   Объявляет — const int32 DeleteIndex = GetSelectionIndex();
376   Если (DeleteIndex != INDEX_NONE)
378     Вызывает TileMap->TileLayers.RemoveAt(DeleteIndex)
380     Вызывает PostEditNotfications()
383     Объявляет — const int32 NewSelectionIndex = FMath::Min<int32>(DeleteIndex, TileMap->TileLayers.Num() - 1);
384     Если (TileMap->TileLayers.IsValidIndex(NewSelectionIndex))
386       Вызывает SetSelectedLayer(TileMap->TileLayers[NewSelectionIndex])
```

<a id="sym-26662"></a>

## STileLayerList::DeleteLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 392 · function

```
void STileLayerList::DeleteLayer()
```

AST · строки 392–402

```
394 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
396   Объявляет — const FScopedTransaction Transaction(LOCTEXT("TileMapDeleteLayerTransaction", "Delete Layer"));
397   Вызывает TileMap->SetFlags(RF_Transactional)
398   Вызывает TileMap->Modify()
400   Вызывает DeleteSelectedLayerWithNoTransaction()
```

<a id="sym-26663"></a>

## STileLayerList::RenameLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 404 · function

```
void STileLayerList::RenameLayer()
```

AST · строки 404–423

```
406 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
408   Объявляет — const int32 RenameIndex = GetSelectionIndex();
409   Если (MirrorList.IsValidIndex(RenameIndex))
411     Объявляет — TSharedPtr<ITableRow> LayerRowWidget = ListViewWidget->WidgetFromItem(MirrorList[RenameIndex]);
412     Если (LayerRowWidget.IsValid())
414       Объявляет — TSharedPtr<SWidget> RowContent = LayerRowWidget->GetContent();
415       Если (RowContent.IsValid())
417         Объявляет — TSharedPtr<STileLayerItem> LayerWidget = StaticCastSharedPtr<STileLayerItem>(RowContent);
418         Вызывает LayerWidget->BeginEditingName()
```

<a id="sym-26664"></a>

## STileLayerList::DuplicateLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 426 · function

```
void STileLayerList::DuplicateLayer()
```

AST · строки 426–447

```
428 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
430   Объявляет — const int32 DuplicateIndex = GetSelectionIndex();
431   Если (DuplicateIndex != INDEX_NONE)
433     Объявляет — const FScopedTransaction Transaction(LOCTEXT("TileMapDuplicateLayerTransaction", "Duplicate Layer"));
434     Вызывает TileMap->SetFlags(RF_Transactional)
435     Вызывает TileMap->Modify()
437     Объявляет — UPaperTileLayer* NewLayer = DuplicateObject<UPaperTileLayer>(TileMap->TileLayers[DuplicateIndex], TileMap);
438     Вызывает TileMap->TileLayers.Insert(NewLayer, DuplicateIndex)
439     Записывает в NewLayer->LayerName значение GenerateDuplicatedLayerName(NewLayer->LayerName.ToString(), TileMap)
441     Вызывает PostEditNotfications()
444     Вызывает SetSelectedLayer(NewLayer)
```

<a id="sym-26665"></a>

## STileLayerList::MergeLayerDown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 449 · function

```
void STileLayerList::MergeLayerDown()
```

AST · строки 449–487

```
451 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
453   Объявляет — const int32 SourceIndex = GetSelectionIndex();
454   Объявляет — const int32 TargetIndex = SourceIndex + 1;
455   Если ((SourceIndex != INDEX_NONE) && (TargetIndex != INDEX_NONE))
457     Объявляет — const FScopedTransaction Transaction(LOCTEXT("TileMapMergeLayerDownTransaction", "Merge Layer Down"));
458     Вызывает TileMap->SetFlags(RF_Transactional)
459     Вызывает TileMap->Modify()
461     Объявляет — UPaperTileLayer* SourceLayer = TileMap->TileLayers[SourceIndex];
462     Объявляет — UPaperTileLayer* TargetLayer = TileMap->TileLayers[TargetIndex];
464     Вызывает TargetLayer->SetFlags(RF_Transactional)
465     Вызывает TargetLayer->Modify()
468     Цикл — for (int32 Y = 0; Y < SourceLayer->GetLayerHeight(); ++Y)
470       Цикл — for (int32 X = 0; X < SourceLayer->GetLayerWidth(); ++X)
472         Объявляет — FPaperTileInfo TileInfo = SourceLayer->GetCell(X, Y);
473         Если (TileInfo.IsValid())
475           Вызывает TargetLayer->SetCell(X, Y, TileInfo)
481     Вызывает TileMap->TileLayers.RemoveAt(SourceIndex)
484     Вызывает PostEditNotfications()
```

<a id="sym-26666"></a>

## STileLayerList::MoveLayerUp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 489 · function

```
void STileLayerList::MoveLayerUp(bool bForceToTop)
```

AST · строки 489–494

```
491 Объявляет — const int32 SelectedIndex = GetSelectionIndex();
492 Объявляет — const int32 NewIndex = bForceToTop ? 0 : (SelectedIndex - 1);
493 Вызывает ChangeLayerOrdering(SelectedIndex, NewIndex)
```

<a id="sym-26667"></a>

## STileLayerList::MoveLayerDown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 496 · function

```
void STileLayerList::MoveLayerDown(bool bForceToBottom)
```

AST · строки 496–501

```
498 Объявляет — const int32 SelectedIndex = GetSelectionIndex();
499 Объявляет — const int32 NewIndex = bForceToBottom ? (GetNumLayers() - 1) : (SelectedIndex + 1);
500 Вызывает ChangeLayerOrdering(SelectedIndex, NewIndex)
```

<a id="sym-26668"></a>

## STileLayerList::SelectLayerAbove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 503 · function

```
void STileLayerList::SelectLayerAbove(bool bTopmost)
```

AST · строки 503–509

```
505 Объявляет — const int32 SelectedIndex = GetSelectionIndex();
506 Объявляет — const int32 NumLayers = GetNumLayers();
507 Объявляет — const int32 NewIndex = bTopmost ? 0 : ((NumLayers + SelectedIndex - 1) % NumLayers);
508 Вызывает SetSelectedLayerIndex(NewIndex)
```

<a id="sym-26669"></a>

## STileLayerList::SelectLayerBelow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 511 · function

```
void STileLayerList::SelectLayerBelow(bool bBottommost)
```

AST · строки 511–517

```
513 Объявляет — const int32 SelectedIndex = GetSelectionIndex();
514 Объявляет — const int32 NumLayers = GetNumLayers();
515 Объявляет — const int32 NewIndex = bBottommost ? (NumLayers - 1) : ((SelectedIndex + 1) % NumLayers);
516 Вызывает SetSelectedLayerIndex(NewIndex)
```

<a id="sym-26670"></a>

## STileLayerList::CutLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 519 · function

```
void STileLayerList::CutLayer()
```

AST · строки 519–531

```
521 Вызывает CopyLayer()
523 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
525   Объявляет — const FScopedTransaction Transaction(LOCTEXT("TileMapCutLayerTransaction", "Cut Layer"));
526   Вызывает TileMap->SetFlags(RF_Transactional)
527   Вызывает TileMap->Modify()
529   Вызывает DeleteSelectedLayerWithNoTransaction()
```

<a id="sym-26671"></a>

## STileLayerList::CopyLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 533 · function

```
void STileLayerList::CopyLayer()
```

AST · строки 533–544

```
535 Если (UPaperTileLayer* SelectedLayer = GetSelectedLayer())
537   Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
538   Объявляет — FStringOutputDevice ExportArchive;
539   Объявляет — const FExportObjectInnerContext Context;
540   Вызывает UExporter::ExportToOutputDevice(&Context, SelectedLayer, nullptr, ExportArchive, TEXT("copy"), 0, PPF_Copy, false, nullptr)
542   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportArchive)
```

<a id="sym-26672"></a>

## STileLayerList::PasteLayerAbove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 546 · function

```
void STileLayerList::PasteLayerAbove()
```

AST · строки 546–573

```
548 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
550   Объявляет — FString ClipboardContent;
551   Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
553   Если (!ClipboardContent.IsEmpty())
555     Объявляет — const FScopedTransaction Transaction(LOCTEXT("TileMapPasteLayerTransaction", "Paste Layer"));
556     Вызывает TileMap->SetFlags(RF_Transactional)
557     Вызывает TileMap->Modify()
560     Объявляет — FLayerTextFactory Factory;
561     Вызывает Factory.ProcessBuffer(TileMap, RF_Transactional, ClipboardContent)
564     Перебор — for (UPaperTileLayer* NewLayer : Factory.CreatedLayers)
566       Записывает в NewLayer->LayerName значение GenerateDuplicatedLayerName(NewLayer->LayerName.ToString(), TileMap)
567       Вызывает TileMap->AddExistingLayer(NewLayer, GetSelectionIndex())
568       Вызывает PostEditNotfications()
569       Вызывает SetSelectedLayer(NewLayer)
```

<a id="sym-26673"></a>

## STileLayerList::CanPasteLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 575 · function

```
bool STileLayerList::CanPasteLayer() const
```

AST · строки 575–581

```
577 Объявляет — FString ClipboardContent;
578 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
580 Возвращает !ClipboardContent.IsEmpty()
```

<a id="sym-26674"></a>

## STileLayerList::SetSelectedLayerIndex

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 583 · function

```
void STileLayerList::SetSelectedLayerIndex(int32 NewIndex)
```

AST · строки 583–593

```
585 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
587   Если (TileMap->TileLayers.IsValidIndex(NewIndex))
589     Вызывает SetSelectedLayer(TileMap->TileLayers[NewIndex])
590     Вызывает PostEditNotfications()
```

<a id="sym-26675"></a>

## STileLayerList::GetNumLayers

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 595 · function

```
int32 STileLayerList::GetNumLayers() const
```

AST · строки 595–602

```
597 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
599   Возвращает TileMap->TileLayers.Num()
601 Возвращает 0
```

<a id="sym-26676"></a>

## STileLayerList::CanExecuteActionNeedingLayerAbove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 604 · function

```
bool STileLayerList::CanExecuteActionNeedingLayerAbove() const
```

AST · строки 604–607

```
606 Возвращает GetSelectionIndex() > 0
```

<a id="sym-26677"></a>

## STileLayerList::CanExecuteActionNeedingLayerBelow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 609 · function

```
bool STileLayerList::CanExecuteActionNeedingLayerBelow() const
```

AST · строки 609–613

```
611 Объявляет — const int32 SelectedLayer = GetSelectionIndex();
612 Возвращает (SelectedLayer != INDEX_NONE) && (SelectedLayer + 1 < GetNumLayers())
```

<a id="sym-26678"></a>

## STileLayerList::CanExecuteActionNeedingSelectedLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 615 · function

```
bool STileLayerList::CanExecuteActionNeedingSelectedLayer() const
```

AST · строки 615–618

```
617 Возвращает GetSelectionIndex() != INDEX_NONE
```

<a id="sym-26679"></a>

## STileLayerList::SetSelectedLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 620 · function

```
void STileLayerList::SetSelectedLayer(UPaperTileLayer * SelectedLayer)
```

AST · строки 620–633

```
622 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
624   Объявляет — int32 NewIndex;
625   Если (TileMap->TileLayers.Find(SelectedLayer, /*out*/ NewIndex))
627     Если (MirrorList.IsValidIndex(NewIndex))
629       Вызывает ListViewWidget->SetSelection(MirrorList[NewIndex])
```

<a id="sym-26680"></a>

## STileLayerList::OnSelectionChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 635 · function

```
void STileLayerList::OnSelectionChanged(FMirrorEntry ItemChangingState,ESelectInfo::Type SelectInfo)
```

AST · строки 635–643

```
637 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
639   Записывает в TileMap->SelectedLayerIndex значение GetSelectionIndex()
641   Вызывает PostEditNotfications()
```

<a id="sym-26681"></a>

## STileLayerList::OnConstructContextMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 645 · function

```
TSharedPtr<SWidget> STileLayerList::OnConstructContextMenu()
```

AST · строки 645–680

```
647 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
648 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
650 Объявляет — const FTileMapEditorCommands& TileMapCommands = FTileMapEditorCommands::Get();
651 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
653 Объявляет — FSlateIcon DummyIcon(NAME_None, NAME_None);
655 Вызывает MenuBuilder.BeginSection("BasicOperations", LOCTEXT("BasicOperationsHeader", "Layer actions"))
657 Вызывает MenuBuilder.AddMenuEntry(GenericCommands.Cut, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
658 Вызывает MenuBuilder.AddMenuEntry(GenericCommands.Copy, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
659 Вызывает MenuBuilder.AddMenuEntry(GenericCommands.Paste, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
660 Вызывает MenuBuilder.AddMenuEntry(GenericCommands.Duplicate, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
661 Вызывает MenuBuilder.AddMenuEntry(GenericCommands.Delete, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
662 Вызывает MenuBuilder.AddMenuEntry(GenericCommands.Rename, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
663 Вызывает MenuBuilder.AddMenuEntry(TileMapCommands.MergeLayerDown, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
664 Вызывает MenuBuilder.AddMenuSeparator()
665 Вызывает MenuBuilder.AddMenuEntry(TileMapCommands.SelectLayerAbove, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
666 Вызывает MenuBuilder.AddMenuEntry(TileMapCommands.SelectLayerBelow, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
668 Вызывает MenuBuilder.EndSection()
670 Вызывает MenuBuilder.BeginSection("OrderingOperations", LOCTEXT("OrderingOperationsHeader", "Order actions"))
672 Вызывает MenuBuilder.AddMenuEntry(TileMapCommands.MoveLayerToTop, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
673 Вызывает MenuBuilder.AddMenuEntry(TileMapCommands.MoveLayerUp, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
674 Вызывает MenuBuilder.AddMenuEntry(TileMapCommands.MoveLayerDown, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
675 Вызывает MenuBuilder.AddMenuEntry(TileMapCommands.MoveLayerToBottom, NAME_None, TAttribute<FText>(), TAttribute<FText>(), DummyIcon)
677 Вызывает MenuBuilder.EndSection()
679 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-26682"></a>

## STileLayerList::PostEditNotfications

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 682 · function

```
void STileLayerList::PostEditNotfications()
```

AST · строки 682–699

```
684 Вызывает RefreshMirrorList()
686 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
688   Вызывает TileMap->PostEditChange()
691 Если (NotifyHook != nullptr)
693   Объявляет — FProperty* TileMapProperty = FindFieldChecked<FProperty>(UPaperTileMapComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UPaperTileMapComponent, TileMap));
694   Вызывает NotifyHook->NotifyPreChange(TileMapProperty)
695   Вызывает NotifyHook->NotifyPostChange(FPropertyChangedEvent(TileMapProperty), TileMapProperty)
698 Вызывает OnSelectedLayerChanged.Execute()
```

<a id="sym-26683"></a>

## STileLayerList::RefreshMirrorList

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 701 · function

```
void STileLayerList::RefreshMirrorList()
```

AST · строки 701–726

```
703 Если (UPaperTileMap* TileMap = TileMapPtr.Get())
705   Объявляет — const int32 NumEntriesToAdd = TileMap->TileLayers.Num() - MirrorList.Num();
706   Если (NumEntriesToAdd < 0)
708     Вызывает MirrorList.RemoveAt(TileMap->TileLayers.Num(), -NumEntriesToAdd)
710   Иначе
710     Если (NumEntriesToAdd > 0)
712       Цикл — for (int32 Count = 0; Count < NumEntriesToAdd; ++Count)
714         Объявляет — TSharedPtr<int32> NewEntry = MakeShareable(new int32);
715         Записывает в *NewEntry значение MirrorList.Num()
716         Вызывает MirrorList.Add(NewEntry)
720 Иначе
722   Вызывает MirrorList.Empty()
725 Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-26684"></a>

## STileLayerList::PostUndo

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 728 · function

```
void STileLayerList::PostUndo(bool bSuccess)
```

Передаёт управление RefreshMirrorList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 728–731

```
730 Вызывает RefreshMirrorList()
```

<a id="sym-26685"></a>

## STileLayerList::PostRedo

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 733 · function

```
void STileLayerList::PostRedo(bool bSuccess)
```

Передаёт управление RefreshMirrorList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 733–736

```
735 Вызывает RefreshMirrorList()
```

<a id="sym-26686"></a>

## STileLayerList::~STileLayerList

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.cpp, строка 738 · function

```
STileLayerList::~STileLayerList()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-26687"></a>

## STileLayerList::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 23 · function

```
STileLayerList::SLATE_BEGIN_ARGS(STileLayerList)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-26688"></a>

## STileLayerList::SLATE_EVENT

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 24 · prototype

```
STileLayerList::SLATE_EVENT(FSimpleDelegate,OnSelectedLayerChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-26689"></a>

## STileLayerList::PostUndo

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 30 · prototype

```
void STileLayerList::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0027.md#sym-26684)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-26690"></a>

## STileLayerList::PostRedo

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 31 · prototype

```
void STileLayerList::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0027.md#sym-26685)

<a id="sym-26691"></a>

## STileLayerList::~STileLayerList

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 34 · prototype

```
STileLayerList::~STileLayerList()
```

[Разбор связанной реализации](symbols-0027.md#sym-26686)

<a id="sym-26692"></a>

## STileLayerList::OnGenerateLayerListRow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 48 · prototype

```
TSharedRef<ITableRow> STileLayerList::OnGenerateLayerListRow(FMirrorEntry Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0027.md#sym-26653)

<a id="sym-26693"></a>

## STileLayerList::GetSelectedLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 50 · prototype

```
class:UPaperTileLayer * STileLayerList::GetSelectedLayer() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26654)

<a id="sym-26694"></a>

## STileLayerList::GetSelectionIndex

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 53 · prototype

```
int32 STileLayerList::GetSelectionIndex() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26660)

Комментарий исходника

```
Returns the selected index if anything is selected, or the top item otherwise (only returns INDEX_NONE if there are no layers)
```

<a id="sym-26695"></a>

## STileLayerList::GenerateDuplicatedLayerName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 55 · prototype

```
FText STileLayerList::GenerateDuplicatedLayerName(const FString & InputNameRaw,UPaperTileMap * TileMap)
```

[Разбор связанной реализации](symbols-0027.md#sym-26655)

<a id="sym-26696"></a>

## STileLayerList::AddLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 57 · prototype

```
class:UPaperTileLayer * STileLayerList::AddLayer(int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0027.md#sym-26656)

<a id="sym-26697"></a>

## STileLayerList::ChangeLayerOrdering

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 60 · prototype

```
void STileLayerList::ChangeLayerOrdering(int32 OldIndex,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0027.md#sym-26657)

Комментарий исходника

```
Moves a layer from OldIndex to NewIndex if both are valid, otherwise it does nothing silently
```

<a id="sym-26698"></a>

## STileLayerList::AddNewLayerAbove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 62 · prototype

```
void STileLayerList::AddNewLayerAbove()
```

[Разбор связанной реализации](symbols-0027.md#sym-26658)

<a id="sym-26699"></a>

## STileLayerList::AddNewLayerBelow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 63 · prototype

```
void STileLayerList::AddNewLayerBelow()
```

[Разбор связанной реализации](symbols-0027.md#sym-26659)

<a id="sym-26700"></a>

## STileLayerList::CutLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 65 · prototype

```
void STileLayerList::CutLayer()
```

[Разбор связанной реализации](symbols-0027.md#sym-26670)

<a id="sym-26701"></a>

## STileLayerList::CopyLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 66 · prototype

```
void STileLayerList::CopyLayer()
```

[Разбор связанной реализации](symbols-0027.md#sym-26671)

<a id="sym-26702"></a>

## STileLayerList::PasteLayerAbove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 67 · prototype

```
void STileLayerList::PasteLayerAbove()
```

[Разбор связанной реализации](symbols-0027.md#sym-26672)

<a id="sym-26703"></a>

## STileLayerList::CanPasteLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 68 · prototype

```
bool STileLayerList::CanPasteLayer() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26673)

<a id="sym-26704"></a>

## STileLayerList::DuplicateLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 70 · prototype

```
void STileLayerList::DuplicateLayer()
```

[Разбор связанной реализации](symbols-0027.md#sym-26664)

<a id="sym-26705"></a>

## STileLayerList::DeleteLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 71 · prototype

```
void STileLayerList::DeleteLayer()
```

[Разбор связанной реализации](symbols-0027.md#sym-26662)

<a id="sym-26706"></a>

## STileLayerList::RenameLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 72 · prototype

```
void STileLayerList::RenameLayer()
```

[Разбор связанной реализации](symbols-0027.md#sym-26663)

<a id="sym-26707"></a>

## STileLayerList::DeleteSelectedLayerWithNoTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 74 · prototype

```
void STileLayerList::DeleteSelectedLayerWithNoTransaction()
```

[Разбор связанной реализации](symbols-0027.md#sym-26661)

<a id="sym-26708"></a>

## STileLayerList::MergeLayerDown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 76 · prototype

```
void STileLayerList::MergeLayerDown()
```

[Разбор связанной реализации](symbols-0027.md#sym-26665)

<a id="sym-26709"></a>

## STileLayerList::MoveLayerUp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 77 · prototype

```
void STileLayerList::MoveLayerUp(bool bForceToTop)
```

[Разбор связанной реализации](symbols-0027.md#sym-26666)

<a id="sym-26710"></a>

## STileLayerList::MoveLayerDown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 78 · prototype

```
void STileLayerList::MoveLayerDown(bool bForceToBottom)
```

[Разбор связанной реализации](symbols-0027.md#sym-26667)

<a id="sym-26711"></a>

## STileLayerList::SelectLayerAbove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 79 · prototype

```
void STileLayerList::SelectLayerAbove(bool bTopmost)
```

[Разбор связанной реализации](symbols-0027.md#sym-26668)

<a id="sym-26712"></a>

## STileLayerList::SelectLayerBelow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 80 · prototype

```
void STileLayerList::SelectLayerBelow(bool bBottommost)
```

[Разбор связанной реализации](symbols-0027.md#sym-26669)

<a id="sym-26713"></a>

## STileLayerList::SetSelectedLayerIndex

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 83 · prototype

```
void STileLayerList::SetSelectedLayerIndex(int32 NewIndex)
```

[Разбор связанной реализации](symbols-0027.md#sym-26674)

<a id="sym-26714"></a>

## STileLayerList::GetNumLayers

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 85 · prototype

```
int32 STileLayerList::GetNumLayers() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26675)

<a id="sym-26715"></a>

## STileLayerList::CanExecuteActionNeedingLayerAbove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 86 · prototype

```
bool STileLayerList::CanExecuteActionNeedingLayerAbove() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26676)

<a id="sym-26716"></a>

## STileLayerList::CanExecuteActionNeedingLayerBelow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 87 · prototype

```
bool STileLayerList::CanExecuteActionNeedingLayerBelow() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26677)

<a id="sym-26717"></a>

## STileLayerList::CanExecuteActionNeedingSelectedLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 88 · prototype

```
bool STileLayerList::CanExecuteActionNeedingSelectedLayer() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26678)

<a id="sym-26718"></a>

## STileLayerList::SetSelectedLayer

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 90 · prototype

```
void STileLayerList::SetSelectedLayer(UPaperTileLayer * SelectedLayer)
```

[Разбор связанной реализации](symbols-0027.md#sym-26679)

<a id="sym-26719"></a>

## STileLayerList::OnSelectionChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 92 · prototype

```
void STileLayerList::OnSelectionChanged(FMirrorEntry ItemChangingState,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0027.md#sym-26680)

<a id="sym-26720"></a>

## STileLayerList::OnConstructContextMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 93 · prototype

```
TSharedPtr<SWidget> STileLayerList::OnConstructContextMenu()
```

[Разбор связанной реализации](symbols-0027.md#sym-26681)

<a id="sym-26721"></a>

## STileLayerList::RefreshMirrorList

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 95 · prototype

```
void STileLayerList::RefreshMirrorList()
```

[Разбор связанной реализации](symbols-0027.md#sym-26683)

<a id="sym-26722"></a>

## STileLayerList::PostEditNotfications

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileLayerList.h, строка 98 · prototype

```
void STileLayerList::PostEditNotfications()
```

[Разбор связанной реализации](symbols-0027.md#sym-26682)

Комментарий исходника

```
Called after edits are finished
```

<a id="sym-26723"></a>

## STileMapEditorViewportToolbar::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileMapEditorViewportToolbar.cpp, строка 13 · function

```
void STileMapEditorViewportToolbar::Construct(const FArguments & InArgs,TSharedPtr<class ICommonEditorViewportToolbarInfoProvider> InInfoProvider)
```

AST · строки 13–16

```
15 Вызывает SCommonEditorViewportToolbarBase::Construct(SCommonEditorViewportToolbarBase::FArguments(), InInfoProvider)
```

<a id="sym-26724"></a>

## STileMapEditorViewportToolbar::GenerateShowMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileMapEditorViewportToolbar.cpp, строка 18 · function

```
TSharedRef<SWidget> STileMapEditorViewportToolbar::GenerateShowMenu() const
```

AST · строки 18–43

```
20 Вызывает GetInfoProvider().OnFloatingButtonClicked()
22 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
24 Объявляет — const FTileMapEditorCommands& Commands = FTileMapEditorCommands::Get();
26 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
27 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
29 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.SetShowPivot)
31 Вызывает ShowMenuBuilder.AddMenuSeparator()
33 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.SetShowTileGrid)
34 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.SetShowLayerGrid)
35 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.SetShowTileMapStats)
37 Вызывает ShowMenuBuilder.AddMenuSeparator()
39 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.SetShowCollision)
42 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-26725"></a>

## STileMapEditorViewportToolbar::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileMapEditorViewportToolbar.h, строка 11 · function

```
STileMapEditorViewportToolbar::SLATE_BEGIN_ARGS(STileMapEditorViewportToolbar)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-26726"></a>

## STileMapEditorViewportToolbar::SLATE_END_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileMapEditorViewportToolbar.h, строка 12 · prototype

```
STileMapEditorViewportToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-26727"></a>

## STileMapEditorViewportToolbar::GenerateShowMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/STileMapEditorViewportToolbar.h, строка 17 · prototype

```
TSharedRef<SWidget> STileMapEditorViewportToolbar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26724)

Комментарий исходника

```
SCommonEditorViewportToolbarBase interface
```

<a id="sym-26728"></a>

## UTileMapActorFactory::UTileMapActorFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapActorFactory.cpp, строка 16 · function

```
UTileMapActorFactory::UTileMapActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–21

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в DisplayName значение NSLOCTEXT("Paper2D", "TileMapFactoryDisplayName", "Paper2D Tile Map")
20 Записывает в NewActorClass значение APaperTileMapActor::StaticClass()
```

<a id="sym-26729"></a>

## UTileMapActorFactory::PostSpawnActor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapActorFactory.cpp, строка 23 · function

```
void UTileMapActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 23–48

```
25 Вызывает Super::PostSpawnActor(Asset, NewActor)
27 Объявляет — APaperTileMapActor* TypedActor = CastChecked<APaperTileMapActor>(NewActor);
28 Объявляет — UPaperTileMapComponent* RenderComponent = TypedActor->GetRenderComponent();
29 Вызывает check(RenderComponent)
31 Если (UPaperTileMap* TileMapAsset = Cast<UPaperTileMap>(Asset))
33   Вызывает RenderComponent->UnregisterComponent()
34   Записывает в RenderComponent->TileMap значение TileMapAsset
35   Вызывает RenderComponent->RegisterComponent()
37 Иначе
37   Если (RenderComponent->OwnsTileMap())
39     Вызывает RenderComponent->UnregisterComponent()
41     Объявляет — UPaperTileMap* OwnedTileMap = RenderComponent->TileMap;
42     Вызывает check(OwnedTileMap)
44     Вызывает GetDefault<UPaperImporterSettings>()->ApplySettingsForTileMapInit(OwnedTileMap, Cast<UPaperTileSet>(Asset))
46     Вызывает RenderComponent->RegisterComponent()
```

<a id="sym-26730"></a>

## UTileMapActorFactory::CanCreateActorFrom

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapActorFactory.cpp, строка 50 · function

```
bool UTileMapActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 50–69

```
52 Если (AssetData.IsValid())
54   Объявляет — UClass* AssetClass = AssetData.GetClass();
55   Если ((AssetClass != nullptr) && (AssetClass->IsChildOf(UPaperTileMap::StaticClass()) || AssetClass->IsChildOf(UPaperTileSet::StaticClass())))
57     Возвращает true
59   Иначе
61     Записывает в OutErrorMsg значение NSLOCTEXT("Paper2D", "CanCreateActorFrom_NoTileMap", "No tile map was specified.")
62     Возвращает false
65 Иначе
67   Возвращает true
```

<a id="sym-26731"></a>

## UTileMapAssetImportData::UTileMapAssetImportData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetImportData.cpp, строка 11 · function

```
UTileMapAssetImportData::UTileMapAssetImportData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-26732"></a>

## UTileMapAssetImportData::GetImportDataForTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetImportData.cpp, строка 16 · function

```
UTileMapAssetImportData * UTileMapAssetImportData::GetImportDataForTileMap(UPaperTileMap * TileMap)
```

AST · строки 16–35

```
18 Вызывает check(TileMap)
20 Объявляет — UTileMapAssetImportData* ImportData = Cast<UTileMapAssetImportData>(TileMap->AssetImportData);
21 Если (ImportData == nullptr)
23   Записывает в ImportData значение NewObject<UTileMapAssetImportData>(TileMap, NAME_None, RF_NoFlags/*, TemplateForCreation*/)
26   Если (TileMap->AssetImportData != nullptr)
28     Записывает в ImportData->SourceData значение TileMap->AssetImportData->SourceData
31   Записывает в TileMap->AssetImportData значение ImportData
34 Возвращает ImportData
```

<a id="sym-26733"></a>

## FTileMapAssetTypeActions::FTileMapAssetTypeActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.cpp, строка 14 · function

```
FTileMapAssetTypeActions::FTileMapAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

AST · строки 14–17

```
15 Инициализирует — : MyAssetCategory(InAssetCategory)
16 Пустое тело функции.
```

<a id="sym-26734"></a>

## FTileMapAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.cpp, строка 19 · function

```
FText FTileMapAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "FTileMapAssetTypeActionsName", "Tile Map". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("FTileMapAssetTypeActionsName", "Tile Map")
```

<a id="sym-26735"></a>

## FTileMapAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.cpp, строка 24 · function

```
FColor FTileMapAssetTypeActions::GetTypeColor() const
```

AST · строки 24–27

```
26 Возвращает FColorList::BrightGold
```

<a id="sym-26736"></a>

## FTileMapAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.cpp, строка 29 · function

```
UClass * FTileMapAssetTypeActions::GetSupportedClass() const
```

Возвращает результат UPaperTileMap::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает UPaperTileMap::StaticClass()
```

<a id="sym-26737"></a>

## FTileMapAssetTypeActions::OpenAssetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.cpp, строка 34 · function

```
void FTileMapAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 34–46

```
36 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
38 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
40   Если (UPaperTileMap* TileMap = Cast<UPaperTileMap>(*ObjIt))
42     Объявляет — TSharedRef<FTileMapEditor> NewTileMapEditor(new FTileMapEditor());
43     Вызывает NewTileMapEditor->InitTileMapEditor(Mode, EditWithinLevelEditor, TileMap)
```

<a id="sym-26738"></a>

## FTileMapAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.cpp, строка 48 · function

```
uint32 FTileMapAssetTypeActions::GetCategories()
```

AST · строки 48–51

```
50 Возвращает MyAssetCategory
```

<a id="sym-26739"></a>

## FTileMapAssetTypeActions::FTileMapAssetTypeActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.h, строка 10 · prototype

```
FTileMapAssetTypeActions::FTileMapAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

[Разбор связанной реализации](symbols-0027.md#sym-26733)

<a id="sym-26740"></a>

## FTileMapAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.h, строка 13 · prototype

```
FText FTileMapAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26734)

Комментарий исходника

```
IAssetTypeActions interface
```

<a id="sym-26741"></a>

## FTileMapAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.h, строка 14 · prototype

```
FColor FTileMapAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26735)

<a id="sym-26742"></a>

## FTileMapAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.h, строка 15 · prototype

```
UClass * FTileMapAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26736)

<a id="sym-26743"></a>

## FTileMapAssetTypeActions::OpenAssetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.h, строка 16 · prototype

```
void FTileMapAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0027.md#sym-26737)

<a id="sym-26744"></a>

## FTileMapAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapAssetTypeActions.h, строка 17 · prototype

```
uint32 FTileMapAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0027.md#sym-26738)

<a id="sym-26745"></a>

## FTileMapEdModeToolkit::FTileMapEdModeToolkit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 24 · function

```
FTileMapEdModeToolkit::FTileMapEdModeToolkit(class FEdModeTileMap * InOwningMode)
```

Выполняет присваивание TileMapEditor из InOwningMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в TileMapEditor значение InOwningMode
```

<a id="sym-26746"></a>

## FTileMapEdModeToolkit::GetToolkitFName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 30 · function

```
FName FTileMapEdModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "TileMapToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FName("TileMapToolkit")
```

<a id="sym-26747"></a>

## FTileMapEdModeToolkit::GetBaseToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 35 · function

```
FText FTileMapEdModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "TileMapAppLabel", "Tile Map Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT( "TileMapAppLabel", "Tile Map Editor" )
```

<a id="sym-26748"></a>

## FTileMapEdModeToolkit::GetToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 40 · function

```
FText FTileMapEdModeToolkit::GetToolkitName() const
```

AST · строки 40–47

```
42 Если (CurrentTileSetPtr.IsValid())
44   Возвращает FText::FromString(CurrentTileSetPtr->GetName())
46 Возвращает GetBaseToolkitName()
```

<a id="sym-26749"></a>

## FTileMapEdModeToolkit::GetToolkitToolTipText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 49 · function

```
FText FTileMapEdModeToolkit::GetToolkitToolTipText() const
```

AST · строки 49–56

```
51 Если (CurrentTileSetPtr.IsValid())
53   Возвращает FAssetEditorToolkit::GetToolTipTextForObject(CurrentTileSetPtr.Get())
55 Возвращает GetBaseToolkitName()
```

<a id="sym-26750"></a>

## FTileMapEdModeToolkit::GetEditorMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 58 · function

```
FEdMode * FTileMapEdModeToolkit::GetEditorMode() const
```

AST · строки 58–61

```
60 Возвращает TileMapEditor
```

<a id="sym-26751"></a>

## FTileMapEdModeToolkit::GetInlineContent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 63 · function

```
TSharedPtr<SWidget> FTileMapEdModeToolkit::GetInlineContent() const
```

AST · строки 63–66

```
65 Возвращает MyWidget
```

<a id="sym-26752"></a>

## FTileMapEdModeToolkit::Init

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 68 · function

```
void FTileMapEdModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost)
```

AST · строки 68–183

```
70 Объявляет — const float ContentRefWidth = 140.0f;
72 Вызывает BindCommands()
75 Если (UPaperTileMapComponent* TargetComponent = TileMapEditor->FindSelectedComponent())
77   Если (TargetComponent->TileMap != nullptr)
79     Записывает в CurrentTileSetPtr значение TargetComponent->TileMap->SelectedTileSet.Get()
83 Записывает в TileSetPalette значение SNew(STileSetSelectorViewport, CurrentTileSetPtr.Get(), TileMapEditor)
85 Объявляет — TSharedRef<SWidget> TileSetPaletteWidget = SNew(SOverlay) // The palette widget +SOverlay::Slot() [ SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDrop(this, &FTileMapEdModeToolkit::OnAssetDraggedOver) .OnAssetsDropped(this, &FTileMapEdModeToolkit::OnAssetsDropped) [ TileSetPalette.ToSharedRef() ] ] // The no tile set selected warning text/button +SOverlay::Slot() .Padding(8.0f) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .Visibility(this, &FTileMapEdModeToolkit::GetTileSetPaletteCornerTextVisibility) .OnClicked(this, &FTileMapEdModeToolkit::ClickedOnTileSetPaletteCornerText) .Content() [ SNew(STextBlock) .TextStyle(FPaperStyle::Get(), "TileMapEditor.TileSetPalette.NothingSelectedText") .Text(LOCTEXT("NoTileSetSelected", "Pick a tile set")) .ToolTipText(LOCTEXT("NoTileSetSelectedTooltip", "A tile set must be selected before painting the tile map.\nClick here to select one.")) ] ];
115 Записывает в TileSetAssetReferenceWidget значение SNew(SContentReference) .WidthOverride(ContentRefWidth) .AssetReference(this, &FTileMapEdModeToolkit::GetCurrentTileSet) .OnSetReference(this, &FTileMapEdModeToolkit::OnChangeTileSet) .AllowedClass(UPaperTileSet::StaticClass()) .AllowSelectingNewAsset(true) .AllowClearingReference(false)
124 Записывает в MyWidget значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush( "ToolPanel.GroupBorder" )) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(4.0f) [ BuildToolBar() ] +SVerticalBox::Slot() .FillHeight(1.0f) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("CurrentTileSetAssetToPaintWith", "Active Tile Set")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ TileSetAssetReferenceWidget.ToSharedRef() ] ] +SVerticalBox::Slot() .FillHeight(1.0f) .VAlign(VAlign_Fill) .Padding(4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ TileSetPaletteWidget ] ] ] ]
182 Вызывает FModeToolkit::Init(InitToolkitHost)
```

<a id="sym-26753"></a>

## FTileMapEdModeToolkit::OnAssetsDropped

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 185 · function

```
void FTileMapEdModeToolkit::OnAssetsDropped(const FDragDropEvent &,TArrayView<FAssetData> InAssets)
```

AST · строки 185–188

```
187 Вызывает OnChangeTileSet(InAssets[0].GetAsset())
```

<a id="sym-26754"></a>

## FTileMapEdModeToolkit::OnChangeTileSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 190 · function

```
void FTileMapEdModeToolkit::OnChangeTileSet(UObject * NewAsset)
```

AST · строки 190–212

```
192 Если (UPaperTileSet* NewTileSet = Cast<UPaperTileSet>(NewAsset))
194   Если (CurrentTileSetPtr.Get() != NewTileSet)
196     Записывает в CurrentTileSetPtr значение NewTileSet
197     Если (TileSetPalette.IsValid())
199       Вызывает TileSetPalette->ChangeTileSet(NewTileSet)
203     Если (UPaperTileMapComponent* TargetComponent = TileMapEditor->FindSelectedComponent())
205       Если (TargetComponent->TileMap != nullptr)
207         Записывает в TargetComponent->TileMap->SelectedTileSet значение NewTileSet
```

<a id="sym-26755"></a>

## FTileMapEdModeToolkit::GetCurrentTileSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 214 · function

```
UObject * FTileMapEdModeToolkit::GetCurrentTileSet() const
```

Возвращает результат CurrentTileSetPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает CurrentTileSetPtr.Get()
```

<a id="sym-26756"></a>

## FTileMapEdModeToolkit::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 219 · function

```
void FTileMapEdModeToolkit::BindCommands()
```

AST · строки 219–269

```
221 Вызывает FTileMapEditorCommands::Register()
222 Объявляет — const FTileMapEditorCommands& Commands = FTileMapEditorCommands::Get();
224 Вызывает ToolkitCommands->MapAction( Commands.SelectPaintTool, FExecuteAction::CreateSP(this, &FTileMapEdModeToolkit::OnSelectTool, ETileMapEditorTool::Paintbrush), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTileMapEdModeToolkit::IsToolSelected, ETileMapEditorTool::Paintbrush) )
229 Вызывает ToolkitCommands->MapAction( Commands.SelectEraserTool, FExecuteAction::CreateSP(this, &FTileMapEdModeToolkit::OnSelectTool, ETileMapEditorTool::Eraser), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTileMapEdModeToolkit::IsToolSelected, ETileMapEditorTool::Eraser) )
234 Вызывает ToolkitCommands->MapAction( Commands.SelectFillTool, FExecuteAction::CreateSP(this, &FTileMapEdModeToolkit::OnSelectTool, ETileMapEditorTool::PaintBucket), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTileMapEdModeToolkit::IsToolSelected, ETileMapEditorTool::PaintBucket) )
239 Вызывает ToolkitCommands->MapAction( Commands.SelectEyeDropperTool, FExecuteAction::CreateSP(this, &FTileMapEdModeToolkit::OnSelectTool, ETileMapEditorTool::EyeDropper), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTileMapEdModeToolkit::IsToolSelected, ETileMapEditorTool::EyeDropper), FIsActionButtonVisible::CreateSP(this, &FTileMapEdModeToolkit::IsToolSelected, ETileMapEditorTool::EyeDropper))
245 Вызывает ToolkitCommands->MapAction( Commands.SelectTerrainTool, FExecuteAction::CreateSP(this, &FTileMapEdModeToolkit::OnSelectTool, ETileMapEditorTool::TerrainBrush), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTileMapEdModeToolkit::IsToolSelected, ETileMapEditorTool::TerrainBrush), FIsActionButtonVisible::CreateSP(this, &FTileMapEdModeToolkit::DoesSelectedTileSetHaveTerrains))
253 Вызывает ToolkitCommands->MapAction( Commands.FlipSelectionHorizontally, FExecuteAction::CreateSP(TileMapEditor, &FEdModeTileMap::FlipSelectionHorizontally), FCanExecuteAction::CreateSP(TileMapEditor, &FEdModeTileMap::HasValidSelection))
257 Вызывает ToolkitCommands->MapAction( Commands.FlipSelectionVertically, FExecuteAction::CreateSP(TileMapEditor, &FEdModeTileMap::FlipSelectionVertically), FCanExecuteAction::CreateSP(TileMapEditor, &FEdModeTileMap::HasValidSelection))
261 Вызывает ToolkitCommands->MapAction( Commands.RotateSelectionCW, FExecuteAction::CreateSP(TileMapEditor, &FEdModeTileMap::RotateSelectionCW), FCanExecuteAction::CreateSP(TileMapEditor, &FEdModeTileMap::HasValidSelection))
265 Вызывает ToolkitCommands->MapAction( Commands.RotateSelectionCCW, FExecuteAction::CreateSP(TileMapEditor, &FEdModeTileMap::RotateSelectionCCW), FCanExecuteAction::CreateSP(TileMapEditor, &FEdModeTileMap::HasValidSelection))
```

<a id="sym-26757"></a>

## FTileMapEdModeToolkit::OnSelectTool

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 271 · function

```
void FTileMapEdModeToolkit::OnSelectTool(ETileMapEditorTool::Type NewTool)
```

Передаёт управление TileMapEditor->SetActiveTool с аргументами NewTool. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает TileMapEditor->SetActiveTool(NewTool)
```

<a id="sym-26758"></a>

## FTileMapEdModeToolkit::IsToolSelected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 276 · function

```
bool FTileMapEdModeToolkit::IsToolSelected(ETileMapEditorTool::Type QueryTool) const
```

AST · строки 276–279

```
278 Возвращает (TileMapEditor->GetActiveTool() == QueryTool)
```

<a id="sym-26759"></a>

## FTileMapEdModeToolkit::DoesSelectedTileSetHaveTerrains

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 281 · function

```
bool FTileMapEdModeToolkit::DoesSelectedTileSetHaveTerrains() const
```

AST · строки 281–291

```
283 Если (UPaperTileSet* CurrentTileSet = CurrentTileSetPtr.Get())
285   Возвращает CurrentTileSet->GetNumTerrains() > 0
287 Иначе
289   Возвращает false
```

<a id="sym-26760"></a>

## FTileMapEdModeToolkit::BuildToolBar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 293 · function

```
TSharedRef<SWidget> FTileMapEdModeToolkit::BuildToolBar() const
```

AST · строки 293–350

```
295 Объявляет — const FTileMapEditorCommands& Commands = FTileMapEditorCommands::Get();
297 Объявляет — FToolBarBuilder SelectionFlipToolsToolbar(ToolkitCommands, FMultiBoxCustomization::None, TSharedPtr<FExtender>(), /*bForceSmallIcons=*/ true);
299 Вызывает SelectionFlipToolsToolbar.AddToolBarButton(Commands.FlipSelectionHorizontally, NAME_None, LOCTEXT("FlipHorizontalShortLabel", "|X"))
300 Вызывает SelectionFlipToolsToolbar.AddToolBarButton(Commands.FlipSelectionVertically, NAME_None, LOCTEXT("FlipVerticalShortLabel", "|Y"))
301 Вызывает SelectionFlipToolsToolbar.AddToolBarButton(Commands.RotateSelectionCW, NAME_None, LOCTEXT("RotateClockwiseShortLabel", "CW"))
302 Вызывает SelectionFlipToolsToolbar.AddToolBarButton(Commands.RotateSelectionCCW, NAME_None, LOCTEXT("RotateCounterclockwiseShortLabel", "CCW"))
305 Объявляет — FToolBarBuilder ToolsToolbar(ToolkitCommands, FMultiBoxCustomization::None);
307 Вызывает ToolsToolbar.AddToolBarButton(Commands.SelectEyeDropperTool)
308 Вызывает ToolsToolbar.AddToolBarButton(Commands.SelectPaintTool)
309 Вызывает ToolsToolbar.AddToolBarButton(Commands.SelectEraserTool)
310 Вызывает ToolsToolbar.AddToolBarButton(Commands.SelectFillTool)
311 Вызывает ToolsToolbar.AddToolBarButton(Commands.SelectTerrainTool)
314 Объявляет — FUIAction TerrainTypeDropdownAction;
315 Записывает в TerrainTypeDropdownAction.IsActionVisibleDelegate значение FIsActionButtonVisible::CreateSP(this, &FTileMapEdModeToolkit::DoesSelectedTileSetHaveTerrains)
316 Вызывает ToolsToolbar.AddComboButton(TerrainTypeDropdownAction, FOnGetContent::CreateSP(const_cast<FTileMapEdModeToolkit*>(this), &FTileMapEdModeToolkit::GenerateTerrainMenu))
319 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) .IsEnabled( FSlateApplication::Get().GetNormalExecutionAttribute() ) [ SelectionFlipToolsToolbar.MakeWidget() ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) .IsEnabled( FSlateApplication::Get().GetNormalExecutionAttribute() ) [ ToolsToolbar.MakeWidget() ] ]
```

<a id="sym-26761"></a>

## FTileMapEdModeToolkit::GenerateTerrainMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 352 · function

```
TSharedRef<SWidget> FTileMapEdModeToolkit::GenerateTerrainMenu()
```

AST · строки 352–377

```
354 Объявляет — FMenuBuilder TerrainMenu(/*bInShouldCloseWindowAfterMenuSelection=*/ true, ToolkitCommands);
356 Если (UPaperTileSet* TileSet = CurrentTileSetPtr.Get())
358   Объявляет — const FText MenuHeading = FText::Format(LOCTEXT("TerrainMenu", "Terrain types for {0}"), FText::AsCultureInvariant(TileSet->GetName()));
359   Вызывает TerrainMenu.BeginSection(NAME_None, MenuHeading)
361   Цикл — for (int32 TerrainIndex = 0; TerrainIndex < TileSet->GetNumTerrains(); ++TerrainIndex)
363     Объявляет — FPaperTileSetTerrain TerrainInfo = TileSet->GetTerrain(TerrainIndex);
365     Объявляет — const FText TerrainName = FText::AsCultureInvariant(TerrainInfo.TerrainName);
366     Объявляет — const FText TerrainLabel = FText::Format(LOCTEXT("TerrainLabel", "Terrain '{0}'"), TerrainName);
367     Объявляет — const FText TerrainTooltip = FText::Format(LOCTEXT("TerrainTooltip", "Change the active terrain brush type to '{0}'"), TerrainName);
368     Объявляет — FUIAction TerrainSwitchAction(FExecuteAction::CreateSP(this, &FTileMapEdModeToolkit::SetTerrainBrush, TerrainIndex));
370     Вызывает TerrainMenu.AddMenuEntry(TerrainLabel, TerrainTooltip, FSlateIcon(), TerrainSwitchAction)
373   Вызывает TerrainMenu.EndSection()
376 Возвращает TerrainMenu.MakeWidget()
```

<a id="sym-26762"></a>

## FTileMapEdModeToolkit::SetTerrainBrush

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 379 · function

```
void FTileMapEdModeToolkit::SetTerrainBrush(int32 NewTerrainTypeIndex)
```

Передаёт управление UE_LOGF с аргументами LogInit, Warning, "Set terrain brush to %d", NewTerrainTypeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 379–383

```
382 Вызывает UE_LOGF(LogInit, Warning, "Set terrain brush to %d", NewTerrainTypeIndex)
```

<a id="sym-26763"></a>

## FTileMapEdModeToolkit::GetTileSetPaletteCornerTextVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 385 · function

```
EVisibility FTileMapEdModeToolkit::GetTileSetPaletteCornerTextVisibility() const
```

AST · строки 385–388

```
387 Возвращает (GetCurrentTileSet() != nullptr) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-26764"></a>

## FTileMapEdModeToolkit::ClickedOnTileSetPaletteCornerText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 390 · function

```
FReply FTileMapEdModeToolkit::ClickedOnTileSetPaletteCornerText()
```

AST · строки 390–395

```
392 Вызывает TileSetAssetReferenceWidget->OpenAssetPickerMenu()
394 Возвращает FReply::Handled()
```

<a id="sym-26765"></a>

## FTileMapEdModeToolkit::OnAssetDraggedOver

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.cpp, строка 397 · function

```
bool FTileMapEdModeToolkit::OnAssetDraggedOver(TArrayView<FAssetData> InAssets) const
```

AST · строки 397–400

```
399 Возвращает Cast<UPaperTileSet>(InAssets[0].GetAsset()) != nullptr
```

<a id="sym-26766"></a>

## FTileMapEdModeToolkit::FTileMapEdModeToolkit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 17 · prototype

```
FTileMapEdModeToolkit::FTileMapEdModeToolkit(class FEdModeTileMap * InOwningMode)
```

[Разбор связанной реализации](symbols-0027.md#sym-26745)

<a id="sym-26767"></a>

## FTileMapEdModeToolkit::GetToolkitFName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 20 · prototype

```
FName FTileMapEdModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26746)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-26768"></a>

## FTileMapEdModeToolkit::GetBaseToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 21 · prototype

```
FText FTileMapEdModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26747)

<a id="sym-26769"></a>

## FTileMapEdModeToolkit::GetToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 22 · prototype

```
FText FTileMapEdModeToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26748)

<a id="sym-26770"></a>

## FTileMapEdModeToolkit::GetToolkitToolTipText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 23 · prototype

```
FText FTileMapEdModeToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26749)

<a id="sym-26771"></a>

## FTileMapEdModeToolkit::GetEditorMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 24 · prototype

```
class:FEdMode * FTileMapEdModeToolkit::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26750)

<a id="sym-26772"></a>

## FTileMapEdModeToolkit::GetInlineContent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 25 · prototype

```
TSharedPtr<class SWidget> FTileMapEdModeToolkit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26751)

<a id="sym-26773"></a>

## FTileMapEdModeToolkit::Init

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 29 · prototype

```
void FTileMapEdModeToolkit::Init(const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

[Разбор связанной реализации](symbols-0027.md#sym-26752)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-26774"></a>

## FTileMapEdModeToolkit::OnAssetsDropped

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 33 · prototype

```
void FTileMapEdModeToolkit::OnAssetsDropped(const FDragDropEvent &,TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0027.md#sym-26753)

<a id="sym-26775"></a>

## FTileMapEdModeToolkit::OnChangeTileSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 34 · prototype

```
void FTileMapEdModeToolkit::OnChangeTileSet(UObject * NewAsset)
```

[Разбор связанной реализации](symbols-0027.md#sym-26754)

<a id="sym-26776"></a>

## FTileMapEdModeToolkit::GetCurrentTileSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 35 · prototype

```
UObject * FTileMapEdModeToolkit::GetCurrentTileSet() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26755)

<a id="sym-26777"></a>

## FTileMapEdModeToolkit::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 37 · prototype

```
void FTileMapEdModeToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0027.md#sym-26756)

<a id="sym-26778"></a>

## FTileMapEdModeToolkit::OnSelectTool

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 39 · prototype

```
void FTileMapEdModeToolkit::OnSelectTool(ETileMapEditorTool::Type NewTool)
```

[Разбор связанной реализации](symbols-0027.md#sym-26757)

<a id="sym-26779"></a>

## FTileMapEdModeToolkit::IsToolSelected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 40 · prototype

```
bool FTileMapEdModeToolkit::IsToolSelected(ETileMapEditorTool::Type QueryTool) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26758)

<a id="sym-26780"></a>

## FTileMapEdModeToolkit::DoesSelectedTileSetHaveTerrains

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 42 · prototype

```
bool FTileMapEdModeToolkit::DoesSelectedTileSetHaveTerrains() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26759)

<a id="sym-26781"></a>

## FTileMapEdModeToolkit::BuildToolBar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 44 · prototype

```
TSharedRef<SWidget> FTileMapEdModeToolkit::BuildToolBar() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26760)

<a id="sym-26782"></a>

## FTileMapEdModeToolkit::GenerateTerrainMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 45 · prototype

```
TSharedRef<SWidget> FTileMapEdModeToolkit::GenerateTerrainMenu()
```

[Разбор связанной реализации](symbols-0027.md#sym-26761)

<a id="sym-26783"></a>

## FTileMapEdModeToolkit::SetTerrainBrush

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 46 · prototype

```
void FTileMapEdModeToolkit::SetTerrainBrush(int32 NewTerrainTypeIndex)
```

[Разбор связанной реализации](symbols-0027.md#sym-26762)

<a id="sym-26784"></a>

## FTileMapEdModeToolkit::GetTileSetPaletteCornerTextVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 48 · prototype

```
EVisibility FTileMapEdModeToolkit::GetTileSetPaletteCornerTextVisibility() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26763)

<a id="sym-26785"></a>

## FTileMapEdModeToolkit::ClickedOnTileSetPaletteCornerText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 49 · prototype

```
FReply FTileMapEdModeToolkit::ClickedOnTileSetPaletteCornerText()
```

[Разбор связанной реализации](symbols-0027.md#sym-26764)

<a id="sym-26786"></a>

## FTileMapEdModeToolkit::OnAssetDraggedOver

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEdModeToolkit.h, строка 51 · prototype

```
bool FTileMapEdModeToolkit::OnAssetDraggedOver(TArrayView<FAssetData> InAssets) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26765)

<a id="sym-26787"></a>

## STileMapEditorViewport::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 44 · function

```
STileMapEditorViewport::SLATE_BEGIN_ARGS(STileMapEditorViewport)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-26788"></a>

## STileMapEditorViewport::SLATE_END_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 45 · prototype

```
STileMapEditorViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-26789"></a>

## STileMapEditorViewport::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 50 · prototype

```
void STileMapEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0027.md#sym-26800)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-26790"></a>

## STileMapEditorViewport::MakeEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 51 · prototype

```
TSharedRef<FEditorViewportClient> STileMapEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0027.md#sym-26801)

<a id="sym-26791"></a>

## STileMapEditorViewport::BuildViewportToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 52 · prototype

```
TSharedPtr<SWidget> STileMapEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0027.md#sym-26802)

<a id="sym-26792"></a>

## STileMapEditorViewport::GetTransformToolbarVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 53 · prototype

```
EVisibility STileMapEditorViewport::GetTransformToolbarVisibility() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26803)

<a id="sym-26793"></a>

## STileMapEditorViewport::OnFocusViewportToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 54 · prototype

```
void STileMapEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0027.md#sym-26804)

<a id="sym-26794"></a>

## STileMapEditorViewport::GetViewportWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 58 · prototype

```
TSharedRef<class SEditorViewport> STileMapEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0027.md#sym-26805)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-26795"></a>

## STileMapEditorViewport::GetExtenders

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 59 · prototype

```
TSharedPtr<FExtender> STileMapEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26806)

<a id="sym-26796"></a>

## STileMapEditorViewport::OnFloatingButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 60 · prototype

```
void STileMapEditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0027.md#sym-26807)

<a id="sym-26797"></a>

## STileMapEditorViewport::NotifyTileMapBeingEditedHasChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 64 · function

```
void STileMapEditorViewport::NotifyTileMapBeingEditedHasChanged()
```

Передаёт управление EditorViewportClient->NotifyTileMapBeingEditedHasChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает EditorViewportClient->NotifyTileMapBeingEditedHasChanged()
```

<a id="sym-26798"></a>

## STileMapEditorViewport::ActivateEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 69 · function

```
void STileMapEditorViewport::ActivateEditMode()
```

Передаёт управление EditorViewportClient->ActivateEditMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает EditorViewportClient->ActivateEditMode()
```

<a id="sym-26799"></a>

## STileMapEditorViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 81 · function

```
void STileMapEditorViewport::Construct(const FArguments & InArgs,TSharedPtr<FTileMapEditor> InTileMapEditor)
```

AST · строки 81–86

```
83 Записывает в TileMapEditorPtr значение InTileMapEditor
85 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
```

<a id="sym-26800"></a>

## STileMapEditorViewport::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 88 · function

```
void STileMapEditorViewport::BindCommands()
```

AST · строки 88–126

```
90 Вызывает SEditorViewport::BindCommands()
92 Объявляет — const FTileMapEditorCommands& Commands = FTileMapEditorCommands::Get();
94 Объявляет — TSharedRef<FTileMapEditorViewportClient> EditorViewportClientRef = EditorViewportClient.ToSharedRef();
97 Вызывает CommandList->MapAction( Commands.SetShowCollision, FExecuteAction::CreateSP(EditorViewportClientRef, &FEditorViewportClient::SetShowCollision), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FEditorViewportClient::IsSetShowCollisionChecked))
103 Вызывает CommandList->MapAction( Commands.SetShowPivot, FExecuteAction::CreateSP(EditorViewportClientRef, &FTileMapEditorViewportClient::ToggleShowPivot), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FTileMapEditorViewportClient::IsShowPivotChecked))
109 Вызывает CommandList->MapAction( Commands.SetShowTileGrid, FExecuteAction::CreateSP(EditorViewportClientRef, &FTileMapEditorViewportClient::ToggleShowTileGrid), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FTileMapEditorViewportClient::IsShowTileGridChecked))
115 Вызывает CommandList->MapAction( Commands.SetShowLayerGrid, FExecuteAction::CreateSP(EditorViewportClientRef, &FTileMapEditorViewportClient::ToggleShowLayerGrid), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FTileMapEditorViewportClient::IsShowLayerGridChecked))
121 Вызывает CommandList->MapAction( Commands.SetShowTileMapStats, FExecuteAction::CreateSP(EditorViewportClientRef, &FTileMapEditorViewportClient::ToggleShowTileMapStats), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FTileMapEditorViewportClient::IsShowTileMapStatsChecked))
```

<a id="sym-26801"></a>

## STileMapEditorViewport::MakeEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 128 · function

```
TSharedRef<FEditorViewportClient> STileMapEditorViewport::MakeEditorViewportClient()
```

AST · строки 128–133

```
130 Записывает в EditorViewportClient значение MakeShareable(new FTileMapEditorViewportClient(TileMapEditorPtr, SharedThis(this)))
132 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-26802"></a>

## STileMapEditorViewport::BuildViewportToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 135 · function

```
TSharedPtr<SWidget> STileMapEditorViewport::BuildViewportToolbar()
```

AST · строки 135–138

```
137 Возвращает SNew(STileMapEditorViewportToolbar, SharedThis(this))
```

<a id="sym-26803"></a>

## STileMapEditorViewport::GetTransformToolbarVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 140 · function

```
EVisibility STileMapEditorViewport::GetTransformToolbarVisibility() const
```

AST · строки 140–143

```
142 Возвращает EVisibility::Visible
```

<a id="sym-26804"></a>

## STileMapEditorViewport::OnFocusViewportToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 145 · function

```
void STileMapEditorViewport::OnFocusViewportToSelection()
```

Передаёт управление EditorViewportClient->RequestFocusOnSelection с аргументами /*bInstant=*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает EditorViewportClient->RequestFocusOnSelection(/*bInstant=*/ false)
```

<a id="sym-26805"></a>

## STileMapEditorViewport::GetViewportWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 150 · function

```
TSharedRef<class SEditorViewport> STileMapEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает SharedThis(this)
```

<a id="sym-26806"></a>

## STileMapEditorViewport::GetExtenders

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 155 · function

```
TSharedPtr<FExtender> STileMapEditorViewport::GetExtenders() const
```

AST · строки 155–159

```
157 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
158 Возвращает Result
```

<a id="sym-26807"></a>

## STileMapEditorViewport::OnFloatingButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 161 · function

```
void STileMapEditorViewport::OnFloatingButtonClicked()
```

AST · строки 161–163

```
162 Пустое тело функции.
```

<a id="sym-26808"></a>

## STileMapPropertiesTabBody::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 171 · function

```
STileMapPropertiesTabBody::SLATE_BEGIN_ARGS(STileMapPropertiesTabBody)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-26809"></a>

## STileMapPropertiesTabBody::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 178 · function

```
void STileMapPropertiesTabBody::Construct(const FArguments & InArgs,TSharedPtr<FTileMapEditor> InTileMapEditor)
```

AST · строки 178–183

```
180 Записывает в TileMapEditorPtr значение InTileMapEditor
182 Вызывает SSingleObjectDetailsPanel::Construct(SSingleObjectDetailsPanel::FArguments().HostCommandList(InTileMapEditor->GetToolkitCommands()).HostTabManager(InTileMapEditor->GetTabManager()), /*bAutoObserve=*/ true, /*bAllowSearch=*/ true)
```

<a id="sym-26810"></a>

## STileMapPropertiesTabBody::GetObjectToObserve

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 186 · function

```
UObject * STileMapPropertiesTabBody::GetObjectToObserve() const
```

AST · строки 186–189

```
188 Возвращает TileMapEditorPtr.Pin()->GetTileMapBeingEdited()
```

<a id="sym-26811"></a>

## STileMapPropertiesTabBody::PopulateSlot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 191 · function

```
TSharedRef<SWidget> STileMapPropertiesTabBody::PopulateSlot(TSharedRef<SWidget> PropertyEditorWidget)
```

AST · строки 191–199

```
193 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ PropertyEditorWidget ]
```

<a id="sym-26812"></a>

## FTileMapEditor::FTileMapEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 206 · function

```
FTileMapEditor::FTileMapEditor()
```

AST · строки 206–209

```
207 Инициализирует — : TileMapBeingEdited(nullptr)
208 Пустое тело функции.
```

<a id="sym-26813"></a>

## FTileMapEditor::SpawnTab_Viewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 211 · function

```
TSharedRef<SDockTab> FTileMapEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 211–236

```
213 Возвращает SNew(SDockTab) .Label(LOCTEXT("ViewportTab_Title", "Viewport")) [ SNew(SOverlay) // The TileMap editor viewport + SOverlay::Slot() [ ViewportPtr.ToSharedRef() ] // Bottom-right corner text indicating the preview nature of the tile map editor + SOverlay::Slot() .Padding(10) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "Graph.CornerText") .Text(LOCTEXT("TileMapEditorViewportEarlyAccessPreviewWarning", "Beta preview")) ] ]
```

<a id="sym-26814"></a>

## FTileMapEditor::SpawnTab_ToolboxHost

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 238 · function

```
TSharedRef<SDockTab> FTileMapEditor::SpawnTab_ToolboxHost(const FSpawnTabArgs & Args)
```

AST · строки 238–248

```
240 Объявляет — TSharedPtr<FTileMapEditor> TileMapEditorPtr = SharedThis(this);
243 Возвращает SNew(SDockTab) .Label(LOCTEXT("ToolboxHost_Title", "Toolbox")) [ ToolboxPtr.ToSharedRef() ]
```

<a id="sym-26815"></a>

## FTileMapEditor::SpawnTab_Details

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 250 · function

```
TSharedRef<SDockTab> FTileMapEditor::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 250–260

```
252 Объявляет — TSharedPtr<FTileMapEditor> TileMapEditorPtr = SharedThis(this);
255 Возвращает SNew(SDockTab) .Label(LOCTEXT("DetailsTab_Title", "Details")) [ SNew(STileMapPropertiesTabBody, TileMapEditorPtr) ]
```

<a id="sym-26816"></a>

## FTileMapEditor::RegisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 262 · function

```
void FTileMapEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 262–283

```
264 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_TileMapEditor", "Tile Map Editor"))
265 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
267 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
269 Вызывает InTabManager->RegisterTabSpawner(FTileMapEditorTabs::ViewportID, FOnSpawnTab::CreateSP(this, &FTileMapEditor::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
274 Вызывает InTabManager->RegisterTabSpawner(FTileMapEditorTabs::ToolboxHostID, FOnSpawnTab::CreateSP(this, &FTileMapEditor::SpawnTab_ToolboxHost)) .SetDisplayName(LOCTEXT("ToolboxHostLabel", "Toolbox")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Modes"))
279 Вызывает InTabManager->RegisterTabSpawner(FTileMapEditorTabs::DetailsID, FOnSpawnTab::CreateSP(this, &FTileMapEditor::SpawnTab_Details)) .SetDisplayName(LOCTEXT("DetailsTabLabel", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-26817"></a>

## FTileMapEditor::UnregisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 285 · function

```
void FTileMapEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 285–292

```
287 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
289 Вызывает InTabManager->UnregisterTabSpawner(FTileMapEditorTabs::ViewportID)
290 Вызывает InTabManager->UnregisterTabSpawner(FTileMapEditorTabs::ToolboxHostID)
291 Вызывает InTabManager->UnregisterTabSpawner(FTileMapEditorTabs::DetailsID)
```

<a id="sym-26818"></a>

## FTileMapEditor::InitTileMapEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 294 · function

```
void FTileMapEditor::InitTileMapEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UPaperTileMap * InitTileMap)
```

AST · строки 294–358

```
296 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseOtherEditors(InitTileMap, this)
297 Записывает в TileMapBeingEdited значение InitTileMap
299 Вызывает FTileMapEditorCommands::Register()
301 Вызывает BindCommands()
303 Записывает в ViewportPtr значение SNew(STileMapEditorViewport, SharedThis(this))
304 Записывает в ToolboxPtr значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.f)
309 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_TileMapEditor_Layout_v3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->SetHideTabWell(true) ->AddTab(FTileMapEditorTabs::ToolboxHostID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(true) ->AddTab(FTileMapEditorTabs::ViewportID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.75f) ->AddTab(FTileMapEditorTabs::DetailsID, ETabState::OpenedTab) ) ) ) );
349 Вызывает InitAssetEditor(Mode, InitToolkitHost, TileMapEditorAppName, StandaloneDefaultLayout, /*bCreateDefaultStandaloneMenu=*/ true, /*bCreateDefaultToolbar=*/ true, InitTileMap)
352 Вызывает ViewportPtr->ActivateEditMode()
355 Вызывает ExtendMenu()
356 Вызывает ExtendToolbar()
357 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-26819"></a>

## FTileMapEditor::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 360 · function

```
void FTileMapEditor::BindCommands()
```

AST · строки 360–363

```
361 Пустое тело функции.
```

<a id="sym-26820"></a>

## FTileMapEditor::GetToolkitFName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 365 · function

```
FName FTileMapEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "TileMapEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает FName("TileMapEditor")
```

<a id="sym-26821"></a>

## FTileMapEditor::GetBaseToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 370 · function

```
FText FTileMapEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "TileMapEditorAppLabelBase", "Tile Map Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает LOCTEXT("TileMapEditorAppLabelBase", "Tile Map Editor")
```

<a id="sym-26822"></a>

## FTileMapEditor::GetToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 375 · function

```
FText FTileMapEditor::GetToolkitName() const
```

AST · строки 375–383

```
377 Объявляет — const bool bDirtyState = TileMapBeingEdited->GetOutermost()->IsDirty();
379 Объявляет — FFormatNamedArguments Args;
380 Вызывает Args.Add(TEXT("TileMapName"), FText::FromString(TileMapBeingEdited->GetName()))
381 Вызывает Args.Add(TEXT("DirtyState"), bDirtyState ? FText::FromString(TEXT("*")) : FText::GetEmpty())
382 Возвращает FText::Format(LOCTEXT("TileMapEditorAppLabel", "{TileMapName}{DirtyState}"), Args)
```

<a id="sym-26823"></a>

## FTileMapEditor::GetToolkitToolTipText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 385 · function

```
FText FTileMapEditor::GetToolkitToolTipText() const
```

Возвращает результат GetToolTipTextForObject с аргументами TileMapBeingEdited. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает GetToolTipTextForObject(TileMapBeingEdited)
```

<a id="sym-26824"></a>

## FTileMapEditor::GetWorldCentricTabPrefix

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 390 · function

```
FString FTileMapEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "TileMapEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает TEXT("TileMapEditor")
```

<a id="sym-26825"></a>

## FTileMapEditor::GetDocumentationLink

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 395 · function

```
FString FTileMapEditor::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "AnimatingObjects/Paper2D/TileMaps". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает TEXT("AnimatingObjects/Paper2D/TileMaps")
```

<a id="sym-26826"></a>

## FTileMapEditor::OnToolkitHostingStarted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 400 · function

```
void FTileMapEditor::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 400–407

```
402 Объявляет — TSharedPtr<SWidget> InlineContent = Toolkit->GetInlineContent();
403 Если (InlineContent.IsValid())
405   Вызывает ToolboxPtr->SetContent(InlineContent.ToSharedRef())
```

<a id="sym-26827"></a>

## FTileMapEditor::OnToolkitHostingFinished

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 409 · function

```
void FTileMapEditor::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 409–433

```
411 Вызывает ToolboxPtr->SetContent(SNullWidget::NullWidget)
414 Ветка препроцессора — #if 0
415   Объявляет — bool FoundAnotherToolkit = false;
416   Объявляет — const TArray< TSharedPtr< IToolkit > >& HostedToolkits = LevelEditor.Pin()->GetHostedToolkits();
417   Цикл — for (auto HostedToolkitIt = HostedToolkits.CreateConstIterator(); HostedToolkitIt; ++HostedToolkitIt)
419     Если ((*HostedToolkitIt) != Toolkit)
421       Вызывает UpdateInlineContent((*HostedToolkitIt)->GetInlineContent())
422       Записывает в FoundAnotherToolkit значение true
423       Выходит из ближайшего цикла или switch — break;
427   Если (!FoundAnotherToolkit)
429     Вызывает UpdateInlineContent(SNullWidget::NullWidget)
```

<a id="sym-26828"></a>

## FTileMapEditor::GetWorldCentricTabColorScale

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 435 · function

```
FLinearColor FTileMapEditor::GetWorldCentricTabColorScale() const
```

AST · строки 435–438

```
437 Возвращает FLinearColor::White
```

<a id="sym-26829"></a>

## FTileMapEditor::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 440 · function

```
void FTileMapEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами TileMapBeingEdited. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает Collector.AddReferencedObject(TileMapBeingEdited)
```

<a id="sym-26830"></a>

## FTileMapEditor::ExtendMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 445 · function

```
void FTileMapEditor::ExtendMenu()
```

AST · строки 445–447

```
446 Пустое тело функции.
```

<a id="sym-26831"></a>

## FTileMapEditor::ExtendToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 449 · function

```
void FTileMapEditor::ExtendToolbar()
```

AST · строки 449–472

```
451 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder) { const FTileMapEditorCommands& Commands = FTileMapEditorCommands::Get(); ToolbarBuilder.AddToolBarButton(Commands.SetShowTileGrid); ToolbarBuilder.AddToolBarButton(Commands.SetShowLayerGrid); ToolbarBuilder.AddToolBarButton(Commands.SetShowTileMapStats); } }
462 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
464 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, ViewportPtr->GetCommandList(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar) )
471 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-26832"></a>

## FTileMapEditor::ExtendToolbar::Local::FillToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 453 · function

```
void FTileMapEditor::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 453–459

```
455 Объявляет — const FTileMapEditorCommands& Commands = FTileMapEditorCommands::Get();
456 Вызывает ToolbarBuilder.AddToolBarButton(Commands.SetShowTileGrid)
457 Вызывает ToolbarBuilder.AddToolBarButton(Commands.SetShowLayerGrid)
458 Вызывает ToolbarBuilder.AddToolBarButton(Commands.SetShowTileMapStats)
```

<a id="sym-26833"></a>

## FTileMapEditor::CreateEditorModeManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 474 · function

```
void FTileMapEditor::CreateEditorModeManager()
```

AST с фрагментами · строки 474–482

```
476 Вызывает check(ViewportPtr.IsValid())
477 Объявляет — TSharedPtr<FEditorViewportClient> ViewportClient = ViewportPtr->GetViewportClient();
478 Вызывает check(ViewportClient.IsValid())
479 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ViewportClient->TakeOwnershipOfModeManager(EditorModeManager);
481 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-26834"></a>

## FTileMapEditor::SetTileMapBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.cpp, строка 484 · function

```
void FTileMapEditor::SetTileMapBeingEdited(UPaperTileMap * NewTileMap)
```

AST · строки 484–498

```
486 Если ((NewTileMap != TileMapBeingEdited) && (NewTileMap != nullptr))
488   Объявляет — UPaperTileMap* OldTileMap = TileMapBeingEdited;
489   Записывает в TileMapBeingEdited значение NewTileMap
492   Вызывает ViewportPtr->NotifyTileMapBeingEditedHasChanged()
495   Вызывает RemoveEditingObject(OldTileMap)
496   Вызывает AddEditingObject(NewTileMap)
```

<a id="sym-26835"></a>

## FTileMapEditor::FTileMapEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 18 · prototype

```
FTileMapEditor::FTileMapEditor()
```

[Разбор связанной реализации](symbols-0027.md#sym-26812)

<a id="sym-26836"></a>

## FTileMapEditor::RegisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 21 · prototype

```
void FTileMapEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0027.md#sym-26816)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-26837"></a>

## FTileMapEditor::UnregisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 22 · prototype

```
void FTileMapEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0027.md#sym-26817)

<a id="sym-26838"></a>

## FTileMapEditor::GetToolkitFName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 26 · prototype

```
FName FTileMapEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26820)

Комментарий исходника

```
FAssetEditorToolkit
```

<a id="sym-26839"></a>

## FTileMapEditor::GetBaseToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 27 · prototype

```
FText FTileMapEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26821)

<a id="sym-26840"></a>

## FTileMapEditor::GetToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 28 · prototype

```
FText FTileMapEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26822)

<a id="sym-26841"></a>

## FTileMapEditor::GetToolkitToolTipText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 29 · prototype

```
FText FTileMapEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26823)

<a id="sym-26842"></a>

## FTileMapEditor::GetWorldCentricTabColorScale

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 30 · prototype

```
FLinearColor FTileMapEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26828)

<a id="sym-26843"></a>

## FTileMapEditor::GetWorldCentricTabPrefix

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 31 · prototype

```
FString FTileMapEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26824)

<a id="sym-26844"></a>

## FTileMapEditor::GetDocumentationLink

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 32 · prototype

```
FString FTileMapEditor::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26825)

<a id="sym-26845"></a>

## FTileMapEditor::OnToolkitHostingStarted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 33 · prototype

```
void FTileMapEditor::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0027.md#sym-26826)

<a id="sym-26846"></a>

## FTileMapEditor::OnToolkitHostingFinished

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 34 · prototype

```
void FTileMapEditor::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0027.md#sym-26827)

<a id="sym-26847"></a>

## FTileMapEditor::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 38 · prototype

```
void FTileMapEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0027.md#sym-26829)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-26848"></a>

## FTileMapEditor::GetReferencerName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 39 · function

```
FString FTileMapEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTileMapEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает TEXT("FTileMapEditor")
```

<a id="sym-26849"></a>

## FTileMapEditor::InitTileMapEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 45 · prototype

```
void FTileMapEditor::InitTileMapEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UPaperTileMap * InitTileMap)
```

[Разбор связанной реализации](symbols-0027.md#sym-26818)

<a id="sym-26850"></a>

## FTileMapEditor::GetTileMapBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 47 · function

```
UPaperTileMap * FTileMapEditor::GetTileMapBeingEdited() const
```

AST · строки 47–47

```
47 Возвращает TileMapBeingEdited
```

<a id="sym-26851"></a>

## FTileMapEditor::SetTileMapBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 48 · prototype

```
void FTileMapEditor::SetTileMapBeingEdited(UPaperTileMap * NewTileMap)
```

[Разбор связанной реализации](symbols-0027.md#sym-26834)

<a id="sym-26852"></a>

## FTileMapEditor::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 55 · prototype

```
void FTileMapEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0027.md#sym-26819)

<a id="sym-26853"></a>

## FTileMapEditor::ExtendMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 56 · prototype

```
void FTileMapEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-0027.md#sym-26830)

<a id="sym-26854"></a>

## FTileMapEditor::ExtendToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 57 · prototype

```
void FTileMapEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0027.md#sym-26831)

<a id="sym-26855"></a>

## FTileMapEditor::CreateEditorModeManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 58 · prototype

```
void FTileMapEditor::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-0027.md#sym-26833)

<a id="sym-26856"></a>

## FTileMapEditor::SpawnTab_Viewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 60 · prototype

```
TSharedRef<SDockTab> FTileMapEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0027.md#sym-26813)

<a id="sym-26857"></a>

## FTileMapEditor::SpawnTab_ToolboxHost

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 61 · prototype

```
TSharedRef<SDockTab> FTileMapEditor::SpawnTab_ToolboxHost(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0027.md#sym-26814)

<a id="sym-26858"></a>

## FTileMapEditor::SpawnTab_Details

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditor.h, строка 62 · prototype

```
TSharedRef<SDockTab> FTileMapEditor::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0027.md#sym-26815)

<a id="sym-26859"></a>

## FTileMapEditorCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorCommands.cpp, строка 10 · function

```
void FTileMapEditorCommands::RegisterCommands()
```

AST · строки 10–46

```
12 Вызывает UI_COMMAND(EnterTileMapEditMode, "Enable Tile Map Mode", "Enables Tile Map editing mode", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(SelectPaintTool, "Paint", "Paint", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::B))
15 Вызывает UI_COMMAND(SelectEraserTool, "Eraser", "Eraser", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::E))
16 Вызывает UI_COMMAND(SelectFillTool, "Fill", "Paint Bucket", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::G))
17 Вызывает UI_COMMAND(SelectEyeDropperTool, "Select", "Select already-painted tiles", EUserInterfaceActionType::RadioButton, FInputChord())
18 Вызывает UI_COMMAND(SelectTerrainTool, "Terrain", "Terrain", EUserInterfaceActionType::RadioButton, FInputChord())
21 Вызывает UI_COMMAND(SetShowCollision, "Collision", "Toggles display of the simplified collision mesh of the static mesh, if one has been assigned.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::C, EModifierKey::Alt))
23 Вызывает UI_COMMAND(SetShowPivot, "Pivot", "Display the pivot location of the sprite.", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND(SetShowTileGrid, "Tile Grid", "Display the tile grid.", EUserInterfaceActionType::ToggleButton, FInputChord())
26 Вызывает UI_COMMAND(SetShowLayerGrid, "Layer Grid", "Display the layer grid.", EUserInterfaceActionType::ToggleButton, FInputChord())
28 Вызывает UI_COMMAND(SetShowTileMapStats, "Stats", "Display render and collision stats about the tile map.", EUserInterfaceActionType::ToggleButton, FInputChord())
31 Вызывает UI_COMMAND(FlipSelectionHorizontally, "Flip brush horizontally", "Flips the brush horizontally", EUserInterfaceActionType::Button, FInputChord(EKeys::X))
32 Вызывает UI_COMMAND(FlipSelectionVertically, "Flip brush vertically", "Flips the brush vertically", EUserInterfaceActionType::Button, FInputChord(EKeys::Y))
33 Вызывает UI_COMMAND(RotateSelectionCW, "Rotate brush clockwise", "Rotates the brush clockwise", EUserInterfaceActionType::Button, FInputChord(EKeys::Z))
34 Вызывает UI_COMMAND(RotateSelectionCCW, "Rotate brush counterclockwise", "Rotates the brush counterclockwise", EUserInterfaceActionType::Button, FInputChord(EKeys::Z, EModifierKey::Shift))
37 Вызывает UI_COMMAND(AddNewLayerAbove, "Add new layer", "Add a new layer above the current layer", EUserInterfaceActionType::Button, FInputChord(EKeys::N, EModifierKey::Control | EModifierKey::Shift))
38 Вызывает UI_COMMAND(AddNewLayerBelow, "Add new layer below", "Add a new layer below the current layer", EUserInterfaceActionType::Button, FInputChord())
39 Вызывает UI_COMMAND(MergeLayerDown, "Merge layer down", "Merge the current layer down to the layer below it", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(MoveLayerUp, "Bring forward", "Bring forward", EUserInterfaceActionType::Button, FInputChord(EKeys::RightBracket, EModifierKey::Control))
41 Вызывает UI_COMMAND(MoveLayerDown, "Send backward", "Send backward", EUserInterfaceActionType::Button, FInputChord(EKeys::LeftBracket, EModifierKey::Control))
42 Вызывает UI_COMMAND(MoveLayerToTop, "Bring to front", "Bring to front", EUserInterfaceActionType::Button, FInputChord(EKeys::LeftBracket, EModifierKey::Shift | EModifierKey::Control))
43 Вызывает UI_COMMAND(MoveLayerToBottom, "Send to back", "Send to back", EUserInterfaceActionType::Button, FInputChord(EKeys::RightBracket, EModifierKey::Shift | EModifierKey::Control))
44 Вызывает UI_COMMAND(SelectLayerAbove, "Select next layer", "Changes the active layer to the next layer", EUserInterfaceActionType::Button, FInputChord(EKeys::RightBracket, EModifierKey::Alt))
45 Вызывает UI_COMMAND(SelectLayerBelow, "Select previous layer", "Changes the active layer to the previous layer", EUserInterfaceActionType::Button, FInputChord(EKeys::LeftBracket, EModifierKey::Alt))
```

<a id="sym-26860"></a>

## FTileMapEditorCommands::FTileMapEditorCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorCommands.h, строка 12 · function

```
FTileMapEditorCommands::FTileMapEditorCommands()
```

AST · строки 12–20

```
13 Инициализирует — : TCommands<FTileMapEditorCommands>( TEXT("TileMapEditor"), // Context name for fast lookup NSLOCTEXT("Contexts", "TileMapEditor", "Tile Map Editor"), // Localized context name for displaying NAME_None, // Parent FPaperStyle::Get()->GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-26861"></a>

## FTileMapEditorCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorCommands.h, строка 23 · prototype

```
void FTileMapEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0027.md#sym-26859)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-26862"></a>

## UTileMapEditorSettings::UTileMapEditorSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorSettings.cpp, строка 10 · function

```
UTileMapEditorSettings::UTileMapEditorSettings()
```

AST · строки 10–21

```
11 Инициализирует — : DefaultBackgroundColor(55, 55, 55) , bShowGridByDefault(false) , DefaultTileGridColor(150, 150, 150) , DefaultMultiTileGridColor(255, 0, 0) , DefaultMultiTileGridWidth(0) , DefaultMultiTileGridHeight(0) , DefaultMultiTileGridOffsetX(0) , DefaultMultiTileGridOffsetY(0) , DefaultLayerGridColor(255, 255, 0)
20 Пустое тело функции.
```

<a id="sym-26863"></a>

## UTileMapEditorSettings::UTileMapEditorSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorSettings.h, строка 14 · prototype

```
UTileMapEditorSettings::UTileMapEditorSettings()
```

[Разбор связанной реализации](symbols-0027.md#sym-26862)

<a id="sym-26864"></a>

## FTileMapEditorViewportClient::FTileMapEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 26 · function

```
FTileMapEditorViewportClient::FTileMapEditorViewportClient(TWeakPtr<FTileMapEditor> InTileMapEditor,TWeakPtr<class STileMapEditorViewport> InTileMapEditorViewportPtr)
```

AST · строки 26–64

```
27 Инициализирует — : TileMapEditorPtr(InTileMapEditor) , TileMapEditorViewportPtr(InTileMapEditorViewportPtr)
31 Вызывает Widget->SetUsesEditorModeTools(ModeTools.Get())
33 Вызывает check(TileMapEditorPtr.IsValid() && TileMapEditorViewportPtr.IsValid())
35 Записывает в PreviewScene значение &OwnedPreviewScene
36 Вызывает ((FAssetEditorModeManager*)ModeTools.Get())->SetPreviewScene(PreviewScene)
38 Вызывает SetRealtime(true)
40 Записывает в WidgetMode значение UE::Widget::WM_Translate
41 Записывает в bManipulating значение false
42 Записывает в bManipulationDirtiedSomething значение false
43 Записывает в bShowTileMapStats значение true
44 Записывает в ScopedTransaction значение nullptr
46 Записывает в DrawHelper.bDrawGrid значение GetDefault<UTileMapEditorSettings>()->bShowGridByDefault
47 Записывает в DrawHelper.bDrawPivot значение false
48 Записывает в bShowPivot значение false
50 Вызывает EngineShowFlags.DisableAdvancedFeatures()
51 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
55 Записывает в RenderTileMapComponent значение NewObject<UPaperTileMapComponent>()
56 Объявляет — UPaperTileMap* TileMap = GetTileMapBeingEdited();
57 Записывает в RenderTileMapComponent->TileMap значение TileMap
59 Вызывает PreviewScene->AddComponent(RenderTileMapComponent, FTransform::Identity)
63 Вызывает ModeTools->GetSelectedObjects()->Select(RenderTileMapComponent)
```

<a id="sym-26865"></a>

## FTileMapEditorViewportClient::ActivateEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 66 · function

```
void FTileMapEditorViewportClient::ActivateEditMode()
```

AST · строки 66–73

```
69 Вызывает ModeTools->SetDefaultMode(FEdModeTileMap::EM_TileMap)
70 Вызывает ModeTools->ActivateDefaultMode()
```

<a id="sym-26866"></a>

## FTileMapEditorViewportClient::DrawBoundsAsText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 75 · function

```
void FTileMapEditorViewportClient::DrawBoundsAsText(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,int32 & YPos)
```

AST · строки 75–95

```
77 Объявляет — FNumberFormattingOptions NoDigitGroupingFormat;
78 Записывает в NoDigitGroupingFormat.UseGrouping значение false
80 Объявляет — UPaperTileMap* TileMap = GetTileMapBeingEdited();
81 Объявляет — FBoxSphereBounds Bounds = TileMap->GetRenderBounds();
83 Объявляет — const FText DisplaySizeText = FText::Format(LOCTEXT("BoundsSize", "Approx. Size: {0}x{1}x{2}"), FText::AsNumber((int32)(Bounds.BoxExtent.X * 2.0f), &NoDigitGroupingFormat), FText::AsNumber((int32)(Bounds.BoxExtent.Y * 2.0f), &NoDigitGroupingFormat), FText::AsNumber((int32)(Bounds.BoxExtent.Z * 2.0f), &NoDigitGroupingFormat));
88 Вызывает Canvas.DrawShadowedString( 6, YPos, *DisplaySizeText.ToString(), GEngine->GetSmallFont(), FLinearColor::White)
94 Обновляет YPos операцией += с 18
```

<a id="sym-26867"></a>

## FTileMapEditorViewportClient::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 97 · function

```
void FTileMapEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 97–121

```
99 Вызывает FPaperEditorViewportClient::Draw(View, PDI)
101 Если (bShowPivot)
103   Объявляет — FColor PivotColor = FColor::Red;
104   Объявляет — float PivotSize = 0.02f;
108   Объявляет — const FMatrix CameraToWorld = View->ViewMatrices.GetViewToWorld();
110   Объявляет — const FVector PivLoc = FVector::ZeroVector;
112   Объявляет — const float ZoomFactor = FMath::Min<float>(View->ViewMatrices.GetViewToClip().M[0][0], View->ViewMatrices.GetViewToClip().M[1][1]);
113   Объявляет — const float WidgetRadius = View->ViewMatrices.GetWorldToClip().TransformPosition(PivLoc).W * (PivotSize / ZoomFactor);
115   Объявляет — const FVector CamX = CameraToWorld.TransformVector(FVector(1, 0, 0));
116   Объявляет — const FVector CamY = CameraToWorld.TransformVector(FVector(0, 1, 0));
118   Вызывает PDI->DrawLine(PivLoc - (WidgetRadius*CamX), PivLoc + (WidgetRadius*CamX), PivotColor, SDPG_Foreground)
119   Вызывает PDI->DrawLine(PivLoc - (WidgetRadius*CamY), PivLoc + (WidgetRadius*CamY), PivotColor, SDPG_Foreground)
```

<a id="sym-26868"></a>

## FTileMapEditorViewportClient::DrawCanvas

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 123 · function

```
void FTileMapEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 123–212

```
125 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
127 Объявляет — const bool bIsHitTesting = Canvas.IsHitTesting();
128 Если (!bIsHitTesting)
130   Вызывает Canvas.SetHitProxy(nullptr)
133 Если (!TileMapEditorPtr.IsValid())
135   Завершает вызов без значения
138 Объявляет — int32 YPos = 42;
141 Если (bShowTileMapStats)
143   Если (UPaperTileMap* TileMap = GetTileMapBeingEdited())
146     Если (TileMap->BodySetup != nullptr)
148       Вызывает FSpriteGeometryEditMode::DrawCollisionStats(InViewport, View, Canvas, TileMap->BodySetup, /*inout*/ YPos)
150     Иначе
152       Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), LOCTEXT("NoCollisionDataMainScreen", "No collision data"), GEngine->GetSmallFont(), FLinearColor::White);
153       Вызывает TextItem.EnableShadow(FLinearColor::Black)
154       Вызывает TextItem.Draw(&Canvas)
155       Обновляет YPos операцией += с 18.0f
160     Объявляет — int32 NumTriangles = 0;
161     Объявляет — int32 NumBatches = 0;
162     Вызывает RenderTileMapComponent->GetRenderingStats(/*out*/ NumTriangles, /*out*/ NumBatches)
166     Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), LOCTEXT("RenderGeomBaked", "Render Geometry (baked)"), GEngine->GetSmallFont(), FLinearColor::White);
167     Вызывает TextItem.EnableShadow(FLinearColor::Black)
169     Вызывает TextItem.Draw(&Canvas)
170     Обновляет TextItem.Position операцией += с FVector2D(6.0f, 18.0f)
173     Записывает в TextItem.Text значение FText::Format(LOCTEXT("SectionCount", "Sections: {0}"), FText::AsNumber(NumBatches))
174     Вызывает TextItem.Draw(&Canvas)
175     Обновляет TextItem.Position.Y операцией += с 18.0f
179     Объявляет — static const FText Opaque = LOCTEXT("OpaqueMaterial", "Opaque");
180     Объявляет — static const FText Translucent = LOCTEXT("TranslucentMaterial", "Translucent");
181     Объявляет — static const FText Masked = LOCTEXT("MaskedMaterial", "Masked");
183     Объявляет — FText MaterialType = LOCTEXT("NoMaterial", "No material set!");
184     Если (TileMap->Material != nullptr)
186       Если (IsOpaqueBlendMode(*TileMap->Material))
188         Записывает в MaterialType значение Opaque
190       Иначе
190         Если (IsMaskedBlendMode(*TileMap->Material))
192           Записывает в MaterialType значение Masked
194         Иначе
196           Записывает в MaterialType значение Translucent
201     Записывает в TextItem.Text значение FText::Format(LOCTEXT("TriangleCountAndMaterialBlendMode", "Triangles: {0} ({1})"), FText::AsNumber(NumTriangles), MaterialType)
202     Вызывает TextItem.Draw(&Canvas)
203     Обновляет TextItem.Position.Y операцией += с 18.0f
205     Записывает в YPos значение (int32)TextItem.Position.Y
210   Вызывает DrawBoundsAsText(InViewport, View, Canvas, /*inout*/ YPos)
```

<a id="sym-26869"></a>

## FTileMapEditorViewportClient::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 214 · function

```
void FTileMapEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 214–219

```
216 Вызывает FPaperEditorViewportClient::Tick(DeltaSeconds)
218 Вызывает OwnedPreviewScene.GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-26870"></a>

## FTileMapEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 221 · function

```
FLinearColor FTileMapEditorViewportClient::GetBackgroundColor() const
```

AST · строки 221–231

```
223 Если (UPaperTileMap* TileMap = RenderTileMapComponent->TileMap)
225   Возвращает TileMap->BackgroundColor
227 Иначе
229   Возвращает GetDefault<UTileMapEditorSettings>()->DefaultBackgroundColor
```

<a id="sym-26871"></a>

## FTileMapEditorViewportClient::ToggleShowTileGrid

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 233 · function

```
void FTileMapEditorViewportClient::ToggleShowTileGrid()
```

AST · строки 233–238

```
235 Объявляет — FComponentReregisterContext RefreshComponentHelper(RenderTileMapComponent);
236 Записывает в RenderTileMapComponent->bShowPerTileGridWhenUnselected значение !RenderTileMapComponent->bShowPerTileGridWhenUnselected
237 Вызывает Invalidate()
```

<a id="sym-26872"></a>

## FTileMapEditorViewportClient::IsShowTileGridChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 240 · function

```
bool FTileMapEditorViewportClient::IsShowTileGridChecked() const
```

AST · строки 240–243

```
242 Возвращает RenderTileMapComponent->bShowPerTileGridWhenUnselected
```

<a id="sym-26873"></a>

## FTileMapEditorViewportClient::ToggleShowLayerGrid

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 245 · function

```
void FTileMapEditorViewportClient::ToggleShowLayerGrid()
```

AST · строки 245–250

```
247 Объявляет — FComponentReregisterContext RefreshComponentHelper(RenderTileMapComponent);
248 Записывает в RenderTileMapComponent->bShowPerLayerGridWhenUnselected значение !RenderTileMapComponent->bShowPerLayerGridWhenUnselected
249 Вызывает Invalidate()
```

<a id="sym-26874"></a>

## FTileMapEditorViewportClient::IsShowLayerGridChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 252 · function

```
bool FTileMapEditorViewportClient::IsShowLayerGridChecked() const
```

AST · строки 252–255

```
254 Возвращает RenderTileMapComponent->bShowPerLayerGridWhenUnselected
```

<a id="sym-26875"></a>

## FTileMapEditorViewportClient::ToggleShowMeshEdges

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 257 · function

```
void FTileMapEditorViewportClient::ToggleShowMeshEdges()
```

AST · строки 257–261

```
259 Вызывает EngineShowFlags.SetMeshEdges(!EngineShowFlags.MeshEdges)
260 Вызывает Invalidate()
```

<a id="sym-26876"></a>

## FTileMapEditorViewportClient::IsShowMeshEdgesChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 263 · function

```
bool FTileMapEditorViewportClient::IsShowMeshEdgesChecked() const
```

AST · строки 263–266

```
265 Возвращает EngineShowFlags.MeshEdges
```

<a id="sym-26877"></a>

## FTileMapEditorViewportClient::ToggleShowTileMapStats

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 268 · function

```
void FTileMapEditorViewportClient::ToggleShowTileMapStats()
```

AST · строки 268–272

```
270 Записывает в bShowTileMapStats значение !bShowTileMapStats
271 Вызывает Invalidate()
```

<a id="sym-26878"></a>

## FTileMapEditorViewportClient::IsShowTileMapStatsChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 274 · function

```
bool FTileMapEditorViewportClient::IsShowTileMapStatsChecked() const
```

AST · строки 274–277

```
276 Возвращает bShowTileMapStats
```

<a id="sym-26879"></a>

## FTileMapEditorViewportClient::EndTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 279 · function

```
void FTileMapEditorViewportClient::EndTransaction()
```

AST · строки 279–293

```
281 Если (bManipulationDirtiedSomething)
283   Вызывает RenderTileMapComponent->TileMap->PostEditChange()
286 Записывает в bManipulationDirtiedSomething значение false
288 Если (ScopedTransaction != nullptr)
290   Операция — delete ScopedTransaction
291   Записывает в ScopedTransaction значение nullptr
```

<a id="sym-26880"></a>

## FTileMapEditorViewportClient::NotifyTileMapBeingEditedHasChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 295 · function

```
void FTileMapEditorViewportClient::NotifyTileMapBeingEditedHasChanged()
```

AST · строки 295–305

```
298 Вызывает EndTransaction()
301 Объявляет — UPaperTileMap* TileMap = GetTileMapBeingEdited();
302 Записывает в RenderTileMapComponent->TileMap значение TileMap
304 Вызывает RequestFocusOnSelection(/*bInstant=*/ true)
```

<a id="sym-26881"></a>

## FTileMapEditorViewportClient::GetDesiredFocusBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.cpp, строка 307 · function

```
FBox FTileMapEditorViewportClient::GetDesiredFocusBounds() const
```

Возвращает результат RenderTileMapComponent->Bounds.GetBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает RenderTileMapComponent->Bounds.GetBox()
```

<a id="sym-26882"></a>

## FTileMapEditorViewportClient::FTileMapEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 22 · prototype

```
FTileMapEditorViewportClient::FTileMapEditorViewportClient(TWeakPtr<FTileMapEditor> InTileMapEditor,TWeakPtr<STileMapEditorViewport> InTileMapEditorViewportPtr)
```

[Разбор связанной реализации](symbols-0027.md#sym-26864)

Комментарий исходника

```
Constructor
```

<a id="sym-26883"></a>

## FTileMapEditorViewportClient::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 25 · prototype

```
void FTileMapEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0027.md#sym-26867)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-26884"></a>

## FTileMapEditorViewportClient::DrawCanvas

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 26 · prototype

```
void FTileMapEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0027.md#sym-26868)

<a id="sym-26885"></a>

## FTileMapEditorViewportClient::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 27 · prototype

```
void FTileMapEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0027.md#sym-26869)

<a id="sym-26886"></a>

## FTileMapEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 31 · prototype

```
FLinearColor FTileMapEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26870)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-26887"></a>

## FTileMapEditorViewportClient::ToggleShowPivot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 34 · function

```
void FTileMapEditorViewportClient::ToggleShowPivot()
```

AST · строки 34–34

```
34 Записывает в bShowPivot значение !bShowPivot
34 Вызывает Invalidate()
```

<a id="sym-26888"></a>

## FTileMapEditorViewportClient::IsShowPivotChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 35 · function

```
bool FTileMapEditorViewportClient::IsShowPivotChecked() const
```

AST · строки 35–35

```
35 Возвращает bShowPivot
```

<a id="sym-26889"></a>

## FTileMapEditorViewportClient::ToggleShowTileGrid

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 37 · prototype

```
void FTileMapEditorViewportClient::ToggleShowTileGrid()
```

[Разбор связанной реализации](symbols-0027.md#sym-26871)

<a id="sym-26890"></a>

## FTileMapEditorViewportClient::IsShowTileGridChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 38 · prototype

```
bool FTileMapEditorViewportClient::IsShowTileGridChecked() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26872)

<a id="sym-26891"></a>

## FTileMapEditorViewportClient::ToggleShowLayerGrid

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 40 · prototype

```
void FTileMapEditorViewportClient::ToggleShowLayerGrid()
```

[Разбор связанной реализации](symbols-0027.md#sym-26873)

<a id="sym-26892"></a>

## FTileMapEditorViewportClient::IsShowLayerGridChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 41 · prototype

```
bool FTileMapEditorViewportClient::IsShowLayerGridChecked() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26874)

<a id="sym-26893"></a>

## FTileMapEditorViewportClient::ToggleShowMeshEdges

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 43 · prototype

```
void FTileMapEditorViewportClient::ToggleShowMeshEdges()
```

[Разбор связанной реализации](symbols-0027.md#sym-26875)

<a id="sym-26894"></a>

## FTileMapEditorViewportClient::IsShowMeshEdgesChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 44 · prototype

```
bool FTileMapEditorViewportClient::IsShowMeshEdgesChecked() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26876)

<a id="sym-26895"></a>

## FTileMapEditorViewportClient::ToggleShowTileMapStats

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 46 · prototype

```
void FTileMapEditorViewportClient::ToggleShowTileMapStats()
```

[Разбор связанной реализации](symbols-0027.md#sym-26877)

<a id="sym-26896"></a>

## FTileMapEditorViewportClient::IsShowTileMapStatsChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 47 · prototype

```
bool FTileMapEditorViewportClient::IsShowTileMapStatsChecked() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26878)

<a id="sym-26897"></a>

## FTileMapEditorViewportClient::FocusOnTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 50 · prototype

```
void FTileMapEditorViewportClient::FocusOnTileMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-26898"></a>

## FTileMapEditorViewportClient::NotifyTileMapBeingEditedHasChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 53 · prototype

```
void FTileMapEditorViewportClient::NotifyTileMapBeingEditedHasChanged()
```

[Разбор связанной реализации](symbols-0027.md#sym-26880)

Комментарий исходника

```
Invalidate any references to the tile map being edited; it has changed
```

<a id="sym-26899"></a>

## FTileMapEditorViewportClient::ActivateEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 56 · prototype

```
void FTileMapEditorViewportClient::ActivateEditMode()
```

[Разбор связанной реализации](symbols-0027.md#sym-26865)

Комментарий исходника

```
Note: Has to be delayed due to an unfortunate init ordering
```

<a id="sym-26900"></a>

## FTileMapEditorViewportClient::GetDesiredFocusBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 90 · prototype

```
FBox FTileMapEditorViewportClient::GetDesiredFocusBounds() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26881)

Комментарий исходника

```
FPaperEditorViewportClient interface
```

<a id="sym-26901"></a>

## FTileMapEditorViewportClient::GetTileMapBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 94 · function

```
UPaperTileMap * FTileMapEditorViewportClient::GetTileMapBeingEdited() const
```

AST · строки 94–97

```
96 Возвращает TileMapEditorPtr.Pin()->GetTileMapBeingEdited()
```

<a id="sym-26902"></a>

## FTileMapEditorViewportClient::DrawBoundsAsText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 99 · prototype

```
void FTileMapEditorViewportClient::DrawBoundsAsText(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,int32 & YPos)
```

[Разбор связанной реализации](symbols-0027.md#sym-26866)

<a id="sym-26903"></a>

## FTileMapEditorViewportClient::BeginTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 101 · prototype

```
void FTileMapEditorViewportClient::BeginTransaction(const FText & SessionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-26904"></a>

## FTileMapEditorViewportClient::EndTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileMapEditing/TileMapEditorViewportClient.h, строка 102 · prototype

```
void FTileMapEditorViewportClient::EndTransaction()
```

[Разбор связанной реализации](symbols-0027.md#sym-26879)

<a id="sym-26905"></a>

## FTileSetAssetTypeActions::FTileSetAssetTypeActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.cpp, строка 21 · function

```
FTileSetAssetTypeActions::FTileSetAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

AST · строки 21–24

```
22 Инициализирует — : MyAssetCategory(InAssetCategory)
23 Пустое тело функции.
```

<a id="sym-26906"></a>

## FTileSetAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.cpp, строка 26 · function

```
FText FTileSetAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "FTileSetAssetTypeActionsName", "Tile Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("FTileSetAssetTypeActionsName", "Tile Set")
```

<a id="sym-26907"></a>

## FTileSetAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.cpp, строка 31 · function

```
FColor FTileSetAssetTypeActions::GetTypeColor() const
```

AST · строки 31–34

```
33 Возвращает FColorList::Orange
```

<a id="sym-26908"></a>

## FTileSetAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.cpp, строка 36 · function

```
UClass * FTileSetAssetTypeActions::GetSupportedClass() const
```

Возвращает результат UPaperTileSet::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает UPaperTileSet::StaticClass()
```

<a id="sym-26909"></a>

## FTileSetAssetTypeActions::OpenAssetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.cpp, строка 41 · function

```
void FTileSetAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 41–53

```
43 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
45 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
47   Если (UPaperTileSet* TileSet = Cast<UPaperTileSet>(*ObjIt))
49     Объявляет — TSharedRef<FTileSetEditor> NewTileSetEditor(new FTileSetEditor());
50     Вызывает NewTileSetEditor->InitTileSetEditor(Mode, EditWithinLevelEditor, TileSet)
```

<a id="sym-26910"></a>

## FTileSetAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.cpp, строка 55 · function

```
uint32 FTileSetAssetTypeActions::GetCategories()
```

AST · строки 55–58

```
57 Возвращает MyAssetCategory
```

<a id="sym-26911"></a>

## FTileSetAssetTypeActions::GetActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.cpp, строка 60 · function

```
void FTileSetAssetTypeActions::GetActions(const TArray<UObject * > & InObjects,FToolMenuSection & Section)
```

AST · строки 60–82

```
62 Объявляет — TArray<TWeakObjectPtr<UPaperTileSet>> TileSets = GetTypedWeakObjectPtrs<UPaperTileSet>(InObjects);
64 Если (TileSets.Num() == 1)
66   Вызывает Section.AddMenuEntry( "TileSet_CreateTileMap", LOCTEXT("TileSet_CreateTileMap", "Create Tile Map"), LOCTEXT("TileSet_CreateTileMapTooltip", "Creates a tile map using the selected tile set as a guide for tile size, etc..."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.PaperTileSet"), FUIAction(FExecuteAction::CreateSP(this, &FTileSetAssetTypeActions::ExecuteCreateTileMap, TileSets[0])) )
74   Вызывает Section.AddMenuEntry( "TileSet_ConditionTileSet", LOCTEXT("TileSet_ConditionTileSet", "Condition Tile Sheet Texture"), LOCTEXT("TileSet_ConditionTileSetTooltip", "Conditions the tile sheet texture for the selected tile set by duplicating tile edges to create a buffer zone around each tile"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D"), FUIAction(FExecuteAction::CreateSP(this, &FTileSetAssetTypeActions::ExecutePadTileSetTexture, TileSets[0])) )
```

<a id="sym-26912"></a>

## FTileSetAssetTypeActions::ExecuteCreateTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.cpp, строка 84 · function

```
void FTileSetAssetTypeActions::ExecuteCreateTileMap(TWeakObjectPtr<UPaperTileSet> TileSetPtr)
```

AST · строки 84–113

```
86 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
87 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
88 Объявляет — const FString SuffixToIgnore(TEXT("Set"));
89 Объявляет — const FString TileMapSuffix(TEXT("Map"));
91 Если (UPaperTileSet* TileSet = TileSetPtr.Get())
94   Объявляет — FString EffectiveTileSetName = TileSet->GetName();
95   Вызывает EffectiveTileSetName.RemoveFromEnd(SuffixToIgnore)
97   Объявляет — const FString TileSetPathName = TileSet->GetOutermost()->GetPathName();
98   Объявляет — const FString LongPackagePath = FPackageName::GetLongPackagePath(TileSetPathName);
100   Объявляет — const FString NewTileMapDefaultPath = LongPackagePath / EffectiveTileSetName;
103   Объявляет — FString AssetName;
104   Объявляет — FString PackageName;
105   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(NewTileMapDefaultPath, TileMapSuffix, /*out*/ PackageName, /*out*/ AssetName)
106   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
109   Объявляет — UPaperTileMapFactory* TileMapFactory = NewObject<UPaperTileMapFactory>();
110   Записывает в TileMapFactory->InitialTileSet значение TileSet
111   Вызывает ContentBrowserModule.Get().CreateNewAsset(AssetName, PackagePath, UPaperTileMap::StaticClass(), TileMapFactory)
```

<a id="sym-26913"></a>

## FTileSetAssetTypeActions::ExecutePadTileSetTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.cpp, строка 115 · function

```
void FTileSetAssetTypeActions::ExecutePadTileSetTexture(TWeakObjectPtr<UPaperTileSet> TileSetPtr)
```

AST · строки 115–147

```
117 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
118 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
119 Объявляет — const UTileSetEditorSettings* TileSetEditorSettings = GetDefault<UTileSetEditorSettings>();
121 Если (UPaperTileSet* TileSet = TileSetPtr.Get())
123   Если (UTexture2D* TileSheetTexture = TileSet->GetTileSheetTexture())
125     Объявляет — const FString TileSheetSuffix(TEXT("Padded"));
126     Объявляет — const FString TileSheetPathName = TileSheetTexture->GetOutermost()->GetPathName();
127     Объявляет — const FString LongPackagePath = FPackageName::GetLongPackagePath(TileSheetPathName);
129     Объявляет — const FString EffectiveTileSheetName = TileSheetTexture->GetName();
130     Объявляет — const FString NewTileSheetDefaultPath = LongPackagePath / EffectiveTileSheetName;
133     Объявляет — FString AssetName;
134     Объявляет — FString PackageName;
135     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(NewTileSheetDefaultPath, TileSheetSuffix, /*out*/ PackageName, /*out*/ AssetName)
136     Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
139     Объявляет — UTileSheetPaddingFactory* TileSheetPaddingFactory = NewObject<UTileSheetPaddingFactory>();
140     Записывает в TileSheetPaddingFactory->SourceTileSet значение TileSet
141     Записывает в TileSheetPaddingFactory->ExtrusionAmount значение TileSetEditorSettings->ExtrusionAmount
142     Записывает в TileSheetPaddingFactory->bPadToPowerOf2 значение TileSetEditorSettings->bPadToPowerOf2
143     Записывает в TileSheetPaddingFactory->bFillWithTransparentBlack значение TileSetEditorSettings->bFillWithTransparentBlack
144     Вызывает ContentBrowserModule.Get().CreateNewAsset(AssetName, PackagePath, UTexture::StaticClass(), TileSheetPaddingFactory)
```

<a id="sym-26914"></a>

## FTileSetAssetTypeActions::FTileSetAssetTypeActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.h, строка 12 · prototype

```
FTileSetAssetTypeActions::FTileSetAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

[Разбор связанной реализации](symbols-0027.md#sym-26905)

<a id="sym-26915"></a>

## FTileSetAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.h, строка 15 · prototype

```
FText FTileSetAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26906)

Комментарий исходника

```
IAssetTypeActions interface
```

<a id="sym-26916"></a>

## FTileSetAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.h, строка 16 · prototype

```
FColor FTileSetAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26907)

<a id="sym-26917"></a>

## FTileSetAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.h, строка 17 · prototype

```
UClass * FTileSetAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26908)

<a id="sym-26918"></a>

## FTileSetAssetTypeActions::OpenAssetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.h, строка 18 · prototype

```
void FTileSetAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0027.md#sym-26909)

<a id="sym-26919"></a>

## FTileSetAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.h, строка 19 · prototype

```
uint32 FTileSetAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0027.md#sym-26910)

<a id="sym-26920"></a>

## FTileSetAssetTypeActions::GetActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.h, строка 20 · prototype

```
void FTileSetAssetTypeActions::GetActions(const TArray<UObject * > & InObjects,struct FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0027.md#sym-26911)

<a id="sym-26921"></a>

## FTileSetAssetTypeActions::ExecuteCreateTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.h, строка 27 · prototype

```
void FTileSetAssetTypeActions::ExecuteCreateTileMap(TWeakObjectPtr<UPaperTileSet> TileSetPtr)
```

[Разбор связанной реализации](symbols-0027.md#sym-26912)

<a id="sym-26922"></a>

## FTileSetAssetTypeActions::ExecutePadTileSetTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetAssetTypeActions.h, строка 28 · prototype

```
void FTileSetAssetTypeActions::ExecutePadTileSetTexture(TWeakObjectPtr<UPaperTileSet> TileSetPtr)
```

[Разбор связанной реализации](symbols-0027.md#sym-26913)

<a id="sym-26923"></a>

## STileSetPropertiesTabBody::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 46 · function

```
STileSetPropertiesTabBody::SLATE_BEGIN_ARGS(STileSetPropertiesTabBody)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-26924"></a>

## STileSetPropertiesTabBody::MakeEmbeddedInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 50 · function

```
TSharedRef<IDetailCustomization> STileSetPropertiesTabBody::MakeEmbeddedInstance()
```

AST · строки 50–65

```
52 Объявляет — TSharedRef<FTileSetDetailsCustomization> Customization = FTileSetDetailsCustomization::MakeEmbeddedInstance();
53 Записывает в CurrentCustomizationPtr значение Customization
56 Объявляет — TSharedPtr<FSingleTileEditorViewportClient> SingleTileEditor = TileSetEditorPtr.Pin()->GetSingleTileEditor();
58 Объявляет — const int32 TileIndex = SingleTileEditor->GetTileIndex();
59 Если (TileIndex != INDEX_NONE)
61   Вызывает Customization->OnTileIndexChanged(TileIndex, INDEX_NONE)
64 Возвращает Customization
```

<a id="sym-26925"></a>

## STileSetPropertiesTabBody::OnTileIndexChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 67 · function

```
void STileSetPropertiesTabBody::OnTileIndexChanged(int32 NewIndex,int32 OldIndex)
```

AST · строки 67–73

```
69 Если (FTileSetDetailsCustomization* CurrentCustomization = CurrentCustomizationPtr.Pin().Get())
71   Вызывает CurrentCustomization->OnTileIndexChanged(NewIndex, OldIndex)
```

<a id="sym-26926"></a>

## STileSetPropertiesTabBody::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 83 · function

```
void STileSetPropertiesTabBody::Construct(const FArguments & InArgs,TSharedPtr<FTileSetEditor> InTileSetEditor)
```

AST · строки 83–96

```
85 Записывает в TileSetEditorPtr значение InTileSetEditor
87 Вызывает SSingleObjectDetailsPanel::Construct(SSingleObjectDetailsPanel::FArguments().HostCommandList(InTileSetEditor->GetToolkitCommands()).HostTabManager(InTileSetEditor->GetTabManager()))
90 Объявляет — TSharedPtr<FSingleTileEditorViewportClient> SingleTileEditor = TileSetEditorPtr.Pin()->GetSingleTileEditor();
91 Вызывает SingleTileEditor->GetOnSingleTileIndexChanged().AddSP(this, &STileSetPropertiesTabBody::OnTileIndexChanged)
94 Объявляет — FOnGetDetailCustomizationInstance LayoutTileSetDetails = FOnGetDetailCustomizationInstance::CreateSP(this, &STileSetPropertiesTabBody::MakeEmbeddedInstance);
95 Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UPaperTileSet::StaticClass(), LayoutTileSetDetails)
```

<a id="sym-26927"></a>

## STileSetPropertiesTabBody::GetObjectToObserve

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 99 · function

```
UObject * STileSetPropertiesTabBody::GetObjectToObserve() const
```

AST · строки 99–102

```
101 Возвращает TileSetEditorPtr.Pin()->GetTileSetBeingEdited()
```

<a id="sym-26928"></a>

## STileSetPropertiesTabBody::PopulateSlot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 104 · function

```
TSharedRef<SWidget> STileSetPropertiesTabBody::PopulateSlot(TSharedRef<SWidget> PropertyEditorWidget)
```

AST · строки 104–112

```
106 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ PropertyEditorWidget ]
```

<a id="sym-26929"></a>

## FTileSetEditor::FTileSetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 119 · function

```
FTileSetEditor::FTileSetEditor()
```

AST · строки 119–126

```
120 Инициализирует — : TileSetBeingEdited(nullptr) , bUseAlternateLayout(false)
124 Объявляет — FCoreUObjectDelegates::FOnObjectPropertyChanged::FDelegate OnPropertyChangedDelegate = FCoreUObjectDelegates::FOnObjectPropertyChanged::FDelegate::CreateRaw(this, &FTileSetEditor::OnPropertyChanged);
125 Записывает в OnPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.Add(OnPropertyChangedDelegate)
```

<a id="sym-26930"></a>

## FTileSetEditor::~FTileSetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 128 · function

```
FTileSetEditor::~FTileSetEditor()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.Remove с аргументами OnPropertyChangedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 128–132

```
131 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnPropertyChangedHandle)
```

<a id="sym-26931"></a>

## FTileSetEditor::RegisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 134 · function

```
void FTileSetEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 134–157

```
136 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_TileSetEditor", "Tile Set Editor"))
137 Объявляет — TSharedRef<FWorkspaceItem> WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
139 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
141 Вызывает InTabManager->RegisterTabSpawner(FTileSetEditorTabs::TextureViewID, FOnSpawnTab::CreateSP(this, &FTileSetEditor::SpawnTab_TextureView)) .SetDisplayName(LOCTEXT("TextureViewTabMenu_Description", "Tile Set View")) .SetTooltipText(LOCTEXT("TextureViewTabMenu_ToolTip", "Shows the tile set viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
147 Вызывает InTabManager->RegisterTabSpawner(FTileSetEditorTabs::DetailsID, FOnSpawnTab::CreateSP(this, &FTileSetEditor::SpawnTab_Details)) .SetDisplayName(LOCTEXT("DetailsTabLabel", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
152 Вызывает InTabManager->RegisterTabSpawner(FTileSetEditorTabs::SingleTileEditorID, FOnSpawnTab::CreateSP(this, &FTileSetEditor::SpawnTab_SingleTileEditor)) .SetDisplayName(LOCTEXT("SingleTileEditTabMenu_Description", "Single Tile Editor")) .SetTooltipText(LOCTEXT("SingleTileEditTabMenu_ToolTip", "Shows the single tile editor viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
```

<a id="sym-26932"></a>

## FTileSetEditor::UnregisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 159 · function

```
void FTileSetEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 159–166

```
161 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
163 Вызывает InTabManager->UnregisterTabSpawner(FTileSetEditorTabs::TextureViewID)
164 Вызывает InTabManager->UnregisterTabSpawner(FTileSetEditorTabs::DetailsID)
165 Вызывает InTabManager->UnregisterTabSpawner(FTileSetEditorTabs::SingleTileEditorID)
```

<a id="sym-26933"></a>

## FTileSetEditor::InitTileSetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 168 · function

```
void FTileSetEditor::InitTileSetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UPaperTileSet * InitTileSet)
```

AST · строки 168–200

```
170 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseOtherEditors(InitTileSet, this)
171 Записывает в TileSetBeingEdited значение InitTileSet
173 Записывает в TileSetViewport значение SNew(STileSetSelectorViewport, InitTileSet, /*EdMode=*/ nullptr)
174 Записывает в TileEditorViewportClient значение MakeShareable(new FSingleTileEditorViewportClient(InitTileSet))
175 Вызывает TileSetViewport->GetTileSelectionChanged().AddRaw(TileEditorViewportClient.Get(), &FSingleTileEditorViewportClient::OnTileSelectionRegionChanged)
177 Записывает в TileEditorViewport значение SNew(SSingleTileEditorViewport, TileEditorViewportClient)
179 Вызывает FTileSetEditorCommands::Register()
180 Вызывает FSpriteGeometryEditCommands::Register()
182 Вызывает BindCommands()
183 Вызывает CreateLayouts()
186 Объявляет — TSharedRef<FTabManager::FLayout> StartupLayout = GetDesiredLayout();
187 Вызывает InitAssetEditor(Mode, InitToolkitHost, TileSetEditorAppName, StartupLayout, /*bCreateDefaultStandaloneMenu=*/ true, /*bCreateDefaultToolbar=*/ true, InitTileSet)
189 Вызывает TileEditorViewportClient->ActivateEditMode(TileEditorViewport->GetCommandList())
190 Если (FEditorModeTools* const ModeTools = TileEditorViewportClient->GetModeTools())
193   Вызывает ModeTools->SetSupportsViewportITF(false)
197 Вызывает ExtendMenu()
198 Вызывает ExtendToolbar()
199 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-26934"></a>

## FTileSetEditor::SpawnTab_TextureView

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 202 · function

```
TSharedRef<SDockTab> FTileSetEditor::SpawnTab_TextureView(const FSpawnTabArgs & Args)
```

AST · строки 202–209

```
204 Возвращает SNew(SDockTab) .Label(LOCTEXT("TextureViewTabLabel", "Tile Set View")) [ TileSetViewport.ToSharedRef() ]
```

<a id="sym-26935"></a>

## FTileSetEditor::SpawnTab_Details

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 211 · function

```
TSharedRef<SDockTab> FTileSetEditor::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 211–220

```
213 Объявляет — TSharedPtr<FTileSetEditor> TileSetEditorPtr = SharedThis(this);
215 Возвращает SNew(SDockTab) .Label(LOCTEXT("DetailsTabLabel", "Details")) [ SNew(STileSetPropertiesTabBody, TileSetEditorPtr) ]
```

<a id="sym-26936"></a>

## FTileSetEditor::SpawnTab_SingleTileEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 222 · function

```
TSharedRef<SDockTab> FTileSetEditor::SpawnTab_SingleTileEditor(const FSpawnTabArgs & Args)
```

AST · строки 222–231

```
224 Объявляет — TSharedPtr<FTileSetEditor> TileSetEditorPtr = SharedThis(this);
226 Возвращает SNew(SDockTab) .Label(LOCTEXT("SingleTileEditTabLabel", "Single Tile Editor")) [ TileEditorViewport.ToSharedRef() ]
```

<a id="sym-26937"></a>

## FTileSetEditor::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 233 · function

```
void FTileSetEditor::BindCommands()
```

AST · строки 233–243

```
235 Объявляет — const TSharedRef<FUICommandList>& CommandList = GetToolkitCommands();
237 Вызывает FTileSetEditorCommands::Register()
238 Объявляет — const FTileSetEditorCommands& Commands = FTileSetEditorCommands::Get();
240 Вызывает CommandList->MapAction( Commands.SwapTileSetEditorViewports, FExecuteAction::CreateSP(this, &FTileSetEditor::ToggleActiveLayout))
```

<a id="sym-26938"></a>

## FTileSetEditor::ExtendMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 245 · function

```
void FTileSetEditor::ExtendMenu()
```

AST · строки 245–247

```
246 Пустое тело функции.
```

<a id="sym-26939"></a>

## FTileSetEditor::ExtendToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 249 · function

```
void FTileSetEditor::ExtendToolbar()
```

AST · строки 249–294

```
251 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("TileHighlights"); { ToolbarBuilder.AddToolBarButton(FTileSetEditorCommands::Get().SetShowTilesWithCollision); ToolbarBuilder.AddToolBarButton(FTileSetEditorCommands::Get().SetShowTilesWithMetaData); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Actions"); { ToolbarBuilder.AddToolBarButton(FTileSetEditorCommands::Get().SetShowTileStats); ToolbarBuilder.AddToolBarButton(FTileSetEditorCommands::Get().ApplyCollisionEdits); ToolbarBuilder.AddToolBarButton(FTileSetEditorCommands::Get().SwapTileSetEditorViewports); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Tools"); { ToolbarBuilder.AddToolBarButton(FSpriteGeometryEditCommands::Get().AddBoxShape); ToolbarBuilder.AddToolBarButton(FSpriteGeometryEditCommands::Get().ToggleAddPolygonMode); ToolbarBuilder.AddToolBarButton(FSpriteGeometryEditCommands::Get().AddCircleShape); ToolbarBuilder.AddToolBarButton(FSpriteGeometryEditCommands::Get().SnapAllVertices); } ToolbarBuilder.EndSection(); } }
281 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
283 Вызывает ToolkitCommands->Append(TileEditorViewport->GetCommandList().ToSharedRef())
284 Вызывает ToolkitCommands->Append(TileSetViewport->GetCommandList().ToSharedRef())
286 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, ToolkitCommands, FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar) )
293 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-26940"></a>

## FTileSetEditor::ExtendToolbar::Local::FillToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 253 · function

```
void FTileSetEditor::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 253–278

```
255 Вызывает ToolbarBuilder.BeginSection("TileHighlights")
257 Вызывает ToolbarBuilder.AddToolBarButton(FTileSetEditorCommands::Get().SetShowTilesWithCollision)
258 Вызывает ToolbarBuilder.AddToolBarButton(FTileSetEditorCommands::Get().SetShowTilesWithMetaData)
260 Вызывает ToolbarBuilder.EndSection()
262 Вызывает ToolbarBuilder.BeginSection("Actions")
264 Вызывает ToolbarBuilder.AddToolBarButton(FTileSetEditorCommands::Get().SetShowTileStats)
265 Вызывает ToolbarBuilder.AddToolBarButton(FTileSetEditorCommands::Get().ApplyCollisionEdits)
266 Вызывает ToolbarBuilder.AddToolBarButton(FTileSetEditorCommands::Get().SwapTileSetEditorViewports)
268 Вызывает ToolbarBuilder.EndSection()
270 Вызывает ToolbarBuilder.BeginSection("Tools")
272 Вызывает ToolbarBuilder.AddToolBarButton(FSpriteGeometryEditCommands::Get().AddBoxShape)
273 Вызывает ToolbarBuilder.AddToolBarButton(FSpriteGeometryEditCommands::Get().ToggleAddPolygonMode)
274 Вызывает ToolbarBuilder.AddToolBarButton(FSpriteGeometryEditCommands::Get().AddCircleShape)
275 Вызывает ToolbarBuilder.AddToolBarButton(FSpriteGeometryEditCommands::Get().SnapAllVertices)
277 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-26941"></a>

## FTileSetEditor::CreateEditorModeManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 296 · function

```
void FTileSetEditor::CreateEditorModeManager()
```

AST с фрагментами · строки 296–302

```
298 Вызывает check(TileEditorViewportClient.IsValid())
299 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TileEditorViewportClient->TakeOwnershipOfModeManager(EditorModeManager);
301 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-26942"></a>

## FTileSetEditor::OnPropertyChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 304 · function

```
void FTileSetEditor::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 304–311

```
306 Если (ObjectBeingModified == TileSetBeingEdited)
308   Вызывает TileEditorViewportClient->SetTileIndex(TileEditorViewportClient->GetTileIndex())
309   Вызывает TileSetViewport->RefreshSelectionRectangle()
```

<a id="sym-26943"></a>

## FTileSetEditor::CreateLayouts

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 313 · function

```
void FTileSetEditor::CreateLayouts()
```

AST · строки 313–392

```
316 Записывает в TileSelectorPreferredLayout значение FTabManager::NewLayout("Standalone_TileSetEditor_Layout_v5") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(FTileSetEditorTabs::TextureViewID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.4f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(FTileSetEditorTabs::SingleTileEditorID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(true) ->AddTab(FTileSetEditorTabs::DetailsID, ETabState::OpenedTab) ) ) ) )
355 Записывает в SingleTileEditorPreferredLayout значение FTabManager::NewLayout("Standalone_TileSetEditor_AlternateLayout_v2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(FTileSetEditorTabs::SingleTileEditorID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.4f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(FTileSetEditorTabs::TextureViewID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(true) ->AddTab(FTileSetEditorTabs::DetailsID, ETabState::OpenedTab) ) ) ) )
```

<a id="sym-26944"></a>

## FTileSetEditor::ToggleActiveLayout

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 394 · function

```
void FTileSetEditor::ToggleActiveLayout()
```

AST · строки 394–407

```
397 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, GetTabManager()->PersistLayout())
400 Записывает в bUseAlternateLayout значение !bUseAlternateLayout
402 Объявляет — TSharedRef<FTabManager::FLayout> NewLayout = GetDesiredLayout();
403 Вызывает FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, NewLayout)
406 Вызывает RestoreFromLayout(NewLayout)
```

<a id="sym-26945"></a>

## FTileSetEditor::GetDesiredLayout

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 409 · function

```
TSharedRef<FTabManager::FLayout> FTileSetEditor::GetDesiredLayout() const
```

AST · строки 409–412

```
411 Возвращает bUseAlternateLayout ? SingleTileEditorPreferredLayout.ToSharedRef() : TileSelectorPreferredLayout.ToSharedRef()
```

<a id="sym-26946"></a>

## FTileSetEditor::GetToolkitFName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 414 · function

```
FName FTileSetEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "TileSetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает FName("TileSetEditor")
```

<a id="sym-26947"></a>

## FTileSetEditor::GetBaseToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 419 · function

```
FText FTileSetEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "TileSet Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает LOCTEXT( "AppLabel", "TileSet Editor" )
```

<a id="sym-26948"></a>

## FTileSetEditor::GetToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 424 · function

```
FText FTileSetEditor::GetToolkitName() const
```

AST · строки 424–427

```
426 Возвращает FText::FromString(TileSetBeingEdited->GetName())
```

<a id="sym-26949"></a>

## FTileSetEditor::GetToolkitToolTipText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 429 · function

```
FText FTileSetEditor::GetToolkitToolTipText() const
```

Возвращает результат FAssetEditorToolkit::GetToolTipTextForObject с аргументами TileSetBeingEdited. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает FAssetEditorToolkit::GetToolTipTextForObject(TileSetBeingEdited)
```

<a id="sym-26950"></a>

## FTileSetEditor::GetWorldCentricTabPrefix

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 434 · function

```
FString FTileSetEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "TileSetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает TEXT("TileSetEditor")
```

<a id="sym-26951"></a>

## FTileSetEditor::GetWorldCentricTabColorScale

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 439 · function

```
FLinearColor FTileSetEditor::GetWorldCentricTabColorScale() const
```

AST · строки 439–442

```
441 Возвращает FLinearColor::White
```

<a id="sym-26952"></a>

## FTileSetEditor::GetDocumentationLink

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 444 · function

```
FString FTileSetEditor::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "AnimatingObjects/Paper2D/TileMaps". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает TEXT("AnimatingObjects/Paper2D/TileMaps")
```

<a id="sym-26953"></a>

## FTileSetEditor::OnToolkitHostingStarted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 449 · function

```
void FTileSetEditor::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 449–457

```
450 Пустое тело функции.
```

<a id="sym-26954"></a>

## FTileSetEditor::OnToolkitHostingFinished

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 459 · function

```
void FTileSetEditor::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 459–463

```
460 Пустое тело функции.
```

<a id="sym-26955"></a>

## FTileSetEditor::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.cpp, строка 465 · function

```
void FTileSetEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами TileSetBeingEdited. Сам вызов записан как отдельная инструкция.

AST · строки 465–468

```
467 Вызывает Collector.AddReferencedObject(TileSetBeingEdited)
```

<a id="sym-26956"></a>

## FTileSetEditor::FTileSetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 19 · prototype

```
FTileSetEditor::FTileSetEditor()
```

[Разбор связанной реализации](symbols-0027.md#sym-26929)

<a id="sym-26957"></a>

## FTileSetEditor::~FTileSetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 20 · prototype

```
FTileSetEditor::~FTileSetEditor()
```

[Разбор связанной реализации](symbols-0027.md#sym-26930)

<a id="sym-26958"></a>

## FTileSetEditor::RegisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 23 · prototype

```
void FTileSetEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0027.md#sym-26931)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-26959"></a>

## FTileSetEditor::UnregisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 24 · prototype

```
void FTileSetEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0027.md#sym-26932)

<a id="sym-26960"></a>

## FTileSetEditor::GetToolkitFName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 28 · prototype

```
FName FTileSetEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26946)

Комментарий исходника

```
FAssetEditorToolkit
```

<a id="sym-26961"></a>

## FTileSetEditor::GetBaseToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 29 · prototype

```
FText FTileSetEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26947)

<a id="sym-26962"></a>

## FTileSetEditor::GetToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 30 · prototype

```
FText FTileSetEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26948)

<a id="sym-26963"></a>

## FTileSetEditor::GetToolkitToolTipText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 31 · prototype

```
FText FTileSetEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26949)

<a id="sym-26964"></a>

## FTileSetEditor::GetWorldCentricTabColorScale

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 32 · prototype

```
FLinearColor FTileSetEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26951)

<a id="sym-26965"></a>

## FTileSetEditor::GetWorldCentricTabPrefix

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 33 · prototype

```
FString FTileSetEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26950)

<a id="sym-26966"></a>

## FTileSetEditor::GetDocumentationLink

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 34 · prototype

```
FString FTileSetEditor::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26952)

<a id="sym-26967"></a>

## FTileSetEditor::OnToolkitHostingStarted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 35 · prototype

```
void FTileSetEditor::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0027.md#sym-26953)

<a id="sym-26968"></a>

## FTileSetEditor::OnToolkitHostingFinished

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 36 · prototype

```
void FTileSetEditor::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0027.md#sym-26954)

<a id="sym-26969"></a>

## FTileSetEditor::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 40 · prototype

```
void FTileSetEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0027.md#sym-26955)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-26970"></a>

## FTileSetEditor::GetReferencerName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 41 · function

```
FString FTileSetEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTileSetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("FTileSetEditor")
```

<a id="sym-26971"></a>

## FTileSetEditor::InitTileSetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 48 · prototype

```
void FTileSetEditor::InitTileSetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UPaperTileSet * InitTileSet)
```

[Разбор связанной реализации](symbols-0027.md#sym-26933)

<a id="sym-26972"></a>

## FTileSetEditor::GetTileSetBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 50 · function

```
UPaperTileSet * FTileSetEditor::GetTileSetBeingEdited() const
```

AST · строки 50–50

```
50 Возвращает TileSetBeingEdited
```

<a id="sym-26973"></a>

## FTileSetEditor::GetSingleTileEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 52 · function

```
TSharedPtr<FSingleTileEditorViewportClient> FTileSetEditor::GetSingleTileEditor() const
```

AST · строки 52–52

```
52 Возвращает TileEditorViewportClient
```

<a id="sym-26974"></a>

## FTileSetEditor::SpawnTab_TextureView

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 55 · prototype

```
TSharedRef<class SDockTab> FTileSetEditor::SpawnTab_TextureView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0027.md#sym-26934)

<a id="sym-26975"></a>

## FTileSetEditor::SpawnTab_Details

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 56 · prototype

```
TSharedRef<class SDockTab> FTileSetEditor::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0027.md#sym-26935)

<a id="sym-26976"></a>

## FTileSetEditor::SpawnTab_SingleTileEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 57 · prototype

```
TSharedRef<class SDockTab> FTileSetEditor::SpawnTab_SingleTileEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0027.md#sym-26936)

<a id="sym-26977"></a>

## FTileSetEditor::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 59 · prototype

```
void FTileSetEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0027.md#sym-26937)

<a id="sym-26978"></a>

## FTileSetEditor::ExtendMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 60 · prototype

```
void FTileSetEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-0027.md#sym-26938)

<a id="sym-26979"></a>

## FTileSetEditor::ExtendToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 61 · prototype

```
void FTileSetEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0027.md#sym-26939)

<a id="sym-26980"></a>

## FTileSetEditor::CreateEditorModeManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 62 · prototype

```
void FTileSetEditor::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-0027.md#sym-26941)

<a id="sym-26981"></a>

## FTileSetEditor::OnPropertyChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 64 · prototype

```
void FTileSetEditor::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0027.md#sym-26942)

<a id="sym-26982"></a>

## FTileSetEditor::CreateLayouts

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 66 · prototype

```
void FTileSetEditor::CreateLayouts()
```

[Разбор связанной реализации](symbols-0027.md#sym-26943)

<a id="sym-26983"></a>

## FTileSetEditor::ToggleActiveLayout

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 67 · prototype

```
void FTileSetEditor::ToggleActiveLayout()
```

[Разбор связанной реализации](symbols-0027.md#sym-26944)

<a id="sym-26984"></a>

## FTileSetEditor::GetDesiredLayout

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor.h, строка 69 · prototype

```
TSharedRef<FTabManager::FLayout> FTileSetEditor::GetDesiredLayout() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26945)

<a id="sym-26985"></a>

## STileSetEditorViewportToolbar::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 22 · function

```
STileSetEditorViewportToolbar::SLATE_BEGIN_ARGS(STileSetEditorViewportToolbar)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-26986"></a>

## STileSetEditorViewportToolbar::SLATE_END_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 23 · prototype

```
STileSetEditorViewportToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-26987"></a>

## STileSetEditorViewportToolbar::GenerateShowMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 28 · prototype

```
TSharedRef<SWidget> STileSetEditorViewportToolbar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26989)

Комментарий исходника

```
SCommonEditorViewportToolbarBase interface
```

<a id="sym-26988"></a>

## STileSetEditorViewportToolbar::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 32 · function

```
void STileSetEditorViewportToolbar::Construct(const FArguments & InArgs,TSharedPtr<class ICommonEditorViewportToolbarInfoProvider> InInfoProvider)
```

AST · строки 32–35

```
34 Вызывает SCommonEditorViewportToolbarBase::Construct(SCommonEditorViewportToolbarBase::FArguments(), InInfoProvider)
```

<a id="sym-26989"></a>

## STileSetEditorViewportToolbar::GenerateShowMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 37 · function

```
TSharedRef<SWidget> STileSetEditorViewportToolbar::GenerateShowMenu() const
```

AST · строки 37–51

```
39 Вызывает GetInfoProvider().OnFloatingButtonClicked()
41 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
43 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
44 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
46 Вызывает ShowMenuBuilder.AddMenuEntry(FSpriteGeometryEditCommands::Get().SetShowNormals)
47 Вызывает ShowMenuBuilder.AddMenuEntry(FTileSetEditorCommands::Get().SetShowGrid)
50 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-26990"></a>

## SSingleTileEditorViewport::~SSingleTileEditorViewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 56 · function

```
SSingleTileEditorViewport::~SSingleTileEditorViewport()
```

Передаёт управление TypedViewportClient.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает TypedViewportClient.Reset()
```

<a id="sym-26991"></a>

## SSingleTileEditorViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 61 · function

```
void SSingleTileEditorViewport::Construct(const FArguments & InArgs,TSharedPtr<class FSingleTileEditorViewportClient> InViewportClient)
```

AST · строки 61–103

```
63 Записывает в TypedViewportClient значение InViewportClient
65 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
67 Объявляет — TSharedRef<SWidget> ParentContents = ChildSlot.GetWidget();
69 Операция — this->ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ ParentContents ] +SOverlay::Slot() .VAlign(VAlign_Bottom) [ SNew(SBorder) .BorderImage(FPaperStyle::Get()->GetBrush("Paper2D.Common.ViewportTitleBackground")) .HAlign(HAlign_Fill) .Visibility(EVisibility::HitTestInvisible) [ SNew(SVerticalBox) // Title text/icon +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .TextStyle(FPaperStyle::Get(), "Paper2D.Common.ViewportTitleTextStyle") .Text(this, &SSingleTileEditorViewport::GetTitleText) ] ] ] ] ]
```

<a id="sym-26992"></a>

## SSingleTileEditorViewport::BuildViewportToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 105 · function

```
TSharedPtr<SWidget> SSingleTileEditorViewport::BuildViewportToolbar()
```

AST · строки 105–108

```
107 Возвращает SNew(STileSetEditorViewportToolbar, SharedThis(this))
```

<a id="sym-26993"></a>

## SSingleTileEditorViewport::MakeEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 110 · function

```
TSharedRef<FEditorViewportClient> SSingleTileEditorViewport::MakeEditorViewportClient()
```

Возвращает результат TypedViewportClient.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает TypedViewportClient.ToSharedRef()
```

<a id="sym-26994"></a>

## SSingleTileEditorViewport::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 115 · function

```
void SSingleTileEditorViewport::BindCommands()
```

AST · строки 115–141

```
117 Вызывает SEditorViewport::BindCommands()
119 Вызывает FTileSetEditorCommands::Register()
120 Объявляет — const FTileSetEditorCommands& Commands = FTileSetEditorCommands::Get();
122 Объявляет — TSharedRef<FSingleTileEditorViewportClient> EditorViewportClientRef = TypedViewportClient.ToSharedRef();
125 Вызывает CommandList->MapAction( Commands.SetShowGrid, FExecuteAction::CreateSP(EditorViewportClientRef, &FEditorViewportClient::SetShowGrid), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FEditorViewportClient::IsSetShowGridChecked))
131 Вызывает CommandList->MapAction( Commands.SetShowTileStats, FExecuteAction::CreateSP(EditorViewportClientRef, &FSingleTileEditorViewportClient::ToggleShowStats), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FSingleTileEditorViewportClient::IsShowStatsChecked))
138 Вызывает CommandList->MapAction( Commands.ApplyCollisionEdits, FExecuteAction::CreateSP(EditorViewportClientRef, &FSingleTileEditorViewportClient::ApplyCollisionGeometryEdits))
```

<a id="sym-26995"></a>

## SSingleTileEditorViewport::OnFocusViewportToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 143 · function

```
void SSingleTileEditorViewport::OnFocusViewportToSelection()
```

Передаёт управление TypedViewportClient->RequestFocusOnSelection с аргументами /*bInstant=*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает TypedViewportClient->RequestFocusOnSelection(/*bInstant=*/ false)
```

<a id="sym-26996"></a>

## SSingleTileEditorViewport::GetViewportWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 148 · function

```
TSharedRef<class SEditorViewport> SSingleTileEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает SharedThis(this)
```

<a id="sym-26997"></a>

## SSingleTileEditorViewport::GetExtenders

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 153 · function

```
TSharedPtr<FExtender> SSingleTileEditorViewport::GetExtenders() const
```

AST · строки 153–157

```
155 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
156 Возвращает Result
```

<a id="sym-26998"></a>

## SSingleTileEditorViewport::OnFloatingButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 159 · function

```
void SSingleTileEditorViewport::OnFloatingButtonClicked()
```

AST · строки 159–161

```
160 Пустое тело функции.
```

<a id="sym-26999"></a>

## SSingleTileEditorViewport::GetTitleText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.cpp, строка 163 · function

```
FText SSingleTileEditorViewport::GetTitleText() const
```

AST · строки 163–177

```
165 Объявляет — const int32 CurrentTileIndex = TypedViewportClient->GetTileIndex();
166 Если (CurrentTileIndex != INDEX_NONE)
168   Объявляет — FNumberFormattingOptions NoGroupingFormat;
169   Вызывает NoGroupingFormat.SetUseGrouping(false)
171   Возвращает FText::Format(LOCTEXT("SingleTileEditorViewportTitle", "Editing tile #{0}"), FText::AsNumber(CurrentTileIndex, &NoGroupingFormat))
173 Иначе
175   Возвращает LOCTEXT("SingleTileEditorViewportTitle_NoTile", "Tile Editor - Select a tile")
```

<a id="sym-27000"></a>

## SSingleTileEditorViewport::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 17 · function

```
SSingleTileEditorViewport::SLATE_BEGIN_ARGS(SSingleTileEditorViewport)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

