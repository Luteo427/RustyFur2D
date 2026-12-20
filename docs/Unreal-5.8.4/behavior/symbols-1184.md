# Записи 1183001–1184000

[По модулям](README.md) · [Предыдущий том](symbols-1183.md) · [Следующий том](symbols-1185.md)

<a id="sym-1183001"></a>

## FARTraceResult::GetLocalTransform

Source/Runtime/AugmentedReality/Private/ARTraceResult.cpp, строка 53 · function

```
FTransform FARTraceResult::GetLocalTransform() const
```

AST · строки 53–56

```
55 Возвращает LocalTransform
```

<a id="sym-1183002"></a>

## FARTraceResult::GetTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARTraceResult.cpp, строка 58 · function

```
UARTrackedGeometry * FARTraceResult::GetTrackedGeometry() const
```

AST · строки 58–61

```
60 Возвращает TrackedGeometry
```

<a id="sym-1183003"></a>

## FARTraceResult::GetTraceChannel

Source/Runtime/AugmentedReality/Private/ARTraceResult.cpp, строка 63 · function

```
EARLineTraceChannels FARTraceResult::GetTraceChannel() const
```

AST · строки 63–66

```
65 Возвращает TraceChannel
```

<a id="sym-1183004"></a>

## UARTrackedGeometry::UARTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 16 · function

```
UARTrackedGeometry::UARTrackedGeometry()
```

AST · строки 16–21

```
17 Инициализирует — :TrackingState(EARTrackingState::Tracking) ,NativeResource(nullptr)
19 Пустое тело функции.
```

<a id="sym-1183005"></a>

## UARTrackedGeometry::InitializeNativeResource

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 23 · function

```
void UARTrackedGeometry::InitializeNativeResource(IARRef * InNativeResource)
```

Передаёт управление NativeResource.Reset с аргументами InNativeResource. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает NativeResource.Reset(InNativeResource)
```

<a id="sym-1183006"></a>

## UARTrackedGeometry::DebugDraw

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 28 · function

```
void UARTrackedGeometry::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds) const
```

AST · строки 28–35

```
30 Объявляет — const FTransform WorldTrans = GetLocalToWorldTransform();
31 Объявляет — const FVector Location = WorldTrans.GetLocation();
32 Объявляет — const FRotator Rotation = FRotator(WorldTrans.GetRotation());
33 Объявляет — const FVector Scale3D = WorldTrans.GetScale3D();
34 Вызывает DrawDebugCoordinateSystem(World, Location, Rotation, (float)Scale3D.X, true, PersistForSeconds, 0, OutlineThickness)
```

<a id="sym-1183007"></a>

## UARTrackedGeometry::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 37 · function

```
void UARTrackedGeometry::GetNetworkPayload(FARMeshUpdatePayload & Payload)
```

AST · строки 37–42

```
39 Записывает в Payload.WorldTransform значение GetLocalToWorldTransform()
40 Записывает в Payload.ObjectClassification значение ObjectClassification
41 Вызывает UpdateSessionPayload(Payload.SessionPayload)
```

<a id="sym-1183008"></a>

## UARTrackedGeometry::GetARSystem

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 44 · function

```
TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> UARTrackedGeometry::GetARSystem() const
```

AST · строки 44–48

```
46 Объявляет — auto MyARSystem = ARSystem.Pin();
47 Возвращает MyARSystem
```

<a id="sym-1183009"></a>

## UARTrackedGeometry::UpdateSessionPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 50 · function

```
void UARTrackedGeometry::UpdateSessionPayload(FARSessionPayload & Payload) const
```

AST · строки 50–56

```
52 Если (auto MyARSystem = ARSystem.Pin())
54   Вызывает Payload.FromSessionConfig(MyARSystem->GetSessionConfig())
```

<a id="sym-1183010"></a>

## UARTrackedGeometry::GetLocalToTrackingTransform

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 58 · function

```
FTransform UARTrackedGeometry::GetLocalToTrackingTransform() const
```

AST · строки 58–61

```
60 Возвращает LocalToAlignedTrackingTransform
```

<a id="sym-1183011"></a>

## UARTrackedGeometry::GetLocalToTrackingTransform_NoAlignment

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 63 · function

```
FTransform UARTrackedGeometry::GetLocalToTrackingTransform_NoAlignment() const
```

AST · строки 63–66

```
65 Возвращает LocalToTrackingTransform
```

<a id="sym-1183012"></a>

## UARTrackedGeometry::GetTrackingState

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 68 · function

```
EARTrackingState UARTrackedGeometry::GetTrackingState() const
```

AST · строки 68–71

```
70 Возвращает TrackingState
```

<a id="sym-1183013"></a>

## UARTrackedGeometry::IsTracked

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 73 · function

```
bool UARTrackedGeometry::IsTracked() const
```

Результат определяет оператор == для левого операнда TrackingState и правого операнда EARTrackingState::Tracking.

AST · строки 73–76

```
75 Возвращает TrackingState == EARTrackingState::Tracking
```

<a id="sym-1183014"></a>

## UARTrackedGeometry::SetTrackingState

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 78 · function

```
void UARTrackedGeometry::SetTrackingState(EARTrackingState NewState)
```

Передаёт управление UpdateTrackingState с аргументами NewState. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает UpdateTrackingState(NewState)
```

<a id="sym-1183015"></a>

## UARTrackedGeometry::GetLocalToWorldTransform

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 83 · function

```
FTransform UARTrackedGeometry::GetLocalToWorldTransform() const
```

AST · строки 83–93

```
85 Если (auto XRSystem = GEngine->XRSystem.Get())
87   Возвращает GetLocalToTrackingTransform() * XRSystem->GetTrackingToWorldTransform()
89 Иначе
91   Возвращает GetLocalToTrackingTransform()
```

<a id="sym-1183016"></a>

## UARTrackedGeometry::GetLastUpdateFrameNumber

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 95 · function

```
int32 UARTrackedGeometry::GetLastUpdateFrameNumber() const
```

AST · строки 95–98

```
97 Возвращает LastUpdateFrameNumber
```

<a id="sym-1183017"></a>

## UARTrackedGeometry::GetDebugName

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 100 · function

```
FName UARTrackedGeometry::GetDebugName() const
```

AST · строки 100–103

```
102 Возвращает DebugName
```

<a id="sym-1183018"></a>

## UARTrackedGeometry::GetName

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 105 · function

```
const FString & UARTrackedGeometry::GetName() const
```

Границы Ctags · строки 105–108

```
107 Возвращает AnchorName
```

<a id="sym-1183019"></a>

## UARTrackedGeometry::SetName

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 110 · function

```
void UARTrackedGeometry::SetName(const FString & InName)
```

Выполняет присваивание AnchorName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в AnchorName значение InName
```

<a id="sym-1183020"></a>

## UARTrackedGeometry::GetLastUpdateTimestamp

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 115 · function

```
float UARTrackedGeometry::GetLastUpdateTimestamp() const
```

AST · строки 115–118

```
117 Возвращает (float)LastUpdateTimestamp
```

<a id="sym-1183021"></a>

## UARTrackedGeometry::UpdateTrackedGeometryNoMove

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 119 · function

```
void UARTrackedGeometry::UpdateTrackedGeometryNoMove(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp)
```

AST · строки 119–125

```
121 Записывает в ARSystem значение InTrackingSystem
122 Записывает в LastUpdateFrameNumber значение FrameNumber
123 Записывает в LastUpdateTimestamp значение Timestamp
124 Вызывает SetTrackingState(EARTrackingState::Tracking)
```

<a id="sym-1183022"></a>

## UARTrackedGeometry::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 127 · function

```
void UARTrackedGeometry::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform)
```

AST · строки 127–136

```
129 Записывает в ARSystem значение InTrackingSystem
130 Записывает в LocalToTrackingTransform значение InLocalToTrackingTransform
131 Записывает в LastUpdateFrameNumber значение FrameNumber
132 Записывает в LastUpdateTimestamp значение Timestamp
133 Вызывает UpdateAlignmentTransform(InAlignmentTransform)
135 Вызывает SetTrackingState(EARTrackingState::Tracking)
```

<a id="sym-1183023"></a>

## UARTrackedGeometry::UpdateTrackingState

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 138 · function

```
void UARTrackedGeometry::UpdateTrackingState(EARTrackingState NewTrackingState)
```

AST · строки 138–150

```
140 Записывает в TrackingState значение NewTrackingState
142 Если (TrackingState == EARTrackingState::StoppedTracking)
144   Если (NativeResource.IsValid())
147     Вызывает NativeResource->RemoveRef()
```

<a id="sym-1183024"></a>

## UARTrackedGeometry::UpdateAlignmentTransform

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 152 · function

```
void UARTrackedGeometry::UpdateAlignmentTransform(const FTransform & NewAlignmentTransform)
```

AST · строки 152–161

```
154 Записывает в LocalToAlignedTrackingTransform значение LocalToTrackingTransform * NewAlignmentTransform
156 Если (UnderlyingMesh)
159   Вызывает UnderlyingMesh->SetWorldTransform(GetLocalToWorldTransform())
```

<a id="sym-1183025"></a>

## UARTrackedGeometry::SetDebugName

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 163 · function

```
void UARTrackedGeometry::SetDebugName(FName InDebugName)
```

Выполняет присваивание DebugName из InDebugName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в DebugName значение InDebugName
```

<a id="sym-1183026"></a>

## UARTrackedGeometry::GetNativeResource

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 168 · function

```
IARRef * UARTrackedGeometry::GetNativeResource()
```

Возвращает результат NativeResource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает NativeResource.Get()
```

<a id="sym-1183027"></a>

## UARTrackedGeometry::GetUnderlyingMesh

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 173 · function

```
UMRMeshComponent * UARTrackedGeometry::GetUnderlyingMesh()
```

AST · строки 173–176

```
175 Возвращает UnderlyingMesh
```

<a id="sym-1183028"></a>

## UARTrackedGeometry::SetUnderlyingMesh

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 178 · function

```
void UARTrackedGeometry::SetUnderlyingMesh(UMRMeshComponent * InMRMeshComponent)
```

Выполняет присваивание UnderlyingMesh из InMRMeshComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в UnderlyingMesh значение InMRMeshComponent
```

<a id="sym-1183029"></a>

## UARPlaneGeometry::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 186 · function

```
void UARPlaneGeometry::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,const FVector InCenter,const FVector InExtent)
```

AST · строки 186–199

```
188 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform)
189 Записывает в Center значение InCenter
190 Записывает в Extent значение InExtent
192 Вызывает BoundaryPolygon.Empty(4)
193 Вызывает BoundaryPolygon.Add(FVector(-Extent.X, -Extent.Y, 0.0f))
194 Вызывает BoundaryPolygon.Add(FVector(Extent.X, -Extent.Y, 0.0f))
195 Вызывает BoundaryPolygon.Add(FVector(Extent.X, Extent.Y, 0.0f))
196 Вызывает BoundaryPolygon.Add(FVector(-Extent.X, Extent.Y, 0.0f))
198 Записывает в SubsumedBy значение nullptr
```

<a id="sym-1183030"></a>

## UARPlaneGeometry::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 201 · function

```
void UARPlaneGeometry::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,const FVector InCenter,const FVector InExtent,const TArray<FVector> & InBoundingPoly,UARPlaneGeometry * InSubsumedBy)
```

AST · строки 201–210

```
203 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform)
204 Записывает в Center значение InCenter
205 Записывает в Extent значение InExtent
207 Записывает в BoundaryPolygon значение InBoundingPoly
209 Записывает в SubsumedBy значение InSubsumedBy
```

<a id="sym-1183031"></a>

## UARPlaneGeometry::DebugDraw

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 212 · function

```
void UARPlaneGeometry::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds) const
```

AST · строки 212–233

```
214 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
215 Объявляет — const FColor OutlineRGB = OutlineColor.ToFColor(false);
216 Если (BoundaryPolygon.Num() > 2)
218   Объявляет — FVector LastVert = LocalToWorldTransform.TransformPosition(BoundaryPolygon[0]);
219   Цикл — for (int32 i=1; i<BoundaryPolygon.Num(); ++i)
221     Объявляет — const FVector NewVert = LocalToWorldTransform.TransformPosition(BoundaryPolygon[i]);
222     Вызывает DrawDebugLine(World, LastVert, NewVert, OutlineRGB, PersistForSeconds > 0 ? true : false, PersistForSeconds, 0, OutlineThickness)
223     Записывает в LastVert значение NewVert
225   Вызывает DrawDebugLine(World, LastVert, LocalToWorldTransform.TransformPosition(BoundaryPolygon[0]), OutlineRGB, PersistForSeconds > 0 ? true : false, PersistForSeconds, 0, OutlineThickness)
228 Объявляет — const FVector WorldSpaceCenter = LocalToWorldTransform.TransformPosition(Center);
229 Вызывает DrawDebugBox( World, WorldSpaceCenter, Extent, LocalToWorldTransform.GetRotation(), OutlineRGB, false, PersistForSeconds, 0, 0.1f*OutlineThickness )
231 Объявляет — const FString CurAnchorDebugName = GetDebugName().ToString();
232 Вызывает ARDebugHelpers::DrawDebugString( World, WorldSpaceCenter, CurAnchorDebugName, 0.25f*OutlineThickness, OutlineRGB, PersistForSeconds, true)
```

<a id="sym-1183032"></a>

## UARPlaneGeometry::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 235 · function

```
void UARPlaneGeometry::GetNetworkPayload(FARPlaneUpdatePayload & Payload)
```

AST · строки 235–246

```
237 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
239 Записывает в Payload.WorldTransform значение LocalToWorldTransform
240 Записывает в Payload.Center значение Center
241 Записывает в Payload.Extents значение Extent
242 Записывает в Payload.BoundaryVertices значение BoundaryPolygon
243 Записывает в Payload.ObjectClassification значение ObjectClassification
245 Вызывает UpdateSessionPayload(Payload.SessionPayload)
```

<a id="sym-1183033"></a>

## UARTrackedImage::DebugDraw

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 248 · function

```
void UARTrackedImage::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds) const
```

AST · строки 248–260

```
250 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
251 Объявляет — const FString CurAnchorDebugName = FString::Printf(TEXT("%s - %s"), *GetDebugName().ToString(), *DetectedImage->GetFriendlyName());
252 Объявляет — const FColor OutlineRGB = OutlineColor.ToFColor(false);
254 Объявляет — FVector Extent(DetectedImage->GetPhysicalHeight() / 2.f, DetectedImage->GetPhysicalWidth() / 2.f, 0.f);
256 Объявляет — const FVector WorldSpaceCenter = LocalToWorldTransform.GetLocation();
257 Вызывает DrawDebugBox(World, WorldSpaceCenter, Extent, LocalToWorldTransform.GetRotation(), OutlineRGB, false, PersistForSeconds, 0, 0.1f * OutlineThickness)
259 Вызывает ARDebugHelpers::DrawDebugString(World, WorldSpaceCenter, CurAnchorDebugName, 0.25f * OutlineThickness, OutlineRGB, PersistForSeconds, true)
```

<a id="sym-1183034"></a>

## UARTrackedImage::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 262 · function

```
void UARTrackedImage::GetNetworkPayload(FARImageUpdatePayload & Payload)
```

AST · строки 262–269

```
264 Записывает в Payload.WorldTransform значение GetLocalToWorldTransform()
265 Записывает в Payload.DetectedImage значение DetectedImage
266 Записывает в Payload.EstimatedSize значение EstimatedSize
268 Вызывает UpdateSessionPayload(Payload.SessionPayload)
```

<a id="sym-1183035"></a>

## UARTrackedImage::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 271 · function

```
void UARTrackedImage::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FVector2D InEstimatedSize,UARCandidateImage * InDetectedImage)
```

AST · строки 271–283

```
273 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform)
274 Записывает в EstimatedSize значение InEstimatedSize
275 Записывает в DetectedImage значение InDetectedImage
276 Записывает в ObjectClassification значение EARObjectClassification::Image
278 Если ((EstimatedSize.X == 0.f || EstimatedSize.Y == 0.f) && DetectedImage)
280   Записывает в EstimatedSize.X значение DetectedImage->GetPhysicalWidth()
281   Записывает в EstimatedSize.Y значение DetectedImage->GetPhysicalHeight()
```

<a id="sym-1183036"></a>

## UARTrackedImage::GetEstimateSize

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 285 · function

```
FVector2D UARTrackedImage::GetEstimateSize()
```

AST · строки 285–288

```
287 Возвращает EstimatedSize
```

<a id="sym-1183037"></a>

## UARTrackedQRCode::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 290 · function

```
void UARTrackedQRCode::GetNetworkPayload(FARQRCodeUpdatePayload & Payload)
```

AST · строки 290–300

```
292 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
294 Записывает в Payload.WorldTransform значение LocalToWorldTransform
295 Записывает в Payload.Extents значение FVector(EstimatedSize.X, EstimatedSize.Y, 0.0f)
297 Записывает в Payload.QRCode значение QRCode
299 Вызывает UpdateSessionPayload(Payload.SessionPayload)
```

<a id="sym-1183038"></a>

## UARTrackedQRCode::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 302 · function

```
void UARTrackedQRCode::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FVector2D InEstimatedSize,const FString & CodeData,int32 InVersion)
```

AST · строки 302–307

```
304 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform, InEstimatedSize, nullptr)
305 Записывает в QRCode значение CodeData
306 Записывает в Version значение InVersion
```

<a id="sym-1183039"></a>

## UARFaceGeometry::UpdateFaceGeometry

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 309 · function

```
void UARFaceGeometry::UpdateFaceGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FARBlendShapeMap & InBlendShapes,TArray<FVector> & InVertices,const TArray<int32> & Indices,TArray<FVector2D> & InUVs,const FTransform & InLeftEyeTransform,const FTransform & InRightEyeTransform,const FVector & InLookAtTarget)
```

AST · строки 309–325

```
311 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform)
312 Записывает в BlendShapes значение MoveTemp(InBlendShapes)
313 Записывает в VertexBuffer значение MoveTemp(InVertices)
314 Записывает в UVs значение MoveTemp(InUVs)
316 Если (IndexBuffer.Num() == 0)
318   Записывает в IndexBuffer значение Indices
321 Записывает в LeftEyeTransform значение InLeftEyeTransform
322 Записывает в RightEyeTransform значение InRightEyeTransform
323 Записывает в LookAtTarget значение InLookAtTarget
324 Записывает в ObjectClassification значение EARObjectClassification::Face
```

<a id="sym-1183040"></a>

## UARTrackedPoint::DebugDraw

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 327 · function

```
void UARTrackedPoint::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds) const
```

AST · строки 327–335

```
329 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
330 Объявляет — const FString CurAnchorDebugName = GetDebugName().ToString();
331 Объявляет — const FColor OutlineRGB =OutlineColor.ToFColor(false);
332 Вызывает ARDebugHelpers::DrawDebugString( World, LocalToWorldTransform.GetLocation(), CurAnchorDebugName, 0.25f*OutlineThickness, OutlineRGB, PersistForSeconds, true)
334 Вызывает DrawDebugPoint(World, LocalToWorldTransform.GetLocation(), 0.5f, OutlineRGB, false, PersistForSeconds, 0)
```

<a id="sym-1183041"></a>

## UARTrackedPoint::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 337 · function

```
void UARTrackedPoint::GetNetworkPayload(FARPointUpdatePayload & Payload)
```

AST · строки 337–339

```
338 Пустое тело функции.
```

<a id="sym-1183042"></a>

## UARTrackedPoint::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 341 · function

```
void UARTrackedPoint::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform)
```

Передаёт управление Super::UpdateTrackedGeometry с аргументами InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform)
```

<a id="sym-1183043"></a>

## UARFaceGeometry::DebugDraw

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 346 · function

```
void UARFaceGeometry::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds) const
```

Передаёт управление Super::DebugDraw с аргументами World, OutlineColor, OutlineThickness, PersistForSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает Super::DebugDraw(World, OutlineColor, OutlineThickness, PersistForSeconds)
```

<a id="sym-1183044"></a>

## UARFaceGeometry::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 351 · function

```
void UARFaceGeometry::GetNetworkPayload(FARFaceUpdatePayload & Payload)
```

AST · строки 351–362

```
353 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
355 Записывает в Payload.LeftEyePosition значение LocalToWorldTransform.TransformPosition(LeftEyeTransform.GetLocation())
356 Записывает в Payload.RightEyePosition значение LocalToWorldTransform.TransformPosition(RightEyeTransform.GetLocation())
359 Записывает в Payload.LookAtTarget значение LocalToWorldTransform.TransformPosition(LookAtTarget)
361 Вызывает UpdateSessionPayload(Payload.SessionPayload)
```

<a id="sym-1183045"></a>

## UARFaceGeometry::GetBlendShapeValue

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 364 · function

```
float UARFaceGeometry::GetBlendShapeValue(EARFaceBlendShape BlendShape) const
```

AST · строки 364–372

```
366 Объявляет — float Value = 0.f;
367 Если (BlendShapes.Contains(BlendShape))
369   Записывает в Value значение BlendShapes[BlendShape]
371 Возвращает Value
```

<a id="sym-1183046"></a>

## UARFaceGeometry::GetBlendShapes

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 374 · function

```
const TMap<EARFaceBlendShape,float> UARFaceGeometry::GetBlendShapes() const
```

AST · строки 374–377

```
376 Возвращает BlendShapes
```

<a id="sym-1183047"></a>

## UARFaceGeometry::GetLocalSpaceEyeTransform

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 379 · function

```
const FTransform & UARFaceGeometry::GetLocalSpaceEyeTransform(EAREye Eye) const
```

Границы Ctags · строки 379–386

```
381 Если (Eye == EAREye::LeftEye)
383   Возвращает LeftEyeTransform
385 Возвращает RightEyeTransform
```

<a id="sym-1183048"></a>

## UARFaceGeometry::GetWorldSpaceEyeTransform

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 388 · function

```
FTransform UARFaceGeometry::GetWorldSpaceEyeTransform(EAREye Eye) const
```

AST · строки 388–395

```
390 Если (Eye == EAREye::LeftEye)
392   Возвращает LeftEyeTransform * GetLocalToWorldTransform()
394 Возвращает RightEyeTransform * GetLocalToWorldTransform()
```

<a id="sym-1183049"></a>

## UAREnvironmentCaptureProbe::UAREnvironmentCaptureProbe

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 397 · function

```
UAREnvironmentCaptureProbe::UAREnvironmentCaptureProbe()
```

AST · строки 397–401

```
398 Инициализирует — : Super() , EnvironmentCaptureTexture(nullptr)
400 Пустое тело функции.
```

<a id="sym-1183050"></a>

## UAREnvironmentCaptureProbe::DebugDraw

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 403 · function

```
void UAREnvironmentCaptureProbe::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds) const
```

AST · строки 403–412

```
405 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
406 Объявляет — const FString CurAnchorDebugName = GetDebugName().ToString();
407 Объявляет — const FColor OutlineRGB =OutlineColor.ToFColor(false);
409 Вызывает ARDebugHelpers::DrawDebugString( World, LocalToWorldTransform.GetLocation(), CurAnchorDebugName, 0.25f * OutlineThickness, OutlineRGB, PersistForSeconds, true )
411 Вызывает DrawDebugBox( World, LocalToWorldTransform.GetLocation(), Extent, LocalToWorldTransform.GetRotation(), OutlineRGB, false, PersistForSeconds, 0, 0.1f * OutlineThickness )
```

<a id="sym-1183051"></a>

## UAREnvironmentCaptureProbe::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 414 · function

```
void UAREnvironmentCaptureProbe::GetNetworkPayload(FAREnvironmentProbeUpdatePayload & Payload)
```

AST · строки 414–416

```
415 Пустое тело функции.
```

<a id="sym-1183052"></a>

## UAREnvironmentCaptureProbe::UpdateEnvironmentCapture

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 419 · function

```
void UAREnvironmentCaptureProbe::UpdateEnvironmentCapture(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 InFrameNumber,double InTimestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FVector InExtent)
```

AST · строки 419–424

```
421 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, InFrameNumber, InTimestamp, InLocalToTrackingTransform, InAlignmentTransform)
423 Записывает в Extent значение InExtent
```

<a id="sym-1183053"></a>

## UAREnvironmentCaptureProbe::GetExtent

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 426 · function

```
FVector UAREnvironmentCaptureProbe::GetExtent() const
```

AST · строки 426–429

```
428 Возвращает Extent
```

<a id="sym-1183054"></a>

## UAREnvironmentCaptureProbe::GetEnvironmentCaptureTexture

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 431 · function

```
UAREnvironmentCaptureProbeTexture * UAREnvironmentCaptureProbe::GetEnvironmentCaptureTexture()
```

AST · строки 431–434

```
433 Возвращает EnvironmentCaptureTexture
```

<a id="sym-1183055"></a>

## UARTrackedObject::DebugDraw

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 436 · function

```
void UARTrackedObject::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds) const
```

AST · строки 436–444

```
438 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
439 Объявляет — const FString CurAnchorDebugName = GetDebugName().ToString();
440 Объявляет — const FColor OutlineRGB =OutlineColor.ToFColor(false);
441 Вызывает ARDebugHelpers::DrawDebugString( World, LocalToWorldTransform.GetLocation(), CurAnchorDebugName, 0.25f*OutlineThickness, OutlineRGB, PersistForSeconds, true)
443 Вызывает DrawDebugPoint(World, LocalToWorldTransform.GetLocation(), 0.5f, OutlineRGB, false, PersistForSeconds, 0)
```

<a id="sym-1183056"></a>

## UARTrackedObject::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 446 · function

```
void UARTrackedObject::GetNetworkPayload(FARObjectUpdatePayload & Payload)
```

AST · строки 446–448

```
447 Пустое тело функции.
```

<a id="sym-1183057"></a>

## UARTrackedObject::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 450 · function

```
void UARTrackedObject::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,UARCandidateObject * InDetectedObject)
```

AST · строки 450–455

```
452 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform)
453 Записывает в DetectedObject значение InDetectedObject
454 Записывает в ObjectClassification значение EARObjectClassification::SceneObject
```

<a id="sym-1183058"></a>

## UARTrackedPose::DebugDraw

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 457 · function

```
void UARTrackedPose::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds) const
```

AST · строки 457–508

```
459 Если (TrackedPose.JointTransformSpace != EARJointTransformSpace::Model)
462   Завершает вызов без значения
465 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
466 Объявляет — const FColor OutlineRGB = OutlineColor.ToFColor(false);
468 Ветка препроцессора — #if 1
471   Цикл — for (int Index = 0; Index < TrackedPose.SkeletonDefinition.NumJoints; ++Index)
473     Если (!TrackedPose.IsJointTracked[Index])
475       Переходит к следующей итерации — continue;
478     Объявляет — const int ParentIndex = TrackedPose.SkeletonDefinition.ParentIndices[Index];
479     Если (ParentIndex >= 0 && ParentIndex < TrackedPose.SkeletonDefinition.NumJoints)
481       Если (TrackedPose.IsJointTracked[ParentIndex])
483         Объявляет — const FTransform JointWorldTransform = TrackedPose.JointTransforms[Index] * LocalToWorldTransform;
484         Объявляет — const FTransform ParentWorldTransform = TrackedPose.JointTransforms[ParentIndex] * LocalToWorldTransform;
485         Вызывает DrawDebugLine(World, JointWorldTransform.GetLocation(), ParentWorldTransform.GetLocation(), OutlineRGB, false, PersistForSeconds)
490   Ветка препроцессора — #else
493     Цикл — for (int Index = 0; Index < TrackedPose.SkeletonDefinition.NumJoints; ++Index)
495       Если (!TrackedPose.IsJointTracked[Index])
497         Переходит к следующей итерации — continue;
500       Объявляет — const FTransform JointWorldTransform = TrackedPose.JointTransforms[Index] * LocalToWorldTransform;
501       Вызывает DrawDebugPoint(World, JointWorldTransform.GetLocation(), 0.5f, OutlineRGB, false, PersistForSeconds, 0)
502       Вызывает ARDebugHelpers::DrawDebugString(World, JointWorldTransform.GetLocation() + FVector(0.f, 0.f, 10.f), TrackedPose.SkeletonDefinition.JointNames[Index].ToString(), 0.25f * OutlineThickness, OutlineRGB, PersistForSeconds, true)
```

<a id="sym-1183059"></a>

## UARTrackedPose::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 510 · function

```
void UARTrackedPose::GetNetworkPayload(FARPoseUpdatePayload & Payload)
```

AST · строки 510–517

```
512 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
514 Записывает в Payload.WorldTransform значение LocalToWorldTransform
516 Записывает в Payload.JointTransforms значение TrackedPose.JointTransforms
```

<a id="sym-1183060"></a>

## UARTrackedPose::UpdateTrackedPose

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 519 · function

```
void UARTrackedPose::UpdateTrackedPose(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,const FARPose3D & InTrackedPose)
```

AST · строки 519–523

```
521 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform)
522 Записывает в TrackedPose значение InTrackedPose
```

<a id="sym-1183061"></a>

## UARMeshGeometry::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 525 · function

```
void UARMeshGeometry::GetNetworkPayload(FARMeshUpdatePayload & Payload)
```

AST · строки 525–532

```
527 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
529 Записывает в Payload.WorldTransform значение LocalToWorldTransform
531 Вызывает UpdateSessionPayload(Payload.SessionPayload)
```

<a id="sym-1183062"></a>

## UARGeoAnchor::UpdateGeoAnchor

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 534 · function

```
void UARGeoAnchor::UpdateGeoAnchor(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,float InLongitude,float InLatitude,float InAltitudeMeters,EARAltitudeSource InAltitudeSource)
```

AST · строки 534–543

```
537 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform)
539 Записывает в Longitude значение InLongitude
540 Записывает в Latitude значение InLatitude
541 Записывает в AltitudeMeters значение InAltitudeMeters
542 Записывает в AltitudeSource значение InAltitudeSource
```

<a id="sym-1183063"></a>

## UARGeoAnchor::GetNetworkPayload

Source/Runtime/AugmentedReality/Private/ARTrackable.cpp, строка 545 · function

```
void UARGeoAnchor::GetNetworkPayload(FARGeoAnchorUpdatePayload & Payload)
```

AST · строки 545–554

```
547 Вызывает UpdateSessionPayload(Payload.SessionPayload)
548 Записывает в Payload.WorldTransform значение GetLocalToWorldTransform()
549 Записывает в Payload.Longitude значение Longitude
550 Записывает в Payload.Latitude значение Latitude
551 Записывает в Payload.AltitudeMeters значение AltitudeMeters
552 Записывает в Payload.AltitudeSource значение AltitudeSource
553 Записывает в Payload.AnchorName значение GetName()
```

<a id="sym-1183064"></a>

## UARTrackableNotifyComponent::OnRegister

Source/Runtime/AugmentedReality/Private/ARTrackableNotifyComponent.cpp, строка 8 · function

```
void UARTrackableNotifyComponent::OnRegister()
```

AST · строки 8–16

```
10 Вызывает Super::OnRegister()
13 Вызывает UARBlueprintLibrary::AddOnTrackableAddedDelegate_Handle(FOnTrackableAddedDelegate::CreateUObject(this, &UARTrackableNotifyComponent::OnTrackableAdded))
14 Вызывает UARBlueprintLibrary::AddOnTrackableUpdatedDelegate_Handle(FOnTrackableAddedDelegate::CreateUObject(this, &UARTrackableNotifyComponent::OnTrackableUpdated))
15 Вызывает UARBlueprintLibrary::AddOnTrackableRemovedDelegate_Handle(FOnTrackableAddedDelegate::CreateUObject(this, &UARTrackableNotifyComponent::OnTrackableRemoved))
```

<a id="sym-1183065"></a>

## UARTrackableNotifyComponent::OnUnregister

Source/Runtime/AugmentedReality/Private/ARTrackableNotifyComponent.cpp, строка 18 · function

```
void UARTrackableNotifyComponent::OnUnregister()
```

AST · строки 18–26

```
21 Вызывает UARBlueprintLibrary::ClearOnTrackableAddedDelegates(this)
22 Вызывает UARBlueprintLibrary::ClearOnTrackableUpdatedDelegates(this)
23 Вызывает UARBlueprintLibrary::ClearOnTrackableRemovedDelegates(this)
25 Вызывает Super::OnUnregister()
```

<a id="sym-1183066"></a>

## UARTrackableNotifyComponent::ConditionalDispatchEvent

Source/Runtime/AugmentedReality/Private/ARTrackableNotifyComponent.cpp, строка 29 · function

```
bool UARTrackableNotifyComponent::ConditionalDispatchEvent(UARTrackedGeometry * Tracked,DELEGATE_TYPE & Delegate)
```

AST · строки 29–40

```
31 Если (OBJ_TYPE* CastObject = Cast<OBJ_TYPE>(Tracked))
33   Если (Delegate.IsBound())
35     Вызывает Delegate.Broadcast(CastObject)
37   Возвращает true
39 Возвращает false
```

<a id="sym-1183067"></a>

## UARTrackableNotifyComponent::OnTrackableAdded

Source/Runtime/AugmentedReality/Private/ARTrackableNotifyComponent.cpp, строка 42 · function

```
void UARTrackableNotifyComponent::OnTrackableAdded(UARTrackedGeometry * Added)
```

AST · строки 42–74

```
44 Если (ConditionalDispatchEvent<UARTrackedObject, FTrackableObjectDelegate>(Added, OnAddTrackedObject))
48 Иначе
48   Если (ConditionalDispatchEvent<UAREnvironmentCaptureProbe, FTrackableEnvProbeDelegate>(Added, OnAddTrackedEnvProbe))
52   Иначе
52     Если (ConditionalDispatchEvent<UARFaceGeometry, FTrackableFaceDelegate>(Added, OnAddTrackedFace))
56     Иначе
56       Если (ConditionalDispatchEvent<UARTrackedImage, FTrackableImageDelegate>(Added, OnAddTrackedImage))
60       Иначе
60         Если (ConditionalDispatchEvent<UARTrackedPoint, FTrackablePointDelegate>(Added, OnAddTrackedPoint))
64         Иначе
64           Если (ConditionalDispatchEvent<UARPlaneGeometry, FTrackablePlaneDelegate>(Added, OnAddTrackedPlane))
70 Если (OnAddTrackedGeometry.IsBound())
72   Вызывает OnAddTrackedGeometry.Broadcast(Added)
```

<a id="sym-1183068"></a>

## UARTrackableNotifyComponent::OnTrackableUpdated

Source/Runtime/AugmentedReality/Private/ARTrackableNotifyComponent.cpp, строка 76 · function

```
void UARTrackableNotifyComponent::OnTrackableUpdated(UARTrackedGeometry * Updated)
```

AST · строки 76–108

```
78 Если (ConditionalDispatchEvent<UARTrackedObject, FTrackableObjectDelegate>(Updated, OnUpdateTrackedObject))
82 Иначе
82   Если (ConditionalDispatchEvent<UAREnvironmentCaptureProbe, FTrackableEnvProbeDelegate>(Updated, OnUpdateTrackedEnvProbe))
86   Иначе
86     Если (ConditionalDispatchEvent<UARFaceGeometry, FTrackableFaceDelegate>(Updated, OnUpdateTrackedFace))
90     Иначе
90       Если (ConditionalDispatchEvent<UARTrackedImage, FTrackableImageDelegate>(Updated, OnUpdateTrackedImage))
94       Иначе
94         Если (ConditionalDispatchEvent<UARTrackedPoint, FTrackablePointDelegate>(Updated, OnUpdateTrackedPoint))
98         Иначе
98           Если (ConditionalDispatchEvent<UARPlaneGeometry, FTrackablePlaneDelegate>(Updated, OnUpdateTrackedPlane))
104 Если (OnUpdateTrackedGeometry.IsBound())
106   Вызывает OnUpdateTrackedGeometry.Broadcast(Updated)
```

<a id="sym-1183069"></a>

## UARTrackableNotifyComponent::OnTrackableRemoved

Source/Runtime/AugmentedReality/Private/ARTrackableNotifyComponent.cpp, строка 110 · function

```
void UARTrackableNotifyComponent::OnTrackableRemoved(UARTrackedGeometry * Removed)
```

AST · строки 110–142

```
112 Если (ConditionalDispatchEvent<UARTrackedObject, FTrackableObjectDelegate>(Removed, OnRemoveTrackedObject))
116 Иначе
116   Если (ConditionalDispatchEvent<UAREnvironmentCaptureProbe, FTrackableEnvProbeDelegate>(Removed, OnRemoveTrackedEnvProbe))
120   Иначе
120     Если (ConditionalDispatchEvent<UARFaceGeometry, FTrackableFaceDelegate>(Removed, OnRemoveTrackedFace))
124     Иначе
124       Если (ConditionalDispatchEvent<UARTrackedImage, FTrackableImageDelegate>(Removed, OnRemoveTrackedImage))
128       Иначе
128         Если (ConditionalDispatchEvent<UARTrackedPoint, FTrackablePointDelegate>(Removed, OnRemoveTrackedPoint))
132         Иначе
132           Если (ConditionalDispatchEvent<UARPlaneGeometry, FTrackablePlaneDelegate>(Removed, OnRemoveTrackedPlane))
138 Если (OnRemoveTrackedGeometry.IsBound())
140   Вызывает OnRemoveTrackedGeometry.Broadcast(Removed)
```

<a id="sym-1183070"></a>

## FARAsyncTask::HadError

Source/Runtime/AugmentedReality/Private/ARTypes.cpp, строка 10 · function

```
bool FARAsyncTask::HadError() const
```

AST · строки 10–13

```
12 Возвращает bHadError
```

<a id="sym-1183071"></a>

## FARAsyncTask::GetErrorString

Source/Runtime/AugmentedReality/Private/ARTypes.cpp, строка 15 · function

```
FString FARAsyncTask::GetErrorString() const
```

AST · строки 15–22

```
17 Если (bIsDone)
19   Возвращает Error
21 Возвращает FString()
```

<a id="sym-1183072"></a>

## FARAsyncTask::IsDone

Source/Runtime/AugmentedReality/Private/ARTypes.cpp, строка 24 · function

```
bool FARAsyncTask::IsDone() const
```

AST · строки 24–27

```
26 Возвращает bIsDone
```

<a id="sym-1183073"></a>

## FARSaveWorldAsyncTask::GetSavedWorldData

Source/Runtime/AugmentedReality/Private/ARTypes.cpp, строка 29 · function

```
TArray<uint8> FARSaveWorldAsyncTask::GetSavedWorldData()
```

AST · строки 29–36

```
31 Если (bIsDone)
33   Возвращает MoveTemp(WorldData)
35 Возвращает TArray<uint8>()
```

<a id="sym-1183074"></a>

## UARCandidateImage::PostEditChangeProperty

Source/Runtime/AugmentedReality/Private/ARTypes.cpp, строка 39 · function

```
void UARCandidateImage::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 39–85

```
41 Если (PropertyChangedEvent.Property != nullptr)
43   Объявляет — float AspectRatio = 1.f;
44   Если (CandidateTexture != nullptr)
46     Если (Orientation == EARCandidateImageOrientation::Landscape)
48       Записывает в AspectRatio значение (float)CandidateTexture->GetSizeY() / (float)FMath::Max<int32>(1, CandidateTexture->GetSizeX())
50     Иначе
52       Записывает в AspectRatio значение (float)CandidateTexture->GetSizeX() / (float)FMath::Max<int32>(1, CandidateTexture->GetSizeY())
56   Если (PropertyChangedEvent.Property->GetFName() == FName("CandidateTexture"))
58     Записывает в Height значение Width * AspectRatio
61   Иначе
61     Если (PropertyChangedEvent.Property->GetFName() == FName("Height"))
63       Записывает в Width значение Height * (1.f / AspectRatio)
66     Иначе
66       Если (PropertyChangedEvent.Property->GetFName() == FName("Width"))
68         Записывает в Height значение Width * AspectRatio
71       Иначе
71         Если (PropertyChangedEvent.Property->GetFName() == FName("Orientation"))
73           Если (Orientation == EARCandidateImageOrientation::Landscape)
75             Записывает в Width значение Height * (1.f / AspectRatio)
77           Иначе
79             Записывает в Height значение Width * AspectRatio
84 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1183075"></a>

## IMPLEMENT_MODULE

Source/Runtime/AugmentedReality/Private/AugmentedRealityModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FAugmentedRealityModule,AugmentedReality)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1183076"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AugmentedReality/Private/AugmentedRealityModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogAR)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1183077"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AugmentedReality/Private/AugmentedRealityModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAR,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1183078"></a>

## AARActor::AARActor

Source/Runtime/AugmentedReality/Public/ARActor.h, строка 20 · prototype

```
UE_API AARActor::AARActor()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182680)

<a id="sym-1183079"></a>

## AARActor::AddARComponent

Source/Runtime/AugmentedReality/Public/ARActor.h, строка 23 · prototype

```
UE_API UARComponent * AARActor::AddARComponent(TSubclassOf<UARComponent> InComponentClass,const FGuid & NativeID)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182681)

<a id="sym-1183080"></a>

## AARActor::RequestSpawnARActor

Source/Runtime/AugmentedReality/Public/ARActor.h, строка 25 · prototype

```
UE_API void AARActor::RequestSpawnARActor(FGuid NativeID,UClass * InComponentClass)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182682)

<a id="sym-1183081"></a>

## AARActor::RequestDestroyARActor

Source/Runtime/AugmentedReality/Public/ARActor.h, строка 26 · prototype

```
UE_API void AARActor::RequestDestroyARActor(AARActor * InActor)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182683)

<a id="sym-1183082"></a>

## FTrackedGeometryGroup::FTrackedGeometryGroup

Source/Runtime/AugmentedReality/Public/ARActor.h, строка 35 · prototype

```
GENERATED_USTRUCT_BODY () FTrackedGeometryGroup::FTrackedGeometryGroup()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1183083"></a>

## FTrackedGeometryGroup::FTrackedGeometryGroup

Source/Runtime/AugmentedReality/Public/ARActor.h, строка 37 · prototype

```
UE_API FTrackedGeometryGroup::FTrackedGeometryGroup(UARTrackedGeometry * InTrackedGeometry)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182684)

<a id="sym-1183084"></a>

## UARBlueprintLibrary::IsARSupported

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 63 · prototype

```
UE_API bool UARBlueprintLibrary::IsARSupported()
```

Комментарий исходника

```
Checks if the current device can support AR
```

<a id="sym-1183085"></a>

## UARBlueprintLibrary::StartARSession

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 71 · prototype

```
UE_API void UARBlueprintLibrary::StartARSession(UARSessionConfig * SessionConfig)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182688)

Комментарий исходника

```
Begin a new Augmented Reality session. Subsequently, use the \c GetARSessionStatus() function to figure out the status of the session.

@param SessionConfig    Describes the tracking method to use, what kind of geometry to detect in the world, etc.
```

<a id="sym-1183086"></a>

## UARBlueprintLibrary::PauseARSession

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 75 · prototype

```
UE_API void UARBlueprintLibrary::PauseARSession()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182689)

Комментарий исходника

```
Pause a running Augmented Reality session without clearing existing state.
```

<a id="sym-1183087"></a>

## UARBlueprintLibrary::StopARSession

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 79 · prototype

```
UE_API void UARBlueprintLibrary::StopARSession()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182690)

Комментарий исходника

```
Stop a running Augmented Reality session and clear any state.
```

<a id="sym-1183088"></a>

## UARBlueprintLibrary::GetARSessionStatus

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 88 · prototype

```
UE_API FARSessionStatus UARBlueprintLibrary::GetARSessionStatus()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182691)

Комментарий исходника

```
It is intended that you check the status of the Augmented Reality session on every frame and take action accordingly.
e.g. if the session stopped for an unexpected reason, you might give the user a prompt to re-start the session

@return The status of a current Augmented Reality session: e.g. Running or Not running for a specific reason.
```

<a id="sym-1183089"></a>

## UARBlueprintLibrary::GetSessionConfig

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 92 · prototype

```
UE_API UARSessionConfig * UARBlueprintLibrary::GetSessionConfig()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182692)

Комментарий исходника

```
@return the configuration that the current session was started with.
```

<a id="sym-1183090"></a>

## UARBlueprintLibrary::ToggleARCapture

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 96 · prototype

```
UE_API bool UARBlueprintLibrary::ToggleARCapture(const bool bOnOff,const EARCaptureType CaptureType)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182693)

Комментарий исходника

```
Starts or stops a battery intensive service on device.
```

<a id="sym-1183091"></a>

## UARBlueprintLibrary::SetEnabledXRCamera

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 100 · prototype

```
UE_API void UARBlueprintLibrary::SetEnabledXRCamera(bool bOnOff)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182694)

Комментарий исходника

```
Enable or disable Mixed Reality Capture camera.
```

<a id="sym-1183092"></a>

## UARBlueprintLibrary::ResizeXRCamera

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 104 · prototype

```
UE_API FIntPoint UARBlueprintLibrary::ResizeXRCamera(const FIntPoint & InSize)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182695)

Комментарий исходника

```
Change screen size of Mixed Reality Capture camera.
```

<a id="sym-1183093"></a>

## UARBlueprintLibrary::SetAlignmentTransform

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 120 · prototype

```
UE_API void UARBlueprintLibrary::SetAlignmentTransform(const FTransform & InAlignmentTransform)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182696)

Комментарий исходника

```
Set a transform that will be applied to the tracking space. This effectively moves any camera
possessed by the Augmented Reality system such that it is pointing at a different spot
in Unreal's World Space. This is often done to support AR scenarios that rely on static
geometry and/or lighting.

Note: any movable components that are pinned will appear to stay in place, while anything
not pinned or is not movable (static or stationary) will appear to move.

\see PinComponent
\see PinComponentToTraceResult
```

<a id="sym-1183094"></a>

## UARBlueprintLibrary::LineTraceTrackedObjects

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 131 · prototype

```
UE_API TArray<FARTraceResult> UARBlueprintLibrary::LineTraceTrackedObjects(const FVector2D ScreenCoord,bool bTestFeaturePoints=true,bool bTestGroundPlane=true,bool bTestPlaneExtents=true,bool bTestPlaneBoundaryPolygon=true)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182697)

Комментарий исходника

```
Perform a line trace against any real-world geometry as tracked by the AR system.

@param ScreenCoord	         Coordinate of the point on the screen from which to cast a ray into the tracking space.

@return a list of \c FARTraceResult sorted by distance from camera.
```

<a id="sym-1183095"></a>

## UARBlueprintLibrary::LineTraceTrackedObjects3D

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 142 · prototype

```
UE_API TArray<FARTraceResult> UARBlueprintLibrary::LineTraceTrackedObjects3D(const FVector Start,const FVector End,bool bTestFeaturePoints=true,bool bTestGroundPlane=true,bool bTestPlaneExtents=true,bool bTestPlaneBoundaryPolygon=true)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182698)

Комментарий исходника

```
Perform a line trace against any real-world geometry as tracked by the AR system.

@param Start					Start point of the trace, in world space.
@param End					End point of the trace, in world space.

@return a list of \c FARTraceResult sorted by distance from camera.
```

<a id="sym-1183096"></a>

## UARBlueprintLibrary::GetTrackingQuality

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 146 · prototype

```
UE_API EARTrackingQuality UARBlueprintLibrary::GetTrackingQuality()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182685)

Комментарий исходника

```
@return how well the tracking system is performing at the moment
```

<a id="sym-1183097"></a>

## UARBlueprintLibrary::GetTrackingQualityReason

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 150 · prototype

```
UE_API EARTrackingQualityReason UARBlueprintLibrary::GetTrackingQualityReason()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182686)

Комментарий исходника

```
@return The reason for the current limited tracking state
```

<a id="sym-1183098"></a>

## UARBlueprintLibrary::GetAllGeometries

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 154 · prototype

```
UE_API TArray<UARTrackedGeometry * > UARBlueprintLibrary::GetAllGeometries()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182699)

Комментарий исходника

```
@return a list of all the real-world geometry as currently seen by the Augmented Reality system
```

<a id="sym-1183099"></a>

## UARBlueprintLibrary::GetAllGeometriesByClass

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 158 · prototype

```
UE_API TArray<UARTrackedGeometry * > UARBlueprintLibrary::GetAllGeometriesByClass(TSubclassOf<UARTrackedGeometry> GeometryClass)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182700)

Комментарий исходника

```
@return a list of all the real-world geometry of the specified class as currently seen by the Augmented Reality system
```

<a id="sym-1183100"></a>

## UARBlueprintLibrary::GetARTexture

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 162 · prototype

```
UE_API UARTexture * UARBlueprintLibrary::GetARTexture(EARTextureType TextureType)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182751)

Комментарий исходника

```
@return the AR texture for the specified type
```

<a id="sym-1183101"></a>

## UARBlueprintLibrary::IsSessionTypeSupported

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 169 · prototype

```
UE_API bool UARBlueprintLibrary::IsSessionTypeSupported(EARSessionType SessionType)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182702)

Комментарий исходника

```
Test whether this type of session is supported by the current Augmented Reality platform.
e.g. is your device capable of doing positional tracking or orientation only?
```

<a id="sym-1183102"></a>

## UARBlueprintLibrary::DebugDrawTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 174 · prototype

```
UE_API void UARBlueprintLibrary::DebugDrawTrackedGeometry(UARTrackedGeometry * TrackedGeometry,UObject * WorldContextObject,FLinearColor Color=FLinearColor (1.0f,1.0f,0.0f,0.75f),float OutlineThickness=5.0f,float PersistForSeconds=0.0f)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182703)

Комментарий исходника

```
Given some real-world geometry being tracked by the Augmented Reality system, draw it on the screen for debugging purposes (rudimentary)
```

<a id="sym-1183103"></a>

## UARBlueprintLibrary::DebugDrawPin

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 178 · prototype

```
UE_API void UARBlueprintLibrary::DebugDrawPin(UARPin * ARPin,UObject * WorldContextObject,FLinearColor Color=FLinearColor (1.0f,1.0f,0.0f,0.75f),float Scale=5.0f,float PersistForSeconds=0.0f)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182704)

Комментарий исходника

```
Given a \c UARPin, draw it for debugging purposes.
```

<a id="sym-1183104"></a>

## UARBlueprintLibrary::GetCurrentLightEstimate

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 191 · prototype

```
UE_API UARLightEstimate * UARBlueprintLibrary::GetCurrentLightEstimate()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182705)

Комментарий исходника

```
An AugmentedReality session can be configured to provide light estimates.
The specific approach to light estimation can be configured by the \c UARSessionConfig
specified during \c StartARSession(). This function assumes that you will cast
the returned \c UARLightEstimate to a derived type corresponding to your
session config.

@return a \c UARLighEstimate that can be cast to a derived class.
```

<a id="sym-1183105"></a>

## UARBlueprintLibrary::PinComponent

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 210 · prototype

```
UE_API UARPin * UARBlueprintLibrary::PinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry=nullptr,const FName DebugName=NAME_None)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182706)

Комментарий исходника

```
Pin an Unreal Component to a location in tracking spce (i.e. the real world).

@param ComponentToPin         The component that should be pinned.
@param PinToWorldTransform    A transform (in Unreal World Space) that corresponds to
                              a physical location where the component should be pinned.
@param TrackedGeometry        An optional, real-world geometry that is recognized by the
                              AR system; any correction to the position of this geometry
                              will be applied to the pinned component.
@param DebugName              An optional name that will be displayed when this
                              pin is being drawn for debugging purposes.

@return an object representing the pin that connects \c ComponentToPin component to a real-world
        location and optionally to the \c TrackedGeometry.
```

<a id="sym-1183106"></a>

## UARBlueprintLibrary::PinComponentToTraceResult

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 217 · prototype

```
UE_API UARPin * UARBlueprintLibrary::PinComponentToTraceResult(USceneComponent * ComponentToPin,const FARTraceResult & TraceResult,const FName DebugName=NAME_None)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182707)

Комментарий исходника

```
A convenient version of \c PinComponent() that can be used in conjunction
with a result of a \c LineTraceTrackedObjects call.
```

<a id="sym-1183107"></a>

## UARBlueprintLibrary::PinComponentToARPin

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 228 · prototype

```
UE_API bool UARBlueprintLibrary::PinComponentToARPin(USceneComponent * ComponentToPin,UARPin * Pin)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182708)

Комментарий исходника

```
Associate a component with an ARPin, so that its transform will be updated by the pin.  Any previously associated component will be detached.

@param ComponentToPin	The Component which will be updated by the Pin.
@param Pin				The Pin which the component will be updated by.

@return					True if the operation was successful.
```

<a id="sym-1183108"></a>

## UARBlueprintLibrary::UnpinComponent

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 232 · prototype

```
UE_API void UARBlueprintLibrary::UnpinComponent(USceneComponent * ComponentToUnpin)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182709)

Комментарий исходника

```
Given a pinned \c ComponentToUnpin, remove its attachment to the real world.
```

<a id="sym-1183109"></a>

## UARBlueprintLibrary::RemovePin

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 236 · prototype

```
UE_API void UARBlueprintLibrary::RemovePin(UARPin * PinToRemove)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182710)

Комментарий исходника

```
Remove a pin such that it no longer updates the associated component.
```

<a id="sym-1183110"></a>

## UARBlueprintLibrary::GetAllPins

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 240 · prototype

```
UE_API TArray<UARPin * > UARBlueprintLibrary::GetAllPins()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182701)

Комментарий исходника

```
Get a list of all the \c UARPin objects that the Augmented Reality session is currently using to connect virtual objects to real-world, tracked locations.
```

<a id="sym-1183111"></a>

## UARBlueprintLibrary::IsARPinLocalStoreSupported

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 248 · prototype

```
UE_API bool UARBlueprintLibrary::IsARPinLocalStoreSupported()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182711)

Комментарий исходника

```
Is ARPin Local Store Supported

@return					True if Local Pin saving is supported by the device/platform.
```

<a id="sym-1183112"></a>

## UARBlueprintLibrary::IsARPinLocalStoreReady

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 256 · prototype

```
UE_API bool UARBlueprintLibrary::IsARPinLocalStoreReady()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182712)

Комментарий исходника

```
Is ARPin Local Store Ready

@return					True if local store is ready for use.
```

<a id="sym-1183113"></a>

## UARBlueprintLibrary::LoadARPinsFromLocalStore

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 265 · prototype

```
UE_API TMap<FName,UARPin * > UARBlueprintLibrary::LoadARPinsFromLocalStore()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182713)

Комментарий исходника

```
Load all ARPins from local save
Note: Multiple loads of a saved pin may result in duplicate pins OR overwritten pins.  It is reccomended to only load once.

@return					Map of SaveName:ARPin.
```

<a id="sym-1183114"></a>

## UARBlueprintLibrary::SaveARPinToLocalStore

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 275 · prototype

```
UE_API bool UARBlueprintLibrary::SaveARPinToLocalStore(FName InSaveName,UARPin * InPin)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182714)

Комментарий исходника

```
Save an ARPin to local store
@param InName			The save name for the pin.
@param InPin				The ARPin which will be saved to the local store.

@return					True if saved successfully.
```

<a id="sym-1183115"></a>

## UARBlueprintLibrary::RemoveARPinFromLocalStore

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 282 · prototype

```
UE_API void UARBlueprintLibrary::RemoveARPinFromLocalStore(FName InSaveName)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182715)

Комментарий исходника

```
Remove an ARPin from the local store
@param InName			The save name to remove.
```

<a id="sym-1183116"></a>

## UARBlueprintLibrary::RemoveAllARPinsFromLocalStore

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 288 · prototype

```
UE_API void UARBlueprintLibrary::RemoveAllARPinsFromLocalStore()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182716)

Комментарий исходника

```
Remove all ARPins from the local store
```

<a id="sym-1183117"></a>

## UARBlueprintLibrary::AddManualEnvironmentCaptureProbe

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 292 · prototype

```
UE_API bool UARBlueprintLibrary::AddManualEnvironmentCaptureProbe(FVector Location,FVector Extent)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182725)

Комментарий исходника

```
Adds an environment capture probe to the ar world
```

<a id="sym-1183118"></a>

## UARBlueprintLibrary::GetWorldMappingStatus

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 296 · prototype

```
UE_API EARWorldMappingState UARBlueprintLibrary::GetWorldMappingStatus()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182726)

Комментарий исходника

```
@return the current world mapping status for the AR world
```

<a id="sym-1183119"></a>

## UARBlueprintLibrary::GetPointCloud

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 300 · prototype

```
UE_API TArray<FVector> UARBlueprintLibrary::GetPointCloud()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182729)

Комментарий исходника

```
@return the raw point cloud view of the AR scene
```

<a id="sym-1183120"></a>

## UARBlueprintLibrary::GetSupportedVideoFormats

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 304 · prototype

```
UE_API TArray<FARVideoFormat> UARBlueprintLibrary::GetSupportedVideoFormats(EARSessionType SessionType)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182730)

Комментарий исходника

```
@return The list of supported video formats for this device
```

<a id="sym-1183121"></a>

## UARBlueprintLibrary::SaveWorld

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 306 · prototype

```
UE_API TSharedPtr<FARSaveWorldAsyncTask,ESPMode::ThreadSafe> UARBlueprintLibrary::SaveWorld()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182727)

<a id="sym-1183122"></a>

## UARBlueprintLibrary::GetCandidateObject

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 307 · prototype

```
UE_API TSharedPtr<FARGetCandidateObjectAsyncTask,ESPMode::ThreadSafe> UARBlueprintLibrary::GetCandidateObject(FVector Location,FVector Extent)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182728)

<a id="sym-1183123"></a>

## UARBlueprintLibrary::AddRuntimeCandidateImage

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 322 · prototype

```
UE_API UARCandidateImage * UARBlueprintLibrary::AddRuntimeCandidateImage(UARSessionConfig * SessionConfig,UTexture2D * CandidateTexture,FString FriendlyName,float PhysicalWidth)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182731)

Комментарий исходника

```
Create an ARCandidateImage object and add it to the ARCandidateImageList of the given \c UARSessionConfig object.

Note that you need to restart the AR session with the \c UARSessionConfig you are adding to to make the change take effect.

On ARCore platform, you can leave the PhysicalWidth to 0 if you don't know the physical size of the image or
the physical size is dynamic. And this function takes time to perform non-trivial image processing (20ms - 30ms),
and should be run on a background thread.

@return A \c UARCandidateImage Object pointer if the underlying ARPlatform added the candidate image at runtime successfully.
	  Return nullptr otherwise.
```

<a id="sym-1183124"></a>

## UARBlueprintLibrary::IsSessionTrackingFeatureSupported

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 326 · prototype

```
UE_API bool UARBlueprintLibrary::IsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182732)

Комментарий исходника

```
@return if a particular session feature is supported with the specified session type on the current platform
```

<a id="sym-1183125"></a>

## UARBlueprintLibrary::IsSceneReconstructionSupported

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 330 · prototype

```
UE_API bool UARBlueprintLibrary::IsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182734)

Комментарий исходника

```
@return if a particular scene reconstruction method is supported with the specified session type on the current platform
```

<a id="sym-1183126"></a>

## UARBlueprintLibrary::GetAllTracked2DPoses

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 334 · prototype

```
UE_API TArray<FARPose2D> UARBlueprintLibrary::GetAllTracked2DPoses()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182733)

Комментарий исходника

```
@return all the 2D poses tracked by the AR system
```

<a id="sym-1183127"></a>

## UARBlueprintLibrary::GetObjectClassificationAtLocation

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 345 · prototype

```
UE_API bool UARBlueprintLibrary::GetObjectClassificationAtLocation(const FVector & InWorldLocation,EARObjectClassification & OutClassification,FVector & OutClassificationLocation,float MaxLocationDiff=10.f)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182735)

Комментарий исходника

```
Try to determine the classification of the object at a world space location
@InWorldLocation: the world location where the classification is needed
@OutClassification: the classification result
@OutClassificationLocation: the world location at where the classification is calculated
@MaxLocationDiff: the max distance between the specified world location and the classification location
@return: whether a valid classification result is calculated
```

<a id="sym-1183128"></a>

## UARBlueprintLibrary::SetARWorldOriginLocationAndRotation

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 354 · prototype

```
UE_API void UARBlueprintLibrary::SetARWorldOriginLocationAndRotation(FVector OriginLocation,FRotator OriginRotation,bool bIsTransformInWorldSpace=true,bool bMaintainUpDirection=true)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182744)

Комментарий исходника

```
For a point P in the AR local space, whose location and rotation are "OriginLocation" and "OriginRotation" in the world space
modify the alignment transform so that the same point P will be transformed to the origin in the world space.
@bIsTransformInWorldSpace: whether "OriginLocation" and "OriginRotation" are specified in UE4's world space or AR system's local space.
@bMaintainUpDirection: if set, only the yaw roation of the alignment transform will be modified, pitch and roll will be zeroed out.
```

<a id="sym-1183129"></a>

## UARBlueprintLibrary::SetARWorldScale

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 362 · prototype

```
UE_API void UARBlueprintLibrary::SetARWorldScale(float InWorldScale)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182745)

Комментарий исходника

```
Helper function that modifies the alignment transform scale so that virtual content in the world space appears to be "scaled".
Note that ultimately the scaling effect is achieved through modifying the translation of the camera:
moving the camera further away from the origin makes objects appear to be smaller, and vice versa.
```

<a id="sym-1183130"></a>

## UARBlueprintLibrary::GetARWorldScale

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 366 · prototype

```
UE_API float UARBlueprintLibrary::GetARWorldScale()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182746)

Комментарий исходника

```
@return the AR world scale, see "SetARWorldScale"
```

<a id="sym-1183131"></a>

## UARBlueprintLibrary::GetAlignmentTransform

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 370 · prototype

```
UE_API FTransform UARBlueprintLibrary::GetAlignmentTransform()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182747)

Комментарий исходника

```
@return the alignment transform, see "SetAlignmentTransform"
```

<a id="sym-1183132"></a>

## UARBlueprintLibrary::AddTrackedPointWithName

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 381 · prototype

```
UE_API bool UARBlueprintLibrary::AddTrackedPointWithName(const FTransform & WorldTransform,const FString & PointName,bool bDeletePointsWithSameName=true)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182748)

Комментарий исходника

```
Manually add a tracked point with name and world transform.
@WorldTransform: transform in the world space where the point should be created.
@PointName: the name of the created point, must be non-empty.
@bDeletePointsWithSameName: if existing points with the same name should be deleted.
@return if the operation succeeds.
Note that this is an async operation - the added point won't be available until a few frames later.
```

<a id="sym-1183133"></a>

## UARBlueprintLibrary::FindTrackedPointsByName

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 385 · prototype

```
UE_API TArray<UARTrackedPoint * > UARBlueprintLibrary::FindTrackedPointsByName(const FString & PointName)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182749)

Комментарий исходника

```
@return a list of the tracked points with the given name
```

<a id="sym-1183134"></a>

## UARBlueprintLibrary::DEFINE_AR_BPLIB_DELEGATE_FUNCS

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 389 · prototype

```
OnTrackableAdded UARBlueprintLibrary::DEFINE_AR_BPLIB_DELEGATE_FUNCS(OnTrackableUpdated)
```

[Одноимённые определения макроса](macros.md#macro-389)

<a id="sym-1183135"></a>

## UARBlueprintLibrary::CalculateAlignmentTransform

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 399 · prototype

```
UE_API void UARBlueprintLibrary::CalculateAlignmentTransform(const FTransform & TransformInFirstCoordinateSystem,const FTransform & TransformInSecondCoordinateSystem,FTransform & AlignmentTransform)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182743)

Комментарий исходника

```
Computes a transform that aligns two coordinate systems. Requires the transform of the same known point in each coordinate system.
```

<a id="sym-1183136"></a>

## UARBlueprintLibrary::GetNumberOfTrackedFacesSupported

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 403 · prototype

```
UE_API int32 UARBlueprintLibrary::GetNumberOfTrackedFacesSupported()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182750)

Комментарий исходника

```
@return the max number of faces can be tracked at the same time
```

<a id="sym-1183137"></a>

## UARBlueprintLibrary::GetCameraIntrinsics

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 407 · prototype

```
UE_API bool UARBlueprintLibrary::GetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182752)

Комментарий исходника

```
@return the intrinsics of the AR camera.
```

<a id="sym-1183138"></a>

## UARBlueprintLibrary::GetAllGeometriesByClass

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 411 · function

```
TArray<T * > UARBlueprintLibrary::GetAllGeometriesByClass()
```

AST · строки 411–422

```
413 Объявляет — TArray<T*> Geometries;
414 Перебор — for (auto Geometry : GetAllGeometries())
416   Если (auto CastedGeometry = Cast<T>(Geometry))
418     Вызывает Geometries.Add(CastedGeometry)
421 Возвращает MoveTemp(Geometries)
```

<a id="sym-1183139"></a>

## UARBlueprintLibrary::RegisterAsARSystem

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 425 · prototype

```
UE_API void UARBlueprintLibrary::RegisterAsARSystem(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & NewArSystem)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182717)

<a id="sym-1183140"></a>

## UARBlueprintLibrary::GetARSystem

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 428 · prototype

```
UE_API const TWeakPtr<FARSupportInterface,ESPMode::ThreadSafe> & UARBlueprintLibrary::GetARSystem()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182718)

<a id="sym-1183141"></a>

## UARTraceResultLibrary::GetDistanceFromCamera

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 442 · prototype

```
UE_API float UARTraceResultLibrary::GetDistanceFromCamera(const FARTraceResult & TraceResult)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182719)

Комментарий исходника

```
@return  the distance from the camera to the traced location in Unreal Units.
```

<a id="sym-1183142"></a>

## UARTraceResultLibrary::GetLocalToTrackingTransform

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 450 · prototype

```
UE_API FTransform UARTraceResultLibrary::GetLocalToTrackingTransform(const FARTraceResult & TraceResult)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182720)

Комментарий исходника

```
@return The transform of the trace result in tracking space (after it is modified by the \c AlignmentTransform).

\see SetAlignmentTransform()
```

<a id="sym-1183143"></a>

## UARTraceResultLibrary::GetLocalToWorldTransform

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 454 · prototype

```
UE_API FTransform UARTraceResultLibrary::GetLocalToWorldTransform(const FARTraceResult & TraceResult)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182721)

Комментарий исходника

```
@return Get the transform of the trace result in Unreal World Space.
```

<a id="sym-1183144"></a>

## UARTraceResultLibrary::GetLocalTransform

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 458 · prototype

```
UE_API FTransform UARTraceResultLibrary::GetLocalTransform(const FARTraceResult & TraceResult)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182722)

Комментарий исходника

```
@return Get the transform of the trace result in the AR system's local space.
```

<a id="sym-1183145"></a>

## UARTraceResultLibrary::GetTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 462 · prototype

```
UE_API UARTrackedGeometry * UARTraceResultLibrary::GetTrackedGeometry(const FARTraceResult & TraceResult)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182723)

Комментарий исходника

```
@return Get the real-world object (as observed by the Augmented Reality system) that was intersected by the line trace.
```

<a id="sym-1183146"></a>

## UARTraceResultLibrary::GetTraceChannel

Source/Runtime/AugmentedReality/Public/ARBlueprintLibrary.h, строка 466 · prototype

```
UE_API EARLineTraceChannels UARTraceResultLibrary::GetTraceChannel(const FARTraceResult & TraceResult)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182724)

Комментарий исходника

```
@return  Get the type of the tracked object (if any) that effected this trace result.
```

<a id="sym-1183147"></a>

## UARBaseAsyncTaskBlueprintProxy::Tick

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 28 · prototype

```
UE_API void UARBaseAsyncTaskBlueprintProxy::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182754)

Комментарий исходника

```
~ Begin FTickableObject Interface
```

<a id="sym-1183148"></a>

## UARBaseAsyncTaskBlueprintProxy::IsTickable

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 29 · function

```
bool UARBaseAsyncTaskBlueprintProxy::IsTickable() const
```

AST · строки 29–29

```
29 Возвращает !HasAnyFlags(RF_ClassDefaultObject) && bShouldTick
```

<a id="sym-1183149"></a>

## UARBaseAsyncTaskBlueprintProxy::GetStatId

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 30 · function

```
TStatId UARBaseAsyncTaskBlueprintProxy::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UARBaseAsyncTaskBlueprintProxy, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UARBaseAsyncTaskBlueprintProxy, STATGROUP_Tickables)
```

<a id="sym-1183150"></a>

## UARBaseAsyncTaskBlueprintProxy::ReportSuccess

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 33 · function

```
void UARBaseAsyncTaskBlueprintProxy::ReportSuccess()
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает check(0)
```

<a id="sym-1183151"></a>

## UARBaseAsyncTaskBlueprintProxy::ReportFailure

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 34 · function

```
void UARBaseAsyncTaskBlueprintProxy::ReportFailure()
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает check(0)
```

<a id="sym-1183152"></a>

## UARBaseAsyncTaskBlueprintProxy::RegisterAsARSystem

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 36 · prototype

```
UE_API void UARBaseAsyncTaskBlueprintProxy::RegisterAsARSystem(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & NewArSystem)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182755)

<a id="sym-1183153"></a>

## UARBaseAsyncTaskBlueprintProxy::GetARSystem

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 39 · prototype

```
UE_API const TWeakPtr<FARSupportInterface,ESPMode::ThreadSafe> & UARBaseAsyncTaskBlueprintProxy::GetARSystem()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182756)

<a id="sym-1183154"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 50 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FARSaveWorldPin,const TArray<uint8> &,SavedWorld)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FARSaveWorldPin,const TArray<uint8> &,SavedWorld). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183155"></a>

## UARSaveWorldAsyncTaskBlueprintProxy::ARSaveWorld

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 71 · prototype

```
UARSaveWorldAsyncTaskBlueprintProxy * UARSaveWorldAsyncTaskBlueprintProxy::ARSaveWorld(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182757)

Комментарий исходника

```
Saves an AR world to a byte array for network replication or saving to disk

@param bCompressData whether to compress the data or not
```

<a id="sym-1183156"></a>

## UARSaveWorldAsyncTaskBlueprintProxy::Activate

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 75 · prototype

```
void UARSaveWorldAsyncTaskBlueprintProxy::Activate()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182758)

Комментарий исходника

```
UBlueprintAsyncActionBase interface
```

<a id="sym-1183157"></a>

## UARSaveWorldAsyncTaskBlueprintProxy::ReportSuccess

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 81 · prototype

```
void UARSaveWorldAsyncTaskBlueprintProxy::ReportSuccess()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182759)

<a id="sym-1183158"></a>

## UARSaveWorldAsyncTaskBlueprintProxy::ReportFailure

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 82 · prototype

```
void UARSaveWorldAsyncTaskBlueprintProxy::ReportFailure()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182760)

<a id="sym-1183159"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 85 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FARGetCandidateObjectPin,UARCandidateObject *,SavedObject)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FARGetCandidateObjectPin,UARCandidateObject *,SavedObject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183160"></a>

## UARGetCandidateObjectAsyncTaskBlueprintProxy::ARGetCandidateObject

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 107 · prototype

```
UARGetCandidateObjectAsyncTaskBlueprintProxy * UARGetCandidateObjectAsyncTaskBlueprintProxy::ARGetCandidateObject(UObject * WorldContextObject,FVector Location,FVector Extent)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182761)

Комментарий исходника

```
Saves the point cloud centered at the specified location capturing all of the features within the specified extent as an object that can be detected later

@param Location the center of the extent to grab features at
@param Extent the size of the region to grab feature points
```

<a id="sym-1183161"></a>

## UARGetCandidateObjectAsyncTaskBlueprintProxy::Activate

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 114 · prototype

```
void UARGetCandidateObjectAsyncTaskBlueprintProxy::Activate()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182762)

Комментарий исходника

```
UBlueprintAsyncActionBase interface
```

<a id="sym-1183162"></a>

## UARGetCandidateObjectAsyncTaskBlueprintProxy::ReportSuccess

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 120 · prototype

```
void UARGetCandidateObjectAsyncTaskBlueprintProxy::ReportSuccess()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182763)

<a id="sym-1183163"></a>

## UARGetCandidateObjectAsyncTaskBlueprintProxy::ReportFailure

Source/Runtime/AugmentedReality/Public/ARBlueprintProxy.h, строка 121 · prototype

```
void UARGetCandidateObjectAsyncTaskBlueprintProxy::ReportFailure()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182764)

<a id="sym-1183164"></a>

## FARSessionPayload::SetFlag

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 44 · prototype

```
void FARSessionPayload::SetFlag(EARSessionConfigFlags InFlag)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182781)

<a id="sym-1183165"></a>

## FARSessionPayload::HasFlag

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 45 · prototype

```
bool FARSessionPayload::HasFlag(EARSessionConfigFlags InFlag) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182782)

<a id="sym-1183166"></a>

## FARSessionPayload::FromSessionConfig

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 46 · prototype

```
void FARSessionPayload::FromSessionConfig(const UARSessionConfig & InConfig)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182784)

<a id="sym-1183167"></a>

## FARSessionPayload::ShouldCreateMeshComponent

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 47 · prototype

```
bool FARSessionPayload::ShouldCreateMeshComponent() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182783)

<a id="sym-1183168"></a>

## FAccumulatedNormal::CalculateVertexNormals

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 216 · prototype

```
void FAccumulatedNormal::CalculateVertexNormals(TArray<FAccumulatedNormal> & AccumulatedNormals,const TArray<VertexType> & Vertices,const TArray<MRMESH_INDEX_TYPE> & Indices,TArray<FPackedNormal> & OutTangentData,FVector MeshCenter=FVector::ZeroVector,float PositionScale=1.f)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182801)

<a id="sym-1183169"></a>

## UARComponent::BeginPlay

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 237 · prototype

```
UE_API void UARComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182767)

<a id="sym-1183170"></a>

## UARComponent::UARComponent

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 240 · prototype

```
UE_API UARComponent::UARComponent()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182766)

<a id="sym-1183171"></a>

## UARComponent::SetNativeID

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 243 · prototype

```
UE_API void UARComponent::SetNativeID(FGuid NativeID)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182768)

<a id="sym-1183172"></a>

## UARComponent::GetMRMesh

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 246 · function

```
UMRMeshComponent * UARComponent::GetMRMesh()
```

AST · строки 246–246

```
246 Возвращает MRMeshComponent
```

<a id="sym-1183173"></a>

## UARComponent::ReceiveRemove

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 250 · prototype

```
UE_API void UARComponent::ReceiveRemove()
```

Явное объявление · строки 250–250

```
250 Объявляет событие UARComponent::ReceiveRemove для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183174"></a>

## UARComponent::UpdateVisualization

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 253 · prototype

```
UE_API void UARComponent::UpdateVisualization()
```

Явное объявление · строки 253–253

```
253 Событие UARComponent::UpdateVisualization допускает переопределение в Blueprint. Нативная точка реализации — UpdateVisualization_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1183.md#sym-1182788)

<a id="sym-1183175"></a>

## UARComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 255 · function

```
void UARComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Границы Ctags · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1183176"></a>

## UARComponent::Remove

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 256 · prototype

```
UE_API void UARComponent::Remove(UARTrackedGeometry * TrackedGeometry)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182786)

<a id="sym-1183177"></a>

## UARComponent::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 261 · prototype

```
UARComponent::DECLARE_MULTICAST_DELEGATE_OneParam(FMRMeshDelegate,UMRMeshComponent *)
```

Явное объявление · строки 261–261

```
Объявляет многоадресный делегат. Аргументы объявления — (FMRMeshDelegate,UMRMeshComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1183178"></a>

## UARComponent::OnUnregister

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 266 · prototype

```
UE_API void UARComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182785)

<a id="sym-1183179"></a>

## UARComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 269 · prototype

```
UE_API void UARComponent::OnRep_Payload()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182789)

<a id="sym-1183180"></a>

## UARComponent::RemoveMeshComponent

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 271 · prototype

```
UE_API void UARComponent::RemoveMeshComponent(UARTrackedGeometry * TrackedGeometry)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182787)

<a id="sym-1183181"></a>

## UARComponent::ManageMeshComponentForDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 273 · prototype

```
UE_API void UARComponent::ManageMeshComponentForDebugMode(bool bDebugModeEnabled,const FARSessionPayload & SessionPayload)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182790)

<a id="sym-1183182"></a>

## UARComponent::GetDebugColor

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 275 · prototype

```
UE_API FLinearColor UARComponent::GetDebugColor() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182770)

<a id="sym-1183183"></a>

## UARPlaneComponent::TickComponent

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 332 · prototype

```
UE_API void UARPlaneComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182796)

<a id="sym-1183184"></a>

## UARPlaneComponent::ReceiveAdd

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 336 · prototype

```
UE_API void UARPlaneComponent::ReceiveAdd(const FARPlaneUpdatePayload & Payload)
```

Явное объявление · строки 336–336

```
336 Объявляет событие UARPlaneComponent::ReceiveAdd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183185"></a>

## UARPlaneComponent::ReceiveUpdate

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 340 · prototype

```
UE_API void UARPlaneComponent::ReceiveUpdate(const FARPlaneUpdatePayload & Payload)
```

Явное объявление · строки 340–340

```
340 Объявляет событие UARPlaneComponent::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183186"></a>

## UARPlaneComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 343 · prototype

```
UE_API void UARPlaneComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Комментарий исходника

```
Overridable native event for when native representation is updated.
```

<a id="sym-1183187"></a>

## UARPlaneComponent::SetPlaneComponentDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 346 · prototype

```
UE_API void UARPlaneComponent::SetPlaneComponentDebugMode(EPlaneComponentDebugMode NewDebugMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183188"></a>

## UARPlaneComponent::SetObjectClassificationDebugColors

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 349 · prototype

```
UE_API void UARPlaneComponent::SetObjectClassificationDebugColors(const TMap<EARObjectClassification,FLinearColor> & InColors)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182793)

<a id="sym-1183189"></a>

## UARPlaneComponent::GetObjectClassificationDebugColors

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 352 · prototype

```
UE_API const TMap<EARObjectClassification,FLinearColor> & UARPlaneComponent::GetObjectClassificationDebugColors()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182794)

<a id="sym-1183190"></a>

## UARPlaneComponent::ServerUpdatePayload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 356 · prototype

```
UE_API void UARPlaneComponent::ServerUpdatePayload(const FARPlaneUpdatePayload & NewPayload)
```

Явное объявление · строки 356–356

```
356 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdatePayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

<a id="sym-1183191"></a>

## UARPlaneComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 361 · prototype

```
UE_API void UARPlaneComponent::OnRep_Payload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183192"></a>

## UARPlaneComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 362 · prototype

```
UE_API void UARPlaneComponent::UpdateVisualization_Implementation()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182795)

<a id="sym-1183193"></a>

## UARPlaneComponent::GetDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 363 · prototype

```
UE_API int32 UARPlaneComponent::GetDebugMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183194"></a>

## UARPointComponent::ReceiveAdd

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 374 · prototype

```
UE_API void UARPointComponent::ReceiveAdd(const FARPointUpdatePayload & Payload)
```

Явное объявление · строки 374–374

```
374 Объявляет событие UARPointComponent::ReceiveAdd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183195"></a>

## UARPointComponent::ReceiveUpdate

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 378 · prototype

```
UE_API void UARPointComponent::ReceiveUpdate(const FARPointUpdatePayload & Payload)
```

Явное объявление · строки 378–378

```
378 Объявляет событие UARPointComponent::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183196"></a>

## UARPointComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 381 · prototype

```
UE_API void UARPointComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Комментарий исходника

```
Overridable native event for when native representation is updated.
```

<a id="sym-1183197"></a>

## UARPointComponent::ServerUpdatePayload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 385 · prototype

```
UE_API void UARPointComponent::ServerUpdatePayload(const FARPointUpdatePayload & NewPayload)
```

Явное объявление · строки 385–385

```
385 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdatePayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

<a id="sym-1183198"></a>

## UARPointComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 390 · prototype

```
UE_API void UARPointComponent::OnRep_Payload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183199"></a>

## UARFaceComponent::TickComponent

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 428 · prototype

```
UE_API void UARFaceComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182805)

<a id="sym-1183200"></a>

## UARFaceComponent::ReceiveAdd

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 432 · prototype

```
UE_API void UARFaceComponent::ReceiveAdd(const FARFaceUpdatePayload & Payload)
```

Явное объявление · строки 432–432

```
432 Объявляет событие UARFaceComponent::ReceiveAdd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183201"></a>

## UARFaceComponent::ReceiveUpdate

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 436 · prototype

```
UE_API void UARFaceComponent::ReceiveUpdate(const FARFaceUpdatePayload & Payload)
```

Явное объявление · строки 436–436

```
436 Объявляет событие UARFaceComponent::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183202"></a>

## UARFaceComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 439 · prototype

```
UE_API void UARFaceComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Комментарий исходника

```
Overridable native event for when native representation is updated.
```

<a id="sym-1183203"></a>

## UARFaceComponent::SetFaceComponentDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 442 · prototype

```
UE_API void UARFaceComponent::SetFaceComponentDebugMode(EFaceComponentDebugMode NewDebugMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183204"></a>

## UARFaceComponent::ServerUpdatePayload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 458 · prototype

```
UE_API void UARFaceComponent::ServerUpdatePayload(const FARFaceUpdatePayload & NewPayload)
```

Явное объявление · строки 458–458

```
458 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdatePayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

<a id="sym-1183205"></a>

## UARFaceComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 463 · prototype

```
UE_API void UARFaceComponent::OnRep_Payload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183206"></a>

## UARFaceComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 464 · prototype

```
UE_API void UARFaceComponent::UpdateVisualization_Implementation()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182804)

<a id="sym-1183207"></a>

## UARFaceComponent::GetDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 465 · prototype

```
UE_API int32 UARFaceComponent::GetDebugMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183208"></a>

## UARImageComponent::TickComponent

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 490 · prototype

```
UE_API void UARImageComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182799)

<a id="sym-1183209"></a>

## UARImageComponent::ReceiveAdd

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 494 · prototype

```
UE_API void UARImageComponent::ReceiveAdd(const FARImageUpdatePayload & Payload)
```

Явное объявление · строки 494–494

```
494 Объявляет событие UARImageComponent::ReceiveAdd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183210"></a>

## UARImageComponent::ReceiveUpdate

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 498 · prototype

```
UE_API void UARImageComponent::ReceiveUpdate(const FARImageUpdatePayload & Payload)
```

Явное объявление · строки 498–498

```
498 Объявляет событие UARImageComponent::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183211"></a>

## UARImageComponent::SetImageComponentDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 501 · prototype

```
UE_API void UARImageComponent::SetImageComponentDebugMode(EImageComponentDebugMode NewDebugMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183212"></a>

## UARImageComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 504 · prototype

```
UE_API void UARImageComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Комментарий исходника

```
Overridable native event for when native representation is updated.
```

<a id="sym-1183213"></a>

## UARImageComponent::ServerUpdatePayload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 508 · prototype

```
UE_API void UARImageComponent::ServerUpdatePayload(const FARImageUpdatePayload & NewPayload)
```

Явное объявление · строки 508–508

```
508 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdatePayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

<a id="sym-1183214"></a>

## UARImageComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 513 · prototype

```
UE_API void UARImageComponent::OnRep_Payload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183215"></a>

## UARImageComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 514 · prototype

```
UE_API void UARImageComponent::UpdateVisualization_Implementation()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182798)

<a id="sym-1183216"></a>

## UARImageComponent::GetDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 515 · prototype

```
UE_API int32 UARImageComponent::GetDebugMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183217"></a>

## UARQRCodeComponent::TickComponent

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 534 · prototype

```
UE_API void UARQRCodeComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182807)

<a id="sym-1183218"></a>

## UARQRCodeComponent::ReceiveAdd

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 538 · prototype

```
UE_API void UARQRCodeComponent::ReceiveAdd(const FARQRCodeUpdatePayload & Payload)
```

Явное объявление · строки 538–538

```
538 Объявляет событие UARQRCodeComponent::ReceiveAdd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183219"></a>

## UARQRCodeComponent::ReceiveUpdate

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 542 · prototype

```
UE_API void UARQRCodeComponent::ReceiveUpdate(const FARQRCodeUpdatePayload & Payload)
```

Явное объявление · строки 542–542

```
542 Объявляет событие UARQRCodeComponent::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183220"></a>

## UARQRCodeComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 545 · prototype

```
UE_API void UARQRCodeComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Комментарий исходника

```
Overridable native event for when native representation is updated.
```

<a id="sym-1183221"></a>

## UARQRCodeComponent::SetQRCodeComponentDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 548 · prototype

```
UE_API void UARQRCodeComponent::SetQRCodeComponentDebugMode(EQRCodeComponentDebugMode NewDebugMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183222"></a>

## UARQRCodeComponent::ServerUpdatePayload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 552 · prototype

```
UE_API void UARQRCodeComponent::ServerUpdatePayload(const FARQRCodeUpdatePayload & NewPayload)
```

Явное объявление · строки 552–552

```
552 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdatePayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

<a id="sym-1183223"></a>

## UARQRCodeComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 557 · prototype

```
UE_API void UARQRCodeComponent::OnRep_Payload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183224"></a>

## UARQRCodeComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 558 · prototype

```
UE_API void UARQRCodeComponent::UpdateVisualization_Implementation()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182797)

<a id="sym-1183225"></a>

## UARQRCodeComponent::GetDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 559 · prototype

```
UE_API int32 UARQRCodeComponent::GetDebugMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183226"></a>

## UARPoseComponent::TickComponent

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 578 · prototype

```
UE_API void UARPoseComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182806)

<a id="sym-1183227"></a>

## UARPoseComponent::ReceiveAdd

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 582 · prototype

```
UE_API void UARPoseComponent::ReceiveAdd(const FARPoseUpdatePayload & Payload)
```

Явное объявление · строки 582–582

```
582 Объявляет событие UARPoseComponent::ReceiveAdd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183228"></a>

## UARPoseComponent::ReceiveUpdate

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 586 · prototype

```
UE_API void UARPoseComponent::ReceiveUpdate(const FARPoseUpdatePayload & Payload)
```

Явное объявление · строки 586–586

```
586 Объявляет событие UARPoseComponent::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183229"></a>

## UARPoseComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 589 · prototype

```
UE_API void UARPoseComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Комментарий исходника

```
Overridable native event for when native representation is updated.
```

<a id="sym-1183230"></a>

## UARPoseComponent::SetPoseComponentDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 592 · prototype

```
UE_API void UARPoseComponent::SetPoseComponentDebugMode(EPoseComponentDebugMode NewDebugMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183231"></a>

## UARPoseComponent::ServerUpdatePayload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 596 · prototype

```
UE_API void UARPoseComponent::ServerUpdatePayload(const FARPoseUpdatePayload & NewPayload)
```

Явное объявление · строки 596–596

```
596 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdatePayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

<a id="sym-1183232"></a>

## UARPoseComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 601 · prototype

```
UE_API void UARPoseComponent::OnRep_Payload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183233"></a>

## UARPoseComponent::GetDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 602 · prototype

```
UE_API int32 UARPoseComponent::GetDebugMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183234"></a>

## UAREnvironmentProbeComponent::ReceiveAdd

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 613 · prototype

```
UE_API void UAREnvironmentProbeComponent::ReceiveAdd(const FAREnvironmentProbeUpdatePayload & Payload)
```

Явное объявление · строки 613–613

```
613 Объявляет событие UAREnvironmentProbeComponent::ReceiveAdd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183235"></a>

## UAREnvironmentProbeComponent::ReceiveUpdate

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 617 · prototype

```
UE_API void UAREnvironmentProbeComponent::ReceiveUpdate(const FAREnvironmentProbeUpdatePayload & Payload)
```

Явное объявление · строки 617–617

```
617 Объявляет событие UAREnvironmentProbeComponent::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183236"></a>

## UAREnvironmentProbeComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 620 · prototype

```
UE_API void UAREnvironmentProbeComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Комментарий исходника

```
Overridable native event for when native representation is updated.
```

<a id="sym-1183237"></a>

## UAREnvironmentProbeComponent::ServerUpdatePayload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 624 · prototype

```
UE_API void UAREnvironmentProbeComponent::ServerUpdatePayload(const FAREnvironmentProbeUpdatePayload & NewPayload)
```

Явное объявление · строки 624–624

```
624 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdatePayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

<a id="sym-1183238"></a>

## UAREnvironmentProbeComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 629 · prototype

```
UE_API void UAREnvironmentProbeComponent::OnRep_Payload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183239"></a>

## UARObjectComponent::ReceiveAdd

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 640 · prototype

```
UE_API void UARObjectComponent::ReceiveAdd(const FARObjectUpdatePayload & Payload)
```

Явное объявление · строки 640–640

```
640 Объявляет событие UARObjectComponent::ReceiveAdd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183240"></a>

## UARObjectComponent::ReceiveUpdate

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 644 · prototype

```
UE_API void UARObjectComponent::ReceiveUpdate(const FARObjectUpdatePayload & Payload)
```

Явное объявление · строки 644–644

```
644 Объявляет событие UARObjectComponent::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183241"></a>

## UARObjectComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 647 · prototype

```
UE_API void UARObjectComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Комментарий исходника

```
Overridable native event for when native representation is updated.
```

<a id="sym-1183242"></a>

## UARObjectComponent::ServerUpdatePayload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 651 · prototype

```
UE_API void UARObjectComponent::ServerUpdatePayload(const FARObjectUpdatePayload & NewPayload)
```

Явное объявление · строки 651–651

```
651 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdatePayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

<a id="sym-1183243"></a>

## UARObjectComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 656 · prototype

```
UE_API void UARObjectComponent::OnRep_Payload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183244"></a>

## UARMeshComponent::ReceiveAdd

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 667 · prototype

```
UE_API void UARMeshComponent::ReceiveAdd(const FARMeshUpdatePayload & Payload)
```

Явное объявление · строки 667–667

```
667 Объявляет событие UARMeshComponent::ReceiveAdd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183245"></a>

## UARMeshComponent::ReceiveUpdate

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 671 · prototype

```
UE_API void UARMeshComponent::ReceiveUpdate(const FARMeshUpdatePayload & Payload)
```

Явное объявление · строки 671–671

```
671 Объявляет событие UARMeshComponent::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183246"></a>

## UARMeshComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 674 · prototype

```
UE_API void UARMeshComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Комментарий исходника

```
Overridable native event for when native representation is updated.
```

<a id="sym-1183247"></a>

## UARMeshComponent::ServerUpdatePayload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 678 · prototype

```
UE_API void UARMeshComponent::ServerUpdatePayload(const FARMeshUpdatePayload & NewPayload)
```

Явное объявление · строки 678–678

```
678 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdatePayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

<a id="sym-1183248"></a>

## UARMeshComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 683 · prototype

```
UE_API void UARMeshComponent::OnRep_Payload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183249"></a>

## UARMeshComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 684 · prototype

```
UE_API void UARMeshComponent::UpdateVisualization_Implementation()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182800)

<a id="sym-1183250"></a>

## UARGeoAnchorComponent::SetGeoAnchorComponentDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 705 · prototype

```
UE_API void UARGeoAnchorComponent::SetGeoAnchorComponentDebugMode(EGeoAnchorComponentDebugMode NewDebugMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183251"></a>

## UARGeoAnchorComponent::ReceiveAdd

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 709 · prototype

```
UE_API void UARGeoAnchorComponent::ReceiveAdd(const FARGeoAnchorUpdatePayload & Payload)
```

Явное объявление · строки 709–709

```
709 Объявляет событие UARGeoAnchorComponent::ReceiveAdd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183252"></a>

## UARGeoAnchorComponent::ReceiveUpdate

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 713 · prototype

```
UE_API void UARGeoAnchorComponent::ReceiveUpdate(const FARGeoAnchorUpdatePayload & Payload)
```

Явное объявление · строки 713–713

```
713 Объявляет событие UARGeoAnchorComponent::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183253"></a>

## UARGeoAnchorComponent::Update

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 716 · prototype

```
UE_API void UARGeoAnchorComponent::Update(UARTrackedGeometry * TrackedGeometry)
```

Комментарий исходника

```
Overridable native event for when native representation is updated.
```

<a id="sym-1183254"></a>

## UARGeoAnchorComponent::TickComponent

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 718 · prototype

```
UE_API void UARGeoAnchorComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182808)

<a id="sym-1183255"></a>

## UARGeoAnchorComponent::ServerUpdatePayload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 722 · prototype

```
UE_API void UARGeoAnchorComponent::ServerUpdatePayload(const FARGeoAnchorUpdatePayload & NewPayload)
```

Явное объявление · строки 722–722

```
722 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdatePayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

<a id="sym-1183256"></a>

## UARGeoAnchorComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 727 · prototype

```
UE_API void UARGeoAnchorComponent::OnRep_Payload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183257"></a>

## UARGeoAnchorComponent::GetDebugMode

Source/Runtime/AugmentedReality/Public/ARComponent.h, строка 728 · prototype

```
UE_API int32 UARGeoAnchorComponent::GetDebugMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183258"></a>

## UARDependencyHandler::GetModularFeatureName

Source/Runtime/AugmentedReality/Public/ARDependencyHandler.h, строка 88 · function

```
FName UARDependencyHandler::GetModularFeatureName()
```

AST · строки 88–92

```
90 Объявляет — static FName FeatureName = FName("ARDependencyHandler");
91 Возвращает FeatureName
```

<a id="sym-1183259"></a>

## UARDependencyHandler::GetARDependencyHandler

Source/Runtime/AugmentedReality/Public/ARDependencyHandler.h, строка 99 · prototype

```
UE_API UARDependencyHandler * UARDependencyHandler::GetARDependencyHandler()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182811)

Комментарий исходника

```
@return the dependency handler for the current platform.
Can return null if the current platform doesn't support AR, or the AR system doesn't require dependency handling.
```

<a id="sym-1183260"></a>

## UARDependencyHandler::CheckARServiceAvailability

Source/Runtime/AugmentedReality/Public/ARDependencyHandler.h, строка 103 · prototype

```
void UARDependencyHandler::CheckARServiceAvailability(UObject * WorldContextObject,FLatentActionInfo LatentInfo,EARServiceAvailability & OutAvailability)
```

Явное объявление · строки 103–103

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1183261"></a>

## UARDependencyHandler::InstallARService

Source/Runtime/AugmentedReality/Public/ARDependencyHandler.h, строка 107 · prototype

```
void UARDependencyHandler::InstallARService(UObject * WorldContextObject,FLatentActionInfo LatentInfo,EARServiceInstallRequestResult & OutInstallResult)
```

Явное объявление · строки 107–107

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1183262"></a>

## UARDependencyHandler::RequestARSessionPermission

Source/Runtime/AugmentedReality/Public/ARDependencyHandler.h, строка 111 · prototype

```
void UARDependencyHandler::RequestARSessionPermission(UObject * WorldContextObject,UARSessionConfig * SessionConfig,FLatentActionInfo LatentInfo,EARServicePermissionRequestResult & OutPermissionResult)
```

Явное объявление · строки 111–111

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1183263"></a>

## UARDependencyHandler::StartARSessionLatent

Source/Runtime/AugmentedReality/Public/ARDependencyHandler.h, строка 118 · prototype

```
void UARDependencyHandler::StartARSessionLatent(UObject * WorldContextObject,UARSessionConfig * SessionConfig,FLatentActionInfo LatentInfo)
```

Явное объявление · строки 118–118

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1183264"></a>

## UARGeoTrackingSupport::GetModularFeatureName

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 94 · function

```
FName UARGeoTrackingSupport::GetModularFeatureName()
```

AST · строки 94–98

```
96 Объявляет — static FName FeatureName = FName("ARGeoTrackingSupport");
97 Возвращает FeatureName
```

<a id="sym-1183265"></a>

## UARGeoTrackingSupport::GetGeoTrackingSupport

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 102 · prototype

```
UE_API class UARGeoTrackingSupport * UARGeoTrackingSupport::GetGeoTrackingSupport()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182812)

Комментарий исходника

```
@return the interface object to support Geo tracking, return null on platforms don't support the feature.
```

<a id="sym-1183266"></a>

## UARGeoTrackingSupport::CheckGeoTrackingAvailability

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 108 · prototype

```
UE_API TSharedPtr<FCheckGeoTrackingAvailabilityAsyncTask,ESPMode::ThreadSafe> UARGeoTrackingSupport::CheckGeoTrackingAvailability(FString & OutError)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182813)

Комментарий исходника

```
@return the async task to check Geo tracking availability at the user's current location.
Can return null if the feature is not supported.
```

<a id="sym-1183267"></a>

## UARGeoTrackingSupport::CheckGeoTrackingAvailability

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 114 · prototype

```
UE_API TSharedPtr<FCheckGeoTrackingAvailabilityAsyncTask,ESPMode::ThreadSafe> UARGeoTrackingSupport::CheckGeoTrackingAvailability(float Longitude,float Latitude,FString & OutError)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182814)

Комментарий исходника

```
@return the async task to check Geo tracking availability at a specific location.
Can return null if the feature is not supported.
```

<a id="sym-1183268"></a>

## UARGeoTrackingSupport::GetGeoLocationAtWorldPosition

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 120 · prototype

```
UE_API TSharedPtr<FGetGeoLocationAsyncTask,ESPMode::ThreadSafe> UARGeoTrackingSupport::GetGeoLocationAtWorldPosition(const FVector & WorldPosition,FString & OutError)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182815)

Комментарий исходника

```
@return the async task to convert a UE4 world position into a Geo location.
Can return null if the feature is not supported.
```

<a id="sym-1183269"></a>

## UARGeoTrackingSupport::GetGeoTrackingState

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 126 · function

```
EARGeoTrackingState UARGeoTrackingSupport::GetGeoTrackingState() const
```

AST · строки 126–126

```
126 Возвращает EARGeoTrackingState::NotAvailable
```

<a id="sym-1183270"></a>

## UARGeoTrackingSupport::GetGeoTrackingStateReason

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 132 · function

```
EARGeoTrackingStateReason UARGeoTrackingSupport::GetGeoTrackingStateReason() const
```

AST · строки 132–132

```
132 Возвращает EARGeoTrackingStateReason::NotAvailableAtLocation
```

<a id="sym-1183271"></a>

## UARGeoTrackingSupport::GetGeoTrackingAccuracy

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 138 · function

```
EARGeoTrackingAccuracy UARGeoTrackingSupport::GetGeoTrackingAccuracy() const
```

AST · строки 138–138

```
138 Возвращает EARGeoTrackingAccuracy::Undetermined
```

<a id="sym-1183272"></a>

## UARGeoTrackingSupport::AddGeoAnchorAtLocation

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 144 · function

```
bool UARGeoTrackingSupport::AddGeoAnchorAtLocation(float Longitude,float Latitude,FString OptionalAnchorName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–144

```
144 Возвращает false
```

<a id="sym-1183273"></a>

## UARGeoTrackingSupport::AddGeoAnchorAtLocationWithAltitude

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 150 · function

```
bool UARGeoTrackingSupport::AddGeoAnchorAtLocationWithAltitude(float Longitude,float Latitude,float AltitudeMeters,FString OptionalAnchorName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–150

```
150 Возвращает false
```

<a id="sym-1183274"></a>

## FCheckGeoTrackingAvailabilityAsyncTask::IsAvailable

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 160 · function

```
bool FCheckGeoTrackingAvailabilityAsyncTask::IsAvailable() const
```

AST · строки 160–160

```
160 Возвращает bIsAvailable
```

<a id="sym-1183275"></a>

## FCheckGeoTrackingAvailabilityAsyncTask::FinishWithAvailability

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 165 · prototype

```
UE_API void FCheckGeoTrackingAvailabilityAsyncTask::FinishWithAvailability(bool bInIsAvailable)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182816)

Комментарий исходника

```
Finish the task with the availability result.
```

<a id="sym-1183276"></a>

## FCheckGeoTrackingAvailabilityAsyncTask::FinishWithError

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 170 · prototype

```
UE_API void FCheckGeoTrackingAvailabilityAsyncTask::FinishWithError(const FString & InError)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182817)

Комментарий исходника

```
Finish the task with an error.
```

<a id="sym-1183277"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 186 · prototype

```
UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGeoTrackingAvailabilityDelegate,bool,bIsAvailable,FString,Error)
```

Явное объявление · строки 186–186

```
Объявляет многоадресный делегат. Аргументы объявления — (FGeoTrackingAvailabilityDelegate,bool,bIsAvailable,FString,Error). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1183278"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::CheckGeoTrackingAvailability

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 198 · prototype

```
UE_API UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy * UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::CheckGeoTrackingAvailability(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182818)

Комментарий исходника

```
Check Geo tracking availability at the user's current location.
```

<a id="sym-1183279"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::CheckGeoTrackingAvailabilityAtLocation

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 204 · prototype

```
UE_API UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy * UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::CheckGeoTrackingAvailabilityAtLocation(UObject * WorldContextObject,float Longitude,float Latitude)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182819)

Комментарий исходника

```
Check Geo tracking availability at a specific Geo location.
```

<a id="sym-1183280"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::Activate

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 208 · prototype

```
UE_API void UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::Activate()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182820)

Комментарий исходника

```
UBlueprintAsyncActionBase interface
```

<a id="sym-1183281"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::ReportSuccess

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 209 · prototype

```
UE_API void UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::ReportSuccess()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182821)

<a id="sym-1183282"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::ReportFailure

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 210 · prototype

```
UE_API void UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::ReportFailure()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182822)

<a id="sym-1183283"></a>

## FGetGeoLocationAsyncTask::FinishWithGeoLocation

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 232 · prototype

```
UE_API void FGetGeoLocationAsyncTask::FinishWithGeoLocation(float InLongitude,float InLatitude,float InAltitude)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182823)

Комментарий исходника

```
Finish the task with a Geo location.
```

<a id="sym-1183284"></a>

## FGetGeoLocationAsyncTask::FinishWithError

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 237 · prototype

```
UE_API void FGetGeoLocationAsyncTask::FinishWithError(const FString & InError)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182824)

Комментарий исходника

```
Finish the task with an error.
```

<a id="sym-1183285"></a>

## FGetGeoLocationAsyncTask::GetLongitude

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 242 · function

```
float FGetGeoLocationAsyncTask::GetLongitude() const
```

AST · строки 242–242

```
242 Возвращает Longitude
```

<a id="sym-1183286"></a>

## FGetGeoLocationAsyncTask::GetLatitude

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 247 · function

```
float FGetGeoLocationAsyncTask::GetLatitude() const
```

AST · строки 247–247

```
247 Возвращает Latitude
```

<a id="sym-1183287"></a>

## FGetGeoLocationAsyncTask::GetAltitude

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 252 · function

```
float FGetGeoLocationAsyncTask::GetAltitude() const
```

AST · строки 252–252

```
252 Возвращает Altitude
```

<a id="sym-1183288"></a>

## UGetGeoLocationAsyncTaskBlueprintProxy::DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 270 · prototype

```
UGetGeoLocationAsyncTaskBlueprintProxy::DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams(FGetGeoLocationDelegate,float,Longitude,float,Latitude,float,Altitude,FString,Error)
```

Явное объявление · строки 270–270

```
Объявляет многоадресный делегат. Аргументы объявления — (FGetGeoLocationDelegate,float,Longitude,float,Latitude,float,Altitude,FString,Error). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:80  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-1183289"></a>

## UGetGeoLocationAsyncTaskBlueprintProxy::GetGeoLocationAtWorldPosition

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 282 · prototype

```
UE_API UGetGeoLocationAsyncTaskBlueprintProxy * UGetGeoLocationAsyncTaskBlueprintProxy::GetGeoLocationAtWorldPosition(UObject * WorldContextObject,const FVector & WorldPosition)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182825)

Комментарий исходника

```
Convert a position in UE4 world space into a Geo location.
```

<a id="sym-1183290"></a>

## UGetGeoLocationAsyncTaskBlueprintProxy::Activate

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 286 · prototype

```
UE_API void UGetGeoLocationAsyncTaskBlueprintProxy::Activate()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182826)

Комментарий исходника

```
UBlueprintAsyncActionBase interface
```

<a id="sym-1183291"></a>

## UGetGeoLocationAsyncTaskBlueprintProxy::ReportSuccess

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 287 · prototype

```
UE_API void UGetGeoLocationAsyncTaskBlueprintProxy::ReportSuccess()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182827)

<a id="sym-1183292"></a>

## UGetGeoLocationAsyncTaskBlueprintProxy::ReportFailure

Source/Runtime/AugmentedReality/Public/ARGeoTrackingSupport.h, строка 288 · prototype

```
UE_API void UGetGeoLocationAsyncTaskBlueprintProxy::ReportFailure()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182828)

<a id="sym-1183293"></a>

## UARLifeCycleComponent::OnComponentCreated

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 21 · prototype

```
UE_API void UARLifeCycleComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182829)

<a id="sym-1183294"></a>

## UARLifeCycleComponent::DestroyComponent

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 22 · prototype

```
UE_API void UARLifeCycleComponent::DestroyComponent(bool bPromoteChildren=false)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182830)

<a id="sym-1183295"></a>

## UARLifeCycleComponent::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 25 · prototype

```
UARLifeCycleComponent::DECLARE_MULTICAST_DELEGATE_TwoParams(FRequestSpawnARActorDelegate,UClass *,FGuid)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FRequestSpawnARActorDelegate,UClass *,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1183296"></a>

## UARLifeCycleComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 28 · prototype

```
UARLifeCycleComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSpawnARActorDelegate,AARActor *,UARComponent *,FGuid)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSpawnARActorDelegate,AARActor *,UARComponent *,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1183297"></a>

## UARLifeCycleComponent::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 31 · prototype

```
UARLifeCycleComponent::DECLARE_MULTICAST_DELEGATE_OneParam(FRequestDestroyARActorDelegate,AARActor *)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FRequestDestroyARActorDelegate,AARActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1183298"></a>

## UARLifeCycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 35 · prototype

```
UARLifeCycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FInstanceARActorSpawnedDelegate,UClass *,ComponentClass,FGuid,NativeID,AARActor *,SpawnedActor)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstanceARActorSpawnedDelegate,UClass *,ComponentClass,FGuid,NativeID,AARActor *,SpawnedActor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1183299"></a>

## UARLifeCycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 40 · prototype

```
UARLifeCycleComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FInstanceARActorToBeDestroyedDelegate,AARActor *,Actor)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstanceARActorToBeDestroyedDelegate,AARActor *,Actor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183300"></a>

## UARLifeCycleComponent::OnUnregister

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 45 · prototype

```
UE_API void UARLifeCycleComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182831)

<a id="sym-1183301"></a>

## UARLifeCycleComponent::CallInstanceRequestSpawnARActorDelegate

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 48 · prototype

```
UE_API void UARLifeCycleComponent::CallInstanceRequestSpawnARActorDelegate(UClass * Class,FGuid NativeID)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182832)

<a id="sym-1183302"></a>

## UARLifeCycleComponent::CallInstanceRequestDestroyARActorDelegate

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 49 · prototype

```
UE_API void UARLifeCycleComponent::CallInstanceRequestDestroyARActorDelegate(AARActor * Actor)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182833)

<a id="sym-1183303"></a>

## UARLifeCycleComponent::ServerSpawnARActor

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 52 · prototype

```
UE_API void UARLifeCycleComponent::ServerSpawnARActor(UClass * ComponentClass,FGuid NativeID)
```

Явное объявление · строки 52–52

```
52 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSpawnARActor_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1183.md#sym-1182835)

<a id="sym-1183304"></a>

## UARLifeCycleComponent::ServerDestroyARActor

Source/Runtime/AugmentedReality/Public/ARLifeCycleComponent.h, строка 55 · prototype

```
UE_API void UARLifeCycleComponent::ServerDestroyARActor(AARActor * Actor)
```

Явное объявление · строки 55–55

```
55 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerDestroyARActor_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1183.md#sym-1182837)

<a id="sym-1183305"></a>

## UARBasicLightEstimate::SetLightEstimate

Source/Runtime/AugmentedReality/Public/ARLightEstimate.h, строка 30 · prototype

```
UE_API void UARBasicLightEstimate::SetLightEstimate(float InAmbientIntensityLumens,float InColorTemperatureKelvin)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182838)

<a id="sym-1183306"></a>

## UARBasicLightEstimate::SetLightEstimate

Source/Runtime/AugmentedReality/Public/ARLightEstimate.h, строка 32 · prototype

```
UE_API void UARBasicLightEstimate::SetLightEstimate(FVector InRGBScaleFactor,float InPixelIntensity)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182839)

<a id="sym-1183307"></a>

## UARBasicLightEstimate::SetLightEstimate

Source/Runtime/AugmentedReality/Public/ARLightEstimate.h, строка 34 · prototype

```
UE_API void UARBasicLightEstimate::SetLightEstimate(float InColorTemperatureKelvin,FLinearColor InAmbientColor)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182840)

<a id="sym-1183308"></a>

## UARBasicLightEstimate::GetAmbientIntensityLumens

Source/Runtime/AugmentedReality/Public/ARLightEstimate.h, строка 37 · prototype

```
UE_API float UARBasicLightEstimate::GetAmbientIntensityLumens() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182841)

<a id="sym-1183309"></a>

## UARBasicLightEstimate::GetAmbientColorTemperatureKelvin

Source/Runtime/AugmentedReality/Public/ARLightEstimate.h, строка 40 · prototype

```
UE_API float UARBasicLightEstimate::GetAmbientColorTemperatureKelvin() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182842)

<a id="sym-1183310"></a>

## UARBasicLightEstimate::GetAmbientColor

Source/Runtime/AugmentedReality/Public/ARLightEstimate.h, строка 43 · prototype

```
UE_API FLinearColor UARBasicLightEstimate::GetAmbientColor() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182843)

<a id="sym-1183311"></a>

## AAROriginActor::GetOriginActor

Source/Runtime/AugmentedReality/Public/AROriginActor.h, строка 22 · prototype

```
UE_API AAROriginActor * AAROriginActor::GetOriginActor()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182845)

Комментарий исходника

```
Used by the AR system to get the origin actor for the current world
```

<a id="sym-1183312"></a>

## UARPin::InitARPin

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 19 · prototype

```
UE_API void UARPin::InitARPin(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystemOwner,USceneComponent * InComponentToPin,const FTransform & InLocalToTrackingTransform,UARTrackedGeometry * InTrackedGeometry,const FName InDebugName)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182846)

<a id="sym-1183313"></a>

## UARPin::GetLocalToTrackingTransform

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 27 · prototype

```
UE_API FTransform UARPin::GetLocalToTrackingTransform() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182847)

Комментарий исходника

```
Maps from a Pin's Local Space to the Tracking Space.
Mapping the origin from the Pin's Local Space to Tracking Space
yield the Pin's position in Tracking Space.
```

<a id="sym-1183314"></a>

## UARPin::GetLocalToWorldTransform

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 35 · prototype

```
UE_API FTransform UARPin::GetLocalToWorldTransform() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182848)

Комментарий исходника

```
Convenience function. Same as LocalToTrackingTransform, but
appends the TrackingToWorld Transform.
```

<a id="sym-1183315"></a>

## UARPin::GetTrackingState

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 41 · prototype

```
UE_API EARTrackingState UARPin::GetTrackingState() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182849)

Комментарий исходника

```
Return the current tracking state of this Pin.
```

<a id="sym-1183316"></a>

## UARPin::GetTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 47 · prototype

```
UE_API UARTrackedGeometry * UARPin::GetTrackedGeometry() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182850)

Комментарий исходника

```
The TrackedGeometry (if any) that this this pin is being "stuck" into.
```

<a id="sym-1183317"></a>

## UARPin::GetPinnedComponent

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 51 · prototype

```
UE_API USceneComponent * UARPin::GetPinnedComponent() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182851)

Комментарий исходника

```
@return the PinnedComponent that this UARPin is pinning to the TrackedGeometry
```

<a id="sym-1183318"></a>

## UARPin::DebugDraw

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 54 · prototype

```
UE_API void UARPin::DebugDraw(UWorld * World,const FLinearColor & Color,float Scale=5.0f,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182856)

<a id="sym-1183319"></a>

## UARPin::GetDebugName

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 57 · prototype

```
UE_API FName UARPin::GetDebugName() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182857)

<a id="sym-1183320"></a>

## UARPin::SetOnARTrackingStateChanged

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 59 · prototype

```
UE_API void UARPin::SetOnARTrackingStateChanged(const FOnARTrackingStateChanged & InHandler)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182858)

<a id="sym-1183321"></a>

## UARPin::SetOnARTransformUpdated

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 61 · prototype

```
UE_API void UARPin::SetOnARTransformUpdated(const FOnARTransformUpdated & InHandler)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182859)

<a id="sym-1183322"></a>

## UARPin::SetNativeResource

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 63 · function

```
void UARPin::SetNativeResource(void * InNativeResource)
```

Выполняет присваивание NativeResource из InNativeResource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в NativeResource значение InNativeResource
```

<a id="sym-1183323"></a>

## UARPin::GetNativeResource

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 68 · function

```
void * UARPin::GetNativeResource()
```

AST · строки 68–71

```
70 Возвращает NativeResource
```

<a id="sym-1183324"></a>

## UARPin::GetLocalToTrackingTransform_NoAlignment

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 75 · prototype

```
UE_API FTransform UARPin::GetLocalToTrackingTransform_NoAlignment() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182852)

<a id="sym-1183325"></a>

## UARPin::OnTrackingStateChanged

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 78 · prototype

```
UE_API void UARPin::OnTrackingStateChanged(EARTrackingState NewTrackingState)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182853)

Комментарий исходника

```
Notify the ARPin about changes to how it is being tracked.
```

<a id="sym-1183326"></a>

## UARPin::OnTransformUpdated

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 81 · prototype

```
UE_API void UARPin::OnTransformUpdated(const FTransform & NewLocalToTrackingTransform)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182854)

Комментарий исходника

```
Notify this UARPin that the transform of the Pin has changed
```

<a id="sym-1183327"></a>

## UARPin::UpdateAlignmentTransform

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 84 · prototype

```
UE_API void UARPin::UpdateAlignmentTransform(const FTransform & NewAlignmentTransform)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182855)

Комментарий исходника

```
Notify the UARPin that the AlignmentTransform has changing.
```

<a id="sym-1183328"></a>

## UARPin::SetPinnedComponent

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 86 · function

```
void UARPin::SetPinnedComponent(USceneComponent * InComponentToPin)
```

Выполняет присваивание PinnedComponent из InComponentToPin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в PinnedComponent значение InComponentToPin
```

<a id="sym-1183329"></a>

## UARPin::GetARSystem

Source/Runtime/AugmentedReality/Public/ARPin.h, строка 92 · prototype

```
UE_API TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> UARPin::GetARSystem() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182860)

<a id="sym-1183330"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 76 · prototype

```
ENUM_CLASS_FLAGS(EARPlaneDetectionMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1183331"></a>

## UARSessionConfig::UARSessionConfig

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 188 · prototype

```
UE_API UARSessionConfig::UARSessionConfig()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182861)

Комментарий исходника

```
The constructor for the AR Session Config Data Asset.
```

<a id="sym-1183332"></a>

## UARSessionConfig::GetWorldAlignment

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 193 · prototype

```
UE_API EARWorldAlignment UARSessionConfig::GetWorldAlignment() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182862)

Комментарий исходника

```
@see EARWorldAlignment
```

<a id="sym-1183333"></a>

## UARSessionConfig::GetSessionType

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 197 · prototype

```
UE_API EARSessionType UARSessionConfig::GetSessionType() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182863)

Комментарий исходника

```
@see SessionType
```

<a id="sym-1183334"></a>

## UARSessionConfig::GetPlaneDetectionMode

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 201 · prototype

```
UE_API EARPlaneDetectionMode UARSessionConfig::GetPlaneDetectionMode() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182864)

Комментарий исходника

```
@see PlaneDetectionMode
```

<a id="sym-1183335"></a>

## UARSessionConfig::GetLightEstimationMode

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 205 · prototype

```
UE_API EARLightEstimationMode UARSessionConfig::GetLightEstimationMode() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182865)

Комментарий исходника

```
@see LightEstimationMode
```

<a id="sym-1183336"></a>

## UARSessionConfig::GetFrameSyncMode

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 209 · prototype

```
UE_API EARFrameSyncMode UARSessionConfig::GetFrameSyncMode() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182866)

Комментарий исходника

```
@see FrameSyncMode
```

<a id="sym-1183337"></a>

## UARSessionConfig::ShouldRenderCameraOverlay

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 213 · prototype

```
UE_API bool UARSessionConfig::ShouldRenderCameraOverlay() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182867)

Комментарий исходника

```
@see bEnableAutomaticCameraOverlay
```

<a id="sym-1183338"></a>

## UARSessionConfig::ShouldEnableCameraTracking

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 217 · prototype

```
UE_API bool UARSessionConfig::ShouldEnableCameraTracking() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182868)

Комментарий исходника

```
@see bEnableAutomaticCameraTracking
```

<a id="sym-1183339"></a>

## UARSessionConfig::ShouldEnableAutoFocus

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 221 · prototype

```
UE_API bool UARSessionConfig::ShouldEnableAutoFocus() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182869)

Комментарий исходника

```
@see bEnableAutoFocus
```

<a id="sym-1183340"></a>

## UARSessionConfig::SetEnableAutoFocus

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 225 · prototype

```
UE_API void UARSessionConfig::SetEnableAutoFocus(bool bNewValue)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182870)

Комментарий исходника

```
@see bEnableAutoFocus
```

<a id="sym-1183341"></a>

## UARSessionConfig::ShouldResetCameraTracking

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 229 · prototype

```
UE_API bool UARSessionConfig::ShouldResetCameraTracking() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182871)

Комментарий исходника

```
@see bResetCameraTracking
```

<a id="sym-1183342"></a>

## UARSessionConfig::SetResetCameraTracking

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 233 · prototype

```
UE_API void UARSessionConfig::SetResetCameraTracking(bool bNewValue)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182872)

Комментарий исходника

```
@see bResetCameraTracking
```

<a id="sym-1183343"></a>

## UARSessionConfig::ShouldResetTrackedObjects

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 237 · prototype

```
UE_API bool UARSessionConfig::ShouldResetTrackedObjects() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182873)

Комментарий исходника

```
@see bResetTrackedObjects
```

<a id="sym-1183344"></a>

## UARSessionConfig::SetResetTrackedObjects

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 241 · prototype

```
UE_API void UARSessionConfig::SetResetTrackedObjects(bool bNewValue)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182874)

Комментарий исходника

```
@see bResetTrackedObjects
```

<a id="sym-1183345"></a>

## UARSessionConfig::GetCandidateImageList

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 245 · prototype

```
UE_API const TArray<UARCandidateImage * > & UARSessionConfig::GetCandidateImageList() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182875)

Комментарий исходника

```
@see CandidateImages
```

<a id="sym-1183346"></a>

## UARSessionConfig::AddCandidateImage

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 249 · prototype

```
UE_API void UARSessionConfig::AddCandidateImage(UARCandidateImage * NewCandidateImage)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182876)

Комментарий исходника

```
Add a new CandidateImage to the ARSessionConfig.
```

<a id="sym-1183347"></a>

## UARSessionConfig::RemoveCandidateImage

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 253 · prototype

```
UE_API void UARSessionConfig::RemoveCandidateImage(UARCandidateImage * CandidateImage)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182877)

Комментарий исходника

```
Remove a candidate image from the ARSessionConfig, by pointer, note the image object must match, not the content of the image.
```

<a id="sym-1183348"></a>

## UARSessionConfig::RemoveCandidateImageAtIndex

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 257 · prototype

```
UE_API void UARSessionConfig::RemoveCandidateImageAtIndex(int Index)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182878)

Комментарий исходника

```
Remove a candidate image from the ARSessionConfig, by index.
```

<a id="sym-1183349"></a>

## UARSessionConfig::ClearCandidateImages

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 261 · prototype

```
UE_API void UARSessionConfig::ClearCandidateImages()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182879)

Комментарий исходника

```
Remove all candidate images from the ARSessionConfig
```

<a id="sym-1183350"></a>

## UARSessionConfig::GetMaxNumSimultaneousImagesTracked

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 265 · prototype

```
UE_API int32 UARSessionConfig::GetMaxNumSimultaneousImagesTracked() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182880)

Комментарий исходника

```
@see MaxNumSimultaneousImagesTracked
```

<a id="sym-1183351"></a>

## UARSessionConfig::GetEnvironmentCaptureProbeType

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 269 · prototype

```
UE_API EAREnvironmentCaptureProbeType UARSessionConfig::GetEnvironmentCaptureProbeType() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182881)

Комментарий исходника

```
@see EnvironmentCaptureProbeType
```

<a id="sym-1183352"></a>

## UARSessionConfig::GetWorldMapData

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 273 · prototype

```
UE_API const TArray<uint8> & UARSessionConfig::GetWorldMapData() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182882)

Комментарий исходника

```
@see WorldMapData
```

<a id="sym-1183353"></a>

## UARSessionConfig::SetWorldMapData

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 276 · prototype

```
UE_API void UARSessionConfig::SetWorldMapData(TArray<uint8> WorldMapData)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182883)

Комментарий исходника

```
@see WorldMapData
```

<a id="sym-1183354"></a>

## UARSessionConfig::GetCandidateObjectList

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 280 · prototype

```
UE_API const TArray<UARCandidateObject * > & UARSessionConfig::GetCandidateObjectList() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182884)

Комментарий исходника

```
@see CandidateObjects
```

<a id="sym-1183355"></a>

## UARSessionConfig::SetCandidateObjectList

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 283 · prototype

```
UE_API void UARSessionConfig::SetCandidateObjectList(const TArray<UARCandidateObject * > & InCandidateObjects)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182885)

Комментарий исходника

```
@see CandidateObjects
```

<a id="sym-1183356"></a>

## UARSessionConfig::AddCandidateObject

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 286 · prototype

```
UE_API void UARSessionConfig::AddCandidateObject(UARCandidateObject * CandidateObject)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182886)

Комментарий исходника

```
@see CandidateObjects
```

<a id="sym-1183357"></a>

## UARSessionConfig::GetDesiredVideoFormat

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 290 · prototype

```
UE_API FARVideoFormat UARSessionConfig::GetDesiredVideoFormat() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182898)

Комментарий исходника

```
@see DesiredVideoFormat
```

<a id="sym-1183358"></a>

## UARSessionConfig::SetDesiredVideoFormat

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 293 · prototype

```
UE_API void UARSessionConfig::SetDesiredVideoFormat(FARVideoFormat NewFormat)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182899)

Комментарий исходника

```
@see DesiredVideoFormat
```

<a id="sym-1183359"></a>

## UARSessionConfig::GetFaceTrackingDirection

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 297 · prototype

```
UE_API EARFaceTrackingDirection UARSessionConfig::GetFaceTrackingDirection() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182900)

Комментарий исходника

```
@see FaceTrackingDirection
```

<a id="sym-1183360"></a>

## UARSessionConfig::SetFaceTrackingDirection

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 300 · prototype

```
UE_API void UARSessionConfig::SetFaceTrackingDirection(EARFaceTrackingDirection InDirection)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182901)

Комментарий исходника

```
@see FaceTrackingDirection
```

<a id="sym-1183361"></a>

## UARSessionConfig::GetFaceTrackingUpdate

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 304 · prototype

```
UE_API EARFaceTrackingUpdate UARSessionConfig::GetFaceTrackingUpdate() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182902)

Комментарий исходника

```
@see FaceTrackingUpdate
```

<a id="sym-1183362"></a>

## UARSessionConfig::SetFaceTrackingUpdate

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 307 · prototype

```
UE_API void UARSessionConfig::SetFaceTrackingUpdate(EARFaceTrackingUpdate InUpdate)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182903)

Комментарий исходника

```
@see FaceTrackingUpdate
```

<a id="sym-1183363"></a>

## UARSessionConfig::GetEnabledSessionTrackingFeature

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 311 · prototype

```
UE_API EARSessionTrackingFeature UARSessionConfig::GetEnabledSessionTrackingFeature() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182905)

Комментарий исходника

```
@see EnabledSessionTrackingFeatures
```

<a id="sym-1183364"></a>

## UARSessionConfig::GetSceneReconstructionMethod

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 315 · prototype

```
UE_API EARSceneReconstruction UARSessionConfig::GetSceneReconstructionMethod() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182907)

Комментарий исходника

```
@see SceneReconstructionMethod
```

<a id="sym-1183365"></a>

## UARSessionConfig::SetSessionTrackingFeatureToEnable

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 319 · prototype

```
UE_API void UARSessionConfig::SetSessionTrackingFeatureToEnable(EARSessionTrackingFeature InSessionTrackingFeature)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182906)

Комментарий исходника

```
@see EnabledSessionTrackingFeatures
```

<a id="sym-1183366"></a>

## UARSessionConfig::SetSceneReconstructionMethod

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 323 · prototype

```
UE_API void UARSessionConfig::SetSceneReconstructionMethod(EARSceneReconstruction InSceneReconstructionMethod)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182908)

Комментарий исходника

```
@see SceneReconstructionMethod
```

<a id="sym-1183367"></a>

## UARSessionConfig::ShouldDoHorizontalPlaneDetection

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 326 · function

```
bool UARSessionConfig::ShouldDoHorizontalPlaneDetection() const
```

AST · строки 326–326

```
326 Возвращает bHorizontalPlaneDetection
```

<a id="sym-1183368"></a>

## UARSessionConfig::ShouldDoVerticalPlaneDetection

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 328 · function

```
bool UARSessionConfig::ShouldDoVerticalPlaneDetection() const
```

AST · строки 328–328

```
328 Возвращает bVerticalPlaneDetection
```

<a id="sym-1183369"></a>

## UARSessionConfig::GetSerializedARCandidateImageDatabase

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 331 · prototype

```
UE_API const TArray<uint8> & UARSessionConfig::GetSerializedARCandidateImageDatabase() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182887)

Комментарий исходника

```
@see  SerializedARCandidateImageDatabase
```

<a id="sym-1183370"></a>

## UARSessionConfig::GetPlaneComponentClass

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 334 · prototype

```
UE_API UClass * UARSessionConfig::GetPlaneComponentClass(void) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182888)

Комментарий исходника

```
@see PlaneComponentClass
```

<a id="sym-1183371"></a>

## UARSessionConfig::GetPointComponentClass

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 336 · prototype

```
UE_API UClass * UARSessionConfig::GetPointComponentClass(void) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182889)

Комментарий исходника

```
@see PointComponentClass
```

<a id="sym-1183372"></a>

## UARSessionConfig::GetFaceComponentClass

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 338 · prototype

```
UE_API UClass * UARSessionConfig::GetFaceComponentClass(void) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182890)

Комментарий исходника

```
@see FaceComponentClass
```

<a id="sym-1183373"></a>

## UARSessionConfig::GetImageComponentClass

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 340 · prototype

```
UE_API UClass * UARSessionConfig::GetImageComponentClass(void) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182891)

Комментарий исходника

```
@see ImageComponentClass
```

<a id="sym-1183374"></a>

## UARSessionConfig::GetQRCodeComponentClass

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 342 · prototype

```
UE_API UClass * UARSessionConfig::GetQRCodeComponentClass(void) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182892)

Комментарий исходника

```
@see QRCodeComponentClass
```

<a id="sym-1183375"></a>

## UARSessionConfig::GetPoseComponentClass

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 344 · prototype

```
UE_API UClass * UARSessionConfig::GetPoseComponentClass(void) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182893)

Комментарий исходника

```
@see PoseComponentClass
```

<a id="sym-1183376"></a>

## UARSessionConfig::GetEnvironmentProbeComponentClass

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 346 · prototype

```
UE_API UClass * UARSessionConfig::GetEnvironmentProbeComponentClass(void) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182894)

Комментарий исходника

```
@see EnvironmentProbeComponentClass
```

<a id="sym-1183377"></a>

## UARSessionConfig::GetObjectComponentClass

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 348 · prototype

```
UE_API UClass * UARSessionConfig::GetObjectComponentClass(void) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182895)

Комментарий исходника

```
@see ObjectComponentClass
```

<a id="sym-1183378"></a>

## UARSessionConfig::GetMeshComponentClass

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 350 · prototype

```
UE_API UClass * UARSessionConfig::GetMeshComponentClass(void) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182896)

Комментарий исходника

```
@see MeshComponentClass
```

<a id="sym-1183379"></a>

## UARSessionConfig::GetGeoAnchorComponentClass

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 352 · prototype

```
UE_API UClass * UARSessionConfig::GetGeoAnchorComponentClass(void) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182897)

Комментарий исходника

```
@see GeoAnchorComponentClass
```

<a id="sym-1183380"></a>

## UARSessionConfig::GetDefaultMeshMaterial

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 355 · function

```
UMaterialInterface * UARSessionConfig::GetDefaultMeshMaterial() const
```

AST · строки 355–355

```
355 Возвращает DefaultMeshMaterial
```

<a id="sym-1183381"></a>

## UARSessionConfig::GetDefaultWireframeMeshMaterial

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 357 · function

```
UMaterialInterface * UARSessionConfig::GetDefaultWireframeMeshMaterial() const
```

AST · строки 357–357

```
357 Возвращает DefaultWireframeMeshMaterial
```

<a id="sym-1183382"></a>

## UARSessionConfig::GetMaxNumberOfTrackedFaces

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 360 · function

```
int32 UARSessionConfig::GetMaxNumberOfTrackedFaces() const
```

AST · строки 360–360

```
360 Возвращает MaxNumberOfTrackedFaces
```

<a id="sym-1183383"></a>

## UARSessionConfig::ShouldUseOptimalVideoFormat

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 403 · prototype

```
UE_API bool UARSessionConfig::ShouldUseOptimalVideoFormat() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182909)

Комментарий исходника

```
@see bUseOptimalVideoFormat
```

<a id="sym-1183384"></a>

## UARSessionConfig::Serialize

Source/Runtime/AugmentedReality/Public/ARSessionConfig.h, строка 407 · prototype

```
UE_API void UARSessionConfig::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182904)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1183385"></a>

## IARSessionConfigCookSupport::GetModularFeatureName

Source/Runtime/AugmentedReality/Public/ARSessionConfigCookSupport.h, строка 14 · function

```
FName IARSessionConfigCookSupport::GetModularFeatureName()
```

AST · строки 14–18

```
16 Объявляет — static FName FeatureName = FName("ARSessionConfigCookingSupport");
17 Возвращает FeatureName
```

<a id="sym-1183386"></a>

## IARSessionConfigCookSupport::OnSerializeSessionConfig

Source/Runtime/AugmentedReality/Public/ARSessionConfigCookSupport.h, строка 20 · prototype

```
void IARSessionConfigCookSupport::OnSerializeSessionConfig(UARSessionConfig * SessionConfig,FArchive & Ar,TArray<uint8> & SerializedARCandidateImageDatabase)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183387"></a>

## FARSharedWorldReplicationState::FARSharedWorldReplicationState

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameMode.h, строка 20 · function

```
FARSharedWorldReplicationState::FARSharedWorldReplicationState()
```

AST · строки 20–23

```
22 Записывает в PreviewImageOffset значение ARWorldOffset = 0
```

<a id="sym-1183388"></a>

## AARSharedWorldGameMode::SetPreviewImageData

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameMode.h, строка 51 · prototype

```
UE_API void AARSharedWorldGameMode::SetPreviewImageData(TArray<uint8> ImageData)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182911)

Комментарий исходника

```
Sets the image data for the shared world game session

@param ImageData the blob to use as the image data
```

<a id="sym-1183389"></a>

## AARSharedWorldGameMode::SetARSharedWorldData

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameMode.h, строка 59 · prototype

```
UE_API void AARSharedWorldGameMode::SetARSharedWorldData(TArray<uint8> ARWorldData)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182912)

Комментарий исходника

```
Sets the image data for the shared world game session

@param ARWorldData the blob to use as the AR world data
```

<a id="sym-1183390"></a>

## AARSharedWorldGameMode::SetARWorldSharingIsReady

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameMode.h, строка 65 · prototype

```
UE_API void AARSharedWorldGameMode::SetARWorldSharingIsReady()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182914)

Комментарий исходника

```
Tells the game mode that the AR data is ready and should be replicated to all connected clients
```

<a id="sym-1183391"></a>

## AARSharedWorldGameMode::GetARSharedWorldGameState

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameMode.h, строка 71 · prototype

```
UE_API AARSharedWorldGameState * AARSharedWorldGameMode::GetARSharedWorldGameState()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182913)

Комментарий исходника

```
@return the game state for this game mode
```

<a id="sym-1183392"></a>

## AARSharedWorldGameMode::Tick

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameMode.h, строка 74 · prototype

```
UE_API void AARSharedWorldGameMode::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182915)

<a id="sym-1183393"></a>

## AARSharedWorldGameMode::Logout

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameMode.h, строка 75 · prototype

```
UE_API void AARSharedWorldGameMode::Logout(AController * Exiting)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182916)

<a id="sym-1183394"></a>

## AARSharedWorldGameState::InitSharedWorld

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameState.h, строка 50 · prototype

```
UE_API void AARSharedWorldGameState::InitSharedWorld(int32 PreviewImageSize,int32 ARWorldDataSize)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182918)

Комментарий исходника

```
Used to setup the initial values and size the arrays (client)

@param PreviewImageSize the total size in bytes of the image data that will be sent
@param ARWorldDataSize the total size in bytes of the AR world data that will be sent
```

<a id="sym-1183395"></a>

## AARSharedWorldGameState::UpdatePreviewImageData

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameState.h, строка 59 · prototype

```
UE_API void AARSharedWorldGameState::UpdatePreviewImageData(int32 Offset,const uint8 * Buffer,int32 Size)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182919)

Комментарий исходника

```
Copies the buffer into the image data (client)

@param Offset where in the buffer to start the copying
@param Buffer the chunk of data to copy
@param BufferSize the amount of data to copy
```

<a id="sym-1183396"></a>

## AARSharedWorldGameState::UpdateARWorldData

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameState.h, строка 68 · prototype

```
UE_API void AARSharedWorldGameState::UpdateARWorldData(int32 Offset,const uint8 * Buffer,int32 Size)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182920)

Комментарий исходника

```
Copies the buffer into the AR world data (client)

@param Offset where in the buffer to start the copying
@param Buffer the chunk of data to copy
@param BufferSize the amount of data to copy
```

<a id="sym-1183397"></a>

## AARSharedWorldGameState::K2_OnARWorldMapIsReady

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameState.h, строка 71 · prototype

```
UE_API void AARSharedWorldGameState::K2_OnARWorldMapIsReady()
```

Явное объявление · строки 71–71

```
71 Объявляет событие AARSharedWorldGameState::K2_OnARWorldMapIsReady для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1183398"></a>

## AARSharedWorldGameState::TriggerCompletionIfDone

Source/Runtime/AugmentedReality/Public/ARSharedWorldGameState.h, строка 74 · prototype

```
UE_API void AARSharedWorldGameState::TriggerCompletionIfDone()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182921)

<a id="sym-1183399"></a>

## AARSharedWorldPlayerController::ServerMarkReadyForReceiving

Source/Runtime/AugmentedReality/Public/ARSharedWorldPlayerController.h, строка 23 · prototype

```
UE_API void AARSharedWorldPlayerController::ServerMarkReadyForReceiving()
```

Явное объявление · строки 23–23

```
23 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerMarkReadyForReceiving_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1183.md#sym-1182927)

<a id="sym-1183400"></a>

## AARSharedWorldPlayerController::ClientInitSharedWorld

Source/Runtime/AugmentedReality/Public/ARSharedWorldPlayerController.h, строка 32 · prototype

```
UE_API void AARSharedWorldPlayerController::ClientInitSharedWorld(int32 PreviewImageSize,int32 ARWorldDataSize)
```

Явное объявление · строки 32–32

```
32 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientInitSharedWorld_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1183.md#sym-1182929)

<a id="sym-1183401"></a>

## AARSharedWorldPlayerController::ClientUpdatePreviewImageData

Source/Runtime/AugmentedReality/Public/ARSharedWorldPlayerController.h, строка 42 · prototype

```
UE_API void AARSharedWorldPlayerController::ClientUpdatePreviewImageData(int32 Offset,const TArray<uint8> & Buffer)
```

Явное объявление · строки 42–42

```
42 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUpdatePreviewImageData_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1183.md#sym-1182931)

<a id="sym-1183402"></a>

## AARSharedWorldPlayerController::ClientUpdateARWorldData

Source/Runtime/AugmentedReality/Public/ARSharedWorldPlayerController.h, строка 52 · prototype

```
UE_API void AARSharedWorldPlayerController::ClientUpdateARWorldData(int32 Offset,const TArray<uint8> & Buffer)
```

Явное объявление · строки 52–52

```
52 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUpdateARWorldData_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1183.md#sym-1182933)

<a id="sym-1183403"></a>

## AARSharedWorldPlayerController::IsReadyToReceive

Source/Runtime/AugmentedReality/Public/ARSharedWorldPlayerController.h, строка 55 · function

```
bool AARSharedWorldPlayerController::IsReadyToReceive() const
```

AST · строки 55–55

```
55 Возвращает bIsReadyToReceive
```

<a id="sym-1183404"></a>

## AARSharedWorldPlayerController::Tick

Source/Runtime/AugmentedReality/Public/ARSharedWorldPlayerController.h, строка 58 · prototype

```
UE_API void AARSharedWorldPlayerController::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182925)

<a id="sym-1183405"></a>

## AARSharedWorldPlayerController::GetGameState

Source/Runtime/AugmentedReality/Public/ARSharedWorldPlayerController.h, строка 60 · prototype

```
UE_API AARSharedWorldGameState * AARSharedWorldPlayerController::GetGameState()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182923)

<a id="sym-1183406"></a>

## AARSharedWorldPlayerController::IsGameStateReady

Source/Runtime/AugmentedReality/Public/ARSharedWorldPlayerController.h, строка 61 · prototype

```
UE_API bool AARSharedWorldPlayerController::IsGameStateReady()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182924)

<a id="sym-1183407"></a>

## AARSkyLight::SetEnvironmentCaptureProbe

Source/Runtime/AugmentedReality/Public/ARSkyLight.h, строка 24 · prototype

```
UE_API void AARSkyLight::SetEnvironmentCaptureProbe(UAREnvironmentCaptureProbe * InCaptureProbe)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182936)

Комментарий исходника

```
Sets the environment capture probe that this sky light is driven by
```

<a id="sym-1183408"></a>

## AARSkyLight::Tick

Source/Runtime/AugmentedReality/Public/ARSkyLight.h, строка 27 · prototype

```
UE_API void AARSkyLight::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182935)

<a id="sym-1183409"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE(FARSystemOnSessionStarted)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FARSystemOnSessionStarted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1183410"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FARSystemOnAlignmentTransformUpdated,const FTransform &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FARSystemOnAlignmentTransformUpdated,const FTransform &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1183411"></a>

## FARSupportInterface::FARSupportInterface

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 31 · prototype

```
UE_API FARSupportInterface::FARSupportInterface(IARSystemSupport * InARImplementation,IXRTrackingSystem * InXRTrackingSystem)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182937)

<a id="sym-1183412"></a>

## FARSupportInterface::~FARSupportInterface

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 32 · prototype

```
UE_API FARSupportInterface::~FARSupportInterface()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182938)

<a id="sym-1183413"></a>

## FARSupportInterface::GetModularFeatureName

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 35 · function

```
FName FARSupportInterface::GetModularFeatureName()
```

AST · строки 35–39

```
37 Объявляет — static const FName ModularFeatureName = FName("ARSystem");
38 Возвращает ModularFeatureName
```

<a id="sym-1183414"></a>

## FARSupportInterface::InitializeARSystem

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 41 · prototype

```
UE_API void FARSupportInterface::InitializeARSystem()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182939)

<a id="sym-1183415"></a>

## FARSupportInterface::GetXRTrackingSystem

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 42 · prototype

```
UE_API IXRTrackingSystem * FARSupportInterface::GetXRTrackingSystem()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182940)

<a id="sym-1183416"></a>

## FARSupportInterface::StartARGameFrame

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 44 · prototype

```
UE_API bool FARSupportInterface::StartARGameFrame(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182944)

<a id="sym-1183417"></a>

## FARSupportInterface::GetAlignmentTransform

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 46 · prototype

```
UE_API const FTransform & FARSupportInterface::GetAlignmentTransform() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182941)

<a id="sym-1183418"></a>

## FARSupportInterface::GetSessionConfig

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 47 · prototype

```
UE_API const UARSessionConfig & FARSupportInterface::GetSessionConfig() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182942)

<a id="sym-1183419"></a>

## FARSupportInterface::AccessSessionConfig

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 48 · prototype

```
UE_API UARSessionConfig & FARSupportInterface::AccessSessionConfig()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182943)

<a id="sym-1183420"></a>

## FARSupportInterface::GetTrackingQuality

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 51 · prototype

```
UE_API EARTrackingQuality FARSupportInterface::GetTrackingQuality() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182945)

Комментарий исходника

```
\see UARBlueprintLibrary::GetTrackingQuality()
```

<a id="sym-1183421"></a>

## FARSupportInterface::GetTrackingQualityReason

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 53 · prototype

```
UE_API EARTrackingQualityReason FARSupportInterface::GetTrackingQualityReason() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182946)

Комментарий исходника

```
\see UARBlueprintLibrary::GetTrackingQualityReason()
```

<a id="sym-1183422"></a>

## FARSupportInterface::StartARSession

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 55 · prototype

```
UE_API void FARSupportInterface::StartARSession(UARSessionConfig * InSessionConfig)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182947)

Комментарий исходника

```
\see UARBlueprintLibrary::StartARSession()
```

<a id="sym-1183423"></a>

## FARSupportInterface::PauseARSession

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 57 · prototype

```
UE_API void FARSupportInterface::PauseARSession()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182948)

Комментарий исходника

```
\see UARBlueprintLibrary::PauseARSession()
```

<a id="sym-1183424"></a>

## FARSupportInterface::StopARSession

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 59 · prototype

```
UE_API void FARSupportInterface::StopARSession()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182949)

Комментарий исходника

```
\see UARBlueprintLibrary::StopARSession()
```

<a id="sym-1183425"></a>

## FARSupportInterface::GetARSessionStatus

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 61 · prototype

```
UE_API FARSessionStatus FARSupportInterface::GetARSessionStatus() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182950)

Комментарий исходника

```
\see UARBlueprintLibrary::GetARSessionStatus()
```

<a id="sym-1183426"></a>

## FARSupportInterface::IsSessionTypeSupported

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 63 · prototype

```
UE_API bool FARSupportInterface::IsSessionTypeSupported(EARSessionType SessionType) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182951)

Комментарий исходника

```
\see UARBlueprintLibrary::IsSessionTypeSupported()
```

<a id="sym-1183427"></a>

## FARSupportInterface::ToggleARCapture

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 66 · prototype

```
UE_API bool FARSupportInterface::ToggleARCapture(const bool bOnOff,const EARCaptureType CaptureType)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182952)

Комментарий исходника

```
\see UARBlueprintLibrary::ToggleARCapture()
```

<a id="sym-1183428"></a>

## FARSupportInterface::SetEnabledXRCamera

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 69 · prototype

```
UE_API void FARSupportInterface::SetEnabledXRCamera(bool bOnOff)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182953)

Комментарий исходника

```
\see UARBlueprintLibrary::ToggleARCapture()
```

<a id="sym-1183429"></a>

## FARSupportInterface::ResizeXRCamera

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 71 · prototype

```
UE_API FIntPoint FARSupportInterface::ResizeXRCamera(const FIntPoint & InSize)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182954)

Комментарий исходника

```
\see UARBlueprintLibrary::ToggleARCapture()
```

<a id="sym-1183430"></a>

## FARSupportInterface::SetAlignmentTransform

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 78 · prototype

```
UE_API void FARSupportInterface::SetAlignmentTransform(const FTransform & InAlignmentTransform)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182955)

Комментарий исходника

```
\see UARBlueprintLibrary::SetAlignmentTransform()
\see IARSystemSupport
To understand the various spaces involved in Augmented Reality system, \see IARSystemSupport.
```

<a id="sym-1183431"></a>

## FARSupportInterface::LineTraceTrackedObjects

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 81 · prototype

```
UE_API TArray<FARTraceResult> FARSupportInterface::LineTraceTrackedObjects(const FVector2D ScreenCoords,EARLineTraceChannels TraceChannels)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182956)

Комментарий исходника

```
\see UARBlueprintLibrary::LineTraceTrackedObjects()
```

<a id="sym-1183432"></a>

## FARSupportInterface::LineTraceTrackedObjects

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 83 · prototype

```
UE_API TArray<FARTraceResult> FARSupportInterface::LineTraceTrackedObjects(const FVector Start,const FVector End,EARLineTraceChannels TraceChannels)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182957)

Комментарий исходника

```
\see UARBlueprintLibrary::LineTraceTrackedObjects()
```

<a id="sym-1183433"></a>

## FARSupportInterface::GetAllTrackedGeometries

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 85 · prototype

```
UE_API TArray<UARTrackedGeometry * > FARSupportInterface::GetAllTrackedGeometries() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182958)

Комментарий исходника

```
\see UARBlueprintLibrary::GetAllTrackedGeometries()
```

<a id="sym-1183434"></a>

## FARSupportInterface::GetAllPins

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 87 · prototype

```
UE_API TArray<UARPin * > FARSupportInterface::GetAllPins() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182959)

Комментарий исходника

```
\see UARBlueprintLibrary::GetAllPins()
```

<a id="sym-1183435"></a>

## FARSupportInterface::IsEnvironmentCaptureSupported

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 89 · prototype

```
UE_API bool FARSupportInterface::IsEnvironmentCaptureSupported() const
```

Комментарий исходника

```
\see UARBlueprintLibrary::IsEnvironmentCaptureSupported()
```

<a id="sym-1183436"></a>

## FARSupportInterface::AddManualEnvironmentCaptureProbe

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 91 · prototype

```
UE_API bool FARSupportInterface::AddManualEnvironmentCaptureProbe(FVector Location,FVector Extent)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182960)

Комментарий исходника

```
\see UARBlueprintLibrary::AddEnvironmentCaptureProbe()
```

<a id="sym-1183437"></a>

## FARSupportInterface::GetCandidateObject

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 93 · prototype

```
UE_API TSharedPtr<FARGetCandidateObjectAsyncTask,ESPMode::ThreadSafe> FARSupportInterface::GetCandidateObject(FVector Location,FVector Extent) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182961)

Комментарий исходника

```
Creates an async task that will perform the work in the background
```

<a id="sym-1183438"></a>

## FARSupportInterface::SaveWorld

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 95 · prototype

```
UE_API TSharedPtr<FARSaveWorldAsyncTask,ESPMode::ThreadSafe> FARSupportInterface::SaveWorld() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182962)

Комментарий исходника

```
Creates an async task that will perform the work in the background
```

<a id="sym-1183439"></a>

## FARSupportInterface::GetWorldMappingStatus

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 97 · prototype

```
UE_API EARWorldMappingState FARSupportInterface::GetWorldMappingStatus() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182963)

Комментарий исходника

```
@return the current mapping status
```

<a id="sym-1183440"></a>

## FARSupportInterface::GetCurrentLightEstimate

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 100 · prototype

```
UE_API UARLightEstimate * FARSupportInterface::GetCurrentLightEstimate() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182964)

Комментарий исходника

```
\see UARBlueprintLibrary::GetCurrentLightEstimate()
```

<a id="sym-1183441"></a>

## FARSupportInterface::PinComponent

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 103 · prototype

```
UE_API UARPin * FARSupportInterface::PinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry=nullptr,const FName DebugName=NAME_None)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182965)

Комментарий исходника

```
\see UARBlueprintLibrary::PinComponent()
```

<a id="sym-1183442"></a>

## FARSupportInterface::PinComponent

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 105 · prototype

```
UE_API UARPin * FARSupportInterface::PinComponent(USceneComponent * ComponentToPin,const FARTraceResult & HitResult,const FName DebugName=NAME_None)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182966)

Комментарий исходника

```
\see UARBlueprintLibrary::PinComponentToTraceResult()
```

<a id="sym-1183443"></a>

## FARSupportInterface::RemovePin

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 107 · prototype

```
UE_API void FARSupportInterface::RemovePin(UARPin * PinToRemove)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182967)

Комментарий исходника

```
\see UARBlueprintLibrary::RemovePin()
```

<a id="sym-1183444"></a>

## FARSupportInterface::TryGetOrCreatePinForNativeResource

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 108 · prototype

```
UE_API bool FARSupportInterface::TryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InAnchorName,UARPin * & OutAnchor)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182968)

<a id="sym-1183445"></a>

## FARSupportInterface::GetSupportedVideoFormats

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 111 · prototype

```
UE_API TArray<FARVideoFormat> FARSupportInterface::GetSupportedVideoFormats(EARSessionType SessionType=EARSessionType::World) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182969)

Комментарий исходника

```
\see UARBlueprintLibrary::GetSupportedVideoFormats()
```

<a id="sym-1183446"></a>

## FARSupportInterface::GetPointCloud

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 114 · prototype

```
UE_API TArray<FVector> FARSupportInterface::GetPointCloud() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182970)

Комментарий исходника

```
@return the current point cloud data for the ar scene
```

<a id="sym-1183447"></a>

## FARSupportInterface::AddRuntimeCandidateImage

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 117 · prototype

```
UE_API UARCandidateImage * FARSupportInterface::AddRuntimeCandidateImage(UARSessionConfig * SessionConfig,UTexture2D * CandidateTexture,FString FriendlyName,float PhysicalWidth)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182971)

Комментарий исходника

```
\see UARBlueprintLibrary::AddRuntimeCandidateImage()
```

<a id="sym-1183448"></a>

## FARSupportInterface::GetARSessionRawPointer

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 119 · prototype

```
UE_API void * FARSupportInterface::GetARSessionRawPointer()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182972)

<a id="sym-1183449"></a>

## FARSupportInterface::GetGameThreadARFrameRawPointer

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 120 · prototype

```
UE_API void * FARSupportInterface::GetGameThreadARFrameRawPointer()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182973)

<a id="sym-1183450"></a>

## FARSupportInterface::IsSessionTrackingFeatureSupported

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 123 · prototype

```
UE_API bool FARSupportInterface::IsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182982)

Комментарий исходника

```
\see UARBlueprintLibrary::IsSessionTrackingFeatureSupported()
```

<a id="sym-1183451"></a>

## FARSupportInterface::GetTracked2DPose

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 126 · prototype

```
UE_API TArray<FARPose2D> FARSupportInterface::GetTracked2DPose() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182983)

Комментарий исходника

```
\see UARBlueprintLibrary::GetTracked2DPose()
```

<a id="sym-1183452"></a>

## FARSupportInterface::IsSceneReconstructionSupported

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 129 · prototype

```
UE_API bool FARSupportInterface::IsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182984)

Комментарий исходника

```
\see UARBlueprintLibrary::IsSceneReconstructionSupported()
```

<a id="sym-1183453"></a>

## FARSupportInterface::AddTrackedPointWithName

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 132 · prototype

```
UE_API bool FARSupportInterface::AddTrackedPointWithName(const FTransform & WorldTransform,const FString & PointName,bool bDeletePointsWithSameName)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182985)

Комментарий исходника

```
\see UARBlueprintLibrary::AddTrackedPointWithName()
```

<a id="sym-1183454"></a>

## FARSupportInterface::GetNumberOfTrackedFacesSupported

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 135 · prototype

```
UE_API int32 FARSupportInterface::GetNumberOfTrackedFacesSupported() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182986)

Комментарий исходника

```
\see UARBlueprintLibrary::GetNumberOfTrackedFacesSupported()
```

<a id="sym-1183455"></a>

## FARSupportInterface::GetARTexture

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 138 · prototype

```
UE_API UARTexture * FARSupportInterface::GetARTexture(EARTextureType TextureType) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182987)

Комментарий исходника

```
\see UARBlueprintLibrary::GetARTexture()
```

<a id="sym-1183456"></a>

## FARSupportInterface::GetCameraIntrinsics

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 141 · prototype

```
UE_API bool FARSupportInterface::GetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182988)

Комментарий исходника

```
\see UARBlueprintLibrary::GetCameraIntrinsics()
```

<a id="sym-1183457"></a>

## FARSupportInterface::IsARAvailable

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 144 · prototype

```
UE_API bool FARSupportInterface::IsARAvailable() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182989)

Комментарий исходника

```
\see UARBlueprintLibrary::IsARSupported()
```

<a id="sym-1183458"></a>

## FARSupportInterface::AddReferencedObjects

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 147 · prototype

```
UE_API void FARSupportInterface::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182974)

Комментарий исходника

```
~ FGCObject
```

<a id="sym-1183459"></a>

## FARSupportInterface::GetReferencerName

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 148 · function

```
FString FARSupportInterface::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FARSupportInterface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает TEXT("FARSupportInterface")
```

<a id="sym-1183460"></a>

## FARSupportInterface::DECLARE_AR_SI_DELEGATE_FUNCS

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 156 · prototype

```
OnTrackableAdded FARSupportInterface::DECLARE_AR_SI_DELEGATE_FUNCS(OnTrackableUpdated)
```

[Одноимённые определения макроса](macros.md#macro-232)

<a id="sym-1183461"></a>

## FARSupportInterface::IsLocalPinSaveSupported

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 162 · prototype

```
UE_API bool FARSupportInterface::IsLocalPinSaveSupported() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182976)

<a id="sym-1183462"></a>

## FARSupportInterface::ArePinsReadyToLoad

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 163 · prototype

```
UE_API bool FARSupportInterface::ArePinsReadyToLoad()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182977)

<a id="sym-1183463"></a>

## FARSupportInterface::LoadARPins

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 164 · prototype

```
UE_API void FARSupportInterface::LoadARPins(TMap<FName,UARPin * > & LoadedPins)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182978)

<a id="sym-1183464"></a>

## FARSupportInterface::SaveARPin

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 165 · prototype

```
UE_API bool FARSupportInterface::SaveARPin(FName InName,UARPin * InPin)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182979)

<a id="sym-1183465"></a>

## FARSupportInterface::RemoveSavedARPin

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 166 · prototype

```
UE_API void FARSupportInterface::RemoveSavedARPin(FName InName)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182980)

<a id="sym-1183466"></a>

## FARSupportInterface::RemoveAllSavedARPins

Source/Runtime/AugmentedReality/Public/ARSupportInterface.h, строка 167 · prototype

```
UE_API void FARSupportInterface::RemoveAllSavedARPins()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182981)

<a id="sym-1183467"></a>

## IARSystemSupport::OnARSystemInitialized

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 81 · function

```
void IARSystemSupport::OnARSystemInitialized()
```

Границы Ctags · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1183468"></a>

## IARSystemSupport::OnStartARGameFrame

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 83 · function

```
bool IARSystemSupport::OnStartARGameFrame(FWorldContext & WorldContext)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-1183469"></a>

## IARSystemSupport::OnGetTrackingQuality

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 86 · prototype

```
EARTrackingQuality IARSystemSupport::OnGetTrackingQuality() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183470"></a>

## IARSystemSupport::OnGetTrackingQualityReason

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 89 · prototype

```
EARTrackingQualityReason IARSystemSupport::OnGetTrackingQualityReason() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183471"></a>

## IARSystemSupport::OnStartARSession

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 98 · prototype

```
void IARSystemSupport::OnStartARSession(UARSessionConfig * SessionConfig)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183472"></a>

## IARSystemSupport::OnPauseARSession

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 101 · prototype

```
void IARSystemSupport::OnPauseARSession()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183473"></a>

## IARSystemSupport::OnStopARSession

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 104 · prototype

```
void IARSystemSupport::OnStopARSession()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183474"></a>

## IARSystemSupport::OnGetARSessionStatus

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 107 · prototype

```
FARSessionStatus IARSystemSupport::OnGetARSessionStatus() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183475"></a>

## IARSystemSupport::IsARAvailable

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 110 · prototype

```
bool IARSystemSupport::IsARAvailable() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183476"></a>

## IARSystemSupport::OnSetAlignmentTransform

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 118 · prototype

```
void IARSystemSupport::OnSetAlignmentTransform(const FTransform & InAlignmentTransform)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183477"></a>

## IARSystemSupport::OnLineTraceTrackedObjects

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 126 · prototype

```
TArray<FARTraceResult> IARSystemSupport::OnLineTraceTrackedObjects(const FVector2D ScreenCoord,EARLineTraceChannels TraceChannels)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183478"></a>

## IARSystemSupport::OnLineTraceTrackedObjects

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 127 · prototype

```
TArray<FARTraceResult> IARSystemSupport::OnLineTraceTrackedObjects(const FVector Start,const FVector End,EARLineTraceChannels TraceChannels)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183479"></a>

## IARSystemSupport::OnGetAllTrackedGeometries

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 130 · prototype

```
TArray<UARTrackedGeometry * > IARSystemSupport::OnGetAllTrackedGeometries() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183480"></a>

## IARSystemSupport::OnGetAllPins

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 133 · prototype

```
TArray<UARPin * > IARSystemSupport::OnGetAllPins() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183481"></a>

## IARSystemSupport::OnIsTrackingTypeSupported

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 136 · prototype

```
bool IARSystemSupport::OnIsTrackingTypeSupported(EARSessionType SessionType) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183482"></a>

## IARSystemSupport::OnToggleARCapture

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 138 · function

```
bool IARSystemSupport::OnToggleARCapture(const bool bOnOff,const EARCaptureType CaptureType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-1183483"></a>

## IARSystemSupport::OnSetEnabledXRCamera

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 140 · function

```
void IARSystemSupport::OnSetEnabledXRCamera(bool bOnOff)
```

Границы Ctags · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1183484"></a>

## IARSystemSupport::OnResizeXRCamera

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 141 · function

```
FIntPoint IARSystemSupport::OnResizeXRCamera(const FIntPoint & InSize)
```

Возвращает результат FIntPoint с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает FIntPoint(0, 0)
```

<a id="sym-1183485"></a>

## IARSystemSupport::OnGetCurrentLightEstimate

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 144 · prototype

```
UARLightEstimate * IARSystemSupport::OnGetCurrentLightEstimate() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183486"></a>

## IARSystemSupport::FindARPinByComponent

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 149 · prototype

```
UARPin * IARSystemSupport::FindARPinByComponent(const USceneComponent * Component) const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183487"></a>

## IARSystemSupport::OnPinComponent

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 157 · prototype

```
UARPin * IARSystemSupport::OnPinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry=nullptr,const FName DebugName=NAME_None)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183488"></a>

## IARSystemSupport::OnPinComponentToARPin

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 166 · prototype

```
bool IARSystemSupport::OnPinComponentToARPin(USceneComponent * ComponentToPin,UARPin * Pin)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183489"></a>

## IARSystemSupport::OnRemovePin

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 172 · prototype

```
void IARSystemSupport::OnRemovePin(UARPin * PinToRemove)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183490"></a>

## IARSystemSupport::OnTryGetOrCreatePinForNativeResource

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 179 · function

```
bool IARSystemSupport::OnTryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InPinName,UARPin * & OutPin)
```

AST · строки 179–179

```
179 Записывает в OutPin значение nullptr
179 Возвращает false
```

<a id="sym-1183491"></a>

## IARSystemSupport::OnAddManualEnvironmentCaptureProbe

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 182 · prototype

```
bool IARSystemSupport::OnAddManualEnvironmentCaptureProbe(FVector Location,FVector Extent)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183492"></a>

## IARSystemSupport::OnGetCandidateObject

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 185 · prototype

```
TSharedPtr<FARGetCandidateObjectAsyncTask,ESPMode::ThreadSafe> IARSystemSupport::OnGetCandidateObject(FVector Location,FVector Extent) const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183493"></a>

## IARSystemSupport::OnSaveWorld

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 188 · prototype

```
TSharedPtr<FARSaveWorldAsyncTask,ESPMode::ThreadSafe> IARSystemSupport::OnSaveWorld() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183494"></a>

## IARSystemSupport::OnGetWorldMappingStatus

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 191 · prototype

```
EARWorldMappingState IARSystemSupport::OnGetWorldMappingStatus() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183495"></a>

## IARSystemSupport::OnGetSupportedVideoFormats

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 194 · prototype

```
TArray<FARVideoFormat> IARSystemSupport::OnGetSupportedVideoFormats(EARSessionType SessionType) const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183496"></a>

## IARSystemSupport::OnGetPointCloud

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 197 · prototype

```
TArray<FVector> IARSystemSupport::OnGetPointCloud() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183497"></a>

## IARSystemSupport::OnAddRuntimeCandidateImage

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 200 · prototype

```
bool IARSystemSupport::OnAddRuntimeCandidateImage(UARSessionConfig * SessionConfig,UTexture2D * CandidateTexture,FString FriendlyName,float PhysicalWidth)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183498"></a>

## IARSystemSupport::GetARSessionRawPointer

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 202 · prototype

```
void * IARSystemSupport::GetARSessionRawPointer()
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183499"></a>

## IARSystemSupport::GetGameThreadARFrameRawPointer

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 203 · prototype

```
void * IARSystemSupport::GetGameThreadARFrameRawPointer()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183500"></a>

## IARSystemSupport::OnIsSessionTrackingFeatureSupported

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 206 · function

```
bool IARSystemSupport::OnIsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 206–206

```
206 Возвращает false
```

<a id="sym-1183501"></a>

## IARSystemSupport::OnGetTracked2DPose

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 209 · function

```
TArray<FARPose2D> IARSystemSupport::OnGetTracked2DPose() const
```

AST · строки 209–209

```
209 Возвращает {}
```

<a id="sym-1183502"></a>

## IARSystemSupport::OnIsSceneReconstructionSupported

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 212 · function

```
bool IARSystemSupport::OnIsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–212

```
212 Возвращает false
```

<a id="sym-1183503"></a>

## IARSystemSupport::OnAddTrackedPointWithName

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 214 · function

```
bool IARSystemSupport::OnAddTrackedPointWithName(const FTransform & WorldTransform,const FString & PointName,bool bDeletePointsWithSameName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–214

```
214 Возвращает false
```

<a id="sym-1183504"></a>

## IARSystemSupport::OnGetNumberOfTrackedFacesSupported

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 217 · function

```
int32 IARSystemSupport::OnGetNumberOfTrackedFacesSupported() const
```

AST · строки 217–217

```
217 Возвращает 1
```

<a id="sym-1183505"></a>

## IARSystemSupport::OnGetARTexture

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 220 · function

```
UARTexture * IARSystemSupport::OnGetARTexture(EARTextureType TextureType) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 220–220

```
220 Возвращает nullptr
```

<a id="sym-1183506"></a>

## IARSystemSupport::~IARSystemSupport

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 222 · prototype

```
IARSystemSupport::~IARSystemSupport()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1183507"></a>

## IARSystemSupport::DEFINE_AR_DELEGATE_ONE_PARAM

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 229 · prototype

```
IARSystemSupport::DEFINE_AR_DELEGATE_ONE_PARAM(OnTrackableAdded,UARTrackedGeometry *)
```

[Одноимённые определения макроса](macros.md#macro-391)

Комментарий исходника

```
Delegate called when an ar item is added to the scene

@param Added the item that was added
```

<a id="sym-1183508"></a>

## IARSystemSupport::DEFINE_AR_DELEGATE_ONE_PARAM

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 236 · prototype

```
IARSystemSupport::DEFINE_AR_DELEGATE_ONE_PARAM(OnTrackableUpdated,UARTrackedGeometry *)
```

[Одноимённые определения макроса](macros.md#macro-391)

Комментарий исходника

```
Delegate called when an ar item is updated

@param Updated the item that was updated
```

<a id="sym-1183509"></a>

## IARSystemSupport::DEFINE_AR_DELEGATE_ONE_PARAM

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 243 · prototype

```
IARSystemSupport::DEFINE_AR_DELEGATE_ONE_PARAM(OnTrackableRemoved,UARTrackedGeometry *)
```

[Одноимённые определения макроса](macros.md#macro-391)

Комментарий исходника

```
Delegate called when an ar item is removed from the scene

@param Removed the item that was removed
```

<a id="sym-1183510"></a>

## IARSystemSupport::IsLocalPinSaveSupported

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 249 · function

```
bool IARSystemSupport::IsLocalPinSaveSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 249–252

```
251 Возвращает false
```

<a id="sym-1183511"></a>

## IARSystemSupport::ArePinsReadyToLoad

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 254 · function

```
bool IARSystemSupport::ArePinsReadyToLoad()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 254–258

```
257 Возвращает false
```

<a id="sym-1183512"></a>

## IARSystemSupport::LoadARPins

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 260 · function

```
void IARSystemSupport::LoadARPins(TMap<FName,UARPin * > & LoadedPins)
```

AST · строки 260–263

```
261 Пустое тело функции.
```

<a id="sym-1183513"></a>

## IARSystemSupport::SaveARPin

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 264 · function

```
bool IARSystemSupport::SaveARPin(FName InName,UARPin * InPin)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 264–268

```
267 Возвращает false
```

<a id="sym-1183514"></a>

## IARSystemSupport::RemoveSavedARPin

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 269 · function

```
void IARSystemSupport::RemoveSavedARPin(FName InName)
```

AST · строки 269–272

```
270 Пустое тело функции.
```

<a id="sym-1183515"></a>

## IARSystemSupport::RemoveAllSavedARPins

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 273 · function

```
void IARSystemSupport::RemoveAllSavedARPins()
```

AST · строки 273–276

```
274 Пустое тело функции.
```

<a id="sym-1183516"></a>

## IARSystemSupport::OnGetCameraIntrinsics

Source/Runtime/AugmentedReality/Public/ARSystem.h, строка 278 · function

```
bool IARSystemSupport::OnGetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 278–278

```
278 Возвращает false
```

<a id="sym-1183517"></a>

## FARSystemSupportBase::OnPinComponentToARPin

Source/Runtime/AugmentedReality/Public/ARSystemSupportBase.h, строка 14 · prototype

```
UE_API bool FARSystemSupportBase::OnPinComponentToARPin(USceneComponent * ComponentToPin,UARPin * Pin)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182990)

<a id="sym-1183518"></a>

## UARTexture::CreateARTexture

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 39 · function

```
T * UARTexture::CreateARTexture(EARTextureType InTextureType)
```

AST · строки 39–45

```
41 Объявляет — auto NewTexture = NewObject<T>();
42 Записывает в NewTexture->TextureType значение InTextureType
43 Вызывает check(NewTexture->TextureType != EARTextureType::Unknown)
44 Возвращает NewTexture
```

<a id="sym-1183519"></a>

## UARTexture::GetSurfaceWidth

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 48 · function

```
float UARTexture::GetSurfaceWidth() const
```

AST · строки 48–48

```
48 Возвращает Size.X
```

<a id="sym-1183520"></a>

## UARTexture::GetSurfaceHeight

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 49 · function

```
float UARTexture::GetSurfaceHeight() const
```

AST · строки 49–49

```
49 Возвращает Size.Y
```

<a id="sym-1183521"></a>

## UARTexture::GetSurfaceDepth

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 50 · function

```
float UARTexture::GetSurfaceDepth() const
```

AST · строки 50–50

```
50 Возвращает 0
```

<a id="sym-1183522"></a>

## UARTexture::GetSurfaceArraySize

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 51 · function

```
uint32 UARTexture::GetSurfaceArraySize() const
```

AST · строки 51–51

```
51 Возвращает 0
```

<a id="sym-1183523"></a>

## UARTexture::GetExternalTextureGuid

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 52 · function

```
FGuid UARTexture::GetExternalTextureGuid() const
```

AST · строки 52–52

```
52 Возвращает ExternalTextureGuid
```

<a id="sym-1183524"></a>

## UARTexture::GetTextureClass

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 53 · function

```
ETextureClass UARTexture::GetTextureClass() const
```

AST · строки 53–53

```
53 Возвращает ETextureClass::Other2DNoSource
```

<a id="sym-1183525"></a>

## UAREnvironmentCaptureProbeTexture::GetSurfaceWidth

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 134 · function

```
float UAREnvironmentCaptureProbeTexture::GetSurfaceWidth() const
```

AST · строки 134–134

```
134 Возвращает Size.X
```

<a id="sym-1183526"></a>

## UAREnvironmentCaptureProbeTexture::GetSurfaceHeight

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 135 · function

```
float UAREnvironmentCaptureProbeTexture::GetSurfaceHeight() const
```

AST · строки 135–135

```
135 Возвращает Size.Y
```

<a id="sym-1183527"></a>

## UAREnvironmentCaptureProbeTexture::GetSurfaceDepth

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 136 · function

```
float UAREnvironmentCaptureProbeTexture::GetSurfaceDepth() const
```

AST · строки 136–136

```
136 Возвращает 0
```

<a id="sym-1183528"></a>

## UAREnvironmentCaptureProbeTexture::GetSurfaceArraySize

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 137 · function

```
uint32 UAREnvironmentCaptureProbeTexture::GetSurfaceArraySize() const
```

AST · строки 137–137

```
137 Возвращает 6
```

<a id="sym-1183529"></a>

## UAREnvironmentCaptureProbeTexture::GetExternalTextureGuid

Source/Runtime/AugmentedReality/Public/ARTextures.h, строка 138 · function

```
FGuid UAREnvironmentCaptureProbeTexture::GetExternalTextureGuid() const
```

AST · строки 138–138

```
138 Возвращает ExternalTextureGuid
```

<a id="sym-1183530"></a>

## FARTraceResult::FARTraceResult

Source/Runtime/AugmentedReality/Public/ARTraceResult.h, строка 20 · prototype

```
UE_API FARTraceResult::FARTraceResult()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182995)

<a id="sym-1183531"></a>

## FARTraceResult::FARTraceResult

Source/Runtime/AugmentedReality/Public/ARTraceResult.h, строка 22 · prototype

```
UE_API FARTraceResult::FARTraceResult(const TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> & InARSystem,float InDistanceFromCamera,EARLineTraceChannels InTraceChannel,const FTransform & InLocalToTrackingTransform,UARTrackedGeometry * InTrackedGeometry)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182996)

<a id="sym-1183532"></a>

## FARTraceResult::GetDistanceFromCamera

Source/Runtime/AugmentedReality/Public/ARTraceResult.h, строка 24 · prototype

```
UE_API float FARTraceResult::GetDistanceFromCamera() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182997)

<a id="sym-1183533"></a>

## FARTraceResult::SetLocalToWorldTransform

Source/Runtime/AugmentedReality/Public/ARTraceResult.h, строка 26 · prototype

```
UE_API void FARTraceResult::SetLocalToWorldTransform(const FTransform & LocalToWorldTransform)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182998)

<a id="sym-1183534"></a>

## FARTraceResult::GetLocalToTrackingTransform

Source/Runtime/AugmentedReality/Public/ARTraceResult.h, строка 28 · prototype

```
UE_API FTransform FARTraceResult::GetLocalToTrackingTransform() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182999)

<a id="sym-1183535"></a>

## FARTraceResult::GetLocalToWorldTransform

Source/Runtime/AugmentedReality/Public/ARTraceResult.h, строка 30 · prototype

```
UE_API FTransform FARTraceResult::GetLocalToWorldTransform() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1183000)

<a id="sym-1183536"></a>

## FARTraceResult::GetLocalTransform

Source/Runtime/AugmentedReality/Public/ARTraceResult.h, строка 32 · prototype

```
UE_API FTransform FARTraceResult::GetLocalTransform() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183001)

<a id="sym-1183537"></a>

## FARTraceResult::GetTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARTraceResult.h, строка 34 · prototype

```
UE_API UARTrackedGeometry * FARTraceResult::GetTrackedGeometry() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183002)

<a id="sym-1183538"></a>

## FARTraceResult::GetTraceChannel

Source/Runtime/AugmentedReality/Public/ARTraceResult.h, строка 36 · prototype

```
UE_API EARLineTraceChannels FARTraceResult::GetTraceChannel() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183003)

<a id="sym-1183539"></a>

## FARTraceResult::FARTraceResultComparer::operator ()

Source/Runtime/AugmentedReality/Public/ARTraceResult.h, строка 40 · function

```
bool FARTraceResult::FARTraceResultComparer::operator ()(const FARTraceResult & A,const FARTraceResult & B) const
```

AST · строки 40–43

```
42 Возвращает A.GetDistanceFromCamera() < B.GetDistanceFromCamera()
```

<a id="sym-1183540"></a>

## UARTrackedGeometry::UARTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 21 · prototype

```
UE_API UARTrackedGeometry::UARTrackedGeometry()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183004)

<a id="sym-1183541"></a>

## UARTrackedGeometry::InitializeNativeResource

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 23 · prototype

```
UE_API void UARTrackedGeometry::InitializeNativeResource(IARRef * InNativeResource)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183005)

<a id="sym-1183542"></a>

## UARTrackedGeometry::DebugDraw

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 25 · prototype

```
UE_API void UARTrackedGeometry::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183006)

<a id="sym-1183543"></a>

## UARTrackedGeometry::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 27 · prototype

```
UE_API void UARTrackedGeometry::GetNetworkPayload(FARMeshUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183007)

<a id="sym-1183544"></a>

## UARTrackedGeometry::UpdateTrackedGeometryNoMove

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 29 · prototype

```
UE_API void UARTrackedGeometry::UpdateTrackedGeometryNoMove(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183021)

<a id="sym-1183545"></a>

## UARTrackedGeometry::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 30 · prototype

```
UE_API void UARTrackedGeometry::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183022)

<a id="sym-1183546"></a>

## UARTrackedGeometry::UpdateTrackingState

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 32 · prototype

```
UE_API void UARTrackedGeometry::UpdateTrackingState(EARTrackingState NewTrackingState)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183023)

<a id="sym-1183547"></a>

## UARTrackedGeometry::UpdateAlignmentTransform

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 34 · prototype

```
UE_API void UARTrackedGeometry::UpdateAlignmentTransform(const FTransform & NewAlignmentTransform)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183024)

<a id="sym-1183548"></a>

## UARTrackedGeometry::SetDebugName

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 36 · prototype

```
UE_API void UARTrackedGeometry::SetDebugName(FName InDebugName)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183025)

<a id="sym-1183549"></a>

## UARTrackedGeometry::SetName

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 38 · prototype

```
UE_API void UARTrackedGeometry::SetName(const FString & InName)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183019)

<a id="sym-1183550"></a>

## UARTrackedGeometry::GetNativeResource

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 40 · prototype

```
UE_API IARRef * UARTrackedGeometry::GetNativeResource()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183026)

<a id="sym-1183551"></a>

## UARTrackedGeometry::GetLocalToWorldTransform

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 43 · prototype

```
UE_API FTransform UARTrackedGeometry::GetLocalToWorldTransform() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183015)

<a id="sym-1183552"></a>

## UARTrackedGeometry::GetLocalToTrackingTransform

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 46 · prototype

```
UE_API FTransform UARTrackedGeometry::GetLocalToTrackingTransform() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183010)

<a id="sym-1183553"></a>

## UARTrackedGeometry::GetLocalToTrackingTransform_NoAlignment

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 48 · prototype

```
UE_API FTransform UARTrackedGeometry::GetLocalToTrackingTransform_NoAlignment() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183011)

<a id="sym-1183554"></a>

## UARTrackedGeometry::GetTrackingState

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 51 · prototype

```
UE_API EARTrackingState UARTrackedGeometry::GetTrackingState() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183012)

<a id="sym-1183555"></a>

## UARTrackedGeometry::SetTrackingState

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 52 · prototype

```
UE_API void UARTrackedGeometry::SetTrackingState(EARTrackingState NewState)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183014)

<a id="sym-1183556"></a>

## UARTrackedGeometry::IsTracked

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 55 · prototype

```
UE_API bool UARTrackedGeometry::IsTracked() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183013)

<a id="sym-1183557"></a>

## UARTrackedGeometry::GetDebugName

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 58 · prototype

```
UE_API FName UARTrackedGeometry::GetDebugName() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183017)

<a id="sym-1183558"></a>

## UARTrackedGeometry::GetName

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 61 · prototype

```
UE_API const FString & UARTrackedGeometry::GetName() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183018)

<a id="sym-1183559"></a>

## UARTrackedGeometry::GetLastUpdateFrameNumber

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 64 · prototype

```
UE_API int32 UARTrackedGeometry::GetLastUpdateFrameNumber() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183016)

<a id="sym-1183560"></a>

## UARTrackedGeometry::GetLastUpdateTimestamp

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 67 · prototype

```
UE_API float UARTrackedGeometry::GetLastUpdateTimestamp() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183020)

<a id="sym-1183561"></a>

## UARTrackedGeometry::SetLastUpdateTimestamp

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 68 · function

```
void UARTrackedGeometry::SetLastUpdateTimestamp(double InTimestamp)
```

Выполняет присваивание LastUpdateTimestamp из InTimestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в LastUpdateTimestamp значение InTimestamp
```

<a id="sym-1183562"></a>

## UARTrackedGeometry::GetUnderlyingMesh

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 71 · prototype

```
UE_API UMRMeshComponent * UARTrackedGeometry::GetUnderlyingMesh()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183027)

<a id="sym-1183563"></a>

## UARTrackedGeometry::SetUnderlyingMesh

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 72 · prototype

```
UE_API void UARTrackedGeometry::SetUnderlyingMesh(UMRMeshComponent * InMRMeshComponent)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183028)

<a id="sym-1183564"></a>

## UARTrackedGeometry::GetObjectClassification

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 78 · function

```
EARObjectClassification UARTrackedGeometry::GetObjectClassification() const
```

AST · строки 78–78

```
78 Возвращает ObjectClassification
```

<a id="sym-1183565"></a>

## UARTrackedGeometry::SetObjectClassification

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 79 · function

```
void UARTrackedGeometry::SetObjectClassification(EARObjectClassification InClassification)
```

Выполняет присваивание ObjectClassification из InClassification. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в ObjectClassification значение InClassification
```

<a id="sym-1183566"></a>

## UARTrackedGeometry::HasSpatialMeshUsageFlag

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 82 · function

```
bool UARTrackedGeometry::HasSpatialMeshUsageFlag(const EARSpatialMeshUsageFlags InFlag) const
```

AST · строки 82–82

```
82 Возвращает ((int32)SpatialMeshUsageFlags & (int32)InFlag) != 0
```

<a id="sym-1183567"></a>

## UARTrackedGeometry::SetSpatialMeshUsageFlags

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 83 · function

```
void UARTrackedGeometry::SetSpatialMeshUsageFlags(const EARSpatialMeshUsageFlags InFlags)
```

Выполняет присваивание SpatialMeshUsageFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в SpatialMeshUsageFlags значение InFlags
```

<a id="sym-1183568"></a>

## UARTrackedGeometry::GetARSystem

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 86 · prototype

```
UE_API TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> UARTrackedGeometry::GetARSystem() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183008)

<a id="sym-1183569"></a>

## UARTrackedGeometry::UpdateSessionPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 87 · prototype

```
UE_API void UARTrackedGeometry::UpdateSessionPayload(FARSessionPayload & Payload) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183009)

<a id="sym-1183570"></a>

## UARPlaneGeometry::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 138 · prototype

```
UE_API void UARPlaneGeometry::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,const FVector InCenter,const FVector InExtent)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183029)

<a id="sym-1183571"></a>

## UARPlaneGeometry::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 140 · prototype

```
UE_API void UARPlaneGeometry::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,const FVector InCenter,const FVector InExtent,const TArray<FVector> & InBoundingPoly,UARPlaneGeometry * InSubsumedBy)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183030)

<a id="sym-1183572"></a>

## UARPlaneGeometry::DebugDraw

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 142 · prototype

```
UE_API void UARPlaneGeometry::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183031)

<a id="sym-1183573"></a>

## UARPlaneGeometry::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 144 · prototype

```
UE_API void UARPlaneGeometry::GetNetworkPayload(FARPlaneUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183032)

<a id="sym-1183574"></a>

## UARPlaneGeometry::GetCenter

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 148 · function

```
FVector UARPlaneGeometry::GetCenter() const
```

AST · строки 148–148

```
148 Возвращает Center
```

<a id="sym-1183575"></a>

## UARPlaneGeometry::GetExtent

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 151 · function

```
FVector UARPlaneGeometry::GetExtent() const
```

AST · строки 151–151

```
151 Возвращает Extent
```

<a id="sym-1183576"></a>

## UARPlaneGeometry::GetBoundaryPolygonInLocalSpace

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 154 · function

```
TArray<FVector> UARPlaneGeometry::GetBoundaryPolygonInLocalSpace() const
```

AST · строки 154–154

```
154 Возвращает BoundaryPolygon
```

<a id="sym-1183577"></a>

## UARPlaneGeometry::GetSubsumedBy

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 157 · function

```
UARPlaneGeometry * UARPlaneGeometry::GetSubsumedBy() const
```

AST · строки 157–157

```
157 Возвращает SubsumedBy
```

<a id="sym-1183578"></a>

## UARPlaneGeometry::GetOrientation

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 160 · function

```
EARPlaneOrientation UARPlaneGeometry::GetOrientation() const
```

AST · строки 160–160

```
160 Возвращает Orientation
```

<a id="sym-1183579"></a>

## UARPlaneGeometry::SetOrientation

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 161 · function

```
void UARPlaneGeometry::SetOrientation(EARPlaneOrientation InOrientation)
```

Выполняет присваивание Orientation из InOrientation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в Orientation значение InOrientation
```

<a id="sym-1183580"></a>

## UARTrackedPoint::DebugDraw

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 187 · prototype

```
UE_API void UARTrackedPoint::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183040)

<a id="sym-1183581"></a>

## UARTrackedPoint::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 189 · prototype

```
UE_API void UARTrackedPoint::GetNetworkPayload(FARPointUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183041)

<a id="sym-1183582"></a>

## UARTrackedPoint::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 191 · prototype

```
UE_API void UARTrackedPoint::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183042)

<a id="sym-1183583"></a>

## UARTrackedImage::DebugDraw

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 200 · prototype

```
UE_API void UARTrackedImage::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183033)

<a id="sym-1183584"></a>

## UARTrackedImage::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 202 · prototype

```
UE_API void UARTrackedImage::GetNetworkPayload(FARImageUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183034)

<a id="sym-1183585"></a>

## UARTrackedImage::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 204 · prototype

```
UE_API void UARTrackedImage::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FVector2D InEstimatedSize,UARCandidateImage * InDetectedImage)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183035)

<a id="sym-1183586"></a>

## UARTrackedImage::GetDetectedImage

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 208 · function

```
UARCandidateImage * UARTrackedImage::GetDetectedImage() const
```

AST · строки 208–208

```
208 Возвращает DetectedImage
```

<a id="sym-1183587"></a>

## UARTrackedImage::GetEstimateSize

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 220 · prototype

```
UE_API FVector2D UARTrackedImage::GetEstimateSize()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183036)

Комментарий исходника

```
Get the estimate size of the detected image, where X is the estimated width, and Y is the estimated height.

Note that ARCore can return a valid estimate size of the detected image when the tracking state of the UARTrackedImage
is tracking. The size should reflect the actual size of the image target, which could be different than the input physical
size of the candidate image.

ARKit will return the physical size of the ARCandidate image.
```

<a id="sym-1183588"></a>

## UARTrackedQRCode::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 239 · prototype

```
UE_API void UARTrackedQRCode::GetNetworkPayload(FARQRCodeUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183037)

<a id="sym-1183589"></a>

## UARTrackedQRCode::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 241 · prototype

```
UE_API void UARTrackedQRCode::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FVector2D InEstimatedSize,const FString & CodeData,int32 InVersion)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183038)

<a id="sym-1183590"></a>

## UARFaceGeometry::UpdateFaceGeometry

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 352 · prototype

```
UE_API void UARFaceGeometry::UpdateFaceGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InTransform,const FTransform & InAlignmentTransform,FARBlendShapeMap & InBlendShapes,TArray<FVector> & InVertices,const TArray<int32> & Indices,TArray<FVector2D> & InUVs,const FTransform & InLeftEyeTransform,const FTransform & InRightEyeTransform,const FVector & InLookAtTarget)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183039)

<a id="sym-1183591"></a>

## UARFaceGeometry::DebugDraw

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 354 · prototype

```
UE_API void UARFaceGeometry::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183043)

<a id="sym-1183592"></a>

## UARFaceGeometry::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 356 · prototype

```
UE_API void UARFaceGeometry::GetNetworkPayload(FARFaceUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183044)

<a id="sym-1183593"></a>

## UARFaceGeometry::GetBlendShapeValue

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 360 · prototype

```
UE_API float UARFaceGeometry::GetBlendShapeValue(EARFaceBlendShape BlendShape) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183045)

<a id="sym-1183594"></a>

## UARFaceGeometry::GetBlendShapes

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 363 · prototype

```
UE_API const TMap<EARFaceBlendShape,float> UARFaceGeometry::GetBlendShapes() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183046)

<a id="sym-1183595"></a>

## UARFaceGeometry::GetBlendShapesRef

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 365 · function

```
const FARBlendShapeMap & UARFaceGeometry::GetBlendShapesRef() const
```

Границы Ctags · строки 365–365

```
365 Возвращает BlendShapes
```

<a id="sym-1183596"></a>

## UARFaceGeometry::GetVertexBuffer

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 367 · function

```
const TArray<FVector> & UARFaceGeometry::GetVertexBuffer() const
```

Границы Ctags · строки 367–367

```
367 Возвращает VertexBuffer
```

<a id="sym-1183597"></a>

## UARFaceGeometry::GetIndexBuffer

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 368 · function

```
const TArray<int32> & UARFaceGeometry::GetIndexBuffer() const
```

Границы Ctags · строки 368–368

```
368 Возвращает IndexBuffer
```

<a id="sym-1183598"></a>

## UARFaceGeometry::GetUVs

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 369 · function

```
const TArray<FVector2D> & UARFaceGeometry::GetUVs() const
```

Границы Ctags · строки 369–369

```
369 Возвращает UVs
```

<a id="sym-1183599"></a>

## UARFaceGeometry::GetLocalSpaceEyeTransform

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 372 · prototype

```
UE_API const FTransform & UARFaceGeometry::GetLocalSpaceEyeTransform(EAREye Eye) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183047)

<a id="sym-1183600"></a>

## UARFaceGeometry::GetWorldSpaceEyeTransform

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 375 · prototype

```
UE_API FTransform UARFaceGeometry::GetWorldSpaceEyeTransform(EAREye Eye) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183048)

<a id="sym-1183601"></a>

## UAREnvironmentCaptureProbe::UAREnvironmentCaptureProbe

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 413 · prototype

```
UE_API UAREnvironmentCaptureProbe::UAREnvironmentCaptureProbe()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183049)

<a id="sym-1183602"></a>

## UAREnvironmentCaptureProbe::DebugDraw

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 416 · prototype

```
UE_API void UAREnvironmentCaptureProbe::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183050)

Комментарий исходника

```
Draw a box visulizing the bounds of the probe
```

<a id="sym-1183603"></a>

## UAREnvironmentCaptureProbe::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 418 · prototype

```
UE_API void UAREnvironmentCaptureProbe::GetNetworkPayload(FAREnvironmentProbeUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183051)

<a id="sym-1183604"></a>

## UAREnvironmentCaptureProbe::UpdateEnvironmentCapture

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 420 · prototype

```
UE_API void UAREnvironmentCaptureProbe::UpdateEnvironmentCapture(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FVector InExtent)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183052)

<a id="sym-1183605"></a>

## UAREnvironmentCaptureProbe::GetExtent

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 424 · prototype

```
UE_API FVector UAREnvironmentCaptureProbe::GetExtent() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183053)

Комментарий исходника

```
@see Extent
```

<a id="sym-1183606"></a>

## UAREnvironmentCaptureProbe::GetEnvironmentCaptureTexture

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 427 · prototype

```
UE_API UAREnvironmentCaptureProbeTexture * UAREnvironmentCaptureProbe::GetEnvironmentCaptureTexture()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183054)

Комментарий исходника

```
@see EnvironmentCaptureTexture
```

<a id="sym-1183607"></a>

## UARTrackedObject::DebugDraw

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 445 · prototype

```
UE_API void UARTrackedObject::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183055)

<a id="sym-1183608"></a>

## UARTrackedObject::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 447 · prototype

```
UE_API void UARTrackedObject::GetNetworkPayload(FARObjectUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183056)

<a id="sym-1183609"></a>

## UARTrackedObject::UpdateTrackedGeometry

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 449 · prototype

```
UE_API void UARTrackedObject::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,UARCandidateObject * InDetectedObject)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183057)

<a id="sym-1183610"></a>

## UARTrackedObject::GetDetectedObject

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 453 · function

```
UARCandidateObject * UARTrackedObject::GetDetectedObject() const
```

AST · строки 453–453

```
453 Возвращает DetectedObject
```

<a id="sym-1183611"></a>

## UARTrackedPose::DebugDraw

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 467 · prototype

```
UE_API void UARTrackedPose::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183058)

<a id="sym-1183612"></a>

## UARTrackedPose::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 469 · prototype

```
UE_API void UARTrackedPose::GetNetworkPayload(FARPoseUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183059)

<a id="sym-1183613"></a>

## UARTrackedPose::UpdateTrackedPose

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 471 · prototype

```
UE_API void UARTrackedPose::UpdateTrackedPose(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,const FARPose3D & InTrackedPose)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183060)

<a id="sym-1183614"></a>

## UARTrackedPose::GetTrackedPoseData

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 474 · function

```
const FARPose3D & UARTrackedPose::GetTrackedPoseData() const
```

Границы Ctags · строки 474–474

```
474 Возвращает TrackedPose
```

<a id="sym-1183615"></a>

## UARMeshGeometry::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 489 · prototype

```
UE_API void UARMeshGeometry::GetNetworkPayload(FARMeshUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183061)

<a id="sym-1183616"></a>

## UARMeshGeometry::GetObjectClassificationAtLocation

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 500 · function

```
bool UARMeshGeometry::GetObjectClassificationAtLocation(const FVector & InWorldLocation,EARObjectClassification & OutClassification,FVector & OutClassificationLocation,float MaxLocationDiff=10.f)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 500–500

```
500 Возвращает false
```

<a id="sym-1183617"></a>

## UARGeoAnchor::UpdateGeoAnchor

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 510 · prototype

```
UE_API void UARGeoAnchor::UpdateGeoAnchor(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,float InLongitude,float InLatitude,float InAltitudeMeters,EARAltitudeSource InAltitudeSource)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183062)

<a id="sym-1183618"></a>

## UARGeoAnchor::GetNetworkPayload

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 513 · prototype

```
UE_API void UARGeoAnchor::GetNetworkPayload(FARGeoAnchorUpdatePayload & Payload)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183063)

<a id="sym-1183619"></a>

## UARGeoAnchor::GetLongitude

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 516 · function

```
float UARGeoAnchor::GetLongitude() const
```

AST · строки 516–516

```
516 Возвращает Longitude
```

<a id="sym-1183620"></a>

## UARGeoAnchor::GetLatitude

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 519 · function

```
float UARGeoAnchor::GetLatitude() const
```

AST · строки 519–519

```
519 Возвращает Latitude
```

<a id="sym-1183621"></a>

## UARGeoAnchor::GetAltitudeMeters

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 522 · function

```
float UARGeoAnchor::GetAltitudeMeters() const
```

AST · строки 522–522

```
522 Возвращает AltitudeMeters
```

<a id="sym-1183622"></a>

## UARGeoAnchor::GetAltitudeSource

Source/Runtime/AugmentedReality/Public/ARTrackable.h, строка 525 · function

```
EARAltitudeSource UARGeoAnchor::GetAltitudeSource() const
```

AST · строки 525–525

```
525 Возвращает AltitudeSource
```

<a id="sym-1183623"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTrackableDelegate,UARTrackedGeometry *,TrackedGeometry)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackableDelegate,UARTrackedGeometry *,TrackedGeometry). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183624"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTrackablePlaneDelegate,UARPlaneGeometry *,TrackedPlane)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackablePlaneDelegate,UARPlaneGeometry *,TrackedPlane). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183625"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTrackablePointDelegate,UARTrackedPoint *,TrackedPoint)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackablePointDelegate,UARTrackedPoint *,TrackedPoint). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183626"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTrackableImageDelegate,UARTrackedImage *,TrackedImage)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackableImageDelegate,UARTrackedImage *,TrackedImage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183627"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTrackableFaceDelegate,UARFaceGeometry *,TrackedFace)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackableFaceDelegate,UARFaceGeometry *,TrackedFace). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183628"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTrackableEnvProbeDelegate,UAREnvironmentCaptureProbe *,TrackedEnvProbe)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackableEnvProbeDelegate,UAREnvironmentCaptureProbe *,TrackedEnvProbe). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183629"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTrackableObjectDelegate,UARTrackedObject *,TrackedObject)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackableObjectDelegate,UARTrackedObject *,TrackedObject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183630"></a>

## UARTrackableNotifyComponent::OnRegister

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 120 · prototype

```
UE_API void UARTrackableNotifyComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183064)

<a id="sym-1183631"></a>

## UARTrackableNotifyComponent::OnUnregister

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 121 · prototype

```
UE_API void UARTrackableNotifyComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183065)

<a id="sym-1183632"></a>

## UARTrackableNotifyComponent::ConditionalDispatchEvent

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 129 · prototype

```
bool UARTrackableNotifyComponent::ConditionalDispatchEvent(UARTrackedGeometry * Tracked,DELEGATE_TYPE & Delegate)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183066)

Комментарий исходника

```
Triggers the delegate type if the object is the desired class

#return true if the class matched, false otherwise
```

<a id="sym-1183633"></a>

## UARTrackableNotifyComponent::OnTrackableAdded

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 136 · prototype

```
UE_API void UARTrackableNotifyComponent::OnTrackableAdded(UARTrackedGeometry * Added)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183067)

Комментарий исходника

```
Routes the notification to the proper delegate set

@param Added the newly added ar trackable
```

<a id="sym-1183634"></a>

## UARTrackableNotifyComponent::OnTrackableUpdated

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 142 · prototype

```
UE_API void UARTrackableNotifyComponent::OnTrackableUpdated(UARTrackedGeometry * Updated)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183068)

Комментарий исходника

```
Routes the notification to the proper delegate set

@param Updated the updated ar trackable
```

<a id="sym-1183635"></a>

## UARTrackableNotifyComponent::OnTrackableRemoved

Source/Runtime/AugmentedReality/Public/ARTrackableNotifyComponent.h, строка 148 · prototype

```
UE_API void UARTrackableNotifyComponent::OnTrackableRemoved(UARTrackedGeometry * Removed)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183069)

Комментарий исходника

```
Routes the notification to the proper delegate set

@param Removed the removed ar trackable
```

<a id="sym-1183636"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTrackableAdded,UARTrackedGeometry *)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTrackableAdded,UARTrackedGeometry *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1183637"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTrackableUpdated,UARTrackedGeometry *)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTrackableUpdated,UARTrackedGeometry *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1183638"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTrackableRemoved,UARTrackedGeometry *)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTrackableRemoved,UARTrackedGeometry *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1183639"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 85 · prototype

```
ENUM_CLASS_FLAGS(EARLineTraceChannels)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1183640"></a>

## FARSessionStatus::FARSessionStatus

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 261 · function

```
FARSessionStatus::FARSessionStatus()
```

AST · строки 261–263

```
262 Инициализирует — :FARSessionStatus(EARSessionStatus::Other)
263 Пустое тело функции.
```

<a id="sym-1183641"></a>

## FARSessionStatus::FARSessionStatus

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 265 · function

```
FARSessionStatus::FARSessionStatus(EARSessionStatus InStatus,FString InExtraInfo=FString ())
```

AST · строки 265–270

```
266 Инициализирует — : AdditionalInfo(InExtraInfo) , Status(InStatus)
268 Пустое тело функции.
```

<a id="sym-1183642"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 281 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnARTrackingStateChanged,EARTrackingState,NewTrackingState)
```

Явное объявление · строки 281–281

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnARTrackingStateChanged,EARTrackingState,NewTrackingState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183643"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 282 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnARTransformUpdated,const FTransform &,OldToNewTransform)
```

Явное объявление · строки 282–282

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnARTransformUpdated,const FTransform &,OldToNewTransform). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1183644"></a>

## IARRef::AddRef

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 294 · prototype

```
void IARRef::AddRef()
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183645"></a>

## IARRef::RemoveRef

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 295 · prototype

```
void IARRef::RemoveRef()
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183646"></a>

## IARRef::~IARRef

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 297 · prototype

```
IARRef::~IARRef()
```

Явное объявление · строки 297–297

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1183647"></a>

## UARCandidateImage::CreateNewARCandidateImage

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 318 · function

```
UARCandidateImage * UARCandidateImage::CreateNewARCandidateImage(UTexture2D * InCandidateTexture,FString InFriendlyName,float InPhysicalWidth,float InPhysicalHeight,EARCandidateImageOrientation InOrientation)
```

AST · строки 318–328

```
320 Объявляет — UARCandidateImage* NewARCandidateImage = NewObject<UARCandidateImage>();
321 Записывает в NewARCandidateImage->CandidateTexture значение InCandidateTexture
322 Записывает в NewARCandidateImage->FriendlyName значение InFriendlyName
323 Записывает в NewARCandidateImage->Width значение InPhysicalWidth
324 Записывает в NewARCandidateImage->Height значение InPhysicalHeight
325 Записывает в NewARCandidateImage->Orientation значение InOrientation
327 Возвращает NewARCandidateImage
```

<a id="sym-1183648"></a>

## UARCandidateImage::GetCandidateTexture

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 332 · function

```
UTexture2D * UARCandidateImage::GetCandidateTexture() const
```

AST · строки 332–332

```
332 Возвращает CandidateTexture
```

<a id="sym-1183649"></a>

## UARCandidateImage::GetFriendlyName

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 336 · function

```
const FString & UARCandidateImage::GetFriendlyName() const
```

Границы Ctags · строки 336–336

```
336 Возвращает FriendlyName
```

<a id="sym-1183650"></a>

## UARCandidateImage::GetPhysicalWidth

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 340 · function

```
float UARCandidateImage::GetPhysicalWidth() const
```

AST · строки 340–340

```
340 Возвращает Width
```

<a id="sym-1183651"></a>

## UARCandidateImage::GetPhysicalHeight

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 344 · function

```
float UARCandidateImage::GetPhysicalHeight() const
```

AST · строки 344–344

```
344 Возвращает Height
```

<a id="sym-1183652"></a>

## UARCandidateImage::GetOrientation

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 348 · function

```
EARCandidateImageOrientation UARCandidateImage::GetOrientation() const
```

AST · строки 348–348

```
348 Возвращает Orientation
```

<a id="sym-1183653"></a>

## UARCandidateImage::PostEditChangeProperty

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 353 · prototype

```
UE_API void UARCandidateImage::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183074)

Комментарий исходника

```
Used to enforce physical sizes matching the aspect ratio of the images
```

<a id="sym-1183654"></a>

## UARCandidateObject::GetCandidateObjectData

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 387 · function

```
const TArray<uint8> & UARCandidateObject::GetCandidateObjectData() const
```

Границы Ctags · строки 387–387

```
387 Возвращает CandidateObjectData
```

<a id="sym-1183655"></a>

## UARCandidateObject::SetCandidateObjectData

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 390 · function

```
void UARCandidateObject::SetCandidateObjectData(const TArray<uint8> & InCandidateObject)
```

Выполняет присваивание CandidateObjectData из InCandidateObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 390–390

```
390 Записывает в CandidateObjectData значение InCandidateObject
```

<a id="sym-1183656"></a>

## UARCandidateObject::GetFriendlyName

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 394 · function

```
const FString & UARCandidateObject::GetFriendlyName() const
```

Границы Ctags · строки 394–394

```
394 Возвращает FriendlyName
```

<a id="sym-1183657"></a>

## UARCandidateObject::SetFriendlyName

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 396 · function

```
void UARCandidateObject::SetFriendlyName(const FString & NewName)
```

Выполняет присваивание FriendlyName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 396–396

```
396 Записывает в FriendlyName значение NewName
```

<a id="sym-1183658"></a>

## UARCandidateObject::GetBoundingBox

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 400 · function

```
const FBox & UARCandidateObject::GetBoundingBox() const
```

Границы Ctags · строки 400–400

```
400 Возвращает BoundingBox
```

<a id="sym-1183659"></a>

## UARCandidateObject::SetBoundingBox

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 403 · function

```
void UARCandidateObject::SetBoundingBox(const FBox & InBoundingBox)
```

Выполняет присваивание BoundingBox из InBoundingBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 403–403

```
403 Записывает в BoundingBox значение InBoundingBox
```

<a id="sym-1183660"></a>

## FARAsyncTask::~FARAsyncTask

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 425 · prototype

```
FARAsyncTask::~FARAsyncTask()
```

Явное объявление · строки 425–425

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1183661"></a>

## FARAsyncTask::HadError

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 428 · prototype

```
UE_API bool FARAsyncTask::HadError() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183070)

Комментарий исходника

```
@return whether the task succeeded or not
```

<a id="sym-1183662"></a>

## FARAsyncTask::GetErrorString

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 430 · prototype

```
UE_API FString FARAsyncTask::GetErrorString() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183071)

Комментарий исходника

```
@return information about the error if there was one
```

<a id="sym-1183663"></a>

## FARAsyncTask::IsDone

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 432 · prototype

```
UE_API bool FARAsyncTask::IsDone() const
```

[Разбор связанной реализации](symbols-1184.md#sym-1183072)

Комментарий исходника

```
@return whether the task has completed or not
```

<a id="sym-1183664"></a>

## FARSaveWorldAsyncTask::GetSavedWorldData

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 446 · prototype

```
UE_API TArray<uint8> FARSaveWorldAsyncTask::GetSavedWorldData()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183073)

Комментарий исходника

```
@return the byte array that the world was saved into. Note uses MoveTemp() for efficiency so only valid once
```

<a id="sym-1183665"></a>

## FARGetCandidateObjectAsyncTask::GetCandidateObject

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 458 · prototype

```
UARCandidateObject * FARGetCandidateObjectAsyncTask::GetCandidateObject()
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1183666"></a>

## FARErrorGetCandidateObjectAsyncTask::FARErrorGetCandidateObjectAsyncTask

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 465 · function

```
FARErrorGetCandidateObjectAsyncTask::FARErrorGetCandidateObjectAsyncTask(FString InError)
```

AST · строки 465–470

```
467 Записывает в Error значение InError
468 Записывает в bHadError значение true
469 Записывает в bIsDone значение true
```

<a id="sym-1183667"></a>

## FARErrorGetCandidateObjectAsyncTask::GetCandidateObject

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 471 · function

```
UARCandidateObject * FARErrorGetCandidateObjectAsyncTask::GetCandidateObject()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 471–471

```
471 Возвращает nullptr
```

<a id="sym-1183668"></a>

## FARErrorSaveWorldAsyncTask::FARErrorSaveWorldAsyncTask

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 478 · function

```
FARErrorSaveWorldAsyncTask::FARErrorSaveWorldAsyncTask(FString InError)
```

AST · строки 478–483

```
480 Записывает в Error значение InError
481 Записывает в bHadError значение true
482 Записывает в bIsDone значение true
```

<a id="sym-1183669"></a>

## FARVideoFormat::FARVideoFormat

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 493 · function

```
FARVideoFormat::FARVideoFormat()
```

AST · строки 493–499

```
494 Инициализирует — : FPS(0) , Width(0) , Height(0)
497 Пустое тело функции.
```

<a id="sym-1183670"></a>

## FARVideoFormat::FARVideoFormat

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 501 · function

```
FARVideoFormat::FARVideoFormat(int32 InFPS,int32 InWidth,int32 InHeight)
```

AST · строки 501–507

```
502 Инициализирует — : FPS(InFPS) , Width(InWidth) , Height(InHeight)
505 Пустое тело функции.
```

<a id="sym-1183671"></a>

## FARVideoFormat::operator ==

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 509 · function

```
bool FARVideoFormat::operator ==(const FARVideoFormat & Other) const
```

AST · строки 509–512

```
511 Возвращает FPS == Other.FPS && Width == Other.Width && Height == Other.Height
```

<a id="sym-1183672"></a>

## FARVideoFormat::IsValidFormat

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 526 · function

```
bool FARVideoFormat::IsValidFormat()
```

AST · строки 526–526

```
526 Возвращает FPS > 0 && Width > 0 && Height > 0
```

<a id="sym-1183673"></a>

## operator <<

Source/Runtime/AugmentedReality/Public/ARTypes.h, строка 528 · function

```
FArchive & operator <<(FArchive & Ar,FARVideoFormat & Format)
```

Границы Ctags · строки 528–531

```
530 Возвращает Ar << Format.FPS << Format.Width << Format.Height
```

<a id="sym-1183674"></a>

## FindHeapRedirectCallbacksForAddressSpace

Source/Runtime/AutoRTFM/Private/API.cpp, строка 48 · function

```
AutoRTFM::FHeapRedirectCallbacks * FindHeapRedirectCallbacksForAddressSpace(uint32_t AddressSpace)
```

AST · строки 48–69

```
50 Объявляет — static AutoRTFM::FHeapRedirectCallbacks* CachedRedirectCallbacks = nullptr;
52 Если (CachedRedirectCallbacks && (CachedRedirectCallbacks->AddressSpace == AddressSpace))
54   Возвращает CachedRedirectCallbacks
57 Цикл — for (int RedirectedHeapIndex = 0; RedirectedHeapIndex < GNumRegisteredHeapRedirects; RedirectedHeapIndex++)
59   Объявляет — AutoRTFM::FHeapRedirectCallbacks* HeapRedirects = &GRegisteredHeapRedirects[RedirectedHeapIndex];
61   Если (HeapRedirects->AddressSpace == AddressSpace)
63     Записывает в CachedRedirectCallbacks значение HeapRedirects
64     Возвращает HeapRedirects
68 Возвращает nullptr
```

<a id="sym-1183675"></a>

## AutoRTFM::Testing::ForceSetAutoRTFMRuntime

Source/Runtime/AutoRTFM/Private/API.cpp, строка 76 · function

```
UE_AUTORTFM_API ForTheRuntime::EAutoRTFMEnabledState AutoRTFM::Testing::ForceSetAutoRTFMRuntime(ForTheRuntime::EAutoRTFMEnabledState State)
```

Границы Ctags · строки 76–93

```
78 Ветка препроцессора — #if UE_AUTORTFM
79   Объявляет — const int Original = GAutoRTFMRuntimeEnabled;
80   Если (GAutoRTFMRuntimeEnabled != State)
82     Записывает в GAutoRTFMRuntimeEnabled значение State
83     Если (GExternAPI.OnRuntimeEnabledChanged)
85       Вызывает GExternAPI.OnRuntimeEnabledChanged()
88   Возвращает static_cast<ForTheRuntime::EAutoRTFMEnabledState>(Original)
89   Ветка препроцессора — #else
90     Вызывает UE_AUTORTFM_UNUSED(State)
91     Возвращает ForTheRuntime::AutoRTFM_ForcedDisabled
```

<a id="sym-1183676"></a>

## AutoRTFM::IsAutoRTFMInitialized

Source/Runtime/AutoRTFM/Private/API.cpp, строка 100 · function

```
AUTORTFM_INTERNAL bool AutoRTFM::IsAutoRTFMInitialized()
```

AST · строки 100–103

```
102 Возвращает FContext::Get() != nullptr
```

<a id="sym-1183677"></a>

## AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime

Source/Runtime/AutoRTFM/Private/API.cpp, строка 112 · function

```
bool AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime(EAutoRTFMEnabledState State)
```

AST · строки 112–190

```
115 Ветка препроцессора — #if UE_AUTORTFM
116   Объявляет — auto Stringify = [](int Query) -> const char* { switch (Query) { default: InternalUnreachable(); #define HANDLE_CASE(x) \ case x: \ return #x HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_ForcedEnabled); HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_ForcedDisabled); HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_OverriddenEnabled); HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_OverriddenDisabled); HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_Enabled); HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_Disabled); HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_EnabledByDefault); HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_DisabledByDefault); #undef HANDLE_CASE } };
137   Объявляет — auto DoIgnoreLog = [&](int State, int Stored) { AUTORTFM_LOG("Ignoring changing AutoRTFM runtime state to '%s' as it was previously set to '%s'", Stringify(State), Stringify(Stored)); };
143   Выбор ветви — switch (GAutoRTFMRuntimeEnabled)
145     Ветка default
146       Выходит из ближайшего цикла или switch — break;
147     Ветка EAutoRTFMEnabledState::AutoRTFM_ForcedEnabled
148     Ветка EAutoRTFMEnabledState::AutoRTFM_ForcedDisabled
149       Вызывает DoIgnoreLog(State, GAutoRTFMRuntimeEnabled)
150       Возвращает false
153   Выбор ветви — switch (GAutoRTFMRuntimeEnabled)
155     Ветка default
156       Выходит из ближайшего цикла или switch — break;
157     Ветка EAutoRTFMEnabledState::AutoRTFM_OverriddenEnabled
158     Ветка EAutoRTFMEnabledState::AutoRTFM_OverriddenDisabled
159       Если ((State == EAutoRTFMEnabledState::AutoRTFM_Enabled) || (State == EAutoRTFMEnabledState::AutoRTFM_Disabled) || (State == EAutoRTFMEnabledState::AutoRTFM_EnabledByDefault) || (State == EAutoRTFMEnabledState::AutoRTFM_DisabledByDefault))
163         Вызывает DoIgnoreLog(State, GAutoRTFMRuntimeEnabled)
164         Возвращает false
166     Ветка EAutoRTFMEnabledState::AutoRTFM_Enabled
167     Ветка EAutoRTFMEnabledState::AutoRTFM_Disabled
168       Если ((State == EAutoRTFMEnabledState::AutoRTFM_EnabledByDefault) || (State == EAutoRTFMEnabledState::AutoRTFM_DisabledByDefault))
171         Вызывает DoIgnoreLog(State, GAutoRTFMRuntimeEnabled)
172         Возвращает false
176   Если (GAutoRTFMRuntimeEnabled != State)
178     Записывает в GAutoRTFMRuntimeEnabled значение State
179     Если (GExternAPI.OnRuntimeEnabledChanged)
181       Вызывает GExternAPI.OnRuntimeEnabledChanged()
185   Возвращает true
186   Ветка препроцессора — #else
187     Вызывает UE_AUTORTFM_UNUSED(State)
188     Возвращает false
```

<a id="sym-1183678"></a>

## AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime::__anona961ab8e0202

Source/Runtime/AutoRTFM/Private/API.cpp, строка 117 · function

```
const char * AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime::__anona961ab8e0202(int Query)
```

Лямбда AST · строки 117–135

```
116 Захват лямбды — []
118 Выбор ветви — switch (Query)
120   Ветка default
121     Вызывает InternalUnreachable()
122   Операция — #define HANDLE_CASE(x) \ case x: \ return #x
125   Вызывает HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_ForcedEnabled)
126   Вызывает HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_ForcedDisabled)
127   Вызывает HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_OverriddenEnabled)
128   Вызывает HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_OverriddenDisabled)
129   Вызывает HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_Enabled)
130   Вызывает HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_Disabled)
131   Вызывает HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_EnabledByDefault)
132   Вызывает HANDLE_CASE(EAutoRTFMEnabledState::AutoRTFM_DisabledByDefault)
133   Операция — #undef HANDLE_CASE
```

<a id="sym-1183679"></a>

## AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime::__anona961ab8e0302

Source/Runtime/AutoRTFM/Private/API.cpp, строка 138 · function

```
AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime::__anona961ab8e0302(int State, int Stored)
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — [&]
139 Вызывает AUTORTFM_LOG("Ignoring changing AutoRTFM runtime state to '%s' as it was previously set to '%s'", Stringify(State), Stringify(Stored))
```

<a id="sym-1183680"></a>

## AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabledInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 192 · function

```
bool AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabledInternal()
```

AST · строки 192–209

```
195 Ветка препроцессора — #if UE_AUTORTFM
196   Выбор ветви — switch (GAutoRTFMRuntimeEnabled)
198     Ветка default
199       Возвращает false
200     Ветка EAutoRTFMEnabledState::AutoRTFM_Enabled
201     Ветка EAutoRTFMEnabledState::AutoRTFM_ForcedEnabled
202     Ветка EAutoRTFMEnabledState::AutoRTFM_OverriddenEnabled
203     Ветка EAutoRTFMEnabledState::AutoRTFM_EnabledByDefault
204       Возвращает true
206   Ветка препроцессора — #else
207     Возвращает false
```

<a id="sym-1183681"></a>

## AutoRTFM::ForTheRuntime::SetAutoRTFMEnabledProbability

Source/Runtime/AutoRTFM/Private/API.cpp, строка 211 · function

```
void AutoRTFM::ForTheRuntime::SetAutoRTFMEnabledProbability(float Chance)
```

AST · строки 211–219

```
213 Ветка препроцессора — #if UE_AUTORTFM
214   Вызывает AUTORTFM_ASSERT(Chance >= 0.0f && Chance <= 100.0f)
215   Записывает в GAutoRTFMEnabledProbability значение Chance
216   Ветка препроцессора — #else
217     Вызывает UE_AUTORTFM_UNUSED(Chance)
```

<a id="sym-1183682"></a>

## AutoRTFM::ForTheRuntime::GetAutoRTFMEnabledProbability

Source/Runtime/AutoRTFM/Private/API.cpp, строка 221 · function

```
float AutoRTFM::ForTheRuntime::GetAutoRTFMEnabledProbability()
```

AST · строки 221–228

```
223 Ветка препроцессора — #if UE_AUTORTFM
224   Возвращает GAutoRTFMEnabledProbability
225   Ветка препроцессора — #else
226     Возвращает 0.0f
```

<a id="sym-1183683"></a>

## AutoRTFM::ForTheRuntime::CoinTossDisable

Source/Runtime/AutoRTFM/Private/API.cpp, строка 230 · function

```
bool AutoRTFM::ForTheRuntime::CoinTossDisable()
```

AST · строки 230–256

```
232 Ветка препроцессора — #if UE_AUTORTFM
233   Если (!IsAutoRTFMRuntimeEnabled())
235     Возвращает false
238   Объявляет — static std::random_device Device;
239   Объявляет — static std::mt19937 Generator(Device());
240   Объявляет — static std::uniform_real_distribution<float> Distribution(0.0f, 100.0f);
246   Объявляет — const float Random = Distribution(Generator);
248   Если (GAutoRTFMEnabledProbability <= Random)
251     Возвращает AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime(AutoRTFM::ForTheRuntime::AutoRTFM_ForcedDisabled)
255 Возвращает false
```

<a id="sym-1183684"></a>

## AutoRTFM::ForTheRuntime::SetInternalAbortAction

Source/Runtime/AutoRTFM/Private/API.cpp, строка 258 · function

```
void AutoRTFM::ForTheRuntime::SetInternalAbortAction(EAutoRTFMInternalAbortActionState State)
```

AST · строки 258–265

```
260 Ветка препроцессора — #if UE_AUTORTFM
261   Записывает в GAutoRTFMInternalAbortAction значение State
262   Ветка препроцессора — #else
263     Вызывает UE_AUTORTFM_UNUSED(State)
```

<a id="sym-1183685"></a>

## AutoRTFM::ForTheRuntime::GetInternalAbortAction

Source/Runtime/AutoRTFM/Private/API.cpp, строка 267 · function

```
EAutoRTFMInternalAbortActionState AutoRTFM::ForTheRuntime::GetInternalAbortAction()
```

AST · строки 267–274

```
269 Ветка препроцессора — #if UE_AUTORTFM
270   Возвращает static_cast<EAutoRTFMInternalAbortActionState>(GAutoRTFMInternalAbortAction)
271   Ветка препроцессора — #else
272     Возвращает Crash
```

<a id="sym-1183686"></a>

## AutoRTFM::ForTheRuntime::GetEnsureOnInternalAbort

Source/Runtime/AutoRTFM/Private/API.cpp, строка 276 · function

```
bool AutoRTFM::ForTheRuntime::GetEnsureOnInternalAbort()
```

AST · строки 276–283

```
278 Ветка препроцессора — #if UE_AUTORTFM
279   Возвращает GAutoRTFMEnsureOnInternalAbort
280   Ветка препроцессора — #else
281     Возвращает false
```

<a id="sym-1183687"></a>

## AutoRTFM::ForTheRuntime::SetEnsureOnInternalAbort

Source/Runtime/AutoRTFM/Private/API.cpp, строка 285 · function

```
void AutoRTFM::ForTheRuntime::SetEnsureOnInternalAbort(bool bEnabled)
```

AST · строки 285–290

```
287 Ветка препроцессора — #if UE_AUTORTFM
288   Записывает в GAutoRTFMEnsureOnInternalAbort значение bEnabled
```

<a id="sym-1183688"></a>

## AutoRTFM::ForTheRuntime::SetRetryTransaction

Source/Runtime/AutoRTFM/Private/API.cpp, строка 292 · function

```
void AutoRTFM::ForTheRuntime::SetRetryTransaction(EAutoRTFMRetryTransactionState State)
```

AST · строки 292–306

```
294 Ветка препроцессора — #if UE_AUTORTFM
295   Если (GAutoRTFMRetryTransactions != State)
297     Записывает в GAutoRTFMRetryTransactions значение State
298     Если (GExternAPI.OnRetryTransactionsChanged)
300       Вызывает GExternAPI.OnRetryTransactionsChanged()
303   Ветка препроцессора — #else
304     Вызывает UE_AUTORTFM_UNUSED(State)
```

<a id="sym-1183689"></a>

## AutoRTFM::ForTheRuntime::GetRetryTransaction

Source/Runtime/AutoRTFM/Private/API.cpp, строка 308 · function

```
EAutoRTFMRetryTransactionState AutoRTFM::ForTheRuntime::GetRetryTransaction()
```

AST · строки 308–315

```
310 Ветка препроцессора — #if UE_AUTORTFM
311   Возвращает static_cast<EAutoRTFMRetryTransactionState>(GAutoRTFMRetryTransactions)
312   Ветка препроцессора — #else
313     Возвращает NoRetry
```

<a id="sym-1183690"></a>

## AutoRTFM::ForTheRuntime::ShouldRetryNonNestedTransactions

Source/Runtime/AutoRTFM/Private/API.cpp, строка 317 · function

```
bool AutoRTFM::ForTheRuntime::ShouldRetryNonNestedTransactions()
```

AST · строки 317–331

```
319 Ветка препроцессора — #if UE_AUTORTFM
320   Выбор ветви — switch (GAutoRTFMRetryTransactions)
322     Ветка default
323       Возвращает false
324     Ветка EAutoRTFMRetryTransactionState::RetryNonNested
325     Ветка EAutoRTFMRetryTransactionState::RetryNestedToo
326       Возвращает true
328   Ветка препроцессора — #else
329     Возвращает false
```

<a id="sym-1183691"></a>

## AutoRTFM::ForTheRuntime::ShouldRetryNestedTransactionsToo

Source/Runtime/AutoRTFM/Private/API.cpp, строка 333 · function

```
bool AutoRTFM::ForTheRuntime::ShouldRetryNestedTransactionsToo()
```

AST · строки 333–346

```
335 Ветка препроцессора — #if UE_AUTORTFM
336   Выбор ветви — switch (GAutoRTFMRetryTransactions)
338     Ветка default
339       Возвращает false
340     Ветка EAutoRTFMRetryTransactionState::RetryNestedToo
341       Возвращает true
343   Ветка препроцессора — #else
344     Возвращает false
```

<a id="sym-1183692"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_transact

Source/Runtime/AutoRTFM/Private/API.cpp, строка 370 · function

```
AUTORTFM_INTERNAL autortfm_transaction_status AutoRTFM::__anona961ab8e0411::RTFM_autortfm_transact(void (* UninstrumentedWork)(void *),void (* InstrumentedWork)(void *),void * Arg)
```

AST · строки 370–374

```
373 Возвращает static_cast<autortfm_transaction_status>(FContext::Get()->Transact(UninstrumentedWork, InstrumentedWork, Arg))
```

<a id="sym-1183693"></a>

## AutoRTFM::__anona961ab8e0411::TransactThenOpenImpl

Source/Runtime/AutoRTFM/Private/API.cpp, строка 376 · function

```
UE_AUTORTFM_FORCEINLINE autortfm_transaction_status AutoRTFM::__anona961ab8e0411::TransactThenOpenImpl(void (* UninstrumentedWork)(void *),void * Arg)
```

AST · строки 376–379

```
378 Возвращает static_cast<autortfm_transaction_status>(AutoRTFM::Transact([&] { autortfm_open(UninstrumentedWork, Arg); }))
```

<a id="sym-1183694"></a>

## AutoRTFM::__anona961ab8e0411::TransactThenOpenImpl::__anona961ab8e0502

Source/Runtime/AutoRTFM/Private/API.cpp, строка 378 · function

```
AutoRTFM::__anona961ab8e0411::TransactThenOpenImpl::__anona961ab8e0502
```

Лямбда AST · строки 378–378

```
378 Захват лямбды — [&]
378 Вызывает autortfm_open(UninstrumentedWork, Arg)
```

<a id="sym-1183695"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_transact_then_open

Source/Runtime/AutoRTFM/Private/API.cpp, строка 381 · function

```
AUTORTFM_INTERNAL autortfm_transaction_status AutoRTFM::__anona961ab8e0411::RTFM_autortfm_transact_then_open(void (* UninstrumentedWork)(void *),void * Arg)
```

Возвращает результат TransactThenOpenImpl с аргументами UninstrumentedWork, Arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает TransactThenOpenImpl(UninstrumentedWork, Arg)
```

<a id="sym-1183696"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_close

Source/Runtime/AutoRTFM/Private/API.cpp, строка 386 · function

```
AUTORTFM_INTERNAL autortfm_transaction_status AutoRTFM::__anona961ab8e0411::RTFM_autortfm_close(void (* UninstrumentedWork)(void *),void (* InstrumentedWork)(void *),void * Arg)
```

AST · строки 386–400

```
389 Если (AUTORTFM_LIKELY(InstrumentedWork))
391   Вызывает InstrumentedWork(Arg)
393 Иначе
395   Вызывает AUTORTFM_REPORT_ERROR("Could not find function %p '%s' for autortfm_close()", reinterpret_cast<void*>(UninstrumentedWork), GetFunctionDescription(UninstrumentedWork).c_str())
399 Возвращает autortfm_transaction_executing
```

<a id="sym-1183697"></a>

## AutoRTFM::__anona961ab8e0411::autortfm_disable_sanitizer

Source/Runtime/AutoRTFM/Private/API.cpp, строка 403 · function

```
UE_AUTORTFM_NOAUTORTFM UE_AUTORTFM_API Sanitizer::FDisableHandle AutoRTFM::__anona961ab8e0411::autortfm_disable_sanitizer()
```

Возвращает результат Sanitizer::BeginDisable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 403–406

```
405 Возвращает Sanitizer::BeginDisable()
```

<a id="sym-1183698"></a>

## AutoRTFM::__anona961ab8e0411::autortfm_enable_sanitizer

Source/Runtime/AutoRTFM/Private/API.cpp, строка 408 · function

```
UE_AUTORTFM_NOAUTORTFM UE_AUTORTFM_API void AutoRTFM::__anona961ab8e0411::autortfm_enable_sanitizer(Sanitizer::FDisableHandle Handle)
```

Передаёт управление Sanitizer::EndDisable с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает Sanitizer::EndDisable(Handle)
```

<a id="sym-1183699"></a>

## AutoRTFM::__anona961ab8e0411::autortfm_maybe_throw

Source/Runtime/AutoRTFM/Private/API.cpp, строка 414 · function

```
UE_AUTORTFM_NOAUTORTFM UE_AUTORTFM_API void AutoRTFM::__anona961ab8e0411::autortfm_maybe_throw()
```

AST · строки 414–418

```
416 Объявляет — FContext* const Context = FContext::Get();
417 Вызывает Context->MaybeThrow()
```

<a id="sym-1183700"></a>

## AutoRTFM::__anona961ab8e0411::autortfm_pre_static_local_initializer

Source/Runtime/AutoRTFM/Private/API.cpp, строка 420 · function

```
UE_AUTORTFM_NOAUTORTFM UE_AUTORTFM_API void AutoRTFM::__anona961ab8e0411::autortfm_pre_static_local_initializer()
```

AST · строки 420–426

```
422 Если (FContext* Context = FContext::Get())
424   Вызывает Context->EnteringStaticLocalInitializer()
```

<a id="sym-1183701"></a>

## AutoRTFM::__anona961ab8e0411::autortfm_post_static_local_initializer

Source/Runtime/AutoRTFM/Private/API.cpp, строка 428 · function

```
UE_AUTORTFM_NOAUTORTFM UE_AUTORTFM_API void AutoRTFM::__anona961ab8e0411::autortfm_post_static_local_initializer()
```

AST · строки 428–434

```
430 Если (FContext* Context = FContext::Get())
432   Вызывает Context->LeavingStaticLocalInitializer()
```

<a id="sym-1183702"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_record_open_write_err

Source/Runtime/AutoRTFM/Private/API.cpp, строка 436 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_autortfm_record_open_write_err(void *,size_t)
```

Передаёт управление AUTORTFM_FATAL с аргументами "The function `autortfm_record_open_write` was called from closed code". Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает AUTORTFM_FATAL("The function `autortfm_record_open_write` was called from closed code")
```

<a id="sym-1183703"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_OnCommitInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 441 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_OnCommitInternal(TTask<void ()> && Work)
```

AST · строки 441–446

```
443 Объявляет — FContext* const Context = FContext::Get();
444 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
445 Вызывает Context->GetCurrentTransaction()->DeferUntilCommit(std::move(Work))
```

<a id="sym-1183704"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_OnPreAbortInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 448 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_OnPreAbortInternal(TTask<void ()> && Work)
```

AST · строки 448–453

```
450 Объявляет — FContext* const Context = FContext::Get();
451 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
452 Вызывает Context->GetCurrentTransaction()->DeferUntilPreAbort(std::move(Work))
```

<a id="sym-1183705"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_OnAbortInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 455 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_OnAbortInternal(TTask<void ()> && Work)
```

AST · строки 455–460

```
457 Объявляет — FContext* const Context = FContext::Get();
458 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
459 Вызывает Context->GetCurrentTransaction()->DeferUntilAbort(std::move(Work))
```

<a id="sym-1183706"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_OnCompleteInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 462 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_OnCompleteInternal(TTask<void ()> && Work)
```

AST · строки 462–467

```
464 Объявляет — FContext* const Context = FContext::Get();
465 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
466 Вызывает Context->DeferUntilComplete(std::move(Work))
```

<a id="sym-1183707"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_OnRetryInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 469 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_OnRetryInternal(TTask<void ()> && Work)
```

AST · строки 469–474

```
471 Объявляет — FContext* const Context = FContext::Get();
472 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
473 Вызывает Context->DeferUntilRetry(std::move(Work))
```

<a id="sym-1183708"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_PushOnCommitHandlerInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 476 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_PushOnCommitHandlerInternal(const void * Key,TTask<void ()> && Work)
```

AST · строки 476–481

```
478 Объявляет — FContext* const Context = FContext::Get();
479 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
480 Вызывает Context->GetCurrentTransaction()->PushDeferUntilCommitHandler(Key, std::move(Work))
```

<a id="sym-1183709"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_PopOnCommitHandlerInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 483 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_PopOnCommitHandlerInternal(const void * Key)
```

AST · строки 483–488

```
485 Объявляет — FContext* const Context = FContext::Get();
486 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
487 Вызывает Context->GetCurrentTransaction()->PopDeferUntilCommitHandler(Key)
```

<a id="sym-1183710"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_PopAllOnCommitHandlersInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 490 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_PopAllOnCommitHandlersInternal(const void * Key)
```

AST · строки 490–495

```
492 Объявляет — FContext* const Context = FContext::Get();
493 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
494 Вызывает Context->GetCurrentTransaction()->PopAllDeferUntilCommitHandlers(Key)
```

<a id="sym-1183711"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_PushOnAbortHandlerInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 497 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_PushOnAbortHandlerInternal(const void * Key,TTask<void ()> && Work)
```

AST · строки 497–502

```
499 Объявляет — FContext* const Context = FContext::Get();
500 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
501 Вызывает Context->GetCurrentTransaction()->PushDeferUntilAbortHandler(Key, std::move(Work))
```

<a id="sym-1183712"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_PopOnAbortHandlerInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 504 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_PopOnAbortHandlerInternal(const void * Key)
```

AST · строки 504–509

```
506 Объявляет — FContext* const Context = FContext::Get();
507 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
508 Вызывает Context->GetCurrentTransaction()->PopDeferUntilAbortHandler(Key)
```

<a id="sym-1183713"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_PopAllOnAbortHandlersInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 511 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_PopAllOnAbortHandlersInternal(const void * Key)
```

AST · строки 511–516

```
513 Объявляет — FContext* const Context = FContext::Get();
514 Вызывает AUTORTFM_ASSERT(Context->IsTransactional())
515 Вызывает Context->GetCurrentTransaction()->PopAllDeferUntilAbortHandlers(Key)
```

<a id="sym-1183714"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_commit

Source/Runtime/AutoRTFM/Private/API.cpp, строка 518 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_commit(void (* Work)(void *),void * Arg)
```

AST · строки 518–521

```
520 Вызывает RTFM_OnCommitInternal([Work, Arg] { Work(Arg); })
```

<a id="sym-1183715"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_commit::__anona961ab8e0602

Source/Runtime/AutoRTFM/Private/API.cpp, строка 520 · function

```
AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_commit::__anona961ab8e0602
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — [Work, Arg]
520 Вызывает Work(Arg)
```

<a id="sym-1183716"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_pre_abort

Source/Runtime/AutoRTFM/Private/API.cpp, строка 523 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_pre_abort(void (* Work)(void *),void * Arg)
```

AST · строки 523–526

```
525 Вызывает RTFM_OnPreAbortInternal([Work, Arg] { Work(Arg); })
```

<a id="sym-1183717"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_pre_abort::__anona961ab8e0702

Source/Runtime/AutoRTFM/Private/API.cpp, строка 525 · function

```
AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_pre_abort::__anona961ab8e0702
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — [Work, Arg]
525 Вызывает Work(Arg)
```

<a id="sym-1183718"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_abort

Source/Runtime/AutoRTFM/Private/API.cpp, строка 528 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_abort(void (* Work)(void *),void * Arg)
```

AST · строки 528–531

```
530 Вызывает RTFM_OnAbortInternal([Work, Arg] { Work(Arg); })
```

<a id="sym-1183719"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_abort::__anona961ab8e0802

Source/Runtime/AutoRTFM/Private/API.cpp, строка 530 · function

```
AutoRTFM::__anona961ab8e0411::RTFM_autortfm_on_abort::__anona961ab8e0802
```

Лямбда AST · строки 530–530

```
530 Захват лямбды — [Work, Arg]
530 Вызывает Work(Arg)
```

<a id="sym-1183720"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_push_on_abort_handler

Source/Runtime/AutoRTFM/Private/API.cpp, строка 533 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_autortfm_push_on_abort_handler(const void * Key,void (* Work)(void *),void * Arg)
```

AST · строки 533–536

```
535 Вызывает RTFM_PushOnAbortHandlerInternal(Key, [Work, Arg] { Work(Arg); })
```

<a id="sym-1183721"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_push_on_abort_handler::__anona961ab8e0902

Source/Runtime/AutoRTFM/Private/API.cpp, строка 535 · function

```
AutoRTFM::__anona961ab8e0411::RTFM_autortfm_push_on_abort_handler::__anona961ab8e0902
```

Лямбда AST · строки 535–535

```
535 Захват лямбды — [Work, Arg]
535 Вызывает Work(Arg)
```

<a id="sym-1183722"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_pop_on_abort_handler

Source/Runtime/AutoRTFM/Private/API.cpp, строка 538 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_autortfm_pop_on_abort_handler(const void * Key)
```

Передаёт управление RTFM_PopOnAbortHandlerInternal с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 538–541

```
540 Вызывает RTFM_PopOnAbortHandlerInternal(Key)
```

<a id="sym-1183723"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_did_allocate

Source/Runtime/AutoRTFM/Private/API.cpp, строка 543 · function

```
AUTORTFM_INTERNAL void * AutoRTFM::__anona961ab8e0411::RTFM_autortfm_did_allocate(void * Ptr,size_t Size)
```

AST · строки 543–548

```
545 Объявляет — FContext* const Context = FContext::Get();
546 Вызывает Context->DidAllocate(Ptr, Size)
547 Возвращает Ptr
```

<a id="sym-1183724"></a>

## AutoRTFM::__anona961ab8e0411::RTFM_autortfm_did_free

Source/Runtime/AutoRTFM/Private/API.cpp, строка 550 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::RTFM_autortfm_did_free(void * Ptr)
```

Передаёт управление AutoRTFM::InternalUnreachable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 550–555

```
554 Вызывает AutoRTFM::InternalUnreachable()
```

<a id="sym-1183725"></a>

## AutoRTFM::__anona961ab8e0411::ProcessAllPendingOpenToClosedRegistrations

Source/Runtime/AutoRTFM/Private/API.cpp, строка 560 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anona961ab8e0411::ProcessAllPendingOpenToClosedRegistrations()
```

AST · строки 560–565

```
562 Вызывает AUTORTFM_ASSERT(IsAutoRTFMInitialized())
563 Вызывает FunctionMapAdd(GPendingOpenToClosedRegistrations)
564 Записывает в GPendingOpenToClosedRegistrations значение nullptr
```

<a id="sym-1183726"></a>

## AutoRTFM::autortfm_initialize

Source/Runtime/AutoRTFM/Private/API.cpp, строка 574 · function

```
void AutoRTFM::autortfm_initialize(const autortfm_extern_api * ExternAPI)
```

AST · строки 574–597

```
576 Вызывает AutoRTFM::UnreachableIfClosed("TODO: Mark this as AUTORTFM_DISABLED and fixup callers")
577 Вызывает AUTORTFM_ENSURE_MSG(!FContext::Get(), "AutoRTFM initialized twice")
579 Вызывает autortfm_register_open_to_closed_functions(&autortfm_external_mappings)
581 Вызывает AUTORTFM_ASSERT(ExternAPI)
582 Вызывает AUTORTFM_ASSERT(ExternAPI->Allocate)
583 Вызывает AUTORTFM_ASSERT(ExternAPI->Reallocate)
584 Вызывает AUTORTFM_ASSERT(ExternAPI->AllocateZeroed)
585 Вызывает AUTORTFM_ASSERT(ExternAPI->Free)
586 Вызывает AUTORTFM_ASSERT(ExternAPI->Log)
587 Вызывает AUTORTFM_ASSERT(ExternAPI->LogWithCallstack)
588 Вызывает AUTORTFM_ASSERT(ExternAPI->EnsureFailure)
589 Вызывает AUTORTFM_ASSERT(ExternAPI->IsLogActive)
590 Вызывает AUTORTFM_ASSERT(ExternAPI->CaptureCallstack)
591 Вызывает AUTORTFM_ASSERT(ExternAPI->LogCallstack)
593 Записывает в GExternAPI значение *ExternAPI
594 Вызывает FContext::Create()
595 Вызывает ProcessAllPendingOpenToClosedRegistrations()
596 Вызывает AUTORTFM_SANITIZER_ONLY(Sanitizer::Initialize())
```

<a id="sym-1183727"></a>

## AutoRTFM::autortfm_shutdown

Source/Runtime/AutoRTFM/Private/API.cpp, строка 599 · function

```
void AutoRTFM::autortfm_shutdown()
```

AST · строки 599–613

```
601 Вызывает AutoRTFM::UnreachableIfClosed("TODO: Mark this as AUTORTFM_DISABLED and fixup callers")
603 Если (!FContext::Get())
608   Завершает вызов без значения
611 Вызывает FContext::Destroy()
612 Вызывает AUTORTFM_SANITIZER_ONLY(Sanitizer::Shutdown())
```

<a id="sym-1183728"></a>

## AutoRTFM::autortfm_get_context_status

Source/Runtime/AutoRTFM/Private/API.cpp, строка 615 · function

```
UE_AUTORTFM_ALWAYS_OPEN autortfm_context_status AutoRTFM::autortfm_get_context_status()
```

AST · строки 615–626

```
617 Если (ForTheRuntime::IsAutoRTFMRuntimeEnabled())
619   Если (FContext* Context = FContext::Get())
621     Возвращает static_cast<autortfm_context_status>(Context->GetStatus())
625 Возвращает autortfm_status_idle
```

<a id="sym-1183729"></a>

## AutoRTFM::autortfm_is_context_status

Source/Runtime/AutoRTFM/Private/API.cpp, строка 628 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool AutoRTFM::autortfm_is_context_status(autortfm_context_status Status)
```

AST · строки 628–631

```
630 Возвращает autortfm_get_context_status() == Status
```

<a id="sym-1183730"></a>

## AutoRTFM::autortfm_transact

Source/Runtime/AutoRTFM/Private/API.cpp, строка 633 · function

```
autortfm_transaction_status AutoRTFM::autortfm_transact(void (* UninstrumentedWork)(void *),void (* InstrumentedWork)(void *),void * Arg)
```

AST · строки 633–648

```
636 Если (autortfm_is_closed())
638   Возвращает RTFM_autortfm_transact(UninstrumentedWork, InstrumentedWork, Arg)
641 Если (ForTheRuntime::IsAutoRTFMRuntimeEnabled())
643   Возвращает static_cast<autortfm_transaction_status>(FContext::Get()->Transact(UninstrumentedWork, InstrumentedWork, Arg))
646 Вызывает (*UninstrumentedWork)(Arg)
647 Возвращает autortfm_transaction_committed
```

<a id="sym-1183731"></a>

## AutoRTFM::autortfm_transact_then_open

Source/Runtime/AutoRTFM/Private/API.cpp, строка 650 · function

```
autortfm_transaction_status AutoRTFM::autortfm_transact_then_open(void (* UninstrumentedWork)(void *),void * Arg)
```

AST · строки 650–658

```
652 Если (autortfm_is_closed())
654   Возвращает RTFM_autortfm_transact_then_open(UninstrumentedWork, Arg)
657 Возвращает TransactThenOpenImpl(UninstrumentedWork, Arg)
```

<a id="sym-1183732"></a>

## AutoRTFM::autortfm_current_transaction_id

Source/Runtime/AutoRTFM/Private/API.cpp, строка 660 · function

```
autortfm_transaction_id AutoRTFM::autortfm_current_transaction_id()
```

AST · строки 660–670

```
662 Если (FContext* const Context = FContext::Get())
664   Если (FTransaction* Transaction = Context->GetCurrentTransaction())
666     Возвращает static_cast<autortfm_transaction_id>(Transaction->Identifier())
669 Возвращает 0
```

<a id="sym-1183733"></a>

## AutoRTFM::autortfm_abort_transaction_from_closed

Source/Runtime/AutoRTFM/Private/API.cpp, строка 673 · function

```
AUTORTFM_INTERNAL void AutoRTFM::autortfm_abort_transaction_from_closed()
```

AST · строки 673–676

```
675 Вызывает FContext::Get()->AbortTransactionAndThrow(ETransactionStatus::AbortedByRequest)
```

<a id="sym-1183734"></a>

## AutoRTFM::autortfm_abort_transaction

Source/Runtime/AutoRTFM/Private/API.cpp, строка 678 · function

```
void AutoRTFM::autortfm_abort_transaction()
```

AST · строки 678–688

```
680 Если (autortfm_is_closed())
682   Вызывает autortfm_abort_transaction_from_closed()
684 Иначе
686   Вызывает FContext::Get()->AbortTransaction(ETransactionStatus::AbortedByRequest)
```

<a id="sym-1183735"></a>

## AutoRTFM::autortfm_cascading_abort_transaction_from_closed

Source/Runtime/AutoRTFM/Private/API.cpp, строка 691 · function

```
AUTORTFM_INTERNAL void AutoRTFM::autortfm_cascading_abort_transaction_from_closed()
```

AST · строки 691–694

```
693 Вызывает FContext::Get()->AbortTransactionAndThrow(ETransactionStatus::AbortedByCascadingAbort)
```

<a id="sym-1183736"></a>

## AutoRTFM::autortfm_cascading_abort_transaction

Source/Runtime/AutoRTFM/Private/API.cpp, строка 696 · function

```
void AutoRTFM::autortfm_cascading_abort_transaction()
```

AST · строки 696–706

```
698 Если (autortfm_is_closed())
700   Вызывает autortfm_cascading_abort_transaction_from_closed()
702 Иначе
704   Вызывает FContext::Get()->AbortTransaction(ETransactionStatus::AbortedByCascadingAbort)
```

<a id="sym-1183737"></a>

## AutoRTFM::autortfm_cascading_retry_transaction_from_closed

Source/Runtime/AutoRTFM/Private/API.cpp, строка 709 · function

```
AUTORTFM_INTERNAL void AutoRTFM::autortfm_cascading_retry_transaction_from_closed()
```

AST · строки 709–712

```
711 Вызывает FContext::Get()->AbortTransactionAndThrow(ETransactionStatus::AbortedByCascadingRetry)
```

<a id="sym-1183738"></a>

## AutoRTFM::autortfm_cascading_retry_transaction

Source/Runtime/AutoRTFM/Private/API.cpp, строка 714 · function

```
void AutoRTFM::autortfm_cascading_retry_transaction()
```

AST · строки 714–724

```
716 Если (autortfm_is_closed())
718   Вызывает autortfm_cascading_retry_transaction_from_closed()
720 Иначе
722   Вызывает FContext::Get()->AbortTransaction(ETransactionStatus::AbortedByCascadingRetry)
```

<a id="sym-1183739"></a>

## AutoRTFM::autortfm_start_transaction

Source/Runtime/AutoRTFM/Private/API.cpp, строка 726 · function

```
void AutoRTFM::autortfm_start_transaction()
```

AST · строки 726–729

```
728 Вызывает FContext::Get()->StartTransaction()
```

<a id="sym-1183740"></a>

## AutoRTFM::autortfm_commit_transaction

Source/Runtime/AutoRTFM/Private/API.cpp, строка 731 · function

```
void AutoRTFM::autortfm_commit_transaction()
```

AST · строки 731–734

```
733 Вызывает FContext::Get()->CommitTransaction()
```

<a id="sym-1183741"></a>

## AutoRTFM::autortfm_open_from_closed

Source/Runtime/AutoRTFM/Private/API.cpp, строка 737 · function

```
AUTORTFM_INTERNAL void AutoRTFM::autortfm_open_from_closed(void (* Work)(void *),void * Arg)
```

AST · строки 737–744

```
739 Объявляет — FContext* const Context = FContext::Get();
741 Вызывает Work(Arg)
743 Вызывает Context->MaybeThrow()
```

<a id="sym-1183742"></a>

## AutoRTFM::autortfm_open

Source/Runtime/AutoRTFM/Private/API.cpp, строка 746 · function

```
void AutoRTFM::autortfm_open(void (* Work)(void *),void * Arg)
```

AST · строки 746–756

```
748 Если (autortfm_is_closed())
750   Вызывает autortfm_open_from_closed(Work, Arg)
752 Иначе
754   Вызывает Work(Arg)
```

<a id="sym-1183743"></a>

## AutoRTFM::autortfm_open_from_closed_no_sanitize

Source/Runtime/AutoRTFM/Private/API.cpp, строка 759 · function

```
AUTORTFM_INTERNAL void AutoRTFM::autortfm_open_from_closed_no_sanitize(void (* Work)(void *),void * Arg)
```

AST с фрагментами · строки 759–770

```
761 Объявляет — FContext* const Context = FContext::Get();
763 Фрагмент с неоднозначным синтаксисом — AUTORTFM_SANITIZER_ONLY(Sanitizer::FDisableHandle DisableHandle = Sanitizer::BeginDisable())
763 Операция — ;
765 Вызывает Work(Arg)
767 Вызывает AUTORTFM_SANITIZER_ONLY(Sanitizer::EndDisable(DisableHandle))
769 Вызывает Context->MaybeThrow()
```

<a id="sym-1183744"></a>

## AutoRTFM::autortfm_open_no_sanitize

Source/Runtime/AutoRTFM/Private/API.cpp, строка 772 · function

```
void AutoRTFM::autortfm_open_no_sanitize(void (* Work)(void *),void * Arg)
```

AST · строки 772–782

```
774 Если (autortfm_is_closed())
776   Вызывает autortfm_open_from_closed_no_sanitize(Work, Arg)
778 Иначе
780   Вызывает Work(Arg)
```

<a id="sym-1183745"></a>

## AutoRTFM::autortfm_close

Source/Runtime/AutoRTFM/Private/API.cpp, строка 784 · function

```
autortfm_transaction_status AutoRTFM::autortfm_close(void (* UninstrumentedWork)(void *),void (* InstrumentedWork)(void *),void * Arg)
```

AST · строки 784–825

```
786 Если (autortfm_is_closed())
788   Возвращает RTFM_autortfm_close(UninstrumentedWork, InstrumentedWork, Arg)
791 Объявляет — autortfm_transaction_status Result = autortfm_transaction_executing;
793 Если (ForTheRuntime::IsAutoRTFMRuntimeEnabled())
795   Вызывает AUTORTFM_FATAL_IF(!FContext::Get()->IsTransactional(), "Close called from an outside a transaction")
797   Объявляет — FContext* const Context = FContext::Get();
799   Если (AUTORTFM_LIKELY(InstrumentedWork))
801     Записывает в Result значение static_cast<autortfm_transaction_status>(Context->CallClosedNest(InstrumentedWork, Arg))
803   Иначе
805     Объявляет — std::string FunctionDescription = GetFunctionDescription(UninstrumentedWork);
806     Если (ForTheRuntime::GetInternalAbortAction() == ForTheRuntime::EAutoRTFMInternalAbortActionState::Crash)
808       Вызывает AUTORTFM_FATAL( "Could not find function %p '%s' in autortfm_close()", UninstrumentedWork, FunctionDescription.c_str())
811     Иначе
813       Вызывает AUTORTFM_ENSURE_MSG(!ForTheRuntime::GetEnsureOnInternalAbort(), "Could not find function %p '%s' in autortfm_close()", UninstrumentedWork, FunctionDescription.c_str())
816     Вызывает Context->AbortTransactionAndThrow(ETransactionStatus::AbortedByLanguage)
819 Иначе
821   Вызывает UninstrumentedWork(Arg)
824 Возвращает Result
```

<a id="sym-1183746"></a>

## AutoRTFM::autortfm_record_open_write

Source/Runtime/AutoRTFM/Private/API.cpp, строка 827 · function

```
void AutoRTFM::autortfm_record_open_write(void * Ptr,size_t Size)
```

AST · строки 827–840

```
829 Если (autortfm_is_closed())
831   Возвращает RTFM_autortfm_record_open_write_err(Ptr, Size)
833 Иначе
833   Если (FContext* const Context = FContext::Get(); Context && Context->IsTransactional())
835     Если (FTransaction* CurrentTransaction = Context->GetCurrentTransaction())
837       Вызывает CurrentTransaction->RecordWrite(Ptr, Size)
```

<a id="sym-1183747"></a>

## AutoRTFM::autortfm_record_open_write_with_flags

Source/Runtime/AutoRTFM/Private/API.cpp, строка 842 · function

```
void AutoRTFM::autortfm_record_open_write_with_flags(void * Ptr,size_t Size,autortfm_write_flags Flags)
```

AST · строки 842–855

```
844 Если (autortfm_is_closed())
846   Возвращает RTFM_autortfm_record_open_write_err(Ptr, Size)
848 Иначе
848   Если (FContext* const Context = FContext::Get(); Context && Context->IsTransactional())
850     Если (FTransaction* CurrentTransaction = Context->GetCurrentTransaction())
852       Вызывает CurrentTransaction->RecordWrite(Ptr, Size, static_cast<EWriteFlags>(Flags))
```

<a id="sym-1183748"></a>

## AutoRTFM::autortfm_register_open_to_closed_functions

Source/Runtime/AutoRTFM/Private/API.cpp, строка 857 · function

```
UE_AUTORTFM_NOAUTORTFM void AutoRTFM::autortfm_register_open_to_closed_functions(autortfm_open_to_closed_table * Table)
```

AST · строки 857–866

```
859 Записывает в Table->Next значение GPendingOpenToClosedRegistrations
860 Записывает в GPendingOpenToClosedRegistrations значение Table
862 Если (IsAutoRTFMInitialized())
864   Вызывает ProcessAllPendingOpenToClosedRegistrations()
```

<a id="sym-1183749"></a>

## AutoRTFM::autortfm_unregister_open_to_closed_functions

Source/Runtime/AutoRTFM/Private/API.cpp, строка 868 · function

```
UE_AUTORTFM_NOAUTORTFM void AutoRTFM::autortfm_unregister_open_to_closed_functions(autortfm_open_to_closed_table * Table)
```

AST · строки 868–895

```
870 Если (Table == GPendingOpenToClosedRegistrations)
872   Записывает в GPendingOpenToClosedRegistrations значение Table->Next
874 Если (Table->Next)
876   Записывает в Table->Next->Prev значение Table->Prev
878 Если (Table->Prev)
880   Записывает в Table->Prev->Next значение Table->Next
882 Записывает в Table->Prev значение nullptr
883 Записывает в Table->Next значение nullptr
```

<a id="sym-1183750"></a>

## AutoRTFM::autortfm_is_on_current_transaction_stack

Source/Runtime/AutoRTFM/Private/API.cpp, строка 897 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool AutoRTFM::autortfm_is_on_current_transaction_stack(void * Ptr)
```

AST · строки 897–911

```
899 Если (FContext* Context = FContext::Get())
901   Если (!Context->IsTransactional())
903     Возвращает false
905   Если (FTransaction* CurrentTransaction = Context->GetCurrentTransaction())
907     Возвращает CurrentTransaction->IsOnStack(Ptr)
910 Возвращает false
```

<a id="sym-1183751"></a>

## AutoRTFM::ForTheRuntime::OnCommitInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 913 · function

```
void AutoRTFM::ForTheRuntime::OnCommitInternal(TTask<void ()> && Work)
```

AST · строки 913–921

```
915 Если (autortfm_is_closed())
917   Возвращает RTFM_OnCommitInternal(std::move(Work))
920 Вызывает Work()
```

<a id="sym-1183752"></a>

## AutoRTFM::ForTheRuntime::OnPreAbortInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 923 · function

```
void AutoRTFM::ForTheRuntime::OnPreAbortInternal(TTask<void ()> && Work)
```

AST · строки 923–929

```
925 Если (autortfm_is_closed())
927   Возвращает RTFM_OnPreAbortInternal(std::move(Work))
```

<a id="sym-1183753"></a>

## AutoRTFM::ForTheRuntime::OnAbortInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 930 · function

```
void AutoRTFM::ForTheRuntime::OnAbortInternal(TTask<void ()> && Work)
```

AST · строки 930–936

```
932 Если (autortfm_is_closed())
934   Возвращает RTFM_OnAbortInternal(std::move(Work))
```

<a id="sym-1183754"></a>

## AutoRTFM::ForTheRuntime::OnCompleteInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 938 · function

```
void AutoRTFM::ForTheRuntime::OnCompleteInternal(TTask<void ()> && Work)
```

AST · строки 938–944

```
940 Если (autortfm_is_closed())
942   Возвращает RTFM_OnCompleteInternal(std::move(Work))
```

<a id="sym-1183755"></a>

## AutoRTFM::ForTheRuntime::OnRetryInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 946 · function

```
void AutoRTFM::ForTheRuntime::OnRetryInternal(TTask<void ()> && Work)
```

AST · строки 946–952

```
948 Если (autortfm_is_closed())
950   Возвращает RTFM_OnRetryInternal(std::move(Work))
```

<a id="sym-1183756"></a>

## AutoRTFM::ForTheRuntime::PushOnCommitHandlerInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 954 · function

```
void AutoRTFM::ForTheRuntime::PushOnCommitHandlerInternal(const void * Key,TTask<void ()> && Work)
```

AST · строки 954–960

```
956 Если (autortfm_is_closed())
958   Возвращает RTFM_PushOnCommitHandlerInternal(Key, std::move(Work))
```

<a id="sym-1183757"></a>

## AutoRTFM::ForTheRuntime::PopOnCommitHandlerInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 962 · function

```
void AutoRTFM::ForTheRuntime::PopOnCommitHandlerInternal(const void * Key)
```

AST · строки 962–968

```
964 Если (autortfm_is_closed())
966   Возвращает RTFM_PopOnCommitHandlerInternal(Key)
```

<a id="sym-1183758"></a>

## AutoRTFM::ForTheRuntime::PopAllOnCommitHandlersInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 970 · function

```
void AutoRTFM::ForTheRuntime::PopAllOnCommitHandlersInternal(const void * Key)
```

AST · строки 970–976

```
972 Если (autortfm_is_closed())
974   Возвращает RTFM_PopAllOnCommitHandlersInternal(Key)
```

<a id="sym-1183759"></a>

## AutoRTFM::ForTheRuntime::PushOnAbortHandlerInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 978 · function

```
void AutoRTFM::ForTheRuntime::PushOnAbortHandlerInternal(const void * Key,TTask<void ()> && Work)
```

AST · строки 978–984

```
980 Если (autortfm_is_closed())
982   Возвращает RTFM_PushOnAbortHandlerInternal(Key, std::move(Work))
```

<a id="sym-1183760"></a>

## AutoRTFM::ForTheRuntime::PopOnAbortHandlerInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 986 · function

```
void AutoRTFM::ForTheRuntime::PopOnAbortHandlerInternal(const void * Key)
```

AST · строки 986–992

```
988 Если (autortfm_is_closed())
990   Возвращает RTFM_PopOnAbortHandlerInternal(Key)
```

<a id="sym-1183761"></a>

## AutoRTFM::ForTheRuntime::PopAllOnAbortHandlersInternal

Source/Runtime/AutoRTFM/Private/API.cpp, строка 994 · function

```
void AutoRTFM::ForTheRuntime::PopAllOnAbortHandlersInternal(const void * Key)
```

AST · строки 994–1000

```
996 Если (autortfm_is_closed())
998   Возвращает RTFM_PopAllOnAbortHandlersInternal(Key)
```

<a id="sym-1183762"></a>

## AutoRTFM::ForTheRuntime::RegisterOnCommitFromTheOpen

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1003 · function

```
UE_AUTORTFM_NOAUTORTFM void AutoRTFM::ForTheRuntime::RegisterOnCommitFromTheOpen(TTask<void ()> && Work)
```

AST · строки 1003–1006

```
1005 Вызывает RTFM_OnCommitInternal(std::move(Work))
```

<a id="sym-1183763"></a>

## AutoRTFM::ForTheRuntime::RegisterOnAbortFromTheOpen

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1009 · function

```
UE_AUTORTFM_NOAUTORTFM void AutoRTFM::ForTheRuntime::RegisterOnAbortFromTheOpen(TTask<void ()> && Work)
```

AST · строки 1009–1012

```
1011 Вызывает RTFM_OnAbortInternal(std::move(Work))
```

<a id="sym-1183764"></a>

## AutoRTFM::ForTheRuntime::RedirectedLoad

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1014 · function

```
void AutoRTFM::ForTheRuntime::RedirectedLoad(uint32_t AddressSpace,void * DestPointer,uint64_t Size,uint64_t SourceAddress,bool bWillWriteHint)
```

AST · строки 1014–1021

```
1017 Если (FHeapRedirectCallbacks* HeapRedirects = FindHeapRedirectCallbacksForAddressSpace(AddressSpace))
1019   Вызывает HeapRedirects->RedirectedLoad(DestPointer, Size, SourceAddress, bWillWriteHint)
```

<a id="sym-1183765"></a>

## AutoRTFM::ForTheRuntime::RedirectedLoad8

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1023 · function

```
void AutoRTFM::ForTheRuntime::RedirectedLoad8(uint32_t AddressSpace,void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

AST · строки 1023–1029

```
1025 Если (FHeapRedirectCallbacks* HeapRedirects = FindHeapRedirectCallbacksForAddressSpace(AddressSpace))
1027   Вызывает HeapRedirects->RedirectedLoad8(DestPointer, SourceAddress, bWillWriteHint)
```

<a id="sym-1183766"></a>

## AutoRTFM::ForTheRuntime::RedirectedLoad4

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1031 · function

```
void AutoRTFM::ForTheRuntime::RedirectedLoad4(uint32_t AddressSpace,void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

AST · строки 1031–1037

```
1033 Если (FHeapRedirectCallbacks* HeapRedirects = FindHeapRedirectCallbacksForAddressSpace(AddressSpace))
1035   Вызывает HeapRedirects->RedirectedLoad4(DestPointer, SourceAddress, bWillWriteHint)
```

<a id="sym-1183767"></a>

## AutoRTFM::ForTheRuntime::RedirectedLoad2

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1039 · function

```
void AutoRTFM::ForTheRuntime::RedirectedLoad2(uint32_t AddressSpace,void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

AST · строки 1039–1045

```
1041 Если (FHeapRedirectCallbacks* HeapRedirects = FindHeapRedirectCallbacksForAddressSpace(AddressSpace))
1043   Вызывает HeapRedirects->RedirectedLoad2(DestPointer, SourceAddress, bWillWriteHint)
```

<a id="sym-1183768"></a>

## AutoRTFM::ForTheRuntime::RedirectedLoad1

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1047 · function

```
void AutoRTFM::ForTheRuntime::RedirectedLoad1(uint32_t AddressSpace,void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

AST · строки 1047–1053

```
1049 Если (FHeapRedirectCallbacks* HeapRedirects = FindHeapRedirectCallbacksForAddressSpace(AddressSpace))
1051   Вызывает HeapRedirects->RedirectedLoad1(DestPointer, SourceAddress, bWillWriteHint)
```

<a id="sym-1183769"></a>

## AutoRTFM::ForTheRuntime::RedirectedStore

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1055 · function

```
void AutoRTFM::ForTheRuntime::RedirectedStore(uint32_t AddressSpace,uint64_t DestAddress,uint64_t Size,const void * SourcePointer)
```

AST · строки 1055–1061

```
1057 Если (FHeapRedirectCallbacks* HeapRedirects = FindHeapRedirectCallbacksForAddressSpace(AddressSpace))
1059   Вызывает HeapRedirects->RedirectedStore(DestAddress, Size, SourcePointer)
```

<a id="sym-1183770"></a>

## AutoRTFM::ForTheRuntime::RedirectedStore8

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1063 · function

```
void AutoRTFM::ForTheRuntime::RedirectedStore8(uint32_t AddressSpace,uint64_t DestAddress,const void * SourcePointer)
```

AST · строки 1063–1069

```
1065 Если (FHeapRedirectCallbacks* HeapRedirects = FindHeapRedirectCallbacksForAddressSpace(AddressSpace))
1067   Вызывает HeapRedirects->RedirectedStore8(DestAddress, SourcePointer)
```

<a id="sym-1183771"></a>

## AutoRTFM::ForTheRuntime::RedirectedStore4

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1071 · function

```
void AutoRTFM::ForTheRuntime::RedirectedStore4(uint32_t AddressSpace,uint64_t DestAddress,const void * SourcePointer)
```

AST · строки 1071–1077

```
1073 Если (FHeapRedirectCallbacks* HeapRedirects = FindHeapRedirectCallbacksForAddressSpace(AddressSpace))
1075   Вызывает HeapRedirects->RedirectedStore4(DestAddress, SourcePointer)
```

<a id="sym-1183772"></a>

## AutoRTFM::ForTheRuntime::RedirectedStore2

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1079 · function

```
void AutoRTFM::ForTheRuntime::RedirectedStore2(uint32_t AddressSpace,uint64_t DestAddress,const void * SourcePointer)
```

AST · строки 1079–1085

```
1081 Если (FHeapRedirectCallbacks* HeapRedirects = FindHeapRedirectCallbacksForAddressSpace(AddressSpace))
1083   Вызывает HeapRedirects->RedirectedStore2(DestAddress, SourcePointer)
```

<a id="sym-1183773"></a>

## AutoRTFM::ForTheRuntime::RedirectedStore1

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1087 · function

```
void AutoRTFM::ForTheRuntime::RedirectedStore1(uint32_t AddressSpace,uint64_t DestAddress,const void * SourcePointer)
```

AST · строки 1087–1093

```
1089 Если (FHeapRedirectCallbacks* HeapRedirects = FindHeapRedirectCallbacksForAddressSpace(AddressSpace))
1091   Вызывает HeapRedirects->RedirectedStore1(DestAddress, SourcePointer)
```

<a id="sym-1183774"></a>

## AutoRTFM::Initialize

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1095 · function

```
void AutoRTFM::Initialize(const FExternAPI & ExternAPI)
```

Передаёт управление autortfm_initialize с аргументами &ExternAPI. Сам вызов записан как отдельная инструкция.

AST · строки 1095–1098

```
1097 Вызывает autortfm_initialize(&ExternAPI)
```

<a id="sym-1183775"></a>

## AutoRTFM::Shutdown

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1100 · function

```
void AutoRTFM::Shutdown()
```

Передаёт управление autortfm_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1100–1103

```
1102 Вызывает autortfm_shutdown()
```

<a id="sym-1183776"></a>

## AutoRTFM::RegisterHeapRedirectCallbacks

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1105 · function

```
void AutoRTFM::RegisterHeapRedirectCallbacks(FHeapRedirectCallbacks Callbacks)
```

AST · строки 1105–1133

```
1107 Вызывает AUTORTFM_ASSERT(GNumRegisteredHeapRedirects < GMaxRegisteredHeapRedirects)
1110 Объявляет — auto LookupClosedHelper = [](auto InFunction) -> decltype(InFunction) { using FnType = decltype(InFunction); return reinterpret_cast<FnType>(autortfm_lookup_function(reinterpret_cast<void*>(InFunction), "RegisterHeapRedirects")); };
1120 Объявляет — FHeapRedirectCallbacks ClosedCallbacks;
1121 Записывает в ClosedCallbacks.AddressSpace значение Callbacks.AddressSpace
1122 Записывает в ClosedCallbacks.RedirectedLoad значение LookupClosedHelper(Callbacks.RedirectedLoad)
1123 Записывает в ClosedCallbacks.RedirectedLoad8 значение LookupClosedHelper(Callbacks.RedirectedLoad8)
1124 Записывает в ClosedCallbacks.RedirectedLoad4 значение LookupClosedHelper(Callbacks.RedirectedLoad4)
1125 Записывает в ClosedCallbacks.RedirectedLoad2 значение LookupClosedHelper(Callbacks.RedirectedLoad2)
1126 Записывает в ClosedCallbacks.RedirectedLoad1 значение LookupClosedHelper(Callbacks.RedirectedLoad1)
1127 Записывает в ClosedCallbacks.RedirectedStore значение LookupClosedHelper(Callbacks.RedirectedStore)
1128 Записывает в ClosedCallbacks.RedirectedStore8 значение LookupClosedHelper(Callbacks.RedirectedStore8)
1129 Записывает в ClosedCallbacks.RedirectedStore4 значение LookupClosedHelper(Callbacks.RedirectedStore4)
1130 Записывает в ClosedCallbacks.RedirectedStore2 значение LookupClosedHelper(Callbacks.RedirectedStore2)
1131 Записывает в ClosedCallbacks.RedirectedStore1 значение LookupClosedHelper(Callbacks.RedirectedStore1)
1132 Записывает в GRegisteredHeapRedirects[GNumRegisteredHeapRedirects++] значение ClosedCallbacks
```

<a id="sym-1183777"></a>

## AutoRTFM::autortfm_on_commit

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1135 · function

```
void AutoRTFM::autortfm_on_commit(void (* Work)(void *),void * Arg)
```

AST · строки 1135–1143

```
1137 Если (autortfm_is_closed())
1139   Возвращает RTFM_autortfm_on_commit(Work, Arg)
1142 Вызывает Work(Arg)
```

<a id="sym-1183778"></a>

## AutoRTFM::autortfm_on_pre_abort

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1145 · function

```
void AutoRTFM::autortfm_on_pre_abort(void (* Work)(void *),void * Arg)
```

AST · строки 1145–1151

```
1147 Если (autortfm_is_closed())
1149   Возвращает RTFM_autortfm_on_pre_abort(Work, Arg)
```

<a id="sym-1183779"></a>

## AutoRTFM::autortfm_on_abort

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1153 · function

```
void AutoRTFM::autortfm_on_abort(void (* Work)(void *),void * Arg)
```

AST · строки 1153–1159

```
1155 Если (autortfm_is_closed())
1157   Возвращает RTFM_autortfm_on_abort(Work, Arg)
```

<a id="sym-1183780"></a>

## AutoRTFM::autortfm_push_on_abort_handler

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1161 · function

```
void AutoRTFM::autortfm_push_on_abort_handler(const void * Key,void (* Work)(void *),void * Arg)
```

AST · строки 1161–1167

```
1163 Если (autortfm_is_closed())
1165   Возвращает RTFM_autortfm_push_on_abort_handler(Key, Work, Arg)
```

<a id="sym-1183781"></a>

## AutoRTFM::autortfm_pop_on_abort_handler

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1169 · function

```
void AutoRTFM::autortfm_pop_on_abort_handler(const void * Key)
```

AST · строки 1169–1175

```
1171 Если (autortfm_is_closed())
1173   Возвращает RTFM_autortfm_pop_on_abort_handler(Key)
```

<a id="sym-1183782"></a>

## AutoRTFM::autortfm_did_allocate

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1177 · function

```
void * AutoRTFM::autortfm_did_allocate(void * Ptr,size_t Size)
```

AST · строки 1177–1185

```
1179 Если (autortfm_is_closed())
1181   Возвращает RTFM_autortfm_did_allocate(Ptr, Size)
1184 Возвращает Ptr
```

<a id="sym-1183783"></a>

## AutoRTFM::autortfm_did_free

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1187 · function

```
void AutoRTFM::autortfm_did_free(void * Ptr)
```

AST · строки 1187–1204

```
1189 Если (autortfm_is_closed())
1191   Возвращает RTFM_autortfm_did_free(Ptr)
1195 Если (bTrackAllocationLocations)
1199   Если (FContext* const Context = FContext::Get(); Context && Context->IsTransactional())
1201     Вызывает Context->DidFree(Ptr)
```

<a id="sym-1183784"></a>

## AutoRTFM::autortfm_check_abi

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1212 · function

```
UE_AUTORTFM_NOAUTORTFM void AutoRTFM::autortfm_check_abi(void * const Ptr,const size_t Size)
```

AST · строки 1212–1246

```
1214 Объявляет — struct FConstants final { const uint32_t Major = AutoRTFM::Constants::Major; const uint32_t Minor = AutoRTFM::Constants::Minor; const uint32_t Patch = AutoRTFM::Constants::Patch; // This is messy - but we want to do comparisons but without comparing any padding bytes. // Before C++20 we cannot use a default created operator== and operator!=, so we use this // ugly trick to just compare the members. private: auto Tied() const { return std::make_tuple(Major, Minor, Patch); } public: bool operator==(const FConstants& Other) const { return Tied() == Other.Tied(); } bool operator!=(const FConstants& Other) const { return !(*this == Other); } } RuntimeConstants;
1241 Вызывает AUTORTFM_FATAL_IF(sizeof(FConstants) != Size, "ABI error between AutoRTFM compiler and runtime")
1243 Объявляет — const FConstants* const CompilerConstants = static_cast<FConstants*>(Ptr);
1245 Вызывает AUTORTFM_FATAL_IF(RuntimeConstants != *CompilerConstants, "ABI error between AutoRTFM compiler and runtime")
```

<a id="sym-1183785"></a>

## AutoRTFM::autortfm_check_abi::FConstants::Tied

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1224 · function

```
auto AutoRTFM::autortfm_check_abi::FConstants::Tied() const
```

Возвращает результат std::make_tuple с аргументами Major, Minor, Patch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1224–1227

```
1226 Возвращает std::make_tuple(Major, Minor, Patch)
```

<a id="sym-1183786"></a>

## AutoRTFM::autortfm_check_abi::FConstants::operator ==

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1230 · function

```
bool AutoRTFM::autortfm_check_abi::FConstants::operator ==(const FConstants & Other) const
```

AST · строки 1230–1233

```
1232 Возвращает Tied() == Other.Tied()
```

<a id="sym-1183787"></a>

## AutoRTFM::autortfm_check_abi::FConstants::operator !=

Source/Runtime/AutoRTFM/Private/API.cpp, строка 1235 · function

```
bool AutoRTFM::autortfm_check_abi::FConstants::operator !=(const FConstants & Other) const
```

AST · строки 1235–1238

```
1237 Возвращает !(*this == Other)
```

<a id="sym-1183788"></a>

## AutoRTFM::FAllocator::Allocate

Source/Runtime/AutoRTFM/Private/Allocator.h, строка 54 · function

```
void * AutoRTFM::FAllocator::Allocate(size_t Size,size_t Alignment)
```

AST · строки 54–58

```
56 Вызывает FMemoryStats::UpdateBytesAllocated(Size)
57 Возвращает GExternAPI.Allocate(Size, Alignment)
```

<a id="sym-1183789"></a>

## AutoRTFM::FAllocator::Reallocate

Source/Runtime/AutoRTFM/Private/Allocator.h, строка 60 · function

```
void * AutoRTFM::FAllocator::Reallocate(void * Pointer,size_t Size,size_t Alignment,size_t PreviousSize)
```

AST · строки 60–64

```
62 Вызывает FMemoryStats::UpdateBytesAllocated(static_cast<ptrdiff_t>(Size) - static_cast<ptrdiff_t>(PreviousSize))
63 Возвращает GExternAPI.Reallocate(Pointer, Size, Alignment, PreviousSize)
```

<a id="sym-1183790"></a>

## AutoRTFM::FAllocator::AllocateZeroed

Source/Runtime/AutoRTFM/Private/Allocator.h, строка 66 · function

```
void * AutoRTFM::FAllocator::AllocateZeroed(size_t Size,size_t Alignment)
```

AST · строки 66–70

```
68 Вызывает FMemoryStats::UpdateBytesAllocated(Size)
69 Возвращает GExternAPI.AllocateZeroed(Size, Alignment)
```

<a id="sym-1183791"></a>

## AutoRTFM::FAllocator::Free

Source/Runtime/AutoRTFM/Private/Allocator.h, строка 72 · function

```
void AutoRTFM::FAllocator::Free(void * Pointer,size_t AllocationSize)
```

AST · строки 72–76

```
74 Вызывает FMemoryStats::UpdateBytesAllocated(-static_cast<ptrdiff_t>(AllocationSize))
75 Возвращает GExternAPI.Free(Pointer, AllocationSize)
```

<a id="sym-1183792"></a>

## AutoRTFM::New

Source/Runtime/AutoRTFM/Private/Allocator.h, строка 83 · function

```
T * AutoRTFM::New(ARGS &&...Args)
```

AST · строки 83–86

```
85 Возвращает new (Allocator::Allocate(sizeof(T), alignof(T))) T(std::forward<ARGS>(Args)...)
```

<a id="sym-1183793"></a>

## AutoRTFM::Delete

Source/Runtime/AutoRTFM/Private/Allocator.h, строка 91 · function

```
void AutoRTFM::Delete(T * Ptr)
```

AST · строки 91–98

```
93 Если (Ptr)
95   Вызывает Ptr->~T()
96   Вызывает Allocator::Free(Ptr, sizeof(T))
```

<a id="sym-1183794"></a>

## AutoRTFM::TBlockAllocator::TBlockAllocator

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 29 · prototype

```
AutoRTFM::TBlockAllocator::TBlockAllocator()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1183795"></a>

## AutoRTFM::TBlockAllocator::~TBlockAllocator

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 32 · function

```
AutoRTFM::TBlockAllocator::~TBlockAllocator()
```

Передаёт управление FreeAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FreeAll()
```

<a id="sym-1183796"></a>

## AutoRTFM::TBlockAllocator::FreeAll

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 38 · function

```
void AutoRTFM::TBlockAllocator::FreeAll()
```

AST · строки 38–48

```
40 Цикл с условием — while (Tail != &InlineBlock)
42   Объявляет — FBlockHeader* Prev = Tail->Prev;
43   Вызывает FAllocator::Free(Tail, Tail->TotalSize())
44   Записывает в Tail значение Prev
46 Записывает в InlineBlock.NextAllocation значение reinterpret_cast<std::byte*>(&InlineBlock) + sizeof(FBlockHeader)
47 Записывает в NextBlockSize значение InlineBlockDataSize * GrowthPercentage / 100
```

<a id="sym-1183797"></a>

## AutoRTFM::TBlockAllocator::Allocate

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 52 · function

```
void * AutoRTFM::TBlockAllocator::Allocate(size_t Size,size_t Alignment)
```

AST · строки 52–69

```
54 Вызывает AUTORTFM_ASSERT(Alignment <= DataAlignment)
56 Если (void* Allocation = Tail->TryAllocate(Size, Alignment))
58   Возвращает Allocation
61 Объявляет — size_t NewBlockSize = std::max(NextBlockSize, Size);
62 Записывает в NextBlockSize значение NextBlockSize * GrowthPercentage / 100
63 Объявляет — FBlockHeader* NewBlock = FBlockHeader::New(Tail, NewBlockSize);
64 Записывает в Tail значение NewBlock
66 Объявляет — void* Allocation = NewBlock->TryAllocate(Size, Alignment);
67 Вызывает AUTORTFM_ASSERT(Allocation)
68 Возвращает Allocation
```

<a id="sym-1183798"></a>

## AutoRTFM::TBlockAllocator::TBlockAllocator

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 72 · prototype

```
AutoRTFM::TBlockAllocator::TBlockAllocator(TBlockAllocator &&)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1183799"></a>

## AutoRTFM::TBlockAllocator::TBlockAllocator

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 73 · prototype

```
AutoRTFM::TBlockAllocator::TBlockAllocator(const TBlockAllocator &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1183800"></a>

## AutoRTFM::TBlockAllocator::operator =

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 74 · prototype

```
TBlockAllocator & AutoRTFM::TBlockAllocator::operator =(const TBlockAllocator &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1183801"></a>

## AutoRTFM::TBlockAllocator::operator =

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 75 · prototype

```
TBlockAllocator & AutoRTFM::TBlockAllocator::operator =(TBlockAllocator &&)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1183802"></a>

## AutoRTFM::TBlockAllocator::FBlockHeader::New

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 90 · function

```
FBlockHeader * AutoRTFM::TBlockAllocator::FBlockHeader::New(FBlockHeader * Prev,size_t BlockDataSize)
```

AST · строки 90–94

```
92 Объявляет — void* Memory = FAllocator::Allocate(sizeof(FBlockHeader) + BlockDataSize, BlockAlignment);
93 Возвращает new (Memory) FBlockHeader{Prev, BlockDataSize}
```

<a id="sym-1183803"></a>

## AutoRTFM::TBlockAllocator::FBlockHeader::TotalSize

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 97 · function

```
size_t AutoRTFM::TBlockAllocator::FBlockHeader::TotalSize() const
```

AST · строки 97–100

```
99 Возвращает sizeof(FBlockHeader) + BlockDataSize
```

<a id="sym-1183804"></a>

## AutoRTFM::TBlockAllocator::FBlockHeader::TryAllocate

Source/Runtime/AutoRTFM/Private/BlockAllocator.h, строка 104 · function

```
void * AutoRTFM::TBlockAllocator::FBlockHeader::TryAllocate(size_t Size,size_t Alignment)
```

AST · строки 104–116

```
106 Объявляет — std::byte* const BlockDataStart = reinterpret_cast<std::byte*>(this) + sizeof(FBlockHeader);
107 Объявляет — std::byte* const BlockDataEnd = BlockDataStart + BlockDataSize;
108 Объявляет — std::byte* const Ptr = reinterpret_cast<std::byte*>(AlignUp(reinterpret_cast<uintptr_t>(NextAllocation), Alignment));
109 Объявляет — std::byte* const End = Ptr + Size;
110 Если (End > BlockDataEnd || /* overflow */ AUTORTFM_UNLIKELY(End < BlockDataStart))
112   Возвращает nullptr
114 Записывает в NextAllocation значение End
115 Возвращает Ptr
```

<a id="sym-1183805"></a>

## AutoRTFM::FCallNest::FCallNest

Source/Runtime/AutoRTFM/Private/CallNest.h, строка 18 · function

```
AutoRTFM::FCallNest::FCallNest(FCallNest * Parent,TransactionID Transaction)
```

AST · строки 18–18

```
18 Инициализирует — : Parent(Parent), Transaction(Transaction)
18 Пустое тело функции.
```

<a id="sym-1183806"></a>

## AutoRTFM::FCallNest::Try

Source/Runtime/AutoRTFM/Private/CallNest.h, строка 27 · prototype

```
ETransactionStatus AutoRTFM::FCallNest::Try(const TTryFunctor & TryFunctor)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183807)

Комментарий исходника

```
Whether this succeeded or not is reflected in Context::GetStatus().
```

<a id="sym-1183807"></a>

## AutoRTFM::FCallNest::Try

Source/Runtime/AutoRTFM/Private/CallNestInlines.h, строка 13 · function

```
ETransactionStatus AutoRTFM::FCallNest::Try(const TTryFunctor & TryFunctor)
```

AST · строки 13–23

```
15 Вызывает AbortJump.TryCatch( [&]() { TryFunctor(); AUTORTFM_ASSERT(Status == ETransactionStatus::Executing); }, [&]() { AUTORTFM_ASSERT(Status != ETransactionStatus::Executing); })
22 Возвращает Status
```

<a id="sym-1183808"></a>

## AutoRTFM::FCallNest::Try::__anon189122010102

Source/Runtime/AutoRTFM/Private/CallNestInlines.h, строка 17 · function

```
AutoRTFM::FCallNest::Try::__anon189122010102()
```

Лямбда AST · строки 17–20

```
16 Захват лямбды — [&]
18 Вызывает TryFunctor()
19 Вызывает AUTORTFM_ASSERT(Status == ETransactionStatus::Executing)
```

<a id="sym-1183809"></a>

## AutoRTFM::FCallNest::Try::__anon189122010202

Source/Runtime/AutoRTFM/Private/CallNestInlines.h, строка 21 · function

```
AutoRTFM::FCallNest::Try::__anon189122010202()
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — [&]
21 Вызывает AUTORTFM_ASSERT(Status != ETransactionStatus::Executing)
```

<a id="sym-1183810"></a>

## AutoRTFM::TCallstackTree::Add

Source/Runtime/AutoRTFM/Private/CallstackTree.h, строка 33 · function

```
FHandle AutoRTFM::TCallstackTree::Add(size_t NumFrames,autortfm_callstack_frame const * Frames)
```

AST · строки 33–56

```
35 Объявляет — FHandle Parent = InvalidHandle;
36 Объявляет — FHandle Handle = InvalidHandle;
37 Объявляет — size_t I = NumFrames;
38 Цикл с условием — while (I--)
40   Объявляет — FEntry const Entry{Parent, Frames[I]};
41   Если (auto It = Lookup.find(Entry); It != Lookup.end())
43     Записывает в Handle значение *It
45   Иначе
47     Вызывает Entries.Push(Entry)
48     Вызывает AUTORTFM_ASSERT_DEBUG(Entries.Num() <= MaxHandle)
49     Записывает в Handle значение static_cast<FHandle>(Entries.Num())
50     Вызывает Lookup.emplace_hint(It, Handle)
53   Записывает в Parent значение Handle
55 Возвращает Handle
```

<a id="sym-1183811"></a>

## AutoRTFM::TCallstackTree::Get

Source/Runtime/AutoRTFM/Private/CallstackTree.h, строка 59 · function

```
FCallstack AutoRTFM::TCallstackTree::Get(FHandle Handle) const
```

AST · строки 59–69

```
61 Объявляет — FCallstack StackTrace;
62 Цикл с условием — while (Handle != InvalidHandle)
64   Объявляет — FEntry const& Entry = Entries[Handle - 1];
65   Вызывает StackTrace.Push(Entry.Frame)
66   Записывает в Handle значение Entry.Parent
68 Возвращает StackTrace
```

<a id="sym-1183812"></a>

## AutoRTFM::TCallstackTree::FEntry::operator ==

Source/Runtime/AutoRTFM/Private/CallstackTree.h, строка 77 · prototype

```
bool AutoRTFM::TCallstackTree::FEntry::operator ==(const FEntry &) const
```

Явное объявление · строки 77–77

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1183813"></a>

## AutoRTFM::TCallstackTree::FHasher::operator ()

Source/Runtime/AutoRTFM/Private/CallstackTree.h, строка 86 · function

```
size_t AutoRTFM::TCallstackTree::FHasher::operator ()(const FEntry & Entry) const
```

AST · строки 86–89

```
88 Возвращает (Entry.Parent * 31) ^ Entry.Frame
```

<a id="sym-1183814"></a>

## AutoRTFM::TCallstackTree::FHasher::operator ()

Source/Runtime/AutoRTFM/Private/CallstackTree.h, строка 90 · function

```
size_t AutoRTFM::TCallstackTree::FHasher::operator ()(FHandle Handle) const
```

AST · строки 90–94

```
92 Объявляет — const FEntry& Entry = Entries[Handle - 1];
93 Возвращает operator()(Entry)
```

<a id="sym-1183815"></a>

## AutoRTFM::TCallstackTree::FEquality::operator ()

Source/Runtime/AutoRTFM/Private/CallstackTree.h, строка 101 · function

```
size_t AutoRTFM::TCallstackTree::FEquality::operator ()(const FEntry & Entry,FHandle Handle) const
```

AST · строки 101–104

```
103 Возвращает Entries[Handle - 1] == Entry
```

<a id="sym-1183816"></a>

## AutoRTFM::TCallstackTree::FEquality::operator ()

Source/Runtime/AutoRTFM/Private/CallstackTree.h, строка 105 · function

```
size_t AutoRTFM::TCallstackTree::FEquality::operator ()(FHandle Handle,const FEntry & Entry) const
```

AST · строки 105–108

```
107 Возвращает operator()(Entry, Handle)
```

<a id="sym-1183817"></a>

## AutoRTFM::TCallstackTree::FEquality::operator ()

Source/Runtime/AutoRTFM/Private/CallstackTree.h, строка 109 · function

```
size_t AutoRTFM::TCallstackTree::FEquality::operator ()(FHandle A,FHandle B) const
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 109–112

```
111 Возвращает A == B
```

<a id="sym-1183818"></a>

## AutoRTFM::autortfm_record_write

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 38 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_record_write(void * Ptr,size_t Size)
```

AST · строки 38–43

```
40 Вызывает UE_AUTORTFM_HANDLE_NULL_WRITE(Ptr)
41 Объявляет — FContext* Context = FContext::Get();
42 Вызывает Context->RecordWrite(Ptr, Size)
```

<a id="sym-1183819"></a>

## AutoRTFM::autortfm_record_write_1

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 45 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_record_write_1(void * Ptr)
```

AST · строки 45–50

```
47 Вызывает UE_AUTORTFM_HANDLE_NULL_WRITE(Ptr)
48 Объявляет — FContext* Context = FContext::Get();
49 Операция — Context->RecordWrite<1>(Ptr)
```

<a id="sym-1183820"></a>

## AutoRTFM::autortfm_record_write_2

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 52 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_record_write_2(void * Ptr)
```

AST · строки 52–57

```
54 Вызывает UE_AUTORTFM_HANDLE_NULL_WRITE(Ptr)
55 Объявляет — FContext* Context = FContext::Get();
56 Операция — Context->RecordWrite<2>(Ptr)
```

<a id="sym-1183821"></a>

## AutoRTFM::autortfm_record_write_4

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 59 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_record_write_4(void * Ptr)
```

AST · строки 59–64

```
61 Вызывает UE_AUTORTFM_HANDLE_NULL_WRITE(Ptr)
62 Объявляет — FContext* Context = FContext::Get();
63 Операция — Context->RecordWrite<4>(Ptr)
```

<a id="sym-1183822"></a>

## AutoRTFM::autortfm_record_write_8

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 66 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_record_write_8(void * Ptr)
```

AST · строки 66–71

```
68 Вызывает UE_AUTORTFM_HANDLE_NULL_WRITE(Ptr)
69 Объявляет — FContext* Context = FContext::Get();
70 Операция — Context->RecordWrite<8>(Ptr)
```

<a id="sym-1183823"></a>

## AutoRTFM::autortfm_record_masked_write

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 73 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_record_masked_write(void * Ptr,uintptr_t Mask,int NumMaskBits,int ValueSizeBytes)
```

AST · строки 73–88

```
76 Вызывает UE_AUTORTFM_HANDLE_NULL_WRITE(Ptr)
78 Объявляет — char* IncrementablePtr = static_cast<char*>(Ptr);
79 Цикл — for (int i = 0; i < NumMaskBits; i++)
81   Если (Mask & (1u << i))
83     Вызывает autortfm_record_write(IncrementablePtr, ValueSizeBytes)
86   Обновляет IncrementablePtr операцией += с ValueSizeBytes
```

<a id="sym-1183824"></a>

## AutoRTFM::AutoRTFMExtractAddressSpaceFromAddress

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 93 · function

```
uint32 AutoRTFM::AutoRTFMExtractAddressSpaceFromAddress(uint64 Address)
```

AST · строки 93–96

```
95 Возвращает (uint32)((Address >> 56) & 0x0F)
```

<a id="sym-1183825"></a>

## AutoRTFM::AutoRTFMIsPointerNegative

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 98 · function

```
bool AutoRTFM::AutoRTFMIsPointerNegative(const void * InPointer)
```

AST · строки 98–108

```
100 Операция — union { int64 Address; const void* Pointer; }
106 Записывает в Pointer значение InPointer
107 Возвращает Address < 0
```

<a id="sym-1183826"></a>

## AutoRTFM::autortfm_redirected_load

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 110 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_redirected_load(uint32 AddressSpace,void * DestPointer,uint64 Size,uint64 SourceAddress,bool bWillWriteHint)
```

AST · строки 110–115

```
113 Вызывает ForTheRuntime::RedirectedLoad(AddressSpace ? AddressSpace : AutoRTFMExtractAddressSpaceFromAddress(SourceAddress), DestPointer, Size, SourceAddress, bWillWriteHint)
```

<a id="sym-1183827"></a>

## AutoRTFM::autortfm_redirected_load_8

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 117 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN uint64 AutoRTFM::autortfm_redirected_load_8(uint32 AddressSpace,uint64 SourceAddress,bool bWillWriteHint)
```

AST · строки 117–124

```
120 Объявляет — uint64 Result = 0;
121 Вызывает ForTheRuntime::RedirectedLoad8( AddressSpace ? AddressSpace : AutoRTFMExtractAddressSpaceFromAddress(SourceAddress), &Result, SourceAddress, bWillWriteHint)
123 Возвращает Result
```

<a id="sym-1183828"></a>

## AutoRTFM::autortfm_redirected_load_4

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 126 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN uint32 AutoRTFM::autortfm_redirected_load_4(uint32 AddressSpace,uint64 SourceAddress,bool bWillWriteHint)
```

AST · строки 126–133

```
129 Объявляет — uint32 Result = 0;
130 Вызывает ForTheRuntime::RedirectedLoad4( AddressSpace ? AddressSpace : AutoRTFMExtractAddressSpaceFromAddress(SourceAddress), &Result, SourceAddress, bWillWriteHint)
132 Возвращает Result
```

<a id="sym-1183829"></a>

## AutoRTFM::autortfm_redirected_load_2

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 135 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN uint16 AutoRTFM::autortfm_redirected_load_2(uint32 AddressSpace,uint64 SourceAddress,bool bWillWriteHint)
```

AST · строки 135–142

```
138 Объявляет — uint16 Result = 0;
139 Вызывает ForTheRuntime::RedirectedLoad2( AddressSpace ? AddressSpace : AutoRTFMExtractAddressSpaceFromAddress(SourceAddress), &Result, SourceAddress, bWillWriteHint)
141 Возвращает Result
```

<a id="sym-1183830"></a>

## AutoRTFM::autortfm_redirected_load_1

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 144 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN uint8 AutoRTFM::autortfm_redirected_load_1(uint32 AddressSpace,uint64 SourceAddress,bool bWillWriteHint)
```

AST · строки 144–151

```
147 Объявляет — uint8 Result = 0;
148 Вызывает ForTheRuntime::RedirectedLoad1( AddressSpace ? AddressSpace : AutoRTFMExtractAddressSpaceFromAddress(SourceAddress), &Result, SourceAddress, bWillWriteHint)
150 Возвращает Result
```

<a id="sym-1183831"></a>

## AutoRTFM::autortfm_redirected_store

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 153 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_redirected_store(uint32 AddressSpace,uint64 DestAddress,uint64 Size,const void * SourcePointer)
```

AST · строки 153–158

```
156 Вызывает ForTheRuntime::RedirectedStore( AddressSpace ? AddressSpace : AutoRTFMExtractAddressSpaceFromAddress(DestAddress), DestAddress, Size, SourcePointer)
```

<a id="sym-1183832"></a>

## AutoRTFM::autortfm_redirected_store_8

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 160 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_redirected_store_8(uint32 AddressSpace,uint64 DestAddress,uint64 Value)
```

AST · строки 160–165

```
163 Вызывает ForTheRuntime::RedirectedStore8( AddressSpace ? AddressSpace : AutoRTFMExtractAddressSpaceFromAddress(DestAddress), DestAddress, &Value)
```

<a id="sym-1183833"></a>

## AutoRTFM::autortfm_redirected_store_4

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 167 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_redirected_store_4(uint32 AddressSpace,uint64 DestAddress,uint32 Value)
```

AST · строки 167–172

```
170 Вызывает ForTheRuntime::RedirectedStore4( AddressSpace ? AddressSpace : AutoRTFMExtractAddressSpaceFromAddress(DestAddress), DestAddress, &Value)
```

<a id="sym-1183834"></a>

## AutoRTFM::autortfm_redirected_store_2

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 174 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_redirected_store_2(uint32 AddressSpace,uint64 DestAddress,uint16 Value)
```

AST · строки 174–179

```
177 Вызывает ForTheRuntime::RedirectedStore2( AddressSpace ? AddressSpace : AutoRTFMExtractAddressSpaceFromAddress(DestAddress), DestAddress, &Value)
```

<a id="sym-1183835"></a>

## AutoRTFM::autortfm_redirected_store_1

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 181 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API AUTORTFM_NO_ASAN void AutoRTFM::autortfm_redirected_store_1(uint32 AddressSpace,uint64 DestAddress,uint8 Value)
```

AST · строки 181–186

```
184 Вызывает ForTheRuntime::RedirectedStore1( AddressSpace ? AddressSpace : AutoRTFMExtractAddressSpaceFromAddress(DestAddress), DestAddress, &Value)
```

<a id="sym-1183836"></a>

## AutoRTFM::autortfm_lookup_function

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 189 · function

```
void * AutoRTFM::autortfm_lookup_function(void * OriginalFunction,const char * Where)
```

AST · строки 189–193

```
191 Вызывает AutoRTFM::UnreachableIfClosed()
192 Возвращает FunctionMapLookup(OriginalFunction, Where)
```

<a id="sym-1183837"></a>

## AutoRTFM::autortfm_memcpy

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 195 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::autortfm_memcpy(void * Dst,const void * Src,size_t Size)
```

AST · строки 195–199

```
197 Объявляет — FContext* Context = FContext::Get();
198 Вызывает Memcpy(Dst, Src, Size, Context)
```

<a id="sym-1183838"></a>

## AutoRTFM::autortfm_memmove

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 201 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::autortfm_memmove(void * Dst,const void * Src,size_t Size)
```

AST · строки 201–205

```
203 Объявляет — FContext* Context = FContext::Get();
204 Вызывает Memmove(Dst, Src, Size, Context)
```

<a id="sym-1183839"></a>

## AutoRTFM::autortfm_memset

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 207 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::autortfm_memset(void * Dst,int Value,size_t Size)
```

AST · строки 207–211

```
209 Объявляет — FContext* Context = FContext::Get();
210 Вызывает Memset(Dst, Value, Size, Context)
```

<a id="sym-1183840"></a>

## AutoRTFM::autortfm_memmove_redirectable_impl

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 214 · function

```
AUTORTFM_INTERNAL void AutoRTFM::autortfm_memmove_redirectable_impl(void * Dst,const void * Src,size_t Size)
```

AST · строки 214–303

```
216 Объявляет — int8 MoveBackwards = (Src < Dst);
218 Объявляет — uint8* DstCursor = (uint8*)Dst;
219 Объявляет — uint8* SrcCursor = (uint8*)Src;
221 Если (MoveBackwards)
223   Обновляет DstCursor операцией += с Size
224   Обновляет SrcCursor операцией += с Size
227 Цикл с условием — while (Size >= 8)
229   Объявляет — uint64 Data = 0;
232   Если (MoveBackwards)
234     Обновляет DstCursor операцией -= с 8
235     Обновляет SrcCursor операцией -= с 8
238   Если (bSrcIsRedirected)
240     Записывает в Data значение autortfm_redirected_load_8(0, (uint64)SrcCursor, false)
242   Иначе
245     Вызывает memcpy(&Data, SrcCursor, 8)
248   Если (bDstIsRedirected)
250     Вызывает autortfm_redirected_store_8(0, (uint64)DstCursor, Data)
252   Иначе
255     Вызывает memcpy(DstCursor, &Data, 8)
258   Если (!MoveBackwards)
260     Обновляет DstCursor операцией += с 8
261     Обновляет SrcCursor операцией += с 8
264   Обновляет Size операцией -= с 8
267 Цикл с условием — while (Size > 0)
269   Объявляет — uint8 Data = 0;
271   Если (MoveBackwards)
273     Обновляет DstCursor операцией -= с 1
274     Обновляет SrcCursor операцией -= с 1
277   Если (bSrcIsRedirected)
279     Записывает в Data значение autortfm_redirected_load_1(0, (uint64)SrcCursor, false)
281   Иначе
283     Записывает в Data значение *SrcCursor
286   Если (bDstIsRedirected)
288     Вызывает autortfm_redirected_store_1(0, (uint64)DstCursor, Data)
290   Иначе
292     Записывает в *DstCursor значение Data
295   Если (!MoveBackwards)
297     Обновляет DstCursor операцией += с 1
298     Обновляет SrcCursor операцией += с 1
301   Обновляет Size операцией -= с 1
```

<a id="sym-1183841"></a>

## AutoRTFM::autortfm_memset_redirectable_impl

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 306 · function

```
AUTORTFM_INTERNAL void AutoRTFM::autortfm_memset_redirectable_impl(void * Dst,uint8 Value,size_t Size)
```

AST · строки 306–344

```
308 Объявляет — uint8* DstCursor = (uint8*)Dst;
310 Объявляет — uint64 Data8 = ((uint64)Value) * 0x0101010101010101ull;
312 Цикл с условием — while (Size >= 8)
314   Если (bDstIsRedirected)
316     Вызывает autortfm_redirected_store_8(0, (uint64)DstCursor, Data8)
318   Иначе
321     Вызывает memcpy(DstCursor, &Data8, 8)
324   Обновляет DstCursor операцией += с 8
325   Обновляет Size операцией -= с 8
328 Цикл с условием — while (Size > 0)
330   Объявляет — uint8 Data = Value;
332   Если (bDstIsRedirected)
334     Вызывает autortfm_redirected_store_1(0, (uint64)DstCursor, Data)
336   Иначе
338     Записывает в *DstCursor значение Data
341   Обновляет DstCursor операцией += с 1
342   Обновляет Size операцией -= с 1
```

<a id="sym-1183842"></a>

## AutoRTFM::autortfm_memmove_redirectable

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 346 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::autortfm_memmove_redirectable(void * Dst,const void * Src,size_t Size)
```

AST · строки 346–377

```
348 Объявляет — FContext* Context = FContext::Get();
350 Объявляет — bool bDstIsRedirected = AutoRTFMIsPointerNegative(Dst);
351 Объявляет — bool bSrcIsRedirected = AutoRTFMIsPointerNegative(Src);
353 Если (bDstIsRedirected)
355   Если (bSrcIsRedirected)
357     Вызывает autortfm_memmove_redirectable_impl<true, true>(Dst, Src, Size)
359   Иначе
361     Вызывает autortfm_memmove_redirectable_impl<true, false>(Dst, Src, Size)
364 Иначе
366   Вызывает Context->RecordWrite(Dst, Size)
368   Если (bSrcIsRedirected)
370     Вызывает autortfm_memmove_redirectable_impl<false, true>(Dst, Src, Size)
372   Иначе
374     Вызывает autortfm_memmove_redirectable_impl<false, false>(Dst, Src, Size)
```

<a id="sym-1183843"></a>

## AutoRTFM::autortfm_memcpy_redirectable

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 379 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::autortfm_memcpy_redirectable(void * Dst,const void * Src,size_t Size)
```

Передаёт управление autortfm_memmove_redirectable с аргументами Dst, Src, Size. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает autortfm_memmove_redirectable(Dst, Src, Size)
```

<a id="sym-1183844"></a>

## AutoRTFM::autortfm_memset_redirectable

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 384 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::autortfm_memset_redirectable(void * Dst,int Value,size_t Size)
```

AST · строки 384–399

```
386 Объявляет — FContext* Context = FContext::Get();
388 Объявляет — bool bDstIsRedirected = AutoRTFMIsPointerNegative(Dst);
390 Если (bDstIsRedirected)
392   Вызывает autortfm_memset_redirectable_impl<true>(Dst, (uint8)Value, Size)
394 Иначе
396   Вызывает Context->RecordWrite(Dst, Size)
397   Вызывает autortfm_memset_redirectable_impl<false>(Dst, (uint8)Value, Size)
```

<a id="sym-1183845"></a>

## AutoRTFM::autortfm_unreachable

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 401 · function

```
void AutoRTFM::autortfm_unreachable(const char * Message)
```

AST · строки 401–405

```
403 Вызывает AUTORTFM_REPORT_ERROR("AutoRTFM Unreachable: %s", Message)
404 Вызывает __builtin_unreachable()
```

<a id="sym-1183846"></a>

## AutoRTFM::autortfm_llvm_fail

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 407 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::autortfm_llvm_fail(const char * Message)
```

AST · строки 407–417

```
409 Если (Message)
411   Вызывает AUTORTFM_REPORT_ERROR("AutoRTFM LLVM Failure: %s", Message)
413 Иначе
415   Вызывает AUTORTFM_REPORT_ERROR("AutoRTFM LLVM Failure")
```

<a id="sym-1183847"></a>

## AutoRTFM::autortfm_llvm_missing_function

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 419 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::autortfm_llvm_missing_function()
```

AST · строки 419–432

```
421 Если (ForTheRuntime::GetInternalAbortAction() == ForTheRuntime::EAutoRTFMInternalAbortActionState::Crash)
423   Вызывает AUTORTFM_FATAL("Transaction failing because of missing function")
425 Иначе
427   Вызывает AUTORTFM_ENSURE_MSG(!ForTheRuntime::GetEnsureOnInternalAbort(), "Transaction failing because of missing function")
430 Объявляет — FContext* Context = FContext::Get();
431 Вызывает Context->AbortTransactionAndThrow(ETransactionStatus::AbortedByLanguage)
```

<a id="sym-1183848"></a>

## AutoRTFM::autortfm_called_no_autortfm

Source/Runtime/AutoRTFM/Private/CompilerInterface.cpp, строка 434 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_FORCENOINLINE UE_AUTORTFM_API void AutoRTFM::autortfm_called_no_autortfm()
```

Передаёт управление AUTORTFM_FATAL с аргументами "inlined UE_AUTORTFM_NOAUTORTFM function called from the closed". Сам вызов записан как отдельная инструкция.

AST · строки 434–437

```
436 Вызывает AUTORTFM_FATAL("inlined UE_AUTORTFM_NOAUTORTFM function called from the closed")
```

<a id="sym-1183849"></a>

## AutoRTFM::FContext::Create

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 28 · function

```
FContext * AutoRTFM::FContext::Create()
```

AST · строки 28–34

```
30 Вызывает AUTORTFM_ENSURE(Instance == nullptr)
31 Объявляет — void* Memory = FAllocator::Allocate(sizeof(FContext), alignof(FContext));
32 Записывает в Instance значение new (Memory) FContext()
33 Возвращает Instance
```

<a id="sym-1183850"></a>

## AutoRTFM::FContext::Destroy

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 36 · function

```
void AutoRTFM::FContext::Destroy()
```

AST · строки 36–50

```
38 Если (FContext* Context = Instance)
42   Записывает в Instance значение nullptr
43   Вызывает Context->~FContext()
44   Вызывает FAllocator::Free(Context, sizeof(FContext))
46 Иначе
48   Вызывает AUTORTFM_FATAL("FContext::Destroy() called twice")
```

<a id="sym-1183851"></a>

## AutoRTFM::FContext::~FContext

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 52 · function

```
AutoRTFM::FContext::~FContext()
```

AST · строки 52–60

```
54 Ветка препроцессора — #if AUTORTFM_SANITIZER
55   Если (size_t NumSanitizerIssues = Sanitizer::NumberOfIssuesFound())
57     Вызывает AUTORTFM_WARN("AutoRTFMSan: %zu sanitizer issues detected", NumSanitizerIssues)
```

<a id="sym-1183852"></a>

## AutoRTFM::FContext::StartTransaction

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 62 · function

```
void AutoRTFM::FContext::StartTransaction()
```

AST · строки 62–70

```
64 Вызывает AUTORTFM_ASSERT(Status == EContextStatus::OnTrack)
65 Вызывает AUTORTFM_ENSURE_MSG(CurrentMaterializedTransaction, "FContext::StartTransaction() cannot be used for the outermost transaction")
67 Обновляет NumDeferredTransactions операцией += с 1
69 Вызывает IncrementNumTransactionsStartedMetric()
```

<a id="sym-1183853"></a>

## AutoRTFM::FContext::MaterializeDeferredTransactions

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 72 · function

```
void AutoRTFM::FContext::MaterializeDeferredTransactions()
```

AST · строки 72–86

```
74 Если (uint64_t NumToAllocate = NumDeferredTransactions; NumToAllocate > 0)
77   Вызывает AUTORTFM_ASSERT(Status == EContextStatus::OnTrack)
78   Вызывает AUTORTFM_ENSURE_MSG(CurrentMaterializedTransaction, "FContext::MaterializeDeferredTransactions() can only be called within a scoped transaction")
80   Записывает в NumDeferredTransactions значение 0
81   Цикл — for (uint64_t I = 0; I < NumToAllocate; ++I)
83     Вызывает PushTransaction(CurrentMaterializedTransaction->GetStackRange())
```

<a id="sym-1183854"></a>

## AutoRTFM::FContext::CommitTransaction

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 88 · function

```
void AutoRTFM::FContext::CommitTransaction()
```

AST · строки 88–109

```
90 Вызывает AUTORTFM_ASSERT(Status == EContextStatus::OnTrack)
92 Вызывает IncrementNumTransactionsCommittedMetric()
94 Если (NumDeferredTransactions)
96   Операция — NumDeferredTransactions--
97   Завершает вызов без значения
100 Вызывает AUTORTFM_ASSERT(CurrentMaterializedTransaction)
102 Записывает в Status значение EContextStatus::Committing
104 Вызывает SetCallNestTransactionNonCascadingStatus(ETransactionStatus::Committed)
105 Вызывает CurrentMaterializedTransaction->Commit()
106 Вызывает PopTransaction()
108 Записывает в Status значение EContextStatus::OnTrack
```

<a id="sym-1183855"></a>

## AutoRTFM::FContext::AbortTransaction

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 111 · function

```
void AutoRTFM::FContext::AbortTransaction(ETransactionStatus Reason)
```

AST · строки 111–179

```
113 Вызывает AUTORTFM_ASSERT(Status == EContextStatus::OnTrack)
114 Вызывает AUTORTFM_ASSERT(HasAborted(Reason))
115 Вызывает AUTORTFM_ASSERT(CurrentMaterializedTransaction)
117 Выбор ветви — switch (Reason)
119   Ветка ETransactionStatus::AbortedByLanguage
120     Вызывает IncrementNumTransactionalViolationsMetric()
121     Выходит из ближайшего цикла или switch — break;
122   Ветка ETransactionStatus::AbortedByRequest
123     Вызывает IncrementNumRequestedAbortsMetric()
124     Выходит из ближайшего цикла или switch — break;
125   Ветка ETransactionStatus::AbortedByCascadingAbort
126     Вызывает IncrementNumRequestedCascadingAbortsMetric()
127     Выходит из ближайшего цикла или switch — break;
128   Ветка ETransactionStatus::AbortedByCascadingRetry
129     Вызывает IncrementNumRequestedCascadingRetriesMetric()
130     Выходит из ближайшего цикла или switch — break;
131     Операция — [[unlikely]] default: AUTORTFM_FATAL("invalid Reason in AbortTransaction: %d", static_cast<int>(Reason)); break;
136 Записывает в Status значение EContextStatus::Aborting
138 Если (IsCascading(Reason))
141   Вызывает SetCallNestTransactionCascadingStatus(Reason)
144   Вызывает IncrementNumTransactionsAbortedMetric(NumDeferredTransactions)
145   Записывает в NumDeferredTransactions значение 0
148   Цикл с условием — while (CurrentMaterializedTransaction)
150     Вызывает IncrementNumTransactionsAbortedMetric()
151     Вызывает CurrentMaterializedTransaction->Abort()
152     Вызывает PopTransaction()
155   Записывает в Status значение EContextStatus::Unwinding
157 Иначе
159   Если (NumDeferredTransactions > 0)
162     Операция — NumDeferredTransactions--
163     Вызывает IncrementNumTransactionsAbortedMetric()
165   Иначе
169     Вызывает SetCallNestTransactionNonCascadingStatus(Reason)
172     Вызывает IncrementNumTransactionsAbortedMetric()
173     Вызывает CurrentMaterializedTransaction->Abort()
174     Вызывает PopTransaction()
177   Записывает в Status значение EContextStatus::OnTrack
```

<a id="sym-1183856"></a>

## AutoRTFM::FContext::SetCallNestTransactionCascadingStatus

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 181 · function

```
void AutoRTFM::FContext::SetCallNestTransactionCascadingStatus(ETransactionStatus TransactionStatus)
```

AST · строки 181–188

```
183 Вызывает AUTORTFM_ASSERT_DEBUG(IsCascading(TransactionStatus))
184 Цикл — for (FCallNest* Nest = CurrentNest; Nest; Nest = Nest->Parent)
186   Записывает в Nest->Status значение TransactionStatus
```

<a id="sym-1183857"></a>

## AutoRTFM::FContext::SetCallNestTransactionNonCascadingStatus

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 190 · function

```
void AutoRTFM::FContext::SetCallNestTransactionNonCascadingStatus(ETransactionStatus TransactionStatus)
```

AST · строки 190–202

```
192 Вызывает AUTORTFM_ASSERT_DEBUG(!IsCascading(TransactionStatus))
193 Вызывает AUTORTFM_ASSERT(CurrentMaterializedTransaction)
195 Цикл — for (FCallNest* Nest = CurrentNest; Nest; Nest = Nest->Parent)
197   Если (Nest->Transaction == CurrentMaterializedTransaction->Identifier())
199     Записывает в Nest->Status значение TransactionStatus
```

<a id="sym-1183858"></a>

## AutoRTFM::FContext::AbortTransactionAndThrow

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 204 · function

```
void AutoRTFM::FContext::AbortTransactionAndThrow(ETransactionStatus Reason)
```

AST · строки 204–208

```
206 Вызывает AbortTransaction(Reason)
207 Вызывает Throw()
```

<a id="sym-1183859"></a>

## AutoRTFM::FContext::CallClosedNest

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 210 · function

```
ETransactionStatus AutoRTFM::FContext::CallClosedNest(void (* ClosedFunction)(void * Arg),void * Arg)
```

AST · строки 210–222

```
212 Объявляет — FTransaction* const Transaction = GetCurrentTransaction();
213 Вызывает AUTORTFM_ASSERT(Transaction != nullptr)
215 Вызывает PushCallNest()
217 Объявляет — ETransactionStatus TransactionStatus = CurrentNest->Try([&] { ClosedFunction(Arg); });
219 Вызывает PopCallNest()
221 Возвращает TransactionStatus
```

<a id="sym-1183860"></a>

## AutoRTFM::FContext::CallClosedNest::__anon374758b90102

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 217 · function

```
AutoRTFM::FContext::CallClosedNest::__anon374758b90102
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — [&]
217 Вызывает ClosedFunction(Arg)
```

<a id="sym-1183861"></a>

## AutoRTFM::FContext::PushCallNest

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 224 · function

```
void AutoRTFM::FContext::PushCallNest()
```

AST · строки 224–228

```
226 Вызывает MaterializeDeferredTransactions()
227 Записывает в CurrentNest значение CallNestPool.Take(CurrentNest, CurrentMaterializedTransaction->Identifier())
```

<a id="sym-1183862"></a>

## AutoRTFM::FContext::PopCallNest

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 230 · function

```
void AutoRTFM::FContext::PopCallNest()
```

AST · строки 230–237

```
232 Вызывает AUTORTFM_ASSERT(CurrentNest != nullptr)
233 Объявляет — FCallNest* OldCallNest = CurrentNest;
234 Записывает в CurrentNest значение CurrentNest->Parent
236 Вызывает CallNestPool.Return(OldCallNest)
```

<a id="sym-1183863"></a>

## AutoRTFM::FContext::PushTransaction

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 239 · function

```
FTransaction * AutoRTFM::FContext::PushTransaction(FStackRange StackRange)
```

AST · строки 239–251

```
241 Вызывает AUTORTFM_ASSERT(NumDeferredTransactions == 0)
243 Объявляет — FTransaction* NewTransaction = TransactionPool.Take(this);
244 Вызывает NewTransaction->Initialize( /* Parent */ CurrentMaterializedTransaction, /* StackRange */ StackRange)
248 Записывает в CurrentMaterializedTransaction значение NewTransaction
250 Возвращает NewTransaction
```

<a id="sym-1183864"></a>

## AutoRTFM::FContext::PopTransaction

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 253 · function

```
void AutoRTFM::FContext::PopTransaction()
```

AST · строки 253–260

```
255 Вызывает AUTORTFM_ASSERT(NumDeferredTransactions == 0)
256 Вызывает AUTORTFM_ASSERT(CurrentMaterializedTransaction != nullptr)
257 Объявляет — FTransaction* OldTransaction = CurrentMaterializedTransaction;
258 Записывает в CurrentMaterializedTransaction значение CurrentMaterializedTransaction->GetParent()
259 Вызывает TransactionPool.Return(OldTransaction)
```

<a id="sym-1183865"></a>

## AutoRTFM::FContext::GetThreadStackRange

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 262 · function

```
AutoRTFM::FStackRange AutoRTFM::FContext::GetThreadStackRange()
```

AST · строки 262–301

```
267 Объявляет — thread_local FStackRange CachedStackRange = [] { FStackRange Stack; #if AUTORTFM_PLATFORM_WINDOWS GetCurrentThreadStackLimits(reinterpret_cast<PULONG_PTR>(&Stack.Low), reinterpret_cast<PULONG_PTR>(&Stack.High)); #elif defined(__APPLE__) Stack.High = pthread_get_stackaddr_np(pthread_self()); size_t StackSize = pthread_get_stacksize_np(pthread_self()); Stack.Low = static_cast<char*>(Stack.High) - StackSize; #else pthread_attr_t Attr{}; { const int Error = pthread_getattr_np(pthread_self(), &Attr); AUTORTFM_ASSERT(0 == Error); } Stack.Low = 0; size_t StackSize = 0; pthread_attr_getstack(&Attr, &Stack.Low, &StackSize); Stack.High = static_cast<char*>(Stack.Low) + StackSize; { const int Error = pthread_attr_destroy(&Attr); AUTORTFM_ASSERT(0 == Error); } #endif AUTORTFM_ASSERT(Stack.High > Stack.Low); return Stack; }();
300 Возвращает CachedStackRange
```

<a id="sym-1183866"></a>

## AutoRTFM::FContext::GetThreadStackRange::__anon374758b90202

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 268 · function

```
AutoRTFM::FContext::GetThreadStackRange::__anon374758b90202
```

Лямбда AST · строки 268–298

```
267 Захват лямбды — []
269 Объявляет — FStackRange Stack;
271 Ветка препроцессора — #if AUTORTFM_PLATFORM_WINDOWS
272   Вызывает GetCurrentThreadStackLimits(reinterpret_cast<PULONG_PTR>(&Stack.Low), reinterpret_cast<PULONG_PTR>(&Stack.High))
273   Ветка препроцессора — #elif defined(__APPLE__)
274     Записывает в Stack.High значение pthread_get_stackaddr_np(pthread_self())
275     Объявляет — size_t StackSize = pthread_get_stacksize_np(pthread_self());
276     Записывает в Stack.Low значение static_cast<char*>(Stack.High) - StackSize
277     Ветка препроцессора — #else
278       Объявляет — pthread_attr_t Attr{};
281       Объявляет — const int Error = pthread_getattr_np(pthread_self(), &Attr);
282       Вызывает AUTORTFM_ASSERT(0 == Error)
285       Записывает в Stack.Low значение 0
286       Объявляет — size_t StackSize = 0;
287       Вызывает pthread_attr_getstack(&Attr, &Stack.Low, &StackSize)
288       Записывает в Stack.High значение static_cast<char*>(Stack.Low) + StackSize
291       Объявляет — const int Error = pthread_attr_destroy(&Attr);
292       Вызывает AUTORTFM_ASSERT(0 == Error)
296 Вызывает AUTORTFM_ASSERT(Stack.High > Stack.Low)
297 Возвращает Stack
```

<a id="sym-1183867"></a>

## AutoRTFM::FContext::FAutoCommitOnException::FAutoCommitOnException

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 309 · function

```
AutoRTFM::FContext::FAutoCommitOnException::FAutoCommitOnException(FContext & Context)
```

AST · строки 309–309

```
309 Инициализирует — : Context{Context}
309 Пустое тело функции.
```

<a id="sym-1183868"></a>

## AutoRTFM::FContext::FAutoCommitOnException::~FAutoCommitOnException

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 314 · function

```
AutoRTFM::FContext::FAutoCommitOnException::~FAutoCommitOnException()
```

AST · строки 314–322

```
316 Если (bEnabled)
318   Вызывает Context.CommitTransaction()
319   Вызывает Context.PopCallNest()
320   Вызывает Context.EndScopedTransaction()
```

<a id="sym-1183869"></a>

## AutoRTFM::FContext::FAutoCommitOnException::NoExceptionsRaised

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 326 · function

```
void AutoRTFM::FContext::FAutoCommitOnException::NoExceptionsRaised()
```

Выполняет присваивание bEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в bEnabled значение false
```

<a id="sym-1183870"></a>

## AutoRTFM::FContext::Transact

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 336 · function

```
ETransactionResult AutoRTFM::FContext::Transact(void (* UninstrumentedFunction)(void *),void (* InstrumentedFunction)(void *),void * Arg)
```

AST · строки 336–492

```
338 Выбор ветви — switch (Status)
340   Операция — [[unlikely]] case EContextStatus::Unwinding: return ETransactionResult::RejectedTransactDuringUnwind; [[unlikely]] case EContextStatus::Committing: return ETransactionResult::RejectedTransactDuringCommit; [[unlikely]] case EContextStatus::Aborting: return ETransactionResult::RejectedTransactDuringAbort; [[unlikely]] case EContextStatus::Retrying: return ETransactionResult::RejectedTransactDuringRetry; [[unlikely]] case EContextStatus::Completing: return ETransactionResult::RejectedTransactDuringCompletion;
351   Ветка EContextStatus::Idle
352   Ветка EContextStatus::OnTrack
353   Ветка EContextStatus::InStaticLocalInitializer
354     Выходит из ближайшего цикла или switch — break;
357 Если (!InstrumentedFunction)
359   Вызывает AUTORTFM_WARN("Could not find function in AutoRTFM::FContext::Transact")
360   Возвращает ETransactionResult::AbortedByLanguage
366 Вызывает MaterializeDeferredTransactions()
367 Вызывает AUTORTFM_ASSERT(NumDeferredTransactions == 0)
369 Вызывает IncrementNumTransactionsStartedMetric()
371 Если (CurrentMaterializedTransaction)
374   Вызывает AUTORTFM_ASSERT(Status == EContextStatus::OnTrack)
375   Вызывает AUTORTFM_ASSERT(CurrentThreadId == FThreadID::GetCurrent())
377 Иначе
380   Вызывает AUTORTFM_ASSERT(CurrentThreadId == FThreadID::Invalid)
381   Вызывает AUTORTFM_ASSERT(Status == EContextStatus::Idle)
382   Вызывает AUTORTFM_ASSERT(Stack == FStackRange{})
383   Записывает в CurrentThreadId значение FThreadID::GetCurrent()
384   Записывает в Stack значение GetThreadStackRange()
387 Объявляет — char TransactStackStart;
388 Вызывает AUTORTFM_ASSERT(Stack.Contains(&TransactStackStart))
389 Объявляет — FStackRange const StackRange{Stack.Low, &TransactStackStart};
391 Объявляет — FTransaction* const ParentTransaction = CurrentMaterializedTransaction;
393 Объявляет — ETransactionResult Result{};
395 Объявляет — bool const bShouldRetryTransaction = CurrentMaterializedTransaction ? AutoRTFM::ForTheRuntime::ShouldRetryNestedTransactionsToo() : AutoRTFM::ForTheRuntime::ShouldRetryNonNestedTransactions();
398 Объявляет — bool bTriedToRunOnce = false;
400 Цикл — for (;;)
402   Записывает в Status значение EContextStatus::OnTrack
403   Вызывает AUTORTFM_ASSERT(CurrentMaterializedTransaction == ParentTransaction)
405   Объявляет — FTransaction* const Transaction = PushTransaction(StackRange);
406   Вызывает PushCallNest()
407   Объявляет — ETransactionStatus TransactionStatus;
409   Объявляет — FAutoCommitOnException AutoCommitter{*this};
410   Записывает в TransactionStatus значение CurrentNest->Try([&]() { InstrumentedFunction(Arg); })
411   Вызывает AutoCommitter.NoExceptionsRaised()
413   Вызывает PopCallNest()
415   Если (AUTORTFM_UNLIKELY(bShouldRetryTransaction) && !bTriedToRunOnce && TransactionStatus == ETransactionStatus::Executing)
417     Вызывает AUTORTFM_ASSERT(CurrentMaterializedTransaction == Transaction)
418     Записывает в bTriedToRunOnce значение true
419     Вызывает AbortTransaction(ETransactionStatus::AbortedByRequest)
420     Если (!ParentTransaction)
422       Вызывает CallCompletionTasks()
424     Переходит к следующей итерации — continue;
427   Выбор ветви — switch (TransactionStatus)
429     Ветка ETransactionStatus::Executing
430       Вызывает AUTORTFM_ASSERT(CurrentMaterializedTransaction == Transaction)
431       Вызывает CommitTransaction()
432       Записывает в Result значение ETransactionResult::Committed
433       Выходит из ближайшего цикла или switch — break;
435     Ветка ETransactionStatus::Committed
436       Записывает в Result значение ETransactionResult::Committed
437       Выходит из ближайшего цикла или switch — break;
439     Ветка ETransactionStatus::AbortedByRequest
440       Записывает в Result значение ETransactionResult::AbortedByRequest
441       Выходит из ближайшего цикла или switch — break;
443     Ветка ETransactionStatus::AbortedByLanguage
444       Записывает в Result значение ETransactionResult::AbortedByLanguage
445       Выходит из ближайшего цикла или switch — break;
447     Ветка ETransactionStatus::AbortedByCascadingAbort
448       Вызывает AUTORTFM_ASSERT(CurrentMaterializedTransaction == nullptr)
449       Если (CurrentNest)
451         Вызывает Throw()
453       Записывает в Result значение ETransactionResult::AbortedByCascadingAbort
454       Выходит из ближайшего цикла или switch — break;
456     Ветка ETransactionStatus::AbortedByCascadingRetry
457       Вызывает AUTORTFM_ASSERT(CurrentMaterializedTransaction == nullptr)
458       Если (CurrentNest)
460         Вызывает Throw()
463       Если (!ForTheRuntime::IsAutoRTFMRuntimeEnabled())
467         Вызывает UninstrumentedFunction(Arg)
468         Записывает в Result значение ETransactionResult::Committed
469         Выходит из ближайшего цикла или switch — break;
473       Записывает в Status значение EContextStatus::Retrying
474       Вызывает CompletionTasks.Reset()
475       Вызывает RetryTasks.RemoveEachForward([](TTask<void()>& Task) { Task(); })
478       Вызывает IncrementNumTransactionsStartedMetric()
479       Переходит к следующей итерации — continue;
481     Ветка default
482       Вызывает AUTORTFM_FATAL("Invalid transaction status: %s", ToString(TransactionStatus))
483       Выходит из ближайшего цикла или switch — break;
486   Выходит из ближайшего цикла или switch — break;
489 Вызывает EndScopedTransaction()
491 Возвращает Result
```

<a id="sym-1183871"></a>

## AutoRTFM::FContext::Transact::__anon374758b90302

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 410 · function

```
AutoRTFM::FContext::Transact::__anon374758b90302()
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — [&]
410 Вызывает InstrumentedFunction(Arg)
```

<a id="sym-1183872"></a>

## AutoRTFM::FContext::Transact::__anon374758b90402

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 475 · function

```
AutoRTFM::FContext::Transact::__anon374758b90402(TTask<void()>& Task)
```

Лямбда AST · строки 475–475

```
475 Захват лямбды — []
475 Вызывает Task()
```

<a id="sym-1183873"></a>

## AutoRTFM::FContext::EndScopedTransaction

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 494 · function

```
void AutoRTFM::FContext::EndScopedTransaction()
```

AST · строки 494–504

```
496 Вызывает AUTORTFM_ASSERT(Status == EContextStatus::OnTrack || Status == EContextStatus::Unwinding)
497 Если (CurrentMaterializedTransaction == nullptr)
500   Вызывает RetryTasks.Reset()
501   Вызывает CallCompletionTasks()
502   Вызывает Reset()
```

<a id="sym-1183874"></a>

## AutoRTFM::FContext::CallCompletionTasks

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 506 · function

```
void AutoRTFM::FContext::CallCompletionTasks()
```

AST · строки 506–515

```
508 Вызывает AUTORTFM_ASSERT(CurrentMaterializedTransaction == nullptr)
509 Вызывает AUTORTFM_ASSERT(Status == EContextStatus::OnTrack || Status == EContextStatus::Unwinding)
512 Вызывает AUTORTFM_SCOPED_ASSIGNMENT(Status, EContextStatus::Completing)
513 Вызывает CompletionTasks.RemoveEachForward([](TTask<void()>& Task) { Task(); })
```

<a id="sym-1183875"></a>

## AutoRTFM::FContext::CallCompletionTasks::__anon374758b90502

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 513 · function

```
AutoRTFM::FContext::CallCompletionTasks::__anon374758b90502(TTask<void()>& Task)
```

Лямбда AST · строки 513–513

```
513 Захват лямбды — []
513 Вызывает Task()
```

<a id="sym-1183876"></a>

## AutoRTFM::FContext::Reset

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 517 · function

```
void AutoRTFM::FContext::Reset()
```

AST · строки 517–530

```
519 Вызывает AUTORTFM_ASSERT(CurrentThreadId == FThreadID::GetCurrent() || CurrentThreadId == FThreadID::Invalid)
521 Записывает в CurrentThreadId значение FThreadID::Invalid
522 Записывает в Stack значение {}
523 Записывает в CurrentMaterializedTransaction значение nullptr
524 Записывает в CurrentNest значение nullptr
525 Записывает в Status значение EContextStatus::Idle
526 Записывает в StackLocalInitializerDepth значение 0
527 Вызывает RetryTasks.Reset()
528 Вызывает CompletionTasks.Reset()
529 Вызывает TaskPool.Reset()
```

<a id="sym-1183877"></a>

## AutoRTFM::FContext::MaybeThrow

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 532 · function

```
void AutoRTFM::FContext::MaybeThrow()
```

AST · строки 532–538

```
534 Если (CurrentNest->Status != ETransactionStatus::Executing)
536   Вызывает Throw()
```

<a id="sym-1183878"></a>

## AutoRTFM::FContext::Throw

Source/Runtime/AutoRTFM/Private/Context.cpp, строка 540 · function

```
void AutoRTFM::FContext::Throw()
```

Передаёт управление CurrentNest->AbortJump.Throw без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 540–543

```
542 Вызывает CurrentNest->AbortJump.Throw()
```

<a id="sym-1183879"></a>

## AutoRTFM::FContext::Create

Source/Runtime/AutoRTFM/Private/Context.h, строка 28 · prototype

```
FContext * AutoRTFM::FContext::Create()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183849)

<a id="sym-1183880"></a>

## AutoRTFM::FContext::Get

Source/Runtime/AutoRTFM/Private/Context.h, строка 29 · prototype

```
FContext * AutoRTFM::FContext::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1183881"></a>

## AutoRTFM::FContext::Destroy

Source/Runtime/AutoRTFM/Private/Context.h, строка 30 · prototype

```
void AutoRTFM::FContext::Destroy()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183850)

<a id="sym-1183882"></a>

## AutoRTFM::FContext::Transact

Source/Runtime/AutoRTFM/Private/Context.h, строка 33 · prototype

```
ETransactionResult AutoRTFM::FContext::Transact(void (* UninstrumentedFunction)(void *),void (* InstrumentedFunction)(void *),void * Arg)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183870)

Комментарий исходника

```
This is public API
```

<a id="sym-1183883"></a>

## AutoRTFM::FContext::CallClosedNest

Source/Runtime/AutoRTFM/Private/Context.h, строка 35 · prototype

```
ETransactionStatus AutoRTFM::FContext::CallClosedNest(void (* ClosedFunction)(void * Arg),void * Arg)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183859)

<a id="sym-1183884"></a>

## AutoRTFM::FContext::StartTransaction

Source/Runtime/AutoRTFM/Private/Context.h, строка 45 · prototype

```
void AutoRTFM::FContext::StartTransaction()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183852)

Комментарий исходника

```
Begins an unscoped transaction.
It is common for a transaction to be started and then immediately aborted
without actually being used. As a performance optimization,
StartTransaction() increments NumDeferredTransactions, which represents
the number of "deferred" transactions at the top of the transaction
stack. Deferred transactions will be lazily backed by an FTransaction on
the first call to MaterializeDeferredTransactions() or
GetCurrentTransaction().
```

<a id="sym-1183885"></a>

## AutoRTFM::FContext::AbortTransaction

Source/Runtime/AutoRTFM/Private/Context.h, строка 52 · prototype

```
void AutoRTFM::FContext::AbortTransaction(ETransactionStatus Reason)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183855)

Комментарий исходника

```
Ends a scoped or unscoped transaction, undoing all writes recorded by the
transaction and calling all registered on-abort handlers.
If the current transaction is materialized, then the FTransaction is
popped from the transaction stack, otherwise NumDeferredTransactions is
decremented.
```

<a id="sym-1183886"></a>

## AutoRTFM::FContext::AbortTransactionAndThrow

Source/Runtime/AutoRTFM/Private/Context.h, строка 55 · prototype

```
void AutoRTFM::FContext::AbortTransactionAndThrow(ETransactionStatus Reason)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183858)

Комментарий исходника

```
Convenience function for calling AbortTransaction() followed by Throw().
```

<a id="sym-1183887"></a>

## AutoRTFM::FContext::CommitTransaction

Source/Runtime/AutoRTFM/Private/Context.h, строка 62 · prototype

```
void AutoRTFM::FContext::CommitTransaction()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183854)

Комментарий исходника

```
Ends a scoped or unscoped transaction, calling all registered on-commit
handlers.
If the current transaction is materialized, then the FTransaction is
popped from the transaction stack, otherwise NumDeferredTransactions is
decremented.
```

<a id="sym-1183888"></a>

## AutoRTFM::FContext::MaybeThrow

Source/Runtime/AutoRTFM/Private/Context.h, строка 66 · prototype

```
void AutoRTFM::FContext::MaybeThrow()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183877)

Комментарий исходника

```
Throws if the current (most-nested) FCallNest has a status that is not
ETransactionStatus::Executing.
```

<a id="sym-1183889"></a>

## AutoRTFM::FContext::RecordWrite

Source/Runtime/AutoRTFM/Private/Context.h, строка 69 · prototype

```
void AutoRTFM::FContext::RecordWrite(void * LogicalAddress,size_t Size)
```

Комментарий исходника

```
Record that a write is about to occur at the given LogicalAddress of Size bytes.
```

<a id="sym-1183890"></a>

## AutoRTFM::FContext::RecordWrite

Source/Runtime/AutoRTFM/Private/Context.h, строка 71 · prototype

```
void AutoRTFM::FContext::RecordWrite(void * LogicalAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183891"></a>

## AutoRTFM::FContext::RecordWriteSlow

Source/Runtime/AutoRTFM/Private/Context.h, строка 73 · prototype

```
void AutoRTFM::FContext::RecordWriteSlow(void * LogicalAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183892"></a>

## AutoRTFM::FContext::DidAllocate

Source/Runtime/AutoRTFM/Private/Context.h, строка 75 · prototype

```
void AutoRTFM::FContext::DidAllocate(void * LogicalAddress,size_t Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183893"></a>

## AutoRTFM::FContext::DidFree

Source/Runtime/AutoRTFM/Private/Context.h, строка 76 · prototype

```
void AutoRTFM::FContext::DidFree(void * LogicalAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183894"></a>

## AutoRTFM::FContext::DeferUntilComplete

Source/Runtime/AutoRTFM/Private/Context.h, строка 78 · prototype

```
void AutoRTFM::FContext::DeferUntilComplete(TTask<void ()> && Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183895"></a>

## AutoRTFM::FContext::DeferUntilRetry

Source/Runtime/AutoRTFM/Private/Context.h, строка 79 · prototype

```
void AutoRTFM::FContext::DeferUntilRetry(TTask<void ()> && Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1183896"></a>

## AutoRTFM::FContext::GetNumDeferredTransactions

Source/Runtime/AutoRTFM/Private/Context.h, строка 83 · function

```
uint64_t AutoRTFM::FContext::GetNumDeferredTransactions() const
```

AST · строки 83–86

```
85 Возвращает NumDeferredTransactions
```

<a id="sym-1183897"></a>

## AutoRTFM::FContext::MustMaterializeDeferredTransactions

Source/Runtime/AutoRTFM/Private/Context.h, строка 91 · function

```
bool AutoRTFM::FContext::MustMaterializeDeferredTransactions() const
```

AST · строки 91–94

```
93 Возвращает (AUTORTFM_UNLIKELY(0 < GetNumDeferredTransactions()))
```

<a id="sym-1183898"></a>

## AutoRTFM::FContext::GetCurrentTransaction

Source/Runtime/AutoRTFM/Private/Context.h, строка 100 · function

```
FTransaction * AutoRTFM::FContext::GetCurrentTransaction()
```

AST · строки 100–107

```
102 Если (MustMaterializeDeferredTransactions())
104   Вызывает MaterializeDeferredTransactions()
106 Возвращает CurrentMaterializedTransaction
```

<a id="sym-1183899"></a>

## AutoRTFM::FContext::GetMaterializedTransaction

Source/Runtime/AutoRTFM/Private/Context.h, строка 112 · function

```
FTransaction * AutoRTFM::FContext::GetMaterializedTransaction()
```

AST · строки 112–115

```
114 Возвращает CurrentMaterializedTransaction
```

<a id="sym-1183900"></a>

## AutoRTFM::FContext::IsContextThread

Source/Runtime/AutoRTFM/Private/Context.h, строка 119 · function

```
AUTORTFM_ENABLE bool AutoRTFM::FContext::IsContextThread() const
```

AST · строки 119–122

```
121 Возвращает CurrentThreadId == FThreadID::GetCurrent()
```

<a id="sym-1183901"></a>

## AutoRTFM::FContext::GetStatus

Source/Runtime/AutoRTFM/Private/Context.h, строка 124 · function

```
AUTORTFM_ENABLE EContextStatus AutoRTFM::FContext::GetStatus() const
```

AST · строки 124–127

```
126 Возвращает IsContextThread() ? Status : EContextStatus::Idle
```

<a id="sym-1183902"></a>

## AutoRTFM::FContext::IsTransactional

Source/Runtime/AutoRTFM/Private/Context.h, строка 129 · function

```
AUTORTFM_ENABLE bool AutoRTFM::FContext::IsTransactional() const
```

AST · строки 129–132

```
131 Возвращает GetStatus() == EContextStatus::OnTrack
```

<a id="sym-1183903"></a>

## AutoRTFM::FContext::EnteringStaticLocalInitializer

Source/Runtime/AutoRTFM/Private/Context.h, строка 134 · function

```
void AutoRTFM::FContext::EnteringStaticLocalInitializer()
```

AST · строки 134–151

```
136 Если (AUTORTFM_LIKELY(GetStatus() == EContextStatus::Idle))
138   Завершает вызов без значения
141 Если (Status == EContextStatus::OnTrack)
143   Вызывает AUTORTFM_ASSERT(0 == StackLocalInitializerDepth)
144   Записывает в Status значение EContextStatus::InStaticLocalInitializer
145   Операция — StackLocalInitializerDepth++
147 Иначе
147   Если (Status == EContextStatus::InStaticLocalInitializer)
149     Операция — StackLocalInitializerDepth++
```

<a id="sym-1183904"></a>

## AutoRTFM::FContext::LeavingStaticLocalInitializer

Source/Runtime/AutoRTFM/Private/Context.h, строка 153 · function

```
void AutoRTFM::FContext::LeavingStaticLocalInitializer()
```

AST · строки 153–171

```
155 Если (AUTORTFM_LIKELY(GetStatus() == EContextStatus::Idle))
157   Завершает вызов без значения
160 Вызывает AUTORTFM_ASSERT(Status != EContextStatus::OnTrack)
162 Если (Status == EContextStatus::InStaticLocalInitializer)
164   Операция — StackLocalInitializerDepth--
166   Если (0 == StackLocalInitializerDepth)
168     Записывает в Status значение EContextStatus::OnTrack
```

<a id="sym-1183905"></a>

## AutoRTFM::FContext::GetTaskPool

Source/Runtime/AutoRTFM/Private/Context.h, строка 173 · function

```
FTaskPool & AutoRTFM::FContext::GetTaskPool()
```

Границы Ctags · строки 173–176

```
175 Возвращает TaskPool
```

<a id="sym-1183906"></a>

## AutoRTFM::FContext::GetTransactionPool

Source/Runtime/AutoRTFM/Private/Context.h, строка 178 · function

```
FTransactionPool & AutoRTFM::FContext::GetTransactionPool()
```

Границы Ctags · строки 178–181

```
180 Возвращает TransactionPool
```

<a id="sym-1183907"></a>

## AutoRTFM::FContext::GetThreadStackRange

Source/Runtime/AutoRTFM/Private/Context.h, строка 184 · prototype

```
FStackRange AutoRTFM::FContext::GetThreadStackRange()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183865)

Комментарий исходника

```
Returns the stack address limits for the caller thread.
```

<a id="sym-1183908"></a>

## AutoRTFM::FContext::FContext

Source/Runtime/AutoRTFM/Private/Context.h, строка 191 · function

```
AutoRTFM::FContext::FContext()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает Reset()
```

<a id="sym-1183909"></a>

## AutoRTFM::FContext::FContext

Source/Runtime/AutoRTFM/Private/Context.h, строка 195 · prototype

```
AutoRTFM::FContext::FContext(const FContext &)
```

Явное объявление · строки 195–195

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1183910"></a>

## AutoRTFM::FContext::~FContext

Source/Runtime/AutoRTFM/Private/Context.h, строка 196 · prototype

```
AutoRTFM::FContext::~FContext()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183851)

<a id="sym-1183911"></a>

## AutoRTFM::FContext::MaterializeDeferredTransactions

Source/Runtime/AutoRTFM/Private/Context.h, строка 198 · prototype

```
void AutoRTFM::FContext::MaterializeDeferredTransactions()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183853)

<a id="sym-1183912"></a>

## AutoRTFM::FContext::PushCallNest

Source/Runtime/AutoRTFM/Private/Context.h, строка 200 · prototype

```
void AutoRTFM::FContext::PushCallNest()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183861)

<a id="sym-1183913"></a>

## AutoRTFM::FContext::PopCallNest

Source/Runtime/AutoRTFM/Private/Context.h, строка 201 · prototype

```
void AutoRTFM::FContext::PopCallNest()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183862)

<a id="sym-1183914"></a>

## AutoRTFM::FContext::PushTransaction

Source/Runtime/AutoRTFM/Private/Context.h, строка 203 · prototype

```
FTransaction * AutoRTFM::FContext::PushTransaction(FStackRange)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183863)

<a id="sym-1183915"></a>

## AutoRTFM::FContext::PopTransaction

Source/Runtime/AutoRTFM/Private/Context.h, строка 204 · prototype

```
void AutoRTFM::FContext::PopTransaction()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183864)

<a id="sym-1183916"></a>

## AutoRTFM::FContext::Throw

Source/Runtime/AutoRTFM/Private/Context.h, строка 206 · prototype

```
void AutoRTFM::FContext::Throw()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183878)

<a id="sym-1183917"></a>

## AutoRTFM::FContext::EndScopedTransaction

Source/Runtime/AutoRTFM/Private/Context.h, строка 208 · prototype

```
void AutoRTFM::FContext::EndScopedTransaction()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183873)

<a id="sym-1183918"></a>

## AutoRTFM::FContext::CallCompletionTasks

Source/Runtime/AutoRTFM/Private/Context.h, строка 209 · prototype

```
void AutoRTFM::FContext::CallCompletionTasks()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183874)

<a id="sym-1183919"></a>

## AutoRTFM::FContext::SetCallNestTransactionCascadingStatus

Source/Runtime/AutoRTFM/Private/Context.h, строка 212 · prototype

```
void AutoRTFM::FContext::SetCallNestTransactionCascadingStatus(ETransactionStatus Status)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183856)

Комментарий исходника

```
Set the status of all the call nests with the given transaction status.
```

<a id="sym-1183920"></a>

## AutoRTFM::FContext::SetCallNestTransactionNonCascadingStatus

Source/Runtime/AutoRTFM/Private/Context.h, строка 216 · prototype

```
void AutoRTFM::FContext::SetCallNestTransactionNonCascadingStatus(ETransactionStatus Status)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183857)

Комментарий исходника

```
Set the status of all the call nests associated with the transaction with
the given transaction status.
```

<a id="sym-1183921"></a>

## AutoRTFM::FContext::Reset

Source/Runtime/AutoRTFM/Private/Context.h, строка 218 · prototype

```
void AutoRTFM::FContext::Reset()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183876)

<a id="sym-1183922"></a>

## AutoRTFM::FContext::Get

Source/Runtime/AutoRTFM/Private/ContextInlines.h, строка 14 · function

```
UE_AUTORTFM_FORCEINLINE FContext * AutoRTFM::FContext::Get()
```

AST · строки 14–17

```
16 Возвращает FContext::Instance
```

<a id="sym-1183923"></a>

## AutoRTFM::FContext::RecordWrite

Source/Runtime/AutoRTFM/Private/ContextInlines.h, строка 19 · function

```
AUTORTFM_NO_ASAN UE_AUTORTFM_FORCEINLINE void AutoRTFM::FContext::RecordWrite(void * LogicalAddress,size_t Size)
```

AST · строки 19–22

```
21 Вызывает GetCurrentTransaction()->RecordWrite(LogicalAddress, Size)
```

<a id="sym-1183924"></a>

## AutoRTFM::FContext::RecordWrite

Source/Runtime/AutoRTFM/Private/ContextInlines.h, строка 25 · function

```
AUTORTFM_NO_ASAN UE_AUTORTFM_FORCEINLINE void AutoRTFM::FContext::RecordWrite(void * LogicalAddress)
```

AST с фрагментами · строки 25–35

```
27 Если (MustMaterializeDeferredTransactions())
29   Объявляет — AUTORTFM_MUST_TAIL return RecordWriteSlow<SIZE>(LogicalAddress);
31 Иначе
33   Вызывает GetMaterializedTransaction()->RecordWrite<SIZE>(LogicalAddress)
```

<a id="sym-1183925"></a>

## AutoRTFM::FContext::RecordWriteSlow

Source/Runtime/AutoRTFM/Private/ContextInlines.h, строка 38 · function

```
AUTORTFM_NO_ASAN UE_AUTORTFM_FORCENOINLINE void AutoRTFM::FContext::RecordWriteSlow(void * LogicalAddress)
```

AST · строки 38–43

```
42 Вызывает GetCurrentTransaction()->RecordWrite<SIZE>(LogicalAddress)
```

<a id="sym-1183926"></a>

## AutoRTFM::FContext::DidAllocate

Source/Runtime/AutoRTFM/Private/ContextInlines.h, строка 45 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FContext::DidAllocate(void * LogicalAddress,size_t Size)
```

AST · строки 45–48

```
47 Вызывает GetCurrentTransaction()->DidAllocate(LogicalAddress, Size)
```

<a id="sym-1183927"></a>

## AutoRTFM::FContext::DidFree

Source/Runtime/AutoRTFM/Private/ContextInlines.h, строка 50 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FContext::DidFree(void * LogicalAddress)
```

AST · строки 50–59

```
54 Объявляет — FTransaction* Transaction = GetCurrentTransaction();
55 Если (AUTORTFM_LIKELY(Transaction))
57   Вызывает Transaction->DidFree(LogicalAddress)
```

<a id="sym-1183928"></a>

## AutoRTFM::FContext::DeferUntilComplete

Source/Runtime/AutoRTFM/Private/ContextInlines.h, строка 61 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FContext::DeferUntilComplete(TTask<void ()> && Callback)
```

AST · строки 61–70

```
63 Вызывает AUTORTFM_ASSERT(Status == EContextStatus::OnTrack)
68 Объявляет — TTask<void()> Copy(Callback);
69 Вызывает CompletionTasks.Add(std::move(Copy))
```

<a id="sym-1183929"></a>

## AutoRTFM::FContext::DeferUntilRetry

Source/Runtime/AutoRTFM/Private/ContextInlines.h, строка 72 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FContext::DeferUntilRetry(TTask<void ()> && Callback)
```

AST · строки 72–81

```
74 Вызывает AUTORTFM_ASSERT(Status == EContextStatus::OnTrack)
79 Объявляет — TTask<void()> Copy(Callback);
80 Вызывает RetryTasks.Add(std::move(Copy))
```

<a id="sym-1183930"></a>

## AutoRTFM::__anon089465a40111::DefaultLog

Source/Runtime/AutoRTFM/Private/ExternAPI.cpp, строка 23 · function

```
void AutoRTFM::__anon089465a40111::DefaultLog(const char * File,int Line,void * ProgramCounter,autortfm_log_severity Severity,const char * Format,va_list Args)
```

AST · строки 23–59

```
26 Объявляет — static constexpr int InlineBufferLength = 256;
27 Объявляет — char InlineBuffer[InlineBufferLength];
29 Объявляет — va_list Args2;
30 Вызывает va_copy(Args2, Args)
31 Объявляет — int Count = vsnprintf(InlineBuffer, InlineBufferLength, Format, Args);
32 Объявляет — auto AllocatedBuffer = (Count >= InlineBufferLength) ? std::unique_ptr<char[]>{new char[Count + 1]} : nullptr;
33 Если (AllocatedBuffer)
35   Вызывает vsnprintf(AllocatedBuffer.get(), Count + 1, Format, Args2)
37 Вызывает va_end(Args2)
39 Объявляет — char* const Buffer = AllocatedBuffer ? AllocatedBuffer.get() : InlineBuffer;
41 Выбор ветви — switch (Severity)
43   Ветка autortfm_log_verbose
44     Вызывает fprintf(stdout, "AutoRTFM %s:%d [VERBOSE]: %s", File, Line, Buffer)
45     Выходит из ближайшего цикла или switch — break;
46   Ветка autortfm_log_info
47     Вызывает fprintf(stdout, "AutoRTFM %s:%d [INFO]: %s", File, Line, Buffer)
48     Выходит из ближайшего цикла или switch — break;
49   Ветка autortfm_log_warn
50     Вызывает fprintf(stdout, "AutoRTFM %s:%d [WARN]: %s", File, Line, Buffer)
51     Выходит из ближайшего цикла или switch — break;
52   Ветка autortfm_log_error
53     Вызывает fprintf(stderr, "AutoRTFM %s:%d [ERROR]: %s", File, Line, Buffer)
54     Выходит из ближайшего цикла или switch — break;
55   Ветка autortfm_log_fatal
56     Вызывает fprintf(stderr, "AutoRTFM %s:%d [FATAL]: %s", File, Line, Buffer)
57     Вызывает __builtin_trap()
```

<a id="sym-1183931"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::FHashMap::Allocate

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 59 · function

```
FHashMap * AutoRTFM::__anon72e8f1580111::FFunctionMap::FHashMap::Allocate(size_t Capacity2n)
```

AST · строки 59–66

```
61 Объявляет — size_t TotalSize = offsetof(FHashMap, Entries) + (sizeof(autortfm_open_to_closed_mapping) << Capacity2n);
62 Объявляет — FHashMap* Result = static_cast<FHashMap*>(calloc(TotalSize, 1));
63 Записывает в Result->Capacity2n значение Capacity2n
64 Записывает в Result->IndexMask значение (1 << Capacity2n) - 1
65 Возвращает Result
```

<a id="sym-1183932"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::NumberOfBits

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 70 · function

```
size_t AutoRTFM::__anon72e8f1580111::FFunctionMap::NumberOfBits(size_t Value)
```

AST · строки 70–73

```
72 Возвращает NumBitsInSizeT - __builtin_clzll(Value)
```

<a id="sym-1183933"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::Get

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 77 · function

```
FFunctionMap AutoRTFM::__anon72e8f1580111::FFunctionMap::Get()
```

AST · строки 77–86

```
79 Операция — struct FHashMapAndMutex { FHashMap* Data = FHashMap::Allocate(/* Capacity2n */ 10); std::mutex Mutex{}; }
84 Объявляет — static FHashMapAndMutex HashMapAndMutex;
85 Возвращает FFunctionMap{HashMapAndMutex.Data, HashMapAndMutex.Mutex}
```

<a id="sym-1183934"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::~FFunctionMap

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 88 · function

```
AutoRTFM::__anon72e8f1580111::FFunctionMap::~FFunctionMap()
```

Передаёт управление Mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Mutex.unlock()
```

<a id="sym-1183935"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::Count

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 94 · function

```
size_t AutoRTFM::__anon72e8f1580111::FFunctionMap::Count() const
```

AST · строки 94–97

```
96 Возвращает Map->EntryCount
```

<a id="sym-1183936"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::Reserve

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 100 · function

```
void AutoRTFM::__anon72e8f1580111::FFunctionMap::Reserve(size_t Count)
```

AST · строки 100–133

```
102 Объявляет — const size_t NewCapacity = Count * LoadFactor;
103 Объявляет — const size_t NewCapacity2n = NumberOfBits(NewCapacity);
104 Если (Map->Capacity2n >= NewCapacity2n)
106   Завершает вызов без значения
109 Объявляет — FHashMap* NewMap = FHashMap::Allocate(NewCapacity2n);
110 Цикл — for (autortfm_open_to_closed_mapping *OldEntry = Map->Entries, *FinalEntry = Map->Entries + Map->IndexMask; OldEntry <= FinalEntry; ++OldEntry)
113   Если (!OldEntry->Open)
115     Переходит к следующей итерации — continue;
120   Цикл — for (size_t Index = FunctionPtrHash(OldEntry->Open, NewCapacity2n);; Index = (Index + 1) & NewMap->IndexMask)
122     Объявляет — autortfm_open_to_closed_mapping* NewEntry = NewMap->Entries + Index;
123     Если (!NewEntry->Open)
125       Записывает в *NewEntry значение *OldEntry
126       Выходит из ближайшего цикла или switch — break;
130 Записывает в NewMap->EntryCount значение Map->EntryCount
131 Вызывает free(Map)
132 Записывает в Map значение NewMap
```

<a id="sym-1183937"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::Add

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 137 · function

```
void AutoRTFM::__anon72e8f1580111::FFunctionMap::Add(void * Open,void * Closed)
```

AST · строки 137–159

```
139 Вызывает AUTORTFM_ASSERT(Map->EntryCount + 1 <= (1 << Map->Capacity2n))
141 Цикл — for (size_t Index = FunctionPtrHash(Open, Map->Capacity2n);; Index = (Index + 1) & Map->IndexMask)
143   Объявляет — autortfm_open_to_closed_mapping* Mapping = Map->Entries + Index;
145   Если (!Mapping->Open)
147     Записывает в Mapping->Open значение Open
148     Записывает в Mapping->Closed значение Closed
149     Операция — Map->EntryCount++
150     Завершает вызов без значения
153   Если (Mapping->Open == Open)
155     Записывает в Mapping->Closed значение Closed
156     Завершает вызов без значения
```

<a id="sym-1183938"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::Lookup

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 163 · function

```
void * AutoRTFM::__anon72e8f1580111::FFunctionMap::Lookup(void * OpenFn)
```

AST · строки 163–179

```
165 Цикл — for (size_t Index = FunctionPtrHash(OpenFn, Map->Capacity2n);; Index = (Index + 1) & Map->IndexMask)
167   Объявляет — autortfm_open_to_closed_mapping* Entry = Map->Entries + Index;
169   Если (Entry->Open == OpenFn)
171     Возвращает Entry->Closed
174   Если (!Entry->Open)
176     Возвращает nullptr
```

<a id="sym-1183939"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::DumpStats

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 181 · function

```
void AutoRTFM::__anon72e8f1580111::FFunctionMap::DumpStats()
```

AST с фрагментами · строки 181–208

```
183 Объявляет — size_t MapSlots = 1llu << Map->Capacity2n;
184 Вызывает AUTORTFM_LOG("Function Map Stats")
185 Вызывает AUTORTFM_LOG("==================")
186 Вызывает AUTORTFM_LOG("Occupancy: %zu entries in %zu slots (load factor %g%%)", Map->EntryCount, MapSlots, static_cast<double>(Map->EntryCount * 1000llu / MapSlots) / 10.0)
189 Объявляет — std::map<uintptr_t, size_t> CollisionMap;
190 Цикл — for (const autortfm_open_to_closed_mapping *Entry = Map->Entries, *FinalEntry = Map->Entries + Map->IndexMask; Entry <= FinalEntry; ++Entry)
193   Если (Entry->Open)
195     Объявляет — uintptr_t ActualIndex = std::distance<const autortfm_open_to_closed_mapping*>(Map->Entries, Entry);
196     Объявляет — uintptr_t IdealIndex = FunctionPtrHash(Entry->Open, Map->Capacity2n) & Map->IndexMask;
198     Объявляет — uintptr_t Delta = (IdealIndex <= ActualIndex) ? ActualIndex - IdealIndex : ActualIndex + MapSlots - IdealIndex;
200     Обновляет CollisionMap[Delta] операцией += с 1
204 Цикл — for (uintptr_t NumProbes = 0, HighestProbes = CollisionMap.rbegin()->first; NumProbes <= HighestProbes; ++NumProbes)
206   Вызывает AUTORTFM_LOG("%2" PRIuPTR " probes: %zu functions", NumProbes, CollisionMap[NumProbes])
```

<a id="sym-1183940"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::FFunctionMap

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 211 · prototype

```
AutoRTFM::__anon72e8f1580111::FFunctionMap::FFunctionMap(const FFunctionMap &)
```

Явное объявление · строки 211–211

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1183941"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::operator =

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 212 · prototype

```
FFunctionMap & AutoRTFM::__anon72e8f1580111::FFunctionMap::operator =(const FFunctionMap &)
```

Явное объявление · строки 212–212

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1183942"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::FFunctionMap

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 213 · prototype

```
AutoRTFM::__anon72e8f1580111::FFunctionMap::FFunctionMap(FFunctionMap &&)
```

Явное объявление · строки 213–213

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1183943"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::operator =

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 214 · prototype

```
FFunctionMap & AutoRTFM::__anon72e8f1580111::FFunctionMap::operator =(FFunctionMap &&)
```

Явное объявление · строки 214–214

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1183944"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::FFunctionMap

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 216 · function

```
AutoRTFM::__anon72e8f1580111::FFunctionMap::FFunctionMap(FHashMap * & Map,std::mutex & Mutex)
```

AST · строки 216–219

```
216 Инициализирует — : Map{Map}, Mutex{Mutex}
218 Вызывает Mutex.lock()
```

<a id="sym-1183945"></a>

## AutoRTFM::__anon72e8f1580111::FFunctionMap::FunctionPtrHash

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 221 · function

```
uintptr_t AutoRTFM::__anon72e8f1580111::FFunctionMap::FunctionPtrHash(void * FunctionPtr,size_t HashTableSize2n)
```

AST · строки 221–228

```
225 Объявляет — uintptr_t HashBits = reinterpret_cast<uintptr_t>(FunctionPtr);
227 Возвращает (HashBits * 11400714819323198485llu) >> (NumBitsInSizeT - HashTableSize2n)
```

<a id="sym-1183946"></a>

## AutoRTFM::__anon72e8f1580111::FollowRelocation

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 237 · function

```
void * AutoRTFM::__anon72e8f1580111::FollowRelocation(void * Function)
```

AST · строки 237–259

```
239 Ветка препроцессора — #if AUTORTFM_PLATFORM_WINDOWS
240   Ветка препроцессора — #if defined(_x86_64) || defined(__x86_64__) || defined(_M_X64) || defined(_M_AMD64)
245     Объявляет — std::byte* Ptr = reinterpret_cast<std::byte*>(Function);
246     Объявляет — uint16_t U16;
247     Вызывает memcpy(&U16, Ptr, 2)
248     Если (U16 == 0x25ff)
250       Объявляет — uint32_t RelativeAddress;
251       Вызывает memcpy(&RelativeAddress, Ptr + 2, 4)
252       Обновляет Ptr операцией += с RelativeAddress + 6
253       Вызывает memcpy(&Ptr, Ptr, 8)
254       Возвращает Ptr
258 Возвращает nullptr
```

<a id="sym-1183947"></a>

## AutoRTFM::__anon72e8f1580111::FunctionMapReportError

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 261 · function

```
AUTORTFM_INTERNAL void * AutoRTFM::__anon72e8f1580111::FunctionMapReportError(void * Open,const char * Where)
```

AST · строки 261–313

```
263 Ветка препроцессора — #if AUTORTFM_PLATFORM_WINDOWS
264   Если (Open == &InitializeCriticalSection || Open == &InitializeCriticalSectionAndSpinCount || Open == &SetCriticalSectionSpinCount || Open == &TryEnterCriticalSection || Open == &EnterCriticalSection || Open == &LeaveCriticalSection || Open == &DeleteCriticalSection)
268     Вызывает ForTheRuntime::ReportAutoRTFMHazard(ForTheRuntime::EHazardType::CriticalSection)
269     Возвращает nullptr
271   Иначе
271     Если (Open == &TryAcquireSRWLockExclusive || Open == &AcquireSRWLockExclusive || Open == &ReleaseSRWLockExclusive || Open == &TryAcquireSRWLockShared || Open == &AcquireSRWLockShared || Open == &ReleaseSRWLockShared || Open == &TryAcquireSRWLockExclusive)
275       Вызывает ForTheRuntime::ReportAutoRTFMHazard(ForTheRuntime::EHazardType::RWLock)
276       Возвращает nullptr
278   Ветка препроцессора — #elif AUTORTFM_PLATFORM_LINUX
279     Если (Open == &pthread_mutexattr_init || Open == &pthread_mutexattr_settype || Open == &pthread_mutex_init || Open == &pthread_mutexattr_destroy || Open == &pthread_mutex_destroy || Open == &pthread_mutex_trylock || Open == &pthread_mutex_lock || Open == &pthread_mutex_unlock)
283       Вызывает ForTheRuntime::ReportAutoRTFMHazard(ForTheRuntime::EHazardType::CriticalSection)
284       Возвращает nullptr
286     Иначе
286       Если (Open == &pthread_rwlock_init || Open == &pthread_rwlock_destroy || Open == &pthread_rwlock_trywrlock || Open == &pthread_rwlock_wrlock || Open == &pthread_rwlock_unlock || Open == &pthread_rwlock_tryrdlock || Open == &pthread_rwlock_rdlock)
290         Вызывает ForTheRuntime::ReportAutoRTFMHazard(ForTheRuntime::EHazardType::RWLock)
291         Возвращает nullptr
300 Объявляет — std::string* const FunctionDescription = new std::string(GetFunctionDescription(Open));
302 Вызывает FContext::Get()->GetCurrentTransaction()->DeferUntilAbort([FunctionDescription] { delete FunctionDescription; })
304 Если (Where)
306   Вызывает AUTORTFM_REPORT_ERROR("Could not find function %p '%s' where '%s'.", Open, FunctionDescription->c_str(), Where)
308 Иначе
310   Вызывает AUTORTFM_REPORT_ERROR("Could not find function %p '%s'.", Open, FunctionDescription->c_str())
312 Возвращает nullptr
```

<a id="sym-1183948"></a>

## AutoRTFM::__anon72e8f1580111::FunctionMapReportError::__anon72e8f1580202

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 302 · function

```
AutoRTFM::__anon72e8f1580111::FunctionMapReportError::__anon72e8f1580202
```

Лямбда AST · строки 302–302

```
302 Захват лямбды — [FunctionDescription]
302 Операция — delete FunctionDescription
```

<a id="sym-1183949"></a>

## AutoRTFM::FunctionMapDumpStats

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 317 · function

```
void AutoRTFM::FunctionMapDumpStats()
```

AST · строки 317–320

```
319 Вызывает FFunctionMap::Get().DumpStats()
```

<a id="sym-1183950"></a>

## AutoRTFM::FunctionMapAdd

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 322 · function

```
void AutoRTFM::FunctionMapAdd(autortfm_open_to_closed_table * Tables)
```

AST · строки 322–351

```
325 Объявляет — size_t NewMappingCount = 0;
326 Цикл — for (const autortfm_open_to_closed_table* Table = Tables; Table; Table = Table->Next)
328   Цикл — for (const autortfm_open_to_closed_mapping* Mapping = Table->Mappings; Mapping->Open; Mapping++)
330     Операция — NewMappingCount++
334 Объявляет — FFunctionMap Map = FFunctionMap::Get();
335 Вызывает Map.Reserve(NewMappingCount + Map.Count())
337 Цикл — for (const autortfm_open_to_closed_table* Table = Tables; Table; Table = Table->Next)
339   Цикл — for (const autortfm_open_to_closed_mapping* Mapping = Table->Mappings; Mapping->Open; Mapping++)
341     Вызывает AUTORTFM_VERBOSE("Registering open %p -> %p", Mapping->Open, Mapping->Closed)
343     Вызывает Map.Add(Mapping->Open, Mapping->Closed)
345     Если (void* OpenRelocated = FollowRelocation(Mapping->Open))
347       Вызывает Map.Add(OpenRelocated, Mapping->Closed)
```

<a id="sym-1183951"></a>

## AutoRTFM::FunctionMapLookupExhaustive

Source/Runtime/AutoRTFM/Private/FunctionMap.cpp, строка 353 · function

```
void * AutoRTFM::FunctionMapLookupExhaustive(void * OpenFn,const char * Where)
```

AST с фрагментами · строки 353–380

```
359 Объявляет — FFunctionMap Map = FFunctionMap::Get();
361 Если (void* ClosedFn = Map.Lookup(OpenFn); AUTORTFM_LIKELY(ClosedFn))
363   Возвращает ClosedFn
366 Если (void* RelocatedOpenFn = FollowRelocation(OpenFn); AUTORTFM_LIKELY(RelocatedOpenFn))
368   Если (void* ClosedFn = FunctionMapLookupUsingMagicPrefix(RelocatedOpenFn); AUTORTFM_LIKELY(ClosedFn))
370     Возвращает ClosedFn
372   Если (void* ClosedFn = Map.Lookup(RelocatedOpenFn); AUTORTFM_LIKELY(ClosedFn))
374     Возвращает ClosedFn
379 Объявляет — AUTORTFM_MUST_TAIL return FunctionMapReportError(OpenFn, Where);
```

<a id="sym-1183952"></a>

## AutoRTFM::FunctionMapDumpStats

Source/Runtime/AutoRTFM/Private/FunctionMap.h, строка 13 · prototype

```
AUTORTFM_INTERNAL void AutoRTFM::FunctionMapDumpStats()
```

Комментарий исходника

```
Dumps statistics about the function map to LOG_INFO.
```

<a id="sym-1183953"></a>

## AutoRTFM::FunctionMapAdd

Source/Runtime/AutoRTFM/Private/FunctionMap.h, строка 16 · prototype

```
AUTORTFM_INTERNAL void AutoRTFM::FunctionMapAdd(autortfm_open_to_closed_table * Tables)
```

Комментарий исходника

```
Adds all the open to closed function mappings from the linked list of tables to the function map.
```

<a id="sym-1183954"></a>

## AutoRTFM::FunctionMapLookupExhaustive

Source/Runtime/AutoRTFM/Private/FunctionMap.h, строка 20 · prototype

```
AUTORTFM_INTERNAL void * AutoRTFM::FunctionMapLookupExhaustive(void * OpenFn,const char * Where)
```

Комментарий исходника

```
Looks up the closed function from the open function using the function map, following dynamic
library thunk redirections.
```

<a id="sym-1183955"></a>

## AutoRTFM::FunctionMapLookupExhaustive

Source/Runtime/AutoRTFM/Private/FunctionMap.h, строка 23 · function

```
ReturnType (*)(ParameterTypes...) AutoRTFM::FunctionMapLookupExhaustive(ReturnType (* Function)(ParameterTypes...),const char * Where)
```

AST · строки 23–28

```
26 Возвращает reinterpret_cast<ReturnType (*)(ParameterTypes...)>( FunctionMapLookupExhaustive(reinterpret_cast<void*>(Function), Where))
```

<a id="sym-1183956"></a>

## AutoRTFM::FunctionMapLookupUsingMagicPrefix

Source/Runtime/AutoRTFM/Private/FunctionMapInlines.h, строка 15 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_FORCEINLINE void * AutoRTFM::FunctionMapLookupUsingMagicPrefix(void * OpenFn)
```

AST · строки 15–77

```
17 Объявляет — constexpr uint64_t UbsanMagic = 0xc105'cafe;
25 Объявляет — uint64_t PrefixData;
26 Объявляет — char* CharOpenFn = reinterpret_cast<char*>(OpenFn);
27 Вызывает memcpy(&PrefixData, CharOpenFn - sizeof(uint64_t), sizeof(uint64_t))
28 Ветка препроцессора — #if PLATFORM_LINUX
29   Объявляет — constexpr uint64_t Mask = 0xffff'0000'0000'0000;
30   Если (AUTORTFM_LIKELY(Constants::PosOffsetMagicPrefix == (PrefixData & Mask)))
32     Возвращает reinterpret_cast<void*>(CharOpenFn + (PrefixData & ~Mask))
34   Иначе
34     Если (AUTORTFM_LIKELY((Constants::NegOffsetMagicPrefix) == (PrefixData & Mask)))
37       Возвращает reinterpret_cast<void*>(CharOpenFn + (int64_t)(PrefixData | Mask))
43     Иначе
43       Если (AUTORTFM_UNLIKELY(UbsanMagic == (PrefixData & 0x0000'0000'ffff'ffff)))
45         Вызывает memcpy(&PrefixData, reinterpret_cast<char*>(OpenFn) - sizeof(uint64_t) * 2, sizeof(uint64_t))
46         Если (AUTORTFM_LIKELY(Constants::PosOffsetMagicPrefix == (PrefixData & Mask)))
48           Возвращает reinterpret_cast<void*>(CharOpenFn + (PrefixData & ~Mask))
50         Иначе
50           Если (AUTORTFM_LIKELY((Constants::NegOffsetMagicPrefix) == (PrefixData & Mask)))
53             Возвращает reinterpret_cast<void*>(CharOpenFn + (int64_t)(PrefixData | Mask))
56   Ветка препроцессора — #else
57     Вызывает memcpy(&PrefixData, reinterpret_cast<char*>(OpenFn) - sizeof(uint64_t), sizeof(uint64_t))
58     Если (AUTORTFM_LIKELY(Constants::MagicPrefix == (PrefixData & 0xffff'0000'0000'0000)))
60       Возвращает reinterpret_cast<void*>(PrefixData & 0x0000'ffff'ffff'ffff)
66     Иначе
66       Если (AUTORTFM_UNLIKELY(UbsanMagic == (PrefixData & 0x0000'0000'ffff'ffff)))
68         Вызывает memcpy(&PrefixData, reinterpret_cast<char*>(OpenFn) - sizeof(uint64_t) * 2, sizeof(uint64_t))
69         Если (AUTORTFM_LIKELY(Constants::MagicPrefix == (PrefixData & 0xffff'0000'0000'0000)))
71           Возвращает reinterpret_cast<void*>(PrefixData & 0x0000'ffff'ffff'ffff)
76 Возвращает nullptr
```

<a id="sym-1183957"></a>

## AutoRTFM::FunctionMapLookup

Source/Runtime/AutoRTFM/Private/FunctionMapInlines.h, строка 79 · function

```
AUTORTFM_INTERNAL void * AutoRTFM::FunctionMapLookup(void * OpenFn,const char * Where)
```

AST с фрагментами · строки 79–87

```
81 Если (void* ClosedFn = FunctionMapLookupUsingMagicPrefix(OpenFn); AUTORTFM_LIKELY(ClosedFn))
83   Возвращает ClosedFn
86 Объявляет — AUTORTFM_MUST_TAIL return FunctionMapLookupExhaustive(OpenFn, Where);
```

<a id="sym-1183958"></a>

## AutoRTFM::FunctionMapLookup

Source/Runtime/AutoRTFM/Private/FunctionMapInlines.h, строка 90 · function

```
TReturnType (*)(TParameterTypes...) AutoRTFM::FunctionMapLookup(TReturnType (* OpenFn)(TParameterTypes...),const char * Where)
```

AST · строки 90–94

```
93 Возвращает reinterpret_cast<TReturnType (*)(TParameterTypes...)>(FunctionMapLookup(reinterpret_cast<void*>(OpenFn), Where))
```

<a id="sym-1183959"></a>

## AutoRTFM::THashMap::TIterator::TIterator

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 44 · function

```
AutoRTFM::THashMap::TIterator::TIterator(FInnerIterator InnerIterator)
```

AST · строки 44–44

```
44 Инициализирует — : InnerIterator{InnerIterator}
44 Пустое тело функции.
```

<a id="sym-1183960"></a>

## AutoRTFM::THashMap::TIterator::TIterator

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 46 · prototype

```
AutoRTFM::THashMap::TIterator::TIterator(const TIterator &)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1183961"></a>

## AutoRTFM::THashMap::TIterator::TIterator

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 48 · prototype

```
AutoRTFM::THashMap::TIterator::TIterator(TIterator &&)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1183962"></a>

## AutoRTFM::THashMap::TIterator::operator =

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 50 · prototype

```
TIterator & AutoRTFM::THashMap::TIterator::operator =(const TIterator & Other)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1183963"></a>

## AutoRTFM::THashMap::TIterator::operator =

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 52 · prototype

```
TIterator & AutoRTFM::THashMap::TIterator::operator =(TIterator && Other)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1183964"></a>

## AutoRTFM::THashMap::TIterator::operator *

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 54 · function

```
FKeyAndValue & AutoRTFM::THashMap::TIterator::operator *() const
```

Границы Ctags · строки 54–70

```
60 Операция — using FPair = std::conditional_t<bConst, const std::pair<const KeyType, ValueType>, std::pair<const KeyType, ValueType>>;
61 Объявляет — FPair* Pair = &*InnerIterator;
62 Объявляет — FKeyAndValue* KeyAndValue = reinterpret_cast<FKeyAndValue*>(Pair);
63 Операция — static_assert(std::is_same_v<decltype(Pair->first), decltype(KeyAndValue->Key)>);
64 Операция — static_assert(std::is_same_v<decltype(Pair->second), decltype(KeyAndValue->Value)>);
65 Операция — static_assert(offsetof(FPair, first) == offsetof(FKeyAndValue, Key));
66 Операция — static_assert(offsetof(FPair, second) == offsetof(FKeyAndValue, Value));
67 Операция — static_assert(sizeof(FPair) == sizeof(FKeyAndValue));
68 Операция — static_assert(alignof(FPair) == alignof(FKeyAndValue));
69 Возвращает *KeyAndValue
```

<a id="sym-1183965"></a>

## AutoRTFM::THashMap::TIterator::operator ++

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 72 · function

```
TIterator & AutoRTFM::THashMap::TIterator::operator ++()
```

Границы Ctags · строки 72–76

```
74 Операция — ++InnerIterator
75 Возвращает *this
```

<a id="sym-1183966"></a>

## AutoRTFM::THashMap::TIterator::operator ==

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 78 · function

```
bool AutoRTFM::THashMap::TIterator::operator ==(const TIterator & Other) const
```

Результат определяет оператор == для левого операнда InnerIterator и правого операнда Other.InnerIterator.

AST · строки 78–81

```
80 Возвращает InnerIterator == Other.InnerIterator
```

<a id="sym-1183967"></a>

## AutoRTFM::THashMap::TIterator::operator !=

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 83 · function

```
bool AutoRTFM::THashMap::TIterator::operator !=(const TIterator & Other) const
```

Результат определяет оператор != для левого операнда InnerIterator и правого операнда Other.InnerIterator.

AST · строки 83–86

```
85 Возвращает InnerIterator != Other.InnerIterator
```

<a id="sym-1183968"></a>

## AutoRTFM::THashMap::THashMap

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 99 · prototype

```
AutoRTFM::THashMap::THashMap()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1183969"></a>

## AutoRTFM::THashMap::~THashMap

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 101 · prototype

```
AutoRTFM::THashMap::~THashMap()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1183970"></a>

## AutoRTFM::THashMap::THashMap

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 103 · prototype

```
AutoRTFM::THashMap::THashMap(const THashMap & Other)
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1183971"></a>

## AutoRTFM::THashMap::THashMap

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 105 · function

```
AutoRTFM::THashMap::THashMap(THashMap && Other)
```

AST · строки 105–111

```
105 Инициализирует — : Map{std::move(Other.Map)}
107 Если (this != &Other)
109   Вызывает Other.Map.clear()
```

<a id="sym-1183972"></a>

## AutoRTFM::THashMap::operator =

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 113 · prototype

```
THashMap & AutoRTFM::THashMap::operator =(const THashMap & Other)
```

Явное объявление · строки 113–113

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1183973"></a>

## AutoRTFM::THashMap::operator =

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 115 · function

```
THashMap & AutoRTFM::THashMap::operator =(THashMap && Other)
```

Границы Ctags · строки 115–123

```
117 Если (this != &Other)
119   Записывает в Map значение std::move(Other.Map)
120   Вызывает Other.Map.clear()
122 Возвращает *this
```

<a id="sym-1183974"></a>

## AutoRTFM::THashMap::Add

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 128 · function

```
void AutoRTFM::THashMap::Add(K && Key,V && Value)
```

AST · строки 128–131

```
130 Записывает в Map[std::forward<K>(Key)] значение std::forward<V>(Value)
```

<a id="sym-1183975"></a>

## AutoRTFM::THashMap::Find

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 138 · function

```
ValueType * AutoRTFM::THashMap::Find(K && Key)
```

AST · строки 138–142

```
140 Объявляет — typename FInnerMap::iterator It = Map.find(std::forward<K>(Key));
141 Возвращает It == Map.end() ? nullptr : &It->second
```

<a id="sym-1183976"></a>

## AutoRTFM::THashMap::FindOrAdd

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 150 · function

```
ValueType & AutoRTFM::THashMap::FindOrAdd(K && Key)
```

Границы Ctags · строки 150–153

```
152 Возвращает Map[std::forward<K>(Key)]
```

<a id="sym-1183977"></a>

## AutoRTFM::THashMap::Remove

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 157 · function

```
void AutoRTFM::THashMap::Remove(const KeyType & Key)
```

Передаёт управление Map.erase с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает Map.erase(Key)
```

<a id="sym-1183978"></a>

## AutoRTFM::THashMap::Contains

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 163 · function

```
bool AutoRTFM::THashMap::Contains(const KeyType & Key)
```

AST · строки 163–166

```
165 Возвращает Map.count(Key) != 0
```

<a id="sym-1183979"></a>

## AutoRTFM::THashMap::Empty

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 169 · function

```
void AutoRTFM::THashMap::Empty()
```

Передаёт управление Map.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает Map.clear()
```

<a id="sym-1183980"></a>

## AutoRTFM::THashMap::Reset

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 176 · function

```
void AutoRTFM::THashMap::Reset()
```

Передаёт управление Map.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает Map.clear()
```

<a id="sym-1183981"></a>

## AutoRTFM::THashMap::Num

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 182 · function

```
size_t AutoRTFM::THashMap::Num() const
```

Возвращает результат Map.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает Map.size()
```

<a id="sym-1183982"></a>

## AutoRTFM::THashMap::IsEmpty

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 188 · function

```
bool AutoRTFM::THashMap::IsEmpty() const
```

Возвращает результат Map.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает Map.empty()
```

<a id="sym-1183983"></a>

## AutoRTFM::THashMap::begin

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 194 · function

```
ConstIterator AutoRTFM::THashMap::begin() const
```

AST · строки 194–197

```
196 Возвращает ConstIterator{Map.begin()}
```

<a id="sym-1183984"></a>

## AutoRTFM::THashMap::end

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 198 · function

```
ConstIterator AutoRTFM::THashMap::end() const
```

AST · строки 198–201

```
200 Возвращает ConstIterator{Map.end()}
```

<a id="sym-1183985"></a>

## AutoRTFM::THashMap::begin

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 202 · function

```
Iterator AutoRTFM::THashMap::begin()
```

AST · строки 202–205

```
204 Возвращает Iterator{Map.begin()}
```

<a id="sym-1183986"></a>

## AutoRTFM::THashMap::end

Source/Runtime/AutoRTFM/Private/HashMap.h, строка 206 · function

```
Iterator AutoRTFM::THashMap::end()
```

AST · строки 206–209

```
208 Возвращает Iterator{Map.end()}
```

<a id="sym-1183987"></a>

## AutoRTFM::FHitSetEntry::Payload

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 27 · function

```
UE_AUTORTFM_FORCEINLINE uintptr_t AutoRTFM::FHitSetEntry::Payload() const
```

AST · строки 27–33

```
30 Объявляет — uintptr_t Result;
31 Вызывает memcpy(&Result, this, sizeof(Result))
32 Возвращает Result
```

<a id="sym-1183988"></a>

## AutoRTFM::FHitSet::~FHitSet

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 60 · function

```
AutoRTFM::FHitSet::~FHitSet()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Reset()
```

<a id="sym-1183989"></a>

## AutoRTFM::FHitSet::FindOrTryInsertNoResize

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 74 · function

```
UE_AUTORTFM_FORCEINLINE EInsertResult AutoRTFM::FHitSet::FindOrTryInsertNoResize(FHitSetEntry Entry)
```

AST · строки 74–77

```
76 Возвращает InsertNoResize(Entry.Payload())
```

<a id="sym-1183990"></a>

## AutoRTFM::FHitSet::FindOrTryInsert

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 82 · function

```
UE_AUTORTFM_FORCEINLINE bool AutoRTFM::FHitSet::FindOrTryInsert(FHitSetEntry Entry)
```

AST · строки 82–102

```
84 Цикл с условием — while (true)
86   Выбор ветви — switch (InsertNoResize(Entry.Payload()))
88     Ветка default
89       Вызывает InternalUnreachable()
90     Ветка EInsertResult::Inserted
91       Возвращает false
92     Ветка EInsertResult::Exists
93       Возвращает true
94     Ветка EInsertResult::NotInserted
95       Если (!Resize())
97         Возвращает false
99       Переходит к следующей итерации — continue;
```

<a id="sym-1183991"></a>

## AutoRTFM::FHitSet::Contains

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 105 · function

```
UE_AUTORTFM_FORCEINLINE bool AutoRTFM::FHitSet::Contains(FHitSetEntry Entry) const
```

AST · строки 105–151

```
107 Объявляет — uintptr_t Raw = Entry.Payload();
108 Объявляет — const uintptr_t Hash = FibonacciHash(Raw);
113 Объявляет — const uintptr_t Value = Payload[Hash];
114 Если (0 == Value)
116   Возвращает false
118 Если (Raw == Value)
120   Возвращает true
125 Объявляет — const uintptr_t Mask = Capacity() - 1;
129 Ветка препроцессора — #ifdef __clang__
130   Операция — #pragma clang loop unroll(disable)
132 Цикл — for (uint8_t D = 1; D < LinearProbeDepth; D++)
135   Объявляет — const uintptr_t I = (Hash + D) & Mask;
137   Объявляет — const uintptr_t Value = Payload[I];
138   Если (0 == Value)
140     Возвращает false
142   Если (Raw == Value)
144     Возвращает true
150 Возвращает false
```

<a id="sym-1183992"></a>

## AutoRTFM::FHitSet::IsEmpty

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 153 · function

```
UE_AUTORTFM_FORCEINLINE bool AutoRTFM::FHitSet::IsEmpty() const
```

Результат определяет оператор == для левого операнда 0 и правого операнда Count.

AST · строки 153–156

```
155 Возвращает 0 == Count
```

<a id="sym-1183993"></a>

## AutoRTFM::FHitSet::Reset

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 159 · function

```
void AutoRTFM::FHitSet::Reset()
```

AST · строки 159–173

```
161 Если (Count)
163   Если (Payload != SmallPayload)
165     Объявляет — size_t const PayloadSize = Capacity() * sizeof(uintptr_t);
166     Вызывает FAllocator::Free(Payload, PayloadSize)
167     Записывает в Payload значение SmallPayload
169   Вызывает memset(SmallPayload, 0, sizeof(SmallPayload))
170   Записывает в SixtyFourMinusLogCapacity значение 64 - LogInitialCapacity
171   Записывает в Count значение 0
```

<a id="sym-1183994"></a>

## AutoRTFM::FHitSet::GetCapacity

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 175 · function

```
uint64_t AutoRTFM::FHitSet::GetCapacity() const
```

Возвращает результат Capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает Capacity()
```

<a id="sym-1183995"></a>

## AutoRTFM::FHitSet::GetCount

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 180 · function

```
uint64_t AutoRTFM::FHitSet::GetCount() const
```

AST · строки 180–183

```
182 Возвращает Count
```

<a id="sym-1183996"></a>

## AutoRTFM::FHitSet::FIterator::FIterator

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 187 · function

```
AutoRTFM::FHitSet::FIterator::FIterator(uintptr_t const * Ptr,size_t EntriesRemaining)
```

AST · строки 187–190

```
187 Инициализирует — : Ptr{Ptr}, EntriesRemaining{EntriesRemaining}
189 Вызывает SkipEmpty()
```

<a id="sym-1183997"></a>

## AutoRTFM::FHitSet::FIterator::operator *

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 192 · function

```
FHitSetEntry AutoRTFM::FHitSet::FIterator::operator *() const
```

AST · строки 192–197

```
194 Объявляет — FHitSetEntry Out;
195 Вызывает memcpy(&Out, Ptr, sizeof(Out))
196 Возвращает Out
```

<a id="sym-1183998"></a>

## AutoRTFM::FHitSet::FIterator::operator ++

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 199 · function

```
FIterator & AutoRTFM::FHitSet::FIterator::operator ++()
```

Границы Ctags · строки 199–208

```
201 Если (EntriesRemaining)
203   Операция — EntriesRemaining--
204   Операция — Ptr++
205   Вызывает SkipEmpty()
207 Возвращает *this
```

<a id="sym-1183999"></a>

## AutoRTFM::FHitSet::FIterator::operator ==

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 210 · function

```
bool AutoRTFM::FHitSet::FIterator::operator ==(FIterator Other) const
```

Результат определяет оператор == для левого операнда Other.Ptr и правого операнда Ptr.

AST · строки 210–213

```
212 Возвращает Other.Ptr == Ptr
```

<a id="sym-1184000"></a>

## AutoRTFM::FHitSet::FIterator::operator !=

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 215 · function

```
bool AutoRTFM::FHitSet::FIterator::operator !=(FIterator Other) const
```

Результат определяет оператор != для левого операнда Other.Ptr и правого операнда Ptr.

AST · строки 215–218

```
217 Возвращает Other.Ptr != Ptr
```

