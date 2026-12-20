# Записи 591001–592000

[По модулям](README.md) · [Предыдущий том](symbols-0591.md) · [Следующий том](symbols-0593.md)

<a id="sym-591001"></a>

## FGoogleARCoreFrame::GetCameraTextureIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1212 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreFrame::GetCameraTextureIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

AST · строки 1212–1225

```
1214 Объявляет — EGoogleARCoreAPIStatus ApiStatus = EGoogleARCoreAPIStatus::AR_SUCCESS;
1216 Ветка препроцессора — #if PLATFORM_ANDROID
1217   Объявляет — ArCameraIntrinsics* NativeCameraIntrinsics = nullptr;
1218   Вызывает ArCameraIntrinsics_create(SessionHandle, &NativeCameraIntrinsics)
1219   Вызывает ArCamera_getTextureIntrinsics(SessionHandle, CameraHandle, NativeCameraIntrinsics)
1220   Записывает в OutCameraIntrinsics значение FromCameraIntrinsics(SessionHandle, NativeCameraIntrinsics)
1221   Вызывает ArCameraIntrinsics_destroy(NativeCameraIntrinsics)
1224 Возвращает ApiStatus
```

<a id="sym-591002"></a>

## FGoogleARCoreFrame::TransformARCoordinates2D

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1227 · function

```
void FGoogleARCoreFrame::TransformARCoordinates2D(EGoogleARCoreCoordinates2DType InputCoordinatesType,const TArray<FVector2D> & InputCoordinates,EGoogleARCoreCoordinates2DType OutputCoordinatesType,TArray<FVector2D> & OutputCoordinates) const
```

AST · строки 1227–1254

```
1229 Ветка препроцессора — #if PLATFORM_ANDROID
1230   Объявляет — ArCoordinates2dType InputType = ToArCoordinates2dType(InputCoordinatesType);
1231   Объявляет — ArCoordinates2dType OutputType = ToArCoordinates2dType(OutputCoordinatesType);
1232   Объявляет — int VertNumber = InputCoordinates.Num();
1234   Объявляет — static TArray<float> InputBuffer;
1235   Объявляет — static TArray<float> OutputBuffer;
1237   Вызывает InputBuffer.Reset(VertNumber * 2)
1239   Цикл — for (int i = 0; i < VertNumber; i++)
1241     Вызывает InputBuffer.Add(InputCoordinates[i].X)
1242     Вызывает InputBuffer.Add(InputCoordinates[i].Y)
1245   Вызывает OutputBuffer.SetNumZeroed(VertNumber * 2)
1246   Вызывает ArFrame_transformCoordinates2d(SessionHandle, FrameHandle, InputType, VertNumber, InputBuffer.GetData(), OutputType, OutputBuffer.GetData())
1248   Вызывает OutputCoordinates.Empty()
1249   Цикл — for (int i = 0; i < VertNumber; i++)
1251     Вызывает OutputCoordinates.Add(FVector2D(OutputBuffer[i*2], OutputBuffer[i*2 +1]))
```

<a id="sym-591003"></a>

## FGoogleARCoreFrame::GetUpdatedAnchors

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1256 · function

```
void FGoogleARCoreFrame::GetUpdatedAnchors(TArray<UARPin * > & OutUpdatedAnchors) const
```

Выполняет присваивание OutUpdatedAnchors из UpdatedAnchors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1256–1259

```
1258 Записывает в OutUpdatedAnchors значение UpdatedAnchors
```

<a id="sym-591004"></a>

## FGoogleARCoreFrame::ARLineTrace

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1261 · function

```
void FGoogleARCoreFrame::ARLineTrace(const FVector2D & ScreenPosition,EGoogleARCoreLineTraceChannel RequestedTraceChannels,TArray<FARTraceResult> & OutHitResults) const
```

AST · строки 1261–1277

```
1263 Ветка препроцессора — #if PLATFORM_ANDROID
1264   Если (SessionHandle == nullptr)
1266     Завершает вызов без значения
1269   Объявляет — ArHitResultList *HitResultList = nullptr;
1270   Вызывает ArHitResultList_create(SessionHandle, &HitResultList)
1271   Вызывает ArFrame_hitTest(SessionHandle, FrameHandle, ScreenPosition.X, ScreenPosition.Y, HitResultList)
1273   Вызывает FilterLineTraceResults(HitResultList, RequestedTraceChannels, OutHitResults)
1275   Вызывает ArHitResultList_destroy(HitResultList)
```

<a id="sym-591005"></a>

## FGoogleARCoreFrame::ARLineTrace

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1279 · function

```
void FGoogleARCoreFrame::ARLineTrace(const FVector & Start,const FVector & End,EGoogleARCoreLineTraceChannel RequestedTraceChannels,TArray<FARTraceResult> & OutHitResults) const
```

AST · строки 1279–1305

```
1281 Ветка препроцессора — #if PLATFORM_ANDROID
1282   Если (SessionHandle == nullptr)
1284     Завершает вызов без значения
1287   Объявляет — float WorldToMeterScale = Session->GetWorldToMeterScale();
1288   Объявляет — FVector3f StartInARCore = (FVector3f)UnrealPositionToARCorePosition(Start, WorldToMeterScale);
1289   Объявляет — FVector3f EndInARCore = (FVector3f)UnrealPositionToARCorePosition(End, WorldToMeterScale);
1290   Объявляет — FVector3f DirectionInARCore = (EndInARCore - StartInARCore).GetSafeNormal();
1291   Объявляет — float RayOrigin[3] = { StartInARCore.X, StartInARCore.Y, StartInARCore.Z };
1292   Объявляет — float RayDirection[3] = { DirectionInARCore.X, DirectionInARCore.Y, DirectionInARCore.Z };
1294   Объявляет — ArHitResultList *HitResultList = nullptr;
1295   Вызывает ArHitResultList_create(SessionHandle, &HitResultList)
1297   Вызывает ArFrame_hitTestRay(SessionHandle, FrameHandle, RayOrigin, RayDirection, HitResultList)
1299   Объявляет — float MaxDistance = FVector::Dist(Start, End);
1301   Вызывает FilterLineTraceResults(HitResultList, RequestedTraceChannels, OutHitResults, MaxDistance)
1303   Вызывает ArHitResultList_destroy(HitResultList)
```

<a id="sym-591006"></a>

## FGoogleARCoreFrame::IsDisplayRotationChanged

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1307 · function

```
bool FGoogleARCoreFrame::IsDisplayRotationChanged() const
```

AST · строки 1307–1321

```
1309 Ветка препроцессора — #if PLATFORM_ANDROID
1310   Если (SessionHandle == nullptr)
1312     Возвращает false
1315   Объявляет — int Result = 0;
1316   Вызывает ArFrame_getDisplayGeometryChanged(SessionHandle, FrameHandle, &Result)
1317   Возвращает Result == 0 ? false : true
1318   Ветка препроцессора — #else
1319     Возвращает false
```

<a id="sym-591007"></a>

## FGoogleARCoreFrame::GetProjectionMatrix

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1323 · function

```
FMatrix FGoogleARCoreFrame::GetProjectionMatrix() const
```

AST · строки 1323–1346

```
1325 Объявляет — FMatrix44f ProjectionMatrix;
1327 Ветка препроцессора — #if PLATFORM_ANDROID
1328   Если (SessionHandle == nullptr)
1330     Возвращает FMatrix()
1333   Вызывает ArCamera_getProjectionMatrix(SessionHandle, CameraHandle, GNearClippingPlane, 100.0f, ProjectionMatrix.M[0])
1337   Записывает в ProjectionMatrix.M[2][0] значение -1.0f * ProjectionMatrix.M[2][0]
1338   Записывает в ProjectionMatrix.M[2][1] значение -1.0f * ProjectionMatrix.M[2][1]
1341   Записывает в ProjectionMatrix.M[2][2] значение 0.0f
1342   Записывает в ProjectionMatrix.M[2][3] значение 1.0f
1343   Записывает в ProjectionMatrix.M[3][2] значение GNearClippingPlane
1345 Возвращает FMatrix(ProjectionMatrix)
```

<a id="sym-591008"></a>

## FGoogleARCoreFrame::TransformDisplayUvCoords

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1348 · function

```
void FGoogleARCoreFrame::TransformDisplayUvCoords(const TArray<float> & UvCoords,TArray<float> & OutUvCoords) const
```

AST · строки 1348–1359

```
1350 Ветка препроцессора — #if PLATFORM_ANDROID
1351   Если (SessionHandle == nullptr)
1353     Завершает вызов без значения
1356   Вызывает OutUvCoords.SetNumZeroed(8)
1357   Вызывает ArFrame_transformCoordinates2d(SessionHandle, FrameHandle, AR_COORDINATES_2D_VIEW_NORMALIZED, 4, UvCoords.GetData(), AR_COORDINATES_2D_TEXTURE_NORMALIZED, OutUvCoords.GetData())
```

<a id="sym-591009"></a>

## FGoogleARCoreFrame::GetLightEstimate

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1361 · function

```
FGoogleARCoreLightEstimate FGoogleARCoreFrame::GetLightEstimate() const
```

AST · строки 1361–1401

```
1363 Ветка препроцессора — #if PLATFORM_ANDROID
1364   Если (SessionHandle == nullptr)
1366     Возвращает FGoogleARCoreLightEstimate()
1369   Объявляет — ArLightEstimate *LightEstimateHandle = nullptr;
1370   Вызывает ArLightEstimate_create(SessionHandle, &LightEstimateHandle)
1371   Вызывает ArFrame_getLightEstimate(SessionHandle, FrameHandle, LightEstimateHandle)
1373   Объявляет — ArLightEstimateState LightEstimateState;
1374   Вызывает ArLightEstimate_getState(SessionHandle, LightEstimateHandle, &LightEstimateState)
1376   Объявляет — FGoogleARCoreLightEstimate LightEstimate;
1377   Записывает в LightEstimate.bIsValid значение (LightEstimateState == AR_LIGHT_ESTIMATE_STATE_VALID) ? true : false
1379   Если (LightEstimate.bIsValid)
1381     Вызывает ArLightEstimate_getPixelIntensity(SessionHandle, LightEstimateHandle, &LightEstimate.PixelIntensity)
1383     Объявляет — float ColorCorrectionVector[4] ;
1384     Вызывает ArLightEstimate_getColorCorrection(SessionHandle, LightEstimateHandle, ColorCorrectionVector)
1386     Записывает в LightEstimate.RGBScaleFactor значение FVector(ColorCorrectionVector[0], ColorCorrectionVector[1], ColorCorrectionVector[2])
1387     Записывает в LightEstimate.PixelIntensity значение ColorCorrectionVector[3]
1389   Иначе
1391     Записывает в LightEstimate.RGBScaleFactor значение FVector(0.0f, 0.0f, 0.0f)
1392     Записывает в LightEstimate.PixelIntensity значение 0.0f
1395   Вызывает ArLightEstimate_destroy(LightEstimateHandle)
1397   Возвращает LightEstimate
1398   Ветка препроцессора — #else
1399     Возвращает FGoogleARCoreLightEstimate()
```

<a id="sym-591010"></a>

## FGoogleARCoreFrame::GetPointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1403 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreFrame::GetPointCloud(UGoogleARCorePointCloud * & OutLatestPointCloud) const
```

AST · строки 1403–1407

```
1405 Записывает в OutLatestPointCloud значение Session->GetUObjectManager()->LatestPointCloud
1406 Возвращает LatestPointCloudStatus
```

<a id="sym-591011"></a>

## FGoogleARCoreFrame::AcquirePointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1409 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreFrame::AcquirePointCloud(UGoogleARCorePointCloud * & OutLatestPointCloud) const
```

AST · строки 1409–1435

```
1411 Записывает в OutLatestPointCloud значение nullptr
1412 Объявляет — EGoogleARCoreAPIStatus AcquirePointCloudStatus = EGoogleARCoreAPIStatus::AR_SUCCESS;
1413 Ветка препроцессора — #if PLATFORM_ANDROID
1414   Если (SessionHandle == nullptr)
1416     Возвращает EGoogleARCoreAPIStatus::AR_ERROR_SESSION_PAUSED
1419   Объявляет — ArPointCloud* PointCloudHandle = nullptr;
1420   Записывает в AcquirePointCloudStatus значение ToARCoreAPIStatus(ArFrame_acquirePointCloud(SessionHandle, FrameHandle, &PointCloudHandle))
1422   Если (AcquirePointCloudStatus == EGoogleARCoreAPIStatus::AR_SUCCESS)
1424     Записывает в OutLatestPointCloud значение NewObject<UGoogleARCorePointCloud>()
1425     Записывает в OutLatestPointCloud->Session значение Session->AsShared()
1426     Записывает в OutLatestPointCloud->PointCloudHandle значение PointCloudHandle
1427     Записывает в OutLatestPointCloud->bIsUpdated значение true
1429   Иначе
1431     Вызывает UE_LOGF(LogGoogleARCoreAPI, Error, "AcquirePointCloud failed due to resource exhausted!")
1434 Возвращает AcquirePointCloudStatus
```

<a id="sym-591012"></a>

## FGoogleARCoreFrame::AcquireCameraImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1437 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreFrame::AcquireCameraImage(UGoogleARCoreCameraImage * & OutCameraImage) const
```

AST · строки 1437–1464

```
1439 Объявляет — EGoogleARCoreAPIStatus ApiStatus = EGoogleARCoreAPIStatus::AR_SUCCESS;
1440 Ветка препроцессора — #if PLATFORM_ANDROID
1441   Если (SessionHandle == nullptr)
1443     Возвращает EGoogleARCoreAPIStatus::AR_ERROR_SESSION_PAUSED
1446   Объявляет — ArImage *OutImage = nullptr;
1447   Записывает в ApiStatus значение ToARCoreAPIStatus( ArFrame_acquireCameraImage( const_cast<ArSession*>(SessionHandle), FrameHandle, &OutImage))
1451   Если (ApiStatus == EGoogleARCoreAPIStatus::AR_SUCCESS)
1453     Записывает в OutCameraImage значение NewObject<UGoogleARCoreCameraImage>()
1454     Записывает в OutCameraImage->ArImage значение OutImage
1455     Записывает в OutCameraImage->SessionHandle значение SessionHandle
1457   Иначе
1459     Вызывает UE_LOGF(LogGoogleARCoreAPI, Error, "AcquireCameraImage failed!")
1463 Возвращает ApiStatus
```

<a id="sym-591013"></a>

## FGoogleARCoreSession::CreateARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1466 · function

```
TSharedPtr<FGoogleARCoreSession> FGoogleARCoreSession::CreateARCoreSession()
```

AST · строки 1466–1476

```
1468 Объявляет — TSharedPtr<FGoogleARCoreSession> NewSession = MakeShared<FGoogleARCoreSession>();
1470 Объявляет — UGoogleARCoreUObjectManager* UObjectManager = NewObject<UGoogleARCoreUObjectManager>();
1471 Записывает в UObjectManager->LatestPointCloud значение NewObject<UGoogleARCorePointCloud>()
1472 Записывает в UObjectManager->LatestPointCloud->Session значение NewSession
1474 Записывает в NewSession->UObjectManager значение UObjectManager
1475 Возвращает NewSession
```

<a id="sym-591014"></a>

## FGoogleARCoreFrame::FilterLineTraceResults

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1479 · function

```
void FGoogleARCoreFrame::FilterLineTraceResults(ArHitResultList * HitResultList,EGoogleARCoreLineTraceChannel RequestedTraceChannels,TArray<FARTraceResult> & OutHitResults,float MaxDistance) const
```

AST · строки 1479–1586

```
1481 Объявляет — ArHitResult* HitResultHandle = nullptr;
1482 Объявляет — ArPose* HitResultPoseHandle = nullptr;
1483 Объявляет — int32_t HitResultCount = 0;
1485 Вызывает ArPose_create(SessionHandle, nullptr, &HitResultPoseHandle)
1486 Вызывает ArHitResultList_getSize(SessionHandle, HitResultList, &HitResultCount)
1487 Вызывает ArHitResult_create(SessionHandle, &HitResultHandle)
1488 Цикл — for (int32_t i = 0; i < HitResultCount; i++)
1490   Вызывает ArHitResultList_getItem(SessionHandle, HitResultList, i, HitResultHandle)
1492   Объявляет — float Distance = 0;
1493   Вызывает ArHitResult_getDistance(SessionHandle, HitResultHandle, &Distance)
1494   Обновляет Distance операцией *= с Session->GetWorldToMeterScale()
1496   Вызывает ArHitResult_getHitPose(SessionHandle, HitResultHandle, HitResultPoseHandle)
1497   Объявляет — FTransform HitTransform = ARCorePoseToUnrealTransform(HitResultPoseHandle, SessionHandle, Session->GetWorldToMeterScale());
1499   Объявляет — ArTrackable* TrackableHandle = nullptr;
1500   Вызывает ArHitResult_acquireTrackable(SessionHandle, HitResultHandle, &TrackableHandle)
1502   Вызывает ensure(TrackableHandle != nullptr)
1504   Объявляет — ArTrackableType TrackableType = ArTrackableType::AR_TRACKABLE_NOT_VALID;
1505   Вызывает ArTrackable_getType(SessionHandle, TrackableHandle, &TrackableType)
1508   Если (TrackableType == AR_TRACKABLE_POINT)
1510     Объявляет — ArPoint* ARPointHandle = reinterpret_cast<ArPoint*>(TrackableHandle);
1511     Объявляет — ArPointOrientationMode OrientationMode = AR_POINT_ORIENTATION_INITIALIZED_TO_IDENTITY;
1512     Вызывает ArPoint_getOrientationMode(SessionHandle, ARPointHandle, &OrientationMode)
1513     Если (OrientationMode == AR_POINT_ORIENTATION_ESTIMATED_SURFACE_NORMAL && !!(RequestedTraceChannels & EGoogleARCoreLineTraceChannel::FeaturePointWithSurfaceNormal))
1515       Объявляет — UARTrackedGeometry* TrackedGeometry = Session->GetUObjectManager()->GetTrackableFromHandle<UARTrackedGeometry>(TrackableHandle, Session);
1516       Вызывает check(TrackedGeometry)
1517       Объявляет — FARTraceResult UEHitResult(Session->GetARSystem(), Distance, EARLineTraceChannels::FeaturePoint, HitTransform, TrackedGeometry);
1518       Вызывает OutHitResults.Add(UEHitResult)
1519       Переходит к следующей итерации — continue;
1521     Если (!!(RequestedTraceChannels & EGoogleARCoreLineTraceChannel::FeaturePoint))
1523       Объявляет — UARTrackedGeometry* TrackedGeometry = Session->GetUObjectManager()->GetTrackableFromHandle<UARTrackedGeometry>(TrackableHandle, Session);
1524       Вызывает check(TrackedGeometry)
1525       Объявляет — FARTraceResult UEHitResult(Session->GetARSystem(), Distance, EARLineTraceChannels::FeaturePoint, HitTransform, TrackedGeometry);
1526       Вызывает OutHitResults.Add(UEHitResult)
1527       Переходит к следующей итерации — continue;
1530   Если (TrackableType == AR_TRACKABLE_PLANE)
1532     Объявляет — ArPlane* PlaneHandle = reinterpret_cast<ArPlane*>(TrackableHandle);
1533     Если (!!(RequestedTraceChannels & EGoogleARCoreLineTraceChannel::PlaneUsingBoundaryPolygon))
1535       Объявляет — int32 PointInsidePolygon = 0;
1536       Вызывает ArPlane_isPoseInPolygon(SessionHandle, PlaneHandle, HitResultPoseHandle, &PointInsidePolygon)
1537       Если (PointInsidePolygon)
1539         Объявляет — UARTrackedGeometry* TrackedGeometry = Session->GetUObjectManager()->GetTrackableFromHandle<UARTrackedGeometry>(TrackableHandle, Session);
1540         Вызывает check(TrackedGeometry)
1541         Объявляет — FARTraceResult UEHitResult(Session->GetARSystem(), Distance, EARLineTraceChannels::PlaneUsingBoundaryPolygon, HitTransform, TrackedGeometry);
1542         Вызывает OutHitResults.Add(UEHitResult)
1543         Переходит к следующей итерации — continue;
1546     Если (!!(RequestedTraceChannels & EGoogleARCoreLineTraceChannel::PlaneUsingExtent))
1548       Объявляет — int32 PointInsideExtents = 0;
1549       Вызывает ArPlane_isPoseInExtents(SessionHandle, PlaneHandle, HitResultPoseHandle, &PointInsideExtents)
1550       Если (PointInsideExtents)
1552         Объявляет — UARTrackedGeometry* TrackedGeometry = Session->GetUObjectManager()->GetTrackableFromHandle<UARTrackedGeometry>(TrackableHandle, Session);
1553         Вызывает check(TrackedGeometry)
1554         Объявляет — FARTraceResult UEHitResult(Session->GetARSystem(), Distance, EARLineTraceChannels::PlaneUsingExtent, HitTransform, TrackedGeometry);
1555         Вызывает OutHitResults.Add(UEHitResult)
1556         Переходит к следующей итерации — continue;
1559     Если (!!(RequestedTraceChannels & EGoogleARCoreLineTraceChannel::InfinitePlane))
1561       Объявляет — UARTrackedGeometry* TrackedGeometry = Session->GetUObjectManager()->GetTrackableFromHandle<UARTrackedGeometry>(TrackableHandle, Session);
1562       Вызывает check(TrackedGeometry)
1563       Объявляет — FARTraceResult UEHitResult(Session->GetARSystem(), Distance, EARLineTraceChannels::GroundPlane, HitTransform, TrackedGeometry);
1564       Вызывает OutHitResults.Add(UEHitResult)
1565       Переходит к следующей итерации — continue;
1568   Если (TrackableType == AR_TRACKABLE_AUGMENTED_IMAGE)
1570     Если (!!(RequestedTraceChannels & EGoogleARCoreLineTraceChannel::AugmentedImage))
1572       Объявляет — UARTrackedGeometry* TrackedGeometry = Session->GetUObjectManager()->GetTrackableFromHandle<UARTrackedGeometry>(TrackableHandle, Session);
1573       Вызывает check(TrackedGeometry)
1574       Объявляет — FARTraceResult UEHitResult(Session->GetARSystem(), Distance, EARLineTraceChannels::PlaneUsingExtent, HitTransform, TrackedGeometry);
1575       Вызывает OutHitResults.Add(UEHitResult)
1576       Переходит к следующей итерации — continue;
1581   Вызывает ArTrackable_release(TrackableHandle)
1584 Вызывает ArHitResult_destroy(HitResultHandle)
1585 Вызывает ArPose_destroy(HitResultPoseHandle)
```

<a id="sym-591015"></a>

## UGoogleARCorePointCloud::~UGoogleARCorePointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1592 · function

```
UGoogleARCorePointCloud::~UGoogleARCorePointCloud()
```

Передаёт управление ReleasePointCloud без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1592–1595

```
1594 Вызывает ReleasePointCloud()
```

<a id="sym-591016"></a>

## UGoogleARCorePointCloud::GetUpdateTimestamp

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1597 · function

```
int64 UGoogleARCorePointCloud::GetUpdateTimestamp()
```

AST · строки 1597–1608

```
1599 Если (CheckIsSessionValid("ARCorePointCloud", Session))
1601   Ветка препроцессора — #if PLATFORM_ANDROID
1602     Объявляет — int64_t TimeStamp = 0;
1603     Вызывает ArPointCloud_getTimestamp(Session.Pin()->GetHandle(), PointCloudHandle, &TimeStamp)
1604     Возвращает TimeStamp
1607 Возвращает 0
```

<a id="sym-591017"></a>

## UGoogleARCorePointCloud::IsUpdated

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1610 · function

```
bool UGoogleARCorePointCloud::IsUpdated()
```

AST · строки 1610–1613

```
1612 Возвращает bIsUpdated
```

<a id="sym-591018"></a>

## UGoogleARCorePointCloud::GetPointNum

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1615 · function

```
int UGoogleARCorePointCloud::GetPointNum()
```

AST · строки 1615–1625

```
1617 Объявляет — int PointNum = 0;
1618 Если (CheckIsSessionValid("ARCorePointCloud", Session))
1620   Ветка препроцессора — #if PLATFORM_ANDROID
1621     Вызывает ArPointCloud_getNumberOfPoints(Session.Pin()->GetHandle(), PointCloudHandle, &PointNum)
1624 Возвращает PointNum
```

<a id="sym-591019"></a>

## UGoogleARCorePointCloud::GetPoint

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1627 · function

```
void UGoogleARCorePointCloud::GetPoint(int Index,FVector & OutWorldPosition,float & OutConfidence)
```

AST · строки 1627–1651

```
1629 Объявляет — FVector Point = FVector::ZeroVector;
1630 Объявляет — float Confidence = 0.0;
1631 Если (CheckIsSessionValid("ARCorePointCloud", Session))
1633   Ветка препроцессора — #if PLATFORM_ANDROID
1634     Объявляет — const float* PointData = nullptr;
1635     Вызывает ArPointCloud_getData(Session.Pin()->GetHandle(), PointCloudHandle, &PointData)
1637     Записывает в Point.Y значение PointData[Index * 4]
1638     Записывает в Point.Z значение PointData[Index * 4 + 1]
1639     Записывает в Point.X значение -PointData[Index * 4 + 2]
1641     Записывает в Point значение Point * Session.Pin()->GetWorldToMeterScale()
1642     Объявляет — FTransform PointLocalTransform(Point);
1643     Объявляет — TSharedRef<FARSupportInterface , ESPMode::ThreadSafe> ARSystem = Session.Pin()->GetARSystem();
1644     Объявляет — FTransform PointWorldTransform = PointLocalTransform * ARSystem->GetAlignmentTransform() * ARSystem->GetXRTrackingSystem()->GetTrackingToWorldTransform();
1645     Записывает в Point значение PointWorldTransform.GetTranslation()
1646     Записывает в Confidence значение PointData[Index * 4 + 3]
1649 Записывает в OutWorldPosition значение Point
1650 Записывает в OutConfidence значение Confidence
```

<a id="sym-591020"></a>

## UGoogleARCorePointCloud::GetPointId

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1653 · function

```
int UGoogleARCorePointCloud::GetPointId(int Index)
```

AST · строки 1653–1665

```
1655 Объявляет — int Id = 0;
1656 Если (CheckIsSessionValid("ARCorePointCloud", Session))
1658   Ветка препроцессора — #if PLATFORM_ANDROID
1659     Объявляет — const int32_t* Ids = 0;
1660     Вызывает ArPointCloud_getPointIds(Session.Pin()->GetHandle(), PointCloudHandle, &Ids)
1661     Записывает в Id значение Ids[Index]
1664 Возвращает Id
```

<a id="sym-591021"></a>

## UGoogleARCorePointCloud::GetPointInTrackingSpace

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1667 · function

```
void UGoogleARCorePointCloud::GetPointInTrackingSpace(int Index,FVector & OutTrackingSpaceLocation,float & OutConfidence)
```

AST · строки 1667–1687

```
1669 Объявляет — FVector Point = FVector::ZeroVector;
1670 Объявляет — float Confidence = 0.0;
1671 Если (CheckIsSessionValid("ARCorePointCloud", Session))
1673   Ветка препроцессора — #if PLATFORM_ANDROID
1674     Объявляет — const float* PointData = nullptr;
1675     Вызывает ArPointCloud_getData(Session.Pin()->GetHandle(), PointCloudHandle, &PointData)
1677     Записывает в Point.Y значение PointData[Index * 4]
1678     Записывает в Point.Z значение PointData[Index * 4 + 1]
1679     Записывает в Point.X значение -PointData[Index * 4 + 2]
1680     Записывает в Confidence значение PointData[Index * 4 + 3]
1682     Записывает в Point значение Point * Session.Pin()->GetWorldToMeterScale()
1685 Записывает в OutTrackingSpaceLocation значение Point
1686 Записывает в OutConfidence значение Confidence
```

<a id="sym-591022"></a>

## UGoogleARCorePointCloud::ReleasePointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1689 · function

```
void UGoogleARCorePointCloud::ReleasePointCloud()
```

AST · строки 1689–1698

```
1691 Ветка препроцессора — #if PLATFORM_ANDROID
1692   Если (PointCloudHandle)
1694     Вызывает ArPointCloud_release(PointCloudHandle)
1695     Записывает в PointCloudHandle значение nullptr
```

<a id="sym-591023"></a>

## UGoogleARCoreUObjectManager::DumpTrackableHandleMap

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1701 · function

```
void UGoogleARCoreUObjectManager::DumpTrackableHandleMap(const ArSession * SessionHandle)
```

AST с фрагментами · строки 1701–1726

```
1703 Перебор — for (auto KeyValuePair : TrackableHandleMap)
1705   Объявляет — ArTrackable* TrackableHandle = KeyValuePair.Key.AsRawPointer<ArTrackable>();
1706   Объявляет — UARTrackedGeometry* TrackedGeometry = KeyValuePair.Value.TrackedGeometry;
1708   Объявляет — ArTrackableType TrackableType = ArTrackableType::AR_TRACKABLE_NOT_VALID;
1709   Вызывает ArTrackable_getType(SessionHandle, TrackableHandle, &TrackableType)
1710   Объявляет — ArTrackingState ARTrackingState = ArTrackingState::AR_TRACKING_STATE_STOPPED;
1711   Вызывает ArTrackable_getTrackingState(SessionHandle, TrackableHandle, &ARTrackingState)
1713   Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "TrackableHandle - address: %p, type: 0x%x, tracking state: %d", TrackableHandle, (int)TrackableType, (int)ARTrackingState)
1715   Если (TrackedGeometry != nullptr)
1717     Объявляет — FGoogleARCoreTrackableResource* NativeResource = reinterpret_cast<FGoogleARCoreTrackableResource*>(TrackedGeometry->GetNativeResource());
1718     Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "TrackedGeometry - NativeResource:%p, type: %ls, tracking state: %d", NativeResource->GetNativeHandle(), *TrackedGeometry->GetClass()->GetFName().ToString(), (int)TrackedGeometry->GetTrackingState())
1721   Иначе
1723     Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "TrackedGeometry - InValid or Pending Kill.")
```

<a id="sym-591024"></a>

## UGoogleARCoreUObjectManager::TrackableHandleToGuid

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1730 · function

```
FGuid UGoogleARCoreUObjectManager::TrackableHandleToGuid(const ArTrackable * TrackableHandle)
```

AST · строки 1730–1748

```
1733 Объявляет — FGuid Guid = BaseGuid;
1734 Если (TrackableHandle == nullptr)
1736   Вызывает Guid.Invalidate()
1738 Иначе
1740   Объявляет — UPTRINT IntPtr = reinterpret_cast<UPTRINT>(TrackableHandle);
1741   Если (sizeof(UPTRINT) > 4)
1743     Обновляет Guid[0] операцией ^= с (static_cast<uint64>(IntPtr) >> 32)
1745   Обновляет Guid[1] операцией ^= с IntPtr & 0xFFFFFFFF
1747 Возвращает Guid
```

<a id="sym-591025"></a>

## UGoogleARCoreUObjectManager::GuidToTrackableHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1752 · function

```
ArTrackable * UGoogleARCoreUObjectManager::GuidToTrackableHandle(const FGuid & Guid)
```

AST · строки 1752–1770

```
1754 Объявляет — UPTRINT IntPtr = 0;
1757 Если (Guid[2] != BaseGuid[2] || Guid[3] != BaseGuid[3] || (sizeof(UPTRINT) == 4 && Guid[0] != BaseGuid[0]))
1759   Возвращает nullptr
1761 Если (sizeof(UPTRINT) > 4)
1763   Записывает в IntPtr значение static_cast<UPTRINT>(static_cast<uint64>(Guid[0] ^ BaseGuid[0]) << 32)
1765 Обновляет IntPtr операцией |= с (Guid[1] ^ BaseGuid[1]) & 0xFFFFFFFF
1767 Объявляет — ArTrackable* Result = reinterpret_cast<ArTrackable*>(IntPtr);
1769 Возвращает Result
```

<a id="sym-591026"></a>

## FGoogleARCoreSession::GetLatestFrameRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1774 · function

```
void * FGoogleARCoreSession::GetLatestFrameRawPointer()
```

AST · строки 1774–1781

```
1776 Ветка препроцессора — #if PLATFORM_ANDROID
1777   Возвращает reinterpret_cast<void*>(LatestFrame->GetHandle())
1778   Ветка препроцессора — #else
1779     Возвращает nullptr
```

<a id="sym-591027"></a>

## FGoogleARCoreSession::IsSceneDepthEnabled

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1783 · function

```
bool FGoogleARCoreSession::IsSceneDepthEnabled() const
```

AST · строки 1783–1795

```
1785 Ветка препроцессора — #if PLATFORM_ANDROID
1786   Если (SessionHandle && ConfigHandle)
1788     Объявляет — ArDepthMode DepthMode = AR_DEPTH_MODE_DISABLED;
1789     Вызывает ArConfig_getDepthMode(SessionHandle, ConfigHandle, &DepthMode)
1790     Возвращает DepthMode != AR_DEPTH_MODE_DISABLED
1794 Возвращает false
```

<a id="sym-591028"></a>

## UGoogleARCoreUObjectManager::UGoogleARCoreUObjectManager

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1797 · function

```
UGoogleARCoreUObjectManager::UGoogleARCoreUObjectManager()
```

AST · строки 1797–1806

```
1799 Если (!HasAnyFlags(RF_ClassDefaultObject))
1801   Записывает в SpawnARActorDelegateHandle значение UARLifeCycleComponent::OnSpawnARActorDelegate.AddUObject(this, &UGoogleARCoreUObjectManager::OnSpawnARActor)
1802   Ветка препроцессора — #if PLATFORM_ANDROID
1803     Записывает в BaseGuid значение FGuid::NewGuid()
```

<a id="sym-591029"></a>

## UGoogleARCoreUObjectManager::~UGoogleARCoreUObjectManager

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1808 · function

```
UGoogleARCoreUObjectManager::~UGoogleARCoreUObjectManager()
```

Передаёт управление UARLifeCycleComponent::OnSpawnARActorDelegate.Remove с аргументами SpawnARActorDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1808–1811

```
1810 Вызывает UARLifeCycleComponent::OnSpawnARActorDelegate.Remove(SpawnARActorDelegateHandle)
```

<a id="sym-591030"></a>

## UGoogleARCoreUObjectManager::AccessSessionConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1814 · function

```
UARSessionConfig & UGoogleARCoreUObjectManager::AccessSessionConfig()
```

Границы Ctags · строки 1814–1817

```
1816 Возвращает FGoogleARCoreDevice::GetInstance()->GetARSystem()->AccessSessionConfig()
```

<a id="sym-591031"></a>

## UGoogleARCoreUObjectManager::OnSpawnARActor

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1819 · function

```
void UGoogleARCoreUObjectManager::OnSpawnARActor(AARActor * NewARActor,UARComponent * NewARComponent,FGuid NativeID)
```

AST · строки 1819–1847

```
1821 Ветка препроцессора — #if PLATFORM_ANDROID
1822   Объявляет — FTrackedGeometryGroup* TrackedGeometryGroup = TrackableHandleMap.Find(GuidToTrackableHandle(NativeID));
1823   Если (TrackedGeometryGroup != nullptr)
1826     Вызывает check(TrackedGeometryGroup->ARActor == nullptr)
1827     Вызывает check(TrackedGeometryGroup->ARComponent == nullptr)
1829     Вызывает check(NewARActor)
1830     Вызывает check(NewARComponent)
1832     Записывает в TrackedGeometryGroup->ARActor значение NewARActor
1833     Записывает в TrackedGeometryGroup->ARComponent значение NewARComponent
1836     Вызывает TrackedGeometryGroup->ARComponent->Update(TrackedGeometryGroup->TrackedGeometry)
1837     Если (auto TrackingSystem = FGoogleARCoreXRTrackingSystem::GetInstance())
1839       Вызывает TrackingSystem->OnTrackableAdded(TrackedGeometryGroup->TrackedGeometry)
1842   Иначе
1844     Вызывает UE_LOGF(LogGoogleARCoreAPI, Warning, "AR NativeID not found.  Make sure to set this on the ARComponent!")
```

<a id="sym-591032"></a>

## FGoogleARCoreCameraConfig::FGoogleARCoreCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1849 · function

```
FGoogleARCoreCameraConfig::FGoogleARCoreCameraConfig()
```

AST · строки 1849–1857

```
1851 Ветка препроцессора — #if PLATFORM_ANDROID
1852   Операция — static_assert((int32)EGoogleARCoreCameraFPS::FPS_30 == AR_CAMERA_CONFIG_TARGET_FPS_30, "");
1853   Операция — static_assert((int32)EGoogleARCoreCameraFPS::FPS_60 == AR_CAMERA_CONFIG_TARGET_FPS_60, "");
1854   Операция — static_assert((int32)EGoogleARCoreCameraDepthSensorUsage::DepthSensor_RequireAndUse == AR_CAMERA_CONFIG_DEPTH_SENSOR_USAGE_REQUIRE_AND_USE, "");
1855   Операция — static_assert((int32)EGoogleARCoreCameraDepthSensorUsage::DepthSensor_DoNotUse == AR_CAMERA_CONFIG_DEPTH_SENSOR_USAGE_DO_NOT_USE, "");
```

<a id="sym-591033"></a>

## FGoogleARCoreCameraConfig::GetMaxFPS

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1859 · function

```
int32 FGoogleARCoreCameraConfig::GetMaxFPS() const
```

AST · строки 1859–1862

```
1861 Возвращает TargetFPS & (int32)EGoogleARCoreCameraFPS::FPS_60 ? 60 : 30
```

<a id="sym-591034"></a>

## FGoogleARCoreCameraConfig::SetMaxFPS

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1864 · function

```
void FGoogleARCoreCameraConfig::SetMaxFPS(int32 MaxFPS)
```

AST · строки 1864–1874

```
1866 Если (MaxFPS > 30)
1868   Записывает в TargetFPS значение (int32)EGoogleARCoreCameraFPS::FPS_60 | (int32)EGoogleARCoreCameraFPS::FPS_30
1870 Иначе
1872   Записывает в TargetFPS значение (int32)EGoogleARCoreCameraFPS::FPS_30
```

<a id="sym-591035"></a>

## FGoogleARCoreCameraConfig::ToLogString

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1876 · function

```
FString FGoogleARCoreCameraConfig::ToLogString() const
```

AST · строки 1876–1881

```
1878 Объявляет — FString LogString = FString::Printf(TEXT("CameraImageResolution (%d x %d), CameraTextureResolution (%d x %d), CameraID (%s), TargetFPS Mode (%d, %d Max FPS), DepthSensorUsage Mode (%d), Facing (%i)"), CameraImageResolution.X, CameraImageResolution.Y, CameraTextureResolution.X, CameraTextureResolution.Y, *CameraID, TargetFPS, GetMaxFPS(), DepthSensorUsage, (int32)CameraFacing);
1880 Возвращает MoveTemp(LogString)
```

<a id="sym-591036"></a>

## FGoogleARCoreCameraConfig::IsCompatibleWith

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1883 · function

```
bool FGoogleARCoreCameraConfig::IsCompatibleWith(const FGoogleARCoreCameraConfig & OtherConfig) const
```

AST · строки 1883–1908

```
1885 Если (CameraImageResolution != OtherConfig.CameraImageResolution || CameraTextureResolution != OtherConfig.CameraTextureResolution || CameraID != OtherConfig.CameraID || CameraFacing != OtherConfig.CameraFacing)
1890   Возвращает false
1893 Объявляет — static const int32 FPS_ALL = (int32)EGoogleARCoreCameraFPS::FPS_30 | (int32)EGoogleARCoreCameraFPS::FPS_60;
1894 Объявляет — static const int32 DepthSensorUsage_ALL = (int32)EGoogleARCoreCameraDepthSensorUsage::DepthSensor_RequireAndUse | (int32)EGoogleARCoreCameraDepthSensorUsage::DepthSensor_DoNotUse;
1901 Объявляет — int32 MyTargetFPS = TargetFPS ? TargetFPS : FPS_ALL;
1902 Объявляет — int32 OtherTargetFPS = OtherConfig.TargetFPS ? OtherConfig.TargetFPS : FPS_ALL;
1904 Объявляет — int32 MyDepthSensorUsage = DepthSensorUsage ? DepthSensorUsage : DepthSensorUsage_ALL;
1905 Объявляет — int32 OtherDepthSensorUsage = OtherConfig.DepthSensorUsage ? OtherConfig.DepthSensorUsage : DepthSensorUsage_ALL;
1907 Возвращает (MyTargetFPS & OtherTargetFPS) && (MyDepthSensorUsage & OtherDepthSensorUsage)
```

<a id="sym-591037"></a>

## UGoogleARCoreUObjectManager::RemoveTrackable

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1910 · function

```
UARTrackedGeometry * UGoogleARCoreUObjectManager::RemoveTrackable(FARCorePointer Pointer)
```

AST · строки 1910–1935

```
1912 Если (auto Record = TrackableHandleMap.Find(Pointer))
1914   Если (Record->ARComponent)
1916     Вызывает Record->ARComponent->Remove(Record->TrackedGeometry)
1917     Вызывает AARActor::RequestDestroyARActor(Record->ARActor)
1920   Если (Record->TrackedGeometry)
1922     Вызывает Record->TrackedGeometry->UpdateTrackingState(EARTrackingState::StoppedTracking)
1923     Если (auto TrackingSystem = FGoogleARCoreXRTrackingSystem::GetInstance())
1925       Вызывает TrackingSystem->OnTrackableRemoved(Record->TrackedGeometry)
1929   Объявляет — auto RemovedGeometry = Record->TrackedGeometry;
1930   Вызывает TrackableHandleMap.Remove(Pointer)
1931   Возвращает RemovedGeometry
1934 Возвращает nullptr
```

<a id="sym-591038"></a>

## UGoogleARCoreUObjectManager::ClearTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1937 · function

```
void UGoogleARCoreUObjectManager::ClearTrackables()
```

AST · строки 1937–1948

```
1939 Объявляет — TArray<FARCorePointer> Pointers;
1940 Вызывает TrackableHandleMap.GetKeys(Pointers)
1941 Перебор — for (auto Pointer : Pointers)
1943   Вызывает RemoveTrackable(Pointer)
1947 Записывает в TrackableHandleMap значение {}
```

<a id="sym-591039"></a>

## UGoogleARCoreUObjectManager::GetBaseTrackableFromHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1951 · function

```
const FTrackedGeometryGroup * UGoogleARCoreUObjectManager::GetBaseTrackableFromHandle(ArTrackable * TrackableHandle,FGoogleARCoreSession * Session)
```

AST · строки 1951–2031

```
1953 Если (!TrackableHandleMap.Contains(TrackableHandle) || (TrackableHandleMap[TrackableHandle].TrackedGeometry == nullptr) || TrackableHandleMap[TrackableHandle].TrackedGeometry->GetTrackingState() == EARTrackingState::StoppedTracking)
1958   Объявляет — UARTrackedGeometry* NewTrackableObject = nullptr;
1959   Объявляет — ArTrackableType TrackableType = ArTrackableType::AR_TRACKABLE_NOT_VALID;
1960   Вызывает ArTrackable_getType(Session->GetHandle(), TrackableHandle, &TrackableType)
1961   Объявляет — IARRef* NativeResource = nullptr;
1962   Объявляет — UClass* ARComponentClass = nullptr;
1963   Если (TrackableType == ArTrackableType::AR_TRACKABLE_PLANE)
1965     Записывает в NewTrackableObject значение NewObject<UARPlaneGeometry>()
1966     Записывает в NativeResource значение new FGoogleARCoreTrackedPlaneResource(Session->AsShared(), TrackableHandle, NewTrackableObject)
1967     Записывает в ARComponentClass значение AccessSessionConfig().GetPlaneComponentClass()
1969   Иначе
1969     Если (TrackableType == ArTrackableType::AR_TRACKABLE_POINT)
1971       Записывает в NewTrackableObject значение NewObject<UARTrackedPoint>()
1972       Записывает в NativeResource значение new FGoogleARCoreTrackedPointResource(Session->AsShared(), TrackableHandle, NewTrackableObject)
1973       Записывает в ARComponentClass значение AccessSessionConfig().GetPointComponentClass()
1975     Иначе
1975       Если (TrackableType == ArTrackableType::AR_TRACKABLE_AUGMENTED_IMAGE)
1977         Записывает в NewTrackableObject значение NewObject<UGoogleARCoreAugmentedImage>()
1978         Записывает в NativeResource значение new FGoogleARCoreAugmentedImageResource(Session->AsShared(), TrackableHandle, NewTrackableObject)
1979         Записывает в ARComponentClass значение AccessSessionConfig().GetImageComponentClass()
1981       Иначе
1981         Если (TrackableType == ArTrackableType::AR_TRACKABLE_FACE)
1983           Записывает в NewTrackableObject значение NewObject<UGoogleARCoreAugmentedFace>()
1984           Записывает в NativeResource значение new FGoogleARCoreAugmentedFaceResource(Session->AsShared(), TrackableHandle, NewTrackableObject)
1985           Записывает в ARComponentClass значение AccessSessionConfig().GetFaceComponentClass()
1987         Иначе
1987           Если (TrackableType == ArTrackableType::AR_TRACKABLE_DEPTH_POINT)
1993             Вызывает ArTrackable_release(TrackableHandle)
1994             Возвращает nullptr
1997   Вызывает check(TrackableType != ArTrackableType::AR_TRACKABLE_INSTANT_PLACEMENT_POINT)
2000   Вызывает checkf(NewTrackableObject, TEXT("Unknown ARCore Trackable Type: %d"), TrackableType)
2002   Вызывает NewTrackableObject->InitializeNativeResource(NativeResource)
2003   Записывает в NativeResource значение nullptr
2005   Объявляет — FGoogleARCoreTrackableResource* TrackableResource = reinterpret_cast<FGoogleARCoreTrackableResource*>(NewTrackableObject->GetNativeResource());
2007   Объявляет — FTrackedGeometryGroup TrackedGeometryGroup(NewTrackableObject);
2010   Вызывает TrackableResource->UpdateGeometryData()
2013   Вызывает TrackableHandleMap.Add(TrackableHandle, TrackedGeometryGroup)
2015   Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "Added NewTrackableObject: %ls %ls for handle 0x%llx of type %i, current total number of trackables: %d", *NewTrackableObject->GetName(), *NewTrackableObject->GetDebugName().ToString(), TrackableHandle, (int32)TrackableType, TrackableHandleMap.Num())
2018   Объявляет — const auto Guid = TrackableHandleToGuid(TrackableHandle);
2019   Записывает в NewTrackableObject->UniqueId значение Guid
2020   Вызывает AARActor::RequestSpawnARActor(Guid, ARComponentClass)
2022 Иначе
2025   Вызывает ArTrackable_release(TrackableHandle)
2028 Объявляет — const auto& Group = TrackableHandleMap[TrackableHandle];
2029 Вызывает checkf(Group.TrackedGeometry, TEXT("UGoogleARCoreUObjectManager failed to get a valid trackable %p from the map."), TrackableHandle)
2030 Возвращает &Group
```

<a id="sym-591040"></a>

## UGoogleARCoreUObjectManager::RemoveInvalidTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 2033 · function

```
void UGoogleARCoreUObjectManager::RemoveInvalidTrackables(const TArray<ArTrackable * > & ValidTrackables,TArray<UARPin * > & ARPinsToRemove)
```

AST · строки 2033–2065

```
2035 Объявляет — TArray<FARCorePointer> InvalidPointers;
2036 Перебор — for (auto Itr : TrackableHandleMap)
2038   Объявляет — auto TrackableHandle = Itr.Key.AsRawPointer<ArTrackable>();
2040   Если (!ValidTrackables.Contains(TrackableHandle))
2042     Вызывает InvalidPointers.Add(Itr.Key)
2046 Объявляет — TArray<UARTrackedGeometry*> RemovedGeometries;
2047 Перебор — for (auto Pointer : InvalidPointers)
2049   Если (auto RemovedGeometry = RemoveTrackable(Pointer))
2051     Вызывает RemovedGeometries.Add(RemovedGeometry)
2055 Перебор — for (auto Itr : HandleToAnchorMap)
2057   Если (auto Pin = Itr.Value)
2059     Если (RemovedGeometries.Contains(Pin->GetTrackedGeometry()))
2061       Вызывает ARPinsToRemove.Add(Pin)
```

<a id="sym-591041"></a>

## FGoogleARCoreFrame::GetTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 2067 · function

```
TArray<ArTrackable * > FGoogleARCoreFrame::GetTrackables(const ArSession * SessionHandle,ArTrackableList * ListHandle,bool bRemoveSubsumedPlanes)
```

AST · строки 2067–2112

```
2069 Объявляет — TArray<ArTrackable*> Trackables;
2070 Если (SessionHandle && ListHandle)
2072   Объявляет — int TrackableListSize = 0;
2073   Вызывает ArTrackableList_getSize(SessionHandle, ListHandle, &TrackableListSize)
2074   Цикл — for (auto Index = 0; Index < TrackableListSize; ++Index)
2076     Объявляет — ArTrackable* TrackableHandle = nullptr;
2077     Вызывает ArTrackableList_acquireItem(SessionHandle, ListHandle, Index, &TrackableHandle)
2080     Объявляет — auto bSubsumed = false;
2081     Если (bRemoveSubsumedPlanes)
2083       Объявляет — ArTrackableType TrackableType;
2084       Вызывает ArTrackable_getType(SessionHandle, TrackableHandle, &TrackableType)
2085       Если (TrackableType == AR_TRACKABLE_PLANE)
2087         Объявляет — ArPlane* SubsumedByPlaneHandle = nullptr;
2088         Вызывает ArPlane_acquireSubsumedBy(SessionHandle, (ArPlane*)TrackableHandle, &SubsumedByPlaneHandle)
2089         Если (SubsumedByPlaneHandle)
2091           Записывает в bSubsumed значение true
2095     Иначе
2097       Записывает в bSubsumed значение false
2100     Если (bSubsumed)
2102       Вызывает ArTrackable_release(TrackableHandle)
2104     Иначе
2106       Вызывает Trackables.Add(TrackableHandle)
2111 Возвращает MoveTemp(Trackables)
```

<a id="sym-591042"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGoogleARCoreAPI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-591043"></a>

## GetTrackableType

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 120 · function

```
ArTrackableType GetTrackableType(UClass * ClassType)
```

AST · строки 120–146

```
122 Если (ClassType == UARTrackedGeometry::StaticClass())
124   Возвращает ArTrackableType::AR_TRACKABLE_BASE_TRACKABLE
126 Иначе
126   Если (ClassType == UARPlaneGeometry::StaticClass())
128     Возвращает ArTrackableType::AR_TRACKABLE_PLANE
130   Иначе
130     Если (ClassType == UARTrackedPoint::StaticClass())
132       Возвращает ArTrackableType::AR_TRACKABLE_POINT
134     Иначе
134       Если (ClassType == UGoogleARCoreAugmentedImage::StaticClass())
136         Возвращает ArTrackableType::AR_TRACKABLE_AUGMENTED_IMAGE
138       Иначе
138         Если (ClassType == UGoogleARCoreAugmentedFace::StaticClass())
140           Возвращает ArTrackableType::AR_TRACKABLE_FACE
142         Иначе
144           Возвращает ArTrackableType::AR_TRACKABLE_NOT_VALID
```

<a id="sym-591044"></a>

## FARCorePointer::FARCorePointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 159 · prototype

```
FARCorePointer::FARCorePointer()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-591045"></a>

## FARCorePointer::FARCorePointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 161 · function

```
FARCorePointer::FARCorePointer(void * InPointer)
```

AST · строки 161–161

```
161 Инициализирует — : RawPointer(InPointer)
161 Пустое тело функции.
```

<a id="sym-591046"></a>

## FARCorePointer::AsRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 164 · function

```
T * FARCorePointer::AsRawPointer() const
```

AST · строки 164–167

```
166 Возвращает (T*)RawPointer
```

<a id="sym-591047"></a>

## GetTypeHash

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 169 · function

```
uint32 GetTypeHash(const FARCorePointer & Pointer)
```

AST · строки 169–172

```
171 Возвращает ::GetTypeHash(Pointer.RawPointer)
```

<a id="sym-591048"></a>

## FARCorePointer::operator ==

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 174 · function

```
bool FARCorePointer::operator ==(const FARCorePointer & Other) const
```

Результат определяет оператор == для левого операнда RawPointer и правого операнда Other.RawPointer.

AST · строки 174–177

```
176 Возвращает RawPointer == Other.RawPointer
```

<a id="sym-591049"></a>

## UGoogleARCoreUObjectManager::UGoogleARCoreUObjectManager

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 188 · prototype

```
UGoogleARCoreUObjectManager::UGoogleARCoreUObjectManager()
```

[Разбор связанной реализации](symbols-0592.md#sym-591028)

<a id="sym-591050"></a>

## UGoogleARCoreUObjectManager::~UGoogleARCoreUObjectManager

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 189 · prototype

```
UGoogleARCoreUObjectManager::~UGoogleARCoreUObjectManager()
```

[Разбор связанной реализации](symbols-0592.md#sym-591029)

<a id="sym-591051"></a>

## UGoogleARCoreUObjectManager::ClearTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 203 · prototype

```
void UGoogleARCoreUObjectManager::ClearTrackables()
```

[Разбор связанной реализации](symbols-0592.md#sym-591038)

<a id="sym-591052"></a>

## UGoogleARCoreUObjectManager::RemoveTrackable

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 206 · prototype

```
UARTrackedGeometry * UGoogleARCoreUObjectManager::RemoveTrackable(FARCorePointer Pointer)
```

[Разбор связанной реализации](symbols-0592.md#sym-591037)

Комментарий исходника

```
Returns the removed geometry
```

<a id="sym-591053"></a>

## UGoogleARCoreUObjectManager::GetBaseTrackableFromHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 209 · prototype

```
const FTrackedGeometryGroup * UGoogleARCoreUObjectManager::GetBaseTrackableFromHandle(ArTrackable * TrackableHandle,FGoogleARCoreSession * Session)
```

[Разбор связанной реализации](symbols-0592.md#sym-591039)

<a id="sym-591054"></a>

## UGoogleARCoreUObjectManager::GetTrackableFromHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 212 · function

```
T * UGoogleARCoreUObjectManager::GetTrackableFromHandle(ArTrackable * TrackableHandle,FGoogleARCoreSession * Session)
```

AST · строки 212–216

```
214 Объявляет — const FTrackedGeometryGroup* Group = GetBaseTrackableFromHandle(TrackableHandle, Session);
215 Возвращает Group ? CastChecked<T>(Group->TrackedGeometry) : nullptr
```

<a id="sym-591055"></a>

## UGoogleARCoreUObjectManager::DumpTrackableHandleMap

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 218 · prototype

```
void UGoogleARCoreUObjectManager::DumpTrackableHandleMap(const ArSession * SessionHandle)
```

[Разбор связанной реализации](symbols-0592.md#sym-591023)

<a id="sym-591056"></a>

## UGoogleARCoreUObjectManager::RemoveInvalidTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 220 · prototype

```
void UGoogleARCoreUObjectManager::RemoveInvalidTrackables(const TArray<ArTrackable * > & ValidTrackables,TArray<UARPin * > & ARPinsToRemove)
```

[Разбор связанной реализации](symbols-0592.md#sym-591040)

<a id="sym-591057"></a>

## UGoogleARCoreUObjectManager::AccessSessionConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 223 · prototype

```
UARSessionConfig & UGoogleARCoreUObjectManager::AccessSessionConfig()
```

[Разбор связанной реализации](symbols-0592.md#sym-591030)

<a id="sym-591058"></a>

## UGoogleARCoreUObjectManager::OnSpawnARActor

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 225 · prototype

```
void UGoogleARCoreUObjectManager::OnSpawnARActor(AARActor * NewARActor,UARComponent * NewARComponent,FGuid NativeID)
```

[Разбор связанной реализации](symbols-0592.md#sym-591031)

<a id="sym-591059"></a>

## UGoogleARCoreUObjectManager::TrackableHandleToGuid

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 233 · prototype

```
FGuid UGoogleARCoreUObjectManager::TrackableHandleToGuid(const ArTrackable * TrackableHandle)
```

[Разбор связанной реализации](symbols-0592.md#sym-591024)

Комментарий исходника

```
for mapping ArTrackable* to FGuids and back
```

<a id="sym-591060"></a>

## UGoogleARCoreUObjectManager::GuidToTrackableHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 234 · prototype

```
ArTrackable * UGoogleARCoreUObjectManager::GuidToTrackableHandle(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-0592.md#sym-591025)

<a id="sym-591061"></a>

## FGoogleARCoreAPKManager::CheckARCoreAPKAvailability

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 242 · prototype

```
EGoogleARCoreAvailability FGoogleARCoreAPKManager::CheckARCoreAPKAvailability()
```

[Разбор связанной реализации](symbols-0591.md#sym-590961)

<a id="sym-591062"></a>

## FGoogleARCoreAPKManager::RequestInstall

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 243 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreAPKManager::RequestInstall(bool bUserRequestedInstall,EGoogleARCoreInstallStatus & OutInstallStatus)
```

[Разбор связанной реализации](symbols-0591.md#sym-590962)

<a id="sym-591063"></a>

## FGoogleARCoreSession::CreateARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 251 · prototype

```
TSharedPtr<FGoogleARCoreSession> FGoogleARCoreSession::CreateARCoreSession()
```

[Разбор связанной реализации](symbols-0592.md#sym-591013)

<a id="sym-591064"></a>

## FGoogleARCoreSession::FGoogleARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 253 · prototype

```
FGoogleARCoreSession::FGoogleARCoreSession()
```

[Разбор связанной реализации](symbols-0591.md#sym-590963)

<a id="sym-591065"></a>

## FGoogleARCoreSession::~FGoogleARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 254 · prototype

```
FGoogleARCoreSession::~FGoogleARCoreSession()
```

[Разбор связанной реализации](symbols-0591.md#sym-590964)

<a id="sym-591066"></a>

## FGoogleARCoreSession::GetSessionCreateStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 257 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::GetSessionCreateStatus()
```

[Разбор связанной реализации](symbols-0591.md#sym-590965)

Комментарий исходника

```
Properties
```

<a id="sym-591067"></a>

## FGoogleARCoreSession::GetUObjectManager

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 258 · prototype

```
UGoogleARCoreUObjectManager * FGoogleARCoreSession::GetUObjectManager()
```

[Разбор связанной реализации](symbols-0591.md#sym-590966)

<a id="sym-591068"></a>

## FGoogleARCoreSession::GetWorldToMeterScale

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 259 · prototype

```
float FGoogleARCoreSession::GetWorldToMeterScale()
```

[Разбор связанной реализации](symbols-0591.md#sym-590967)

<a id="sym-591069"></a>

## FGoogleARCoreSession::SetARSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 260 · function

```
void FGoogleARCoreSession::SetARSystem(TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> InArSystem)
```

Выполняет присваивание ARSystem из InArSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–260

```
260 Записывает в ARSystem значение InArSystem
```

<a id="sym-591070"></a>

## FGoogleARCoreSession::GetARSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 261 · function

```
TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> FGoogleARCoreSession::GetARSystem()
```

Возвращает результат ARSystem.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает ARSystem.ToSharedRef()
```

<a id="sym-591071"></a>

## FGoogleARCoreSession::GetHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 263 · prototype

```
ArSession * FGoogleARCoreSession::GetHandle()
```

[Разбор связанной реализации](symbols-0591.md#sym-590968)

<a id="sym-591072"></a>

## FGoogleARCoreSession::IsConfigSupported

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 267 · prototype

```
bool FGoogleARCoreSession::IsConfigSupported(const UARSessionConfig & Config)
```

[Разбор связанной реализации](symbols-0591.md#sym-590969)

Комментарий исходника

```
Lifecycle
```

<a id="sym-591073"></a>

## FGoogleARCoreSession::ConfigSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 268 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::ConfigSession(const UARSessionConfig & Config)
```

[Разбор связанной реализации](symbols-0591.md#sym-590970)

<a id="sym-591074"></a>

## FGoogleARCoreSession::GetCurrentSessionConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 269 · prototype

```
const UARSessionConfig * FGoogleARCoreSession::GetCurrentSessionConfig()
```

[Разбор связанной реализации](symbols-0591.md#sym-590971)

<a id="sym-591075"></a>

## FGoogleARCoreSession::GetSupportedCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 270 · prototype

```
TArray<FGoogleARCoreCameraConfig> FGoogleARCoreSession::GetSupportedCameraConfig(EGoogleARCoreCameraFacing CameraFacing)
```

[Разбор связанной реализации](symbols-0591.md#sym-590972)

<a id="sym-591076"></a>

## FGoogleARCoreSession::SetCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 271 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::SetCameraConfig(FGoogleARCoreCameraConfig CameraConfig)
```

[Разбор связанной реализации](symbols-0591.md#sym-590973)

<a id="sym-591077"></a>

## FGoogleARCoreSession::GetARCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 272 · prototype

```
void FGoogleARCoreSession::GetARCameraConfig(FGoogleARCoreCameraConfig & OutCurrentCameraConfig)
```

[Разбор связанной реализации](symbols-0591.md#sym-590974)

<a id="sym-591078"></a>

## FGoogleARCoreSession::AddRuntimeAugmentedImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 273 · prototype

```
int FGoogleARCoreSession::AddRuntimeAugmentedImage(UGoogleARCoreAugmentedImageDatabase * TargetImageDatabase,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString ImageName,float ImageWidthInMeter)
```

[Разбор связанной реализации](symbols-0591.md#sym-590975)

<a id="sym-591079"></a>

## FGoogleARCoreSession::AddRuntimeCandidateImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 275 · prototype

```
bool FGoogleARCoreSession::AddRuntimeCandidateImage(UARSessionConfig * SessionConfig,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString FriendlyName,float PhysicalWidth)
```

[Разбор связанной реализации](symbols-0591.md#sym-590976)

<a id="sym-591080"></a>

## FGoogleARCoreSession::Resume

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 277 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::Resume()
```

[Разбор связанной реализации](symbols-0591.md#sym-590977)

<a id="sym-591081"></a>

## FGoogleARCoreSession::Pause

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 278 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::Pause()
```

[Разбор связанной реализации](symbols-0591.md#sym-590978)

<a id="sym-591082"></a>

## FGoogleARCoreSession::Update

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 279 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::Update(float WorldToMeterScale)
```

[Разбор связанной реализации](symbols-0591.md#sym-590979)

<a id="sym-591083"></a>

## FGoogleARCoreSession::GetLatestFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 280 · prototype

```
const FGoogleARCoreFrame * FGoogleARCoreSession::GetLatestFrame()
```

[Разбор связанной реализации](symbols-0591.md#sym-590980)

<a id="sym-591084"></a>

## FGoogleARCoreSession::GetFrameNum

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 281 · prototype

```
uint32 FGoogleARCoreSession::GetFrameNum()
```

[Разбор связанной реализации](symbols-0591.md#sym-590981)

<a id="sym-591085"></a>

## FGoogleARCoreSession::SetCameraTextureIds

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 283 · prototype

```
void FGoogleARCoreSession::SetCameraTextureIds(const TArray<uint32_t> & TextureIds)
```

[Разбор связанной реализации](symbols-0591.md#sym-590982)

<a id="sym-591086"></a>

## FGoogleARCoreSession::SetDisplayGeometry

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 284 · prototype

```
void FGoogleARCoreSession::SetDisplayGeometry(int Rotation,int Width,int Height)
```

[Разбор связанной реализации](symbols-0591.md#sym-590983)

<a id="sym-591087"></a>

## FGoogleARCoreSession::CreateARAnchor

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 287 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::CreateARAnchor(const FTransform & TransfromInTrackingSpace,UARTrackedGeometry * TrackedGeometry,USceneComponent * ComponentToPin,FName InDebugName,UARPin * & OutAnchor)
```

[Разбор связанной реализации](symbols-0591.md#sym-590984)

Комментарий исходника

```
Anchor API
```

<a id="sym-591088"></a>

## FGoogleARCoreSession::TryGetOrCreatePinForNativeResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 288 · prototype

```
bool FGoogleARCoreSession::TryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InPinName,UARPin * & OutPin)
```

[Разбор связанной реализации](symbols-0591.md#sym-590985)

<a id="sym-591089"></a>

## FGoogleARCoreSession::DetachAnchor

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 289 · prototype

```
void FGoogleARCoreSession::DetachAnchor(UARPin * Anchor)
```

[Разбор связанной реализации](symbols-0591.md#sym-590986)

<a id="sym-591090"></a>

## FGoogleARCoreSession::GetAllAnchors

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 291 · prototype

```
void FGoogleARCoreSession::GetAllAnchors(TArray<UARPin * > & OutAnchors) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590987)

<a id="sym-591091"></a>

## FGoogleARCoreSession::GetAllTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 292 · prototype

```
void FGoogleARCoreSession::GetAllTrackables(TArray<T * > & OutARCoreTrackableList)
```

[Разбор связанной реализации](symbols-0592.md#sym-591126)

<a id="sym-591092"></a>

## FGoogleARCoreSession::GetLatestFrameRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 294 · prototype

```
void * FGoogleARCoreSession::GetLatestFrameRawPointer()
```

[Разбор связанной реализации](symbols-0592.md#sym-591026)

<a id="sym-591093"></a>

## FGoogleARCoreSession::IsSceneDepthEnabled

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 296 · prototype

```
bool FGoogleARCoreSession::IsSceneDepthEnabled() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591027)

<a id="sym-591094"></a>

## FGoogleARCoreSession::HasNewFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 298 · function

```
bool FGoogleARCoreSession::HasNewFrame() const
```

AST · строки 298–298

```
298 Возвращает bHasNewFrame
```

<a id="sym-591095"></a>

## FGoogleARCoreSession::AddReferencedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 301 · prototype

```
void FGoogleARCoreSession::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0591.md#sym-590988)

<a id="sym-591096"></a>

## FGoogleARCoreSession::GetReferencerName

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 302 · function

```
FString FGoogleARCoreSession::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FGoogleARCoreSession". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает TEXT("FGoogleARCoreSession")
```

<a id="sym-591097"></a>

## FGoogleARCoreFrame::FGoogleARCoreFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 330 · prototype

```
FGoogleARCoreFrame::FGoogleARCoreFrame(FGoogleARCoreSession * Session)
```

[Разбор связанной реализации](symbols-0591.md#sym-590989)

<a id="sym-591098"></a>

## FGoogleARCoreFrame::~FGoogleARCoreFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 331 · prototype

```
FGoogleARCoreFrame::~FGoogleARCoreFrame()
```

[Разбор связанной реализации](symbols-0591.md#sym-590990)

<a id="sym-591099"></a>

## FGoogleARCoreFrame::Init

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 333 · prototype

```
void FGoogleARCoreFrame::Init()
```

[Разбор связанной реализации](symbols-0591.md#sym-590991)

<a id="sym-591100"></a>

## FGoogleARCoreFrame::Update

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 335 · prototype

```
void FGoogleARCoreFrame::Update(float WorldToMeterScale)
```

[Разбор связанной реализации](symbols-0591.md#sym-590994)

<a id="sym-591101"></a>

## FGoogleARCoreFrame::UpdateCameraTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 337 · prototype

```
bool FGoogleARCoreFrame::UpdateCameraTexture(UARCoreCameraTexture * InCameraTexture) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590992)

<a id="sym-591102"></a>

## FGoogleARCoreFrame::UpdateDepthTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 338 · prototype

```
void FGoogleARCoreFrame::UpdateDepthTexture(UARCoreDepthTexture * & OutDepthTexture) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590993)

<a id="sym-591103"></a>

## FGoogleARCoreFrame::GetCameraPose

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 340 · prototype

```
FTransform FGoogleARCoreFrame::GetCameraPose() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590995)

<a id="sym-591104"></a>

## FGoogleARCoreFrame::GetCameraTimestamp

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 341 · prototype

```
int64 FGoogleARCoreFrame::GetCameraTimestamp() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590996)

<a id="sym-591105"></a>

## FGoogleARCoreFrame::GetCameraTrackingState

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 342 · prototype

```
EGoogleARCoreTrackingState FGoogleARCoreFrame::GetCameraTrackingState() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590997)

<a id="sym-591106"></a>

## FGoogleARCoreFrame::GetCameraTrackingFailureReason

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 343 · prototype

```
EGoogleARCoreTrackingFailureReason FGoogleARCoreFrame::GetCameraTrackingFailureReason() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590998)

<a id="sym-591107"></a>

## FGoogleARCoreFrame::GetUpdatedAnchors

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 345 · prototype

```
void FGoogleARCoreFrame::GetUpdatedAnchors(TArray<UARPin * > & OutUpdatedAnchors) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591003)

<a id="sym-591108"></a>

## FGoogleARCoreFrame::GetUpdatedTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 346 · prototype

```
void FGoogleARCoreFrame::GetUpdatedTrackables(TArray<T * > & OutARCoreTrackableList) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591125)

<a id="sym-591109"></a>

## FGoogleARCoreFrame::ARLineTrace

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 348 · prototype

```
void FGoogleARCoreFrame::ARLineTrace(const FVector2D & ScreenPosition,EGoogleARCoreLineTraceChannel RequestedTraceChannels,TArray<FARTraceResult> & OutHitResults) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591004)

<a id="sym-591110"></a>

## FGoogleARCoreFrame::ARLineTrace

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 349 · prototype

```
void FGoogleARCoreFrame::ARLineTrace(const FVector & Start,const FVector & End,EGoogleARCoreLineTraceChannel RequestedTraceChannels,TArray<FARTraceResult> & OutHitResults) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591005)

<a id="sym-591111"></a>

## FGoogleARCoreFrame::IsDisplayRotationChanged

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 351 · prototype

```
bool FGoogleARCoreFrame::IsDisplayRotationChanged() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591006)

<a id="sym-591112"></a>

## FGoogleARCoreFrame::GetProjectionMatrix

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 352 · prototype

```
FMatrix FGoogleARCoreFrame::GetProjectionMatrix() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591007)

<a id="sym-591113"></a>

## FGoogleARCoreFrame::TransformDisplayUvCoords

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 353 · prototype

```
void FGoogleARCoreFrame::TransformDisplayUvCoords(const TArray<float> & UvCoords,TArray<float> & OutUvCoords) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591008)

<a id="sym-591114"></a>

## FGoogleARCoreFrame::GetLightEstimate

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 355 · prototype

```
FGoogleARCoreLightEstimate FGoogleARCoreFrame::GetLightEstimate() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591009)

<a id="sym-591115"></a>

## FGoogleARCoreFrame::GetPointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 356 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreFrame::GetPointCloud(UGoogleARCorePointCloud * & OutLatestPointCloud) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591010)

<a id="sym-591116"></a>

## FGoogleARCoreFrame::AcquirePointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 357 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreFrame::AcquirePointCloud(UGoogleARCorePointCloud * & OutLatestPointCloud) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591011)

<a id="sym-591117"></a>

## FGoogleARCoreFrame::AcquireCameraImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 358 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreFrame::AcquireCameraImage(UGoogleARCoreCameraImage * & OutCameraImage) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591012)

<a id="sym-591118"></a>

## FGoogleARCoreFrame::GetCameraImageIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 359 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreFrame::GetCameraImageIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

[Разбор связанной реализации](symbols-0591.md#sym-591000)

<a id="sym-591119"></a>

## FGoogleARCoreFrame::GetCameraTextureIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 360 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreFrame::GetCameraTextureIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591001)

<a id="sym-591120"></a>

## FGoogleARCoreFrame::TransformARCoordinates2D

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 362 · prototype

```
void FGoogleARCoreFrame::TransformARCoordinates2D(EGoogleARCoreCoordinates2DType InputCoordinatesType,const TArray<FVector2D> & InputCoordinates,EGoogleARCoreCoordinates2DType OutputCoordinatesType,TArray<FVector2D> & OutputCoordinates) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591002)

<a id="sym-591121"></a>

## FGoogleARCoreFrame::GetCameraTextureId

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 365 · function

```
uint32 FGoogleARCoreFrame::GetCameraTextureId() const
```

AST · строки 365–365

```
365 Возвращает CameraTextureId
```

<a id="sym-591122"></a>

## FGoogleARCoreFrame::GetHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 368 · function

```
ArFrame * FGoogleARCoreFrame::GetHandle()
```

AST · строки 368–368

```
368 Возвращает FrameHandle
```

<a id="sym-591123"></a>

## FGoogleARCoreFrame::GetTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 369 · prototype

```
TArray<ArTrackable * > FGoogleARCoreFrame::GetTrackables(const ArSession * SessionHandle,ArTrackableList * ListHandle,bool bRemoveSubsumedPlanes)
```

[Разбор связанной реализации](symbols-0592.md#sym-591041)

<a id="sym-591124"></a>

## FGoogleARCoreFrame::FilterLineTraceResults

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 394 · prototype

```
void FGoogleARCoreFrame::FilterLineTraceResults(ArHitResultList * HitResultList,EGoogleARCoreLineTraceChannel RequestedTraceChannels,TArray<FARTraceResult> & OutHitResults,float MaxDistance=TNumericLimits<float>::Max ()) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591014)

<a id="sym-591125"></a>

## FGoogleARCoreFrame::GetUpdatedTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 400 · function

```
void FGoogleARCoreFrame::GetUpdatedTrackables(TArray<T * > & OutARCoreTrackableList) const
```

AST · строки 400–430

```
402 Вызывает OutARCoreTrackableList.Empty()
403 Ветка препроцессора — #if PLATFORM_ANDROID
404   Если (SessionHandle == nullptr)
406     Завершает вызов без значения
409   Объявляет — ArTrackableType TrackableType = GetTrackableType(T::StaticClass());
410   Если (TrackableType == ArTrackableType::AR_TRACKABLE_NOT_VALID)
412     Вызывает UE_LOGF(LogGoogleARCoreAPI, Error, "Invalid Trackable type: %ls", *T::StaticClass()->GetName())
413     Завершает вызов без значения
416   Объявляет — ArTrackableList* TrackableListHandle = nullptr;
417   Вызывает ArTrackableList_create(SessionHandle, &TrackableListHandle)
418   Вызывает ArFrame_getUpdatedTrackables(SessionHandle, FrameHandle, TrackableType, TrackableListHandle)
419   Объявляет — auto Trackables = GetTrackables(SessionHandle, TrackableListHandle, true);
420   Перебор — for (auto TrackableHandle : Trackables)
422     Объявляет — T* TrackableObject = Session->GetUObjectManager()->template GetTrackableFromHandle<T>(TrackableHandle, Session);
423     Если (TrackableObject)
425       Вызывает OutARCoreTrackableList.Add(TrackableObject)
428   Вызывает ArTrackableList_destroy(TrackableListHandle)
```

<a id="sym-591126"></a>

## FGoogleARCoreSession::GetAllTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.h, строка 433 · function

```
void FGoogleARCoreSession::GetAllTrackables(TArray<T * > & OutARCoreTrackableList)
```

AST · строки 433–464

```
435 Вызывает OutARCoreTrackableList.Empty()
436 Ветка препроцессора — #if PLATFORM_ANDROID
437   Если (SessionHandle == nullptr)
439     Завершает вызов без значения
442   Объявляет — ArTrackableType TrackableType = GetTrackableType(T::StaticClass());
443   Если (TrackableType == ArTrackableType::AR_TRACKABLE_NOT_VALID)
445     Вызывает UE_LOGF(LogGoogleARCoreAPI, Error, "Invalid Trackable type: %ls", *T::StaticClass()->GetName())
446     Завершает вызов без значения
449   Объявляет — ArTrackableList* TrackableListHandle = nullptr;
450   Вызывает ArTrackableList_create(SessionHandle, &TrackableListHandle)
451   Вызывает ArSession_getAllTrackables(SessionHandle, TrackableType, TrackableListHandle)
453   Объявляет — auto Trackables = FGoogleARCoreFrame::GetTrackables(SessionHandle, TrackableListHandle, true);
454   Перебор — for (auto TrackableHandle : Trackables)
456     Объявляет — T* TrackableObject = UObjectManager->template GetTrackableFromHandle<T>(TrackableHandle, this);
457     Если (TrackableObject)
459       Вызывает OutARCoreTrackableList.Add(TrackableObject)
462   Вызывает ArTrackableList_destroy(TrackableListHandle)
```

<a id="sym-591127"></a>

## Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationCreated

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 16 · function

```
JNI_METHOD void Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationCreated(JNIEnv *,jobject)
```

Передаёт управление FGoogleARCoreAndroidHelper::OnApplicationCreated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FGoogleARCoreAndroidHelper::OnApplicationCreated()
```

<a id="sym-591128"></a>

## Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationDestroyed

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 21 · function

```
JNI_METHOD void Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationDestroyed(JNIEnv *,jobject)
```

Передаёт управление FGoogleARCoreAndroidHelper::OnApplicationDestroyed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FGoogleARCoreAndroidHelper::OnApplicationDestroyed()
```

<a id="sym-591129"></a>

## Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationPause

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 26 · function

```
JNI_METHOD void Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationPause(JNIEnv *,jobject)
```

Передаёт управление FGoogleARCoreAndroidHelper::OnApplicationPause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FGoogleARCoreAndroidHelper::OnApplicationPause()
```

<a id="sym-591130"></a>

## Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationResume

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 31 · function

```
JNI_METHOD void Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationResume(JNIEnv *,jobject)
```

Передаёт управление FGoogleARCoreAndroidHelper::OnApplicationResume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FGoogleARCoreAndroidHelper::OnApplicationResume()
```

<a id="sym-591131"></a>

## Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationStop

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 36 · function

```
JNI_METHOD void Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationStop(JNIEnv *,jobject)
```

Передаёт управление FGoogleARCoreAndroidHelper::OnApplicationStop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FGoogleARCoreAndroidHelper::OnApplicationStop()
```

<a id="sym-591132"></a>

## Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationStart

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 41 · function

```
JNI_METHOD void Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onApplicationStart(JNIEnv *,jobject)
```

Передаёт управление FGoogleARCoreAndroidHelper::OnApplicationStart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает FGoogleARCoreAndroidHelper::OnApplicationStart()
```

<a id="sym-591133"></a>

## Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onDisplayOrientationChanged

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 46 · function

```
JNI_METHOD void Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_onDisplayOrientationChanged(JNIEnv *,jobject)
```

Передаёт управление FGoogleARCoreAndroidHelper::OnDisplayOrientationChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает FGoogleARCoreAndroidHelper::OnDisplayOrientationChanged()
```

<a id="sym-591134"></a>

## Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_ARCoreSessionStart

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 51 · function

```
JNI_METHOD void Java_com_google_arcore_unreal_GoogleARCoreJavaHelper_ARCoreSessionStart(JNIEnv *,jobject)
```

AST · строки 51–54

```
53 Вызывает FGoogleARCoreDevice::GetInstance()->StartSessionWithRequestedConfig()
```

<a id="sym-591135"></a>

## FGoogleARCoreAndroidHelper::OnApplicationCreated

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 59 · function

```
void FGoogleARCoreAndroidHelper::OnApplicationCreated()
```

AST · строки 59–62

```
61 Вызывает FGoogleARCoreDevice::GetInstance()->OnApplicationCreated()
```

<a id="sym-591136"></a>

## FGoogleARCoreAndroidHelper::OnApplicationDestroyed

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 64 · function

```
void FGoogleARCoreAndroidHelper::OnApplicationDestroyed()
```

AST · строки 64–67

```
66 Вызывает FGoogleARCoreDevice::GetInstance()->OnApplicationDestroyed()
```

<a id="sym-591137"></a>

## FGoogleARCoreAndroidHelper::OnApplicationPause

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 69 · function

```
void FGoogleARCoreAndroidHelper::OnApplicationPause()
```

AST · строки 69–72

```
71 Вызывает FGoogleARCoreDevice::GetInstance()->OnApplicationPause()
```

<a id="sym-591138"></a>

## FGoogleARCoreAndroidHelper::OnApplicationStart

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 74 · function

```
void FGoogleARCoreAndroidHelper::OnApplicationStart()
```

AST · строки 74–77

```
76 Вызывает FGoogleARCoreDevice::GetInstance()->OnApplicationStart()
```

<a id="sym-591139"></a>

## FGoogleARCoreAndroidHelper::OnApplicationStop

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 79 · function

```
void FGoogleARCoreAndroidHelper::OnApplicationStop()
```

AST · строки 79–82

```
81 Вызывает FGoogleARCoreDevice::GetInstance()->OnApplicationStop()
```

<a id="sym-591140"></a>

## FGoogleARCoreAndroidHelper::OnApplicationResume

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 84 · function

```
void FGoogleARCoreAndroidHelper::OnApplicationResume()
```

AST · строки 84–87

```
86 Вызывает FGoogleARCoreDevice::GetInstance()->OnApplicationResume()
```

<a id="sym-591141"></a>

## FGoogleARCoreAndroidHelper::OnDisplayOrientationChanged

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 89 · function

```
void FGoogleARCoreAndroidHelper::OnDisplayOrientationChanged()
```

AST · строки 89–92

```
91 Вызывает FGoogleARCoreDevice::GetInstance()->OnDisplayOrientationChanged()
```

<a id="sym-591142"></a>

## FGoogleARCoreAndroidHelper::UpdateDisplayRotation

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 97 · function

```
void FGoogleARCoreAndroidHelper::UpdateDisplayRotation()
```

AST · строки 97–108

```
99 Ветка препроцессора — #if PLATFORM_ANDROID
100   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
102     Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_GetDisplayRotation", "()I", false);
103     Объявляет — int32 IntCurrentDisplayRotation = FJavaWrapper::CallIntMethod(Env, FJavaWrapper::GameActivityThis, Method);
104     Записывает в CurrentDisplayRotation значение static_cast<ARCoreDisplayRotation>(IntCurrentDisplayRotation)
105     Вызывает check((CurrentDisplayRotation >= ARCoreDisplayRotation::Rotation0) || (CurrentDisplayRotation <= ARCoreDisplayRotation::Max))
```

<a id="sym-591143"></a>

## FGoogleARCoreAndroidHelper::GetDisplayRotation

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 110 · function

```
ARCoreDisplayRotation FGoogleARCoreAndroidHelper::GetDisplayRotation()
```

AST · строки 110–113

```
112 Возвращает CurrentDisplayRotation
```

<a id="sym-591144"></a>

## FGoogleARCoreAndroidHelper::QueueStartSessionOnUiThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.cpp, строка 115 · function

```
void FGoogleARCoreAndroidHelper::QueueStartSessionOnUiThread()
```

AST · строки 115–124

```
117 Ветка препроцессора — #if PLATFORM_ANDROID
118   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
120     Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_QueueStartSessionOnUiThread", "()V", false);
121     Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method)
```

<a id="sym-591145"></a>

## FGoogleARCoreAndroidHelper::UpdateDisplayRotation

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.h, строка 28 · prototype

```
void FGoogleARCoreAndroidHelper::UpdateDisplayRotation()
```

[Разбор связанной реализации](symbols-0592.md#sym-591142)

Комментарий исходника

```
Update the Android display orientation as per the android.view.Display class' getRotation() method.
```

<a id="sym-591146"></a>

## FGoogleARCoreAndroidHelper::GetDisplayRotation

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.h, строка 33 · prototype

```
ARCoreDisplayRotation FGoogleARCoreAndroidHelper::GetDisplayRotation()
```

[Разбор связанной реализации](symbols-0592.md#sym-591143)

Комментарий исходника

```
Get Andriod display orientation.
```

<a id="sym-591147"></a>

## FGoogleARCoreAndroidHelper::QueueStartSessionOnUiThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.h, строка 35 · prototype

```
void FGoogleARCoreAndroidHelper::QueueStartSessionOnUiThread()
```

[Разбор связанной реализации](symbols-0592.md#sym-591144)

<a id="sym-591148"></a>

## FGoogleARCoreAndroidHelper::OnApplicationCreated

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.h, строка 39 · prototype

```
void FGoogleARCoreAndroidHelper::OnApplicationCreated()
```

[Разбор связанной реализации](symbols-0592.md#sym-591135)

Комментарий исходника

```
Helpers for redirecting Android events.
```

<a id="sym-591149"></a>

## FGoogleARCoreAndroidHelper::OnApplicationDestroyed

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.h, строка 40 · prototype

```
void FGoogleARCoreAndroidHelper::OnApplicationDestroyed()
```

[Разбор связанной реализации](symbols-0592.md#sym-591136)

<a id="sym-591150"></a>

## FGoogleARCoreAndroidHelper::OnApplicationPause

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.h, строка 41 · prototype

```
void FGoogleARCoreAndroidHelper::OnApplicationPause()
```

[Разбор связанной реализации](symbols-0592.md#sym-591137)

<a id="sym-591151"></a>

## FGoogleARCoreAndroidHelper::OnApplicationResume

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.h, строка 42 · prototype

```
void FGoogleARCoreAndroidHelper::OnApplicationResume()
```

[Разбор связанной реализации](symbols-0592.md#sym-591140)

<a id="sym-591152"></a>

## FGoogleARCoreAndroidHelper::OnApplicationStop

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.h, строка 43 · prototype

```
void FGoogleARCoreAndroidHelper::OnApplicationStop()
```

[Разбор связанной реализации](symbols-0592.md#sym-591139)

<a id="sym-591153"></a>

## FGoogleARCoreAndroidHelper::OnApplicationStart

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.h, строка 44 · prototype

```
void FGoogleARCoreAndroidHelper::OnApplicationStart()
```

[Разбор связанной реализации](symbols-0592.md#sym-591138)

<a id="sym-591154"></a>

## FGoogleARCoreAndroidHelper::OnDisplayOrientationChanged

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAndroidHelper.h, строка 45 · prototype

```
void FGoogleARCoreAndroidHelper::OnDisplayOrientationChanged()
```

[Разбор связанной реализации](symbols-0592.md#sym-591141)

<a id="sym-591155"></a>

## UGoogleARCoreAugmentedFace::DebugDraw

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAugmentedFace.cpp, строка 9 · function

```
void UGoogleARCoreAugmentedFace::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds) const
```

AST · строки 9–26

```
11 Объявляет — auto Indices = GetIndexBuffer();
12 Объявляет — auto Vertices = GetVertexBuffer();
14 Объявляет — FTransform WorldTransform = GetLocalToWorldTransform();
16 Цикл — for (int i = 0; i < Indices.Num(); i += 3)
18   Объявляет — FVector V1 = WorldTransform.TransformPosition(Vertices[Indices[i]]);
19   Объявляет — FVector V2 = WorldTransform.TransformPosition(Vertices[Indices[i + 1]]);
20   Объявляет — FVector V3 = WorldTransform.TransformPosition(Vertices[Indices[i + 2]]);
22   Вызывает DrawDebugLine(World, V1, V2, OutlineColor.ToFColor(false), false, PersistForSeconds, 0, 0.1 * OutlineThickness)
23   Вызывает DrawDebugLine(World, V2, V3, OutlineColor.ToFColor(false), false, PersistForSeconds, 0, 0.1 * OutlineThickness)
24   Вызывает DrawDebugLine(World, V3, V1, OutlineColor.ToFColor(false), false, PersistForSeconds, 0, 0.1 * OutlineThickness)
```

<a id="sym-591156"></a>

## UGoogleARCoreAugmentedFace::GetLocalToWorldTransformOfRegion

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAugmentedFace.cpp, строка 28 · function

```
FTransform UGoogleARCoreAugmentedFace::GetLocalToWorldTransformOfRegion(EGoogleARCoreAugmentedFaceRegion Region)
```

AST · строки 28–36

```
30 Если (RegionLocalToTrackingTransforms.Contains(Region))
32   Возвращает RegionLocalToTrackingTransforms[Region] * GetARSystem()->GetAlignmentTransform() * GetARSystem()->GetXRTrackingSystem()->GetTrackingToWorldTransform()
35 Возвращает FTransform::Identity
```

<a id="sym-591157"></a>

## UGoogleARCoreAugmentedFace::GetLocalToTrackingTransformOfRegion

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAugmentedFace.cpp, строка 38 · function

```
FTransform UGoogleARCoreAugmentedFace::GetLocalToTrackingTransformOfRegion(EGoogleARCoreAugmentedFaceRegion Region)
```

AST · строки 38–46

```
40 Если (RegionLocalToTrackingTransforms.Contains(Region))
42   Возвращает RegionLocalToTrackingTransforms[Region]
45 Возвращает FTransform::Identity
```

<a id="sym-591158"></a>

## UGoogleARCoreAugmentedFace::UpdateRegionTransforms

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAugmentedFace.cpp, строка 48 · function

```
void UGoogleARCoreAugmentedFace::UpdateRegionTransforms(TMap<EGoogleARCoreAugmentedFaceRegion,FTransform> & InRegionLocalToTrackingTransforms)
```

AST · строки 48–51

```
50 Записывает в RegionLocalToTrackingTransforms значение MoveTemp(InRegionLocalToTrackingTransforms)
```

<a id="sym-591159"></a>

## UGoogleARCoreAugmentedImage::DebugDraw

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAugmentedImage.cpp, строка 16 · function

```
void UGoogleARCoreAugmentedImage::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds) const
```

AST · строки 16–68

```
20 Ветка препроцессора — #if PLATFORM_ANDROID
22   Объявляет — FTransform CenterTransform = GetLocalToTrackingTransform();
25   Объявляет — FVector2D HalfExtent(EstimatedSize / 2.0f);
26   Объявляет — FVector Corner0(-HalfExtent.Y, -HalfExtent.X, 0.0f);
27   Объявляет — FVector Corner1( HalfExtent.Y, -HalfExtent.X, 0.0f);
28   Объявляет — FVector Corner2( HalfExtent.Y, HalfExtent.X, 0.0f);
29   Объявляет — FVector Corner3(-HalfExtent.Y, HalfExtent.X, 0.0f);
31   Вызывает DrawDebugLine( World, CenterTransform.TransformPosition(Corner0), CenterTransform.TransformPosition(Corner1), OutlineColor.ToFColor(false), false, PersistForSeconds, 0, OutlineThickness)
40   Вызывает DrawDebugLine( World, CenterTransform.TransformPosition(Corner1), CenterTransform.TransformPosition(Corner2), OutlineColor.ToFColor(false), false, PersistForSeconds, 0, OutlineThickness)
49   Вызывает DrawDebugLine( World, CenterTransform.TransformPosition(Corner2), CenterTransform.TransformPosition(Corner3), OutlineColor.ToFColor(false), false, PersistForSeconds, 0, OutlineThickness)
58   Вызывает DrawDebugLine( World, CenterTransform.TransformPosition(Corner3), CenterTransform.TransformPosition(Corner0), OutlineColor.ToFColor(false), false, PersistForSeconds, 0, OutlineThickness)
```

<a id="sym-591160"></a>

## UGoogleARCoreAugmentedImage::UpdateTrackedGeometry

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAugmentedImage.cpp, строка 70 · function

```
void UGoogleARCoreAugmentedImage::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FVector2D InEstimatedSize,UARCandidateImage * InDetectedImage,int32 InImageIndex,const FString & InImageName)
```

AST · строки 70–81

```
77 Вызывает Super::UpdateTrackedGeometry(InTrackingSystem, FrameNumber, Timestamp, InLocalToTrackingTransform, InAlignmentTransform, InEstimatedSize, InDetectedImage)
79 Записывает в ImageIndex значение InImageIndex
80 Записывает в ImageName значение InImageName
```

<a id="sym-591161"></a>

## UGoogleARCoreAugmentedImageDatabase::Serialize

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAugmentedImageDatabase.cpp, строка 22 · function

```
void UGoogleARCoreAugmentedImageDatabase::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 22–171

```
24 Объявляет — FString OutStdout;
25 Объявляет — FString OutStderr;
26 Объявляет — int32 OutReturnCode = 0;
28 Ветка препроцессора — #if !PLATFORM_ANDROID && WITH_EDITORONLY_DATA
30   Если (!Ar.IsLoading() && Ar.IsCooking())
31     Вызывает SerializedDatabase.Empty()
33     Если (Entries.Num())
35       Объявляет — FString PathToDbTool = FPaths::Combine( *FPaths::EnginePluginsDir(), TEXT("Runtime"), TEXT("AR"), TEXT("Google"), TEXT("GoogleARCore"), TEXT("Binaries"), TEXT("ThirdParty"), TEXT("Google"), TEXT("ARCoreImg"), *UGameplayStatics::GetPlatformName(), #if PLATFORM_LINUX TEXT("arcoreimg") #elif PLATFORM_WINDOWS TEXT("arcoreimg.exe") #elif PLATFORM_MAC TEXT("ptdbtool_macos_lipobin") #endif );
56       Объявляет — FString TempDir = FPaths::ConvertRelativePathToFull( FPaths::Combine( *FPaths::EnginePluginsDir(), TEXT("Runtime"), TEXT("AR"), TEXT("Google"), TEXT("GoogleARCore"), TEXT("Intermediate"), TEXT("ARCoreImgTemp")));
67       Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
68       Если (!PlatformFile.DirectoryExists(*TempDir))
70         Вызывает PlatformFile.CreateDirectory(*TempDir)
73       Объявляет — TArray<FString> CleanupList;
75       Объявляет — FString ImageListFileContents;
77       Цикл — for (int32 i = 0; i < Entries.Num(); i++)
78         Объявляет — UTexture2D *Tex = Entries[i].ImageAsset;
80         Если (Tex)
82           Объявляет — FString PNGFilename = FPaths::Combine(TempDir, Tex->GetName() + FString(".png"));
85           Если (FGoogleARCoreSessionConfigCookSupport::SaveTextureToPNG( Tex, PNGFilename))
93             Объявляет — FString TmpName = Entries[i].Name.ToString().Replace(TEXT("|"), TEXT("_"));
96             Обновляет ImageListFileContents операцией += с TmpName + FString("|") + PNGFilename
101             Вызывает CleanupList.Add(PNGFilename)
103             Если (Entries[i].Width > 0.0f)
104               Обновляет ImageListFileContents операцией += с FString("|") + FString::SanitizeFloat(Entries[i].Width)
109             Обновляет ImageListFileContents операцией += с FString("\n")
115       Объявляет — FString PathToImageList = FPaths::Combine(TempDir, TEXT("image_list.txt"));
117       Объявляет — FString PathToImageDb = FPaths::Combine(TempDir, TEXT("image_list.imgdb"));
120       Вызывает CleanupList.Add(PathToImageList)
121       Вызывает CleanupList.Add(PathToImageDb)
123       Вызывает FFileHelper::SaveStringToFile( ImageListFileContents, *PathToImageList)
127       Записывает в OutStderr значение ""
128       Записывает в OutStdout значение ""
129       Записывает в OutReturnCode значение 0
131       Ветка препроцессора — #if PLATFORM_LINUX || PLATFORM_MAC
132         Вызывает FGoogleARCoreSessionConfigCookSupport::PlatformSetExecutable(*PathToDbTool, true)
135       Вызывает FPlatformProcess::ExecProcess( *PathToDbTool, *(FString("build-db --input_image_list_path=\"")+ PathToImageList + FString("\" --output_db_path=\"") + PathToImageDb + "\""), &OutReturnCode, &OutStdout, &OutStderr)
143       Если (OutReturnCode)
145         Вызывает Ar.SetCriticalError()
146         Вызывает UE_LOGF(LogGoogleARCoreAPI, Error, "Failed to build augmented image database: %ls", *OutStderr)
148       Иначе
150         Вызывает FFileHelper::LoadFileToArray(SerializedDatabase, *PathToImageDb, 0)
151         Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "Augmented image database created. Size: %d bytes. Tool output: %ls", SerializedDatabase.Num(), *OutStdout)
156       Цикл — for (int32 i = 0; i < CleanupList.Num(); i++)
158         Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "Cleaning up: %ls", *CleanupList[i])
159         Вызывает PlatformFile.DeleteFile(*CleanupList[i])
162       Вызывает PlatformFile.DeleteDirectory(*TempDir)
170 Вызывает Super::Serialize(Ar)
```

<a id="sym-591162"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreBaseLogCategory.h, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGoogleARCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-591163"></a>

## FGoogleARCoreBaseModule::GetModuleKeyName

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreBaseModule.cpp, строка 27 · function

```
FString FGoogleARCoreBaseModule::GetModuleKeyName() const
```

Возвращает результат TEXT с аргументами "GoogleARCoreHMD". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TEXT("GoogleARCoreHMD")
```

<a id="sym-591164"></a>

## FGoogleARCoreBaseModule::IsHMDConnected

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreBaseModule.cpp, строка 35 · function

```
bool FGoogleARCoreBaseModule::IsHMDConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–39

```
38 Возвращает true
```

<a id="sym-591165"></a>

## FGoogleARCoreBaseModule::CreateTrackingSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreBaseModule.cpp, строка 46 · prototype

```
TSharedPtr<class IXRTrackingSystem,ESPMode::ThreadSafe> FGoogleARCoreBaseModule::CreateTrackingSystem()
```

Комментарий исходника

```
Attempts to create a new head tracking device interface

@return	Interface to the new head tracking device, if we were able to successfully create one
```

<a id="sym-591166"></a>

## FGoogleARCoreBaseModule::StartupModule

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreBaseModule.cpp, строка 49 · prototype

```
void FGoogleARCoreBaseModule::StartupModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591169)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-591167"></a>

## FGoogleARCoreBaseModule::ShutdownModule

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreBaseModule.cpp, строка 50 · prototype

```
void FGoogleARCoreBaseModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591170)

<a id="sym-591168"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreBaseModule.cpp, строка 60 · function

```
IMPLEMENT_MODULE(FGoogleARCoreBaseModule,GoogleARCoreBase)
```

Границы Ctags · строки 60–73

```
64 Ветка препроцессора — #if PLATFORM_ANDROID
65   Объявляет — auto ARCoreSystem = MakeShared<FGoogleARCoreXRTrackingSystem, ESPMode::ThreadSafe>();
66   Вызывает ARCoreSystem->GetARCompositionComponent()->InitializeARSystem()
67   Вызывает FGoogleARCoreDevice::GetInstance()->SetARSystem(ARCoreSystem->GetARCompositionComponent())
68   Вызывает FGenericCrashContext::SetEngineData(TEXT("XR"), TEXT("XR GoogleARCore"))
69   Возвращает ARCoreSystem
70   Ветка препроцессора — #else
71     Возвращает TSharedPtr<class IXRTrackingSystem, ESPMode::ThreadSafe>()
```

<a id="sym-591169"></a>

## FGoogleARCoreBaseModule::StartupModule

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreBaseModule.cpp, строка 75 · function

```
void FGoogleARCoreBaseModule::StartupModule()
```

AST с фрагментами · строки 75–123

```
77 Ветка препроцессора — #if PLATFORM_ANDROID
78   Если (FAndroidMisc::ShouldUseVulkan())
80     Объявляет — IVulkanDynamicRHI* RHI = GetIVulkanDynamicRHI();
81     Объявляет — TArray<FAnsiString> LoadedDeviceExtensions = RHI->RHIGetLoadedDeviceExtensions();
82     Если (!LoadedDeviceExtensions.Find(FAnsiString(VK_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_EXTENSION_NAME)))
84       Вызывает UE_LOG(LogGoogleARCore, Error, TEXT("Required Vulkan Device extension '" VK_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_EXTENSION_NAME "' is not available!"))
86     Если (!LoadedDeviceExtensions.Find(FAnsiString(VK_EXT_QUEUE_FAMILY_FOREIGN_EXTENSION_NAME)))
88       Вызывает UE_LOG(LogGoogleARCore, Error, TEXT("Required Vulkan Device extension '" VK_EXT_QUEUE_FAMILY_FOREIGN_EXTENSION_NAME "' is not available!"))
90     Если (!LoadedDeviceExtensions.Find(FAnsiString(VK_KHR_SAMPLER_YCBCR_CONVERSION_EXTENSION_NAME)))
92       Вызывает UE_LOG(LogGoogleARCore, Error, TEXT("Required Vulkan Device extension '" VK_KHR_SAMPLER_YCBCR_CONVERSION_EXTENSION_NAME "' is not available!"))
97 Вызывает ensureMsgf(FModuleManager::Get().LoadModule("AugmentedReality"), TEXT("ARCore depends on the AugmentedReality module.") )
100 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
101 Если (SettingsModule != nullptr)
103   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "GoogleARCore", LOCTEXT("GoogleARCoreSetting", "GoogleARCore"), LOCTEXT("GoogleARCoreSettingDescription", "Settings of the GoogleARCore plugin"), GetMutableDefault<UGoogleARCoreEditorSettings>())
110 Вызывает FGoogleARCoreDevice::GetInstance()->OnModuleLoaded()
113 Вызывает ControllerInstance.RegisterController()
115 Ветка препроцессора — #if WITH_EDITORONLY_DATA
116   Вызывает SessionConfigCookSupport.RegisterModuleFeature()
120 Вызывает IHeadMountedDisplayModule::StartupModule()
122 Вызывает FModuleManager::LoadModulePtr<IModuleInterface>("AugmentedReality")
```

<a id="sym-591170"></a>

## FGoogleARCoreBaseModule::ShutdownModule

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreBaseModule.cpp, строка 125 · function

```
void FGoogleARCoreBaseModule::ShutdownModule()
```

AST · строки 125–147

```
128 Вызывает IHeadMountedDisplayModule::ShutdownModule()
131 Вызывает ControllerInstance.UnregisterController()
133 Ветка препроцессора — #if WITH_EDITORONLY_DATA
134   Вызывает SessionConfigCookSupport.UnregisterModuleFeature()
138 Вызывает FGoogleARCoreDevice::GetInstance()->OnModuleUnloaded()
141 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
143 Если (SettingsModule != nullptr)
145   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "GoogleARCore")
```

<a id="sym-591171"></a>

## UGoogleARCoreCameraImage::~UGoogleARCoreCameraImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraImage.cpp, строка 13 · function

```
UGoogleARCoreCameraImage::~UGoogleARCoreCameraImage()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Release()
```

<a id="sym-591172"></a>

## UGoogleARCoreCameraImage::Release

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraImage.cpp, строка 18 · function

```
void UGoogleARCoreCameraImage::Release()
```

AST · строки 18–27

```
20 Ветка препроцессора — #if PLATFORM_ANDROID
21   Если (ArImage)
23     Вызывает ArImage_release(ArImage)
24     Записывает в ArImage значение nullptr
```

<a id="sym-591173"></a>

## UGoogleARCoreCameraImage::GetWidth

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraImage.cpp, строка 29 · function

```
int32 UGoogleARCoreCameraImage::GetWidth() const
```

AST · строки 29–39

```
31 Объявляет — int32_t Width = 0;
32 Ветка препроцессора — #if PLATFORM_ANDROID
33   Если (ArImage && SessionHandle)
35     Вызывает ArImage_getWidth(SessionHandle, ArImage, &Width)
38 Возвращает Width
```

<a id="sym-591174"></a>

## UGoogleARCoreCameraImage::GetHeight

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraImage.cpp, строка 41 · function

```
int32 UGoogleARCoreCameraImage::GetHeight() const
```

AST · строки 41–51

```
43 Объявляет — int32_t Height = 0;
44 Ветка препроцессора — #if PLATFORM_ANDROID
45   Если (ArImage && SessionHandle)
47     Вызывает ArImage_getHeight(SessionHandle, ArImage, &Height)
50 Возвращает Height
```

<a id="sym-591175"></a>

## UGoogleARCoreCameraImage::GetPlaneCount

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraImage.cpp, строка 54 · function

```
int32 UGoogleARCoreCameraImage::GetPlaneCount() const
```

AST · строки 54–64

```
56 Объявляет — int32_t PlaneCount = 0;
57 Ветка препроцессора — #if PLATFORM_ANDROID
58   Если (ArImage && SessionHandle)
60     Вызывает ArImage_getNumberOfPlanes(SessionHandle, ArImage, &PlaneCount)
63 Возвращает PlaneCount
```

<a id="sym-591176"></a>

## UGoogleARCoreCameraImage::GetPlaneData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraImage.cpp, строка 66 · function

```
const uint8 * UGoogleARCoreCameraImage::GetPlaneData(int32 Plane,int32 & PixelStride,int32 & RowStride,int32 & DataLength) const
```

AST · строки 66–80

```
70 Объявляет — const uint8_t *PlaneData = nullptr;
71 Ветка препроцессора — #if PLATFORM_ANDROID
72   Если (ArImage && SessionHandle)
74     Вызывает ArImage_getPlanePixelStride(SessionHandle, ArImage, Plane, &PixelStride)
75     Вызывает ArImage_getPlaneRowStride(SessionHandle, ArImage, Plane, &RowStride)
76     Вызывает ArImage_getPlaneData(SessionHandle, ArImage, Plane, &PlaneData, &DataLength)
79 Возвращает PlaneData
```

<a id="sym-591177"></a>

## UGoogleARCoreCameraIntrinsics::GetFocalLength

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraIntrinsics.cpp, строка 11 · function

```
void UGoogleARCoreCameraIntrinsics::GetFocalLength(float & OutFX,float & OutFY)
```

AST · строки 11–15

```
13 Записывает в OutFX значение CameraIntrinsics.FocalLength.X
14 Записывает в OutFY значение CameraIntrinsics.FocalLength.Y
```

<a id="sym-591178"></a>

## UGoogleARCoreCameraIntrinsics::GetPrincipalPoint

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraIntrinsics.cpp, строка 17 · function

```
void UGoogleARCoreCameraIntrinsics::GetPrincipalPoint(float & OutCX,float & OutCY)
```

AST · строки 17–21

```
19 Записывает в OutCX значение CameraIntrinsics.PrincipalPoint.X
20 Записывает в OutCY значение CameraIntrinsics.PrincipalPoint.Y
```

<a id="sym-591179"></a>

## UGoogleARCoreCameraIntrinsics::GetImageDimensions

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraIntrinsics.cpp, строка 23 · function

```
void UGoogleARCoreCameraIntrinsics::GetImageDimensions(int32 & OutWidth,int32 & OutHeight)
```

AST · строки 23–27

```
25 Записывает в OutWidth значение CameraIntrinsics.ImageResolution.X
26 Записывает в OutHeight значение CameraIntrinsics.ImageResolution.Y
```

<a id="sym-591180"></a>

## UGoogleARCoreCameraIntrinsics::SetCameraIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraIntrinsics.cpp, строка 29 · function

```
void UGoogleARCoreCameraIntrinsics::SetCameraIntrinsics(const FARCameraIntrinsics & InCameraIntrinsics)
```

Выполняет присваивание CameraIntrinsics из InCameraIntrinsics. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в CameraIntrinsics значение InCameraIntrinsics
```

<a id="sym-591181"></a>

## FARCoreCameraTextureResourceVulkan::FARCoreCameraTextureResourceVulkan

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.cpp, строка 12 · function

```
FARCoreCameraTextureResourceVulkan::FARCoreCameraTextureResourceVulkan(const FGuid & InExternalTextureGuid,void * InHardwareBuffer,uint32 InSizeX,uint32 InSizeY)
```

AST · строки 12–22

```
13 Инициализирует — : ExternalTextureGuid(InExternalTextureGuid) , SizeX(InSizeX) , SizeY(InSizeY) , HardwareBuffer(InHardwareBuffer)
21 Записывает в TextureId значение GetTypeHash(ExternalTextureGuid)
```

<a id="sym-591182"></a>

## FARCoreCameraTextureResourceVulkan::InitRHI

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.cpp, строка 24 · function

```
void FARCoreCameraTextureResourceVulkan::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 24–41

```
26 Если (HardwareBuffer)
28   Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp);
29   Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
31   Ветка препроцессора — #if PLATFORM_ANDROID
32     Объявляет — IVulkanDynamicRHI* VulkanRHI = GetIVulkanDynamicRHI();
33     Записывает в TextureRHI значение VulkanRHI->RHICreateTexture2DFromAndroidHardwareBuffer(reinterpret_cast<AHardwareBuffer*>(HardwareBuffer))
36   Вызывает FillCameraYCbCrConversionParameters()
38   Вызывает FExternalTextureRegistry::Get().RegisterExternalTexture(ExternalTextureGuid, TextureRHI, SamplerStateRHI)
```

<a id="sym-591183"></a>

## FARCoreCameraTextureResourceVulkan::ReleaseRHI

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.cpp, строка 43 · function

```
void FARCoreCameraTextureResourceVulkan::ReleaseRHI()
```

AST · строки 43–50

```
45 Если (HardwareBuffer)
47   Вызывает FExternalTextureRegistry::Get().UnregisterExternalTexture(ExternalTextureGuid)
48   Вызывает FTextureResource::ReleaseRHI()
```

<a id="sym-591184"></a>

## VulkanUtil::ToEYCbCrModelConversion

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.cpp, строка 55 · function

```
EYCbCrModelConversion VulkanUtil::ToEYCbCrModelConversion(VkSamplerYcbcrModelConversion VulkanYcbcrModelConversion)
```

AST · строки 55–69

```
57 Выбор ветви — switch (VulkanYcbcrModelConversion)
59   Ветка VK_SAMPLER_YCBCR_MODEL_CONVERSION_RGB_IDENTITY
59     Возвращает EYCbCrModelConversion::None
60   Ветка VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_IDENTITY
60     Возвращает EYCbCrModelConversion::YCbCrIdentity
61   Ветка VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_709
61     Возвращает EYCbCrModelConversion::YCbCrRec709
62   Ветка VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_601
62     Возвращает EYCbCrModelConversion::YCbCrRec601
63   Ветка VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_2020
63     Возвращает EYCbCrModelConversion::YCbCrRec2020
65   Ветка default
66     Вызывает UE_LOGF(LogGoogleARCore, Error, "Unexpected Vulkan Ycbcr Model Conversion value: %d", VulkanYcbcrModelConversion)
67     Возвращает EYCbCrModelConversion::None
```

<a id="sym-591185"></a>

## VulkanUtil::ToEYCbCrRange

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.cpp, строка 71 · function

```
EYCbCrRange VulkanUtil::ToEYCbCrRange(VkSamplerYcbcrRange VulkanYcbcrRange)
```

AST · строки 71–82

```
73 Выбор ветви — switch (VulkanYcbcrRange)
75   Ветка VK_SAMPLER_YCBCR_RANGE_ITU_FULL
75     Возвращает EYCbCrRange::Full
76   Ветка VK_SAMPLER_YCBCR_RANGE_ITU_NARROW
76     Возвращает EYCbCrRange::Narrow
78   Ветка default
79     Вызывает UE_LOGF(LogGoogleARCore, Error, "Unexpected Vulkan Ycbcr Range value: %d", VulkanYcbcrRange)
80     Возвращает EYCbCrRange::Unknown
```

<a id="sym-591186"></a>

## FARCoreCameraTextureResourceVulkan::FillCameraYCbCrConversionParameters

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.cpp, строка 86 · function

```
void FARCoreCameraTextureResourceVulkan::FillCameraYCbCrConversionParameters()
```

AST · строки 86–111

```
88 Ветка препроцессора — #if PLATFORM_ANDROID
89   Объявляет — IVulkanDynamicRHI* VulkanRHI = GetIVulkanDynamicRHI();
90   Объявляет — VkDevice VulkanDevice = VulkanRHI->RHIGetVkDevice();
92   Объявляет — VkAndroidHardwareBufferFormatPropertiesANDROID HardwareBufferFormatProperties;
93   Вызывает ZeroVulkanStruct(HardwareBufferFormatProperties, VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_ANDROID)
95   Объявляет — VkAndroidHardwareBufferPropertiesANDROID HardwareBufferProperties;
96   Вызывает ZeroVulkanStruct(HardwareBufferProperties, VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_PROPERTIES_ANDROID)
97   Записывает в HardwareBufferProperties.pNext значение &HardwareBufferFormatProperties
99   Объявляет — PFN_vkGetAndroidHardwareBufferPropertiesANDROID GetAndroidHardwareBufferPropertiesANDROID = (PFN_vkGetAndroidHardwareBufferPropertiesANDROID)VulkanRHI->RHIGetVkDeviceProcAddr("vkGetAndroidHardwareBufferPropertiesANDROID");
100   Если (!GetAndroidHardwareBufferPropertiesANDROID)
102     Вызывает UE_LOGF(LogGoogleARCore, Error, "PFN_vkGetAndroidHardwareBufferPropertiesANDROID address not found.")
103     Завершает вызов без значения
105   Вызывает VERIFYVULKANRESULT_EXTERNAL(GetAndroidHardwareBufferPropertiesANDROID(VulkanDevice, reinterpret_cast<AHardwareBuffer*>(HardwareBuffer), &HardwareBufferProperties))
107   Записывает в CameraYCbCrConversion.YCbCrModelConversion значение VulkanUtil::ToEYCbCrModelConversion(HardwareBufferFormatProperties.suggestedYcbcrModel)
108   Записывает в CameraYCbCrConversion.YCbCrRange значение VulkanUtil::ToEYCbCrRange(HardwareBufferFormatProperties.suggestedYcbcrRange)
109   Записывает в CameraYCbCrConversion.NumBits значение 8
```

<a id="sym-591187"></a>

## FARCoreCameraTextureResourceVulkan::FARCoreCameraTextureResourceVulkan

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.h, строка 26 · prototype

```
FARCoreCameraTextureResourceVulkan::FARCoreCameraTextureResourceVulkan(const FGuid & InExternalTextureGuid,void * InHardwareBuffer,uint32 InSizeX,uint32 InSizeY)
```

[Разбор связанной реализации](symbols-0592.md#sym-591181)

<a id="sym-591188"></a>

## FARCoreCameraTextureResourceVulkan::InitRHI

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.h, строка 28 · prototype

```
void FARCoreCameraTextureResourceVulkan::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0592.md#sym-591182)

<a id="sym-591189"></a>

## FARCoreCameraTextureResourceVulkan::ReleaseRHI

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.h, строка 29 · prototype

```
void FARCoreCameraTextureResourceVulkan::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0592.md#sym-591183)

<a id="sym-591190"></a>

## FARCoreCameraTextureResourceVulkan::GetSizeX

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.h, строка 31 · function

```
uint32 FARCoreCameraTextureResourceVulkan::GetSizeX() const
```

AST · строки 31–34

```
33 Возвращает SizeX
```

<a id="sym-591191"></a>

## FARCoreCameraTextureResourceVulkan::GetSizeY

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.h, строка 36 · function

```
uint32 FARCoreCameraTextureResourceVulkan::GetSizeY() const
```

AST · строки 36–39

```
38 Возвращает SizeY
```

<a id="sym-591192"></a>

## FARCoreCameraTextureResourceVulkan::GetTextureId

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.h, строка 41 · function

```
uint32 FARCoreCameraTextureResourceVulkan::GetTextureId() const
```

AST · строки 41–44

```
43 Возвращает TextureId
```

<a id="sym-591193"></a>

## FARCoreCameraTextureResourceVulkan::GetCameraYCbCrConversion

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.h, строка 46 · function

```
FYCbCrConversion FARCoreCameraTextureResourceVulkan::GetCameraYCbCrConversion() const
```

AST · строки 46–49

```
48 Возвращает CameraYCbCrConversion
```

<a id="sym-591194"></a>

## FARCoreCameraTextureResourceVulkan::FillCameraYCbCrConversionParameters

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCameraTextureResourceVulkan.h, строка 52 · prototype

```
void FARCoreCameraTextureResourceVulkan::FillCameraYCbCrConversionParameters()
```

[Разбор связанной реализации](symbols-0592.md#sym-591186)

<a id="sym-591195"></a>

## FGoogleARCoreSessionConfigCookSupport::SaveTextureToPNG

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCookSupport.cpp, строка 35 · function

```
bool FGoogleARCoreSessionConfigCookSupport::SaveTextureToPNG(UTexture2D * Tex,const FString & Filename)
```

AST · строки 35–145

```
39 Ветка препроцессора — #if 0
41   Объявляет — FImage Image;
42   Если ( ! FImageUtils::GetTexture2DSourceImage(Tex,Image) )
43     Возвращает false
44   Возвращает FImageUtils::SaveImageByExtension(*FileName,Image)
48 Объявляет — TArray64<uint8> MipData;
49 Объявляет — bool Ret = true;
51 Если (Tex->Source.GetMipData(MipData, 0))
53   Если (Tex->Source.GetFormat() != TSF_BGRA8 )
55     Вызывает UE_LOGF( LogGoogleARCore, Error, "Texture %ls is not RGBA8 or BGRA8 and cannot be used as a tracking target.", *Tex->GetName())
60     Возвращает false
63   Объявляет — int32 Width = Tex->Source.GetSizeX();
64   Объявляет — int32 Height = Tex->Source.GetSizeY();
66   Объявляет — png_structp PngPtr = png_create_write_struct(PNG_LIBPNG_VER_STRING, nullptr, nullptr, nullptr);
68   Если (PngPtr)
70     Объявляет — png_infop PngInfoPtr = png_create_info_struct(PngPtr);
73     Объявляет — FILE *OutputFile = fopen(TCHAR_TO_ANSI(*Filename), "wb+");
75     Если (setjmp(png_jmpbuf(PngPtr)))
77       Вызывает UE_LOGF( LogGoogleARCore, Error, "Error writing PNG for texture %ls.", *Tex->GetName())
81       Записывает в Ret значение false
83     Иначе
85       Вызывает png_init_io(PngPtr, OutputFile)
86       Вызывает png_set_IHDR( PngPtr, PngInfoPtr, Width, Height, 8, PNG_COLOR_TYPE_RGB, PNG_INTERLACE_NONE, PNG_COMPRESSION_TYPE_BASE, PNG_FILTER_TYPE_BASE)
90       Вызывает png_write_info(PngPtr, PngInfoPtr)
92       Объявляет — uint8_t *Row = new uint8_t[Width * 3];
94       Цикл — for (int32 y = 0; y < Height; y++)
96         Цикл — for (int32 x = 0; x < Width; x++)
98           Цикл — for (int32 c = 0; c < 3; c++)
100             Объявляет — int32 RealChannel = c;
101             Если (Tex->Source.GetFormat() == TSF_BGRA8)
103               Если (RealChannel == 0)
104                 Записывает в RealChannel значение 2
106               Иначе
106                 Если (RealChannel == 2)
107                   Записывает в RealChannel значение 0
110             Записывает в Row[x * 3 + c] значение MipData[(y * Width + x) * 4 + RealChannel]
113         Вызывает png_write_row(PngPtr, Row)
116       Вызывает png_write_end(PngPtr, NULL)
118       Операция — delete[] Row
121     Если (OutputFile)
123       Вызывает fclose(OutputFile)
126     Если (PngInfoPtr)
128       Вызывает png_free_data(PngPtr, PngInfoPtr, PNG_FREE_ALL, -1)
131     Вызывает png_destroy_write_struct(&PngPtr, nullptr)
134 Иначе
136   Вызывает UE_LOGF( LogGoogleARCore, Error, "Error reading mip data in texture %ls.", *Tex->GetName())
141   Возвращает false
144 Возвращает Ret
```

<a id="sym-591196"></a>

## FGoogleARCoreSessionConfigCookSupport::PlatformSetExecutable

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCookSupport.cpp, строка 148 · function

```
bool FGoogleARCoreSessionConfigCookSupport::PlatformSetExecutable(const TCHAR * Filename,bool bIsExecutable)
```

AST · строки 148–161

```
150 Объявляет — struct stat FileInfo;
151 Объявляет — FTCHARToUTF8 FilenameUtf8(Filename);
152 Объявляет — bool bSuccess = false;
154 Если (stat(FilenameUtf8.Get(), &FileInfo) == 0)
156   Объявляет — mode_t ExeFlags = S_IXUSR | S_IXGRP | S_IXOTH;
157   Записывает в FileInfo.st_mode значение bIsExecutable ? (FileInfo.st_mode | ExeFlags) : (FileInfo.st_mode & ~ExeFlags)
158   Записывает в bSuccess значение chmod(FilenameUtf8.Get(), FileInfo.st_mode) == 0
160 Возвращает bSuccess
```

<a id="sym-591197"></a>

## FGoogleARCoreSessionConfigCookSupport::RegisterModuleFeature

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCookSupport.cpp, строка 170 · function

```
void FGoogleARCoreSessionConfigCookSupport::RegisterModuleFeature()
```

AST · строки 170–173

```
172 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-591198"></a>

## FGoogleARCoreSessionConfigCookSupport::UnregisterModuleFeature

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCookSupport.cpp, строка 175 · function

```
void FGoogleARCoreSessionConfigCookSupport::UnregisterModuleFeature()
```

AST · строки 175–178

```
177 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-591199"></a>

## FGoogleARCoreSessionConfigCookSupport::OnSerializeSessionConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCookSupport.cpp, строка 180 · function

```
void FGoogleARCoreSessionConfigCookSupport::OnSerializeSessionConfig(UARSessionConfig * SessionConfig,FArchive & Ar,TArray<uint8> & SerializedARCandidateImageDatabase)
```

AST с фрагментами · строки 180–331

```
182 Если (!Ar.CookingTarget()->PlatformName().Contains("Android"))
183   Завершает вызов без значения
186 Объявляет — FString OutStdout;
187 Объявляет — FString OutStderr;
188 Объявляет — int32 OutReturnCode = 0;
190 Вызывает SerializedARCandidateImageDatabase.Empty()
191 Объявляет — const TArray<UARCandidateImage*>& CandidateImageList = SessionConfig->GetCandidateImageList();
193 Если (CandidateImageList.Num())
194   Вызывает UE_LOGF(LogGoogleARCore, Display, "Cooking ARSessionConfig for platform: %ls", *Ar.CookingTarget()->PlatformName())
195   Объявляет — FString PathToDbTool = FPaths::Combine( *FPaths::EnginePluginsDir(), TEXT("Runtime"), TEXT("AR"), TEXT("Google"), TEXT("GoogleARCore"), TEXT("Binaries"), TEXT("ThirdParty"), TEXT("Google"), TEXT("ARCoreImg"), *UGameplayStatics::GetPlatformName(), #if PLATFORM_LINUX TEXT("arcoreimg") #elif PLATFORM_WINDOWS TEXT("arcoreimg.exe") #elif PLATFORM_MAC TEXT("ptdbtool_macos_lipobin") #endif );
216   Объявляет — FString TempDir = FPaths::ConvertRelativePathToFull( FPaths::Combine( *FPaths::EnginePluginsDir(), TEXT("Runtime"), TEXT("AR"), TEXT("Google"), TEXT("GoogleARCore"), TEXT("Intermediate"), TEXT("ARCoreImgTemp")));
227   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
228   Если (!PlatformFile.DirectoryExists(*TempDir))
230     Вызывает PlatformFile.CreateDirectory(*TempDir)
233   Объявляет — TArray<FString> CleanupList;
235   Объявляет — FString ImageListFileContents;
237   Цикл — for (int32 i = 0; i < CandidateImageList.Num(); i++)
239     Если (!CandidateImageList[i])
241       Переходит к следующей итерации — continue;
244     Объявляет — UTexture2D *Tex = CandidateImageList[i]->GetCandidateTexture();
246     Если (Tex)
248       Объявляет — FString PNGFilename = FPaths::Combine(TempDir, Tex->GetName() + FString(".png"));
251       Если (SaveTextureToPNG( Tex, PNGFilename))
259         Объявляет — FString TmpName = CandidateImageList[i]->GetFriendlyName().Replace(TEXT("|"), TEXT("_"));
262         Обновляет ImageListFileContents операцией += с TmpName + FString("|") + PNGFilename
267         Вызывает CleanupList.Add(PNGFilename)
269         Если (CandidateImageList[i]->GetPhysicalWidth() > 0.0f)
270           Обновляет ImageListFileContents операцией += с FString("|") + FString::SanitizeFloat(CandidateImageList[i]->GetPhysicalWidth() / 100.0f)
275         Обновляет ImageListFileContents операцией += с FString("\n")
281   Объявляет — FString PathToImageList = FPaths::Combine(TempDir, TEXT("image_list.txt"));
283   Объявляет — FString PathToImageDb = FPaths::Combine(TempDir, TEXT("image_list.imgdb"));
286   Вызывает CleanupList.Add(PathToImageList)
287   Вызывает CleanupList.Add(PathToImageDb)
289   Вызывает FFileHelper::SaveStringToFile( ImageListFileContents, *PathToImageList)
293   Записывает в OutStderr значение ""
294   Записывает в OutStdout значение ""
295   Записывает в OutReturnCode значение 0
296   Объявляет — FString DbToolParams = FString("build-db --input_image_list_path=\"") + PathToImageList + FString("\" --output_db_path=\"") + PathToImageDb + "\"";
299   Ветка препроцессора — #if PLATFORM_LINUX || PLATFORM_MAC
300     Вызывает PlatformSetExecutable(*PathToDbTool, true)
303   Вызывает FPlatformProcess::ExecProcess( *PathToDbTool, *DbToolParams, &OutReturnCode, &OutStdout, &OutStderr)
310   Если (OutReturnCode)
312     Вызывает Ar.SetCriticalError()
313     Вызывает UE_LOGF(LogGoogleARCore, Error, "Failed to build augmented image database: %ls", *OutStderr)
315   Иначе
317     Вызывает FFileHelper::LoadFileToArray(SerializedARCandidateImageDatabase, *PathToImageDb, 0)
318     Вызывает UE_LOGF(LogGoogleARCore, Display, "Augmented image database created. Size: %d bytes. Tool output: %ls", SerializedARCandidateImageDatabase.Num(), *OutStdout)
323   Цикл — for (int32 i = 0; i < CleanupList.Num(); i++)
325     Вызывает UE_LOGF(LogGoogleARCore, Log, "Cleaning up: %ls", *CleanupList[i])
326     Вызывает PlatformFile.DeleteFile(*CleanupList[i])
329   Вызывает PlatformFile.DeleteDirectory(*TempDir)
```

<a id="sym-591200"></a>

## FGoogleARCoreSessionConfigCookSupport::SaveTextureToPNG

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCookSupport.h, строка 13 · prototype

```
bool FGoogleARCoreSessionConfigCookSupport::SaveTextureToPNG(class UTexture2D * Tex,const FString & Filename)
```

[Разбор связанной реализации](symbols-0592.md#sym-591195)

<a id="sym-591201"></a>

## FGoogleARCoreSessionConfigCookSupport::PlatformSetExecutable

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCookSupport.h, строка 15 · prototype

```
bool FGoogleARCoreSessionConfigCookSupport::PlatformSetExecutable(const TCHAR * Filename,bool bIsExecutable)
```

[Разбор связанной реализации](symbols-0592.md#sym-591196)

<a id="sym-591202"></a>

## FGoogleARCoreSessionConfigCookSupport::RegisterModuleFeature

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCookSupport.h, строка 18 · prototype

```
void FGoogleARCoreSessionConfigCookSupport::RegisterModuleFeature()
```

[Разбор связанной реализации](symbols-0592.md#sym-591197)

<a id="sym-591203"></a>

## FGoogleARCoreSessionConfigCookSupport::UnregisterModuleFeature

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCookSupport.h, строка 19 · prototype

```
void FGoogleARCoreSessionConfigCookSupport::UnregisterModuleFeature()
```

[Разбор связанной реализации](symbols-0592.md#sym-591198)

<a id="sym-591204"></a>

## FGoogleARCoreSessionConfigCookSupport::OnSerializeSessionConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreCookSupport.h, строка 21 · prototype

```
void FGoogleARCoreSessionConfigCookSupport::OnSerializeSessionConfig(UARSessionConfig * SessionConfig,FArchive & Ar,TArray<uint8> & SerializedARCandidateImageDatabase)
```

[Разбор связанной реализации](symbols-0592.md#sym-591199)

<a id="sym-591205"></a>

## ToARServiceAvailability

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 11 · function

```
EARServiceAvailability ToARServiceAvailability(EGoogleARCoreAvailability ARCoreAvailability)
```

AST · строки 11–38

```
13 Выбор ветви — switch (ARCoreAvailability)
15   Ветка EGoogleARCoreAvailability::UnknownError
16     Возвращает EARServiceAvailability::UnknownError
18   Ветка EGoogleARCoreAvailability::UnknownChecking
19     Возвращает EARServiceAvailability::UnknownChecking
21   Ветка EGoogleARCoreAvailability::UnknownTimedOut
22     Возвращает EARServiceAvailability::UnknownTimedOut
24   Ветка EGoogleARCoreAvailability::UnsupportedDeviceNotCapable
25     Возвращает EARServiceAvailability::UnsupportedDeviceNotCapable
27   Ветка EGoogleARCoreAvailability::SupportedNotInstalled
28     Возвращает EARServiceAvailability::SupportedNotInstalled
30   Ветка EGoogleARCoreAvailability::SupportedApkTooOld
31     Возвращает EARServiceAvailability::SupportedVersionTooOld
33   Ветка EGoogleARCoreAvailability::SupportedInstalled
34     Возвращает EARServiceAvailability::SupportedInstalled
37 Возвращает EARServiceAvailability::UnknownError
```

<a id="sym-591206"></a>

## ToARServiceInstallRequestResult

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 40 · function

```
EARServiceInstallRequestResult ToARServiceInstallRequestResult(EGoogleARCoreAPIStatus RequestStatus)
```

AST · строки 40–62

```
42 Объявляет — EARServiceInstallRequestResult OutRequestResult = EARServiceInstallRequestResult::FatalError;
43 Выбор ветви — switch (RequestStatus)
45   Ветка EGoogleARCoreAPIStatus::AR_SUCCESS
46     Записывает в OutRequestResult значение EARServiceInstallRequestResult::Installed
47     Выходит из ближайшего цикла или switch — break;
48   Ветка EGoogleARCoreAPIStatus::AR_ERROR_FATAL
49     Записывает в OutRequestResult значение EARServiceInstallRequestResult::FatalError
50     Выходит из ближайшего цикла или switch — break;
51   Ветка EGoogleARCoreAPIStatus::AR_UNAVAILABLE_DEVICE_NOT_COMPATIBLE
52     Записывает в OutRequestResult значение EARServiceInstallRequestResult::DeviceNotCompatible
53     Выходит из ближайшего цикла или switch — break;
54   Ветка EGoogleARCoreAPIStatus::AR_UNAVAILABLE_USER_DECLINED_INSTALLATION
55     Записывает в OutRequestResult значение EARServiceInstallRequestResult::UserDeclinedInstallation
56     Выходит из ближайшего цикла или switch — break;
57   Ветка default
58     Вызывает ensureMsgf(false, TEXT("Unexpected ARCore API Status: %d"), static_cast<int>(RequestStatus))
59     Выходит из ближайшего цикла или switch — break;
61 Возвращает OutRequestResult
```

<a id="sym-591207"></a>

## FBaseLatentAction::FBaseLatentAction

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 67 · function

```
FBaseLatentAction::FBaseLatentAction(const FLatentActionInfo & InLatentInfo,const FString & InDescription)
```

AST · строки 67–73

```
68 Инициализирует — : FPendingLatentAction() , ExecutionFunction(InLatentInfo.ExecutionFunction) , OutputLink(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , Description(InDescription)
73 Пустое тело функции.
```

<a id="sym-591208"></a>

## FBaseLatentAction::GetDescription

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 76 · function

```
FString FBaseLatentAction::GetDescription() const
```

AST · строки 76–79

```
78 Возвращает Description
```

<a id="sym-591209"></a>

## FBaseLatentAction::FinishAction

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 83 · function

```
void FBaseLatentAction::FinishAction(FLatentResponse & Response)
```

Передаёт управление Response.FinishAndTriggerIf с аргументами true, ExecutionFunction, OutputLink, CallbackTarget. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-591210"></a>

## FCheckARCoreAvailabilityAction::FCheckARCoreAvailabilityAction

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 98 · function

```
FCheckARCoreAvailabilityAction::FCheckARCoreAvailabilityAction(const FLatentActionInfo & InLatentInfo,EARServiceAvailability & InAvailability)
```

AST · строки 98–101

```
99 Инициализирует — : FBaseLatentAction(InLatentInfo, TEXT("Checking ARCore availability.")) , OutAvailability(InAvailability)
101 Пустое тело функции.
```

<a id="sym-591211"></a>

## FCheckARCoreAvailabilityAction::UpdateOperation

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 103 · function

```
void FCheckARCoreAvailabilityAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 103–111

```
105 Объявляет — auto ARCoreAvailability = FGoogleARCoreDevice::GetInstance()->CheckARCoreAPKAvailability();
106 Если (ARCoreAvailability != EGoogleARCoreAvailability::UnknownChecking)
108   Записывает в OutAvailability значение ToARServiceAvailability(ARCoreAvailability)
109   Вызывает FinishAction(Response)
```

<a id="sym-591212"></a>

## FInstallARCoreAction::FInstallARCoreAction

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 120 · function

```
FInstallARCoreAction::FInstallARCoreAction(const FLatentActionInfo & InLatentInfo,EARServiceInstallRequestResult & InRequestResult)
```

AST · строки 120–123

```
121 Инициализирует — : FBaseLatentAction(InLatentInfo, TEXT("Installing ARCore.")) , OutRequestResult(InRequestResult)
123 Пустое тело функции.
```

<a id="sym-591213"></a>

## FInstallARCoreAction::UpdateOperation

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 125 · function

```
void FInstallARCoreAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 125–144

```
127 Объявляет — EGoogleARCoreInstallStatus InstallStatus = EGoogleARCoreInstallStatus::Installed;
128 Объявляет — EGoogleARCoreAPIStatus RequestStatus = FGoogleARCoreDevice::GetInstance()->RequestInstall(!bInstallRequested, InstallStatus);
129 Если (RequestStatus != EGoogleARCoreAPIStatus::AR_SUCCESS)
131   Записывает в OutRequestResult значение ToARServiceInstallRequestResult(RequestStatus)
132   Вызывает FinishAction(Response)
134 Иначе
134   Если (InstallStatus == EGoogleARCoreInstallStatus::Installed)
136     Записывает в OutRequestResult значение EARServiceInstallRequestResult::Installed
137     Вызывает FinishAction(Response)
139   Иначе
142     Записывает в bInstallRequested значение true
```

<a id="sym-591214"></a>

## FRequestARCorePermissionAction::FRequestARCorePermissionAction

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 154 · function

```
FRequestARCorePermissionAction::FRequestARCorePermissionAction(const FLatentActionInfo & InLatentInfo,EARServicePermissionRequestResult & InResult)
```

AST · строки 154–157

```
155 Инициализирует — : FBaseLatentAction(InLatentInfo, TEXT("Requesting ARCore permissions")) , OutResult(InResult)
157 Пустое тело функции.
```

<a id="sym-591215"></a>

## FRequestARCorePermissionAction::UpdateOperation

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 159 · function

```
void FRequestARCorePermissionAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 159–175

```
161 Если (SessionConfig.IsValid())
163   Объявляет — const auto PermissionStatus = FGoogleARCoreDevice::GetInstance()->CheckAndRequrestPermission(*SessionConfig.Get());
164   Если (PermissionStatus == EARCorePermissionStatus::Granted)
166     Записывает в OutResult значение EARServicePermissionRequestResult::Granted
167     Вызывает FinishAction(Response)
169   Иначе
169     Если (PermissionStatus == EARCorePermissionStatus::Denied)
171       Записывает в OutResult значение EARServicePermissionRequestResult::Denied
172       Вызывает FinishAction(Response)
```

<a id="sym-591216"></a>

## FRequestARCorePermissionAction::SetSessionConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 177 · function

```
void FRequestARCorePermissionAction::SetSessionConfig(UARSessionConfig * InSessionConfig)
```

AST · строки 177–181

```
179 Вызывает check(InSessionConfig)
180 Записывает в SessionConfig значение InSessionConfig
```

<a id="sym-591217"></a>

## FStartARSessionAction::FStartARSessionAction

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 191 · function

```
FStartARSessionAction::FStartARSessionAction(const FLatentActionInfo & InLatentInfo,int & InResult)
```

AST · строки 191–193

```
192 Инициализирует — : FBaseLatentAction(InLatentInfo, TEXT("Starting AR session"))
193 Пустое тело функции.
```

<a id="sym-591218"></a>

## FStartARSessionAction::UpdateOperation

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 195 · function

```
void FStartARSessionAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 195–201

```
197 Если (FGoogleARCoreDevice::GetInstance()->GetStartSessionRequestFinished())
199   Вызывает FinishAction(Response)
```

<a id="sym-591219"></a>

## AddLatentAction

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 205 · function

```
TAction * AddLatentAction(UObject * WorldContextObject,FLatentActionInfo LatentInfo,TResult & OutResult)
```

AST · строки 205–219

```
207 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
209   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
210   Если (LatentManager.FindExistingAction<TAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
212     Объявляет — auto NewAction = new TAction(LatentInfo, OutResult);
213     Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
214     Возвращает NewAction
218 Возвращает nullptr
```

<a id="sym-591220"></a>

## UGoogleARCoreDependencyHandler::StartARSessionLatent

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 221 · function

```
void UGoogleARCoreDependencyHandler::StartARSessionLatent(UObject * WorldContextObject,UARSessionConfig * SessionConfig,FLatentActionInfo LatentInfo)
```

AST · строки 221–234

```
223 Если (!SessionConfig)
225   Вызывает UE_LOGF(LogGoogleARCore, Error, "StartARSessionLatent requires a valid UARSessionConfig object!")
226   Завершает вызов без значения
229 Объявляет — auto DummyResult = 0;
230 Если (auto Action = AddLatentAction<FStartARSessionAction>(WorldContextObject, LatentInfo, DummyResult))
232   Вызывает UARBlueprintLibrary::StartARSession(SessionConfig)
```

<a id="sym-591221"></a>

## UGoogleARCoreDependencyHandler::CheckARServiceAvailability

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 236 · function

```
void UGoogleARCoreDependencyHandler::CheckARServiceAvailability(UObject * WorldContextObject,FLatentActionInfo LatentInfo,EARServiceAvailability & OutAvailability)
```

AST · строки 236–239

```
238 Вызывает AddLatentAction<FCheckARCoreAvailabilityAction>(WorldContextObject, LatentInfo, OutAvailability)
```

<a id="sym-591222"></a>

## UGoogleARCoreDependencyHandler::InstallARService

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 241 · function

```
void UGoogleARCoreDependencyHandler::InstallARService(UObject * WorldContextObject,FLatentActionInfo LatentInfo,EARServiceInstallRequestResult & OutInstallResult)
```

AST · строки 241–244

```
243 Вызывает AddLatentAction<FInstallARCoreAction>(WorldContextObject, LatentInfo, OutInstallResult)
```

<a id="sym-591223"></a>

## UGoogleARCoreDependencyHandler::RequestARSessionPermission

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.cpp, строка 246 · function

```
void UGoogleARCoreDependencyHandler::RequestARSessionPermission(UObject * WorldContextObject,UARSessionConfig * SessionConfig,FLatentActionInfo LatentInfo,EARServicePermissionRequestResult & OutPermissionResult)
```

AST · строки 246–258

```
248 Если (!SessionConfig)
250   Вызывает UE_LOGF(LogGoogleARCore, Error, "RequestARSessionPermission requires a valid UARSessionConfig object!")
251   Завершает вызов без значения
254 Если (auto Action = AddLatentAction<FRequestARCorePermissionAction>(WorldContextObject, LatentInfo, OutPermissionResult))
256   Вызывает Action->SetSessionConfig(SessionConfig)
```

<a id="sym-591224"></a>

## UGoogleARCoreDependencyHandler::StartARSessionLatent

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.h, строка 16 · prototype

```
void UGoogleARCoreDependencyHandler::StartARSessionLatent(UObject * WorldContextObject,UARSessionConfig * SessionConfig,FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-0592.md#sym-591220)

<a id="sym-591225"></a>

## UGoogleARCoreDependencyHandler::CheckARServiceAvailability

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.h, строка 17 · prototype

```
void UGoogleARCoreDependencyHandler::CheckARServiceAvailability(UObject * WorldContextObject,FLatentActionInfo LatentInfo,EARServiceAvailability & OutAvailability)
```

[Разбор связанной реализации](symbols-0592.md#sym-591221)

<a id="sym-591226"></a>

## UGoogleARCoreDependencyHandler::InstallARService

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.h, строка 18 · prototype

```
void UGoogleARCoreDependencyHandler::InstallARService(UObject * WorldContextObject,FLatentActionInfo LatentInfo,EARServiceInstallRequestResult & OutInstallResult)
```

[Разбор связанной реализации](symbols-0592.md#sym-591222)

<a id="sym-591227"></a>

## UGoogleARCoreDependencyHandler::RequestARSessionPermission

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDependencyHandler.h, строка 19 · prototype

```
void UGoogleARCoreDependencyHandler::RequestARSessionPermission(UObject * WorldContextObject,UARSessionConfig * SessionConfig,FLatentActionInfo LatentInfo,EARServicePermissionRequestResult & OutPermissionResult)
```

[Разбор связанной реализации](symbols-0592.md#sym-591223)

<a id="sym-591228"></a>

## __anon98fb98860111::ToARCoreFunctionStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 29 · function

```
EGoogleARCoreFunctionStatus __anon98fb98860111::ToARCoreFunctionStatus(EGoogleARCoreAPIStatus Status)
```

AST · строки 29–49

```
31 Выбор ветви — switch (Status)
33   Ветка EGoogleARCoreAPIStatus::AR_SUCCESS
34     Возвращает EGoogleARCoreFunctionStatus::Success
35   Ветка EGoogleARCoreAPIStatus::AR_ERROR_NOT_TRACKING
36     Возвращает EGoogleARCoreFunctionStatus::NotTracking
37   Ветка EGoogleARCoreAPIStatus::AR_ERROR_SESSION_PAUSED
38     Возвращает EGoogleARCoreFunctionStatus::SessionPaused
39   Ветка EGoogleARCoreAPIStatus::AR_ERROR_RESOURCE_EXHAUSTED
40     Возвращает EGoogleARCoreFunctionStatus::ResourceExhausted
41   Ветка EGoogleARCoreAPIStatus::AR_ERROR_NOT_YET_AVAILABLE
42     Возвращает EGoogleARCoreFunctionStatus::NotAvailable
43   Ветка EGoogleARCoreAPIStatus::AR_ERROR_ILLEGAL_STATE
44     Возвращает EGoogleARCoreFunctionStatus::IllegalState
45   Ветка default
46     Вызывает ensureMsgf(false, TEXT("Unknown conversion from EGoogleARCoreAPIStatus %d to EGoogleARCoreFunctionStatus."), static_cast<int>(Status))
47     Возвращает EGoogleARCoreFunctionStatus::Unknown
```

<a id="sym-591229"></a>

## ShouldUseVulkan

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 52 · function

```
bool ShouldUseVulkan()
```

AST · строки 52–59

```
54 Ветка препроцессора — #if PLATFORM_ANDROID
55   Возвращает FAndroidMisc::ShouldUseVulkan()
56   Ветка препроцессора — #else
57     Возвращает false
```

<a id="sym-591230"></a>

## FGoogleARCoreDevice::GetInstance

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 63 · function

```
FGoogleARCoreDevice * FGoogleARCoreDevice::GetInstance()
```

AST · строки 63–67

```
65 Объявляет — static FGoogleARCoreDevice Inst;
66 Возвращает &Inst
```

<a id="sym-591231"></a>

## FGoogleARCoreDevice::FGoogleARCoreDevice

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 69 · function

```
FGoogleARCoreDevice::FGoogleARCoreDevice()
```

AST · строки 69–80

```
70 Инициализирует — : bIsARCoreSessionRunning(false) , bStartSessionRequested(false) , bShouldSessionRestart(false) , bARCoreInstallRequested(false) , bARCoreInstalled(false) , WorldToMeterScale(100.0f) , PermissionHandler(nullptr) , bDisplayOrientationChanged(false) , CurrentSessionStatus(EARSessionStatus::NotStarted, TEXT("ARCore Session is uninitialized."))
79 Пустое тело функции.
```

<a id="sym-591232"></a>

## FGoogleARCoreDevice::CheckARCoreAPKAvailability

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 82 · function

```
EGoogleARCoreAvailability FGoogleARCoreDevice::CheckARCoreAPKAvailability()
```

Возвращает результат FGoogleARCoreAPKManager::CheckARCoreAPKAvailability без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FGoogleARCoreAPKManager::CheckARCoreAPKAvailability()
```

<a id="sym-591233"></a>

## FGoogleARCoreDevice::RequestInstall

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 87 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreDevice::RequestInstall(bool bUserRequestedInstall,EGoogleARCoreInstallStatus & OutInstallStatus)
```

Возвращает результат FGoogleARCoreAPKManager::RequestInstall с аргументами bUserRequestedInstall, OutInstallStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FGoogleARCoreAPKManager::RequestInstall(bUserRequestedInstall, OutInstallStatus)
```

<a id="sym-591234"></a>

## FGoogleARCoreDevice::GetIsTrackingTypeSupported

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 92 · function

```
bool FGoogleARCoreDevice::GetIsTrackingTypeSupported(EARSessionType SessionType)
```

AST · строки 92–102

```
94 Если (SessionType == EARSessionType::World || SessionType == EARSessionType::Face)
96   Возвращает true
98 Иначе
100   Возвращает false
```

<a id="sym-591235"></a>

## FGoogleARCoreDevice::OnModuleLoaded

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 104 · function

```
void FGoogleARCoreDevice::OnModuleLoaded()
```

Передаёт управление OnDisplayOrientationChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–108

```
107 Вызывает OnDisplayOrientationChanged()
```

<a id="sym-591236"></a>

## FGoogleARCoreDevice::OnModuleUnloaded

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 110 · function

```
void FGoogleARCoreDevice::OnModuleUnloaded()
```

Передаёт управление ARCoreSession.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–114

```
113 Вызывает ARCoreSession.Reset()
```

<a id="sym-591237"></a>

## FGoogleARCoreDevice::GetIsARCoreSessionRunning

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 116 · function

```
bool FGoogleARCoreDevice::GetIsARCoreSessionRunning()
```

AST · строки 116–119

```
118 Возвращает bIsARCoreSessionRunning
```

<a id="sym-591238"></a>

## FGoogleARCoreDevice::GetSessionStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 121 · function

```
FARSessionStatus FGoogleARCoreDevice::GetSessionStatus()
```

AST · строки 121–124

```
123 Возвращает CurrentSessionStatus
```

<a id="sym-591239"></a>

## FGoogleARCoreDevice::GetWorldToMetersScale

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 126 · function

```
float FGoogleARCoreDevice::GetWorldToMetersScale()
```

AST · строки 126–129

```
128 Возвращает WorldToMeterScale
```

<a id="sym-591240"></a>

## FGoogleARCoreDevice::StartARCoreSessionRequest

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 132 · function

```
void FGoogleARCoreDevice::StartARCoreSessionRequest(UARSessionConfig * SessionConfig)
```

AST с фрагментами · строки 132–172

```
134 Вызывает UE_LOGF(LogGoogleARCore, Log, "Start ARCore session requested.")
136 Если (!GCObject)
138   Записывает в GCObject значение MakeShared<FInternalGCObject, ESPMode::ThreadSafe>(this)
141 Ветка препроцессора — #if PLATFORM_ANDROID
142   Вызывает UE_LOGF(LogGoogleARCore, Display, "ARCore session using %ls.", ShouldUseVulkan() ? TEXT("Vulkan") : TEXT("OpenGL ES"))
145 Если (bIsARCoreSessionRunning)
147   Вызывает UE_LOGF(LogGoogleARCore, Log, "ARCore session is already running, set it to use the new session config.")
148   Объявляет — EGoogleARCoreAPIStatus Status = ARCoreSession->ConfigSession(*SessionConfig);
149   Вызывает ensureMsgf(Status == EGoogleARCoreAPIStatus::AR_SUCCESS, TEXT("Failed to set ARCore session to new configuration while it is running."))
151   Завершает вызов без значения
154 Если (bStartSessionRequested)
156   Вызывает UE_LOGF(LogGoogleARCore, Warning, "ARCore session is already starting. This will overriding the previous session config with the new one.")
158 Иначе
160   Вызывает PauseARCoreSession()
163 Записывает в bStartSessionRequested значение true
164 Записывает в bARCoreInstallRequested значение false
167 Если (CurrentSessionStatus.Status == EARSessionStatus::FatalError)
169   Вызывает UE_LOGF(LogGoogleARCore, Warning, "Reset ARCore session due to fatal error detected.")
170   Вызывает ResetARCoreSession()
```

<a id="sym-591241"></a>

## FGoogleARCoreDevice::SetARCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 174 · function

```
bool FGoogleARCoreDevice::SetARCameraConfig(FGoogleARCoreCameraConfig CameraConfig)
```

AST · строки 174–192

```
176 Объявляет — EGoogleARCoreAPIStatus APIStatus = ARCoreSession->SetCameraConfig(CameraConfig);
177 Если (APIStatus == EGoogleARCoreAPIStatus::AR_SUCCESS)
179   Возвращает true
181 Иначе
181   Если (APIStatus == EGoogleARCoreAPIStatus::AR_ERROR_SESSION_NOT_PAUSED)
183     Вызывает UE_LOGF(LogGoogleARCore, Error, "Failed to set ARCamera configuration due to the arcore session isn't paused.")
185   Иначе
187     Вызывает UE_LOGF(LogGoogleARCore, Error, "Failed to set ARCamera configuration with provided CameraConfig.")
190 Вызывает UE_LOGF(LogGoogleARCore, Error, "You should only call the ConfigARCoreCamera function when the OnConfigCamera delegate get called, and the provided CameraConfig must be from the array that is passed by the delegate.")
191 Возвращает false
```

<a id="sym-591242"></a>

## FGoogleARCoreDevice::GetARCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 194 · function

```
bool FGoogleARCoreDevice::GetARCameraConfig(FGoogleARCoreCameraConfig & OutCurrentCameraConfig)
```

AST · строки 194–205

```
196 Если (ARCoreSession.IsValid())
198   Вызывает ARCoreSession->GetARCameraConfig(OutCurrentCameraConfig)
199   Возвращает true
201 Иначе
203   Возвращает false
```

<a id="sym-591243"></a>

## FGoogleARCoreDevice::GetIsFrontCameraSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 207 · function

```
bool FGoogleARCoreDevice::GetIsFrontCameraSession()
```

AST · строки 207–223

```
209 Объявляет — UARSessionConfig* CurrentConfig = AccessSessionConfig();
211 Если (CurrentConfig->GetSessionType() == EARSessionType::Face)
213   Возвращает true
216 Объявляет — UGoogleARCoreSessionConfig* ARCoreSessionConfig = Cast<UGoogleARCoreSessionConfig>(CurrentConfig);
217 Если (ARCoreSessionConfig != nullptr && ARCoreSessionConfig->CameraFacing == EGoogleARCoreCameraFacing::Front)
219   Возвращает true
222 Возвращает false
```

<a id="sym-591244"></a>

## FGoogleARCoreDevice::GetShouldInvertCulling

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 225 · function

```
bool FGoogleARCoreDevice::GetShouldInvertCulling()
```

AST · строки 225–246

```
227 Объявляет — UARSessionConfig* CurrentConfig = AccessSessionConfig();
228 Объявляет — UGoogleARCoreSessionConfig* ARCoreSessionConfig = Cast<UGoogleARCoreSessionConfig>(CurrentConfig);
230 Если (!CurrentConfig->ShouldEnableCameraTracking())
232   Возвращает false
235 Если (CurrentConfig->GetSessionType() == EARSessionType::Face)
237   Возвращает true
240 Если (ARCoreSessionConfig != nullptr && ARCoreSessionConfig->CameraFacing == EGoogleARCoreCameraFacing::Front)
242   Возвращает true
245 Возвращает false
```

<a id="sym-591245"></a>

## FGoogleARCoreDevice::AddRuntimeAugmentedImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 248 · function

```
int FGoogleARCoreDevice::AddRuntimeAugmentedImage(UGoogleARCoreAugmentedImageDatabase * TargetImageDatabase,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString ImageName,float ImageWidthInMeter)
```

AST · строки 248–258

```
251 Если (!ARCoreSession.IsValid())
253   Вызывает UE_LOGF(LogGoogleARCore, Warning, "Failed to add runtime augmented image: No valid session!")
254   Возвращает -1
257 Возвращает ARCoreSession->AddRuntimeAugmentedImage(TargetImageDatabase, ImageGrayscalePixels, ImageWidth, ImageHeight, ImageName, ImageWidthInMeter)
```

<a id="sym-591246"></a>

## FGoogleARCoreDevice::AddRuntimeCandidateImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 260 · function

```
bool FGoogleARCoreDevice::AddRuntimeCandidateImage(UARSessionConfig * SessionConfig,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString FriendlyName,float PhysicalWidth)
```

AST · строки 260–270

```
263 Если (!ARCoreSession.IsValid())
265   Вызывает UE_LOGF(LogGoogleARCore, Warning, "Failed to add runtime candidate image: No valid session!")
266   Возвращает false
269 Возвращает ARCoreSession->AddRuntimeCandidateImage(SessionConfig, ImageGrayscalePixels, ImageWidth, ImageHeight, FriendlyName, PhysicalWidth)
```

<a id="sym-591247"></a>

## FGoogleARCoreDevice::GetStartSessionRequestFinished

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 272 · function

```
bool FGoogleARCoreDevice::GetStartSessionRequestFinished()
```

Возвращает результат применения оператора ! к bStartSessionRequested.

AST · строки 272–275

```
274 Возвращает !bStartSessionRequested
```

<a id="sym-591248"></a>

## FGoogleARCoreDevice::UpdateGameFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 278 · function

```
void FGoogleARCoreDevice::UpdateGameFrame(UWorld * World)
```

AST · строки 278–374

```
280 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateGameFrame)
282 Записывает в WorldToMeterScale значение World->GetWorldSettings()->WorldToMeters
283 Объявляет — TFunction<void()> Func;
284 Цикл с условием — while (RunOnGameThreadQueue.Dequeue(Func))
286   Вызывает Func()
289 Если (!bIsARCoreSessionRunning && bStartSessionRequested)
291   Если (!bARCoreInstalled)
293     Объявляет — EGoogleARCoreInstallStatus InstallStatus = EGoogleARCoreInstallStatus::Installed;
294     Объявляет — EGoogleARCoreAPIStatus Status = FGoogleARCoreAPKManager::RequestInstall(!bARCoreInstallRequested, InstallStatus);
296     Если (Status != EGoogleARCoreAPIStatus::AR_SUCCESS)
298       Записывает в bStartSessionRequested значение false
299       Записывает в CurrentSessionStatus.Status значение EARSessionStatus::NotSupported
300       Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("ARCore APK installation failed on this device.")
302     Иначе
302       Если (InstallStatus == EGoogleARCoreInstallStatus::Installed)
304         Записывает в bARCoreInstalled значение true
306       Иначе
308         Записывает в bARCoreInstallRequested значение true
311   Иначе
311     Если (PermissionStatus == EARCorePermissionStatus::Denied)
313       Записывает в CurrentSessionStatus.Status значение EARSessionStatus::PermissionNotGranted
314       Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("Camera permission has been denied by the user.")
315       Записывает в bStartSessionRequested значение false
317     Иначе
319       Вызывает CheckAndRequrestPermission(*AccessSessionConfig())
322       Если (PermissionStatus == EARCorePermissionStatus::Granted)
324         Вызывает StartSessionWithRequestedConfig()
329 Если (bIsARCoreSessionRunning)
332   Объявляет — FVector2D ViewportSize(1, 1);
333   Если (GEngine && GEngine->GameViewport)
335     Записывает в ViewportSize значение GEngine->GameViewport->Viewport->GetSizeXY()
337   Вызывает ARCoreSession->SetDisplayGeometry(static_cast<int>(FGoogleARCoreAndroidHelper::GetDisplayRotation()), ViewportSize.X, ViewportSize.Y)
338   Объявляет — EGoogleARCoreAPIStatus Status = ARCoreSession->Update(WorldToMeterScale);
339   Если (Status == EGoogleARCoreAPIStatus::AR_ERROR_FATAL)
341     Вызывает ARCoreSession->Pause()
342     Записывает в bIsARCoreSessionRunning значение false
343     Записывает в CurrentSessionStatus.Status значение EARSessionStatus::FatalError
344     Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("Fatal error occurred when updating ARCore Session. Stopping and restarting ARCore Session may fix the issue.")
346   Иначе
346     Если (ARCoreSession->HasNewFrame())
348       Если (auto Frame = ARCoreSession->GetLatestFrame())
351         Если (ShouldUseVulkan())
353           Объявляет — const uint32 CurrentFrame = ARCoreSession->GetFrameNum() % PassthroughCameraTextures.Num();
354           Объявляет — const uint32 CurrentCameraTextureId = PassthroughCameraTextureKeys[CurrentFrame];
356           Если (Frame->UpdateCameraTexture(PassthroughCameraTextures[CurrentCameraTextureId]))
358             Записывает в LastCameraTextureId значение CurrentCameraTextureId
362         Иначе
364           Записывает в LastCameraTextureId значение Frame->GetCameraTextureId()
367         Если (ARCoreSession->IsSceneDepthEnabled())
369           Вызывает Frame->UpdateDepthTexture(MutableView(DepthTexture))
```

<a id="sym-591249"></a>

## FGoogleARCoreDevice::CheckAndRequrestPermission

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 376 · function

```
EARCorePermissionStatus FGoogleARCoreDevice::CheckAndRequrestPermission(const UARSessionConfig & ConfigurationData)
```

AST · строки 376–410

```
378 Если (PermissionStatus == EARCorePermissionStatus::Unknown)
380   Объявляет — TArray<FString> RuntimePermissions;
381   Объявляет — TArray<FString> NeededPermissions;
382   Вызывает GetRequiredRuntimePermissionsForConfiguration(ConfigurationData, RuntimePermissions)
383   Если (RuntimePermissions.Num() > 0)
385     Цикл — for (int32 i = 0; i < RuntimePermissions.Num(); i++)
387       Если (!UARCoreAndroidPermissionHandler::CheckRuntimePermission(RuntimePermissions[i]))
389         Вызывает NeededPermissions.Add(RuntimePermissions[i])
394   Если (NeededPermissions.Num() > 0)
396     Записывает в PermissionStatus значение EARCorePermissionStatus::Requested
397     Если (PermissionHandler == nullptr)
399       Записывает в PermissionHandler значение NewObject<UARCoreAndroidPermissionHandler>()
401     Вызывает PermissionHandler->RequestRuntimePermissions(NeededPermissions)
403   Иначе
405     Записывает в PermissionStatus значение EARCorePermissionStatus::Granted
409 Возвращает PermissionStatus
```

<a id="sym-591250"></a>

## FGoogleARCoreDevice::HandleRuntimePermissionsGranted

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 412 · function

```
void FGoogleARCoreDevice::HandleRuntimePermissionsGranted(const TArray<FString> & RuntimePermissions,const TArray<bool> & Granted)
```

AST · строки 412–429

```
414 Объявляет — bool bGranted = true;
415 Цикл — for (int32 i = 0; i < RuntimePermissions.Num(); i++)
417   Если (!Granted[i])
419     Записывает в bGranted значение false
420     Вызывает UE_LOGF(LogGoogleARCore, Warning, "Android runtime permission denied: %ls", *RuntimePermissions[i])
422   Иначе
424     Вызывает UE_LOGF(LogGoogleARCore, Log, "Android runtime permission granted: %ls", *RuntimePermissions[i])
428 Записывает в PermissionStatus значение bGranted ? EARCorePermissionStatus::Granted : EARCorePermissionStatus::Denied
```

<a id="sym-591251"></a>

## FGoogleARCoreDevice::StartSessionWithRequestedConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 431 · function

```
void FGoogleARCoreDevice::StartSessionWithRequestedConfig()
```

AST · строки 431–443

```
433 Записывает в bStartSessionRequested значение false
435 Записывает в ARCoreSession значение CreateSession()
437 Если (!ARCoreSession.IsValid())
439   Завершает вызов без значения
442 Вызывает StartSession()
```

<a id="sym-591252"></a>

## FGoogleARCoreDevice::CreateSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 445 · function

```
TSharedPtr<FGoogleARCoreSession> FGoogleARCoreDevice::CreateSession()
```

AST · строки 445–472

```
447 Объявляет — TSharedPtr<FGoogleARCoreSession> NewARCoreSession = FGoogleARCoreSession::CreateARCoreSession();
448 Объявляет — EGoogleARCoreAPIStatus SessionCreateStatus = NewARCoreSession->GetSessionCreateStatus();
449 Если (SessionCreateStatus != EGoogleARCoreAPIStatus::AR_SUCCESS)
451   Вызывает ensureMsgf(false, TEXT("Failed to create ARCore session with error status: %d"), (int)SessionCreateStatus)
452   Записывает в CurrentSessionStatus.AdditionalInfo значение FString::Printf(TEXT("Failed to create ARCore session with error status: %d"), (int)SessionCreateStatus)
455   Если (SessionCreateStatus != EGoogleARCoreAPIStatus::AR_ERROR_FATAL)
457     Записывает в CurrentSessionStatus.Status значение EARSessionStatus::NotSupported
459   Иначе
461     Записывает в CurrentSessionStatus.Status значение EARSessionStatus::FatalError
464   Вызывает NewARCoreSession.Reset()
466 Иначе
468   Вызывает NewARCoreSession->SetARSystem(ARSystem.ToSharedRef())
471 Возвращает NewARCoreSession
```

<a id="sym-591253"></a>

## FGoogleARCoreDevice::StartSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 475 · function

```
void FGoogleARCoreDevice::StartSession()
```

AST · строки 475–645

```
477 Объявляет — UARSessionConfig* RequestedConfig = AccessSessionConfig();
479 Если (!GetIsTrackingTypeSupported(RequestedConfig->GetSessionType()))
481   Вызывает UE_LOGF(LogGoogleARCore, Warning, "Start AR failed: Unsupported AR tracking type %d for GoogleARCore", static_cast<int>(RequestedConfig->GetSessionType()))
482   Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("Unsupported AR tracking type. Only EARSessionType::World is supported by ARCore.")
483   Записывает в CurrentSessionStatus.Status значение EARSessionStatus::UnsupportedConfiguration
484   Завершает вызов без значения
488 Вызывает UE_LOGF(LogGoogleARCore, Log, "FGoogleARCoreDevice::StartSession() Configuring camera...")
490 Объявляет — EGoogleARCoreCameraFacing CameraFacing = EGoogleARCoreCameraFacing::Back;
491 Объявляет — const UGoogleARCoreSessionConfig *GoogleConfig = Cast<UGoogleARCoreSessionConfig>(RequestedConfig);
492 Если (GoogleConfig != nullptr)
494   Записывает в CameraFacing значение GoogleConfig->CameraFacing
496   Если (RequestedConfig->GetSessionType() == EARSessionType::Face && CameraFacing != EGoogleARCoreCameraFacing::Front)
498     Вызывает UE_LOGF(LogGoogleARCore, Error, "EARSessionType::Face requested, but the rear camera has been explicitly specified in the session config.  This is not supported and the session create will fail.")
501 Иначе
504   Если (RequestedConfig->GetSessionType() == EARSessionType::Face)
506     Записывает в CameraFacing значение EGoogleARCoreCameraFacing::Front
510 Объявляет — TArray<FGoogleARCoreCameraConfig> SupportedCameraConfigs = ARCoreSession->GetSupportedCameraConfig(CameraFacing);
511 Вызывает FGoogleARCoreDelegates::OnCameraConfig.Broadcast(SupportedCameraConfigs)
513 Вызывает UE_LOGF(LogGoogleARCore, Log, "Got %d supported camera config from ARCore:", SupportedCameraConfigs.Num())
514 Цикл — for (int Index = 0; Index < SupportedCameraConfigs.Num(); ++Index)
516   Вызывает UE_LOGF(LogGoogleARCore, Log, "%d: %ls", Index + 1, *SupportedCameraConfigs[Index].ToLogString())
520 Объявляет — const FARVideoFormat DesiredVideoFormat = RequestedConfig->GetDesiredVideoFormat();
521 Объявляет — const bool bHasDesiredVideoFormatResolution = DesiredVideoFormat.Width > 0 && DesiredVideoFormat.Height > 0;
522 Объявляет — const bool bHasValidDesiredVideoFormatFPS = DesiredVideoFormat.FPS == 30 || DesiredVideoFormat.FPS == 60;
523 Объявляет — const FGoogleARCoreCameraConfig* MatchCameraConfig = nullptr;
524 Если (bHasDesiredVideoFormatResolution)
526   Если (bHasValidDesiredVideoFormatFPS)
528     Перебор — for (const FGoogleARCoreCameraConfig& CameraConfig : SupportedCameraConfigs)
530       Если (CameraConfig.CameraTextureResolution.X == DesiredVideoFormat.Width && CameraConfig.CameraTextureResolution.Y == DesiredVideoFormat.Height && CameraConfig.GetMaxFPS() == DesiredVideoFormat.FPS)
534         Записывает в MatchCameraConfig значение &CameraConfig
535         Выходит из ближайшего цикла или switch — break;
539     Если (MatchCameraConfig)
541       Вызывает SetARCameraConfig(*MatchCameraConfig)
542       Вызывает UE_LOGF(LogGoogleARCore, Log, "Found and applied camera config matching video format (%d x %d, %d FPS): %ls", DesiredVideoFormat.Width, DesiredVideoFormat.Height, DesiredVideoFormat.FPS, *MatchCameraConfig->ToLogString())
545     Иначе
547       Вызывает UE_LOGF(LogGoogleARCore, Warning, "Couldn't find any camera config matching desired video format (%d x %d, %d FPS)", DesiredVideoFormat.Width, DesiredVideoFormat.Height, DesiredVideoFormat.FPS)
551   Иначе
553     Вызывает UE_LOGF(LogGoogleARCore, Warning, "ARCore camera only supports 30/60 FPS.  Default format will be used.  Check your ARSessionConfig.")
556 Иначе
558   Вызывает UE_LOGF(LogGoogleARCore, Log, "DesiredVideoFormat width,height = %i,%i default format will be used.", DesiredVideoFormat.Width > 0, DesiredVideoFormat.Height)
563 Объявляет — const bool bUseFrontCamera = CameraFacing == EGoogleARCoreCameraFacing::Front;
564 Если (bUseFrontCamera && !MatchCameraConfig)
566   Если (SupportedCameraConfigs.Num() == 0)
568     Вызывает UE_LOGF(LogGoogleARCore, Error, "We want to use a front camera but did not find any front camera configs.  This device may not have a front camera.  The session may use the back camera or session create may fail.")
570   Иначе
572     Записывает в MatchCameraConfig значение &(SupportedCameraConfigs[0])
573     Вызывает SetARCameraConfig(*MatchCameraConfig)
574     Вызывает UE_LOGF(LogGoogleARCore, Log, "Found and applied a front camera config (%d x %d, %d FPS): %ls", DesiredVideoFormat.Width, DesiredVideoFormat.Height, DesiredVideoFormat.FPS, *MatchCameraConfig->ToLogString())
581 Вызывает UE_LOGF(LogGoogleARCore, Log, "FGoogleARCoreDevice::StartSession() Configuring session...")
582 Объявляет — EGoogleARCoreAPIStatus Status = ARCoreSession->ConfigSession(*RequestedConfig);
584 Если (Status != EGoogleARCoreAPIStatus::AR_SUCCESS)
586   Вызывает UE_LOGF(LogGoogleARCore, Error, "ARCore Session start failed ConfigSession with error status %d", static_cast<int>(Status))
587   Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("ARCore Session start failed due to unsupported ARSessionConfig.")
588   Записывает в CurrentSessionStatus.Status значение EARSessionStatus::UnsupportedConfiguration
589   Завершает вызов без значения
593 Записывает в Status значение ARCoreSession->Resume()
596 Если (!PassthroughCameraTextures.Num())
598   Вызывает AllocatePassthroughCameraTextures()
601 Вызывает check(PassthroughCameraTextures.Num())
602 Объявляет — TArray<uint32> TextureIds;
603 Вызывает PassthroughCameraTextures.GetKeys(TextureIds)
604 Вызывает UE_LOGF(LogGoogleARCore, Display, "SetCameraTextureIds %i textures", TextureIds.Num())
605 Вызывает ARCoreSession->SetCameraTextureIds(TextureIds)
608 Если (Status != EGoogleARCoreAPIStatus::AR_SUCCESS)
610   Вызывает UE_LOGF(LogGoogleARCore, Error, "ARCore Session start failed Resume with error status %d", static_cast<int>(Status))
612   Если (Status == EGoogleARCoreAPIStatus::AR_ERROR_ILLEGAL_STATE)
614     Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("Failed to start ARCore Session due to illegal state: All camera images previously acquired must be released before resuming the session with a different camera configuration.")
615     Записывает в CurrentSessionStatus.Status значение EARSessionStatus::Other
617   Иначе
620     Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("Fatal error occurred when starting ARCore Session. Stopping and restarting ARCore Session may fix the issue.")
621     Записывает в CurrentSessionStatus.Status значение EARSessionStatus::FatalError
624   Завершает вызов без значения
627 Если (auto TrackingSystem = FGoogleARCoreXRTrackingSystem::GetInstance())
629   Объявляет — const bool bMatchFOV = RequestedConfig->ShouldRenderCameraOverlay();
630   Вызывает TrackingSystem->ConfigARCoreXRCamera(bMatchFOV, RequestedConfig->ShouldRenderCameraOverlay())
632 Иначе
634   Вызывает UE_LOGF(LogGoogleARCore, Error, "ERROR: GoogleARCoreXRTrackingSystem is not available.")
637 Вызывает ARCoreSession->GetARCameraConfig(SessionCameraConfig)
639 Записывает в bIsARCoreSessionRunning значение true
640 Записывает в CurrentSessionStatus.Status значение EARSessionStatus::Running
641 Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("ARCore Session is running.")
642 Вызывает UE_LOGF(LogGoogleARCore, Log, "ARCore session started successfully.")
644 Вызывает ARSystem->OnARSessionStarted.Broadcast()
```

<a id="sym-591254"></a>

## FGoogleARCoreDevice::SetARSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 647 · function

```
void FGoogleARCoreDevice::SetARSystem(TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> InARSystem)
```

AST · строки 647–651

```
649 Вызывает check(InARSystem.IsValid())
650 Записывает в ARSystem значение InARSystem
```

<a id="sym-591255"></a>

## FGoogleARCoreDevice::GetARSessionRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 653 · function

```
void * FGoogleARCoreDevice::GetARSessionRawPointer()
```

AST · строки 653–660

```
655 Ветка препроцессора — #if PLATFORM_ANDROID
656   Возвращает reinterpret_cast<void*>(ARCoreSession->GetHandle())
657   Ветка препроцессора — #else
658     Возвращает nullptr
```

<a id="sym-591256"></a>

## FGoogleARCoreDevice::GetGameThreadARFrameRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 662 · function

```
void * FGoogleARCoreDevice::GetGameThreadARFrameRawPointer()
```

AST · строки 662–669

```
664 Ветка препроцессора — #if PLATFORM_ANDROID
665   Возвращает reinterpret_cast<void*>(ARCoreSession->GetLatestFrameRawPointer())
666   Ветка препроцессора — #else
667     Возвращает nullptr
```

<a id="sym-591257"></a>

## FGoogleARCoreDevice::GetARSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 671 · function

```
TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> FGoogleARCoreDevice::GetARSystem()
```

AST · строки 671–674

```
673 Возвращает ARSystem
```

<a id="sym-591258"></a>

## FGoogleARCoreDevice::PauseARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 676 · function

```
void FGoogleARCoreDevice::PauseARCoreSession()
```

AST · строки 676–706

```
678 Вызывает UE_LOGF(LogGoogleARCore, Log, "Pausing ARCore session.")
679 Если (!bIsARCoreSessionRunning)
681   Если (bStartSessionRequested)
683     Записывает в bStartSessionRequested значение false
685   Иначе
687     Вызывает UE_LOGF(LogGoogleARCore, Log, "Could not stop ARCore tracking session because there is no running tracking session!")
689   Завершает вызов без значения
692 Объявляет — EGoogleARCoreAPIStatus Status = ARCoreSession->Pause();
694 Если (Status == EGoogleARCoreAPIStatus::AR_ERROR_FATAL)
696   Записывает в CurrentSessionStatus.Status значение EARSessionStatus::FatalError
697   Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("Fatal error occurred when starting ARCore Session. Stopping and restarting ARCore Session may fix the issue.")
699 Иначе
701   Записывает в CurrentSessionStatus.Status значение EARSessionStatus::NotStarted
702   Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("ARCore Session is paused.")
704 Записывает в bIsARCoreSessionRunning значение false
705 Вызывает UE_LOGF(LogGoogleARCore, Log, "ARCore session paused")
```

<a id="sym-591259"></a>

## FGoogleARCoreDevice::ResetARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 708 · function

```
void FGoogleARCoreDevice::ResetARCoreSession()
```

AST · строки 708–718

```
710 Вызывает ARCoreSession.Reset()
711 Записывает в CurrentSessionStatus.Status значение EARSessionStatus::NotStarted
712 Записывает в CurrentSessionStatus.AdditionalInfo значение TEXT("ARCore Session is uninitialized.")
714 Записывает в PassthroughCameraTextures значение {}
715 Записывает в PassthroughCameraTextureKeys значение {}
716 Записывает в LastCameraTextureId значение 0
717 Вызывает UE_LOGF(LogGoogleARCore, Log, "ARCore session reset")
```

<a id="sym-591260"></a>

## FGoogleARCoreDevice::AllocatePassthroughCameraTextures

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 720 · function

```
void FGoogleARCoreDevice::AllocatePassthroughCameraTextures()
```

AST · строки 720–749

```
722 Объявляет — FGoogleARCoreCameraConfig CameraConfig;
723 Вызывает GetARCameraConfig(CameraConfig)
725 Объявляет — TArray<UARCoreCameraTexture*> Textures;
726 Цикл — for (auto Index = 0; Index < NUM_CAMERA_TEXTURES; ++Index)
728   Если (auto Texture = UARTexture::CreateARTexture<UARCoreCameraTexture>(EARTextureType::CameraImage))
730     Записывает в Texture->Size значение { (float)CameraConfig.CameraTextureResolution.X, (float)CameraConfig.CameraTextureResolution.Y }
731     Вызывает Texture->UpdateResource()
732     Вызывает Textures.Add(Texture)
736 Вызывает FlushRenderingCommands()
738 Перебор — for (auto Texture : Textures)
740   Объявляет — auto TextureId = Texture->GetTextureId();
741   Вызывает check(TextureId)
742   Вызывает PassthroughCameraTextures.Add(TextureId, Texture)
743   Вызывает UE_LOGF(LogGoogleARCore, Log, "Created external camera texture of size (%.0f x %.0f) with texture Id (%d) and external texture Guid (%ls)", Texture->Size.X, Texture->Size.Y, TextureId, *Texture->ExternalTextureGuid.ToString())
748 Вызывает PassthroughCameraTextures.GetKeys(PassthroughCameraTextureKeys)
```

<a id="sym-591261"></a>

## FGoogleARCoreDevice::GetPassthroughCameraProjectionMatrix

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 751 · function

```
FMatrix FGoogleARCoreDevice::GetPassthroughCameraProjectionMatrix(FIntPoint ViewRectSize) const
```

AST · строки 751–758

```
753 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
755   Возвращает FMatrix::Identity
757 Возвращает ARCoreSession->GetLatestFrame()->GetProjectionMatrix()
```

<a id="sym-591262"></a>

## FGoogleARCoreDevice::GetPassthroughCameraImageUVs

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 760 · function

```
void FGoogleARCoreDevice::GetPassthroughCameraImageUVs(const TArray<float> & InUvs,TArray<float> & OutUVs) const
```

AST · строки 760–767

```
762 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
764   Завершает вызов без значения
766 Вызывает ARCoreSession->GetLatestFrame()->TransformDisplayUvCoords(InUvs, OutUVs)
```

<a id="sym-591263"></a>

## FGoogleARCoreDevice::GetPassthroughCameraTimestamp

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 769 · function

```
int64 FGoogleARCoreDevice::GetPassthroughCameraTimestamp() const
```

AST · строки 769–776

```
771 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
773   Возвращает 0
775 Возвращает ARCoreSession->GetLatestFrame()->GetCameraTimestamp()
```

<a id="sym-591264"></a>

## FGoogleARCoreDevice::GetTrackingState

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 778 · function

```
EGoogleARCoreTrackingState FGoogleARCoreDevice::GetTrackingState() const
```

AST · строки 778–790

```
780 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
782   Возвращает EGoogleARCoreTrackingState::StoppedTracking
784 Иначе
784   Если (!bIsARCoreSessionRunning)
786     Возвращает EGoogleARCoreTrackingState::NotTracking
789 Возвращает ARCoreSession->GetLatestFrame()->GetCameraTrackingState()
```

<a id="sym-591265"></a>

## FGoogleARCoreDevice::GetTrackingFailureReason

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 792 · function

```
EGoogleARCoreTrackingFailureReason FGoogleARCoreDevice::GetTrackingFailureReason() const
```

AST · строки 792–800

```
794 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
796   Возвращает EGoogleARCoreTrackingFailureReason::None
799 Возвращает ARCoreSession->GetLatestFrame()->GetCameraTrackingFailureReason()
```

<a id="sym-591266"></a>

## FGoogleARCoreDevice::GetLatestPose

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 802 · function

```
FTransform FGoogleARCoreDevice::GetLatestPose() const
```

AST · строки 802–809

```
804 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
806   Возвращает FTransform::Identity
808 Возвращает ARCoreSession->GetLatestFrame()->GetCameraPose()
```

<a id="sym-591267"></a>

## FGoogleARCoreDevice::GetLatestPointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 811 · function

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::GetLatestPointCloud(UGoogleARCorePointCloud * & OutLatestPointCloud) const
```

AST · строки 811–819

```
813 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
815   Возвращает EGoogleARCoreFunctionStatus::NotAvailable
818 Возвращает ToARCoreFunctionStatus(ARCoreSession->GetLatestFrame()->GetPointCloud(OutLatestPointCloud))
```

<a id="sym-591268"></a>

## FGoogleARCoreDevice::AcquireLatestPointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 821 · function

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::AcquireLatestPointCloud(UGoogleARCorePointCloud * & OutLatestPointCloud) const
```

AST · строки 821–829

```
823 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
825   Возвращает EGoogleARCoreFunctionStatus::NotAvailable
828 Возвращает ToARCoreFunctionStatus(ARCoreSession->GetLatestFrame()->AcquirePointCloud(OutLatestPointCloud))
```

<a id="sym-591269"></a>

## FGoogleARCoreDevice::AcquireCameraImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 831 · function

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::AcquireCameraImage(UGoogleARCoreCameraImage * & OutLatestCameraImage)
```

AST · строки 831–839

```
833 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
835   Возвращает EGoogleARCoreFunctionStatus::NotAvailable
838 Возвращает ToARCoreFunctionStatus(ARCoreSession->GetLatestFrame()->AcquireCameraImage(OutLatestCameraImage))
```

<a id="sym-591270"></a>

## FGoogleARCoreDevice::TransformARCoordinates2D

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 841 · function

```
void FGoogleARCoreDevice::TransformARCoordinates2D(EGoogleARCoreCoordinates2DType InputCoordinatesType,const TArray<FVector2D> & InputCoordinates,EGoogleARCoreCoordinates2DType OutputCoordinatesType,TArray<FVector2D> & OutputCoordinates) const
```

AST · строки 841–850

```
843 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
845   Вызывает UE_LOGF(LogGoogleARCore, Log, "Failed to transform ARCoordinate2D due to thers is no valid ARCore session.")
846   Завершает вызов без значения
849 Возвращает ARCoreSession->GetLatestFrame()->TransformARCoordinates2D(InputCoordinatesType, InputCoordinates, OutputCoordinatesType, OutputCoordinates)
```

<a id="sym-591271"></a>

## FGoogleARCoreDevice::GetLatestLightEstimate

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 852 · function

```
FGoogleARCoreLightEstimate FGoogleARCoreDevice::GetLatestLightEstimate() const
```

AST · строки 852–860

```
854 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
856   Возвращает FGoogleARCoreLightEstimate()
859 Возвращает ARCoreSession->GetLatestFrame()->GetLightEstimate()
```

<a id="sym-591272"></a>

## FGoogleARCoreDevice::ARLineTrace

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 862 · function

```
void FGoogleARCoreDevice::ARLineTrace(const FVector2D & ScreenPosition,EGoogleARCoreLineTraceChannel TraceChannels,TArray<FARTraceResult> & OutHitResults)
```

AST · строки 862–870

```
864 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
866   Завершает вызов без значения
868 Вызывает OutHitResults.Empty()
869 Вызывает ARCoreSession->GetLatestFrame()->ARLineTrace(ScreenPosition, TraceChannels, OutHitResults)
```

<a id="sym-591273"></a>

## FGoogleARCoreDevice::ARLineTrace

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 872 · function

```
void FGoogleARCoreDevice::ARLineTrace(const FVector & Start,const FVector & End,EGoogleARCoreLineTraceChannel TraceChannels,TArray<FARTraceResult> & OutHitResults)
```

AST · строки 872–880

```
874 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
876   Завершает вызов без значения
878 Вызывает OutHitResults.Empty()
879 Вызывает ARCoreSession->GetLatestFrame()->ARLineTrace(Start, End, TraceChannels, OutHitResults)
```

<a id="sym-591274"></a>

## FGoogleARCoreDevice::CreateARPin

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 882 · function

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::CreateARPin(const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry,USceneComponent * ComponentToPin,const FName DebugName,UARPin * & OutARAnchorObject)
```

AST · строки 882–895

```
884 Если (!bIsARCoreSessionRunning)
886   Возвращает EGoogleARCoreFunctionStatus::SessionPaused
889 Объявляет — const FTransform& TrackingToAlignedTracking = ARSystem->GetAlignmentTransform();
890 Объявляет — const FTransform PinToTrackingTransform = PinToWorldTransform.GetRelativeTransform(ARSystem->GetXRTrackingSystem()->GetTrackingToWorldTransform()).GetRelativeTransform(TrackingToAlignedTracking);
892 Объявляет — EGoogleARCoreFunctionStatus Status = ToARCoreFunctionStatus(ARCoreSession->CreateARAnchor(PinToTrackingTransform, TrackedGeometry, ComponentToPin, DebugName, OutARAnchorObject));
894 Возвращает Status
```

<a id="sym-591275"></a>

## FGoogleARCoreDevice::TryGetOrCreatePinForNativeResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 897 · function

```
bool FGoogleARCoreDevice::TryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InPinName,UARPin * & OutPin)
```

AST · строки 897–906

```
899 Записывает в OutPin значение nullptr
900 Если (!bIsARCoreSessionRunning)
902   Возвращает false
905 Возвращает ARCoreSession->TryGetOrCreatePinForNativeResource(InNativeResource, InPinName, OutPin)
```

<a id="sym-591276"></a>

## FGoogleARCoreDevice::RemoveARPin

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 908 · function

```
void FGoogleARCoreDevice::RemoveARPin(UARPin * ARAnchorObject)
```

AST · строки 908–916

```
910 Если (!ARCoreSession.IsValid())
912   Завершает вызов без значения
915 Вызывает ARCoreSession->DetachAnchor(ARAnchorObject)
```

<a id="sym-591277"></a>

## FGoogleARCoreDevice::GetAllARPins

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 918 · function

```
void FGoogleARCoreDevice::GetAllARPins(TArray<UARPin * > & ARCoreAnchorList)
```

AST · строки 918–925

```
920 Если (!ARCoreSession.IsValid())
922   Завершает вызов без значения
924 Вызывает ARCoreSession->GetAllAnchors(ARCoreAnchorList)
```

<a id="sym-591278"></a>

## FGoogleARCoreDevice::GetUpdatedARPins

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 927 · function

```
void FGoogleARCoreDevice::GetUpdatedARPins(TArray<UARPin * > & ARCoreAnchorList)
```

AST · строки 927–934

```
929 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
931   Завершает вызов без значения
933 Вызывает ARCoreSession->GetLatestFrame()->GetUpdatedAnchors(ARCoreAnchorList)
```

<a id="sym-591279"></a>

## FGoogleARCoreDevice::OnApplicationCreated

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 937 · function

```
void FGoogleARCoreDevice::OnApplicationCreated()
```

AST · строки 937–939

```
938 Пустое тело функции.
```

<a id="sym-591280"></a>

## FGoogleARCoreDevice::OnApplicationDestroyed

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 941 · function

```
void FGoogleARCoreDevice::OnApplicationDestroyed()
```

AST · строки 941–943

```
942 Пустое тело функции.
```

<a id="sym-591281"></a>

## FGoogleARCoreDevice::OnApplicationPause

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 945 · function

```
void FGoogleARCoreDevice::OnApplicationPause()
```

AST · строки 945–953

```
947 Вызывает UE_LOGF(LogGoogleARCore, Log, "OnPause Called: %d", bIsARCoreSessionRunning)
948 Записывает в bShouldSessionRestart значение bIsARCoreSessionRunning
949 Если (bIsARCoreSessionRunning)
951   Вызывает PauseARCoreSession()
```

<a id="sym-591282"></a>

## FGoogleARCoreDevice::OnApplicationResume

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 955 · function

```
void FGoogleARCoreDevice::OnApplicationResume()
```

AST · строки 955–964

```
957 Вызывает UE_LOGF(LogGoogleARCore, Log, "OnResume Called: %d", bShouldSessionRestart)
959 Если (bShouldSessionRestart)
961   Записывает в bShouldSessionRestart значение false
962   Вызывает StartSession()
```

<a id="sym-591283"></a>

## FGoogleARCoreDevice::OnApplicationStop

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 966 · function

```
void FGoogleARCoreDevice::OnApplicationStop()
```

AST · строки 966–968

```
967 Пустое тело функции.
```

<a id="sym-591284"></a>

## FGoogleARCoreDevice::OnApplicationStart

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 970 · function

```
void FGoogleARCoreDevice::OnApplicationStart()
```

AST · строки 970–972

```
971 Пустое тело функции.
```

<a id="sym-591285"></a>

## FGoogleARCoreDevice::OnDisplayOrientationChanged

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 975 · function

```
void FGoogleARCoreDevice::OnDisplayOrientationChanged()
```

AST · строки 975–979

```
977 Вызывает FGoogleARCoreAndroidHelper::UpdateDisplayRotation()
978 Записывает в bDisplayOrientationChanged значение true
```

<a id="sym-591286"></a>

## FGoogleARCoreDevice::AccessSessionConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 981 · function

```
UARSessionConfig * FGoogleARCoreDevice::AccessSessionConfig() const
```

AST · строки 981–986

```
983 Возвращает (ARSystem.IsValid()) ? &ARSystem->AccessSessionConfig() : nullptr
```

<a id="sym-591287"></a>

## FGoogleARCoreDevice::GetCameraImageIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 989 · function

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::GetCameraImageIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics)
```

AST · строки 989–997

```
991 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
993   Возвращает EGoogleARCoreFunctionStatus::NotAvailable
996 Возвращает ToARCoreFunctionStatus(ARCoreSession->GetLatestFrame()->GetCameraImageIntrinsics(OutCameraIntrinsics))
```

<a id="sym-591288"></a>

## FGoogleARCoreDevice::GetCameraTextureIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 999 · function

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::GetCameraTextureIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics)
```

AST · строки 999–1007

```
1001 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
1003   Возвращает EGoogleARCoreFunctionStatus::NotAvailable
1006 Возвращает ToARCoreFunctionStatus(ARCoreSession->GetLatestFrame()->GetCameraTextureIntrinsics(OutCameraIntrinsics))
```

<a id="sym-591289"></a>

## FGoogleARCoreDevice::GetLastCameraTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 1009 · function

```
UARTexture * FGoogleARCoreDevice::GetLastCameraTexture() const
```

AST · строки 1009–1017

```
1011 Если (auto Record = PassthroughCameraTextures.Find(LastCameraTextureId))
1013   Возвращает *Record
1016 Возвращает nullptr
```

<a id="sym-591290"></a>

## FGoogleARCoreDevice::GetDepthTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 1019 · function

```
UARTexture * FGoogleARCoreDevice::GetDepthTexture() const
```

AST · строки 1019–1022

```
1021 Возвращает DepthTexture
```

<a id="sym-591291"></a>

## FGoogleARCoreDevice::GetLastCameraYCbCrConversionQuery

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 1024 · function

```
IYCbCrConversionQuery * FGoogleARCoreDevice::GetLastCameraYCbCrConversionQuery() const
```

AST · строки 1024–1032

```
1026 Если (auto Record = PassthroughCameraTextures.Find(LastCameraTextureId))
1028   Возвращает *Record
1031 Возвращает nullptr
```

<a id="sym-591292"></a>

## FGoogleARCoreDevice::FInternalGCObject::AddReferencedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.cpp, строка 1034 · function

```
void FGoogleARCoreDevice::FInternalGCObject::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 1034–1039

```
1036 Вызывает Collector.AddReferencedObject(ARCoreDevice->DepthTexture)
1037 Вызывает Collector.AddReferencedObject(ARCoreDevice->PermissionHandler)
1038 Вызывает Collector.AddReferencedObjects(ARCoreDevice->PassthroughCameraTextures)
```

<a id="sym-591293"></a>

## FGoogleARCoreDevice::GetInstance

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 33 · prototype

```
FGoogleARCoreDevice * FGoogleARCoreDevice::GetInstance()
```

[Разбор связанной реализации](symbols-0592.md#sym-591230)

<a id="sym-591294"></a>

## FGoogleARCoreDevice::FGoogleARCoreDevice

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 35 · prototype

```
FGoogleARCoreDevice::FGoogleARCoreDevice()
```

[Разбор связанной реализации](symbols-0592.md#sym-591231)

<a id="sym-591295"></a>

## FGoogleARCoreDevice::CheckARCoreAPKAvailability

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 37 · prototype

```
EGoogleARCoreAvailability FGoogleARCoreDevice::CheckARCoreAPKAvailability()
```

[Разбор связанной реализации](symbols-0592.md#sym-591232)

<a id="sym-591296"></a>

## FGoogleARCoreDevice::RequestInstall

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 39 · prototype

```
EGoogleARCoreAPIStatus FGoogleARCoreDevice::RequestInstall(bool bUserRequestedInstall,EGoogleARCoreInstallStatus & OutInstallStatus)
```

[Разбор связанной реализации](symbols-0592.md#sym-591233)

<a id="sym-591297"></a>

## FGoogleARCoreDevice::GetIsTrackingTypeSupported

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 41 · prototype

```
bool FGoogleARCoreDevice::GetIsTrackingTypeSupported(EARSessionType SessionType)
```

[Разбор связанной реализации](symbols-0592.md#sym-591234)

<a id="sym-591298"></a>

## FGoogleARCoreDevice::GetIsARCoreSessionRunning

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 43 · prototype

```
bool FGoogleARCoreDevice::GetIsARCoreSessionRunning()
```

[Разбор связанной реализации](symbols-0592.md#sym-591237)

<a id="sym-591299"></a>

## FGoogleARCoreDevice::GetSessionStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 45 · prototype

```
FARSessionStatus FGoogleARCoreDevice::GetSessionStatus()
```

[Разбор связанной реализации](symbols-0592.md#sym-591238)

<a id="sym-591300"></a>

## FGoogleARCoreDevice::GetWorldToMetersScale

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 48 · prototype

```
float FGoogleARCoreDevice::GetWorldToMetersScale()
```

[Разбор связанной реализации](symbols-0592.md#sym-591239)

Комментарий исходника

```
Get Unreal Units per meter, based off of the current map's VR World to Meters setting.
```

<a id="sym-591301"></a>

## FGoogleARCoreDevice::StartARCoreSessionRequest

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 51 · prototype

```
void FGoogleARCoreDevice::StartARCoreSessionRequest(UARSessionConfig * SessionConfig)
```

[Разбор связанной реализации](symbols-0592.md#sym-591240)

Комментарий исходника

```
Start ARSession with custom session config.
```

<a id="sym-591302"></a>

## FGoogleARCoreDevice::SetARCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 53 · prototype

```
bool FGoogleARCoreDevice::SetARCameraConfig(FGoogleARCoreCameraConfig CameraConfig)
```

[Разбор связанной реализации](symbols-0592.md#sym-591241)

<a id="sym-591303"></a>

## FGoogleARCoreDevice::GetARCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 55 · prototype

```
bool FGoogleARCoreDevice::GetARCameraConfig(FGoogleARCoreCameraConfig & OutCurrentCameraConfig)
```

[Разбор связанной реализации](symbols-0592.md#sym-591242)

<a id="sym-591304"></a>

## FGoogleARCoreDevice::GetIsFrontCameraSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 57 · prototype

```
bool FGoogleARCoreDevice::GetIsFrontCameraSession()
```

[Разбор связанной реализации](symbols-0592.md#sym-591243)

<a id="sym-591305"></a>

## FGoogleARCoreDevice::GetShouldInvertCulling

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 59 · prototype

```
bool FGoogleARCoreDevice::GetShouldInvertCulling()
```

[Разбор связанной реализации](symbols-0592.md#sym-591244)

<a id="sym-591306"></a>

## FGoogleARCoreDevice::AddRuntimeAugmentedImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 63 · prototype

```
int FGoogleARCoreDevice::AddRuntimeAugmentedImage(UGoogleARCoreAugmentedImageDatabase * TargetImageDatabase,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString ImageName,float ImageWidthInMeter)
```

[Разбор связанной реализации](symbols-0592.md#sym-591245)

Комментарий исходника

```
Add image to TargetImageDatabase and return the image index.
Return -1 if the image cannot be processed.
```

<a id="sym-591307"></a>

## FGoogleARCoreDevice::AddRuntimeCandidateImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 66 · prototype

```
bool FGoogleARCoreDevice::AddRuntimeCandidateImage(UARSessionConfig * SessionConfig,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString FriendlyName,float PhysicalWidth)
```

[Разбор связанной реализации](symbols-0592.md#sym-591246)

<a id="sym-591308"></a>

## FGoogleARCoreDevice::GetStartSessionRequestFinished

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 69 · prototype

```
bool FGoogleARCoreDevice::GetStartSessionRequestFinished()
```

[Разбор связанной реализации](symbols-0592.md#sym-591247)

<a id="sym-591309"></a>

## FGoogleARCoreDevice::PauseARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 71 · prototype

```
void FGoogleARCoreDevice::PauseARCoreSession()
```

[Разбор связанной реализации](symbols-0592.md#sym-591258)

<a id="sym-591310"></a>

## FGoogleARCoreDevice::ResetARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 73 · prototype

```
void FGoogleARCoreDevice::ResetARCoreSession()
```

[Разбор связанной реализации](symbols-0592.md#sym-591259)

<a id="sym-591311"></a>

## FGoogleARCoreDevice::AllocatePassthroughCameraTextures

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 75 · prototype

```
void FGoogleARCoreDevice::AllocatePassthroughCameraTextures()
```

[Разбор связанной реализации](symbols-0592.md#sym-591260)

<a id="sym-591312"></a>

## FGoogleARCoreDevice::GetPassthroughCameraProjectionMatrix

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 78 · prototype

```
FMatrix FGoogleARCoreDevice::GetPassthroughCameraProjectionMatrix(FIntPoint ViewRectSize) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591261)

Комментарий исходника

```
Passthrough Camera
```

<a id="sym-591313"></a>

## FGoogleARCoreDevice::GetPassthroughCameraImageUVs

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 79 · prototype

```
void FGoogleARCoreDevice::GetPassthroughCameraImageUVs(const TArray<float> & InUvs,TArray<float> & OutUVs) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591262)

<a id="sym-591314"></a>

## FGoogleARCoreDevice::GetPassthroughCameraTimestamp

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 80 · prototype

```
int64 FGoogleARCoreDevice::GetPassthroughCameraTimestamp() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591263)

<a id="sym-591315"></a>

## FGoogleARCoreDevice::UpdateGameFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 83 · prototype

```
void FGoogleARCoreDevice::UpdateGameFrame(UWorld * World)
```

[Разбор связанной реализации](symbols-0592.md#sym-591248)

Комментарий исходника

```
Frame
```

<a id="sym-591316"></a>

## FGoogleARCoreDevice::GetTrackingState

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 84 · prototype

```
EGoogleARCoreTrackingState FGoogleARCoreDevice::GetTrackingState() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591264)

<a id="sym-591317"></a>

## FGoogleARCoreDevice::GetTrackingFailureReason

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 85 · prototype

```
EGoogleARCoreTrackingFailureReason FGoogleARCoreDevice::GetTrackingFailureReason() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591265)

<a id="sym-591318"></a>

## FGoogleARCoreDevice::GetLatestPose

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 86 · prototype

```
FTransform FGoogleARCoreDevice::GetLatestPose() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591266)

<a id="sym-591319"></a>

## FGoogleARCoreDevice::GetLatestLightEstimate

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 87 · prototype

```
FGoogleARCoreLightEstimate FGoogleARCoreDevice::GetLatestLightEstimate() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591271)

<a id="sym-591320"></a>

## FGoogleARCoreDevice::GetLatestPointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 88 · prototype

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::GetLatestPointCloud(UGoogleARCorePointCloud * & OutLatestPointCloud) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591267)

<a id="sym-591321"></a>

## FGoogleARCoreDevice::AcquireLatestPointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 89 · prototype

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::AcquireLatestPointCloud(UGoogleARCorePointCloud * & OutLatestPointCloud) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591268)

<a id="sym-591322"></a>

## FGoogleARCoreDevice::AcquireCameraImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 90 · prototype

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::AcquireCameraImage(UGoogleARCoreCameraImage * & OutLatestCameraImage)
```

[Разбор связанной реализации](symbols-0592.md#sym-591269)

<a id="sym-591323"></a>

## FGoogleARCoreDevice::TransformARCoordinates2D

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 92 · prototype

```
void FGoogleARCoreDevice::TransformARCoordinates2D(EGoogleARCoreCoordinates2DType InputCoordinatesType,const TArray<FVector2D> & InputCoordinates,EGoogleARCoreCoordinates2DType OutputCoordinatesType,TArray<FVector2D> & OutputCoordinates) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591270)

<a id="sym-591324"></a>

## FGoogleARCoreDevice::ARLineTrace

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 96 · prototype

```
void FGoogleARCoreDevice::ARLineTrace(const FVector2D & ScreenPosition,EGoogleARCoreLineTraceChannel TraceChannels,TArray<FARTraceResult> & OutHitResults)
```

[Разбор связанной реализации](symbols-0592.md#sym-591272)

Комментарий исходника

```
Hit test
```

<a id="sym-591325"></a>

## FGoogleARCoreDevice::ARLineTrace

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 97 · prototype

```
void FGoogleARCoreDevice::ARLineTrace(const FVector & Start,const FVector & End,EGoogleARCoreLineTraceChannel TraceChannels,TArray<FARTraceResult> & OutHitResults)
```

[Разбор связанной реализации](symbols-0592.md#sym-591273)

<a id="sym-591326"></a>

## FGoogleARCoreDevice::CreateARPin

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 100 · prototype

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::CreateARPin(const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry,USceneComponent * ComponentToPin,const FName DebugName,UARPin * & OutARAnchorObject)
```

[Разбор связанной реализации](symbols-0592.md#sym-591274)

Комментарий исходника

```
Anchor, Planes
```

<a id="sym-591327"></a>

## FGoogleARCoreDevice::TryGetOrCreatePinForNativeResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 101 · prototype

```
bool FGoogleARCoreDevice::TryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InPinName,UARPin * & OutPin)
```

[Разбор связанной реализации](symbols-0592.md#sym-591275)

<a id="sym-591328"></a>

## FGoogleARCoreDevice::RemoveARPin

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 102 · prototype

```
void FGoogleARCoreDevice::RemoveARPin(UARPin * ARAnchorObject)
```

[Разбор связанной реализации](symbols-0592.md#sym-591276)

<a id="sym-591329"></a>

## FGoogleARCoreDevice::GetAllARPins

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 104 · prototype

```
void FGoogleARCoreDevice::GetAllARPins(TArray<UARPin * > & ARCoreAnchorList)
```

[Разбор связанной реализации](symbols-0592.md#sym-591277)

<a id="sym-591330"></a>

## FGoogleARCoreDevice::GetUpdatedARPins

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 105 · prototype

```
void FGoogleARCoreDevice::GetUpdatedARPins(TArray<UARPin * > & ARCoreAnchorList)
```

[Разбор связанной реализации](symbols-0592.md#sym-591278)

<a id="sym-591331"></a>

## FGoogleARCoreDevice::GetUpdatedTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 108 · function

```
void FGoogleARCoreDevice::GetUpdatedTrackables(TArray<T * > & OutARCoreTrackableList)
```

AST · строки 108–115

```
110 Если (!ARCoreSession.IsValid() || ARCoreSession->GetLatestFrame() == nullptr)
112   Завершает вызов без значения
114 Вызывает ARCoreSession->GetLatestFrame()->GetUpdatedTrackables<T>(OutARCoreTrackableList)
```

<a id="sym-591332"></a>

## FGoogleARCoreDevice::GetAllTrackables

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 118 · function

```
void FGoogleARCoreDevice::GetAllTrackables(TArray<T * > & OutARCoreTrackableList)
```

AST · строки 118–125

```
120 Если (!ARCoreSession.IsValid())
122   Завершает вызов без значения
124 Вызывает ARCoreSession->GetAllTrackables<T>(OutARCoreTrackableList)
```

<a id="sym-591333"></a>

## FGoogleARCoreDevice::GetCameraImageIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 128 · prototype

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::GetCameraImageIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics)
```

[Разбор связанной реализации](symbols-0592.md#sym-591287)

Комментарий исходника

```
Camera Intrinsics
```

<a id="sym-591334"></a>

## FGoogleARCoreDevice::GetCameraTextureIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 129 · prototype

```
EGoogleARCoreFunctionStatus FGoogleARCoreDevice::GetCameraTextureIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics)
```

[Разбор связанной реализации](symbols-0592.md#sym-591288)

<a id="sym-591335"></a>

## FGoogleARCoreDevice::RunOnGameThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 131 · function

```
void FGoogleARCoreDevice::RunOnGameThread(TFunction<void ()> Func)
```

Передаёт управление RunOnGameThreadQueue.Enqueue с аргументами Func. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает RunOnGameThreadQueue.Enqueue(Func)
```

<a id="sym-591336"></a>

## FGoogleARCoreDevice::GetRequiredRuntimePermissionsForConfiguration

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 136 · function

```
void FGoogleARCoreDevice::GetRequiredRuntimePermissionsForConfiguration(const UARSessionConfig & Config,TArray<FString> & RuntimePermissions)
```

AST · строки 136–141

```
138 Вызывает RuntimePermissions.Reset()
140 Вызывает RuntimePermissions.Add("android.permission.CAMERA")
```

<a id="sym-591337"></a>

## FGoogleARCoreDevice::HandleRuntimePermissionsGranted

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 142 · prototype

```
void FGoogleARCoreDevice::HandleRuntimePermissionsGranted(const TArray<FString> & Permissions,const TArray<bool> & Granted)
```

[Разбор связанной реализации](symbols-0592.md#sym-591250)

<a id="sym-591338"></a>

## FGoogleARCoreDevice::StartSessionWithRequestedConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 145 · prototype

```
void FGoogleARCoreDevice::StartSessionWithRequestedConfig()
```

[Разбор связанной реализации](symbols-0592.md#sym-591251)

Комментарий исходника

```
Function that is used to call from the Android UI thread:
```

<a id="sym-591339"></a>

## FGoogleARCoreDevice::GetARSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 147 · prototype

```
TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> FGoogleARCoreDevice::GetARSystem()
```

[Разбор связанной реализации](symbols-0592.md#sym-591257)

<a id="sym-591340"></a>

## FGoogleARCoreDevice::SetARSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 148 · prototype

```
void FGoogleARCoreDevice::SetARSystem(TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> InARSystem)
```

[Разбор связанной реализации](symbols-0592.md#sym-591254)

<a id="sym-591341"></a>

## FGoogleARCoreDevice::GetARSessionRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 150 · prototype

```
void * FGoogleARCoreDevice::GetARSessionRawPointer()
```

[Разбор связанной реализации](symbols-0592.md#sym-591255)

<a id="sym-591342"></a>

## FGoogleARCoreDevice::GetGameThreadARFrameRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 151 · prototype

```
void * FGoogleARCoreDevice::GetGameThreadARFrameRawPointer()
```

[Разбор связанной реализации](symbols-0592.md#sym-591256)

<a id="sym-591343"></a>

## FGoogleARCoreDevice::GetLastCameraTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 153 · prototype

```
UARTexture * FGoogleARCoreDevice::GetLastCameraTexture() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591289)

<a id="sym-591344"></a>

## FGoogleARCoreDevice::GetDepthTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 154 · prototype

```
UARTexture * FGoogleARCoreDevice::GetDepthTexture() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591290)

<a id="sym-591345"></a>

## FGoogleARCoreDevice::GetLastCameraYCbCrConversionQuery

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 156 · prototype

```
IYCbCrConversionQuery * FGoogleARCoreDevice::GetLastCameraYCbCrConversionQuery() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591291)

<a id="sym-591346"></a>

## FGoogleARCoreDevice::CheckAndRequrestPermission

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 158 · prototype

```
EARCorePermissionStatus FGoogleARCoreDevice::CheckAndRequrestPermission(const UARSessionConfig & ConfigurationData)
```

[Разбор связанной реализации](symbols-0592.md#sym-591249)

<a id="sym-591347"></a>

## FGoogleARCoreDevice::OnApplicationCreated

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 162 · prototype

```
void FGoogleARCoreDevice::OnApplicationCreated()
```

[Разбор связанной реализации](symbols-0592.md#sym-591279)

Комментарий исходника

```
Android lifecycle events.
```

<a id="sym-591348"></a>

## FGoogleARCoreDevice::OnApplicationDestroyed

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 163 · prototype

```
void FGoogleARCoreDevice::OnApplicationDestroyed()
```

[Разбор связанной реализации](symbols-0592.md#sym-591280)

<a id="sym-591349"></a>

## FGoogleARCoreDevice::OnApplicationPause

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 164 · prototype

```
void FGoogleARCoreDevice::OnApplicationPause()
```

[Разбор связанной реализации](symbols-0592.md#sym-591281)

<a id="sym-591350"></a>

## FGoogleARCoreDevice::OnApplicationResume

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 165 · prototype

```
void FGoogleARCoreDevice::OnApplicationResume()
```

[Разбор связанной реализации](symbols-0592.md#sym-591282)

<a id="sym-591351"></a>

## FGoogleARCoreDevice::OnApplicationStart

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 166 · prototype

```
void FGoogleARCoreDevice::OnApplicationStart()
```

[Разбор связанной реализации](symbols-0592.md#sym-591284)

<a id="sym-591352"></a>

## FGoogleARCoreDevice::OnApplicationStop

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 167 · prototype

```
void FGoogleARCoreDevice::OnApplicationStop()
```

[Разбор связанной реализации](symbols-0592.md#sym-591283)

<a id="sym-591353"></a>

## FGoogleARCoreDevice::OnDisplayOrientationChanged

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 168 · prototype

```
void FGoogleARCoreDevice::OnDisplayOrientationChanged()
```

[Разбор связанной реализации](symbols-0592.md#sym-591285)

<a id="sym-591354"></a>

## FGoogleARCoreDevice::OnModuleLoaded

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 171 · prototype

```
void FGoogleARCoreDevice::OnModuleLoaded()
```

[Разбор связанной реализации](symbols-0592.md#sym-591235)

Комментарий исходника

```
Unreal plugin events.
```

<a id="sym-591355"></a>

## FGoogleARCoreDevice::OnModuleUnloaded

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 172 · prototype

```
void FGoogleARCoreDevice::OnModuleUnloaded()
```

[Разбор связанной реализации](symbols-0592.md#sym-591236)

<a id="sym-591356"></a>

## FGoogleARCoreDevice::CreateSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 174 · prototype

```
TSharedPtr<FGoogleARCoreSession> FGoogleARCoreDevice::CreateSession()
```

[Разбор связанной реализации](symbols-0592.md#sym-591252)

<a id="sym-591357"></a>

## FGoogleARCoreDevice::StartSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 175 · prototype

```
void FGoogleARCoreDevice::StartSession()
```

[Разбор связанной реализации](symbols-0592.md#sym-591253)

<a id="sym-591358"></a>

## FGoogleARCoreDevice::AccessSessionConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 180 · prototype

```
UARSessionConfig * FGoogleARCoreDevice::AccessSessionConfig() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591286)

<a id="sym-591359"></a>

## FGoogleARCoreDevice::FInternalGCObject::FInternalGCObject

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 223 · function

```
FGoogleARCoreDevice::FInternalGCObject::FInternalGCObject(FGoogleARCoreDevice * InARCoreDevice)
```

AST · строки 223–223

```
223 Инициализирует — : ARCoreDevice(InARCoreDevice)
223 Пустое тело функции.
```

<a id="sym-591360"></a>

## FGoogleARCoreDevice::FInternalGCObject::AddReferencedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 224 · prototype

```
void FGoogleARCoreDevice::FInternalGCObject::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0592.md#sym-591292)

<a id="sym-591361"></a>

## FGoogleARCoreDevice::FInternalGCObject::GetReferencerName

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreDevice.h, строка 225 · function

```
FString FGoogleARCoreDevice::FInternalGCObject::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FGoogleARCoreDevice::FInternalGCObject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает TEXT("FGoogleARCoreDevice::FInternalGCObject")
```

<a id="sym-591362"></a>

## UGoogleARCoreSessionFunctionLibrary::AddRuntimeCandidateImageFromRawbytes

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreFunctionLibrary.cpp, строка 14 · function

```
UARCandidateImage * UGoogleARCoreSessionFunctionLibrary::AddRuntimeCandidateImageFromRawbytes(UARSessionConfig * SessionConfig,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString FriendlyName,float PhysicalWidth,UTexture2D * CandidateTexture)
```

AST · строки 14–29

```
17 Если (auto TrackingSystem = FGoogleARCoreXRTrackingSystem::GetInstance())
19   Если (TrackingSystem->AddRuntimeGrayscaleImage(SessionConfig, ImageGrayscalePixels, ImageWidth, ImageHeight, FriendlyName, PhysicalWidth))
21     Объявляет — float PhysicalHeight = PhysicalWidth / ImageWidth * ImageHeight;
22     Объявляет — UARCandidateImage* NewCandidateImage = UARCandidateImage::CreateNewARCandidateImage(CandidateTexture, FriendlyName, PhysicalWidth, PhysicalHeight, EARCandidateImageOrientation::Landscape);
23     Вызывает SessionConfig->AddCandidateImage(NewCandidateImage)
24     Возвращает NewCandidateImage
28 Возвращает nullptr
```

<a id="sym-591363"></a>

## FGoogleARCoreMotionController::FGoogleARCoreMotionController

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.cpp, строка 9 · function

```
FGoogleARCoreMotionController::FGoogleARCoreMotionController()
```

AST · строки 9–13

```
10 Инициализирует — : ARCoreDeviceInstance(nullptr)
12 Записывает в ARCoreDeviceInstance значение FGoogleARCoreDevice::GetInstance()
```

<a id="sym-591364"></a>

## FGoogleARCoreMotionController::RegisterController

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.cpp, строка 15 · function

```
void FGoogleARCoreMotionController::RegisterController()
```

AST · строки 15–18

```
17 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-591365"></a>

## FGoogleARCoreMotionController::UnregisterController

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.cpp, строка 20 · function

```
void FGoogleARCoreMotionController::UnregisterController()
```

AST · строки 20–23

```
22 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-591366"></a>

## FGoogleARCoreMotionController::GetMotionControllerDeviceTypeName

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.cpp, строка 25 · function

```
FName FGoogleARCoreMotionController::GetMotionControllerDeviceTypeName() const
```

AST · строки 25–29

```
27 Объявляет — static const FName DeviceName(TEXT("ARcoreCameraMotionController"));
28 Возвращает DeviceName
```

<a id="sym-591367"></a>

## FGoogleARCoreMotionController::GetControllerOrientationAndPosition

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.cpp, строка 31 · function

```
bool FGoogleARCoreMotionController::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

AST · строки 31–49

```
33 Если (MotionSource != ARCoreMotionSourceId)
35   Возвращает false
39 Если (IsInGameThread() && ARCoreDeviceInstance->GetTrackingState() == EGoogleARCoreTrackingState::Tracking)
41   Объявляет — FTransform LatestPose = ARCoreDeviceInstance->GetLatestPose();
42   Записывает в OutOrientation значение FRotator(LatestPose.GetRotation())
43   Записывает в OutPosition значение LatestPose.GetTranslation()
45   Возвращает true
48 Возвращает false
```

<a id="sym-591368"></a>

## FGoogleARCoreMotionController::GetControllerTrackingStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.cpp, строка 51 · function

```
ETrackingStatus FGoogleARCoreMotionController::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

AST · строки 51–61

```
53 Если (MotionSource == ARCoreMotionSourceId && ARCoreDeviceInstance->GetTrackingState() == EGoogleARCoreTrackingState::Tracking)
55   Возвращает ETrackingStatus::Tracked
57 Иначе
59   Возвращает ETrackingStatus::NotTracked
```

<a id="sym-591369"></a>

## FGoogleARCoreMotionController::EnumerateSources

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.cpp, строка 63 · function

```
void FGoogleARCoreMotionController::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

Передаёт управление SourcesOut.Add с аргументами ARCoreMotionSourceId. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает SourcesOut.Add(ARCoreMotionSourceId)
```

<a id="sym-591370"></a>

## FGoogleARCoreMotionController::FGoogleARCoreMotionController

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 14 · prototype

```
FGoogleARCoreMotionController::FGoogleARCoreMotionController()
```

[Разбор связанной реализации](symbols-0592.md#sym-591363)

<a id="sym-591371"></a>

## FGoogleARCoreMotionController::RegisterController

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 16 · prototype

```
void FGoogleARCoreMotionController::RegisterController()
```

[Разбор связанной реализации](symbols-0592.md#sym-591364)

<a id="sym-591372"></a>

## FGoogleARCoreMotionController::UnregisterController

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 18 · prototype

```
void FGoogleARCoreMotionController::UnregisterController()
```

[Разбор связанной реализации](symbols-0592.md#sym-591365)

<a id="sym-591373"></a>

## FGoogleARCoreMotionController::GetMotionControllerDeviceTypeName

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 25 · prototype

```
FName FGoogleARCoreMotionController::GetMotionControllerDeviceTypeName() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591366)

Комментарий исходника

```
Returns the device type of the controller.

@return	Device type of the controller.
```

<a id="sym-591374"></a>

## FGoogleARCoreMotionController::GetControllerOrientationAndPosition

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 38 · prototype

```
bool FGoogleARCoreMotionController::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591367)

Комментарий исходника

```
Returns the calibration-space orientation of the requested controller's hand.

@param ControllerIndex	The Unreal controller (player) index of the controller set
@param MotionSource		Which source, within the motion controller to get the orientation and position for
@param OutOrientation	(out) If tracked, the orientation (in calibrated-space) of the controller in the specified hand
@param OutPosition		(out) If tracked, the position (in calibrated-space) of the controller in the specified hand
@param WorldToMetersScale The world scaling factor.

@return					True if the device requested is valid and tracked, false otherwise
```

<a id="sym-591375"></a>

## FGoogleARCoreMotionController::GetControllerOrientationAndPosition

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 40 · function

```
bool FGoogleARCoreMotionController::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

AST · строки 40–46

```
42 Записывает в OutbProvidedLinearVelocity значение false
43 Записывает в OutbProvidedAngularVelocity значение false
44 Записывает в OutbProvidedLinearAcceleration значение false
45 Возвращает GetControllerOrientationAndPosition(ControllerIndex, MotionSource, OutOrientation, OutPosition, WorldToMetersScale)
```

<a id="sym-591376"></a>

## FGoogleARCoreMotionController::GetControllerOrientationAndPositionForTime

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 48 · function

```
bool FGoogleARCoreMotionController::GetControllerOrientationAndPositionForTime(const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & OutTimeWasUsed,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

AST · строки 48–55

```
50 Записывает в OutTimeWasUsed значение false
51 Записывает в OutbProvidedLinearVelocity значение false
52 Записывает в OutbProvidedAngularVelocity значение false
53 Записывает в OutbProvidedLinearAcceleration значение false
54 Возвращает GetControllerOrientationAndPosition(ControllerIndex, MotionSource, OutOrientation, OutPosition, WorldToMetersScale)
```

<a id="sym-591377"></a>

## FGoogleARCoreMotionController::GetControllerTrackingStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 62 · prototype

```
ETrackingStatus FGoogleARCoreMotionController::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591368)

Комментарий исходника

```
Returns the tracking status (e.g. not tracked, intertial-only, fully tracked) of the specified controller

@return	Tracking status of the specified controller, or ETrackingStatus::NotTracked if the device is not found
```

<a id="sym-591378"></a>

## FGoogleARCoreMotionController::EnumerateSources

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 69 · prototype

```
void FGoogleARCoreMotionController::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591369)

Комментарий исходника

```
Called to request the motion sources that this IMotionController provides

@param Sources	A motion source enumerator object that IMotionControllers can add source names to
```

<a id="sym-591379"></a>

## FGoogleARCoreMotionController::GetCustomParameterValue

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 80 · function

```
float FGoogleARCoreMotionController::GetCustomParameterValue(const FName MotionSource,FName ParameterName,bool & bOutValueFound) const
```

AST · строки 80–80

```
80 Записывает в bOutValueFound значение false
80 Возвращает 0.f
```

<a id="sym-591380"></a>

## FGoogleARCoreMotionController::GetHandJointPosition

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreMotionController.h, строка 82 · function

```
bool FGoogleARCoreMotionController::GetHandJointPosition(const FName MotionSource,int jointIndex,FVector & OutPosition) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-591381"></a>

## UARCoreAndroidPermissionHandler::UARCoreAndroidPermissionHandler

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCorePermissionHandler.cpp, строка 8 · function

```
UARCoreAndroidPermissionHandler::UARCoreAndroidPermissionHandler(const FObjectInitializer & Init)
```

AST · строки 8–10

```
8 Инициализирует — : Super(Init)
9 Пустое тело функции.
```

<a id="sym-591382"></a>

## UARCoreAndroidPermissionHandler::CheckRuntimePermission

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCorePermissionHandler.cpp, строка 12 · function

```
bool UARCoreAndroidPermissionHandler::CheckRuntimePermission(const FString & RuntimePermission)
```

Возвращает результат UAndroidPermissionFunctionLibrary::CheckPermission с аргументами RuntimePermission. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает UAndroidPermissionFunctionLibrary::CheckPermission(RuntimePermission)
```

<a id="sym-591383"></a>

## UARCoreAndroidPermissionHandler::RequestRuntimePermissions

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCorePermissionHandler.cpp, строка 17 · function

```
void UARCoreAndroidPermissionHandler::RequestRuntimePermissions(const TArray<FString> & RuntimePermissions)
```

AST · строки 17–21

```
19 Вызывает UAndroidPermissionCallbackProxy::GetInstance()->OnPermissionsGrantedDynamicDelegate.AddDynamic(this, &UARCoreAndroidPermissionHandler::OnPermissionsGranted)
20 Вызывает UAndroidPermissionFunctionLibrary::AcquirePermissions(RuntimePermissions)
```

<a id="sym-591384"></a>

## UARCoreAndroidPermissionHandler::OnPermissionsGranted

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCorePermissionHandler.cpp, строка 23 · function

```
void UARCoreAndroidPermissionHandler::OnPermissionsGranted(const TArray<FString> & Permissions,const TArray<bool> & Granted)
```

AST · строки 23–27

```
25 Вызывает UAndroidPermissionCallbackProxy::GetInstance()->OnPermissionsGrantedDynamicDelegate.RemoveDynamic(this, &UARCoreAndroidPermissionHandler::OnPermissionsGranted)
26 Вызывает FGoogleARCoreDevice::GetInstance()->HandleRuntimePermissionsGranted(Permissions, Granted)
```

<a id="sym-591385"></a>

## UARCoreAndroidPermissionHandler::CheckRuntimePermission

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCorePermissionHandler.h, строка 17 · prototype

```
bool UARCoreAndroidPermissionHandler::CheckRuntimePermission(const FString & RuntimePermission)
```

[Разбор связанной реализации](symbols-0592.md#sym-591382)

<a id="sym-591386"></a>

## UARCoreAndroidPermissionHandler::RequestRuntimePermissions

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCorePermissionHandler.h, строка 19 · prototype

```
void UARCoreAndroidPermissionHandler::RequestRuntimePermissions(const TArray<FString> & RuntimePermissions)
```

[Разбор связанной реализации](symbols-0592.md#sym-591383)

<a id="sym-591387"></a>

## UARCoreAndroidPermissionHandler::OnPermissionsGranted

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCorePermissionHandler.h, строка 22 · prototype

```
void UARCoreAndroidPermissionHandler::OnPermissionsGranted(const TArray<FString> & Permissions,const TArray<bool> & Granted)
```

[Разбор связанной реализации](symbols-0592.md#sym-591384)

<a id="sym-591388"></a>

## ToARTrackingState

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.cpp, строка 12 · prototype

```
EARTrackingState ToARTrackingState(ArTrackingState State)
```

Комментарий исходника

```
Defined in GoogleARCoreAPI.cpp
```

<a id="sym-591389"></a>

## ARCorePoseToUnrealTransform

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.cpp, строка 13 · prototype

```
FTransform ARCorePoseToUnrealTransform(ArPose * ArPoseHandle,const ArSession * SessionHandle,float WorldToMeterScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-591390"></a>

## CheckIsSessionValid

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.cpp, строка 14 · prototype

```
bool CheckIsSessionValid(FString TypeName,const TWeakPtr<FGoogleARCoreSession> & SessionPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-591391"></a>

## FGoogleARCoreTrackableResource::GetTrackingState

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.cpp, строка 16 · function

```
EARTrackingState FGoogleARCoreTrackableResource::GetTrackingState()
```

AST · строки 16–26

```
18 Объявляет — EARTrackingState TrackingState = EARTrackingState::StoppedTracking;
19 Если (CheckIsSessionValid("ARCoreTrackable", Session))
21   Объявляет — ArTrackingState ARTrackingState = ArTrackingState::AR_TRACKING_STATE_STOPPED;
22   Вызывает ArTrackable_getTrackingState(Session.Pin()->GetHandle(), TrackableHandle, &ARTrackingState)
23   Записывает в TrackingState значение ToARTrackingState(ARTrackingState)
25 Возвращает TrackingState
```

<a id="sym-591392"></a>

## FGoogleARCoreTrackableResource::UpdateGeometryData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.cpp, строка 28 · function

```
void FGoogleARCoreTrackableResource::UpdateGeometryData()
```

AST · строки 28–31

```
30 Вызывает TrackedGeometry->UpdateTrackingState(GetTrackingState())
```

<a id="sym-591393"></a>

## FGoogleARCoreTrackableResource::ResetNativeHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.cpp, строка 33 · function

```
void FGoogleARCoreTrackableResource::ResetNativeHandle(ArTrackable * InTrackableHandle)
```

AST · строки 33–42

```
35 Если (TrackableHandle != nullptr)
37   Вызывает ArTrackable_release(TrackableHandle)
39 Записывает в TrackableHandle значение InTrackableHandle
41 Вызывает UpdateGeometryData()
```

<a id="sym-591394"></a>

## FGoogleARCoreTrackedPlaneResource::UpdateGeometryData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.cpp, строка 44 · function

```
void FGoogleARCoreTrackedPlaneResource::UpdateGeometryData()
```

AST · строки 44–142

```
46 Вызывает FGoogleARCoreTrackableResource::UpdateGeometryData()
48 Объявляет — UARPlaneGeometry* PlaneGeometry = CastChecked<UARPlaneGeometry>(TrackedGeometry);
50 Если (!CheckIsSessionValid("ARCorePlane", Session) || TrackedGeometry->GetTrackingState() == EARTrackingState::StoppedTracking)
52   Завершает вызов без значения
55 Объявляет — TSharedPtr<FGoogleARCoreSession> SessionPtr = Session.Pin();
57 Объявляет — FTransform LocalToTrackingTransform;
58 Объявляет — FVector Extent = FVector::ZeroVector;
61 Объявляет — ArPose* ARPoseHandle = nullptr;
62 Вызывает ArPose_create(SessionPtr->GetHandle(), nullptr, &ARPoseHandle)
63 Вызывает ArPlane_getCenterPose(SessionPtr->GetHandle(), GetPlaneHandle(), ARPoseHandle)
64 Записывает в LocalToTrackingTransform значение ARCorePoseToUnrealTransform(ARPoseHandle, SessionPtr->GetHandle(), SessionPtr->GetWorldToMeterScale())
65 Вызывает ArPose_destroy(ARPoseHandle)
68 Объявляет — float ARCorePlaneExtentX = 0;
69 Объявляет — float ARCorePlaneExtentZ = 0;
70 Вызывает ArPlane_getExtentX(SessionPtr->GetHandle(), GetPlaneHandle(), &ARCorePlaneExtentX)
71 Вызывает ArPlane_getExtentZ(SessionPtr->GetHandle(), GetPlaneHandle(), &ARCorePlaneExtentZ)
75 Записывает в Extent значение FVector(FMath::Abs(ARCorePlaneExtentZ / 2.0f), FMath::Abs(ARCorePlaneExtentX / 2.0f), 0) * SessionPtr->GetWorldToMeterScale()
78 Объявляет — int PolygonSize = 0;
79 Вызывает ArPlane_getPolygonSize(SessionPtr->GetHandle(), GetPlaneHandle(), &PolygonSize)
81 Объявляет — TArray<FVector> BoundaryPolygon;
82 Вызывает BoundaryPolygon.Empty(PolygonSize / 2)
84 Если (PolygonSize != 0)
86   Объявляет — TArray<float> PolygonPointsXZ;
87   Вызывает PolygonPointsXZ.SetNumUninitialized(PolygonSize)
88   Вызывает ArPlane_getPolygon(SessionPtr->GetHandle(), GetPlaneHandle(), PolygonPointsXZ.GetData())
90   Цикл — for (int i = 0; i < PolygonSize / 2; i++)
92     Объявляет — const FVector PointInLocalSpace(-PolygonPointsXZ[2 * i + 1] * SessionPtr->GetWorldToMeterScale(), PolygonPointsXZ[2 * i] * SessionPtr->GetWorldToMeterScale(), 0.0f);
93     Вызывает BoundaryPolygon.Add(PointInLocalSpace)
97 Объявляет — ArPlaneType PlaneType = ArPlaneType::AR_PLANE_HORIZONTAL_UPWARD_FACING;
98 Вызывает ArPlane_getType(SessionPtr->GetHandle(), GetPlaneHandle(), &PlaneType)
100 Выбор ветви — switch (PlaneType)
104   Ветка ArPlaneType::AR_PLANE_HORIZONTAL_UPWARD_FACING
106     Вызывает PlaneGeometry->SetOrientation(EARPlaneOrientation::Horizontal)
108     Выходит из ближайшего цикла или switch — break;
110   Ветка ArPlaneType::AR_PLANE_HORIZONTAL_DOWNWARD_FACING
112     Вызывает PlaneGeometry->SetOrientation(EARPlaneOrientation::Horizontal)
114     Выходит из ближайшего цикла или switch — break;
116   Ветка ArPlaneType::AR_PLANE_VERTICAL
118     Вызывает PlaneGeometry->SetOrientation(EARPlaneOrientation::Vertical)
120     Выходит из ближайшего цикла или switch — break;
122   Ветка default
124     Вызывает UE_LOGF(LogGoogleARCore, Warning, "Unsupported ArPlaneType: %d.", PlaneType)
125     Вызывает PlaneGeometry->SetOrientation(EARPlaneOrientation::Horizontal)
127     Выходит из ближайшего цикла или switch — break;
131 Объявляет — ArPlane* SubsumedByPlaneHandle = nullptr;
132 Вызывает ArPlane_acquireSubsumedBy(SessionPtr->GetHandle(), GetPlaneHandle(), &SubsumedByPlaneHandle)
133 Объявляет — ArTrackable* TrackableHandle = reinterpret_cast<ArTrackable*>(SubsumedByPlaneHandle);
135 Объявляет — UARPlaneGeometry* SubsumedByPlane = SubsumedByPlaneHandle == nullptr? nullptr : SessionPtr->GetUObjectManager()->GetTrackableFromHandle<UARPlaneGeometry>(TrackableHandle, SessionPtr.Get());
137 Объявляет — const uint32 FrameNum = SessionPtr->GetFrameNum();
138 Объявляет — const int64 TimeStamp = SessionPtr->GetLatestFrame()->GetCameraTimestamp();
140 Вызывает PlaneGeometry->UpdateTrackedGeometry(SessionPtr->GetARSystem(), FrameNum, static_cast<double>(TimeStamp), LocalToTrackingTransform, SessionPtr->GetARSystem()->GetAlignmentTransform(), FVector::ZeroVector, Extent, BoundaryPolygon, SubsumedByPlane)
141 Вызывает PlaneGeometry->SetDebugName(FName(TEXT("ARCorePlane")))
```

<a id="sym-591395"></a>

## FGoogleARCoreTrackedPointResource::UpdateGeometryData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.cpp, строка 144 · function

```
void FGoogleARCoreTrackedPointResource::UpdateGeometryData()
```

AST · строки 144–169

```
146 Вызывает FGoogleARCoreTrackableResource::UpdateGeometryData()
148 Объявляет — UARTrackedPoint* TrackedPoint = CastChecked<UARTrackedPoint>(TrackedGeometry);
150 Если (!CheckIsSessionValid("ARCoreTrackablePoint", Session) || TrackedGeometry->GetTrackingState() == EARTrackingState::StoppedTracking)
152   Завершает вызов без значения
155 Объявляет — TSharedPtr<FGoogleARCoreSession> SessionPtr = Session.Pin();
157 Объявляет — ArPose* ARPoseHandle = nullptr;
158 Вызывает ArPose_create(SessionPtr->GetHandle(), nullptr, &ARPoseHandle)
159 Вызывает ArPoint_getPose(SessionPtr->GetHandle(), GetPointHandle(), ARPoseHandle)
160 Объявляет — FTransform PointPose = ARCorePoseToUnrealTransform(ARPoseHandle, SessionPtr->GetHandle(), SessionPtr->GetWorldToMeterScale());
162 Объявляет — bool bIsPoseOrientationValid = false;
163 Вызывает ArPose_destroy(ARPoseHandle)
165 Объявляет — uint32 FrameNum = SessionPtr->GetFrameNum();
166 Объявляет — int64 TimeStamp = SessionPtr->GetLatestFrame()->GetCameraTimestamp();
167 Вызывает TrackedPoint->UpdateTrackedGeometry(SessionPtr->GetARSystem(), FrameNum, static_cast<double>(TimeStamp), PointPose, SessionPtr->GetARSystem()->GetAlignmentTransform())
168 Вызывает TrackedPoint->SetDebugName(FName(TEXT("ARCoreTrackedPoint")))
```

<a id="sym-591396"></a>

## FGoogleARCoreAugmentedImageResource::UpdateGeometryData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.cpp, строка 171 · function

```
void FGoogleARCoreAugmentedImageResource::UpdateGeometryData()
```

AST · строки 171–256

```
173 Вызывает FGoogleARCoreTrackableResource::UpdateGeometryData()
175 Объявляет — TSharedPtr<FGoogleARCoreSession> SessionPtr = Session.Pin();
176 Объявляет — const auto ImageHandle = GetImageHandle();
177 Объявляет — const auto SessionHandle = SessionPtr->GetHandle();
179 Если (TrackedGeometry->GetTrackingState() == EARTrackingState::Tracking)
181   Объявляет — ArAugmentedImageTrackingMethod TrackingMethod = AR_AUGMENTED_IMAGE_TRACKING_METHOD_NOT_TRACKING;
182   Вызывает ArAugmentedImage_getTrackingMethod(SessionHandle, ImageHandle, &TrackingMethod)
184   Выбор ветви — switch (TrackingMethod)
186     Ветка AR_AUGMENTED_IMAGE_TRACKING_METHOD_FULL_TRACKING
188       Вызывает TrackedGeometry->UpdateTrackingState(EARTrackingState::Tracking)
189       Выходит из ближайшего цикла или switch — break;
191     Ветка AR_AUGMENTED_IMAGE_TRACKING_METHOD_LAST_KNOWN_POSE
194       Вызывает TrackedGeometry->UpdateTrackingState(EARTrackingState::NotTracking)
195       Выходит из ближайшего цикла или switch — break;
197     Ветка AR_AUGMENTED_IMAGE_TRACKING_METHOD_NOT_TRACKING
199       Вызывает TrackedGeometry->UpdateTrackingState(EARTrackingState::StoppedTracking)
200       Выходит из ближайшего цикла или switch — break;
204 Объявляет — UGoogleARCoreAugmentedImage* AugmentedImage = CastChecked<UGoogleARCoreAugmentedImage>(TrackedGeometry);
206 Если (!CheckIsSessionValid("ARCoreTrackableImage", Session) || TrackedGeometry->GetTrackingState() != EARTrackingState::Tracking)
208   Завершает вызов без значения
211 Объявляет — FTransform LocalToTrackingTransform;
212 Объявляет — FVector2D EstimatedSize = FVector2D::ZeroVector;
215 Объявляет — ArPose* ARPoseHandle = nullptr;
216 Вызывает ArPose_create(SessionHandle, nullptr, &ARPoseHandle)
217 Вызывает ArAugmentedImage_getCenterPose(SessionHandle, ImageHandle, ARPoseHandle)
218 Записывает в LocalToTrackingTransform значение ARCorePoseToUnrealTransform(ARPoseHandle, SessionHandle, SessionPtr->GetWorldToMeterScale())
219 Вызывает ArPose_destroy(ARPoseHandle)
222 Объявляет — float ARCoreAugmentedImageExtentX = 0;
223 Объявляет — float ARCoreAugmentedImageExtentZ = 0;
224 Вызывает ArAugmentedImage_getExtentX(SessionHandle, ImageHandle, &ARCoreAugmentedImageExtentX)
225 Вызывает ArAugmentedImage_getExtentZ(SessionHandle, ImageHandle, &ARCoreAugmentedImageExtentZ)
227 Объявляет — int32 ImageIndex = 0;
228 Вызывает ArAugmentedImage_getIndex(SessionHandle, ImageHandle, &ImageIndex)
231 Записывает в EstimatedSize значение FVector2D(FMath::Abs(ARCoreAugmentedImageExtentX), FMath::Abs(ARCoreAugmentedImageExtentZ)) * SessionPtr->GetWorldToMeterScale()
233 Объявляет — uint32 FrameNum = SessionPtr->GetFrameNum();
234 Объявляет — int64 TimeStamp = SessionPtr->GetLatestFrame()->GetCameraTimestamp();
236 Объявляет — char *ImageName = nullptr;
237 Вызывает ArAugmentedImage_acquireName(SessionHandle, ImageHandle, &ImageName)
239 Объявляет — UARCandidateImage* TargetCandidateImage = nullptr;
241 Если (SessionPtr->GetCurrentSessionConfig()->GetCandidateImageList().Num() > 0)
243   Записывает в TargetCandidateImage значение SessionPtr->GetCurrentSessionConfig()->GetCandidateImageList()[ImageIndex]
246 Вызывает AugmentedImage->UpdateTrackedGeometry( SessionPtr->GetARSystem(), FrameNum, static_cast<double>(TimeStamp), LocalToTrackingTransform, SessionPtr->GetARSystem()->GetAlignmentTransform(), EstimatedSize, TargetCandidateImage, ImageIndex, ImageName)
253 Вызывает ArString_release(ImageName)
255 Вызывает AugmentedImage->SetDebugName(FName(TEXT("ARCoreAugmentedImage")))
```

<a id="sym-591397"></a>

## FGoogleARCoreAugmentedFaceResource::UpdateGeometryData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.cpp, строка 258 · function

```
void FGoogleARCoreAugmentedFaceResource::UpdateGeometryData()
```

AST · строки 258–361

```
260 Вызывает FGoogleARCoreTrackableResource::UpdateGeometryData()
262 Объявляет — ArAugmentedFace* FaceHandle = GetFaceHandle();
263 Объявляет — UGoogleARCoreAugmentedFace* AugmentedFace = CastChecked<UGoogleARCoreAugmentedFace>(TrackedGeometry);
265 Если (!CheckIsSessionValid("ARCoreAugmentedFace", Session) || TrackedGeometry->GetTrackingState() == EARTrackingState::StoppedTracking)
267   Завершает вызов без значения
270 Объявляет — TSharedPtr<FGoogleARCoreSession> SessionPtr = Session.Pin();
271 Объявляет — double TimeStamp = static_cast<double>(SessionPtr->GetLatestFrame()->GetCameraTimestamp());
273 Объявляет — ArPose* ARPoseHandle = nullptr;
274 Вызывает ArPose_create(SessionPtr->GetHandle(), nullptr, &ARPoseHandle)
275 Вызывает ArAugmentedFace_getCenterPose(SessionPtr->GetHandle(), FaceHandle, ARPoseHandle)
276 Объявляет — FTransform LocalToTrackingTransform = ARCorePoseToUnrealTransform(ARPoseHandle, SessionPtr->GetHandle(), SessionPtr->GetWorldToMeterScale());
278 Объявляет — const float* VerticesHandle = nullptr;
279 Объявляет — const uint16* IndicesHandle = nullptr;
280 Объявляет — const float* UVHandle = nullptr;
281 Объявляет — int VerticesNumber = 0;
282 Объявляет — int IndicesNumber = 0;
283 Объявляет — int UVNumber = 0;
286 Вызывает ArAugmentedFace_getMeshVertices(SessionPtr->GetHandle(), FaceHandle, &VerticesHandle, &VerticesNumber)
287 Объявляет — TArray<FVector> Vertices;
288 Вызывает Vertices.AddUninitialized(VerticesNumber)
289 Вызывает FMemory::Memcpy(reinterpret_cast<float*>(Vertices.GetData()), VerticesHandle, VerticesNumber * 3 * sizeof(float))
291 Цикл — for (int i = 0; i < VerticesNumber; i++)
293   Объявляет — FVector Vert = Vertices[i];
294   Записывает в Vertices[i].X значение -Vert.Z
295   Записывает в Vertices[i].Y значение Vert.X
296   Записывает в Vertices[i].Z значение Vert.Y
297   Записывает в Vertices[i] значение Vertices[i] * SessionPtr->GetWorldToMeterScale()
301 Объявляет — TArray<int32> Indices = AugmentedFace->GetIndexBuffer();
302 Если (Indices.Num() == 0)
304   Вызывает ArAugmentedFace_getMeshTriangleIndices(SessionPtr->GetHandle(), FaceHandle, &IndicesHandle, &IndicesNumber)
305   Обновляет IndicesNumber операцией *= с 3
308   Вызывает Indices.AddUninitialized(IndicesNumber)
309   Цикл — for (int i = 0; i < IndicesNumber; i += 3)
311     Записывает в Indices[i] значение static_cast<int32>(IndicesHandle[i])
312     Записывает в Indices[i + 1] значение static_cast<int32>(IndicesHandle[i + 1])
313     Записывает в Indices[i + 2] значение static_cast<int32>(IndicesHandle[i + 2])
319 Объявляет — static TArray<FVector2D> CachedFaceUV;
320 Если (CachedFaceUV.Num() != Vertices.Num())
322   Вызывает ArAugmentedFace_getMeshTextureCoordinates(SessionPtr->GetHandle(), FaceHandle, &UVHandle, &UVNumber)
323   Вызывает CachedFaceUV.AddUninitialized(UVNumber)
324   Вызывает FMemory::Memcpy(reinterpret_cast<float*>(CachedFaceUV.GetData()), UVHandle, UVNumber * sizeof(float) * 2)
325   Цикл — for (int i = 0; i < CachedFaceUV.Num(); i++)
328     Записывает в CachedFaceUV[i].Y значение 1.f - CachedFaceUV[i].Y
332 Объявляет — FARBlendShapeMap EmptyBlendShape;
334 Вызывает AugmentedFace->UpdateFaceGeometry(SessionPtr->GetARSystem(), SessionPtr->GetFrameNum(), TimeStamp, LocalToTrackingTransform, SessionPtr->GetARSystem()->GetAlignmentTransform(), EmptyBlendShape, Vertices, Indices, CachedFaceUV, FTransform::Identity, FTransform::Identity, FVector::ForwardVector)
340 Объявляет — TMap<EGoogleARCoreAugmentedFaceRegion, FTransform> RegionLocalToTrackingTransform;
342 Объявляет — FTransform RegionLocalToTracking;
344 Вызывает ArAugmentedFace_getRegionPose(SessionPtr->GetHandle(), FaceHandle, AR_AUGMENTED_FACE_REGION_NOSE_TIP, ARPoseHandle)
345 Записывает в RegionLocalToTracking значение ARCorePoseToUnrealTransform(ARPoseHandle, SessionPtr->GetHandle(), SessionPtr->GetWorldToMeterScale())
346 Вызывает RegionLocalToTrackingTransform.Add(EGoogleARCoreAugmentedFaceRegion::NoseTip, RegionLocalToTracking)
349 Вызывает ArAugmentedFace_getRegionPose(SessionPtr->GetHandle(), FaceHandle, AR_AUGMENTED_FACE_REGION_FOREHEAD_LEFT, ARPoseHandle)
350 Записывает в RegionLocalToTracking значение ARCorePoseToUnrealTransform(ARPoseHandle, SessionPtr->GetHandle(), SessionPtr->GetWorldToMeterScale())
351 Вызывает RegionLocalToTrackingTransform.Add(EGoogleARCoreAugmentedFaceRegion::ForeheadLeft, RegionLocalToTracking)
354 Вызывает ArAugmentedFace_getRegionPose(SessionPtr->GetHandle(), FaceHandle, AR_AUGMENTED_FACE_REGION_FOREHEAD_RIGHT, ARPoseHandle)
355 Записывает в RegionLocalToTracking значение ARCorePoseToUnrealTransform(ARPoseHandle, SessionPtr->GetHandle(), SessionPtr->GetWorldToMeterScale())
356 Вызывает RegionLocalToTrackingTransform.Add(EGoogleARCoreAugmentedFaceRegion::ForeheadRight, RegionLocalToTracking)
358 Вызывает AugmentedFace->UpdateRegionTransforms(RegionLocalToTrackingTransform)
360 Вызывает ArPose_destroy(ARPoseHandle)
```

<a id="sym-591398"></a>

## FGoogleARCoreTrackableResource::AddRef

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 16 · function

```
void FGoogleARCoreTrackableResource::AddRef()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-591399"></a>

## FGoogleARCoreTrackableResource::RemoveRef

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 18 · function

```
void FGoogleARCoreTrackableResource::RemoveRef()
```

AST · строки 18–24

```
20 Ветка препроцессора — #if PLATFORM_ANDROID
21   Вызывает ArTrackable_release(TrackableHandle)
22   Записывает в TrackableHandle значение nullptr
```

<a id="sym-591400"></a>

## FGoogleARCoreTrackableResource::FGoogleARCoreTrackableResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 28 · function

```
FGoogleARCoreTrackableResource::FGoogleARCoreTrackableResource(TSharedPtr<FGoogleARCoreSession> InSession,ArTrackable * InTrackableHandle,UARTrackedGeometry * InTrackedGeometry)
```

AST · строки 28–34

```
29 Инициализирует — : Session(InSession) , TrackableHandle(InTrackableHandle) , TrackedGeometry(InTrackedGeometry)
33 Вызывает ensure(TrackableHandle != nullptr)
```

<a id="sym-591401"></a>

## FGoogleARCoreTrackableResource::~FGoogleARCoreTrackableResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 36 · function

```
FGoogleARCoreTrackableResource::~FGoogleARCoreTrackableResource()
```

AST · строки 36–40

```
38 Вызывает ArTrackable_release(TrackableHandle)
39 Записывает в TrackableHandle значение nullptr
```

<a id="sym-591402"></a>

## FGoogleARCoreTrackableResource::GetTrackingState

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 42 · prototype

```
EARTrackingState FGoogleARCoreTrackableResource::GetTrackingState()
```

[Разбор связанной реализации](symbols-0592.md#sym-591391)

<a id="sym-591403"></a>

## FGoogleARCoreTrackableResource::UpdateGeometryData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 44 · prototype

```
void FGoogleARCoreTrackableResource::UpdateGeometryData()
```

[Разбор связанной реализации](symbols-0592.md#sym-591392)

<a id="sym-591404"></a>

## FGoogleARCoreTrackableResource::GetSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 46 · function

```
TWeakPtr<FGoogleARCoreSession> FGoogleARCoreTrackableResource::GetSession()
```

AST · строки 46–46

```
46 Возвращает Session
```

<a id="sym-591405"></a>

## FGoogleARCoreTrackableResource::GetNativeHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 47 · function

```
ArTrackable * FGoogleARCoreTrackableResource::GetNativeHandle()
```

AST · строки 47–47

```
47 Возвращает TrackableHandle
```

<a id="sym-591406"></a>

## FGoogleARCoreTrackableResource::ResetNativeHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 49 · prototype

```
void FGoogleARCoreTrackableResource::ResetNativeHandle(ArTrackable * InTrackableHandle)
```

[Разбор связанной реализации](symbols-0592.md#sym-591393)

<a id="sym-591407"></a>

## FGoogleARCoreTrackedPlaneResource::FGoogleARCoreTrackedPlaneResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 62 · function

```
FGoogleARCoreTrackedPlaneResource::FGoogleARCoreTrackedPlaneResource(TSharedPtr<FGoogleARCoreSession> InSession,ArTrackable * InTrackableHandle,UARTrackedGeometry * InTrackedGeometry)
```

AST · строки 62–66

```
63 Инициализирует — : FGoogleARCoreTrackableResource(InSession, InTrackableHandle, InTrackedGeometry)
65 Вызывает ensure(TrackableHandle != nullptr)
```

<a id="sym-591408"></a>

## FGoogleARCoreTrackedPlaneResource::UpdateGeometryData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 68 · prototype

```
void FGoogleARCoreTrackedPlaneResource::UpdateGeometryData()
```

[Разбор связанной реализации](symbols-0592.md#sym-591394)

<a id="sym-591409"></a>

## FGoogleARCoreTrackedPlaneResource::GetPlaneHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 70 · function

```
ArPlane * FGoogleARCoreTrackedPlaneResource::GetPlaneHandle()
```

AST · строки 70–70

```
70 Возвращает reinterpret_cast<ArPlane*>(TrackableHandle)
```

<a id="sym-591410"></a>

## FGoogleARCoreTrackedPointResource::FGoogleARCoreTrackedPointResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 78 · function

```
FGoogleARCoreTrackedPointResource::FGoogleARCoreTrackedPointResource(TSharedPtr<FGoogleARCoreSession> InSession,ArTrackable * InTrackableHandle,UARTrackedGeometry * InTrackedGeometry)
```

AST · строки 78–82

```
79 Инициализирует — : FGoogleARCoreTrackableResource(InSession, InTrackableHandle, InTrackedGeometry)
81 Вызывает ensure(TrackableHandle != nullptr)
```

<a id="sym-591411"></a>

## FGoogleARCoreTrackedPointResource::UpdateGeometryData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 84 · prototype

```
void FGoogleARCoreTrackedPointResource::UpdateGeometryData()
```

[Разбор связанной реализации](symbols-0592.md#sym-591395)

<a id="sym-591412"></a>

## FGoogleARCoreTrackedPointResource::GetPointHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 86 · function

```
ArPoint * FGoogleARCoreTrackedPointResource::GetPointHandle()
```

AST · строки 86–86

```
86 Возвращает reinterpret_cast<ArPoint*>(TrackableHandle)
```

<a id="sym-591413"></a>

## FGoogleARCoreAugmentedImageResource::FGoogleARCoreAugmentedImageResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 94 · function

```
FGoogleARCoreAugmentedImageResource::FGoogleARCoreAugmentedImageResource(TSharedPtr<FGoogleARCoreSession> InSession,ArTrackable * InTrackableHandle,UARTrackedGeometry * InTrackedGeometry)
```

AST · строки 94–98

```
95 Инициализирует — : FGoogleARCoreTrackableResource(InSession, InTrackableHandle, InTrackedGeometry)
97 Вызывает ensure(TrackableHandle != nullptr)
```

<a id="sym-591414"></a>

## FGoogleARCoreAugmentedImageResource::UpdateGeometryData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 100 · prototype

```
void FGoogleARCoreAugmentedImageResource::UpdateGeometryData()
```

[Разбор связанной реализации](symbols-0592.md#sym-591396)

<a id="sym-591415"></a>

## FGoogleARCoreAugmentedImageResource::GetImageHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 102 · function

```
ArAugmentedImage * FGoogleARCoreAugmentedImageResource::GetImageHandle()
```

AST · строки 102–102

```
102 Возвращает reinterpret_cast<ArAugmentedImage*>(TrackableHandle)
```

<a id="sym-591416"></a>

## FGoogleARCoreAugmentedFaceResource::FGoogleARCoreAugmentedFaceResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 110 · function

```
FGoogleARCoreAugmentedFaceResource::FGoogleARCoreAugmentedFaceResource(TSharedPtr<FGoogleARCoreSession> InSession,ArTrackable * InTrackableHandle,UARTrackedGeometry * InTrackedGeometry)
```

AST · строки 110–114

```
111 Инициализирует — : FGoogleARCoreTrackableResource(InSession, InTrackableHandle, InTrackedGeometry)
113 Вызывает ensure(TrackableHandle != nullptr)
```

<a id="sym-591417"></a>

## FGoogleARCoreAugmentedFaceResource::UpdateGeometryData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 116 · prototype

```
void FGoogleARCoreAugmentedFaceResource::UpdateGeometryData()
```

[Разбор связанной реализации](symbols-0592.md#sym-591397)

<a id="sym-591418"></a>

## FGoogleARCoreAugmentedFaceResource::GetFaceHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreResources.h, строка 118 · function

```
ArAugmentedFace * FGoogleARCoreAugmentedFaceResource::GetFaceHandle()
```

AST · строки 118–118

```
118 Возвращает reinterpret_cast<ArAugmentedFace*>(TrackableHandle)
```

<a id="sym-591419"></a>

## FARCoreCameraTextureResource::FARCoreCameraTextureResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 12 · function

```
FARCoreCameraTextureResource::FARCoreCameraTextureResource(const FGuid & InExternalTextureGuid,uint32 InSizeX,uint32 InSizeY)
```

AST · строки 12–16

```
13 Инициализирует — : ExternalTextureGuid(InExternalTextureGuid) , SizeX(InSizeX) , SizeY(InSizeY)
16 Пустое тело функции.
```

<a id="sym-591420"></a>

## FARCoreCameraTextureResource::InitRHI

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 18 · function

```
void FARCoreCameraTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 18–38

```
20 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp);
21 Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
23 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FARCoreCameraTextureResource"), 1, 1, PF_R8G8B8A8) .SetFlags(ETextureCreateFlags::External | ETextureCreateFlags::SRGB);
27 Записывает в TextureRHI значение RHICmdList.CreateTexture(Desc)
29 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListBase&) { void* NativeResource = TextureRHI->GetNativeResource(); check(NativeResource); TextureId = *reinterpret_cast<uint32*>(NativeResource); })
35 Вызывает RHICmdList.GetAsImmediate().ImmediateFlush(EImmediateFlushType::FlushRHIThread)
37 Вызывает FExternalTextureRegistry::Get().RegisterExternalTexture(ExternalTextureGuid, TextureRHI, SamplerStateRHI)
```

<a id="sym-591421"></a>

## FARCoreCameraTextureResource::InitRHI::__anona9b857870102

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 30 · function

```
FARCoreCameraTextureResource::InitRHI::__anona9b857870102(FRHICommandListBase&)
```

Лямбда AST · строки 30–34

```
29 Захват лямбды — [this]
31 Объявляет — void* NativeResource = TextureRHI->GetNativeResource();
32 Вызывает check(NativeResource)
33 Записывает в TextureId значение *reinterpret_cast<uint32*>(NativeResource)
```

<a id="sym-591422"></a>

## FARCoreCameraTextureResource::ReleaseRHI

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 40 · function

```
void FARCoreCameraTextureResource::ReleaseRHI()
```

AST · строки 40–44

```
42 Вызывает FExternalTextureRegistry::Get().UnregisterExternalTexture(ExternalTextureGuid)
43 Вызывает FTextureResource::ReleaseRHI()
```

<a id="sym-591423"></a>

## FARCoreCameraTextureResource::GetSizeX

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 46 · function

```
uint32 FARCoreCameraTextureResource::GetSizeX() const
```

AST · строки 46–49

```
48 Возвращает SizeX
```

<a id="sym-591424"></a>

## FARCoreCameraTextureResource::GetSizeY

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 51 · function

```
uint32 FARCoreCameraTextureResource::GetSizeY() const
```

AST · строки 51–54

```
53 Возвращает SizeY
```

<a id="sym-591425"></a>

## FARCoreCameraTextureResource::GetTextureId

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 56 · function

```
uint32 FARCoreCameraTextureResource::GetTextureId() const
```

AST · строки 56–56

```
56 Возвращает TextureId
```

<a id="sym-591426"></a>

## UARCoreCameraTexture::UARCoreCameraTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 65 · function

```
UARCoreCameraTexture::UARCoreCameraTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 65–69

```
66 Инициализирует — : Super(ObjectInitializer)
68 Записывает в ExternalTextureGuid значение FGuid::NewGuid()
```

<a id="sym-591427"></a>

## UARCoreCameraTexture::CreateResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 71 · function

```
FTextureResource * UARCoreCameraTexture::CreateResource()
```

AST · строки 71–81

```
73 Ветка препроцессора — #if PLATFORM_ANDROID
74   Если (FAndroidMisc::ShouldUseVulkan())
76     Возвращает new FARCoreCameraTextureResourceVulkan(ExternalTextureGuid, VukanHardwareBuffer, Size.X, Size.Y)
80 Возвращает new FARCoreCameraTextureResource(ExternalTextureGuid, Size.X, Size.Y)
```

<a id="sym-591428"></a>

## UARCoreCameraTexture::GetTextureId

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 83 · function

```
uint32 UARCoreCameraTexture::GetTextureId() const
```

AST · строки 83–102

```
85 Ветка препроцессора — #if PLATFORM_ANDROID
86   Если (FAndroidMisc::ShouldUseVulkan())
88     Если (const auto* MyResource = static_cast<const FARCoreCameraTextureResourceVulkan*>(GetResource()))
90       Возвращает MyResource->GetTextureId()
92     Возвращает 0
96 Если (const FARCoreCameraTextureResource* MyResource = static_cast<const FARCoreCameraTextureResource*>(GetResource()))
98   Возвращает MyResource->GetTextureId()
101 Возвращает 0
```

<a id="sym-591429"></a>

## UARCoreCameraTexture::UpdateCameraImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 104 · function

```
void UARCoreCameraTexture::UpdateCameraImage(void * InVukanHardwareBuffer)
```

AST · строки 104–111

```
106 Если (InVukanHardwareBuffer)
108   Записывает в VukanHardwareBuffer значение InVukanHardwareBuffer
109   Вызывает UpdateResource()
```

<a id="sym-591430"></a>

## UARCoreCameraTexture::GetYCbCrConversion_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 113 · function

```
FYCbCrConversion UARCoreCameraTexture::GetYCbCrConversion_RenderThread() const
```

AST · строки 113–126

```
115 Ветка препроцессора — #if PLATFORM_ANDROID
116   Если (FAndroidMisc::ShouldUseVulkan())
118     Если (const auto* MyResource = static_cast<const FARCoreCameraTextureResourceVulkan*>(GetResource()))
120       Возвращает MyResource->GetCameraYCbCrConversion()
125 Возвращает {}
```

<a id="sym-591431"></a>

## FARCoreDepthTextureResource::FARCoreDepthTextureResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 131 · function

```
FARCoreDepthTextureResource::FARCoreDepthTextureResource(UARCoreDepthTexture * InOwner,uint32 InSizeX,uint32 InSizeY)
```

AST · строки 131–137

```
132 Инициализирует — : Owner(InOwner) , SizeX(InSizeX) , SizeY(InSizeY)
136 Записывает в bSRGB значение InOwner->SRGB
```

<a id="sym-591432"></a>

## FARCoreDepthTextureResource::InitRHI

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 139 · function

```
void FARCoreDepthTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 139–155

```
141 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp);
142 Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
144 Объявляет — FString Name = Owner->GetName();
148 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(*Name, SizeX, SizeY, PF_R32_FLOAT) .SetFlags(ETextureCreateFlags::ShaderResource);
152 Записывает в TextureRHI значение RHICmdList.CreateTexture(Desc)
154 Вызывает RHICmdList.UpdateTextureReference(Owner->TextureReference.TextureReferenceRHI, TextureRHI)
```

<a id="sym-591433"></a>

## FARCoreDepthTextureResource::ReleaseRHI

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 157 · function

```
void FARCoreDepthTextureResource::ReleaseRHI()
```

AST · строки 157–161

```
159 Вызывает FTextureResource::ReleaseRHI()
160 Вызывает RHIClearTextureReference(Owner->TextureReference.TextureReferenceRHI)
```

<a id="sym-591434"></a>

## FARCoreDepthTextureResource::GetSizeX

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 163 · function

```
uint32 FARCoreDepthTextureResource::GetSizeX() const
```

AST · строки 163–166

```
165 Возвращает SizeX
```

<a id="sym-591435"></a>

## FARCoreDepthTextureResource::GetSizeY

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 168 · function

```
uint32 FARCoreDepthTextureResource::GetSizeY() const
```

AST · строки 168–171

```
170 Возвращает SizeY
```

<a id="sym-591436"></a>

## FARCoreDepthTextureResource::UpdateDepthData_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 173 · function

```
void FARCoreDepthTextureResource::UpdateDepthData_RenderThread(FRHICommandListImmediate & RHICmdList,const float * DepthData,int32 ImageWidth,int32 ImageHeight)
```

AST · строки 173–190

```
175 Если (SizeX != ImageWidth || SizeY != ImageHeight)
177   Записывает в SizeX значение ImageWidth
178   Записывает в SizeY значение ImageHeight
181   Вызывает InitRHI(RHICmdList)
184 Если (TextureRHI)
186   Объявляет — auto Texture2D = (FRHITexture*)(TextureRHI.GetReference());
187   Объявляет — FUpdateTextureRegion2D Region(0, 0, 0, 0, ImageWidth, ImageHeight);
188   Вызывает RHICmdList.UpdateTexture2D(Texture2D, 0, Region, sizeof(float) * ImageWidth, (const uint8*)DepthData)
```

<a id="sym-591437"></a>

## FARCoreDepthTextureResource::UpdateDepthData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 192 · function

```
void FARCoreDepthTextureResource::UpdateDepthData(const uint16 * DepthData,int32 DepthDataSize,int32 ImageWidth,int32 ImageHeight)
```

AST · строки 192–206

```
194 Объявляет — const auto NumPixels = ImageWidth * ImageHeight;
195 Объявляет — float* ConvertedDepthData = (float*)FMemory::Malloc(sizeof(float) * NumPixels);
196 Цикл — for (auto Index = 0; Index < NumPixels; ++Index)
198   Записывает в ConvertedDepthData[Index] значение DepthData[Index]
201 Вызывает ENQUEUE_RENDER_COMMAND(UpdateDepthTexture)([this, ConvertedDepthData, ImageWidth, ImageHeight](FRHICommandListImmediate& RHICmdList) { UpdateDepthData_RenderThread(RHICmdList, ConvertedDepthData, ImageWidth, ImageHeight); FMemory::Free(ConvertedDepthData); })
```

<a id="sym-591438"></a>

## FARCoreDepthTextureResource::UpdateDepthData::__anona9b857870202

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 202 · function

```
FARCoreDepthTextureResource::UpdateDepthData::__anona9b857870202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 202–205

```
201 Захват лямбды — [this, ConvertedDepthData, ImageWidth, ImageHeight]
203 Вызывает UpdateDepthData_RenderThread(RHICmdList, ConvertedDepthData, ImageWidth, ImageHeight)
204 Вызывает FMemory::Free(ConvertedDepthData)
```

<a id="sym-591439"></a>

## UARCoreDepthTexture::UARCoreDepthTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 214 · function

```
UARCoreDepthTexture::UARCoreDepthTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 214–218

```
215 Инициализирует — : Super(ObjectInitializer)
217 Записывает в SRGB значение false
```

<a id="sym-591440"></a>

## UARCoreDepthTexture::CreateResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 220 · function

```
FTextureResource * UARCoreDepthTexture::CreateResource()
```

AST · строки 220–223

```
222 Возвращает new FARCoreDepthTextureResource(this, Size.X, Size.Y)
```

<a id="sym-591441"></a>

## UARCoreDepthTexture::UpdateDepthImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.cpp, строка 226 · function

```
void UARCoreDepthTexture::UpdateDepthImage(const ArSession * SessionHandle,const ArImage * DepthImage)
```

AST · строки 226–265

```
228 Если (!DepthImage)
230   Завершает вызов без значения
233 Объявляет — ArImageFormat ImageFormat = AR_IMAGE_FORMAT_INVALID;
234 Вызывает ArImage_getFormat(SessionHandle, DepthImage, &ImageFormat)
235 Если (ImageFormat != AR_IMAGE_FORMAT_DEPTH16)
237   Завершает вызов без значения
240 Объявляет — const uint8_t* DepthData = nullptr;
241 Объявляет — auto PlaneSize = 0;
242 Вызывает ArImage_getPlaneData(SessionHandle, DepthImage, 0, &DepthData, &PlaneSize)
243 Если (!DepthData)
245   Завершает вызов без значения
248 Объявляет — auto ImageWidth = 0;
249 Объявляет — auto ImageHeight = 0;
250 Вызывает ArImage_getWidth(SessionHandle, DepthImage, &ImageWidth)
251 Вызывает ArImage_getHeight(SessionHandle, DepthImage, &ImageHeight)
253 Записывает в Size.X значение ImageWidth
254 Записывает в Size.Y значение ImageHeight
256 Если (!GetResource())
258   Вызывает UpdateResource()
261 Если (auto MyResource = static_cast<FARCoreDepthTextureResource*>(GetResource()))
263   Вызывает MyResource->UpdateDepthData((const uint16*)DepthData, PlaneSize, ImageWidth, ImageHeight)
```

<a id="sym-591442"></a>

## UARCoreCameraTexture::CreateResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.h, строка 24 · prototype

```
FTextureResource * UARCoreCameraTexture::CreateResource()
```

[Разбор связанной реализации](symbols-0592.md#sym-591427)

Комментарий исходника

```
UTexture interface implementation
```

<a id="sym-591443"></a>

## UARCoreCameraTexture::GetMaterialType

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.h, строка 25 · function

```
EMaterialValueType UARCoreCameraTexture::GetMaterialType() const
```

AST · строки 25–25

```
25 Возвращает MCT_TextureExternal
```

<a id="sym-591444"></a>

## UARCoreCameraTexture::GetTextureId

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.h, строка 28 · prototype

```
uint32 UARCoreCameraTexture::GetTextureId() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591428)

<a id="sym-591445"></a>

## UARCoreCameraTexture::UpdateCameraImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.h, строка 31 · prototype

```
void UARCoreCameraTexture::UpdateCameraImage(void * InVulkanHardwareBuffer)
```

[Разбор связанной реализации](symbols-0592.md#sym-591429)

Комментарий исходника

```
Recreates image resource using Vulkan's external Hardware Buffer.
```

<a id="sym-591446"></a>

## UARCoreCameraTexture::GetYCbCrConversion_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.h, строка 34 · prototype

```
FYCbCrConversion UARCoreCameraTexture::GetYCbCrConversion_RenderThread() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591430)

Комментарий исходника

```
IYCbCrConversionQuery overrides
```

<a id="sym-591447"></a>

## UARCoreDepthTexture::CreateResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.h, строка 48 · prototype

```
FTextureResource * UARCoreDepthTexture::CreateResource()
```

[Разбор связанной реализации](symbols-0592.md#sym-591440)

Комментарий исходника

```
UTexture interface implementation
```

<a id="sym-591448"></a>

## UARCoreDepthTexture::GetMaterialType

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.h, строка 49 · function

```
EMaterialValueType UARCoreDepthTexture::GetMaterialType() const
```

AST · строки 49–49

```
49 Возвращает MCT_Texture2D
```

<a id="sym-591449"></a>

## UARCoreDepthTexture::UpdateDepthImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreTexture.h, строка 53 · prototype

```
void UARCoreDepthTexture::UpdateDepthImage(const ArSession * SessionHandle,const ArImage * Image)
```

[Разбор связанной реализации](symbols-0592.md#sym-591441)

<a id="sym-591450"></a>

## FGoogleARCoreXRCamera::FGoogleARCoreXRCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 15 · function

```
FGoogleARCoreXRCamera::FGoogleARCoreXRCamera(const FAutoRegister & AutoRegister,FGoogleARCoreXRTrackingSystem & InARCoreSystem,int32 InDeviceID)
```

AST · строки 15–22

```
16 Инициализирует — : FDefaultXRCamera(AutoRegister, &InARCoreSystem, InDeviceID) , GoogleARCoreTrackingSystem(InARCoreSystem) , bMatchDeviceCameraFOV(false) , bEnablePassthroughCameraRendering_RT(false)
21 Записывает в PassthroughRenderer значение new FGoogleARCorePassthroughCameraRenderer()
```

<a id="sym-591451"></a>

## FGoogleARCoreXRCamera::SetupView

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 24 · function

```
void FGoogleARCoreXRCamera::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

Передаёт управление FDefaultXRCamera::SetupView с аргументами InViewFamily, InView. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FDefaultXRCamera::SetupView(InViewFamily, InView)
```

<a id="sym-591452"></a>

## FGoogleARCoreXRCamera::SetupViewProjectionMatrix

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 29 · function

```
void FGoogleARCoreXRCamera::SetupViewProjectionMatrix(FSceneViewProjectionData & InOutProjectionData)
```

AST · строки 29–36

```
31 Если (GoogleARCoreTrackingSystem.ARCoreDeviceInstance->GetIsARCoreSessionRunning() && bMatchDeviceCameraFOV)
33   Объявляет — FIntRect ViewRect = InOutProjectionData.GetViewRect();
34   Записывает в InOutProjectionData.ProjectionMatrix значение GoogleARCoreTrackingSystem.ARCoreDeviceInstance->GetPassthroughCameraProjectionMatrix(ViewRect.Size())
```

<a id="sym-591453"></a>

## FGoogleARCoreXRCamera::BeginRenderViewFamily

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 38 · function

```
void FGoogleARCoreXRCamera::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

Передаёт управление FDefaultXRCamera::BeginRenderViewFamily с аргументами InViewFamily. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FDefaultXRCamera::BeginRenderViewFamily(InViewFamily)
```

<a id="sym-591454"></a>

## FGoogleARCoreXRCamera::PreRenderViewFamily_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 43 · function

```
void FGoogleARCoreXRCamera::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 43–68

```
45 Вызывает FDefaultXRCamera::PreRenderViewFamily_RenderThread(GraphBuilder, InViewFamily)
47 Объявляет — FGoogleARCoreXRTrackingSystem& TS = GoogleARCoreTrackingSystem;
49 Если (TS.ARCoreDeviceInstance->GetIsARCoreSessionRunning() && bEnablePassthroughCameraRendering_RT)
51   Вызывает PassthroughRenderer->InitializeRenderer_RenderThread(InViewFamily)
54 Ветка препроцессора — #if PLATFORM_ANDROID
56   Если (!FAndroidMisc::ShouldUseVulkan())
58     Если (TS.ARCoreDeviceInstance->GetIsARCoreSessionRunning() && TS.ARCoreDeviceInstance->GetShouldInvertCulling())
60       Вызывает glFrontFace(GL_CW)
62     Иначе
64       Вызывает glFrontFace(GL_CCW)
```

<a id="sym-591455"></a>

## SHADER_PARAMETER_RDG_UNIFORM_BUFFER

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 71 · function

```
FPostBasePassViewExtensionParameters, SHADER_PARAMETER_RDG_UNIFORM_BUFFER(FSceneTextureUniformParameters,SceneTextures)
```

Границы Ctags · строки 71–85

```
77 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FPostBasePassViewExtensionParameters>();
78 Записывает в PassParameters->RenderTargets значение RenderTargets
79 Записывает в PassParameters->SceneTextures значение SceneTextures
81 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("RenderVideoOverlay_RenderThread"), PassParameters, ERDGPassFlags::Raster, [this, &InView](FRHICommandListImmediate& RHICmdList) { PassthroughRenderer->RenderVideoOverlay_RenderThread(RHICmdList, InView); })
```

<a id="sym-591456"></a>

## SHADER_PARAMETER_RDG_UNIFORM_BUFFER::__anon1a4fc9490102

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 82 · function

```
SHADER_PARAMETER_RDG_UNIFORM_BUFFER::__anon1a4fc9490102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this, &InView]
83 Вызывает PassthroughRenderer->RenderVideoOverlay_RenderThread(RHICmdList, InView)
```

<a id="sym-591457"></a>

## FGoogleARCoreXRCamera::PostRenderBasePassMobile_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 87 · function

```
void FGoogleARCoreXRCamera::PostRenderBasePassMobile_RenderThread(FRHICommandList & RHICmdList,FSceneView & InView)
```

Передаёт управление PassthroughRenderer->RenderVideoOverlay_RenderThread с аргументами RHICmdList, InView. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает PassthroughRenderer->RenderVideoOverlay_RenderThread(RHICmdList, InView)
```

<a id="sym-591458"></a>

## FGoogleARCoreXRCamera::GetPassthroughCameraUVs_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 92 · function

```
bool FGoogleARCoreXRCamera::GetPassthroughCameraUVs_RenderThread(TArray<FVector2D> & OutUVs)
```

AST · строки 92–125

```
94 Если (GoogleARCoreTrackingSystem.ARCoreDeviceInstance->GetIsARCoreSessionRunning() && bEnablePassthroughCameraRendering_RT && GoogleARCoreTrackingSystem.ARCoreDeviceInstance->GetPassthroughCameraTimestamp() != 0)
97   Объявляет — TArray<float> TransformedUVs;
99   Объявляет — static const TArray<float> OverlayQuadUVs = { 0.0f, 0.0f, 0.0f, 1.0f, 1.0f, 0.0f, 1.0f, 1.0f };
100   Вызывает GoogleARCoreTrackingSystem.ARCoreDeviceInstance->GetPassthroughCameraImageUVs(OverlayQuadUVs, TransformedUVs)
102   Вызывает OutUVs.SetNumUninitialized(4)
104   Объявляет — bool bFlipCameraImageVertically = !IsMobileHDR();
105   Если (bFlipCameraImageVertically)
107     Записывает в OutUVs[1] значение FVector2D(TransformedUVs[0], TransformedUVs[1])
108     Записывает в OutUVs[0] значение FVector2D(TransformedUVs[2], TransformedUVs[3])
109     Записывает в OutUVs[3] значение FVector2D(TransformedUVs[4], TransformedUVs[5])
110     Записывает в OutUVs[2] значение FVector2D(TransformedUVs[6], TransformedUVs[7])
112   Иначе
114     Записывает в OutUVs[0] значение FVector2D(TransformedUVs[0], TransformedUVs[1])
115     Записывает в OutUVs[1] значение FVector2D(TransformedUVs[2], TransformedUVs[3])
116     Записывает в OutUVs[2] значение FVector2D(TransformedUVs[4], TransformedUVs[5])
117     Записывает в OutUVs[3] значение FVector2D(TransformedUVs[6], TransformedUVs[7])
119   Возвращает true
121 Иначе
123   Возвращает false
```

<a id="sym-591459"></a>

## FGoogleARCoreXRCamera::IsActiveThisFrame_Internal

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 127 · function

```
bool FGoogleARCoreXRCamera::IsActiveThisFrame_Internal(const FSceneViewExtensionContext &) const
```

Возвращает результат GoogleARCoreTrackingSystem.IsHeadTrackingAllowed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает GoogleARCoreTrackingSystem.IsHeadTrackingAllowed()
```

<a id="sym-591460"></a>

## FGoogleARCoreXRCamera::ConfigXRCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 132 · function

```
void FGoogleARCoreXRCamera::ConfigXRCamera(bool bInMatchDeviceCameraFOV,bool bInEnablePassthroughCameraRendering)
```

AST · строки 132–142

```
134 Записывает в bMatchDeviceCameraFOV значение bInMatchDeviceCameraFOV
135 Объявляет — FGoogleARCoreXRCamera* ARCoreXRCamera = this;
136 Вызывает ENQUEUE_RENDER_COMMAND(ConfigXRCamera)( [ARCoreXRCamera, bInEnablePassthroughCameraRendering](FRHICommandListImmediate& RHICmdList) { ARCoreXRCamera->bEnablePassthroughCameraRendering_RT = bInEnablePassthroughCameraRendering; } )
```

<a id="sym-591461"></a>

## FGoogleARCoreXRCamera::ConfigXRCamera::__anon1a4fc9490202

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 138 · function

```
FGoogleARCoreXRCamera::ConfigXRCamera::__anon1a4fc9490202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [ARCoreXRCamera, bInEnablePassthroughCameraRendering]
139 Записывает в ARCoreXRCamera->bEnablePassthroughCameraRendering_RT значение bInEnablePassthroughCameraRendering
```

<a id="sym-591462"></a>

## FGoogleARCoreXRCamera::UpdateCameraTextures

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 144 · function

```
void FGoogleARCoreXRCamera::UpdateCameraTextures(UTexture * NewCameraTexture,UTexture * DepthTexture,bool bEnableOcclusion)
```

AST · строки 144–150

```
146 Если (PassthroughRenderer)
148   Вызывает PassthroughRenderer->UpdateCameraTextures(NewCameraTexture, DepthTexture, bEnableOcclusion)
```

<a id="sym-591463"></a>

## FGoogleARCoreXRCamera::UpdateCameraYCbCrConversion

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.cpp, строка 152 · function

```
void FGoogleARCoreXRCamera::UpdateCameraYCbCrConversion(IYCbCrConversionQuery * NewYCbCrConversionQuery)
```

AST · строки 152–158

```
154 Если (PassthroughRenderer)
156   Вызывает PassthroughRenderer->UpdateCameraYCbCrConversion(NewYCbCrConversionQuery)
```

<a id="sym-591464"></a>

## FGoogleARCoreXRCamera::FGoogleARCoreXRCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 15 · prototype

```
FGoogleARCoreXRCamera::FGoogleARCoreXRCamera(const FAutoRegister &,FGoogleARCoreXRTrackingSystem & InARCoreSystem,int32 InDeviceID)
```

[Разбор связанной реализации](symbols-0592.md#sym-591450)

<a id="sym-591465"></a>

## FGoogleARCoreXRCamera::SetupView

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 18 · prototype

```
void FGoogleARCoreXRCamera::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0592.md#sym-591451)

Комментарий исходника

```
~ FDefaultXRCamera
```

<a id="sym-591466"></a>

## FGoogleARCoreXRCamera::SetupViewProjectionMatrix

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 19 · prototype

```
void FGoogleARCoreXRCamera::SetupViewProjectionMatrix(FSceneViewProjectionData & InOutProjectionData)
```

[Разбор связанной реализации](symbols-0592.md#sym-591452)

<a id="sym-591467"></a>

## FGoogleARCoreXRCamera::BeginRenderViewFamily

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 20 · prototype

```
void FGoogleARCoreXRCamera::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0592.md#sym-591453)

<a id="sym-591468"></a>

## FGoogleARCoreXRCamera::PreRenderViewFamily_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 21 · prototype

```
void FGoogleARCoreXRCamera::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0592.md#sym-591454)

<a id="sym-591469"></a>

## FGoogleARCoreXRCamera::PostRenderBasePassDeferred_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 22 · prototype

```
void FGoogleARCoreXRCamera::PostRenderBasePassDeferred_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView,const FRenderTargetBindingSlots & RenderTargets,TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTextures)
```

Реализация для этой записи пока не установлена.

<a id="sym-591470"></a>

## FGoogleARCoreXRCamera::PostRenderBasePassMobile_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 23 · prototype

```
void FGoogleARCoreXRCamera::PostRenderBasePassMobile_RenderThread(FRHICommandList & RHICmdList,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0592.md#sym-591457)

<a id="sym-591471"></a>

## FGoogleARCoreXRCamera::IsActiveThisFrame_Internal

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 24 · prototype

```
bool FGoogleARCoreXRCamera::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591459)

<a id="sym-591472"></a>

## FGoogleARCoreXRCamera::GetPassthroughCameraUVs_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 25 · prototype

```
bool FGoogleARCoreXRCamera::GetPassthroughCameraUVs_RenderThread(TArray<FVector2D> & OutUVs)
```

[Разбор связанной реализации](symbols-0592.md#sym-591458)

<a id="sym-591473"></a>

## FGoogleARCoreXRCamera::ConfigXRCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 28 · prototype

```
void FGoogleARCoreXRCamera::ConfigXRCamera(bool bInMatchDeviceCameraFOV,bool bInEnablePassthroughCameraRendering)
```

[Разбор связанной реализации](symbols-0592.md#sym-591460)

<a id="sym-591474"></a>

## FGoogleARCoreXRCamera::UpdateCameraTextures

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 30 · prototype

```
void FGoogleARCoreXRCamera::UpdateCameraTextures(UTexture * NewCameraTexture,UTexture * DepthTexture,bool bEnableOcclusion)
```

[Разбор связанной реализации](symbols-0592.md#sym-591462)

<a id="sym-591475"></a>

## FGoogleARCoreXRCamera::UpdateCameraYCbCrConversion

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRCamera.h, строка 32 · prototype

```
void FGoogleARCoreXRCamera::UpdateCameraYCbCrConversion(IYCbCrConversionQuery * NewYCbCrConversionQuery)
```

[Разбор связанной реализации](symbols-0592.md#sym-591463)

<a id="sym-591476"></a>

## FGoogleARCoreXRTrackingSystem::GetInstance

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 22 · function

```
FGoogleARCoreXRTrackingSystem * FGoogleARCoreXRTrackingSystem::GetInstance()
```

AST · строки 22–30

```
24 Если (GEngine->XRSystem.IsValid() && (GEngine->XRSystem->GetSystemName() == ARCoreSystemName))
26   Возвращает static_cast<FGoogleARCoreXRTrackingSystem*>(GEngine->XRSystem.Get())
29 Возвращает nullptr
```

<a id="sym-591477"></a>

## FGoogleARCoreXRTrackingSystem::FGoogleARCoreXRTrackingSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 32 · function

```
FGoogleARCoreXRTrackingSystem::FGoogleARCoreXRTrackingSystem()
```

AST · строки 32–50

```
33 Инициализирует — : FXRTrackingSystemBase(this) , ARCoreDeviceInstance(nullptr) , bMatchDeviceCameraFOV(false) , bEnablePassthroughCameraRendering(false) , bHasValidPose(false) , CachedPosition(FVector::ZeroVector) , CachedOrientation(FQuat::Identity) , DeltaControlRotation(FRotator::ZeroRotator) , DeltaControlOrientation(FQuat::Identity) , LightEstimate(nullptr) , EventManager(nullptr)
45 Вызывает UE_LOGF(LogGoogleARCoreTrackingSystem, Log, "Creating GoogleARCore Tracking System.")
46 Записывает в ARCoreDeviceInstance значение FGoogleARCoreDevice::GetInstance()
47 Вызывает check(ARCoreDeviceInstance)
49 Вызывает IModularFeatures::Get().RegisterModularFeature(UGoogleARCoreDependencyHandler::GetModularFeatureName(), GetMutableDefault<UGoogleARCoreDependencyHandler>())
```

<a id="sym-591478"></a>

## FGoogleARCoreXRTrackingSystem::~FGoogleARCoreXRTrackingSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 52 · function

```
FGoogleARCoreXRTrackingSystem::~FGoogleARCoreXRTrackingSystem()
```

AST · строки 52–55

```
54 Вызывает IModularFeatures::Get().UnregisterModularFeature(UGoogleARCoreDependencyHandler::GetModularFeatureName(), GetMutableDefault<UGoogleARCoreDependencyHandler>())
```

<a id="sym-591479"></a>

## FGoogleARCoreXRTrackingSystem::GetSystemName

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 60 · function

```
FName FGoogleARCoreXRTrackingSystem::GetSystemName() const
```

AST · строки 60–63

```
62 Возвращает ARCoreSystemName
```

<a id="sym-591480"></a>

## FGoogleARCoreXRTrackingSystem::GetXRSystemFlags

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 65 · function

```
int32 FGoogleARCoreXRTrackingSystem::GetXRSystemFlags() const
```

AST · строки 65–68

```
67 Возвращает EXRSystemFlags::IsAR | EXRSystemFlags::IsTablet
```

<a id="sym-591481"></a>

## FGoogleARCoreXRTrackingSystem::IsHeadTrackingAllowed

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 70 · function

```
bool FGoogleARCoreXRTrackingSystem::IsHeadTrackingAllowed() const
```

AST · строки 70–78

```
72 Ветка препроцессора — #if PLATFORM_ANDROID
73   Возвращает FGoogleARCoreDevice::GetInstance()->GetSessionStatus().Status == EARSessionStatus::Running && FGoogleARCoreDevice::GetInstance()->GetARSystem()->GetSessionConfig().ShouldEnableCameraTracking()
75   Ветка препроцессора — #else
76     Возвращает false
```

<a id="sym-591482"></a>

## FGoogleARCoreXRTrackingSystem::GetCurrentPose

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 80 · function

```
bool FGoogleARCoreXRTrackingSystem::GetCurrentPose(int32 DeviceId,FQuat & OutOrientation,FVector & OutPosition)
```

AST · строки 80–92

```
82 Если (DeviceId == IXRTrackingSystem::HMDDeviceId && ARCoreDeviceInstance->GetIsARCoreSessionRunning())
84   Записывает в OutOrientation значение CachedOrientation
85   Записывает в OutPosition значение CachedPosition
86   Возвращает true
88 Иначе
90   Возвращает false
```

<a id="sym-591483"></a>

## FGoogleARCoreXRTrackingSystem::GetVersionString

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 94 · function

```
FString FGoogleARCoreXRTrackingSystem::GetVersionString() const
```

AST · строки 94–100

```
96 Объявляет — FString s = FString::Printf(TEXT("ARCoreHMD - %s, built %s, %s"), *FEngineVersion::Current().ToString(), UTF8_TO_TCHAR(__DATE__), UTF8_TO_TCHAR(__TIME__));
99 Возвращает s
```

<a id="sym-591484"></a>

## FGoogleARCoreXRTrackingSystem::EnumerateTrackedDevices

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 102 · function

```
bool FGoogleARCoreXRTrackingSystem::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type)
```

AST · строки 102–111

```
104 Если (Type == EXRTrackedDeviceType::Any || Type == EXRTrackedDeviceType::HeadMountedDisplay)
106   Объявляет — static const int32 DeviceId = IXRTrackingSystem::HMDDeviceId;
107   Вызывает OutDevices.Add(DeviceId)
108   Возвращает true
110 Возвращает false
```

<a id="sym-591485"></a>

## FGoogleARCoreXRTrackingSystem::OnStartGameFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 113 · function

```
bool FGoogleARCoreXRTrackingSystem::OnStartGameFrame(FWorldContext & WorldContext)
```

AST · строки 113–166

```
115 Вызывает SCOPE_CYCLE_COUNTER(STAT_OnStartGameFrame)
117 Если (auto World = WorldContext.World())
119   Вызывает ARCoreDeviceInstance->UpdateGameFrame(World)
122 Объявляет — FTransform CurrentPose;
123 Записывает в bHasValidPose значение false
124 Если (ARCoreDeviceInstance->GetIsARCoreSessionRunning())
126   Если (ARCoreDeviceInstance->GetTrackingState() == EGoogleARCoreTrackingState::Tracking || ARCoreDeviceInstance->GetIsFrontCameraSession())
128     Записывает в CurrentPose значение ARCoreDeviceInstance->GetLatestPose()
129     Обновляет CurrentPose операцией *= с GetARCompositionComponent()->GetAlignmentTransform()
130     Записывает в bHasValidPose значение true
131     Вызывает RefreshTrackingToWorldTransform(WorldContext)
134   Если (bHasValidPose)
136     Записывает в CachedOrientation значение CurrentPose.GetRotation()
137     Записывает в CachedPosition значение CurrentPose.GetTranslation()
140   Если (LightEstimate == nullptr)
142     Записывает в LightEstimate значение NewObject<UARBasicLightEstimate>()
144   Объявляет — FGoogleARCoreLightEstimate ARCoreLightEstimate = FGoogleARCoreDevice::GetInstance()->GetLatestLightEstimate();
145   Если (ARCoreLightEstimate.bIsValid)
147     Вызывает LightEstimate->SetLightEstimate(ARCoreLightEstimate.RGBScaleFactor, ARCoreLightEstimate.PixelIntensity)
149   Иначе
151     Записывает в LightEstimate значение nullptr
154   Если (auto Camera = GetARCoreCamera())
156     Объявляет — auto CameraYCbCrConversionQuery = ARCoreDeviceInstance->GetLastCameraYCbCrConversionQuery();
157     Вызывает Camera->UpdateCameraYCbCrConversion(CameraYCbCrConversionQuery)
159     Объявляет — auto CameraTexture = ARCoreDeviceInstance->GetLastCameraTexture();
160     Объявляет — auto DepthTexture = ARCoreDeviceInstance->GetDepthTexture();
161     Вызывает Camera->UpdateCameraTextures(CameraTexture, DepthTexture, bWantsDepthOcclusion)
165 Возвращает true
```

<a id="sym-591486"></a>

## FGoogleARCoreXRTrackingSystem::GetARCoreCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 168 · function

```
FGoogleARCoreXRCamera * FGoogleARCoreXRTrackingSystem::GetARCoreCamera()
```

AST · строки 168–171

```
170 Возвращает static_cast<FGoogleARCoreXRCamera*>(GetXRCamera().Get())
```

<a id="sym-591487"></a>

## FGoogleARCoreXRTrackingSystem::ConfigARCoreXRCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 173 · function

```
void FGoogleARCoreXRTrackingSystem::ConfigARCoreXRCamera(bool bInMatchDeviceCameraFOV,bool bInEnablePassthroughCameraRendering)
```

AST · строки 173–182

```
175 Записывает в bMatchDeviceCameraFOV значение bInMatchDeviceCameraFOV
176 Записывает в bEnablePassthroughCameraRendering значение bInEnablePassthroughCameraRendering
178 Если (auto Camera = GetARCoreCamera())
180   Вызывает Camera->ConfigXRCamera(bEnablePassthroughCameraRendering, bEnablePassthroughCameraRendering)
```

<a id="sym-591488"></a>

## FGoogleARCoreXRTrackingSystem::EnableColorCameraRendering

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 185 · function

```
void FGoogleARCoreXRTrackingSystem::EnableColorCameraRendering(bool bInEnablePassthroughCameraRendering)
```

AST · строки 185–192

```
187 Записывает в bEnablePassthroughCameraRendering значение bInEnablePassthroughCameraRendering
188 Если (auto Camera = GetARCoreCamera())
190   Вызывает Camera->ConfigXRCamera(bEnablePassthroughCameraRendering, bEnablePassthroughCameraRendering)
```

<a id="sym-591489"></a>

## FGoogleARCoreXRTrackingSystem::GetColorCameraRenderingEnabled

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 194 · function

```
bool FGoogleARCoreXRTrackingSystem::GetColorCameraRenderingEnabled()
```

AST · строки 194–197

```
196 Возвращает bEnablePassthroughCameraRendering
```

<a id="sym-591490"></a>

## FGoogleARCoreXRTrackingSystem::GetWorldToMetersScale

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 199 · function

```
float FGoogleARCoreXRTrackingSystem::GetWorldToMetersScale() const
```

AST · строки 199–208

```
201 Если (IsInGameThread() && GWorld != nullptr)
203   Возвращает GWorld->GetWorldSettings()->WorldToMeters
207 Возвращает 100.0f
```

<a id="sym-591491"></a>

## FGoogleARCoreXRTrackingSystem::GetARSessionRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 210 · function

```
void * FGoogleARCoreXRTrackingSystem::GetARSessionRawPointer()
```

AST · строки 210–217

```
212 Ветка препроцессора — #if PLATFORM_ANDROID
213   Возвращает static_cast<void*>(FGoogleARCoreDevice::GetInstance()->GetARSessionRawPointer())
215 Вызывает ensureAlwaysMsgf(false, TEXT("FGoogleARCoreXRTrackingSystem::GetARSessionRawPointer is unimplemented on current platform."))
216 Возвращает nullptr
```

<a id="sym-591492"></a>

## FGoogleARCoreXRTrackingSystem::GetGameThreadARFrameRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 219 · function

```
void * FGoogleARCoreXRTrackingSystem::GetGameThreadARFrameRawPointer()
```

AST · строки 219–226

```
221 Ветка препроцессора — #if PLATFORM_ANDROID
222   Возвращает static_cast<void*>(FGoogleARCoreDevice::GetInstance()->GetGameThreadARFrameRawPointer())
224 Вызывает ensureAlwaysMsgf(false, TEXT("FGoogleARCoreXRTrackingSystem::GetARSessionRawPointer is unimplemented on current platform."))
225 Возвращает nullptr
```

<a id="sym-591493"></a>

## FGoogleARCoreXRTrackingSystem::GetEventManager

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 228 · function

```
UGoogleARCoreEventManager * FGoogleARCoreXRTrackingSystem::GetEventManager()
```

AST · строки 228–235

```
230 Если (EventManager == nullptr)
232   Записывает в EventManager значение NewObject<UGoogleARCoreEventManager>()
234 Возвращает EventManager
```

<a id="sym-591494"></a>

## FGoogleARCoreXRTrackingSystem::OnARSystemInitialized

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 237 · function

```
void FGoogleARCoreXRTrackingSystem::OnARSystemInitialized()
```

AST · строки 237–240

```
238 Пустое тело функции.
```

<a id="sym-591495"></a>

## FGoogleARCoreXRTrackingSystem::OnGetTrackingQuality

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 242 · function

```
EARTrackingQuality FGoogleARCoreXRTrackingSystem::OnGetTrackingQuality() const
```

AST · строки 242–250

```
244 Если (!bHasValidPose)
246   Возвращает EARTrackingQuality::NotTracking
249 Возвращает EARTrackingQuality::OrientationAndPosition
```

<a id="sym-591496"></a>

## FGoogleARCoreXRTrackingSystem::OnGetTrackingQualityReason

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 253 · function

```
EARTrackingQualityReason FGoogleARCoreXRTrackingSystem::OnGetTrackingQualityReason() const
```

AST · строки 253–286

```
255 Объявляет — EGoogleARCoreTrackingFailureReason GoogleARFailureReason = FGoogleARCoreDevice::GetInstance()->GetTrackingFailureReason();
258 Объявляет — EARTrackingQualityReason TrackingQualityReason;
261 Выбор ветви — switch (GoogleARFailureReason)
263   Ветка EGoogleARCoreTrackingFailureReason::None
264     Записывает в TrackingQualityReason значение EARTrackingQualityReason::None
265     Выходит из ближайшего цикла или switch — break;
267   Ветка EGoogleARCoreTrackingFailureReason::BadState
268     Записывает в TrackingQualityReason значение EARTrackingQualityReason::BadState
269     Выходит из ближайшего цикла или switch — break;
271   Ветка EGoogleARCoreTrackingFailureReason::InsufficientLight
272     Записывает в TrackingQualityReason значение EARTrackingQualityReason::InsufficientLight
273     Выходит из ближайшего цикла или switch — break;
275   Ветка EGoogleARCoreTrackingFailureReason::ExcessiveMotion
276     Записывает в TrackingQualityReason значение EARTrackingQualityReason::ExcessiveMotion
277     Выходит из ближайшего цикла или switch — break;
279   Ветка default
280   Ветка EGoogleARCoreTrackingFailureReason::InsufficientFeatures
281     Записывает в TrackingQualityReason значение EARTrackingQualityReason::InsufficientFeatures
282     Выходит из ближайшего цикла или switch — break;
285 Возвращает TrackingQualityReason
```

<a id="sym-591497"></a>

## FGoogleARCoreXRTrackingSystem::IsARAvailable

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 288 · function

```
bool FGoogleARCoreXRTrackingSystem::IsARAvailable() const
```

AST · строки 288–291

```
290 Возвращает FGoogleARCoreDevice::GetInstance()->CheckARCoreAPKAvailability() == EGoogleARCoreAvailability::SupportedInstalled
```

<a id="sym-591498"></a>

## FGoogleARCoreXRTrackingSystem::OnStartARSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 294 · function

```
void FGoogleARCoreXRTrackingSystem::OnStartARSession(UARSessionConfig * SessionConfig)
```

AST · строки 294–298

```
296 Вызывает FGoogleARCoreDevice::GetInstance()->StartARCoreSessionRequest(SessionConfig)
297 Записывает в bWantsDepthOcclusion значение SessionConfig->bUseSceneDepthForOcclusion
```

<a id="sym-591499"></a>

## FGoogleARCoreXRTrackingSystem::OnPauseARSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 300 · function

```
void FGoogleARCoreXRTrackingSystem::OnPauseARSession()
```

AST · строки 300–303

```
302 Вызывает FGoogleARCoreDevice::GetInstance()->PauseARCoreSession()
```

<a id="sym-591500"></a>

## FGoogleARCoreXRTrackingSystem::OnStopARSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 305 · function

```
void FGoogleARCoreXRTrackingSystem::OnStopARSession()
```

AST · строки 305–309

```
307 Вызывает FGoogleARCoreDevice::GetInstance()->PauseARCoreSession()
308 Вызывает FGoogleARCoreDevice::GetInstance()->ResetARCoreSession()
```

<a id="sym-591501"></a>

## FGoogleARCoreXRTrackingSystem::OnGetARSessionStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 311 · function

```
FARSessionStatus FGoogleARCoreXRTrackingSystem::OnGetARSessionStatus() const
```

AST · строки 311–314

```
313 Возвращает FGoogleARCoreDevice::GetInstance()->GetSessionStatus()
```

<a id="sym-591502"></a>

## FGoogleARCoreXRTrackingSystem::OnSetAlignmentTransform

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 316 · function

```
void FGoogleARCoreXRTrackingSystem::OnSetAlignmentTransform(const FTransform & InAlignmentTransform)
```

AST · строки 316–331

```
318 Объявляет — const FTransform& NewAlignmentTransform = InAlignmentTransform;
320 Объявляет — TArray<UARTrackedGeometry*> AllTrackedGeometries = GetARCompositionComponent()->GetAllTrackedGeometries();
321 Перебор — for (UARTrackedGeometry* TrackedGeometry : AllTrackedGeometries)
323   Вызывает TrackedGeometry->UpdateAlignmentTransform(NewAlignmentTransform)
326 Объявляет — TArray<UARPin*> AllARPins = GetARCompositionComponent()->GetAllPins();
327 Перебор — for (UARPin* SomePin : AllARPins)
329   Вызывает SomePin->UpdateAlignmentTransform(NewAlignmentTransform)
```

<a id="sym-591503"></a>

## ConvertToGoogleARCoreTraceChannels

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 333 · function

```
EGoogleARCoreLineTraceChannel ConvertToGoogleARCoreTraceChannels(EARLineTraceChannels TraceChannels)
```

AST · строки 333–353

```
335 Объявляет — EGoogleARCoreLineTraceChannel ARCoreTraceChannels = EGoogleARCoreLineTraceChannel::None;
336 Если (!!(TraceChannels & EARLineTraceChannels::FeaturePoint))
338   Записывает в ARCoreTraceChannels значение ARCoreTraceChannels | EGoogleARCoreLineTraceChannel::FeaturePoint
340 Если (!!(TraceChannels & EARLineTraceChannels::GroundPlane))
342   Записывает в ARCoreTraceChannels значение ARCoreTraceChannels | EGoogleARCoreLineTraceChannel::InfinitePlane
344 Если (!!(TraceChannels & EARLineTraceChannels::PlaneUsingBoundaryPolygon))
346   Записывает в ARCoreTraceChannels значение ARCoreTraceChannels | EGoogleARCoreLineTraceChannel::PlaneUsingBoundaryPolygon
348 Если (!!(TraceChannels & EARLineTraceChannels::PlaneUsingExtent))
350   Записывает в ARCoreTraceChannels значение ARCoreTraceChannels | EGoogleARCoreLineTraceChannel::PlaneUsingExtent
352 Возвращает ARCoreTraceChannels
```

<a id="sym-591504"></a>

## FGoogleARCoreXRTrackingSystem::OnLineTraceTrackedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 355 · function

```
TArray<FARTraceResult> FGoogleARCoreXRTrackingSystem::OnLineTraceTrackedObjects(const FVector2D ScreenCoord,EARLineTraceChannels TraceChannels)
```

AST · строки 355–360

```
357 Объявляет — TArray<FARTraceResult> OutHitResults;
358 Вызывает FGoogleARCoreDevice::GetInstance()->ARLineTrace(ScreenCoord, ConvertToGoogleARCoreTraceChannels(TraceChannels), OutHitResults)
359 Возвращает OutHitResults
```

<a id="sym-591505"></a>

## FGoogleARCoreXRTrackingSystem::OnLineTraceTrackedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 362 · function

```
TArray<FARTraceResult> FGoogleARCoreXRTrackingSystem::OnLineTraceTrackedObjects(const FVector Start,const FVector End,EARLineTraceChannels TraceChannels)
```

AST · строки 362–367

```
364 Объявляет — TArray<FARTraceResult> OutHitResults;
365 Вызывает FGoogleARCoreDevice::GetInstance()->ARLineTrace(Start, End, ConvertToGoogleARCoreTraceChannels(TraceChannels), OutHitResults)
366 Возвращает OutHitResults
```

<a id="sym-591506"></a>

## FGoogleARCoreXRTrackingSystem::OnGetAllTrackedGeometries

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 369 · function

```
TArray<UARTrackedGeometry * > FGoogleARCoreXRTrackingSystem::OnGetAllTrackedGeometries() const
```

AST · строки 369–374

```
371 Объявляет — TArray<UARTrackedGeometry*> AllTrackedGeometry;
372 Вызывает FGoogleARCoreDevice::GetInstance()->GetAllTrackables<UARTrackedGeometry>(AllTrackedGeometry)
373 Возвращает AllTrackedGeometry
```

<a id="sym-591507"></a>

## FGoogleARCoreXRTrackingSystem::OnGetAllPins

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 376 · function

```
TArray<UARPin * > FGoogleARCoreXRTrackingSystem::OnGetAllPins() const
```

AST · строки 376–381

```
378 Объявляет — TArray<UARPin*> AllARPins;
379 Вызывает FGoogleARCoreDevice::GetInstance()->GetAllARPins(AllARPins)
380 Возвращает AllARPins
```

<a id="sym-591508"></a>

## FGoogleARCoreXRTrackingSystem::OnIsTrackingTypeSupported

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 383 · function

```
bool FGoogleARCoreXRTrackingSystem::OnIsTrackingTypeSupported(EARSessionType SessionType) const
```

AST · строки 383–386

```
385 Возвращает FGoogleARCoreDevice::GetInstance()->GetIsTrackingTypeSupported(SessionType)
```

<a id="sym-591509"></a>

## FGoogleARCoreXRTrackingSystem::OnGetCurrentLightEstimate

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 388 · function

```
UARLightEstimate * FGoogleARCoreXRTrackingSystem::OnGetCurrentLightEstimate() const
```

AST · строки 388–391

```
390 Возвращает LightEstimate
```

<a id="sym-591510"></a>

## FGoogleARCoreXRTrackingSystem::FindARPinByComponent

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 393 · function

```
UARPin * FGoogleARCoreXRTrackingSystem::FindARPinByComponent(const USceneComponent * Component) const
```

AST · строки 393–406

```
395 Объявляет — TArray<UARPin*> Pins;
396 Вызывает FGoogleARCoreDevice::GetInstance()->GetAllARPins(Pins)
397 Перебор — for (UARPin* Pin : Pins)
399   Если (Pin->GetPinnedComponent() == Component)
401     Возвращает Pin
405 Возвращает nullptr
```

<a id="sym-591511"></a>

## FGoogleARCoreXRTrackingSystem::OnPinComponent

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 408 · function

```
UARPin * FGoogleARCoreXRTrackingSystem::OnPinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry,const FName DebugName)
```

AST · строки 408–414

```
410 Объявляет — UARPin* NewARPin = nullptr;
412 Вызывает FGoogleARCoreDevice::GetInstance()->CreateARPin(PinToWorldTransform, TrackedGeometry, ComponentToPin, DebugName, NewARPin)
413 Возвращает NewARPin
```

<a id="sym-591512"></a>

## FGoogleARCoreXRTrackingSystem::OnRemovePin

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 416 · function

```
void FGoogleARCoreXRTrackingSystem::OnRemovePin(UARPin * PinToRemove)
```

AST · строки 416–419

```
418 Вызывает FGoogleARCoreDevice::GetInstance()->RemoveARPin(PinToRemove)
```

<a id="sym-591513"></a>

## FGoogleARCoreXRTrackingSystem::OnTryGetOrCreatePinForNativeResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 421 · function

```
bool FGoogleARCoreXRTrackingSystem::OnTryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InPinName,UARPin * & OutPin)
```

AST · строки 421–424

```
423 Возвращает FGoogleARCoreDevice::GetInstance()->TryGetOrCreatePinForNativeResource(InNativeResource, InPinName, OutPin)
```

<a id="sym-591514"></a>

## CreateTempARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 426 · function

```
TSharedPtr<FGoogleARCoreSession> CreateTempARCoreSession(EARSessionType SessionType)
```

AST · строки 426–434

```
428 Если (SessionType == EARSessionType::None)
430   Возвращает nullptr
433 Возвращает FGoogleARCoreSession::CreateARCoreSession()
```

<a id="sym-591515"></a>

## FGoogleARCoreXRTrackingSystem::OnGetSupportedVideoFormats

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 436 · function

```
TArray<FARVideoFormat> FGoogleARCoreXRTrackingSystem::OnGetSupportedVideoFormats(EARSessionType SessionType) const
```

AST · строки 436–464

```
438 Если (SessionType == EARSessionType::None)
440   Возвращает {}
445 Объявляет — auto NewARCoreSession = CreateTempARCoreSession(SessionType);
446 Если (NewARCoreSession && NewARCoreSession->GetSessionCreateStatus() == EGoogleARCoreAPIStatus::AR_SUCCESS)
448   Объявляет — TArray<FGoogleARCoreCameraConfig> SupportedCameraConfig = NewARCoreSession->GetSupportedCameraConfig(SessionType == EARSessionType::Face ? EGoogleARCoreCameraFacing::Back : EGoogleARCoreCameraFacing::Front);
450   Объявляет — TArray<FARVideoFormat> VideoFormats;
452   Перебор — for (const FGoogleARCoreCameraConfig& CameraConfig : SupportedCameraConfig) //-V1078 // Array always empty on non-android, but this code only actually runs on android.
457     Вызывает VideoFormats.AddUnique({ CameraConfig.GetMaxFPS(), CameraConfig.CameraTextureResolution.X, CameraConfig.CameraTextureResolution.Y })
460   Возвращает VideoFormats
463 Возвращает {}
```

<a id="sym-591516"></a>

## FGoogleARCoreXRTrackingSystem::OnGetPointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 466 · function

```
TArray<FVector> FGoogleARCoreXRTrackingSystem::OnGetPointCloud() const
```

AST · строки 466–486

```
468 Объявляет — TArray<FVector> PointCloudPoints;
469 Объявляет — UGoogleARCorePointCloud* LatestPointCloud = nullptr;
470 Если (!(FGoogleARCoreDevice::GetInstance()->GetLatestPointCloud(LatestPointCloud) == EGoogleARCoreFunctionStatus::Success))
472   Возвращает PointCloudPoints
475 Ветка препроцессора — #if PLATFORM_ANDROID //Static analysis complains that i is always < 0, because GetPointNum returns 0 on non-android platforms
476   Цикл — for(int i=0; i<LatestPointCloud->GetPointNum(); i++)
478     Объявляет — FVector Point = FVector::ZeroVector;
479     Объявляет — float Confident = 0;
480     Вызывает LatestPointCloud->GetPoint(i, Point, Confident)
481     Вызывает PointCloudPoints.Add(Point)
485 Возвращает PointCloudPoints
```

<a id="sym-591517"></a>

## FGoogleARCoreXRTrackingSystem::OnAddRuntimeCandidateImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 488 · function

```
bool FGoogleARCoreXRTrackingSystem::OnAddRuntimeCandidateImage(UARSessionConfig * SessionConfig,UTexture2D * CandidateTexture,FString FriendlyName,float PhysicalWidth)
```

AST · строки 488–530

```
490 Объявляет — EPixelFormat PixelFormat = CandidateTexture->GetPixelFormat();
492 Если (PixelFormat == EPixelFormat::PF_B8G8R8A8 || PixelFormat == EPixelFormat::PF_G8)
494   Вызывает ensure(CandidateTexture->GetNumMips() > 0)
495   Объявляет — FTexture2DMipMap* Mip0 = &CandidateTexture->GetPlatformData()->Mips[0];
496   Объявляет — FByteBulkData* RawImageData = &Mip0->BulkData;
498   Объявляет — int ImageWidth = CandidateTexture->GetSizeX();
499   Объявляет — int ImageHeight = CandidateTexture->GetSizeY();
501   Объявляет — TArray<uint8> GrayscaleBuffer;
502   Объявляет — int PixelNum = ImageWidth * ImageHeight;
503   Объявляет — uint8* RawBytes = static_cast<uint8*>(RawImageData->Lock(LOCK_READ_ONLY));
504   Если (PixelFormat == EPixelFormat::PF_B8G8R8A8)
506     Вызывает GrayscaleBuffer.SetNumUninitialized(PixelNum)
507     Вызывает ensureMsgf(RawImageData->GetBulkDataSize() == ImageWidth * ImageHeight * 4, TEXT("Unsupported texture data when adding runtime candidate image."))
509     Цикл — for (int i = 0; i < PixelNum; i++)
511       Объявляет — uint8 R = RawBytes[i * 4 + 2];
512       Объявляет — uint8 G = RawBytes[i * 4 + 1];
513       Объявляет — uint8 B = RawBytes[i * 4];
514       Записывает в GrayscaleBuffer[i] значение 0.2126 * R + 0.7152 * G + 0.0722 * B
517   Иначе
519     Вызывает ensureMsgf(RawImageData->GetBulkDataSize() == ImageWidth * ImageHeight, TEXT("Unsupported texture data when adding runtime candidate image."))
521     Записывает в GrayscaleBuffer значение TArray<uint8>(RawBytes, PixelNum)
523   Вызывает RawImageData->Unlock()
524   Возвращает AddRuntimeGrayscaleImage(SessionConfig, GrayscaleBuffer, ImageWidth, ImageHeight, FriendlyName, PhysicalWidth)
528 Вызывает UE_LOGF(LogGoogleARCoreTrackingSystem, Warning, "Failed to add runtime candidate image: Unsupported texture format: %ls. ARCore only support PF_B8G8R8A8 or PF_G8 for now for adding runtime candidate image in ARCore", GetPixelFormatString(PixelFormat))
529 Возвращает false
```

<a id="sym-591518"></a>

## FGoogleARCoreXRTrackingSystem::AddRuntimeGrayscaleImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 532 · function

```
bool FGoogleARCoreXRTrackingSystem::AddRuntimeGrayscaleImage(UARSessionConfig * SessionConfig,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString FriendlyName,float PhysicalWidth)
```

AST · строки 532–536

```
534 Возвращает FGoogleARCoreDevice::GetInstance()->AddRuntimeCandidateImage(SessionConfig, ImageGrayscalePixels, ImageWidth, ImageHeight, FriendlyName, PhysicalWidth)
```

<a id="sym-591519"></a>

## FGoogleARCoreXRTrackingSystem::AddReferencedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 538 · function

```
void FGoogleARCoreXRTrackingSystem::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 538–549

```
540 Если (LightEstimate != nullptr)
542   Вызывает Collector.AddReferencedObject(LightEstimate)
545 Если (EventManager != nullptr)
547   Вызывает Collector.AddReferencedObject(EventManager)
```

<a id="sym-591520"></a>

## FGoogleARCoreXRTrackingSystem::GetXRCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 551 · function

```
TSharedPtr<class IXRCamera,ESPMode::ThreadSafe> FGoogleARCoreXRTrackingSystem::GetXRCamera(int32 DeviceId)
```

AST · строки 551–561

```
553 Вызывает check(DeviceId == HMDDeviceId)
556 Если (!XRCamera.IsValid() && IsInGameThread())
558   Записывает в XRCamera значение FSceneViewExtensions::NewExtension<FGoogleARCoreXRCamera>(*this, DeviceId)
560 Возвращает XRCamera
```

<a id="sym-591521"></a>

## FGoogleARCoreXRTrackingSystem::OnTrackableAdded

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 563 · function

```
void FGoogleARCoreXRTrackingSystem::OnTrackableAdded(UARTrackedGeometry * InTrackedGeometry)
```

AST · строки 563–570

```
565 Если (ensure(InTrackedGeometry))
567   Вызывает UE_LOGF(LogGoogleARCoreTrackingSystem, Log, "OnTrackableAdded: %ls %ls", *InTrackedGeometry->GetName(), *InTrackedGeometry->GetDebugName().ToString())
568   Вызывает TriggerOnTrackableAddedDelegates(InTrackedGeometry)
```

<a id="sym-591522"></a>

## FGoogleARCoreXRTrackingSystem::OnTrackableUpdated

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 572 · function

```
void FGoogleARCoreXRTrackingSystem::OnTrackableUpdated(UARTrackedGeometry * InTrackedGeometry)
```

AST · строки 572–578

```
574 Если (ensure(InTrackedGeometry))
576   Вызывает TriggerOnTrackableUpdatedDelegates(InTrackedGeometry)
```

<a id="sym-591523"></a>

## FGoogleARCoreXRTrackingSystem::OnTrackableRemoved

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 580 · function

```
void FGoogleARCoreXRTrackingSystem::OnTrackableRemoved(UARTrackedGeometry * InTrackedGeometry)
```

AST · строки 580–587

```
582 Если (ensure(InTrackedGeometry))
584   Вызывает UE_LOGF(LogGoogleARCoreTrackingSystem, Log, "OnTrackableRemoved: %ls %ls", *InTrackedGeometry->GetName(), *InTrackedGeometry->GetDebugName().ToString())
585   Вызывает TriggerOnTrackableRemovedDelegates(InTrackedGeometry)
```

<a id="sym-591524"></a>

## FGoogleARCoreXRTrackingSystem::OnGetARTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 589 · function

```
UARTexture * FGoogleARCoreXRTrackingSystem::OnGetARTexture(EARTextureType TextureType) const
```

AST · строки 589–601

```
591 Если (TextureType == EARTextureType::CameraImage)
593   Возвращает ARCoreDeviceInstance->GetLastCameraTexture()
595 Иначе
595   Если (TextureType == EARTextureType::SceneDepthMap)
597     Возвращает ARCoreDeviceInstance->GetDepthTexture()
600 Возвращает nullptr
```

<a id="sym-591525"></a>

## FGoogleARCoreXRTrackingSystem::OnGetCameraIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 603 · function

```
bool FGoogleARCoreXRTrackingSystem::OnGetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

AST · строки 603–607

```
605 Объявляет — const auto Result = FGoogleARCoreDevice::GetInstance()->GetCameraTextureIntrinsics(OutCameraIntrinsics);
606 Возвращает Result == EGoogleARCoreFunctionStatus::Success
```

<a id="sym-591526"></a>

## FGoogleARCoreXRTrackingSystem::OnIsSessionTrackingFeatureSupported

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.cpp, строка 609 · function

```
bool FGoogleARCoreXRTrackingSystem::OnIsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature) const
```

AST · строки 609–629

```
611 Ветка препроцессора — #if PLATFORM_ANDROID
612   Если (SessionTrackingFeature == EARSessionTrackingFeature::SceneDepth)
614     Объявляет — auto NewARCoreSession = CreateTempARCoreSession(SessionType);
615     Если (NewARCoreSession && NewARCoreSession->GetSessionCreateStatus() == EGoogleARCoreAPIStatus::AR_SUCCESS)
617       Если (auto SessionHandle = NewARCoreSession->GetHandle())
619         Объявляет — int32_t bSupported = 0;
620         Вызывает ArSession_isDepthModeSupported(SessionHandle, AR_DEPTH_MODE_AUTOMATIC, &bSupported)
621         Возвращает bSupported != 0
628 Возвращает false
```

<a id="sym-591527"></a>

## FGoogleARCoreXRTrackingSystem::GetInstance

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 22 · prototype

```
FGoogleARCoreXRTrackingSystem * FGoogleARCoreXRTrackingSystem::GetInstance()
```

[Разбор связанной реализации](symbols-0592.md#sym-591476)

<a id="sym-591528"></a>

## FGoogleARCoreXRTrackingSystem::FGoogleARCoreXRTrackingSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 24 · prototype

```
FGoogleARCoreXRTrackingSystem::FGoogleARCoreXRTrackingSystem()
```

[Разбор связанной реализации](symbols-0592.md#sym-591477)

<a id="sym-591529"></a>

## FGoogleARCoreXRTrackingSystem::~FGoogleARCoreXRTrackingSystem

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 25 · prototype

```
FGoogleARCoreXRTrackingSystem::~FGoogleARCoreXRTrackingSystem()
```

[Разбор связанной реализации](symbols-0592.md#sym-591478)

<a id="sym-591530"></a>

## FGoogleARCoreXRTrackingSystem::ConfigARCoreXRCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 28 · prototype

```
void FGoogleARCoreXRTrackingSystem::ConfigARCoreXRCamera(bool bMatchCameraFOV,bool bEnablePassthroughRendering)
```

[Разбор связанной реализации](symbols-0592.md#sym-591487)

Комментарий исходника

```
FGoogleARCoreXRTrackingSystem Class Method
```

<a id="sym-591531"></a>

## FGoogleARCoreXRTrackingSystem::EnableColorCameraRendering

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 29 · prototype

```
void FGoogleARCoreXRTrackingSystem::EnableColorCameraRendering(bool bEnableColorCameraRnedering)
```

[Разбор связанной реализации](symbols-0592.md#sym-591488)

<a id="sym-591532"></a>

## FGoogleARCoreXRTrackingSystem::GetColorCameraRenderingEnabled

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 30 · prototype

```
bool FGoogleARCoreXRTrackingSystem::GetColorCameraRenderingEnabled()
```

[Разбор связанной реализации](symbols-0592.md#sym-591489)

<a id="sym-591533"></a>

## FGoogleARCoreXRTrackingSystem::GetSystemName

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 33 · prototype

```
FName FGoogleARCoreXRTrackingSystem::GetSystemName() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591479)

Комментарий исходника

```
IXRTrackingSystem
```

<a id="sym-591534"></a>

## FGoogleARCoreXRTrackingSystem::GetXRSystemFlags

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 34 · prototype

```
int32 FGoogleARCoreXRTrackingSystem::GetXRSystemFlags() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591480)

<a id="sym-591535"></a>

## FGoogleARCoreXRTrackingSystem::GetCurrentPose

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 35 · prototype

```
bool FGoogleARCoreXRTrackingSystem::GetCurrentPose(int32 DeviceId,FQuat & OutOrientation,FVector & OutPosition)
```

[Разбор связанной реализации](symbols-0592.md#sym-591482)

<a id="sym-591536"></a>

## FGoogleARCoreXRTrackingSystem::GetVersionString

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 36 · prototype

```
FString FGoogleARCoreXRTrackingSystem::GetVersionString() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591483)

<a id="sym-591537"></a>

## FGoogleARCoreXRTrackingSystem::EnumerateTrackedDevices

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 37 · prototype

```
bool FGoogleARCoreXRTrackingSystem::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type=EXRTrackedDeviceType::Any)
```

[Разбор связанной реализации](symbols-0592.md#sym-591484)

<a id="sym-591538"></a>

## FGoogleARCoreXRTrackingSystem::GetXRCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 38 · prototype

```
TSharedPtr<class IXRCamera,ESPMode::ThreadSafe> FGoogleARCoreXRTrackingSystem::GetXRCamera(int32 DeviceId=HMDDeviceId)
```

[Разбор связанной реализации](symbols-0592.md#sym-591520)

<a id="sym-591539"></a>

## FGoogleARCoreXRTrackingSystem::IsHeadTrackingAllowed

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 40 · prototype

```
bool FGoogleARCoreXRTrackingSystem::IsHeadTrackingAllowed() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591481)

Комментарий исходника

```
@todo : can I get rid of this? At least rename to IsCameraTracking / IsTrackingAllowed()
```

<a id="sym-591540"></a>

## FGoogleARCoreXRTrackingSystem::OnStartGameFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 41 · prototype

```
bool FGoogleARCoreXRTrackingSystem::OnStartGameFrame(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-0592.md#sym-591485)

<a id="sym-591541"></a>

## FGoogleARCoreXRTrackingSystem::ResetOrientationAndPosition

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 43 · function

```
void FGoogleARCoreXRTrackingSystem::ResetOrientationAndPosition(float yaw=0.f)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-591542"></a>

## FGoogleARCoreXRTrackingSystem::GetWorldToMetersScale

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 45 · prototype

```
float FGoogleARCoreXRTrackingSystem::GetWorldToMetersScale() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591490)

Комментарий исходника

```
@todo move this to some interface
```

<a id="sym-591543"></a>

## FGoogleARCoreXRTrackingSystem::GetARSessionRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 47 · prototype

```
void * FGoogleARCoreXRTrackingSystem::GetARSessionRawPointer()
```

[Разбор связанной реализации](symbols-0592.md#sym-591491)

<a id="sym-591544"></a>

## FGoogleARCoreXRTrackingSystem::GetGameThreadARFrameRawPointer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 48 · prototype

```
void * FGoogleARCoreXRTrackingSystem::GetGameThreadARFrameRawPointer()
```

[Разбор связанной реализации](symbols-0592.md#sym-591492)

<a id="sym-591545"></a>

## FGoogleARCoreXRTrackingSystem::GetEventManager

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 50 · prototype

```
UGoogleARCoreEventManager * FGoogleARCoreXRTrackingSystem::GetEventManager()
```

[Разбор связанной реализации](symbols-0592.md#sym-591493)

<a id="sym-591546"></a>

## FGoogleARCoreXRTrackingSystem::AddRuntimeGrayscaleImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 52 · prototype

```
bool FGoogleARCoreXRTrackingSystem::AddRuntimeGrayscaleImage(UARSessionConfig * SessionConfig,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString FriendlyName,float PhysicalWidth)
```

[Разбор связанной реализации](symbols-0592.md#sym-591518)

<a id="sym-591547"></a>

## FGoogleARCoreXRTrackingSystem::OnTrackableAdded

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 55 · prototype

```
void FGoogleARCoreXRTrackingSystem::OnTrackableAdded(UARTrackedGeometry * InTrackedGeometry)
```

[Разбор связанной реализации](symbols-0592.md#sym-591521)

<a id="sym-591548"></a>

## FGoogleARCoreXRTrackingSystem::OnTrackableUpdated

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 56 · prototype

```
void FGoogleARCoreXRTrackingSystem::OnTrackableUpdated(UARTrackedGeometry * InTrackedGeometry)
```

[Разбор связанной реализации](symbols-0592.md#sym-591522)

<a id="sym-591549"></a>

## FGoogleARCoreXRTrackingSystem::OnTrackableRemoved

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 57 · prototype

```
void FGoogleARCoreXRTrackingSystem::OnTrackableRemoved(UARTrackedGeometry * InTrackedGeometry)
```

[Разбор связанной реализации](symbols-0592.md#sym-591523)

<a id="sym-591550"></a>

## FGoogleARCoreXRTrackingSystem::IsARAvailable

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 61 · prototype

```
bool FGoogleARCoreXRTrackingSystem::IsARAvailable() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591497)

Комментарий исходника

```
IARSystemSupport
```

<a id="sym-591551"></a>

## FGoogleARCoreXRTrackingSystem::OnARSystemInitialized

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 62 · prototype

```
void FGoogleARCoreXRTrackingSystem::OnARSystemInitialized()
```

[Разбор связанной реализации](symbols-0592.md#sym-591494)

<a id="sym-591552"></a>

## FGoogleARCoreXRTrackingSystem::OnGetTrackingQuality

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 63 · prototype

```
EARTrackingQuality FGoogleARCoreXRTrackingSystem::OnGetTrackingQuality() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591495)

<a id="sym-591553"></a>

## FGoogleARCoreXRTrackingSystem::OnGetTrackingQualityReason

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 64 · prototype

```
EARTrackingQualityReason FGoogleARCoreXRTrackingSystem::OnGetTrackingQualityReason() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591496)

<a id="sym-591554"></a>

## FGoogleARCoreXRTrackingSystem::OnStartARSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 65 · prototype

```
void FGoogleARCoreXRTrackingSystem::OnStartARSession(UARSessionConfig * SessionConfig)
```

[Разбор связанной реализации](symbols-0592.md#sym-591498)

<a id="sym-591555"></a>

## FGoogleARCoreXRTrackingSystem::OnPauseARSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 66 · prototype

```
void FGoogleARCoreXRTrackingSystem::OnPauseARSession()
```

[Разбор связанной реализации](symbols-0592.md#sym-591499)

<a id="sym-591556"></a>

## FGoogleARCoreXRTrackingSystem::OnStopARSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 67 · prototype

```
void FGoogleARCoreXRTrackingSystem::OnStopARSession()
```

[Разбор связанной реализации](symbols-0592.md#sym-591500)

<a id="sym-591557"></a>

## FGoogleARCoreXRTrackingSystem::OnGetARSessionStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 68 · prototype

```
FARSessionStatus FGoogleARCoreXRTrackingSystem::OnGetARSessionStatus() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591501)

<a id="sym-591558"></a>

## FGoogleARCoreXRTrackingSystem::OnSetAlignmentTransform

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 69 · prototype

```
void FGoogleARCoreXRTrackingSystem::OnSetAlignmentTransform(const FTransform & InAlignmentTransform)
```

[Разбор связанной реализации](symbols-0592.md#sym-591502)

<a id="sym-591559"></a>

## FGoogleARCoreXRTrackingSystem::OnLineTraceTrackedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 70 · prototype

```
TArray<FARTraceResult> FGoogleARCoreXRTrackingSystem::OnLineTraceTrackedObjects(const FVector2D ScreenCoord,EARLineTraceChannels TraceChannels)
```

[Разбор связанной реализации](symbols-0592.md#sym-591504)

<a id="sym-591560"></a>

## FGoogleARCoreXRTrackingSystem::OnLineTraceTrackedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 71 · prototype

```
TArray<FARTraceResult> FGoogleARCoreXRTrackingSystem::OnLineTraceTrackedObjects(const FVector Start,const FVector End,EARLineTraceChannels TraceChannels)
```

[Разбор связанной реализации](symbols-0592.md#sym-591505)

<a id="sym-591561"></a>

## FGoogleARCoreXRTrackingSystem::OnGetAllTrackedGeometries

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 72 · prototype

```
TArray<UARTrackedGeometry * > FGoogleARCoreXRTrackingSystem::OnGetAllTrackedGeometries() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591506)

<a id="sym-591562"></a>

## FGoogleARCoreXRTrackingSystem::OnGetAllPins

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 73 · prototype

```
TArray<UARPin * > FGoogleARCoreXRTrackingSystem::OnGetAllPins() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591507)

<a id="sym-591563"></a>

## FGoogleARCoreXRTrackingSystem::OnIsTrackingTypeSupported

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 74 · prototype

```
bool FGoogleARCoreXRTrackingSystem::OnIsTrackingTypeSupported(EARSessionType SessionType) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591508)

<a id="sym-591564"></a>

## FGoogleARCoreXRTrackingSystem::OnGetCurrentLightEstimate

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 75 · prototype

```
UARLightEstimate * FGoogleARCoreXRTrackingSystem::OnGetCurrentLightEstimate() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591509)

<a id="sym-591565"></a>

## FGoogleARCoreXRTrackingSystem::FindARPinByComponent

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 77 · prototype

```
UARPin * FGoogleARCoreXRTrackingSystem::FindARPinByComponent(const USceneComponent * Component) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591510)

<a id="sym-591566"></a>

## FGoogleARCoreXRTrackingSystem::OnPinComponent

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 78 · prototype

```
UARPin * FGoogleARCoreXRTrackingSystem::OnPinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry=nullptr,const FName DebugName=NAME_None)
```

[Разбор связанной реализации](symbols-0592.md#sym-591511)

<a id="sym-591567"></a>

## FGoogleARCoreXRTrackingSystem::OnRemovePin

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 79 · prototype

```
void FGoogleARCoreXRTrackingSystem::OnRemovePin(UARPin * PinToRemove)
```

[Разбор связанной реализации](symbols-0592.md#sym-591512)

<a id="sym-591568"></a>

## FGoogleARCoreXRTrackingSystem::OnTryGetOrCreatePinForNativeResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 80 · prototype

```
bool FGoogleARCoreXRTrackingSystem::OnTryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InPinName,UARPin * & OutPin)
```

[Разбор связанной реализации](symbols-0592.md#sym-591513)

<a id="sym-591569"></a>

## FGoogleARCoreXRTrackingSystem::OnAddManualEnvironmentCaptureProbe

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 82 · function

```
bool FGoogleARCoreXRTrackingSystem::OnAddManualEnvironmentCaptureProbe(FVector Location,FVector Extent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-591570"></a>

## FGoogleARCoreXRTrackingSystem::OnGetCandidateObject

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 83 · function

```
TSharedPtr<FARGetCandidateObjectAsyncTask,ESPMode::ThreadSafe> FGoogleARCoreXRTrackingSystem::OnGetCandidateObject(FVector Location,FVector Extent) const
```

AST · строки 83–83

```
83 Возвращает TSharedPtr<FARGetCandidateObjectAsyncTask, ESPMode::ThreadSafe>()
```

<a id="sym-591571"></a>

## FGoogleARCoreXRTrackingSystem::OnSaveWorld

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 84 · function

```
TSharedPtr<FARSaveWorldAsyncTask,ESPMode::ThreadSafe> FGoogleARCoreXRTrackingSystem::OnSaveWorld() const
```

AST · строки 84–84

```
84 Возвращает TSharedPtr<FARSaveWorldAsyncTask, ESPMode::ThreadSafe>()
```

<a id="sym-591572"></a>

## FGoogleARCoreXRTrackingSystem::OnGetWorldMappingStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 86 · function

```
EARWorldMappingState FGoogleARCoreXRTrackingSystem::OnGetWorldMappingStatus() const
```

AST · строки 86–86

```
86 Возвращает EARWorldMappingState::StillMappingNotRelocalizable
```

<a id="sym-591573"></a>

## FGoogleARCoreXRTrackingSystem::OnGetSupportedVideoFormats

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 87 · prototype

```
TArray<FARVideoFormat> FGoogleARCoreXRTrackingSystem::OnGetSupportedVideoFormats(EARSessionType SessionType) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591515)

<a id="sym-591574"></a>

## FGoogleARCoreXRTrackingSystem::OnGetPointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 88 · prototype

```
TArray<FVector> FGoogleARCoreXRTrackingSystem::OnGetPointCloud() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591516)

<a id="sym-591575"></a>

## FGoogleARCoreXRTrackingSystem::OnGetARTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 89 · prototype

```
UARTexture * FGoogleARCoreXRTrackingSystem::OnGetARTexture(EARTextureType TextureType) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591524)

<a id="sym-591576"></a>

## FGoogleARCoreXRTrackingSystem::OnGetCameraIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 90 · prototype

```
bool FGoogleARCoreXRTrackingSystem::OnGetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591525)

<a id="sym-591577"></a>

## FGoogleARCoreXRTrackingSystem::OnIsSessionTrackingFeatureSupported

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 91 · prototype

```
bool FGoogleARCoreXRTrackingSystem::OnIsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591526)

<a id="sym-591578"></a>

## FGoogleARCoreXRTrackingSystem::OnAddRuntimeCandidateImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 94 · prototype

```
bool FGoogleARCoreXRTrackingSystem::OnAddRuntimeCandidateImage(UARSessionConfig * SessionConfig,UTexture2D * CandidateTexture,FString FriendlyName,float PhysicalWidth)
```

[Разбор связанной реализации](symbols-0592.md#sym-591517)

<a id="sym-591579"></a>

## FGoogleARCoreXRTrackingSystem::GetARCoreCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 96 · prototype

```
FGoogleARCoreXRCamera * FGoogleARCoreXRTrackingSystem::GetARCoreCamera()
```

[Разбор связанной реализации](symbols-0592.md#sym-591486)

<a id="sym-591580"></a>

## FGoogleARCoreXRTrackingSystem::AddReferencedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 100 · prototype

```
void FGoogleARCoreXRTrackingSystem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0592.md#sym-591519)

Комментарий исходника

```
~ FGCObject
```

<a id="sym-591581"></a>

## FGoogleARCoreXRTrackingSystem::GetReferencerName

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 101 · function

```
FString FGoogleARCoreXRTrackingSystem::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FGoogleARCoreXRTrackingSystem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает TEXT("FGoogleARCoreXRTrackingSystem")
```

<a id="sym-591582"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreXRTrackingSystem.h, строка 126 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGoogleARCoreTrackingSystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-591583"></a>

## GetNdkImageAPI

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/Ndk/NdkImageAPI.cpp, строка 11 · function

```
NdkImageAPI * GetNdkImageAPI()
```

AST · строки 11–41

```
13 Если (NDKImageAPIInstance != nullptr)
15   Возвращает NDKImageAPIInstance
18 Записывает в NDKImageAPIInstance значение new NdkImageAPI
20 Объявляет — void* LibHandle = dlopen("libmediandk.so", RTLD_NOW | RTLD_LOCAL);
21 Если (LibHandle == nullptr)
23   Вызывает UE_LOGF(LogGoogleARCore, Error, "Failed to load libmediandk.so")
26 Записывает в NDKImageAPIInstance->AImage_getHeight значение (AImage_getHeight_ptr)dlsym(LibHandle, "AImage_getHeight")
27 Записывает в NDKImageAPIInstance->AImage_getNumberOfPlanes значение (AImage_getNumberOfPlanes_ptr)dlsym(LibHandle, "AImage_getNumberOfPlanes")
28 Записывает в NDKImageAPIInstance->AImage_getPlaneData значение (AImage_getPlaneData_ptr)dlsym(LibHandle, "AImage_getPlaneData")
29 Записывает в NDKImageAPIInstance->AImage_getPlanePixelStride значение (AImage_getPlanePixelStride_ptr)dlsym(LibHandle, "AImage_getPlanePixelStride")
30 Записывает в NDKImageAPIInstance->AImage_getPlaneRowStride значение (AImage_getPlaneRowStride_ptr)dlsym(LibHandle, "AImage_getPlaneRowStride")
31 Записывает в NDKImageAPIInstance->AImage_getWidth значение (AImage_getWidth_ptr)dlsym(LibHandle, "AImage_getWidth")
33 Вызывает check(NDKImageAPIInstance->AImage_getHeight != nullptr)
34 Вызывает check(NDKImageAPIInstance->AImage_getNumberOfPlanes != nullptr)
35 Вызывает check(NDKImageAPIInstance->AImage_getPlaneData != nullptr)
36 Вызывает check(NDKImageAPIInstance->AImage_getPlanePixelStride != nullptr)
37 Вызывает check(NDKImageAPIInstance->AImage_getPlaneRowStride != nullptr)
38 Вызывает check(NDKImageAPIInstance->AImage_getWidth != nullptr)
40 Возвращает NDKImageAPIInstance
```

<a id="sym-591584"></a>

## GetNdkImageAPI

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/Ndk/NdkImageAPI.h, строка 28 · prototype

```
NdkImageAPI * GetNdkImageAPI()
```

[Разбор связанной реализации](symbols-0592.md#sym-591583)

<a id="sym-591585"></a>

## RunSessionCreateTest

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/Tests/GoogleARCoreAPITest.cpp, строка 8 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGoogleARCoreAPITest,"GoogleARCore.APITest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)void RunSessionCreateTest(FAutomationTestBase & Test)
```

AST · строки 8–16

```
10 Объявляет — TSharedPtr<FGoogleARCoreSession> ARCoreSession = FGoogleARCoreSession::CreateARCoreSession();
11 Вызывает Test.TestNotNull("LatestFrame", ARCoreSession->GetLatestFrame())
12 Вызывает Test.TestNotNull("UObjectManager", ARCoreSession->GetUObjectManager())
14 Объявляет — const FGoogleARCoreFrame* LatestFrame = ARCoreSession->GetLatestFrame();
15 Вызывает Test.TestEqual("LatestFrameTrackingState", LatestFrame->GetCameraTrackingState(), EGoogleARCoreTrackingState::StoppedTracking)
```

<a id="sym-591586"></a>

## FGoogleARCoreAPITest::RunTest

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/Tests/GoogleARCoreAPITest.cpp, строка 18 · function

```
bool FGoogleARCoreAPITest::RunTest(const FString & Parameters)
```

AST · строки 18–23

```
20 Вызывает RunSessionCreateTest(*this)
22 Возвращает true
```

<a id="sym-591587"></a>

## FGoogleARCoreDummyTest::RunTest

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/Tests/GoogleARCoreDummyTest.cpp, строка 6 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGoogleARCoreDummyTest,"GoogleARCore.DummyTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGoogleARCoreDummyTest::RunTest(const FString & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6–9

```
8 Возвращает true
```

<a id="sym-591588"></a>

## UGoogleARCoreAugmentedFace::DebugDraw

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreAugmentedFace.h, строка 41 · prototype

```
void UGoogleARCoreAugmentedFace::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591155)

Комментарий исходника

```
Draws the face mesh wireframe using debug lines.
```

<a id="sym-591589"></a>

## UGoogleARCoreAugmentedFace::GetLocalToWorldTransformOfRegion

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreAugmentedFace.h, строка 47 · prototype

```
FTransform UGoogleARCoreAugmentedFace::GetLocalToWorldTransformOfRegion(EGoogleARCoreAugmentedFaceRegion Region)
```

[Разбор связанной реализации](symbols-0592.md#sym-591156)

Комментарий исходника

```
Returns the latest known local-to-world transform of the given face region.
```

<a id="sym-591590"></a>

## UGoogleARCoreAugmentedFace::GetLocalToTrackingTransformOfRegion

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreAugmentedFace.h, строка 53 · prototype

```
FTransform UGoogleARCoreAugmentedFace::GetLocalToTrackingTransformOfRegion(EGoogleARCoreAugmentedFaceRegion Region)
```

[Разбор связанной реализации](symbols-0592.md#sym-591157)

Комментарий исходника

```
Returns the latest known local-to-tracking transform of the given face region.
```

<a id="sym-591591"></a>

## UGoogleARCoreAugmentedFace::UpdateRegionTransforms

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreAugmentedFace.h, строка 56 · prototype

```
void UGoogleARCoreAugmentedFace::UpdateRegionTransforms(TMap<EGoogleARCoreAugmentedFaceRegion,FTransform> & InRegionLocalToTrackingTransforms)
```

[Разбор связанной реализации](symbols-0592.md#sym-591158)

<a id="sym-591592"></a>

## UGoogleARCoreAugmentedImage::DebugDraw

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreAugmentedImage.h, строка 29 · prototype

```
void UGoogleARCoreAugmentedImage::DebugDraw(UWorld * World,const FLinearColor & OutlineColor,float OutlineThickness,float PersistForSeconds=0.0f) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591159)

Комментарий исходника

```
Draw a box around the image, for debugging purposes.

@param World				World context object.
@param OutlineColor		Color of the lines.
@param OutlineThickness	Thickness of the lines.
@param PersistForSeconds	Number of seconds to keep the lines on-screen.
```

<a id="sym-591593"></a>

## UGoogleARCoreAugmentedImage::UpdateTrackedGeometry

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreAugmentedImage.h, строка 50 · prototype

```
void UGoogleARCoreAugmentedImage::UpdateTrackedGeometry(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FVector2D InEstimatedSize,UARCandidateImage * InDetectedImage,int32 InImageIndex,const FString & ImageName)
```

[Разбор связанной реализации](symbols-0592.md#sym-591160)

Комментарий исходника

```
Update the tracked object.

This is called by
FGoogleARCoreAugmentedImageResource::UpdateGeometryData() to
adjust the tracked position of the object.

@param InTrackingSystem				The AR system to use.
@param FrameNumber					The current frame number.
@param Timestamp						The current time stamp.
@param InLocalToTrackingTransform	Local to tracking space transformation.
@param InAlignmentTransform			Alignment transform.
@param InEstimatedSize				The estimated size of the object.
@param InDetectedImage				The image that was found, in Unreal's cross-platform augmente reality API.
@param InImageIndex					Which image in the augmented image database is being tracked.
@param ImageName						The name of the image being tracked.
```

<a id="sym-591594"></a>

## FGoogleARCoreAugmentedImageDatabaseEntry::FGoogleARCoreAugmentedImageDatabaseEntry

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreAugmentedImageDatabase.h, строка 45 · function

```
FGoogleARCoreAugmentedImageDatabaseEntry::FGoogleARCoreAugmentedImageDatabaseEntry()
```

AST · строки 45–48

```
46 Инициализирует — : ImageAsset(nullptr) , Width(0.0f)
48 Пустое тело функции.
```

<a id="sym-591595"></a>

## UGoogleARCoreAugmentedImageDatabase::Serialize

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreAugmentedImageDatabase.h, строка 68 · prototype

```
void UGoogleARCoreAugmentedImageDatabase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0592.md#sym-591161)

Комментарий исходника

```
Overridden serialization function.
```

<a id="sym-591596"></a>

## IGoogleARCoreBaseModule::Get

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreBaseModule.h, строка 23 · function

```
IGoogleARCoreBaseModule & IGoogleARCoreBaseModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< IGoogleARCoreBaseModule >("GoogleARCoreBase")
```

<a id="sym-591597"></a>

## IGoogleARCoreBaseModule::IsAvailable

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreBaseModule.h, строка 34 · function

```
bool IGoogleARCoreBaseModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("GoogleARCoreBase")
```

<a id="sym-591598"></a>

## UGoogleARCoreCameraImage::~UGoogleARCoreCameraImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreCameraImage.h, строка 19 · prototype

```
UGoogleARCoreCameraImage::~UGoogleARCoreCameraImage()
```

[Разбор связанной реализации](symbols-0592.md#sym-591171)

<a id="sym-591599"></a>

## UGoogleARCoreCameraImage::Release

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreCameraImage.h, строка 25 · prototype

```
void UGoogleARCoreCameraImage::Release()
```

[Разбор связанной реализации](symbols-0592.md#sym-591172)

Комментарий исходника

```
Explicitly release the ARCore resources owned by this object.
```

<a id="sym-591600"></a>

## UGoogleARCoreCameraImage::GetWidth

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreCameraImage.h, строка 33 · prototype

```
int32 UGoogleARCoreCameraImage::GetWidth() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591173)

Комментарий исходника

```
Get the width of the image in pixels.

@return The width.
```

<a id="sym-591601"></a>

## UGoogleARCoreCameraImage::GetHeight

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreCameraImage.h, строка 41 · prototype

```
int32 UGoogleARCoreCameraImage::GetHeight() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591174)

Комментарий исходника

```
Get the height of the image in pixels.

@return The height.
```

<a id="sym-591602"></a>

## UGoogleARCoreCameraImage::GetPlaneCount

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreCameraImage.h, строка 49 · prototype

```
int32 UGoogleARCoreCameraImage::GetPlaneCount() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591175)

Комментарий исходника

```
Get the number of data planes in the image.

@return The plane count.
```

<a id="sym-591603"></a>

## UGoogleARCoreCameraImage::GetPlaneData

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreCameraImage.h, строка 54 · prototype

```
const uint8 * UGoogleARCoreCameraImage::GetPlaneData(int32 Plane,int32 & PixelStride,int32 & RowStride,int32 & DataLength) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591176)

Комментарий исходника

```
Get the raw image data of a given plane.
```

<a id="sym-591604"></a>

## UGoogleARCoreCameraIntrinsics::GetFocalLength

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreCameraIntrinsics.h, строка 33 · prototype

```
void UGoogleARCoreCameraIntrinsics::GetFocalLength(float & OutFX,float & OutFY)
```

[Разбор связанной реализации](symbols-0592.md#sym-591177)

Комментарий исходника

```
Get the focal length in pixels.

@param OutFX  The focal length on the X axis.
@param OutFY  The focal length on the Y axis.
```

<a id="sym-591605"></a>

## UGoogleARCoreCameraIntrinsics::GetPrincipalPoint

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreCameraIntrinsics.h, строка 42 · prototype

```
void UGoogleARCoreCameraIntrinsics::GetPrincipalPoint(float & OutCX,float & OutCY)
```

[Разбор связанной реализации](symbols-0592.md#sym-591178)

Комментарий исходника

```
Get the principal point in pixels.

@param OutCX  The principle point on the X axis.
@param OutCY  The principle point the Y axis.
```

<a id="sym-591606"></a>

## UGoogleARCoreCameraIntrinsics::GetImageDimensions

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreCameraIntrinsics.h, строка 51 · prototype

```
void UGoogleARCoreCameraIntrinsics::GetImageDimensions(int32 & OutWidth,int32 & OutHeight)
```

[Разбор связанной реализации](symbols-0592.md#sym-591179)

Комментарий исходника

```
Get the image's width and height in pixels.

@param OutWidth   The width.
@param OutHeight  The height.
```

<a id="sym-591607"></a>

## UGoogleARCoreCameraIntrinsics::SetCameraIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreCameraIntrinsics.h, строка 53 · prototype

```
void UGoogleARCoreCameraIntrinsics::SetCameraIntrinsics(const FARCameraIntrinsics & InCameraIntrinsics)
```

[Разбор связанной реализации](symbols-0592.md#sym-591180)

<a id="sym-591608"></a>

## UGoogleARCoreSessionFunctionLibrary::AddRuntimeCandidateImageFromRawbytes

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreFunctionLibrary.h, строка 31 · prototype

```
UARCandidateImage * UGoogleARCoreSessionFunctionLibrary::AddRuntimeCandidateImageFromRawbytes(UARSessionConfig * SessionConfig,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString FriendlyName,float PhysicalWidth,UTexture2D * CandidateTexture=nullptr)
```

[Разбор связанной реализации](symbols-0592.md#sym-591362)

Комментарий исходника

```
Create an ARCandidateImage object from the raw pixel data and add it to the ARCandidateImageList of the given \c UARSessionConfig object.

Note that you need to restart the AR session with the \c UARSessionConfig you are adding to to make the change take effect.

On ARCore platform, you can leave the PhysicalWidth and PhysicalHeight to 0 if you don't know the physical size of the image or
the physical size is dynamic. And this function takes time to perform non-trivial image processing (20ms - 30ms),
and should be run on a background thread.

@return A \c UARCandidateImage Object pointer if the underlying ARPlatform added the candidate image at runtime successfully.
	  Return nullptr otherwise.
```

<a id="sym-591609"></a>

## UGoogleARCoreFrameFunctionLibrary::GetCameraMetadata

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreFunctionLibrary.h, строка 52 · function

```
EGoogleARCoreFunctionStatus UGoogleARCoreFrameFunctionLibrary::GetCameraMetadata(const ACameraMetadata * & OutCameraMetadata)
```

AST · строки 52–52

```
52 Возвращает EGoogleARCoreFunctionStatus::Unknown
```

<a id="sym-591610"></a>

## UGoogleARCoreSessionConfig::GetAugmentedImageDatabase

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreSessionConfig.h, строка 30 · function

```
UGoogleARCoreAugmentedImageDatabase * UGoogleARCoreSessionConfig::GetAugmentedImageDatabase()
```

AST · строки 30–33

```
32 Возвращает AugmentedImageDatabase
```

<a id="sym-591611"></a>

## UGoogleARCoreSessionConfig::SetAugmentedImageDatabase

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreSessionConfig.h, строка 39 · function

```
void UGoogleARCoreSessionConfig::SetAugmentedImageDatabase(UGoogleARCoreAugmentedImageDatabase * NewImageDatabase)
```

Выполняет присваивание AugmentedImageDatabase из NewImageDatabase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в AugmentedImageDatabase значение NewImageDatabase
```

<a id="sym-591612"></a>

## UGoogleARCoreSessionConfig::CreateARCoreSessionConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreSessionConfig.h, строка 72 · function

```
UGoogleARCoreSessionConfig * UGoogleARCoreSessionConfig::CreateARCoreSessionConfig(bool bHorizontalPlaneDetection,bool bVerticalPlaneDetection,EARLightEstimationMode InLightEstimationMode,EARFrameSyncMode InFrameSyncMode,bool bInEnableAutoFocus,bool bInEnableAutomaticCameraOverlay,bool bInEnableAutomaticCameraTracking)
```

AST · строки 72–85

```
74 Объявляет — UGoogleARCoreSessionConfig* NewARCoreConfig = NewObject<UGoogleARCoreSessionConfig>();
75 Записывает в NewARCoreConfig->bHorizontalPlaneDetection значение bHorizontalPlaneDetection
76 Записывает в NewARCoreConfig->bVerticalPlaneDetection значение bVerticalPlaneDetection
77 Записывает в NewARCoreConfig->LightEstimationMode значение InLightEstimationMode
78 Записывает в NewARCoreConfig->bEnableAutoFocus значение bInEnableAutoFocus
79 Записывает в NewARCoreConfig->FrameSyncMode значение InFrameSyncMode
80 Записывает в NewARCoreConfig->bEnableAutomaticCameraOverlay значение bInEnableAutomaticCameraOverlay
81 Записывает в NewARCoreConfig->bEnableAutomaticCameraTracking значение bInEnableAutomaticCameraTracking
82 Записывает в NewARCoreConfig->AugmentedImageDatabase значение nullptr
84 Возвращает NewARCoreConfig
```

<a id="sym-591613"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 158 · prototype

```
ENUM_CLASS_FLAGS(EGoogleARCoreLineTraceChannel)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-591614"></a>

## FGoogleARCoreCameraConfig::FGoogleARCoreCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 282 · prototype

```
FGoogleARCoreCameraConfig::FGoogleARCoreCameraConfig()
```

[Разбор связанной реализации](symbols-0592.md#sym-591032)

Комментарий исходника

```
Below are for internal use only
```

<a id="sym-591615"></a>

## FGoogleARCoreCameraConfig::IsCompatibleWith

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 283 · prototype

```
bool FGoogleARCoreCameraConfig::IsCompatibleWith(const FGoogleARCoreCameraConfig & OtherConfig) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591036)

<a id="sym-591616"></a>

## FGoogleARCoreCameraConfig::GetMaxFPS

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 284 · prototype

```
int32 FGoogleARCoreCameraConfig::GetMaxFPS() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591033)

<a id="sym-591617"></a>

## FGoogleARCoreCameraConfig::SetMaxFPS

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 285 · prototype

```
void FGoogleARCoreCameraConfig::SetMaxFPS(int32 MaxFPS)
```

[Разбор связанной реализации](symbols-0592.md#sym-591034)

<a id="sym-591618"></a>

## FGoogleARCoreCameraConfig::ToLogString

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 286 · prototype

```
FString FGoogleARCoreCameraConfig::ToLogString() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591035)

<a id="sym-591619"></a>

## FGoogleARCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 296 · prototype

```
FGoogleARCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FGoogleARCoreOnConfigCameraDelegate,const TArray<FGoogleARCoreCameraConfig> &)
```

Явное объявление · строки 296–296

```
Объявляет многоадресный делегат. Аргументы объявления — (FGoogleARCoreOnConfigCameraDelegate,const TArray<FGoogleARCoreCameraConfig> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-591620"></a>

## UGoogleARCoreEventManager::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 319 · prototype

```
UGoogleARCoreEventManager::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FGoogleARCoreOnConfigCameraDynamicDelegate,const TArray<FGoogleARCoreCameraConfig> &,SupportedCameraConfig)
```

Явное объявление · строки 319–319

```
Объявляет многоадресный делегат. Аргументы объявления — (FGoogleARCoreOnConfigCameraDynamicDelegate,const TArray<FGoogleARCoreCameraConfig> &,SupportedCameraConfig). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-591621"></a>

## UGoogleARCoreEventManager::UGoogleARCoreEventManager

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 322 · function

```
UGoogleARCoreEventManager::UGoogleARCoreEventManager()
```

Передаёт управление RegisterDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает RegisterDelegates()
```

<a id="sym-591622"></a>

## UGoogleARCoreEventManager::~UGoogleARCoreEventManager

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 327 · function

```
UGoogleARCoreEventManager::~UGoogleARCoreEventManager()
```

Передаёт управление UnregisterDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает UnregisterDelegates()
```

<a id="sym-591623"></a>

## UGoogleARCoreEventManager::RegisterDelegates

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 350 · function

```
void UGoogleARCoreEventManager::RegisterDelegates()
```

Передаёт управление FGoogleARCoreDelegates::OnCameraConfig.AddUObject с аргументами this, &UGoogleARCoreEventManager::OnConfigCamera_Handler. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает FGoogleARCoreDelegates::OnCameraConfig.AddUObject(this, &UGoogleARCoreEventManager::OnConfigCamera_Handler)
```

<a id="sym-591624"></a>

## UGoogleARCoreEventManager::UnregisterDelegates

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 354 · function

```
void UGoogleARCoreEventManager::UnregisterDelegates()
```

Передаёт управление FGoogleARCoreDelegates::OnCameraConfig.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает FGoogleARCoreDelegates::OnCameraConfig.RemoveAll(this)
```

<a id="sym-591625"></a>

## UGoogleARCoreEventManager::OnConfigCamera_Handler

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 359 · function

```
void UGoogleARCoreEventManager::OnConfigCamera_Handler(const TArray<FGoogleARCoreCameraConfig> & SupportedCameraConfig)
```

Передаёт управление OnConfigCamera.Broadcast с аргументами SupportedCameraConfig. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает OnConfigCamera.Broadcast(SupportedCameraConfig)
```

<a id="sym-591626"></a>

## UGoogleARCorePointCloud::~UGoogleARCorePointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 378 · prototype

```
UGoogleARCorePointCloud::~UGoogleARCorePointCloud()
```

[Разбор связанной реализации](symbols-0592.md#sym-591015)

Комментарий исходника

```
Destructor
```

<a id="sym-591627"></a>

## UGoogleARCorePointCloud::GetUpdateTimestamp

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 381 · prototype

```
int64 UGoogleARCorePointCloud::GetUpdateTimestamp()
```

[Разбор связанной реализации](symbols-0592.md#sym-591016)

Комментарий исходника

```
Returns the timestamp in nanosecond when this point cloud was observed.
```

<a id="sym-591628"></a>

## UGoogleARCorePointCloud::IsUpdated

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 385 · prototype

```
bool UGoogleARCorePointCloud::IsUpdated()
```

[Разбор связанной реализации](symbols-0592.md#sym-591017)

Комментарий исходника

```
Checks if this point cloud has been updated in this frame.
```

<a id="sym-591629"></a>

## UGoogleARCorePointCloud::GetPointNum

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 389 · prototype

```
int UGoogleARCorePointCloud::GetPointNum()
```

[Разбор связанной реализации](symbols-0592.md#sym-591018)

Комментарий исходника

```
Returns the number of point inside this point cloud.
```

<a id="sym-591630"></a>

## UGoogleARCorePointCloud::GetPoint

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 393 · prototype

```
void UGoogleARCorePointCloud::GetPoint(int Index,FVector & OutWorldPosition,float & OutConfidence)
```

[Разбор связанной реализации](symbols-0592.md#sym-591019)

Комментарий исходника

```
Returns the point position in Unreal world space and it's confidence value from 0 ~ 1.
```

<a id="sym-591631"></a>

## UGoogleARCorePointCloud::GetPointId

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 403 · prototype

```
int UGoogleARCorePointCloud::GetPointId(int Index)
```

[Разбор связанной реализации](symbols-0592.md#sym-591020)

Комментарий исходника

```
Returns the point Id of the point at the given index.

Each point has a unique identifier (within a session) that is persistent
across frames. That is, if a point from point cloud 1 has the same id as the
point from point cloud 2, then it represents the same point in space.
```

<a id="sym-591632"></a>

## UGoogleARCorePointCloud::GetPointInTrackingSpace

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 407 · prototype

```
void UGoogleARCorePointCloud::GetPointInTrackingSpace(int Index,FVector & OutTrackingSpaceLocation,float & OutConfidence)
```

[Разбор связанной реализации](symbols-0592.md#sym-591021)

Комментарий исходника

```
Returns the point position in Unreal AR Tracking space.
```

<a id="sym-591633"></a>

## UGoogleARCorePointCloud::ReleasePointCloud

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Public/GoogleARCoreTypes.h, строка 411 · prototype

```
void UGoogleARCorePointCloud::ReleasePointCloud()
```

[Разбор связанной реализации](symbols-0592.md#sym-591022)

Комментарий исходника

```
Release PointCloud's resources back to ArCore. Data will not be available after releasePointCloud is called.
```

<a id="sym-591634"></a>

## FGoogleARCorePassthroughCameraRenderer::FGoogleARCorePassthroughCameraRenderer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 52 · function

```
FGoogleARCorePassthroughCameraRenderer::FGoogleARCorePassthroughCameraRenderer()
```

AST · строки 52–59

```
54 Объявляет — auto MaterialLoader = GetDefault<UGoogleARCoreCameraOverlayMaterialLoader>();
55 Записывает в RegularOverlayMaterial значение UMaterialInstanceDynamic::Create(MaterialLoader->RegularOverlayMaterial, GetTransientPackage())
56 Записывает в DebugOverlayMaterial значение UMaterialInstanceDynamic::Create(MaterialLoader->DebugOverlayMaterial, GetTransientPackage())
57 Записывает в DepthColorationMaterial значение UMaterialInstanceDynamic::Create(MaterialLoader->DepthColorationMaterial, GetTransientPackage())
58 Записывает в DepthOcclusionMaterial значение UMaterialInstanceDynamic::Create(MaterialLoader->DepthOcclusionMaterial, GetTransientPackage())
```

<a id="sym-591635"></a>

## FGoogleARCorePassthroughCameraRenderer::InitializeRenderer_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 61 · function

```
void FGoogleARCorePassthroughCameraRenderer::InitializeRenderer_RenderThread(FSceneViewFamily & InViewFamily)
```

AST · строки 61–87

```
63 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
65 Если (!OverlayIndexBufferRHI)
68   Объявляет — const uint16 Indices[] = { 0, 1, 2, 2, 1, 3};
71   Записывает в OverlayIndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("OverlayIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Indices))
74 Если (!OverlayVertexBufferRHI)
77   Объявляет — const FFilterVertex Vertices[] = { FFilterVertex{ FVector4f(0, 0, 0, 1), FVector2f(0, 0) }, FFilterVertex{ FVector4f(0, 1, 0, 1), FVector2f(0, 1) }, FFilterVertex{ FVector4f(1, 0, 0, 1), FVector2f(1, 0) }, FFilterVertex{ FVector4f(1, 1, 0, 1), FVector2f(1, 1) }, };
85   Записывает в OverlayVertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("OverlayVertexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Vertices))
```

<a id="sym-591636"></a>

## FPostProcessMaterialShader::FPostProcessMaterialShader

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 92 · prototype

```
FPostProcessMaterialShader::FPostProcessMaterialShader()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-591637"></a>

## FPostProcessMaterialShader::FPostProcessMaterialShader

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 93 · function

```
FPostProcessMaterialShader::FPostProcessMaterialShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 93–96

```
94 Инициализирует — : FMaterialShader(Initializer)
95 Пустое тело функции.
```

<a id="sym-591638"></a>

## FPostProcessMaterialShader::ShouldCompilePermutation

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 98 · function

```
bool FPostProcessMaterialShader::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

AST · строки 98–104

```
100 Возвращает Parameters.MaterialParameters.MaterialDomain == MD_PostProcess && IsMobilePlatform(Parameters.Platform) // Note: IsMobilePlatform can be set for non-android platforms && IsAndroidPlatform(Parameters.Platform)
```

<a id="sym-591639"></a>

## FPostProcessMaterialShader::ModifyCompilationEnvironment

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 106 · function

```
void FPostProcessMaterialShader::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 106–112

```
108 Вызывает FMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
109 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_MATERIAL"), 1)
110 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_MATERIAL_BEFORE_TONEMAP"), (Parameters.MaterialParameters.BlendableLocation != BL_SceneColorAfterTonemapping) ? 1 : 0)
```

<a id="sym-591640"></a>

## FGoogleARCoreCameraOverlayVS::DECLARE_SHADER_TYPE

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 119 · prototype

```
FGoogleARCoreCameraOverlayVS::DECLARE_SHADER_TYPE(FGoogleARCoreCameraOverlayVS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-591641"></a>

## FGoogleARCoreCameraOverlayVS::ModifyCompilationEnvironment

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 121 · function

```
void FGoogleARCoreCameraOverlayVS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 121–125

```
123 Вызывает FPostProcessMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
124 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_AR_PASSTHROUGH"), 1)
```

<a id="sym-591642"></a>

## FGoogleARCoreCameraOverlayVS::FGoogleARCoreCameraOverlayVS

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 127 · prototype

```
FGoogleARCoreCameraOverlayVS::FGoogleARCoreCameraOverlayVS()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-591643"></a>

## FGoogleARCoreCameraOverlayVS::FGoogleARCoreCameraOverlayVS

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 128 · function

```
FGoogleARCoreCameraOverlayVS::FGoogleARCoreCameraOverlayVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 128–130

```
129 Инициализирует — : FPostProcessMaterialShader(Initializer)
130 Пустое тело функции.
```

<a id="sym-591644"></a>

## FGoogleARCoreCameraOverlayVS::SetParameters

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 132 · function

```
void FGoogleARCoreCameraOverlayVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View)
```

AST · строки 132–136

```
134 Вызывает UE::Renderer::PostProcess::SetDrawRectangleParameters(BatchedParameters, this, View)
135 Вызывает FMaterialShader::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
```

<a id="sym-591645"></a>

## FGoogleARCoreCameraOverlayPS::DECLARE_SHADER_TYPE

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 144 · prototype

```
FGoogleARCoreCameraOverlayPS::DECLARE_SHADER_TYPE(FGoogleARCoreCameraOverlayPS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-591646"></a>

## FGoogleARCoreCameraOverlayPS::ModifyCompilationEnvironment

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 146 · function

```
void FGoogleARCoreCameraOverlayPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 146–151

```
148 Вызывает FPostProcessMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
149 Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_GAMMA_SPACE"), IsMobileHDR() ? 0 : 1)
150 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_AR_PASSTHROUGH"), 1)
```

<a id="sym-591647"></a>

## FGoogleARCoreCameraOverlayPS::FGoogleARCoreCameraOverlayPS

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 153 · prototype

```
FGoogleARCoreCameraOverlayPS::FGoogleARCoreCameraOverlayPS()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-591648"></a>

## FGoogleARCoreCameraOverlayPS::FGoogleARCoreCameraOverlayPS

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 154 · function

```
FGoogleARCoreCameraOverlayPS::FGoogleARCoreCameraOverlayPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 154–156

```
155 Инициализирует — : FPostProcessMaterialShader(Initializer)
156 Пустое тело функции.
```

<a id="sym-591649"></a>

## FGoogleARCoreCameraOverlayPS::SetParameters

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 158 · function

```
void FGoogleARCoreCameraOverlayPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,const FMaterialRenderProxy * MaterialProxy,const FMaterial & Material)
```

AST · строки 158–162

```
160 Вызывает FMaterialShader::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
161 Вызывает FMaterialShader::SetParameters(BatchedParameters, MaterialProxy, Material, View)
```

<a id="sym-591650"></a>

## FGoogleARCoreCameraOverlayYCbCrConversionPS::DECLARE_SHADER_TYPE

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 171 · prototype

```
FGoogleARCoreCameraOverlayYCbCrConversionPS::DECLARE_SHADER_TYPE(FGoogleARCoreCameraOverlayYCbCrConversionPS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-591651"></a>

## FGoogleARCoreCameraOverlayYCbCrConversionPS::ModifyCompilationEnvironment

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 181 · function

```
void FGoogleARCoreCameraOverlayYCbCrConversionPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 181–187

```
183 Вызывает FPostProcessMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
184 Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_GAMMA_SPACE"), IsMobileHDR() ? 0 : 1)
185 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_AR_PASSTHROUGH"), 1)
186 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_AR_YCBCR_CONVERSION"), 1)
```

<a id="sym-591652"></a>

## FGoogleARCoreCameraOverlayYCbCrConversionPS::SetParameters

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 189 · function

```
void FGoogleARCoreCameraOverlayYCbCrConversionPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,const FMaterialRenderProxy * MaterialProxy,const FMaterial & Material)
```

AST · строки 189–193

```
191 Вызывает FMaterialShader::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
192 Вызывает FMaterialShader::SetParameters(BatchedParameters, MaterialProxy, Material, View)
```

<a id="sym-591653"></a>

## FGoogleARCoreCameraOverlayYCbCrConversionPS::GetYCbCrConversionParameters

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 195 · function

```
FYCbCrConversionParameters FGoogleARCoreCameraOverlayYCbCrConversionPS::GetYCbCrConversionParameters(const FYCbCrConversion & YCbCrConversion) const
```

AST · строки 195–242

```
197 Объявляет — FMatrix YCbCrModelConversionMatrix = FMatrix::Identity;
198 Объявляет — FVector YCbCrRangeOffset = FVector::ZeroVector;
200 Вызывает check(YCbCrConversion.YCbCrRange != EYCbCrRange::Unknown)
201 Объявляет — const bool bFullRange = (YCbCrConversion.YCbCrRange == EYCbCrRange::Full);
203 Выбор ветви — switch (YCbCrConversion.YCbCrModelConversion)
205   Ветка EYCbCrModelConversion::YCbCrIdentity
207     Выходит из ближайшего цикла или switch — break;
209   Ветка EYCbCrModelConversion::YCbCrRec709
210     Записывает в YCbCrModelConversionMatrix значение (bFullRange) ? MediaShaders::YuvToRgbRec709Unscaled : MediaShaders::YuvToRgbRec709Scaled
211     Выходит из ближайшего цикла или switch — break;
213   Ветка EYCbCrModelConversion::YCbCrRec601
214     Записывает в YCbCrModelConversionMatrix значение (bFullRange) ? MediaShaders::YuvToRgbRec601Unscaled : MediaShaders::YuvToRgbRec601Scaled
215     Выходит из ближайшего цикла или switch — break;
217   Ветка EYCbCrModelConversion::YCbCrRec2020
218     Записывает в YCbCrModelConversionMatrix значение (bFullRange) ? MediaShaders::YuvToRgbRec2020Unscaled : MediaShaders::YuvToRgbRec2020Scaled
219     Выходит из ближайшего цикла или switch — break;
221   Ветка EYCbCrModelConversion::None
222   Ветка default
223     Вызывает UE_LOGF(LogTemp, Error, "Unexpected YCbCr Model conversion: %d", EnumToUnderlyingType(YCbCrConversion.YCbCrModelConversion))
224     Выходит из ближайшего цикла или switch — break;
227 Выбор ветви — switch (YCbCrConversion.NumBits)
229   Ветка 8
229     Записывает в YCbCrRangeOffset значение bFullRange ? MediaShaders::YUVOffsetNoScale8bits : MediaShaders::YUVOffset8bits
229     Выходит из ближайшего цикла или switch — break;
230   Ветка 10
230     Записывает в YCbCrRangeOffset значение bFullRange ? MediaShaders::YUVOffsetNoScale10bits : MediaShaders::YUVOffset10bits
230     Выходит из ближайшего цикла или switch — break;
231   Ветка 16
231     Записывает в YCbCrRangeOffset значение bFullRange ? MediaShaders::YUVOffsetNoScale16bits : MediaShaders::YUVOffset16bits
231     Выходит из ближайшего цикла или switch — break;
232   Ветка 32
232     Записывает в YCbCrRangeOffset значение bFullRange ? MediaShaders::YUVOffsetNoScaleFloat : MediaShaders::YUVOffsetFloat
232     Выходит из ближайшего цикла или switch — break;
233   Ветка default
234     Вызывает UE_LOGF(LogTemp, Error, "Unexpected number of bits in YCbCr conversion: %d", YCbCrConversion.NumBits)
235     Выходит из ближайшего цикла или switch — break;
238 Объявляет — FYCbCrConversionParameters YCbCrConversionParameters;
239 Записывает в YCbCrConversionParameters.YCbCrColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(YCbCrModelConversionMatrix, YCbCrRangeOffset)
240 Записывает в YCbCrConversionParameters.YCbCrSrgbToLinear значение 1
241 Возвращает YCbCrConversionParameters
```

<a id="sym-591654"></a>

## FGoogleARCorePassthroughCameraRenderer::RenderVideoOverlayWithMaterial

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 247 · function

```
void FGoogleARCorePassthroughCameraRenderer::RenderVideoOverlayWithMaterial(FRHICommandList & RHICmdList,FSceneView & InView,UMaterialInstanceDynamic * OverlayMaterialToUse,bool bRenderingOcclusion,bool bUsesCameraTexture)
```

AST · строки 247–340

```
249 Ветка препроцессора — #if PLATFORM_ANDROID
250   Если (FAndroidMisc::ShouldUseVulkan() && IsMobileHDR() && !RHICmdList.IsInsideRenderPass())
253     Вызывает UE_LOGF(LogTemp, Warning, "FGoogleARCorePassthroughCameraRenderer::RenderVideoOverlayWithMaterial: skipped due to not called within a render pass on Vulkan!")
254     Завершает вызов без значения
257   Если (!OverlayMaterialToUse || !OverlayMaterialToUse->IsValidLowLevel())
259     Завершает вызов без значения
262   Вызывает SCOPED_CONDITIONAL_DRAW_EVENTF(RHICmdList, RenderVideoOverlay_Occlusion , bRenderingOcclusion, TEXT("VideoOverlay (Occlusion)" ))
263   Вызывает SCOPED_CONDITIONAL_DRAW_EVENTF(RHICmdList, RenderVideoOverlay_Background, !bRenderingOcclusion, TEXT("VideoOverlay (Background)"))
265   Объявляет — const auto FeatureLevel = InView.GetFeatureLevel();
266   Объявляет — IRendererModule& RendererModule = GetRendererModule();
268   Если (FeatureLevel <= ERHIFeatureLevel::ES3_1)
270     Объявляет — const FMaterialRenderProxy* MaterialProxy = OverlayMaterialToUse->GetRenderProxy();
271     Объявляет — const FMaterial& CameraMaterial = MaterialProxy->GetMaterialWithFallback(FeatureLevel, MaterialProxy);
272     Объявляет — const FMaterialShaderMap* MaterialShaderMap = CameraMaterial.GetRenderingThreadShaderMap();
274     Объявляет — TShaderRef<FGoogleARCoreCameraOverlayPS> PixelShader = MaterialShaderMap->GetShader<FGoogleARCoreCameraOverlayPS>();
275     Объявляет — TShaderRef<FGoogleARCoreCameraOverlayVS> VertexShader = MaterialShaderMap->GetShader<FGoogleARCoreCameraOverlayVS>();
277     Объявляет — const bool bCameraYCbCrConversionEnabled = bUsesCameraTexture && CameraYCbCrConversion.YCbCrModelConversion != EYCbCrModelConversion::None;
278     Объявляет — TShaderRef<FGoogleARCoreCameraOverlayYCbCrConversionPS> PixelShaderWithYCbCrConversion = MaterialShaderMap->GetShader<FGoogleARCoreCameraOverlayYCbCrConversionPS>();
280     Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
281     Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
283     Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
285     Если (bRenderingOcclusion)
287       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI()
288       Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
290     Иначе
293       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGB>::GetRHI()
294       Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
300     Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
301     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
302     Если (bCameraYCbCrConversionEnabled)
304       Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShaderWithYCbCrConversion.GetPixelShader()
306     Иначе
308       Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
310     Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
312     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
314     Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InView)
315     Если (bCameraYCbCrConversionEnabled)
317       Объявляет — const FGoogleARCoreCameraOverlayYCbCrConversionPS::FYCbCrConversionParameters YCbCrConversionParameters = PixelShaderWithYCbCrConversion->GetYCbCrConversionParameters(CameraYCbCrConversion);
318       Вызывает SetShaderParametersMixedPS(RHICmdList, PixelShaderWithYCbCrConversion, YCbCrConversionParameters, InView, MaterialProxy, CameraMaterial)
320     Иначе
322       Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, InView, MaterialProxy, CameraMaterial)
325     Если (OverlayVertexBufferRHI.IsValid() && OverlayIndexBufferRHI.IsValid())
327       Вызывает RHICmdList.SetStreamSource(0, OverlayVertexBufferRHI, 0)
328       Вызывает RHICmdList.DrawIndexedPrimitive( OverlayIndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 4, /*StartIndex=*/ 0, /*NumPrimitives=*/ 2, /*NumInstances=*/ 1 )
```

<a id="sym-591655"></a>

## FGoogleARCorePassthroughCameraRenderer::RenderVideoOverlay_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 342 · function

```
void FGoogleARCorePassthroughCameraRenderer::RenderVideoOverlay_RenderThread(FRHICommandList & RHICmdList,FSceneView & InView)
```

AST · строки 342–375

```
344 Объявляет — auto OverlayMaterialToUse = RegularOverlayMaterial;
346 Ветка препроцессора — #if ALLOWS_DEBUG_OVERLAY
347   Если (GDebugOverlayMode == (int32)EARCoreDebugOverlayMode::SceneDepthColoration)
349     Записывает в OverlayMaterialToUse значение DepthColorationMaterial
351   Иначе
351     Если (GDebugOverlayMode == (int32)EARCoreDebugOverlayMode::SceneDepthMap)
353       Записывает в OverlayMaterialToUse значение DebugOverlayMaterial
358 Объявляет — const bool bUsesCameraTexture = (OverlayMaterialToUse == RegularOverlayMaterial);
360 Вызывает RenderVideoOverlayWithMaterial(RHICmdList, InView, OverlayMaterialToUse, false, bUsesCameraTexture)
362 Ветка препроцессора — #if ALLOWS_DEBUG_OVERLAY
363   Если (GDebugOverlayMode)
366     Завершает вызов без значения
370 Если (bEnableOcclusionRendering && DepthOcclusionMaterial)
372   Вызывает UARUtilitiesFunctionLibrary::UpdateWorldToMeterScale(DepthOcclusionMaterial, 100.f)
373   Вызывает RenderVideoOverlayWithMaterial(RHICmdList, InView, DepthOcclusionMaterial, true, true)
```

<a id="sym-591656"></a>

## FGoogleARCorePassthroughCameraRenderer::UpdateCameraTextures

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 377 · function

```
void FGoogleARCorePassthroughCameraRenderer::UpdateCameraTextures(UTexture * NewCameraTexture,UTexture * DepthTexture,bool bEnableOcclusion)
```

AST · строки 377–406

```
379 Записывает в bEnableOcclusionRendering значение DepthTexture ? bEnableOcclusion : false
380 Объявляет — static const auto DepthToMeters = 1.f / 1000.f;
382 Если (DepthTexture)
384   Ветка препроцессора — #if ALLOWS_DEBUG_OVERLAY
385     Если (DepthColorationMaterial)
388       Вызывает UARUtilitiesFunctionLibrary::UpdateSceneDepthTexture(DepthColorationMaterial, DepthTexture, DepthToMeters)
391     Если (GDebugOverlayMode == (int32)EARCoreDebugOverlayMode::SceneDepthMap)
394       Вызывает UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(DebugOverlayMaterial, DepthTexture, 1.f/5000.f)
399 Если (bEnableOcclusionRendering && DepthOcclusionMaterial)
401   Вызывает UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(DepthOcclusionMaterial, NewCameraTexture)
402   Вызывает UARUtilitiesFunctionLibrary::UpdateSceneDepthTexture(DepthOcclusionMaterial, DepthTexture, DepthToMeters)
405 Вызывает UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(RegularOverlayMaterial, NewCameraTexture)
```

<a id="sym-591657"></a>

## FGoogleARCorePassthroughCameraRenderer::UpdateCameraYCbCrConversion

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 408 · function

```
void FGoogleARCorePassthroughCameraRenderer::UpdateCameraYCbCrConversion(IYCbCrConversionQuery * NewYCbCrConversionQuery)
```

AST · строки 408–418

```
410 Если (NewYCbCrConversionQuery)
412   Вызывает ENQUEUE_RENDER_COMMAND(SetCameraYCbCrConversion)( [this, NewYCbCrConversionQuery](FRHICommandListImmediate& RHICmdList) { CameraYCbCrConversion = NewYCbCrConversionQuery->GetYCbCrConversion_RenderThread(); })
```

<a id="sym-591658"></a>

## FGoogleARCorePassthroughCameraRenderer::UpdateCameraYCbCrConversion::__anon1d52f1f10102

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 414 · function

```
FGoogleARCorePassthroughCameraRenderer::UpdateCameraYCbCrConversion::__anon1d52f1f10102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 414–416

```
413 Захват лямбды — [this, NewYCbCrConversionQuery]
415 Записывает в CameraYCbCrConversion значение NewYCbCrConversionQuery->GetYCbCrConversion_RenderThread()
```

<a id="sym-591659"></a>

## FGoogleARCorePassthroughCameraRenderer::AddReferencedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCorePassthroughCameraRenderer.cpp, строка 420 · function

```
void FGoogleARCorePassthroughCameraRenderer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 420–426

```
422 Вызывает Collector.AddReferencedObject(RegularOverlayMaterial)
423 Вызывает Collector.AddReferencedObject(DebugOverlayMaterial)
424 Вызывает Collector.AddReferencedObject(DepthColorationMaterial)
425 Вызывает Collector.AddReferencedObject(DepthOcclusionMaterial)
```

<a id="sym-591660"></a>

## FGoogleARCoreRenderingModule::StartupModule

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCoreRenderingModule.cpp, строка 7 · function

```
void FGoogleARCoreRenderingModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-591661"></a>

## FGoogleARCoreRenderingModule::ShutdownModule

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/GoogleARCoreRenderingModule.cpp, строка 12 · function

```
void FGoogleARCoreRenderingModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-591662"></a>

## UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/MaterialExpressionGoogleARCorePassthroughCamera.cpp, строка 9 · function

```
UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-591663"></a>

## UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::Compile

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/MaterialExpressionGoogleARCorePassthroughCamera.cpp, строка 15 · function

```
int32 UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 15–21

```
17 Возвращает Compiler->TextureSample( Compiler->ExternalTexture(GoogleARCorePassthroughCameraExternalTextureGuid), Coordinates.GetTracedInput().Expression ? Coordinates.Compile(Compiler) : Compiler->TextureCoordinate(ConstCoordinate, false, false), EMaterialSamplerType::SAMPLERTYPE_Color)
```

<a id="sym-591664"></a>

## UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::CompilePreview

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/MaterialExpressionGoogleARCorePassthroughCamera.cpp, строка 23 · function

```
int32 UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 23–26

```
25 Возвращает INDEX_NONE
```

<a id="sym-591665"></a>

## UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::GetCaption

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/MaterialExpressionGoogleARCorePassthroughCamera.cpp, строка 28 · function

```
void UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 28–31

```
30 Вызывает OutCaptions.Add(TEXT("DEPRECATED, USE UARBlueprintLibrary::GetARTexture - GoogleARCore Passthrough Camera"))
```

<a id="sym-591666"></a>

## UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::Compile

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/MaterialExpressionGoogleARCorePassthroughCamera.h, строка 28 · prototype

```
int32 UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0592.md#sym-591663)

<a id="sym-591667"></a>

## UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::CompilePreview

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/MaterialExpressionGoogleARCorePassthroughCamera.h, строка 29 · prototype

```
int32 UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0592.md#sym-591664)

<a id="sym-591668"></a>

## UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::GetCaption

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Private/MaterialExpressionGoogleARCorePassthroughCamera.h, строка 30 · prototype

```
void UDEPRECATED_MaterialExpressionGoogleARCorePassthroughCamera::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591665)

<a id="sym-591669"></a>

## UGoogleARCoreCameraOverlayMaterialLoader::UGoogleARCoreCameraOverlayMaterialLoader

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCorePassthroughCameraRenderer.h, строка 49 · function

```
UGoogleARCoreCameraOverlayMaterialLoader::UGoogleARCoreCameraOverlayMaterialLoader()
```

AST · строки 49–62

```
51 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> RegularOverlayMaterialRef(TEXT("/ARUtilities/Materials/MI_PassthroughCameraExternalTexture.MI_PassthroughCameraExternalTexture"));
52 Записывает в RegularOverlayMaterial значение RegularOverlayMaterialRef.Object
54 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DebugOverlayMaterialRef(TEXT("/ARUtilities/Materials/M_PassthroughCamera.M_PassthroughCamera"));
55 Записывает в DebugOverlayMaterial значение DebugOverlayMaterialRef.Object
57 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DepthOcclusionMaterialRef(TEXT("/GoogleARCore/M_SceneDepthOcclusion.M_SceneDepthOcclusion"));
58 Записывает в DepthOcclusionMaterial значение DepthOcclusionMaterialRef.Object
60 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DepthColorationMaterialRef(TEXT("/ARUtilities/Materials/M_DepthColoration.M_DepthColoration"));
61 Записывает в DepthColorationMaterial значение DepthColorationMaterialRef.Object
```

<a id="sym-591670"></a>

## FGoogleARCorePassthroughCameraRenderer::FGoogleARCorePassthroughCameraRenderer

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCorePassthroughCameraRenderer.h, строка 68 · prototype

```
FGoogleARCorePassthroughCameraRenderer::FGoogleARCorePassthroughCameraRenderer()
```

[Разбор связанной реализации](symbols-0592.md#sym-591634)

<a id="sym-591671"></a>

## FGoogleARCorePassthroughCameraRenderer::InitializeRenderer_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCorePassthroughCameraRenderer.h, строка 70 · prototype

```
void FGoogleARCorePassthroughCameraRenderer::InitializeRenderer_RenderThread(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0592.md#sym-591635)

<a id="sym-591672"></a>

## FGoogleARCorePassthroughCameraRenderer::RenderVideoOverlay_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCorePassthroughCameraRenderer.h, строка 72 · prototype

```
void FGoogleARCorePassthroughCameraRenderer::RenderVideoOverlay_RenderThread(FRHICommandList & RHICmdList,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0592.md#sym-591655)

<a id="sym-591673"></a>

## FGoogleARCorePassthroughCameraRenderer::UpdateCameraTextures

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCorePassthroughCameraRenderer.h, строка 74 · prototype

```
void FGoogleARCorePassthroughCameraRenderer::UpdateCameraTextures(UTexture * NewCameraTexture,UTexture * DepthTexture,bool bEnableOcclusion)
```

[Разбор связанной реализации](symbols-0592.md#sym-591656)

<a id="sym-591674"></a>

## FGoogleARCorePassthroughCameraRenderer::UpdateCameraYCbCrConversion

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCorePassthroughCameraRenderer.h, строка 76 · prototype

```
void FGoogleARCorePassthroughCameraRenderer::UpdateCameraYCbCrConversion(IYCbCrConversionQuery * NewYCbCrConversionQuery)
```

[Разбор связанной реализации](symbols-0592.md#sym-591657)

<a id="sym-591675"></a>

## FGoogleARCorePassthroughCameraRenderer::AddReferencedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCorePassthroughCameraRenderer.h, строка 78 · prototype

```
void FGoogleARCorePassthroughCameraRenderer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0592.md#sym-591659)

<a id="sym-591676"></a>

## FGoogleARCorePassthroughCameraRenderer::GetReferencerName

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCorePassthroughCameraRenderer.h, строка 79 · function

```
FString FGoogleARCorePassthroughCameraRenderer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FGoogleARCorePassthroughCameraRenderer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TEXT("FGoogleARCorePassthroughCameraRenderer")
```

<a id="sym-591677"></a>

## FGoogleARCorePassthroughCameraRenderer::RenderVideoOverlayWithMaterial

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCorePassthroughCameraRenderer.h, строка 85 · prototype

```
void FGoogleARCorePassthroughCameraRenderer::RenderVideoOverlayWithMaterial(FRHICommandList & RHICmdList,FSceneView & InView,UMaterialInstanceDynamic * OverlayMaterialToUse,bool bRenderingOcclusion,bool bUsesCameraTexture)
```

[Разбор связанной реализации](symbols-0592.md#sym-591654)

<a id="sym-591678"></a>

## FGoogleARCoreRenderingModule::StartupModule

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCoreRenderingModule.h, строка 12 · prototype

```
void FGoogleARCoreRenderingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591660)

Комментарий исходника

```
IModuleInterface implementation.
```

<a id="sym-591679"></a>

## FGoogleARCoreRenderingModule::ShutdownModule

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCoreRenderingModule.h, строка 13 · prototype

```
void FGoogleARCoreRenderingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591661)

<a id="sym-591680"></a>

## IYCbCrConversionQuery::~IYCbCrConversionQuery

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCoreYCbCrConversion.h, строка 36 · prototype

```
IYCbCrConversionQuery::~IYCbCrConversionQuery()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-591681"></a>

## IYCbCrConversionQuery::GetYCbCrConversion_RenderThread

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/Public/GoogleARCoreYCbCrConversion.h, строка 40 · prototype

```
FYCbCrConversion IYCbCrConversionQuery::GetYCbCrConversion_RenderThread() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-591682"></a>

## __anon5eaf1e6f0111::ToCloudTaskResult

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 20 · function

```
EARPinCloudTaskResult __anon5eaf1e6f0111::ToCloudTaskResult(ArStatus Status)
```

AST · строки 20–43

```
22 Выбор ветви — switch (Status)
24   Ветка AR_SUCCESS
25     Возвращает EARPinCloudTaskResult::Started
26   Ветка AR_ERROR_NOT_TRACKING
27     Возвращает EARPinCloudTaskResult::NotTracking
28   Ветка AR_ERROR_ANCHOR_NOT_SUPPORTED_FOR_HOSTING
29     Возвращает EARPinCloudTaskResult::InvalidPin
30   Ветка препроцессора — #if PLATFORM_ANDROID
31     Ветка AR_ERROR_SESSION_PAUSED
32       Возвращает EARPinCloudTaskResult::SessionPaused
33     Ветка AR_ERROR_CLOUD_ANCHORS_NOT_CONFIGURED
34       Возвращает EARPinCloudTaskResult::CloudARPinNotEnabled
35     Ветка AR_ERROR_RESOURCE_EXHAUSTED
36       Возвращает EARPinCloudTaskResult::ResourceExhausted
38   Ветка default
39     Вызывает UE_LOGF(LogGoogleARCoreServices, Warning, "ToCloudTaskResult defaulting to EARPinCloudTaskResult::Failed for ArStatus %d", Status)
40     Вызывает ensureAlwaysMsgf(false, TEXT("Unknown conversion from ArStatus %d to EARPinCloudTaskResult"), Status)
41     Возвращает EARPinCloudTaskResult::Failed
```

<a id="sym-591683"></a>

## __anon5eaf1e6f0111::ToARPinCloudState

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 45 · function

```
ECloudARPinCloudState __anon5eaf1e6f0111::ToARPinCloudState(ArCloudAnchorState State)
```

AST · строки 45–79

```
47 Выбор ветви — switch (State)
51   Ветка AR_CLOUD_ANCHOR_STATE_NONE
52     Возвращает ECloudARPinCloudState::NotHosted
53   Ветка препроцессора — #if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
54     Ветка AR_CLOUD_ANCHOR_STATE_TASK_IN_PROGRESS
55       Возвращает ECloudARPinCloudState::InProgress
57   Ветка AR_CLOUD_ANCHOR_STATE_SUCCESS
58     Возвращает ECloudARPinCloudState::Success
59   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_INTERNAL
60     Возвращает ECloudARPinCloudState::ErrorInternalError
61   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_NOT_AUTHORIZED
62     Возвращает ECloudARPinCloudState::ErrorNotAuthorized
63   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_RESOURCE_EXHAUSTED
64     Возвращает ECloudARPinCloudState::ErrorResourceExhausted
65   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_HOSTING_DATASET_PROCESSING_FAILED
66     Возвращает ECloudARPinCloudState::ErrorHostingDatasetProcessingFailed
67   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_CLOUD_ID_NOT_FOUND
68     Возвращает ECloudARPinCloudState::ErrorResolvingCloudIDNotFound
69   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_SDK_VERSION_TOO_OLD
70     Возвращает ECloudARPinCloudState::ErrorSDKVersionTooOld
71   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_SDK_VERSION_TOO_NEW
72     Возвращает ECloudARPinCloudState::ErrorSDKVersionTooNew
73   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_HOSTING_SERVICE_UNAVAILABLE
74     Возвращает ECloudARPinCloudState::ErrorServiceUnavailable
75   Ветка default
76     Вызывает ensureAlwaysMsgf(false, TEXT("Unknown value when attempting conversion from ArCloudAnchorState %d to ECloudARPinCloudState"), State)
77     Возвращает ECloudARPinCloudState::ErrorInternalError
```

<a id="sym-591684"></a>

## __anon5eaf1e6f0111::ToTCHAR

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 81 · function

```
const TCHAR * __anon5eaf1e6f0111::ToTCHAR(ArCloudAnchorState State)
```

AST · строки 81–108

```
83 Выбор ветви — switch (State)
85   Ветка AR_CLOUD_ANCHOR_STATE_NONE
86     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_NONE")
87   Ветка AR_CLOUD_ANCHOR_STATE_SUCCESS
88     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_SUCCESS")
89   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_INTERNAL
90     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_ERROR_INTERNAL")
91   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_NOT_AUTHORIZED
92     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_ERROR_NOT_AUTHORIZED")
93   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_RESOURCE_EXHAUSTED
94     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_ERROR_RESOURCE_EXHAUSTED")
95   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_HOSTING_DATASET_PROCESSING_FAILED
96     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_ERROR_HOSTING_DATASET_PROCESSING_FAILED")
97   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_CLOUD_ID_NOT_FOUND
98     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_ERROR_CLOUD_ID_NOT_FOUND")
99   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_SDK_VERSION_TOO_OLD
100     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_SDK_VERSION_TOO_OLD")
101   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_SDK_VERSION_TOO_NEW
102     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_SDK_VERSION_TOO_NEW")
103   Ветка AR_CLOUD_ANCHOR_STATE_ERROR_HOSTING_SERVICE_UNAVAILABLE
104     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_ERROR_HOSTING_SERVICE_UNAVAILABLE")
105   Ветка default
106     Возвращает TEXT("AR_CLOUD_ANCHOR_STATE_? Unknown ArCloudAnchorState encountered.")
```

<a id="sym-591685"></a>

## FGoogleARCoreCloudARPinManagerAndroid::FGoogleARCoreCloudARPinManagerAndroid

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 116 · function

```
FGoogleARCoreCloudARPinManagerAndroid::FGoogleARCoreCloudARPinManagerAndroid(TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> InArSystem)
```

AST · строки 116–120

```
117 Инициализирует — : FGoogleARCoreCloudARPinManager(InArSystem)
118 Пустое тело функции.
```

<a id="sym-591686"></a>

## FGoogleARCoreCloudARPinManagerAndroid::IsCloudARPinModeSupported

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 122 · function

```
bool FGoogleARCoreCloudARPinManagerAndroid::IsCloudARPinModeSupported(EARPinCloudMode NewMode)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–126

```
125 Возвращает true
```

<a id="sym-591687"></a>

## FGoogleARCoreCloudARPinManagerAndroid::SetCloudARPinMode

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 128 · function

```
bool FGoogleARCoreCloudARPinManagerAndroid::SetCloudARPinMode(EARPinCloudMode NewMode)
```

AST · строки 128–146

```
130 Объявляет — const UARSessionConfig& Config = ARSystem->GetSessionConfig();
131 Объявляет — ArSession* SessionHandle = GetSessionHandle();
132 Объявляет — ArConfig* ConfigHandle = nullptr;
134 Вызывает ArConfig_create(SessionHandle, &ConfigHandle)
135 Вызывает ArSession_getConfig(SessionHandle, ConfigHandle)
137 Вызывает ArConfig_setCloudAnchorMode(SessionHandle, ConfigHandle, static_cast<ArCloudAnchorMode>(NewMode))
139 Объявляет — ArStatus Status = ArSession_configure(SessionHandle, ConfigHandle);
140 Вызывает ArConfig_destroy(ConfigHandle)
143 Вызывает ensureAlwaysMsgf(Status == AR_SUCCESS, TEXT("Failed to set AR_CLOUD_ANCHOR_MODE_ENABLED in ARCore config"))
145 Возвращает Status == AR_SUCCESS
```

<a id="sym-591688"></a>

## FGoogleARCoreCloudARPinManagerAndroid::GetSessionHandle

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 149 · function

```
ArSession * FGoogleARCoreCloudARPinManagerAndroid::GetSessionHandle()
```

AST · строки 149–154

```
151 Объявляет — ArSession* SessionHandle = reinterpret_cast<ArSession*>(ARSystem->GetARSessionRawPointer());
152 Вызывает ensureMsgf(SessionHandle != nullptr, TEXT("Failed to get raw session pointer."))
153 Возвращает SessionHandle
```

<a id="sym-591689"></a>

## FGoogleARCoreCloudARPinManagerAndroid::GetARFrameHandle

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 156 · function

```
ArFrame * FGoogleARCoreCloudARPinManagerAndroid::GetARFrameHandle()
```

AST · строки 156–161

```
158 Объявляет — ArFrame* FrameHandle = reinterpret_cast<ArFrame*>(ARSystem->GetGameThreadARFrameRawPointer());
159 Вызывает ensureMsgf(FrameHandle != nullptr, TEXT("Failed to get raw frame pointer."))
160 Возвращает FrameHandle
```

<a id="sym-591690"></a>

## FGoogleARCoreCloudARPinManageriOS::FGoogleARCoreCloudARPinManageriOS

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 169 · function

```
FGoogleARCoreCloudARPinManageriOS::FGoogleARCoreCloudARPinManageriOS(TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> InArSystem)
```

AST · строки 169–175

```
170 Инициализирует — : FGoogleARCoreCloudARPinManager(InArSystem) , SessionHandle(nullptr) , FrameHandle(nullptr)
173 Пустое тело функции.
```

<a id="sym-591691"></a>

## FGoogleARCoreCloudARPinManageriOS::~FGoogleARCoreCloudARPinManageriOS

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 177 · function

```
FGoogleARCoreCloudARPinManageriOS::~FGoogleARCoreCloudARPinManageriOS()
```

AST · строки 177–189

```
179 Если (SessionHandle != nullptr)
181   Вызывает ArSession_destroy(SessionHandle)
182   Записывает в SessionHandle значение nullptr
184 Если (FrameHandle != nullptr)
186   Вызывает ArFrame_release(FrameHandle)
187   Записывает в FrameHandle значение nullptr
```

<a id="sym-591692"></a>

## FGoogleARCoreCloudARPinManageriOS::IsCloudARPinModeSupported

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 191 · function

```
bool FGoogleARCoreCloudARPinManageriOS::IsCloudARPinModeSupported(EARPinCloudMode NewMode)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 191–195

```
194 Возвращает true
```

<a id="sym-591693"></a>

## FGoogleARCoreCloudARPinManageriOS::SetCloudARPinMode

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 197 · function

```
bool FGoogleARCoreCloudARPinManageriOS::SetCloudARPinMode(EARPinCloudMode NewMode)
```

AST · строки 197–243

```
199 Если (NewMode == EARPinCloudMode::Enabled)
201   Если (SessionHandle == nullptr)
203     Объявляет — FString APIKey = "";
204     Объявляет — bool bFoundAPIKey = GConfig->GetString(TEXT("/Script/GoogleARCoreServices.GoogleARCoreServicesEditorSettings"), TEXT("IOSAPIKey"), APIKey, GEngineIni);
207     Объявляет — ArStatus Status = ArSession_create(TCHAR_TO_ANSI(*APIKey), nullptr, &SessionHandle);
209     Объявляет — static bool ARCoreAnalyticsReported = false;
210     Если (Status == AR_SUCCESS && !ARCoreAnalyticsReported)
212       Вызывает ArSession_reportEngineType(SessionHandle, "Unreal Engine", TCHAR_TO_ANSI(*FEngineVersion::Current().ToString()))
213       Записывает в ARCoreAnalyticsReported значение true
216     Выбор ветви — switch (Status)
218       Ветка AR_SUCCESS
219         Выходит из ближайшего цикла или switch — break;
220       Ветка AR_UNAVAILABLE_DEVICE_NOT_COMPATIBLE
221         Вызывает UE_LOGF(LogGoogleARCoreServices, Error, "Failed to enable CloudARPin. Device is not compatable.")
222         Выходит из ближайшего цикла или switch — break;
223       Ветка AR_ERROR_INVALID_ARGUMENT
224         Вызывает UE_LOGF(LogGoogleARCoreServices, Error, "Failed to enable CloudARPin. Invalid API Key")
225         Выходит из ближайшего цикла или switch — break;
226       Ветка default
227         Вызывает ensureMsgf(false, TEXT("Unhandled error %d in ArSession_create on iOS!"), Status)
228         Выходит из ближайшего цикла или switch — break;
231     Возвращает Status == AR_SUCCESS
234   Возвращает true
236 Иначе
236   Если (NewMode == EARPinCloudMode::Disabled)
239     Возвращает true
242 Возвращает false
```

<a id="sym-591694"></a>

## FGoogleARCoreCloudARPinManageriOS::GetSessionHandle

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 246 · function

```
ArSession * FGoogleARCoreCloudARPinManageriOS::GetSessionHandle()
```

AST · строки 246–250

```
248 Вызывает ensureMsgf(SessionHandle != nullptr, TEXT("Failed to get raw session pointer."))
249 Возвращает SessionHandle
```

<a id="sym-591695"></a>

## FGoogleARCoreCloudARPinManageriOS::GetARFrameHandle

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 252 · function

```
ArFrame * FGoogleARCoreCloudARPinManageriOS::GetARFrameHandle()
```

AST · строки 252–266

```
254 Если (FrameHandle != nullptr)
256   Вызывает ArFrame_release(FrameHandle)
257   Операция — FrameHandle == nullptr
259 Объявляет — ARKitFrame* ArKitFrameHandle = reinterpret_cast<ARKitFrame*>(ARSystem->GetGameThreadARFrameRawPointer());
261 Объявляет — ArStatus Status = ArSession_updateAndAcquireArFrame(GetSessionHandle(), ArKitFrameHandle, &FrameHandle);
263 Вызывает ensureMsgf(Status == AR_SUCCESS, TEXT("Failed to update acquire ArFrame from ARKitFrame."))
265 Возвращает FrameHandle
```

<a id="sym-591696"></a>

## FGoogleARCoreCloudARPinManager::CreateCloudARPinManager

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 274 · function

```
FGoogleARCoreCloudARPinManager * FGoogleARCoreCloudARPinManager::CreateCloudARPinManager(TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> InArSystem)
```

AST · строки 274–283

```
276 Ветка препроцессора — #if PLATFORM_ANDROID
277   Возвращает reinterpret_cast<FGoogleARCoreCloudARPinManager*>(new FGoogleARCoreCloudARPinManagerAndroid(InArSystem))
278   Ветка препроцессора — #elif PLATFORM_IOS
279     Возвращает reinterpret_cast<FGoogleARCoreCloudARPinManager*>(new FGoogleARCoreCloudARPinManageriOS(InArSystem))
280     Ветка препроцессора — #else
281       Возвращает nullptr
```

<a id="sym-591697"></a>

## UpdateCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 287 · function

```
void UpdateCloudARPin(UCloudARPin * CloudARPin,ArSession * SessionHandle,ArAnchor * AnchorHandle)
```

AST · строки 287–296

```
289 Объявляет — ArCloudAnchorState NewCloudState = AR_CLOUD_ANCHOR_STATE_NONE;
290 Вызывает ArAnchor_getCloudAnchorState(SessionHandle, AnchorHandle, &NewCloudState)
291 Объявляет — char* RawCloudID;
292 Вызывает ArAnchor_acquireCloudAnchorId(SessionHandle, AnchorHandle, &RawCloudID)
293 Объявляет — FString CloudID(ANSI_TO_TCHAR(RawCloudID));
294 Вызывает CloudARPin->UpdateCloudState(ToARPinCloudState(NewCloudState), CloudID)
295 Вызывает ArString_release(RawCloudID)
```

<a id="sym-591698"></a>

## FGoogleARCoreCloudARPinManager::UpdateCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 298 · function

```
void FGoogleARCoreCloudARPinManager::UpdateCloudARPin(UCloudARPin * CloudARPin,ArSession * SessionHandle)
```

AST · строки 298–402

```
300 Объявляет — ArFuture* Future = CloudARPin->GetFuture()->AsFuture();
301 Если (Future == nullptr)
304   Вызывает check(false)
305   Завершает вызов без значения
308 Объявляет — ArFutureState FutureState;
309 Вызывает ArFuture_getState(SessionHandle, Future, &FutureState)
310 Выбор ветви — switch (FutureState)
312   Ветка AR_FUTURE_STATE_PENDING
314     Вызывает CloudARPin->UpdateCloudState(ECloudARPinCloudState::InProgress)
315     Завершает вызов без значения
317   Ветка AR_FUTURE_STATE_CANCELLED
319     Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "UpdateCloudARPin Future for CloudARPin %ls %ls CANCELLED", *CloudARPin->GetDebugName().ToString(), *CloudARPin->GetCloudID())
320     Вызывает CloudARPin->UpdateCloudState(ECloudARPinCloudState::Cancelled)
321     Вызывает CloudARPin->ReleaseFuture()
322     Завершает вызов без значения
324   Ветка AR_FUTURE_STATE_DONE
326     Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "UpdateCloudARPin Future for CloudARPin %ls %ls DONE", *CloudARPin->GetDebugName().ToString(), *CloudARPin->GetCloudID())
328     Выбор ветви — switch (CloudARPin->GetFuture()->GetFutureType())
330       Ветка ECloudAnchorFutureType::Host
332         Объявляет — ArHostCloudAnchorFuture* HostFuture = CloudARPin->GetFuture()->AsHostFuture();
333         Вызывает check(HostFuture)
334         Объявляет — ArCloudAnchorState CloudAnchorState;
335         Вызывает ArHostCloudAnchorFuture_getResultCloudAnchorState(SessionHandle, HostFuture, &CloudAnchorState)
336         Вызывает CloudARPin->UpdateCloudState(ToARPinCloudState(CloudAnchorState))
338         Если (CloudAnchorState == AR_CLOUD_ANCHOR_STATE_SUCCESS)
340           Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "UpdateCloudARPin Future for Host of CloudARPin %ls (%ls) AR_CLOUD_ANCHOR_STATE_SUCCESS", *CloudARPin->GetDebugName().ToString(), *CloudARPin->GetCloudID())
342           Объявляет — char* RawCloudID;
343           Вызывает ArHostCloudAnchorFuture_acquireResultCloudAnchorId(SessionHandle, HostFuture, &RawCloudID)
344           Вызывает CloudARPin->SetCloudID(ANSI_TO_TCHAR(RawCloudID))
345           Вызывает ArString_release(RawCloudID)
347         Иначе
349           Вызывает UE_LOGF(LogGoogleARCoreServices, Warning, "UpdateCloudARPin Future for Host of CloudARPin %ls (%ls) not success: %i %ls", *CloudARPin->GetDebugName().ToString(), *CloudARPin->GetCloudID(), (int)CloudAnchorState, ToTCHAR(CloudAnchorState))
352         Вызывает CloudARPin->ReleaseFuture()
353         Завершает вызов без значения
355       Ветка ECloudAnchorFutureType::Resolve
357         Объявляет — ArResolveCloudAnchorFuture* ResolveFuture = CloudARPin->GetFuture()->AsResolveFuture();
358         Вызывает check(ResolveFuture)
359         Объявляет — ArCloudAnchorState CloudAnchorState;
360         Вызывает ArResolveCloudAnchorFuture_getResultCloudAnchorState(SessionHandle, ResolveFuture, &CloudAnchorState)
362         Если (CloudAnchorState == AR_CLOUD_ANCHOR_STATE_SUCCESS)
364           Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "UpdateCloudARPin Future for Resolve of CloudARPin %ls (%ls) AR_CLOUD_ANCHOR_STATE_SUCCESS", *CloudARPin->GetDebugName().ToString(), *CloudARPin->GetCloudID())
366           Объявляет — ArAnchor* AnchorHandle = nullptr;
367           Вызывает ArResolveCloudAnchorFuture_acquireResultAnchor(SessionHandle, ResolveFuture, &AnchorHandle)
369           Объявляет — ArPose* PoseHandle = nullptr;
370           Объявляет — float WorldToMeterScale = ARSystem->GetXRTrackingSystem()->GetWorldToMetersScale();
371           Вызывает ArPose_create(SessionHandle, nullptr, &PoseHandle)
373           Вызывает ArAnchor_getPose(SessionHandle, AnchorHandle, PoseHandle)
375           Объявляет — FTransform PinTrackingTransform = ARCorePoseToUnrealTransform(PoseHandle, SessionHandle, WorldToMeterScale);
376           Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "UpdateCloudARPin PinTrackingTransform %ls", *PinTrackingTransform.ToString())
377           Вызывает CloudARPin->InitARPin(ARSystem, nullptr, PinTrackingTransform, nullptr, FName(TEXT("Cloud AR Pin(Acquired)")))
378           Вызывает CloudARPin->UpdateCloudState(ToARPinCloudState(CloudAnchorState))
380           Вызывает HandleToCloudPinMap.Add(AnchorHandle, CloudARPin)
382           Вызывает ArPose_destroy(PoseHandle)
384         Иначе
386           Вызывает UE_LOGF(LogGoogleARCoreServices, Warning, "UpdateCloudARPin Future for Resolve of CloudARPin %ls (%ls) not success: %i %ls", *CloudARPin->GetDebugName().ToString(), *CloudARPin->GetCloudID(), (int)CloudAnchorState, ToTCHAR(CloudAnchorState))
389         Вызывает CloudARPin->ReleaseFuture()
390         Завершает вызов без значения
393       Ветка default
394         Вызывает check(false)
395         Завершает вызов без значения
397     Вызывает check(false)
399   Ветка default
400     Вызывает check(false)
```

<a id="sym-591699"></a>

## FGoogleARCoreCloudARPinManager::CreateAndHostCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 407 · function

```
UCloudARPin * FGoogleARCoreCloudARPinManager::CreateAndHostCloudARPin(UARPin * PinToHost,int32 LifetimeInDays,EARPinCloudTaskResult & OutTaskResult)
```

Внешние ветви препроцессора по исходному тексту

```
#if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
```

AST · строки 407–457

```
409 Ветка препроцессора — #if ARCORE_SERVICE_SUPPORTED_PLATFORM
410   Если (PinToHost == nullptr)
412     Записывает в OutTaskResult значение EARPinCloudTaskResult::InvalidPin
413     Возвращает nullptr
416   Объявляет — float WorldToMeterScale = ARSystem->GetXRTrackingSystem()->GetWorldToMetersScale();
417   Объявляет — ArSession* SessionHandle = GetSessionHandle();
418   Объявляет — ArAnchor* NewAnchorHandle = nullptr;
419   Ветка препроцессора — #if PLATFORM_ANDROID
420     Объявляет — ArAnchor* AnchorHandle = reinterpret_cast<ArAnchor*> (PinToHost->GetNativeResource());
421     Вызывает ensure(AnchorHandle != nullptr)
423     Записывает в OutTaskResult значение ToCloudTaskResult(ArSession_hostAndAcquireNewCloudAnchor(SessionHandle, AnchorHandle, &NewAnchorHandle))
424     Ветка препроцессора — #elif PLATFORM_IOS
425       Объявляет — ARKitAnchor* AnchorHandle = nullptr;
426       Объявляет — ArPose *PoseHandle = nullptr;
427       Вызывает ArPose_create(SessionHandle, nullptr, &PoseHandle)
428       Вызывает UnrealTransformToARCorePose(PinToHost->GetLocalToTrackingTransform_NoAlignment(), SessionHandle, &PoseHandle, WorldToMeterScale)
429       Вызывает ARKitAnchor_create(PoseHandle, &AnchorHandle)
431       Вызывает ArPose_destroy(PoseHandle)
432       Записывает в PoseHandle значение nullptr
434       Записывает в OutTaskResult значение ToCloudTaskResult(ArSession_hostAndAcquireNewCloudAnchor(SessionHandle, AnchorHandle, &NewAnchorHandle))
437   Вызывает UE_LOGF(LogGoogleARCoreServices, Log, "ArSession_hostAndAcquireNewCloudAnchor returns TaskResult: %u, Anchor: %p", (int)OutTaskResult, NewAnchorHandle)
439   Объявляет — UCloudARPin* NewCloudARPin = nullptr;
441   Если (OutTaskResult == EARPinCloudTaskResult::Started)
443     Записывает в NewCloudARPin значение NewObject<UCloudARPin>()
444     Объявляет — FTransform PinTrackingTransform = PinToHost->GetLocalToTrackingTransform_NoAlignment();
445     Вызывает NewCloudARPin->InitARPin(ARSystem, nullptr, PinTrackingTransform, PinToHost->GetTrackedGeometry(), FName(TEXT("Cloud AR Pin(Hosted)")))
447     Вызывает UpdateCloudARPin(NewCloudARPin, SessionHandle, NewAnchorHandle)
449     Вызывает AllCloudARPins.Add(NewCloudARPin)
450     Вызывает HandleToCloudPinMap.Add(NewAnchorHandle, NewCloudARPin)
453   Возвращает NewCloudARPin
454   Ветка препроцессора — #else
455     Возвращает nullptr
```

<a id="sym-591700"></a>

## FGoogleARCoreCloudARPinManager::ResolveAndCreateCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 459 · function

```
UCloudARPin * FGoogleARCoreCloudARPinManager::ResolveAndCreateCloudARPin(FString CloudID,EARPinCloudTaskResult & OutTaskResult)
```

Внешние ветви препроцессора по исходному тексту

```
#if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
```

AST · строки 459–490

```
461 Ветка препроцессора — #if ARCORE_SERVICE_SUPPORTED_PLATFORM
462   Объявляет — ArSession* SessionHandle = GetSessionHandle();
463   Объявляет — ArAnchor* AnchorHandle = nullptr;
464   Объявляет — ArPose *PoseHandle = nullptr;
465   Объявляет — float WorldToMeterScale = ARSystem->GetXRTrackingSystem()->GetWorldToMetersScale();
466   Вызывает ArPose_create(SessionHandle, nullptr, &PoseHandle)
468   Записывает в OutTaskResult значение ToCloudTaskResult( ArSession_resolveAndAcquireNewCloudAnchor(SessionHandle, TCHAR_TO_ANSI(*CloudID), &AnchorHandle))
470   Вызывает UE_LOGF(LogGoogleARCoreServices, Log, "ArSession_resolveAndAcquireNewCloudAnchor returns TaskResult: %d, Anchor: %p, CloudID: %ls", (int)OutTaskResult, AnchorHandle, *CloudID)
471   Вызывает ensure(AnchorHandle != nullptr)
473   Вызывает ArAnchor_getPose(SessionHandle, AnchorHandle, PoseHandle)
475   Объявляет — UCloudARPin* NewCloudARPin = NewObject<UCloudARPin>();
476   Объявляет — FTransform PinTrackingTransform = ARCorePoseToUnrealTransform(PoseHandle, SessionHandle, WorldToMeterScale);
477   Вызывает NewCloudARPin->InitARPin(ARSystem, nullptr, PinTrackingTransform, nullptr, FName(TEXT("Cloud AR Pin(Acquired)")))
479   Вызывает UpdateCloudARPin(NewCloudARPin, SessionHandle, AnchorHandle)
481   Вызывает AllCloudARPins.Add(NewCloudARPin)
482   Вызывает HandleToCloudPinMap.Add(AnchorHandle, NewCloudARPin)
484   Вызывает ArPose_destroy(PoseHandle)
486   Возвращает NewCloudARPin
487   Ветка препроцессора — #else
488     Возвращает nullptr
```

<a id="sym-591701"></a>

## FGoogleARCoreCloudARPinManager::CreateAndHostCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 493 · function

```
UCloudARPin * FGoogleARCoreCloudARPinManager::CreateAndHostCloudARPin(UARPin * PinToHost,int32 LifetimeInDays,EARPinCloudTaskResult & OutTaskResult)
```

Внешние ветви препроцессора по исходному тексту

```
#if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC → #else // ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
```

AST · строки 493–545

```
495 Ветка препроцессора — #if ARCORE_SERVICE_SUPPORTED_PLATFORM
496   Если (PinToHost == nullptr)
498     Записывает в OutTaskResult значение EARPinCloudTaskResult::InvalidPin
499     Возвращает nullptr
502   Объявляет — float WorldToMeterScale = ARSystem->GetXRTrackingSystem()->GetWorldToMetersScale();
503   Объявляет — ArSession* SessionHandle = GetSessionHandle();
504   Ветка препроцессора — #if PLATFORM_ANDROID
505     Объявляет — GoogleARFutureHolderPtr FutureHolder = FGoogleARFutureHolder::MakeHostFuture();
506     Объявляет — ArAnchor* AnchorHandle = reinterpret_cast<ArAnchor*> (PinToHost->GetNativeResource());
507     Вызывает ensure(AnchorHandle != nullptr)
509     Объявляет — ArStatus Result = ArSession_hostCloudAnchorAsync(SessionHandle, AnchorHandle, LifetimeInDays, nullptr, nullptr, FutureHolder->GetHostFuturePtr());
510     Записывает в OutTaskResult значение ToCloudTaskResult(Result)
511     Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "ArSession_hostCloudAnchorAsync returns TaskResult: %i for Anchor: %p", (int)OutTaskResult, AnchorHandle)
513     Ветка препроцессора — #elif PLATFORM_IOS
514       Объявляет — ARKitAnchor* AnchorHandle = nullptr;
515       Объявляет — ARKitAnchor* ExistingAnchorHandle = nullptr;
516       Объявляет — ArPose* PoseHandle = nullptr;
517       Вызывает ArPose_create(SessionHandle, nullptr, &PoseHandle)
518       Вызывает UnrealTransformToARCorePose(PinToHost->GetLocalToTrackingTransform_NoAlignment(), SessionHandle, &PoseHandle, WorldToMeterScale)
519       Вызывает ARKitAnchor_create(PoseHandle, &ExistingAnchorHandle)
521       Вызывает ArPose_destroy(PoseHandle)
522       Записывает в PoseHandle значение nullptr
524       Записывает в OutTaskResult значение ToCloudTaskResult(ArSession_hostAndAcquireNewCloudAnchor(SessionHandle, ExistingAnchorHandle, &AnchorHandle))
525       Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "ArSession_hostAndAcquireNewCloudAnchor returns TaskResult: %u, Anchor: %p", (int)OutTaskResult, AnchorHandle)
528   Объявляет — UCloudARPin* NewCloudARPin = nullptr;
529   Если (OutTaskResult == EARPinCloudTaskResult::Started || OutTaskResult == EARPinCloudTaskResult::Success)
531     Записывает в NewCloudARPin значение NewObject<UCloudARPin>()
532     Объявляет — FTransform PinTrackingTransform = PinToHost->GetLocalToTrackingTransform_NoAlignment();
533     Вызывает NewCloudARPin->InitARPin(ARSystem, nullptr, PinTrackingTransform, PinToHost->GetTrackedGeometry(), FName(TEXT("Cloud AR Pin(Hosted)")))
534     Вызывает NewCloudARPin->SetFuture(FutureHolder)
536     Вызывает AllCloudARPins.Add(NewCloudARPin)
537     Вызывает PendingCloudARPins.Add(NewCloudARPin)
538     Вызывает HandleToCloudPinMap.Add(AnchorHandle, NewCloudARPin)
541   Возвращает NewCloudARPin
542   Ветка препроцессора — #else
543     Возвращает nullptr
```

<a id="sym-591702"></a>

## FGoogleARCoreCloudARPinManager::ResolveAndCreateCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 547 · function

```
UCloudARPin * FGoogleARCoreCloudARPinManager::ResolveAndCreateCloudARPin(FString CloudID,EARPinCloudTaskResult & OutTaskResult)
```

Внешние ветви препроцессора по исходному тексту

```
#if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC → #else // ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
```

AST · строки 547–571

```
549 Ветка препроцессора — #if ARCORE_SERVICE_SUPPORTED_PLATFORM
550   Объявляет — ArSession* SessionHandle = GetSessionHandle();
552   Объявляет — GoogleARFutureHolderPtr FutureHolder = FGoogleARFutureHolder::MakeResolveFuture();
553   Объявляет — ArResolveCloudAnchorFuture* ResolveFutureHandle = nullptr;
554   Записывает в OutTaskResult значение ToCloudTaskResult(ArSession_resolveCloudAnchorAsync(SessionHandle, TCHAR_TO_ANSI(*CloudID), nullptr, nullptr, FutureHolder->GetResolveFuturePtr()))
556   Объявляет — UCloudARPin* NewCloudARPin = nullptr;
557   Если (OutTaskResult == EARPinCloudTaskResult::Started || OutTaskResult == EARPinCloudTaskResult::Success)
559     Записывает в NewCloudARPin значение NewObject<UCloudARPin>()
560     Вызывает NewCloudARPin->SetFuture(FutureHolder)
561     Вызывает NewCloudARPin->SetCloudID(CloudID)
563     Вызывает AllCloudARPins.Add(NewCloudARPin)
564     Вызывает PendingCloudARPins.Add(NewCloudARPin)
567   Возвращает NewCloudARPin
568   Ветка препроцессора — #else
569     Возвращает nullptr
```

<a id="sym-591703"></a>

## FGoogleARCoreCloudARPinManager::RemoveCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 574 · function

```
void FGoogleARCoreCloudARPinManager::RemoveCloudARPin(UCloudARPin * PinToRemove)
```

AST · строки 574–595

```
576 Ветка препроцессора — #if ARCORE_SERVICE_SUPPORTED_PLATFORM
577   Объявляет — auto Key = HandleToCloudPinMap.FindKey(PinToRemove);
578   Если (Key == nullptr)
580     Завершает вызов без значения
582   Объявляет — ArAnchor* AnchorHandle = *Key;
584   Если (AnchorHandle != nullptr)
586     Вызывает ArAnchor_detach(GetSessionHandle(), AnchorHandle)
587     Вызывает ArAnchor_release(AnchorHandle)
589     Вызывает PinToRemove->OnTrackingStateChanged(EARTrackingState::StoppedTracking)
591     Вызывает HandleToCloudPinMap.Remove(AnchorHandle)
592     Вызывает AllCloudARPins.Remove(PinToRemove)
```

<a id="sym-591704"></a>

## FGoogleARCoreCloudARPinManager::Tick

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 597 · function

```
void FGoogleARCoreCloudARPinManager::Tick()
```

AST · строки 597–602

```
599 Ветка препроцессора — #if ARCORE_SERVICE_SUPPORTED_PLATFORM
600   Вызывает UpdateAllCloudARPins()
```

<a id="sym-591705"></a>

## FGoogleARCoreCloudARPinManager::UpdateAllCloudARPins

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 604 · function

```
void FGoogleARCoreCloudARPinManager::UpdateAllCloudARPins()
```

AST · строки 604–680

```
606 Ветка препроцессора — #if ARCORE_SERVICE_SUPPORTED_PLATFORM
607   Объявляет — ArSession* SessionHandle = GetSessionHandle();
608   Если (SessionHandle == nullptr)
610     Завершает вызов без значения
613   Объявляет — ArFrame* FrameHandle = GetARFrameHandle();
614   Если (FrameHandle == nullptr)
616     Завершает вызов без значения
619   Ветка препроцессора — #if !ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
621     Перебор — for (UCloudARPin* CloudPin : PendingCloudARPins)
623       Вызывает UpdateCloudARPin(CloudPin, SessionHandle)
626     Вызывает PendingCloudARPins.RemoveAllSwap([](const UCloudARPin* CloudPin) { return !CloudPin->IsPending(); })
629   Объявляет — float WorldToMeterScale = ARSystem->GetXRTrackingSystem()->GetWorldToMetersScale();
631   Объявляет — ArAnchorList* UpdatedAnchorListHandle = nullptr;
632   Вызывает ArAnchorList_create(SessionHandle, &UpdatedAnchorListHandle)
633   Ветка препроцессора — #if PLATFORM_ANDROID
634     Вызывает ArFrame_getUpdatedAnchors(SessionHandle, FrameHandle, UpdatedAnchorListHandle)
635     Ветка препроцессора — #elif PLATFORM_IOS
636       Вызывает ArSession_getAllAnchors(SessionHandle, UpdatedAnchorListHandle)
639   Объявляет — int AnchorListSize = 0;
640   Вызывает ArAnchorList_getSize(SessionHandle, UpdatedAnchorListHandle, &AnchorListSize)
642   Объявляет — ArPose* SketchPoseHandle;
643   Вызывает ArPose_create(SessionHandle, nullptr, &SketchPoseHandle)
644   Цикл — for (int i = 0; i < AnchorListSize; i++)
646     Объявляет — ArAnchor* AnchorHandle = nullptr;
647     Вызывает ArAnchorList_acquireItem(SessionHandle, UpdatedAnchorListHandle, i, &AnchorHandle)
649     Объявляет — ArTrackingState AnchorTrackingState;
650     Вызывает ArAnchor_getTrackingState(SessionHandle, AnchorHandle, &AnchorTrackingState)
651     Если (!HandleToCloudPinMap.Contains(AnchorHandle))
653       Переходит к следующей итерации — continue;
657     Объявляет — UCloudARPin* CloudPin = HandleToCloudPinMap[AnchorHandle];
658     Если (CloudPin->GetTrackingState() != EARTrackingState::StoppedTracking)
660       Вызывает CloudPin->OnTrackingStateChanged(ToARTrackingState(AnchorTrackingState))
663     Если (CloudPin->GetTrackingState() == EARTrackingState::Tracking)
665       Вызывает ArAnchor_getPose(SessionHandle, AnchorHandle, SketchPoseHandle)
666       Объявляет — FTransform AnchorPose = ARCorePoseToUnrealTransform(SketchPoseHandle, SessionHandle, WorldToMeterScale);
667       Вызывает CloudPin->OnTransformUpdated(AnchorPose)
670     Ветка препроцессора — #if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
672       Вызывает UpdateCloudARPin(CloudPin, SessionHandle, AnchorHandle)
675     Вызывает ArAnchor_release(AnchorHandle)
677   Вызывает ArAnchorList_destroy(UpdatedAnchorListHandle)
678   Вызывает ArPose_destroy(SketchPoseHandle)
```

<a id="sym-591706"></a>

## FGoogleARCoreCloudARPinManager::UpdateAllCloudARPins::__anon5eaf1e6f0202

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.cpp, строка 626 · function

```
FGoogleARCoreCloudARPinManager::UpdateAllCloudARPins::__anon5eaf1e6f0202(const UCloudARPin* CloudPin)
```

Лямбда AST · строки 626–626

```
626 Захват лямбды — []
626 Возвращает !CloudPin->IsPending()
```

<a id="sym-591707"></a>

## FGoogleARCoreCloudARPinManager::CreateCloudARPinManager

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 15 · prototype

```
FGoogleARCoreCloudARPinManager * FGoogleARCoreCloudARPinManager::CreateCloudARPinManager(TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> InArSystem)
```

[Разбор связанной реализации](symbols-0592.md#sym-591696)

<a id="sym-591708"></a>

## FGoogleARCoreCloudARPinManager::IsCloudARPinModeSupported

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 18 · prototype

```
bool FGoogleARCoreCloudARPinManager::IsCloudARPinModeSupported(EARPinCloudMode NewMode)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-591709"></a>

## FGoogleARCoreCloudARPinManager::SetCloudARPinMode

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 20 · prototype

```
bool FGoogleARCoreCloudARPinManager::SetCloudARPinMode(EARPinCloudMode NewMode)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-591710"></a>

## FGoogleARCoreCloudARPinManager::CreateAndHostCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 23 · prototype

```
UCloudARPin * FGoogleARCoreCloudARPinManager::CreateAndHostCloudARPin(UARPin * PinToHost,int32 LifetimeInDays,EARPinCloudTaskResult & OutTaskResult)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0592.md#sym-591699) · [вариант 2](symbols-0592.md#sym-591701)

Комментарий исходника

```
Start a background task to host a CloudARPin.
```

<a id="sym-591711"></a>

## FGoogleARCoreCloudARPinManager::ResolveAndCreateCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 26 · prototype

```
UCloudARPin * FGoogleARCoreCloudARPinManager::ResolveAndCreateCloudARPin(FString CloudID,EARPinCloudTaskResult & OutTaskResult)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0592.md#sym-591700) · [вариант 2](symbols-0592.md#sym-591702)

Комментарий исходника

```
Start a background task to create a new CloudARPin and resolve it from the CloudID.
```

<a id="sym-591712"></a>

## FGoogleARCoreCloudARPinManager::RemoveCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 28 · prototype

```
void FGoogleARCoreCloudARPinManager::RemoveCloudARPin(UCloudARPin * PinToRemove)
```

[Разбор связанной реализации](symbols-0592.md#sym-591703)

<a id="sym-591713"></a>

## FGoogleARCoreCloudARPinManager::GetAllCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 31 · function

```
TArray<UCloudARPin * > FGoogleARCoreCloudARPinManager::GetAllCloudARPin()
```

Возвращает результат ObjectPtrDecay с аргументами AllCloudARPins. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает ObjectPtrDecay(AllCloudARPins)
```

<a id="sym-591714"></a>

## FGoogleARCoreCloudARPinManager::Tick

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 37 · prototype

```
void FGoogleARCoreCloudARPinManager::Tick()
```

[Разбор связанной реализации](symbols-0592.md#sym-591704)

Комментарий исходника

```
Tick the CloudARPinManager.
```

<a id="sym-591715"></a>

## FGoogleARCoreCloudARPinManager::~FGoogleARCoreCloudARPinManager

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 41 · function

```
FGoogleARCoreCloudARPinManager::~FGoogleARCoreCloudARPinManager()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-591716"></a>

## FGoogleARCoreCloudARPinManager::FGoogleARCoreCloudARPinManager

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 45 · function

```
FGoogleARCoreCloudARPinManager::FGoogleARCoreCloudARPinManager(TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> InArSystem)
```

AST · строки 45–49

```
46 Инициализирует — : ARSystem(InArSystem)
48 Вызывает ARSystem->OnAlignmentTransformUpdated.AddRaw(this, &FGoogleARCoreCloudARPinManager::OnAlignmentTransformUpdated)
```

<a id="sym-591717"></a>

## FGoogleARCoreCloudARPinManager::UpdateAllCloudARPins

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 51 · prototype

```
void FGoogleARCoreCloudARPinManager::UpdateAllCloudARPins()
```

[Разбор связанной реализации](symbols-0592.md#sym-591705)

<a id="sym-591718"></a>

## FGoogleARCoreCloudARPinManager::AddReferencedObjects

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 53 · function

```
void FGoogleARCoreCloudARPinManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 53–59

```
55 Перебор — for (auto& ARPin : AllCloudARPins)
57   Вызывает Collector.AddReferencedObject(ARPin)
```

<a id="sym-591719"></a>

## FGoogleARCoreCloudARPinManager::GetReferencerName

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 61 · function

```
FString FGoogleARCoreCloudARPinManager::GetReferencerName() const
```

AST · строки 61–64

```
63 Возвращает "GoogleARCoreCloudARPinManager"
```

<a id="sym-591720"></a>

## FGoogleARCoreCloudARPinManager::OnAlignmentTransformUpdated

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 66 · function

```
void FGoogleARCoreCloudARPinManager::OnAlignmentTransformUpdated(const FTransform & NewAlignmentTransform)
```

AST · строки 66–72

```
68 Перебор — for (UCloudARPin* ARPin : AllCloudARPins)
70   Вызывает ARPin->UpdateAlignmentTransform(NewAlignmentTransform)
```

<a id="sym-591721"></a>

## FGoogleARCoreCloudARPinManager::UpdateCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 82 · prototype

```
void FGoogleARCoreCloudARPinManager::UpdateCloudARPin(UCloudARPin * CloudARPin,ArSession * SessionHandle)
```

[Разбор связанной реализации](symbols-0592.md#sym-591698)

<a id="sym-591722"></a>

## FGoogleARCoreCloudARPinManager::GetSessionHandle

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 84 · prototype

```
ArSession * FGoogleARCoreCloudARPinManager::GetSessionHandle()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-591723"></a>

## FGoogleARCoreCloudARPinManager::GetARFrameHandle

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreCloudARPinManager.h, строка 86 · prototype

```
ArFrame * FGoogleARCoreCloudARPinManager::GetARFrameHandle()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-591724"></a>

## UGoogleARCoreServicesFunctionLibrary::ConfigGoogleARCoreServices

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 9 · function

```
bool UGoogleARCoreServicesFunctionLibrary::ConfigGoogleARCoreServices(FGoogleARCoreServicesConfig ServiceConfig)
```

AST · строки 9–12

```
11 Возвращает FGoogleARCoreServicesModule::GetARCoreServicesManager()->ConfigGoogleARCoreServices(ServiceConfig)
```

<a id="sym-591725"></a>

## FARCoreServicesHostARPinAction::FARCoreServicesHostARPinAction

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 28 · function

```
FARCoreServicesHostARPinAction::FARCoreServicesHostARPinAction(const FLatentActionInfo & InLatentInfo,UARPin * InPinToHost,int32 InLifetimeInDays,EARPinCloudTaskResult & InHostingResult,UCloudARPin * & InCloudARPin)
```

AST · строки 28–40

```
29 Инициализирует — : FPendingLatentAction() , ExecutionFunction(InLatentInfo.ExecutionFunction) , OutputLink(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , bHostStarted(false) , NewCloudARPin(nullptr) , LifetimeInDays(InLifetimeInDays) , PinToHost(InPinToHost) , OutHostingResult(InHostingResult) , OutCloudARPin(InCloudARPin)
40 Пустое тело функции.
```

<a id="sym-591726"></a>

## FARCoreServicesHostARPinAction::UpdateOperation

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 42 · function

```
void FARCoreServicesHostARPinAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 42–76

```
44 Если (!bHostStarted)
46   Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "Creating and Hosting CloudARPin.")
47   Записывает в NewCloudARPin значение FGoogleARCoreServicesModule::GetARCoreServicesManager()->CreateAndHostCloudARPin(PinToHost, LifetimeInDays, OutHostingResult)
48   Если (OutHostingResult != EARPinCloudTaskResult::Started)
51     Записывает в OutCloudARPin значение NewCloudARPin
52     Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
54   Записывает в bHostStarted значение true
56 Иначе
58   Объявляет — ECloudARPinCloudState CloudState = NewCloudARPin->GetARPinCloudState();
59   Если (CloudState == ECloudARPinCloudState::InProgress)
61     Завершает вызов без значения
63   Если (CloudState == ECloudARPinCloudState::Success && !NewCloudARPin->GetCloudID().IsEmpty())
65     Записывает в OutHostingResult значение EARPinCloudTaskResult::Success
67   Иначе
69     Записывает в OutHostingResult значение EARPinCloudTaskResult::Failed
71   Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "Creating and Hosting Finished with TaskResult: %d.", (int)OutHostingResult)
72   Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "CloudARPin Id: %ls", *NewCloudARPin->GetCloudID())
73   Записывает в OutCloudARPin значение NewCloudARPin
74   Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-591727"></a>

## FARCoreServicesHostARPinAction::GetDescription

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 78 · function

```
FString FARCoreServicesHostARPinAction::GetDescription() const
```

AST · строки 78–81

```
80 Возвращает FString::Printf(TEXT("Hosting CloudARPin."))
```

<a id="sym-591728"></a>

## UGoogleARCoreServicesFunctionLibrary::CreateAndHostCloudARPinLatentAction

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 85 · function

```
void UGoogleARCoreServicesFunctionLibrary::CreateAndHostCloudARPinLatentAction(UObject * WorldContextObject,struct FLatentActionInfo LatentInfo,UARPin * ARPinToHost,int32 LifetimeInDays,EARPinCloudTaskResult & OutHostingResult,UCloudARPin * & OutCloudARPin)
```

AST · строки 85–104

```
87 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
89   Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "Create Host CloudARPin Action. UUID: %d", LatentInfo.UUID)
90   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
92   Объявляет — FARCoreServicesHostARPinAction* ExistAction = reinterpret_cast<FARCoreServicesHostARPinAction*>( LatentManager.FindExistingAction<FARCoreServicesHostARPinAction>(LatentInfo.CallbackTarget, LatentInfo.UUID));
94   Если (ExistAction == nullptr || ExistAction->PinToHost != ARPinToHost)
96     Объявляет — FARCoreServicesHostARPinAction* NewAction = new FARCoreServicesHostARPinAction(LatentInfo, ARPinToHost, LifetimeInDays, OutHostingResult, OutCloudARPin);
97     Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
99   Иначе
101     Вызывает UE_LOGF(LogGoogleARCoreServices, Verbose, "Skipping Create Host CloudARPin latent action.")
```

<a id="sym-591729"></a>

## FARCoreServicesResolveARPinAction::FARCoreServicesResolveARPinAction

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 119 · function

```
FARCoreServicesResolveARPinAction::FARCoreServicesResolveARPinAction(const FLatentActionInfo & InLatentInfo,FString InCloudID,EARPinCloudTaskResult & InHostingResult,UCloudARPin * & InCloudARPin)
```

AST · строки 119–129

```
120 Инициализирует — : FPendingLatentAction() , ExecutionFunction(InLatentInfo.ExecutionFunction) , OutputLink(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , bAcquireStarted(false) , NewCloudARPin(nullptr) , CloudID(InCloudID) , OutHostingResult(InHostingResult) , OutCloudARPin(InCloudARPin)
129 Пустое тело функции.
```

<a id="sym-591730"></a>

## FARCoreServicesResolveARPinAction::UpdateOperation

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 131 · function

```
void FARCoreServicesResolveARPinAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 131–162

```
133 Если (!bAcquireStarted)
135   Записывает в NewCloudARPin значение FGoogleARCoreServicesModule::GetARCoreServicesManager()->ResolveAncCreateCloudARPin(CloudID, OutHostingResult)
136   Если (OutHostingResult != EARPinCloudTaskResult::Started)
139     Записывает в OutCloudARPin значение NewCloudARPin
140     Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
142   Записывает в bAcquireStarted значение true
144 Иначе
146   Объявляет — ECloudARPinCloudState CloudState = NewCloudARPin->GetARPinCloudState();
147   Если (CloudState == ECloudARPinCloudState::InProgress)
149     Завершает вызов без значения
151   Если (CloudState == ECloudARPinCloudState::Success && !NewCloudARPin->GetCloudID().IsEmpty())
153     Записывает в OutHostingResult значение EARPinCloudTaskResult::Success
155   Иначе
157     Записывает в OutHostingResult значение EARPinCloudTaskResult::Failed
159   Записывает в OutCloudARPin значение NewCloudARPin
160   Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-591731"></a>

## FARCoreServicesResolveARPinAction::GetDescription

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 164 · function

```
FString FARCoreServicesResolveARPinAction::GetDescription() const
```

AST · строки 164–167

```
166 Возвращает FString::Printf(TEXT("Resolve CloudARPin."))
```

<a id="sym-591732"></a>

## UGoogleARCoreServicesFunctionLibrary::CreateAndResolveCloudARPinLatentAction

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 171 · function

```
void UGoogleARCoreServicesFunctionLibrary::CreateAndResolveCloudARPinLatentAction(UObject * WorldContextObject,struct FLatentActionInfo LatentInfo,FString CloudId,EARPinCloudTaskResult & OutAcquiringResult,UCloudARPin * & OutCloudARPin)
```

AST · строки 171–186

```
173 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
175   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
176   Если (LatentManager.FindExistingAction<FARCoreServicesResolveARPinAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
178     Объявляет — FARCoreServicesResolveARPinAction* NewAction = new FARCoreServicesResolveARPinAction(LatentInfo, CloudId, OutAcquiringResult, OutCloudARPin);
179     Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
181   Иначе
183     Вызывает UE_LOGF(LogGoogleARCoreServices, Log, "Skipping Create Host CloudARPin latent action %d.", LatentInfo.UUID)
```

<a id="sym-591733"></a>

## UGoogleARCoreServicesFunctionLibrary::CreateAndHostCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 188 · function

```
UCloudARPin * UGoogleARCoreServicesFunctionLibrary::CreateAndHostCloudARPin(UARPin * ARPinToHost,int32 LifetimeInDays,EARPinCloudTaskResult & OutTaskResult)
```

AST · строки 188–191

```
190 Возвращает FGoogleARCoreServicesModule::GetARCoreServicesManager()->CreateAndHostCloudARPin(ARPinToHost, LifetimeInDays, OutTaskResult)
```

<a id="sym-591734"></a>

## UGoogleARCoreServicesFunctionLibrary::CreateAndResolveCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 193 · function

```
UCloudARPin * UGoogleARCoreServicesFunctionLibrary::CreateAndResolveCloudARPin(FString CloudId,EARPinCloudTaskResult & OutTaskResult)
```

AST · строки 193–196

```
195 Возвращает FGoogleARCoreServicesModule::GetARCoreServicesManager()->ResolveAncCreateCloudARPin(CloudId, OutTaskResult)
```

<a id="sym-591735"></a>

## UGoogleARCoreServicesFunctionLibrary::RemoveCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 198 · function

```
void UGoogleARCoreServicesFunctionLibrary::RemoveCloudARPin(UCloudARPin * PinToRemove)
```

AST · строки 198–201

```
200 Вызывает FGoogleARCoreServicesModule::GetARCoreServicesManager()->RemoveCloudARPin(PinToRemove)
```

<a id="sym-591736"></a>

## UGoogleARCoreServicesFunctionLibrary::GetAllCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesFunctionLibrary.cpp, строка 203 · function

```
TArray<UCloudARPin * > UGoogleARCoreServicesFunctionLibrary::GetAllCloudARPin()
```

AST · строки 203–206

```
205 Возвращает FGoogleARCoreServicesModule::GetARCoreServicesManager()->GetAllCloudARPin()
```

<a id="sym-591737"></a>

## FGoogleARCoreServicesManager::FGoogleARCoreServicesManager

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 8 · function

```
FGoogleARCoreServicesManager::FGoogleARCoreServicesManager()
```

AST · строки 8–15

```
9 Инициализирует — : bHasValidARSystem(false) , bCloudARPinEnabled(false) , ARSystem(nullptr) , CloudARPinManager(nullptr)
14 Записывает в CurrentServicesConfig.ARPinCloudMode значение EARPinCloudMode::Disabled
```

<a id="sym-591738"></a>

## FGoogleARCoreServicesManager::~FGoogleARCoreServicesManager

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 17 · function

```
FGoogleARCoreServicesManager::~FGoogleARCoreServicesManager()
```

AST · строки 17–23

```
19 Если (bHasValidARSystem)
21   Вызывает FWorldDelegates::OnWorldTickStart.RemoveAll(this)
```

<a id="sym-591739"></a>

## FGoogleARCoreServicesManager::ConfigGoogleARCoreServices

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 25 · function

```
bool FGoogleARCoreServicesManager::ConfigGoogleARCoreServices(FGoogleARCoreServicesConfig & ServiceConfig)
```

AST · строки 25–54

```
27 Если (!bHasValidARSystem)
29   Если (InitARSystem())
31     Записывает в bHasValidARSystem значение true
33   Иначе
35     Возвращает false
39 Записывает в CurrentServicesConfig значение ServiceConfig
41 Если (bHasValidARSystem && ARSystem->GetARSessionStatus().Status != EARSessionStatus::Running)
44   Возвращает CloudARPinManager->IsCloudARPinModeSupported(CurrentServicesConfig.ARPinCloudMode)
47 Объявляет — bool bConfigSucceed = CloudARPinManager->SetCloudARPinMode(CurrentServicesConfig.ARPinCloudMode);
48 Если (bConfigSucceed)
50   Записывает в bCloudARPinEnabled значение CurrentServicesConfig.ARPinCloudMode == EARPinCloudMode::Enabled
53 Возвращает bConfigSucceed
```

<a id="sym-591740"></a>

## FGoogleARCoreServicesManager::CreateAndHostCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 56 · function

```
UCloudARPin * FGoogleARCoreServicesManager::CreateAndHostCloudARPin(UARPin * ARPinToHost,int32 LifetimeInDays,EARPinCloudTaskResult & OutTaskResult)
```

AST · строки 56–67

```
58 Записывает в OutTaskResult значение CheckCloudTaskError()
59 Если (OutTaskResult != EARPinCloudTaskResult::Success)
61   Возвращает nullptr
64 Объявляет — UCloudARPin* NewCloudARPin = CloudARPinManager->CreateAndHostCloudARPin(ARPinToHost, LifetimeInDays, OutTaskResult);
66 Возвращает NewCloudARPin
```

<a id="sym-591741"></a>

## FGoogleARCoreServicesManager::ResolveAncCreateCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 69 · function

```
UCloudARPin * FGoogleARCoreServicesManager::ResolveAncCreateCloudARPin(FString CloudId,EARPinCloudTaskResult & OutTaskResult)
```

AST · строки 69–80

```
71 Записывает в OutTaskResult значение CheckCloudTaskError()
72 Если (OutTaskResult != EARPinCloudTaskResult::Success)
74   Возвращает nullptr
77 Объявляет — UCloudARPin* NewCloudARPin = CloudARPinManager->ResolveAndCreateCloudARPin(CloudId, OutTaskResult);
79 Возвращает NewCloudARPin
```

<a id="sym-591742"></a>

## FGoogleARCoreServicesManager::RemoveCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 82 · function

```
void FGoogleARCoreServicesManager::RemoveCloudARPin(UCloudARPin * PinToRemove)
```

AST · строки 82–88

```
84 Если (bHasValidARSystem)
86   Вызывает CloudARPinManager->RemoveCloudARPin(PinToRemove)
```

<a id="sym-591743"></a>

## FGoogleARCoreServicesManager::GetAllCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 90 · function

```
TArray<UCloudARPin * > FGoogleARCoreServicesManager::GetAllCloudARPin()
```

AST · строки 90–98

```
92 Если (bHasValidARSystem)
94   Возвращает CloudARPinManager->GetAllCloudARPin()
97 Возвращает TArray<UCloudARPin*>()
```

<a id="sym-591744"></a>

## FGoogleARCoreServicesManager::InitARSystem

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 100 · function

```
bool FGoogleARCoreServicesManager::InitARSystem()
```

AST · строки 100–117

```
102 Записывает в ARSystem значение StaticCastSharedPtr<FXRTrackingSystemBase>(GEngine->XRSystem)->GetARCompositionComponent()
104 Если (ARSystem.IsValid())
106   Вызывает ARSystem->OnARSessionStarted.AddRaw(this, &FGoogleARCoreServicesManager::OnARSessionStarted)
108   Записывает в CloudARPinManager значение TUniquePtr<FGoogleARCoreCloudARPinManager>(FGoogleARCoreCloudARPinManager::CreateCloudARPinManager(ARSystem.ToSharedRef()))
109   Вызывает FWorldDelegates::OnWorldTickStart.AddRaw(this, &FGoogleARCoreServicesManager::OnWorldTickStart)
110   Возвращает true
112 Иначе
114   Вызывает UE_LOGF(LogGoogleARCoreServices, Log, "No valid ARSystem is found. GoogleARCoreServices will be disabled.")
115   Возвращает false
```

<a id="sym-591745"></a>

## FGoogleARCoreServicesManager::CheckCloudTaskError

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 119 · function

```
EARPinCloudTaskResult FGoogleARCoreServicesManager::CheckCloudTaskError()
```

AST · строки 119–136

```
121 Если (!bHasValidARSystem || !bCloudARPinEnabled)
123   Возвращает EARPinCloudTaskResult::CloudARPinNotEnabled
126 Если (ARSystem->GetARSessionStatus().Status != EARSessionStatus::Running)
128   Возвращает EARPinCloudTaskResult::SessionPaused
131 Если (ARSystem->GetTrackingQuality() != EARTrackingQuality::OrientationAndPosition)
133   Возвращает EARPinCloudTaskResult::NotTracking
135 Возвращает EARPinCloudTaskResult::Success
```

<a id="sym-591746"></a>

## FGoogleARCoreServicesManager::OnARSessionStarted

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 138 · function

```
void FGoogleARCoreServicesManager::OnARSessionStarted()
```

AST · строки 138–141

```
140 Записывает в bCloudARPinEnabled значение CloudARPinManager->SetCloudARPinMode(CurrentServicesConfig.ARPinCloudMode)
```

<a id="sym-591747"></a>

## FGoogleARCoreServicesManager::OnWorldTickStart

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.cpp, строка 144 · function

```
void FGoogleARCoreServicesManager::OnWorldTickStart(UWorld * World,ELevelTick TickType,float DeltaTime)
```

AST · строки 144–155

```
146 Если (!bHasValidARSystem)
148   Завершает вызов без значения
151 Если (bCloudARPinEnabled && ARSystem->GetARSessionStatus().Status == EARSessionStatus::Running)
153   Вызывает CloudARPinManager->Tick()
```

<a id="sym-591748"></a>

## FGoogleARCoreServicesManager::FGoogleARCoreServicesManager

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 16 · prototype

```
FGoogleARCoreServicesManager::FGoogleARCoreServicesManager()
```

[Разбор связанной реализации](symbols-0592.md#sym-591737)

<a id="sym-591749"></a>

## FGoogleARCoreServicesManager::~FGoogleARCoreServicesManager

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 18 · prototype

```
FGoogleARCoreServicesManager::~FGoogleARCoreServicesManager()
```

[Разбор связанной реализации](symbols-0592.md#sym-591738)

<a id="sym-591750"></a>

## FGoogleARCoreServicesManager::ConfigGoogleARCoreServices

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 20 · prototype

```
bool FGoogleARCoreServicesManager::ConfigGoogleARCoreServices(FGoogleARCoreServicesConfig & ServiceConfig)
```

[Разбор связанной реализации](symbols-0592.md#sym-591739)

<a id="sym-591751"></a>

## FGoogleARCoreServicesManager::CreateAndHostCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 22 · prototype

```
UCloudARPin * FGoogleARCoreServicesManager::CreateAndHostCloudARPin(UARPin * ARPinToHost,int32 InLifetimeInDays,EARPinCloudTaskResult & OutTaskResult)
```

[Разбор связанной реализации](symbols-0592.md#sym-591740)

<a id="sym-591752"></a>

## FGoogleARCoreServicesManager::ResolveAncCreateCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 24 · prototype

```
UCloudARPin * FGoogleARCoreServicesManager::ResolveAncCreateCloudARPin(FString CloudId,EARPinCloudTaskResult & OutTaskResult)
```

[Разбор связанной реализации](symbols-0592.md#sym-591741)

<a id="sym-591753"></a>

## FGoogleARCoreServicesManager::RemoveCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 26 · prototype

```
void FGoogleARCoreServicesManager::RemoveCloudARPin(UCloudARPin * PinToRemove)
```

[Разбор связанной реализации](symbols-0592.md#sym-591742)

<a id="sym-591754"></a>

## FGoogleARCoreServicesManager::GetAllCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 28 · prototype

```
TArray<UCloudARPin * > FGoogleARCoreServicesManager::GetAllCloudARPin()
```

[Разбор связанной реализации](symbols-0592.md#sym-591743)

<a id="sym-591755"></a>

## FGoogleARCoreServicesManager::InitARSystem

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 31 · prototype

```
bool FGoogleARCoreServicesManager::InitARSystem()
```

[Разбор связанной реализации](symbols-0592.md#sym-591744)

<a id="sym-591756"></a>

## FGoogleARCoreServicesManager::CheckCloudTaskError

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 33 · prototype

```
EARPinCloudTaskResult FGoogleARCoreServicesManager::CheckCloudTaskError()
```

[Разбор связанной реализации](symbols-0592.md#sym-591745)

<a id="sym-591757"></a>

## FGoogleARCoreServicesManager::OnARSessionStarted

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 35 · prototype

```
void FGoogleARCoreServicesManager::OnARSessionStarted()
```

[Разбор связанной реализации](symbols-0592.md#sym-591746)

<a id="sym-591758"></a>

## FGoogleARCoreServicesManager::OnWorldTickStart

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesManager.h, строка 36 · prototype

```
void FGoogleARCoreServicesManager::OnWorldTickStart(UWorld * World,ELevelTick TickType,float DeltaTime)
```

[Разбор связанной реализации](symbols-0592.md#sym-591747)

<a id="sym-591759"></a>

## FGoogleARCoreServicesModule::GetARCoreServicesManager

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesModule.cpp, строка 13 · function

```
class:FGoogleARCoreServicesManager * FGoogleARCoreServicesModule::GetARCoreServicesManager()
```

AST · строки 13–17

```
15 Вызывает check(ARCoreServicesManager.IsValid())
16 Возвращает ARCoreServicesManager.Get()
```

<a id="sym-591760"></a>

## FGoogleARCoreServicesModule::StartupModule

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesModule.cpp, строка 19 · function

```
void FGoogleARCoreServicesModule::StartupModule()
```

AST · строки 19–33

```
22 Записывает в ARCoreServicesManager значение MakeUnique<FGoogleARCoreServicesManager>()
25 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
26 Если (SettingsModule != nullptr)
28   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "GoogleARCoreServices", LOCTEXT("GoogleARCoreServicesSetting", "GoogleARCoreServices"), LOCTEXT("GoogleARCoreServicesSettingDescription", "Settings of the GoogleARCoreServices plugin"), GetMutableDefault<UGoogleARCoreServicesEditorSettings>())
```

<a id="sym-591761"></a>

## FGoogleARCoreServicesModule::ShutdownModule

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesModule.cpp, строка 35 · function

```
void FGoogleARCoreServicesModule::ShutdownModule()
```

Передаёт управление ARCoreServicesManager.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–40

```
39 Вызывает ARCoreServicesManager.Reset()
```

<a id="sym-591762"></a>

## FGoogleARCoreServicesModule::GetARCoreServicesManager

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesModule.h, строка 14 · prototype

```
FGoogleARCoreServicesManager * FGoogleARCoreServicesModule::GetARCoreServicesManager()
```

[Разбор связанной реализации](symbols-0592.md#sym-591759)

Комментарий исходника

```
This function will always return a valid FGoogleARCoreServicesManager.
Or it will cause a crash if the function is called before the module startup.
```

<a id="sym-591763"></a>

## FGoogleARCoreServicesModule::StartupModule

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesModule.h, строка 17 · prototype

```
void FGoogleARCoreServicesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591760)

Комментарий исходника

```
IModuleInterface implementation.
```

<a id="sym-591764"></a>

## FGoogleARCoreServicesModule::ShutdownModule

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesModule.h, строка 18 · prototype

```
void FGoogleARCoreServicesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591761)

<a id="sym-591765"></a>

## UCloudARPin::UCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 7 · function

```
UCloudARPin::UCloudARPin()
```

Внешние ветви препроцессора по исходному тексту

```
#if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
```

AST · строки 7–12

```
8 Инициализирует — : UARPin()
10 Записывает в CloudState значение ECloudARPinCloudState::NotHosted
11 Записывает в CloudID значение FString("")
```

<a id="sym-591766"></a>

## UCloudARPin::GetCloudID

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 14 · function

```
FString UCloudARPin::GetCloudID()
```

Внешние ветви препроцессора по исходному тексту

```
#if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
```

AST · строки 14–17

```
16 Возвращает CloudID
```

<a id="sym-591767"></a>

## UCloudARPin::GetARPinCloudState

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 19 · function

```
ECloudARPinCloudState UCloudARPin::GetARPinCloudState()
```

Внешние ветви препроцессора по исходному тексту

```
#if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
```

AST · строки 19–22

```
21 Возвращает CloudState
```

<a id="sym-591768"></a>

## UCloudARPin::UpdateCloudState

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 24 · function

```
void UCloudARPin::UpdateCloudState(ECloudARPinCloudState NewCloudState,FString NewCloudID)
```

AST · строки 24–28

```
26 Записывает в CloudState значение NewCloudState
27 Записывает в CloudID значение NewCloudID
```

<a id="sym-591769"></a>

## FGoogleARFutureHolder::MakeHostFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 32 · function

```
GoogleARFutureHolderPtr FGoogleARFutureHolder::MakeHostFuture()
```

AST · строки 32–35

```
34 Возвращает MakeShared<FGoogleARFutureHolder>(ECloudAnchorFutureType::Host)
```

<a id="sym-591770"></a>

## FGoogleARFutureHolder::MakeResolveFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 36 · function

```
GoogleARFutureHolderPtr FGoogleARFutureHolder::MakeResolveFuture()
```

AST · строки 36–39

```
38 Возвращает MakeShared<FGoogleARFutureHolder>(ECloudAnchorFutureType::Resolve)
```

<a id="sym-591771"></a>

## FGoogleARFutureHolder::FGoogleARFutureHolder

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 41 · function

```
FGoogleARFutureHolder::FGoogleARFutureHolder(ECloudAnchorFutureType InFutureType)
```

AST · строки 41–45

```
42 Инициализирует — : FutureType(InFutureType) , Future(nullptr)
44 Пустое тело функции.
```

<a id="sym-591772"></a>

## FGoogleARFutureHolder::~FGoogleARFutureHolder

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 47 · function

```
FGoogleARFutureHolder::~FGoogleARFutureHolder()
```

AST · строки 47–56

```
49 Ветка препроцессора — #if ARCORE_SERVICE_SUPPORTED_PLATFORM
50   Если (Future != nullptr)
52     Вызывает ArFuture_release(Future)
53     Записывает в Future значение nullptr
```

<a id="sym-591773"></a>

## FGoogleARFutureHolder::GetHostFuturePtr

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 58 · function

```
ArHostCloudAnchorFuture ** FGoogleARFutureHolder::GetHostFuturePtr()
```

AST · строки 58–62

```
60 Вызывает check(FutureType == ECloudAnchorFutureType::Host)
61 Возвращает &HostFuture
```

<a id="sym-591774"></a>

## FGoogleARFutureHolder::GetResolveFuturePtr

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 63 · function

```
ArResolveCloudAnchorFuture ** FGoogleARFutureHolder::GetResolveFuturePtr()
```

AST · строки 63–67

```
65 Вызывает check(FutureType == ECloudAnchorFutureType::Resolve)
66 Возвращает &ResolveFuture
```

<a id="sym-591775"></a>

## FGoogleARFutureHolder::GetFutureType

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 69 · function

```
ECloudAnchorFutureType FGoogleARFutureHolder::GetFutureType() const
```

AST · строки 69–72

```
71 Возвращает FutureType
```

<a id="sym-591776"></a>

## FGoogleARFutureHolder::AsFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 74 · function

```
ArFuture * const FGoogleARFutureHolder::AsFuture() const
```

AST · строки 74–77

```
76 Возвращает Future
```

<a id="sym-591777"></a>

## FGoogleARFutureHolder::AsHostFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 78 · function

```
ArHostCloudAnchorFuture * const FGoogleARFutureHolder::AsHostFuture() const
```

AST · строки 78–81

```
80 Возвращает FutureType == ECloudAnchorFutureType::Host ? HostFuture : nullptr
```

<a id="sym-591778"></a>

## FGoogleARFutureHolder::AsResolveFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 82 · function

```
ArResolveCloudAnchorFuture * const FGoogleARFutureHolder::AsResolveFuture() const
```

AST · строки 82–85

```
84 Возвращает FutureType == ECloudAnchorFutureType::Resolve ? ResolveFuture : nullptr
```

<a id="sym-591779"></a>

## UCloudARPin::UCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 87 · function

```
UCloudARPin::UCloudARPin()
```

Внешние ветви препроцессора по исходному тексту

```
#if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC → #else //ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
```

AST · строки 87–92

```
88 Инициализирует — : UARPin() , CloudState(ECloudARPinCloudState::NotHosted)
91 Записывает в CloudID значение FString("")
```

<a id="sym-591780"></a>

## UCloudARPin::GetCloudID

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 94 · function

```
FString UCloudARPin::GetCloudID()
```

Внешние ветви препроцессора по исходному тексту

```
#if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC → #else //ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
```

AST · строки 94–97

```
96 Возвращает CloudID
```

<a id="sym-591781"></a>

## UCloudARPin::GetARPinCloudState

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 99 · function

```
ECloudARPinCloudState UCloudARPin::GetARPinCloudState()
```

Внешние ветви препроцессора по исходному тексту

```
#if ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC → #else //ARCORE_USE_OLD_CLOUD_ANCHOR_ASYNC
```

AST · строки 99–102

```
101 Возвращает CloudState
```

<a id="sym-591782"></a>

## UCloudARPin::SetFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 104 · function

```
void UCloudARPin::SetFuture(GoogleARFutureHolderPtr InFuture)
```

Выполняет присваивание Future из InFuture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в Future значение InFuture
```

<a id="sym-591783"></a>

## UCloudARPin::GetFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 109 · function

```
GoogleARFutureHolderPtr UCloudARPin::GetFuture() const
```

AST · строки 109–112

```
111 Возвращает Future
```

<a id="sym-591784"></a>

## UCloudARPin::UpdateCloudState

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 114 · function

```
void UCloudARPin::UpdateCloudState(ECloudARPinCloudState NewCloudState)
```

Выполняет присваивание CloudState из NewCloudState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в CloudState значение NewCloudState
```

<a id="sym-591785"></a>

## UCloudARPin::SetCloudID

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 119 · function

```
void UCloudARPin::SetCloudID(FString NewCloudID)
```

Выполняет присваивание CloudID из NewCloudID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в CloudID значение NewCloudID
```

<a id="sym-591786"></a>

## UCloudARPin::IsPending

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 124 · function

```
bool UCloudARPin::IsPending() const
```

Возвращает результат Future.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Future.IsValid()
```

<a id="sym-591787"></a>

## UCloudARPin::ReleaseFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreServicesTypes.cpp, строка 129 · function

```
void UCloudARPin::ReleaseFuture()
```

Выполняет присваивание Future из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в Future значение nullptr
```

<a id="sym-591788"></a>

## __anon168f79590111::ToARTrackingState

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreUtils.h, строка 25 · function

```
EARTrackingState __anon168f79590111::ToARTrackingState(ArTrackingState State)
```

AST · строки 25–36

```
27 Выбор ветви — switch (State)
29   Ветка AR_TRACKING_STATE_PAUSED
30     Возвращает EARTrackingState::NotTracking
31   Ветка AR_TRACKING_STATE_STOPPED
32     Возвращает EARTrackingState::StoppedTracking
33   Ветка AR_TRACKING_STATE_TRACKING
34     Возвращает EARTrackingState::Tracking
```

<a id="sym-591789"></a>

## __anon168f79590111::ARCorePoseToUnrealTransform

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreUtils.h, строка 46 · function

```
FTransform __anon168f79590111::ARCorePoseToUnrealTransform(ArPose * ArPoseHandle,const ArSession * SessionHandle,float WorldToMeterScale)
```

AST · строки 46–54

```
48 Объявляет — FMatrix44f ARCorePoseMatrix;
49 Вызывает ArPose_getMatrix(SessionHandle, ArPoseHandle, ARCorePoseMatrix.M[0])
50 Объявляет — FTransform Result = FTransform(ARCoreToUnrealTransform * FMatrix(ARCorePoseMatrix) * ARCoreToUnrealTransformInverse);
51 Вызывает Result.SetLocation(Result.GetLocation() * WorldToMeterScale)
53 Возвращает Result
```

<a id="sym-591790"></a>

## __anon168f79590111::UnrealTransformToARCorePose

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Private/GoogleARCoreUtils.h, строка 56 · function

```
void __anon168f79590111::UnrealTransformToARCorePose(const FTransform & UnrealTransform,const ArSession * SessionHandle,ArPose ** OutARPose,float WorldToMeterScale)
```

AST · строки 56–68

```
58 Вызывает check(OutARPose)
60 Объявляет — FMatrix UnrealPoseMatrix = UnrealTransform.ToMatrixNoScale();
61 Вызывает UnrealPoseMatrix.SetOrigin(UnrealPoseMatrix.GetOrigin() / WorldToMeterScale)
62 Объявляет — FMatrix ARCorePoseMatrix = ARCoreToUnrealTransformInverse * UnrealPoseMatrix * ARCoreToUnrealTransform;
64 Объявляет — FVector ArPosePosition = ARCorePoseMatrix.GetOrigin();
65 Объявляет — FQuat ArPoseRotation = ARCorePoseMatrix.ToQuat();
66 Объявляет — float ArPoseData[7] = { (float)ArPoseRotation.X, (float)ArPoseRotation.Y, (float)ArPoseRotation.Z, (float)ArPoseRotation.W, (float)ArPosePosition.X, (float)ArPosePosition.Y, (float)ArPosePosition.Z };
67 Вызывает ArPose_create(SessionHandle, ArPoseData, OutARPose)
```

<a id="sym-591791"></a>

## UGoogleARCoreServicesFunctionLibrary::ConfigGoogleARCoreServices

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesFunctionLibrary.h, строка 31 · prototype

```
bool UGoogleARCoreServicesFunctionLibrary::ConfigGoogleARCoreServices(FGoogleARCoreServicesConfig ServiceConfig)
```

[Разбор связанной реализации](symbols-0592.md#sym-591724)

Комментарий исходника

```
Configure the current Unreal AR session with the desired GoogleARCoreServices configuration.
If there is an running AR session, the configuration will take effect immediately. Otherwise,
it will take effect when the next AR session is running.

@param ServiceConfig	 The desired GoogleARCoreServices configuration.
@return               True if GoogleARCoreServices is configured successfully.
                      False if the configuration failed to apply.
```

<a id="sym-591792"></a>

## UGoogleARCoreServicesFunctionLibrary::CreateAndHostCloudARPinLatentAction

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesFunctionLibrary.h, строка 48 · prototype

```
void UGoogleARCoreServicesFunctionLibrary::CreateAndHostCloudARPinLatentAction(UObject * WorldContextObject,struct FLatentActionInfo LatentInfo,UARPin * ARPinToHost,int32 LifetimeInDays,EARPinCloudTaskResult & OutHostingResult,UCloudARPin * & OutCloudARPin)
```

[Разбор связанной реализации](symbols-0592.md#sym-591728)

Комментарий исходника

```
This will start a Latent Action to host the ARPin and creating a UCloudARPin from it.
The complete flow of this Latent Action will be triggered if the hosting is complete
or an error has occurred.

Note that a UCloudARPin will be always created when this function is called, even in the case
that the CloudId is failed to host. You can check the CloudState of returning UCloudARPin
to see why the hosting failed.

@param ARPinToHost       The ARPin to host.
@param LifetimeInDays	The lifetime of the cloud anchor in days.
@param OutHostingResult  The ARPin hosting result.
@param OutCloudARPin     A new instance of UCloudARPin created using the input ARPinToHost.
```

<a id="sym-591793"></a>

## UGoogleARCoreServicesFunctionLibrary::CreateAndResolveCloudARPinLatentAction

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesFunctionLibrary.h, строка 64 · prototype

```
void UGoogleARCoreServicesFunctionLibrary::CreateAndResolveCloudARPinLatentAction(UObject * WorldContextObject,struct FLatentActionInfo LatentInfo,FString CloudId,EARPinCloudTaskResult & OutAcquiringResult,UCloudARPin * & OutCloudARPin)
```

[Разбор связанной реализации](symbols-0592.md#sym-591732)

Комментарий исходника

```
This will start a Latent Action to create UCloudARPin using the given CloudId. The complete flow
of this Latent Action will be triggered if creating the UCloudARPin is successfully or an error
has occurred.

Note that a UCloudARPin will be always created when this function is called, even in the case
that the CloudId is failed to resolve. You can check the CloudState of returning UCloudARPin
to see why the resolving failed.

@param CloudId               The CloudId that will be used to resolve the ARPin
@param OutAcquiringResult    The ARPin acquiring result.
@param OutARPin              The ARPin that is created when calling this function.
```

<a id="sym-591794"></a>

## UGoogleARCoreServicesFunctionLibrary::CreateAndHostCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesFunctionLibrary.h, строка 72 · prototype

```
UCloudARPin * UGoogleARCoreServicesFunctionLibrary::CreateAndHostCloudARPin(UARPin * ARPinToHost,int32 LifetimeInDays,EARPinCloudTaskResult & OutTaskResult)
```

[Разбор связанной реализации](symbols-0592.md#sym-591733)

Комментарий исходника

```
Creating and hosting a CloudARPin and return it immediately.
Note that this function only start the hosting process. Call GetARPinCloudState to check 
if the hosting is finished or failed with error.
```

<a id="sym-591795"></a>

## UGoogleARCoreServicesFunctionLibrary::CreateAndResolveCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesFunctionLibrary.h, строка 80 · prototype

```
UCloudARPin * UGoogleARCoreServicesFunctionLibrary::CreateAndResolveCloudARPin(FString CloudId,EARPinCloudTaskResult & OutTaskResult)
```

[Разбор связанной реализации](symbols-0592.md#sym-591734)

Комментарий исходника

```
Creating and Resolving a CloudARPin and return it immediately.
Note that this function only start the acquiring process. Call GetARPinCloudState to check
if the acquiring is finished or failed with error.
```

<a id="sym-591796"></a>

## UGoogleARCoreServicesFunctionLibrary::RemoveCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesFunctionLibrary.h, строка 86 · prototype

```
void UGoogleARCoreServicesFunctionLibrary::RemoveCloudARPin(UCloudARPin * PinToRemove)
```

[Разбор связанной реализации](symbols-0592.md#sym-591735)

Комментарий исходника

```
Remove the given CloudARPin from the current ARSession.
```

<a id="sym-591797"></a>

## UGoogleARCoreServicesFunctionLibrary::GetAllCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesFunctionLibrary.h, строка 92 · prototype

```
TArray<UCloudARPin * > UGoogleARCoreServicesFunctionLibrary::GetAllCloudARPin()
```

[Разбор связанной реализации](symbols-0592.md#sym-591736)

Комментарий исходника

```
Get a list of all CloudARPin in the current ARSession.
```

<a id="sym-591798"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGoogleARCoreServices,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-591799"></a>

## FGoogleARFutureHolder::MakeHostFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 169 · prototype

```
GoogleARFutureHolderPtr FGoogleARFutureHolder::MakeHostFuture()
```

[Разбор связанной реализации](symbols-0592.md#sym-591769)

<a id="sym-591800"></a>

## FGoogleARFutureHolder::MakeResolveFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 170 · prototype

```
GoogleARFutureHolderPtr FGoogleARFutureHolder::MakeResolveFuture()
```

[Разбор связанной реализации](symbols-0592.md#sym-591770)

<a id="sym-591801"></a>

## FGoogleARFutureHolder::FGoogleARFutureHolder

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 172 · prototype

```
FGoogleARFutureHolder::FGoogleARFutureHolder(ECloudAnchorFutureType InFutureType)
```

[Разбор связанной реализации](symbols-0592.md#sym-591771)

<a id="sym-591802"></a>

## FGoogleARFutureHolder::~FGoogleARFutureHolder

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 173 · prototype

```
FGoogleARFutureHolder::~FGoogleARFutureHolder()
```

[Разбор связанной реализации](symbols-0592.md#sym-591772)

<a id="sym-591803"></a>

## FGoogleARFutureHolder::GetHostFuturePtr

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 175 · prototype

```
ArHostCloudAnchorFuture ** FGoogleARFutureHolder::GetHostFuturePtr()
```

[Разбор связанной реализации](symbols-0592.md#sym-591773)

<a id="sym-591804"></a>

## FGoogleARFutureHolder::GetResolveFuturePtr

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 176 · prototype

```
ArResolveCloudAnchorFuture ** FGoogleARFutureHolder::GetResolveFuturePtr()
```

[Разбор связанной реализации](symbols-0592.md#sym-591774)

<a id="sym-591805"></a>

## FGoogleARFutureHolder::GetFutureType

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 177 · prototype

```
ECloudAnchorFutureType FGoogleARFutureHolder::GetFutureType() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591775)

<a id="sym-591806"></a>

## FGoogleARFutureHolder::AsFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 178 · prototype

```
ArFuture * const FGoogleARFutureHolder::AsFuture() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591776)

<a id="sym-591807"></a>

## FGoogleARFutureHolder::AsHostFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 179 · prototype

```
ArHostCloudAnchorFuture * const FGoogleARFutureHolder::AsHostFuture() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591777)

<a id="sym-591808"></a>

## FGoogleARFutureHolder::AsResolveFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 180 · prototype

```
ArResolveCloudAnchorFuture * const FGoogleARFutureHolder::AsResolveFuture() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591778)

<a id="sym-591809"></a>

## UCloudARPin::UCloudARPin

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 205 · prototype

```
UCloudARPin::UCloudARPin()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0592.md#sym-591765) · [вариант 2](symbols-0592.md#sym-591779)

<a id="sym-591810"></a>

## UCloudARPin::GetCloudID

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 213 · prototype

```
FString UCloudARPin::GetCloudID()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0592.md#sym-591766) · [вариант 2](symbols-0592.md#sym-591780)

Комментарий исходника

```
Gets the CloudID of this CloudARPin.
@return	Return a non-empty FString if the CloudARPin is ready. otherwise, return
         an empty FString.
```

<a id="sym-591811"></a>

## UCloudARPin::GetARPinCloudState

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 220 · prototype

```
ECloudARPinCloudState UCloudARPin::GetARPinCloudState()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0592.md#sym-591767) · [вариант 2](symbols-0592.md#sym-591781)

Комментарий исходника

```
Gets the current cloud state of this CloudARPin.
Note that the cloud state will only be updated once per frame.
```

<a id="sym-591812"></a>

## UCloudARPin::UpdateCloudState

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 223 · prototype

```
void UCloudARPin::UpdateCloudState(ECloudARPinCloudState NewCloudState,FString NewCloudID)
```

[Разбор связанной реализации](symbols-0592.md#sym-591768)

<a id="sym-591813"></a>

## UCloudARPin::SetFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 225 · prototype

```
void UCloudARPin::SetFuture(GoogleARFutureHolderPtr FutureHolder)
```

[Разбор связанной реализации](symbols-0592.md#sym-591782)

<a id="sym-591814"></a>

## UCloudARPin::GetFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 226 · prototype

```
GoogleARFutureHolderPtr UCloudARPin::GetFuture() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591783)

<a id="sym-591815"></a>

## UCloudARPin::IsPending

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 227 · prototype

```
bool UCloudARPin::IsPending() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591786)

<a id="sym-591816"></a>

## UCloudARPin::ReleaseFuture

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 228 · prototype

```
void UCloudARPin::ReleaseFuture()
```

[Разбор связанной реализации](symbols-0592.md#sym-591787)

<a id="sym-591817"></a>

## UCloudARPin::UpdateCloudState

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 230 · prototype

```
void UCloudARPin::UpdateCloudState(ECloudARPinCloudState NewCloudState)
```

[Разбор связанной реализации](symbols-0592.md#sym-591784)

<a id="sym-591818"></a>

## UCloudARPin::SetCloudID

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/Public/GoogleARCoreServicesTypes.h, строка 232 · prototype

```
void UCloudARPin::SetCloudID(FString NewCloudID)
```

[Разбор связанной реализации](symbols-0592.md#sym-591785)

<a id="sym-591819"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilities/Private/ActorLayerUtilities.cpp, строка 10 · function

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ActorLayerUtilities)
```

Границы Ctags · строки 10–33

```
14 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
15 Если (!World)
17   Возвращает TArray<AActor*>()
20 Объявляет — TArray<AActor*> AllActors;
23 Перебор — for (const TWeakObjectPtr<AActor> WeakActor : FActorRange(World))
25   Объявляет — AActor* Actor = WeakActor.Get();
26   Если (Actor && Actor->Layers.Contains(ActorLayer.Name))
28     Вызывает AllActors.Add(Actor)
32 Возвращает AllActors
```

<a id="sym-591820"></a>

## ULayersBlueprintLibrary::AddActorToLayer

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilities/Private/ActorLayerUtilities.cpp, строка 35 · function

```
void ULayersBlueprintLibrary::AddActorToLayer(AActor * InActor,const FActorLayer & Layer)
```

AST · строки 35–41

```
37 Если (InActor && (Layer.Name != NAME_None))
39   Вызывает InActor->Layers.AddUnique(Layer.Name)
```

<a id="sym-591821"></a>

## ULayersBlueprintLibrary::RemoveActorFromLayer

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilities/Private/ActorLayerUtilities.cpp, строка 43 · function

```
void ULayersBlueprintLibrary::RemoveActorFromLayer(AActor * InActor,const FActorLayer & Layer)
```

AST · строки 43–49

```
45 Если (InActor && (Layer.Name != NAME_None))
47   Вызывает InActor->Layers.Remove(Layer.Name)
```

<a id="sym-591822"></a>

## ULayersBlueprintLibrary::GetActors

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilities/Public/ActorLayerUtilities.h, строка 34 · prototype

```
TArray<AActor * > ULayersBlueprintLibrary::GetActors(UObject * WorldContextObject,const FActorLayer & ActorLayer)
```

Комментарий исходника

```
Get all the actors in this layer
```

<a id="sym-591823"></a>

## ULayersBlueprintLibrary::AddActorToLayer

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilities/Public/ActorLayerUtilities.h, строка 40 · prototype

```
void ULayersBlueprintLibrary::AddActorToLayer(AActor * InActor,const FActorLayer & Layer)
```

[Разбор связанной реализации](symbols-0592.md#sym-591820)

Комментарий исходника

```
Adds the actor to the specified layer
```

<a id="sym-591824"></a>

## ULayersBlueprintLibrary::RemoveActorFromLayer

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilities/Public/ActorLayerUtilities.h, строка 46 · prototype

```
void ULayersBlueprintLibrary::RemoveActorFromLayer(AActor * InActor,const FActorLayer & Layer)
```

[Разбор связанной реализации](symbols-0592.md#sym-591821)

Комментарий исходника

```
Removes the actor from the specified layer
```

<a id="sym-591825"></a>

## FActorLayerPropertyTypeCustomization::CustomizeHeader

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 20 · function

```
void FActorLayerPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–86

```
22 Записывает в PropertyHandle значение StructPropertyHandle->GetChildHandle("Name")
24 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) .MaxDesiredWidth(TOptional<float>()) [ SNew(SDropTarget) .OnDropped(this, &FActorLayerPropertyTypeCustomization::OnDrop) .OnAllowDrop(this, &FActorLayerPropertyTypeCustomization::OnVerifyDrag) .OnIsRecognized(this, &FActorLayerPropertyTypeCustomization::OnVerifyDrag) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Layer.Icon16x"))) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(3.0f, 0.0f) .FillWidth(1.0f) [ SNew(SComboButton) .ToolTipText(LOCTEXT("ComboButtonTip", "Drag and drop a layer onto this property, or choose one from the drop down.")) .OnGetMenuContent(this, &FActorLayerPropertyTypeCustomization::OnGetLayerMenu) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(FMargin(0)) .ButtonContent() [ SNew(STextBlock) .Text(this, &FActorLayerPropertyTypeCustomization::GetLayerText) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("SelectTip", "Select all actors in this layer")) .OnClicked(this, &FActorLayerPropertyTypeCustomization::OnSelectLayer) .Visibility(this, &FActorLayerPropertyTypeCustomization::GetSelectLayerVisibility) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Sign_In) ] ] ] ]
```

<a id="sym-591826"></a>

## GetLayerDescription

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 88 · function

```
FText GetLayerDescription(ULayer * InLayer)
```

AST · строки 88–94

```
90 Вызывает check(InLayer)
92 Объявляет — int32 TotalNumActors = Algo::Accumulate(InLayer->GetActorStats(), 0, [](int32 Total, const FLayerActorStats& InStats){ return Total + InStats.Total; });
93 Возвращает FText::Format(LOCTEXT("LayerNameFormat", "{0} ({1} {1}|plural(one=Actor, other=Actors))"), FText::FromName(InLayer->GetLayerName()), TotalNumActors)
```

<a id="sym-591827"></a>

## GetLayerDescription::__anon81d9c2430102

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 92 · function

```
GetLayerDescription::__anon81d9c2430102(int32 Total, const FLayerActorStats& InStats)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает Total + InStats.Total
```

<a id="sym-591828"></a>

## FActorLayerPropertyTypeCustomization::GetLayerText

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 96 · function

```
FText FActorLayerPropertyTypeCustomization::GetLayerText() const
```

AST · строки 96–117

```
98 Объявляет — FName LayerName;
99 Если (PropertyHandle->GetValue(LayerName) == FPropertyAccess::Success)
101   Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
102   Объявляет — ULayer* LayerImpl = Layers->GetLayer(LayerName);
103   Если (LayerImpl)
105     Возвращает GetLayerDescription(LayerImpl)
108   Объявляет — FText LayerNameText = FText::FromName(LayerName);
109   Если (LayerName == NAME_None)
111     Возвращает LayerNameText
113   Возвращает FText::Format(LOCTEXT("InvalidLayerNameFormat", "<Invalid> ({0})"), LayerNameText)
116 Возвращает LOCTEXT("InvalidLayerName", "<Invalid>")
```

<a id="sym-591829"></a>

## FActorLayerPropertyTypeCustomization::OnGetLayerMenu

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 119 · function

```
TSharedRef<SWidget> FActorLayerPropertyTypeCustomization::OnGetLayerMenu()
```

AST · строки 119–171

```
121 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
123 Объявляет — FName LayerName;
124 Если (PropertyHandle->GetValue(LayerName) == FPropertyAccess::Success && LayerName != NAME_None)
126   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearText", "Clear"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FActorLayerPropertyTypeCustomization::AssignLayer, FName()) ) )
134   Вызывает MenuBuilder.AddMenuSeparator()
137 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenLayersBrowser", "Browse Layers..."), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Layers"), FUIAction( FExecuteAction::CreateSP(this, &FActorLayerPropertyTypeCustomization::OpenLayerBrowser) ) )
146 Вызывает MenuBuilder.BeginSection(FName(), LOCTEXT("ExistingLayers", "Existing Layers"))
148 Объявляет — TArray<TWeakObjectPtr<ULayer>> AllLayers;
149 Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
150 Вызывает Layers->AddAllLayersTo(AllLayers)
152 Перебор — for (TWeakObjectPtr<ULayer> WeakLayer : AllLayers)
154   Объявляет — ULayer* Layer = WeakLayer.Get();
155   Если (Layer)
157     Вызывает MenuBuilder.AddMenuEntry( GetLayerDescription(Layer), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Layer.Icon16x"), FUIAction( FExecuteAction::CreateSP(this, &FActorLayerPropertyTypeCustomization::AssignLayer, Layer->GetLayerName()) ) )
168 Вызывает MenuBuilder.EndSection()
170 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-591830"></a>

## FActorLayerPropertyTypeCustomization::GetSelectLayerVisibility

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 173 · function

```
EVisibility FActorLayerPropertyTypeCustomization::GetSelectLayerVisibility() const
```

AST · строки 173–178

```
175 Объявляет — FName LayerName;
176 Объявляет — bool bIsVisible = PropertyHandle->GetValue(LayerName) == FPropertyAccess::Success && !LayerName.IsNone();
177 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-591831"></a>

## FActorLayerPropertyTypeCustomization::OnSelectLayer

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 180 · function

```
FReply FActorLayerPropertyTypeCustomization::OnSelectLayer()
```

AST · строки 180–190

```
182 Объявляет — FName LayerName;
183 Если (PropertyHandle->GetValue(LayerName) == FPropertyAccess::Success)
185   Вызывает GEditor->SelectNone(true, true)
186   Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
187   Вызывает Layers->SelectActorsInLayer(LayerName, true, true)
189 Возвращает FReply::Handled()
```

<a id="sym-591832"></a>

## FActorLayerPropertyTypeCustomization::AssignLayer

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 192 · function

```
void FActorLayerPropertyTypeCustomization::AssignLayer(FName InNewLayer)
```

Передаёт управление PropertyHandle->SetValue с аргументами InNewLayer. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает PropertyHandle->SetValue(InNewLayer)
```

<a id="sym-591833"></a>

## FActorLayerPropertyTypeCustomization::OpenLayerBrowser

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 197 · function

```
void FActorLayerPropertyTypeCustomization::OpenLayerBrowser()
```

AST · строки 197–201

```
199 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
200 Вызывает LevelEditorModule.GetLevelEditorTabManager()->TryInvokeTab(FTabId("LevelEditorLayerBrowser"))
```

<a id="sym-591834"></a>

## FActorLayerPropertyTypeCustomization::OnDrop

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 203 · function

```
FReply FActorLayerPropertyTypeCustomization::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 203–215

```
205 Объявляет — TSharedPtr<FLayersDragDropOp> LayersDragDropOp = InDragDropEvent.GetOperationAs<FLayersDragDropOp>();
206 Если (LayersDragDropOp)
208   Объявляет — const TArray<FName>& LayerNames = LayersDragDropOp->Layers;
209   Если (ensure(LayerNames.Num() == 1))
211     Вызывает AssignLayer(LayerNames[0])
214 Возвращает FReply::Handled()
```

<a id="sym-591835"></a>

## FActorLayerPropertyTypeCustomization::OnVerifyDrag

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.cpp, строка 217 · function

```
bool FActorLayerPropertyTypeCustomization::OnVerifyDrag(TSharedPtr<FDragDropOperation> InDragDrop)
```

AST · строки 217–220

```
219 Возвращает InDragDrop.IsValid() && InDragDrop->IsOfType<FLayersDragDropOp>() && StaticCastSharedPtr<FLayersDragDropOp>(InDragDrop)->Layers.Num() == 1
```

<a id="sym-591836"></a>

## FActorLayerPropertyTypeCustomization::CustomizeHeader

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.h, строка 17 · prototype

```
void FActorLayerPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0592.md#sym-591825)

<a id="sym-591837"></a>

## FActorLayerPropertyTypeCustomization::CustomizeChildren

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.h, строка 18 · function

```
void FActorLayerPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-591838"></a>

## FActorLayerPropertyTypeCustomization::GetLayerText

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.h, строка 22 · prototype

```
FText FActorLayerPropertyTypeCustomization::GetLayerText() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591828)

<a id="sym-591839"></a>

## FActorLayerPropertyTypeCustomization::OnGetLayerMenu

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.h, строка 24 · prototype

```
TSharedRef<SWidget> FActorLayerPropertyTypeCustomization::OnGetLayerMenu()
```

[Разбор связанной реализации](symbols-0592.md#sym-591829)

<a id="sym-591840"></a>

## FActorLayerPropertyTypeCustomization::GetSelectLayerVisibility

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.h, строка 26 · prototype

```
EVisibility FActorLayerPropertyTypeCustomization::GetSelectLayerVisibility() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591830)

<a id="sym-591841"></a>

## FActorLayerPropertyTypeCustomization::OnSelectLayer

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.h, строка 28 · prototype

```
FReply FActorLayerPropertyTypeCustomization::OnSelectLayer()
```

[Разбор связанной реализации](symbols-0592.md#sym-591831)

<a id="sym-591842"></a>

## FActorLayerPropertyTypeCustomization::AssignLayer

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.h, строка 30 · prototype

```
void FActorLayerPropertyTypeCustomization::AssignLayer(FName InNewLayer)
```

[Разбор связанной реализации](symbols-0592.md#sym-591832)

<a id="sym-591843"></a>

## FActorLayerPropertyTypeCustomization::OpenLayerBrowser

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.h, строка 32 · prototype

```
void FActorLayerPropertyTypeCustomization::OpenLayerBrowser()
```

[Разбор связанной реализации](symbols-0592.md#sym-591833)

<a id="sym-591844"></a>

## FActorLayerPropertyTypeCustomization::OnDrop

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.h, строка 34 · prototype

```
FReply FActorLayerPropertyTypeCustomization::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0592.md#sym-591834)

<a id="sym-591845"></a>

## FActorLayerPropertyTypeCustomization::OnVerifyDrag

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerPropertyTypeCustomization.h, строка 35 · prototype

```
bool FActorLayerPropertyTypeCustomization::OnVerifyDrag(TSharedPtr<FDragDropOperation> InDragDrop)
```

[Разбор связанной реализации](symbols-0592.md#sym-591835)

<a id="sym-591846"></a>

## LLM_DEFINE_TAG

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerUtilitiesEditor.cpp, строка 8 · prototype

```
LLM_DEFINE_TAG(ActionLayerUtilities_ActorLayerUtilitiesEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-591847"></a>

## FActorLayerUtilitiesEditorModule::MakeCustomization

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerUtilitiesEditor.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FActorLayerUtilitiesEditorModule::MakeCustomization()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FActorLayerPropertyTypeCustomization>()
```

<a id="sym-591848"></a>

## FActorLayerUtilitiesEditorModule::StartupModule

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerUtilitiesEditor.cpp, строка 19 · function

```
void FActorLayerUtilitiesEditorModule::StartupModule()
```

AST · строки 19–27

```
21 Вызывает LLM_SCOPE_BYTAG(ActionLayerUtilities_ActorLayerUtilitiesEditor)
23 Записывает в ActorLayerTypeName значение FActorLayer::StaticStruct()->GetFName()
25 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
26 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(ActorLayerTypeName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(MakeCustomization))
```

<a id="sym-591849"></a>

## FActorLayerUtilitiesEditorModule::ShutdownModule

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/Private/ActorLayerUtilitiesEditor.cpp, строка 29 · function

```
void FActorLayerUtilitiesEditorModule::ShutdownModule()
```

AST · строки 29–39

```
31 Вызывает LLM_SCOPE_BYTAG(ActionLayerUtilities_ActorLayerUtilitiesEditor)
33 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
35 Если (PropertyModule && ActorLayerTypeName != NAME_None)
37   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(ActorLayerTypeName)
```

<a id="sym-591850"></a>

## FTapJoyProvider::StartupModule

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 15 · prototype

```
void FTapJoyProvider::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-591851"></a>

## FTapJoyProvider::ShutdownModule

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 16 · prototype

```
void FTapJoyProvider::ShutdownModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591862)

<a id="sym-591852"></a>

## FTapJoyProvider::ShowAdBanner

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 19 · prototype

```
void FTapJoyProvider::ShowAdBanner(bool bShowOnBottomOfScreen,int32 adID)
```

[Разбор связанной реализации](symbols-0592.md#sym-591863)

Комментарий исходника

```
IAdvertisingProvider implementation
```

<a id="sym-591853"></a>

## FTapJoyProvider::HideAdBanner

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 20 · prototype

```
void FTapJoyProvider::HideAdBanner()
```

[Разбор связанной реализации](symbols-0592.md#sym-591864)

<a id="sym-591854"></a>

## FTapJoyProvider::CloseAdBanner

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 21 · prototype

```
void FTapJoyProvider::CloseAdBanner()
```

[Разбор связанной реализации](symbols-0592.md#sym-591865)

<a id="sym-591855"></a>

## FTapJoyProvider::GetAdIDCount

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 22 · prototype

```
int32 FTapJoyProvider::GetAdIDCount()
```

[Разбор связанной реализации](symbols-0592.md#sym-591866)

<a id="sym-591856"></a>

## FTapJoyProvider::LoadInterstitialAd

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 24 · prototype

```
void FTapJoyProvider::LoadInterstitialAd(int32 adID)
```

Реализация для этой записи пока не установлена.

<a id="sym-591857"></a>

## FTapJoyProvider::IsInterstitialAdAvailable

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 25 · prototype

```
bool FTapJoyProvider::IsInterstitialAdAvailable()
```

Реализация для этой записи пока не установлена.

<a id="sym-591858"></a>

## FTapJoyProvider::IsInterstitialAdRequested

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 26 · prototype

```
bool FTapJoyProvider::IsInterstitialAdRequested()
```

Реализация для этой записи пока не установлена.

<a id="sym-591859"></a>

## FTapJoyProvider::ShowInterstitialAd

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 27 · prototype

```
void FTapJoyProvider::ShowInterstitialAd()
```

Реализация для этой записи пока не установлена.

<a id="sym-591860"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FTapJoyProvider,IOSTapJoy)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-591861"></a>

## FTapJoyProvider::StartupModule

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 208 · function

```
@end void FTapJoyProvider::StartupModule()
```

AST с фрагментами · строки 208–215

```
210 Вызывает GConfig->GetString( TEXT( "TapJoy" ), TEXT( "AppID" ), AppIDString, GEngineIni )
211 Вызывает GConfig->GetString( TEXT( "TapJoy" ), TEXT( "SecretKey" ), SecretKeyString, GEngineIni )
212 Вызывает GConfig->GetString( TEXT( "TapJoy") , TEXT( "CurrencyString" ), CurrencyString, GEngineIni )
214 Операция — [[IOSTapJoy GetDelegate] performSelectorOnMainThread:@selector(StartupTapJoy) withObject:nil waitUntilDone : NO];
```

<a id="sym-591862"></a>

## FTapJoyProvider::ShutdownModule

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 217 · function

```
void FTapJoyProvider::ShutdownModule()
```

AST · строки 217–219

```
218 Пустое тело функции.
```

<a id="sym-591863"></a>

## FTapJoyProvider::ShowAdBanner

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 221 · function

```
void FTapJoyProvider::ShowAdBanner(bool bShowOnBottomOfScreen,int32)
```

AST с фрагментами · строки 221–224

```
223 Операция — [[IOSTapJoy GetDelegate] performSelectorOnMainThread:@selector(ShowAdBanner:) withObject:[NSNumber numberWithBool : bShowOnBottomOfScreen] waitUntilDone : NO];
```

<a id="sym-591864"></a>

## FTapJoyProvider::HideAdBanner

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 226 · function

```
void FTapJoyProvider::HideAdBanner()
```

AST с фрагментами · строки 226–229

```
228 Операция — [[IOSTapJoy GetDelegate] performSelectorOnMainThread:@selector(HideAdBanner) withObject:nil waitUntilDone : NO];
```

<a id="sym-591865"></a>

## FTapJoyProvider::CloseAdBanner

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 231 · function

```
void FTapJoyProvider::CloseAdBanner()
```

Передаёт управление HideAdBanner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает HideAdBanner()
```

<a id="sym-591866"></a>

## FTapJoyProvider::GetAdIDCount

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 236 · function

```
int32 FTapJoyProvider::GetAdIDCount()
```

AST · строки 236–239

```
238 Возвращает 1
```

<a id="sym-591867"></a>

## LoadInterstitialAd

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 241 · function

```
void LoadInterstitialAd(int32 adID)
```

AST · строки 241–244

```
242 Пустое тело функции.
```

<a id="sym-591868"></a>

## IsInterstitialAdAvailable

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 246 · function

```
bool IsInterstitialAdAvailable()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–249

```
248 Возвращает false
```

<a id="sym-591869"></a>

## IsInterstitialAdRequested

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 251 · function

```
bool IsInterstitialAdRequested()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–254

```
253 Возвращает false
```

<a id="sym-591870"></a>

## ShowInterstitialAd

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/Private/IOSTapJoy.cpp, строка 256 · function

```
void ShowInterstitialAd()
```

AST · строки 256–259

```
257 Пустое тело функции.
```

<a id="sym-591871"></a>

## FAdjustEventMapping::GENERATED_USTRUCT_BODY

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Classes/AdjustSettings.h, строка 36 · prototype

```
FAdjustEventMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-591872"></a>

## UAdjustSettings::ReadConfigSettings

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Classes/AdjustSettings.h, строка 98 · prototype

```
void UAdjustSettings::ReadConfigSettings()
```

[Разбор связанной реализации](symbols-0592.md#sym-591881)

Комментарий исходника

```
Provides a mechanism to read the section based information into this UObject's properties
```

<a id="sym-591873"></a>

## UAdjustSettings::WriteConfigSettings

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Classes/AdjustSettings.h, строка 102 · prototype

```
void UAdjustSettings::WriteConfigSettings()
```

[Разбор связанной реализации](symbols-0592.md#sym-591882)

Комментарий исходника

```
Provides a mechanism to save this object's properties to the section based ini values
```

<a id="sym-591874"></a>

## UAdjustSettings::GetBoolFromConfig

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Classes/AdjustSettings.h, строка 105 · prototype

```
bool UAdjustSettings::GetBoolFromConfig(const FString & IniName,const FString & SectionName,const FString & KeyName,bool bIsRequired,bool bDefault)
```

[Разбор связанной реализации](symbols-0592.md#sym-591880)

<a id="sym-591875"></a>

## UAdjustSettings::WriteConfigSection

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Classes/AdjustSettings.h, строка 106 · prototype

```
void UAdjustSettings::WriteConfigSection(const FString & Section)
```

[Разбор связанной реализации](symbols-0592.md#sym-591883)

<a id="sym-591876"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Private/AdjustEditor.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FAdjustEditorModule,AdjustEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-591877"></a>

## FAdjustEditorModule::StartupModule

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Private/AdjustEditor.cpp, строка 13 · function

```
void FAdjustEditorModule::StartupModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-591878"></a>

## FAdjustEditorModule::ShutdownModule

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Private/AdjustEditor.cpp, строка 17 · function

```
void FAdjustEditorModule::ShutdownModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-591879"></a>

## UAdjustSettings::UAdjustSettings

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Private/AdjustEditor.cpp, строка 21 · function

```
UAdjustSettings::UAdjustSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–26

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в SettingsDisplayName значение LOCTEXT("SettingsDisplayName", "Adjust")
25 Записывает в SettingsTooltip значение LOCTEXT("SettingsTooltip", "Adjust configuration settings")
```

<a id="sym-591880"></a>

## UAdjustSettings::GetBoolFromConfig

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Private/AdjustEditor.cpp, строка 28 · function

```
bool UAdjustSettings::GetBoolFromConfig(const FString & IniName,const FString & InSectionName,const FString & KeyName,bool bIsRequired,bool bDefault)
```

AST · строки 28–37

```
30 Объявляет — FString Result = FAnalytics::Get().GetConfigValueFromIni(IniName, InSectionName, KeyName, bIsRequired);
31 Если (Result.Len() == 0)
33   Возвращает bDefault
35 Записывает в Result значение Result.ToLower()
36 Возвращает Result.Equals(TEXT("true")) || Result.Equals(TEXT("yes"))
```

<a id="sym-591881"></a>

## UAdjustSettings::ReadConfigSettings

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Private/AdjustEditor.cpp, строка 39 · function

```
void UAdjustSettings::ReadConfigSettings()
```

AST · строки 39–89

```
42 Записывает в bSandboxNondistribution значение GetBoolFromConfig(GetIniName(), GetReleaseIniSection(), TEXT("AdjustSandboxNondistribution"), false, true)
43 Записывает в bSandboxDistribution значение GetBoolFromConfig(GetIniName(), GetReleaseIniSection(), TEXT("AdjustSandboxDistribution"), false, false)
44 Записывает в AppToken значение FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetReleaseIniSection(), TEXT("AdjustAppToken"), true)
46 Объявляет — FString LogLevelIn = FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetReleaseIniSection(), TEXT("AdjustLogLevel"), false);
47 Если (LogLevelIn.Equals("VERBOSE"))
48   Записывает в LogLevel значение EAndroidAdjustLogging::verbose
49 Иначе
49   Если (LogLevelIn.Equals("DEBUG"))
50     Записывает в LogLevel значение EAndroidAdjustLogging::debug
51   Иначе
51     Если (LogLevelIn.Equals("INFO"))
52       Записывает в LogLevel значение EAndroidAdjustLogging::info
53     Иначе
53       Если (LogLevelIn.Equals("WARN"))
54         Записывает в LogLevel значение EAndroidAdjustLogging::warn
55       Иначе
55         Если (LogLevelIn.Equals("ERROR"))
56           Записывает в LogLevel значение EAndroidAdjustLogging::error
57         Иначе
57           Если (LogLevelIn.Equals("ASSERT"))
58             Записывает в LogLevel значение EAndroidAdjustLogging::assert
59           Иначе
59             Если (LogLevelIn.Equals("SUPRESS"))
60               Записывает в LogLevel значение EAndroidAdjustLogging::supress
61             Иначе
61               Записывает в LogLevel значение EAndroidAdjustLogging::info
63 Записывает в DefaultTracker значение FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetReleaseIniSection(), TEXT("AdjustDefaultTracker"), false)
64 Записывает в ProcessName значение FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetReleaseIniSection(), TEXT("AdjustProcessName"), false)
65 Записывает в bEventBuffering значение GetBoolFromConfig(GetIniName(), GetReleaseIniSection(), TEXT("AdjustEventBuffering"), false, false)
66 Записывает в bSendInBackground значение GetBoolFromConfig(GetIniName(), GetReleaseIniSection(), TEXT("AdjustSendInBackground"), false, false)
68 Объявляет — FString Result = FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetReleaseIniSection(), TEXT("AdjustDelayStart"), false);
69 Если (Result.Len() == 0)
71   Записывает в Result значение "0.0"
73 Записывает в DelayStart значение FCString::Atof(*Result)
76 Вызывает EventMap.Empty()
77 Объявляет — TArray<FString> EventNames;
78 Объявляет — TArray<FString> EventTokens;
79 Объявляет — int NameCount = GConfig->GetArray(TEXT("AdjustAnalyticsEventMapping"), TEXT("EventNames"), EventNames, GetIniName());
80 Объявляет — int TokenCount = GConfig->GetArray(TEXT("AdjustAnalyticsEventMapping"), TEXT("EventTokens"), EventTokens, GetIniName());
81 Объявляет — int Count = NameCount <= TokenCount ? NameCount : TokenCount;
82 Цикл — for (int Index = 0; Index < Count; ++Index)
84   Объявляет — FAdjustEventMapping Mapping;
85   Записывает в Mapping.Name значение EventNames[Index]
86   Записывает в Mapping.Token значение EventTokens[Index]
87   Вызывает EventMap.Add(Mapping)
```

<a id="sym-591882"></a>

## UAdjustSettings::WriteConfigSettings

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Private/AdjustEditor.cpp, строка 91 · function

```
void UAdjustSettings::WriteConfigSettings()
```

AST · строки 91–109

```
94 Вызывает WriteConfigSection(GetReleaseIniSection())
95 Вызывает WriteConfigSection(GetTestIniSection())
96 Вызывает WriteConfigSection(GetDebugIniSection())
97 Вызывает WriteConfigSection(GetDevelopmentIniSection())
100 Объявляет — TArray<FString> EventNames;
101 Объявляет — TArray<FString> EventTokens;
102 Перебор — for (FAdjustEventMapping Entry : EventMap)
104   Вызывает EventNames.Add(Entry.Name)
105   Вызывает EventTokens.Add(Entry.Token)
107 Вызывает GConfig->FConfigCacheIni::SetArray(TEXT("AdjustAnalyticsEventMapping"), TEXT("EventNames"), EventNames, GetIniName())
108 Вызывает GConfig->FConfigCacheIni::SetArray(TEXT("AdjustAnalyticsEventMapping"), TEXT("EventTokens"), EventTokens, GetIniName())
```

<a id="sym-591883"></a>

## UAdjustSettings::WriteConfigSection

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Private/AdjustEditor.cpp, строка 111 · function

```
void UAdjustSettings::WriteConfigSection(const FString & Section)
```

AST · строки 111–142

```
113 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), Section, TEXT("AdjustSandboxNondistribution"), bSandboxNondistribution ? TEXT("true") : TEXT("false"))
114 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), Section, TEXT("AdjustSandboxDistribution"), bSandboxDistribution ? TEXT("true") : TEXT("false"))
115 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), Section, TEXT("AdjustAppToken"), AppToken)
117 Объявляет — FString LogLevelOut = TEXT("INFO");
118 Выбор ветви — switch (LogLevel)
120   Ветка EAndroidAdjustLogging::verbose
120     Записывает в LogLevelOut значение TEXT("VERBOSE")
120     Выходит из ближайшего цикла или switch — break;
121   Ветка EAndroidAdjustLogging::debug
121     Записывает в LogLevelOut значение TEXT("DEBUG")
121     Выходит из ближайшего цикла или switch — break;
122   Ветка EAndroidAdjustLogging::info
122     Записывает в LogLevelOut значение TEXT("INFO")
122     Выходит из ближайшего цикла или switch — break;
123   Ветка EAndroidAdjustLogging::warn
123     Записывает в LogLevelOut значение TEXT("WARN")
123     Выходит из ближайшего цикла или switch — break;
124   Ветка EAndroidAdjustLogging::error
124     Записывает в LogLevelOut значение TEXT("ERROR")
124     Выходит из ближайшего цикла или switch — break;
125   Ветка EAndroidAdjustLogging::assert
125     Записывает в LogLevelOut значение TEXT("ASSERT")
125     Выходит из ближайшего цикла или switch — break;
126   Ветка EAndroidAdjustLogging::supress
126     Записывает в LogLevelOut значение TEXT("SUPRESS")
126     Выходит из ближайшего цикла или switch — break;
128 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), Section, TEXT("AdjustLogLevel"), LogLevelOut)
130 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), Section, TEXT("AdjustDefaultTracker"), DefaultTracker)
131 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), Section, TEXT("AdjustProcessName"), ProcessName)
132 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), Section, TEXT("AdjustEventBuffering"), bEventBuffering ? TEXT("true") : TEXT("false"))
133 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), Section, TEXT("AdjustSendInBackground"), bSendInBackground ? TEXT("true") : TEXT("false"))
134 Если (DelayStart > 0.0f)
136   Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), Section, TEXT("AdjustDelayStart"), FString::SanitizeFloat(DelayStart))
138 Иначе
140   Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), Section, TEXT("AdjustDelayStart"), TEXT("0.0"))
```

<a id="sym-591884"></a>

## FAdjustEditorModule::StartupModule

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Public/AdjustEditor.h, строка 10 · prototype

```
void FAdjustEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591877)

<a id="sym-591885"></a>

## FAdjustEditorModule::ShutdownModule

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/Public/AdjustEditor.h, строка 11 · prototype

```
void FAdjustEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591878)

<a id="sym-591886"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FAnalyticsAndroidAdjust,AndroidAdjust)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-591887"></a>

## FAnalyticsAndroidAdjust::StartupModule

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 16 · function

```
void FAnalyticsAndroidAdjust::StartupModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-591888"></a>

## FAnalyticsAndroidAdjust::ShutdownModule

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 20 · function

```
void FAnalyticsAndroidAdjust::ShutdownModule()
```

Передаёт управление FAnalyticsProviderAdjust::Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает FAnalyticsProviderAdjust::Destroy()
```

<a id="sym-591889"></a>

## AndroidThunkCpp_Adjust_SetEnabled

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 26 · function

```
void AndroidThunkCpp_Adjust_SetEnabled(bool bEnable)
```

AST · строки 26–33

```
28 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
30   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_SetEnabled", "(Z)V", false);
31   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, bEnable)
```

<a id="sym-591890"></a>

## AndroidThunkCpp_Adjust_SetOfflineMode

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 35 · function

```
void AndroidThunkCpp_Adjust_SetOfflineMode(bool bOffline)
```

AST · строки 35–42

```
37 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
39   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_SetOfflineMode", "(Z)V", false);
40   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, bOffline)
```

<a id="sym-591891"></a>

## AndroidThunkCpp_Adjust_SetPushToken

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 44 · function

```
void AndroidThunkCpp_Adjust_SetPushToken(const FString & Token)
```

AST · строки 44–52

```
46 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
48   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, " AndroidThunkJava_Adjust_SetPushToken", "(Ljava/lang/String;)V", false);
49   Объявляет — auto TokenJava = FJavaHelper::ToJavaString(Env, Token);
50   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, *TokenJava)
```

<a id="sym-591892"></a>

## AndroidThunkCpp_Adjust_AddSessionPartnerParameter

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 54 · function

```
void AndroidThunkCpp_Adjust_AddSessionPartnerParameter(const FString & Key,const FString & Value)
```

AST · строки 54–63

```
56 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
58   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_AddSessionPartnerParameter", "(Ljava/lang/String;Ljava/lang/String;)V", false);
59   Объявляет — auto KeyJava = FJavaHelper::ToJavaString(Env, Key);
60   Объявляет — auto ValueJava = FJavaHelper::ToJavaString(Env, Value);
61   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, *KeyJava, *ValueJava)
```

<a id="sym-591893"></a>

## AndroidThunkCpp_Adjust_RemoveSessionPartnerParameter

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 65 · function

```
void AndroidThunkCpp_Adjust_RemoveSessionPartnerParameter(const FString & Key)
```

AST · строки 65–73

```
67 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
69   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_RemoveSessionPartnerParameter", "(Ljava/lang/String;)V", false);
70   Объявляет — auto KeyJava = FJavaHelper::ToJavaString(Env, Key);
71   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, *KeyJava)
```

<a id="sym-591894"></a>

## AndroidThunkCpp_Adjust_ResetSessionPartnerParameters

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 75 · function

```
void AndroidThunkCpp_Adjust_ResetSessionPartnerParameters()
```

AST · строки 75–82

```
77 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
79   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_ResetSessionPartnerParameters", "()V", false);
80   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method)
```

<a id="sym-591895"></a>

## AndroidThunkCpp_Adjust_Event_AddCallbackParameter

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 84 · function

```
void AndroidThunkCpp_Adjust_Event_AddCallbackParameter(const FString & Key,const FString & Value)
```

AST · строки 84–93

```
86 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
88   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_Event_AddCallbackParameter", "(Ljava/lang/String;Ljava/lang/String;)V", false);
89   Объявляет — auto KeyJava = FJavaHelper::ToJavaString(Env, Key);
90   Объявляет — auto ValueJava = FJavaHelper::ToJavaString(Env, Value);
91   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, *KeyJava, *ValueJava)
```

<a id="sym-591896"></a>

## AndroidThunkCpp_Adjust_Event_RemoveCallbackParameter

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 95 · function

```
void AndroidThunkCpp_Adjust_Event_RemoveCallbackParameter(const FString & Key)
```

AST · строки 95–103

```
97 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
99   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_Event_RemoveCallbackParameter", "(Ljava/lang/String;)V", false);
100   Объявляет — auto KeyJava = FJavaHelper::ToJavaString(Env, Key);
101   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, *KeyJava)
```

<a id="sym-591897"></a>

## AndroidThunkCpp_Adjust_Event_ResetCallbackParameters

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 105 · function

```
void AndroidThunkCpp_Adjust_Event_ResetCallbackParameters()
```

AST · строки 105–112

```
107 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
109   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_Event_ResetCallbackParameters", "()V", false);
110   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method)
```

<a id="sym-591898"></a>

## AndroidThunkCpp_Adjust_Event_AddPartnerParameter

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 114 · function

```
void AndroidThunkCpp_Adjust_Event_AddPartnerParameter(const FString & Key,const FString & Value)
```

AST · строки 114–123

```
116 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
118   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_Event_AddPartnerParameter", "(Ljava/lang/String;Ljava/lang/String;)V", false);
119   Объявляет — auto KeyJava = FJavaHelper::ToJavaString(Env, Key);
120   Объявляет — auto ValueJava = FJavaHelper::ToJavaString(Env, Value);
121   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, *KeyJava, *ValueJava)
```

<a id="sym-591899"></a>

## AndroidThunkCpp_Adjust_Event_RemovePartnerParameter

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 125 · function

```
void AndroidThunkCpp_Adjust_Event_RemovePartnerParameter(const FString & Key)
```

AST · строки 125–133

```
127 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
129   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_Event_RemovePartnerParameter", "(Ljava/lang/String;)V", false);
130   Объявляет — auto KeyJava = FJavaHelper::ToJavaString(Env, Key);
131   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, *KeyJava)
```

<a id="sym-591900"></a>

## AndroidThunkCpp_Adjust_Event_ResetPartnerParameters

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 135 · function

```
void AndroidThunkCpp_Adjust_Event_ResetPartnerParameters()
```

AST · строки 135–142

```
137 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
139   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_Event_ResetPartnerParameters", "()V", false);
140   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method)
```

<a id="sym-591901"></a>

## AndroidThunkCpp_Adjust_SendEvent

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 144 · function

```
void AndroidThunkCpp_Adjust_SendEvent(const FString & Token)
```

AST · строки 144–152

```
146 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
148   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_SendEvent", "(Ljava/lang/String;)V", false);
149   Объявляет — auto TokenJava = FJavaHelper::ToJavaString(Env, Token);
150   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, *TokenJava)
```

<a id="sym-591902"></a>

## AndroidThunkCpp_Adjust_SendRevenueEvent

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 154 · function

```
void AndroidThunkCpp_Adjust_SendRevenueEvent(const FString & Token,const FString & OrderId,double Amount,const FString & Currency)
```

AST · строки 154–164

```
156 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
158   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Adjust_SendRevenueEvent", "(Ljava/lang/String;Ljava/lang/String;DLjava/lang/String;)V", false);
159   Объявляет — auto TokenJava = FJavaHelper::ToJavaString(Env, Token);
160   Объявляет — auto OrderIdJava = FJavaHelper::ToJavaString(Env, OrderId);
161   Объявляет — auto CurrencyJava = FJavaHelper::ToJavaString(Env, Currency);
162   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, Method, *TokenJava, *OrderIdJava, Amount, *CurrencyJava)
```

<a id="sym-591903"></a>

## FAnalyticsAndroidAdjust::CreateAnalyticsProvider

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 168 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsAndroidAdjust::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

AST · строки 168–180

```
170 Если (GetConfigValue.IsBound())
172   Объявляет — const FString InAppToken = GetConfigValue.Execute(TEXT("AdjustAppToken"), true);
173   Возвращает FAnalyticsProviderAdjust::Create(InAppToken)
175 Иначе
177   Вызывает UE_LOGF(LogAnalytics, Warning, "AndroidAdjust::CreateAnalyticsProvider called with an unbound delegate")
179 Возвращает nullptr
```

<a id="sym-591904"></a>

## FAnalyticsProviderAdjust::FAnalyticsProviderAdjust

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 184 · function

```
FAnalyticsProviderAdjust::FAnalyticsProviderAdjust(const FString inAppToken)
```

AST · строки 184–212

```
184 Инициализирует — : AppToken(inAppToken)
187 Ветка препроцессора — #if WITH_ADJUST
197   Объявляет — FString IniName = FString::Printf(TEXT("%sDefaultEngine.ini"), *FPaths::SourceConfigDir());
198   Вызывает EventMap.Empty()
199   Объявляет — TArray<FString> EventNames;
200   Объявляет — TArray<FString> EventTokens;
201   Объявляет — int NameCount = GConfig->GetArray(TEXT("AdjustAnalyticsEventMapping"), TEXT("EventNames"), EventNames, IniName);
202   Объявляет — int TokenCount = GConfig->GetArray(TEXT("AdjustAnalyticsEventMapping"), TEXT("EventTokens"), EventTokens, IniName);
203   Объявляет — int Count = NameCount <= TokenCount ? NameCount : TokenCount;
204   Цикл — for (int Index = 0; Index < Count; ++Index)
206     Вызывает EventMap.Add(EventNames[Index], EventTokens[Index])
209   Ветка препроцессора — #else
210     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591905"></a>

## FAnalyticsProviderAdjust::~FAnalyticsProviderAdjust

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 214 · function

```
FAnalyticsProviderAdjust::~FAnalyticsProviderAdjust()
```

AST · строки 214–220

```
216 Если (bHasSessionStarted)
218   Вызывает EndSession()
```

<a id="sym-591906"></a>

## FAnalyticsProviderAdjust::StartSession

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 222 · function

```
bool FAnalyticsProviderAdjust::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 222–249

```
224 Ветка препроцессора — #if WITH_ADJUST
225   Объявляет — const int32 AttrCount = Attributes.Num();
229   Перебор — for (auto Attr : Attributes)
231     Вызывает AndroidThunkCpp_Adjust_AddSessionPartnerParameter(Attr.GetName(), Attr.GetValue())
233   Вызывает RecordEvent(TEXT("SessionAttributes"), Attributes)
235   Если (!bHasSessionStarted)
237     Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::StartSession(%d attributes)", AttrCount)
239   Иначе
241     Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::RestartSession(%d attributes)", AttrCount)
243   Записывает в bHasSessionStarted значение true
244   Возвращает bHasSessionStarted
245   Ветка препроцессора — #else
246     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
247     Возвращает false
```

<a id="sym-591907"></a>

## FAnalyticsProviderAdjust::EndSession

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 251 · function

```
void FAnalyticsProviderAdjust::EndSession()
```

AST · строки 251–260

```
253 Ветка препроцессора — #if WITH_ADJUST
254   Записывает в bHasSessionStarted значение false
256   Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::EndSession")
257   Ветка препроцессора — #else
258     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591908"></a>

## FAnalyticsProviderAdjust::FlushEvents

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 262 · function

```
void FAnalyticsProviderAdjust::FlushEvents()
```

AST · строки 262–269

```
264 Ветка препроцессора — #if WITH_ADJUST
265   Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::FlushEvents")
266   Ветка препроцессора — #else
267     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591909"></a>

## FAnalyticsProviderAdjust::SetUserID

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 271 · function

```
void FAnalyticsProviderAdjust::SetUserID(const FString & InUserID)
```

AST · строки 271–279

```
273 Ветка препроцессора — #if WITH_ADJUST
274   Записывает в UserId значение InUserID
275   Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::SetUserID(%ls)", *UserId)
276   Ветка препроцессора — #else
277     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591910"></a>

## FAnalyticsProviderAdjust::GetUserID

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 281 · function

```
FString FAnalyticsProviderAdjust::GetUserID() const
```

AST · строки 281–291

```
283 Ветка препроцессора — #if WITH_ADJUST
284   Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::GetUserID - returning cached id '%ls'", *UserId)
286   Возвращает UserId
287   Ветка препроцессора — #else
288     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
289     Возвращает FString()
```

<a id="sym-591911"></a>

## FAnalyticsProviderAdjust::GetSessionID

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 293 · function

```
FString FAnalyticsProviderAdjust::GetSessionID() const
```

AST · строки 293–305

```
295 Ветка препроцессора — #if WITH_ADJUST
296   Объявляет — FString Id = TEXT("unavailable");
298   Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::GetSessionID - returning the id as '%ls'", *Id)
300   Возвращает Id
301   Ветка препроцессора — #else
302     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
303     Возвращает FString()
```

<a id="sym-591912"></a>

## FAnalyticsProviderAdjust::SetSessionID

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 307 · function

```
bool FAnalyticsProviderAdjust::SetSessionID(const FString & InSessionID)
```

AST · строки 307–317

```
309 Ветка препроцессора — #if WITH_ADJUST
311   Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::SetSessionID - ignoring call")
312   Возвращает false
313   Ветка препроцессора — #else
314     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
315     Возвращает false
```

<a id="sym-591913"></a>

## FAnalyticsProviderAdjust::RecordEvent

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 319 · function

```
void FAnalyticsProviderAdjust::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 319–350

```
321 Ветка препроцессора — #if WITH_ADJUST
322   Объявляет — FString* EventTokenRef = EventMap.Find(EventName);
324   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
325   Вызывает EventAttributes.Append(Attributes)
326   Вызывает EventAttributes.Append(DefaultEventAttributes)
328   Если (EventTokenRef != nullptr)
330     Объявляет — FString EventToken = *EventTokenRef;
332     Вызывает AndroidThunkCpp_Adjust_Event_ResetCallbackParameters()
333     Вызывает AndroidThunkCpp_Adjust_Event_ResetPartnerParameters()
335     Объявляет — const int32 AttrCount = EventAttributes.Num();
336     Если (AttrCount > 0)
339       Перебор — for (auto Attr : EventAttributes)
341         Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(Attr.GetName(), Attr.GetValue())
344     Вызывает AndroidThunkCpp_Adjust_SendEvent(EventToken)
345     Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::RecordEvent('%ls', %d attributes) Token=%ls", *EventName, AttrCount, *EventToken)
347   Ветка препроцессора — #else
348     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591914"></a>

## FAnalyticsProviderAdjust::RecordItemPurchase

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 352 · function

```
void FAnalyticsProviderAdjust::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

AST · строки 352–376

```
354 Ветка препроцессора — #if WITH_ADJUST
355   Объявляет — FString* EventTokenRef = EventMap.Find(TEXT("Item Purchase"));
356   Если (EventTokenRef != nullptr)
358     Объявляет — FString EventToken = *EventTokenRef;
360     Вызывает AndroidThunkCpp_Adjust_Event_ResetPartnerParameters()
362     Вызывает AndroidThunkCpp_Adjust_Event_ResetCallbackParameters()
363     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("ItemId"), ItemId)
364     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("Currency"), Currency)
365     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("PerItemCost"), FString::FromInt(PerItemCost))
366     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("ItemQuantity"), FString::FromInt(ItemQuantity))
369     Вызывает AndroidThunkCpp_Adjust_SendRevenueEvent(EventToken, ItemId, PerItemCost * ItemQuantity * 0.01, Currency)
371     Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::RecordItemPurchase('%ls', '%ls', %d, %d) Token=%ls", *ItemId, *Currency, PerItemCost, ItemQuantity, *EventToken)
373   Ветка препроцессора — #else
374     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591915"></a>

## FAnalyticsProviderAdjust::RecordCurrencyPurchase

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 378 · function

```
void FAnalyticsProviderAdjust::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

AST · строки 378–403

```
380 Ветка препроцессора — #if WITH_ADJUST
381   Объявляет — FString* EventTokenRef = EventMap.Find(TEXT("Currency Purchase"));
382   Если (EventTokenRef != nullptr)
384     Объявляет — FString EventToken = *EventTokenRef;
386     Вызывает AndroidThunkCpp_Adjust_Event_ResetPartnerParameters()
388     Вызывает AndroidThunkCpp_Adjust_Event_ResetCallbackParameters()
389     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("GameCurrencyType"), GameCurrencyType)
390     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("GameCurrencyAmount"), FString::FromInt(GameCurrencyAmount))
391     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("RealCurrencyType"), RealCurrencyType)
392     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("RealMoneyCost"), FString::Printf(TEXT("%.02f"), RealMoneyCost))
393     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("PaymentProvider"), PaymentProvider)
396     Вызывает AndroidThunkCpp_Adjust_SendRevenueEvent(EventToken, GameCurrencyType, RealMoneyCost, RealCurrencyType)
398     Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::RecordCurrencyPurchase('%ls', %d, '%ls', %.02f, %ls) Token=%ls", *GameCurrencyType, GameCurrencyAmount, *RealCurrencyType, RealMoneyCost, *PaymentProvider, *EventToken)
400   Ветка препроцессора — #else
401     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591916"></a>

## FAnalyticsProviderAdjust::RecordCurrencyGiven

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 405 · function

```
void FAnalyticsProviderAdjust::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

AST · строки 405–426

```
407 Ветка препроцессора — #if WITH_ADJUST
408   Объявляет — FString* EventTokenRef = EventMap.Find(TEXT("Currency Given"));
409   Если (EventTokenRef != nullptr)
411     Объявляет — FString EventToken = *EventTokenRef;
413     Вызывает AndroidThunkCpp_Adjust_Event_ResetPartnerParameters()
415     Вызывает AndroidThunkCpp_Adjust_Event_ResetCallbackParameters()
416     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("GameCurrencyType"), GameCurrencyType)
417     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("GameCurrencyAmount"), FString::FromInt(GameCurrencyAmount))
419     Вызывает AndroidThunkCpp_Adjust_SendEvent(EventToken)
421     Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::RecordCurrencyGiven('%ls', %d) Token=%ls", *GameCurrencyType, GameCurrencyAmount, *EventToken)
423   Ветка препроцессора — #else
424     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591917"></a>

## FAnalyticsProviderAdjust::RecordError

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 428 · function

```
void FAnalyticsProviderAdjust::RecordError(const FString & Error,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 428–456

```
430 Ветка препроцессора — #if WITH_ADJUST
431   Объявляет — FString* EventTokenRef = EventMap.Find(TEXT("Error"));
432   Если (EventTokenRef != nullptr)
434     Объявляет — FString EventToken = *EventTokenRef;
436     Вызывает AndroidThunkCpp_Adjust_Event_ResetCallbackParameters()
437     Вызывает AndroidThunkCpp_Adjust_Event_ResetPartnerParameters()
439     Объявляет — const int32 AttrCount = EventAttrs.Num();
440     Если (AttrCount > 0)
443       Перебор — for (auto Attr : EventAttrs)
445         Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(Attr.GetName(), Attr.GetValue())
449     Вызывает AndroidThunkCpp_Adjust_SendEvent(EventToken)
451     Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::RecordError('%ls', %d) Token=%ls", *Error, AttrCount, *EventToken)
453   Ветка препроцессора — #else
454     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591918"></a>

## FAnalyticsProviderAdjust::RecordProgress

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 458 · function

```
void FAnalyticsProviderAdjust::RecordProgress(const FString & ProgressType,const FString & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 458–489

```
460 Ветка препроцессора — #if WITH_ADJUST
461   Объявляет — FString* EventTokenRef = EventMap.Find(TEXT("Progress"));
462   Если (EventTokenRef != nullptr)
464     Объявляет — FString EventToken = *EventTokenRef;
466     Вызывает AndroidThunkCpp_Adjust_Event_ResetCallbackParameters()
467     Вызывает AndroidThunkCpp_Adjust_Event_ResetPartnerParameters()
469     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("ProgressType"), ProgressType)
470     Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(TEXT("ProgressHierarchy"), ProgressHierarchy)
472     Объявляет — const int32 AttrCount = EventAttrs.Num();
473     Если (AttrCount > 0)
476       Перебор — for (auto Attr : EventAttrs)
478         Вызывает AndroidThunkCpp_Adjust_Event_AddCallbackParameter(Attr.GetName(), Attr.GetValue())
482     Вызывает AndroidThunkCpp_Adjust_SendEvent(EventToken)
484     Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::RecordProgress('%ls', %ls, %d) Token=%ls", *ProgressType, *ProgressHierarchy, AttrCount, *EventToken)
486   Ветка препроцессора — #else
487     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591919"></a>

## FAnalyticsProviderAdjust::SetDefaultEventAttributes

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 491 · function

```
void FAnalyticsProviderAdjust::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

Выполняет присваивание DefaultEventAttributes из Attributes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 491–494

```
493 Записывает в DefaultEventAttributes значение Attributes
```

<a id="sym-591920"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttributesSafe

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 496 · function

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderAdjust::GetDefaultEventAttributesSafe() const
```

AST · строки 496–499

```
498 Возвращает DefaultEventAttributes
```

<a id="sym-591921"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttributeCount

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 501 · function

```
int32 FAnalyticsProviderAdjust::GetDefaultEventAttributeCount() const
```

Возвращает результат DefaultEventAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает DefaultEventAttributes.Num()
```

<a id="sym-591922"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttribute

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjust.cpp, строка 506 · function

```
FAnalyticsEventAttribute FAnalyticsProviderAdjust::GetDefaultEventAttribute(int AttributeIndex) const
```

Возвращает результат индексирования DefaultEventAttributes значением AttributeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DefaultEventAttributes.

AST · строки 506–509

```
508 Возвращает DefaultEventAttributes[AttributeIndex]
```

<a id="sym-591923"></a>

## FAnalyticsProviderAdjust::FAnalyticsProviderAdjust

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 21 · prototype

```
FAnalyticsProviderAdjust::FAnalyticsProviderAdjust(const FString inAppToken)
```

[Разбор связанной реализации](symbols-0592.md#sym-591904)

<a id="sym-591924"></a>

## FAnalyticsProviderAdjust::Create

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 24 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsProviderAdjust::Create(const FString inAppToken)
```

AST · строки 24–31

```
26 Если (!Provider.IsValid())
28   Записывает в Provider значение TSharedPtr<IAnalyticsProvider>(new FAnalyticsProviderAdjust(inAppToken))
30 Возвращает Provider
```

<a id="sym-591925"></a>

## FAnalyticsProviderAdjust::Destroy

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 32 · function

```
void FAnalyticsProviderAdjust::Destroy()
```

Передаёт управление Provider.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Provider.Reset()
```

<a id="sym-591926"></a>

## FAnalyticsProviderAdjust::~FAnalyticsProviderAdjust

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 37 · prototype

```
FAnalyticsProviderAdjust::~FAnalyticsProviderAdjust()
```

[Разбор связанной реализации](symbols-0592.md#sym-591905)

<a id="sym-591927"></a>

## FAnalyticsProviderAdjust::StartSession

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 39 · prototype

```
bool FAnalyticsProviderAdjust::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0592.md#sym-591906)

<a id="sym-591928"></a>

## FAnalyticsProviderAdjust::EndSession

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 40 · prototype

```
void FAnalyticsProviderAdjust::EndSession()
```

[Разбор связанной реализации](symbols-0592.md#sym-591907)

<a id="sym-591929"></a>

## FAnalyticsProviderAdjust::FlushEvents

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 41 · prototype

```
void FAnalyticsProviderAdjust::FlushEvents()
```

[Разбор связанной реализации](symbols-0592.md#sym-591908)

<a id="sym-591930"></a>

## FAnalyticsProviderAdjust::SetUserID

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 43 · prototype

```
void FAnalyticsProviderAdjust::SetUserID(const FString & InUserID)
```

[Разбор связанной реализации](symbols-0592.md#sym-591909)

<a id="sym-591931"></a>

## FAnalyticsProviderAdjust::GetUserID

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 44 · prototype

```
FString FAnalyticsProviderAdjust::GetUserID() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591910)

<a id="sym-591932"></a>

## FAnalyticsProviderAdjust::GetSessionID

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 46 · prototype

```
FString FAnalyticsProviderAdjust::GetSessionID() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591911)

<a id="sym-591933"></a>

## FAnalyticsProviderAdjust::SetSessionID

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 47 · prototype

```
bool FAnalyticsProviderAdjust::SetSessionID(const FString & InSessionID)
```

[Разбор связанной реализации](symbols-0592.md#sym-591912)

<a id="sym-591934"></a>

## FAnalyticsProviderAdjust::RecordEvent

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 49 · prototype

```
void FAnalyticsProviderAdjust::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0592.md#sym-591913)

<a id="sym-591935"></a>

## FAnalyticsProviderAdjust::RecordItemPurchase

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 50 · prototype

```
void FAnalyticsProviderAdjust::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

[Разбор связанной реализации](symbols-0592.md#sym-591914)

<a id="sym-591936"></a>

## FAnalyticsProviderAdjust::RecordCurrencyPurchase

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 51 · prototype

```
void FAnalyticsProviderAdjust::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

[Разбор связанной реализации](symbols-0592.md#sym-591915)

<a id="sym-591937"></a>

## FAnalyticsProviderAdjust::RecordCurrencyGiven

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 52 · prototype

```
void FAnalyticsProviderAdjust::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

[Разбор связанной реализации](symbols-0592.md#sym-591916)

<a id="sym-591938"></a>

## FAnalyticsProviderAdjust::RecordError

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 54 · prototype

```
void FAnalyticsProviderAdjust::RecordError(const FString & Error,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0592.md#sym-591917)

<a id="sym-591939"></a>

## FAnalyticsProviderAdjust::RecordProgress

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 55 · prototype

```
void FAnalyticsProviderAdjust::RecordProgress(const FString & ProgressType,const FString & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0592.md#sym-591918)

<a id="sym-591940"></a>

## FAnalyticsProviderAdjust::SetDefaultEventAttributes

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 57 · prototype

```
void FAnalyticsProviderAdjust::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

[Разбор связанной реализации](symbols-0592.md#sym-591919)

<a id="sym-591941"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttributesSafe

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 58 · prototype

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderAdjust::GetDefaultEventAttributesSafe() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591920)

<a id="sym-591942"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttributeCount

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 59 · prototype

```
int32 FAnalyticsProviderAdjust::GetDefaultEventAttributeCount() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591921)

<a id="sym-591943"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttribute

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Private/AndroidAdjustProvider.h, строка 60 · prototype

```
FAnalyticsEventAttribute FAnalyticsProviderAdjust::GetDefaultEventAttribute(int AttributeIndex) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591922)

<a id="sym-591944"></a>

## FAnalyticsAndroidAdjust::Get

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Public/AndroidAdjust.h, строка 26 · function

```
FAnalyticsAndroidAdjust & FAnalyticsAndroidAdjust::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< FAnalyticsAndroidAdjust >( "AndroidAdjust" )
```

<a id="sym-591945"></a>

## FAnalyticsAndroidAdjust::CreateAnalyticsProvider

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Public/AndroidAdjust.h, строка 40 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsAndroidAdjust::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591903)

Комментарий исходника

```
IAnalyticsProviderModule interface.
Creates the analytics provider given a configuration delegate.
The keys required exactly match the field names in the Config object.
```

<a id="sym-591946"></a>

## FAnalyticsAndroidAdjust::StartupModule

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Public/AndroidAdjust.h, строка 43 · prototype

```
void FAnalyticsAndroidAdjust::StartupModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591887)

<a id="sym-591947"></a>

## FAnalyticsAndroidAdjust::ShutdownModule

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/Public/AndroidAdjust.h, строка 44 · prototype

```
void FAnalyticsAndroidAdjust::ShutdownModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591888)

<a id="sym-591948"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FAnalyticsIOSAdjust,IOSAdjust)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-591949"></a>

## FAnalyticsIOSAdjust::StartupModule

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 16 · function

```
void FAnalyticsIOSAdjust::StartupModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-591950"></a>

## FAnalyticsIOSAdjust::ShutdownModule

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 20 · function

```
void FAnalyticsIOSAdjust::ShutdownModule()
```

Передаёт управление FAnalyticsProviderAdjust::Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает FAnalyticsProviderAdjust::Destroy()
```

<a id="sym-591951"></a>

## ConvertToBool

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 25 · function

```
bool ConvertToBool(const FString & InString,bool bDefault)
```

AST · строки 25–33

```
27 Если (InString.Len() == 0)
29   Возвращает bDefault
31 Объявляет — FString Result = InString.ToLower();
32 Возвращает Result.Equals(TEXT("true")) || Result.Equals(TEXT("yes"))
```

<a id="sym-591952"></a>

## FAnalyticsIOSAdjust::CreateAnalyticsProvider

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 35 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsIOSAdjust::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

AST · строки 35–70

```
37 Если (GetConfigValue.IsBound())
39   Объявляет — const FString InSandboxNondistribution = GetConfigValue.Execute(TEXT("AdjustSandboxNondistribution"), false);
40   Объявляет — const FString InSandboxDistribution = GetConfigValue.Execute(TEXT("AdjustSandboxDistribution"), false);
41   Объявляет — const FString InAppToken = GetConfigValue.Execute(TEXT("AdjustAppToken"), true);
42   Объявляет — const FString InLogLevel = GetConfigValue.Execute(TEXT("AdjustLogLevel"), false);
43   Объявляет — const FString InDefaultTracker = GetConfigValue.Execute(TEXT("AdjustDefaultTracker"), false);
44   Объявляет — const FString InEventBuffering = GetConfigValue.Execute(TEXT("AdjustEventBuffering"), false);
45   Объявляет — const FString InSendInBackground = GetConfigValue.Execute(TEXT("AdjustSendInBackground"), false);
46   Объявляет — const FString InDelayStart = GetConfigValue.Execute(TEXT("AdjustDelayStart"), false);
49   Ветка препроцессора — #if UE_BUILD_SHIPPING
50     Объявляет — bool bInSandbox = ConvertToBool(InSandboxDistribution, false);
51     Ветка препроцессора — #else
52       Объявляет — bool bInSandbox = ConvertToBool(InSandboxNondistribution, true);
54   Объявляет — bool bInEventBuffering = ConvertToBool(InEventBuffering, false);
55   Объявляет — bool bInSendInBackground = ConvertToBool(InSendInBackground, false);
57   Объявляет — float DelayStart = 0.0f;
58   Если (InDelayStart.Len() > 0)
60     Записывает в DelayStart значение FCString::Atof(*InDelayStart)
63   Возвращает FAnalyticsProviderAdjust::Create(InAppToken, bInSandbox, InLogLevel, InDefaultTracker, bInEventBuffering, bInSendInBackground, DelayStart)
65 Иначе
67   Вызывает UE_LOGF(LogAnalytics, Warning, "IOSAdjust::CreateAnalyticsProvider called with an unbound delegate")
69 Возвращает nullptr
```

<a id="sym-591953"></a>

## FAnalyticsProviderAdjust::FAnalyticsProviderAdjust

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 74 · function

```
FAnalyticsProviderAdjust::FAnalyticsProviderAdjust(const FString InAppToken,bool bInSandbox,const FString InLogLevel,const FString InDefaultTracker,bool bInEventBuffering,bool bSendInBackground,float InDelayStart)
```

AST с фрагментами · строки 74–152

```
74 Инициализирует — : AppToken(InAppToken)
77 Ветка препроцессора — #if WITH_ADJUST
87   Объявляет — FString IniName = FString::Printf(TEXT("%sDefaultEngine.ini"), *FPaths::SourceConfigDir());
88   Вызывает EventMap.Empty()
89   Объявляет — TArray<FString> EventNames;
90   Объявляет — TArray<FString> EventTokens;
91   Объявляет — int NameCount = GConfig->GetArray(TEXT("AdjustAnalyticsEventMapping"), TEXT("EventNames"), EventNames, IniName);
92   Объявляет — int TokenCount = GConfig->GetArray(TEXT("AdjustAnalyticsEventMapping"), TEXT("EventTokens"), EventTokens, IniName);
93   Объявляет — int Count = NameCount <= TokenCount ? NameCount : TokenCount;
94   Цикл — for (int Index = 0; Index < Count; ++Index)
96     Вызывает EventMap.Add(EventNames[Index], EventTokens[Index])
100   Объявляет — NSString* IOSAppToken = [NSString stringWithFString : InAppToken]; NSString* Environment = bInSandbox ? ADJEnvironmentSandbox : ADJEnvironmentProduction;
102   Объявляет — ADJConfig* adjustConfig;
105   Если (InLogLevel.Equals("SUPRESS"))
106     Операция — adjustConfig = [ADJConfig configWithAppToken:IOSAppToken environment:Environment allowSuppressLogLevel:YES];
107   Иначе
108     Операция — adjustConfig = [ADJConfig configWithAppToken:IOSAppToken environment:Environment];
110   Если (InLogLevel.Equals("VERBOSE"))
111     Операция — ;
112   Иначе
112     Если (InLogLevel.Equals("DEBUG"))
113       Операция — ;
114     Иначе
114       Если (InLogLevel.Equals("INFO"))
115         Операция — ;
116       Иначе
116         Если (InLogLevel.Equals("WARN"))
117           Операция — ;
118         Иначе
118           Если (InLogLevel.Equals("ERROR"))
119             Операция — ;
120           Иначе
120             Если (InLogLevel.Equals("ASSERT"))
121               Операция — ;
122             Иначе
122               Если (InLogLevel.Equals("SUPRESS"))
123                 Операция — ;
124               Иначе
124                 Фрагмент с неоднозначным синтаксисом — [adjustConfig setLogLevel:ADJLogLevelInfo]
124                 Операция — ;
126   Если (!InDefaultTracker.IsEmpty())
128     Фрагмент с неоднозначным синтаксисом — [adjustConfig setDefaultTracker:[NSString stringWithFString : InDefaultTracker]]
128     Операция — ;
131   Если (bInEventBuffering)
133     Фрагмент с неоднозначным синтаксисом — [adjustConfig setEventBufferingEnabled:YES]
133     Операция — ;
136   Если (bSendInBackground)
138     Фрагмент с неоднозначным синтаксисом — [adjustConfig setSendInBackground:YES]
138     Операция — ;
141   Если (InDelayStart > 0.0f)
143     Фрагмент с неоднозначным синтаксисом — [adjustConfig setDelayStart:InDelayStart]
143     Операция — ;
146   Фрагмент с неоднозначным синтаксисом — [Adjust appDidLaunch:adjustConfig]; [Adjust trackSubsessionStart]
147   Операция — ;
149   Ветка препроцессора — #else
150     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591954"></a>

## FAnalyticsProviderAdjust::~FAnalyticsProviderAdjust

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 154 · function

```
FAnalyticsProviderAdjust::~FAnalyticsProviderAdjust()
```

AST · строки 154–160

```
156 Если (bHasSessionStarted)
158   Вызывает EndSession()
```

<a id="sym-591955"></a>

## FAnalyticsProviderAdjust::StartSession

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 162 · function

```
bool FAnalyticsProviderAdjust::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST с фрагментами · строки 162–191

```
164 Ветка препроцессора — #if WITH_ADJUST
165   Объявляет — const int32 AttrCount = Attributes.Num();
169   Перебор — for (auto Attr : Attributes)
171     Операция — NSString* IOSKey = [NSString stringWithFString : Attr.GetName()
172     Операция — NSString* IOSValue = [NSString stringWithFString : Attr.GetValue()
173     Фрагмент с неоднозначным синтаксисом — [Adjust addSessionPartnerParameter:IOSKey value:IOSValue]
173     Операция — ;
175   Вызывает RecordEvent(TEXT("SessionAttributes"), Attributes)
177   Если (!bHasSessionStarted)
179     Вызывает UE_LOGF(LogAnalytics, Display, "IOSAdjust::StartSession(%d attributes)", AttrCount)
181   Иначе
183     Вызывает UE_LOGF(LogAnalytics, Display, "IOSAdjust::RestartSession(%d attributes)", AttrCount)
185   Записывает в bHasSessionStarted значение true
186   Возвращает bHasSessionStarted
187   Ветка препроцессора — #else
188     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
189     Возвращает false
```

<a id="sym-591956"></a>

## FAnalyticsProviderAdjust::EndSession

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 193 · function

```
void FAnalyticsProviderAdjust::EndSession()
```

AST · строки 193–202

```
195 Ветка препроцессора — #if WITH_ADJUST
196   Записывает в bHasSessionStarted значение false
198   Вызывает UE_LOGF(LogAnalytics, Display, "IOSAdjust::EndSession")
199   Ветка препроцессора — #else
200     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591957"></a>

## FAnalyticsProviderAdjust::FlushEvents

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 204 · function

```
void FAnalyticsProviderAdjust::FlushEvents()
```

AST с фрагментами · строки 204–212

```
206 Ветка препроцессора — #if WITH_ADJUST
207   Фрагмент с неоднозначным синтаксисом — [Adjust sendFirstPackages]
207   Операция — ;
208   Вызывает UE_LOGF(LogAnalytics, Display, "IOSAdjust::FlushEvents")
209   Ветка препроцессора — #else
210     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591958"></a>

## FAnalyticsProviderAdjust::SetUserID

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 214 · function

```
void FAnalyticsProviderAdjust::SetUserID(const FString & InUserID)
```

AST · строки 214–222

```
216 Ветка препроцессора — #if WITH_ADJUST
217   Записывает в UserId значение InUserID
218   Вызывает UE_LOGF(LogAnalytics, Display, "IOSAdjust::SetUserID(%ls)", *UserId)
219   Ветка препроцессора — #else
220     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591959"></a>

## FAnalyticsProviderAdjust::GetUserID

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 224 · function

```
FString FAnalyticsProviderAdjust::GetUserID() const
```

AST · строки 224–234

```
226 Ветка препроцессора — #if WITH_ADJUST
227   Вызывает UE_LOGF(LogAnalytics, Display, "IOSAdjust::GetUserID - returning cached id '%ls'", *UserId)
229   Возвращает UserId
230   Ветка препроцессора — #else
231     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
232     Возвращает FString()
```

<a id="sym-591960"></a>

## FAnalyticsProviderAdjust::GetSessionID

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 236 · function

```
FString FAnalyticsProviderAdjust::GetSessionID() const
```

AST · строки 236–248

```
238 Ветка препроцессора — #if WITH_ADJUST
239   Объявляет — FString Id = TEXT("unavailable");
241   Вызывает UE_LOGF(LogAnalytics, Display, "IOSAdjust::GetSessionID - returning the id as '%ls'", *Id)
243   Возвращает Id
244   Ветка препроцессора — #else
245     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
246     Возвращает FString()
```

<a id="sym-591961"></a>

## FAnalyticsProviderAdjust::SetSessionID

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 250 · function

```
bool FAnalyticsProviderAdjust::SetSessionID(const FString & InSessionID)
```

AST · строки 250–260

```
252 Ветка препроцессора — #if WITH_ADJUST
254   Вызывает UE_LOGF(LogAnalytics, Display, "IOSAdjust::SetSessionID - ignoring call")
255   Возвращает false
256   Ветка препроцессора — #else
257     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
258     Возвращает false
```

<a id="sym-591962"></a>

## FAnalyticsProviderAdjust::RecordEvent

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 262 · function

```
void FAnalyticsProviderAdjust::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST с фрагментами · строки 262–294

```
264 Ветка препроцессора — #if WITH_ADJUST
265   Объявляет — FString* EventTokenRef = EventMap.Find(EventName);
266   Если (EventTokenRef != nullptr)
268     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
269     Вызывает EventAttributes.Append(Attributes)
270     Вызывает EventAttributes.Append(DefaultEventAttributes)
272     Объявляет — FString EventToken = *EventTokenRef;
273     Объявляет — NSString* IOSEventToken = [NSString stringWithFString : EventToken]; ADJEvent *event = [ADJEvent eventWithEventToken:IOSEventToken];
276     Объявляет — const int32 AttrCount = EventAttributes.Num();
277     Если (AttrCount > 0)
280       Перебор — for (auto Attr : EventAttributes)
282         Операция — NSString* IOSKey = [NSString stringWithFString : Attr.GetName()
283         Операция — NSString* IOSValue = [NSString stringWithFString : Attr.GetValue()
284         Фрагмент с неоднозначным синтаксисом — [event addCallbackParameter:IOSKey value:IOSValue]
284         Операция — ;
287     Фрагмент с неоднозначным синтаксисом — [Adjust trackEvent:event]
287     Операция — ;
289     Вызывает UE_LOGF(LogAnalytics, Display, "IOSAdjust::RecordEvent('%ls', %d attributes) Token=%ls", *EventName, AttrCount, *EventToken)
291   Ветка препроцессора — #else
292     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591963"></a>

## FAnalyticsProviderAdjust::RecordItemPurchase

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 296 · function

```
void FAnalyticsProviderAdjust::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

AST с фрагментами · строки 296–321

```
298 Ветка препроцессора — #if WITH_ADJUST
299   Объявляет — FString* EventTokenRef = EventMap.Find(TEXT("Item Purchase"));
300   Если (EventTokenRef != nullptr)
302     Объявляет — FString EventToken = *EventTokenRef;
303     Объявляет — NSString* IOSEventToken = [NSString stringWithFString : EventToken]; ADJEvent *event = [ADJEvent eventWithEventToken:IOSEventToken]; [event addCallbackParameter:@"ItemId" value:[NSString stringWithFString : ItemId]]; [event addCallbackParameter:@"Currency" value:[NSString stringWithFString : Currency]]; [event addCallbackParameter:@"PerItemCost" value:[NSString stringWithFormat:@"%d", PerItemCost]]; [event addCallbackParameter:@"ItemQuantity" value:[NSString stringWithFormat:@"%d", ItemQuantity]]; // @TODO: This is probably wrong.. might just want to do a normal event and forget about revenue / order id (note: input is in cents so divide by 100) [event setRevenue:(PerItemCost * ItemQuantity * 0.01) currency:[NSString stringWithFString : Currency]]; // [event setTransactionId:[NSString stringWithFString : ItemId]]; [Adjust trackEvent:event]; UE_LOGF(LogAnalytics, Display, "IOSAdjust::RecordItemPurchase('%ls', '%ls', %d, %d) Token=%ls", *ItemId, *Currency, PerItemCost, ItemQuantity, *EventToken);
318   Ветка препроцессора — #else
319     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591964"></a>

## FAnalyticsProviderAdjust::RecordCurrencyPurchase

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 323 · function

```
void FAnalyticsProviderAdjust::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

AST с фрагментами · строки 323–347

```
325 Ветка препроцессора — #if WITH_ADJUST
326   Объявляет — FString* EventTokenRef = EventMap.Find(TEXT("Currency Purchase"));
327   Если (EventTokenRef != nullptr)
329     Объявляет — FString EventToken = *EventTokenRef;
330     Объявляет — NSString* IOSEventToken = [NSString stringWithFString : EventToken]; ADJEvent *event = [ADJEvent eventWithEventToken:IOSEventToken]; [event addCallbackParameter:@"GameCurrencyType" value:[NSString stringWithFString : GameCurrencyType]]; [event addCallbackParameter:@"GameCurrencyAmount" value:[NSString stringWithFormat:@"%d", GameCurrencyAmount]]; [event addCallbackParameter:@"RealCurrencyType" value:[NSString stringWithFString : RealCurrencyType]]; [event addCallbackParameter:@"RealMoneyCost" value:[NSString stringWithFormat:@"%.02f", RealMoneyCost]]; [event addCallbackParameter:@"PaymentProvider" value:[NSString stringWithFString : PaymentProvider]]; [event setRevenue:RealMoneyCost currency:[NSString stringWithFString : RealCurrencyType]]; [Adjust trackEvent:event]; UE_LOGF(LogAnalytics, Display, "IOSAdjust::RecordCurrencyPurchase('%ls', %d, '%ls', %.02f, %ls) Token=%ls", *GameCurrencyType, GameCurrencyAmount, *RealCurrencyType, RealMoneyCost, *PaymentProvider, *EventToken);
344   Ветка препроцессора — #else
345     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591965"></a>

## FAnalyticsProviderAdjust::RecordCurrencyGiven

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 349 · function

```
void FAnalyticsProviderAdjust::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

AST с фрагментами · строки 349–369

```
351 Ветка препроцессора — #if WITH_ADJUST
352   Объявляет — FString* EventTokenRef = EventMap.Find(TEXT("Currency Given"));
353   Если (EventTokenRef != nullptr)
355     Объявляет — FString EventToken = *EventTokenRef;
356     Объявляет — NSString* IOSEventToken = [NSString stringWithFString : EventToken]; ADJEvent *event = [ADJEvent eventWithEventToken:IOSEventToken]; [event addCallbackParameter:@"GameCurrencyType" value:[NSString stringWithFString : GameCurrencyType]]; [event addCallbackParameter:@"GameCurrencyAmount" value:[NSString stringWithFormat:@"%d", GameCurrencyAmount]]; [Adjust trackEvent:event]; UE_LOGF(LogAnalytics, Display, "IOSAdjust::RecordCurrencyGiven('%ls', %d) Token=%ls", *GameCurrencyType, GameCurrencyAmount, *EventToken);
366   Ветка препроцессора — #else
367     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591966"></a>

## FAnalyticsProviderAdjust::RecordError

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 371 · function

```
void FAnalyticsProviderAdjust::RecordError(const FString & Error,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST с фрагментами · строки 371–401

```
373 Ветка препроцессора — #if WITH_ADJUST
374   Объявляет — FString* EventTokenRef = EventMap.Find(TEXT("Error"));
375   Если (EventTokenRef != nullptr)
377     Объявляет — FString EventToken = *EventTokenRef;
378     Объявляет — NSString* IOSEventToken = [NSString stringWithFString : EventToken]; ADJEvent *event = [ADJEvent eventWithEventToken:IOSEventToken];
382     Объявляет — const int32 AttrCount = EventAttrs.Num();
383     Если (AttrCount > 0)
386       Перебор — for (auto Attr : EventAttrs)
388         Операция — NSString* IOSKey = [NSString stringWithFString : Attr.GetName()
389         Операция — NSString* IOSValue = [NSString stringWithFString : Attr.GetValue()
390         Фрагмент с неоднозначным синтаксисом — [event addCallbackParameter:IOSKey value:IOSValue]
390         Операция — ;
394     Фрагмент с неоднозначным синтаксисом — [Adjust trackEvent:event]
394     Операция — ;
396     Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::RecordError('%ls', %d) Token=%ls", *Error, AttrCount, *EventToken)
398   Ветка препроцессора — #else
399     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591967"></a>

## FAnalyticsProviderAdjust::RecordProgress

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 403 · function

```
void FAnalyticsProviderAdjust::RecordProgress(const FString & ProgressType,const FString & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST с фрагментами · строки 403–436

```
405 Ветка препроцессора — #if WITH_ADJUST
406   Объявляет — FString* EventTokenRef = EventMap.Find(TEXT("Progress"));
407   Если (EventTokenRef != nullptr)
409     Объявляет — FString EventToken = *EventTokenRef;
410     Объявляет — NSString* IOSEventToken = [NSString stringWithFString : EventToken]; ADJEvent *event = [ADJEvent eventWithEventToken:IOSEventToken]; [event addCallbackParameter:@"ProgressType" value:[NSString stringWithFString : ProgressType]]; [event addCallbackParameter:@"ProgressHierarchy" value:[NSString stringWithFString : ProgressHierarchy]];
417     Объявляет — const int32 AttrCount = EventAttrs.Num();
418     Если (AttrCount > 0)
421       Перебор — for (auto Attr : EventAttrs)
423         Операция — NSString* IOSKey = [NSString stringWithFString : Attr.GetName()
424         Операция — NSString* IOSValue = [NSString stringWithFString : Attr.GetValue()
425         Фрагмент с неоднозначным синтаксисом — [event addCallbackParameter:IOSKey value:IOSValue]
425         Операция — ;
429     Фрагмент с неоднозначным синтаксисом — [Adjust trackEvent:event]
429     Операция — ;
431     Вызывает UE_LOGF(LogAnalytics, Display, "AndroidAdjust::RecordProgress('%ls', '%ls', %d) Token=%ls", *ProgressType, *ProgressHierarchy, AttrCount, *EventToken)
433   Ветка препроцессора — #else
434     Вызывает UE_LOGF(LogAnalytics, Warning, "WITH_ADJUST=0. Are you missing the SDK?")
```

<a id="sym-591968"></a>

## FAnalyticsProviderAdjust::SetDefaultEventAttributes

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 439 · function

```
void FAnalyticsProviderAdjust::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

Выполняет присваивание DefaultEventAttributes из Attributes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 439–442

```
441 Записывает в DefaultEventAttributes значение Attributes
```

<a id="sym-591969"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttributesSafe

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 444 · function

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderAdjust::GetDefaultEventAttributesSafe() const
```

AST · строки 444–447

```
446 Возвращает DefaultEventAttributes
```

<a id="sym-591970"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttributeCount

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 449 · function

```
int32 FAnalyticsProviderAdjust::GetDefaultEventAttributeCount() const
```

Возвращает результат DefaultEventAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает DefaultEventAttributes.Num()
```

<a id="sym-591971"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttribute

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjust.cpp, строка 454 · function

```
FAnalyticsEventAttribute FAnalyticsProviderAdjust::GetDefaultEventAttribute(int AttributeIndex) const
```

Возвращает результат индексирования DefaultEventAttributes значением AttributeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DefaultEventAttributes.

AST · строки 454–457

```
456 Возвращает DefaultEventAttributes[AttributeIndex]
```

<a id="sym-591972"></a>

## FAnalyticsProviderAdjust::FAnalyticsProviderAdjust

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 21 · prototype

```
FAnalyticsProviderAdjust::FAnalyticsProviderAdjust(const FString InAppToken,bool bInSandbox,const FString InLogLevel,const FString InDefaultTracker,bool bInEventBuffering,bool bSendInBackground,float InDelayStart)
```

[Разбор связанной реализации](symbols-0592.md#sym-591953)

<a id="sym-591973"></a>

## FAnalyticsProviderAdjust::Create

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 24 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsProviderAdjust::Create(const FString InAppToken,bool bInSandbox,const FString InLogLevel,const FString InDefaultTracker,bool bInEventBuffering,bool bSendInBackground,float InDelayStart)
```

AST · строки 24–31

```
26 Если (!Provider.IsValid())
28   Записывает в Provider значение TSharedPtr<IAnalyticsProvider>(new FAnalyticsProviderAdjust(InAppToken, bInSandbox,InLogLevel, InDefaultTracker, bInEventBuffering, bSendInBackground, InDelayStart))
30 Возвращает Provider
```

<a id="sym-591974"></a>

## FAnalyticsProviderAdjust::Destroy

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 32 · function

```
void FAnalyticsProviderAdjust::Destroy()
```

Передаёт управление Provider.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Provider.Reset()
```

<a id="sym-591975"></a>

## FAnalyticsProviderAdjust::~FAnalyticsProviderAdjust

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 37 · prototype

```
FAnalyticsProviderAdjust::~FAnalyticsProviderAdjust()
```

[Разбор связанной реализации](symbols-0592.md#sym-591954)

<a id="sym-591976"></a>

## FAnalyticsProviderAdjust::StartSession

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 39 · prototype

```
bool FAnalyticsProviderAdjust::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0592.md#sym-591955)

<a id="sym-591977"></a>

## FAnalyticsProviderAdjust::EndSession

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 40 · prototype

```
void FAnalyticsProviderAdjust::EndSession()
```

[Разбор связанной реализации](symbols-0592.md#sym-591956)

<a id="sym-591978"></a>

## FAnalyticsProviderAdjust::FlushEvents

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 41 · prototype

```
void FAnalyticsProviderAdjust::FlushEvents()
```

[Разбор связанной реализации](symbols-0592.md#sym-591957)

<a id="sym-591979"></a>

## FAnalyticsProviderAdjust::SetUserID

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 43 · prototype

```
void FAnalyticsProviderAdjust::SetUserID(const FString & InUserID)
```

[Разбор связанной реализации](symbols-0592.md#sym-591958)

<a id="sym-591980"></a>

## FAnalyticsProviderAdjust::GetUserID

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 44 · prototype

```
FString FAnalyticsProviderAdjust::GetUserID() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591959)

<a id="sym-591981"></a>

## FAnalyticsProviderAdjust::GetSessionID

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 46 · prototype

```
FString FAnalyticsProviderAdjust::GetSessionID() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591960)

<a id="sym-591982"></a>

## FAnalyticsProviderAdjust::SetSessionID

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 47 · prototype

```
bool FAnalyticsProviderAdjust::SetSessionID(const FString & InSessionID)
```

[Разбор связанной реализации](symbols-0592.md#sym-591961)

<a id="sym-591983"></a>

## FAnalyticsProviderAdjust::RecordEvent

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 49 · prototype

```
void FAnalyticsProviderAdjust::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0592.md#sym-591962)

<a id="sym-591984"></a>

## FAnalyticsProviderAdjust::RecordItemPurchase

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 50 · prototype

```
void FAnalyticsProviderAdjust::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

[Разбор связанной реализации](symbols-0592.md#sym-591963)

<a id="sym-591985"></a>

## FAnalyticsProviderAdjust::RecordCurrencyPurchase

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 51 · prototype

```
void FAnalyticsProviderAdjust::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

[Разбор связанной реализации](symbols-0592.md#sym-591964)

<a id="sym-591986"></a>

## FAnalyticsProviderAdjust::RecordCurrencyGiven

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 52 · prototype

```
void FAnalyticsProviderAdjust::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

[Разбор связанной реализации](symbols-0592.md#sym-591965)

<a id="sym-591987"></a>

## FAnalyticsProviderAdjust::RecordError

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 54 · prototype

```
void FAnalyticsProviderAdjust::RecordError(const FString & Error,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0592.md#sym-591966)

<a id="sym-591988"></a>

## FAnalyticsProviderAdjust::RecordProgress

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 55 · prototype

```
void FAnalyticsProviderAdjust::RecordProgress(const FString & ProgressType,const FString & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0592.md#sym-591967)

<a id="sym-591989"></a>

## FAnalyticsProviderAdjust::SetDefaultEventAttributes

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 57 · prototype

```
void FAnalyticsProviderAdjust::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

[Разбор связанной реализации](symbols-0592.md#sym-591968)

<a id="sym-591990"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttributesSafe

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 58 · prototype

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderAdjust::GetDefaultEventAttributesSafe() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591969)

<a id="sym-591991"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttributeCount

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 59 · prototype

```
int32 FAnalyticsProviderAdjust::GetDefaultEventAttributeCount() const
```

[Разбор связанной реализации](symbols-0592.md#sym-591970)

<a id="sym-591992"></a>

## FAnalyticsProviderAdjust::GetDefaultEventAttribute

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Private/IOSAdjustProvider.h, строка 60 · prototype

```
FAnalyticsEventAttribute FAnalyticsProviderAdjust::GetDefaultEventAttribute(int AttributeIndex) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591971)

<a id="sym-591993"></a>

## FAnalyticsIOSAdjust::Get

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Public/IOSAdjust.h, строка 26 · function

```
FAnalyticsIOSAdjust & FAnalyticsIOSAdjust::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< FAnalyticsIOSAdjust >( "IOSAdjust" )
```

<a id="sym-591994"></a>

## FAnalyticsIOSAdjust::CreateAnalyticsProvider

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Public/IOSAdjust.h, строка 40 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsIOSAdjust::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-0592.md#sym-591952)

Комментарий исходника

```
IAnalyticsProviderModule interface.
Creates the analytics provider given a configuration delegate.
The keys required exactly match the field names in the Config object.
```

<a id="sym-591995"></a>

## FAnalyticsIOSAdjust::StartupModule

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Public/IOSAdjust.h, строка 43 · prototype

```
void FAnalyticsIOSAdjust::StartupModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591949)

<a id="sym-591996"></a>

## FAnalyticsIOSAdjust::ShutdownModule

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/Public/IOSAdjust.h, строка 44 · prototype

```
void FAnalyticsIOSAdjust::ShutdownModule()
```

[Разбор связанной реализации](symbols-0592.md#sym-591950)

<a id="sym-591997"></a>

## FAnalyticsEventAttr::GENERATED_USTRUCT_BODY

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 14 · prototype

```
FAnalyticsEventAttr::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-591998"></a>

## UAnalyticsBlueprintLibrary::StartSession

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 31 · prototype

```
bool UAnalyticsBlueprintLibrary::StartSession()
```

[Разбор связанной реализации](symbols-0593.md#sym-592030)

Комментарий исходника

```
Starts an analytics session without any custom attributes specified
```

<a id="sym-591999"></a>

## UAnalyticsBlueprintLibrary::StartSessionWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 35 · prototype

```
bool UAnalyticsBlueprintLibrary::StartSessionWithAttributes(const TArray<FAnalyticsEventAttr> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592031)

Комментарий исходника

```
Starts an analytics session with custom attributes specified
```

<a id="sym-592000"></a>

## UAnalyticsBlueprintLibrary::EndSession

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 39 · prototype

```
void UAnalyticsBlueprintLibrary::EndSession()
```

[Разбор связанной реализации](symbols-0593.md#sym-592032)

Комментарий исходника

```
Ends an analytics session
```

