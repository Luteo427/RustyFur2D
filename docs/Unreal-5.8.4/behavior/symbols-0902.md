# Записи 901001–902000

[По модулям](README.md) · [Предыдущий том](symbols-0901.md) · [Следующий том](symbols-0903.md)

<a id="sym-901001"></a>

## USVGFillComponent::ApplySimplifyAndBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 94 · prototype

```
void USVGFillComponent::ApplySimplifyAndBevel()
```

[Разбор связанной реализации](symbols-0901.md#sym-900979)

<a id="sym-901002"></a>

## USVGFillComponent::ApplyFinalMeshChanges

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 97 · prototype

```
void USVGFillComponent::ApplyFinalMeshChanges()
```

[Разбор связанной реализации](symbols-0901.md#sym-900981)

Комментарий исходника

```
Applies all changes after extrusion. Includes beveling.
```

<a id="sym-901003"></a>

## USVGFillComponent::ApplyFillExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 100 · prototype

```
void USVGFillComponent::ApplyFillExtrude()
```

[Разбор связанной реализации](symbols-0901.md#sym-900980)

Комментарий исходника

```
Applies all changes from extrusion on.
```

<a id="sym-901004"></a>

## USVGFillComponent::ApplyFillBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 103 · prototype

```
void USVGFillComponent::ApplyFillBevel()
```

[Разбор связанной реализации](symbols-0901.md#sym-900982)

Комментарий исходника

```
Applies changes from extrude on.
```

<a id="sym-901005"></a>

## USVGStrokeComponent::GenerateStrokeMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 16 · function

```
void USVGStrokeComponent::GenerateStrokeMesh(const FSVGStrokeParameters & InStrokeParameters)
```

AST · строки 16–49

```
18 Записывает в SVGColor значение InStrokeParameters.InColor
19 Записывает в Color значение SVGColor
20 Записывает в bStrokeIsClosed значение InStrokeParameters.bIsClosed
21 Записывает в bStrokeIsClockwise значение InStrokeParameters.bIsClockwise
22 Записывает в StrokePoints значение InStrokeParameters.StrokePoints
23 Записывает в StrokeThickness значение InStrokeParameters.Thickness
24 Записывает в DefaultExtrude значение InStrokeParameters.Extrude
25 Записывает в Extrude значение DefaultExtrude
26 Записывает в JoinStyle значение InStrokeParameters.JoinStyle
27 Записывает в bSVGIsUnlit значение InStrokeParameters.bUnlit
29 Вызывает SetCastShadow(InStrokeParameters.bCastShadow)
31 Записывает в ExtrudeDirection значение FVector::ForwardVector
34 Если (bStrokeIsClockwise)
36   Вызывает Algo::Reverse(StrokePoints)
37   Записывает в bStrokeIsClockwise значение false
40 Если (StrokePoints.Num() > 3)
42   Если (StrokePoints[0] == StrokePoints.Last())
44     Записывает в bStrokeIsClosed значение true
48 Вызывает GenerateStrokeMeshInternal()
```

<a id="sym-901006"></a>

## USVGStrokeComponent::SetJointStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 51 · function

```
void USVGStrokeComponent::SetJointStyle(EPolygonOffsetJoinType InJoinStyle)
```

Выполняет присваивание JoinStyle из InJoinStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в JoinStyle значение InJoinStyle
```

<a id="sym-901007"></a>

## USVGStrokeComponent::SetStrokeWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 56 · function

```
void USVGStrokeComponent::SetStrokeWidth(float InStrokesWidth)
```

AST · строки 56–64

```
58 Если (InStrokesWidth != StrokeThickness)
60   Записывает в StrokeThickness значение InStrokesWidth
62   Вызывает GenerateStrokeMeshInternal()
```

<a id="sym-901008"></a>

## USVGStrokeComponent::PostTransacted

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 67 · function

```
void USVGStrokeComponent::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 67–81

```
69 Вызывает Super::PostTransacted(TransactionEvent)
71 Если (TransactionEvent.HasPropertyChanges() && TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
73   Объявляет — const TArray<FName>& ChangedProperties = TransactionEvent.GetChangedProperties();
75   Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(USVGStrokeComponent, StrokeThickness)) || ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(USVGStrokeComponent, JoinStyle)))
78     Вызывает GenerateStrokeMeshInternal()
```

<a id="sym-901009"></a>

## USVGStrokeComponent::GenerateStrokeMeshInternal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 84 · function

```
void USVGStrokeComponent::GenerateStrokeMeshInternal()
```

AST · строки 84–108

```
86 Объявляет — UDynamicMesh* StrokeMesh = GetDynamicMesh();
87 Если (!StrokeMesh)
89   Завершает вызов без значения
92 Вызывает StrokeMesh->Reset()
93 Вызывает GenerateMainStrokeGeometry(StrokeThickness, MinExtrudeValue + Extrude)
95 Если (JoinStyle == EPolygonOffsetJoinType::Square)
97   Вызывает CleanupStrokeMesh()
100 Вызывает CreateSVGMaterialInstance()
101 Вызывает ApplySimpleUVPlanarProjection()
102 Вызывает CenterMesh()
104 Вызывает StoreCurrentMesh()
105 Вызывает ApplyScale()
107 Вызывает RegisterDelegates()
```

<a id="sym-901010"></a>

## USVGStrokeComponent::GenerateMainStrokeGeometry

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 110 · function

```
void USVGStrokeComponent::GenerateMainStrokeGeometry(float InThickness,float InExtrude)
```

AST · строки 110–216

```
112 Объявляет — UDynamicMesh* StrokeMesh = GetDynamicMesh();
113 Если (!StrokeMesh)
115   Завершает вызов без значения
118 Объявляет — TArray<FVector2d> StrokePoints2d;
119 Вызывает StrokePoints2d.Reserve(StrokePoints.Num())
120 Вызывает Algo::Transform(StrokePoints, StrokePoints2d, [](const FVector& InPoint) { return FVector2d(InPoint.Z, InPoint.Y); })
125 Объявляет — TArray<UE::Geometry::FGeneralPolygon2d> StrokePathToExtrude_Offset;
126 Объявляет — TArray<UE::Geometry::FGeneralPolygon2d> StrokePathToExtrude_Inset;
128 Объявляет — UE::Geometry::FPolygon2d StrokePathToExtrude(StrokePoints2d);
130 Объявляет — float OffsetDelta = InThickness;
132 Если (bStrokeIsClosed)
134   Обновляет OffsetDelta операцией *= с 0.5f
138 Объявляет — UE::Geometry::EPolygonOffsetEndType EndCapType = UE::Geometry::EPolygonOffsetEndType::Polygon;
141 Если (!bStrokeIsClosed)
143   Выбор ветви — switch (JoinStyle)
145     Ветка EPolygonOffsetJoinType::Square
146       Записывает в EndCapType значение UE::Geometry::EPolygonOffsetEndType::Square
147       Выходит из ближайшего цикла или switch — break;
149     Ветка EPolygonOffsetJoinType::Round
150       Записывает в EndCapType значение UE::Geometry::EPolygonOffsetEndType::Round
151       Выходит из ближайшего цикла или switch — break;
153     Ветка EPolygonOffsetJoinType::Miter
154       Записывает в EndCapType значение UE::Geometry::EPolygonOffsetEndType::Butt
155       Выходит из ближайшего цикла или switch — break;
157     Ветка default
157       Операция — ;
162 Вызывает UE::Geometry::PolygonsOffset(OffsetDelta, { StrokePathToExtrude }, StrokePathToExtrude_Offset, true, 1.0, static_cast<UE::Geometry::EPolygonOffsetJoinType>(JoinStyle), EndCapType)
163 Вызывает UE::Geometry::PolygonsOffset(-OffsetDelta, { StrokePathToExtrude }, StrokePathToExtrude_Inset, true, 1.0, static_cast<UE::Geometry::EPolygonOffsetJoinType>(JoinStyle), EndCapType)
165 Если (!StrokePathToExtrude_Offset.IsEmpty())
167   Объявляет — const FGeometryScriptPrimitiveOptions PrimitiveOptions;
168   Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon(StrokeMesh, PrimitiveOptions, FTransform::Identity, StrokePathToExtrude_Offset[0].GetOuter().GetVertices())
171 Если (!FMath::IsNearlyZero(InExtrude))
173   Объявляет — FGeometryScriptMeshLinearExtrudeOptions ExtrudeOptions;
174   Записывает в ExtrudeOptions.Distance значение InExtrude
175   Записывает в ExtrudeOptions.Direction значение FVector::UpVector
177   Вызывает UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshLinearExtrudeFaces(StrokeMesh , ExtrudeOptions , FGeometryScriptMeshSelection() , nullptr)
184 Если (bStrokeIsClosed && !StrokePathToExtrude_Inset.IsEmpty())
186   Объявляет — UDynamicMesh* MeshToSubtract = NewObject<UDynamicMesh>();
188   Объявляет — const FGeometryScriptPrimitiveOptions MeshToSubtractPrimitiveOptions;
189   Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon( MeshToSubtract , MeshToSubtractPrimitiveOptions , FTransform::Identity , StrokePathToExtrude_Inset[0].GetOuter().GetVertices())
195   Объявляет — const float SubtractExtrude = FMath::IsNearlyZero(InExtrude) ? 1.0f : InExtrude * 2.0f;
197   Объявляет — FTransform SubtractMeshTransform = FTransform::Identity;
198   Вызывает SubtractMeshTransform.SetTranslation(FVector::DownVector * SubtractExtrude * 0.5f)
199   Вызывает UGeometryScriptLibrary_MeshTransformFunctions::TransformMesh(MeshToSubtract, SubtractMeshTransform)
201   Объявляет — FGeometryScriptMeshLinearExtrudeOptions SubtractExtrudeOptions;
202   Записывает в SubtractExtrudeOptions.Distance значение SubtractExtrude
203   Записывает в SubtractExtrudeOptions.Direction значение FVector::UpVector
205   Вызывает UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshLinearExtrudeFaces(MeshToSubtract , SubtractExtrudeOptions , FGeometryScriptMeshSelection() , nullptr)
210   Объявляет — FGeometryScriptMeshBooleanOptions SubtractOptions;
211   Записывает в SubtractOptions.bFillHoles значение false
212   Записывает в SubtractOptions.bSimplifyOutput значение true
214   Вызывает UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshBoolean(StrokeMesh, FTransform::Identity, MeshToSubtract, FTransform::Identity, EGeometryScriptBooleanOperation::Subtract, SubtractOptions)
```

<a id="sym-901011"></a>

## USVGStrokeComponent::GenerateMainStrokeGeometry::__anonbdd934500102

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 121 · function

```
USVGStrokeComponent::GenerateMainStrokeGeometry::__anonbdd934500102(const FVector& InPoint)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — []
122 Возвращает FVector2d(InPoint.Z, InPoint.Y)
```

<a id="sym-901012"></a>

## USVGStrokeComponent::CleanupStrokeMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 218 · function

```
void USVGStrokeComponent::CleanupStrokeMesh()
```

AST · строки 218–229

```
220 Объявляет — UDynamicMesh* StrokeMesh = GetDynamicMesh();
221 Если (!StrokeMesh)
223   Завершает вызов без значения
226 Объявляет — constexpr FGeometryScriptPlanarSimplifyOptions SimplifyOptions;
227 Вызывает UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPlanar(StrokeMesh, SimplifyOptions)
228 Вызывает UGeometryScriptLibrary_MeshNormalsFunctions::SetPerFaceNormals(StrokeMesh)
```

<a id="sym-901013"></a>

## USVGStrokeComponent::RegisterDelegates

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 231 · function

```
void USVGStrokeComponent::RegisterDelegates()
```

AST · строки 231–235

```
233 Вызывает OnApplyMeshExtrudeDelegate.Unbind()
234 Вызывает OnApplyMeshExtrudeDelegate.BindUObject(this, &USVGStrokeComponent::ApplyStrokeExtrude)
```

<a id="sym-901014"></a>

## USVGStrokeComponent::RegenerateMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 237 · function

```
void USVGStrokeComponent::RegenerateMesh()
```

AST · строки 237–241

```
239 Вызывает Super::RegenerateMesh()
240 Вызывает GenerateStrokeMeshInternal()
```

<a id="sym-901015"></a>

## USVGStrokeComponent::ApplyStrokeExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.cpp, строка 243 · function

```
void USVGStrokeComponent::ApplyStrokeExtrude()
```

Передаёт управление GenerateStrokeMeshInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–247

```
246 Вызывает GenerateStrokeMeshInternal()
```

<a id="sym-901016"></a>

## FSVGStrokeParameters::FSVGStrokeParameters

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 28 · function

```
FSVGStrokeParameters::FSVGStrokeParameters(const TArray<FVector> & InPoints)
```

AST · строки 28–31

```
29 Инициализирует — : StrokePoints(InPoints)
30 Пустое тело функции.
```

<a id="sym-901017"></a>

## USVGStrokeComponent::GenerateStrokeMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 40 · prototype

```
void USVGStrokeComponent::GenerateStrokeMesh(const FSVGStrokeParameters & InStrokeParameters)
```

[Разбор связанной реализации](symbols-0902.md#sym-901005)

<a id="sym-901018"></a>

## USVGStrokeComponent::SetJointStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 42 · prototype

```
void USVGStrokeComponent::SetJointStyle(EPolygonOffsetJoinType InJoinStyle)
```

[Разбор связанной реализации](symbols-0902.md#sym-901006)

<a id="sym-901019"></a>

## USVGStrokeComponent::SetStrokeWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 43 · prototype

```
void USVGStrokeComponent::SetStrokeWidth(float InStrokesWidth)
```

[Разбор связанной реализации](symbols-0902.md#sym-901007)

<a id="sym-901020"></a>

## USVGStrokeComponent::PostTransacted

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 48 · prototype

```
void USVGStrokeComponent::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0902.md#sym-901008)

<a id="sym-901021"></a>

## USVGStrokeComponent::RegisterDelegates

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 53 · prototype

```
void USVGStrokeComponent::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0902.md#sym-901013)

Комментарий исходника

```
~ Begin USVGDynamicMesh
```

<a id="sym-901022"></a>

## USVGStrokeComponent::RegenerateMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 54 · prototype

```
void USVGStrokeComponent::RegenerateMesh()
```

[Разбор связанной реализации](symbols-0902.md#sym-901014)

<a id="sym-901023"></a>

## USVGStrokeComponent::GetShapeType

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 55 · function

```
FName USVGStrokeComponent::GetShapeType() const
```

Возвращает результат TEXT с аргументами "Stroke". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает TEXT("Stroke")
```

<a id="sym-901024"></a>

## USVGStrokeComponent::GenerateStrokeMeshInternal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 58 · prototype

```
void USVGStrokeComponent::GenerateStrokeMeshInternal()
```

[Разбор связанной реализации](symbols-0902.md#sym-901009)

<a id="sym-901025"></a>

## USVGStrokeComponent::GenerateMainStrokeGeometry

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 59 · prototype

```
void USVGStrokeComponent::GenerateMainStrokeGeometry(float InThickness,float InExtrude)
```

[Разбор связанной реализации](symbols-0902.md#sym-901010)

<a id="sym-901026"></a>

## USVGStrokeComponent::ApplyStrokeExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 60 · prototype

```
void USVGStrokeComponent::ApplyStrokeExtrude()
```

[Разбор связанной реализации](symbols-0902.md#sym-901015)

<a id="sym-901027"></a>

## USVGStrokeComponent::CleanupStrokeMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGStrokeComponent.h, строка 62 · prototype

```
void USVGStrokeComponent::CleanupStrokeMesh()
```

[Разбор связанной реализации](symbols-0902.md#sym-901012)

<a id="sym-901028"></a>

## FSVGActorInitGuard::FSVGActorInitGuard

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 72 · function

```
FSVGActorInitGuard::FSVGActorInitGuard()
```

AST · строки 72–78

```
74 Объявляет — using namespace UE::SVGImporter;
76 Записывает в bPreviousValue значение Private::bAllowInitialization
77 Записывает в Private::bAllowInitialization значение false
```

<a id="sym-901029"></a>

## FSVGActorInitGuard::~FSVGActorInitGuard

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 80 · function

```
FSVGActorInitGuard::~FSVGActorInitGuard()
```

Выполняет присваивание UE::SVGImporter::Private::bAllowInitialization из bPreviousValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в UE::SVGImporter::Private::bAllowInitialization значение bPreviousValue
```

<a id="sym-901030"></a>

## ASVGActor::ASVGActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 86 · function

```
ASVGActor::ASVGActor()
```

AST · строки 86–143

```
89 Записывает в PrimaryActorTick.bCanEverTick значение true
90 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>("RootComponent")
92 Записывает в StrokeShapesRoot значение CreateDefaultSubobject<USceneComponent>("StrokesRoot")
93 Вызывает StrokeShapesRoot->SetupAttachment(RootComponent)
95 Записывает в FillShapesRoot значение CreateDefaultSubobject<USceneComponent>("FillsRoot")
96 Вызывает FillShapesRoot->SetupAttachment(RootComponent)
98 Ветка препроцессора — #if WITH_EDITOR
99   Записывает в SVGEditorComponent значение CreateDefaultSubobject<USVGActorEditorComponent>("SVGEditorComponent")
100   Вызывает SVGEditorComponent->SetupAttachment(RootComponent)
103 Записывает в bMeshesShouldBeGenerated значение true
104 Записывает в CurrExtrudeForDepth значение 0.0f
106 Вызывает ResetShapesExtrudes()
107 Записывает в RenderMode значение ESVGRenderMode::DynamicMesh3D
108 Записывает в ExtrudeType значение ESVGExtrudeType::FrontFaceOnly
110 Записывает в bSVGHasFills значение false
111 Записывает в bSVGHasStrokes значение false
112 Записывает в bIgnoreStrokes значение false
114 Записывает в bSmoothFillShapes значение false
116 Записывает в StrokesWidth значение 0.25f
117 Записывает в StrokeJoinStyle значение EPolygonOffsetJoinType::Round
119 Записывает в UnnamedFillsNum значение 0
120 Записывает в UnnamedStrokesNum значение 0
122 Записывает в SmoothingOffset значение UE::SVGImporter::Private::DefaultSmoothOffset
123 Записывает в FillsExtrude значение UE::SVGImporter::Private::DefaultShapesExtrude
124 Записывает в StrokesExtrude значение UE::SVGImporter::Private::DefaultShapesExtrude
125 Записывает в BevelDistance значение UE::SVGImporter::Private::DefaultBevelDistance
126 Записывает в ShapesOffset значение UE::SVGImporter::Private::DefaultShapesOffset
127 Записывает в ShapesOffsetScale значение 1.0f
128 Записывает в Scale значение 1.0f
130 Записывает в bClearInstanceComponents значение false
132 Записывает в bIsGeneratingMeshes значение false
133 Записывает в bIsUpdatingFills значение false
134 Записывает в bStrokesExtrudeFinished значение false
135 Записывает в bFillsExtrudeFinished значение false
137 Записывает в bSVGIsUnlit значение true
138 Записывает в bSVGCastsShadow значение false
140 Записывает в bInitialized значение false
142 Вызывает LoadResources()
```

<a id="sym-901031"></a>

## ASVGActor::Initialize

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 145 · function

```
void ASVGActor::Initialize()
```

AST · строки 145–166

```
147 Объявляет — using namespace UE::SVGImporter;
149 Если (Private::bAllowInitialization && !bInitialized)
151   Вызывает ApplyScaleAndCenter()
152   Вызывает ApplyOffset()
154   Вызывает TryLoadDefaultSVGData()
156   Если (SVGData)
158     Если (bMeshesShouldBeGenerated)
160       Вызывает Generate()
164   Записывает в bInitialized значение true
```

<a id="sym-901032"></a>

## ASVGActor::TryLoadDefaultSVGData

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 168 · function

```
void ASVGActor::TryLoadDefaultSVGData()
```

AST · строки 168–180

```
170 Если (!SVGData)
172   Записывает в SVGData значение FSVGImporterModule::Get().CreateDefaultSVGData()
174   Если (SVGData)
176     Вызывает SVGData->Rename(nullptr, this)
177     Вызывает SVGData->ClearFlags(RF_Transient)
```

<a id="sym-901033"></a>

## ASVGActor::LoadResources

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 182 · function

```
void ASVGActor::LoadResources()
```

AST · строки 182–212

```
184 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> PlaneMeshFinder(TEXT("/Script/Engine.StaticMesh'/Engine/BasicShapes/Plane.Plane'"));
185 Если (PlaneMeshFinder.Succeeded())
187   Записывает в PlaneStaticMesh значение PlaneMeshFinder.Object
190 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("SVGImporter"));
191 Вызывает check(Plugin.IsValid())
192 Если (Plugin.IsValid())
194   Объявляет — const FString ContentRoot = Plugin->GetMountedAssetPath();
195   Объявляет — const FString SVGMaterialsPath = FPaths::Combine(TEXT("Material'"), ContentRoot, TEXT("Materials"));
197   Объявляет — const FString SVGTextureMaterialPath = FPaths::Combine(SVGMaterialsPath, TEXT("SVGTextureMaterial.SVGTextureMaterial'"));
198   Объявляет — const FString SVGTextureMaterialPath_Unlit = FPaths::Combine(SVGMaterialsPath, TEXT("SVGTextureMaterial_Unlit.SVGTextureMaterial_Unlit'"));
200   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> PlaneMaterialFinder(*SVGTextureMaterialPath);
201   Если (PlaneMaterialFinder.Succeeded())
203     Записывает в PlaneMaterial значение PlaneMaterialFinder.Object
206   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> PlaneMaterialUnlitFinder(*SVGTextureMaterialPath_Unlit);
207   Если (PlaneMaterialUnlitFinder.Succeeded())
209     Записывает в PlaneMaterial_Unlit значение PlaneMaterialUnlitFinder.Object
```

<a id="sym-901034"></a>

## ASVGActor::DestroySVGDynMeshComponents

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 214 · function

```
void ASVGActor::DestroySVGDynMeshComponents()
```

AST · строки 214–219

```
216 Вызывает FCoreDelegates::OnEndFrame.Remove(GenMeshDelegateHandle)
218 Вызывает ClearShapes()
```

<a id="sym-901035"></a>

## ASVGActor::RefreshPlaneMaterialInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 221 · function

```
void ASVGActor::RefreshPlaneMaterialInstance()
```

AST · строки 221–241

```
223 Если (bSVGIsUnlit)
225   Записывает в PlaneMaterialInstance значение UMaterialInstanceDynamic::Create(PlaneMaterial_Unlit, this)
227 Иначе
229   Записывает в PlaneMaterialInstance значение UMaterialInstanceDynamic::Create(PlaneMaterial, this)
232 Если (SVGData)
234   Вызывает PlaneMaterialInstance->SetTextureParameterValue("Texture", SVGData->SVGTexture)
237 Если (SVGPlane)
239   Вызывает SVGPlane->SetMaterial(0, PlaneMaterialInstance)
```

<a id="sym-901036"></a>

## ASVGActor::CreateSVGPlane

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 243 · function

```
void ASVGActor::CreateSVGPlane()
```

AST · строки 243–273

```
245 Если (!ensureMsgf(SVGData, TEXT("SVG Data is Invalid")))
247   Ветка препроцессора — #if WITH_EDITOR
248     Вызывает DisplayMissingSVGDataError(TEXT("Cannot generate SVG textured plane."))
250   Завершает вызов без значения
253 Вызывает DestroySVGDynMeshComponents()
255 Объявляет — static const FName SVGPlaneName = FName(TEXT("SVGPlane_") + SVGName);
256 Объявляет — const bool bPlaneActorNeedsToBeCreated = !SVGPlane || SVGPlaneName != SVGPlane->GetFName();
257 Если (bPlaneActorNeedsToBeCreated)
259   Вызывает DestroySVGPlane()
260   Записывает в SVGPlane значение NewObject<UStaticMeshComponent>(this, SVGPlaneName)
261   Вызывает AddInstanceComponent(SVGPlane)
264 Вызывает SVGPlane->SetStaticMesh(PlaneStaticMesh)
265 Вызывает SVGPlane->AttachToComponent(RootComponent, FAttachmentTransformRules::SnapToTargetIncludingScale)
266 Вызывает SVGPlane->SetRelativeRotation(FRotator(0, 90, 90))
268 Вызывает RefreshPlaneMaterialInstance()
270 Вызывает SVGPlane->RegisterComponent()
272 Вызывает TriggerActorDetailsRefresh()
```

<a id="sym-901037"></a>

## ASVGActor::PostLoad

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 275 · function

```
void ASVGActor::PostLoad()
```

AST · строки 275–288

```
277 Вызывает Super::PostLoad()
279 Если (bMeshesShouldBeGenerated)
281   Вызывает Generate()
284 Если (RenderMode == ESVGRenderMode::DynamicMesh3D)
286   Вызывает RefreshAllShapesMaterials()
```

<a id="sym-901038"></a>

## ASVGActor::PostDuplicate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 290 · function

```
void ASVGActor::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 290–295

```
292 Вызывает Super::PostDuplicate(bDuplicateForPIE)
294 Вызывает RemoveAllDelegates()
```

<a id="sym-901039"></a>

## ASVGActor::PostRegisterAllComponents

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 297 · function

```
void ASVGActor::PostRegisterAllComponents()
```

AST · строки 297–301

```
299 Вызывает Super::PostRegisterAllComponents()
300 Вызывает Initialize()
```

<a id="sym-901040"></a>

## ASVGActor::Generate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 303 · function

```
void ASVGActor::Generate()
```

AST · строки 303–318

```
305 Выбор ветви — switch (RenderMode)
307   Ветка ESVGRenderMode::DynamicMesh3D
308     Вызывает ScheduleShapesGeneration()
309     Выходит из ближайшего цикла или switch — break;
311   Ветка ESVGRenderMode::Texture2D
312   Ветка препроцессора — #if WITH_EDITOR
313     Вызывает HideGenerationStartNotification()
315   Вызывает CreateSVGPlane()
316   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-901041"></a>

## ASVGActor::BeginDestroy

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 320 · function

```
void ASVGActor::BeginDestroy()
```

AST · строки 320–324

```
322 Вызывает CleanupEverything()
323 Вызывает Super::BeginDestroy()
```

<a id="sym-901042"></a>

## ASVGActor::Destroyed

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 326 · function

```
void ASVGActor::Destroyed()
```

AST · строки 326–333

```
328 Вызывает Super::Destroyed()
330 Ветка препроцессора — #if WITH_EDITOR
331   Вызывает HideGenerationStartNotification()
```

<a id="sym-901043"></a>

## ASVGActor::Serialize

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 335 · function

```
void ASVGActor::Serialize(FArchive & InArchive)
```

AST · строки 335–351

```
337 Вызывает InArchive.UsingCustomVersion(FSVGActorVersion::GUID)
339 Вызывает Super::Serialize(InArchive)
341 Объявляет — const int32 Version = InArchive.CustomVer(FSVGActorVersion::GUID);
343 Если (Version < FSVGActorVersion::ShapeComponents)
345   Записывает в ShapesOffset значение 0.0f
346   Записывает в bMeshesShouldBeGenerated значение true
349   Записывает в bClearInstanceComponents значение true
```

<a id="sym-901044"></a>

## ASVGActor::AddStrokeComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 353 · function

```
void ASVGActor::AddStrokeComponent(const TArray<FVector> & InPoints,float InThickness,const FColor & InColor,bool bIsClosed,bool bIsClockwise,float InExtrudeOffset,const FString & InName)
```

AST · строки 353–395

```
356 Если (InPoints.Num() >= 2)
358   Объявляет — FString StrokeShapeName;
360   Если (!InName.IsEmpty())
362     Записывает в StrokeShapeName значение TEXT("Stroke_") + InName
364   Иначе
366     Записывает в StrokeShapeName значение TEXT("Stroke_NoName_") + FString::FromInt(UnnamedStrokesNum++)
369   Объявляет — const FName StrokeShapeUniqueName = MakeUniqueObjectName(this, UTexture2D::StaticClass(), FName(*StrokeShapeName));
371   Объявляет — USVGStrokeComponent* DynStrokeComponent = NewObject<USVGStrokeComponent>(this, StrokeShapeUniqueName, RF_Transactional);
372   Вызывает AddInstanceComponent(DynStrokeComponent)
373   Вызывает DynStrokeComponent->RegisterComponent()
374   Вызывает DynStrokeComponent->AttachToComponent(StrokeShapesRoot, FAttachmentTransformRules::KeepRelativeTransform)
376   Вызывает ShapeComponents.Add(DynStrokeComponent)
378   Вызывает DynStrokeComponent->SetExtrudeType(ExtrudeType)
380   Объявляет — FSVGStrokeParameters StrokeParams(InPoints);
381   Записывает в StrokeParams.Thickness значение InThickness * StrokesWidth
382   Записывает в StrokeParams.InColor значение InColor
383   Записывает в StrokeParams.bIsClosed значение bIsClosed
384   Записывает в StrokeParams.bIsClockwise значение bIsClockwise
385   Записывает в StrokeParams.JoinStyle значение StrokeJoinStyle
386   Записывает в StrokeParams.Extrude значение InExtrudeOffset
387   Записывает в StrokeParams.bUnlit значение bSVGIsUnlit
388   Записывает в StrokeParams.bCastShadow значение bSVGCastsShadow
390   Вызывает DynStrokeComponent->GenerateStrokeMesh(StrokeParams)
393   Вызывает DynStrokeComponent->SetVisibility(false)
```

<a id="sym-901045"></a>

## ASVGActor::AddFillComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 397 · function

```
void ASVGActor::AddFillComponent(const TArray<FSVGPathPolygon> & InShapesToDraw,const FColor & InColor,float InExtrudeOffset,const FString & InName)
```

AST · строки 397–438

```
399 Если (!InShapesToDraw.IsEmpty())
401   Объявляет — FString FillShapeName;
403   Если (!InName.IsEmpty())
405     Записывает в FillShapeName значение TEXT("Fill_") + InName
407   Иначе
409     Записывает в FillShapeName значение TEXT("Fill_NoName_") + FString::FromInt(UnnamedFillsNum++)
412   Объявляет — const FName FillShapeUniqueName = MakeUniqueObjectName(this, UTexture2D::StaticClass(), FName(*FillShapeName));
414   Объявляет — USVGFillComponent* DynFillComponent = NewObject<USVGFillComponent>(this, FillShapeUniqueName, RF_Transactional);
415   Вызывает AddInstanceComponent(DynFillComponent)
416   Вызывает DynFillComponent->RegisterComponent()
417   Вызывает DynFillComponent->AttachToComponent(FillShapesRoot, FAttachmentTransformRules::KeepRelativeTransform)
419   Вызывает ShapeComponents.Add(DynFillComponent)
421   Вызывает DynFillComponent->SetExtrudeType(ExtrudeType)
423   Объявляет — FSVGFillParameters FillParams(InShapesToDraw);
424   Записывает в FillParams.Color значение InColor
425   Записывает в FillParams.Extrude значение InExtrudeOffset
426   Записывает в FillParams.bSimplify значение UE::SVGImporter::Private::bSimplifyFills
427   Записывает в FillParams.BevelDistance значение BevelDistance
428   Записывает в FillParams.bSmoothShapes значение bSmoothFillShapes
429   Записывает в FillParams.SmoothingOffset значение SmoothingOffset
430   Записывает в FillParams.bUnlit значение bSVGIsUnlit
431   Записывает в FillParams.bCastShadow значение bSVGCastsShadow
433   Вызывает DynFillComponent->GenerateFillMesh(FillParams)
436   Вызывает DynFillComponent->SetVisibility(false)
```

<a id="sym-901046"></a>

## ASVGActor::UpdateFillShapesSmoothing

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 440 · function

```
void ASVGActor::UpdateFillShapesSmoothing()
```

Передаёт управление ScheduleFillsSmoothUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает ScheduleFillsSmoothUpdate()
```

<a id="sym-901047"></a>

## ASVGActor::UpdateFillShapesSmoothingEnable

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 445 · function

```
void ASVGActor::UpdateFillShapesSmoothingEnable()
```

AST · строки 445–449

```
447 Объявляет — static constexpr bool bSmoothingEnabledFlagHasChanged = true;
448 Вызывает ScheduleFillsSmoothUpdate(bSmoothingEnabledFlagHasChanged)
```

<a id="sym-901048"></a>

## ASVGActor::UpdateStrokesVisibility

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 451 · function

```
void ASVGActor::UpdateStrokesVisibility()
```

AST · строки 451–460

```
453 Перебор — for (USVGStrokeComponent* StrokeComponent : GetStrokeComponents())
455   Если (StrokeComponent)
457     Вызывает StrokeComponent->SetVisibility(!bIgnoreStrokes)
```

<a id="sym-901049"></a>

## ASVGActor::UpdateStrokesWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 462 · function

```
void ASVGActor::UpdateStrokesWidth()
```

AST · строки 462–468

```
464 Если (!bIgnoreStrokes)
466   Вызывает ScheduleStrokesWidthUpdate()
```

<a id="sym-901050"></a>

## ASVGActor::CreateMeshesFromShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 470 · function

```
void ASVGActor::CreateMeshesFromShape(const FSVGShape & InShape)
```

AST · строки 470–550

```
472 Если (!SVGData)
474   Ветка препроцессора — #if WITH_EDITOR
475     Вызывает DisplayMissingSVGDataError(TEXT("Cannot generate SVG geometry."))
477   Завершает вызов без значения
480 Объявляет — const int ExtrusionSteps = SVGData->Shapes.IsEmpty() ? 1 : SVGData->Shapes.Num();
481 Объявляет — const float DepthExtrude = FMath::Min( UE::SVGImporter::Private::ExtrudeDepthIncrement, UE::SVGImporter::Private::MaxExtrudeDepthTotal / ExtrusionSteps);
483 Если (FMath::IsNearlyZero(CurrExtrudeForDepth))
485   Обновляет CurrExtrudeForDepth операцией += с DepthExtrude
489 Объявляет — TArray<FSVGPathPolygon> FillShapesToRender;
490 Объявляет — TArray<TArray<FVector>> StrokesToRender;
492 Перебор — for (const FSVGPathPolygon& ShapeToCheck : InShape.GetPolygons())
494   Если (InShape.HasStroke())
496     Вызывает StrokesToRender.Add(ShapeToCheck.GetVertices())
499   Объявляет — bool bShouldDrawFill = true;
501   Если (InShape.PolygonsNum() == 1)
503     Записывает в bShouldDrawFill значение InShape.HasFill()
506   Если (bShouldDrawFill)
508     Вызывает FillShapesToRender.Add(ShapeToCheck)
512 Объявляет — bool bIncreaseExtrudeForDepth = false;
514 Если (InShape.HasFill())
516   Вызывает AddFillComponent(FillShapesToRender, InShape.GetFillColor(), CurrExtrudeForDepth, InShape.GetId())
517   Записывает в bIncreaseExtrudeForDepth значение true
520 Если (!bIgnoreStrokes)
522   Объявляет — const float StrokeComponentExtrude = CurrExtrudeForDepth * UE::SVGImporter::Private::StrokeAddedDepthMultiplier;
524   Объявляет — int32 AddedStrokes = 0;
525   Перебор — for (const TArray<FVector>& StrokePoints : StrokesToRender)
527     Если (InShape.HasStroke())
529       Объявляет — FString StrokeName;
530       Если (StrokesToRender.Num() > 1)
532         Записывает в StrokeName значение InShape.GetId() + TEXT("_") + FString::FromInt(AddedStrokes++)
534       Иначе
536         Записывает в StrokeName значение InShape.GetId()
539       Вызывает AddStrokeComponent(StrokePoints, InShape.GetStyle().GetStrokeWidth(), InShape.GetStrokeColor(), InShape.IsClosed(), InShape.IsClockwise(), StrokeComponentExtrude, StrokeName)
541       Записывает в bIncreaseExtrudeForDepth значение true
546 Если (bIncreaseExtrudeForDepth)
548   Обновляет CurrExtrudeForDepth операцией += с DepthExtrude
```

<a id="sym-901051"></a>

## ASVGActor::UpdateFillShapesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 552 · function

```
void ASVGActor::UpdateFillShapesExtrude(float InExtrude,ESVGEditMode InEditMode)
```

AST · строки 552–564

```
554 Перебор — for (USVGFillComponent* FillComponent : GetFillComponents())
556   Если (FillComponent)
559     Вызывает FillComponent->SetExtrudeType(ExtrudeType)
560     Вызывает FillComponent->SetMeshEditMode(InEditMode)
561     Вызывает FillComponent->SetMinExtrudeValue(InExtrude)
```

<a id="sym-901052"></a>

## ASVGActor::UpdateStrokeShapesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 566 · function

```
void ASVGActor::UpdateStrokeShapesExtrude(float InExtrude,ESVGEditMode InEditMode)
```

AST · строки 566–579

```
568 Перебор — for (USVGStrokeComponent* StrokeComponent : GetStrokeComponents())
570   Если (StrokeComponent)
573     Вызывает StrokeComponent->SetExtrudeType(ExtrudeType)
574     Вызывает StrokeComponent->SetMeshEditMode(InEditMode)
575     Вызывает StrokeComponent->SetMinExtrudeValue(InExtrude)
576     Вызывает StrokeComponent->SetJointStyle(StrokeJoinStyle)
```

<a id="sym-901053"></a>

## ASVGActor::UpdateFillShapesBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 581 · function

```
void ASVGActor::UpdateFillShapesBevel(float InBevel,ESVGEditMode InEditMode)
```

AST · строки 581–599

```
583 Если (InEditMode == ESVGEditMode::Interactive)
585   Перебор — for (USVGFillComponent* FillComponent : GetFillComponents())
587     Если (FillComponent)
590       Вызывает FillComponent->SetMeshEditMode(InEditMode)
591       Вызывает FillComponent->SetBevel(InBevel)
595 Иначе
595   Если (InEditMode == ESVGEditMode::ValueSet)
597     Вызывает ScheduleBevelsUpdate()
```

<a id="sym-901054"></a>

## ASVGActor::DestroySVGPlane

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 601 · function

```
void ASVGActor::DestroySVGPlane()
```

AST · строки 601–610

```
603 Если (SVGPlane)
605   Вызывает SVGPlane->DestroyComponent()
606   Записывает в SVGPlane значение nullptr
608   Записывает в PlaneMaterialInstance значение nullptr
```

<a id="sym-901055"></a>

## ASVGActor::UpdateFillsSmoothingOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 612 · function

```
void ASVGActor::UpdateFillsSmoothingOnEndFrame()
```

AST · строки 612–652

```
614 Объявляет — static constexpr double BudgetedTime = 1 / 30.f;
615 Объявляет — double CurrentBudgetUsed = 0.f;
617 Цикл с условием — while (CurrentBudgetUsed < BudgetedTime)
619   Объявляет — const double PreProcessTime = FPlatformTime::Seconds();
621   Объявляет — const TArray<TObjectPtr<USVGFillComponent>> FillComponents = GetFillComponents();
622   Цикл — for (int i = 0; i < UE::SVGImporter::Private::GeneratedMeshesPerLoop; i++)
624     Если (UpdatedFillsCount < FillComponents.Num())
626       Если (const TObjectPtr<USVGFillComponent>& FillComponent = FillComponents[UpdatedFillsCount])
628         Объявляет — const float NewSmoothOffset = bSmoothFillShapes ? SmoothingOffset : UE::SVGImporter::Private::DefaultSmoothOffset;
629         Вызывает FillComponent->SetSmoothFillShapes(bSmoothFillShapes, NewSmoothOffset)
630         Операция — UpdatedFillsCount++
633     Иначе
635       Записывает в UpdatedFillsCount значение 0
636       Вызывает CenterMeshes()
637       Ветка препроцессора — #if WITH_EDITOR
638         Вызывает FillsSmoothingTransaction.Reset()
640       Вызывает FCoreDelegates::OnEndFrame.Remove(FillsUpdateDelegateHandle)
642       Вызывает OnFillsUpdateEnd_Delegate.Broadcast()
643       Вызывает OnFillsUpdateEnd_Delegate.RemoveAll(this)
645       Выходит из ближайшего цикла или switch — break;
649   Объявляет — const double DeltaTime = FPlatformTime::Seconds() - PreProcessTime;
650   Обновляет CurrentBudgetUsed операцией += с DeltaTime
```

<a id="sym-901056"></a>

## ASVGActor::UpdateStrokesWidthOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 654 · function

```
void ASVGActor::UpdateStrokesWidthOnEndFrame()
```

AST · строки 654–692

```
656 Объявляет — static constexpr double BudgetedTime = 1 / 30.f;
657 Объявляет — double CurrentBudgetUsed = 0.f;
659 Цикл с условием — while (CurrentBudgetUsed < BudgetedTime)
661   Объявляет — const double PreProcessTime = FPlatformTime::Seconds();
663   Объявляет — const TArray<TObjectPtr<USVGStrokeComponent>> StrokeComponents = GetStrokeComponents();
664   Цикл — for (int i = 0; i < UE::SVGImporter::Private::GeneratedMeshesPerLoop; i++)
666     Если (UpdatedStrokesCount < StrokeComponents.Num())
668       Если (const TObjectPtr<USVGStrokeComponent>& StrokeComponent = StrokeComponents[UpdatedStrokesCount])
670         Вызывает StrokeComponent->SetStrokeWidth(StrokesWidth)
671         Операция — UpdatedStrokesCount++
674     Иначе
676       Записывает в UpdatedStrokesCount значение 0
677       Вызывает CenterMeshes()
678       Ветка препроцессора — #if WITH_EDITOR
679         Вызывает StrokesWidthTransaction.Reset()
681       Вызывает FCoreDelegates::OnEndFrame.Remove(StrokesUpdateDelegateHandle)
682       Вызывает OnStrokesUpdateEnd_Delegate.Broadcast()
683       Вызывает OnStrokesUpdateEnd_Delegate.RemoveAll(this)
685       Выходит из ближайшего цикла или switch — break;
689   Объявляет — const double DeltaTime = FPlatformTime::Seconds() - PreProcessTime;
690   Обновляет CurrentBudgetUsed операцией += с DeltaTime
```

<a id="sym-901057"></a>

## ASVGActor::CanUpdateShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 694 · function

```
bool ASVGActor::CanUpdateShapes() const
```

Возвращает результат применения оператора ! к bIsGeneratingMeshes.

AST · строки 694–697

```
696 Возвращает !bIsGeneratingMeshes
```

<a id="sym-901058"></a>

## ASVGActor::CanGenerateShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 699 · function

```
bool ASVGActor::CanGenerateShapes() const
```

AST · строки 699–702

```
701 Возвращает bMeshesShouldBeGenerated && !bIsGeneratingMeshes
```

<a id="sym-901059"></a>

## ASVGActor::RemoveAllDelegates

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 704 · function

```
void ASVGActor::RemoveAllDelegates() const
```

Передаёт управление FCoreDelegates::OnEndFrame.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
```

<a id="sym-901060"></a>

## ASVGActor::ScheduleShapesGeneration

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 709 · function

```
void ASVGActor::ScheduleShapesGeneration()
```

AST · строки 709–750

```
711 Если (!bMeshesShouldBeGenerated)
713   Завершает вызов без значения
716 Если (!SVGData)
718   Ветка препроцессора — #if WITH_EDITOR
719     Вызывает DisplayMissingSVGDataError(TEXT("Cannot generate SVG geometry."))
722   Вызывает DestroySVGDynMeshComponents()
723   Вызывает DestroySVGPlane()
724   Завершает вызов без значения
727 Записывает в UnnamedFillsNum значение 0
728 Записывает в UnnamedStrokesNum значение 0
730 Вызывает DestroySVGPlane()
732 Если (CanGenerateShapes())
734   Записывает в SVGName значение SVGData->GetName()
736   Вызывает FCoreDelegates::OnEndFrame.Remove(GenMeshDelegateHandle)
737   Вызывает FCoreDelegates::OnEndFrame.Remove(FillsUpdateDelegateHandle)
738   Вызывает FCoreDelegates::OnEndFrame.Remove(StrokesUpdateDelegateHandle)
740   Вызывает ResetShapes()
742   Вызывает HideShapes()
744   Записывает в CurrExtrudeForDepth значение 0.0f
745   Записывает в GeneratedShapesCount значение 0
747   Записывает в GenMeshDelegateHandle значение FCoreDelegates::OnEndFrame.AddUObject(this, &ASVGActor::GenerateShapesOnEndFrame)
748   Вызывает OnShapesGenerationEnd_Delegate.AddUObject(this, &ASVGActor::OnShapesGenerationEnd)
```

<a id="sym-901061"></a>

## ASVGActor::ScheduleFillExtrudeUpdate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 752 · function

```
void ASVGActor::ScheduleFillExtrudeUpdate()
```

AST · строки 752–760

```
754 Записывает в bFillsExtrudeFinished значение false
755 Вызывает FCoreDelegates::OnEndFrame.Remove(FillsUpdateDelegateHandle)
756 Записывает в UpdatedFillsCount значение 0
758 Записывает в FillsUpdateDelegateHandle значение FCoreDelegates::OnEndFrame.AddUObject(this, &ASVGActor::UpdateFillsExtrudeOnEndFrame)
759 Вызывает OnFillsExtrudeEnd_Delegate.AddUObject(this, &ASVGActor::OnShapesExtrudeEnd)
```

<a id="sym-901062"></a>

## ASVGActor::ScheduleStrokesExtrudeUpdate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 762 · function

```
void ASVGActor::ScheduleStrokesExtrudeUpdate()
```

AST · строки 762–770

```
764 Записывает в bStrokesExtrudeFinished значение false
765 Вызывает FCoreDelegates::OnEndFrame.Remove(StrokesUpdateDelegateHandle)
766 Записывает в UpdatedStrokesCount значение 0
768 Записывает в StrokesUpdateDelegateHandle значение FCoreDelegates::OnEndFrame.AddUObject(this, &ASVGActor::UpdateStrokesExtrudeOnEndFrame)
769 Вызывает OnStrokesExtrudeEnd_Delegate.AddUObject(this, &ASVGActor::OnShapesExtrudeEnd)
```

<a id="sym-901063"></a>

## ASVGActor::ScheduleBevelsUpdate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 772 · function

```
void ASVGActor::ScheduleBevelsUpdate()
```

AST · строки 772–785

```
774 Вызывает FCoreDelegates::OnEndFrame.Remove(BevelUpdateDelegateHandle)
776 Ветка препроцессора — #if WITH_EDITOR
777   Вызывает BevelsUpdateTransaction.Reset()
778   Записывает в BevelsUpdateTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("FillShapesBevelUpdate", "Changed bevel on SVG fill elements"))
779   Вызывает this->Modify()
782 Записывает в UpdatedBevelsCount значение 0
784 Записывает в BevelUpdateDelegateHandle значение FCoreDelegates::OnEndFrame.AddUObject(this, &ASVGActor::UpdateBevelsOnEndFrame)
```

<a id="sym-901064"></a>

## ASVGActor::ScheduleFillsSmoothUpdate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 787 · function

```
void ASVGActor::ScheduleFillsSmoothUpdate(bool bInHasSmoothingFlagChanged)
```

AST · строки 787–813

```
789 Если (CanUpdateShapes())
791   Вызывает FCoreDelegates::OnEndFrame.Remove(FillsUpdateDelegateHandle)
793   Ветка препроцессора — #if WITH_EDITOR
794     Объявляет — FText SessionName;
795     Если (bInHasSmoothingFlagChanged)
797       Записывает в SessionName значение LOCTEXT("FillsSmoothFlagChanged", "Changed smoothing enabled state for SVG fill elements")
799     Иначе
801       Записывает в SessionName значение LOCTEXT("FillsSmoothUpdate", "Changed smoothing on SVG fill elements")
804     Вызывает FillsSmoothingTransaction.Reset()
805     Записывает в FillsSmoothingTransaction значение MakeShared<FScopedTransaction>(SessionName)
806     Вызывает this->Modify()
809   Записывает в UpdatedFillsCount значение 0
811   Записывает в FillsUpdateDelegateHandle значение FCoreDelegates::OnEndFrame.AddUObject(this, &ASVGActor::UpdateFillsSmoothingOnEndFrame)
```

<a id="sym-901065"></a>

## ASVGActor::ScheduleStrokesWidthUpdate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 815 · function

```
void ASVGActor::ScheduleStrokesWidthUpdate()
```

AST · строки 815–831

```
817 Если (CanUpdateShapes())
819   Вызывает FCoreDelegates::OnEndFrame.Remove(StrokesUpdateDelegateHandle)
821   Ветка препроцессора — #if WITH_EDITOR
822     Вызывает StrokesWidthTransaction.Reset()
823     Записывает в StrokesWidthTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("StrokesWidthUpdate", "Changed width on SVG stroke elements"))
824     Вызывает this->Modify()
827   Записывает в UpdatedStrokesCount значение 0
829   Записывает в StrokesUpdateDelegateHandle значение FCoreDelegates::OnEndFrame.AddUObject(this, &ASVGActor::UpdateStrokesWidthOnEndFrame)
```

<a id="sym-901066"></a>

## ASVGActor::TriggerActorDetailsRefresh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 834 · function

```
void ASVGActor::TriggerActorDetailsRefresh()
```

AST · строки 834–845

```
836 Ветка препроцессора — #if WITH_EDITOR
837   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
838   Вызывает LevelEditor.BroadcastComponentsEdited()
841 Если (USVGEngineSubsystem* SVGWorldSubsystem = USVGEngineSubsystem::Get())
843   Вызывает SVGWorldSubsystem->GetSVGActorComponentsReadyDelegate().ExecuteIfBound(this)
```

<a id="sym-901067"></a>

## ASVGActor::GenerateNextMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 847 · function

```
void ASVGActor::GenerateNextMesh()
```

AST · строки 847–872

```
849 Если (!SVGData)
851   Вызывает FCoreDelegates::OnEndFrame.Remove(GenMeshDelegateHandle)
853   Ветка препроцессора — #if WITH_EDITOR
854     Вызывает DisplayMissingSVGDataError(TEXT("Cannot generate SVG geometry."))
856   Завершает вызов без значения
859 Если (SVGData->Shapes.IsValidIndex(GeneratedShapesCount))
861   Ветка препроцессора — #if WITH_EDITOR
862     Если (GeneratedShapesCount == 0)
864       Вызывает ShowGenerationStartNotification()
868   Объявляет — const FSVGShape& Shape = SVGData->Shapes[GeneratedShapesCount];
869   Вызывает CreateMeshesFromShape(Shape)
870   Операция — GeneratedShapesCount++
```

<a id="sym-901068"></a>

## ASVGActor::CenterMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 874 · function

```
void ASVGActor::CenterMeshes()
```

AST · строки 874–910

```
876 Если (FillShapesRoot)
878   Вызывает FillShapesRoot->SetRelativeLocation(FVector::ZeroVector)
881 Если (StrokeShapesRoot)
883   Вызывает StrokeShapesRoot->SetRelativeLocation(FVector::ZeroVector)
886 Объявляет — FVector Origin;
887 Объявляет — FVector Extent;
888 Вызывает GetActorBounds(false, Origin, Extent)
890 Обновляет Origin операцией -= с GetActorLocation()
892 Если (ExtrudeType == ESVGExtrudeType::FrontFaceOnly)
894   Обновляет Origin.X операцией += с Extent.X
897 Записывает в OffsetToCenterSVGMeshes значение -Origin / GetActorScale3D()
899 Записывает в OffsetToCenterSVGMeshes.X значение 0.0f
901 Если (FillShapesRoot)
903   Вызывает FillShapesRoot->SetRelativeLocation(OffsetToCenterSVGMeshes)
906 Если (StrokeShapesRoot)
908   Вызывает StrokeShapesRoot->SetRelativeLocation(OffsetToCenterSVGMeshes)
```

<a id="sym-901069"></a>

## ASVGActor::ComputeOffsetScale

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 912 · function

```
void ASVGActor::ComputeOffsetScale()
```

AST · строки 912–918

```
914 Объявляет — FVector Origin;
915 Объявляет — FVector Extent;
916 Вызывает GetActorBounds(false, Origin, Extent)
917 Записывает в ShapesOffsetScale значение FMath::Max(Extent.Y, Extent.Z) * UE::SVGImporter::Private::OffsetScaleMultiplier
```

<a id="sym-901070"></a>

## ASVGActor::ApplyOffset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 920 · function

```
void ASVGActor::ApplyOffset()
```

AST · строки 920–935

```
922 Объявляет — float CurrentOffset = 0.0f;
923 Объявляет — const float ScaledOffset = ShapesOffset * ShapesOffsetScale * Scale;
925 Перебор — for (const TObjectPtr<USVGDynamicMeshComponent>& ShapeComponent : ShapeComponents)
927   Если (ShapeComponent)
929     Объявляет — const FVector CurrentLocation = ShapeComponent->GetRelativeLocation();
930     Объявляет — const FVector Offset = FVector(-CurrentOffset, CurrentLocation.Y, CurrentLocation.Z);
931     Вызывает ShapeComponent->SetRelativeLocation(Offset)
932     Обновляет CurrentOffset операцией += с ScaledOffset
```

<a id="sym-901071"></a>

## ASVGActor::ApplyScaleAndCenter

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 937 · function

```
void ASVGActor::ApplyScaleAndCenter()
```

AST · строки 937–948

```
939 Перебор — for (USVGDynamicMeshComponent* ShapeComponent : ShapeComponents)
941   Если (ShapeComponent)
943     Вызывает ShapeComponent->ScaleShape(Scale)
947 Вызывает CenterMeshes()
```

<a id="sym-901072"></a>

## ASVGActor::OnVisibilityChanged

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 950 · function

```
void ASVGActor::OnVisibilityChanged()
```

AST · строки 950–960

```
952 Если (bVisible)
954   Вызывает ShowShapes()
956 Иначе
958   Вызывает HideShapes()
```

<a id="sym-901073"></a>

## ASVGActor::GenerateShapesOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 962 · function

```
void ASVGActor::GenerateShapesOnEndFrame()
```

AST · строки 962–1025

```
964 Если (bIsGeneratingMeshes || !bMeshesShouldBeGenerated)
966   Завершает вызов без значения
969 Объявляет — TGuardValue<bool> GeneratingGuard(bIsGeneratingMeshes, true);
971 Если (!SVGData)
973   Вызывает FCoreDelegates::OnEndFrame.Remove(GenMeshDelegateHandle)
975   Ветка препроцессора — #if WITH_EDITOR
976     Вызывает DisplayMissingSVGDataError(TEXT("Cannot generate SVG geometry."))
978   Завершает вызов без значения
981 Объявляет — static constexpr double BudgetedTime = 1 / 30.f;
982 Объявляет — double CurrentBudgetUsed = 0.f;
984 Объявляет — bool bHasFinished = false;
986 Цикл с условием — while (CurrentBudgetUsed < BudgetedTime && !bHasFinished)
988   Объявляет — const double PreProcessTime = FPlatformTime::Seconds();
990   Цикл — for (int i = 0; i < UE::SVGImporter::Private::GeneratedMeshesPerLoop; i++)
992     Вызывает GenerateNextMesh()
995     Если (!SVGData->Shapes.IsValidIndex(GeneratedShapesCount))
997       Записывает в bHasFinished значение true
998       Записывает в bMeshesShouldBeGenerated значение false
999       Вызывает FCoreDelegates::OnEndFrame.Remove(GenMeshDelegateHandle)
1001       Вызывает ScheduleFillExtrudeUpdate()
1002       Вызывает ScheduleStrokesExtrudeUpdate()
1005       Вызывает TriggerActorDetailsRefresh()
1007       Записывает в bSVGHasFills значение !GetFillComponents().IsEmpty()
1008       Записывает в bSVGHasStrokes значение !GetStrokeComponents().IsEmpty()
1010       Ветка препроцессора — #if WITH_EDITOR
1011         Вызывает GenMeshTransaction.Reset()
1014       Вызывает ApplyScaleAndCenter()
1015       Вызывает ComputeOffsetScale()
1016       Вызывает ApplyOffset()
1018       Выходит из ближайшего цикла или switch — break;
1022   Объявляет — const double DeltaTime = FPlatformTime::Seconds() - PreProcessTime;
1023   Обновляет CurrentBudgetUsed операцией += с DeltaTime
```

<a id="sym-901074"></a>

## ASVGActor::ShowShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1027 · function

```
void ASVGActor::ShowShapes() const
```

AST · строки 1027–1033

```
1029 Если (RootComponent)
1031   Вызывает RootComponent->SetVisibility(bVisible, true)
```

<a id="sym-901075"></a>

## ASVGActor::HideShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1035 · function

```
void ASVGActor::HideShapes() const
```

AST · строки 1035–1041

```
1037 Если (RootComponent)
1039   Вызывает RootComponent->SetVisibility(false, true)
```

<a id="sym-901076"></a>

## ASVGActor::OnShapesGenerationEnd

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1043 · function

```
void ASVGActor::OnShapesGenerationEnd()
```

AST · строки 1043–1062

```
1045 Ветка препроцессора — #if WITH_EDITOR
1046   Вызывает ShowGenerationFinishedNotification()
1047   Вызывает RerunConstructionScripts()
1050 Вызывает ShowShapes()
1053 Вызывает RefreshFillShapesBevel(EPropertyChangeType::ValueSet)
1054 Вызывает RefreshFillShapesExtrude(EPropertyChangeType::ValueSet)
1055 Вызывает RefreshStrokeShapesExtrude(EPropertyChangeType::ValueSet)
1056 Вызывает ApplyOffset()
1058 Если (RenderMode == ESVGRenderMode::DynamicMesh3D)
1060   Вызывает RefreshAllShapesMaterials()
```

<a id="sym-901077"></a>

## ASVGActor::OnShapesExtrudeEnd

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1064 · function

```
void ASVGActor::OnShapesExtrudeEnd()
```

AST · строки 1064–1071

```
1066 Если (bFillsExtrudeFinished && bStrokesExtrudeFinished)
1068   Вызывает OnShapesGenerationEnd_Delegate.Broadcast()
1069   Вызывает OnShapesGenerationEnd_Delegate.RemoveAll(this)
```

<a id="sym-901078"></a>

## ASVGActor::UpdateFillsExtrudeOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1073 · function

```
void ASVGActor::UpdateFillsExtrudeOnEndFrame()
```

AST · строки 1073–1114

```
1075 Объявляет — static constexpr double BudgetedTime = 1 / 30.f;
1076 Объявляет — double CurrentBudgetUsed = 0.f;
1078 Цикл с условием — while (CurrentBudgetUsed < BudgetedTime)
1080   Объявляет — const double PreProcessTime = FPlatformTime::Seconds();
1082   Объявляет — const TArray<TObjectPtr<USVGFillComponent>> FillComponents = GetFillComponents();
1083   Цикл — for (int i = 0; i < UE::SVGImporter::Private::GeneratedMeshesPerLoop; i++)
1085     Если (UpdatedFillsCount < FillComponents.Num())
1087       Если (const TObjectPtr<USVGFillComponent>& FillComponent = FillComponents[UpdatedFillsCount])
1090         Вызывает FillComponent->SetExtrudeType(ExtrudeType)
1091         Вызывает FillComponent->SetMeshEditMode(ESVGEditMode::ValueSet)
1092         Вызывает FillComponent->SetMinExtrudeValue(FillsExtrude)
1093         Операция — UpdatedFillsCount++
1096     Иначе
1098       Записывает в UpdatedFillsCount значение 0
1100       Вызывает CenterMeshes()
1102       Вызывает FCoreDelegates::OnEndFrame.Remove(FillsUpdateDelegateHandle)
1103       Записывает в bFillsExtrudeFinished значение true
1104       Вызывает OnFillsExtrudeEnd_Delegate.Broadcast()
1105       Вызывает OnFillsExtrudeEnd_Delegate.RemoveAll(this)
1107       Выходит из ближайшего цикла или switch — break;
1111   Объявляет — const double DeltaTime = FPlatformTime::Seconds() - PreProcessTime;
1112   Обновляет CurrentBudgetUsed операцией += с DeltaTime
```

<a id="sym-901079"></a>

## ASVGActor::UpdateStrokesExtrudeOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1116 · function

```
void ASVGActor::UpdateStrokesExtrudeOnEndFrame()
```

AST · строки 1116–1154

```
1118 Объявляет — static constexpr double BudgetedTime = 1 / 30.f;
1119 Объявляет — double CurrentBudgetUsed = 0.f;
1121 Цикл с условием — while (CurrentBudgetUsed < BudgetedTime)
1123   Объявляет — const double PreProcessTime = FPlatformTime::Seconds();
1125   Объявляет — const TArray<TObjectPtr<USVGStrokeComponent>> StrokeComponents = GetStrokeComponents();
1126   Цикл — for (int i = 0; i < UE::SVGImporter::Private::GeneratedMeshesPerLoop; i++)
1128     Если (UpdatedStrokesCount >= StrokeComponents.Num())
1130       Записывает в UpdatedStrokesCount значение 0
1131       Вызывает CenterMeshes()
1133       Вызывает FCoreDelegates::OnEndFrame.Remove(StrokesUpdateDelegateHandle)
1134       Записывает в bStrokesExtrudeFinished значение true
1135       Вызывает OnStrokesExtrudeEnd_Delegate.Broadcast()
1136       Вызывает OnStrokesExtrudeEnd_Delegate.RemoveAll(this)
1138       Выходит из ближайшего цикла или switch — break;
1140     Иначе
1140       Если (const TObjectPtr<USVGStrokeComponent>& StrokeComponent = StrokeComponents[UpdatedStrokesCount])
1143         Вызывает StrokeComponent->SetExtrudeType(ExtrudeType)
1144         Вызывает StrokeComponent->SetMeshEditMode(ESVGEditMode::ValueSet)
1145         Вызывает StrokeComponent->SetMinExtrudeValue(StrokesExtrude)
1146         Вызывает StrokeComponent->SetJointStyle(StrokeJoinStyle)
1147         Операция — UpdatedStrokesCount++
1151   Объявляет — const double DeltaTime = FPlatformTime::Seconds() - PreProcessTime;
1152   Обновляет CurrentBudgetUsed операцией += с DeltaTime
```

<a id="sym-901080"></a>

## ASVGActor::UpdateBevelsOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1156 · function

```
void ASVGActor::UpdateBevelsOnEndFrame()
```

AST · строки 1156–1179

```
1158 Объявляет — const TArray<TObjectPtr<USVGFillComponent>> FillComponents = GetFillComponents();
1159 Цикл — for (int i = 0; i < UE::SVGImporter::Private::BevelUpdatesPerFrame; i++)
1161   Если (UpdatedBevelsCount >= FillComponents.Num())
1163     Записывает в UpdatedBevelsCount значение 0
1164     Ветка препроцессора — #if WITH_EDITOR
1165       Вызывает BevelsUpdateTransaction.Reset()
1167     Вызывает FCoreDelegates::OnEndFrame.Remove(BevelUpdateDelegateHandle)
1168     Вызывает ApplyOffset()
1169     Выходит из ближайшего цикла или switch — break;
1171   Иначе
1171     Если (const TObjectPtr<USVGFillComponent>& FillComponent = FillComponents[UpdatedBevelsCount])
1174       Вызывает FillComponent->SetMeshEditMode(ESVGEditMode::ValueSet)
1175       Вызывает FillComponent->SetBevel(BevelDistance)
1176       Операция — UpdatedBevelsCount++
```

<a id="sym-901081"></a>

## ASVGActor::SetScale

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1182 · function

```
void ASVGActor::SetScale(float InScale)
```

AST · строки 1182–1190

```
1184 Если (!FMath::IsNearlyEqual(Scale, InScale))
1186   Записывает в Scale значение InScale
1188   Вызывает ApplyScaleAndCenter()
```

<a id="sym-901082"></a>

## ASVGActor::SetShapesOffset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1192 · function

```
void ASVGActor::SetShapesOffset(float InShapesOffset)
```

AST · строки 1192–1200

```
1194 Если (ShapesOffset != InShapesOffset)
1196   Записывает в ShapesOffset значение InShapesOffset
1198   Вызывает ApplyOffset()
```

<a id="sym-901083"></a>

## ASVGActor::SetFillsExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1202 · function

```
void ASVGActor::SetFillsExtrude(float InFillsExtrude)
```

AST с фрагментами · строки 1202–1219

```
1204 Ветка препроцессора — #if WITH_EDITOR
1205   Если (FillsExtrude != InFillsExtrude || bFillsExtrudeInteractiveUpdate)
1207     Если (FillsExtrude != InFillsExtrude)
1207       Операция — 
1210 Записывает в FillsExtrude значение InFillsExtrude
1212 Вызывает RefreshFillShapesExtrude()
1213 Вызывает ApplyOffset()
1215 Ветка препроцессора — #if WITH_EDITOR
1216   Записывает в bFillsExtrudeInteractiveUpdate значение false
```

<a id="sym-901084"></a>

## ASVGActor::SetStrokesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1221 · function

```
void ASVGActor::SetStrokesExtrude(float InStrokesExtrude)
```

AST с фрагментами · строки 1221–1238

```
1223 Ветка препроцессора — #if WITH_EDITOR
1224   Если (StrokesExtrude != InStrokesExtrude || bStrokesExtrudeInteractiveUpdate)
1226     Если (StrokesExtrude != InStrokesExtrude)
1226       Операция — 
1229 Записывает в StrokesExtrude значение InStrokesExtrude
1231 Вызывает RefreshStrokeShapesExtrude()
1232 Вызывает ApplyOffset()
1234 Ветка препроцессора — #if WITH_EDITOR
1235   Записывает в bStrokesExtrudeInteractiveUpdate значение false
```

<a id="sym-901085"></a>

## ASVGActor::SetBevelDistance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1240 · function

```
void ASVGActor::SetBevelDistance(float InBevelDistance)
```

AST · строки 1240–1249

```
1242 Если (BevelDistance != InBevelDistance)
1244   Записывает в BevelDistance значение InBevelDistance
1246   Вызывает RefreshFillShapesBevel()
1247   Вызывает ApplyOffset()
```

<a id="sym-901086"></a>

## ASVGActor::SetStrokesWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1251 · function

```
void ASVGActor::SetStrokesWidth(float InStrokesWidth)
```

AST · строки 1251–1259

```
1253 Если (StrokesWidth != InStrokesWidth)
1255   Записывает в StrokesWidth значение InStrokesWidth
1257   Вызывает UpdateStrokesWidth()
```

<a id="sym-901087"></a>

## ASVGActor::SetVisible

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1261 · function

```
void ASVGActor::SetVisible(bool bInVisible)
```

AST · строки 1261–1270

```
1263 Если (bVisible == bInVisible)
1265   Завершает вызов без значения
1268 Записывает в bVisible значение bInVisible
1269 Вызывает OnVisibilityChanged()
```

<a id="sym-901088"></a>

## ASVGActor::RefreshFillShapesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1272 · function

```
void ASVGActor::RefreshFillShapesExtrude(const EPropertyChangeType::Type ChangeType)
```

AST · строки 1272–1284

```
1274 Объявляет — const float NewExtrudeValue = ExtrudeType == ESVGExtrudeType::None ? 0.0f : FillsExtrude;
1276 Если (ChangeType == EPropertyChangeType::Interactive)
1278   Вызывает UpdateFillShapesExtrude(NewExtrudeValue, ESVGEditMode::Interactive)
1280 Иначе
1280   Если (ChangeType == EPropertyChangeType::ValueSet)
1282     Вызывает UpdateFillShapesExtrude(NewExtrudeValue, ESVGEditMode::ValueSet)
```

<a id="sym-901089"></a>

## ASVGActor::RefreshStrokeShapesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1286 · function

```
void ASVGActor::RefreshStrokeShapesExtrude(const EPropertyChangeType::Type ChangeType)
```

AST · строки 1286–1298

```
1288 Объявляет — const float NewExtrudeValue = ExtrudeType == ESVGExtrudeType::None ? 0.0f : StrokesExtrude;
1290 Если (ChangeType == EPropertyChangeType::Interactive)
1292   Вызывает UpdateStrokeShapesExtrude(NewExtrudeValue, ESVGEditMode::Interactive)
1294 Иначе
1294   Если (ChangeType == EPropertyChangeType::ValueSet)
1296     Вызывает UpdateStrokeShapesExtrude(NewExtrudeValue, ESVGEditMode::ValueSet)
```

<a id="sym-901090"></a>

## ASVGActor::RefreshFillShapesBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1300 · function

```
void ASVGActor::RefreshFillShapesBevel(const EPropertyChangeType::Type ChangeType)
```

AST · строки 1300–1310

```
1302 Если (ChangeType == EPropertyChangeType::Interactive)
1304   Вызывает UpdateFillShapesBevel(BevelDistance, ESVGEditMode::Interactive)
1306 Иначе
1306   Если (ChangeType == EPropertyChangeType::ValueSet)
1308     Вызывает UpdateFillShapesBevel(BevelDistance, ESVGEditMode::ValueSet)
```

<a id="sym-901091"></a>

## ASVGActor::RefreshAllShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1312 · function

```
void ASVGActor::RefreshAllShapes()
```

AST · строки 1312–1316

```
1314 Записывает в bMeshesShouldBeGenerated значение true
1315 Вызывает ScheduleShapesGeneration()
```

<a id="sym-901092"></a>

## ASVGActor::RefreshAllShapesMaterials

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1318 · function

```
void ASVGActor::RefreshAllShapesMaterials()
```

AST · строки 1318–1329

```
1320 Объявляет — int32 SortPriority = 0;
1321 Перебор — for (USVGDynamicMeshComponent* ShapeComponent : ShapeComponents)
1323   Если (ShapeComponent)
1325     Вызывает ShapeComponent->SetIsUnlit(bSVGIsUnlit)
1326     Вызывает ShapeComponent->SetTranslucentSortPriority(SortPriority++)
```

<a id="sym-901093"></a>

## ASVGActor::RefreshAllShapesCastShadow

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1331 · function

```
void ASVGActor::RefreshAllShapesCastShadow()
```

AST · строки 1331–1340

```
1333 Перебор — for (USVGDynamicMeshComponent* ShapeComponent : ShapeComponents)
1335   Если (ShapeComponent)
1337     Вызывает ShapeComponent->SetCastShadow(bSVGCastsShadow)
```

<a id="sym-901094"></a>

## ASVGActor::RefreshSVGPlaneCastShadow

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1342 · function

```
void ASVGActor::RefreshSVGPlaneCastShadow() const
```

AST · строки 1342–1348

```
1344 Если (SVGPlane)
1346   Вызывает SVGPlane->SetCastShadow(bSVGCastsShadow)
```

<a id="sym-901095"></a>

## ASVGActor::GetSVGDynamicMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1350 · function

```
TArray<UDynamicMeshComponent * > ASVGActor::GetSVGDynamicMeshes()
```

AST · строки 1350–1360

```
1352 Объявляет — TArray<UDynamicMeshComponent*> OutMeshComponents;
1354 Перебор — for (UDynamicMeshComponent* ShapeComponent : ShapeComponents)
1356   Вызывает OutMeshComponents.Add(ShapeComponent)
1359 Возвращает OutMeshComponents
```

<a id="sym-901096"></a>

## ASVGActor::GetFillComponents

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1362 · function

```
TArray<TObjectPtr<USVGFillComponent>> ASVGActor::GetFillComponents() const
```

AST · строки 1362–1375

```
1364 Объявляет — TArray<TObjectPtr<USVGFillComponent>> FillComponents;
1366 Перебор — for (const TObjectPtr<USVGDynamicMeshComponent>& ShapeComponent : ShapeComponents)
1368   Если (USVGFillComponent* FillComponent = Cast<USVGFillComponent>(ShapeComponent))
1370     Вызывает FillComponents.Add(FillComponent)
1374 Возвращает FillComponents
```

<a id="sym-901097"></a>

## ASVGActor::GetStrokeComponents

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1377 · function

```
TArray<TObjectPtr<USVGStrokeComponent>> ASVGActor::GetStrokeComponents() const
```

AST · строки 1377–1391

```
1379 Объявляет — TArray<TObjectPtr<USVGStrokeComponent>> StrokeComponents;
1380 Вызывает StrokeComponents.Reserve(ShapeComponents.Num())
1382 Перебор — for (const TObjectPtr<USVGDynamicMeshComponent>& ShapeComponent : ShapeComponents)
1384   Если (USVGStrokeComponent* StrokeComponent = Cast<USVGStrokeComponent>(ShapeComponent))
1386     Вызывает StrokeComponents.Add(StrokeComponent)
1390 Возвращает StrokeComponents
```

<a id="sym-901098"></a>

## ASVGActor::SetFillsExtrudeInteractive

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1394 · function

```
void ASVGActor::SetFillsExtrudeInteractive(float InFillsExtrude)
```

AST · строки 1394–1405

```
1396 Если (FillsExtrude != InFillsExtrude)
1398   Записывает в FillsExtrude значение InFillsExtrude
1400   Вызывает RefreshFillShapesExtrude(EPropertyChangeType::Interactive)
1401   Вызывает ApplyOffset()
1403   Записывает в bFillsExtrudeInteractiveUpdate значение true
```

<a id="sym-901099"></a>

## ASVGActor::SetStrokesExtrudeInteractive

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1407 · function

```
void ASVGActor::SetStrokesExtrudeInteractive(float InStrokesExtrude)
```

AST · строки 1407–1418

```
1409 Если (StrokesExtrude != InStrokesExtrude)
1411   Записывает в StrokesExtrude значение InStrokesExtrude
1413   Вызывает RefreshStrokeShapesExtrude(EPropertyChangeType::Interactive)
1414   Вызывает ApplyOffset()
1416   Записывает в bStrokesExtrudeInteractiveUpdate значение true
```

<a id="sym-901100"></a>

## ASVGActor::BakeToBlueprint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1420 · function

```
void ASVGActor::BakeToBlueprint() const
```

AST · строки 1420–1471

```
1422 Если (RenderMode == ESVGRenderMode::DynamicMesh3D)
1424   Если (!bIsGeneratingMeshes)
1426     Объявляет — FString SavePath;
1428     Объявляет — constexpr const TCHAR* BakedSuffix = TEXT("_Baked");
1430     Если (SVGData)
1432       Записывает в SavePath значение SVGData->GetPackage()->GetPathName() + BakedSuffix
1434     Иначе
1437       Записывает в SavePath значение TEXT("/Game/Baked_SVGs/") + SVGName + BakedSuffix
1439       Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("SVGDataMissingWhenBaking", "SVGData asset was missing. Baked actor for SVG {0} will be generated inside Content/Baked_SVGs folder."), FText::FromString(SVGName)));
1440       Записывает в Info.bFireAndForget значение true
1441       Записывает в Info.bUseLargeFont значение true
1442       Записывает в Info.ExpireDuration значение UE::SVGImporter::Private::DefaultNotificationsExpireTime
1443       Записывает в Info.FadeOutDuration значение UE::SVGImporter::Private::DefaultNotificationsFadeOutTime
1445       Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_None)
1448     Вызывает FSVGImporterUtils::BakeSVGActorToBlueprint(this, SavePath)
1450   Иначе
1452     Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("SVGStillGenerating", "Dynamic meshes for SVG {0} are being generated. Cannot bake to actor yet."), FText::FromString(SVGName)));
1453     Записывает в Info.bFireAndForget значение true
1454     Записывает в Info.bUseLargeFont значение true
1455     Записывает в Info.ExpireDuration значение UE::SVGImporter::Private::DefaultNotificationsExpireTime
1456     Записывает в Info.FadeOutDuration значение UE::SVGImporter::Private::DefaultNotificationsFadeOutTime
1458     Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
1461 Иначе
1463   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("SVGBakeNotAvailableFor2DRender", "{0} is currently rendered as a texture. Baking to SVG Actor not available. Switch to 3D render mode."), FText::FromString(SVGName)));
1464   Записывает в Info.bFireAndForget значение true
1465   Записывает в Info.bUseLargeFont значение true
1466   Записывает в Info.ExpireDuration значение UE::SVGImporter::Private::DefaultNotificationsExpireTime
1467   Записывает в Info.FadeOutDuration значение UE::SVGImporter::Private::DefaultNotificationsFadeOutTime
1469   Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-901101"></a>

## ASVGActor::DisplayMissingSVGDataError

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1473 · function

```
void ASVGActor::DisplayMissingSVGDataError(const FString & InErrorMsg)
```

AST · строки 1473–1490

```
1475 Если (bIsEditorPreviewActor)
1477   Завершает вызов без значения
1481 Вызывает HideGenerationStartNotification()
1483 Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("SVGDataMissing", "SVGData asset is missing. {0}"), FText::FromString(InErrorMsg)));
1484 Записывает в Info.bFireAndForget значение true
1485 Записывает в Info.bUseLargeFont значение true
1486 Записывает в Info.ExpireDuration значение UE::SVGImporter::Private::DefaultNotificationsExpireTime
1487 Записывает в Info.FadeOutDuration значение UE::SVGImporter::Private::DefaultNotificationsFadeOutTime
1489 Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-901102"></a>

## ASVGActor::PostEditChangeProperty

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1492 · function

```
void ASVGActor::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1492–1617

```
1494 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
1496 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
1498 Объявляет — static const FName FillsExtrudeName = GET_MEMBER_NAME_CHECKED(ASVGActor, FillsExtrude);
1499 Объявляет — static const FName StrokesExtrudeName = GET_MEMBER_NAME_CHECKED(ASVGActor, StrokesExtrude);
1500 Объявляет — static const FName BevelDistanceName = GET_MEMBER_NAME_CHECKED(ASVGActor, BevelDistance);
1501 Объявляет — static const FName ExtrudeTypeName = GET_MEMBER_NAME_CHECKED(ASVGActor, ExtrudeType);
1502 Объявляет — static const FName ShapesOffsetName = GET_MEMBER_NAME_CHECKED(ASVGActor, ShapesOffset);
1503 Объявляет — static const FName StrokeJoinStyleName = GET_MEMBER_NAME_CHECKED(ASVGActor, StrokeJoinStyle);
1504 Объявляет — static const FName RenderModeName = GET_MEMBER_NAME_CHECKED(ASVGActor, RenderMode);
1505 Объявляет — static const FName SVGDataName = GET_MEMBER_NAME_CHECKED(ASVGActor, SVGData);
1506 Объявляет — static const FName SmoothFillShapesName = GET_MEMBER_NAME_CHECKED(ASVGActor, bSmoothFillShapes);
1507 Объявляет — static const FName SmoothingOffsetName = GET_MEMBER_NAME_CHECKED(ASVGActor, SmoothingOffset);
1508 Объявляет — static const FName IgnoreStrokesName = GET_MEMBER_NAME_CHECKED(ASVGActor, bIgnoreStrokes);
1509 Объявляет — static const FName StrokesWidthName = GET_MEMBER_NAME_CHECKED(ASVGActor, StrokesWidth);
1510 Объявляет — static const FName SVGIsUnlitName = GET_MEMBER_NAME_CHECKED(ASVGActor, bSVGIsUnlit);
1511 Объявляет — static const FName SVGCastsShadowName = GET_MEMBER_NAME_CHECKED(ASVGActor, bSVGCastsShadow);
1512 Объявляет — static const FName ScaleName = GET_MEMBER_NAME_CHECKED(ASVGActor, Scale);
1513 Объявляет — static const FName VisibleName = GET_MEMBER_NAME_CHECKED(ASVGActor, bVisible);
1515 Если (MemberName == FillsExtrudeName)
1517   Вызывает RefreshFillShapesExtrude(InPropertyChangedEvent.ChangeType)
1518   Вызывает ApplyOffset()
1520 Иначе
1520   Если (MemberName == StrokesExtrudeName)
1522     Вызывает RefreshStrokeShapesExtrude(InPropertyChangedEvent.ChangeType)
1523     Вызывает ApplyOffset()
1525   Иначе
1525     Если (MemberName == BevelDistanceName)
1527       Вызывает RefreshFillShapesBevel(InPropertyChangedEvent.ChangeType)
1528       Вызывает ApplyOffset()
1530     Иначе
1530       Если (MemberName == ExtrudeTypeName)
1532         Вызывает RefreshFillShapesExtrude(EPropertyChangeType::ValueSet)
1533         Вызывает RefreshStrokeShapesExtrude(EPropertyChangeType::ValueSet)
1534         Вызывает ApplyScaleAndCenter()
1535         Вызывает ApplyOffset()
1537       Иначе
1537         Если (MemberName == ShapesOffsetName)
1539           Вызывает ApplyOffset()
1541         Иначе
1541           Если (MemberName == ScaleName)
1543             Вызывает ApplyScaleAndCenter()
1544             Вызывает ApplyOffset()
1546           Иначе
1546             Если (MemberName == StrokeJoinStyleName)
1548               Вызывает RefreshStrokeShapesExtrude(EPropertyChangeType::ValueSet)
1549               Вызывает ApplyOffset()
1551             Иначе
1551               Если (MemberName == RenderModeName)
1553                 Если (RenderMode == ESVGRenderMode::DynamicMesh3D)
1555                   Записывает в bMeshesShouldBeGenerated значение true
1558                 Вызывает Generate()
1560               Иначе
1560                 Если (MemberName == SVGDataName)
1562                   Если (InPropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
1564                     Если (SVGData)
1566                       Вызывает RefreshAllShapes()
1568                     Иначе
1570                       Вызывает DestroySVGDynMeshComponents()
1571                       Вызывает DestroySVGPlane()
1575                 Иначе
1575                   Если (MemberName == SmoothFillShapesName)
1577                     Вызывает UpdateFillShapesSmoothingEnable()
1579                   Иначе
1579                     Если (MemberName == SmoothingOffsetName)
1581                       Вызывает UpdateFillShapesSmoothing()
1583                     Иначе
1583                       Если (MemberName == IgnoreStrokesName)
1585                         Вызывает UpdateStrokesVisibility()
1587                       Иначе
1587                         Если (MemberName == StrokesWidthName)
1589                           Вызывает UpdateStrokesWidth()
1591                         Иначе
1591                           Если (MemberName == SVGIsUnlitName)
1593                             Если (RenderMode == ESVGRenderMode::DynamicMesh3D)
1595                               Вызывает RefreshAllShapesMaterials()
1597                             Иначе
1597                               Если (RenderMode == ESVGRenderMode::Texture2D)
1599                                 Вызывает RefreshPlaneMaterialInstance()
1602                           Иначе
1602                             Если (MemberName == SVGCastsShadowName)
1604                               Если (RenderMode == ESVGRenderMode::DynamicMesh3D)
1606                                 Вызывает RefreshAllShapesCastShadow()
1608                               Иначе
1608                                 Если (RenderMode == ESVGRenderMode::Texture2D)
1610                                   Вызывает RefreshSVGPlaneCastShadow()
1613                             Иначе
1613                               Если (MemberName == VisibleName)
1615                                 Вызывает OnVisibilityChanged()
```

<a id="sym-901103"></a>

## ASVGActor::PostTransacted

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1619 · function

```
void ASVGActor::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 1619–1643

```
1621 Вызывает Super::PostTransacted(InTransactionEvent)
1623 Если (InTransactionEvent.HasPropertyChanges() && InTransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
1625   Объявляет — const TArray<FName>& ChangedProperties = InTransactionEvent.GetChangedProperties();
1627   Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(ASVGActor, FillsExtrude)))
1629     Вызывает RefreshFillShapesExtrude()
1630     Вызывает ApplyOffset()
1632   Иначе
1632     Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(ASVGActor, StrokesExtrude)))
1634       Вызывает RefreshStrokeShapesExtrude()
1635       Вызывает ApplyOffset()
1637     Иначе
1637       Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(ASVGActor, BevelDistance)))
1639         Вызывает RefreshFillShapesBevel()
1640         Вызывает ApplyOffset()
```

<a id="sym-901104"></a>

## ASVGActor::ShowGenerationStartNotification

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1645 · function

```
void ASVGActor::ShowGenerationStartNotification()
```

AST · строки 1645–1659

```
1648 Вызывает HideGenerationStartNotification()
1650 Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("SVGBeginGeneration", "Dynamic meshes for SVG {0} are being generated..."), FText::FromString(SVGName)));
1651 Записывает в Info.bFireAndForget значение false
1652 Записывает в Info.bUseLargeFont значение true
1654 Если (!DynMeshGenNotification && bIsGeneratingMeshes)
1656   Записывает в DynMeshGenNotification значение FSlateNotificationManager::Get().AddNotification(Info)
1657   Вызывает DynMeshGenNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-901105"></a>

## ASVGActor::HideGenerationStartNotification

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1661 · function

```
void ASVGActor::HideGenerationStartNotification()
```

AST · строки 1661–1668

```
1663 Если (DynMeshGenNotification.IsValid())
1665   Вызывает DynMeshGenNotification->Fadeout()
1666   Вызывает DynMeshGenNotification.Reset()
```

<a id="sym-901106"></a>

## ASVGActor::ShowGenerationFinishedNotification

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1670 · function

```
void ASVGActor::ShowGenerationFinishedNotification()
```

AST · строки 1670–1681

```
1672 Вызывает HideGenerationStartNotification()
1674 Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("SVGGenerated", "Dynamic meshes for SVG {0} generation finished!"), FText::FromString(SVGName)));
1675 Записывает в Info.bFireAndForget значение true
1676 Записывает в Info.bUseLargeFont значение true
1677 Записывает в Info.ExpireDuration значение UE::SVGImporter::Private::DefaultNotificationsExpireTime
1678 Записывает в Info.FadeOutDuration значение UE::SVGImporter::Private::DefaultNotificationsFadeOutTime
1680 Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-901107"></a>

## ASVGActor::ResetGeometry

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1683 · function

```
void ASVGActor::ResetGeometry()
```

AST · строки 1683–1694

```
1685 Если (RenderMode == ESVGRenderMode::DynamicMesh3D)
1687   Вызывает GenMeshTransaction.Reset()
1688   Записывает в GenMeshTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("RegenerateFromSVG", "Regenerate Geometry from SVG Data"))
1689   Вызывает Modify()
1691   Записывает в bMeshesShouldBeGenerated значение true
1692   Вызывает ScheduleShapesGeneration()
```

<a id="sym-901108"></a>

## ASVGActor::Split

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1696 · function

```
void ASVGActor::Split()
```

Передаёт управление FSVGImporterUtils::SplitSVGActor с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1696–1699

```
1698 Вызывает FSVGImporterUtils::SplitSVGActor(this)
```

<a id="sym-901109"></a>

## ASVGActor::ResetShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1702 · function

```
void ASVGActor::ResetShapes()
```

AST · строки 1702–1713

```
1704 Вызывает ClearShapes()
1705 Записывает в CurrExtrudeForDepth значение 0.0f
1706 Записывает в OffsetToCenterSVGMeshes значение FVector::ZeroVector
1708 Вызывает UpdateFillShapesExtrude(FillsExtrude)
1709 Вызывает UpdateStrokeShapesExtrude(StrokesExtrude)
1711 Записывает в bSVGHasFills значение false
1712 Записывает в bSVGHasStrokes значение false
```

<a id="sym-901110"></a>

## ASVGActor::ClearInstancedSVGShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1715 · function

```
void ASVGActor::ClearInstancedSVGShapes()
```

AST · строки 1715–1738

```
1717 Объявляет — TSet<UActorComponent*> ComponentsToBeRemoved;
1718 Перебор — for (UActorComponent* ActorComponent : GetInstanceComponents())
1720   Если (ActorComponent && ActorComponent->IsA<USVGDynamicMeshComponent>())
1722     Вызывает ComponentsToBeRemoved.Add(ActorComponent)
1726 Перебор — for (UActorComponent* Component : ComponentsToBeRemoved)
1728   Если (Component)
1730     Вызывает RemoveInstanceComponent(Component)
1731     Вызывает Component->UnregisterComponent()
1732     Вызывает Component->DestroyComponent()
1733     Записывает в Component значение nullptr
1737 Записывает в bClearInstanceComponents значение false
```

<a id="sym-901111"></a>

## ASVGActor::ClearShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1740 · function

```
void ASVGActor::ClearShapes()
```

AST · строки 1740–1759

```
1742 Если (bClearInstanceComponents)
1744   Вызывает ClearInstancedSVGShapes()
1747 Перебор — for (USVGDynamicMeshComponent* ShapeElement : ShapeComponents)
1749   Если (ShapeElement)
1751     Вызывает RemoveInstanceComponent(ShapeElement)
1752     Вызывает ShapeElement->UnregisterComponent()
1753     Вызывает ShapeElement->DestroyComponent()
1754     Записывает в ShapeElement значение nullptr
1758 Вызывает ShapeComponents.Empty()
```

<a id="sym-901112"></a>

## ASVGActor::CleanupEverything

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1761 · function

```
void ASVGActor::CleanupEverything() const
```

AST · строки 1761–1786

```
1763 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
1765 Ветка препроцессора — #if WITH_EDITOR
1766   Если (GenMeshTransaction.IsValid())
1768     Вызывает GenMeshTransaction->Cancel()
1771   Если (BevelsUpdateTransaction.IsValid())
1773     Вызывает BevelsUpdateTransaction->Cancel()
1776   Если (FillsSmoothingTransaction.IsValid())
1778     Вызывает FillsSmoothingTransaction->Cancel()
1781   Если (StrokesWidthTransaction.IsValid())
1783     Вызывает StrokesWidthTransaction->Cancel()
```

<a id="sym-901113"></a>

## ASVGActor::ResetShapesExtrudes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActor.cpp, строка 1788 · function

```
void ASVGActor::ResetShapesExtrudes()
```

AST · строки 1788–1794

```
1790 Записывает в FillsExtrude значение UE::SVGImporter::Private::DefaultShapesExtrude
1791 Записывает в StrokesExtrude значение UE::SVGImporter::Private::DefaultShapesExtrude
1792 Вызывает UpdateFillShapesExtrude(FillsExtrude)
1793 Вызывает UpdateStrokeShapesExtrude(StrokesExtrude)
```

<a id="sym-901114"></a>

## USVGActorEditorComponent::GetSVGActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGActorEditorComponent.cpp, строка 7 · function

```
ASVGActor * USVGActorEditorComponent::GetSVGActor() const
```

AST · строки 7–15

```
9 Если (ASVGActor* SVGActor = GetTypedOuter<ASVGActor>())
11   Возвращает SVGActor
14 Возвращает nullptr
```

<a id="sym-901115"></a>

## ASVGBakedActor::ASVGBakedActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGBakedActor.cpp, строка 6 · function

```
ASVGBakedActor::ASVGBakedActor()
```

AST · строки 6–12

```
9 Записывает в PrimaryActorTick.bCanEverTick значение true
11 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>("SVG_Meshes_Root")
```

<a id="sym-901116"></a>

## USVGData::Initialize

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGData.cpp, строка 14 · function

```
void USVGData::Initialize(const FSVGDataInitializer & InInitializer)
```

AST · строки 14–20

```
16 Записывает в SVGFileContent значение InInitializer.SVGTextBuffer
17 Вызывает CreateShapes(InInitializer.Elements)
18 Записывает в SourceFilePath значение UAssetImportData::SanitizeImportFilename(InInitializer.SourceFilename, GetOutermost())
19 Вызывает GenerateSVGTexture()
```

<a id="sym-901117"></a>

## USVGData::Reset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGData.cpp, строка 22 · function

```
void USVGData::Reset()
```

AST · строки 22–26

```
24 Записывает в SVGFileContent значение TEXT("")
25 Вызывает Shapes.Empty()
```

<a id="sym-901118"></a>

## USVGData::GenerateSVGTexture

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGData.cpp, строка 28 · function

```
void USVGData::GenerateSVGTexture()
```

AST · строки 28–31

```
30 Записывает в SVGTexture значение FSVGImporterUtils::CreateSVGTexture(SVGFileContent, this)
```

<a id="sym-901119"></a>

## USVGData::Reimport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGData.cpp, строка 33 · function

```
void USVGData::Reimport()
```

AST · строки 33–39

```
35 Объявляет — constexpr bool bAskForNewFileIfMissing = true;
36 Вызывает FReimportManager::Instance()->Reimport(this, bAskForNewFileIfMissing)
38 Вызывает OnSVGDataReimport().Broadcast()
```

<a id="sym-901120"></a>

## USVGData::PostEditChangeProperty

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGData.cpp, строка 41 · function

```
void USVGData::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 41–73

```
43 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
45 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
47 Если (MemberName == GET_MEMBER_NAME_CHECKED(USVGData, OverrideQuality))
49   Объявляет — bool bShouldReimport = false;
50   Если (InPropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
52     Записывает в bShouldReimport значение true
54   Иначе
54     Если (InPropertyChangedEvent.ChangeType == EPropertyChangeType::ToggleEditable)
56       Объявляет — ESVGSplineConversionQuality ProjectQuality = ESVGSplineConversionQuality::None;
57       Если (const USVGImporterSettings* SVGImporterSettings = GetDefault<USVGImporterSettings>())
59         Записывает в ProjectQuality значение SVGImporterSettings->GetSplineConversionQuality()
62       Если (ProjectQuality != OverrideQuality)
64         Записывает в bShouldReimport значение true
68   Если (bShouldReimport)
70     Вызывает Reimport()
```

<a id="sym-901121"></a>

## USVGData::CreateShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGData.cpp, строка 75 · function

```
void USVGData::CreateShapes(const TArray<TSharedRef<FSVGBaseElement>> & InSVGElements)
```

AST · строки 75–160

```
77 Перебор — for (TSharedPtr<FSVGBaseElement> Element : InSVGElements)
79   Если (Element->Type != ESVGElementType::Group && Element->Type != ESVGElementType::Other)
81     Если (!Element->IsGraphicElement())
83       Переходит к следующей итерации — continue;
86     Если (const TSharedPtr<FSVGGraphicsElement> SVGGraphicElem = StaticCastSharedPtr<FSVGGraphicsElement>(Element))
88       Если (!SVGGraphicElem->IsVisible())
90         Переходит к следующей итерации — continue;
94       Если (const TSharedPtr<FSVGPath> SVGPath = StaticCastSharedPtr<FSVGPath>(Element))
96         Объявляет — FSVGShape NewShape(SVGGraphicElem->GetStyle(), SVGPath->IsClosed() , SVGGraphicElem->GetFillGradient() , SVGGraphicElem->GetStrokeGradient());
100         Вызывает NewShape.SetId(SVGGraphicElem->Name)
102         Объявляет — int32 Count = 1;
104         Перебор — for (const FSVGSubPath& SubPath : SVGPath->SubPaths)
106           Если (SubPath.Elements.Num() > 1)
108             Объявляет — FString CurrName = Element->Name + FString::FromInt(Count++);
110             Объявляет — USplineComponent* SplineComponent = NewObject<USplineComponent>(GetTransientPackage(), *CurrName);
113             Записывает в SplineComponent->bAllowDiscontinuousSpline значение true
115             Объявляет — int Key = 0;
116             Вызывает SplineComponent->ClearSplinePoints(true)
118             Перебор — for (const FSVGPathElement& PathElement : SubPath.Elements)
120               Объявляет — FSplinePoint Point = PathElement.AsSplinePoint(Key);
123               Вызывает SVGGraphicElem->GetTransform().ApplyTransformToSplinePoint(Point)
126               Объявляет — TSharedPtr<FSVGGroupElement> CurrParentGroup = SVGPath->GetParentGroup();
127               Цикл с условием — while (CurrParentGroup)
129                 Вызывает CurrParentGroup->GetTransform().ApplyTransformToSplinePoint(Point)
130                 Записывает в CurrParentGroup значение CurrParentGroup->GetParentGroup()
133               Вызывает SplineComponent->AddSplineLocalPoint(Point.Position)
134               Вызывает SplineComponent->SetTangentsAtSplinePoint(Key, Point.ArriveTangent, Point.LeaveTangent, ESplineCoordinateSpace::Local)
136               Операция — Key++
139             Объявляет — bool bIsClosed = SubPath.bIsClosed;
140             Вызывает NewShape.SetIsClosed(bIsClosed)
142             Вызывает SplineComponent->SetClosedLoop(bIsClosed)
143             Вызывает SplineComponent->UpdateSpline()
145             Объявляет — TArray<FVector> Points;
146             Вызывает FSVGImporterUtils::ConvertSVGSplineToPolyLine(SplineComponent, ESplineCoordinateSpace::Local, GetConversionQualityFactor(), Points)
148             Вызывает SplineComponent->DestroyComponent()
150             Вызывает NewShape.AddPolygon(Points)
154         Вызывает NewShape.ApplyFillRule()
155         Вызывает Shapes.Add(NewShape)
```

<a id="sym-901122"></a>

## USVGData::GetConversionQualityFactor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGData.cpp, строка 162 · function

```
float USVGData::GetConversionQualityFactor() const
```

AST · строки 162–198

```
164 Объявляет — ESVGSplineConversionQuality Quality = ESVGSplineConversionQuality::None;
166 Если (bEnableOverrideQuality)
168   Записывает в Quality значение OverrideQuality
170 Иначе
170   Если (const USVGImporterSettings* SVGImporterSettings = GetDefault<USVGImporterSettings>())
172     Записывает в Quality значение SVGImporterSettings->GetSplineConversionQuality()
175 Выбор ветви — switch (Quality)
177   Ветка ESVGSplineConversionQuality::VeryLow
178     Возвращает 1.e-1f
180   Ветка ESVGSplineConversionQuality::Low
181     Возвращает 1.e-2f
183   Ветка ESVGSplineConversionQuality::Normal
184     Возвращает 1.e-3f
186   Ветка ESVGSplineConversionQuality::Increased
187     Возвращает 1.e-4f
189   Ветка ESVGSplineConversionQuality::High
190     Возвращает 1.e-5f
192   Ветка ESVGSplineConversionQuality::VeryHigh
193     Возвращает 1.e-6f
195   Ветка default
196     Возвращает 1.e-3f
```

<a id="sym-901123"></a>

## FSVGGraphicsElement::SetIsClosed

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGElements.cpp, строка 12 · function

```
void FSVGGraphicsElement::SetIsClosed(bool bInIsClosed)
```

Выполняет присваивание bIsClosed из bInIsClosed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в bIsClosed значение bInIsClosed
```

<a id="sym-901124"></a>

## FSVGGraphicsElement::Hide

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGElements.cpp, строка 17 · function

```
void FSVGGraphicsElement::Hide()
```

Передаёт управление Style.Hide без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Style.Hide()
```

<a id="sym-901125"></a>

## FSVGMatrix::FSVGMatrix

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGElements.cpp, строка 22 · function

```
FSVGMatrix::FSVGMatrix(const FString & InMatrixString)
```

AST · строки 22–34

```
24 Записывает в A значение 1.0f
25 Записывает в B значение 0.0f
26 Записывает в C значение 0.0f
27 Записывает в D значение 1.0f
28 Записывает в Tx значение 0.0f
29 Записывает в Ty значение 0.0f
31 Вызывает FSVGImporterUtils::SetSVGMatrixFromTransformString(InMatrixString, *this)
33 Записывает в bIsInitialized значение true
```

<a id="sym-901126"></a>

## FSVGMatrix::Decompose

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGElements.cpp, строка 36 · function

```
void FSVGMatrix::Decompose()
```

AST · строки 36–91

```
40 Если (bIsMatrix)
42   Объявляет — const float Det = A*D - B*C;
44   Объявляет — TArray<FString> NewTransformList;
47   Записывает в Translation значение FVector2D(Tx, -Ty)
48   Вызывает NewTransformList.Add(SVGConstants::Translate)
50   Если (A!=0)
52     Записывает в Skew.Y значение FMath::RadiansToDegrees(FMath::Atan(B/A))
53     Вызывает NewTransformList.Add(SVGConstants::SkewY)
55     Записывает в Scale3D значение FVector(1.0, A, Det/A)
56     Вызывает NewTransformList.Add(SVGConstants::Scale)
58     Записывает в Skew.X значение FMath::RadiansToDegrees(FMath::Atan(C/A))
59     Вызывает NewTransformList.Add(SVGConstants::SkewX)
61   Иначе
61     Если (B!=0)
63       Записывает в RotAngle значение 90.0
64       Записывает в RotPivot значение FVector2D::ZeroVector
65       Вызывает NewTransformList.Add(SVGConstants::Rotate)
67       Записывает в Scale3D значение FVector(1.0, B, Det/B)
68       Вызывает NewTransformList.Add(SVGConstants::Scale)
70       Записывает в Skew.X значение FMath::RadiansToDegrees(FMath::Atan(D/B))
71       Вызывает NewTransformList.Add(SVGConstants::SkewX)
73     Иначе
75       Записывает в Scale3D значение FVector(1.0, C, D)
76       Вызывает NewTransformList.Add(SVGConstants::Scale)
78       Записывает в Skew.X значение FMath::RadiansToDegrees(FMath::Atan(45.0))
79       Вызывает NewTransformList.Add(SVGConstants::SkewX)
81       Записывает в Scale3D значение FVector(1.0, 0, 1)
82       Вызывает NewTransformList.Add(SVGConstants::Scale)
86   Цикл — for (int32 i = (NewTransformList.Num() - 1); i >= 0; i--)
88     Вызывает TransformationsList.Add(NewTransformList[i])
```

<a id="sym-901127"></a>

## FSVGMatrix::GetShear

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGElements.cpp, строка 93 · function

```
FShear2D FSVGMatrix::GetShear() const
```

Возвращает результат FShear2D::FromShearAngles с аргументами Skew. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FShear2D::FromShearAngles(Skew)
```

<a id="sym-901128"></a>

## FSVGMatrix::ApplyTransformToSplinePoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGElements.cpp, строка 98 · function

```
void FSVGMatrix::ApplyTransformToSplinePoint(FSplinePoint & OutSplinePoint)
```

AST · строки 98–145

```
100 Перебор — for (FString& Type : TransformationsList)
102   Если (Type.Equals(SVGConstants::Translate))
104     Обновляет OutSplinePoint.Position операцией += с FVector(0, Translation.X, -Translation.Y)
108   Иначе
108     Если (Type.Equals(SVGConstants::Rotate))
110       Объявляет — const FVector RotPivot3D(0.0, RotPivot.X, -RotPivot.Y);
112       Вызывает FSVGImporterUtils::RotateAroundCustomPivot(OutSplinePoint.Position, RotPivot3D, RotAngle)
115       Вызывает FSVGImporterUtils::RotateAroundCustomPivot(OutSplinePoint.ArriveTangent, FVector::ZeroVector, RotAngle)
116       Вызывает FSVGImporterUtils::RotateAroundCustomPivot(OutSplinePoint.LeaveTangent, FVector::ZeroVector, RotAngle)
118     Иначе
118       Если (Type.Equals(SVGConstants::Scale))
120         Обновляет OutSplinePoint.Position операцией *= с Scale3D
121         Обновляет OutSplinePoint.ArriveTangent операцией *= с Scale3D
122         Обновляет OutSplinePoint.LeaveTangent операцией *= с Scale3D
124       Иначе
124         Если (Type.Equals(SVGConstants::SkewX))
126           Объявляет — FShear2D Shear = FShear2D::FromShearAngles(Skew);
127           Объявляет — const FVector2D ShearVec = FVector2D(Shear.GetVector());
131           Обновляет OutSplinePoint.Position операцией += с FVector(0, -OutSplinePoint.Position.Z * ShearVec.X,0.0)
132           Обновляет OutSplinePoint.ArriveTangent операцией += с FVector(0, -OutSplinePoint.ArriveTangent.Z * ShearVec.X, 0.0)
133           Обновляет OutSplinePoint.LeaveTangent операцией += с FVector(0, -OutSplinePoint.LeaveTangent.Z * ShearVec.X, 0.0)
135         Иначе
135           Если (Type.Equals(SVGConstants::SkewY))
137             Объявляет — FShear2D Shear = FShear2D::FromShearAngles(Skew);
138             Объявляет — const FVector2D ShearVec = FVector2D(Shear.GetVector());
140             Обновляет OutSplinePoint.Position операцией += с FVector(0, 0, -OutSplinePoint.Position.Y * ShearVec.Y)
141             Обновляет OutSplinePoint.ArriveTangent операцией += с FVector(0, 0, -OutSplinePoint.ArriveTangent.Y * ShearVec.Y)
142             Обновляет OutSplinePoint.LeaveTangent операцией += с FVector(0, 0 , -OutSplinePoint.LeaveTangent.Y * ShearVec.Y)
```

<a id="sym-901129"></a>

## FSVGMatrix::ApplyTransformToPoint2D

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGElements.cpp, строка 147 · function

```
void FSVGMatrix::ApplyTransformToPoint2D(FVector2D & OutPoint)
```

AST · строки 147–188

```
149 Если (bIsMatrix)
151   Записывает в OutPoint.X значение A*OutPoint.X + C*OutPoint.Y + Tx
152   Записывает в OutPoint.Y значение B*OutPoint.X + D*OutPoint.Y + Ty
154 Иначе
156   Перебор — for (FString& Type : TransformationsList)
158     Если (Type.Equals(SVGConstants::Translate))
160       Обновляет OutPoint операцией += с Translation
164     Иначе
164       Если (Type.Equals(SVGConstants::Rotate))
166         Обновляет OutPoint операцией -= с RotPivot
167         Записывает в OutPoint значение OutPoint.GetRotated(RotAngle)
168         Обновляет OutPoint операцией += с RotPivot
170       Иначе
170         Если (Type.Equals(SVGConstants::Scale))
172           Обновляет OutPoint операцией *= с Scale
174         Иначе
174           Если (Type.Equals(SVGConstants::SkewX))
176             Объявляет — FShear2D Shear = FShear2D::FromShearAngles(Skew);
177             Объявляет — const FVector2D ShearVec = FVector2D(Shear.GetVector());
178             Обновляет OutPoint операцией += с FVector2D(OutPoint.Y*ShearVec.X, 0)
180           Иначе
180             Если (Type.Equals(SVGConstants::SkewY))
182               Объявляет — FShear2D Shear = FShear2D::FromShearAngles(Skew);
183               Объявляет — const FVector2D ShearVec = FVector2D(Shear.GetVector());
184               Обновляет OutPoint операцией += с FVector2D(0, OutPoint.X*ShearVec.Y)
```

<a id="sym-901130"></a>

## FSVGGraphicsElement::FSVGGraphicsElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGElements.cpp, строка 190 · function

```
FSVGGraphicsElement::FSVGGraphicsElement()
```

AST · строки 190–197

```
192 Записывает в bIsGraphicElement значение true
193 Записывает в Transform значение FSVGMatrix()
196 Записывает в Type значение ESVGElementType::Other
```

<a id="sym-901131"></a>

## FSVGGraphicsElement::SetTransform

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGElements.cpp, строка 199 · function

```
void FSVGGraphicsElement::SetTransform(const FString & InMatrixSVGString)
```

AST · строки 199–202

```
201 Записывает в Transform значение FSVGMatrix(InMatrixSVGString)
```

<a id="sym-901132"></a>

## FSVGGraphicsElement::TryRegisterWithParent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGElements.cpp, строка 204 · function

```
void FSVGGraphicsElement::TryRegisterWithParent(const TSharedPtr<FSVGBaseElement> & InParent)
```

AST · строки 204–217

```
206 Если (!InParent)
208   Завершает вызов без значения
211 Если (InParent->Type == ESVGElementType::Group)
213   Объявляет — const TSharedRef<FSVGGroupElement> ParentAsGroup = StaticCastSharedRef<FSVGGroupElement>(InParent.ToSharedRef());
214   Записывает в ParentGroup значение ParentAsGroup
215   Вызывает ParentAsGroup->AddChild(SharedThis(this))
```

<a id="sym-901133"></a>

## FSVGLine::FSVGLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGGraphicalElements.cpp, строка 19 · function

```
FSVGLine::FSVGLine(float InPathLength,float InX1,float InY1,float InX2,float InY2)
```

AST · строки 19–28

```
20 Инициализирует — : FSVGPath(InPathLength) , X1(InX1), Y1(InY1), X2(InX2), Y2(InY2)
23 Записывает в Type значение ESVGElementType::Line
24 Записывает в ClassName значение SVGConstants::Line
26 Вызывает MoveTo(X1, Y1)
27 Вызывает LineTo(X2, Y2)
```

<a id="sym-901134"></a>

## FSVGPolyLine::FSVGPolyLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGGraphicalElements.cpp, строка 32 · function

```
FSVGPolyLine::FSVGPolyLine(float InPathLength,const TArray<FVector2D> & InPoints)
```

AST · строки 32–51

```
33 Инициализирует — : FSVGPath(InPathLength) , Points(InPoints)
36 Записывает в Type значение ESVGElementType::PolyLine
37 Записывает в ClassName значение SVGConstants::PolyLine
39 Если (Points.IsEmpty())
41   Вызывает UE_LOGF(LogSVGImporter, Warning, "Trying to setup SVG Polygon with empty points list.")
42   Завершает вызов без значения
45 Вызывает MoveTo(Points[0].X, Points[0].Y)
47 Цикл — for (int32 i = 1; i < Points.Num(); i++)
49   Вызывает LineTo(Points[i].X, Points[i].Y)
```

<a id="sym-901135"></a>

## FSVGPolygon::FSVGPolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGGraphicalElements.cpp, строка 55 · function

```
FSVGPolygon::FSVGPolygon(float InPathLength,const TArray<FVector2D> & InPoints)
```

AST · строки 55–73

```
56 Инициализирует — : FSVGPolyLine(InPathLength, InPoints)
58 Записывает в Type значение ESVGElementType::Polygon
59 Записывает в ClassName значение SVGConstants::Polygon
61 Если (Points.IsEmpty())
63   Вызывает UE_LOGF(LogSVGImporter, Warning, "Trying to setup SVG Polygon with empty points list.")
64   Завершает вызов без значения
69 Вызывает LineTo(Points[0].X, Points[0].Y)
72 Вызывает SetIsClosed(true)
```

<a id="sym-901136"></a>

## FSVGRectangle::FSVGRectangle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGGraphicalElements.cpp, строка 77 · function

```
FSVGRectangle::FSVGRectangle(float InX,float InY,float InWidth,float InHeight,float InRx,float InRy)
```

AST · строки 77–143

```
78 Инициализирует — : X(InX), Y(InY), Width(InWidth), Height(InHeight), Rx(InRx), Ry(InRy)
80 Объявляет — using namespace UE::SVGImporter::Private;
82 Записывает в Type значение ESVGElementType::Rectangle
83 Записывает в ClassName значение SVGConstants::Rect
86 Вызывает SetIsClosed(true)
89 Если (Rx < 0.0f && Ry > 0.0f)
91   Записывает в Rx значение Ry
94 Если (Ry < 0.0f && Rx > 0.0f)
96   Записывает в Ry значение Rx
99 Если (Rx < 0.0f)
101   Записывает в Rx значение 0.0f
104 Если (Ry < 0.0f)
106   Записывает в Ry значение 0.0f
109 Если (Rx > Width/2.0f)
111   Записывает в Rx значение Width/2.0f
114 Если (Ry > Height/2.0f)
116   Записывает в Ry значение Height/2.0f
119 Если (Width != 0.0f && Height != 0.0f)
121   Если (Rx < 0.00001f || Ry < 0.0001f)
123     Вызывает MoveTo(X, Y)
124     Вызывает LineTo(X + Width, Y)
125     Вызывает LineTo(X + Width, Y + Height)
126     Вызывает LineTo(X, Y + Height)
127     Вызывает LineTo(X, Y)
129   Иначе
132     Вызывает MoveTo(X + Rx, Y)
133     Вызывает LineTo(X + Width - Rx, Y)
134     Вызывает CubicBezierTo(X+Width, Y+Ry, X+Width-Rx*OneMinusBezierArcCircle, Y, X+Width, Y+Ry*OneMinusBezierArcCircle)
135     Вызывает LineTo(X + Width, Y+Height-Ry)
136     Вызывает CubicBezierTo(X+Width-Rx, Y+Height, X+Width, Y+Height-Ry*OneMinusBezierArcCircle, X+Width-Rx*OneMinusBezierArcCircle, Y+Height)
137     Вызывает LineTo(X+Rx, Y+Height)
138     Вызывает CubicBezierTo(X, Y+Height-Ry, X+Rx*OneMinusBezierArcCircle, Y+Height, X, Y+Height-Ry*OneMinusBezierArcCircle)
139     Вызывает LineTo(X, Y+Ry)
140     Вызывает CubicBezierTo(X+Rx, Y, X, Y+Ry*OneMinusBezierArcCircle, X+Rx*OneMinusBezierArcCircle, Y)
```

<a id="sym-901137"></a>

## FSVGCircle::FSVGCircle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGGraphicalElements.cpp, строка 147 · function

```
FSVGCircle::FSVGCircle(float InCx,float InCy,float InR)
```

AST · строки 147–168

```
148 Инициализирует — : Cx(InCx), Cy(InCy), R(InR)
150 Объявляет — using namespace UE::SVGImporter::Private;
152 Записывает в Type значение ESVGElementType::Circle
153 Записывает в ClassName значение SVGConstants::Circle
155 Вызывает SetIsClosed(true)
157 Если (R <= 0.0f)
159   Вызывает UE_LOGF(LogSVGImporter, Warning, "Trying to setup SVG Circle with zero or negative radius")
160   Завершает вызов без значения
163 Вызывает MoveTo(Cx+R, Cy)
164 Вызывает CubicBezierTo(Cx, Cy+R, Cx+R, Cy+R*BezierArcCircle, Cx+R*BezierArcCircle, Cy+R)
165 Вызывает CubicBezierTo(Cx-R, Cy, Cx-R*BezierArcCircle, Cy+R, Cx-R, Cy+R*BezierArcCircle)
166 Вызывает CubicBezierTo(Cx, Cy-R, Cx-R, Cy-R*BezierArcCircle, Cx-R*BezierArcCircle, Cy-R)
167 Вызывает CubicBezierTo(Cx+R, Cy, Cx+R*BezierArcCircle, Cy-R, Cx+R, Cy-R*BezierArcCircle)
```

<a id="sym-901138"></a>

## FSVGEllipse::FSVGEllipse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGGraphicalElements.cpp, строка 172 · function

```
FSVGEllipse::FSVGEllipse(float InCx,float InCy,float InRx,float InRy)
```

AST · строки 172–196

```
173 Инициализирует — : Cx(InCx), Cy(InCy), Rx(InRx), Ry(InRy)
175 Записывает в Type значение ESVGElementType::Ellipse
176 Записывает в ClassName значение SVGConstants::Ellipse
178 Объявляет — using namespace UE::SVGImporter::Private;
180 Вызывает SetIsClosed(true)
182 Если (Rx <= 0.0f || Ry <= 0.0f)
184   Вызывает UE_LOGF(LogSVGImporter, Warning, "Trying to setup SVG Ellipse with zero or negative value for X and/or Y radius")
185   Завершает вызов без значения
188 Если (Rx > 0.0f && Ry > 0.0f)
190   Вызывает MoveTo(Cx+Rx, Cy)
191   Вызывает CubicBezierTo(Cx, Cy+Ry, Cx+Rx, Cy+Ry*BezierArcCircle, Cx+Rx*BezierArcCircle, Cy+Ry)
192   Вызывает CubicBezierTo(Cx-Rx, Cy, Cx-Rx*BezierArcCircle, Cy+Ry, Cx-Rx, Cy+Ry*BezierArcCircle)
193   Вызывает CubicBezierTo(Cx, Cy-Ry, Cx-Rx, Cy-Ry*BezierArcCircle, Cx-Rx*BezierArcCircle, Cy-Ry)
194   Вызывает CubicBezierTo(Cx+Rx, Cy, Cx+Rx*BezierArcCircle, Cy-Ry, Cx+Rx, Cy-Ry*BezierArcCircle)
```

<a id="sym-901139"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporter.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogSVGImporter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-901140"></a>

## FSVGImporterModule::CreateDefaultSVGData

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporter.cpp, строка 10 · function

```
USVGData * FSVGImporterModule::CreateDefaultSVGData() const
```

AST · строки 10–18

```
12 Если (!OnDefaultSVGDataRequested.IsBound())
14   Возвращает nullptr
17 Возвращает OnDefaultSVGDataRequested.Execute()
```

<a id="sym-901141"></a>

## USVGImporterSettings::USVGImporterSettings

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterSettings.cpp, строка 5 · function

```
USVGImporterSettings::USVGImporterSettings()
```

AST · строки 5–9

```
7 Записывает в CategoryName значение TEXT("Motion Design")
8 Записывает в SectionName значение TEXT("SVG Importer")
```

<a id="sym-901142"></a>

## USVGImporterSettings::USVGImporterSettings

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterSettings.h, строка 15 · prototype

```
USVGImporterSettings::USVGImporterSettings()
```

[Разбор связанной реализации](symbols-0902.md#sym-901141)

<a id="sym-901143"></a>

## USVGImporterSettings::GetSplineConversionQuality

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterSettings.h, строка 17 · function

```
ESVGSplineConversionQuality USVGImporterSettings::GetSplineConversionQuality() const
```

AST · строки 17–17

```
17 Возвращает SplineConversionQuality
```

<a id="sym-901144"></a>

## RemoveInline

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 51 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void RemoveInline(FString & InOutString,const TArray<ANSICHAR> & InCharsToRemove)
```

AST · строки 51–77

```
53 Объявляет — const int32 StringLength = InOutString.Len();
54 Если (StringLength == 0)
56   Завершает вызов без значения
59 Объявляет — TCHAR* RawData = InOutString.GetCharArray().GetData();
60 Объявляет — int32 CopyToIndex = 0;
61 Цикл — for (int32 CopyFromIndex = 0; CopyFromIndex < StringLength; ++CopyFromIndex)
63   Если (!InCharsToRemove.Contains(RawData[CopyFromIndex]))
66     Записывает в RawData[CopyToIndex] значение RawData[CopyFromIndex]
67     Операция — ++CopyToIndex
72 Если (CopyToIndex <= StringLength)
74   Записывает в RawData[CopyToIndex] значение TEXT('\0')
75   Вызывает InOutString.GetCharArray().SetNum(CopyToIndex + 1, EAllowShrinking::No)
```

<a id="sym-901145"></a>

## RemoveInline

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 79 · function

```
void RemoveInline(FString & InOutString,ANSICHAR CharToRemove)
```

AST · строки 79–83

```
81 Объявляет — const TArray<ANSICHAR>& CharsToRemove = {CharToRemove};
82 Вызывает RemoveInline(InOutString, CharsToRemove)
```

<a id="sym-901146"></a>

## FSVGImporterUtils::ConvertSVGSplineToPolyLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 87 · function

```
bool FSVGImporterUtils::ConvertSVGSplineToPolyLine(const USplineComponent * InSplineComponent,ESplineCoordinateSpace::Type InCoordinateSpace,float InMaxSquareDistanceFromSpline,TArray<FVector> & OutPoints)
```

AST · строки 87–122

```
90 Объявляет — const int32 NumSegments = InSplineComponent->GetNumberOfSplineSegments();
91 Вызывает OutPoints.Empty()
92 Вызывает OutPoints.Reserve(NumSegments * 2)
94 Объявляет — TArray<FVector> SegmentPoints;
95 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumSegments; ++SegmentIndex)
97   Объявляет — const double StartDist = InSplineComponent->GetDistanceAlongSplineAtSplinePoint(SegmentIndex);
98   Объявляет — const double StopDist = InSplineComponent->GetDistanceAlongSplineAtSplinePoint(SegmentIndex + 1);
101   Если (StopDist - StartDist > InMaxSquareDistanceFromSpline)
103     Если (InSplineComponent->ConvertSplineSegmentToPolyLine(SegmentIndex, InCoordinateSpace, InMaxSquareDistanceFromSpline, SegmentPoints))
105       Если (OutPoints.Num() > 0)
111         Если (OutPoints.Last() == SegmentPoints[0])
113           Вызывает OutPoints.RemoveAt(OutPoints.Num() - 1)
116       Вызывает OutPoints.Append(SegmentPoints)
121 Возвращает !OutPoints.IsEmpty()
```

<a id="sym-901147"></a>

## FSVGImporterUtils::ShouldPolygonBeDrawn

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 124 · function

```
bool FSVGImporterUtils::ShouldPolygonBeDrawn(const FSVGPathPolygon & ShapeToCheck,const TArray<FSVGPathPolygon> & Polygons,bool & bOutIsClockwise)
```

AST · строки 124–214

```
133 Объявляет — UE::Math::TVector2<double> RightMost = ShapeToCheck.GetPolygon().GetVertices()[0];
135 Перебор — for (const UE::Math::TVector2<double>& Vertex : ShapeToCheck.GetPolygon().GetVertices())
137   Если (RightMost.Y < Vertex.Y)
139     Записывает в RightMost значение Vertex
141   Иначе
141     Если (RightMost.Y == Vertex.Y)
143       Если (RightMost.X > Vertex.X)
145         Записывает в RightMost значение Vertex
150 Объявляет — static constexpr int32 PolyscanRayLength = 10000;
151 Объявляет — static constexpr float PolyscanRayStartOffset = 0.001f;
153 Объявляет — const UE::Math::TVector2<double> Start = RightMost + UE::Math::TVector2<double>(1, 1) * PolyscanRayStartOffset;
154 Объявляет — const UE::Math::TVector2<double> End = Start + UE::Math::TVector2<double>(1, 1) * PolyscanRayLength;
156 Объявляет — UE::Geometry::TSegment2<double> Ray;
157 Вызывает Ray.SetStartPoint(Start)
158 Вызывает Ray.SetEndPoint(End)
162 Объявляет — int32 Count;
163 Если (ShapeToCheck.GetPolygon().IsClockwise())
165   Записывает в Count значение 1
166   Записывает в bOutIsClockwise значение true
168 Иначе
170   Записывает в Count значение -1
171   Записывает в bOutIsClockwise значение false
175 Перебор — for (const FSVGPathPolygon& Shape : Polygons)
177   Если (Shape.GetPolygon().GetVertices() == ShapeToCheck.GetPolygon().GetVertices())
179     Переходит к следующей итерации — continue;
182   Объявляет — TArray<UE::Geometry::TSegment2<double>> Intersections;
183   Если (FindIntersectingSegments(Ray, Shape.GetPolygon(), Intersections))
186     Перебор — for (const UE::Geometry::TSegment2<double>& Seg : Intersections)
189       Объявляет — const FVector2D S(Seg.EndPoint().X - Seg.StartPoint().X, Seg.EndPoint().Y - Seg.StartPoint().Y);
192       Объявляет — const FVector2D R(Ray.Direction);
195       Если (FVector2D::CrossProduct(R, S) > 0)
197         Операция — Count--
199       Иначе
201         Операция — Count++
208 Если (Count == 0)
210   Возвращает false
213 Возвращает true
```

<a id="sym-901148"></a>

## FSVGImporterUtils::RotateAroundCustomPivot

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 216 · function

```
void FSVGImporterUtils::RotateAroundCustomPivot(FVector & OutPointToRotate,const FVector & InPivotPosition,float InAngle)
```

AST · строки 216–227

```
218 Объявляет — FVector Point = OutPointToRotate;
220 Обновляет Point операцией -= с InPivotPosition
222 Записывает в Point значение Point.RotateAngleAxis(InAngle, FVector::BackwardVector)
224 Обновляет Point операцией += с InPivotPosition
226 Записывает в OutPointToRotate значение Point
```

<a id="sym-901149"></a>

## FSVGImporterUtils::GetColorFromSVGString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 229 · function

```
FColor FSVGImporterUtils::GetColorFromSVGString(FString InColorString)
```

AST · строки 229–306

```
231 Объявляет — using namespace UE::SVGImporter::Public;
233 Объявляет — FColor OutColor = FColor::White;
235 Если (InColorString.StartsWith(SVGConstants::HexPrefix))
238   Записывает в OutColor значение FColor::FromHex(InColorString)
240 Иначе
240   Если (InColorString.StartsWith(SVGConstants::RGB))
244     Вызывает InColorString.RemoveFromStart(SVGConstants::RGB)
247     Если (InColorString.StartsWith(SVGConstants::A))
249       Вызывает InColorString.RemoveFromStart(SVGConstants::A)
252     Вызывает InColorString.RemoveFromStart(TEXT("("))
253     Вызывает InColorString.RemoveFromEnd(TEXT(")"))
255     Объявляет — TArray<FString> ColorValues;
256     Вызывает InColorString.ParseIntoArray(ColorValues, TEXT(","))
258     Если (ColorValues.Num() >= 3)
260       Если (ColorValues[0].IsNumeric() && ColorValues[1].IsNumeric() && ColorValues[2].IsNumeric())
262         Объявляет — const int32 R = FCString::Atoi(*ColorValues[0]);
263         Объявляет — const int32 G = FCString::Atoi(*ColorValues[1]);
264         Объявляет — const int32 B = FCString::Atoi(*ColorValues[2]);
266         Если (ColorValues.Num() >= 4)
268           Если (ColorValues[3].IsNumeric())
270             Объявляет — const int32 A = FCString::Atoi(*ColorValues[3]);
271             Записывает в OutColor значение FColor(R, G, B, A)
274         Иначе
276           Записывает в OutColor значение FColor(R, G, B)
281   Иначе
281     Если (InColorString.StartsWith(SVGConstants::RGBA))
283       Вызывает InColorString.RemoveFromStart(FString(SVGConstants::RGBA) + TEXT("("))
284       Вызывает InColorString.RemoveFromEnd(TEXT(")"))
286       Объявляет — TArray<FString> ColorValues;
287       Вызывает InColorString.ParseIntoArray(ColorValues, TEXT(","))
290     Иначе
290       Если (InColorString.Equals(SVGConstants::Transparent))
293       Иначе
293         Если (InColorString.Equals(SVGConstants::None))
297         Иначе
299           Если (const TCHAR** SVGColorPtr = SVGConstants::Colors.Find(*InColorString))
301             Записывает в OutColor значение FColor::FromHex(*SVGColorPtr)
305 Возвращает OutColor
```

<a id="sym-901150"></a>

## FSVGImporterUtils::StylesFromCSS

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 308 · function

```
TArray<FSVGStyle> FSVGImporterUtils::StylesFromCSS(FString InData)
```

AST · строки 308–440

```
310 Вызывает RemoveInline(InData, {' ', '\n', '\t', '\r'})
312 Объявляет — TArray<FSVGStyle> OutStyles;
315 Объявляет — const TCHAR *Start = InData.GetCharArray().GetData();
316 Объявляет — const int32 Length = InData.Len();
318 Если (Start)
320   Объявляет — int32 CurrClassNameBeginIndex = 0;
321   Объявляет — int32 CurrClassContentBeginIndex = INDEX_NONE;
323   Объявляет — int32 CurrAttributeNameBeginIndex = INDEX_NONE;
324   Объявляет — int32 CurrAttributeNameEndIndex = INDEX_NONE;
326   Объявляет — int32 CurrAttributeValueBeginIndex = INDEX_NONE;
328   Объявляет — TMap<FString, FString> CurrStyleAttributes;
329   Объявляет — FString CurrClassName;
332   Цикл — for (int32 i = 0; i < Length; i++)
334     Объявляет — const TCHAR* CurrentCharacter = Start + i;
337     Если (FCString::Strncmp(CurrentCharacter, TEXT("{"), 1) == 0)
339       Если (CurrClassContentBeginIndex == INDEX_NONE)
341         Записывает в CurrClassContentBeginIndex значение i + 1
343         Объявляет — const int32 CurrClassNameEndIndex = i;
344         Объявляет — const int32 ClassNameLength = CurrClassNameEndIndex - CurrClassNameBeginIndex;
345         Если (ClassNameLength >= 0)
348           Записывает в CurrClassName значение FString::ConstructFromPtrSize(Start + CurrClassNameBeginIndex, ClassNameLength)
349           Если (CurrClassName.StartsWith("."))
351             Вызывает CurrClassName.RemoveAt(0)
354           Записывает в CurrAttributeNameBeginIndex значение i + 1
357       Иначе
359         Вызывает UE_LOGF(LogSVGImporter, Warning, "Unexpected '{' found while parsing SVG CSS style string.")
363     Иначе
363       Если (FCString::Strncmp(CurrentCharacter, TEXT(":"), 1) == 0)
365         Если (CurrAttributeValueBeginIndex == INDEX_NONE)
367           Записывает в CurrAttributeValueBeginIndex значение i + 1
368           Записывает в CurrAttributeNameEndIndex значение i
370         Иначе
372           Вызывает UE_LOGF(LogSVGImporter, Warning, "Unexpected ':' found while parsing SVG CSS style string.")
376       Иначе
376         Если (FCString::Strncmp(CurrentCharacter, TEXT(";"), 1) == 0 || FCString::Strncmp(CurrentCharacter, TEXT("}"), 1) == 0)
379           Если (CurrAttributeNameEndIndex != INDEX_NONE && CurrAttributeValueBeginIndex != INDEX_NONE)
381             Объявляет — const int32 CurrAttributeValueEndIndex = i;
383             Объявляет — const int32 AttributeNameLength = CurrAttributeNameEndIndex - CurrAttributeNameBeginIndex;
384             Объявляет — const int32 AttributeValueLength = CurrAttributeValueEndIndex - CurrAttributeValueBeginIndex;
385             Если (AttributeNameLength >= 0 || AttributeValueLength >= 0)
387               Объявляет — FString AttributeName = FString::ConstructFromPtrSize(Start + CurrAttributeNameBeginIndex, AttributeNameLength);
388               Вызывает AttributeName.RemoveSpacesInline()
390               Объявляет — FString AttributeValue = FString::ConstructFromPtrSize(Start + CurrAttributeValueBeginIndex, CurrAttributeValueEndIndex - CurrAttributeValueBeginIndex);
391               Вызывает AttributeValue.RemoveSpacesInline()
393               Вызывает CurrStyleAttributes.Add(AttributeName, AttributeValue)
395               Записывает в CurrAttributeNameBeginIndex значение i + 1
396               Записывает в CurrAttributeNameEndIndex значение INDEX_NONE
397               Записывает в CurrAttributeValueBeginIndex значение INDEX_NONE
399             Иначе
401               Вызывает UE_LOGF(LogSVGImporter, Warning, "Error parsing attribute, skipping.")
404           Иначе
406             Вызывает UE_LOGF(LogSVGImporter, Warning, "Unexpected ';' found while parsing SVG CSS style string.")
411     Если (FCString::Strncmp(CurrentCharacter, TEXT("}"), 1) == 0)
413       Если (CurrClassContentBeginIndex != INDEX_NONE)
418         Объявляет — FSVGStyle NewStyle;
421         Записывает в CurrClassNameBeginIndex значение i + 1
422         Записывает в CurrClassContentBeginIndex значение INDEX_NONE
424         Вызывает NewStyle.SetName(CurrClassName)
425         Вызывает NewStyle.FillFromAttributesMap(CurrStyleAttributes)
426         Вызывает OutStyles.Add(NewStyle)
428         Вызывает CurrStyleAttributes.Empty()
429         Записывает в CurrClassName значение TEXT("")
431       Иначе
433         Вызывает UE_LOGF(LogSVGImporter, Warning, "Unexpected '}' found while parsing SVG CSS style string.")
439 Возвращает OutStyles
```

<a id="sym-901151"></a>

## FSVGImporterUtils::SetSVGMatrixFromTransformString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 442 · function

```
bool FSVGImporterUtils::SetSVGMatrixFromTransformString(const FString & InTransformString,FSVGMatrix & OutSVGMatrix)
```

AST · строки 442–467

```
444 Объявляет — using namespace UE::SVGImporter::Public;
446 Объявляет — TArray<float> ParsedMatrixValues;
447 Вызывает ParsedMatrixValues.AddDefaulted(6)
448 Вызывает nsvgParseTransform(GetData(ParsedMatrixValues), StringCast<ANSICHAR>(*InTransformString).Get())
450 Если (ParsedMatrixValues.Num() == 6)
452   Записывает в OutSVGMatrix.A значение ParsedMatrixValues[0]
453   Записывает в OutSVGMatrix.B значение ParsedMatrixValues[1]
454   Записывает в OutSVGMatrix.C значение ParsedMatrixValues[2]
455   Записывает в OutSVGMatrix.D значение ParsedMatrixValues[3]
456   Записывает в OutSVGMatrix.Tx значение ParsedMatrixValues[4] * SVGScaleFactor
457   Записывает в OutSVGMatrix.Ty значение -ParsedMatrixValues[5] * SVGScaleFactor
459   Записывает в OutSVGMatrix.bIsMatrix значение true
461   Вызывает OutSVGMatrix.Decompose()
463   Возвращает true
466 Возвращает false
```

<a id="sym-901152"></a>

## FSVGImporterUtils::FindIntersectingSegments

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 469 · function

```
bool FSVGImporterUtils::FindIntersectingSegments(const UE::Geometry::TSegment2<double> & InRay,const UE::Geometry::TPolygon2<double> & InOtherPoly,TArray<UE::Geometry::TSegment2<double>> & OutArray)
```

AST · строки 469–489

```
471 Вызывает OutArray.Empty()
473 Если (!InOtherPoly.Intersects(InRay))
475   Возвращает false
478 Перебор — for (const UE::Geometry::TSegment2<double>& Seg : InOtherPoly.Segments())
482   Если (InRay.Intersects(Seg))
484     Вызывает OutArray.Add(Seg)
488 Возвращает !OutArray.IsEmpty()
```

<a id="sym-901153"></a>

## FSVGImporterUtils::GetAverageColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 491 · function

```
FLinearColor FSVGImporterUtils::GetAverageColor(const TArray<FLinearColor> & InColors)
```

AST · строки 491–505

```
493 Если (InColors.IsEmpty())
495   Возвращает FLinearColor::Black
498 Объявляет — FLinearColor OutColor = FLinearColor::Transparent;
499 Перебор — for (const FLinearColor& Color : InColors)
501   Обновляет OutColor операцией += с Color
504 Возвращает OutColor/InColors.Num()
```

<a id="sym-901154"></a>

## FSVGImporterUtils::GetAvailableFolderPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 508 · function

```
bool FSVGImporterUtils::GetAvailableFolderPath(const FString & InAssetPath,FString & OutAssetPath)
```

AST · строки 508–553

```
510 Объявляет — FString AssetPath = InAssetPath;
513 Объявляет — constexpr uint32 MaxTries = 100;
515 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
516 Объявляет — FString MyConfigDirectory = FPaths::ProjectContentDir();
517 Объявляет — FString DirectoryToCheck = FPackageName::LongPackageNameToFilename(*AssetPath);
519 Если (FileManager.DirectoryExists(*DirectoryToCheck))
521   Объявляет — uint32 Count = 1;
523   Объявляет — FString TempPath = AssetPath + FString(TEXT("_") + FString::FromInt(Count));
524   Записывает в DirectoryToCheck значение FPackageName::LongPackageNameToFilename(*TempPath)
526   Цикл с условием — while (FileManager.DirectoryExists(*DirectoryToCheck))
528     Операция — Count++
530     Если (Count > MaxTries)
532       Объявляет — FFormatNamedArguments Args;
533       Вызывает Args.Add(TEXT("MaxTries"), MaxTries)
534       Объявляет — static FText MessageTitle(NSLOCTEXT("SVGBakeActorDialog", "SVGBakeActor", "SVG actor baking dialog"));
535       Объявляет — const EAppReturnType::Type Ret = FMessageDialog::Open( EAppMsgType::Ok, FText::Format(NSLOCTEXT("SVGBakeActor" , "BakeError" , "Error while baking Actor from SVG Actor! \n Folder already exists. \n Are there more than {MaxTries} Baked Blueprints of this SVG in the same folder?"), Args), MessageTitle);
539       Возвращает false
542     Записывает в TempPath значение AssetPath + FString(TEXT("_") + FString::FromInt(Count))
543     Записывает в DirectoryToCheck значение FPackageName::LongPackageNameToFilename(*TempPath)
546   Записывает в AssetPath значение TempPath
549 Вызывает AssetPath.Append(TEXT("/"))
550 Записывает в OutAssetPath значение AssetPath
552 Возвращает true
```

<a id="sym-901155"></a>

## FSVGImporterUtils::CreateSVGTexture

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 555 · function

```
UTexture2D * FSVGImporterUtils::CreateSVGTexture(const FString & InSVGString,UObject * InOuter)
```

AST · строки 555–633

```
557 Если (InSVGString.IsEmpty() || !InOuter)
559   Возвращает nullptr
563 Объявляет — constexpr static int32 SVG_BPP = 4;
564 Объявляет — constexpr static int32 SVG_DPI = 96;
565 Объявляет — constexpr static int32 SVG_AbsoluteMaxTextureDim = 16384;
566 Операция — static_assert(static_cast<int64>(SVG_AbsoluteMaxTextureDim) * SVG_AbsoluteMaxTextureDim * SVG_BPP <= TNumericLimits<int32>::Max() , "SVG pixel buffer size must fit in int32. Used by TArray and FTextureSource");
569 Объявляет — const int32 RHIMaxTextureDim = GIsRHIInitialized ? static_cast<int32>(GetMax2DTextureDimension()) : SVG_AbsoluteMaxTextureDim;
570 Объявляет — const int32 SVG_MaxTextureDim = static_cast<int32>(FMath::RoundDownToPowerOfTwo64(FMath::Clamp(RHIMaxTextureDim, 1, SVG_AbsoluteMaxTextureDim)));
572 Объявляет — NSVGimage* Image = nsvgParse(TCHAR_TO_ANSI(*InSVGString), "px", SVG_DPI);
574 Если (!Image)
576   Возвращает nullptr
580 Объявляет — const float MaxDim = FMath::Max(Image->width, Image->height);
581 Если (!FMath::IsFinite(Image->width) || !FMath::IsFinite(Image->height) || MaxDim < 1.0f)
583   Вызывает UE_LOGF(LogSVGImporter, Warning, "Could not create SVG texture: the SVG resolves to invalid dimensions (%f x %f)", Image->width, Image->height)
584   Вызывает nsvgDelete(Image)
585   Возвращает nullptr
588 Вызывает UE_CLOGF(MaxDim > static_cast<float>(SVG_MaxTextureDim), LogSVGImporter, Warning , "SVG dimensions (%f x %f) exceed the %d px texture limit, rasterization will be done at a reduced resolution", Image->width, Image->height, SVG_MaxTextureDim)
591 Объявляет — const uint32 ClampedDim = static_cast<uint32>(FMath::Clamp(MaxDim, 1.0f, static_cast<float>(SVG_MaxTextureDim)));
592 Объявляет — const int32 TextureDim = static_cast<int32>(FMath::RoundUpToPowerOfTwo(ClampedDim));
593 Объявляет — const float Scale = static_cast<float>(TextureDim)/MaxDim;
594 Объявляет — const float XOffset = Scale * FMath::Max(0, (MaxDim - Image->width)/2.0f);
595 Объявляет — const float YOffset = Scale * FMath::Max(0, (MaxDim - Image->height)/2.0f);
597 Объявляет — TArray<uint8> PixelData;
598 Вызывает PixelData.AddUninitialized(TextureDim * TextureDim * SVG_BPP)
599 Объявляет — const int32 Stride = TextureDim * SVG_BPP;
600 Объявляет — NSVGrasterizer* Rasterizer = nsvgCreateRasterizer();
602 Если (!Rasterizer)
604   Вызывает nsvgDelete(Image)
605   Возвращает nullptr
608 Вызывает nsvgRasterizeFull(Rasterizer, Image, XOffset, YOffset, Scale, Scale, PixelData.GetData(), TextureDim, TextureDim, Stride)
610 Вызывает nsvgDeleteRasterizer(Rasterizer)
611 Вызывает nsvgDelete(Image)
613 Объявляет — const FString BaseTextureName = FString(TEXT("SVGTexture"));
614 Объявляет — const FName TextureName = MakeUniqueObjectName(InOuter, UTexture2D::StaticClass(), FName(*BaseTextureName));
616 Объявляет — UTexture2D* SVGTexture = NewObject<UTexture2D>(InOuter, UTexture2D::StaticClass(), TextureName, RF_Public | RF_Transactional);
618 Если (!SVGTexture)
620   Возвращает nullptr
623 Вызывает SVGTexture->SetPlatformData(new FTexturePlatformData())
624 Записывает в SVGTexture->GetPlatformData()->SizeX значение TextureDim
625 Записывает в SVGTexture->GetPlatformData()->SizeY значение TextureDim
626 Вызывает SVGTexture->GetPlatformData()->SetNumSlices(1)
627 Записывает в SVGTexture->GetPlatformData()->PixelFormat значение EPixelFormat::PF_B8G8R8A8
629 Вызывает SVGTexture->Source.Init(TextureDim, TextureDim, 1, 1, ETextureSourceFormat::TSF_BGRA8, PixelData.GetData())
630 Вызывает SVGTexture->UpdateResource()
632 Возвращает SVGTexture
```

<a id="sym-901156"></a>

## FSVGImporterUtils::BakeSVGActorToBlueprint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 635 · function

```
void FSVGImporterUtils::BakeSVGActorToBlueprint(const ASVGActor * InSVGActorToBake,const FString & InAssetPath)
```

AST · строки 635–796

```
637 Объявляет — FString AssetsRootPath;
640 Вызывает GetAvailableFolderPath(InAssetPath, AssetsRootPath)
642 Объявляет — TArray<FSVGBakeElement> BakedElements;
643 Объявляет — TMap<FString, UMaterialInstance*> GeneratedMaterialInstances;
645 Объявляет — FScopedSlowTask MainBakeTask(3, LOCTEXT("BakeSVGActor", "Baking SVG Actor to Blueprint"));
646 Вызывает MainBakeTask.MakeDialog(true)
648 Объявляет — bool bIsCanceled = false;
652 Вызывает MainBakeTask.EnterProgressFrame()
654 Объявляет — const TArray<TObjectPtr<USVGFillComponent>>& FillComponents = InSVGActorToBake->GetFillComponents();
656 Объявляет — FScopedSlowTask GenFillCompsMeshesTask(FillComponents.Num(), LOCTEXT("GeneratingFillComponentsMeshes", "Generating fill components static meshes"));
657 Вызывает GenFillCompsMeshesTask.MakeDialog()
659 Перебор — for (USVGFillComponent* FillComponent : FillComponents)
661   Если (MainBakeTask.ShouldCancel())
663     Записывает в bIsCanceled значение true
664     Выходит из ближайшего цикла или switch — break;
667   Вызывает GenFillCompsMeshesTask.EnterProgressFrame()
669   Если (UStaticMesh* BakedMesh = BakeSVGDynamicMeshToStaticMesh(FillComponent, AssetsRootPath + TEXT("Assets/"), GeneratedMaterialInstances))
671     Объявляет — FSVGBakeElement BakeElem;
672     Записывает в BakeElem.Mesh значение BakedMesh
673     Записывает в BakeElem.Transform значение InSVGActorToBake->GetFillShapesRootComponent()->GetRelativeTransform() * FillComponent->GetRelativeTransform()
674     Записывает в BakeElem.Name значение BakedMesh->GetName()
675     Вызывает BakedElements.Add(BakeElem)
682 Вызывает MainBakeTask.EnterProgressFrame()
684 Объявляет — const TArray<TObjectPtr<USVGStrokeComponent>>& StrokeComponents = InSVGActorToBake->GetStrokeComponents();
686 Объявляет — FScopedSlowTask BakeStrokeCompsTask(StrokeComponents.Num(), LOCTEXT("GeneratingStrokeComponentsMeshes", "Generating stroke components static meshes"));
687 Вызывает BakeStrokeCompsTask.MakeDialog()
689 Перебор — for (USVGStrokeComponent* StrokeComponent : StrokeComponents)
691   Если (MainBakeTask.ShouldCancel())
693     Записывает в bIsCanceled значение true
694     Выходит из ближайшего цикла или switch — break;
697   Вызывает BakeStrokeCompsTask.EnterProgressFrame()
699   Если (UStaticMesh* BakedMesh = BakeSVGDynamicMeshToStaticMesh(StrokeComponent, AssetsRootPath + TEXT("Assets/"), GeneratedMaterialInstances))
701     Объявляет — FSVGBakeElement BakeElem;
702     Записывает в BakeElem.Mesh значение BakedMesh
703     Записывает в BakeElem.Transform значение InSVGActorToBake->GetStrokeShapesRootComponent()->GetRelativeTransform() * StrokeComponent->GetRelativeTransform()
704     Записывает в BakeElem.Name значение BakedMesh->GetName()
705     Вызывает BakedElements.Add(BakeElem)
711 Вызывает MainBakeTask.EnterProgressFrame()
714 Вызывает GeneratedMaterialInstances.Empty()
716 Объявляет — const FString BakedNameString = InSVGActorToBake->GetSVGName() + TEXT("_Baked");
717 Объявляет — const FString TempActorPackageName = AssetsRootPath + BakedNameString;
718 Объявляет — UPackage* Package = CreatePackage(*TempActorPackageName);
720 Если (IsValid(Package))
722   Вызывает Package->FullyLoad()
724   Объявляет — FScopedSlowTask BakeSVGActorTask(BakedElements.Num(), LOCTEXT("BakeSVGActorToBP", "Adding baked meshes to generated Blueprint"));
725   Вызывает BakeSVGActorTask.MakeDialog()
727   Объявляет — const FName BakedName = FName(BakedNameString);
729   Объявляет — ASVGBakedActor* BakedActor = NewObject<ASVGBakedActor>(Package, BakedName, RF_Public | RF_Standalone);
731   Если (IsValid(BakedActor) && !bIsCanceled)
733     Перебор — for (const FSVGBakeElement& Elem : BakedElements)
735       Если (MainBakeTask.ShouldCancel())
737         Записывает в bIsCanceled значение true
738         Выходит из ближайшего цикла или switch — break;
741       Вызывает BakeSVGActorTask.EnterProgressFrame()
743       Вызывает BakedActor->SVGBakeElements.Add(Elem)
745       Объявляет — FString PrefixStr = TEXT("SVG_StaticMesh");
748       Объявляет — UStaticMeshComponent* NewSVGComp = NewObject<UStaticMeshComponent>(BakedActor, FName(*Elem.Name));
749       Вызывает NewSVGComp->SetupAttachment(BakedActor->GetRootComponent())
750       Вызывает BakedActor->AddInstanceComponent(NewSVGComp)
751       Вызывает NewSVGComp->SetStaticMesh(Elem.Mesh)
752       Вызывает NewSVGComp->SetRelativeTransform(Elem.Transform)
755     Объявляет — FKismetEditorUtilities::FCreateBlueprintFromActorParams Params;
756     Записывает в Params.ParentClassOverride значение ASVGBakedActor::StaticClass()
757     Записывает в Params.bReplaceActor значение false
758     Записывает в Params.bOpenBlueprint значение false
760     Объявляет — const FString BlueprintPath = AssetsRootPath + (TEXT("BP_") + BakedNameString);
762     Объявляет — bool bAlreadyExists = FPackageName::DoesPackageExist(BlueprintPath);
764     Если (!bAlreadyExists && !bIsCanceled)
766       Объявляет — UBlueprint* NewActorBP = FKismetEditorUtilities::CreateBlueprintFromActor(BlueprintPath, BakedActor, Params);
767       Вызывает FAssetRegistryModule::AssetCreated(NewActorBP)
769       Если (IsValid(NewActorBP))
771         Вызывает NewActorBP->GetPackage()->FullyLoad()
773         Если (UPackage* BP_Package = NewActorBP->GetPackage())
775           Вызывает BP_Package->SetDirtyFlag(true)
777           Объявляет — const FString BlueprintAssetFilename = FPackageName::LongPackageNameToFilename(BP_Package->GetPathName(), FPackageName::GetAssetPackageExtension());
778           Объявляет — FSavePackageArgs SavePackageArgs;
779           Записывает в SavePackageArgs.TopLevelFlags значение RF_Public | RF_Standalone
780           Вызывает UPackage::SavePackage(BP_Package, nullptr, *BlueprintAssetFilename, SavePackageArgs)
787 Если (MainBakeTask.ShouldCancel())
789   Записывает в bIsCanceled значение true
792 Если (bIsCanceled)
794   Вызывает FFileManagerGeneric::Get().DeleteDirectory(*AssetsRootPath, true, true)
```

<a id="sym-901157"></a>

## FSVGImporterUtils::BakeSVGDynamicMeshToStaticMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 798 · function

```
UStaticMesh * FSVGImporterUtils::BakeSVGDynamicMeshToStaticMesh(USVGDynamicMeshComponent * InSVGDynamicMeshToBake,const FString & InAssetPath,TMap<FString,UMaterialInstance * > & OutGeneratedMaterialInstances)
```

AST · строки 798–901

```
800 Объявляет — EGeometryScriptOutcomePins OutResult;
802 Объявляет — FGeometryScriptCreateNewStaticMeshAssetOptions Options;
804 Объявляет — FGeometryScriptUniqueAssetNameOptions NamingOptions;
805 Записывает в NamingOptions.UniqueIDDigits значение 2
806 Объявляет — const FString FolderPath = InAssetPath;
807 Объявляет — const FString AssetName = TEXT("SM_") + InSVGDynamicMeshToBake->GetName();
809 Объявляет — FString BakedMeshUniqueName = AssetName;
810 Объявляет — FString BakedMeshUniquePathAndName = FPaths::Combine(FolderPath, BakedMeshUniqueName);
812 Объявляет — UStaticMesh* BakedMesh = UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMesh(InSVGDynamicMeshToBake->GetDynamicMesh(), BakedMeshUniquePathAndName, Options, OutResult);
814 Если (OutResult == EGeometryScriptOutcomePins::Failure)
816   Объявляет — static FText MessageTitle(NSLOCTEXT("SVGBakeMeshDialog", "SVGBake", "SVG mesh baking dialog"));
817   Объявляет — const EAppReturnType::Type Ret = FMessageDialog::Open( EAppMsgType::Ok, FText(NSLOCTEXT("SVGBakeMesh" , "BakeError" , "Error while baking static mesh! \n Sorry about that :(") ), MessageTitle);
822 Иначе
824   Вызывает BakedMeshUniqueName.RemoveFromStart(TEXT("SM_"))
826   Объявляет — FString MaterialPackageName = FolderPath + TEXT("MI_") + BakedMeshUniqueName;
827   Объявляет — UPackage* MaterialInstancePackage = CreatePackage(*MaterialPackageName);
829   Если (IsValid(MaterialInstancePackage))
831     Вызывает MaterialInstancePackage->FullyLoad()
832     Объявляет — UMaterialInstance* NewMaterialInstance = nullptr;
834     Если (OutGeneratedMaterialInstances.Num() > 0)
836       Объявляет — bool bAlreadyExists = false;
837       Объявляет — FString PackageNameFromKey;
838       Перебор — for (const TPair<FString, UMaterialInstance*>& MaterialElem : OutGeneratedMaterialInstances)
840         Если (MaterialElem.Value->Equivalent(InSVGDynamicMeshToBake->GetMeshMaterialInstance()))
842           Записывает в bAlreadyExists значение true
843           Записывает в PackageNameFromKey значение MaterialElem.Key
846       Если (bAlreadyExists)
848         Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
850         Объявляет — FName MatPackageName(*PackageNameFromKey);
852         Объявляет — TArray<FAssetData> OutAssetData;
853         Вызывает AssetRegistryModule.Get().GetAssetsByPackageName(MatPackageName, OutAssetData)
855         Если (OutAssetData.Num() > 0)
857           Записывает в NewMaterialInstance значение CastChecked<UMaterialInstance>(OutAssetData[0].GetAsset())
862     Если (!IsValid(NewMaterialInstance))
864       Объявляет — FObjectDuplicationParameters MaterialInstanceDuplicateParams(InSVGDynamicMeshToBake->GetMeshMaterialInstance(), MaterialInstancePackage);
865       Записывает в MaterialInstanceDuplicateParams.DestName значение FName(TEXT("MI_") + BakedMeshUniqueName)
866       Записывает в MaterialInstanceDuplicateParams.ApplyFlags значение RF_Public | RF_Standalone
868       Записывает в NewMaterialInstance значение CastChecked<UMaterialInstance> (StaticDuplicateObjectEx(MaterialInstanceDuplicateParams))
870       Если (IsValid(NewMaterialInstance))
872         Вызывает FAssetRegistryModule::AssetCreated(NewMaterialInstance)
873         Вызывает MaterialInstancePackage->SetDirtyFlag(true)
874         Объявляет — const FString MaterialInstanceAssetFileName = FPackageName::LongPackageNameToFilename(MaterialInstancePackage->GetPathName(), FPackageName::GetAssetPackageExtension());
875         Объявляет — FSavePackageArgs SavePackageArgs;
876         Записывает в SavePackageArgs.TopLevelFlags значение RF_Public | RF_Standalone
877         Вызывает UPackage::SavePackage(MaterialInstancePackage, NewMaterialInstance, *MaterialInstanceAssetFileName, SavePackageArgs)
879         Вызывает OutGeneratedMaterialInstances.Add(MaterialPackageName, InSVGDynamicMeshToBake->GetMeshMaterialInstance())
883     Если (IsValid(NewMaterialInstance))
885       Если (UPackage* BakedMeshPackage = BakedMesh->GetPackage())
888         Вызывает BakedMesh->SetMaterial(0, NewMaterialInstance)
890         Вызывает BakedMeshPackage->SetDirtyFlag(true)
891         Объявляет — const FString BakedMeshAssetFileName = FPackageName::LongPackageNameToFilename(BakedMeshPackage->GetPathName(), FPackageName::GetAssetPackageExtension());
892         Объявляет — FSavePackageArgs BakedMeshSavePackageArgs;
893         Записывает в BakedMeshSavePackageArgs.TopLevelFlags значение RF_Public | RF_Standalone
894         Вызывает UPackage::SavePackage(BakedMeshPackage, nullptr, *BakedMeshAssetFileName, BakedMeshSavePackageArgs)
900 Возвращает BakedMesh
```

<a id="sym-901158"></a>

## ShowSVGActionErrorMessage

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 903 · function

```
void ShowSVGActionErrorMessage()
```

AST · строки 903–908

```
905 Вызывает FMessageDialog::Open(EAppMsgType::Ok , LOCTEXT("SVGActionErrorMessage", "Error while executing action on SVG Actor(s.") , LOCTEXT("SVGActionErrorMessageTitle", "SVG Actors Action Error"))
```

<a id="sym-901159"></a>

## FSVGImporterUtils::SplitSVGActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 910 · function

```
ASVGShapesParentActor * FSVGImporterUtils::SplitSVGActor(ASVGActor * InSVGActor)
```

AST · строки 910–979

```
912 Если (!InSVGActor)
914   Вызывает ShowSVGActionErrorMessage()
915   Возвращает nullptr
918 Объявляет — UWorld* World = InSVGActor->GetWorld();
919 Если (!World)
921   Вызывает ShowSVGActionErrorMessage()
922   Возвращает nullptr
925 Объявляет — FScopedTransaction Transaction(LOCTEXT("SplitSVGActor", "Split SVG Actor"));
926 Вызывает InSVGActor->Modify()
928 Объявляет — const FString SplitActorName = InSVGActor->GetActorNameOrLabel() + TEXT("_Split");
930 Объявляет — FActorSpawnParameters ParentActorSpawnParameters;
931 Записывает в ParentActorSpawnParameters.Name значение MakeUniqueObjectName(InSVGActor->GetOuter(), ASVGShapesParentActor::StaticClass(), FName(SplitActorName))
932 Объявляет — ASVGShapesParentActor* ShapesParentActor = World->SpawnActor<ASVGShapesParentActor>(ParentActorSpawnParameters);
934 Если (!ShapesParentActor)
936   Вызывает ShowSVGActionErrorMessage()
937   Возвращает nullptr
940 Вызывает ShapesParentActor->SetActorLabel(SplitActorName)
942 Объявляет — USceneComponent* ShapesParentActorRootComponent = ShapesParentActor->GetRootComponent();
943 Если (!ShapesParentActorRootComponent)
945   Записывает в ShapesParentActorRootComponent значение NewObject<USceneComponent>(ShapesParentActor)
947   Вызывает ShapesParentActor->AddInstanceComponent(ShapesParentActorRootComponent)
948   Вызывает ShapesParentActor->SetRootComponent(ShapesParentActorRootComponent)
951 Перебор — for (const TObjectPtr<USVGFillComponent>& FillComponent : InSVGActor->GetFillComponents())
953   Если (FillComponent)
955     Вызывает FSVGImporterUtils::CreateSVGShapeActorFromShape(InSVGActor, FillComponent, ShapesParentActor)
959 Перебор — for (const TObjectPtr<USVGStrokeComponent>& StrokeComponent : InSVGActor->GetStrokeComponents())
961   Если (StrokeComponent)
963     Вызывает FSVGImporterUtils::CreateSVGShapeActorFromShape(InSVGActor, StrokeComponent, ShapesParentActor)
967 Вызывает ShapesParentActor->SetActorTransform(InSVGActor->GetActorTransform())
969 Вызывает USVGEngineSubsystem::OnSVGActorSplit().ExecuteIfBound(ShapesParentActor)
971 Ветка препроцессора — #if WITH_EDITOR
972   Вызывает GEditor->SelectNone(true, true)
973   Вызывает GEditor->SelectActor(ShapesParentActor, false, true)
976 Вызывает InSVGActor->Destroy()
978 Возвращает ShapesParentActor
```

<a id="sym-901160"></a>

## FSVGImporterUtils::ConsolidateSVGActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 981 · function

```
ASVGJoinedShapesActor * FSVGImporterUtils::ConsolidateSVGActor(ASVGActor * InSVGActor)
```

AST · строки 981–1022

```
983 Если (!InSVGActor)
985   Вызывает ShowSVGActionErrorMessage()
986   Возвращает nullptr
989 Объявляет — FScopedTransaction Transaction(LOCTEXT("JoinSVGActor", "Join SVG Actor"));
990 Вызывает InSVGActor->Modify()
992 Объявляет — TArray<UDynamicMeshComponent*> ShapesToJoin;
993 Перебор — for (const TObjectPtr<UDynamicMeshComponent> ShapeComponent : InSVGActor->GetSVGDynamicMeshes())
995   Если (ShapeComponent)
997     Вызывает ShapesToJoin.Add(ShapeComponent)
1001 Объявляет — const FString JoinedActorName = InSVGActor->GetActorNameOrLabel() + TEXT("Joined");
1002 Объявляет — ASVGJoinedShapesActor* JoinedShapesActor = CreateSVGJoinedActor(InSVGActor->GetOuter(), ShapesToJoin, InSVGActor->GetActorTransform(), FName(JoinedActorName));
1004 Если (!JoinedShapesActor)
1006   Возвращает nullptr
1009 Вызывает JoinedShapesActor->GetDynamicMeshComponent()->SetSVGIsUnlit(InSVGActor->bSVGIsUnlit)
1011 Ветка препроцессора — #if WITH_EDITOR
1012   Вызывает GEditor->SelectNone(true, true)
1015 Вызывает InSVGActor->Destroy()
1017 Ветка препроцессора — #if WITH_EDITOR
1018   Вызывает GEditor->SelectActor(JoinedShapesActor, true, true)
1021 Возвращает JoinedShapesActor
```

<a id="sym-901161"></a>

## FSVGImporterUtils::CreateSVGJoinedActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 1024 · function

```
ASVGJoinedShapesActor * FSVGImporterUtils::CreateSVGJoinedActor(UObject * InOuter,const TArray<UDynamicMeshComponent * > & InShapesToJoin,const FTransform & InTransform,const FName & InBaseName)
```

AST · строки 1024–1130

```
1026 Если (!InOuter)
1028   Возвращает nullptr
1031 Объявляет — UWorld* World = InOuter->GetWorld();
1032 Если (!World)
1034   Возвращает nullptr
1037 Объявляет — FActorSpawnParameters ParentActorSpawnParameters;
1038 Записывает в ParentActorSpawnParameters.Name значение MakeUniqueObjectName(InOuter, ASVGJoinedShapesActor::StaticClass(), InBaseName)
1040 Объявляет — ASVGJoinedShapesActor* JoinedShapesActor = World->SpawnActor<ASVGJoinedShapesActor>(ParentActorSpawnParameters);
1041 Вызывает JoinedShapesActor->SetActorTransform(InTransform)
1043 Если (UJoinedSVGDynamicMeshComponent* SVGJoinedMeshComponent = JoinedShapesActor->GetDynamicMeshComponent())
1045   Объявляет — UDynamicMesh* SVGMesh = SVGJoinedMeshComponent->GetDynamicMesh();
1046   Если (!SVGMesh)
1048     Возвращает nullptr
1051   Вызывает SVGMesh->Reset()
1052   Объявляет — FJoinedSVGMeshParameters MeshParams;
1054   Объявляет — int32 MaterialIDCount = 0;
1055   Объявляет — TArray<UMaterialInterface*> SVGMaterialSet;
1057   Перебор — for (const TObjectPtr<UDynamicMeshComponent> ShapeDynamicMeshComponent : InShapesToJoin)
1059     Если (!ShapeDynamicMeshComponent)
1061       Переходит к следующей итерации — continue;
1064     Объявляет — UDynamicMesh* ShapeDynamicMesh = ShapeDynamicMeshComponent->GetDynamicMesh();
1065     Если (!ShapeDynamicMesh)
1067       Переходит к следующей итерации — continue;
1070     Объявляет — const TArray<UMaterialInterface*>& Materials = ShapeDynamicMeshComponent->GetMaterials();
1071     Если (Materials.Num() > 1)
1073       Объявляет — TArray<UMaterialInterface*> CompactedMaterials;
1074       Вызывает UGeometryScriptLibrary_MeshMaterialFunctions::CompactMaterialIDs(ShapeDynamicMesh, Materials, CompactedMaterials)
1077     Объявляет — bool bHasMaterialID = false;
1078     Объявляет — int32 MaxMaterialID = UGeometryScriptLibrary_MeshMaterialFunctions::GetMaxMaterialID(ShapeDynamicMesh, bHasMaterialID);
1079     Объявляет — const int32 MaterialID_Offset = MaterialIDCount;
1082     Цикл — for (int32 CurrentMaterialID = 0; CurrentMaterialID <= MaxMaterialID; CurrentMaterialID++)
1084       Если (UMaterialInterface* Material = ShapeDynamicMeshComponent->GetMaterial(CurrentMaterialID))
1086         Объявляет — FSVGShapeParameters ShapeParams;
1087         Вызывает Material->GetVectorParameterValue(FMaterialParameterInfo(TEXT("Color")), ShapeParams.Color)
1088         Записывает в ShapeParams.ShapeName значение ShapeDynamicMeshComponent->GetName()
1089         Записывает в ShapeParams.MaterialID значение MaterialIDCount
1090         Вызывает MeshParams.ShapesParameters.Add(ShapeParams)
1092         Вызывает SVGMaterialSet.Add(Material)
1093         Операция — MaterialIDCount++
1097     Если (MaterialID_Offset > 0)
1101       Вызывает ShapeDynamicMesh->EditMesh([&MaterialID_Offset] (FDynamicMesh3& EditMesh) { if (UE::Geometry::FDynamicMeshMaterialAttribute* MaterialIDs = EditMesh.Attributes()->GetMaterialID()) { for (const int32 TriangleID : EditMesh.TriangleIndicesItr()) { const int32 CurID = MaterialIDs->GetValue(TriangleID); MaterialIDs->SetValue(TriangleID, CurID + MaterialID_Offset); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
1115     Объявляет — FTransform SVGShapeWorldTransform = ShapeDynamicMeshComponent->GetComponentTransform();
1116     Объявляет — FTransform RelativeTransform = SVGShapeWorldTransform.GetRelativeTransform(InTransform);
1118     Вызывает UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMesh(SVGMesh, ShapeDynamicMesh, RelativeTransform)
1121   Записывает в MeshParams.bIsUnlit значение true
1122   Вызывает SVGJoinedMeshComponent->Initialize(MeshParams)
1123   Вызывает SVGJoinedMeshComponent->ConfigureMaterialSet(SVGMaterialSet)
1124   Вызывает SVGJoinedMeshComponent->StoreCurrentMesh()
1126   Возвращает JoinedShapesActor
1129 Возвращает nullptr
```

<a id="sym-901162"></a>

## FSVGImporterUtils::CreateSVGJoinedActor::__anon489a58c30102

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 1102 · function

```
FSVGImporterUtils::CreateSVGJoinedActor::__anon489a58c30102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 1102–1111

```
1101 Захват лямбды — [&MaterialID_Offset]
1103 Если (UE::Geometry::FDynamicMeshMaterialAttribute* MaterialIDs = EditMesh.Attributes()->GetMaterialID())
1105   Перебор — for (const int32 TriangleID : EditMesh.TriangleIndicesItr())
1107     Объявляет — const int32 CurID = MaterialIDs->GetValue(TriangleID);
1108     Вызывает MaterialIDs->SetValue(TriangleID, CurID + MaterialID_Offset)
```

<a id="sym-901163"></a>

## FSVGImporterUtils::CreateSVGShapeActorFromShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 1132 · function

```
ASVGShapeActor * FSVGImporterUtils::CreateSVGShapeActorFromShape(const ASVGActor * InSourceSVGActor,const USVGDynamicMeshComponent * InSVGShapeComponent,AActor * InShapesParentActor)
```

AST · строки 1132–1166

```
1134 Если (!InSVGShapeComponent)
1136   Возвращает nullptr
1139 Объявляет — UWorld* World = InSVGShapeComponent->GetWorld();
1140 Если (!World)
1142   Возвращает nullptr
1145 Объявляет — FTransform SVGShapeRelativeTransform = InSVGShapeComponent->GetRelativeTransform();
1147 Если (const USceneComponent* AttachParent = InSVGShapeComponent->GetAttachParent())
1149   Вызывает SVGShapeRelativeTransform.Accumulate(AttachParent->GetRelativeTransform())
1152 Объявляет — FActorSpawnParameters ShapeActorSpawnParameters;
1153 Записывает в ShapeActorSpawnParameters.Name значение MakeUniqueObjectName(InSourceSVGActor->GetOuter(), USVGFillComponent::StaticClass(), InSVGShapeComponent->GetFName())
1155 Объявляет — ASVGShapeActor* ShapeActor = World->SpawnActor<ASVGShapeActor>(ShapeActorSpawnParameters);
1156 Если (!ShapeActor)
1158   Возвращает nullptr
1161 Вызывает ShapeActor->SetShape(InSVGShapeComponent)
1162 Вызывает ShapeActor->AttachToActor(InShapesParentActor, FAttachmentTransformRules::SnapToTargetNotIncludingScale)
1163 Вызывает ShapeActor->SetActorRelativeTransform(SVGShapeRelativeTransform)
1165 Возвращает ShapeActor
```

<a id="sym-901164"></a>

## FSVGImporterUtils::JoinSVGDynamicMeshOwners

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGImporterUtils.cpp, строка 1168 · function

```
ASVGJoinedShapesActor * FSVGImporterUtils::JoinSVGDynamicMeshOwners(const TArray<ASVGDynamicMeshesContainerActor * > & InDynamicSVGShapesOwners)
```

AST · строки 1168–1235

```
1170 Если (InDynamicSVGShapesOwners.IsEmpty())
1172   Возвращает nullptr
1175 Объявляет — TArray<UDynamicMeshComponent*> ShapesToJoin;
1176 Объявляет — UObject* Outer = nullptr;
1178 Объявляет — FScopedTransaction Transaction(LOCTEXT("JoinSVGShapes", "Join SVG Shapes"));
1180 Объявляет — FVector AverageLocation = FVector::ZeroVector;
1181 Перебор — for (ASVGDynamicMeshesContainerActor* MeshesOwner : InDynamicSVGShapesOwners)
1183   Если (!MeshesOwner)
1185     Переходит к следующей итерации — continue;
1188   Вызывает MeshesOwner->Modify()
1190   Вызывает ShapesToJoin.Append(MeshesOwner->GetSVGDynamicMeshes())
1191   Обновляет AverageLocation операцией += с MeshesOwner->GetActorLocation()
1193   Если (!Outer)
1195     Записывает в Outer значение MeshesOwner->GetOuter()
1199 Если (ShapesToJoin.IsEmpty())
1201   Возвращает nullptr
1204 Обновляет AverageLocation операцией /= с InDynamicSVGShapesOwners.Num()
1206 Объявляет — FTransform NewActorTransform;
1207 Вызывает NewActorTransform.AddToTranslation(AverageLocation)
1209 Объявляет — ASVGJoinedShapesActor* JoinedShapesActor = CreateSVGJoinedActor(Outer, ShapesToJoin, NewActorTransform, TEXT("JoinedSVGShapes"));
1211 Если (!JoinedShapesActor)
1213   Возвращает nullptr
1216 Ветка препроцессора — #if WITH_EDITOR
1217   Вызывает GEditor->SelectNone(true, true)
1220 Перебор — for (AActor* ShapeActor : InDynamicSVGShapesOwners)
1222   Если (ASVGShapesParentActor* ShapesParentActor = Cast<ASVGShapesParentActor>(ShapeActor))
1224     Вызывает ShapesParentActor->DestroyAttachedActorMeshes()
1227   Вызывает ShapeActor->Destroy()
1230 Ветка препроцессора — #if WITH_EDITOR
1231   Вызывает GEditor->SelectActor(JoinedShapesActor, true, true)
1234 Возвращает JoinedShapesActor
```

<a id="sym-901165"></a>

## ASVGJoinedShapesActor::ASVGJoinedShapesActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGJoinedShapesActor.cpp, строка 6 · function

```
ASVGJoinedShapesActor::ASVGJoinedShapesActor()
```

AST · строки 6–10

```
8 Записывает в JointDynamicMeshComponent значение CreateDefaultSubobject<UJoinedSVGDynamicMeshComponent>("JointDynamicMeshComponent")
9 Вызывает SetRootComponent(JointDynamicMeshComponent)
```

<a id="sym-901166"></a>

## ASVGJoinedShapesActor::GetSVGDynamicMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGJoinedShapesActor.cpp, строка 12 · function

```
TArray<UDynamicMeshComponent * > ASVGJoinedShapesActor::GetSVGDynamicMeshes()
```

AST · строки 12–15

```
14 Возвращает { GetDynamicMeshComponent() }
```

<a id="sym-901167"></a>

## ASVGJoinedShapesActor::ASVGJoinedShapesActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGJoinedShapesActor.h, строка 19 · prototype

```
ASVGJoinedShapesActor::ASVGJoinedShapesActor()
```

[Разбор связанной реализации](symbols-0902.md#sym-901165)

<a id="sym-901168"></a>

## ASVGJoinedShapesActor::GetDynamicMeshComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGJoinedShapesActor.h, строка 21 · function

```
UJoinedSVGDynamicMeshComponent * ASVGJoinedShapesActor::GetDynamicMeshComponent()
```

AST · строки 21–21

```
21 Возвращает JointDynamicMeshComponent
```

<a id="sym-901169"></a>

## ASVGJoinedShapesActor::GetSVGDynamicMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGJoinedShapesActor.h, строка 24 · prototype

```
TArray<UDynamicMeshComponent * > ASVGJoinedShapesActor::GetSVGDynamicMeshes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901166)

Комментарий исходника

```
~ Begin ASVGDynamicMeshesOwnerActor
```

<a id="sym-901170"></a>

## FSVGPathElement::AsSplinePoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 12 · function

```
FSplinePoint FSVGPathElement::AsSplinePoint(float InKey) const
```

AST · строки 12–29

```
14 Объявляет — using namespace UE::SVGImporter::Private;
15 Объявляет — FSplinePoint SplinePoint;
17 Записывает в SplinePoint.Position значение FVector(Point.X, Point.Y, 0)
19 Записывает в SplinePoint.ArriveTangent значение (SplinePoint.Position - FVector(ArriveControlPoint.X, ArriveControlPoint.Y, 0) ) * UnrealSplineTangentHandleScale
20 Записывает в SplinePoint.LeaveTangent значение (FVector(LeaveControlPoint.X, LeaveControlPoint.Y, 0) - SplinePoint.Position) * UnrealSplineTangentHandleScale
21 Записывает в SplinePoint.Type значение ESplinePointType::CurveCustomTangent
22 Записывает в SplinePoint.InputKey значение InKey
24 Записывает в SplinePoint.Position значение FVector(0.0f, SplinePoint.Position.X, -SplinePoint.Position.Y)
25 Записывает в SplinePoint.ArriveTangent значение FVector(0.0f, SplinePoint.ArriveTangent.X, -SplinePoint.ArriveTangent.Y)
26 Записывает в SplinePoint.LeaveTangent значение FVector(0.0f, SplinePoint.LeaveTangent.X, -SplinePoint.LeaveTangent.Y)
28 Возвращает SplinePoint
```

<a id="sym-901171"></a>

## FSVGPath::FSVGPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 31 · function

```
FSVGPath::FSVGPath()
```

AST · строки 31–37

```
33 Записывает в Type значение ESVGElementType::Path
34 Записывает в PathCursor значение FSVGPathElement(FVector2D::ZeroVector)
36 Записывает в ClassName значение UE::SVGImporter::Public::SVGConstants::Path
```

<a id="sym-901172"></a>

## FSVGPath::FSVGPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 39 · function

```
FSVGPath::FSVGPath(float InPathLength)
```

AST · строки 39–43

```
40 Инициализирует — : FSVGPath()
42 Записывает в PathLength значение InPathLength
```

<a id="sym-901173"></a>

## FSVGPath::FSVGPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 45 · function

```
FSVGPath::FSVGPath(const TArray<TArray<FSVGPathCommand>> & InPaths,float InPathLength)
```

AST · строки 45–56

```
46 Инициализирует — : FSVGPath()
48 Записывает в Type значение ESVGElementType::Path
50 Перебор — for (const TArray<FSVGPathCommand>& Commands : InPaths)
52   Вызывает AddSubPath(Commands)
55 Записывает в PathLength значение InPathLength
```

<a id="sym-901174"></a>

## FSVGPath::UpdatePreviousElementLeaveTangent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 58 · function

```
bool FSVGPath::UpdatePreviousElementLeaveTangent(const FVector2D & InLeaveTangent)
```

AST · строки 58–73

```
60 Если (SubPaths.Last().Elements.Num() > 1)
62   Объявляет — const int32 PrevElemIndex =SubPaths.Last().Elements.Num() - 2;
63   Объявляет — FSVGPathElement PrevElem = SubPaths.Last().Elements[PrevElemIndex];
65   Записывает в PrevElem.LeaveControlPoint значение InLeaveTangent
67   Записывает в SubPaths.Last().Elements[PrevElemIndex] значение PrevElem
69   Возвращает true
72 Возвращает false
```

<a id="sym-901175"></a>

## FSVGPath::AddSubPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 75 · function

```
void FSVGPath::AddSubPath(const TArray<FSVGPathCommand> & Commands)
```

AST · строки 75–131

```
77 Перебор — for (const FSVGPathCommand& PathCommand : Commands)
79   Выбор ветви — switch (PathCommand.InstructionType)
81     Ветка ESVGPathInstructionType::None
82       Выходит из ближайшего цикла или switch — break;
84     Ветка ESVGPathInstructionType::MoveTo
85       Вызывает PathMoveTo(PathCommand.PointTo)
86       Выходит из ближайшего цикла или switch — break;
88     Ветка ESVGPathInstructionType::ClosePath
89       Вызывает PathLineTo(PathCommand.PointTo)
90       Если (!SubPaths.IsEmpty())
92         Вызывает SubPaths.Last().SetIsClosed(true)
94       Выходит из ближайшего цикла или switch — break;
96     Ветка ESVGPathInstructionType::LineTo
97       Вызывает PathLineTo(PathCommand.PointTo)
98       Выходит из ближайшего цикла или switch — break;
100     Ветка ESVGPathInstructionType::HorizontalLineTo
101       Вызывает PathLineTo(PathCommand.PointTo)
102       Выходит из ближайшего цикла или switch — break;
104     Ветка ESVGPathInstructionType::VerticalLineTo
105       Вызывает PathLineTo(PathCommand.PointTo)
106       Выходит из ближайшего цикла или switch — break;
108     Ветка ESVGPathInstructionType::CurveTo
109       Вызывает PathCubicBezierTo(PathCommand.PointTo, PathCommand.ArriveControlPoint, PathCommand.LeaveControlPoint)
110       Выходит из ближайшего цикла или switch — break;
112     Ветка ESVGPathInstructionType::SmoothCurveTo
113       Вызывает PathCubicBezierTo(PathCommand.PointTo, PathCommand.ArriveControlPoint, PathCommand.LeaveControlPoint)
114       Выходит из ближайшего цикла или switch — break;
116     Ветка ESVGPathInstructionType::QuadraticCurveTo
117       Вызывает PathCubicBezierTo(PathCommand.PointTo, PathCommand.ArriveControlPoint, PathCommand.LeaveControlPoint)
118       Выходит из ближайшего цикла или switch — break;
120     Ветка ESVGPathInstructionType::SmoothQuadraticCurveTo
121       Вызывает PathCubicBezierTo(PathCommand.PointTo, PathCommand.ArriveControlPoint, PathCommand.LeaveControlPoint)
122       Выходит из ближайшего цикла или switch — break;
124     Ветка ESVGPathInstructionType::EllipticalArc
125       Вызывает PathCubicBezierTo(PathCommand.PointTo, PathCommand.ArriveControlPoint, PathCommand.LeaveControlPoint)
126       Выходит из ближайшего цикла или switch — break;
128     Ветка default
128       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-901176"></a>

## FSVGPath::AddPoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 133 · function

```
void FSVGPath::AddPoint(float InX,float InY,float InCx=0,float InCy=0,float OutCx=0,float OutCy=0)
```

AST · строки 133–140

```
135 Объявляет — const FVector2D Point(InX, InY);
136 Объявляет — const FVector2D InControlPoint(InCx, InCy);
137 Объявляет — const FVector2D OutControlPoint(OutCx, OutCy);
139 Вызывает AddPoint(Point, InControlPoint, OutControlPoint)
```

<a id="sym-901177"></a>

## FSVGPath::AddPoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 142 · function

```
void FSVGPath::AddPoint(const FVector2D & Point)
```

AST · строки 142–146

```
144 Записывает в PathCursor значение FSVGPathElement(Point, Point, Point)
145 Вызывает SubPaths.Last().Elements.Add(PathCursor)
```

<a id="sym-901178"></a>

## FSVGPath::AddPoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 148 · function

```
void FSVGPath::AddPoint(const FVector2D & Point,const FVector2D & ArriveControlPoint,const FVector2D & LeaveControlPoint)
```

AST · строки 148–152

```
150 Записывает в PathCursor значение FSVGPathElement(Point, ArriveControlPoint, LeaveControlPoint)
151 Вызывает SubPaths.Last().Elements.Add(PathCursor)
```

<a id="sym-901179"></a>

## FSVGPath::MoveTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 154 · function

```
void FSVGPath::MoveTo(const FVector2D & InCursorPos)
```

AST · строки 154–160

```
156 Вызывает SubPaths.Add(FSVGSubPath())
157 Записывает в PathCursor значение FSVGPathElement(InCursorPos)
158 Записывает в PathCursor.bIsSubpathInitialPoint значение true
159 Вызывает AddPoint(InCursorPos)
```

<a id="sym-901180"></a>

## FSVGPath::MoveTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 162 · function

```
void FSVGPath::MoveTo(float InX,float InY)
```

AST · строки 162–165

```
164 Вызывает MoveTo(FVector2D(InX, InY))
```

<a id="sym-901181"></a>

## FSVGPath::PathMoveTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 167 · function

```
void FSVGPath::PathMoveTo(const FVector2D & InPointTo)
```

Передаёт управление PathMoveTo с аргументами InPointTo.X, InPointTo.Y. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает PathMoveTo(InPointTo.X, InPointTo.Y)
```

<a id="sym-901182"></a>

## FSVGPath::PathMoveTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 172 · function

```
void FSVGPath::PathMoveTo(float InX,float InY)
```

AST · строки 172–175

```
174 Вызывает MoveTo(FVector2D(InX, InY))
```

<a id="sym-901183"></a>

## FSVGPath::LineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 177 · function

```
void FSVGPath::LineTo(const FVector2D & PointTo)
```

AST · строки 177–185

```
179 Объявляет — const FVector2D PointFrom = PathCursor.Point;
181 Объявляет — FVector2D D = FVector2D(PointTo - PointFrom) / 9.0;
183 Вызывает AddPoint(PointTo, PointFrom, PointTo)
184 Объявляет — const bool bSuccess = UpdatePreviousElementLeaveTangent(PointFrom);
```

<a id="sym-901184"></a>

## FSVGPath::LineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 187 · function

```
void FSVGPath::LineTo(float InX,float InY)
```

AST · строки 187–190

```
189 Вызывает LineTo(FVector2D(InX, InY))
```

<a id="sym-901185"></a>

## FSVGPath::PathLineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 192 · function

```
void FSVGPath::PathLineTo(float InX,float InY)
```

AST · строки 192–195

```
194 Вызывает LineTo(FVector2D(InX, InY))
```

<a id="sym-901186"></a>

## FSVGPath::PathLineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 197 · function

```
void FSVGPath::PathLineTo(const FVector2D & InPointTo)
```

Передаёт управление PathLineTo с аргументами InPointTo.X, InPointTo.Y. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает PathLineTo(InPointTo.X, InPointTo.Y)
```

<a id="sym-901187"></a>

## FSVGPath::CubicBezierTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 202 · function

```
void FSVGPath::CubicBezierTo(float InX,float InY,float InCx,float InCy,float OutCx,float OutCy)
```

AST · строки 202–216

```
205 Объявляет — const FVector2D LeaveControlPoint = 2.0 * FVector2D(InX, InY) - FVector2D(OutCx, OutCy);
207 Вызывает AddPoint(InX, InY, OutCx, OutCy, LeaveControlPoint.X, LeaveControlPoint.Y)
210 Объявляет — const bool bSuccess = UpdatePreviousElementLeaveTangent(FVector2D(InCx, InCy));
212 Если (!bSuccess)
214   Вызывает UE_LOGF(LogSVGImporter, Warning, "Trying to update leave tangent for non-existing previous element in path.")
```

<a id="sym-901188"></a>

## FSVGPath::PathCubicBezierTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 218 · function

```
void FSVGPath::PathCubicBezierTo(float InX,float InY,float InCx,float InCy,float OutCx,float OutCy)
```

Передаёт управление CubicBezierTo с аргументами InX, InY, InCx, InCy, OutCx, OutCy. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает CubicBezierTo(InX, InY, InCx, InCy, OutCx, OutCy)
```

<a id="sym-901189"></a>

## FSVGPath::PathCubicBezierTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGPath.cpp, строка 223 · function

```
void FSVGPath::PathCubicBezierTo(const FVector2D & InPointTo,const FVector2D & InArriveControlPoint,const FVector2D & InLeaveControlPoint)
```

Передаёт управление PathCubicBezierTo с аргументами InPointTo.X, InPointTo.Y, InArriveControlPoint.X, InArriveControlPoint.Y, InLeaveControlPoint.X, InLeaveControlPoint.Y. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает PathCubicBezierTo(InPointTo.X, InPointTo.Y, InArriveControlPoint.X, InArriveControlPoint.Y, InLeaveControlPoint.X, InLeaveControlPoint.Y)
```

<a id="sym-901190"></a>

## ASVGShapeActor::ASVGShapeActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapeActor.cpp, строка 7 · function

```
ASVGShapeActor::ASVGShapeActor()
```

AST · строки 7–11

```
9 Записывает в SVGShape значение CreateDefaultSubobject<USVGDynamicMeshComponent>(TEXT("SVGShapeComponent"))
10 Вызывает SetRootComponent(SVGShape)
```

<a id="sym-901191"></a>

## ASVGShapeActor::SetShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapeActor.cpp, строка 13 · function

```
void ASVGShapeActor::SetShape(const USVGDynamicMeshComponent * InShape)
```

AST · строки 13–25

```
15 Если (!SVGShape)
17   Завершает вызов без значения
20 Вызывает SVGShape->InitializeFromSVGDynamicMesh(InShape)
22 Ветка препроцессора — #if WITH_EDITOR
23   Вызывает SetActorLabel(InShape->GetName())
```

<a id="sym-901192"></a>

## ASVGShapeActor::GetSVGDynamicMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapeActor.cpp, строка 27 · function

```
TArray<UDynamicMeshComponent * > ASVGShapeActor::GetSVGDynamicMeshes()
```

AST · строки 27–35

```
29 Если (SVGShape)
31   Возвращает { GetShape() }
34 Возвращает {}
```

<a id="sym-901193"></a>

## ASVGShapeActor::ASVGShapeActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapeActor.h, строка 23 · prototype

```
ASVGShapeActor::ASVGShapeActor()
```

[Разбор связанной реализации](symbols-0902.md#sym-901190)

<a id="sym-901194"></a>

## ASVGShapeActor::SetShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapeActor.h, строка 25 · prototype

```
void ASVGShapeActor::SetShape(const USVGDynamicMeshComponent * InShape)
```

[Разбор связанной реализации](symbols-0902.md#sym-901191)

<a id="sym-901195"></a>

## ASVGShapeActor::GetShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapeActor.h, строка 27 · function

```
USVGDynamicMeshComponent * ASVGShapeActor::GetShape()
```

AST · строки 27–27

```
27 Возвращает SVGShape
```

<a id="sym-901196"></a>

## ASVGShapeActor::GetSVGDynamicMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapeActor.h, строка 30 · prototype

```
TArray<UDynamicMeshComponent * > ASVGShapeActor::GetSVGDynamicMeshes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901192)

Комментарий исходника

```
~ Begin ASVGDynamicMeshesOwnerActor
```

<a id="sym-901197"></a>

## ASVGShapesParentActor::GetShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapesParentActor.cpp, строка 8 · function

```
void ASVGShapesParentActor::GetShapes(TMap<TObjectPtr<AActor>,TObjectPtr<USVGDynamicMeshComponent>> & OutMap) const
```

AST · строки 8–20

```
10 Вызывает ForEachAttachedActors( [&OutMap](AActor* AttachedActor) { if (ASVGShapeActor* ShapeActor = Cast<ASVGShapeActor>(AttachedActor)) { OutMap.Add(ShapeActor, ShapeActor->GetShape()); } return true; })
```

<a id="sym-901198"></a>

## ASVGShapesParentActor::GetShapes::__anon53f240870102

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapesParentActor.cpp, строка 12 · function

```
ASVGShapesParentActor::GetShapes::__anon53f240870102(AActor* AttachedActor)
```

Лямбда AST · строки 12–19

```
11 Захват лямбды — [&OutMap]
13 Если (ASVGShapeActor* ShapeActor = Cast<ASVGShapeActor>(AttachedActor))
15   Вызывает OutMap.Add(ShapeActor, ShapeActor->GetShape())
18 Возвращает true
```

<a id="sym-901199"></a>

## ASVGShapesParentActor::DestroyAttachedActorMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapesParentActor.cpp, строка 22 · function

```
void ASVGShapesParentActor::DestroyAttachedActorMeshes()
```

AST · строки 22–36

```
24 Вызывает Super::Destroyed()
26 Вызывает ForEachAttachedActors( [](AActor* AttachedActor) { if (ASVGShapeActor* ShapeActor = Cast<ASVGShapeActor>(AttachedActor)) { ShapeActor->Destroy(); } return true; })
```

<a id="sym-901200"></a>

## ASVGShapesParentActor::DestroyAttachedActorMeshes::__anon53f240870202

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapesParentActor.cpp, строка 28 · function

```
ASVGShapesParentActor::DestroyAttachedActorMeshes::__anon53f240870202(AActor* AttachedActor)
```

Лямбда AST · строки 28–35

```
27 Захват лямбды — []
29 Если (ASVGShapeActor* ShapeActor = Cast<ASVGShapeActor>(AttachedActor))
31   Вызывает ShapeActor->Destroy()
34 Возвращает true
```

<a id="sym-901201"></a>

## ASVGShapesParentActor::GetSVGDynamicMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapesParentActor.cpp, строка 38 · function

```
TArray<UDynamicMeshComponent * > ASVGShapesParentActor::GetSVGDynamicMeshes()
```

AST · строки 38–54

```
40 Объявляет — TArray<UDynamicMeshComponent*> OutShapes;
42 Вызывает ForEachAttachedActors( [&OutShapes](AActor* AttachedActor) { if (ASVGShapeActor* ShapeActor = Cast<ASVGShapeActor>(AttachedActor)) { OutShapes.Add(ShapeActor->GetShape()); } return true; })
53 Возвращает OutShapes
```

<a id="sym-901202"></a>

## ASVGShapesParentActor::GetSVGDynamicMeshes::__anon53f240870302

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGShapesParentActor.cpp, строка 44 · function

```
ASVGShapesParentActor::GetSVGDynamicMeshes::__anon53f240870302(AActor* AttachedActor)
```

Лямбда AST · строки 44–51

```
43 Захват лямбды — [&OutShapes]
45 Если (ASVGShapeActor* ShapeActor = Cast<ASVGShapeActor>(AttachedActor))
47   Вызывает OutShapes.Add(ShapeActor->GetShape())
50 Возвращает true
```

<a id="sym-901203"></a>

## FSVGStyle::FillFromAttributesMap

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 9 · function

```
void FSVGStyle::FillFromAttributesMap(const TMap<FString,FString> & StyleAttributes)
```

AST · строки 9–30

```
11 Перебор — for (TTuple<FString, FString> Pair : StyleAttributes)
13   Если (Pair.Key == SVGConstants::Fill)
15     Вызывает SetFillColor(Pair.Value)
17   Иначе
17     Если (Pair.Key == SVGConstants::Stroke)
19       Вызывает SetStrokeColor(Pair.Value)
21     Иначе
21       Если (Pair.Key == SVGConstants::StrokeWidth)
23         Вызывает SetStrokeWidth(FCString::Atof(*Pair.Value) * FSVGImporterUtils::SVGScaleFactor * 0.5f)
25       Иначе
25         Если (Pair.Key == SVGConstants::Display)
27           Вызывает SetDisplay(Pair.Value)
```

<a id="sym-901204"></a>

## FSVGStyle::SetName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 32 · function

```
void FSVGStyle::SetName(const FString & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в Name значение InName
```

<a id="sym-901205"></a>

## FSVGStyle::SetStrokeColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 37 · function

```
void FSVGStyle::SetStrokeColor(const FColor & InColor)
```

AST · строки 37–41

```
39 Записывает в StrokeColor значение InColor
40 Записывает в bHasStroke значение true
```

<a id="sym-901206"></a>

## FSVGStyle::SetStrokeColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 43 · function

```
void FSVGStyle::SetStrokeColor(const FString & InColorSVGString)
```

AST · строки 43–53

```
45 Если (InColorSVGString.Equals( SVGConstants::None) || InColorSVGString.Equals( SVGConstants::Transparent))
47   Записывает в bHasStroke значение false
48   Завершает вызов без значения
51 Объявляет — const FColor Color = FSVGImporterUtils::GetColorFromSVGString(InColorSVGString);
52 Вызывает SetStrokeColor(Color)
```

<a id="sym-901207"></a>

## FSVGStyle::SetStrokeWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 55 · function

```
void FSVGStyle::SetStrokeWidth(float InWidth)
```

Выполняет присваивание StrokeWidth из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в StrokeWidth значение InWidth
```

<a id="sym-901208"></a>

## FSVGStyle::SetFillColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 60 · function

```
void FSVGStyle::SetFillColor(const FColor & InColor)
```

AST · строки 60–64

```
62 Записывает в FillColor значение InColor
63 Записывает в bHasFill значение true
```

<a id="sym-901209"></a>

## FSVGStyle::SetFillColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 66 · function

```
void FSVGStyle::SetFillColor(const FString & InColorSVGString)
```

AST · строки 66–77

```
68 Если (InColorSVGString.Equals( SVGConstants::None) || InColorSVGString.Equals( SVGConstants::Transparent))
70   Записывает в bHasFill значение false
71   Завершает вызов без значения
74 Объявляет — const FColor Color = FSVGImporterUtils::GetColorFromSVGString(InColorSVGString);
75 Вызывает SetFillColor(Color)
76 Записывает в bHasFill значение true
```

<a id="sym-901210"></a>

## FSVGStyle::SetDisplay

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 79 · function

```
void FSVGStyle::SetDisplay(const FString & InDisplay)
```

Выполняет присваивание Display из InDisplay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в Display значение InDisplay
```

<a id="sym-901211"></a>

## FSVGStyle::Hide

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 84 · function

```
void FSVGStyle::Hide()
```

Передаёт управление SetDisplay с аргументами SVGConstants::None. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает SetDisplay(SVGConstants::None)
```

<a id="sym-901212"></a>

## FSVGStyle::IsVisible

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 89 · function

```
bool FSVGStyle::IsVisible() const
```

AST · строки 89–99

```
91 Если (DisplayIsSet())
93   Возвращает Display != SVGConstants::None
95 Иначе
97   Возвращает true
```

<a id="sym-901213"></a>

## FSVGStyle::DisplayIsSet

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 101 · function

```
bool FSVGStyle::DisplayIsSet() const
```

AST · строки 101–104

```
103 Возвращает !Display.IsEmpty()
```

<a id="sym-901214"></a>

## FSVGGradient::GetAverageColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 106 · function

```
FColor FSVGGradient::GetAverageColor() const
```

AST · строки 106–138

```
110 Если (!StopNodes.IsEmpty())
114   Объявляет — FVector4 ColorVector = FVector4(0.0f, 0.0f, 0.0f, 0.0f);
115   Перебор — for (const FSVGGradientStop& Stop : StopNodes)
117     Объявляет — const FColor& NodeColor = Stop.StopColor;
119     Обновляет ColorVector.X операцией += с NodeColor.R
120     Обновляет ColorVector.Y операцией += с NodeColor.G
121     Обновляет ColorVector.Z операцией += с NodeColor.B
122     Обновляет ColorVector.W операцией += с NodeColor.A
125   Объявляет — const int32 NodesCount = StopNodes.Num();
127   Обновляет ColorVector операцией /= с NodesCount
129   Объявляет — FColor OutColor;
130   Записывает в OutColor.R значение ColorVector.X
131   Записывает в OutColor.G значение ColorVector.Y
132   Записывает в OutColor.B значение ColorVector.Z
133   Записывает в OutColor.A значение ColorVector.W
134   Возвращает OutColor
137 Возвращает FColor::Black
```

<a id="sym-901215"></a>

## FSVGPathPolygon::SetVertices

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 140 · function

```
void FSVGPathPolygon::SetVertices(const TArray<FVector> & InVertices)
```

AST · строки 140–150

```
142 Вызывает Vertices2D.Empty(InVertices.Num())
144 Перебор — for (const FVector Vertex : InVertices)
146   Вызывает Vertices2D.Add(FVector2D(Vertex.Z, Vertex.Y))
149 Вызывает Polygon.AppendVertices(Vertices2D)
```

<a id="sym-901216"></a>

## FSVGShape::AddPolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 152 · function

```
void FSVGShape::AddPolygon(const TArray<FVector> & InPoints)
```

AST · строки 152–159

```
154 Если (InPoints.Num() >= 3)
156   Объявляет — const FSVGPathPolygon ShapePolygon(InPoints);
157   Вызывает Polygons.Add(ShapePolygon)
```

<a id="sym-901217"></a>

## FSVGShape::ApplyFillRule

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/SVGTypes.cpp, строка 161 · function

```
void FSVGShape::ApplyFillRule()
```

AST · строки 161–215

```
168 Перебор — for (FSVGPathPolygon& SubShape : Polygons)
170   Объявляет — bool bShouldDrawFill = false;
171   Если (PolygonsNum() == 1)
173     Записывает в bShouldDrawFill значение HasFill()
175   Иначе
175     Если (FSVGImporterUtils::ShouldPolygonBeDrawn(SubShape, Polygons, bIsClockwise))
177       Записывает в bShouldDrawFill значение true
180   Вызывает SubShape.SetShouldBeDrawn(bShouldDrawFill)
188 Объявляет — int32 CurrShapeCount = 0;
189 Перебор — for (FSVGPathPolygon& SubShape : Polygons)
191   Если (!SubShape.GetShouldBeDrawn())
193     Объявляет — int32 OtherShapeCount = 0;
194     Перебор — for (FSVGPathPolygon& OtherShape : Polygons)
196       Если (CurrShapeCount != OtherShapeCount)
198         Если (OtherShape.GetPolygon().Contains(SubShape.GetPolygon().GetVertices()))
200           Если (OtherShapeCount > CurrShapeCount)
204             Вызывает Polygons.Swap(OtherShapeCount, CurrShapeCount)
209       Операция — OtherShapeCount++
213   Операция — CurrShapeCount++
```

<a id="sym-901218"></a>

## USVGEngineSubsystem::Get

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/USVGEngineSubsystem.cpp, строка 9 · function

```
USVGEngineSubsystem * USVGEngineSubsystem::Get()
```

AST · строки 9–16

```
11 Если (GEngine)
13   Возвращает GEngine->GetEngineSubsystem<USVGEngineSubsystem>()
15 Возвращает nullptr
```

<a id="sym-901219"></a>

## FSVGShapeParameters::operator ==

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 25 · function

```
bool FSVGShapeParameters::operator ==(const FSVGShapeParameters & InShapeParameters) const
```

AST · строки 25–30

```
27 Возвращает ShapeName == InShapeParameters.ShapeName && Color == InShapeParameters.Color && MaterialID == InShapeParameters.MaterialID
```

<a id="sym-901220"></a>

## GetTypeHash

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 32 · function

```
uint32 GetTypeHash(const FSVGShapeParameters & InShapeParameters)
```

Возвращает результат GetTypeHash с аргументами InShapeParameters.MaterialID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetTypeHash(InShapeParameters.MaterialID)
```

<a id="sym-901221"></a>

## UJoinedSVGDynamicMeshComponent::UJoinedSVGDynamicMeshComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 65 · prototype

```
UJoinedSVGDynamicMeshComponent::UJoinedSVGDynamicMeshComponent()
```

[Разбор связанной реализации](symbols-0901.md#sym-900902)

<a id="sym-901222"></a>

## UJoinedSVGDynamicMeshComponent::Initialize

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 67 · prototype

```
void UJoinedSVGDynamicMeshComponent::Initialize(const FJoinedSVGMeshParameters & InJoinedMeshParameters)
```

[Разбор связанной реализации](symbols-0901.md#sym-900903)

<a id="sym-901223"></a>

## UJoinedSVGDynamicMeshComponent::StoreCurrentMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 69 · prototype

```
void UJoinedSVGDynamicMeshComponent::StoreCurrentMesh()
```

[Разбор связанной реализации](symbols-0901.md#sym-900906)

<a id="sym-901224"></a>

## UJoinedSVGDynamicMeshComponent::PostLoad

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 72 · prototype

```
void UJoinedSVGDynamicMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0901.md#sym-900912)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-901225"></a>

## UJoinedSVGDynamicMeshComponent::PostEditImport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 75 · prototype

```
void UJoinedSVGDynamicMeshComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0901.md#sym-900913)

<a id="sym-901226"></a>

## UJoinedSVGDynamicMeshComponent::PostEditChangeProperty

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 76 · prototype

```
void UJoinedSVGDynamicMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0901.md#sym-900914)

<a id="sym-901227"></a>

## UJoinedSVGDynamicMeshComponent::SetSVGIsUnlit

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 80 · prototype

```
void UJoinedSVGDynamicMeshComponent::SetSVGIsUnlit(bool bInSVGIsUnlit)
```

[Разбор связанной реализации](symbols-0901.md#sym-900916)

<a id="sym-901228"></a>

## UJoinedSVGDynamicMeshComponent::IsSVGUnlit

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 82 · function

```
bool UJoinedSVGDynamicMeshComponent::IsSVGUnlit() const
```

AST · строки 82–82

```
82 Возвращает bSVGIsUnlit
```

<a id="sym-901229"></a>

## UJoinedSVGDynamicMeshComponent::SetMainColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 84 · prototype

```
void UJoinedSVGDynamicMeshComponent::SetMainColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0901.md#sym-900917)

<a id="sym-901230"></a>

## UJoinedSVGDynamicMeshComponent::GetMainColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 86 · function

```
const FLinearColor & UJoinedSVGDynamicMeshComponent::GetMainColor() const
```

Границы Ctags · строки 86–86

```
86 Возвращает MainColor
```

<a id="sym-901231"></a>

## UJoinedSVGDynamicMeshComponent::LoadStoredMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 89 · prototype

```
void UJoinedSVGDynamicMeshComponent::LoadStoredMesh()
```

[Разбор связанной реализации](symbols-0901.md#sym-900909)

<a id="sym-901232"></a>

## UJoinedSVGDynamicMeshComponent::LoadMaterialSetParameters

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 91 · prototype

```
void UJoinedSVGDynamicMeshComponent::LoadMaterialSetParameters()
```

[Разбор связанной реализации](symbols-0901.md#sym-900918)

<a id="sym-901233"></a>

## UJoinedSVGDynamicMeshComponent::StoreMaterialSetParameters

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 93 · prototype

```
void UJoinedSVGDynamicMeshComponent::StoreMaterialSetParameters()
```

[Разбор связанной реализации](symbols-0901.md#sym-900905)

<a id="sym-901234"></a>

## UJoinedSVGDynamicMeshComponent::RefreshSVGIsUnlit

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 95 · prototype

```
void UJoinedSVGDynamicMeshComponent::RefreshSVGIsUnlit()
```

[Разбор связанной реализации](symbols-0901.md#sym-900915)

<a id="sym-901235"></a>

## UJoinedSVGDynamicMeshComponent::LoadResources

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 97 · prototype

```
void UJoinedSVGDynamicMeshComponent::LoadResources()
```

[Разбор связанной реализации](symbols-0901.md#sym-900904)

<a id="sym-901236"></a>

## UJoinedSVGDynamicMeshComponent::UpdateMaterials

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/JoinedSVGDynamicMeshComponent.h, строка 99 · prototype

```
void UJoinedSVGDynamicMeshComponent::UpdateMaterials(bool bInRefreshInstances=false)
```

[Разбор связанной реализации](symbols-0901.md#sym-900919)

<a id="sym-901237"></a>

## USVGBaseDynamicMeshComponent::USVGBaseDynamicMeshComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGBaseDynamicMeshComponent.h, строка 15 · prototype

```
USVGBaseDynamicMeshComponent::USVGBaseDynamicMeshComponent()
```

[Разбор связанной реализации](symbols-0901.md#sym-900920)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-901238"></a>

## USVGBaseDynamicMeshComponent::OnRegister

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGBaseDynamicMeshComponent.h, строка 18 · prototype

```
void USVGBaseDynamicMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0901.md#sym-900921)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-901239"></a>

## USVGBaseDynamicMeshComponent::MarkSVGMeshUpdated

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGBaseDynamicMeshComponent.h, строка 22 · prototype

```
void USVGBaseDynamicMeshComponent::MarkSVGMeshUpdated()
```

[Разбор связанной реализации](symbols-0901.md#sym-900922)

<a id="sym-901240"></a>

## USVGDynamicMeshComponent::USVGDynamicMeshComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 51 · prototype

```
USVGDynamicMeshComponent::USVGDynamicMeshComponent()
```

[Разбор связанной реализации](symbols-0901.md#sym-900923)

<a id="sym-901241"></a>

## USVGDynamicMeshComponent::FlattenShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 54 · prototype

```
void USVGDynamicMeshComponent::FlattenShape()
```

[Разбор связанной реализации](symbols-0901.md#sym-900924)

Комментарий исходника

```
Calling this function will flatten the SVG Shape, converting it to a 2D polygon
```

<a id="sym-901242"></a>

## USVGDynamicMeshComponent::PostEditChangeProperty

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 58 · prototype

```
void USVGDynamicMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0901.md#sym-900951)

<a id="sym-901243"></a>

## USVGDynamicMeshComponent::PostTransacted

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 59 · prototype

```
void USVGDynamicMeshComponent::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0901.md#sym-900952)

<a id="sym-901244"></a>

## USVGDynamicMeshComponent::PostEditImport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 60 · prototype

```
void USVGDynamicMeshComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0901.md#sym-900953)

<a id="sym-901245"></a>

## USVGDynamicMeshComponent::PostLoad

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 62 · prototype

```
void USVGDynamicMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0901.md#sym-900947)

<a id="sym-901246"></a>

## USVGDynamicMeshComponent::PostInitProperties

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 63 · prototype

```
void USVGDynamicMeshComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0901.md#sym-900948)

<a id="sym-901247"></a>

## USVGDynamicMeshComponent::PostDuplicate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 64 · prototype

```
void USVGDynamicMeshComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0901.md#sym-900949)

<a id="sym-901248"></a>

## USVGDynamicMeshComponent::ScaleShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 68 · prototype

```
void USVGDynamicMeshComponent::ScaleShape(float InScale)
```

[Разбор связанной реализации](symbols-0901.md#sym-900928)

Комментарий исходника

```
Calling this function will scale the SVG Shape
```

<a id="sym-901249"></a>

## USVGDynamicMeshComponent::InitializeFromSVGDynamicMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 71 · prototype

```
void USVGDynamicMeshComponent::InitializeFromSVGDynamicMesh(const USVGDynamicMeshComponent * InOtherSVGDynamicMeshComponent)
```

[Разбор связанной реализации](symbols-0901.md#sym-900931)

Комментарий исходника

```
Initialize the current SVG Dynamic Mesh Component using the data from another component of the same type
```

<a id="sym-901250"></a>

## USVGDynamicMeshComponent::LoadResources

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 73 · prototype

```
void USVGDynamicMeshComponent::LoadResources()
```

[Разбор связанной реализации](symbols-0901.md#sym-900934)

<a id="sym-901251"></a>

## USVGDynamicMeshComponent::SetMinExtrudeValue

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 76 · prototype

```
void USVGDynamicMeshComponent::SetMinExtrudeValue(float InBaseExtrude)
```

[Разбор связанной реализации](symbols-0901.md#sym-900939)

Комментарий исходника

```
Sets the minimum value for extrusion. The Extrude variable will be applyed to this value, will also refresh
```

<a id="sym-901252"></a>

## USVGDynamicMeshComponent::SetBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 77 · prototype

```
void USVGDynamicMeshComponent::SetBevel(float InBevel)
```

[Разбор связанной реализации](symbols-0901.md#sym-900940)

<a id="sym-901253"></a>

## USVGDynamicMeshComponent::SetExtrudeType

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 79 · prototype

```
void USVGDynamicMeshComponent::SetExtrudeType(const ESVGExtrudeType InExtrudeType)
```

[Разбор связанной реализации](symbols-0901.md#sym-900962)

<a id="sym-901254"></a>

## USVGDynamicMeshComponent::SetMeshEditMode

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 81 · prototype

```
void USVGDynamicMeshComponent::SetMeshEditMode(const ESVGEditMode InEditMode)
```

[Разбор связанной реализации](symbols-0901.md#sym-900963)

<a id="sym-901255"></a>

## USVGDynamicMeshComponent::RefreshBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 82 · prototype

```
void USVGDynamicMeshComponent::RefreshBevel()
```

[Разбор связанной реализации](symbols-0901.md#sym-900944)

<a id="sym-901256"></a>

## USVGDynamicMeshComponent::StoreCurrentMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 84 · prototype

```
void USVGDynamicMeshComponent::StoreCurrentMesh() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900941)

<a id="sym-901257"></a>

## USVGDynamicMeshComponent::LoadStoredMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 85 · prototype

```
void USVGDynamicMeshComponent::LoadStoredMesh()
```

[Разбор связанной реализации](symbols-0901.md#sym-900945)

<a id="sym-901258"></a>

## USVGDynamicMeshComponent::SetIsUnlit

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 87 · prototype

```
void USVGDynamicMeshComponent::SetIsUnlit(bool bInIsUnlit)
```

[Разбор связанной реализации](symbols-0901.md#sym-900960)

<a id="sym-901259"></a>

## USVGDynamicMeshComponent::GetExtrudeDepth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 89 · function

```
float USVGDynamicMeshComponent::GetExtrudeDepth() const
```

AST · строки 89–89

```
89 Возвращает MinExtrudeValue + Extrude
```

<a id="sym-901260"></a>

## USVGDynamicMeshComponent::GetShapeType

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 91 · function

```
FName USVGDynamicMeshComponent::GetShapeType() const
```

Возвращает результат TEXT с аргументами "Base". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает TEXT("Base")
```

<a id="sym-901261"></a>

## USVGDynamicMeshComponent::GetMeshMaterialInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 93 · function

```
UMaterialInstanceDynamic * USVGDynamicMeshComponent::GetMeshMaterialInstance()
```

AST · строки 93–93

```
93 Возвращает MeshMaterialInstance
```

<a id="sym-901262"></a>

## USVGDynamicMeshComponent::ResetToSVGValues

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 144 · prototype

```
void USVGDynamicMeshComponent::ResetToSVGValues()
```

[Разбор связанной реализации](symbols-0901.md#sym-900950)

<a id="sym-901263"></a>

## USVGDynamicMeshComponent::BakeStaticMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 147 · prototype

```
UStaticMesh * USVGDynamicMeshComponent::BakeStaticMesh()
```

[Разбор связанной реализации](symbols-0901.md#sym-900954)

<a id="sym-901264"></a>

## USVGDynamicMeshComponent::RefreshCustomMaterial

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 150 · prototype

```
void USVGDynamicMeshComponent::RefreshCustomMaterial()
```

[Разбор связанной реализации](symbols-0901.md#sym-900955)

<a id="sym-901265"></a>

## USVGDynamicMeshComponent::RefreshColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 152 · prototype

```
void USVGDynamicMeshComponent::RefreshColor()
```

[Разбор связанной реализации](symbols-0901.md#sym-900956)

<a id="sym-901266"></a>

## USVGDynamicMeshComponent::ApplyExtrudePreview

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 154 · prototype

```
void USVGDynamicMeshComponent::ApplyExtrudePreview()
```

[Разбор связанной реализации](symbols-0901.md#sym-900935)

<a id="sym-901267"></a>

## USVGDynamicMeshComponent::ApplyScale

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 156 · prototype

```
void USVGDynamicMeshComponent::ApplyScale()
```

[Разбор связанной реализации](symbols-0901.md#sym-900926)

<a id="sym-901268"></a>

## USVGDynamicMeshComponent::SetExtrudeInternal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 159 · prototype

```
void USVGDynamicMeshComponent::SetExtrudeInternal(float InExtrude)
```

[Разбор связанной реализации](symbols-0901.md#sym-900936)

Комментарий исходника

```
Extrudes the dynamic mesh, also taking into account the base extrude value
```

<a id="sym-901269"></a>

## USVGDynamicMeshComponent::SetColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 162 · prototype

```
void USVGDynamicMeshComponent::SetColor(FColor InColor)
```

[Разбор связанной реализации](symbols-0901.md#sym-900937)

<a id="sym-901270"></a>

## USVGDynamicMeshComponent::CreateSVGMaterialInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 164 · prototype

```
void USVGDynamicMeshComponent::CreateSVGMaterialInstance()
```

[Разбор связанной реализации](symbols-0901.md#sym-900938)

<a id="sym-901271"></a>

## USVGDynamicMeshComponent::RegisterDelegates

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 175 · function

```
void USVGDynamicMeshComponent::RegisterDelegates()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-901272"></a>

## USVGDynamicMeshComponent::RegenerateMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 176 · function

```
void USVGDynamicMeshComponent::RegenerateMesh()
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-901273"></a>

## USVGDynamicMeshComponent::RefreshExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 179 · prototype

```
void USVGDynamicMeshComponent::RefreshExtrude()
```

[Разбор связанной реализации](symbols-0901.md#sym-900957)

Комментарий исходника

```
Re-applies current extrusion value
```

<a id="sym-901274"></a>

## USVGDynamicMeshComponent::SetCustomMaterial

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 180 · prototype

```
void USVGDynamicMeshComponent::SetCustomMaterial()
```

[Разбор связанной реализации](symbols-0901.md#sym-900958)

<a id="sym-901275"></a>

## USVGDynamicMeshComponent::RefreshMaterial

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 183 · prototype

```
void USVGDynamicMeshComponent::RefreshMaterial()
```

[Разбор связанной реализации](symbols-0901.md#sym-900959)

Комментарий исходника

```
refreshes material settings (color, lit/unlit, custom material)
```

<a id="sym-901276"></a>

## USVGDynamicMeshComponent::ApplySimpleUVPlanarProjection

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 185 · prototype

```
void USVGDynamicMeshComponent::ApplySimpleUVPlanarProjection()
```

[Разбор связанной реализации](symbols-0901.md#sym-900961)

<a id="sym-901277"></a>

## USVGDynamicMeshComponent::Simplify

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 186 · prototype

```
void USVGDynamicMeshComponent::Simplify()
```

[Разбор связанной реализации](symbols-0901.md#sym-900929)

<a id="sym-901278"></a>

## USVGDynamicMeshComponent::CenterMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/ProceduralMeshes/SVGDynamicMeshComponent.h, строка 187 · prototype

```
void USVGDynamicMeshComponent::CenterMesh()
```

[Разбор связанной реализации](symbols-0901.md#sym-900930)

<a id="sym-901279"></a>

## FSVGActorInitGuard::FSVGActorInitGuard

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 36 · prototype

```
FSVGActorInitGuard::FSVGActorInitGuard()
```

[Разбор связанной реализации](symbols-0902.md#sym-901028)

<a id="sym-901280"></a>

## FSVGActorInitGuard::~FSVGActorInitGuard

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 37 · prototype

```
FSVGActorInitGuard::~FSVGActorInitGuard()
```

[Разбор связанной реализации](symbols-0902.md#sym-901029)

<a id="sym-901281"></a>

## ASVGActor::ASVGActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 49 · prototype

```
ASVGActor::ASVGActor()
```

[Разбор связанной реализации](symbols-0902.md#sym-901030)

<a id="sym-901282"></a>

## ASVGActor::Initialize

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 51 · prototype

```
void ASVGActor::Initialize()
```

[Разбор связанной реализации](symbols-0902.md#sym-901031)

<a id="sym-901283"></a>

## ASVGActor::PostLoad

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 54 · prototype

```
void ASVGActor::PostLoad()
```

[Разбор связанной реализации](symbols-0902.md#sym-901037)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-901284"></a>

## ASVGActor::PostDuplicate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 55 · prototype

```
void ASVGActor::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0902.md#sym-901038)

<a id="sym-901285"></a>

## ASVGActor::PostRegisterAllComponents

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 56 · prototype

```
void ASVGActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0902.md#sym-901039)

<a id="sym-901286"></a>

## ASVGActor::BeginDestroy

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 57 · prototype

```
void ASVGActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0902.md#sym-901041)

<a id="sym-901287"></a>

## ASVGActor::Destroyed

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 58 · prototype

```
void ASVGActor::Destroyed()
```

[Разбор связанной реализации](symbols-0902.md#sym-901042)

<a id="sym-901288"></a>

## ASVGActor::Serialize

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 59 · prototype

```
void ASVGActor::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0902.md#sym-901043)

<a id="sym-901289"></a>

## ASVGActor::PostEditChangeProperty

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 61 · prototype

```
void ASVGActor::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0902.md#sym-901102)

<a id="sym-901290"></a>

## ASVGActor::PostTransacted

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 62 · prototype

```
void ASVGActor::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0902.md#sym-901103)

<a id="sym-901291"></a>

## ASVGActor::GetSVGDynamicMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 67 · prototype

```
TArray<UDynamicMeshComponent * > ASVGActor::GetSVGDynamicMeshes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901095)

Комментарий исходника

```
~ Begin ASVGDynamicMeshesOwnerActor
```

<a id="sym-901292"></a>

## ASVGActor::GetSVGEditorComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 71 · function

```
USVGActorEditorComponent * ASVGActor::GetSVGEditorComponent()
```

AST · строки 71–71

```
71 Возвращает SVGEditorComponent
```

<a id="sym-901293"></a>

## ASVGActor::GetFillComponents

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 74 · prototype

```
TArray<TObjectPtr<USVGFillComponent>> ASVGActor::GetFillComponents() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901096)

<a id="sym-901294"></a>

## ASVGActor::GetStrokeComponents

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 75 · prototype

```
TArray<TObjectPtr<USVGStrokeComponent>> ASVGActor::GetStrokeComponents() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901097)

<a id="sym-901295"></a>

## ASVGActor::GetFillShapesRootComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 77 · function

```
TObjectPtr<USceneComponent> ASVGActor::GetFillShapesRootComponent() const
```

AST · строки 77–77

```
77 Возвращает FillShapesRoot
```

<a id="sym-901296"></a>

## ASVGActor::GetStrokeShapesRootComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 78 · function

```
TObjectPtr<USceneComponent> ASVGActor::GetStrokeShapesRootComponent() const
```

AST · строки 78–78

```
78 Возвращает StrokeShapesRoot
```

<a id="sym-901297"></a>

## ASVGActor::GetSVGName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 80 · function

```
const FString & ASVGActor::GetSVGName() const
```

Границы Ctags · строки 80–80

```
80 Возвращает SVGName
```

<a id="sym-901298"></a>

## ASVGActor::GetScale

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 82 · function

```
float ASVGActor::GetScale() const
```

AST · строки 82–82

```
82 Возвращает Scale
```

<a id="sym-901299"></a>

## ASVGActor::SetScale

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 83 · prototype

```
void ASVGActor::SetScale(float InScale)
```

[Разбор связанной реализации](symbols-0902.md#sym-901081)

<a id="sym-901300"></a>

## ASVGActor::GetShapesOffset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 85 · function

```
float ASVGActor::GetShapesOffset() const
```

AST · строки 85–85

```
85 Возвращает ShapesOffset
```

<a id="sym-901301"></a>

## ASVGActor::SetShapesOffset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 86 · prototype

```
void ASVGActor::SetShapesOffset(float InShapesOffset)
```

[Разбор связанной реализации](symbols-0902.md#sym-901082)

<a id="sym-901302"></a>

## ASVGActor::GetFillsExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 88 · function

```
float ASVGActor::GetFillsExtrude() const
```

AST · строки 88–88

```
88 Возвращает FillsExtrude
```

<a id="sym-901303"></a>

## ASVGActor::SetFillsExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 89 · prototype

```
void ASVGActor::SetFillsExtrude(float InFillsExtrude)
```

[Разбор связанной реализации](symbols-0902.md#sym-901083)

<a id="sym-901304"></a>

## ASVGActor::GetStrokesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 91 · function

```
float ASVGActor::GetStrokesExtrude() const
```

AST · строки 91–91

```
91 Возвращает StrokesExtrude
```

<a id="sym-901305"></a>

## ASVGActor::SetStrokesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 92 · prototype

```
void ASVGActor::SetStrokesExtrude(float InStrokesExtrude)
```

[Разбор связанной реализации](symbols-0902.md#sym-901084)

<a id="sym-901306"></a>

## ASVGActor::GetBevelDistance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 94 · function

```
float ASVGActor::GetBevelDistance() const
```

AST · строки 94–94

```
94 Возвращает BevelDistance
```

<a id="sym-901307"></a>

## ASVGActor::SetBevelDistance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 95 · prototype

```
void ASVGActor::SetBevelDistance(float InBevelDistance)
```

[Разбор связанной реализации](symbols-0902.md#sym-901085)

<a id="sym-901308"></a>

## ASVGActor::GetStrokesWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 97 · function

```
float ASVGActor::GetStrokesWidth() const
```

AST · строки 97–97

```
97 Возвращает StrokesWidth
```

<a id="sym-901309"></a>

## ASVGActor::SetStrokesWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 98 · prototype

```
void ASVGActor::SetStrokesWidth(float InStrokesWidth)
```

[Разбор связанной реализации](symbols-0902.md#sym-901086)

<a id="sym-901310"></a>

## ASVGActor::GetVisible

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 100 · function

```
bool ASVGActor::GetVisible() const
```

AST · строки 100–100

```
100 Возвращает bVisible
```

<a id="sym-901311"></a>

## ASVGActor::SetVisible

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 101 · prototype

```
void ASVGActor::SetVisible(bool bInVisible)
```

[Разбор связанной реализации](symbols-0902.md#sym-901087)

<a id="sym-901312"></a>

## ASVGActor::RefreshFillShapesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 104 · prototype

```
void ASVGActor::RefreshFillShapesExtrude(const EPropertyChangeType::Type ChangeType=EPropertyChangeType::ValueSet)
```

[Разбор связанной реализации](symbols-0902.md#sym-901088)

<a id="sym-901313"></a>

## ASVGActor::RefreshStrokeShapesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 105 · prototype

```
void ASVGActor::RefreshStrokeShapesExtrude(const EPropertyChangeType::Type ChangeType=EPropertyChangeType::ValueSet)
```

[Разбор связанной реализации](symbols-0902.md#sym-901089)

<a id="sym-901314"></a>

## ASVGActor::RefreshFillShapesBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 106 · prototype

```
void ASVGActor::RefreshFillShapesBevel(EPropertyChangeType::Type ChangeType=EPropertyChangeType::ValueSet)
```

[Разбор связанной реализации](symbols-0902.md#sym-901090)

<a id="sym-901315"></a>

## ASVGActor::RefreshAllShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 107 · prototype

```
void ASVGActor::RefreshAllShapes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901091)

<a id="sym-901316"></a>

## ASVGActor::RefreshAllShapesMaterials

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 108 · prototype

```
void ASVGActor::RefreshAllShapesMaterials()
```

[Разбор связанной реализации](symbols-0902.md#sym-901092)

<a id="sym-901317"></a>

## ASVGActor::RefreshAllShapesCastShadow

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 109 · prototype

```
void ASVGActor::RefreshAllShapesCastShadow()
```

[Разбор связанной реализации](symbols-0902.md#sym-901093)

<a id="sym-901318"></a>

## ASVGActor::RefreshSVGPlaneCastShadow

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 110 · prototype

```
void ASVGActor::RefreshSVGPlaneCastShadow() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901094)

<a id="sym-901319"></a>

## ASVGActor::DisplayMissingSVGDataError

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 113 · prototype

```
void ASVGActor::DisplayMissingSVGDataError(const FString & InErrorMsg)
```

[Разбор связанной реализации](symbols-0902.md#sym-901101)

<a id="sym-901320"></a>

## ASVGActor::BakeToBlueprint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 117 · prototype

```
void ASVGActor::BakeToBlueprint() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901100)

<a id="sym-901321"></a>

## ASVGActor::ResetGeometry

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 121 · prototype

```
void ASVGActor::ResetGeometry()
```

[Разбор связанной реализации](symbols-0902.md#sym-901107)

<a id="sym-901322"></a>

## ASVGActor::Split

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 125 · prototype

```
void ASVGActor::Split()
```

[Разбор связанной реализации](symbols-0902.md#sym-901108)

<a id="sym-901323"></a>

## ASVGActor::Generate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 128 · prototype

```
void ASVGActor::Generate()
```

[Разбор связанной реализации](symbols-0902.md#sym-901040)

<a id="sym-901324"></a>

## ASVGActor::TryLoadDefaultSVGData

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 129 · prototype

```
void ASVGActor::TryLoadDefaultSVGData()
```

[Разбор связанной реализации](symbols-0902.md#sym-901032)

<a id="sym-901325"></a>

## ASVGActor::LoadResources

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 130 · prototype

```
void ASVGActor::LoadResources()
```

[Разбор связанной реализации](symbols-0902.md#sym-901033)

<a id="sym-901326"></a>

## ASVGActor::DestroySVGDynMeshComponents

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 131 · prototype

```
void ASVGActor::DestroySVGDynMeshComponents()
```

[Разбор связанной реализации](symbols-0902.md#sym-901034)

<a id="sym-901327"></a>

## ASVGActor::RefreshPlaneMaterialInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 132 · prototype

```
void ASVGActor::RefreshPlaneMaterialInstance()
```

[Разбор связанной реализации](symbols-0902.md#sym-901035)

<a id="sym-901328"></a>

## ASVGActor::DestroySVGPlane

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 133 · prototype

```
void ASVGActor::DestroySVGPlane()
```

[Разбор связанной реализации](symbols-0902.md#sym-901054)

<a id="sym-901329"></a>

## ASVGActor::CreateSVGPlane

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 134 · prototype

```
void ASVGActor::CreateSVGPlane()
```

[Разбор связанной реализации](symbols-0902.md#sym-901036)

<a id="sym-901330"></a>

## ASVGActor::ResetShapesExtrudes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 135 · prototype

```
void ASVGActor::ResetShapesExtrudes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901113)

<a id="sym-901331"></a>

## ASVGActor::CleanupEverything

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 136 · prototype

```
void ASVGActor::CleanupEverything() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901112)

<a id="sym-901332"></a>

## ASVGActor::CanUpdateShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 137 · prototype

```
bool ASVGActor::CanUpdateShapes() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901057)

<a id="sym-901333"></a>

## ASVGActor::CanGenerateShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 138 · prototype

```
bool ASVGActor::CanGenerateShapes() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901058)

<a id="sym-901334"></a>

## ASVGActor::RemoveAllDelegates

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 139 · prototype

```
void ASVGActor::RemoveAllDelegates() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901059)

<a id="sym-901335"></a>

## ASVGActor::OnShapesGenerationEnd

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 141 · prototype

```
void ASVGActor::OnShapesGenerationEnd()
```

[Разбор связанной реализации](symbols-0902.md#sym-901076)

<a id="sym-901336"></a>

## ASVGActor::OnShapesExtrudeEnd

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 142 · prototype

```
void ASVGActor::OnShapesExtrudeEnd()
```

[Разбор связанной реализации](symbols-0902.md#sym-901077)

<a id="sym-901337"></a>

## ASVGActor::CreateMeshesFromShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 144 · prototype

```
void ASVGActor::CreateMeshesFromShape(const FSVGShape & InShape)
```

[Разбор связанной реализации](symbols-0902.md#sym-901050)

<a id="sym-901338"></a>

## ASVGActor::AddStrokeComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 146 · prototype

```
void ASVGActor::AddStrokeComponent(const TArray<FVector> & InPoints,float InThickness,const FColor & InColor,bool bIsClosed,bool bIsClockwise,float InExtrudeOffset=0.0f,const FString & InName=TEXT (""))
```

[Разбор связанной реализации](symbols-0902.md#sym-901044)

<a id="sym-901339"></a>

## ASVGActor::AddFillComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 149 · prototype

```
void ASVGActor::AddFillComponent(const TArray<FSVGPathPolygon> & InShapesToDraw,const FColor & InColor,float InExtrudeOffset=0.0f,const FString & InName=TEXT (""))
```

[Разбор связанной реализации](symbols-0902.md#sym-901045)

<a id="sym-901340"></a>

## ASVGActor::UpdateFillShapesSmoothing

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 151 · prototype

```
void ASVGActor::UpdateFillShapesSmoothing()
```

[Разбор связанной реализации](symbols-0902.md#sym-901046)

<a id="sym-901341"></a>

## ASVGActor::UpdateFillShapesSmoothingEnable

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 152 · prototype

```
void ASVGActor::UpdateFillShapesSmoothingEnable()
```

[Разбор связанной реализации](symbols-0902.md#sym-901047)

<a id="sym-901342"></a>

## ASVGActor::UpdateStrokesVisibility

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 153 · prototype

```
void ASVGActor::UpdateStrokesVisibility()
```

[Разбор связанной реализации](symbols-0902.md#sym-901048)

<a id="sym-901343"></a>

## ASVGActor::UpdateStrokesWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 154 · prototype

```
void ASVGActor::UpdateStrokesWidth()
```

[Разбор связанной реализации](symbols-0902.md#sym-901049)

<a id="sym-901344"></a>

## ASVGActor::ResetShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 156 · prototype

```
void ASVGActor::ResetShapes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901109)

<a id="sym-901345"></a>

## ASVGActor::ClearShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 157 · prototype

```
void ASVGActor::ClearShapes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901111)

<a id="sym-901346"></a>

## ASVGActor::ClearInstancedSVGShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 158 · prototype

```
void ASVGActor::ClearInstancedSVGShapes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901110)

<a id="sym-901347"></a>

## ASVGActor::UpdateStrokeShapesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 160 · prototype

```
void ASVGActor::UpdateStrokeShapesExtrude(float InExtrude,ESVGEditMode InEditMode=ESVGEditMode::ValueSet)
```

[Разбор связанной реализации](symbols-0902.md#sym-901052)

<a id="sym-901348"></a>

## ASVGActor::UpdateFillShapesExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 161 · prototype

```
void ASVGActor::UpdateFillShapesExtrude(float InExtrude,ESVGEditMode InEditMode=ESVGEditMode::ValueSet)
```

[Разбор связанной реализации](symbols-0902.md#sym-901051)

<a id="sym-901349"></a>

## ASVGActor::UpdateFillShapesBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 162 · prototype

```
void ASVGActor::UpdateFillShapesBevel(float InBevel,ESVGEditMode InEditMode)
```

[Разбор связанной реализации](symbols-0902.md#sym-901053)

<a id="sym-901350"></a>

## ASVGActor::ScheduleShapesGeneration

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 164 · prototype

```
void ASVGActor::ScheduleShapesGeneration()
```

[Разбор связанной реализации](symbols-0902.md#sym-901060)

<a id="sym-901351"></a>

## ASVGActor::ScheduleFillExtrudeUpdate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 165 · prototype

```
void ASVGActor::ScheduleFillExtrudeUpdate()
```

[Разбор связанной реализации](symbols-0902.md#sym-901061)

<a id="sym-901352"></a>

## ASVGActor::ScheduleStrokesExtrudeUpdate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 166 · prototype

```
void ASVGActor::ScheduleStrokesExtrudeUpdate()
```

[Разбор связанной реализации](symbols-0902.md#sym-901062)

<a id="sym-901353"></a>

## ASVGActor::ScheduleFillsSmoothUpdate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 167 · prototype

```
void ASVGActor::ScheduleFillsSmoothUpdate(bool bInHasSmoothingFlagChanged=false)
```

[Разбор связанной реализации](symbols-0902.md#sym-901064)

<a id="sym-901354"></a>

## ASVGActor::ScheduleStrokesWidthUpdate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 168 · prototype

```
void ASVGActor::ScheduleStrokesWidthUpdate()
```

[Разбор связанной реализации](symbols-0902.md#sym-901065)

<a id="sym-901355"></a>

## ASVGActor::ScheduleBevelsUpdate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 169 · prototype

```
void ASVGActor::ScheduleBevelsUpdate()
```

[Разбор связанной реализации](symbols-0902.md#sym-901063)

<a id="sym-901356"></a>

## ASVGActor::TriggerActorDetailsRefresh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 171 · prototype

```
void ASVGActor::TriggerActorDetailsRefresh()
```

[Разбор связанной реализации](symbols-0902.md#sym-901066)

<a id="sym-901357"></a>

## ASVGActor::GenerateShapesOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 172 · prototype

```
void ASVGActor::GenerateShapesOnEndFrame()
```

[Разбор связанной реализации](symbols-0902.md#sym-901073)

<a id="sym-901358"></a>

## ASVGActor::UpdateBevelsOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 173 · prototype

```
void ASVGActor::UpdateBevelsOnEndFrame()
```

[Разбор связанной реализации](symbols-0902.md#sym-901080)

<a id="sym-901359"></a>

## ASVGActor::UpdateFillsExtrudeOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 174 · prototype

```
void ASVGActor::UpdateFillsExtrudeOnEndFrame()
```

[Разбор связанной реализации](symbols-0902.md#sym-901078)

<a id="sym-901360"></a>

## ASVGActor::UpdateStrokesExtrudeOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 175 · prototype

```
void ASVGActor::UpdateStrokesExtrudeOnEndFrame()
```

[Разбор связанной реализации](symbols-0902.md#sym-901079)

<a id="sym-901361"></a>

## ASVGActor::UpdateFillsSmoothingOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 177 · prototype

```
void ASVGActor::UpdateFillsSmoothingOnEndFrame()
```

[Разбор связанной реализации](symbols-0902.md#sym-901055)

<a id="sym-901362"></a>

## ASVGActor::UpdateStrokesWidthOnEndFrame

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 178 · prototype

```
void ASVGActor::UpdateStrokesWidthOnEndFrame()
```

[Разбор связанной реализации](symbols-0902.md#sym-901056)

<a id="sym-901363"></a>

## ASVGActor::GenerateNextMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 180 · prototype

```
void ASVGActor::GenerateNextMesh()
```

[Разбор связанной реализации](symbols-0902.md#sym-901067)

<a id="sym-901364"></a>

## ASVGActor::CenterMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 181 · prototype

```
void ASVGActor::CenterMeshes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901068)

<a id="sym-901365"></a>

## ASVGActor::ComputeOffsetScale

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 182 · prototype

```
void ASVGActor::ComputeOffsetScale()
```

[Разбор связанной реализации](symbols-0902.md#sym-901069)

<a id="sym-901366"></a>

## ASVGActor::ApplyOffset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 183 · prototype

```
void ASVGActor::ApplyOffset()
```

[Разбор связанной реализации](symbols-0902.md#sym-901070)

<a id="sym-901367"></a>

## ASVGActor::ApplyScaleAndCenter

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 184 · prototype

```
void ASVGActor::ApplyScaleAndCenter()
```

[Разбор связанной реализации](symbols-0902.md#sym-901071)

<a id="sym-901368"></a>

## ASVGActor::OnVisibilityChanged

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 186 · prototype

```
void ASVGActor::OnVisibilityChanged()
```

[Разбор связанной реализации](symbols-0902.md#sym-901072)

<a id="sym-901369"></a>

## ASVGActor::ShowShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 187 · prototype

```
void ASVGActor::ShowShapes() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901074)

<a id="sym-901370"></a>

## ASVGActor::HideShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 188 · prototype

```
void ASVGActor::HideShapes() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901075)

<a id="sym-901371"></a>

## ASVGActor::ShowGenerationStartNotification

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 191 · prototype

```
void ASVGActor::ShowGenerationStartNotification()
```

[Разбор связанной реализации](symbols-0902.md#sym-901104)

<a id="sym-901372"></a>

## ASVGActor::HideGenerationStartNotification

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 192 · prototype

```
void ASVGActor::HideGenerationStartNotification()
```

[Разбор связанной реализации](symbols-0902.md#sym-901105)

<a id="sym-901373"></a>

## ASVGActor::ShowGenerationFinishedNotification

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 193 · prototype

```
void ASVGActor::ShowGenerationFinishedNotification()
```

[Разбор связанной реализации](symbols-0902.md#sym-901106)

<a id="sym-901374"></a>

## ASVGActor::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 196 · prototype

```
ASVGActor::DECLARE_MULTICAST_DELEGATE(FSVGActorActionEndDelegate)
```

Явное объявление · строки 196–196

```
Объявляет многоадресный делегат. Аргументы объявления — (FSVGActorActionEndDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-901375"></a>

## ASVGActor::SetFillsExtrudeInteractive

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 355 · prototype

```
void ASVGActor::SetFillsExtrudeInteractive(float InFillsExtrude)
```

[Разбор связанной реализации](symbols-0902.md#sym-901098)

<a id="sym-901376"></a>

## ASVGActor::SetStrokesExtrudeInteractive

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActor.h, строка 356 · prototype

```
void ASVGActor::SetStrokesExtrudeInteractive(float InStrokesExtrude)
```

[Разбор связанной реализации](symbols-0902.md#sym-901099)

<a id="sym-901377"></a>

## USVGActorEditorComponent::GetSVGActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGActorEditorComponent.h, строка 16 · prototype

```
ASVGActor * USVGActorEditorComponent::GetSVGActor() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901114)

<a id="sym-901378"></a>

## ASVGBakedActor::ASVGBakedActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGBakedActor.h, строка 29 · prototype

```
ASVGBakedActor::ASVGBakedActor()
```

[Разбор связанной реализации](symbols-0902.md#sym-901115)

<a id="sym-901379"></a>

## FSVGDataInitializer::FSVGDataInitializer

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 16 · function

```
FSVGDataInitializer::FSVGDataInitializer()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-901380"></a>

## FSVGDataInitializer::FSVGDataInitializer

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 20 · function

```
FSVGDataInitializer::FSVGDataInitializer(const FString & InSVGTextBuffer,const FString & InSourceFilename=TEXT (""))
```

AST · строки 20–24

```
21 Инициализирует — : SVGTextBuffer(InSVGTextBuffer) , SourceFilename(InSourceFilename)
23 Пустое тело функции.
```

<a id="sym-901381"></a>

## FSVGDataInitializer::IsInitialized

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 27 · function

```
bool FSVGDataInitializer::IsInitialized() const
```

AST · строки 27–30

```
29 Возвращает !SVGTextBuffer.IsEmpty()
```

<a id="sym-901382"></a>

## USVGData::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 64 · prototype

```
USVGData::DECLARE_MULTICAST_DELEGATE(FOnSVGDataReimport)
```

Явное объявление · строки 64–64

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSVGDataReimport). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-901383"></a>

## USVGData::OnSVGDataReimport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 65 · function

```
FOnSVGDataReimport & USVGData::OnSVGDataReimport()
```

Границы Ctags · строки 65–65

```
65 Возвращает OnSVGDataReimportDelegate
```

<a id="sym-901384"></a>

## USVGData::Initialize

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 68 · prototype

```
void USVGData::Initialize(const FSVGDataInitializer & InInitializer)
```

[Разбор связанной реализации](symbols-0902.md#sym-901116)

Комментарий исходника

```
Initialize this SVGData with the information provided by the initializer
```

<a id="sym-901385"></a>

## USVGData::Reset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 70 · prototype

```
void USVGData::Reset()
```

[Разбор связанной реализации](symbols-0902.md#sym-901117)

<a id="sym-901386"></a>

## USVGData::GenerateSVGTexture

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 73 · prototype

```
void USVGData::GenerateSVGTexture()
```

[Разбор связанной реализации](symbols-0902.md#sym-901118)

Комментарий исходника

```
Generate a texture from the SVG information
```

<a id="sym-901387"></a>

## USVGData::Reimport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 74 · prototype

```
void USVGData::Reimport()
```

[Разбор связанной реализации](symbols-0902.md#sym-901119)

<a id="sym-901388"></a>

## USVGData::GetSourceFilePath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 77 · function

```
const FString & USVGData::GetSourceFilePath() const
```

Границы Ctags · строки 77–77

```
77 Возвращает SourceFilePath
```

<a id="sym-901389"></a>

## USVGData::PostEditChangeProperty

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 79 · prototype

```
void USVGData::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0902.md#sym-901120)

<a id="sym-901390"></a>

## USVGData::CreateShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 82 · prototype

```
void USVGData::CreateShapes(const TArray<TSharedRef<FSVGBaseElement>> & InSVGElements)
```

[Разбор связанной реализации](symbols-0902.md#sym-901121)

Комментарий исходника

```
Create the shapes composing this SVG Data, starting from the information provided by SVG parsing
```

<a id="sym-901391"></a>

## USVGData::GetConversionQualityFactor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGData.h, строка 110 · prototype

```
float USVGData::GetConversionQualityFactor() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901122)

<a id="sym-901392"></a>

## FSVGMatrix::FSVGMatrix

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 35 · prototype

```
FSVGMatrix::FSVGMatrix()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-901393"></a>

## FSVGMatrix::FSVGMatrix

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 37 · prototype

```
FSVGMatrix::FSVGMatrix(const FString & InMatrixString)
```

[Разбор связанной реализации](symbols-0902.md#sym-901125)

<a id="sym-901394"></a>

## FSVGMatrix::Decompose

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 39 · prototype

```
void FSVGMatrix::Decompose()
```

[Разбор связанной реализации](symbols-0902.md#sym-901126)

<a id="sym-901395"></a>

## FSVGMatrix::ApplyTransformToSplinePoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 41 · prototype

```
void FSVGMatrix::ApplyTransformToSplinePoint(FSplinePoint & OutSplinePoint)
```

[Разбор связанной реализации](symbols-0902.md#sym-901128)

<a id="sym-901396"></a>

## FSVGMatrix::ApplyTransformToPoint2D

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 43 · prototype

```
void FSVGMatrix::ApplyTransformToPoint2D(FVector2D & OutPoint)
```

[Разбор связанной реализации](symbols-0902.md#sym-901129)

<a id="sym-901397"></a>

## FSVGMatrix::GetTransform

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 45 · function

```
const FTransform & FSVGMatrix::GetTransform() const
```

Границы Ctags · строки 45–45

```
45 Возвращает FinalTransform
```

<a id="sym-901398"></a>

## FSVGMatrix::GetShear

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 47 · prototype

```
FShear2D FSVGMatrix::GetShear() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901127)

<a id="sym-901399"></a>

## FSVGBaseElement::SetName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 79 · function

```
void FSVGBaseElement::SetName(const FString & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в Name значение InName
```

<a id="sym-901400"></a>

## FSVGBaseElement::TypeIsSet

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 84 · function

```
bool FSVGBaseElement::TypeIsSet() const
```

Результат определяет оператор != для левого операнда Type и правого операнда ESVGElementType::None.

AST · строки 84–87

```
86 Возвращает Type != ESVGElementType::None
```

<a id="sym-901401"></a>

## FSVGBaseElement::IsGraphicElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 89 · function

```
bool FSVGBaseElement::IsGraphicElement() const
```

AST · строки 89–92

```
91 Возвращает bIsGraphicElement
```

<a id="sym-901402"></a>

## FSVGMainElement::FSVGMainElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 103 · function

```
FSVGMainElement::FSVGMainElement()
```

Выполняет присваивание Type из ESVGElementType::SVG. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в Type значение ESVGElementType::SVG
```

<a id="sym-901403"></a>

## FSVGStyleElement::FSVGStyleElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 111 · function

```
FSVGStyleElement::FSVGStyleElement(const TArray<FSVGStyle> & InStyles)
```

AST · строки 111–115

```
112 Инициализирует — : Styles(InStyles)
114 Записывает в Type значение ESVGElementType::Style
```

<a id="sym-901404"></a>

## FSVGStyleElement::GetStyleByClassName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 119 · function

```
bool FSVGStyleElement::GetStyleByClassName(const FString & InClassName,FSVGStyle & OutStyle)
```

AST · строки 119–131

```
121 Перебор — for (const FSVGStyle& Style : Styles)
123   Если (Style.GetName().Equals(InClassName))
125     Записывает в OutStyle значение Style
126     Возвращает true
130 Возвращает false
```

<a id="sym-901405"></a>

## FSVGStyleElement::GetDefaultStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 133 · function

```
bool FSVGStyleElement::GetDefaultStyle(FSVGStyle & OutStyle)
```

AST · строки 133–142

```
135 Если (!Styles.IsEmpty())
137   Записывает в OutStyle значение Styles[0]
138   Возвращает true
141 Возвращает false
```

<a id="sym-901406"></a>

## FSVGClipPath::FSVGClipPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 147 · function

```
FSVGClipPath::FSVGClipPath()
```

Выполняет присваивание Type из ESVGElementType::ClipPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в Type значение ESVGElementType::ClipPath
```

<a id="sym-901407"></a>

## FSVGGradientElement::FSVGGradientElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 155 · function

```
FSVGGradientElement::FSVGGradientElement(const FSVGGradient & InGradient)
```

AST · строки 155–159

```
156 Инициализирует — : Gradient(InGradient)
158 Записывает в Type значение ESVGElementType::Gradient
```

<a id="sym-901408"></a>

## FSVGGradientElement::HasID

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 161 · function

```
bool FSVGGradientElement::HasID() const
```

Возвращает результат Gradient.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает Gradient.IsValid()
```

<a id="sym-901409"></a>

## FSVGGradientElement::GetID

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 166 · function

```
const FString & FSVGGradientElement::GetID() const
```

Границы Ctags · строки 166–169

```
168 Возвращает Gradient.Id
```

<a id="sym-901410"></a>

## FSVGGraphicsElement::FSVGGraphicsElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 180 · prototype

```
FSVGGraphicsElement::FSVGGraphicsElement()
```

[Разбор связанной реализации](symbols-0902.md#sym-901130)

<a id="sym-901411"></a>

## FSVGGraphicsElement::TryRegisterWithParent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 183 · prototype

```
void FSVGGraphicsElement::TryRegisterWithParent(const TSharedPtr<FSVGBaseElement> & InParent)
```

[Разбор связанной реализации](symbols-0902.md#sym-901132)

Комментарий исходника

```
If the specified parent is a Group element, add this Graphic Element to its children
```

<a id="sym-901412"></a>

## FSVGGraphicsElement::SetClassName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 186 · function

```
void FSVGGraphicsElement::SetClassName(const FString & InClassName)
```

Выполняет присваивание ClassName из InClassName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в ClassName значение InClassName
```

<a id="sym-901413"></a>

## FSVGGraphicsElement::SetStyleClassName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 192 · function

```
void FSVGGraphicsElement::SetStyleClassName(const FString & InStyleClassName)
```

Выполняет присваивание StyleClassName из InStyleClassName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в StyleClassName значение InStyleClassName
```

<a id="sym-901414"></a>

## FSVGGraphicsElement::SetStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 198 · function

```
void FSVGGraphicsElement::SetStyle(const FSVGStyle & InStyle)
```

Выполняет присваивание Style из InStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в Style значение InStyle
```

<a id="sym-901415"></a>

## FSVGGraphicsElement::SetStrokeColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 204 · function

```
void FSVGGraphicsElement::SetStrokeColor(const FColor & InColor)
```

Передаёт управление Style.SetStrokeColor с аргументами InColor. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает Style.SetStrokeColor(InColor)
```

<a id="sym-901416"></a>

## FSVGGraphicsElement::SetStrokeColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 210 · function

```
void FSVGGraphicsElement::SetStrokeColor(const FString & InColorSVGString)
```

Передаёт управление Style.SetStrokeColor с аргументами InColorSVGString. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает Style.SetStrokeColor(InColorSVGString)
```

<a id="sym-901417"></a>

## FSVGGraphicsElement::SetStrokeWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 216 · function

```
void FSVGGraphicsElement::SetStrokeWidth(float InWidth)
```

Передаёт управление Style.SetStrokeWidth с аргументами InWidth. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает Style.SetStrokeWidth(InWidth)
```

<a id="sym-901418"></a>

## FSVGGraphicsElement::SetFillColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 222 · function

```
void FSVGGraphicsElement::SetFillColor(const FColor & InColor)
```

Передаёт управление Style.SetFillColor с аргументами InColor. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает Style.SetFillColor(InColor)
```

<a id="sym-901419"></a>

## FSVGGraphicsElement::SetFillColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 228 · function

```
void FSVGGraphicsElement::SetFillColor(const FString & InColorSVGString)
```

Передаёт управление Style.SetFillColor с аргументами InColorSVGString. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает Style.SetFillColor(InColorSVGString)
```

<a id="sym-901420"></a>

## FSVGGraphicsElement::SetFillGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 233 · function

```
void FSVGGraphicsElement::SetFillGradient(const FSVGGradient & InFillGradient)
```

Выполняет присваивание FillGradient из InFillGradient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в FillGradient значение InFillGradient
```

<a id="sym-901421"></a>

## FSVGGraphicsElement::SetFillGradientID

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 238 · function

```
void FSVGGraphicsElement::SetFillGradientID(const FString & InFillGradientID)
```

Выполняет присваивание FillGradientID из InFillGradientID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в FillGradientID значение InFillGradientID
```

<a id="sym-901422"></a>

## FSVGGraphicsElement::SetStrokeGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 243 · function

```
void FSVGGraphicsElement::SetStrokeGradient(const FSVGGradient & InStrokeGradient)
```

Выполняет присваивание StrokeGradient из InStrokeGradient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в StrokeGradient значение InStrokeGradient
```

<a id="sym-901423"></a>

## FSVGGraphicsElement::SetStrokeGradientID

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 248 · function

```
void FSVGGraphicsElement::SetStrokeGradientID(const FString & InStrokeGradientID)
```

Выполняет присваивание StrokeGradientID из InStrokeGradientID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–251

```
250 Записывает в StrokeGradientID значение InStrokeGradientID
```

<a id="sym-901424"></a>

## FSVGGraphicsElement::SetTransform

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 254 · prototype

```
void FSVGGraphicsElement::SetTransform(const FString & InMatrixSVGString)
```

[Разбор связанной реализации](symbols-0902.md#sym-901131)

Комментарий исходника

```
Initialize the transform matrix for this Graphic Element
```

<a id="sym-901425"></a>

## FSVGGraphicsElement::SetIsClosed

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 257 · prototype

```
void FSVGGraphicsElement::SetIsClosed(bool bInIsClosed)
```

[Разбор связанной реализации](symbols-0902.md#sym-901123)

Комментарий исходника

```
Mark the path for this element as closed or not
```

<a id="sym-901426"></a>

## FSVGGraphicsElement::Hide

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 260 · prototype

```
void FSVGGraphicsElement::Hide()
```

[Разбор связанной реализации](symbols-0902.md#sym-901124)

Комментарий исходника

```
Set visibility for this element and its hierarchy
```

<a id="sym-901427"></a>

## FSVGGraphicsElement::IsVisible

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 263 · function

```
bool FSVGGraphicsElement::IsVisible() const
```

Возвращает результат Style.IsVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает Style.IsVisible()
```

<a id="sym-901428"></a>

## FSVGGraphicsElement::IsClosed

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 266 · function

```
bool FSVGGraphicsElement::IsClosed() const
```

AST · строки 266–266

```
266 Возвращает bIsClosed
```

<a id="sym-901429"></a>

## FSVGGraphicsElement::HasStroke

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 269 · function

```
bool FSVGGraphicsElement::HasStroke() const
```

Возвращает результат Style.HasStroke без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает Style.HasStroke()
```

<a id="sym-901430"></a>

## FSVGGraphicsElement::HasFill

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 272 · function

```
bool FSVGGraphicsElement::HasFill() const
```

Возвращает результат Style.HasFill без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает Style.HasFill()
```

<a id="sym-901431"></a>

## FSVGGraphicsElement::HasFillGradientID

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 274 · function

```
bool FSVGGraphicsElement::HasFillGradientID() const
```

AST · строки 274–274

```
274 Возвращает !FillGradientID.IsEmpty()
```

<a id="sym-901432"></a>

## FSVGGraphicsElement::HasStrokeGradientID

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 276 · function

```
bool FSVGGraphicsElement::HasStrokeGradientID() const
```

AST · строки 276–276

```
276 Возвращает !StrokeGradientID.IsEmpty()
```

<a id="sym-901433"></a>

## FSVGGraphicsElement::GetFillGradientID

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 278 · function

```
const FString & FSVGGraphicsElement::GetFillGradientID() const
```

Границы Ctags · строки 278–278

```
278 Возвращает FillGradientID
```

<a id="sym-901434"></a>

## FSVGGraphicsElement::GetStrokeGradientID

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 280 · function

```
const FString & FSVGGraphicsElement::GetStrokeGradientID() const
```

Границы Ctags · строки 280–280

```
280 Возвращает StrokeGradientID
```

<a id="sym-901435"></a>

## FSVGGraphicsElement::GetFillGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 282 · function

```
const FSVGGradient & FSVGGraphicsElement::GetFillGradient() const
```

Границы Ctags · строки 282–282

```
282 Возвращает FillGradient
```

<a id="sym-901436"></a>

## FSVGGraphicsElement::GetStrokeGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 284 · function

```
const FSVGGradient & FSVGGraphicsElement::GetStrokeGradient() const
```

Границы Ctags · строки 284–284

```
284 Возвращает StrokeGradient
```

<a id="sym-901437"></a>

## FSVGGraphicsElement::GetClassName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 287 · function

```
const FString & FSVGGraphicsElement::GetClassName() const
```

Границы Ctags · строки 287–287

```
287 Возвращает ClassName
```

<a id="sym-901438"></a>

## FSVGGraphicsElement::GetStyleClassName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 290 · function

```
const FString & FSVGGraphicsElement::GetStyleClassName() const
```

Границы Ctags · строки 290–290

```
290 Возвращает StyleClassName
```

<a id="sym-901439"></a>

## FSVGGraphicsElement::GetFillColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 293 · function

```
const FColor & FSVGGraphicsElement::GetFillColor() const
```

Возвращает результат Style.GetFillColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 293–293

```
293 Возвращает Style.GetFillColor()
```

<a id="sym-901440"></a>

## FSVGGraphicsElement::GetStrokeColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 296 · function

```
const FColor & FSVGGraphicsElement::GetStrokeColor() const
```

Возвращает результат Style.GetStrokeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 296–296

```
296 Возвращает Style.GetStrokeColor()
```

<a id="sym-901441"></a>

## FSVGGraphicsElement::GetStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 299 · function

```
const FSVGStyle & FSVGGraphicsElement::GetStyle() const
```

Границы Ctags · строки 299–299

```
299 Возвращает Style
```

<a id="sym-901442"></a>

## FSVGGraphicsElement::GetTransform

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 302 · function

```
FSVGMatrix & FSVGGraphicsElement::GetTransform()
```

Границы Ctags · строки 302–302

```
302 Возвращает Transform
```

<a id="sym-901443"></a>

## FSVGGraphicsElement::GetParentGroup

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 305 · function

```
const TSharedPtr<FSVGGroupElement> & FSVGGraphicsElement::GetParentGroup() const
```

Границы Ctags · строки 305–305

```
305 Возвращает ParentGroup
```

<a id="sym-901444"></a>

## FSVGGroupElement::FSVGGroupElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 345 · function

```
FSVGGroupElement::FSVGGroupElement()
```

Выполняет присваивание Type из ESVGElementType::Group. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 345–348

```
347 Записывает в Type значение ESVGElementType::Group
```

<a id="sym-901445"></a>

## FSVGGroupElement::Setup

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 350 · function

```
void FSVGGroupElement::Setup(const TArray<TSharedRef<FSVGGraphicsElement>> & InChildren)
```

Выполняет присваивание Children из InChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 350–353

```
352 Записывает в Children значение InChildren
```

<a id="sym-901446"></a>

## FSVGGroupElement::AddChild

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGElements.h, строка 355 · function

```
void FSVGGroupElement::AddChild(const TSharedRef<FSVGGraphicsElement> & InChild)
```

Передаёт управление Children.AddUnique с аргументами InChild. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает Children.AddUnique(InChild)
```

<a id="sym-901447"></a>

## USVGEngineSubsystem::Get

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGEngineSubsystem.h, строка 21 · prototype

```
USVGEngineSubsystem * USVGEngineSubsystem::Get()
```

[Разбор связанной реализации](symbols-0902.md#sym-901218)

<a id="sym-901448"></a>

## USVGEngineSubsystem::GetSVGActorComponentsReadyDelegate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGEngineSubsystem.h, строка 23 · function

```
FSVGActorComponentsReady & USVGEngineSubsystem::GetSVGActorComponentsReadyDelegate()
```

Границы Ctags · строки 23–23

```
23 Возвращает SVGActorComponentsReady
```

<a id="sym-901449"></a>

## USVGEngineSubsystem::OnSVGActorSplit

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGEngineSubsystem.h, строка 25 · function

```
FOnSVGActorSplit & USVGEngineSubsystem::OnSVGActorSplit()
```

Границы Ctags · строки 25–25

```
25 Возвращает OnSVGActorSplitDelegate
```

<a id="sym-901450"></a>

## USVGEngineSubsystem::OnSVGShapesUpdated

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGEngineSubsystem.h, строка 26 · function

```
FOnSVGShapesUpdated & USVGEngineSubsystem::OnSVGShapesUpdated()
```

Границы Ctags · строки 26–26

```
26 Возвращает OnSVGShapesUpdatedDelegate
```

<a id="sym-901451"></a>

## FSVGLine::FSVGLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGGraphicalElements.h, строка 14 · prototype

```
FSVGLine::FSVGLine(float InPathLength,float InX1,float InY1,float InX2,float InY2)
```

[Разбор связанной реализации](symbols-0902.md#sym-901133)

<a id="sym-901452"></a>

## FSVGPolyLine::FSVGPolyLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGGraphicalElements.h, строка 24 · prototype

```
FSVGPolyLine::FSVGPolyLine(float InPathLength,const TArray<FVector2D> & InPoints)
```

[Разбор связанной реализации](symbols-0902.md#sym-901134)

<a id="sym-901453"></a>

## FSVGPolygon::FSVGPolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGGraphicalElements.h, строка 31 · prototype

```
FSVGPolygon::FSVGPolygon(float InPathLength,const TArray<FVector2D> & InPoints)
```

[Разбор связанной реализации](symbols-0902.md#sym-901135)

<a id="sym-901454"></a>

## FSVGRectangle::FSVGRectangle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGGraphicalElements.h, строка 36 · prototype

```
FSVGRectangle::FSVGRectangle(float InX,float InY,float InWidth,float InHeight,float InRx,float InRy)
```

[Разбор связанной реализации](symbols-0902.md#sym-901136)

<a id="sym-901455"></a>

## FSVGCircle::FSVGCircle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGGraphicalElements.h, строка 48 · prototype

```
FSVGCircle::FSVGCircle(float InCx,float InCy,float InR)
```

[Разбор связанной реализации](symbols-0902.md#sym-901137)

<a id="sym-901456"></a>

## FSVGEllipse::FSVGEllipse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGGraphicalElements.h, строка 57 · prototype

```
FSVGEllipse::FSVGEllipse(float InCx,float InCy,float InRx,float InRy)
```

[Разбор связанной реализации](symbols-0902.md#sym-901138)

<a id="sym-901457"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporter.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSVGImporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-901458"></a>

## FSVGImporterModule::Get

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporter.h, строка 23 · function

```
FSVGImporterModule & FSVGImporterModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::Get().LoadModuleChecked<FSVGImporterModule>(TEXT("SVGImporter"))
```

<a id="sym-901459"></a>

## FSVGImporterModule::CreateDefaultSVGData

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporter.h, строка 28 · prototype

```
USVGData * FSVGImporterModule::CreateDefaultSVGData() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901140)

<a id="sym-901460"></a>

## FSVGImporterModule::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporter.h, строка 31 · prototype

```
FSVGImporterModule::DECLARE_DELEGATE_RetVal(USVGData *,FOnDefaultSVGDataRequested)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (USVGData *,FOnDefaultSVGDataRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-901461"></a>

## FSVGImporterUtils::ConvertSVGSplineToPolyLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 47 · prototype

```
bool FSVGImporterUtils::ConvertSVGSplineToPolyLine(const USplineComponent * InSplineComponent,ESplineCoordinateSpace::Type InCoordinateSpace,float InMaxSquareDistanceFromSpline,TArray<FVector> & OutPoints)
```

[Разбор связанной реализации](symbols-0902.md#sym-901146)

Комментарий исходника

```
Given a threshold, returns a list of vertices along the specified spline that, treated as a list of segments (polyline), matches the spline shape.
This function is a reviewed implementation of USplineComponent::ConvertSplineToPolyLine.
@param InSplineComponent The spline to be fitted
@param InCoordinateSpace The coordinate space to be used
@param InMaxSquareDistanceFromSpline Fitting threshold
@param OutPoints The polyline, as a list of Vectors
@return
```

<a id="sym-901462"></a>

## FSVGImporterUtils::ShouldPolygonBeDrawn

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 63 · prototype

```
bool FSVGImporterUtils::ShouldPolygonBeDrawn(const FSVGPathPolygon & ShapeToCheck,const TArray<FSVGPathPolygon> & Polygons,bool & bOutIsClockwise)
```

[Разбор связанной реализации](symbols-0902.md#sym-901147)

Комментарий исходника

```
Evaluates if the specified ShapeToCheck is to be drawn or not (e.g. actual shape or hole to be cut)
The value nonzero determines the "insideness" of a point in the shape by drawing a ray from that point to infinity in any direction,
and then examining the places where a segment of the shape crosses the ray.
Starting with a count of zero, add one each time a path segment crosses the ray from left to right
and subtract one each time a path segment crosses the ray from right to left.
After counting the crossings, if the result is zero then the point is outside the path. Otherwise, it is inside.

See: https://developer.mozilla.org/en-US/docs/Web/Attribute/fill-rule

For now, this function is only considering the non-zero fill rule.
todo: might need support for even odd fill rule.
```

<a id="sym-901463"></a>

## FSVGImporterUtils::RotateAroundCustomPivot

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 66 · prototype

```
void FSVGImporterUtils::RotateAroundCustomPivot(FVector & OutPointToRotate,const FVector & InPivotPosition,float InAngle)
```

[Разбор связанной реализации](symbols-0902.md#sym-901148)

Комментарий исходника

```
Rotates an input point around a custom pivot
```

<a id="sym-901464"></a>

## FSVGImporterUtils::GetColorFromSVGString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 69 · prototype

```
FColor FSVGImporterUtils::GetColorFromSVGString(FString InColorString)
```

[Разбор связанной реализации](symbols-0902.md#sym-901149)

Комментарий исходника

```
Extracts a color from SVG color string
```

<a id="sym-901465"></a>

## FSVGImporterUtils::StylesFromCSS

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 72 · prototype

```
TArray<FSVGStyle> FSVGImporterUtils::StylesFromCSS(FString InString)
```

[Разбор связанной реализации](symbols-0902.md#sym-901150)

Комментарий исходника

```
Extracts SVG Style from a CSS style string
```

<a id="sym-901466"></a>

## FSVGImporterUtils::SetSVGMatrixFromTransformString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 75 · prototype

```
bool FSVGImporterUtils::SetSVGMatrixFromTransformString(const FString & InTransformString,FSVGMatrix & OutSVGMatrix)
```

[Разбор связанной реализации](symbols-0902.md#sym-901151)

Комментарий исходника

```
Sets an SVG Matrix based on the specified SVG Transform string
```

<a id="sym-901467"></a>

## FSVGImporterUtils::GetAverageColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 83 · prototype

```
FLinearColor FSVGImporterUtils::GetAverageColor(const TArray<FLinearColor> & InColors)
```

[Разбор связанной реализации](symbols-0902.md#sym-901153)

Комментарий исходника

```
Computes a simple average of the provided Linear Colors

@param InColors the colors to average
@return the average color
```

<a id="sym-901468"></a>

## FSVGImporterUtils::FindIntersectingSegments

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 93 · prototype

```
bool FSVGImporterUtils::FindIntersectingSegments(const UE::Geometry::TSegment2<double> & InRay,const UE::Geometry::TPolygon2<double> & InOtherPoly,TArray<UE::Geometry::TSegment2<double>> & OutArray)
```

[Разбор связанной реализации](symbols-0902.md#sym-901152)

Комментарий исходника

```
Finds the polygon segments intersecting the specified ray
@param InRay The ray
@param InOtherPoly The polygon to check against
@param OutArray The list of intersecting segments
@return true if at least one segment is found
```

<a id="sym-901469"></a>

## FSVGImporterUtils::CreateSVGTexture

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 99 · prototype

```
UTexture2D * FSVGImporterUtils::CreateSVGTexture(const FString & InSVGString,UObject * InOuter)
```

[Разбор связанной реализации](symbols-0902.md#sym-901155)

Комментарий исходника

```
Creates a Texture 2D from the specified SVG Text Buffer. Uses the nanosvg parser and rasterizer
```

<a id="sym-901470"></a>

## FSVGImporterUtils::BakeSVGActorToBlueprint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 109 · prototype

```
void FSVGImporterUtils::BakeSVGActorToBlueprint(const ASVGActor * InSVGActorToBake,const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0902.md#sym-901156)

Комментарий исходника

```
Create Blueprint from SVG Actor.
Will also create the required Static Meshes, Materials and Material Instances assets.
The Dynamic meshes of the SVG Actor will be converted to Static Meshes, and their materials to Materials.
Material Instances will be used when possible, to reduce the number of created Materials.
@param InSVGActorToBake the Actor to be used as a template for the Blueprint
@param InAssetPath The path where the Blueprint and required assets will be created
```

<a id="sym-901471"></a>

## FSVGImporterUtils::BakeSVGDynamicMeshToStaticMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 117 · prototype

```
UStaticMesh * FSVGImporterUtils::BakeSVGDynamicMeshToStaticMesh(USVGDynamicMeshComponent * InSVGDynamicMeshToBake,const FString & InAssetPath,TMap<FString,UMaterialInstance * > & OutGeneratedMaterialInstances)
```

[Разбор связанной реализации](symbols-0902.md#sym-901157)

Комментарий исходника

```
Creates a Static Mesh Asset starting from the specified SVG Dynamic Mesh Component
@param InSVGDynamicMeshToBake the source SVG Dynamic Mesh
@param InAssetPath The path where the Asset will be created
@param OutGeneratedMaterialInstances if possible, the function will generate material instances instead of multiple materials
```

<a id="sym-901472"></a>

## FSVGImporterUtils::SplitSVGActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 125 · prototype

```
ASVGShapesParentActor * FSVGImporterUtils::SplitSVGActor(ASVGActor * InSVGActor)
```

[Разбор связанной реализации](symbols-0902.md#sym-901159)

Комментарий исходника

```
Splits the specified SVG Actor into multiple actors. Each actor will have a single SVG Shape component

@param InSVGActor the source SVG Actor to split
@return the newly created Shapes Parent Actor
```

<a id="sym-901473"></a>

## FSVGImporterUtils::ConsolidateSVGActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 133 · prototype

```
ASVGJoinedShapesActor * FSVGImporterUtils::ConsolidateSVGActor(ASVGActor * InSVGActor)
```

[Разбор связанной реализации](symbols-0902.md#sym-901160)

Комментарий исходника

```
Merges all SVG Shapes of this Actor into a single Actor with a single Shape.

@param InSVGActor the source SVG Actor to consolidate
@return the newly created Joined Shapes Actor
```

<a id="sym-901474"></a>

## FSVGImporterUtils::JoinSVGDynamicMeshOwners

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 141 · prototype

```
ASVGJoinedShapesActor * FSVGImporterUtils::JoinSVGDynamicMeshOwners(const TArray<ASVGDynamicMeshesContainerActor * > & InDynamicSVGShapesOwners)
```

[Разбор связанной реализации](symbols-0902.md#sym-901164)

Комментарий исходника

```
Joins the SVG Shapes of 2 or more Actors of type ASVGDynamicMeshesOwnerActor onto a single ASVGJoinedShapesActor

@param InDynamicSVGShapesOwners the list of Actors owning the SVG Shapes which are going to be joined
@return the newly created Joined Shapes Actor
```

<a id="sym-901475"></a>

## FSVGImporterUtils::GetAvailableFolderPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 145 · prototype

```
bool FSVGImporterUtils::GetAvailableFolderPath(const FString & InAssetPath,FString & OutAssetPath)
```

[Разбор связанной реализации](symbols-0902.md#sym-901154)

Комментарий исходника

```
Based on the specified Asset Path, will return an available Folder Path where we can create assets for SVG Baking purposes
```

<a id="sym-901476"></a>

## FSVGImporterUtils::CreateSVGJoinedActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 148 · prototype

```
ASVGJoinedShapesActor * FSVGImporterUtils::CreateSVGJoinedActor(UObject * InOuter,const TArray<UDynamicMeshComponent * > & InShapesToJoin,const FTransform & InTransform,const FName & InBaseName)
```

[Разбор связанной реализации](symbols-0902.md#sym-901161)

Комментарий исходника

```
Creates a new SVG Joined Actor from the provided Dynamic Meshes Shapes.
```

<a id="sym-901477"></a>

## FSVGImporterUtils::CreateSVGShapeActorFromShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGImporterUtils.h, строка 158 · prototype

```
ASVGShapeActor * FSVGImporterUtils::CreateSVGShapeActorFromShape(const ASVGActor * InSourceSVGActor,const USVGDynamicMeshComponent * InSVGShapeComponent,AActor * InShapesParentActor)
```

[Разбор связанной реализации](symbols-0902.md#sym-901163)

Комментарий исходника

```
Creates an SVG Shape Actor for the specified component

@param InSourceSVGActor the source SVG Actor
@param InSVGShapeComponent the Shape Component to be moved to the newly created actor
@param InShapesParentActor the created actor will be attached to this parent actor
@return the newly created actor
```

<a id="sym-901478"></a>

## FSVGPathCommand::FSVGPathCommand

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 32 · prototype

```
FSVGPathCommand::FSVGPathCommand()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-901479"></a>

## FSVGPathCommand::FSVGPathCommand

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 34 · function

```
FSVGPathCommand::FSVGPathCommand(ESVGPathInstructionType InInstructionType)
```

AST · строки 34–37

```
35 Инициализирует — : InstructionType(InInstructionType)
36 Пустое тело функции.
```

<a id="sym-901480"></a>

## FSVGPathElement::AsSplinePoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 62 · prototype

```
FSplinePoint FSVGPathElement::AsSplinePoint(float InputKey) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901170)

Комментарий исходника

```
Returns this Path Element as a Spline Point
@param InputKey the Key/Index the returned spline will be associated with
```

<a id="sym-901481"></a>

## FSVGPathElement::IsSubpathInitialPoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 65 · function

```
bool FSVGPathElement::IsSubpathInitialPoint() const
```

AST · строки 65–65

```
65 Возвращает bIsSubpathInitialPoint
```

<a id="sym-901482"></a>

## FSVGPathElement::FSVGPathElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 67 · prototype

```
FSVGPathElement::FSVGPathElement()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-901483"></a>

## FSVGPathElement::FSVGPathElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 69 · function

```
FSVGPathElement::FSVGPathElement(const FVector2D & Point,const FVector2D & InArriveControlPoint=FVector2D::ZeroVector,const FVector2D & InLeaveControlPoint=FVector2D::ZeroVector)
```

AST · строки 69–75

```
71 Инициализирует — : Point(Point) , ArriveControlPoint(InArriveControlPoint) , LeaveControlPoint(InLeaveControlPoint)
74 Пустое тело функции.
```

<a id="sym-901484"></a>

## FSVGSubPath::SetIsClosed

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 96 · function

```
void FSVGSubPath::SetIsClosed(bool bInIsClosed)
```

Выполняет присваивание bIsClosed из bInIsClosed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в bIsClosed значение bInIsClosed
```

<a id="sym-901485"></a>

## FSVGSubPath::AddPathElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 102 · function

```
void FSVGSubPath::AddPathElement(const FSVGPathElement & InElement)
```

Передаёт управление Elements.Add с аргументами InElement. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Elements.Add(InElement)
```

<a id="sym-901486"></a>

## FSVGPath::FSVGPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 120 · prototype

```
FSVGPath::FSVGPath()
```

[Разбор связанной реализации](symbols-0902.md#sym-901171)

<a id="sym-901487"></a>

## FSVGPath::FSVGPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 122 · prototype

```
FSVGPath::FSVGPath(float InPathLength)
```

[Разбор связанной реализации](symbols-0902.md#sym-901172)

<a id="sym-901488"></a>

## FSVGPath::FSVGPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 124 · prototype

```
FSVGPath::FSVGPath(const TArray<TArray<FSVGPathCommand>> & InPaths,float InPathLength)
```

[Разбор связанной реализации](symbols-0902.md#sym-901173)

<a id="sym-901489"></a>

## FSVGPath::UpdatePreviousElementLeaveTangent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 127 · prototype

```
bool FSVGPath::UpdatePreviousElementLeaveTangent(const FVector2D & InLeaveTangent)
```

[Разбор связанной реализации](symbols-0902.md#sym-901174)

Комментарий исходника

```
Set the leave tangent of the previous point
```

<a id="sym-901490"></a>

## FSVGPath::AddSubPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 130 · prototype

```
void FSVGPath::AddSubPath(const TArray<FSVGPathCommand> & Commands)
```

[Разбор связанной реализации](symbols-0902.md#sym-901175)

Комментарий исходника

```
Add a subpath to this path
```

<a id="sym-901491"></a>

## FSVGPath::AddPoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 141 · prototype

```
void FSVGPath::AddPoint(float InX,float InY,float InCx,float InCy,float OutCx,float OutCy)
```

[Разбор связанной реализации](symbols-0902.md#sym-901176)

Комментарий исходника

```
Add a point to this path
@param InX Point X
@param InY Point Y
@param InCx In Control Point X
@param InCy In Control Point Y
@param OutCx Out Control Point X
@param OutCy Out Control Point Y
```

<a id="sym-901492"></a>

## FSVGPath::AddPoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 147 · prototype

```
void FSVGPath::AddPoint(const FVector2D & Point)
```

[Разбор связанной реализации](symbols-0902.md#sym-901177)

Комментарий исходника

```
Add a point to this path
@param Point the location of the point
```

<a id="sym-901493"></a>

## FSVGPath::AddPoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 155 · prototype

```
void FSVGPath::AddPoint(const FVector2D & Point,const FVector2D & ArriveControlPoint,const FVector2D & LeaveControlPoint)
```

[Разбор связанной реализации](symbols-0902.md#sym-901178)

Комментарий исходника

```
Add a point to this path
@param Point the location of the point
@param ArriveControlPoint the location of the Arrive Control Point
@param LeaveControlPoint the location of the Leave Control Point
```

<a id="sym-901494"></a>

## FSVGPath::MoveTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 158 · prototype

```
void FSVGPath::MoveTo(const FVector2D & InCursorPos)
```

[Разбор связанной реализации](symbols-0902.md#sym-901179)

Комментарий исходника

```
Move To operation (see svg specifications)
```

<a id="sym-901495"></a>

## FSVGPath::MoveTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 161 · prototype

```
void FSVGPath::MoveTo(float InX,float InY)
```

[Разбор связанной реализации](symbols-0902.md#sym-901180)

Комментарий исходника

```
Move To operation (see svg specifications)
```

<a id="sym-901496"></a>

## FSVGPath::PathMoveTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 164 · prototype

```
void FSVGPath::PathMoveTo(const FVector2D & InPointTo)
```

[Разбор связанной реализации](symbols-0902.md#sym-901181)

Комментарий исходника

```
Path Move To operation (see svg specifications)
```

<a id="sym-901497"></a>

## FSVGPath::PathMoveTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 167 · prototype

```
void FSVGPath::PathMoveTo(float InX,float InY)
```

[Разбор связанной реализации](symbols-0902.md#sym-901182)

Комментарий исходника

```
Path Move To operation (see svg specifications)
```

<a id="sym-901498"></a>

## FSVGPath::LineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 170 · prototype

```
void FSVGPath::LineTo(const FVector2D & PointTo)
```

[Разбор связанной реализации](symbols-0902.md#sym-901183)

Комментарий исходника

```
Line To operation (see svg specifications)
```

<a id="sym-901499"></a>

## FSVGPath::LineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 173 · prototype

```
void FSVGPath::LineTo(float InX,float InY)
```

[Разбор связанной реализации](symbols-0902.md#sym-901184)

Комментарий исходника

```
Line To operation (see svg specifications)
```

<a id="sym-901500"></a>

## FSVGPath::PathLineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 176 · prototype

```
void FSVGPath::PathLineTo(float InX,float InY)
```

[Разбор связанной реализации](symbols-0902.md#sym-901185)

Комментарий исходника

```
Path Line To operation (see svg specifications)
```

<a id="sym-901501"></a>

## FSVGPath::PathLineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 179 · prototype

```
void FSVGPath::PathLineTo(const FVector2D & InPointTo)
```

[Разбор связанной реализации](symbols-0902.md#sym-901186)

Комментарий исходника

```
Path Line To operation (see svg specifications)
```

<a id="sym-901502"></a>

## FSVGPath::CubicBezierTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 182 · prototype

```
void FSVGPath::CubicBezierTo(float InX,float InY,float InCx,float InCy,float OutCx,float OutCy)
```

[Разбор связанной реализации](symbols-0902.md#sym-901187)

Комментарий исходника

```
Cubic Bezier To operation (see svg specifications)
```

<a id="sym-901503"></a>

## FSVGPath::PathCubicBezierTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 185 · prototype

```
void FSVGPath::PathCubicBezierTo(float InX,float InY,float InCx,float InCy,float OutCx,float OutCy)
```

[Разбор связанной реализации](symbols-0902.md#sym-901188)

Комментарий исходника

```
Path Cubic Bezier To operation (see svg specifications)
```

<a id="sym-901504"></a>

## FSVGPath::PathCubicBezierTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGPath.h, строка 188 · prototype

```
void FSVGPath::PathCubicBezierTo(const FVector2D & InPointTo,const FVector2D & InArriveControlPoint,const FVector2D & InLeaveControlPoint)
```

[Разбор связанной реализации](symbols-0902.md#sym-901189)

Комментарий исходника

```
Path Cubic Bezier To operation (see svg specifications)
```

<a id="sym-901505"></a>

## ASVGShapesParentActor::GetShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGShapesParentActor.h, строка 21 · prototype

```
void ASVGShapesParentActor::GetShapes(TMap<TObjectPtr<AActor>,TObjectPtr<USVGDynamicMeshComponent>> & OutMap) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901197)

Комментарий исходника

```
Returns a map associating each dynamic mesh component shape to the actor they are attached to
```

<a id="sym-901506"></a>

## ASVGShapesParentActor::DestroyAttachedActorMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGShapesParentActor.h, строка 23 · prototype

```
void ASVGShapesParentActor::DestroyAttachedActorMeshes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901199)

<a id="sym-901507"></a>

## ASVGShapesParentActor::GetSVGDynamicMeshes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGShapesParentActor.h, строка 26 · prototype

```
TArray<UDynamicMeshComponent * > ASVGShapesParentActor::GetSVGDynamicMeshes()
```

[Разбор связанной реализации](symbols-0902.md#sym-901201)

Комментарий исходника

```
~ Begin ASVGDynamicMeshesOwnerActor
```

<a id="sym-901508"></a>

## FSVGStyle::FillFromAttributesMap

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 22 · prototype

```
void FSVGStyle::FillFromAttributesMap(const TMap<FString,FString> & StyleAttributes)
```

[Разбор связанной реализации](symbols-0902.md#sym-901203)

<a id="sym-901509"></a>

## FSVGStyle::SetName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 24 · prototype

```
void FSVGStyle::SetName(const FString & InName)
```

[Разбор связанной реализации](symbols-0902.md#sym-901204)

<a id="sym-901510"></a>

## FSVGStyle::SetStrokeColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 26 · prototype

```
void FSVGStyle::SetStrokeColor(const FColor & InColor)
```

[Разбор связанной реализации](symbols-0902.md#sym-901205)

<a id="sym-901511"></a>

## FSVGStyle::SetStrokeColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 28 · prototype

```
void FSVGStyle::SetStrokeColor(const FString & InColorSVGString)
```

[Разбор связанной реализации](symbols-0902.md#sym-901206)

<a id="sym-901512"></a>

## FSVGStyle::SetStrokeWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 30 · prototype

```
void FSVGStyle::SetStrokeWidth(float InWidth)
```

[Разбор связанной реализации](symbols-0902.md#sym-901207)

<a id="sym-901513"></a>

## FSVGStyle::SetFillColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 32 · prototype

```
void FSVGStyle::SetFillColor(const FColor & InColor)
```

[Разбор связанной реализации](symbols-0902.md#sym-901208)

<a id="sym-901514"></a>

## FSVGStyle::SetFillColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 34 · prototype

```
void FSVGStyle::SetFillColor(const FString & InColorSVGString)
```

[Разбор связанной реализации](symbols-0902.md#sym-901209)

<a id="sym-901515"></a>

## FSVGStyle::SetDisplay

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 36 · prototype

```
void FSVGStyle::SetDisplay(const FString & InDisplay)
```

[Разбор связанной реализации](symbols-0902.md#sym-901210)

<a id="sym-901516"></a>

## FSVGStyle::Hide

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 38 · prototype

```
void FSVGStyle::Hide()
```

[Разбор связанной реализации](symbols-0902.md#sym-901211)

<a id="sym-901517"></a>

## FSVGStyle::HasStroke

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 40 · function

```
bool FSVGStyle::HasStroke() const
```

AST · строки 40–40

```
40 Возвращает bHasStroke
```

<a id="sym-901518"></a>

## FSVGStyle::HasFill

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 42 · function

```
bool FSVGStyle::HasFill() const
```

AST · строки 42–42

```
42 Возвращает bHasFill || !bHasStroke
```

<a id="sym-901519"></a>

## FSVGStyle::GetFillColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 44 · function

```
const FColor & FSVGStyle::GetFillColor() const
```

Границы Ctags · строки 44–44

```
44 Возвращает FillColor
```

<a id="sym-901520"></a>

## FSVGStyle::GetStrokeColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 46 · function

```
const FColor & FSVGStyle::GetStrokeColor() const
```

Границы Ctags · строки 46–46

```
46 Возвращает StrokeColor
```

<a id="sym-901521"></a>

## FSVGStyle::IsVisible

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 48 · prototype

```
bool FSVGStyle::IsVisible() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901212)

<a id="sym-901522"></a>

## FSVGStyle::DisplayIsSet

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 50 · prototype

```
bool FSVGStyle::DisplayIsSet() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901213)

<a id="sym-901523"></a>

## FSVGStyle::GetName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 52 · function

```
const FString & FSVGStyle::GetName() const
```

Границы Ctags · строки 52–52

```
52 Возвращает Name
```

<a id="sym-901524"></a>

## FSVGStyle::GetStrokeWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 54 · function

```
float FSVGStyle::GetStrokeWidth() const
```

AST · строки 54–54

```
54 Возвращает StrokeWidth
```

<a id="sym-901525"></a>

## FSVGGradient::FSVGGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 105 · function

```
FSVGGradient::FSVGGradient()
```

AST · строки 105–106

```
106 Пустое тело функции.
```

<a id="sym-901526"></a>

## FSVGGradient::FSVGGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 108 · function

```
FSVGGradient::FSVGGradient(const FString & Id,ESVGGradientPointUnit InGradientUnits,const FVector2D & StartingPoint,const FVector2D & EndingPoint,const TArray<FSVGGradientStop> & StopNodes={})
```

AST · строки 108–116

```
110 Инициализирует — : Id(Id) , GradientUnits(InGradientUnits) , StartingPoint(StartingPoint) , EndingPoint(EndingPoint) , StopNodes(StopNodes)
115 Пустое тело функции.
```

<a id="sym-901527"></a>

## FSVGGradient::IsValid

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 118 · function

```
bool FSVGGradient::IsValid() const
```

AST · строки 118–118

```
118 Возвращает !Id.IsEmpty()
```

<a id="sym-901528"></a>

## FSVGGradient::GetAverageColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 141 · prototype

```
FColor FSVGGradient::GetAverageColor() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901214)

<a id="sym-901529"></a>

## FSVGPathPolygon::FSVGPathPolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 149 · function

```
FSVGPathPolygon::FSVGPathPolygon()
```

Выполняет присваивание bShouldBeDrawn из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в bShouldBeDrawn значение false
```

<a id="sym-901530"></a>

## FSVGPathPolygon::FSVGPathPolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 154 · function

```
FSVGPathPolygon::FSVGPathPolygon(const TArray<FVector> & InVertices)
```

AST · строки 154–158

```
156 Записывает в Vertices значение InVertices
157 Вызывает SetVertices(Vertices)
```

<a id="sym-901531"></a>

## FSVGPathPolygon::GetVertices

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 160 · function

```
const TArray<FVector> & FSVGPathPolygon::GetVertices() const
```

Границы Ctags · строки 160–160

```
160 Возвращает Vertices
```

<a id="sym-901532"></a>

## FSVGPathPolygon::Get2DVertices

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 162 · function

```
const TArray<FVector2D> & FSVGPathPolygon::Get2DVertices() const
```

Границы Ctags · строки 162–162

```
162 Возвращает Vertices2D
```

<a id="sym-901533"></a>

## FSVGPathPolygon::GetNumVertices

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 164 · function

```
int FSVGPathPolygon::GetNumVertices() const
```

Возвращает результат Polygon.VertexCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает Polygon.VertexCount()
```

<a id="sym-901534"></a>

## FSVGPathPolygon::GetShouldBeDrawn

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 166 · function

```
bool FSVGPathPolygon::GetShouldBeDrawn() const
```

AST · строки 166–166

```
166 Возвращает bShouldBeDrawn
```

<a id="sym-901535"></a>

## FSVGPathPolygon::GetPolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 168 · function

```
const UE::Geometry::TPolygon2<double> & FSVGPathPolygon::GetPolygon() const
```

Границы Ctags · строки 168–168

```
168 Возвращает Polygon
```

<a id="sym-901536"></a>

## FSVGPathPolygon::ShouldBeDrawn

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 170 · function

```
bool FSVGPathPolygon::ShouldBeDrawn() const
```

AST · строки 170–170

```
170 Возвращает bShouldBeDrawn
```

<a id="sym-901537"></a>

## FSVGPathPolygon::SetVertices

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 172 · prototype

```
void FSVGPathPolygon::SetVertices(const TArray<FVector> & InVertices)
```

[Разбор связанной реализации](symbols-0902.md#sym-901215)

<a id="sym-901538"></a>

## FSVGPathPolygon::SetShouldBeDrawn

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 174 · function

```
void FSVGPathPolygon::SetShouldBeDrawn(bool bInShouldBeDrawn)
```

Выполняет присваивание bShouldBeDrawn из bInShouldBeDrawn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в bShouldBeDrawn значение bInShouldBeDrawn
```

<a id="sym-901539"></a>

## FSVGShape::FSVGShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 197 · function

```
FSVGShape::FSVGShape()
```

Передаёт управление SetDefaultValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает SetDefaultValues()
```

<a id="sym-901540"></a>

## FSVGShape::FSVGShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 202 · function

```
FSVGShape::FSVGShape(const FSVGStyle & InStyle,bool bInIsClosed,const FSVGGradient & InFillGradient=FSVGGradient (),const FSVGGradient & InStrokeGradient=FSVGGradient ())
```

AST · строки 202–211

```
206 Вызывает SetDefaultValues()
207 Записывает в Style значение InStyle
208 Записывает в bIsClosed значение bInIsClosed
209 Записывает в FillGradient значение InFillGradient
210 Записывает в StrokeGradient значение InStrokeGradient
```

<a id="sym-901541"></a>

## FSVGShape::IsVisible

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 213 · function

```
bool FSVGShape::IsVisible() const
```

Возвращает результат Style.IsVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает Style.IsVisible()
```

<a id="sym-901542"></a>

## FSVGShape::SetDefaultValues

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 215 · function

```
void FSVGShape::SetDefaultValues()
```

AST · строки 215–219

```
217 Записывает в bIsClosed значение false
218 Записывает в bShapesHaveBeenGenerated значение false
```

<a id="sym-901543"></a>

## FSVGShape::SetId

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 221 · function

```
void FSVGShape::SetId(const FString & InId)
```

Выполняет присваивание Id из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в Id значение InId
```

<a id="sym-901544"></a>

## FSVGShape::SetIsClosed

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 226 · function

```
void FSVGShape::SetIsClosed(bool bInIsClosed)
```

Выполняет присваивание bIsClosed из bInIsClosed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в bIsClosed значение bInIsClosed
```

<a id="sym-901545"></a>

## FSVGShape::GetStrokeColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 231 · function

```
FColor FSVGShape::GetStrokeColor() const
```

AST · строки 231–241

```
233 Если (StrokeGradient.IsValid())
235   Возвращает StrokeGradient.GetAverageColor()
237 Иначе
239   Возвращает Style.GetStrokeColor()
```

<a id="sym-901546"></a>

## FSVGShape::GetFillColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 243 · function

```
FColor FSVGShape::GetFillColor() const
```

AST · строки 243–253

```
245 Если (FillGradient.IsValid())
247   Возвращает FillGradient.GetAverageColor()
249 Иначе
251   Возвращает Style.GetFillColor()
```

<a id="sym-901547"></a>

## FSVGShape::HasStroke

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 255 · function

```
bool FSVGShape::HasStroke() const
```

Возвращает результат Style.HasStroke без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает Style.HasStroke()
```

<a id="sym-901548"></a>

## FSVGShape::HasFill

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 257 · function

```
bool FSVGShape::HasFill() const
```

Возвращает результат Style.HasFill без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает Style.HasFill()
```

<a id="sym-901549"></a>

## FSVGShape::IsClosed

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 259 · function

```
bool FSVGShape::IsClosed() const
```

AST · строки 259–259

```
259 Возвращает bIsClosed
```

<a id="sym-901550"></a>

## FSVGShape::PolygonsNum

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 261 · function

```
int32 FSVGShape::PolygonsNum() const
```

Возвращает результат Polygons.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает Polygons.Num()
```

<a id="sym-901551"></a>

## FSVGShape::IsClockwise

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 263 · function

```
bool FSVGShape::IsClockwise() const
```

AST · строки 263–263

```
263 Возвращает bIsClockwise
```

<a id="sym-901552"></a>

## FSVGShape::GetId

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 265 · function

```
const FString & FSVGShape::GetId() const
```

Границы Ctags · строки 265–265

```
265 Возвращает Id
```

<a id="sym-901553"></a>

## FSVGShape::GetPolygons

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 267 · function

```
const TArray<FSVGPathPolygon> & FSVGShape::GetPolygons() const
```

Границы Ctags · строки 267–267

```
267 Возвращает Polygons
```

<a id="sym-901554"></a>

## FSVGShape::GetStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 269 · function

```
const FSVGStyle & FSVGShape::GetStyle() const
```

Границы Ctags · строки 269–269

```
269 Возвращает Style
```

<a id="sym-901555"></a>

## FSVGShape::SetStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 271 · function

```
void FSVGShape::SetStyle(const FSVGStyle & InStyle)
```

Выполняет присваивание Style из InStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–274

```
273 Записывает в Style значение InStyle
```

<a id="sym-901556"></a>

## FSVGShape::AddPolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 276 · prototype

```
void FSVGShape::AddPolygon(const TArray<FVector> & InPoints)
```

[Разбор связанной реализации](symbols-0902.md#sym-901216)

<a id="sym-901557"></a>

## FSVGShape::ApplyFillRule

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Public/SVGTypes.h, строка 278 · prototype

```
void FSVGShape::ApplyFillRule()
```

[Разбор связанной реализации](symbols-0902.md#sym-901217)

<a id="sym-901558"></a>

## UAssetDefinition_SVGData::GetAssetDisplayName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.cpp, строка 11 · function

```
FText UAssetDefinition_SVGData::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SVGData", "SVG Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("SVGData", "SVG Data")
```

<a id="sym-901559"></a>

## UAssetDefinition_SVGData::GetAssetClass

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.cpp, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SVGData::GetAssetClass() const
```

Возвращает результат USVGData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает USVGData::StaticClass()
```

<a id="sym-901560"></a>

## UAssetDefinition_SVGData::GetAssetColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.cpp, строка 21 · function

```
FLinearColor UAssetDefinition_SVGData::GetAssetColor() const
```

Возвращает результат FColor с аргументами 25, 178, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FColor(25, 178, 255)
```

<a id="sym-901561"></a>

## UAssetDefinition_SVGData::GetAssetCategories

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.cpp, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SVGData::GetAssetCategories() const
```

AST · строки 26–30

```
28 Объявляет — static const TArray<FAssetCategoryPath> Categories = {EAssetCategoryPaths::Misc};
29 Возвращает Categories
```

<a id="sym-901562"></a>

## UAssetDefinition_SVGData::ExecuteReimportSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.cpp, строка 32 · function

```
void UAssetDefinition_SVGData::ExecuteReimportSVG(const FToolMenuContext & InContext)
```

AST · строки 32–46

```
34 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
36 Перебор — for (USVGData* const LoadedSVG : Context->LoadSelectedObjects<USVGData>())
38   Если (LoadedSVG)
40     Вызывает LoadedSVG->Reset()
42     Объявляет — constexpr bool bAskForNewFileIfMissing = true;
43     Вызывает FReimportManager::Instance()->Reimport(LoadedSVG, bAskForNewFileIfMissing)
```

<a id="sym-901563"></a>

## MenuExtension_SVGData::__anon084870e90102

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.cpp, строка 51 · function

```
MenuExtension_SVGData::__anon084870e90102
```

Лямбда AST · строки 51–77

```
51 Захват лямбды — []
52 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); { UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USVGData::StaticClass()); // The menu section to be customized with SVG Actions FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); { Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { // SVG Data Reimport Action { const TAttribute<FText> Label = LOCTEXT("SVG_Reimport", "Reimport"); const TAttribute<FText> ToolTip = LOCTEXT("SVG_ReimportTooltip", "Reimport SVG file"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SVGData::ExecuteReimportSVG); InSection.AddMenuEntry("ReimportSVG", Label, ToolTip, Icon, UIAction); } })); } } }))
```

<a id="sym-901564"></a>

## MenuExtension_SVGData::__anon084870e90102::__anon084870e90202

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.cpp, строка 53 · function

```
MenuExtension_SVGData::__anon084870e90102::__anon084870e90202()
```

Лямбда AST · строки 53–76

```
52 Захват лямбды — []
54 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
56 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USVGData::StaticClass());
59 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
61 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { // SVG Data Reimport Action { const TAttribute<FText> Label = LOCTEXT("SVG_Reimport", "Reimport"); const TAttribute<FText> ToolTip = LOCTEXT("SVG_ReimportTooltip", "Reimport SVG file"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SVGData::ExecuteReimportSVG); InSection.AddMenuEntry("ReimportSVG", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-901565"></a>

## MenuExtension_SVGData::__anon084870e90102::__anon084870e90202::__anon084870e90302

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.cpp, строка 62 · function

```
MenuExtension_SVGData::__anon084870e90102::__anon084870e90202::__anon084870e90302(FToolMenuSection& InSection)
```

Лямбда AST · строки 62–73

```
61 Захват лямбды — []
65 Объявляет — const TAttribute<FText> Label = LOCTEXT("SVG_Reimport", "Reimport");
66 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SVG_ReimportTooltip", "Reimport SVG file");
67 Объявляет — const FSlateIcon Icon = FSlateIcon();
69 Объявляет — FToolUIAction UIAction;
70 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SVGData::ExecuteReimportSVG)
71 Вызывает InSection.AddMenuEntry("ReimportSVG", Label, ToolTip, Icon, UIAction)
```

<a id="sym-901566"></a>

## UAssetDefinition_SVGData::ExecuteReimportSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.h, строка 17 · prototype

```
void UAssetDefinition_SVGData::ExecuteReimportSVG(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0902.md#sym-901562)

Комментарий исходника

```
Menu Extension statics
```

<a id="sym-901567"></a>

## UAssetDefinition_SVGData::GetAssetDisplayName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.h, строка 20 · prototype

```
FText UAssetDefinition_SVGData::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901558)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-901568"></a>

## UAssetDefinition_SVGData::GetAssetClass

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.h, строка 21 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_SVGData::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901559)

<a id="sym-901569"></a>

## UAssetDefinition_SVGData::GetAssetColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.h, строка 22 · prototype

```
FLinearColor UAssetDefinition_SVGData::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901560)

<a id="sym-901570"></a>

## UAssetDefinition_SVGData::GetAssetCategories

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/AssetDefinition_SVGData.h, строка 23 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SVGData::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901561)

<a id="sym-901571"></a>

## FJoinedSVGDynamicMeshComponentCustomization::~FJoinedSVGDynamicMeshComponentCustomization

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.cpp, строка 11 · function

```
FJoinedSVGDynamicMeshComponentCustomization::~FJoinedSVGDynamicMeshComponentCustomization()
```

Передаёт управление DetailLayoutBuilderWeak.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает DetailLayoutBuilderWeak.Reset()
```

<a id="sym-901572"></a>

## FJoinedSVGDynamicMeshComponentCustomization::CustomizeDetails

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.cpp, строка 16 · function

```
void FJoinedSVGDynamicMeshComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 16–60

```
19 Объявляет — IDetailCategoryBuilder& SVGCategory = InDetailBuilder.EditCategory(TEXT("SVG"), FText::GetEmpty(), ECategoryPriority::TypeSpecific);
21 Объявляет — const FName ColoringPropertyName = GET_MEMBER_NAME_CHECKED(UJoinedSVGDynamicMeshComponent, Coloring);
22 Объявляет — const FName ShapeColorPropertyName = GET_MEMBER_NAME_CHECKED(FSVGShapeParameters, Color);
23 Объявляет — const FName SVGLitPropertyName = GET_MEMBER_NAME_CHECKED(UJoinedSVGDynamicMeshComponent, bSVGIsUnlit);
24 Объявляет — const FName ShapeParametersListPropertyName = GET_MEMBER_NAME_CHECKED(UJoinedSVGDynamicMeshComponent, ShapeParametersList);
26 Объявляет — const TSharedRef<IPropertyHandle> ColoringProperty = InDetailBuilder.GetProperty(ColoringPropertyName);
27 Объявляет — uint8 MeshColoringInt;
28 Вызывает ColoringProperty->GetValue(MeshColoringInt)
30 Объявляет — const FSimpleDelegate MeshColoringChangedDelegate = FSimpleDelegate::CreateSP(this, &FJoinedSVGDynamicMeshComponentCustomization::OnMeshColoringChanged);
31 Вызывает ColoringProperty->SetOnPropertyValueChanged(MeshColoringChangedDelegate)
34 Вызывает InDetailBuilder.HideProperty(ShapeParametersListPropertyName)
35 Вызывает InDetailBuilder.HideProperty(ColoringPropertyName)
36 Вызывает InDetailBuilder.HideProperty(SVGLitPropertyName)
38 Вызывает SVGCategory.AddProperty(ColoringPropertyName)
39 Вызывает SVGCategory.AddProperty(SVGLitPropertyName)
41 Объявляет — const EJoinedSVGMeshColoring MeshColoring = static_cast<EJoinedSVGMeshColoring>(MeshColoringInt);
42 Если (MeshColoring == EJoinedSVGMeshColoring::SingleColor)
44   Завершает вызов без значения
47 Объявляет — const TSharedRef<IPropertyHandle> ShapeParametersListProperty = InDetailBuilder.GetProperty(ShapeParametersListPropertyName);
48 Объявляет — const TSharedPtr<IPropertyHandleSet> ParametersListSetProperty = ShapeParametersListProperty->AsSet();
50 Объявляет — uint32 NumElements;
51 Вызывает ParametersListSetProperty->GetNumElements(NumElements)
53 Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElements; ElementIndex++)
55   Объявляет — const TSharedRef<IPropertyHandle> ShapeParametersProperty = ParametersListSetProperty->GetElement(ElementIndex);
56   Объявляет — const TSharedPtr<IPropertyHandle> ShapeColorProperty = ShapeParametersProperty->GetChildHandle(ShapeColorPropertyName);
58   Вызывает SVGCategory.AddProperty(ShapeColorProperty)
```

<a id="sym-901573"></a>

## FJoinedSVGDynamicMeshComponentCustomization::CustomizeDetails

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.cpp, строка 62 · function

```
void FJoinedSVGDynamicMeshComponentCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 62–66

```
64 Записывает в DetailLayoutBuilderWeak значение InDetailBuilder
65 Вызывает FJoinedSVGDynamicMeshComponentCustomization::CustomizeDetails(*InDetailBuilder)
```

<a id="sym-901574"></a>

## FJoinedSVGDynamicMeshComponentCustomization::OnMeshColoringChanged

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.cpp, строка 68 · function

```
void FJoinedSVGDynamicMeshComponentCustomization::OnMeshColoringChanged() const
```

AST · строки 68–77

```
70 Если (DetailLayoutBuilderWeak.IsValid())
72   Если (IDetailLayoutBuilder* DetailLayoutBuilder = DetailLayoutBuilderWeak.Pin().Get())
74     Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-901575"></a>

## FSVGShapeParametersColorDetails::MakeInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.cpp, строка 79 · function

```
TSharedRef<IPropertyTypeCustomization> FSVGShapeParametersColorDetails::MakeInstance()
```

AST · строки 79–82

```
81 Возвращает MakeShared<FSVGShapeParametersColorDetails>()
```

<a id="sym-901576"></a>

## FSVGShapeParametersColorDetails::CustomizeHeader

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.cpp, строка 84 · function

```
void FSVGShapeParametersColorDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 84–104

```
86 Вызывает FColorStructCustomization::CustomizeHeader(InStructPropertyHandle, InHeaderRow, InStructCustomizationUtils)
88 Если (const TSharedPtr<IPropertyHandle>& ShapeParametersHandle = InStructPropertyHandle->GetParentHandle())
90   Если (const TSharedPtr<IPropertyHandle> ShapeNameHandle = ShapeParametersHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSVGShapeParameters, ShapeName)))
92     Объявляет — FString ShapeName;
93     Вызывает ShapeNameHandle->GetValue(ShapeName)
95     Операция — InHeaderRow .NameContent() .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(FText::FromString(ShapeName)) ]
```

<a id="sym-901577"></a>

## FJoinedSVGDynamicMeshComponentCustomization::MakeInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.h, строка 17 · function

```
TSharedRef<IDetailCustomization> FJoinedSVGDynamicMeshComponentCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FJoinedSVGDynamicMeshComponentCustomization>()
```

<a id="sym-901578"></a>

## FJoinedSVGDynamicMeshComponentCustomization::~FJoinedSVGDynamicMeshComponentCustomization

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.h, строка 23 · prototype

```
FJoinedSVGDynamicMeshComponentCustomization::~FJoinedSVGDynamicMeshComponentCustomization()
```

[Разбор связанной реализации](symbols-0902.md#sym-901571)

<a id="sym-901579"></a>

## FJoinedSVGDynamicMeshComponentCustomization::CustomizeDetails

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.h, строка 26 · prototype

```
void FJoinedSVGDynamicMeshComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0902.md#sym-901572)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-901580"></a>

## FJoinedSVGDynamicMeshComponentCustomization::CustomizeDetails

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.h, строка 27 · prototype

```
void FJoinedSVGDynamicMeshComponentCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0902.md#sym-901573)

<a id="sym-901581"></a>

## FJoinedSVGDynamicMeshComponentCustomization::OnMeshColoringChanged

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.h, строка 31 · prototype

```
void FJoinedSVGDynamicMeshComponentCustomization::OnMeshColoringChanged() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901574)

<a id="sym-901582"></a>

## FSVGShapeParametersColorPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.h, строка 42 · function

```
bool FSVGShapeParametersColorPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 42–57

```
44 Объявляет — static const TArray<FName> PropertyMetaTags = { TEXT("SVGShapeParamColor") };
48 Перебор — for (const FName& MetaTag : PropertyMetaTags)
50   Если (InPropertyHandle.HasMetaData(MetaTag))
52     Возвращает true
56 Возвращает false
```

<a id="sym-901583"></a>

## FSVGShapeParametersColorDetails::MakeInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.h, строка 68 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSVGShapeParametersColorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0902.md#sym-901575)

<a id="sym-901584"></a>

## FSVGShapeParametersColorDetails::CustomizeHeader

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/JoinedSVGDynamicMeshComponentCustomization.h, строка 71 · prototype

```
void FSVGShapeParametersColorDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0902.md#sym-901576)

Комментарий исходника

```
~Begin IPropertyTypeCustomization
```

<a id="sym-901585"></a>

## FSVGCategoryTypeCustomization::CustomizeDetails

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/SVGCategoryTypeCustomization.cpp, строка 6 · function

```
void FSVGCategoryTypeCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 6–10

```
9 Вызывает InDetailBuilder.EditCategory(TEXT("SVG"), FText::GetEmpty(), ECategoryPriority::TypeSpecific)
```

<a id="sym-901586"></a>

## FSVGCategoryTypeCustomization::MakeInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/SVGCategoryTypeCustomization.h, строка 10 · function

```
TSharedRef<IDetailCustomization> FSVGCategoryTypeCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FSVGCategoryTypeCustomization>()
```

<a id="sym-901587"></a>

## FSVGCategoryTypeCustomization::CustomizeDetails

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/SVGCategoryTypeCustomization.h, строка 16 · prototype

```
void FSVGCategoryTypeCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0902.md#sym-901585)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-901588"></a>

## FSVGShapeParametersDetails::MakeInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/SVGShapeParametersDetails.cpp, строка 9 · function

```
TSharedRef<IPropertyTypeCustomization> FSVGShapeParametersDetails::MakeInstance()
```

AST · строки 9–12

```
11 Возвращает MakeShared<FSVGShapeParametersDetails>()
```

<a id="sym-901589"></a>

## FSVGShapeParametersDetails::CustomizeHeader

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/SVGShapeParametersDetails.cpp, строка 14 · function

```
void FSVGShapeParametersDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 14–30

```
16 Объявляет — const TSharedPtr<IPropertyHandle>& NamePropertyHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSVGShapeParameters, ShapeName));
18 Операция — InHeaderRow .NameContent() .HAlign(HAlign_Fill) [ NamePropertyHandle->CreatePropertyValueWidget() ] .ValueContent() .HAlign(HAlign_Left) [ // Assign the value content in CustomizeChildren, so we can use StructBuilder to easily create the Color Widget SAssignNew(HeaderValueContentBox, SBox) ]
```

<a id="sym-901590"></a>

## FSVGShapeParametersDetails::CustomizeChildren

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/SVGShapeParametersDetails.cpp, строка 32 · function

```
void FSVGShapeParametersDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 32–43

```
34 Объявляет — const TSharedPtr<IPropertyHandle>& ColorPropertyHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSVGShapeParameters, Color));
36 Если (HeaderValueContentBox)
38   Вызывает HeaderValueContentBox->SetContent ( InStructBuilder.GenerateStructValueWidget(ColorPropertyHandle.ToSharedRef()) )
```

<a id="sym-901591"></a>

## FSVGShapeParametersDetails::MakeInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/SVGShapeParametersDetails.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSVGShapeParametersDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0902.md#sym-901588)

<a id="sym-901592"></a>

## FSVGShapeParametersDetails::CustomizeHeader

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/SVGShapeParametersDetails.h, строка 15 · prototype

```
void FSVGShapeParametersDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0902.md#sym-901589)

Комментарий исходника

```
~Begin IPropertyTypeCustomization
```

<a id="sym-901593"></a>

## FSVGShapeParametersDetails::CustomizeChildren

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Customizations/SVGShapeParametersDetails.h, строка 16 · prototype

```
void FSVGShapeParametersDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0902.md#sym-901590)

<a id="sym-901594"></a>

## USVGActorFactory::USVGActorFactory

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGActorFactory.cpp, строка 10 · function

```
USVGActorFactory::USVGActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в NewActorClass значение ASVGActor::StaticClass()
```

<a id="sym-901595"></a>

## USVGActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGActorFactory.cpp, строка 16 · function

```
bool USVGActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 16–19

```
18 Возвращает (AssetData.IsValid() && AssetData.IsInstanceOf(USVGData::StaticClass()))
```

<a id="sym-901596"></a>

## USVGActorFactory::GetDefaultActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGActorFactory.cpp, строка 21 · function

```
AActor * USVGActorFactory::GetDefaultActor(const FAssetData & AssetData)
```

AST · строки 21–24

```
23 Возвращает NewActorClass->GetDefaultObject<ASVGActor>()
```

<a id="sym-901597"></a>

## USVGActorFactory::SpawnActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGActorFactory.cpp, строка 26 · function

```
AActor * USVGActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 26–47

```
28 Объявляет — ASVGActor* SVGActor;
30 Объявляет — FSVGActorInitGuard InitGuard;
31 Записывает в SVGActor значение Cast<ASVGActor>(Super::SpawnActor(InAsset, InLevel, InTransform, InSpawnParams))
34 Записывает в SVGActor->SVGData значение Cast<USVGData>(InAsset)
36 Если (InSpawnParams.bTemporaryEditorActor)
38   Записывает в SVGActor->RenderMode значение ESVGRenderMode::Texture2D
40 Иначе
42   Записывает в SVGActor->RenderMode значение ESVGRenderMode::DynamicMesh3D
45 Вызывает SVGActor->Initialize()
46 Возвращает SVGActor
```

<a id="sym-901598"></a>

## USVGActorFactory::PostPlaceAsset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGActorFactory.cpp, строка 49 · function

```
void USVGActorFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InHandle,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

AST · строки 49–61

```
51 Вызывает Super::PostPlaceAsset(InHandle, InPlacementInfo, InPlacementOptions)
53 Если (!InPlacementOptions.bIsCreatingPreviewElements && FEngineAnalytics::IsAvailable())
55   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
56   Вызывает Attributes.Reserve(2)
57   Вызывает Attributes.Emplace(TEXT("ToolClass"), GetNameSafe(GetClass()))
58   Вызывает Attributes.Emplace(TEXT("ActorClass"), GetNameSafe(NewActorClass))
59   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MotionDesign.PlaceActor"), Attributes)
```

<a id="sym-901599"></a>

## USVGFactory::USVGFactory

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGFactory.cpp, строка 18 · function

```
USVGFactory::USVGFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–26

```
18 Инициализирует — : Super(ObjectInitializer)
20 Вызывает Formats.Add(TEXT("svg;SVG Data"))
21 Записывает в SupportedClass значение USVGData::StaticClass()
22 Записывает в bCreateNew значение false
23 Записывает в bEditAfterNew значение false
24 Записывает в bEditorImport значение true
25 Записывает в bText значение true
```

<a id="sym-901600"></a>

## USVGFactory::FactoryCreateNew

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGFactory.cpp, строка 28 · function

```
UObject * USVGFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 28–32

```
30 Объявляет — USVGData* NewObjectAsset = NewObject<USVGData>(InParent, InClass, InName, InFlags | RF_Transactional);
31 Возвращает NewObjectAsset
```

<a id="sym-901601"></a>

## USVGFactory::FactoryCreateText

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGFactory.cpp, строка 34 · function

```
UObject * USVGFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,const TCHAR * InType,const TCHAR * & InBuffer,const TCHAR * InBufferEnd,FFeedbackContext * InWarn)
```

AST · строки 34–51

```
36 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, InType)
39 Если (InClass != USVGData::StaticClass() || FCString::Stricmp(InType, TEXT("svg")) != 0)
41   Возвращает nullptr
44 Если (USVGData* SVGData = FSVGImporterEditorUtils::CreateSVGDataFromTextBuffer(InBuffer, InParent, InName, InFlags, CurrentFilename))
46   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, SVGData)
47   Возвращает SVGData
50 Возвращает nullptr
```

<a id="sym-901602"></a>

## USVGFactory::FactoryCanImport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGFactory.cpp, строка 53 · function

```
bool USVGFactory::FactoryCanImport(const FString & InFilename)
```

AST · строки 53–56

```
55 Возвращает FPaths::GetExtension(InFilename).Equals(TEXT("svg"))
```

<a id="sym-901603"></a>

## USVGFactory::FactoryCreateNew

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGFactory.h, строка 15 · prototype

```
UObject * USVGFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0902.md#sym-901600)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-901604"></a>

## USVGFactory::FactoryCanImport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGFactory.h, строка 16 · prototype

```
bool USVGFactory::FactoryCanImport(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0902.md#sym-901602)

<a id="sym-901605"></a>

## USVGFactory::USVGFactory

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGFactory.h, строка 20 · prototype

```
USVGFactory::USVGFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0902.md#sym-901599)

<a id="sym-901606"></a>

## USVGFactory::FactoryCreateText

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGFactory.h, строка 23 · prototype

```
UObject * USVGFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,const TCHAR * InType,const TCHAR * & InBuffer,const TCHAR * InBufferEnd,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0902.md#sym-901601)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-901607"></a>

## USVGReimportFactory::CanReimport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGReimportFactory.cpp, строка 9 · function

```
bool USVGReimportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 9–17

```
11 Если (const USVGData* ObjectAsset = Cast<USVGData>(Obj))
13   Вызывает OutFilenames.Add(UAssetImportData::ResolveImportFilename(ObjectAsset->SourceFilePath, ObjectAsset->GetOutermost()))
14   Возвращает true
16 Возвращает false
```

<a id="sym-901608"></a>

## USVGReimportFactory::SetReimportPaths

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGReimportFactory.cpp, строка 19 · function

```
void USVGReimportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 19–26

```
21 Объявляет — USVGData* ObjectAsset = Cast<USVGData>(Obj);
22 Если (ObjectAsset && ensure(NewReimportPaths.Num() == 1))
24   Записывает в ObjectAsset->SourceFilePath значение UAssetImportData::SanitizeImportFilename(NewReimportPaths[0], ObjectAsset->GetOutermost())
```

<a id="sym-901609"></a>

## USVGReimportFactory::Reimport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGReimportFactory.cpp, строка 28 · function

```
EReimportResult::Type USVGReimportFactory::Reimport(UObject * Obj)
```

AST · строки 28–61

```
30 Объявляет — USVGData* SVGDataAsset = Cast<USVGData>(Obj);
31 Если (!SVGDataAsset)
33   Возвращает EReimportResult::Failed
36 Объявляет — const FString Filename = UAssetImportData::ResolveImportFilename(SVGDataAsset->SourceFilePath, SVGDataAsset->GetOutermost());
37 Если (!FPaths::GetExtension(Filename).Equals(TEXT("svg")))
39   Возвращает EReimportResult::Failed
42 Записывает в CurrentFilename значение Filename
43 Объявляет — FString SVGBufferData;
44 Если (FFileHelper::LoadFileToString(SVGBufferData, *CurrentFilename))
46   Объявляет — const TCHAR* Ptr = *SVGBufferData;
47   Вызывает SVGDataAsset->Modify()
49   Вызывает SVGDataAsset->MarkPackageDirty()
51   Объявляет — const bool bRefreshSuccess = FSVGImporterEditorUtils::RefreshSVGDataFromTextBuffer(SVGDataAsset, Ptr);
52   Если (bRefreshSuccess)
55     Записывает в SVGDataAsset->SourceFilePath значение UAssetImportData::SanitizeImportFilename(CurrentFilename, SVGDataAsset->GetOutermost())
56     Возвращает EReimportResult::Succeeded
60 Возвращает EReimportResult::Failed
```

<a id="sym-901610"></a>

## USVGReimportFactory::CanReimport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGReimportFactory.h, строка 15 · prototype

```
bool USVGReimportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0902.md#sym-901607)

Комментарий исходника

```
Begin FReimportHandler interface
```

<a id="sym-901611"></a>

## USVGReimportFactory::SetReimportPaths

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGReimportFactory.h, строка 16 · prototype

```
void USVGReimportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0902.md#sym-901608)

<a id="sym-901612"></a>

## USVGReimportFactory::Reimport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Factories/SVGReimportFactory.h, строка 17 · prototype

```
EReimportResult::Type USVGReimportFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0902.md#sym-901609)

<a id="sym-901613"></a>

## FSVGActorContextMenu::AddSVGActorMenuEntries

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.cpp, строка 13 · function

```
void FSVGActorContextMenu::AddSVGActorMenuEntries(UToolMenu * InToolMenu,const TSet<TWeakObjectPtr<AActor>> & InSelectedActors)
```

AST · строки 13–57

```
15 Если (!CanAddSVGMenuEntries(InSelectedActors))
17   Завершает вызов без значения
20 Объявляет — FToolMenuSection& MenuSection = InToolMenu->FindOrAddSection(ISVGImporterEditorModule::Get().GetSVGImporterMenuCategoryName(), LOCTEXT("SVGActorActionsMenuHeading", "SVG Importer"));
22 Вызывает MenuSection.AddMenuEntry( TEXT("SVGActor_SplitSVGActor"), LOCTEXT("SplitSVGActorMenuEntry", "Split SVG Actor"), LOCTEXT("SplitSVGActorMenuEntryTooltip", "Split the SVG Actor, distributing its shapes over multiple Shape Actors, one per shape. A main attachment Actor will be created to organize the Shape Actors."), FSlateIcon(ISVGImporterEditorModule::Get().GetStyleName(), "ClassIcon.SVGActor"), FUIAction( FExecuteAction::CreateStatic(&FSVGActorContextMenu::ExecuteSplitAction, InSelectedActors), FCanExecuteAction::CreateStatic(&FSVGActorContextMenu::CanExecuteSVGActorAction, InSelectedActors), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FSVGActorContextMenu::CanExecuteSVGActorAction, InSelectedActors)) )
34 Вызывает MenuSection.AddMenuEntry( TEXT("SVGActor_ConsolidateSVGActor"), LOCTEXT("ConsolidateSVGActorMenuEntry", "Consolidate SVG Actor(s)"), LOCTEXT("ConsolidateSVGActorMenuEntryTooltip", "Consolidates the SVG or SVG Shape Parents Actor(s) onto a single actor with a single Dynamic Mesh Component."), FSlateIcon(ISVGImporterEditorModule::Get().GetStyleName(), "ClassIcon.SVGActor"), FUIAction( FExecuteAction::CreateStatic(&FSVGActorContextMenu::ExecuteConsolidateAction, InSelectedActors), FCanExecuteAction::CreateStatic(&FSVGActorContextMenu::CanExecuteConsolidateAction, InSelectedActors), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FSVGActorContextMenu::CanExecuteConsolidateAction, InSelectedActors)) )
46 Вызывает MenuSection.AddMenuEntry( TEXT("SVGActor_JoinSVGShapes"), LOCTEXT("JoinSVGShapesMenuEntry", "Join SVG Shapes"), LOCTEXT("JoinSVGShapesMenuEntryTooltip", "Join SVG dynamic meshes onto one, generating a new dedicated actor."), FSlateIcon(ISVGImporterEditorModule::Get().GetStyleName(), "ClassIcon.SVGActor"), FUIAction( FExecuteAction::CreateStatic(&FSVGActorContextMenu::ExecuteJoinAction, InSelectedActors), FCanExecuteAction::CreateStatic(&FSVGActorContextMenu::CanExecuteJoinAction, InSelectedActors), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FSVGActorContextMenu::CanExecuteJoinAction, InSelectedActors)) )
```

<a id="sym-901614"></a>

## FSVGActorContextMenu::ExecuteSplitAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.cpp, строка 59 · function

```
void FSVGActorContextMenu::ExecuteSplitAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

AST · строки 59–71

```
61 Перебор — for (const TWeakObjectPtr<AActor> Actor : InActors)
63   Если (Actor.IsValid())
65     Если (ASVGActor* SVGActor = Cast<ASVGActor>(Actor.Get()))
67       Вызывает FSVGImporterUtils::SplitSVGActor(SVGActor)
```

<a id="sym-901615"></a>

## FSVGActorContextMenu::CanExecuteSVGActorAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.cpp, строка 73 · function

```
bool FSVGActorContextMenu::CanExecuteSVGActorAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

AST · строки 73–87

```
75 Перебор — for (const TWeakObjectPtr<AActor> Actor : InActors)
77   Если (Actor.IsValid())
79     Если (!Actor->IsA<ASVGActor>())
81       Возвращает false
86 Возвращает true
```

<a id="sym-901616"></a>

## FSVGActorContextMenu::ExecuteJoinAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.cpp, строка 89 · function

```
void FSVGActorContextMenu::ExecuteJoinAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

AST · строки 89–105

```
91 Объявляет — TArray<ASVGDynamicMeshesContainerActor*> ShapesActors;
93 Перебор — for (const TWeakObjectPtr<AActor> Actor : InActors)
95   Если (Actor.IsValid())
97     Если (ASVGDynamicMeshesContainerActor* ShapesActor = Cast<ASVGDynamicMeshesContainerActor>(Actor))
99       Вызывает ShapesActors.Add(ShapesActor)
104 Вызывает FSVGImporterUtils::JoinSVGDynamicMeshOwners(ShapesActors)
```

<a id="sym-901617"></a>

## FSVGActorContextMenu::CanExecuteJoinAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.cpp, строка 107 · function

```
bool FSVGActorContextMenu::CanExecuteJoinAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

AST · строки 107–127

```
110 Если (InActors.Num() < 2)
112   Возвращает false
115 Перебор — for (const TWeakObjectPtr<AActor> Actor : InActors)
117   Если (Actor.IsValid())
119     Если (!Actor->IsA<ASVGDynamicMeshesContainerActor>())
121       Возвращает false
126 Возвращает true
```

<a id="sym-901618"></a>

## FSVGActorContextMenu::CanAddSVGMenuEntries

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.cpp, строка 129 · function

```
bool FSVGActorContextMenu::CanAddSVGMenuEntries(const TSet<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 129–137

```
131 Если (InActors.IsEmpty())
133   Возвращает false
136 Возвращает CanExecuteJoinAction(InActors) || CanExecuteConsolidateAction(InActors)
```

<a id="sym-901619"></a>

## FSVGActorContextMenu::ExecuteConsolidateAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.cpp, строка 139 · function

```
void FSVGActorContextMenu::ExecuteConsolidateAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

AST · строки 139–155

```
141 Перебор — for (const TWeakObjectPtr<AActor> Actor : InActors)
143   Если (Actor.IsValid())
145     Если (ASVGActor* SVGActor = Cast<ASVGActor>(Actor.Get()))
147       Вызывает FSVGImporterUtils::ConsolidateSVGActor(SVGActor)
149     Иначе
149       Если (ASVGShapesParentActor* SVGShapesParentActor = Cast<ASVGShapesParentActor>(Actor.Get()))
151         Вызывает FSVGImporterUtils::JoinSVGDynamicMeshOwners({ SVGShapesParentActor })
```

<a id="sym-901620"></a>

## FSVGActorContextMenu::CanExecuteConsolidateAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.cpp, строка 157 · function

```
bool FSVGActorContextMenu::CanExecuteConsolidateAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

AST · строки 157–176

```
159 Если (CanExecuteSVGActorAction(InActors))
161   Возвращает true
164 Перебор — for (const TWeakObjectPtr<AActor> Actor : InActors)
166   Если (Actor.IsValid())
168     Если (!Actor->IsA<ASVGShapesParentActor>())
170       Возвращает false
175 Возвращает true
```

<a id="sym-901621"></a>

## FSVGActorContextMenu::AddSVGActorMenuEntries

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.h, строка 15 · prototype

```
void FSVGActorContextMenu::AddSVGActorMenuEntries(UToolMenu * InToolMenu,const TSet<TWeakObjectPtr<AActor>> & InSelectedActors)
```

[Разбор связанной реализации](symbols-0902.md#sym-901613)

<a id="sym-901622"></a>

## FSVGActorContextMenu::CanAddSVGMenuEntries

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.h, строка 18 · prototype

```
bool FSVGActorContextMenu::CanAddSVGMenuEntries(const TSet<TWeakObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-0902.md#sym-901618)

<a id="sym-901623"></a>

## FSVGActorContextMenu::CanExecuteSVGActorAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.h, строка 20 · prototype

```
bool FSVGActorContextMenu::CanExecuteSVGActorAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0902.md#sym-901615)

<a id="sym-901624"></a>

## FSVGActorContextMenu::ExecuteSplitAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.h, строка 21 · prototype

```
void FSVGActorContextMenu::ExecuteSplitAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0902.md#sym-901614)

<a id="sym-901625"></a>

## FSVGActorContextMenu::ExecuteConsolidateAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.h, строка 23 · prototype

```
void FSVGActorContextMenu::ExecuteConsolidateAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0902.md#sym-901619)

<a id="sym-901626"></a>

## FSVGActorContextMenu::CanExecuteConsolidateAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.h, строка 24 · prototype

```
bool FSVGActorContextMenu::CanExecuteConsolidateAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0902.md#sym-901620)

<a id="sym-901627"></a>

## FSVGActorContextMenu::ExecuteJoinAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.h, строка 26 · prototype

```
void FSVGActorContextMenu::ExecuteJoinAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0902.md#sym-901616)

<a id="sym-901628"></a>

## FSVGActorContextMenu::CanExecuteJoinAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorContextMenu.h, строка 27 · prototype

```
bool FSVGActorContextMenu::CanExecuteJoinAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0902.md#sym-901617)

<a id="sym-901629"></a>

## HSVGActorExtrudeHitProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 17 · prototype

```
HSVGActorExtrudeHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-901630"></a>

## HSVGActorExtrudeHitProxy::HSVGActorExtrudeHitProxy

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 19 · function

```
HSVGActorExtrudeHitProxy::HSVGActorExtrudeHitProxy(const UActorComponent * InComponent,ASVGActor * InSVGActor)
```

AST · строки 19–22

```
20 Инициализирует — : HComponentVisProxy(InComponent, HPP_Wireframe) , SVGActorWeak(InSVGActor)
22 Пустое тело функции.
```

<a id="sym-901631"></a>

## IMPLEMENT_HIT_PROXY

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 27 · function

```
IMPLEMENT_HIT_PROXY(HSVGActorExtrudeHitProxy,HComponentVisProxy)
```

Границы Ctags · строки 27–33

```
31 Записывает в bIsExtruding значение false
32 Вызывает UpdateMinMaxExtrudeValues()
```

<a id="sym-901632"></a>

## FSVGActorEditorComponentVisualizer::DrawVisualization

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 35 · function

```
void FSVGActorEditorComponentVisualizer::DrawVisualization(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI)
```

AST · строки 35–70

```
37 Объявляет — constexpr static float ExtrudeHandleSize = 10.0f;
39 Объявляет — const USVGActorEditorComponent* SVGActorEditorComponent = Cast<USVGActorEditorComponent>(InComponent);
40 Если (!SVGActorEditorComponent)
42   Вызывает InPDI->SetHitProxy(nullptr)
43   Вызывает EndEditing()
44   Завершает вызов без значения
47 Если (ASVGActor* SVGActor = Cast<ASVGActor>(SVGActorEditorComponent->GetSVGActor()))
49   Если (SVGActor->ExtrudeType == ESVGExtrudeType::None || SVGActor->RenderMode == ESVGRenderMode::Texture2D)
51     Вызывает EndEditing()
53   Иначе
55     Записывает в SVGActorWeak значение SVGActor
56     Записывает в SVGEditorComponentWeak значение SVGActor->GetSVGEditorComponent()
58     Если (SVGEditorComponentWeak.IsValid())
60       Объявляет — const FVector ProxyHandleLocation = GetExtrudeWidgetLocation();
61       Объявляет — const FVector LineStartLocation = GetExtrudeSurfaceLocation();
62       Вызывает InPDI->DrawLine(LineStartLocation, ProxyHandleLocation, FLinearColor::White, SDPG_Foreground)
64       Вызывает InPDI->SetHitProxy(new HSVGActorExtrudeHitProxy(SVGActorEditorComponent, SVGActor))
65       Вызывает InPDI->DrawPoint(ProxyHandleLocation, FLinearColor::White, ExtrudeHandleSize, SDPG_Foreground)
66       Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-901633"></a>

## FSVGActorEditorComponentVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 72 · function

```
bool FSVGActorEditorComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

AST · строки 72–101

```
74 Вызывает EndEditing()
76 Если (InClick.GetKey() == EKeys::LeftMouseButton && InVisProxy)
78   Если (InVisProxy->IsA(HSVGActorExtrudeHitProxy::StaticGetType()))
80     Если (const HSVGActorExtrudeHitProxy* const ExtrudeProxy = static_cast<HSVGActorExtrudeHitProxy*>(InVisProxy))
82       Если (ASVGActor* SVGActor = ExtrudeProxy->SVGActorWeak.Get())
84         Если (GEditor)
86           Вызывает GEditor->SelectActor(SVGActor, true, false)
89         Записывает в bIsExtruding значение true
90         Записывает в SVGActorWeak значение SVGActor
91         Записывает в SVGEditorComponentWeak значение Cast<USVGActorEditorComponent>(const_cast<UActorComponent*>(ExtrudeProxy->Component.Get()))
92         Вызывает InViewportClient->SetWidgetMode(UE::Widget::WM_None)
94         Возвращает true
100 Возвращает false
```

<a id="sym-901634"></a>

## FSVGActorEditorComponentVisualizer::GetWidgetLocation

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 103 · function

```
bool FSVGActorEditorComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

AST · строки 103–115

```
105 Если (bIsExtruding)
107   Если (SVGActorWeak.IsValid())
109     Записывает в OutLocation значение GetExtrudeWidgetLocation()
110     Возвращает true
114 Возвращает false
```

<a id="sym-901635"></a>

## FSVGActorEditorComponentVisualizer::HandleInputDelta

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 117 · function

```
bool FSVGActorEditorComponentVisualizer::HandleInputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDeltaTranslate,FRotator & InDeltaRotate,FVector & InDeltaScale)
```

AST · строки 117–148

```
119 Если (!GetEditedComponent() || !GetEditedComponent()->GetOwner())
121   Вызывает EndEditing()
122   Возвращает false
125 Если (!InDeltaTranslate.IsZero())
127   Если (bIsExtruding)
129     Если (ASVGActor* SVGActor = SVGActorWeak.Get())
131       Вызывает SVGActor->Modify()
133       Объявляет — float FillsExtrudeDepth = SVGActor->GetFillsExtrude() - (InDeltaTranslate.X / SVGActor->GetScale());
134       Записывает в FillsExtrudeDepth значение FMath::Clamp(FillsExtrudeDepth, FillsExtrudeMin, FillsExtrudeMax)
135       Вызывает SVGActor->SetFillsExtrudeInteractive(FillsExtrudeDepth)
137       Объявляет — float StrokesExtrudeDepth = SVGActor->GetStrokesExtrude() - (InDeltaTranslate.X / SVGActor->GetScale());
138       Записывает в StrokesExtrudeDepth значение FMath::Clamp(StrokesExtrudeDepth, StrokesExtrudeMin, StrokesExtrudeMax)
139       Вызывает SVGActor->SetStrokesExtrudeInteractive(StrokesExtrudeDepth)
141       Возвращает true
146 Вызывает EndEditing()
147 Возвращает false
```

<a id="sym-901636"></a>

## FSVGActorEditorComponentVisualizer::EndEditing

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 150 · function

```
void FSVGActorEditorComponentVisualizer::EndEditing()
```

Выполняет присваивание bIsExtruding из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в bIsExtruding значение false
```

<a id="sym-901637"></a>

## FSVGActorEditorComponentVisualizer::TrackingStopped

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 155 · function

```
void FSVGActorEditorComponentVisualizer::TrackingStopped(FEditorViewportClient * InViewportClient,bool bInDidMove)
```

AST · строки 155–174

```
157 Если (!bIsExtruding)
159   Завершает вызов без значения
162 Если (ASVGActor* SVGActor = SVGActorWeak.Get())
164   Вызывает SVGActor->Modify()
166   Объявляет — const float ExtrudeDepth = FMath::Clamp(SVGActor->GetFillsExtrude(), FillsExtrudeMin, FillsExtrudeMax);
167   Вызывает SVGActor->SetFillsExtrude(ExtrudeDepth)
169   Объявляет — const float StrokesExtrudeDepth = FMath::Clamp(SVGActor->GetStrokesExtrude(), StrokesExtrudeMin, StrokesExtrudeMax);
170   Вызывает SVGActor->SetStrokesExtrude(StrokesExtrudeDepth)
173 Вызывает FComponentVisualizer::TrackingStopped(InViewportClient, bInDidMove)
```

<a id="sym-901638"></a>

## FSVGActorEditorComponentVisualizer::GetEditedComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 176 · function

```
UActorComponent * FSVGActorEditorComponentVisualizer::GetEditedComponent() const
```

Возвращает результат SVGEditorComponentWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает SVGEditorComponentWeak.Get()
```

<a id="sym-901639"></a>

## FSVGActorEditorComponentVisualizer::GetExtrudeSurfaceLocation

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 181 · function

```
FVector FSVGActorEditorComponentVisualizer::GetExtrudeSurfaceLocation() const
```

AST · строки 181–198

```
183 Если (const ASVGActor* SVGActor = SVGActorWeak.Get())
185   Объявляет — float ExtrudeDepth = FMath::Max(SVGActor->GetFillsExtrude(), SVGActor->GetStrokesExtrude());
187   Если (SVGActor->ExtrudeType == ESVGExtrudeType::FrontBackMirror)
189     Обновляет ExtrudeDepth операцией *= с 0.5f
192   Объявляет — const FVector SurfaceOffset = -SVGActor->GetActorForwardVector() * ExtrudeDepth * SVGActor->GetScale();
194   Возвращает SVGActor->GetActorLocation() + SurfaceOffset
197 Возвращает {}
```

<a id="sym-901640"></a>

## FSVGActorEditorComponentVisualizer::GetExtrudeWidgetLocation

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 200 · function

```
FVector FSVGActorEditorComponentVisualizer::GetExtrudeWidgetLocation() const
```

AST · строки 200–219

```
202 Объявляет — constexpr static float ExtrudeHandleOffset = 10.0f;
203 Объявляет — const FVector SurfaceLocation = GetExtrudeSurfaceLocation();
205 Если (const ASVGActor* SVGActor = SVGActorWeak.Get())
207   Объявляет — const float ExtrudeDepth = FMath::Max(SVGActor->GetFillsExtrude(), SVGActor->GetStrokesExtrude());
208   Объявляет — FVector HandleOffset = SVGActor->GetActorForwardVector() * ExtrudeHandleOffset;
210   Если (ExtrudeDepth >= 0)
212     Записывает в HandleOffset значение -HandleOffset
215   Возвращает SurfaceLocation + HandleOffset * SVGActor->GetScale()
218 Возвращает {}
```

<a id="sym-901641"></a>

## FSVGActorEditorComponentVisualizer::UpdateMinMaxExtrudeValues

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.cpp, строка 221 · function

```
void FSVGActorEditorComponentVisualizer::UpdateMinMaxExtrudeValues()
```

AST · строки 221–250

```
225 Если (const FProperty* FillsExtrudeProperty = ASVGActor::StaticClass()->FindPropertyByName(TEXT("FillsExtrude")))
227   Если (FillsExtrudeProperty->HasMetaData("UIMin"))
229     Записывает в FillsExtrudeMin значение FCString::Atof(*FillsExtrudeProperty->GetMetaData("UIMin"))
232   Если (FillsExtrudeProperty->HasMetaData("UIMax"))
234     Записывает в FillsExtrudeMax значение FCString::Atof(*FillsExtrudeProperty->GetMetaData("UIMax"))
238 Если (const FProperty* StrokesExtrudeProperty = ASVGActor::StaticClass()->FindPropertyByName(TEXT("StrokesExtrude")))
240   Если (StrokesExtrudeProperty->HasMetaData("UIMin"))
242     Записывает в StrokesExtrudeMin значение FCString::Atof(*StrokesExtrudeProperty->GetMetaData("UIMin"))
245   Если (StrokesExtrudeProperty->HasMetaData("UIMax"))
247     Записывает в StrokesExtrudeMax значение FCString::Atof(*StrokesExtrudeProperty->GetMetaData("UIMax"))
```

<a id="sym-901642"></a>

## FSVGActorEditorComponentVisualizer::UpdateMinMaxExtrudeValues

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 13 · prototype

```
void FSVGActorEditorComponentVisualizer::UpdateMinMaxExtrudeValues()
```

[Разбор связанной реализации](symbols-0902.md#sym-901641)

<a id="sym-901643"></a>

## FSVGActorEditorComponentVisualizer::FSVGActorEditorComponentVisualizer

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 15 · prototype

```
FSVGActorEditorComponentVisualizer::FSVGActorEditorComponentVisualizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-901644"></a>

## FSVGActorEditorComponentVisualizer::DrawVisualization

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 18 · prototype

```
void FSVGActorEditorComponentVisualizer::DrawVisualization(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI)
```

[Разбор связанной реализации](symbols-0902.md#sym-901632)

Комментарий исходника

```
~ Begin FComponentVisualizer
```

<a id="sym-901645"></a>

## FSVGActorEditorComponentVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 19 · prototype

```
bool FSVGActorEditorComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0902.md#sym-901633)

<a id="sym-901646"></a>

## FSVGActorEditorComponentVisualizer::GetWidgetLocation

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 20 · prototype

```
bool FSVGActorEditorComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901634)

<a id="sym-901647"></a>

## FSVGActorEditorComponentVisualizer::HandleInputDelta

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 21 · prototype

```
bool FSVGActorEditorComponentVisualizer::HandleInputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDeltaTranslate,FRotator & InDeltaRotate,FVector & InDeltaScale)
```

[Разбор связанной реализации](symbols-0902.md#sym-901635)

<a id="sym-901648"></a>

## FSVGActorEditorComponentVisualizer::EndEditing

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 22 · prototype

```
void FSVGActorEditorComponentVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-0902.md#sym-901636)

<a id="sym-901649"></a>

## FSVGActorEditorComponentVisualizer::TrackingStopped

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 23 · prototype

```
void FSVGActorEditorComponentVisualizer::TrackingStopped(FEditorViewportClient * InViewportClient,bool bInDidMove)
```

[Разбор связанной реализации](symbols-0902.md#sym-901637)

<a id="sym-901650"></a>

## FSVGActorEditorComponentVisualizer::GetEditedComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 24 · prototype

```
UActorComponent * FSVGActorEditorComponentVisualizer::GetEditedComponent() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901638)

<a id="sym-901651"></a>

## FSVGActorEditorComponentVisualizer::GetExtrudeWidgetLocation

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 28 · prototype

```
FVector FSVGActorEditorComponentVisualizer::GetExtrudeWidgetLocation() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901640)

<a id="sym-901652"></a>

## FSVGActorEditorComponentVisualizer::GetExtrudeSurfaceLocation

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGActorEditorComponentVisualizer.h, строка 29 · prototype

```
FVector FSVGActorEditorComponentVisualizer::GetExtrudeSurfaceLocation() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901639)

<a id="sym-901653"></a>

## FSVGDynamicMeshVisualizer::DrawVisualization

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGDynamicMeshVisualizer.cpp, строка 7 · function

```
void FSVGDynamicMeshVisualizer::DrawVisualization(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI)
```

AST · строки 7–34

```
9 Если (const USVGDynamicMeshComponent* SVGMeshComp = Cast<USVGDynamicMeshComponent>(InComponent))
12   Если (SVGMeshComp->bIsBevelBeingEdited)
14     Объявляет — FVector BoxLocation = SVGMeshComp->GetComponentLocation() - FVector(SVGMeshComp->Bounds.BoxExtent.X, 0, 0) + FVector(SVGMeshComp->Bevel * 0.5f, 0, 0);
16     Если (SVGMeshComp->ExtrudeType == ESVGExtrudeType::FrontFaceOnly)
18       Обновляет BoxLocation операцией -= с FVector(SVGMeshComp->Bounds.BoxExtent.X, 0, 0)
21     Объявляет — FBox Box;
22     Записывает в Box.Max значение BoxLocation + FVector(SVGMeshComp->Bevel * 0.5f, SVGMeshComp->Bounds.BoxExtent.Y, SVGMeshComp->Bounds.BoxExtent.Z)
23     Записывает в Box.Min значение BoxLocation - FVector(SVGMeshComp->Bevel * 0.5f, SVGMeshComp->Bounds.BoxExtent.Y, SVGMeshComp->Bounds.BoxExtent.Z)
25     Вызывает DrawWireBox(InPDI, Box, FColor::Green, SDPG_Foreground)
28   Иначе
28     Если (SVGMeshComp->IsSelectedInEditor())
30       Объявляет — const FBox Bounds(SVGMeshComp->Bounds.GetBox());
31       Вызывает DrawWireBox(InPDI, Bounds, FColor::Red, SDPG_Foreground)
```

<a id="sym-901654"></a>

## FSVGDynamicMeshVisualizer::DrawVisualization

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGDynamicMeshVisualizer.h, строка 10 · prototype

```
void FSVGDynamicMeshVisualizer::DrawVisualization(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI)
```

[Разбор связанной реализации](symbols-0902.md#sym-901653)

<a id="sym-901655"></a>

## FSVGImporterEditorCommands::GetExternal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorCommands.cpp, строка 8 · function

```
const FSVGImporterEditorCommands & FSVGImporterEditorCommands::GetExternal()
```

Границы Ctags · строки 8–16

```
10 Если (!IsRegistered())
12   Вызывает Register()
15 Возвращает Get()
```

<a id="sym-901656"></a>

## FSVGImporterEditorCommands::GetInternal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorCommands.cpp, строка 18 · function

```
const FSVGImporterEditorCommands & FSVGImporterEditorCommands::GetInternal()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–21

```
20 Возвращает Get()
```

<a id="sym-901657"></a>

## FSVGImporterEditorCommands::FSVGImporterEditorCommands

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorCommands.cpp, строка 23 · function

```
FSVGImporterEditorCommands::FSVGImporterEditorCommands()
```

AST · строки 23–31

```
24 Инициализирует — : TCommands<FSVGImporterEditorCommands>( TEXT("SVGImporterEditor") , LOCTEXT("SVGImporterEditor", "SVG Importer Editor") , NAME_None , ISVGImporterEditorModule::Get().GetStyleName() )
30 Пустое тело функции.
```

<a id="sym-901658"></a>

## FSVGImporterEditorCommands::RegisterCommands

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorCommands.cpp, строка 33 · function

```
void FSVGImporterEditorCommands::RegisterCommands()
```

AST · строки 33–40

```
35 Вызывает UI_COMMAND(SpawnSVGActor , "SVG Actor" , "Create a new SVG Actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
```

<a id="sym-901659"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY(SVGImporterEditorLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-901660"></a>

## FSVGImporterEditorModule::StartupModule

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 58 · function

```
void FSVGImporterEditorModule::StartupModule()
```

AST · строки 58–88

```
60 Вызывает FSVGImporterEditorCommands::Register()
62 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
63 Вызывает AssetTools.RegisterAdvancedAssetCategory(GetSVGImporterMenuCategoryName(), LOCTEXT("SVGImporterCategoryName", "SVGImporter"))
65 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(USVGData::StaticClass(), USVGThumbnailRenderer::StaticClass())
67 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FSVGImporterEditorModule::PostEngineInit)
69 Вызывает RegisterContextMenuExtender()
71 Вызывает FSVGImporterModule::Get().OnDefaultSVGDataRequested.BindRaw(this, &FSVGImporterEditorModule::OnDefaultSVGDataRequested)
74 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
75 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("SVGShapeParameters", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSVGShapeParametersDetails::MakeInstance))
77 Перебор — for (const FName Type : UE::SVGImporterEditor::Private::SVGCategoryTypes)
79   Вызывает PropertyModule.RegisterCustomClassLayout(Type, FOnGetDetailCustomizationInstance::CreateStatic(&FSVGCategoryTypeCustomization::MakeInstance))
82 Объявляет — const TSharedRef<FSVGShapeParametersColorPropertyTypeIdentifier> ColorPropertyTypeIdentifier = MakeShared<FSVGShapeParametersColorPropertyTypeIdentifier>();
84 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TBaseStructure<FLinearColor>::Get()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FSVGShapeParametersColorDetails::MakeInstance), ColorPropertyTypeIdentifier)
87 Вызывает PropertyModule.RegisterCustomClassLayout("JoinedSVGDynamicMeshComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FJoinedSVGDynamicMeshComponentCustomization::MakeInstance))
```

<a id="sym-901661"></a>

## FSVGImporterEditorModule::ShutdownModule

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 90 · function

```
void FSVGImporterEditorModule::ShutdownModule()
```

AST · строки 90–98

```
92 Вызывает FSVGImporterEditorCommands::Unregister()
94 Если (FSVGImporterModule::Get().OnDefaultSVGDataRequested.IsBoundToObject(this))
96   Вызывает FSVGImporterModule::Get().OnDefaultSVGDataRequested.Unbind()
```

<a id="sym-901662"></a>

## FSVGImporterEditorModule::AddSVGActorFromClipboardMenuEntry

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 100 · function

```
void FSVGImporterEditorModule::AddSVGActorFromClipboardMenuEntry(UToolMenu * InMenu)
```

AST · строки 100–138

```
102 Объявляет — using namespace UE::SVGImporterEditor::Private;
104 Объявляет — const ULevelEditorContextMenuContext* LevelEditorContext = InMenu->FindContext<ULevelEditorContextMenuContext>();
105 Если (!LevelEditorContext)
107   Завершает вызов без значения
110 Объявляет — const TSharedPtr<ILevelEditor>& LevelEditor = LevelEditorContext->LevelEditor.Pin();
111 Если (!LevelEditor)
113   Завершает вызов без значения
116 Объявляет — const UWorld* World = LevelEditor->GetWorld();
117 Если (!World)
119   Завершает вызов без значения
122 Объявляет — ULevel* CurrentLevel = World->GetCurrentLevel();
123 Если (!CurrentLevel)
125   Завершает вызов без значения
128 Если (CanCreateSVGActorFromClipboard(CurrentLevel))
130   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(GetMenuCategoryName(), LOCTEXT("SVGImporterHeading", "SVG Importer"));
132   Вызывает Section.AddMenuEntry(SVGFromClipboardEntryName , SVGFromClipboardLabel ,SVGFromClipboardDescription , FSlateIcon() ,CreatePasteSVGActorAction(CurrentLevel))
```

<a id="sym-901663"></a>

## FSVGImporterEditorModule::AddSVGActorEntriesToLevelEditorContextMenu

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 140 · function

```
void FSVGImporterEditorModule::AddSVGActorEntriesToLevelEditorContextMenu(UToolMenu * InMenu)
```

AST · строки 140–167

```
142 Если (const ULevelEditorContextMenuContext* LevelEditorContext = InMenu->FindContext<ULevelEditorContextMenuContext>())
144   Объявляет — TArray<UObject*> AllSelected = LevelEditorContext->CurrentSelection->GetSelectedObjects(AActor::StaticClass());
146   Если (AllSelected.IsEmpty())
148     Завершает вызов без значения
151   Объявляет — TSet<TWeakObjectPtr<AActor>> SelectedActors;
152   Перебор — for (UObject* ActorAsObject : AllSelected)
154     Если (AActor* SelectedActor = Cast<AActor>(ActorAsObject))
156       Вызывает SelectedActors.Add(SelectedActor)
160   Если (SelectedActors.IsEmpty())
162     Завершает вызов без значения
165   Вызывает FSVGActorContextMenu::AddSVGActorMenuEntries(InMenu, SelectedActors)
```

<a id="sym-901664"></a>

## FSVGImporterEditorModule::PostEngineInit

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 169 · function

```
void FSVGImporterEditorModule::PostEngineInit()
```

AST · строки 169–192

```
171 Если (GUnrealEd)
173   Объявляет — const TSharedRef<FComponentVisualizer> SVGDynMeshVisualizer = MakeShared<FSVGDynamicMeshVisualizer>();
174   Вызывает GUnrealEd->RegisterComponentVisualizer(USVGDynamicMeshComponent::StaticClass()->GetFName(), SVGDynMeshVisualizer)
176   Объявляет — const TSharedRef<FComponentVisualizer> SVGActorEditorComponentVisualizer = MakeShared<FSVGActorEditorComponentVisualizer>();
177   Вызывает GUnrealEd->RegisterComponentVisualizer(USVGActorEditorComponent::StaticClass()->GetFName(), SVGActorEditorComponentVisualizer)
181 Если (FSlateApplication::IsInitialized())
183   Объявляет — static const FName PropertyEditor("PropertyEditor");
184   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
186   Перебор — for (const FName Type : UE::SVGImporterEditor::Private::SVGCategoryTypes)
188     Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(Type, TEXT("SVG"), LOCTEXT("SVG", "SVG"));
189     Вызывает Section->AddCategory(TEXT("SVG"))
```

<a id="sym-901665"></a>

## FSVGImporterEditorModule::OnDefaultSVGDataRequested

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 194 · function

```
USVGData * FSVGImporterEditorModule::OnDefaultSVGDataRequested()
```

AST · строки 194–213

```
196 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
197 Вызывает check(Plugin.IsValid())
199 Объявляет — FString ContentRootDir = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources"));
200 Объявляет — const FString FileToImport = FPaths::Combine(ContentRootDir, TEXT("Icons/DefaultSVG.svg"));
202 Объявляет — FString SVGText;
203 Вызывает FFileHelper::LoadFileToString(SVGText, *FileToImport)
205 Если (SVGText.IsEmpty())
207   Возвращает nullptr
210 Объявляет — USVGData* SVGData = FSVGImporterEditorUtils::CreateSVGDataFromTextBuffer(SVGText, GetTransientPackage(), TEXT("SVGData"), RF_Transactional | RF_Transient);
212 Возвращает SVGData
```

<a id="sym-901666"></a>

## FSVGImporterEditorModule::CreatePasteSVGActorAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 215 · function

```
FUIAction FSVGImporterEditorModule::CreatePasteSVGActorAction(ULevel * InLevel)
```

AST · строки 215–222

```
217 Объявляет — FUIAction PasteFromClipboardAction;
218 Записывает в PasteFromClipboardAction.ExecuteAction значение FExecuteAction::CreateStatic(&FSVGImporterEditorModule::CreateSVGActorFromClipboard, InLevel)
219 Записывает в PasteFromClipboardAction.CanExecuteAction значение FCanExecuteAction::CreateStatic(&FSVGImporterEditorModule::CanCreateSVGActorFromClipboard, InLevel)
221 Возвращает PasteFromClipboardAction
```

<a id="sym-901667"></a>

## FSVGImporterEditorModule::RegisterContextMenuExtender

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 224 · function

```
void FSVGImporterEditorModule::RegisterContextMenuExtender()
```

AST · строки 224–245

```
226 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
228 Объявляет — using namespace UE::SVGImporterEditor::Private;
229 Если (UToolMenu* EmptySelectionMenu = ToolMenus->ExtendMenu("LevelEditor.EmptySelectionContextMenu"))
231   Вызывает EmptySelectionMenu->AddDynamicSection(GetMenuCategoryName(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { AddSVGActorFromClipboardMenuEntry(InMenu); }))
237 Если (UToolMenu* ActorContextMenu = ToolMenus->ExtendMenu("LevelEditor.ActorContextMenu"))
239   Вызывает ActorContextMenu->AddDynamicSection(GetMenuCategoryName(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { AddSVGActorFromClipboardMenuEntry(InMenu); AddSVGActorEntriesToLevelEditorContextMenu(InMenu); }))
```

<a id="sym-901668"></a>

## FSVGImporterEditorModule::RegisterContextMenuExtender::__anonff62aee60102

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 232 · function

```
FSVGImporterEditorModule::RegisterContextMenuExtender::__anonff62aee60102(UToolMenu* InMenu)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — []
233 Вызывает AddSVGActorFromClipboardMenuEntry(InMenu)
```

<a id="sym-901669"></a>

## FSVGImporterEditorModule::RegisterContextMenuExtender::__anonff62aee60202

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 240 · function

```
FSVGImporterEditorModule::RegisterContextMenuExtender::__anonff62aee60202(UToolMenu* InMenu)
```

Лямбда AST · строки 240–243

```
239 Захват лямбды — []
241 Вызывает AddSVGActorFromClipboardMenuEntry(InMenu)
242 Вызывает AddSVGActorEntriesToLevelEditorContextMenu(InMenu)
```

<a id="sym-901670"></a>

## FSVGImporterEditorModule::AddSVGActorMenuEntries

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 247 · function

```
void FSVGImporterEditorModule::AddSVGActorMenuEntries(UToolMenu * InMenu,TSet<TWeakObjectPtr<AActor>> InActors)
```

Передаёт управление FSVGActorContextMenu::AddSVGActorMenuEntries с аргументами InMenu, InActors. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает FSVGActorContextMenu::AddSVGActorMenuEntries(InMenu, InActors)
```

<a id="sym-901671"></a>

## FSVGImporterEditorModule::CreateSVGActorFromClipboard

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 252 · function

```
void FSVGImporterEditorModule::CreateSVGActorFromClipboard(ULevel * InLevel)
```

AST · строки 252–278

```
254 Если (!InLevel)
256   Завершает вызов без значения
259 Объявляет — FString ClipboardContent;
260 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
262 Если (!ClipboardContent.IsEmpty())
264   Объявляет — const FName SVGDataUniqueName = MakeUniqueObjectName(GetTransientPackage(), USVGData::StaticClass(), FName(TEXT("SVGData")));
265   Объявляет — USVGData* SVGData = FSVGImporterEditorUtils::CreateSVGDataFromTextBuffer(ClipboardContent, GetTransientPackage(), SVGDataUniqueName, RF_Transactional | RF_Transient);
266   Если (!SVGData)
268     Завершает вызов без значения
271   Если (ASVGActor* NewSVGActor = Cast<ASVGActor>(FActorFactoryAssetProxy::AddActorForAsset(SVGData)))
274     Вызывает SVGData->Rename(nullptr, NewSVGActor)
275     Вызывает SVGData->ClearFlags(RF_Transient)
```

<a id="sym-901672"></a>

## FSVGImporterEditorModule::CanCreateSVGActorFromClipboard

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.cpp, строка 280 · function

```
bool FSVGImporterEditorModule::CanCreateSVGActorFromClipboard(ULevel * InLevel)
```

AST · строки 280–291

```
282 Если (!InLevel)
284   Возвращает false
287 Объявляет — FString ClipboardContent;
288 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
290 Возвращает FSVGParsingUtils::IsValidSVGString(ClipboardContent)
```

<a id="sym-901673"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(SVGImporterEditorLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-901674"></a>

## FSVGImporterEditorModule::AddSVGActorFromClipboardMenuEntry

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 17 · prototype

```
void FSVGImporterEditorModule::AddSVGActorFromClipboardMenuEntry(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0902.md#sym-901662)

<a id="sym-901675"></a>

## FSVGImporterEditorModule::AddSVGActorEntriesToLevelEditorContextMenu

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 18 · prototype

```
void FSVGImporterEditorModule::AddSVGActorEntriesToLevelEditorContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0902.md#sym-901663)

<a id="sym-901676"></a>

## FSVGImporterEditorModule::StartupModule

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 21 · prototype

```
void FSVGImporterEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0902.md#sym-901660)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-901677"></a>

## FSVGImporterEditorModule::ShutdownModule

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 22 · prototype

```
void FSVGImporterEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0902.md#sym-901661)

<a id="sym-901678"></a>

## FSVGImporterEditorModule::GetStyleName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 27 · function

```
const FName FSVGImporterEditorModule::GetStyleName() const
```

AST · строки 27–30

```
29 Возвращает FSVGImporterEditorStyle::Get().GetStyleSetName()
```

<a id="sym-901679"></a>

## FSVGImporterEditorModule::GetSVGImporterMenuCategoryName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 32 · function

```
FName FSVGImporterEditorModule::GetSVGImporterMenuCategoryName() const
```

Возвращает результат GetMenuCategoryName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetMenuCategoryName()
```

<a id="sym-901680"></a>

## FSVGImporterEditorModule::AddSVGActorMenuEntries

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 37 · prototype

```
void FSVGImporterEditorModule::AddSVGActorMenuEntries(UToolMenu * InMenu,TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0902.md#sym-901670)

<a id="sym-901681"></a>

## FSVGImporterEditorModule::CreateSVGActorFromClipboard

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 41 · prototype

```
void FSVGImporterEditorModule::CreateSVGActorFromClipboard(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0902.md#sym-901671)

<a id="sym-901682"></a>

## FSVGImporterEditorModule::RegisterContextMenuExtender

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 42 · prototype

```
void FSVGImporterEditorModule::RegisterContextMenuExtender()
```

[Разбор связанной реализации](symbols-0902.md#sym-901667)

<a id="sym-901683"></a>

## FSVGImporterEditorModule::CanCreateSVGActorFromClipboard

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 43 · prototype

```
bool FSVGImporterEditorModule::CanCreateSVGActorFromClipboard(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0902.md#sym-901672)

<a id="sym-901684"></a>

## FSVGImporterEditorModule::CreatePasteSVGActorAction

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 44 · prototype

```
FUIAction FSVGImporterEditorModule::CreatePasteSVGActorAction(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0902.md#sym-901666)

<a id="sym-901685"></a>

## FSVGImporterEditorModule::GetMenuCategoryName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 45 · function

```
FName FSVGImporterEditorModule::GetMenuCategoryName()
```

AST · строки 45–45

```
45 Возвращает SVGImporterCategoryName
```

<a id="sym-901686"></a>

## FSVGImporterEditorModule::PostEngineInit

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 47 · prototype

```
void FSVGImporterEditorModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0902.md#sym-901664)

<a id="sym-901687"></a>

## FSVGImporterEditorModule::OnDefaultSVGDataRequested

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorModule.h, строка 49 · prototype

```
USVGData * FSVGImporterEditorModule::OnDefaultSVGDataRequested()
```

[Разбор связанной реализации](symbols-0902.md#sym-901665)

<a id="sym-901688"></a>

## FSVGImporterEditorStyle::FSVGImporterEditorStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorStyle.cpp, строка 9 · function

```
FSVGImporterEditorStyle::FSVGImporterEditorStyle()
```

AST · строки 9–26

```
10 Инициализирует — : FSlateStyleSet(TEXT("SVGImporterEditor"))
12 Объявляет — const FVector2f Icon16x16(16.f, 16.f);
14 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
15 Вызывает check(Plugin.IsValid())
17 Записывает в ContentRootDir значение FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources"))
19 Вызывает Set("ClassIcon.SVGActor", new IMAGE_BRUSH_SVG("Icons/DefaultSVG", Icon16x16))
20 Вызывает Set("ClassIcon.SVGShapesParentActor", new IMAGE_BRUSH_SVG("Icons/DefaultSVG", Icon16x16))
21 Вызывает Set("ClassIcon.SVGShapeActor", new IMAGE_BRUSH("Icons/irregularpolygon", Icon16x16))
22 Вызывает Set("ClassIcon.SVGDynamicMeshComponent", new IMAGE_BRUSH("Icons/irregularpolygon", Icon16x16))
23 Вызывает Set("SVGImporterEditor.SpawnSVGActor", new IMAGE_BRUSH_SVG("Icons/DefaultSVG", Icon16x16))
25 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-901689"></a>

## FSVGImporterEditorStyle::~FSVGImporterEditorStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorStyle.cpp, строка 28 · function

```
FSVGImporterEditorStyle::~FSVGImporterEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-901690"></a>

## FSVGImporterEditorStyle::FSVGImporterEditorStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorStyle.h, строка 10 · prototype

```
FSVGImporterEditorStyle::FSVGImporterEditorStyle()
```

[Разбор связанной реализации](symbols-0902.md#sym-901688)

<a id="sym-901691"></a>

## FSVGImporterEditorStyle::Get

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorStyle.h, строка 14 · function

```
FSVGImporterEditorStyle & FSVGImporterEditorStyle::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FSVGImporterEditorStyle StyleSet;
17 Возвращает StyleSet
```

<a id="sym-901692"></a>

## FSVGImporterEditorUtils::GetInitializerFromSVGData

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 17 · function

```
TSharedPtr<FSVGDataInitializer> FSVGImporterEditorUtils::GetInitializerFromSVGData(const FString & InSVGTextBuffer,const FString & InSVGFileName)
```

AST · строки 17–40

```
19 Объявляет — const TSharedRef<FSVGParser_Base> SVGParser = FSVGParsingUtils::CreateSVGParser(InSVGTextBuffer);
21 Объявляет — const bool bParserSuccess = SVGParser->Parse();
22 Если (!bParserSuccess)
24   Возвращает nullptr
27 Объявляет — const TSharedPtr<FSVGRawElement>& RootSVGElement = SVGParser->GetRootElement();
28 Если (!RootSVGElement)
30   Возвращает nullptr
33 Объявляет — TSharedPtr<FSVGDataInitializer> SVGDataInitializer = MakeShared<FSVGDataInitializer>(InSVGTextBuffer, InSVGFileName);
35 Объявляет — FSVGParsedElements ParsedElements;
36 Вызывает FSVGImporterEditorUtils::ParseRootRawElement(RootSVGElement.ToSharedRef(), ParsedElements)
37 Записывает в SVGDataInitializer->Elements значение ParsedElements.GetOutElements()
39 Возвращает SVGDataInitializer
```

<a id="sym-901693"></a>

## FSVGImporterEditorUtils::CreateSVGDataFromTextBuffer

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 42 · function

```
USVGData * FSVGImporterEditorUtils::CreateSVGDataFromTextBuffer(const FString & InSVGTextBuffer,UObject * InOuter,const FName InName,EObjectFlags InFlags,const FString & InSVGFileName)
```

AST · строки 42–55

```
44 Объявляет — const TSharedPtr<FSVGDataInitializer>& SVGDataInitializer = GetInitializerFromSVGData(InSVGTextBuffer, InSVGFileName);
46 Если (!SVGDataInitializer)
48   Возвращает nullptr
51 Объявляет — USVGData* SVGData = NewObject<USVGData>(InOuter, InName, InFlags);
52 Вызывает SVGData->Initialize(*SVGDataInitializer)
54 Возвращает SVGData
```

<a id="sym-901694"></a>

## FSVGImporterEditorUtils::RefreshSVGDataFromTextBuffer

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 57 · function

```
bool FSVGImporterEditorUtils::RefreshSVGDataFromTextBuffer(USVGData * InSVGData,const FString & InSVGTextBuffer)
```

AST · строки 57–72

```
59 Если (!InSVGData || InSVGTextBuffer.IsEmpty())
61   Возвращает false
64 Если (const TSharedPtr<FSVGDataInitializer>& SVGDataInitializer = GetInitializerFromSVGData(InSVGTextBuffer, InSVGData->GetSourceFilePath()))
66   Вызывает InSVGData->Initialize(*SVGDataInitializer)
68   Возвращает true
71 Возвращает false
```

<a id="sym-901695"></a>

## FSVGImporterEditorUtils::ParseRootRawElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 74 · function

```
void FSVGImporterEditorUtils::ParseRootRawElement(const TSharedRef<FSVGRawElement> & InRootElement,FSVGParsedElements & OutParsedElements)
```

Передаёт управление ParseSVGElement с аргументами InRootElement, OutParsedElements, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает ParseSVGElement(InRootElement, OutParsedElements, nullptr)
```

<a id="sym-901696"></a>

## FSVGImporterEditorUtils::CreateSVGElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 79 · function

```
TSharedRef<FSVGBaseElement> FSVGImporterEditorUtils::CreateSVGElement(const TSharedRef<FSVGRawElement> & InElement)
```

AST · строки 79–135

```
81 Объявляет — const FSVGAttributesMap& AttributesMap = InElement->GetAttributes();
83 Если (IsValidSVG(InElement))
85   Возвращает CreateSVG()
87 Иначе
87   Если (IsValidClipPath(InElement))
89     Возвращает CreateClipPath()
91   Иначе
91     Если (IsValidStyle(InElement))
93       Возвращает CreateStyle(InElement->Value)
95     Иначе
95       Если (IsValidLinearGradient(InElement) || IsValidRadialGradient(InElement))
99         Возвращает CreateGradient(AttributesMap, GetGradientStops(InElement))
101       Иначе
101         Если (IsValidGroup(InElement))
103           Возвращает CreateGroup(AttributesMap)
105         Иначе
105           Если (IsValidCircle(InElement))
107             Возвращает CreateCircle(AttributesMap)
109           Иначе
109             Если (IsValidEllipse(InElement))
111               Возвращает CreateEllipse(AttributesMap)
113             Иначе
113               Если (IsValidRectangle(InElement))
115                 Возвращает CreateRectangle(AttributesMap)
117               Иначе
117                 Если (IsValidLine(InElement))
119                   Возвращает CreateLine(AttributesMap)
121                 Иначе
121                   Если (IsValidPolyLine(InElement))
123                     Возвращает CreatePolyLine(AttributesMap)
125                   Иначе
125                     Если (IsValidPolygon(InElement))
127                       Возвращает CreatePolygon(AttributesMap)
129                     Иначе
129                       Если (IsValidPath(InElement))
131                         Возвращает CreatePath(AttributesMap)
134 Возвращает MakeShared<FSVGBaseElement>()
```

<a id="sym-901697"></a>

## FSVGImporterEditorUtils::SetGraphicsElementCommonValues

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 137 · function

```
void FSVGImporterEditorUtils::SetGraphicsElementCommonValues(const TSharedPtr<FSVGGraphicsElement> & InGraphicalElement,const FSVGAttributesMap & InAttributesMap)
```

AST · строки 137–193

```
139 Если (!InGraphicalElement)
141   Завершает вызов без значения
144 Если (const TSharedPtr<FSVGRawAttribute> AttributeTransform = GetAttribute(SVGConstants::Transform, InAttributesMap))
146   Вызывает InGraphicalElement->SetTransform(AttributeTransform->AsString())
149 Если (const TSharedPtr<FSVGRawAttribute> AttributeID = GetAttribute(SVGConstants::Id, InAttributesMap))
151   Вызывает InGraphicalElement->SetName(AttributeID->AsString())
154 Если (const TSharedPtr<FSVGRawAttribute> AttributeStyleClassName = GetAttribute(SVGConstants::Class, InAttributesMap))
156   Вызывает InGraphicalElement->SetStyleClassName(AttributeStyleClassName->AsString())
159 Если (const TSharedPtr<FSVGRawAttribute> AttributeStroke = GetAttribute(SVGConstants::Stroke, InAttributesMap))
161   Объявляет — const FString& StrokeString = AttributeStroke->AsString();
163   Если (FSVGParsingUtils::IsURLString(StrokeString))
165     Вызывает InGraphicalElement->SetStrokeGradientID(FSVGParsingUtils::ExtractURL(StrokeString))
167   Иначе
169     Вызывает InGraphicalElement->SetStrokeColor(AttributeStroke->AsString())
172   Вызывает InGraphicalElement->SetStrokeColor(AttributeStroke->AsString())
175 Если (const TSharedPtr<FSVGRawAttribute> AttributeStrokeWidth = GetAttribute(SVGConstants::StrokeWidth, InAttributesMap))
177   Вызывает InGraphicalElement->SetStrokeWidth(AttributeStrokeWidth->AsFloat())
180 Если (const TSharedPtr<FSVGRawAttribute> AttributeFill = GetAttribute(SVGConstants::Fill, InAttributesMap))
182   Объявляет — const FString& FillString = AttributeFill->AsString();
184   Если (FSVGParsingUtils::IsURLString(FillString))
186     Вызывает InGraphicalElement->SetFillGradientID(FSVGParsingUtils::ExtractURL(FillString))
188   Иначе
190     Вызывает InGraphicalElement->SetFillColor(AttributeFill->AsString())
```

<a id="sym-901698"></a>

## FSVGImporterEditorUtils::ParseSVGElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 195 · function

```
void FSVGImporterEditorUtils::ParseSVGElement(const TSharedRef<FSVGRawElement> & InElement,FSVGParsedElements & OutParsedElements,TSharedPtr<FSVGBaseElement> InParent)
```

AST · строки 195–291

```
197 Объявляет — const TSharedRef<FSVGBaseElement> NewElement = CreateSVGElement(InElement);
199 Если (NewElement->TypeIsSet())
201   Если (NewElement->IsGraphicElement())
203     Объявляет — const TSharedRef<FSVGGraphicsElement> NewElementAsGraphicElem = StaticCastSharedRef<FSVGGraphicsElement>(NewElement);
205     Вызывает NewElementAsGraphicElem->TryRegisterWithParent(InParent)
207     Объявляет — const FSVGAttributesMap& AttributesMap = InElement->GetAttributes();
209     Вызывает SetGraphicsElementCommonValues(NewElementAsGraphicElem, AttributesMap)
211     Объявляет — bool bStyleHasBeenSetup = false;
213     Если (const TSharedPtr<FSVGRawAttribute> AttributeStyle = GetAttribute(SVGConstants::Style, AttributesMap))
216       Объявляет — FString StyleString = TEXT("{") + AttributeStyle->AsString().TrimStartAndEnd() + TEXT("}");
218       Объявляет — TArray<FSVGStyle> Styles = FSVGImporterUtils::StylesFromCSS(MoveTemp(StyleString));
221       Если (Styles.Num() > 0)
223         Вызывает NewElementAsGraphicElem->SetStyle(Styles[0])
224         Записывает в bStyleHasBeenSetup значение true
229     Если (!bStyleHasBeenSetup && InParent)
232       Если (InParent->Type == ESVGElementType::Group)
234         Если (const TSharedPtr<FSVGGraphicsElement> ParentAsGraphicElem = StaticCastSharedPtr<FSVGGraphicsElement>(InParent))
236           Если (!AttributesMap.Contains(SVGConstants::Stroke) && ParentAsGraphicElem->HasStroke())
238             Вызывает NewElementAsGraphicElem->SetStrokeColor(ParentAsGraphicElem->GetStrokeColor())
241           Если (!AttributesMap.Contains(SVGConstants::Fill) && ParentAsGraphicElem->HasFill())
243             Вызывает NewElementAsGraphicElem->SetFillColor(ParentAsGraphicElem->GetFillColor())
249   Иначе
249     Если (NewElement->Type == ESVGElementType::Style)
251       Объявляет — const TSharedRef<FSVGStyleElement> StyleElem = StaticCastSharedRef<FSVGStyleElement>(NewElement);
252       Вызывает OutParsedElements.AddStyleElement(StyleElem)
254     Иначе
254       Если (NewElement->Type == ESVGElementType::Gradient)
256         Объявляет — const TSharedRef<FSVGGradientElement> GradientElement = StaticCastSharedRef<FSVGGradientElement>(NewElement);
257         Вызывает OutParsedElements.AddGradientElement(GradientElement)
265   Объявляет — bool bParentIsClipPath = false;
266   Если (InParent)
268     Записывает в bParentIsClipPath значение InParent->Type == ESVGElementType::ClipPath
271   Если (!bParentIsClipPath)
273     Вызывает OutParsedElements.AddElement(NewElement)
277 Объявляет — TSharedPtr<FSVGBaseElement>& NextParent = InParent;
279 Если (NewElement->Type == ESVGElementType::Group || NewElement->Type == ESVGElementType::ClipPath)
281   Записывает в NextParent значение NewElement
284 Перебор — for (const TSharedPtr<FSVGRawElement>& Element : InElement->GetChildren())
286   Если (Element)
288     Вызывает ParseSVGElement(Element.ToSharedRef(), OutParsedElements, NextParent)
```

<a id="sym-901699"></a>

## FSVGImporterEditorUtils::IsValidGroup

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 293 · function

```
bool FSVGImporterEditorUtils::IsValidGroup(const TSharedRef<FSVGRawElement> & InElement)
```

Результат определяет оператор == для левого операнда InElement->Name и правого операнда UE::SVGImporter::Public::SVGConstants::G.

AST · строки 293–296

```
295 Возвращает InElement->Name == UE::SVGImporter::Public::SVGConstants::G
```

<a id="sym-901700"></a>

## FSVGImporterEditorUtils::IsValidSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 298 · function

```
bool FSVGImporterEditorUtils::IsValidSVG(const TSharedRef<FSVGRawElement> & InElement)
```

Результат определяет оператор == для левого операнда InElement->Name и правого операнда UE::SVGImporter::Public::SVGConstants::SVG.

AST · строки 298–301

```
300 Возвращает InElement->Name == UE::SVGImporter::Public::SVGConstants::SVG
```

<a id="sym-901701"></a>

## FSVGImporterEditorUtils::IsValidStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 303 · function

```
bool FSVGImporterEditorUtils::IsValidStyle(const TSharedRef<FSVGRawElement> & InElement)
```

Результат определяет оператор == для левого операнда InElement->Name и правого операнда UE::SVGImporter::Public::SVGConstants::Style.

AST · строки 303–306

```
305 Возвращает InElement->Name == UE::SVGImporter::Public::SVGConstants::Style
```

<a id="sym-901702"></a>

## FSVGImporterEditorUtils::IsValidClipPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 308 · function

```
bool FSVGImporterEditorUtils::IsValidClipPath(const TSharedRef<FSVGRawElement> & InElement)
```

Результат определяет оператор == для левого операнда InElement->Name и правого операнда UE::SVGImporter::Public::SVGConstants::ClipPath.

AST · строки 308–311

```
310 Возвращает InElement->Name == UE::SVGImporter::Public::SVGConstants::ClipPath
```

<a id="sym-901703"></a>

## FSVGImporterEditorUtils::IsValidLinearGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 313 · function

```
bool FSVGImporterEditorUtils::IsValidLinearGradient(const TSharedRef<FSVGRawElement> & InElement)
```

Результат определяет оператор == для левого операнда InElement->Name и правого операнда SVGConstants::LinearGradient.

AST · строки 313–316

```
315 Возвращает InElement->Name == SVGConstants::LinearGradient
```

<a id="sym-901704"></a>

## FSVGImporterEditorUtils::IsValidRadialGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 318 · function

```
bool FSVGImporterEditorUtils::IsValidRadialGradient(const TSharedRef<FSVGRawElement> & InElement)
```

Результат определяет оператор == для левого операнда InElement->Name и правого операнда SVGConstants::RadialGradient.

AST · строки 318–321

```
320 Возвращает InElement->Name == SVGConstants::RadialGradient
```

<a id="sym-901705"></a>

## FSVGImporterEditorUtils::IsValidCircle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 323 · function

```
bool FSVGImporterEditorUtils::IsValidCircle(const TSharedRef<FSVGRawElement> & InElement)
```

Результат определяет оператор == для левого операнда InElement->Name и правого операнда SVGConstants::Circle.

AST · строки 323–326

```
325 Возвращает InElement->Name == SVGConstants::Circle
```

<a id="sym-901706"></a>

## FSVGImporterEditorUtils::IsValidEllipse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 328 · function

```
bool FSVGImporterEditorUtils::IsValidEllipse(const TSharedRef<FSVGRawElement> & InElement)
```

Результат определяет оператор == для левого операнда InElement->Name и правого операнда SVGConstants::Ellipse.

AST · строки 328–331

```
330 Возвращает InElement->Name == SVGConstants::Ellipse
```

<a id="sym-901707"></a>

## FSVGImporterEditorUtils::IsValidRectangle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 333 · function

```
bool FSVGImporterEditorUtils::IsValidRectangle(const TSharedRef<FSVGRawElement> & InElement)
```

Результат определяет оператор == для левого операнда InElement->Name и правого операнда SVGConstants::Rect.

AST · строки 333–336

```
335 Возвращает InElement->Name == SVGConstants::Rect
```

<a id="sym-901708"></a>

## FSVGImporterEditorUtils::IsValidLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 338 · function

```
bool FSVGImporterEditorUtils::IsValidLine(const TSharedRef<FSVGRawElement> & InElement)
```

AST · строки 338–345

```
340 Возвращает InElement->Name == SVGConstants::Line && InElement->HasAttribute(SVGConstants::X1) && InElement->HasAttribute(SVGConstants::Y1) && InElement->HasAttribute(SVGConstants::X2) && InElement->HasAttribute(SVGConstants::Y2)
```

<a id="sym-901709"></a>

## FSVGImporterEditorUtils::IsValidPolyLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 347 · function

```
bool FSVGImporterEditorUtils::IsValidPolyLine(const TSharedRef<FSVGRawElement> & InElement)
```

AST · строки 347–351

```
349 Возвращает InElement->Name == SVGConstants::PolyLine && InElement->HasAttribute(SVGConstants::Points)
```

<a id="sym-901710"></a>

## FSVGImporterEditorUtils::IsValidPolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 353 · function

```
bool FSVGImporterEditorUtils::IsValidPolygon(const TSharedRef<FSVGRawElement> & InElement)
```

AST · строки 353–357

```
355 Возвращает InElement->Name == SVGConstants::Polygon && InElement->HasAttribute(SVGConstants::Points)
```

<a id="sym-901711"></a>

## FSVGImporterEditorUtils::IsValidPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 359 · function

```
bool FSVGImporterEditorUtils::IsValidPath(const TSharedRef<FSVGRawElement> & InElement)
```

AST · строки 359–363

```
361 Возвращает InElement->Name == SVGConstants::Path && InElement->HasAttribute(SVGConstants::D)
```

<a id="sym-901712"></a>

## FSVGImporterEditorUtils::CreateSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 365 · function

```
TSharedRef<FSVGMainElement> FSVGImporterEditorUtils::CreateSVG()
```

AST · строки 365–368

```
367 Возвращает MakeShared<FSVGMainElement>()
```

<a id="sym-901713"></a>

## FSVGImporterEditorUtils::CreateGroup

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 370 · function

```
TSharedRef<FSVGGroupElement> FSVGImporterEditorUtils::CreateGroup(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 370–385

```
372 Объявляет — TSharedRef<FSVGGroupElement> GroupElement = MakeShared<FSVGGroupElement>();
376 Если (InAttributesMap.Contains(SVGConstants::Stroke))
378   Если (const TSharedPtr<FSVGRawAttribute> AttributeStroke = GetAttribute(SVGConstants::Stroke, InAttributesMap))
380     Вызывает GroupElement->SetStrokeColor(AttributeStroke->AsString())
384 Возвращает GroupElement
```

<a id="sym-901714"></a>

## FSVGImporterEditorUtils::CreateClipPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 387 · function

```
TSharedRef<FSVGClipPath> FSVGImporterEditorUtils::CreateClipPath()
```

AST · строки 387–390

```
389 Возвращает MakeShared<FSVGClipPath>()
```

<a id="sym-901715"></a>

## FSVGImporterEditorUtils::CreateStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 392 · function

```
TSharedRef<FSVGStyleElement> FSVGImporterEditorUtils::CreateStyle(const FString & InCSS_String)
```

AST · строки 392–396

```
394 Объявляет — const TArray<FSVGStyle>& Styles = FSVGImporterUtils::StylesFromCSS(InCSS_String);
395 Возвращает MakeShared<FSVGStyleElement>(Styles)
```

<a id="sym-901716"></a>

## FSVGImporterEditorUtils::GetGradientStops

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 398 · function

```
TArray<FSVGGradientStop> FSVGImporterEditorUtils::GetGradientStops(const TSharedRef<FSVGRawElement> & InElement)
```

AST · строки 398–447

```
400 Объявляет — TArray<FSVGGradientStop> GradientStops;
402 Перебор — for (const TSharedPtr<FSVGRawElement>& Child : InElement->GetChildren())
404   Если (Child->Name == SVGConstants::GradientStop)
406     Объявляет — const TMap<FName, TSharedPtr<FSVGRawAttribute>>& AttributesMap = Child->GetAttributes();
408     Объявляет — const TSharedPtr<FSVGRawAttribute> OffsetAttribute = GetAttribute(SVGConstants::Offset, AttributesMap);
409     Объявляет — const TSharedPtr<FSVGRawAttribute> StopColorAttribute = GetAttribute(SVGConstants::StopColor, AttributesMap);
410     Объявляет — const TSharedPtr<FSVGRawAttribute> StopOpacityAttribute = GetAttribute(SVGConstants::StopOpacity, AttributesMap);
412     Объявляет — float Offset = 0.0f;
413     Объявляет — FColor StopColor = FColor::Black;
414     Объявляет — float StopOpacity = 1.0f;
416     Если (OffsetAttribute.IsValid())
418       Записывает в Offset значение OffsetAttribute->AsFloat()
421     Если (StopColorAttribute.IsValid())
423       Записывает в StopColor значение FSVGImporterUtils::GetColorFromSVGString(StopColorAttribute->AsString())
426     Если (StopOpacityAttribute.IsValid())
428       Записывает в StopOpacity значение StopOpacityAttribute->AsFloat()
431     Объявляет — FSVGGradientStop GradientStop;
432     Записывает в GradientStop.Offset значение Offset
433     Записывает в GradientStop.StopColor значение StopColor
434     Записывает в GradientStop.StopOpacity значение StopOpacity
436     Вызывает GradientStops.Add(GradientStop)
438     Вызывает GradientStops.Append(GetGradientStops(Child.ToSharedRef()))
440   Иначе
442     Выходит из ближайшего цикла или switch — break;
446 Возвращает GradientStops
```

<a id="sym-901717"></a>

## FSVGImporterEditorUtils::CreateGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 449 · function

```
TSharedRef<FSVGGradientElement> FSVGImporterEditorUtils::CreateGradient(const FSVGAttributesMap & InAttributesMap,const TArray<FSVGGradientStop> & InGradientStops)
```

AST · строки 449–534

```
451 Объявляет — const TSharedPtr<FSVGRawAttribute> AttributeX1 = GetAttribute(SVGConstants::X1, InAttributesMap);
452 Объявляет — const TSharedPtr<FSVGRawAttribute> AttributeY1 = GetAttribute(SVGConstants::Y1, InAttributesMap);
453 Объявляет — const TSharedPtr<FSVGRawAttribute> AttributeX2 = GetAttribute(SVGConstants::X2, InAttributesMap);
454 Объявляет — const TSharedPtr<FSVGRawAttribute> AttributeY2 = GetAttribute(SVGConstants::Y2, InAttributesMap);
456 Объявляет — FString GradientUnitsStr;
457 Если (const TSharedPtr<FSVGRawAttribute> AttributeGradientUnits = GetAttribute(SVGConstants::GradientUnits, InAttributesMap))
459   Записывает в GradientUnitsStr значение AttributeGradientUnits->AsString()
462 Объявляет — FString Id;
463 Если (const TSharedPtr<FSVGRawAttribute> AttributeId = GetAttribute(SVGConstants::Id, InAttributesMap))
465   Записывает в Id значение AttributeId->AsString()
468 Объявляет — ESVGGradientPointUnit GradientUnit = ESVGGradientPointUnit::ObjectBoundingBox;
469 Если (!GradientUnitsStr.IsEmpty())
471   Если (GradientUnitsStr == SVGConstants::UserSpaceOnUse)
473     Записывает в GradientUnit значение ESVGGradientPointUnit::ObjectBoundingBox
475   Иначе
475     Если (GradientUnitsStr == SVGConstants::ObjectBoundingBox)
477       Записывает в GradientUnit значение ESVGGradientPointUnit::UserSpaceOnUse
481 Объявляет — float X1 = 0.0f;
482 Объявляет — float Y1 = 0.0f;
483 Объявляет — float X2 = 0.0f;
484 Объявляет — float Y2 = 0.0f;
486 Если (GradientUnit == ESVGGradientPointUnit::ObjectBoundingBox)
488   Если (AttributeX1)
490     Вызывает AttributeX1->AsFloatWithSuffix(SVGConstants::Percentage, X1)
493   Если (AttributeY1)
495     Вызывает AttributeY1->AsFloatWithSuffix(SVGConstants::Percentage, Y1)
498   Если (AttributeX2)
500     Вызывает AttributeX2->AsFloatWithSuffix(SVGConstants::Percentage, X2)
503   Если (AttributeY2)
505     Вызывает AttributeY2->AsFloatWithSuffix(SVGConstants::Percentage, Y2)
508 Иначе
510   Если (AttributeX1)
512     Записывает в X1 значение AttributeX1->AsFloat()
515   Если (AttributeY1)
517     Записывает в Y1 значение AttributeY1->AsFloat()
520   Если (AttributeX2)
522     Записывает в X2 значение AttributeX2->AsFloat()
525   Если (AttributeY2)
527     Записывает в Y2 значение AttributeY2->AsFloat()
531 Объявляет — FSVGGradient LinearGradient(Id, GradientUnit, FVector2D(X1, Y1), FVector2D(X2, Y2), InGradientStops);
533 Возвращает MakeShared<FSVGGradientElement>(LinearGradient)
```

<a id="sym-901718"></a>

## FSVGImporterEditorUtils::CreateCircle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 536 · function

```
TSharedRef<FSVGCircle> FSVGImporterEditorUtils::CreateCircle(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 536–545

```
538 Объявляет — float Cx;
539 Объявляет — float Cy;
540 Вызывает GetCxAndCy(InAttributesMap, Cx, Cy)
542 Объявляет — const float R = GetR(InAttributesMap);
544 Возвращает MakeShared<FSVGCircle>(Cx, Cy, R)
```

<a id="sym-901719"></a>

## FSVGImporterEditorUtils::CreateEllipse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 547 · function

```
TSharedRef<FSVGEllipse> FSVGImporterEditorUtils::CreateEllipse(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 547–558

```
549 Объявляет — float Cx;
550 Объявляет — float Cy;
551 Вызывает GetCxAndCy(InAttributesMap, Cx, Cy)
553 Объявляет — float Rx;
554 Объявляет — float Ry;
555 Вызывает GetRxAndRy(InAttributesMap, Rx, Ry)
557 Возвращает MakeShared<FSVGEllipse>(Cx, Cy, Rx, Ry)
```

<a id="sym-901720"></a>

## FSVGImporterEditorUtils::CreateRectangle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 560 · function

```
TSharedRef<FSVGRectangle> FSVGImporterEditorUtils::CreateRectangle(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 560–575

```
562 Объявляет — float X;
563 Объявляет — float Y;
564 Вызывает GetXAndY(InAttributesMap, X, Y)
566 Объявляет — float Width;
567 Объявляет — float Height;
568 Вызывает GetWidthAndHeight(InAttributesMap, Width, Height)
570 Объявляет — float Rx;
571 Объявляет — float Ry;
572 Вызывает GetRxAndRy(InAttributesMap, Rx, Ry)
574 Возвращает MakeShared<FSVGRectangle>(X, Y, Width, Height, Rx, Ry)
```

<a id="sym-901721"></a>

## FSVGImporterEditorUtils::CreateLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 577 · function

```
TSharedRef<FSVGLine> FSVGImporterEditorUtils::CreateLine(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 577–596

```
579 Объявляет — const TSharedPtr<FSVGRawAttribute> AttributeX1 = GetAttribute(SVGConstants::X1, InAttributesMap);
580 Объявляет — const TSharedPtr<FSVGRawAttribute> AttributeY1 = GetAttribute(SVGConstants::Y1, InAttributesMap);
581 Объявляет — const TSharedPtr<FSVGRawAttribute> AttributeX2 = GetAttribute(SVGConstants::X2, InAttributesMap);
582 Объявляет — const TSharedPtr<FSVGRawAttribute> AttributeY2 = GetAttribute(SVGConstants::Y2, InAttributesMap);
584 Объявляет — const float X1 = AttributeX1->AsFloat();
585 Объявляет — const float Y1 = AttributeY1->AsFloat();
586 Объявляет — const float X2 = AttributeX2->AsFloat();
587 Объявляет — const float Y2 = AttributeY2->AsFloat();
589 Объявляет — float PathLength = 0.0f;
590 Если (const TSharedPtr<FSVGRawAttribute> AttributePathLength = GetAttribute(SVGConstants::PathLength, InAttributesMap))
592   Записывает в PathLength значение AttributePathLength->AsFloat()
595 Возвращает MakeShared<FSVGLine>(PathLength, X1, Y1, X2, Y2)
```

<a id="sym-901722"></a>

## FSVGImporterEditorUtils::CreatePolyLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 598 · function

```
TSharedRef<FSVGPolyLine> FSVGImporterEditorUtils::CreatePolyLine(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 598–614

```
600 Объявляет — TArray<FVector2D> Points;
601 Если (const TSharedPtr<FSVGRawAttribute> AttributePoints = GetAttribute(SVGConstants::Points, InAttributesMap))
603   Вызывает AttributePoints->AsPoints(Points)
606 Объявляет — float PathLength = 0.0f;
608 Если (const TSharedPtr<FSVGRawAttribute> AttributePathLength = GetAttribute(SVGConstants::PathLength, InAttributesMap))
610   Записывает в PathLength значение AttributePathLength->AsFloat()
613 Возвращает MakeShared<FSVGPolyLine>(PathLength, Points)
```

<a id="sym-901723"></a>

## FSVGImporterEditorUtils::CreatePolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 616 · function

```
TSharedRef<FSVGPolygon> FSVGImporterEditorUtils::CreatePolygon(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 616–632

```
618 Объявляет — TArray<FVector2D> Points;
619 Если (const TSharedPtr<FSVGRawAttribute> AttributePoints = GetAttribute(SVGConstants::Points, InAttributesMap))
621   Вызывает AttributePoints->AsPoints(Points)
624 Объявляет — float PathLength = 0.0;
626 Если (const TSharedPtr<FSVGRawAttribute> AttributePathLength = GetAttribute(SVGConstants::PathLength, InAttributesMap))
628   Записывает в PathLength значение AttributePathLength->AsFloat()
631 Возвращает MakeShared<FSVGPolygon>(PathLength, Points)
```

<a id="sym-901724"></a>

## FSVGImporterEditorUtils::CreatePath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 634 · function

```
TSharedRef<FSVGPath> FSVGImporterEditorUtils::CreatePath(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 634–650

```
636 Объявляет — float PathLength = 0.0f;
638 Если (const TSharedPtr<FSVGRawAttribute> AttributePathLength = GetAttribute(SVGConstants::PathLength, InAttributesMap))
640   Записывает в PathLength значение AttributePathLength->AsFloat()
643 Объявляет — TArray<TArray<FSVGPathCommand>> Paths;
644 Если (const TSharedPtr<FSVGRawAttribute> Attributed = GetAttribute(SVGConstants::D, InAttributesMap))
646   Записывает в Paths значение Attributed->AsPathCommands()
649 Возвращает MakeShared<FSVGPath>(Paths, PathLength)
```

<a id="sym-901725"></a>

## FSVGImporterEditorUtils::HasAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 652 · function

```
bool FSVGImporterEditorUtils::HasAttribute(const FName InAttributeName,const FSVGAttributesMap & InAttributes)
```

Возвращает результат InAttributes.Contains с аргументами InAttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–655

```
654 Возвращает InAttributes.Contains(InAttributeName)
```

<a id="sym-901726"></a>

## FSVGImporterEditorUtils::GetAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 657 · function

```
TSharedPtr<FSVGRawAttribute> FSVGImporterEditorUtils::GetAttribute(const FName InAttributeName,const FSVGAttributesMap & InAttributes)
```

AST · строки 657–665

```
659 Если (const TSharedPtr<FSVGRawAttribute>* Attribute = InAttributes.Find(InAttributeName))
661   Возвращает *Attribute
664 Возвращает nullptr
```

<a id="sym-901727"></a>

## FSVGImporterEditorUtils::GetRxAndRy

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 667 · function

```
void FSVGImporterEditorUtils::GetRxAndRy(const FSVGAttributesMap & InAttributesMap,float & OutRx,float & OutRy)
```

AST · строки 667–681

```
669 Записывает в OutRx значение 0.0f
670 Записывает в OutRy значение 0.0f
672 Если (const TSharedPtr<FSVGRawAttribute> Rx = GetAttribute(SVGConstants::RX, InAttributesMap))
674   Записывает в OutRx значение Rx->AsFloat()
677 Если (const TSharedPtr<FSVGRawAttribute> Ry = GetAttribute(SVGConstants::RY, InAttributesMap))
679   Записывает в OutRy значение Ry->AsFloat()
```

<a id="sym-901728"></a>

## FSVGImporterEditorUtils::GetCxAndCy

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 683 · function

```
void FSVGImporterEditorUtils::GetCxAndCy(const FSVGAttributesMap & InAttributesMap,float & OutCx,float & OutCy)
```

AST · строки 683–687

```
685 Записывает в OutCx значение GetCx(InAttributesMap)
686 Записывает в OutCy значение GetCy(InAttributesMap)
```

<a id="sym-901729"></a>

## FSVGImporterEditorUtils::GetXAndY

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 689 · function

```
void FSVGImporterEditorUtils::GetXAndY(const FSVGAttributesMap & InAttributesMap,float & OutX,float & OutY)
```

AST · строки 689–693

```
691 Записывает в OutX значение GetX(InAttributesMap)
692 Записывает в OutY значение GetY(InAttributesMap)
```

<a id="sym-901730"></a>

## FSVGImporterEditorUtils::GetWidthAndHeight

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 695 · function

```
void FSVGImporterEditorUtils::GetWidthAndHeight(const FSVGAttributesMap & InAttributesMap,float & OutWidth,float & OutHeight)
```

AST · строки 695–699

```
697 Записывает в OutWidth значение GetWidth(InAttributesMap)
698 Записывает в OutHeight значение GetHeight(InAttributesMap)
```

<a id="sym-901731"></a>

## FSVGImporterEditorUtils::GetCx

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 701 · function

```
float FSVGImporterEditorUtils::GetCx(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 701–709

```
703 Если (const TSharedPtr<FSVGRawAttribute> Cx = GetAttribute(SVGConstants::CX, InAttributesMap))
705   Возвращает Cx->AsFloat()
708 Возвращает 0.0f
```

<a id="sym-901732"></a>

## FSVGImporterEditorUtils::GetCy

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 711 · function

```
float FSVGImporterEditorUtils::GetCy(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 711–719

```
713 Если (const TSharedPtr<FSVGRawAttribute> Cy = GetAttribute(SVGConstants::CY, InAttributesMap))
715   Возвращает Cy->AsFloat()
718 Возвращает 0.0f
```

<a id="sym-901733"></a>

## FSVGImporterEditorUtils::GetR

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 721 · function

```
float FSVGImporterEditorUtils::GetR(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 721–729

```
723 Если (const TSharedPtr<FSVGRawAttribute> R = GetAttribute(SVGConstants::R, InAttributesMap))
725   Возвращает R->AsFloat()
728 Возвращает 0.0f
```

<a id="sym-901734"></a>

## FSVGImporterEditorUtils::GetX

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 731 · function

```
float FSVGImporterEditorUtils::GetX(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 731–739

```
733 Если (const TSharedPtr<FSVGRawAttribute> X = GetAttribute(SVGConstants::X, InAttributesMap))
735   Возвращает X->AsFloat()
738 Возвращает 0.0f
```

<a id="sym-901735"></a>

## FSVGImporterEditorUtils::GetY

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 741 · function

```
float FSVGImporterEditorUtils::GetY(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 741–749

```
743 Если (const TSharedPtr<FSVGRawAttribute> Y = GetAttribute(SVGConstants::Y, InAttributesMap))
745   Возвращает Y->AsFloat()
748 Возвращает 0.0f
```

<a id="sym-901736"></a>

## FSVGImporterEditorUtils::GetWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 751 · function

```
float FSVGImporterEditorUtils::GetWidth(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 751–759

```
753 Если (const TSharedPtr<FSVGRawAttribute> Width = GetAttribute(SVGConstants::Width, InAttributesMap))
755   Возвращает Width->AsFloat()
758 Возвращает 0.0f
```

<a id="sym-901737"></a>

## FSVGImporterEditorUtils::GetHeight

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 761 · function

```
float FSVGImporterEditorUtils::GetHeight(const FSVGAttributesMap & InAttributesMap)
```

AST · строки 761–769

```
763 Если (const TSharedPtr<FSVGRawAttribute> Height = GetAttribute(SVGConstants::Height, InAttributesMap))
765   Возвращает Height->AsFloat()
768 Возвращает 0.0f
```

<a id="sym-901738"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::HasStyleClass

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 771 · function

```
bool FSVGImporterEditorUtils::FSVGParsedElements::HasStyleClass(const FString & InClassName) const
```

Возвращает результат StyledGraphicsElementsMap.Contains с аргументами InClassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 771–774

```
773 Возвращает StyledGraphicsElementsMap.Contains(InClassName)
```

<a id="sym-901739"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::HasGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 776 · function

```
bool FSVGImporterEditorUtils::FSVGParsedElements::HasGradient(const FString & InGradientID) const
```

Возвращает результат GradientGraphicsElementsMap.Contains с аргументами InGradientID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 776–779

```
778 Возвращает GradientGraphicsElementsMap.Contains(InGradientID)
```

<a id="sym-901740"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::GetOutElements

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 781 · function

```
const TArray<TSharedRef<FSVGBaseElement>> & FSVGImporterEditorUtils::FSVGParsedElements::GetOutElements() const
```

Границы Ctags · строки 781–790

```
783 Если (!bStyleHaveBeenApplied || !bGradientsHaveBeenApplied)
785   Объявляет — FSVGParsedElements* This = const_cast<FSVGParsedElements*>(this);
786   Вызывает This->ApplyPendingData()
789 Возвращает OutElements
```

<a id="sym-901741"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::MarkIfMissingStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 792 · function

```
void FSVGImporterEditorUtils::FSVGParsedElements::MarkIfMissingStyle(const TSharedRef<FSVGGraphicsElement> & InGraphicElement)
```

Границы Ctags · строки 792–810

```
794 Объявляет — const FString& StyleClassName = InGraphicElement->GetStyleClassName();
796 Если (StyleClassName.IsEmpty())
798   Завершает вызов без значения
801 Если (!HasStyleClass(StyleClassName))
803   Вызывает StyledGraphicsElementsMap.Add(StyleClassName)
808 Вызывает StyledGraphicsElementsMap[StyleClassName].AddUnique(InGraphicElement)
809 Записывает в bStyleHaveBeenApplied значение false
```

<a id="sym-901742"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::MarkIfMissingGradients

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 812 · function

```
void FSVGImporterEditorUtils::FSVGParsedElements::MarkIfMissingGradients(const TSharedRef<FSVGGraphicsElement> & InGraphicElement)
```

Границы Ctags · строки 812–839

```
814 Если (InGraphicElement->HasFillGradientID())
816   Объявляет — const FString& FillGradientId = InGraphicElement->GetFillGradientID();
818   Если (!HasGradient(FillGradientId))
820     Вызывает GradientGraphicsElementsMap.Add(FillGradientId)
823   Вызывает GradientGraphicsElementsMap[FillGradientId].AddUnique(InGraphicElement)
824   Записывает в bGradientsHaveBeenApplied значение false
827 Если (InGraphicElement->HasStrokeGradientID())
829   Объявляет — const FString& StrokeGradientId = InGraphicElement->GetStrokeGradientID();
831   Если (!HasGradient(StrokeGradientId))
833     Вызывает GradientGraphicsElementsMap.Add(StrokeGradientId)
836   Вызывает GradientGraphicsElementsMap[StrokeGradientId].AddUnique(InGraphicElement)
837   Записывает в bGradientsHaveBeenApplied значение false
```

<a id="sym-901743"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::AddElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 841 · function

```
void FSVGImporterEditorUtils::FSVGParsedElements::AddElement(const TSharedRef<FSVGBaseElement> & InElement)
```

Границы Ctags · строки 841–852

```
843 Вызывает OutElements.Add(InElement)
845 Если (InElement->IsGraphicElement())
847   Объявляет — const TSharedRef<FSVGGraphicsElement> AsGraphicElement = StaticCastSharedRef<FSVGGraphicsElement>(InElement);
849   Вызывает MarkIfMissingStyle(AsGraphicElement)
850   Вызывает MarkIfMissingGradients(AsGraphicElement)
```

<a id="sym-901744"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::AddStyleElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 854 · function

```
void FSVGImporterEditorUtils::FSVGParsedElements::AddStyleElement(const TSharedRef<FSVGStyleElement> & InStyle)
```

Границы Ctags · строки 854–858

```
856 Вызывает StyleElements.Add(InStyle)
857 Записывает в bStyleHaveBeenApplied значение false
```

<a id="sym-901745"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::AddGradientElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 860 · function

```
void FSVGImporterEditorUtils::FSVGParsedElements::AddGradientElement(const TSharedRef<FSVGGradientElement> & InGradientElement)
```

Границы Ctags · строки 860–864

```
862 Вызывает GradientElements.Add(InGradientElement)
863 Записывает в bGradientsHaveBeenApplied значение false
```

<a id="sym-901746"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::ApplyStyles

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 866 · function

```
void FSVGImporterEditorUtils::FSVGParsedElements::ApplyStyles()
```

Границы Ctags · строки 866–896

```
868 Если (bStyleHaveBeenApplied)
870   Завершает вызов без значения
874 Записывает в bStyleHaveBeenApplied значение true
876 Если (StyleElements.IsEmpty())
878   Завершает вызов без значения
881 Перебор — for (const TPair<FString, TArray<TSharedRef<FSVGGraphicsElement>>>& StyledGraphicsElementsPair : StyledGraphicsElementsMap)
883   Перебор — for (const TSharedRef<FSVGGraphicsElement>& GraphicsElement : StyledGraphicsElementsPair.Value)
885     Перебор — for (const TSharedRef<FSVGStyleElement>& StyleElem : StyleElements)
887       Объявляет — FSVGStyle Style;
889       Если (StyleElem->GetStyleByClassName(GraphicsElement->GetStyleClassName(), Style))
891         Вызывает GraphicsElement->SetStyle(Style)
```

<a id="sym-901747"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::ApplyGradients

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 898 · function

```
void FSVGImporterEditorUtils::FSVGParsedElements::ApplyGradients()
```

Границы Ctags · строки 898–936

```
900 Если (bGradientsHaveBeenApplied)
902   Завершает вызов без значения
906 Записывает в bGradientsHaveBeenApplied значение true
908 Если (GradientElements.IsEmpty())
910   Завершает вызов без значения
913 Перебор — for (const TPair<FString, TArray<TSharedRef<FSVGGraphicsElement>>>& GradientGraphicsElementsPair : GradientGraphicsElementsMap)
915   Перебор — for (const TSharedRef<FSVGGraphicsElement>& GraphicsElement : GradientGraphicsElementsPair.Value)
917     Перебор — for (const TSharedRef<FSVGGradientElement>& GradientElement : GradientElements)
919       Объявляет — FSVGGradient Gradient;
921       Если (GradientElement->HasID())
923         Если (GraphicsElement->GetFillGradientID() == GradientElement->GetID())
925           Вызывает GraphicsElement->SetFillGradient(GradientElement->Gradient)
928         Если (GraphicsElement->GetStrokeGradientID() == GradientElement->GetID())
930           Вызывает GraphicsElement->SetStrokeGradient(GradientElement->Gradient)
```

<a id="sym-901748"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::MarkHiddenElements

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 938 · function

```
void FSVGImporterEditorUtils::FSVGParsedElements::MarkHiddenElements()
```

Границы Ctags · строки 938–955

```
940 Перебор — for (const TSharedRef<FSVGBaseElement>& Element : OutElements)
942   Если (Element->Type == ESVGElementType::Group)
944     Объявляет — const TSharedRef<FSVGGroupElement> GroupElement = StaticCastSharedRef<FSVGGroupElement>(Element);
946     Если (!GroupElement->IsVisible())
948       Перебор — for (const TSharedRef<FSVGGraphicsElement>& ChildElement : GroupElement->Children)
950         Вызывает ChildElement->Hide()
```

<a id="sym-901749"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::ApplyPendingData

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.cpp, строка 957 · function

```
void FSVGImporterEditorUtils::FSVGParsedElements::ApplyPendingData()
```

Границы Ctags · строки 957–962

```
959 Вызывает ApplyStyles()
960 Вызывает ApplyGradients()
961 Вызывает MarkHiddenElements()
```

<a id="sym-901750"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::GetOutElements

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 35 · prototype

```
const TArray<TSharedRef<FSVGBaseElement>> & FSVGImporterEditorUtils::FSVGParsedElements::GetOutElements() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901740)

Комментарий исходника

```
Get all parsed SVG elements. Will also call ApplyStyle() if needed, so that CSS style classes are applied to elements requiring it
```

<a id="sym-901751"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::AddElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 38 · prototype

```
void FSVGImporterEditorUtils::FSVGParsedElements::AddElement(const TSharedRef<FSVGBaseElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901743)

Комментарий исходника

```
Register a parsed SVG Element. If needed, style class info can be applied at the end of parsing by calling ApplyStyles()
```

<a id="sym-901752"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::AddStyleElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 41 · prototype

```
void FSVGImporterEditorUtils::FSVGParsedElements::AddStyleElement(const TSharedRef<FSVGStyleElement> & InStyle)
```

[Разбор связанной реализации](symbols-0902.md#sym-901744)

Комментарий исходника

```
Register a Style Element to be applied later via ApplyStyles()
```

<a id="sym-901753"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::AddGradientElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 44 · prototype

```
void FSVGImporterEditorUtils::FSVGParsedElements::AddGradientElement(const TSharedRef<FSVGGradientElement> & InGradientElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901745)

Комментарий исходника

```
Register a Gradient Element to be applied later
```

<a id="sym-901754"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::ApplyStyles

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 48 · prototype

```
void FSVGImporterEditorUtils::FSVGParsedElements::ApplyStyles()
```

[Разбор связанной реализации](symbols-0902.md#sym-901746)

Комментарий исходника

```
Apply Style Elements to Parsed Graphics Elements, as needed
```

<a id="sym-901755"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::ApplyGradients

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 51 · prototype

```
void FSVGImporterEditorUtils::FSVGParsedElements::ApplyGradients()
```

[Разбор связанной реализации](symbols-0902.md#sym-901747)

Комментарий исходника

```
Apply gradients, as needed
```

<a id="sym-901756"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::MarkHiddenElements

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 54 · prototype

```
void FSVGImporterEditorUtils::FSVGParsedElements::MarkHiddenElements()
```

[Разбор связанной реализации](symbols-0902.md#sym-901748)

Комментарий исходника

```
Marks shapes as non visible, based on the "Display" attribute
```

<a id="sym-901757"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::ApplyPendingData

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 57 · prototype

```
void FSVGImporterEditorUtils::FSVGParsedElements::ApplyPendingData()
```

[Разбор связанной реализации](symbols-0902.md#sym-901749)

Комментарий исходника

```
Applies all pending data (e.g. styles, gradients, visibility)
```

<a id="sym-901758"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::HasStyleClass

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 60 · prototype

```
bool FSVGImporterEditorUtils::FSVGParsedElements::HasStyleClass(const FString & InClassName) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901738)

Комментарий исходника

```
Checks whether the specified Class is available
```

<a id="sym-901759"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::HasGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 63 · prototype

```
bool FSVGImporterEditorUtils::FSVGParsedElements::HasGradient(const FString & InGradientID) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901739)

Комментарий исходника

```
Checks whether the specified Gradient is available
```

<a id="sym-901760"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::MarkIfMissingStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 66 · prototype

```
void FSVGImporterEditorUtils::FSVGParsedElements::MarkIfMissingStyle(const TSharedRef<FSVGGraphicsElement> & InGraphicElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901741)

Комментарий исходника

```
If the specified Element needs a style class which is not available yet, let's register it for later update
```

<a id="sym-901761"></a>

## FSVGImporterEditorUtils::FSVGParsedElements::MarkIfMissingGradients

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 69 · prototype

```
void FSVGImporterEditorUtils::FSVGParsedElements::MarkIfMissingGradients(const TSharedRef<FSVGGraphicsElement> & InGraphicElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901742)

Комментарий исходника

```
If the specified Element needs a gradient which is not available yet, let's register it for later update
```

<a id="sym-901762"></a>

## FSVGImporterEditorUtils::CreateSVGDataFromTextBuffer

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 103 · prototype

```
USVGData * FSVGImporterEditorUtils::CreateSVGDataFromTextBuffer(const FString & InSVGTextBuffer,UObject * InOuter,const FName InName,EObjectFlags InFlags,const FString & InSVGFileName=TEXT (""))
```

[Разбор связанной реализации](symbols-0902.md#sym-901693)

Комментарий исходника

```
Creates a new SVGData from the specified Text Buffer
@param InSVGTextBuffer Text buffer containing the SVG text
@param InOuter Outer for the newly created SVGData
@param InName Name for the SVGData Object
@param InFlags Desired Object Flags
@param InSVGFileName If the SVG Text buffer is taken from a file, it is possible specify here its name
@return the newly created SVGData. Can be nullptr if parsing of SVG text buffer fails.
```

<a id="sym-901763"></a>

## FSVGImporterEditorUtils::RefreshSVGDataFromTextBuffer

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 111 · prototype

```
bool FSVGImporterEditorUtils::RefreshSVGDataFromTextBuffer(USVGData * InSVGData,const FString & InSVGTextBuffer)
```

[Разбор связанной реализации](symbols-0902.md#sym-901694)

Комментарий исходника

```
Refresh an existing SVGData using the specified Text Buffer
@param InSVGData The SVGData object to update
@param InSVGTextBuffer Text buffer containing the SVG text
@return the newly created SVGData. Can be nullptr if parsing of SVG text buffer fails.
```

<a id="sym-901764"></a>

## FSVGImporterEditorUtils::GetInitializerFromSVGData

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 120 · prototype

```
TSharedPtr<FSVGDataInitializer> FSVGImporterEditorUtils::GetInitializerFromSVGData(const FString & InSVGTextBuffer,const FString & InSVGFileName=TEXT (""))
```

[Разбор связанной реализации](symbols-0902.md#sym-901692)

Комментарий исходника

```
Creates a SVGDataInitializer struct which can be used to initialize a new SVGData, or refresh a new one
@param InSVGTextBuffer Text buffer containing the SVG text
@param InSVGFileName If the SVG Text buffer is taken from a file, it is possible specify here its name
@return the FSVGDataInitializer. It will contain the hierarchy of SVG Elements needed to properly setup SVGData objects,
the content of the SVG, and the filename, when available.
```

<a id="sym-901765"></a>

## FSVGImporterEditorUtils::ParseRootRawElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 127 · prototype

```
void FSVGImporterEditorUtils::ParseRootRawElement(const TSharedRef<FSVGRawElement> & InRootElement,FSVGParsedElements & OutParsedElements)
```

[Разбор связанной реализации](symbols-0902.md#sym-901695)

Комментарий исходника

```
Converts the hierarchy starting from the specified SVG Raw Element to a list of more specialized SVG Base Elements which can be used to generate geometry
@param InRootElement the SVG root element obtained after parsing an SVG Text Buffer
@param OutParsedElements the output struct of SVG Parsed Elements. New Elements and required data (e.g. style information) will be added to this list.
```

<a id="sym-901766"></a>

## FSVGImporterEditorUtils::ParseSVGElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 136 · prototype

```
void FSVGImporterEditorUtils::ParseSVGElement(const TSharedRef<FSVGRawElement> & InElement,FSVGParsedElements & OutParsedElements,TSharedPtr<FSVGBaseElement> InParent)
```

[Разбор связанной реализации](symbols-0902.md#sym-901698)

Комментарий исходника

```
Converts the hierarchy starting from the specified SVG Raw Element to a list of more specialized SVG Base Elements which can be used to generate geometry
@param InElement the SVG element to parse
@param OutParsedElements the output struct of SVG Parsed Elements. New Elements and required data (e.g. style information) will be added to this list.
@param InParent the parent of the specified Element. Can be null (e.g. when parsing root elements)
```

<a id="sym-901767"></a>

## FSVGImporterEditorUtils::CreateSVGElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 143 · prototype

```
TSharedRef<FSVGBaseElement> FSVGImporterEditorUtils::CreateSVGElement(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901696)

Комментарий исходника

```
Will create a specialized SVG Base Element. Specialization will be based on the current arguments of the specified Raw Element.
@param InElement the SVG element from which the specialized Element will be created
@return the newly created Base Element
```

<a id="sym-901768"></a>

## FSVGImporterEditorUtils::SetGraphicsElementCommonValues

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 151 · prototype

```
void FSVGImporterEditorUtils::SetGraphicsElementCommonValues(const TSharedPtr<FSVGGraphicsElement> & InGraphicalElement,const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901697)

Комментарий исходника

```
Graphical SVG Elements share a common set of attributes.
This function will set those attributes, where possible, using the specified Attributes Map
@param InGraphicalElement the element to update
@param InAttributesMap the attributes used to update the Graphical Element
```

<a id="sym-901769"></a>

## FSVGImporterEditorUtils::IsValidGroup

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 154 · prototype

```
bool FSVGImporterEditorUtils::IsValidGroup(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901699)

Комментарий исходника

```
Is this Raw Element a Group?
```

<a id="sym-901770"></a>

## FSVGImporterEditorUtils::IsValidSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 157 · prototype

```
bool FSVGImporterEditorUtils::IsValidSVG(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901700)

Комментарий исходника

```
Is this Raw Element an SVG?
```

<a id="sym-901771"></a>

## FSVGImporterEditorUtils::IsValidStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 160 · prototype

```
bool FSVGImporterEditorUtils::IsValidStyle(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901701)

Комментарий исходника

```
Is this Raw Element a Style?
```

<a id="sym-901772"></a>

## FSVGImporterEditorUtils::IsValidClipPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 163 · prototype

```
bool FSVGImporterEditorUtils::IsValidClipPath(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901702)

Комментарий исходника

```
Is this Raw Element a Clip Path?
```

<a id="sym-901773"></a>

## FSVGImporterEditorUtils::IsValidLinearGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 166 · prototype

```
bool FSVGImporterEditorUtils::IsValidLinearGradient(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901703)

Комментарий исходника

```
Is this Raw Element a Linear Gradient?
```

<a id="sym-901774"></a>

## FSVGImporterEditorUtils::IsValidRadialGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 169 · prototype

```
bool FSVGImporterEditorUtils::IsValidRadialGradient(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901704)

Комментарий исходника

```
Is this Raw Element a Radial Gradient?
```

<a id="sym-901775"></a>

## FSVGImporterEditorUtils::IsValidCircle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 172 · prototype

```
bool FSVGImporterEditorUtils::IsValidCircle(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901705)

Комментарий исходника

```
Is this Raw Element a Circle?
```

<a id="sym-901776"></a>

## FSVGImporterEditorUtils::IsValidEllipse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 175 · prototype

```
bool FSVGImporterEditorUtils::IsValidEllipse(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901706)

Комментарий исходника

```
Is this Raw Element an Ellipse?
```

<a id="sym-901777"></a>

## FSVGImporterEditorUtils::IsValidRectangle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 178 · prototype

```
bool FSVGImporterEditorUtils::IsValidRectangle(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901707)

Комментарий исходника

```
Is this Raw Element a Rectangle?
```

<a id="sym-901778"></a>

## FSVGImporterEditorUtils::IsValidLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 181 · prototype

```
bool FSVGImporterEditorUtils::IsValidLine(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901708)

Комментарий исходника

```
Is this Raw Element a Line?
```

<a id="sym-901779"></a>

## FSVGImporterEditorUtils::IsValidPolyLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 184 · prototype

```
bool FSVGImporterEditorUtils::IsValidPolyLine(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901709)

Комментарий исходника

```
Is this Raw Element a Poly Line?
```

<a id="sym-901780"></a>

## FSVGImporterEditorUtils::IsValidPolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 187 · prototype

```
bool FSVGImporterEditorUtils::IsValidPolygon(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901710)

Комментарий исходника

```
Is this Raw Element a Polygon?
```

<a id="sym-901781"></a>

## FSVGImporterEditorUtils::IsValidPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 190 · prototype

```
bool FSVGImporterEditorUtils::IsValidPath(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901711)

Комментарий исходника

```
Is this Raw Element a Path?
```

<a id="sym-901782"></a>

## FSVGImporterEditorUtils::CreateSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 193 · prototype

```
TSharedRef<FSVGMainElement> FSVGImporterEditorUtils::CreateSVG()
```

[Разбор связанной реализации](symbols-0902.md#sym-901712)

Комментарий исходника

```
Creates an SVG Element
```

<a id="sym-901783"></a>

## FSVGImporterEditorUtils::CreateGroup

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 196 · prototype

```
TSharedRef<FSVGGroupElement> FSVGImporterEditorUtils::CreateGroup(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901713)

Комментарий исходника

```
Creates a Group Element using the specified Attributes and Outer
```

<a id="sym-901784"></a>

## FSVGImporterEditorUtils::CreateClipPath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 199 · prototype

```
TSharedRef<FSVGClipPath> FSVGImporterEditorUtils::CreateClipPath()
```

[Разбор связанной реализации](symbols-0902.md#sym-901714)

Комментарий исходника

```
Creates a Path Element
```

<a id="sym-901785"></a>

## FSVGImporterEditorUtils::CreateStyle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 202 · prototype

```
TSharedRef<FSVGStyleElement> FSVGImporterEditorUtils::CreateStyle(const FString & InCSS_String)
```

[Разбор связанной реализации](symbols-0902.md#sym-901715)

Комментарий исходника

```
Creates a Style Element using the specified CSS String and Outer
```

<a id="sym-901786"></a>

## FSVGImporterEditorUtils::GetGradientStops

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 205 · prototype

```
TArray<FSVGGradientStop> FSVGImporterEditorUtils::GetGradientStops(const TSharedRef<FSVGRawElement> & InElement)
```

[Разбор связанной реализации](symbols-0902.md#sym-901716)

Комментарий исходника

```
Retrieve the list of gradient stops from the specified Elements, if any
```

<a id="sym-901787"></a>

## FSVGImporterEditorUtils::CreateGradient

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 208 · prototype

```
TSharedRef<FSVGGradientElement> FSVGImporterEditorUtils::CreateGradient(const FSVGAttributesMap & InAttributesMap,const TArray<FSVGGradientStop> & InGradientStops)
```

[Разбор связанной реализации](symbols-0902.md#sym-901717)

Комментарий исходника

```
Creates a Gradient Element
```

<a id="sym-901788"></a>

## FSVGImporterEditorUtils::CreateCircle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 211 · prototype

```
TSharedRef<FSVGCircle> FSVGImporterEditorUtils::CreateCircle(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901718)

Комментарий исходника

```
Creates a Circle Element using the specified Attributes and Outer
```

<a id="sym-901789"></a>

## FSVGImporterEditorUtils::CreateEllipse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 214 · prototype

```
TSharedRef<FSVGEllipse> FSVGImporterEditorUtils::CreateEllipse(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901719)

Комментарий исходника

```
Creates an Ellipse Element using the specified Attributes and Outer
```

<a id="sym-901790"></a>

## FSVGImporterEditorUtils::CreateRectangle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 217 · prototype

```
TSharedRef<FSVGRectangle> FSVGImporterEditorUtils::CreateRectangle(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901720)

Комментарий исходника

```
Creates a Rectangle Element using the specified Attributes and Outer
```

<a id="sym-901791"></a>

## FSVGImporterEditorUtils::CreateLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 220 · prototype

```
TSharedRef<FSVGLine> FSVGImporterEditorUtils::CreateLine(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901721)

Комментарий исходника

```
Creates a Line Element using the specified Attributes and Outer
```

<a id="sym-901792"></a>

## FSVGImporterEditorUtils::CreatePolyLine

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 223 · prototype

```
TSharedRef<FSVGPolyLine> FSVGImporterEditorUtils::CreatePolyLine(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901722)

Комментарий исходника

```
Creates a Poly Line Elemen using the specified Attributes and Outer
```

<a id="sym-901793"></a>

## FSVGImporterEditorUtils::CreatePolygon

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 226 · prototype

```
TSharedRef<FSVGPolygon> FSVGImporterEditorUtils::CreatePolygon(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901723)

Комментарий исходника

```
Creates a Polygon Element using the specified Attributes and Outer
```

<a id="sym-901794"></a>

## FSVGImporterEditorUtils::CreatePath

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 229 · prototype

```
TSharedRef<FSVGPath> FSVGImporterEditorUtils::CreatePath(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901724)

Комментарий исходника

```
Creates a Path Element using the specified Attributes and Outer
```

<a id="sym-901795"></a>

## FSVGImporterEditorUtils::HasAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 232 · prototype

```
bool FSVGImporterEditorUtils::HasAttribute(const FName InAttributeName,const FSVGAttributesMap & InAttributes)
```

[Разбор связанной реализации](symbols-0902.md#sym-901725)

Комментарий исходника

```
Checks if the specified Attributes map contains an Attribute
```

<a id="sym-901796"></a>

## FSVGImporterEditorUtils::GetAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 235 · prototype

```
TSharedPtr<FSVGRawAttribute> FSVGImporterEditorUtils::GetAttribute(const FName InAttributeName,const FSVGAttributesMap & InAttributes)
```

[Разбор связанной реализации](symbols-0902.md#sym-901726)

Комментарий исходника

```
Returns the specified Attribute from the specified Attributes Map
```

<a id="sym-901797"></a>

## FSVGImporterEditorUtils::GetRxAndRy

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 244 · prototype

```
void FSVGImporterEditorUtils::GetRxAndRy(const FSVGAttributesMap & InAttributesMap,float & OutRx,float & OutRy)
```

[Разбор связанной реализации](symbols-0902.md#sym-901727)

Комментарий исходника

```
Get Horizontal and Vertical Radius Values from the specified AttributesMap, if available.

Rx and Ry default value is auto
When Rx is auto, the used radius is equal to the absolute length used for Ry (generates a circular arc)
If both Rx and Ry are auto, used value is 0
```

<a id="sym-901798"></a>

## FSVGImporterEditorUtils::GetCxAndCy

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 247 · prototype

```
void FSVGImporterEditorUtils::GetCxAndCy(const FSVGAttributesMap & InAttributesMap,float & OutCx,float & OutCy)
```

[Разбор связанной реализации](symbols-0902.md#sym-901728)

Комментарий исходника

```
Get both Cx and Cy Coordinates from the specified AttributesMap, if available
```

<a id="sym-901799"></a>

## FSVGImporterEditorUtils::GetXAndY

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 250 · prototype

```
void FSVGImporterEditorUtils::GetXAndY(const FSVGAttributesMap & InAttributesMap,float & OutX,float & OutY)
```

[Разбор связанной реализации](symbols-0902.md#sym-901729)

Комментарий исходника

```
Get both X and Y Coordinates from the specified AttributesMap, if available
```

<a id="sym-901800"></a>

## FSVGImporterEditorUtils::GetWidthAndHeight

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 253 · prototype

```
void FSVGImporterEditorUtils::GetWidthAndHeight(const FSVGAttributesMap & InAttributesMap,float & OutWidth,float & OutHeight)
```

[Разбор связанной реализации](symbols-0902.md#sym-901730)

Комментарий исходника

```
Get both Width and Height Coordinates from the specified AttributesMap, if available
```

<a id="sym-901801"></a>

## FSVGImporterEditorUtils::GetCx

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 256 · prototype

```
float FSVGImporterEditorUtils::GetCx(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901731)

Комментарий исходника

```
Get Horizontal Center Value from the specified AttributesMap, if available
```

<a id="sym-901802"></a>

## FSVGImporterEditorUtils::GetCy

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 259 · prototype

```
float FSVGImporterEditorUtils::GetCy(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901732)

Комментарий исходника

```
Get Vertical Center Value from the specified AttributesMap, if available
```

<a id="sym-901803"></a>

## FSVGImporterEditorUtils::GetR

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 262 · prototype

```
float FSVGImporterEditorUtils::GetR(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901733)

Комментарий исходника

```
Get Radius Value from the specified AttributesMap, if available
```

<a id="sym-901804"></a>

## FSVGImporterEditorUtils::GetX

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 265 · prototype

```
float FSVGImporterEditorUtils::GetX(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901734)

Комментарий исходника

```
Get Horizontal Coordinate Value from the specified AttributesMap, if available
```

<a id="sym-901805"></a>

## FSVGImporterEditorUtils::GetY

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 268 · prototype

```
float FSVGImporterEditorUtils::GetY(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901735)

Комментарий исходника

```
Get Vertical Coordinate Value from the specified AttributesMap, if available
```

<a id="sym-901806"></a>

## FSVGImporterEditorUtils::GetWidth

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 271 · prototype

```
float FSVGImporterEditorUtils::GetWidth(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901736)

Комментарий исходника

```
Get Width Value from the specified AttributesMap, if available
```

<a id="sym-901807"></a>

## FSVGImporterEditorUtils::GetHeight

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGImporterEditorUtils.h, строка 274 · prototype

```
float FSVGImporterEditorUtils::GetHeight(const FSVGAttributesMap & InAttributesMap)
```

[Разбор связанной реализации](symbols-0902.md#sym-901737)

Комментарий исходника

```
Get Height Value from the specified AttributesMap, if available
```

<a id="sym-901808"></a>

## FSVGParser_Base::FSVGParser_Base

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_Base.h, строка 24 · prototype

```
FSVGParser_Base::FSVGParser_Base()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-901809"></a>

## FSVGParser_Base::FSVGParser_Base

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_Base.h, строка 30 · function

```
FSVGParser_Base::FSVGParser_Base(const FString & InStringToParse)
```

AST · строки 30–32

```
31 Инициализирует — :SVGString(InStringToParse)
32 Пустое тело функции.
```

<a id="sym-901810"></a>

## FSVGParser_Base::~FSVGParser_Base

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_Base.h, строка 34 · prototype

```
FSVGParser_Base::~FSVGParser_Base()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-901811"></a>

## FSVGParser_Base::Parse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_Base.h, строка 40 · prototype

```
bool FSVGParser_Base::Parse(bool bInTryImportAnyway=true)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-901812"></a>

## FSVGParser_Base::IsValidSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_Base.h, строка 43 · prototype

```
bool FSVGParser_Base::IsValidSVG()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-901813"></a>

## FSVGParser_Base::GetRootElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_Base.h, строка 46 · function

```
const TSharedPtr<FSVGRawElement> & FSVGParser_Base::GetRootElement()
```

Границы Ctags · строки 46–46

```
46 Возвращает RootSVGElement
```

<a id="sym-901814"></a>

## FSVGParser_Base::ShowErrorMessageDialog

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_Base.h, строка 49 · function

```
EAppReturnType::Type FSVGParser_Base::ShowErrorMessageDialog(const FFormatNamedArguments & InArgs)
```

AST · строки 49–54

```
51 Возвращает FMessageDialog::Open(EAppMsgType::YesNo , FText::Format(LOCTEXT("SVGImportErrorMessage", "Error while parsing SVG text buffer {SVGFilename}:\n\n\t{SVGImportError}\n\nTry to import anyway?"), InArgs) , LOCTEXT("SVGImportErrorTitle", "SVG Editor SVG Importer"))
```

<a id="sym-901815"></a>

## FSVGParser_FastXml::Parse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.cpp, строка 10 · function

```
bool FSVGParser_FastXml::Parse(bool bInTryToImportWithError)
```

AST · строки 10–55

```
12 Если (SVGString.IsEmpty())
14   Вызывает UE_LOGF(SVGImporterEditorLog, Warning, "Trying to parse empty SVG string.")
15   Возвращает false
18 Объявляет — FText ErrorMessage;
19 Объявляет — int32 ErrorLineNumber;
22 Записывает в RootSVGElement значение MakeShared<FSVGRawElement>()
23 Вызывает SVGElements.Emplace(RootSVGElement)
26 Вызывает SVGString.ReplaceInline(TEXT("\n"), TEXT(" "))
27 Вызывает SVGString.ReplaceInline(TEXT("\r"), TEXT(" "))
29 Объявляет — const bool bParserSuccess = FFastXml::ParseXmlFile(this, TEXT(""), &SVGString[0], nullptr, false, false, ErrorMessage, ErrorLineNumber);
30 Записывает в bHasBeenParsed значение true
32 Если (bParserSuccess)
34   Возвращает true
37 Если (bCheckForSVGTagOnly)
39   Возвращает false
42 Объявляет — const FString DialogErrorMessage = FString::Printf(TEXT("line=%d, %s"), ErrorLineNumber, *ErrorMessage.ToString());
44 Объявляет — FFormatNamedArguments Args;
45 Вызывает Args.Add(TEXT("SVGImportError"), FText::FromString(DialogErrorMessage))
47 Объявляет — const EAppReturnType::Type ImportAnyway = ShowErrorMessageDialog(Args);
49 Если (bInTryToImportWithError && ImportAnyway == EAppReturnType::Yes)
51   Возвращает true
54 Возвращает false
```

<a id="sym-901816"></a>

## FSVGParser_FastXml::IsValidSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.cpp, строка 57 · function

```
bool FSVGParser_FastXml::IsValidSVG()
```

AST · строки 57–66

```
59 Если (!bHasBeenParsed)
61   Объявляет — constexpr bool bTryToImportWithError = false;
62   Вызывает Parse(bTryToImportWithError)
65 Возвращает bHasSVGTag
```

<a id="sym-901817"></a>

## FSVGParser_FastXml::ProcessXmlDeclaration

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.cpp, строка 68 · function

```
bool FSVGParser_FastXml::ProcessXmlDeclaration(const TCHAR * InElementData,int32 InXmlFileLineNumber)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–71

```
70 Возвращает true
```

<a id="sym-901818"></a>

## FSVGParser_FastXml::ProcessElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.cpp, строка 73 · function

```
bool FSVGParser_FastXml::ProcessElement(const TCHAR * InElementName,const TCHAR * InElementData,int32 InXmlFileLineNumber)
```

AST · строки 73–106

```
75 Если (!bHasSVGTag)
77   Записывает в bHasSVGTag значение (FString(InElementName) == TEXT("svg"))
80 Если (bCheckForSVGTagOnly && bHasSVGTag)
83   Возвращает false
86 Объявляет — TSharedPtr<FSVGRawElement> CurrSVGElem = nullptr;
88 Если (SVGElements.Num() > 0)
90   Записывает в CurrSVGElem значение SVGElements.Last()
94 Объявляет — TSharedRef<FSVGRawElement> NewElement = FSVGRawElement::NewSVGElement(CurrSVGElem, InElementName, InElementData);
97 Если (CurrSVGElem)
99   Вызывает CurrSVGElem->AddChild(NewElement)
103 Вызывает SVGElements.Emplace(NewElement)
105 Возвращает true
```

<a id="sym-901819"></a>

## FSVGParser_FastXml::ProcessAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.cpp, строка 108 · function

```
bool FSVGParser_FastXml::ProcessAttribute(const TCHAR * InAttributeName,const TCHAR * InAttributeValue)
```

AST · строки 108–128

```
110 Объявляет — const TSharedPtr<FSVGRawElement>& CurrSVGElem = SVGElements.Last();
112 Если (!CurrSVGElem)
114   Возвращает false
118 Если (CurrSVGElem->GetAttributes().Contains(InAttributeName))
120   Возвращает false
124 Объявляет — const TSharedRef<FSVGRawAttribute>& NewAttribute = FSVGRawAttribute::NewSVGAttribute(CurrSVGElem, InAttributeName, InAttributeValue);
125 Вызывает CurrSVGElem->AddAttribute(NewAttribute)
127 Возвращает true
```

<a id="sym-901820"></a>

## FSVGParser_FastXml::ProcessClose

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.cpp, строка 130 · function

```
bool FSVGParser_FastXml::ProcessClose(const TCHAR * Element)
```

AST · строки 130–138

```
132 Если (SVGElements.Num() == 0)
134   Возвращает false
137 Возвращает true
```

<a id="sym-901821"></a>

## FSVGParser_FastXml::FSVGParser_FastXml

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.h, строка 19 · function

```
FSVGParser_FastXml::FSVGParser_FastXml(const FString & InStringToParse,bool bInCheckForSVGTagOnly=false)
```

AST · строки 19–23

```
20 Инициализирует — : FSVGParser_Base(InStringToParse) , bCheckForSVGTagOnly(bInCheckForSVGTagOnly)
22 Пустое тело функции.
```

<a id="sym-901822"></a>

## FSVGParser_FastXml::Parse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.h, строка 26 · prototype

```
bool FSVGParser_FastXml::Parse(bool bInTryToImportWithError=true)
```

[Разбор связанной реализации](symbols-0902.md#sym-901815)

Комментарий исходника

```
~ Begin ISVGParser
```

<a id="sym-901823"></a>

## FSVGParser_FastXml::IsValidSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.h, строка 27 · prototype

```
bool FSVGParser_FastXml::IsValidSVG()
```

[Разбор связанной реализации](symbols-0902.md#sym-901816)

<a id="sym-901824"></a>

## FSVGParser_FastXml::ProcessXmlDeclaration

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.h, строка 32 · prototype

```
bool FSVGParser_FastXml::ProcessXmlDeclaration(const TCHAR * InElementData,int32 InXmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0902.md#sym-901817)

Комментарий исходника

```
~ Begin IFastXmlCallback
```

<a id="sym-901825"></a>

## FSVGParser_FastXml::ProcessElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.h, строка 33 · prototype

```
bool FSVGParser_FastXml::ProcessElement(const TCHAR * InElementName,const TCHAR * InElementData,int32 InXmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0902.md#sym-901818)

<a id="sym-901826"></a>

## FSVGParser_FastXml::ProcessAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.h, строка 34 · prototype

```
bool FSVGParser_FastXml::ProcessAttribute(const TCHAR * InAttributeName,const TCHAR * InAttributeValue)
```

[Разбор связанной реализации](symbols-0902.md#sym-901819)

<a id="sym-901827"></a>

## FSVGParser_FastXml::ProcessClose

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.h, строка 35 · prototype

```
bool FSVGParser_FastXml::ProcessClose(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0902.md#sym-901820)

<a id="sym-901828"></a>

## FSVGParser_FastXml::ProcessComment

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_FastXml.h, строка 36 · function

```
bool FSVGParser_FastXml::ProcessComment(const TCHAR * InComment)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-901829"></a>

## FSVGParser_PugiXml::Parse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_PugiXml.cpp, строка 7 · function

```
bool FSVGParser_PugiXml::Parse(bool bInTryToImportWithError)
```

AST · строки 7–39

```
9 Если (!XmlDoc)
11   Вызывает ParseXML()
14 Если (XmlParseResult.status == pugi::xml_parse_status::status_ok)
17   Записывает в RootSVGElement значение MakeShared<FSVGRawElement>()
18   Вызывает SVGElements.Emplace(RootSVGElement)
20   Если (const pugi::xml_node* DocPtr = XmlDoc.Get())
22     Вызывает ParseNode(*DocPtr, RootSVGElement)
23     Возвращает true
26 Иначе
28   Объявляет — FFormatNamedArguments Args;
29   Вызывает Args.Add(TEXT("SVGImportError"), FText::FromString(XmlParseResult.description()))
31   Объявляет — const EAppReturnType::Type ImportAnyway = ShowErrorMessageDialog(Args);
32   Если (bInTryToImportWithError && ImportAnyway == EAppReturnType::Yes)
34     Возвращает true
38 Возвращает false
```

<a id="sym-901830"></a>

## FSVGParser_PugiXml::IsValidSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_PugiXml.cpp, строка 41 · function

```
bool FSVGParser_PugiXml::IsValidSVG()
```

AST · строки 41–49

```
43 Если (!XmlDoc)
45   Вызывает ParseXML()
48 Возвращает XmlParseResult.status == pugi::xml_parse_status::status_ok
```

<a id="sym-901831"></a>

## FSVGParser_PugiXml::ParseXML

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_PugiXml.cpp, строка 51 · function

```
void FSVGParser_PugiXml::ParseXML()
```

AST · строки 51–60

```
53 Если (!XmlDoc)
55   Записывает в XmlDoc значение MakeShared<pugi::xml_document>()
59 Записывает в XmlParseResult значение XmlDoc->load_buffer(GetData(SVGString), SVGString.GetAllocatedSize())
```

<a id="sym-901832"></a>

## FSVGParser_PugiXml::ParseNode

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_PugiXml.cpp, строка 62 · function

```
void FSVGParser_PugiXml::ParseNode(const pugi::xml_node & InNode,const TSharedPtr<FSVGRawElement> & InParent)
```

AST · строки 62–97

```
64 Объявляет — const TSharedPtr<FSVGRawElement> ParentElement = InParent.IsValid() ? InParent : RootSVGElement;
66 Объявляет — const pugi::char_t* NodeName = InNode.name();
70 Объявляет — const pugi::char_t* NodeValue = InNode.child_value();
73 Объявляет — const TSharedRef<FSVGRawElement> NewElement = FSVGRawElement::NewSVGElement(ParentElement, NodeName, NodeValue);
75 Если (ParentElement)
77   Вызывает ParentElement->AddChild(NewElement)
80 Цикл — for (pugi::xml_attribute_iterator AttrItr = InNode.attributes_begin(); AttrItr != InNode.attributes_end(); ++AttrItr)
83   Если (NewElement->GetAttributes().Contains(AttrItr->name()))
85     Переходит к следующей итерации — continue;
89   Объявляет — const TSharedRef<FSVGRawAttribute> NewAttribute = FSVGRawAttribute::NewSVGAttribute(NewElement, AttrItr->name(), AttrItr->value());
90   Вызывает NewElement->AddAttribute(NewAttribute)
93 Перебор — for (const pugi::xml_node& ChildNode : InNode.children())
95   Вызывает ParseNode(ChildNode, NewElement)
```

<a id="sym-901833"></a>

## FSVGParser_PugiXml::FSVGParser_PugiXml

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_PugiXml.h, строка 15 · function

```
FSVGParser_PugiXml::FSVGParser_PugiXml(const FString & InStringToParse)
```

AST · строки 15–17

```
16 Инициализирует — : FSVGParser_Base(InStringToParse)
17 Пустое тело функции.
```

<a id="sym-901834"></a>

## FSVGParser_PugiXml::Parse

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_PugiXml.h, строка 20 · prototype

```
bool FSVGParser_PugiXml::Parse(bool bInTryToImportWithError=true)
```

[Разбор связанной реализации](symbols-0902.md#sym-901829)

Комментарий исходника

```
~ Begin ISVGParser
```

<a id="sym-901835"></a>

## FSVGParser_PugiXml::IsValidSVG

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_PugiXml.h, строка 21 · prototype

```
bool FSVGParser_PugiXml::IsValidSVG()
```

[Разбор связанной реализации](symbols-0902.md#sym-901830)

<a id="sym-901836"></a>

## FSVGParser_PugiXml::ParseXML

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_PugiXml.h, строка 26 · prototype

```
void FSVGParser_PugiXml::ParseXML()
```

[Разбор связанной реализации](symbols-0902.md#sym-901831)

Комментарий исходника

```
Parse the XML text buffer. This will not populate the SVG hierarchy yet.
```

<a id="sym-901837"></a>

## FSVGParser_PugiXml::ParseNode

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParser_PugiXml.h, строка 29 · prototype

```
void FSVGParser_PugiXml::ParseNode(const pugi::xml_node & InNode,const TSharedPtr<FSVGRawElement> & InParent)
```

[Разбор связанной реализации](symbols-0902.md#sym-901832)

Комментарий исходника

```
Recursively parse a node and its children nodes
```

<a id="sym-901838"></a>

## ParseDecimals

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 19 · function

```
int32 ParseDecimals(TArray<FString> & OutArray,const FString & Data,bool InCullEmpty)
```

AST · строки 19–65

```
22 Вызывает OutArray.Reset()
23 Объявляет — const TCHAR *Start = Data.GetCharArray().GetData();
24 Объявляет — const int32 Length = Data.Len();
26 Если (Start)
28   Объявляет — int32 CurrFloatBeginIndex = 0;
29   Объявляет — int32 CurrDotIndex = INDEX_NONE;
32   Цикл — for (int32 i = 0; i < Length; i++)
34     Объявляет — const TCHAR* Delimiter = TEXT(".");
35     Объявляет — const int32 DelimiterLength = FCString::Strlen(Delimiter);
38     Если (FCString::Strncmp(Start + i, Delimiter, DelimiterLength) == 0)
41       Если (CurrDotIndex != INDEX_NONE)
43         Объявляет — const int32 CurrFloatEndIndex = i - 1;
44         Вызывает OutArray.Add(FString::ConstructFromPtrSize(Start + CurrFloatBeginIndex, CurrFloatEndIndex - CurrFloatBeginIndex))
47         Записывает в CurrFloatBeginIndex значение i
50       Записывает в CurrDotIndex значение i
55   Объявляет — const int32 SubstringLength = Length - CurrFloatBeginIndex;
57   Если (!InCullEmpty || SubstringLength != 0)
60     Вызывает OutArray.Add(Start + CurrFloatBeginIndex)
64 Возвращает OutArray.Num()
```

<a id="sym-901839"></a>

## FSVGParsingUtils::PointsFromString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 67 · function

```
void FSVGParsingUtils::PointsFromString(FString InPointsString,TArray<FVector2D> & OutPoints)
```

AST · строки 67–85

```
69 Вызывает OutPoints.Empty()
71 Объявляет — constexpr bool bApplyScale = true;
72 Объявляет — const TArray<float> Points = FloatsFromString(InPointsString, bApplyScale);
74 Если (Points.Num() % 2 != 0)
76   Вызывает UE_LOGF(SVGImporterEditorLog, Warning, "Trying to parse SVG attribute as point list, but number of resulting members is not even %i. Returned points list will be empty. %ls", Points.Num(), *InPointsString)
77   Завершает вызов без значения
80 Вызывает OutPoints.Reserve(Points.Num() / 2)
81 Цикл — for (int32 PointIndex = 0; PointIndex + 1 < Points.Num(); PointIndex += 2)
83   Вызывает OutPoints.Add(FVector2D(Points[PointIndex], Points[PointIndex + 1]))
```

<a id="sym-901840"></a>

## FSVGParsingUtils::CreateSVGParser

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 87 · function

```
TSharedRef<FSVGParser_Base> FSVGParsingUtils::CreateSVGParser(const FString & InStringToParse,ESVGParserType InParserType)
```

AST · строки 87–98

```
89 Выбор ветви — switch (InParserType)
91   Ветка ESVGParserType::SVGFastXml
92     Возвращает MakeShared<FSVGParser_FastXml>(InStringToParse)
94   Ветка ESVGParserType::SVGPugiXml
95   Ветка default
96     Возвращает MakeShared<FSVGParser_PugiXml>(InStringToParse)
```

<a id="sym-901841"></a>

## FSVGParsingUtils::IsValidSVGString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 100 · function

```
bool FSVGParsingUtils::IsValidSVGString(const FString & InStringToParse)
```

AST · строки 100–104

```
102 Объявляет — const TSharedRef<FSVGParser_Base> SVGParser = FSVGParsingUtils::CreateSVGParser(InStringToParse);
103 Возвращает SVGParser->IsValidSVG()
```

<a id="sym-901842"></a>

## FSVGParsingUtils::FloatFromString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 106 · function

```
float FSVGParsingUtils::FloatFromString(const FString & InFloatString)
```

AST · строки 106–109

```
108 Возвращает FCString::Atof(*InFloatString) * UE::SVGImporterEditor::Private::SVGScaleFactor
```

<a id="sym-901843"></a>

## FSVGParsingUtils::FloatFromStringWithSuffix

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 111 · function

```
bool FSVGParsingUtils::FloatFromStringWithSuffix(const FString & InFloatString,const FString & InSuffix,float & OutValue)
```

AST · строки 111–126

```
113 Если (InFloatString.EndsWith(InSuffix))
115   Объявляет — FString ReturnValue = InFloatString;
116   Вызывает ReturnValue.RemoveFromEnd(InSuffix)
118   Записывает в OutValue значение FCString::Atof(*ReturnValue)
119   Возвращает true
121 Иначе
123   Записывает в OutValue значение 0.0f
124   Возвращает false
```

<a id="sym-901844"></a>

## FSVGParsingUtils::FloatsFromString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 128 · function

```
TArray<float> FSVGParsingUtils::FloatsFromString(FString InFloatsString,bool bApplyScaling)
```

AST · строки 128–212

```
130 Вызывает InFloatsString.TrimStartAndEndInline()
132 Объявляет — TArray<float> ParsedValues;
133 Объявляет — FString CurrentNumber;
134 Объявляет — bool bIsScientificNotation = false;
135 Объявляет — bool bHasDecimalPoint = false;
136 Объявляет — const float Multiplier = bApplyScaling ? UE::SVGImporterEditor::Private::SVGScaleFactor : 1.f;
148 Цикл — for (int32 CharIndex = 0; CharIndex < InFloatsString.Len(); ++CharIndex)
150   Объявляет — const TCHAR Char = InFloatsString[CharIndex];
153   Если (FChar::IsDigit(Char) || (Char == '.' && !bHasDecimalPoint) || (CurrentNumber.IsEmpty() && (Char == '-' || Char == '+')))
155     Обновляет CurrentNumber операцией += с Char
157     Если (Char == '.')
159       Записывает в bHasDecimalPoint значение true
163   Иначе
163     Если ((Char == 'e' || Char == 'E') && !CurrentNumber.IsEmpty())
165       Записывает в bIsScientificNotation значение true
166       Обновляет CurrentNumber операцией += с Char
169     Иначе
169       Если ((Char == '-' || Char == '+') && bIsScientificNotation)
171         Обновляет CurrentNumber операцией += с Char
172         Записывает в bIsScientificNotation значение false
175       Иначе
177         Если (!CurrentNumber.IsEmpty())
179           Вызывает ParsedValues.Add(FCString::Atof(*CurrentNumber) * Multiplier)
183         Вызывает CurrentNumber.Empty()
184         Записывает в bIsScientificNotation значение false
185         Записывает в bHasDecimalPoint значение false
188         Если (Char == ',')
190           Переходит к следующей итерации — continue;
194         Если (Char == '-' || Char == '+' || Char == '.')
196           Обновляет CurrentNumber операцией += с Char
198           Если (Char == '.')
200             Записывает в bHasDecimalPoint значение true
206 Если (!CurrentNumber.IsEmpty())
208   Вызывает ParsedValues.Add(FCString::Atof(*CurrentNumber) * Multiplier)
211 Возвращает ParsedValues
```

<a id="sym-901845"></a>

## FSVGParsingUtils::ParseIntoCommandsArrayKeepDelimiters

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 214 · function

```
int32 FSVGParsingUtils::ParseIntoCommandsArrayKeepDelimiters(const FString & InSourceString,TArray<FString> & OutArray,const TCHAR * const * DelimArray,int32 NumDelims,bool InCullEmpty)
```

AST · строки 214–294

```
217 Вызывает check(DelimArray)
218 Вызывает OutArray.Reset()
220 Если (const TCHAR *Start = *InSourceString)
223   Цикл — for (int32 i = 0; i < InSourceString.Len();)
225     Объявляет — int32 CmdBeginIndex = INDEX_NONE;
226     Объявляет — int32 CmdEndIndex = INDEX_NONE;
228     Объявляет — int32 DelimiterLength = 0;
231     Цикл — for (int32 DelimIndex = 0; DelimIndex < NumDelims; ++DelimIndex)
233       Записывает в DelimiterLength значение FCString::Strlen(DelimArray[DelimIndex])
236       Если (FCString::Strncmp(Start + i, DelimArray[DelimIndex], DelimiterLength) == 0)
239         Записывает в CmdBeginIndex значение i
240         Выходит из ближайшего цикла или switch — break;
244     Цикл — for (int32 j = CmdBeginIndex + DelimiterLength; j < InSourceString.Len(); j++)
246       Объявляет — bool bFound = false;
248       Цикл — for (int32 NextDelimIndex = 0; NextDelimIndex < NumDelims; ++NextDelimIndex)
250         Объявляет — const int32 NextDelimiterLength = FCString::Strlen(DelimArray[NextDelimIndex]);
253         Если (FCString::Strncmp(Start + j, DelimArray[NextDelimIndex], NextDelimiterLength) == 0)
256           Записывает в CmdEndIndex значение j - (NextDelimiterLength - 1)
257           Записывает в bFound значение true
258           Выходит из ближайшего цикла или switch — break;
262       Если (bFound)
264         Выходит из ближайшего цикла или switch — break;
268     Если (CmdBeginIndex != INDEX_NONE)
270       Если (CmdEndIndex == INDEX_NONE)
272         Записывает в CmdEndIndex значение InSourceString.Len()
275       Объявляет — const int32 CmdStringLength = CmdEndIndex - CmdBeginIndex;
277       Если (CmdStringLength != 0)
279         Вызывает OutArray.Add(FString::ConstructFromPtrSize(Start + CmdBeginIndex, CmdEndIndex - CmdBeginIndex))
283       Записывает в CmdBeginIndex значение CmdEndIndex
284       Записывает в i значение CmdBeginIndex
286     Иначе
288       Операция — i++
293 Возвращает OutArray.Num()
```

<a id="sym-901846"></a>

## FSVGParsingUtils::ParseStringAsPathCommands

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 296 · function

```
TArray<TArray<FSVGPathCommand>> FSVGParsingUtils::ParseStringAsPathCommands(const FString & InString)
```

AST · строки 296–557

```
299 Объявляет — TArray<TArray<FSVGPathCommand>> SubPaths;
301 Если (!(InString.StartsWith("m") || InString.StartsWith("M")))
303   Вызывает UE_LOGF(SVGImporterEditorLog, Warning, "Trying to parse SVG attribute as path, but first instruction is not a moveto! Returned path commands list will be empty.")
304   Возвращает SubPaths
308 Объявляет — static const TCHAR* Separators[] = { TEXT("m"), // move to TEXT("M"), TEXT("z"), // close path TEXT("Z"), TEXT("l"), // line to TEXT("L"), TEXT("h"), // horizontal line to TEXT("H"), TEXT("v"), // vertical line to TEXT("V"), TEXT("c"), // curve to TEXT("C"), TEXT("s"), // smooth curve to TEXT("S"), TEXT("Q"), // quadratic curve to TEXT("q"), TEXT("t"), // smooth quadratic curve to TEXT("T"), TEXT("a"), // elliptical arc TEXT("A"), };
333 Объявляет — constexpr int32 SeparatorsNum = UE_ARRAY_COUNT(Separators);
335 Объявляет — TArray<FString> CommandsToParse;
336 Вызывает ParseIntoCommandsArrayKeepDelimiters(InString, CommandsToParse, Separators, SeparatorsNum, true)
338 Объявляет — int32 CurrPathIndex = -1;
340 Объявляет — FVector2D InitialPoint = FVector2D::ZeroVector;
341 Объявляет — FVector2D CursorPos = FVector2D::ZeroVector;
342 Объявляет — FVector2D CursorPos2 = FVector2D::ZeroVector;
344 Перебор — for (FString& CommandStringElem : CommandsToParse)
346   Объявляет — FString CommandString = CommandStringElem;
348   Объявляет — TCHAR CommandType = CommandString.GetCharArray()[0];
349   Вызывает CommandString.RemoveAt(0)
351   Объявляет — bool bInvalidCommand = false;
353   Выбор ветви — switch (CommandType)
355     Ветка 'm'
356     Ветка 'M'
358       Объявляет — TArray<FVector2D> MPoints;
359       Вызывает PointsFromString(CommandString, MPoints)
360       Объявляет — const bool bIsRelative = CommandType == 'm';
362       Если (MPoints.IsEmpty())
364         Записывает в bInvalidCommand значение true
365         Выходит из ближайшего цикла или switch — break;
370       Объявляет — TArray<FSVGPathCommand> NewSubPath;
371       Вызывает SubPaths.Add(NewSubPath)
372       Операция — CurrPathIndex++
375       Записывает в InitialPoint значение PathMoveTo(SubPaths[CurrPathIndex], CursorPos, MPoints, bIsRelative)
376       Записывает в CursorPos2 значение InitialPoint
378       Выходит из ближайшего цикла или switch — break;
380     Ветка 'z'
381     Ветка 'Z'
383       Если (SubPaths.IsEmpty())
385         Записывает в bInvalidCommand значение true
386         Выходит из ближайшего цикла или switch — break;
390       Объявляет — FSVGPathCommand ClosePathCmd(ESVGPathInstructionType::ClosePath);
391       Записывает в ClosePathCmd.PointTo значение InitialPoint
392       Вызывает SubPaths.Last().Add(ClosePathCmd)
393       Записывает в CursorPos значение ClosePathCmd.PointTo
394       Записывает в CursorPos2 значение CursorPos
396       Выходит из ближайшего цикла или switch — break;
398     Ветка 'l'
399     Ветка 'L'
402       Объявляет — TArray<FVector2D> LPoints;
403       Вызывает PointsFromString(CommandString, LPoints)
404       Объявляет — const bool bIsRelative = CommandType == 'l';
406       Если (LPoints.IsEmpty())
408         Записывает в bInvalidCommand значение true
409         Выходит из ближайшего цикла или switch — break;
412       Вызывает PathLineTo(SubPaths[CurrPathIndex], CursorPos, LPoints, bIsRelative)
413       Записывает в CursorPos2 значение CursorPos
415       Выходит из ближайшего цикла или switch — break;
417     Ветка 'h'
418     Ветка 'H'
421       Объявляет — TArray<float> HFloats = FloatsFromString(CommandString);
422       Объявляет — const bool bIsRelative = CommandType == 'h';
424       Если (HFloats.IsEmpty())
426         Записывает в bInvalidCommand значение true
427         Выходит из ближайшего цикла или switch — break;
430       Вызывает PathHorizontalLineTo(SubPaths[CurrPathIndex], CursorPos, HFloats, bIsRelative)
431       Записывает в CursorPos2 значение CursorPos
433       Выходит из ближайшего цикла или switch — break;
435     Ветка 'v'
436     Ветка 'V'
439       Объявляет — TArray<float> VFloats = FloatsFromString(CommandString);
440       Объявляет — const bool bIsRelative = CommandType == 'v';
442       Если (VFloats.IsEmpty())
444         Записывает в bInvalidCommand значение true
445         Выходит из ближайшего цикла или switch — break;
448       Вызывает PathVerticalLineTo(SubPaths[CurrPathIndex], CursorPos, VFloats, bIsRelative)
449       Записывает в CursorPos2 значение CursorPos
451       Выходит из ближайшего цикла или switch — break;
453     Ветка 'c'
454     Ветка 'C'
457       Объявляет — TArray<FVector2D> CPoints;
458       Вызывает PointsFromString(CommandString, CPoints)
459       Объявляет — const bool bIsRelative = CommandType == 'c';
461       Если (CPoints.IsEmpty())
463         Записывает в bInvalidCommand значение true
464         Выходит из ближайшего цикла или switch — break;
467       Вызывает PathCubicBezierTo(SubPaths[CurrPathIndex], CursorPos, CursorPos2, CPoints, bIsRelative)
469       Выходит из ближайшего цикла или switch — break;
471     Ветка 's'
472     Ветка 'S'
475       Объявляет — TArray<FVector2D> SPoints;
476       Вызывает PointsFromString(CommandString, SPoints)
477       Объявляет — const bool bIsRelative = CommandType == 's';
479       Если (SPoints.IsEmpty())
481         Записывает в bInvalidCommand значение true
482         Выходит из ближайшего цикла или switch — break;
485       Вызывает PathCubicBezierSmoothTo(SubPaths[CurrPathIndex], CursorPos, CursorPos2, SPoints, bIsRelative)
487       Выходит из ближайшего цикла или switch — break;
489     Ветка 'Q'
490     Ветка 'q'
493       Объявляет — TArray<FVector2D> QPoints;
494       Вызывает PointsFromString(CommandString, QPoints)
495       Объявляет — const bool bIsRelative = CommandType == 'q';
497       Если (QPoints.IsEmpty())
499         Записывает в bInvalidCommand значение true
500         Выходит из ближайшего цикла или switch — break;
503       Вызывает PathQuadraticBezierTo(SubPaths[CurrPathIndex], CursorPos, CursorPos2, QPoints, bIsRelative)
505       Выходит из ближайшего цикла или switch — break;
507     Ветка 't'
508     Ветка 'T'
511       Объявляет — TArray<FVector2D> TPoints;
512       Вызывает PointsFromString(CommandString, TPoints)
513       Объявляет — const bool bIsRelative = CommandType == 't';
515       Если (TPoints.IsEmpty())
517         Записывает в bInvalidCommand значение true
518         Выходит из ближайшего цикла или switch — break;
521       Вызывает PathQuadraticBezierSmoothTo(SubPaths[CurrPathIndex], CursorPos, CursorPos2, TPoints, bIsRelative)
523       Выходит из ближайшего цикла или switch — break;
525     Ветка 'a'
526     Ветка 'A'
529       Объявляет — bool bApplyScaling = false;
530       Объявляет — TArray<float> AValues = FloatsFromString(CommandString, bApplyScaling);
531       Объявляет — bool bIsRelative = CommandType == 'a';
533       Если (AValues.IsEmpty())
535         Записывает в bInvalidCommand значение true
536         Выходит из ближайшего цикла или switch — break;
539       Вызывает PathArcTo(SubPaths[CurrPathIndex], CursorPos, AValues, bIsRelative)
540       Записывает в CursorPos2 значение CursorPos
542       Выходит из ближайшего цикла или switch — break;
544     Ветка default
545       Выходит из ближайшего цикла или switch — break;
548   Если (bInvalidCommand)
550     Вызывает UE_LOGF(SVGImporterEditorLog, Warning, "Invalid svg command detected during parsing (%ls), skipping entire svg subpath (%ls)", *CommandStringElem, *InString)
551     Вызывает SubPaths.Empty()
552     Выходит из ближайшего цикла или switch — break;
556 Возвращает SubPaths
```

<a id="sym-901847"></a>

## FSVGParsingUtils::IsURLString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 559 · function

```
bool FSVGParsingUtils::IsURLString(const FString & InString)
```

AST · строки 559–564

```
561 Объявляет — using namespace UE::SVGImporter::Public;
563 Возвращает InString.StartsWith(SVGConstants::URL_Start) && InString.EndsWith(SVGConstants::URL_End)
```

<a id="sym-901848"></a>

## FSVGParsingUtils::ExtractURL

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 566 · function

```
FString FSVGParsingUtils::ExtractURL(const FString & InString)
```

AST · строки 566–579

```
568 Объявляет — using namespace UE::SVGImporter::Public;
570 Объявляет — FString OutString = InString;
572 Если (IsURLString(InString))
574   Вызывает OutString.RemoveFromStart(SVGConstants::URL_Start)
575   Вызывает OutString.RemoveFromEnd(SVGConstants::URL_End)
578 Возвращает OutString
```

<a id="sym-901849"></a>

## FSVGParsingUtils::IsVisible

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 581 · function

```
bool FSVGParsingUtils::IsVisible(const TSharedRef<FSVGRawAttribute> & InAttribute)
```

AST · строки 581–585

```
583 Объявляет — const FString& DisplayString = InAttribute->AsString();
584 Возвращает DisplayString != UE::SVGImporter::Public::SVGConstants::None
```

<a id="sym-901850"></a>

## FSVGParsingUtils::PathMoveTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 587 · function

```
FVector2D FSVGParsingUtils::PathMoveTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

AST · строки 587–621

```
590 Объявляет — FVector2D InitialPosition = FVector2D::ZeroVector;
592 Цикл — for (int32 i = 0; i < InArguments.Num(); i++)
594   Если (bInIsRelative)
596     Обновляет InOutCursorPos операцией += с InArguments[i]
598   Иначе
600     Записывает в InOutCursorPos значение InArguments[i]
604   Если (i == 0)
606     Объявляет — FSVGPathCommand MoveToCmd(ESVGPathInstructionType::MoveTo);
607     Записывает в MoveToCmd.PointTo значение InOutCursorPos
608     Вызывает OutCommands.Add(MoveToCmd)
609     Записывает в InitialPosition значение MoveToCmd.PointTo
612   Иначе
614     Объявляет — FSVGPathCommand LineToCmd(ESVGPathInstructionType::LineTo);
615     Записывает в LineToCmd.PointTo значение InOutCursorPos
616     Вызывает OutCommands.Add(LineToCmd)
620 Возвращает InitialPosition
```

<a id="sym-901851"></a>

## FSVGParsingUtils::PathLineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 623 · function

```
void FSVGParsingUtils::PathLineTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

AST · строки 623–642

```
627 Перебор — for (const FVector2D& Point : InArguments)
629   Если (bInIsRelative)
631     Обновляет InOutCursorPos операцией += с Point
633   Иначе
635     Записывает в InOutCursorPos значение Point
638   Объявляет — FSVGPathCommand LineToCmd(ESVGPathInstructionType::LineTo);
639   Записывает в LineToCmd.PointTo значение InOutCursorPos
640   Вызывает OutCommands.Add(LineToCmd)
```

<a id="sym-901852"></a>

## FSVGParsingUtils::PathHorizontalLineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 644 · function

```
void FSVGParsingUtils::PathHorizontalLineTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,const TArray<float> & InArguments,bool bInIsRelative)
```

AST · строки 644–662

```
647 Перебор — for (const float& PointX : InArguments)
649   Если (bInIsRelative)
651     Обновляет InOutCursorPos.X операцией += с PointX
653   Иначе
655     Записывает в InOutCursorPos.X значение PointX
658   Объявляет — FSVGPathCommand LineToCmd(ESVGPathInstructionType::LineTo);
659   Записывает в LineToCmd.PointTo значение InOutCursorPos
660   Вызывает OutCommands.Add(LineToCmd)
```

<a id="sym-901853"></a>

## FSVGParsingUtils::PathVerticalLineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 664 · function

```
void FSVGParsingUtils::PathVerticalLineTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,const TArray<float> & InArguments,bool bInIsRelative)
```

AST · строки 664–682

```
667 Перебор — for (const float& PointY : InArguments)
669   Если (bInIsRelative)
671     Обновляет InOutCursorPos.Y операцией += с PointY
673   Иначе
675     Записывает в InOutCursorPos.Y значение PointY
678   Объявляет — FSVGPathCommand LineToCmd(ESVGPathInstructionType::LineTo);
679   Записывает в LineToCmd.PointTo значение InOutCursorPos
680   Вызывает OutCommands.Add(LineToCmd)
```

<a id="sym-901854"></a>

## FSVGParsingUtils::PathCubicBezierTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 684 · function

```
void FSVGParsingUtils::PathCubicBezierTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,FVector2D & InOutCursorPos2,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

AST · строки 684–719

```
688 Если (InArguments.Num()%3 == 0)
690   Цикл — for (int32 i = 0; i < InArguments.Num(); i+=3)
692     Объявляет — FVector2D CP1;
693     Объявляет — FVector2D CP2;
694     Объявляет — FVector2D PointTo;
696     Если (bInIsRelative)
698       Записывает в CP1 значение InOutCursorPos + InArguments[i + 0]
699       Записывает в CP2 значение InOutCursorPos + InArguments[i + 1]
700       Записывает в PointTo значение InOutCursorPos + InArguments[i + 2]
702     Иначе
704       Записывает в CP1 значение InArguments[i + 0]
705       Записывает в CP2 значение InArguments[i + 1]
706       Записывает в PointTo значение InArguments[i + 2]
709     Объявляет — FSVGPathCommand CurveToCmd(ESVGPathInstructionType::CurveTo);
710     Записывает в CurveToCmd.ArriveControlPoint значение CP1
711     Записывает в CurveToCmd.LeaveControlPoint значение CP2
712     Записывает в CurveToCmd.PointTo значение PointTo
713     Вызывает OutCommands.Add(CurveToCmd)
715     Записывает в InOutCursorPos2 значение CP2
716     Записывает в InOutCursorPos значение PointTo
```

<a id="sym-901855"></a>

## FSVGParsingUtils::PathCubicBezierSmoothTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 721 · function

```
void FSVGParsingUtils::PathCubicBezierSmoothTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,FVector2D & InOutCursorPos2,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

AST · строки 721–758

```
724 Если (InArguments.Num()%2 == 0)
726   Цикл — for (int32 i = 0; i < InArguments.Num(); i+=2)
728     Объявляет — FVector2D CP1;
729     Объявляет — FVector2D CP2;
730     Объявляет — FVector2D PointFrom;
731     Объявляет — FVector2D PointTo;
733     Записывает в PointFrom значение InOutCursorPos
735     Если (bInIsRelative)
737       Записывает в CP2 значение InOutCursorPos + InArguments[i + 0]
738       Записывает в PointTo значение InOutCursorPos + InArguments[i + 1]
740     Иначе
742       Записывает в CP2 значение InArguments[i + 0]
743       Записывает в PointTo значение InArguments[i + 1]
746     Записывает в CP1 значение 2.0f*PointFrom - InOutCursorPos2
748     Объявляет — FSVGPathCommand CurveToCmd(ESVGPathInstructionType::CurveTo);
749     Записывает в CurveToCmd.ArriveControlPoint значение CP1
750     Записывает в CurveToCmd.LeaveControlPoint значение CP2
751     Записывает в CurveToCmd.PointTo значение PointTo
752     Вызывает OutCommands.Add(CurveToCmd)
754     Записывает в InOutCursorPos2 значение CP2
755     Записывает в InOutCursorPos значение PointTo
```

<a id="sym-901856"></a>

## FSVGParsingUtils::PathQuadraticBezierTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 760 · function

```
void FSVGParsingUtils::PathQuadraticBezierTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,FVector2D & InOutCursorPos2,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

AST · строки 760–800

```
763 Если (InArguments.Num()%2 == 0)
765   Цикл — for (int32 i = 0; i < InArguments.Num(); i+=2)
767     Объявляет — FVector2D CP1;
768     Объявляет — FVector2D CP2;
769     Объявляет — FVector2D PointFrom;
770     Объявляет — FVector2D PointTo;
771     Объявляет — FVector2D CPQuad;
773     Записывает в PointFrom значение InOutCursorPos
775     Если (bInIsRelative)
777       Записывает в CPQuad значение InOutCursorPos + InArguments[i + 0]
778       Записывает в PointTo значение InOutCursorPos + InArguments[i + 1]
780     Иначе
782       Записывает в CPQuad значение InArguments[i + 0]
783       Записывает в PointTo значение InArguments[i + 1]
787     Записывает в CP1 значение PointFrom + 2.0f/3.0f*(CPQuad - PointFrom)
788     Записывает в CP2 значение PointTo + 2.0f/3.0f*(CPQuad - PointTo)
790     Объявляет — FSVGPathCommand CurveToCmd(ESVGPathInstructionType::CurveTo);
791     Записывает в CurveToCmd.ArriveControlPoint значение CP1
792     Записывает в CurveToCmd.LeaveControlPoint значение CP2
793     Записывает в CurveToCmd.PointTo значение PointTo
794     Вызывает OutCommands.Add(CurveToCmd)
796     Записывает в InOutCursorPos2 значение CPQuad
797     Записывает в InOutCursorPos значение PointTo
```

<a id="sym-901857"></a>

## FSVGParsingUtils::PathQuadraticBezierSmoothTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 802 · function

```
void FSVGParsingUtils::PathQuadraticBezierSmoothTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,FVector2D & InOutCursorPos2,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

AST · строки 802–839

```
805 Перебор — for (const FVector2D& Point : InArguments)
807   Объявляет — FVector2D CP1;
808   Объявляет — FVector2D CP2;
809   Объявляет — FVector2D PointFrom;
810   Объявляет — FVector2D PointTo;
811   Объявляет — FVector2D CPQuad;
813   Записывает в PointFrom значение InOutCursorPos
815   Если (bInIsRelative)
817     Записывает в PointTo значение InOutCursorPos + Point
819   Иначе
821     Записывает в PointTo значение Point
824   Записывает в CPQuad значение 2*PointFrom - InOutCursorPos2
827   Записывает в CP1 значение PointFrom + 2.0f/3.0f*(CPQuad - PointFrom)
828   Записывает в CP2 значение PointTo + 2.0f/3.0f*(CPQuad - PointTo)
830   Объявляет — FSVGPathCommand CurveToCmd(ESVGPathInstructionType::CurveTo);
831   Записывает в CurveToCmd.ArriveControlPoint значение CP1
832   Записывает в CurveToCmd.LeaveControlPoint значение CP2
833   Записывает в CurveToCmd.PointTo значение PointTo
834   Вызывает OutCommands.Add(CurveToCmd)
836   Записывает в InOutCursorPos2 значение CPQuad
837   Записывает в InOutCursorPos значение PointTo
```

<a id="sym-901858"></a>

## SVGAngle

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 841 · function

```
float SVGAngle(const FVector2D & U,const FVector2D & V)
```

AST · строки 841–853

```
843 Объявляет — const float Dot = FVector2D::DotProduct(U, V);
844 Объявляет — const float Len = U.Length()*V.Length();
845 Объявляет — float Angle = FMath::Acos(FMath::Clamp(Dot/Len, -1.0f, 1.0f));
847 Если (U.X* V.Y - U.Y*V.X < 0.0f)
849   Записывает в Angle значение -Angle
852 Возвращает Angle
```

<a id="sym-901859"></a>

## XFormPoint

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 855 · function

```
void XFormPoint(float & Dx,float & Dy,float X,float Y,const TArray<float> & T)
```

AST · строки 855–864

```
857 Если (T.Num() < 6)
859   Завершает вызов без значения
862 Записывает в Dx значение X*T[0] + Y*T[2] + T[4]
863 Записывает в Dy значение X*T[1] + Y*T[3] + T[5]
```

<a id="sym-901860"></a>

## XFormVec

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 866 · function

```
void XFormVec(float & Dx,float & Dy,float X,float Y,const TArray<float> & T)
```

AST · строки 866–875

```
868 Если (T.Num() < 4)
870   Завершает вызов без значения
873 Записывает в Dx значение X*T[0] + Y*T[2]
874 Записывает в Dy значение X*T[1] + Y*T[3]
```

<a id="sym-901861"></a>

## FSVGParsingUtils::PathArcTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.cpp, строка 877 · function

```
void FSVGParsingUtils::PathArcTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,const TArray<float> & InArguments,bool bInIsRelative)
```

AST · строки 877–1049

```
881 Если (InArguments.Num()%7 == 0)
883   Объявляет — int32 ArcsNum = InArguments.Num()/7;
884   Цикл — for (int32 k = 0; k < ArcsNum; k++)
886     Объявляет — float Rx = FMath::Abs(InArguments[k*7 + 0]) * UE::SVGImporterEditor::Private::SVGScaleFactor;
887     Объявляет — float Ry = FMath::Abs(InArguments[k*7 + 1]) * UE::SVGImporterEditor::Private::SVGScaleFactor;
888     Объявляет — float RotX = (InArguments[k*7 + 2] * UE::SVGImporterEditor::Private::SVG_PI)/180.0f;
889     Объявляет — int Fa = FMath::Abs(InArguments[k*7 + 3]) > 1e-6 ? 1 : 0;
890     Объявляет — int Fs = FMath::Abs(InArguments[k*7 + 4]) > 1e-6 ? 1 : 0;
892     Объявляет — FVector2D PointFrom = InOutCursorPos;
893     Объявляет — FVector2D PointTo;
895     Если (bInIsRelative)
897       Записывает в PointTo значение InOutCursorPos + FVector2D(InArguments[k*7 + 5], InArguments[k*7 + 6])*UE::SVGImporterEditor::Private::SVGScaleFactor
899     Иначе
901       Записывает в PointTo значение FVector2D(InArguments[k*7 + 5], InArguments[k*7 + 6])*UE::SVGImporterEditor::Private::SVGScaleFactor
904     Объявляет — float Dx = PointFrom.X - PointTo.X;
905     Объявляет — float Dy = PointFrom.Y - PointTo.Y;
906     Объявляет — float D = FMath::Sqrt(Dx*Dx + Dy*Dy);
908     Если (D < 1e-6f || Rx < 1e-6f || Ry < 1e-6f)
911       Объявляет — FSVGPathCommand LineToCmd(ESVGPathInstructionType::LineTo);
912       Записывает в LineToCmd.PointTo значение PointTo
913       Вызывает OutCommands.Add(LineToCmd)
914       Записывает в InOutCursorPos значение PointTo
915       Завершает вызов без значения
918     Объявляет — float SinRot = FMath::Sin(RotX);
919     Объявляет — float CosRot = FMath::Cos(RotX);
924     Объявляет — float X1p = CosRot * Dx / 2.0f + SinRot * Dy / 2.0f;
925     Объявляет — float Y1p = -SinRot * Dx / 2.0f + CosRot * Dy / 2.0f;
927     Записывает в D значение FMath::Square(X1p)/FMath::Square(Rx) + FMath::Square(Y1p)/FMath::Square(Ry)
928     Если (D > 1.0f)
930       Записывает в D значение FMath::Sqrt(D)
931       Обновляет Rx операцией *= с D
932       Обновляет Ry операцией *= с D
936     Объявляет — float S = 0.0f;
937     Объявляет — float Sa = FMath::Square(Rx) * FMath::Square(Ry) - FMath::Square(Rx) * FMath::Square(Y1p) - FMath::Square(Ry)*FMath::Square(X1p);
938     Объявляет — float Sb = FMath::Square(Rx) * FMath::Square(Y1p) + FMath::Square(Ry) * FMath::Square(X1p);
940     Если (Sa < 0.0f)
942       Записывает в Sa значение 0.0f
945     Если (Sb > 0.0f)
947       Записывает в S значение FMath::Sqrt(Sa / Sb)
950     Если (Fa == Fs)
952       Записывает в S значение -S
955     Объявляет — float Cxp = S * Rx * Y1p / Ry;
956     Объявляет — float Cyp = S * -Ry * X1p / Rx;
959     Объявляет — float Cx = (PointFrom.X + PointTo.X)/2.0f + CosRot*Cxp - SinRot*Cyp;
960     Объявляет — float Cy = (PointFrom.Y + PointTo.Y)/2.0f + SinRot*Cxp + CosRot*Cyp;
963     Объявляет — FVector2D U = FVector2D((X1p - Cxp) / Rx, (Y1p - Cyp) / Ry);
964     Объявляет — FVector2D V = FVector2D((-X1p - Cxp) / Rx, (-Y1p - Cyp) / Ry);
966     Объявляет — float A1 = SVGAngle(FVector2D(1.0f, 0.0f), U);
967     Объявляет — float Da = SVGAngle(U, V);
969     Если (Fs == 0 && Da > 0.0f)
971       Обновляет Da операцией -= с 2.0f * UE::SVGImporterEditor::Private::SVG_PI
973     Иначе
973       Если (Fs == 1 && Da < 0.0f)
975         Обновляет Da операцией += с 2.0f * UE::SVGImporterEditor::Private::SVG_PI
978     Объявляет — TArray<float> T;
979     Вызывает T.AddZeroed(6)
982     Записывает в T[0] значение CosRot
983     Записывает в T[1] значение SinRot
984     Записывает в T[2] значение -SinRot
985     Записывает в T[3] значение CosRot
986     Записывает в T[4] значение Cx
987     Записывает в T[5] значение Cy
991     Объявляет — int NumDivs = static_cast<int>(FMath::Abs(Da) / (UE::SVGImporterEditor::Private::SVG_PI * 0.5f) + 1.0f);
992     Объявляет — float HDa = (Da / NumDivs) / 2.0f;
995     Если (HDa < 1e-3f && HDa > -1e-3f)
997       Обновляет HDa операцией *= с 0.5f
999     Иначе
1001       Записывает в HDa значение (1.0f - FMath::Cos(HDa)) / FMath::Sin(HDa)
1004     Объявляет — float Kappa = FMath::Abs(4.0f / 3.0f * HDa);
1006     Если (Da < 0.0f)
1008       Записывает в Kappa значение -Kappa
1011     Объявляет — float A;
1012     Объявляет — float X;
1013     Объявляет — float Y;
1015     Объявляет — float PrevX = 0.0f;
1016     Объявляет — float PrevY = 0.0f;
1017     Объявляет — float PrevTanX = 0.0f;
1018     Объявляет — float PrevTanY = 0.0f;
1019     Объявляет — float TanX = 0.0f;
1020     Объявляет — float TanY = 0.0f;
1022     Цикл — for (int i = 0; i <= NumDivs; i++)
1024       Записывает в A значение A1 + Da * (static_cast<float>(i)/static_cast<float>(NumDivs))
1025       Записывает в Dx значение FMath::Cos(A)
1026       Записывает в Dy значение FMath::Sin(A)
1027       Вызывает XFormPoint(X, Y, Dx*Rx, Dy*Ry, T)
1028       Вызывает XFormVec(TanX, TanY, -Dy*Rx*Kappa, Dx*Ry*Kappa, T)
1030       Если (i > 0)
1032         Объявляет — FSVGPathCommand CurveFromEllipticalArcCmd(ESVGPathInstructionType::CurveTo);
1033         Записывает в CurveFromEllipticalArcCmd.ArriveControlPoint значение FVector2D(PrevX + PrevTanX, PrevY + PrevTanY)
1034         Записывает в CurveFromEllipticalArcCmd.LeaveControlPoint значение FVector2D(X-TanX, Y-TanY)
1035         Записывает в CurveFromEllipticalArcCmd.PointTo значение FVector2D(X,Y)
1037         Вызывает OutCommands.Add(CurveFromEllipticalArcCmd)
1040       Записывает в PrevX значение X
1041       Записывает в PrevY значение Y
1042       Записывает в PrevTanX значение TanX
1043       Записывает в PrevTanY значение TanY
1046     Записывает в InOutCursorPos значение PointTo
```

<a id="sym-901862"></a>

## FSVGParsingUtils::CreateSVGParser

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 29 · prototype

```
TSharedRef<FSVGParser_Base> FSVGParsingUtils::CreateSVGParser(const FString & InStringToParse,ESVGParserType InParserType=ESVGParserType::SVGPugiXml)
```

[Разбор связанной реализации](symbols-0902.md#sym-901840)

Комментарий исходника

```
Create SVGParser to parse svg strings
@param InStringToParse the SVG String to parse
@param InParserType the type of parser to use
@return the SVG Parser
```

<a id="sym-901863"></a>

## FSVGParsingUtils::IsValidSVGString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 32 · prototype

```
bool FSVGParsingUtils::IsValidSVGString(const FString & InStringToParse)
```

[Разбор связанной реализации](symbols-0902.md#sym-901841)

Комментарий исходника

```
Does the specified string correspond to a valid SVG?
```

<a id="sym-901864"></a>

## FSVGParsingUtils::FloatFromString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 35 · prototype

```
float FSVGParsingUtils::FloatFromString(const FString & InFloatString)
```

[Разбор связанной реализации](symbols-0902.md#sym-901842)

Комментарий исходника

```
Parse the provided SVG String as a float
```

<a id="sym-901865"></a>

## FSVGParsingUtils::FloatsFromString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 38 · prototype

```
TArray<float> FSVGParsingUtils::FloatsFromString(FString InFloatsString,bool bApplyScaling=true)
```

[Разбор связанной реализации](symbols-0902.md#sym-901844)

Комментарий исходника

```
Parse the provided SVG String as a list of float values
```

<a id="sym-901866"></a>

## FSVGParsingUtils::FloatFromStringWithSuffix

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 44 · prototype

```
bool FSVGParsingUtils::FloatFromStringWithSuffix(const FString & InFloatString,const FString & InSuffix,float & OutValue)
```

[Разбор связанной реализации](symbols-0902.md#sym-901843)

Комментарий исходника

```
Parse the provided SVG String as a float, removing the specified suffix.
Useful for numbers with a suffix (e.g. percentage for some gradients)
```

<a id="sym-901867"></a>

## FSVGParsingUtils::PointsFromString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 47 · prototype

```
void FSVGParsingUtils::PointsFromString(FString InPointsString,TArray<FVector2D> & OutPoints)
```

[Разбор связанной реализации](symbols-0902.md#sym-901839)

Комментарий исходника

```
Parse the provided SVG String as a list of 2D Points
```

<a id="sym-901868"></a>

## FSVGParsingUtils::ParseIntoCommandsArrayKeepDelimiters

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 50 · prototype

```
int32 FSVGParsingUtils::ParseIntoCommandsArrayKeepDelimiters(const FString & InSourceString,TArray<FString> & OutArray,const TCHAR * const * DelimArray,int32 NumDelims,bool InCullEmpty)
```

[Разбор связанной реализации](symbols-0902.md#sym-901845)

Комментарий исходника

```
Parses the SVG String as a list of SVG Commands, keeping the inner delimiters for each Command
```

<a id="sym-901869"></a>

## FSVGParsingUtils::PathMoveTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 60 · prototype

```
FVector2D FSVGParsingUtils::PathMoveTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

[Разбор связанной реализации](symbols-0902.md#sym-901850)

Комментарий исходника

```
Adds a Move To instruction to the provided Commands list.
@param OutCommands required command will be added to this list
@param InOutCursorPos cursor position to be used and updated while parsing the arguments
@param InArguments instruction arguments
@param bInIsRelative instruction can be relative or absolute
@return the initial position of the sub path starting with this MoveTo operation. Should be used to later perform a ClosePath if needed.
```

<a id="sym-901870"></a>

## FSVGParsingUtils::PathLineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 69 · prototype

```
void FSVGParsingUtils::PathLineTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

[Разбор связанной реализации](symbols-0902.md#sym-901851)

Комментарий исходника

```
Adds a Line To instruction to the provided Commands list.
@param OutCommands required command will be added to this list
@param InOutCursorPos cursor position to be used and updated while parsing the arguments
@param InArguments instruction arguments
@param bInIsRelative instruction can be relative or absolute
```

<a id="sym-901871"></a>

## FSVGParsingUtils::PathHorizontalLineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 78 · prototype

```
void FSVGParsingUtils::PathHorizontalLineTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,const TArray<float> & InArguments,bool bInIsRelative)
```

[Разбор связанной реализации](symbols-0902.md#sym-901852)

Комментарий исходника

```
Adds a Horizontal Line To instruction to the provided Commands list.
@param OutCommands required command will be added to this list
@param InOutCursorPos cursor position to be used and updated while parsing the arguments
@param InArguments instruction arguments
@param bInIsRelative instruction can be relative or absolute
```

<a id="sym-901872"></a>

## FSVGParsingUtils::PathVerticalLineTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 87 · prototype

```
void FSVGParsingUtils::PathVerticalLineTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,const TArray<float> & InArguments,bool bInIsRelative)
```

[Разбор связанной реализации](symbols-0902.md#sym-901853)

Комментарий исходника

```
Adds a Vertical Line To instruction to the provided Commands list.
@param OutCommands required command will be added to this list
@param InOutCursorPos cursor position to be used and updated while parsing the arguments
@param InArguments instruction arguments
@param bInIsRelative instruction can be relative or absolute
```

<a id="sym-901873"></a>

## FSVGParsingUtils::PathCubicBezierTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 97 · prototype

```
void FSVGParsingUtils::PathCubicBezierTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,FVector2D & InOutCursorPos2,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

[Разбор связанной реализации](symbols-0902.md#sym-901854)

Комментарий исходника

```
Adds a Cubic Bezier To instruction to the provided Commands list.
@param OutCommands required command will be added to this list
@param InOutCursorPos first cursor position to be used and updated while parsing the arguments
@param InOutCursorPos2 second cursor position to be used and updated while parsing the arguments
@param InArguments instruction arguments
@param bInIsRelative instruction can be relative or absolute
```

<a id="sym-901874"></a>

## FSVGParsingUtils::PathCubicBezierSmoothTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 107 · prototype

```
void FSVGParsingUtils::PathCubicBezierSmoothTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,FVector2D & InOutCursorPos2,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

[Разбор связанной реализации](symbols-0902.md#sym-901855)

Комментарий исходника

```
Adds a Smooth Cubic Bezier To instruction to the provided Commands list.
@param OutCommands required command will be added to this list
@param InOutCursorPos first cursor position to be used and updated while parsing the arguments
@param InOutCursorPos2 second cursor position to be used and updated while parsing the arguments
@param InArguments instruction arguments
@param bInIsRelative instruction can be relative or absolute
```

<a id="sym-901875"></a>

## FSVGParsingUtils::PathQuadraticBezierTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 117 · prototype

```
void FSVGParsingUtils::PathQuadraticBezierTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,FVector2D & InOutCursorPos2,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

[Разбор связанной реализации](symbols-0902.md#sym-901856)

Комментарий исходника

```
Adds a Quadratic Bezier To instruction to the provided Commands list.
@param OutCommands required command will be added to this list
@param InOutCursorPos first cursor position to be used and updated while parsing the arguments
@param InOutCursorPos2 second cursor position to be used and updated while parsing the arguments
@param InArguments instruction arguments
@param bInIsRelative instruction can be relative or absolute
```

<a id="sym-901876"></a>

## FSVGParsingUtils::PathQuadraticBezierSmoothTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 127 · prototype

```
void FSVGParsingUtils::PathQuadraticBezierSmoothTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,FVector2D & InOutCursorPos2,const TArray<FVector2D> & InArguments,bool bInIsRelative)
```

[Разбор связанной реализации](symbols-0902.md#sym-901857)

Комментарий исходника

```
Adds a Smooth Quadratic Bezier To instruction to the provided Commands list.
@param OutCommands required command will be added to this list
@param InOutCursorPos first cursor position to be used and updated while parsing the arguments
@param InOutCursorPos2 second cursor position to be used and updated while parsing the arguments
@param InArguments instruction arguments
@param bInIsRelative instruction can be relative or absolute
```

<a id="sym-901877"></a>

## FSVGParsingUtils::PathArcTo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 136 · prototype

```
void FSVGParsingUtils::PathArcTo(TArray<FSVGPathCommand> & OutCommands,FVector2D & InOutCursorPos,const TArray<float> & InArguments,bool bInIsRelative)
```

[Разбор связанной реализации](symbols-0902.md#sym-901861)

Комментарий исходника

```
Adds a Path Arc To instruction to the provided Commands list.
@param OutCommands required command will be added to this list
@param InOutCursorPos cursor position to be used and updated while parsing the arguments
@param InArguments instruction arguments
@param bInIsRelative instruction can be relative or absolute
```

<a id="sym-901878"></a>

## FSVGParsingUtils::ParseStringAsPathCommands

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 139 · prototype

```
TArray<TArray<FSVGPathCommand>> FSVGParsingUtils::ParseStringAsPathCommands(const FString & InString)
```

[Разбор связанной реализации](symbols-0902.md#sym-901846)

Комментарий исходника

```
Parses the specified SVG string as a list of path commands
```

<a id="sym-901879"></a>

## FSVGParsingUtils::IsURLString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 141 · prototype

```
bool FSVGParsingUtils::IsURLString(const FString & InString)
```

[Разбор связанной реализации](symbols-0902.md#sym-901847)

<a id="sym-901880"></a>

## FSVGParsingUtils::ExtractURL

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 143 · prototype

```
FString FSVGParsingUtils::ExtractURL(const FString & InString)
```

[Разбор связанной реализации](symbols-0902.md#sym-901848)

<a id="sym-901881"></a>

## FSVGParsingUtils::IsVisible

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGParsingUtils.h, строка 145 · prototype

```
bool FSVGParsingUtils::IsVisible(const TSharedRef<FSVGRawAttribute> & InAttribute)
```

[Разбор связанной реализации](symbols-0902.md#sym-901849)

<a id="sym-901882"></a>

## USVGThumbnailRenderer::CanVisualizeAsset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGThumbnailRenderer.cpp, строка 13 · function

```
bool USVGThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 13–23

```
15 Объявляет — const USVGData* SVGDataAsset = Cast<USVGData>(Object);
17 Если (IsValid(SVGDataAsset))
19   Возвращает true
22 Возвращает false
```

<a id="sym-901883"></a>

## USVGThumbnailRenderer::Draw

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGThumbnailRenderer.cpp, строка 25 · function

```
void USVGThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 25–43

```
28 Объявляет — const USVGData* SVGDataAsset = Cast<USVGData>(Object);
30 Если (SVGDataAsset->SVGTexture)
32   Объявляет — constexpr int32 CheckerDensity = 0;
33   Объявляет — const TObjectPtr<UTexture2D> Checker = UThumbnailManager::Get().CheckerboardTexture;
34   Вызывает Canvas->DrawTile( 0.0f, 0.0f, Width, Height, // Dimensions 0.0f, 0.0f, CheckerDensity, CheckerDensity, // UVs FLinearColor::White, Checker->GetResource())
39   Объявляет — FCanvasTileItem CanvasTile(FVector2D(X, Y), SVGDataAsset->SVGTexture->GetResource(), FVector2D(Width, Height), FLinearColor::White);
40   Записывает в CanvasTile.BlendMode значение SE_BLEND_AlphaBlend
41   Вызывает CanvasTile.Draw(Canvas)
```

<a id="sym-901884"></a>

## USVGThumbnailRenderer::CanVisualizeAsset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGThumbnailRenderer.h, строка 15 · prototype

```
bool USVGThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0902.md#sym-901882)

Комментарий исходника

```
~ Begin UThumbnailRenderer Interface.
```

<a id="sym-901885"></a>

## USVGThumbnailRenderer::Draw

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/SVGThumbnailRenderer.h, строка 16 · prototype

```
void USVGThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0902.md#sym-901883)

<a id="sym-901886"></a>

## FSVGRawAttribute::NewSVGAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.cpp, строка 9 · function

```
TSharedRef<FSVGRawAttribute> FSVGRawAttribute::NewSVGAttribute(const TSharedPtr<FSVGRawElement> & InParentElement,const FName & InName,const FString & InValue)
```

AST · строки 9–13

```
11 Возвращает MakeShared<FSVGRawAttribute>(FSVGRawAttribute::FPrivateToken{} , InParentElement.ToSharedRef(), InName, InValue.TrimStartAndEnd())
```

<a id="sym-901887"></a>

## FSVGRawAttribute::PrintDebugInfo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.cpp, строка 15 · function

```
void FSVGRawAttribute::PrintDebugInfo() const
```

AST · строки 15–18

```
17 Вызывает UE_LOGF(SVGImporterEditorLog, Log, "\t Attribute name: %ls, value: %ls", *Name.ToString(), *Value)
```

<a id="sym-901888"></a>

## FSVGRawAttribute::AsFloat

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.cpp, строка 20 · function

```
float FSVGRawAttribute::AsFloat() const
```

Возвращает результат FSVGParsingUtils::FloatFromString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FSVGParsingUtils::FloatFromString(Value)
```

<a id="sym-901889"></a>

## FSVGRawAttribute::AsString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.cpp, строка 25 · function

```
FString FSVGRawAttribute::AsString() const
```

AST · строки 25–28

```
27 Возвращает Value
```

<a id="sym-901890"></a>

## FSVGRawAttribute::AsPoints

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.cpp, строка 30 · function

```
void FSVGRawAttribute::AsPoints(TArray<FVector2D> & OutPoints) const
```

Передаёт управление FSVGParsingUtils::PointsFromString с аргументами Value,OutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FSVGParsingUtils::PointsFromString(Value,OutPoints)
```

<a id="sym-901891"></a>

## FSVGRawAttribute::AsFloatWithSuffix

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.cpp, строка 35 · function

```
bool FSVGRawAttribute::AsFloatWithSuffix(const FString & InSuffix,float & OutValue) const
```

Возвращает результат FSVGParsingUtils::FloatFromStringWithSuffix с аргументами Value, InSuffix, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FSVGParsingUtils::FloatFromStringWithSuffix(Value, InSuffix, OutValue)
```

<a id="sym-901892"></a>

## FSVGRawAttribute::AsPathCommands

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.cpp, строка 40 · function

```
TArray<TArray<FSVGPathCommand>> FSVGRawAttribute::AsPathCommands() const
```

Возвращает результат FSVGParsingUtils::ParseStringAsPathCommands с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FSVGParsingUtils::ParseStringAsPathCommands(Value)
```

<a id="sym-901893"></a>

## FSVGRawAttribute::NewSVGAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.h, строка 18 · prototype

```
TSharedRef<FSVGRawAttribute> FSVGRawAttribute::NewSVGAttribute(const TSharedPtr<FSVGRawElement> & InParentElement,const FName & InName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0902.md#sym-901886)

Комментарий исходника

```
Create a Raw Attribute shared ref
```

<a id="sym-901894"></a>

## FSVGRawAttribute::AsPoints

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.h, строка 21 · prototype

```
void FSVGRawAttribute::AsPoints(TArray<FVector2D> & OutPoints) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901890)

Комментарий исходника

```
Converts this Attribute Value to a list of FVector2D points
```

<a id="sym-901895"></a>

## FSVGRawAttribute::PrintDebugInfo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.h, строка 24 · prototype

```
void FSVGRawAttribute::PrintDebugInfo() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901887)

Комментарий исходника

```
Prints the name and value of this Attribute
```

<a id="sym-901896"></a>

## FSVGRawAttribute::AsFloat

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.h, строка 27 · prototype

```
float FSVGRawAttribute::AsFloat() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901888)

Комментарий исходника

```
Convert this Attribute Value to a float
```

<a id="sym-901897"></a>

## FSVGRawAttribute::AsFloatWithSuffix

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.h, строка 30 · prototype

```
bool FSVGRawAttribute::AsFloatWithSuffix(const FString & InSuffix,float & OutValue) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901891)

Комментарий исходника

```
Convert this Attribute Value to a float. Useful for numbers with a suffix (e.g. percentage for some gradients)
```

<a id="sym-901898"></a>

## FSVGRawAttribute::AsString

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.h, строка 33 · prototype

```
FString FSVGRawAttribute::AsString() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901889)

Комментарий исходника

```
Returns the plain String Attribute Value
```

<a id="sym-901899"></a>

## FSVGRawAttribute::AsPathCommands

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.h, строка 36 · prototype

```
TArray<TArray<FSVGPathCommand>> FSVGRawAttribute::AsPathCommands() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901892)

Комментарий исходника

```
Parse the SVG String as a path. Returns the list of commands describing the path
```

<a id="sym-901900"></a>

## FSVGRawAttribute::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.h, строка 39 · prototype

```
FSVGRawAttribute::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-901901"></a>

## FSVGRawAttribute::FSVGRawAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.h, строка 41 · function

```
FSVGRawAttribute::FSVGRawAttribute(FPrivateToken,const TSharedRef<FSVGRawItem> & InParent,const FName & InName,const FString & InValue)
```

AST · строки 41–46

```
43 Записывает в Parent значение InParent
44 Записывает в Name значение InName
45 Записывает в Value значение InValue
```

<a id="sym-901902"></a>

## FSVGRawAttribute::FSVGRawAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawAttribute.h, строка 48 · prototype

```
FSVGRawAttribute::FSVGRawAttribute()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-901903"></a>

## FSVGRawElement::NewSVGElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.cpp, строка 7 · function

```
TSharedRef<FSVGRawElement> FSVGRawElement::NewSVGElement(const TSharedPtr<FSVGRawElement> & InParentElement,const FName & InName,const FString & InValue)
```

AST · строки 7–10

```
9 Возвращает MakeShared<FSVGRawElement>(FSVGRawElement::FPrivateToken{}, InParentElement.ToSharedRef(), InName, InValue.TrimStartAndEnd())
```

<a id="sym-901904"></a>

## FSVGRawElement::AddChild

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.cpp, строка 12 · function

```
void FSVGRawElement::AddChild(const TSharedRef<FSVGRawElement> & InChild)
```

Передаёт управление ChildrenElements.Emplace с аргументами InChild. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает ChildrenElements.Emplace(InChild)
```

<a id="sym-901905"></a>

## FSVGRawElement::AddAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.cpp, строка 17 · function

```
void FSVGRawElement::AddAttribute(const TSharedRef<FSVGRawAttribute> & InAttribute)
```

Передаёт управление AttributesMap.Add с аргументами InAttribute->Name, InAttribute. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает AttributesMap.Add(InAttribute->Name, InAttribute)
```

<a id="sym-901906"></a>

## FSVGRawElement::PrintDebugInfo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.cpp, строка 22 · function

```
void FSVGRawElement::PrintDebugInfo()
```

AST · строки 22–35

```
24 Вызывает UE_LOGF(SVGImporterEditorLog, Log, "Element name: %ls, value: %ls", *Name.ToString(), *Value)
26 Перебор — for (const TPair<FName, TSharedPtr<FSVGRawAttribute>>& Elem : AttributesMap)
28   Вызывает Elem.Value->PrintDebugInfo()
31 Перебор — for (const TSharedPtr<FSVGRawElement>& Elem : ChildrenElements)
33   Вызывает Elem->PrintDebugInfo()
```

<a id="sym-901907"></a>

## FSVGRawElement::HasAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.cpp, строка 37 · function

```
bool FSVGRawElement::HasAttribute(const FName & InAttributeName) const
```

Возвращает результат AttributesMap.Contains с аргументами InAttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает AttributesMap.Contains(InAttributeName)
```

<a id="sym-901908"></a>

## FSVGRawElement::GetAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.cpp, строка 42 · function

```
TSharedPtr<FSVGRawAttribute> FSVGRawElement::GetAttribute(const FName & InAttributeName)
```

AST · строки 42–45

```
44 Возвращает *AttributesMap.Find(InAttributeName)
```

<a id="sym-901909"></a>

## FSVGRawElement::NewSVGElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 21 · prototype

```
TSharedRef<FSVGRawElement> FSVGRawElement::NewSVGElement(const TSharedPtr<FSVGRawElement> & InParentElement,const FName & InName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0902.md#sym-901903)

Комментарий исходника

```
Create a Raw Element Shared Ref
```

<a id="sym-901910"></a>

## FSVGRawElement::AddChild

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 24 · prototype

```
void FSVGRawElement::AddChild(const TSharedRef<FSVGRawElement> & InChild)
```

[Разбор связанной реализации](symbols-0902.md#sym-901904)

Комментарий исходника

```
Adds a child Element to this Element
```

<a id="sym-901911"></a>

## FSVGRawElement::AddAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 27 · prototype

```
void FSVGRawElement::AddAttribute(const TSharedRef<FSVGRawAttribute> & InAttribute)
```

[Разбор связанной реализации](symbols-0902.md#sym-901905)

Комментарий исходника

```
Adds an Attribute to this Element
```

<a id="sym-901912"></a>

## FSVGRawElement::PrintDebugInfo

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 30 · prototype

```
void FSVGRawElement::PrintDebugInfo()
```

[Разбор связанной реализации](symbols-0902.md#sym-901906)

Комментарий исходника

```
Prints information about this Element (own Attributes and Children)
```

<a id="sym-901913"></a>

## FSVGRawElement::HasAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 33 · prototype

```
bool FSVGRawElement::HasAttribute(const FName & InAttributeName) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901907)

Комментарий исходника

```
Checks if this Element has the specified Attribute
```

<a id="sym-901914"></a>

## FSVGRawElement::GetAttribute

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 36 · prototype

```
TSharedPtr<FSVGRawAttribute> FSVGRawElement::GetAttribute(const FName & InAttributeName)
```

[Разбор связанной реализации](symbols-0902.md#sym-901908)

Комментарий исходника

```
Retrieves the specified Attribute
```

<a id="sym-901915"></a>

## FSVGRawElement::GetChildren

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 39 · function

```
const TArray<TSharedPtr<FSVGRawElement>> & FSVGRawElement::GetChildren() const
```

Границы Ctags · строки 39–39

```
39 Возвращает ChildrenElements
```

<a id="sym-901916"></a>

## FSVGRawElement::GetAttributes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 42 · function

```
const TMap<FName,TSharedPtr<FSVGRawAttribute>> & FSVGRawElement::GetAttributes() const
```

Границы Ctags · строки 42–42

```
42 Возвращает AttributesMap
```

<a id="sym-901917"></a>

## FSVGRawElement::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 51 · prototype

```
FSVGRawElement::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-901918"></a>

## FSVGRawElement::FSVGRawElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 54 · function

```
FSVGRawElement::FSVGRawElement(FPrivateToken,const TSharedRef<FSVGRawItem> & InParent,const FName & InName,const FString & InValue)
```

AST · строки 54–59

```
56 Записывает в Parent значение InParent
57 Записывает в Name значение InName
58 Записывает в Value значение InValue
```

<a id="sym-901919"></a>

## FSVGRawElement::FSVGRawElement

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawElement.h, строка 61 · prototype

```
FSVGRawElement::FSVGRawElement()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-901920"></a>

## FSVGRawItem::FSVGRawItem

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawItem.h, строка 16 · function

```
FSVGRawItem::FSVGRawItem()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-901921"></a>

## FSVGRawItem::FSVGRawItem

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Private/Types/SVGRawItem.h, строка 19 · function

```
FSVGRawItem::FSVGRawItem(const TSharedRef<FSVGRawItem> & InParent,const FName & InName,const FString & InValue)
```

AST · строки 19–21

```
20 Инициализирует — : Parent(InParent), Name(InName), Value(InValue)
21 Пустое тело функции.
```

<a id="sym-901922"></a>

## USVGActorFactory::USVGActorFactory

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/Factories/SVGActorFactory.h, строка 13 · prototype

```
USVGActorFactory::USVGActorFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0902.md#sym-901594)

<a id="sym-901923"></a>

## USVGActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/Factories/SVGActorFactory.h, строка 17 · prototype

```
bool USVGActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0902.md#sym-901595)

Комментарий исходника

```
~ Begin UActorFactory
```

<a id="sym-901924"></a>

## USVGActorFactory::GetDefaultActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/Factories/SVGActorFactory.h, строка 18 · prototype

```
AActor * USVGActorFactory::GetDefaultActor(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0902.md#sym-901596)

<a id="sym-901925"></a>

## USVGActorFactory::SpawnActor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/Factories/SVGActorFactory.h, строка 19 · prototype

```
AActor * USVGActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0902.md#sym-901597)

<a id="sym-901926"></a>

## USVGActorFactory::PostPlaceAsset

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/Factories/SVGActorFactory.h, строка 20 · prototype

```
void USVGActorFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InHandle,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-0902.md#sym-901598)

<a id="sym-901927"></a>

## ISVGImporterEditorModule::IsLoaded

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/ISVGImporterEditorModule.h, строка 17 · function

```
bool ISVGImporterEditorModule::IsLoaded()
```

AST · строки 17–20

```
19 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-901928"></a>

## ISVGImporterEditorModule::Get

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/ISVGImporterEditorModule.h, строка 22 · function

```
ISVGImporterEditorModule & ISVGImporterEditorModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::Get().LoadModuleChecked<ISVGImporterEditorModule>(ModuleName)
```

<a id="sym-901929"></a>

## ISVGImporterEditorModule::GetStyleName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/ISVGImporterEditorModule.h, строка 27 · prototype

```
const FName ISVGImporterEditorModule::GetStyleName() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-901930"></a>

## ISVGImporterEditorModule::GetSVGImporterMenuCategoryName

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/ISVGImporterEditorModule.h, строка 29 · prototype

```
FName ISVGImporterEditorModule::GetSVGImporterMenuCategoryName() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-901931"></a>

## ISVGImporterEditorModule::AddSVGActorMenuEntries

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/ISVGImporterEditorModule.h, строка 31 · prototype

```
void ISVGImporterEditorModule::AddSVGActorMenuEntries(UToolMenu * InMenu,TSet<TWeakObjectPtr<AActor>> InActors)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-901932"></a>

## FSVGImporterEditorCommands::GetExternal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/SVGImporterEditorCommands.h, строка 10 · prototype

```
const FSVGImporterEditorCommands & FSVGImporterEditorCommands::GetExternal()
```

[Разбор связанной реализации](symbols-0902.md#sym-901655)

<a id="sym-901933"></a>

## FSVGImporterEditorCommands::GetInternal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/SVGImporterEditorCommands.h, строка 12 · prototype

```
const FSVGImporterEditorCommands & FSVGImporterEditorCommands::GetInternal()
```

[Разбор связанной реализации](symbols-0902.md#sym-901656)

<a id="sym-901934"></a>

## FSVGImporterEditorCommands::FSVGImporterEditorCommands

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/SVGImporterEditorCommands.h, строка 14 · prototype

```
FSVGImporterEditorCommands::FSVGImporterEditorCommands()
```

[Разбор связанной реализации](symbols-0902.md#sym-901657)

<a id="sym-901935"></a>

## FSVGImporterEditorCommands::RegisterCommands

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/Public/SVGImporterEditorCommands.h, строка 17 · prototype

```
void FSVGImporterEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0902.md#sym-901658)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-901936"></a>

## UE::SceneState::FDebugStateContext::FDebugStateContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateContext.h, строка 21 · prototype

```
UE::SceneState::FDebugStateContext::FDebugStateContext(uint16 InStateIndex,const FSceneStateInstance & InStateInstance)
```

[Разбор связанной реализации](symbols-0902.md#sym-901960)

<a id="sym-901937"></a>

## UE::SceneState::FDebugStateContext::GetStateIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateContext.h, строка 23 · function

```
uint16 UE::SceneState::FDebugStateContext::GetStateIndex() const
```

AST · строки 23–26

```
25 Возвращает StateIndex
```

<a id="sym-901938"></a>

## UE::SceneState::FDebugStateContext::Equals

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateContext.h, строка 28 · prototype

```
bool UE::SceneState::FDebugStateContext::Equals(const FDebugStateContext & InOther) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901961)

<a id="sym-901939"></a>

## UE::SceneState::FDebugStateInstance::FDebugStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateInstance.h, строка 24 · prototype

```
UE::SceneState::FDebugStateInstance::FDebugStateInstance(const FDebugStateContext & InContext,EExecutionStatus InInitialStatus)
```

[Разбор связанной реализации](symbols-0902.md#sym-901962)

<a id="sym-901940"></a>

## UE::SceneState::FDebugStateInstance::GetStateIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateInstance.h, строка 26 · prototype

```
uint16 UE::SceneState::FDebugStateInstance::GetStateIndex() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901963)

<a id="sym-901941"></a>

## UE::SceneState::FDebugStateInstance::operator ==

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateInstance.h, строка 29 · prototype

```
bool UE::SceneState::FDebugStateInstance::operator ==(const FDebugStateContext & InOther) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901964)

Комментарий исходника

```
Returns true if the debug instance matches the given state context information
```

<a id="sym-901942"></a>

## UE::SceneState::FDebugStateInstance::GetActivePercentage

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateInstance.h, строка 32 · prototype

```
UE_API float UE::SceneState::FDebugStateInstance::GetActivePercentage() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901965)

Комментарий исходника

```
Calculate how 'active' a state is. Returns a float value in the range [0, 1]
```

<a id="sym-901943"></a>

## UE::SceneState::FDebugStateInstance::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateInstance.h, строка 35 · prototype

```
UE_API bool UE::SceneState::FDebugStateInstance::IsValid() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901966)

Комментарий исходника

```
Determines whether the state is in a current valid state
```

<a id="sym-901944"></a>

## UE::SceneState::FDebugStateInstance::GetStatusElapsedTime

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateInstance.h, строка 41 · prototype

```
UE_API double UE::SceneState::FDebugStateInstance::GetStatusElapsedTime() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901967)

Комментарий исходника

```
Returns the elapsed time for the current execution status.
The elapsed time resets every time the execution status changes.
```

<a id="sym-901945"></a>

## UE::SceneState::FDebugStateInstance::GetExecutionStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateInstance.h, строка 43 · function

```
EExecutionStatus UE::SceneState::FDebugStateInstance::GetExecutionStatus() const
```

AST · строки 43–46

```
45 Возвращает ExecutionStatus
```

<a id="sym-901946"></a>

## UE::SceneState::FDebugStateInstance::SetExecutionStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugStateInstance.h, строка 49 · prototype

```
void UE::SceneState::FDebugStateInstance::SetExecutionStatus(EExecutionStatus InExecutionStatus)
```

[Разбор связанной реализации](symbols-0902.md#sym-901968)

Комментарий исходника

```
Sets the execution status of this state debug instance (to match with the actual executed state instance)
```

<a id="sym-901947"></a>

## UE::SceneState::FDebugger::~FDebugger

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugger.h, строка 28 · prototype

```
UE_API UE::SceneState::FDebugger::~FDebugger()
```

[Разбор связанной реализации](symbols-0902.md#sym-901969)

<a id="sym-901948"></a>

## UE::SceneState::FDebugger::AttachTo

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugger.h, строка 31 · prototype

```
UE_API void UE::SceneState::FDebugger::AttachTo(USceneStateObject * InObject)
```

[Разбор связанной реализации](symbols-0902.md#sym-901970)

Комментарий исходника

```
Called to attach this debugger to the target scene state object
```

<a id="sym-901949"></a>

## UE::SceneState::FDebugger::Detach

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugger.h, строка 34 · prototype

```
void UE::SceneState::FDebugger::Detach()
```

[Разбор связанной реализации](symbols-0902.md#sym-901971)

Комментарий исходника

```
Called to detach this debugger from any existing scene state object
```

<a id="sym-901950"></a>

## UE::SceneState::FDebugger::IsAttachedTo

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugger.h, строка 37 · prototype

```
bool UE::SceneState::FDebugger::IsAttachedTo(USceneStateObject * InObject) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901972)

Комментарий исходника

```
Returns whether this debugger is attached to the given object
```

<a id="sym-901951"></a>

## UE::SceneState::FDebugger::ForEachDebugInstanceOfState

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugger.h, строка 40 · prototype

```
UE_API void UE::SceneState::FDebugger::ForEachDebugInstanceOfState(uint16 InStateIndex,TFunctionRef<void (const FDebugStateInstance &)> InFunc)
```

[Разбор связанной реализации](symbols-0902.md#sym-901973)

Комментарий исходника

```
Calls the given functor for every state debug instance that matches the state index
```

<a id="sym-901952"></a>

## UE::SceneState::FDebugger::NotifyStateStatusChanged

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugger.h, строка 43 · prototype

```
void UE::SceneState::FDebugger::NotifyStateStatusChanged(const FDebugStateContext & InContext,UE::SceneState::EExecutionStatus InStatus)
```

[Разбор связанной реализации](symbols-0902.md#sym-901974)

Комментарий исходника

```
Called when a state instance has changed status
```

<a id="sym-901953"></a>

## UE::SceneState::FDebugger::Initialize

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugger.h, строка 47 · prototype

```
void UE::SceneState::FDebugger::Initialize()
```

[Разбор связанной реализации](symbols-0902.md#sym-901975)

Комментарий исходника

```
Populates debug state instances with currently active states
```

<a id="sym-901954"></a>

## UE::SceneState::FDebugger::CleanInvalidDebugInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Internal/Debug/SceneStateDebugger.h, строка 50 · prototype

```
void UE::SceneState::FDebugger::CleanInvalidDebugInstances()
```

[Разбор связанной реализации](symbols-0902.md#sym-901978)

Комментарий исходника

```
Removes all state debug instances that are no longer valid
```

<a id="sym-901955"></a>

## FSceneStateConduit::Link

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Conduit/SceneStateConduit.cpp, строка 13 · function

```
void FSceneStateConduit::Link(const FSceneStateConduitLink & InConduitLink,TNotNull<const UClass * > InOwnerClass)
```

AST · строки 13–34

```
15 Если (!InConduitLink.ResultPropertyName.IsNone())
17   Записывает в ResultProperty значение CastField<FStructProperty>(InOwnerClass->FindPropertyByName(InConduitLink.ResultPropertyName))
18   Вызывает check(ResultProperty)
20 Иначе
22   Записывает в ResultProperty значение nullptr
25 Если (!InConduitLink.EventName.IsNone())
27   Записывает в EvaluationEvent значение InOwnerClass->FindFunctionByName(InConduitLink.EventName)
28   Вызывает check(EvaluationEvent)
30 Иначе
32   Записывает в EvaluationEvent значение nullptr
```

<a id="sym-901956"></a>

## FSceneStateConduit::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Conduit/SceneStateConduit.cpp, строка 36 · function

```
void FSceneStateConduit::Setup(const FSceneStateExecutionContext & InContext) const
```

AST · строки 36–50

```
38 Объявляет — FSceneStateConduitInstance* Instance = InContext.FindOrAddConduitInstance(*this);
39 Если (!Instance || Instance->bInitialized)
41   Завершает вызов без значения
44 Записывает в Instance->bInitialized значение true
46 Перебор — for (const FSceneStateTransition& Transition : InContext.GetTransitions(*this))
48   Вызывает Transition.Setup(InContext)
```

<a id="sym-901957"></a>

## FSceneStateConduit::Evaluate

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Conduit/SceneStateConduit.cpp, строка 52 · function

```
bool FSceneStateConduit::Evaluate(const UE::SceneState::FTransitionEvaluationParams & InParams) const
```

AST · строки 52–62

```
55 Если (EnumHasAnyFlags(EvaluationFlags, ESceneStateTransitionEvaluationFlags::WaitForTasksToFinish) && InParams.SourceState.HasPendingTasks(InParams.ExecutionContext))
58   Возвращает false
61 Возвращает ProcessEvaluationEvent(InParams)
```

<a id="sym-901958"></a>

## FSceneStateConduit::Exit

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Conduit/SceneStateConduit.cpp, строка 64 · function

```
void FSceneStateConduit::Exit(const FSceneStateExecutionContext & InContext) const
```

Передаёт управление InContext.RemoveConduitInstance с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает InContext.RemoveConduitInstance(*this)
```

<a id="sym-901959"></a>

## FSceneStateConduit::ProcessEvaluationEvent

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Conduit/SceneStateConduit.cpp, строка 69 · function

```
bool FSceneStateConduit::ProcessEvaluationEvent(const UE::SceneState::FTransitionEvaluationParams & InParams) const
```

AST · строки 69–94

```
71 Если (EnumHasAllFlags(EvaluationFlags, ESceneStateTransitionEvaluationFlags::EvaluationEventAlwaysTrue))
73   Возвращает true
76 Если (!EvaluationEvent || !ResultProperty)
78   Возвращает false
81 Объявляет — void* FunctionParams = nullptr;
83 Объявляет — UObject* RootObject = InParams.ExecutionContext.GetRootObject();
84 Если (!ensure(RootObject))
86   Возвращает false
89 Вызывает RootObject->ProcessEvent(EvaluationEvent, FunctionParams)
91 Объявляет — const FSceneStateTransitionResult* Result = ResultProperty->ContainerPtrToValuePtr<FSceneStateTransitionResult>(RootObject);
92 Вызывает check(Result)
93 Возвращает Result->bCanTransition
```

<a id="sym-901960"></a>

## UE::SceneState::FDebugStateContext::FDebugStateContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugStateContext.cpp, строка 11 · function

```
UE::SceneState::FDebugStateContext::FDebugStateContext(uint16 InStateIndex,const FSceneStateInstance & InStateInstance)
```

AST · строки 11–15

```
12 Инициализирует — : StateIndex(InStateIndex) , StateInstanceId(InStateInstance.GetInstanceId())
14 Пустое тело функции.
```

<a id="sym-901961"></a>

## UE::SceneState::FDebugStateContext::Equals

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugStateContext.cpp, строка 17 · function

```
bool UE::SceneState::FDebugStateContext::Equals(const FDebugStateContext & InOther) const
```

AST · строки 17–21

```
19 Возвращает StateIndex == InOther.StateIndex && StateInstanceId == InOther.StateInstanceId
```

<a id="sym-901962"></a>

## UE::SceneState::FDebugStateInstance::FDebugStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugStateInstance.cpp, строка 13 · function

```
UE::SceneState::FDebugStateInstance::FDebugStateInstance(const FDebugStateContext & InContext,EExecutionStatus InInitialStatus)
```

AST · строки 13–17

```
14 Инициализирует — : DebugStateContext(InContext)
16 Вызывает SetExecutionStatus(InInitialStatus)
```

<a id="sym-901963"></a>

## UE::SceneState::FDebugStateInstance::GetStateIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugStateInstance.cpp, строка 19 · function

```
uint16 UE::SceneState::FDebugStateInstance::GetStateIndex() const
```

Возвращает результат DebugStateContext.GetStateIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает DebugStateContext.GetStateIndex()
```

<a id="sym-901964"></a>

## UE::SceneState::FDebugStateInstance::operator ==

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugStateInstance.cpp, строка 24 · function

```
bool UE::SceneState::FDebugStateInstance::operator ==(const FDebugStateContext & InOther) const
```

Возвращает результат DebugStateContext.Equals с аргументами InOther. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает DebugStateContext.Equals(InOther)
```

<a id="sym-901965"></a>

## UE::SceneState::FDebugStateInstance::GetActivePercentage

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugStateInstance.cpp, строка 29 · function

```
float UE::SceneState::FDebugStateInstance::GetActivePercentage() const
```

AST · строки 29–44

```
31 Объявляет — const double StatusElapsedTime = GetStatusElapsedTime();
33 Объявляет — const double StatusChangeTotalTime = ExecutionStatus == EExecutionStatus::Running ? EnteringTime : ExitingTime;
37 Объявляет — const float Percentage = StatusElapsedTime >= StatusChangeTotalTime ? 1.f : FMath::Clamp(static_cast<float>(StatusElapsedTime / StatusChangeTotalTime), 0.f, 1.f);
41 Возвращает ExecutionStatus == EExecutionStatus::Running ? Percentage : 1.f - Percentage
```

<a id="sym-901966"></a>

## UE::SceneState::FDebugStateInstance::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugStateInstance.cpp, строка 46 · function

```
bool UE::SceneState::FDebugStateInstance::IsValid() const
```

AST · строки 46–53

```
48 Если (ExecutionStatus == EExecutionStatus::Finished)
50   Возвращает GetStatusElapsedTime() <= ExitingTime
52 Возвращает ExecutionStatus == EExecutionStatus::Running
```

<a id="sym-901967"></a>

## UE::SceneState::FDebugStateInstance::GetStatusElapsedTime

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugStateInstance.cpp, строка 55 · function

```
double UE::SceneState::FDebugStateInstance::GetStatusElapsedTime() const
```

AST · строки 55–58

```
57 Возвращает FAppTime::GetCurrentTime() - StatusChangeTime
```

<a id="sym-901968"></a>

## UE::SceneState::FDebugStateInstance::SetExecutionStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugStateInstance.cpp, строка 60 · function

```
void UE::SceneState::FDebugStateInstance::SetExecutionStatus(EExecutionStatus InExecutionStatus)
```

AST · строки 60–67

```
62 Если (ExecutionStatus != InExecutionStatus)
64   Записывает в ExecutionStatus значение InExecutionStatus
65   Записывает в StatusChangeTime значение FAppTime::GetCurrentTime()
```

<a id="sym-901969"></a>

## UE::SceneState::FDebugger::~FDebugger

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 13 · function

```
UE::SceneState::FDebugger::~FDebugger()
```

Передаёт управление Detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Detach()
```

<a id="sym-901970"></a>

## UE::SceneState::FDebugger::AttachTo

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 18 · function

```
void UE::SceneState::FDebugger::AttachTo(USceneStateObject * InObject)
```

AST · строки 18–33

```
20 Если (DebuggedObjectWeak != InObject)
22   Вызывает Detach()
24   Записывает в DebuggedObjectWeak значение InObject
26   Если (InObject)
28     Вызывает InObject->SetDebugger(AsWeak())
31   Вызывает Initialize()
```

<a id="sym-901971"></a>

## UE::SceneState::FDebugger::Detach

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 35 · function

```
void UE::SceneState::FDebugger::Detach()
```

AST · строки 35–56

```
37 Если (!UObjectInitialized())
39   Вызывает DebuggedObjectWeak.Reset()
40   Вызывает DebugStateInstances.Empty()
41   Завершает вызов без значения
44 Объявляет — USceneStateObject* const DebuggedObject = DebuggedObjectWeak.Get();
45 Вызывает DebuggedObjectWeak.Reset()
46 Вызывает DebugStateInstances.Empty()
48 Если (DebuggedObject)
50   Объявляет — const UE::SceneState::FDebugger* const Debugger = DebuggedObject->GetDebugger().Get();
51   Если (ensure(!Debugger || Debugger == this))
53     Вызывает DebuggedObject->SetDebugger(nullptr)
```

<a id="sym-901972"></a>

## UE::SceneState::FDebugger::IsAttachedTo

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 58 · function

```
bool UE::SceneState::FDebugger::IsAttachedTo(USceneStateObject * InObject) const
```

AST · строки 58–61

```
60 Возвращает InObject && DebuggedObjectWeak == InObject
```

<a id="sym-901973"></a>

## UE::SceneState::FDebugger::ForEachDebugInstanceOfState

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 63 · function

```
void UE::SceneState::FDebugger::ForEachDebugInstanceOfState(uint16 InStateIndex,TFunctionRef<void (const FDebugStateInstance &)> InFunc)
```

AST · строки 63–74

```
65 Вызывает CleanInvalidDebugInstances()
67 Перебор — for (const FDebugStateInstance& StateDebugInstance : DebugStateInstances)
69   Если (StateDebugInstance.GetStateIndex() == InStateIndex)
71     Вызывает InFunc(StateDebugInstance)
```

<a id="sym-901974"></a>

## UE::SceneState::FDebugger::NotifyStateStatusChanged

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 76 · function

```
void UE::SceneState::FDebugger::NotifyStateStatusChanged(const FDebugStateContext & InContext,UE::SceneState::EExecutionStatus InStatus)
```

AST · строки 76–89

```
78 Вызывает CleanInvalidDebugInstances()
80 Если (FDebugStateInstance* DebugStateInstance = DebugStateInstances.FindByKey(InContext))
82   Вызывает DebugStateInstance->SetExecutionStatus(InStatus)
84 Иначе
87   Вызывает DebugStateInstances.Emplace(InContext, InStatus)
```

<a id="sym-901975"></a>

## UE::SceneState::FDebugger::Initialize

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 91 · function

```
void UE::SceneState::FDebugger::Initialize()
```

AST · строки 91–111

```
93 Объявляет — USceneStateObject* const DebuggedObject = DebuggedObjectWeak.Get();
94 Если (!DebuggedObject)
96   Завершает вызов без значения
99 Вызывает DebugStateInstances.Empty()
101 Вызывает DebuggedObject->GetContextRegistry()->ForEachExecutionContext( [This=this](const FSceneStateExecutionContext& InContext) { InContext.ForEachStateInstance( [&InContext, This](uint16 InStateIndex, const FSceneStateInstance& InStateInstance) { const FDebugStateContext StateContext(InStateIndex, InStateInstance); This->DebugStateInstances.Emplace(StateContext, InStateInstance.GetStatus()); }); })
```

<a id="sym-901976"></a>

## UE::SceneState::FDebugger::Initialize::__anon9a55eed40102

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 103 · function

```
UE::SceneState::FDebugger::Initialize::__anon9a55eed40102(const FSceneStateExecutionContext& InContext)
```

Лямбда AST · строки 103–110

```
102 Захват лямбды — [This=this]
104 Вызывает InContext.ForEachStateInstance( [&InContext, This](uint16 InStateIndex, const FSceneStateInstance& InStateInstance) { const FDebugStateContext StateContext(InStateIndex, InStateInstance); This->DebugStateInstances.Emplace(StateContext, InStateInstance.GetStatus()); })
```

<a id="sym-901977"></a>

## UE::SceneState::FDebugger::Initialize::__anon9a55eed40102::__anon9a55eed40202

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 106 · function

```
UE::SceneState::FDebugger::Initialize::__anon9a55eed40102::__anon9a55eed40202(uint16 InStateIndex, const FSceneStateInstance& InStateInstance)
```

Лямбда AST · строки 106–109

```
105 Захват лямбды — [&InContext, This]
107 Объявляет — const FDebugStateContext StateContext(InStateIndex, InStateInstance);
108 Вызывает This->DebugStateInstances.Emplace(StateContext, InStateInstance.GetStatus())
```

<a id="sym-901978"></a>

## UE::SceneState::FDebugger::CleanInvalidDebugInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 113 · function

```
void UE::SceneState::FDebugger::CleanInvalidDebugInstances()
```

AST · строки 113–120

```
115 Вызывает DebugStateInstances.RemoveAll( [](const FDebugStateInstance& InDebugInstance) { return !InDebugInstance.IsValid(); })
```

<a id="sym-901979"></a>

## UE::SceneState::FDebugger::CleanInvalidDebugInstances::__anon9a55eed40302

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Debug/SceneStateDebugger.cpp, строка 117 · function

```
UE::SceneState::FDebugger::CleanInvalidDebugInstances::__anon9a55eed40302(const FDebugStateInstance& InDebugInstance)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — []
118 Возвращает !InDebugInstance.IsValid()
```

<a id="sym-901980"></a>

## FSceneStateFunction::GetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Functions/SceneStateFunction.cpp, строка 8 · function

```
const UScriptStruct * FSceneStateFunction::GetFunctionDataType() const
```

Возвращает результат OnGetFunctionDataType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает OnGetFunctionDataType()
```

<a id="sym-901981"></a>

## FSceneStateFunction::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Functions/SceneStateFunction.cpp, строка 14 · function

```
void FSceneStateFunction::Setup(const FSceneStateExecutionContext & InContext) const
```

Передаёт управление InContext.SetupFunctionInstances с аргументами BindingsBatch. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает InContext.SetupFunctionInstances(BindingsBatch)
```

<a id="sym-901982"></a>

## FSceneStateFunction::Execute

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Functions/SceneStateFunction.cpp, строка 19 · function

```
void FSceneStateFunction::Execute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 19–23

```
21 Вызывает ApplyBindings(InContext, InFunctionInstance)
22 Вызывает OnExecute(InContext, InFunctionInstance)
```

<a id="sym-901983"></a>

## FSceneStateFunction::Cleanup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Functions/SceneStateFunction.cpp, строка 25 · function

```
void FSceneStateFunction::Cleanup(const FSceneStateExecutionContext & InContext) const
```

Передаёт управление InContext.RemoveFunctionInstances с аргументами BindingsBatch. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает InContext.RemoveFunctionInstances(BindingsBatch)
```

<a id="sym-901984"></a>

## FSceneStateFunction::ApplyBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Functions/SceneStateFunction.cpp, строка 30 · function

```
bool FSceneStateFunction::ApplyBindings(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 30–41

```
32 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SceneStateFunction_ApplyBindings)
34 Объявляет — const UE::SceneState::FApplyBatchParams ApplyBatchParams { .BindingsBatch = BindingsBatch.Get(), .TargetDataView = InFunctionInstance, };
40 Возвращает ApplyBatch(InContext, ApplyBatchParams)
```

<a id="sym-901985"></a>

## FSceneState::Enter

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 17 · function

```
void FSceneState::Enter(const FSceneStateExecutionContext & InContext) const
```

AST · строки 17–70

```
19 Объявляет — using namespace UE::SceneState;
21 Объявляет — const FReentryGuard ReentryGuard(ReentryHandle, InContext);
22 Если (ReentryGuard.IsReentry())
24   Завершает вызов без значения
28 Объявляет — FSceneStateInstance& Instance = InContext.FindOrAddStateInstance(*this);
29 Если (Instance.GetStatus() == EExecutionStatus::Running)
31   Завершает вызов без значения
34 Вызывает UE_LOGF(LogSceneState, Verbose, "State (%ls) receiving enter", GetStateName(InContext).GetData())
36 Вызывает Instance.Setup(*this)
37 Вызывает InContext.SetStateStatus(*this, Instance, EExecutionStatus::Running)
38 Вызывает InContext.SetupFunctionInstances(BindingsBatch)
41 Вызывает CaptureEvents(InContext)
42 Вызывает AllocateTaskInstances(InContext, InContext.GetTemplateTaskInstances(*this))
43 Вызывает ApplyBindings(InContext, Instance)
45 Перебор — for (const FSceneStateTransition& Transition : InContext.GetTransitions(*this))
47   Вызывает Transition.Setup(InContext)
50 Перебор — for (const FSceneStateMachine& StateMachine : InContext.GetStateMachines(*this))
52   Вызывает StateMachine.Setup(InContext)
56 Вызывает InContext.ForEachTask(*this, [&InContext, &Instance](const FSceneStateTask& InTask, uint16 InTaskRelativeIndex)->EIterationResult { const FStructView TaskInstance = Instance.GetTaskInstances()[InTaskRelativeIndex]; InTask.Setup(InContext, TaskInstance); return EIterationResult::Continue; })
64 Перебор — for (const FSceneStateMachine& StateMachine : InContext.GetStateMachines(*this))
66   Вызывает StateMachine.Start(InContext)
69 Вызывает UpdateActiveTasks(InContext, Instance)
```

<a id="sym-901986"></a>

## FSceneState::Enter::__anond8c103f90102

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 58 · function

```
EIterationResult FSceneState::Enter::__anond8c103f90102(const FSceneStateTask& InTask, uint16 InTaskRelativeIndex)
```

Лямбда AST · строки 58–62

```
57 Захват лямбды — [&InContext, &Instance]
59 Объявляет — const FStructView TaskInstance = Instance.GetTaskInstances()[InTaskRelativeIndex];
60 Вызывает InTask.Setup(InContext, TaskInstance)
61 Возвращает EIterationResult::Continue
```

<a id="sym-901987"></a>

## FSceneState::Tick

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 72 · function

```
void FSceneState::Tick(const FSceneStateExecutionContext & InContext,float InDeltaSeconds) const
```

AST · строки 72–104

```
74 Объявляет — using namespace UE::SceneState;
76 Объявляет — const FReentryGuard ReentryGuard(ReentryHandle, InContext);
77 Если (ReentryGuard.IsReentry())
79   Завершает вызов без значения
82 Объявляет — FSceneStateInstance* Instance = InContext.FindStateInstance(*this);
83 Если (!Instance || Instance->GetStatus() != EExecutionStatus::Running)
85   Завершает вызов без значения
88 Вызывает UE_LOGF(LogSceneState, VeryVerbose, "State (%ls) receiving tick", GetStateName(InContext).GetData())
90 Вызывает UpdateActiveTasks(InContext, *Instance)
92 Перебор — for (const FSceneStateMachine& StateMachine : InContext.GetStateMachines(*this))
94   Вызывает StateMachine.Tick(InContext, InDeltaSeconds)
97 Вызывает InContext.ForEachTask(*this, [&InContext, Instance, InDeltaSeconds](const FSceneStateTask& InTask, uint16 InTaskRelativeIndex) { const FStructView TaskInstance = Instance->GetTaskInstances()[InTaskRelativeIndex]; InTask.Tick(InContext, TaskInstance, InDeltaSeconds); return EIterationResult::Continue; })
```

<a id="sym-901988"></a>

## FSceneState::Tick::__anond8c103f90202

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 99 · function

```
FSceneState::Tick::__anond8c103f90202(const FSceneStateTask& InTask, uint16 InTaskRelativeIndex)
```

Лямбда AST · строки 99–103

```
98 Захват лямбды — [&InContext, Instance, InDeltaSeconds]
100 Объявляет — const FStructView TaskInstance = Instance->GetTaskInstances()[InTaskRelativeIndex];
101 Вызывает InTask.Tick(InContext, TaskInstance, InDeltaSeconds)
102 Возвращает EIterationResult::Continue
```

<a id="sym-901989"></a>

## FSceneState::Exit

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 106 · function

```
void FSceneState::Exit(const FSceneStateExecutionContext & InContext) const
```

AST · строки 106–151

```
108 Объявляет — using namespace UE::SceneState;
110 Объявляет — const FReentryGuard ReentryGuard(ReentryHandle, InContext);
111 Если (ReentryGuard.IsReentry())
113   Завершает вызов без значения
116 Объявляет — FSceneStateInstance* Instance = InContext.FindStateInstance(*this);
117 Если (!Instance || Instance->GetStatus() != EExecutionStatus::Running)
119   Завершает вызов без значения
122 Вызывает UE_LOGF(LogSceneState, Verbose, "State (%ls) receiving exit", GetStateName(InContext).GetData())
125 Перебор — for (const FSceneStateMachine& StateMachine : InContext.GetStateMachines(*this))
127   Вызывает StateMachine.Stop(InContext)
131 Вызывает InContext.ForEachTask(*this, [&InContext, Instance](const FSceneStateTask& InTask, uint16 InTaskRelativeIndex) { const FStructView TaskInstance = Instance->GetTaskInstances()[InTaskRelativeIndex]; InTask.Stop(InContext, TaskInstance, ESceneStateTaskStopReason::State); return EIterationResult::Continue; })
140 Перебор — for (const FSceneStateTransition& Transition : InContext.GetTransitions(*this))
142   Вызывает Transition.Exit(InContext)
145 Вызывает InContext.SetStateStatus(*this, *Instance, EExecutionStatus::Finished)
147 Вызывает InContext.RemoveStateInstance(*this)
148 Вызывает InContext.RemoveFunctionInstances(BindingsBatch)
150 Вызывает ResetCapturedEvents(InContext)
```

<a id="sym-901990"></a>

## FSceneState::Exit::__anond8c103f90302

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 133 · function

```
FSceneState::Exit::__anond8c103f90302(const FSceneStateTask& InTask, uint16 InTaskRelativeIndex)
```

Лямбда AST · строки 133–137

```
132 Захват лямбды — [&InContext, Instance]
134 Объявляет — const FStructView TaskInstance = Instance->GetTaskInstances()[InTaskRelativeIndex];
135 Вызывает InTask.Stop(InContext, TaskInstance, ESceneStateTaskStopReason::State)
136 Возвращает EIterationResult::Continue
```

<a id="sym-901991"></a>

## FSceneState::GetParameters

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 153 · function

```
const FInstancedPropertyBag & FSceneState::GetParameters() const
```

Границы Ctags · строки 153–156

```
155 Возвращает Parameters
```

<a id="sym-901992"></a>

## FSceneState::GetParametersStruct

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 158 · function

```
const UStruct * FSceneState::GetParametersStruct() const
```

Возвращает результат Parameters.GetPropertyBagStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Parameters.GetPropertyBagStruct()
```

<a id="sym-901993"></a>

## FSceneState::UpdateActiveTasks

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 163 · function

```
void FSceneState::UpdateActiveTasks(const FSceneStateExecutionContext & InContext,FSceneStateInstance & InStateInstance) const
```

AST · строки 163–195

```
165 Объявляет — using namespace UE::SceneState;
168 Вызывает InContext.ForEachTask(*this, [&InContext, StartingIndex=TaskRange.Index, &InStateInstance](const FSceneStateTask& InTask, uint16 InTaskRelativeIndex)->EIterationResult { if (InStateInstance.GetTaskStatus(InTaskRelativeIndex) != EExecutionStatus::NotStarted) { return EIterationResult::Continue; } bool bPrerequisitesMet = true; for (uint16 PrerequisiteIndex : InContext.GetTaskPrerequisites(InTask)) { // Prerequisite indices are stored relative if (InStateInstance.GetTaskStatus(PrerequisiteIndex) != EExecutionStatus::Finished) { bPrerequisitesMet = false; break; } } if (bPrerequisitesMet) { const FStructView TaskInstance = InStateInstance.GetTaskInstances()[InTaskRelativeIndex]; InTask.Start(InContext, TaskInstance); } return EIterationResult::Continue; })
```

<a id="sym-901994"></a>

## FSceneState::UpdateActiveTasks::__anond8c103f90402

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 170 · function

```
EIterationResult FSceneState::UpdateActiveTasks::__anond8c103f90402(const FSceneStateTask& InTask, uint16 InTaskRelativeIndex)
```

Лямбда AST · строки 170–194

```
169 Захват лямбды — [&InContext, StartingIndex=TaskRange.Index, &InStateInstance]
171 Если (InStateInstance.GetTaskStatus(InTaskRelativeIndex) != EExecutionStatus::NotStarted)
173   Возвращает EIterationResult::Continue
176 Объявляет — bool bPrerequisitesMet = true;
177 Перебор — for (uint16 PrerequisiteIndex : InContext.GetTaskPrerequisites(InTask))
180   Если (InStateInstance.GetTaskStatus(PrerequisiteIndex) != EExecutionStatus::Finished)
182     Записывает в bPrerequisitesMet значение false
183     Выходит из ближайшего цикла или switch — break;
187 Если (bPrerequisitesMet)
189   Объявляет — const FStructView TaskInstance = InStateInstance.GetTaskInstances()[InTaskRelativeIndex];
190   Вызывает InTask.Start(InContext, TaskInstance)
193 Возвращает EIterationResult::Continue
```

<a id="sym-901995"></a>

## FSceneState::GetStateName

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 197 · function

```
FStringView FSceneState::GetStateName(const FSceneStateExecutionContext & InContext) const
```

AST · строки 197–206

```
199 Ветка препроцессора — #if WITH_EDITOR
200   Если (const FSceneStateMetadata* StateMetadata = InContext.GetStateMetadata(*this))
202     Возвращает StateMetadata->StateName
205 Возвращает FStringView()
```

<a id="sym-901996"></a>

## FSceneState::HasPendingTasks

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 208 · function

```
bool FSceneState::HasPendingTasks(const FSceneStateExecutionContext & InContext) const
```

AST · строки 208–232

```
210 Объявляет — using namespace UE::SceneState;
212 Объявляет — FSceneStateInstance* const Instance = InContext.FindStateInstance(*this);
213 Если (!Instance || Instance->GetStatus() != EExecutionStatus::Running)
215   Возвращает false
218 Объявляет — bool bHasPendingTask = false;
220 Вызывает InContext.ForEachTask(*this, [&InContext, &bHasPendingTask, Instance](const FSceneStateTask& InTask, uint16 InTaskRelativeIndex)->EIterationResult { if (Instance->GetTaskStatus(InTaskRelativeIndex) != EExecutionStatus::Finished) { bHasPendingTask = true; return EIterationResult::Break; } return EIterationResult::Continue; })
231 Возвращает bHasPendingTask
```

<a id="sym-901997"></a>

## FSceneState::HasPendingTasks::__anond8c103f90502

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 222 · function

```
EIterationResult FSceneState::HasPendingTasks::__anond8c103f90502(const FSceneStateTask& InTask, uint16 InTaskRelativeIndex)
```

Лямбда AST · строки 222–229

```
221 Захват лямбды — [&InContext, &bHasPendingTask, Instance]
223 Если (Instance->GetTaskStatus(InTaskRelativeIndex) != EExecutionStatus::Finished)
225   Записывает в bHasPendingTask значение true
226   Возвращает EIterationResult::Break
228 Возвращает EIterationResult::Continue
```

<a id="sym-901998"></a>

## FSceneState::AllocateTaskInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 234 · function

```
void FSceneState::AllocateTaskInstances(const FSceneStateExecutionContext & InContext,TConstArrayView<FConstStructView> InTemplateTaskInstances) const
```

AST · строки 234–249

```
236 Объявляет — FSceneStateInstance& StateInstance = InContext.FindOrAddStateInstance(*this);
239 Записывает в StateInstance.GetTaskInstances() значение InTemplateTaskInstances
242 Вызывает InstanceTaskObjects(InContext.GetRootObject() , UE::SceneState::GetStructViews(StateInstance.GetTaskInstances()) , InTemplateTaskInstances , [](FObjectDuplicationParameters& InParams)->UObject* { return StaticDuplicateObjectEx(InParams); })
```

<a id="sym-901999"></a>

## FSceneState::AllocateTaskInstances::__anond8c103f90602

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 246 · function

```
UObject * FSceneState::AllocateTaskInstances::__anond8c103f90602(FObjectDuplicationParameters& InParams)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — []
247 Возвращает StaticDuplicateObjectEx(InParams)
```

<a id="sym-902000"></a>

## FSceneState::ApplyBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 251 · function

```
bool FSceneState::ApplyBindings(const FSceneStateExecutionContext & InContext,FSceneStateInstance & InStateInstance) const
```

AST · строки 251–262

```
253 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SceneState_ApplyBindings)
255 Объявляет — const UE::SceneState::FApplyBatchParams ApplyBatchParams { .BindingsBatch = BindingsBatch.Get(), .TargetDataView = InStateInstance.GetParameters().GetMutableValue(), };
261 Возвращает ApplyBatch(InContext, ApplyBatchParams)
```

