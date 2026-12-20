# Записи 648001–649000

[По модулям](README.md) · [Предыдущий том](symbols-0648.md) · [Следующий том](symbols-0650.md)

<a id="sym-648001"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRevolvePath::__anon8f96dde80a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 888 · function

```
UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRevolvePath::__anon8f96dde80a02(int VID, int TA, int TB)
```

Лямбда AST · строки 888–890

```
888 Захват лямбды — [&]
889 Возвращает !(FaceNormals[TA].Dot(FaceNormals[TB]) < NormalDotProdThreshold)
```

<a id="sym-648002"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSweepPolyline

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 901 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSweepPolyline(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolylineVertices,const TArray<FTransform> & SweepPath,const TArray<float> & PolylineTexParamU,const TArray<float> & SweepPathTexParamV,bool bLoop,float StartScale,float EndScale,float RotationAngleDeg,float MiterLimit,UGeometryScriptDebug * Debug)
```

AST · строки 901–982

```
916 Если (TargetMesh == nullptr)
918   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSweepPolyline_NullMesh", "AppendSweepPolyline: TargetMesh is Null"))
919   Возвращает TargetMesh
921 Если (PolylineVertices.Num() < 2)
923   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSweepPolyline_InvalidPolygon", "AppendSweepPolyline: Polyline array requires at least 2 positions"))
924   Возвращает TargetMesh
926 Если (SweepPath.Num() < 2)
928   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSweepPolyline_InvalidSweepPath", "AppendSweepPolyline: SweepPath array requires at least 2 positions"))
929   Возвращает TargetMesh
931 Если (PolylineTexParamU.Num() != 0 && PolylineTexParamU.Num() != PolylineVertices.Num())
933   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSweepPolyline_InvalidTexParamU", "AppendSweepPolyline: Polyline Texture Parameter U array must be same length as PolylineVertices"))
934   Возвращает TargetMesh
936 Если (SweepPathTexParamV.Num() != 0 && SweepPathTexParamV.Num() != (SweepPath.Num() + (bLoop?1:0)) )
938   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSweepPolyline_InvalidTexParamV", "AppendSweepPolyline: SweepPath Texture Parameter V array must be same length as SweepPath, or (length+1) for a closed loop"))
939   Возвращает TargetMesh
942 Объявляет — FMatrix2d Rotation2D = FMatrix2d::RotationDeg(-RotationAngleDeg);
943 Объявляет — FGeneralizedCylinderGenerator SweepGen;
944 Перебор — for (const FVector2D& Point : PolylineVertices)
946   Вызывает SweepGen.CrossSection.AppendVertex(Rotation2D * FVector2d(Point.X, Point.Y))
948 Перебор — for (const FTransform& SweepXForm : SweepPath)
950   Вызывает SweepGen.Path.Add(SweepXForm.GetLocation())
951   Объявляет — FQuaterniond Rotation(SweepXForm.GetRotation());
952   Вызывает SweepGen.PathFrames.Add( FFrame3d(SweepXForm.GetLocation(), Rotation.AxisY(), Rotation.AxisZ(), Rotation.AxisX()) )
955   Объявляет — FVector3d Scale = SweepXForm.GetScale3D();
956   Вызывает SweepGen.PathScales.Add(FVector2d(Scale.Y, Scale.Z))
959 Записывает в SweepGen.bProfileCurveIsClosed значение false
960 Записывает в SweepGen.bLoop значение bLoop
961 Если (PolylineTexParamU.Num() > 0)
963   Записывает в SweepGen.CrossSectionTexCoord значение PolylineTexParamU
965 Если (SweepPathTexParamV.Num() > 0)
967   Записывает в SweepGen.PathTexCoord значение SweepPathTexParamV
969 Записывает в SweepGen.bPolygroupPerQuad значение (PrimitiveOptions.PolygroupMode == EGeometryScriptPrimitivePolygroupMode::PerQuad)
970 Записывает в SweepGen.InitialFrame значение FFrame3d(SweepGen.Path[0])
971 Записывает в SweepGen.StartScale значение StartScale
972 Записывает в SweepGen.EndScale значение EndScale
973 Если (MiterLimit > 1.0)
975   Вызывает SweepGen.EnableMitering((double)MiterLimit)
978 Вызывает SweepGen.Generate()
980 Вызывает AppendPrimitive(TargetMesh, &SweepGen, Transform, PrimitiveOptions)
981 Возвращает TargetMesh
```

<a id="sym-648003"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleExtrudePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 986 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleExtrudePolygon(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolygonVertices,float Height,int32 HeightSteps,bool bCapped,EGeometryScriptPrimitiveOriginMode Origin,UGeometryScriptDebug * Debug)
```

AST · строки 986–1032

```
997 Если (TargetMesh == nullptr)
999   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSimpleExtrudePolygon_NullMesh", "AppendSimpleExtrudePolygon: TargetMesh is Null"))
1000   Возвращает TargetMesh
1002 Если (PolygonVertices.Num() < 3)
1004   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSimpleExtrudePolygon_InvalidPolygon", "AppendSimpleExtrudePolygon: PolygonVertices array requires at least 3 positions"))
1005   Возвращает TargetMesh
1008 Объявляет — FGeneralizedCylinderGenerator ExtrudeGen;
1009 Перебор — for (const FVector2D& Point : PolygonVertices)
1011   Вызывает ExtrudeGen.CrossSection.AppendVertex((FVector2d)Point)
1014 Объявляет — int32 NumDivisions = FMath::Max(1, HeightSteps - 1);
1015 Объявляет — int32 NumPathSteps = NumDivisions + 1;
1016 Объявляет — double StepSize = (double)Height / (double)NumDivisions;
1018 Цикл — for (int32 k = 0; k <= NumPathSteps; ++k)
1020   Объявляет — double StepHeight = (k == NumPathSteps) ? Height : ((double)k * StepSize);
1021   Вызывает ExtrudeGen.Path.Add(FVector3d(0, 0, StepHeight))
1024 Записывает в ExtrudeGen.InitialFrame значение FFrame3d()
1025 Записывает в ExtrudeGen.bCapped значение bCapped
1026 Записывает в ExtrudeGen.bPolygroupPerQuad значение (PrimitiveOptions.PolygroupMode == EGeometryScriptPrimitivePolygroupMode::PerQuad)
1027 Вызывает ExtrudeGen.Generate()
1029 Объявляет — FVector3d OriginShift = (Origin == EGeometryScriptPrimitiveOriginMode::Center) ? FVector3d(0, 0, -(Height/2)) : FVector3d::Zero();
1030 Вызывает AppendPrimitive(TargetMesh, &ExtrudeGen, Transform, PrimitiveOptions, OriginShift)
1031 Возвращает TargetMesh
```

<a id="sym-648004"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleSweptPolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1036 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleSweptPolygon(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolygonVertices,const TArray<FVector> & SweepPath,bool bLoop,bool bCapped,float StartScale,float EndScale,float RotationAngleDeg,float MiterLimit,UGeometryScriptDebug * Debug)
```

AST · строки 1036–1092

```
1050 Если (TargetMesh == nullptr)
1052   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSimpleSweptPolygon_NullMesh", "AppendSimpleSweptPolygon: TargetMesh is Null"))
1053   Возвращает TargetMesh
1055 Если (PolygonVertices.Num() < 3)
1057   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSimpleSweptPolygon_InvalidPolygon", "AppendSimpleSweptPolygon: PolygonVertices array requires at least 3 positions"))
1058   Возвращает TargetMesh
1060 Если (SweepPath.Num() < 2)
1062   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSimpleSweptPolygon_InvalidSweepPath", "AppendSimpleSweptPolygon: SweepPath array requires at least 2 positions"))
1063   Возвращает TargetMesh
1066 Объявляет — FGeneralizedCylinderGenerator SweepGen;
1067 Объявляет — FMatrix2d Rotation2D = FMatrix2d::RotationDeg(-RotationAngleDeg);
1068 Перебор — for (FVector2D Point : PolygonVertices)
1070   Вызывает SweepGen.CrossSection.AppendVertex(Rotation2D * FVector2d(Point.X, Point.Y))
1072 Перебор — for (FVector SweepPathPos : SweepPath)
1074   Вызывает SweepGen.Path.Add(SweepPathPos)
1077 Записывает в SweepGen.bLoop значение bLoop
1078 Записывает в SweepGen.bCapped значение bCapped
1079 Записывает в SweepGen.bPolygroupPerQuad значение (PrimitiveOptions.PolygroupMode == EGeometryScriptPrimitivePolygroupMode::PerQuad)
1080 Записывает в SweepGen.InitialFrame значение FFrame3d(SweepGen.Path[0])
1081 Записывает в SweepGen.StartScale значение StartScale
1082 Записывает в SweepGen.EndScale значение EndScale
1083 Если (MiterLimit > 1.0f)
1085   Вызывает SweepGen.EnableMitering((double)MiterLimit)
1088 Вызывает SweepGen.Generate()
1090 Вызывает AppendPrimitive(TargetMesh, &SweepGen, Transform, PrimitiveOptions)
1091 Возвращает TargetMesh
```

<a id="sym-648005"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSweepPolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1096 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSweepPolygon(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolygonVertices,const TArray<FTransform> & SweepPath,bool bLoop,bool bCapped,float StartScale,float EndScale,float RotationAngleDeg,float MiterLimit,UGeometryScriptDebug * Debug)
```

AST · строки 1096–1158

```
1110 Если (TargetMesh == nullptr)
1112   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSweepPolygon_NullMesh", "AppendSweepPolygon: TargetMesh is Null"))
1113   Возвращает TargetMesh
1115 Если (PolygonVertices.Num() < 3)
1117   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSweepPolygon_InvalidPolygon", "AppendSweepPolygon: PolygonVertices array requires at least 3 positions"))
1118   Возвращает TargetMesh
1120 Если (SweepPath.Num() < 2)
1122   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendSweepPolygon_InvalidSweepPath", "AppendSweepPolygon: SweepPath array requires at least 2 positions"))
1123   Возвращает TargetMesh
1126 Объявляет — FMatrix2d Rotation2D = FMatrix2d::RotationDeg(-RotationAngleDeg);
1127 Объявляет — FGeneralizedCylinderGenerator SweepGen;
1128 Перебор — for (const FVector2D& Point : PolygonVertices)
1130   Вызывает SweepGen.CrossSection.AppendVertex( Rotation2D * FVector2d(Point.X, Point.Y) )
1132 Перебор — for (const FTransform& SweepXForm : SweepPath)
1134   Вызывает SweepGen.Path.Add(SweepXForm.GetLocation())
1135   Объявляет — FQuaterniond Rotation(SweepXForm.GetRotation());
1136   Вызывает SweepGen.PathFrames.Add( FFrame3d(SweepXForm.GetLocation(), Rotation.AxisY(), Rotation.AxisZ(), Rotation.AxisX()) )
1139   Объявляет — FVector3d Scale = SweepXForm.GetScale3D();
1140   Вызывает SweepGen.PathScales.Add(FVector2d(Scale.Y, Scale.Z))
1143 Записывает в SweepGen.bLoop значение bLoop
1144 Записывает в SweepGen.bCapped значение bCapped
1145 Записывает в SweepGen.bPolygroupPerQuad значение (PrimitiveOptions.PolygroupMode == EGeometryScriptPrimitivePolygroupMode::PerQuad)
1146 Записывает в SweepGen.InitialFrame значение FFrame3d(SweepGen.Path[0])
1147 Записывает в SweepGen.StartScale значение StartScale
1148 Записывает в SweepGen.EndScale значение EndScale
1149 Если (MiterLimit > 1.0f)
1151   Вызывает SweepGen.EnableMitering((double)MiterLimit)
1154 Вызывает SweepGen.Generate()
1156 Вызывает AppendPrimitive(TargetMesh, &SweepGen, Transform, PrimitiveOptions)
1157 Возвращает TargetMesh
```

<a id="sym-648006"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangleXY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1163 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangleXY(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float DimensionX,float DimensionY,int32 StepsWidth,int32 StepsHeight,UGeometryScriptDebug * Debug)
```

AST · строки 1163–1192

```
1173 Если (TargetMesh == nullptr)
1175   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendRectangleXY", "AppendRectangle: TargetMesh is Null"))
1176   Возвращает TargetMesh
1179 Объявляет — FRectangleMeshGenerator RectGenerator;
1180 Записывает в RectGenerator.Origin значение FVector3d(0, 0, 0)
1181 Записывает в RectGenerator.Normal значение FVector3f::UnitZ()
1182 Записывает в RectGenerator.Width значение DimensionX
1183 Записывает в RectGenerator.Height значение DimensionY
1184 Записывает в RectGenerator.WidthVertexCount значение FMath::Max(0, StepsWidth)
1185 Записывает в RectGenerator.HeightVertexCount значение FMath::Max(0, StepsHeight)
1186 Записывает в RectGenerator.bSinglePolyGroup значение (PrimitiveOptions.PolygroupMode != EGeometryScriptPrimitivePolygroupMode::PerQuad)
1187 Вызывает RectGenerator.Generate()
1189 Вызывает AppendPrimitive(TargetMesh, &RectGenerator, Transform, PrimitiveOptions)
1191 Возвращает TargetMesh
```

<a id="sym-648007"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangle_Compatibility_5_0

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1197 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangle_Compatibility_5_0(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float DimensionX,float DimensionY,int32 StepsWidth,int32 StepsHeight,UGeometryScriptDebug * Debug)
```

Возвращает результат AppendRectangleXY с аргументами TargetMesh, PrimitiveOptions, Transform, DimensionX * 0.5, DimensionY * 0.5, StepsWidth, StepsHeight, Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1197–1208

```
1207 Возвращает AppendRectangleXY(TargetMesh, PrimitiveOptions, Transform, DimensionX * 0.5, DimensionY * 0.5, StepsWidth, StepsHeight, Debug)
```

<a id="sym-648008"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRoundRectangleXY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1211 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRoundRectangleXY(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float DimensionX,float DimensionY,float CornerRadius,int32 StepsWidth,int32 StepsHeight,int32 StepsRound,UGeometryScriptDebug * Debug)
```

AST · строки 1211–1244

```
1223 Если (TargetMesh == nullptr)
1225   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendRoundRectangleXY", "AppendRoundRectangle: TargetMesh is Null"))
1226   Возвращает TargetMesh
1229 Объявляет — FRoundedRectangleMeshGenerator RectGenerator;
1230 Записывает в RectGenerator.Origin значение FVector3d(0, 0, 0)
1231 Записывает в RectGenerator.Normal значение FVector3f::UnitZ()
1232 Записывает в RectGenerator.Width значение DimensionX
1233 Записывает в RectGenerator.Height значение DimensionY
1234 Записывает в RectGenerator.WidthVertexCount значение FMath::Max(0, StepsWidth)
1235 Записывает в RectGenerator.HeightVertexCount значение FMath::Max(0, StepsHeight)
1236 Записывает в RectGenerator.Radius значение FMath::Max(FMathf::ZeroTolerance, CornerRadius)
1237 Записывает в RectGenerator.AngleSamples значение FMath::Max(StepsRound, 3)
1238 Записывает в RectGenerator.bSinglePolyGroup значение (PrimitiveOptions.PolygroupMode != EGeometryScriptPrimitivePolygroupMode::PerQuad)
1239 Вызывает RectGenerator.Generate()
1241 Вызывает AppendPrimitive(TargetMesh, &RectGenerator, Transform, PrimitiveOptions)
1243 Возвращает TargetMesh
```

<a id="sym-648009"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRoundRectangle_Compatibility_5_0

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1248 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRoundRectangle_Compatibility_5_0(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float DimensionX,float DimensionY,float CornerRadius,int32 StepsWidth,int32 StepsHeight,int32 StepsRound,UGeometryScriptDebug * Debug)
```

Возвращает результат AppendRoundRectangleXY с аргументами TargetMesh, PrimitiveOptions, Transform, DimensionX * 0.5, DimensionY * 0.5, CornerRadius, StepsWidth, StepsHeight, StepsRound, Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1248–1261

```
1260 Возвращает AppendRoundRectangleXY(TargetMesh, PrimitiveOptions, Transform, DimensionX * 0.5, DimensionY * 0.5, CornerRadius, StepsWidth, StepsHeight, StepsRound, Debug)
```

<a id="sym-648010"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDisc

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1265 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDisc(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float Radius,int32 AngleSteps,int32 SpokeSteps,float StartAngle,float EndAngle,float HoleRadius,UGeometryScriptDebug * Debug)
```

AST · строки 1265–1304

```
1277 Если (TargetMesh == nullptr)
1279   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendDisc", "AppendDisc: TargetMesh is Null"))
1280   Возвращает TargetMesh
1283 Объявляет — FDiscMeshGenerator DiscGenerator;
1284 Объявляет — FPuncturedDiscMeshGenerator PuncturedDiscGenerator;
1285 Объявляет — FDiscMeshGenerator* UseGenerator = &DiscGenerator;
1287 Если (HoleRadius > 0)
1289   Записывает в PuncturedDiscGenerator.HoleRadius значение HoleRadius
1290   Записывает в UseGenerator значение &PuncturedDiscGenerator
1293 Записывает в UseGenerator->Radius значение FMath::Max(FMathf::ZeroTolerance, Radius)
1294 Записывает в UseGenerator->Normal значение FVector3f::UnitZ()
1295 Записывает в UseGenerator->AngleSamples значение FMath::Max(3, AngleSteps)
1296 Записывает в UseGenerator->RadialSamples значение FMath::Max(1, SpokeSteps)
1297 Записывает в UseGenerator->StartAngle значение StartAngle
1298 Записывает в UseGenerator->EndAngle значение EndAngle
1299 Записывает в UseGenerator->bSinglePolygroup значение (PrimitiveOptions.PolygroupMode != EGeometryScriptPrimitivePolygroupMode::PerQuad)
1300 Вызывает UseGenerator->Generate()
1301 Вызывает AppendPrimitive(TargetMesh, UseGenerator, Transform, PrimitiveOptions)
1303 Возвращает TargetMesh
```

<a id="sym-648011"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon3D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1307 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon3D(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector> & PolygonVertices,UGeometryScriptDebug * Debug)
```

AST · строки 1307–1388

```
1314 Если (TargetMesh == nullptr)
1316   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendTriangulatedPolygon3D_InvalidInput", "AppendTriangulatedPolygon3D: TargetMesh is Null"))
1317   Возвращает TargetMesh
1319 Если (PolygonVertices.Num() < 3)
1321   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendTriangulatedPolygon3D_InvalidPolygon", "AppendTriangulatedPolygon3D: PolygonVertices array requires at least 3 positions"))
1322   Возвращает TargetMesh
1325 Объявляет — FVector3d Normal, UnusedPlanePoint = FVector::ZeroVector;
1326 Вызывает PolygonTriangulation::ComputePolygonPlane<double>(PolygonVertices, Normal, UnusedPlanePoint)
1329 Объявляет — FVector BasisX, BasisY;
1330 Вызывает VectorUtil::MakePerpVectors(Normal, BasisX, BasisY)
1332 Объявляет — TArray<FVector2d> ProjectedPoints;
1333 Вызывает ProjectedPoints.SetNumUninitialized(PolygonVertices.Num())
1334 Цикл — for (int32 Idx = 0; Idx < PolygonVertices.Num(); ++Idx)
1336   Объявляет — FVector V = PolygonVertices[Idx];
1337   Записывает в ProjectedPoints[Idx] значение FVector2d(BasisX.Dot(V), BasisY.Dot(V))
1341 Объявляет — TArray<FIndex3i> Triangles;
1342 Вызывает PolygonTriangulation::TriangulateSimplePolygon(ProjectedPoints, Triangles, false)
1345 Объявляет — FAxisAlignedBox2d Bounds;
1346 Перебор — for (FVector2d Pt : ProjectedPoints)
1348   Вызывает Bounds.Contain(Pt)
1350 Объявляет — double Width = Bounds.Width(), Height = Bounds.Height();
1351 Объявляет — double UVScale = .01;
1352 Если (PrimitiveOptions.UVMode == EGeometryScriptPrimitiveUVMode::ScaleToFill)
1354   Записывает в UVScale значение 1.0 / FMath::Max3(Width, Height, FMathd::ZeroTolerance)
1358 Объявляет — FDynamicMesh3 PolygonMesh;
1359 Вызывает PolygonMesh.EnableAttributes()
1360 Объявляет — FDynamicMeshUVOverlay* UVOverlay = PolygonMesh.Attributes()->PrimaryUV();
1361 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = PolygonMesh.Attributes()->PrimaryNormals();
1362 Объявляет — FVector3f Normalf = FVector3f(Normal);
1363 Цикл — for (int32 Idx = 0; Idx < PolygonVertices.Num(); ++Idx)
1365   Вызывает PolygonMesh.AppendVertex(PolygonVertices[Idx])
1366   Вызывает NormalOverlay->AppendElement(Normalf)
1367   Объявляет — FVector2f UV = FVector2f((ProjectedPoints[Idx] - Bounds.Min) * UVScale);
1368   Вызывает UVOverlay->AppendElement(UV)
1370 Перебор — for (FIndex3i Tri : Triangles)
1372   Объявляет — int32 TID = PolygonMesh.AppendTriangle(Tri);
1373   Если (TID >= 0)
1375     Вызывает UVOverlay->SetTriangle(TID, Tri, false)
1376     Вызывает NormalOverlay->SetTriangle(TID, Tri, false)
1381 Вызывает AppendPrimitiveMesh( TargetMesh, PolygonMesh, Transform, PrimitiveOptions)
1387 Возвращает TargetMesh
```

<a id="sym-648012"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1394 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolygonVertices,bool bAllowSelfIntersections,UGeometryScriptDebug * Debug)
```

AST · строки 1394–1457

```
1402 Если (TargetMesh == nullptr)
1404   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendTriangulatedPolygon_InvalidInput", "AppendTriangulatedPolygon: TargetMesh is Null"))
1405   Возвращает TargetMesh
1407 Если (PolygonVertices.Num() < 3)
1409   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AppendTriangulatedPolygon_InvalidPolygon", "AppendTriangulatedPolygon: PolygonVertices array requires at least 3 positions"))
1410   Возвращает TargetMesh
1413 Объявляет — FPolygon2d Polygon;
1414 Перебор — for (FVector2D Vertex : PolygonVertices)
1416   Вызывает Polygon.AppendVertex(Vertex)
1418 Объявляет — FGeneralPolygon2d GeneralPolygon(Polygon);
1420 Объявляет — FConstrainedDelaunay2d Triangulator;
1421 Если (bAllowSelfIntersections)
1423   Объявляет — FArrangement2d Arrangement(Polygon.Bounds());
1425   Записывает в Triangulator.FillRule значение FConstrainedDelaunay2d::EFillRule::Odd
1426   Записывает в Triangulator.bOrientedEdges значение false
1427   Записывает в Triangulator.bSplitBowties значение true
1428   Перебор — for (FSegment2d Seg : GeneralPolygon.GetOuter().Segments())
1430     Вызывает Arrangement.Insert(Seg)
1432   Вызывает Triangulator.Add(Arrangement.Graph)
1434 Иначе
1436   Вызывает Triangulator.Add(GeneralPolygon)
1439 Объявляет — bool bTriangulationSuccess = Triangulator.Triangulate([&GeneralPolygon](const TArray<FVector2d>& Vertices, FIndex3i Tri) { return GeneralPolygon.Contains((Vertices[Tri.A] + Vertices[Tri.B] + Vertices[Tri.C]) / 3.0); // keep triangles based on the input polygon's winding });
1445 Если (Triangulator.Triangles.Num() == 0)
1447   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("AppendTriangulatedPolygon_Failed", "AppendTriangulatedPolygon: Failed to triangulate polygon"))
1448   Возвращает TargetMesh
1451 Объявляет — FFlatTriangulationMeshGenerator TriangulationMeshGen;
1452 Записывает в TriangulationMeshGen.Vertices2D значение Triangulator.Vertices
1453 Записывает в TriangulationMeshGen.Triangles2D значение Triangulator.Triangles
1454 Вызывает AppendPrimitive(TargetMesh, &TriangulationMeshGen.Generate(), Transform, PrimitiveOptions)
1456 Возвращает TargetMesh
```

<a id="sym-648013"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon::__anon8f96dde80b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1440 · function

```
UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon::__anon8f96dde80b02(const TArray<FVector2d>& Vertices, FIndex3i Tri)
```

Лямбда AST · строки 1440–1442

```
1439 Захват лямбды — [&GeneralPolygon]
1441 Возвращает GeneralPolygon.Contains((Vertices[Tri.A] + Vertices[Tri.B] + Vertices[Tri.C]) / 3.0)
```

<a id="sym-648014"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendLinearStairs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1461 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendLinearStairs(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float StepWidth,float StepHeight,float StepDepth,int NumSteps,bool bFloating,UGeometryScriptDebug * Debug)
```

AST · строки 1461–1491

```
1472 Если (TargetMesh == nullptr)
1474   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendLinearStairs", "AppendLinearStairs: TargetMesh is Null"))
1475   Возвращает TargetMesh
1478 Объявляет — TUniquePtr<FLinearStairGenerator> StairGenerator = (bFloating) ? MakeUnique<FFloatingStairGenerator>() : MakeUnique<FLinearStairGenerator>();
1481 Записывает в StairGenerator->StepDepth значение StepDepth
1482 Записывает в StairGenerator->StepWidth значение StepWidth
1483 Записывает в StairGenerator->StepHeight значение StepHeight
1484 Записывает в StairGenerator->NumSteps значение FMath::Max(1, NumSteps)
1485 Записывает в StairGenerator->bPolygroupPerQuad значение (PrimitiveOptions.PolygroupMode == EGeometryScriptPrimitivePolygroupMode::PerQuad)
1486 Записывает в StairGenerator->bScaleUVByAspectRatio значение (PrimitiveOptions.UVMode == EGeometryScriptPrimitiveUVMode::Uniform) ? true : false
1487 Вызывает StairGenerator->Generate()
1488 Вызывает AppendPrimitive(TargetMesh, StairGenerator.Get(), Transform, PrimitiveOptions)
1490 Возвращает TargetMesh
```

<a id="sym-648015"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCurvedStairs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1496 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCurvedStairs(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float StepWidth,float StepHeight,float InnerRadius,float CurveAngle,int NumSteps,bool bFloating,UGeometryScriptDebug * Debug)
```

AST · строки 1496–1528

```
1508 Если (TargetMesh == nullptr)
1510   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendCurvedStairs", "AppendCurvedStairs: TargetMesh is Null"))
1511   Возвращает TargetMesh
1514 Объявляет — TUniquePtr<FCurvedStairGenerator> StairGenerator = (bFloating) ? MakeUnique<FSpiralStairGenerator>() : MakeUnique<FCurvedStairGenerator>();
1517 Записывает в StairGenerator->StepWidth значение StepWidth
1518 Записывает в StairGenerator->StepHeight значение StepHeight
1519 Записывает в StairGenerator->NumSteps значение FMath::Max(1, NumSteps)
1520 Записывает в StairGenerator->InnerRadius значение InnerRadius
1521 Записывает в StairGenerator->CurveAngle значение CurveAngle
1522 Записывает в StairGenerator->bPolygroupPerQuad значение (PrimitiveOptions.PolygroupMode == EGeometryScriptPrimitivePolygroupMode::PerQuad)
1523 Записывает в StairGenerator->bScaleUVByAspectRatio значение (PrimitiveOptions.UVMode == EGeometryScriptPrimitiveUVMode::Uniform) ? true : false
1524 Вызывает StairGenerator->Generate()
1525 Вызывает AppendPrimitive(TargetMesh, StairGenerator.Get(), Transform, PrimitiveOptions)
1527 Возвращает TargetMesh
```

<a id="sym-648016"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendVoronoiDiagram2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1533 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendVoronoiDiagram2D(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & VoronoiSites,FGeometryScriptVoronoiOptions VoronoiOptions,UGeometryScriptDebug * Debug)
```

AST · строки 1533–1618

```
1541 Если (TargetMesh == nullptr)
1543   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendVoronoiDiagram2D_NullTarget", "AppendVoronoiDiagram2D: TargetMesh is Null"))
1544   Возвращает TargetMesh
1547 Если (VoronoiSites.Num() < 1)
1549   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendVoronoiDiagram2D_TooFewSites", "AppendVoronoiDiagram2D: VoronoiSites array requires at least 1 position"))
1550   Возвращает TargetMesh
1553 Объявляет — UE::Geometry::FDelaunay2 Delaunay;
1554 Вызывает Delaunay.Triangulate(VoronoiSites)
1556 Если (!Delaunay.CanComputeVoronoiCells())
1558   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("PrimitiveFunctions_AppendVoronoiDiagram2D_GenFailed", "AppendVoronoiDiagram2D: Voronoi diagram generation failed"))
1559   Возвращает TargetMesh
1562 Объявляет — TAxisAlignedBox2<double> AABB;
1563 Если (VoronoiOptions.Bounds.IsValid)
1565   Записывает в AABB.Max значение FVector2d(VoronoiOptions.Bounds.Max.X, VoronoiOptions.Bounds.Max.Y)
1566   Записывает в AABB.Min значение FVector2d(VoronoiOptions.Bounds.Min.X, VoronoiOptions.Bounds.Min.Y)
1568 Иначе
1570   Вызывает AABB.Contain(VoronoiSites)
1572 Объявляет — TArray<TArray<FVector2d>> Polygons = Delaunay.ComputeVoronoiCells<double>(VoronoiSites, VoronoiOptions.bIncludeBoundary, AABB, (double)VoronoiOptions.BoundsExpand);
1574 Если (Polygons.Num() == 0)
1576   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("PrimitiveFunctions_AppendVoronoiDiagram2D_NoPolygons", "AppendVoronoiDiagram2D: No Voronoi cells constructed"))
1577   Возвращает TargetMesh
1580 Объявляет — FFlatTriangulationMeshGenerator TriangulationMeshGen;
1581 Объявляет — auto AddCell = [&TriangulationMeshGen, &Polygons, &Debug](int32 PolyIdx) { if (PolyIdx < 0 || PolyIdx >= Polygons.Num()) { UE::Geometry::AppendWarning(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendVoronoiDiagram2D_BadID", "AppendVoronoiDiagram2D: Requested invalid cell ID")); return; } int32 Start = TriangulationMeshGen.Vertices2D.Num(); TriangulationMeshGen.Vertices2D.Append(Polygons[PolyIdx]); for (int32 Off = 1; Off + 1 < Polygons[PolyIdx].Num(); ++Off) { TriangulationMeshGen.Triangles2D.Emplace(Start, Start + Off + 1, Start + Off); TriangulationMeshGen.Triangles2DPolygroups.Emplace(PolyIdx); } };
1597 Если (VoronoiOptions.CreateCells.IsEmpty())
1599   Цикл — for (int32 PolyIdx = 0; PolyIdx < Polygons.Num(); ++PolyIdx)
1601     Вызывает AddCell(PolyIdx)
1604 Иначе
1606   Перебор — for (int32 PolyIdx : VoronoiOptions.CreateCells)
1608     Вызывает AddCell(PolyIdx)
1612 Если (TriangulationMeshGen.Vertices2D.Num() > 2 && TriangulationMeshGen.Triangles2D.Num() > 0)
1614   Вызывает AppendPrimitive(TargetMesh, &TriangulationMeshGen.Generate(), Transform, PrimitiveOptions)
1617 Возвращает TargetMesh
```

<a id="sym-648017"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendVoronoiDiagram2D::__anon8f96dde80c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1582 · function

```
UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendVoronoiDiagram2D::__anon8f96dde80c02(int32 PolyIdx)
```

Лямбда AST · строки 1582–1595

```
1581 Захват лямбды — [&TriangulationMeshGen, &Polygons, &Debug]
1583 Если (PolyIdx < 0 || PolyIdx >= Polygons.Num())
1585   Вызывает UE::Geometry::AppendWarning(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendVoronoiDiagram2D_BadID", "AppendVoronoiDiagram2D: Requested invalid cell ID"))
1586   Завершает вызов без значения
1588 Объявляет — int32 Start = TriangulationMeshGen.Vertices2D.Num();
1589 Вызывает TriangulationMeshGen.Vertices2D.Append(Polygons[PolyIdx])
1590 Цикл — for (int32 Off = 1; Off + 1 < Polygons[PolyIdx].Num(); ++Off)
1592   Вызывает TriangulationMeshGen.Triangles2D.Emplace(Start, Start + Off + 1, Start + Off)
1593   Вызывает TriangulationMeshGen.Triangles2DPolygroups.Emplace(PolyIdx)
```

<a id="sym-648018"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDelaunayTriangulation2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1622 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDelaunayTriangulation2D(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & VertexPositions,const TArray<FIntPoint> & ConstrainedEdges,FGeometryScriptConstrainedDelaunayTriangulationOptions TriangulationOptions,TArray<int32> & PositionsToVertexIDs,bool & bHasDuplicateVertices,UGeometryScriptDebug * Debug)
```

AST · строки 1622–1727

```
1633 Записывает в bHasDuplicateVertices значение false
1634 Вызывает PositionsToVertexIDs.Reset()
1636 Если (TargetMesh == nullptr)
1638   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendDelaunayTriangulation2D_NullTarget", "AppendDelaunayTriangulation2D: TargetMesh is Null"))
1639   Возвращает TargetMesh
1642 Если (VertexPositions.Num() < 3)
1644   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendDelaunayTriangulation2D_TooFewVertices", "AppendDelaunayTriangulation2D: VertexPositions array requires at least 3 positions"))
1645   Возвращает TargetMesh
1648 Объявляет — UE::Geometry::FDelaunay2 Delaunay;
1649 Объявляет — TArray<FIndex2i> ConvertedEdges;
1650 Если (!ConstrainedEdges.IsEmpty())
1652   Вызывает ConvertedEdges.Reserve(ConstrainedEdges.Num())
1653   Перебор — for (FIntPoint Pt : ConstrainedEdges)
1655     Если (VertexPositions.IsValidIndex(Pt.X) && VertexPositions.IsValidIndex(Pt.Y))
1657       Вызывает ConvertedEdges.Emplace(Pt.X, Pt.Y)
1659     Иначе
1659       Если (TriangulationOptions.bValidateEdgesInResult)
1661         Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendDelaunayTriangulation2D_InvalidEdges", "AppendDelaunayTriangulation2D: Constrained Edges must only contain valid indices into Vertex Positions"))
1662         Возвращает TargetMesh
1665   Записывает в Delaunay.bValidateEdges значение TriangulationOptions.bValidateEdgesInResult
1666   Записывает в Delaunay.bAutomaticallyFixEdgesToDuplicateVertices значение true
1668 Иначе
1670   Записывает в Delaunay.bAutomaticallyFixEdgesToDuplicateVertices значение TriangulationOptions.bRemoveDuplicateVertices
1672 Объявляет — bool bTriSuccess = Delaunay.Triangulate(VertexPositions, ConvertedEdges);
1674 Если (!bTriSuccess)
1676   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("PrimitiveFunctions_AppendDelaunayTriangulation2D_GenFailed", "AppendDelaunayTriangulation2D: Delaunay triangulation failed"))
1677   Возвращает TargetMesh
1680 Записывает в bHasDuplicateVertices значение Delaunay.HasDuplicates()
1682 Объявляет — FFlatTriangulationMeshGenerator TriangulationMeshGen;
1683 Записывает в TriangulationMeshGen.bReverseOrientation значение true
1684 Записывает в TriangulationMeshGen.Vertices2D значение VertexPositions
1685 Если (ConstrainedEdges.IsEmpty() || TriangulationOptions.ConstrainedEdgesFillMode == EGeometryScriptPolygonFillMode::All)
1687   Записывает в TriangulationMeshGen.Triangles2D значение Delaunay.GetTriangles()
1689 Иначе
1692   Объявляет — EGeometryScriptPolygonFillMode GeometryScriptFillMode = TriangulationOptions.ConstrainedEdgesFillMode;
1693   Объявляет — FDelaunay2::EFillMode GeometryCoreFillMode = GeometryScriptFillMode == EGeometryScriptPolygonFillMode::Solid ? FDelaunay2::EFillMode::Solid : GeometryScriptFillMode == EGeometryScriptPolygonFillMode::PositiveWinding ? FDelaunay2::EFillMode::PositiveWinding : GeometryScriptFillMode == EGeometryScriptPolygonFillMode::NonZeroWinding ? FDelaunay2::EFillMode::NonZeroWinding : GeometryScriptFillMode == EGeometryScriptPolygonFillMode::NegativeWinding ? FDelaunay2::EFillMode::NegativeWinding : FDelaunay2::EFillMode::OddWinding;
1699   Записывает в TriangulationMeshGen.Triangles2D значение Delaunay.GetFilledTriangles(ConvertedEdges, GeometryCoreFillMode)
1702 Если (TriangulationMeshGen.Vertices2D.Num() > 2 && TriangulationMeshGen.Triangles2D.Num() > 0)
1704   Вызывает AppendPrimitiveWithVertexIndexMap(TargetMesh, PositionsToVertexIDs, &TriangulationMeshGen.Generate(), Transform, PrimitiveOptions)
1707   Если (TriangulationOptions.bRemoveDuplicateVertices && bHasDuplicateVertices)
1709     Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { for (int32 Idx = 0; Idx < PositionsToVertexIDs.Num(); ++Idx) { int32 RemapIdx = Delaunay.RemapIfDuplicate(Idx); if (Idx != RemapIdx) { int32 DupID = PositionsToVertexIDs[Idx]; checkSlow(!EditMesh.IsReferencedVertex(DupID)); EditMesh.RemoveVertex(DupID); PositionsToVertexIDs[Idx] = INDEX_NONE; } } })
1726 Возвращает TargetMesh
```

<a id="sym-648019"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDelaunayTriangulation2D::__anon8f96dde80d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1710 · function

```
UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDelaunayTriangulation2D::__anon8f96dde80d02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 1710–1722

```
1709 Захват лямбды — [&]
1711 Цикл — for (int32 Idx = 0; Idx < PositionsToVertexIDs.Num(); ++Idx)
1713   Объявляет — int32 RemapIdx = Delaunay.RemapIfDuplicate(Idx);
1714   Если (Idx != RemapIdx)
1716     Объявляет — int32 DupID = PositionsToVertexIDs[Idx];
1717     Вызывает checkSlow(!EditMesh.IsReferencedVertex(DupID))
1718     Вызывает EditMesh.RemoveVertex(DupID)
1719     Записывает в PositionsToVertexIDs[Idx] значение INDEX_NONE
```

<a id="sym-648020"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::CreateConstrainedEdgesLoop

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1729 · function

```
TArray<FIntPoint> UGeometryScriptLibrary_MeshPrimitiveFunctions::CreateConstrainedEdgesLoop(int32 NumVertices,int32 Start)
```

AST · строки 1729–1743

```
1731 Объявляет — TArray<FIntPoint> Loop;
1732 Если (NumVertices < 3)
1734   Возвращает Loop
1737 Вызывает Loop.Reserve(NumVertices)
1738 Цикл — for (int32 Idx = 0, Prev = NumVertices - 1; Idx < NumVertices; Prev = Idx++)
1740   Вызывает Loop.Emplace(Prev + Start, Idx + Start)
1742 Возвращает Loop
```

<a id="sym-648021"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::CreateConstrainedEdgesChain

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1745 · function

```
TArray<FIntPoint> UGeometryScriptLibrary_MeshPrimitiveFunctions::CreateConstrainedEdgesChain(int32 NumVertices,int32 Start)
```

AST · строки 1745–1759

```
1747 Объявляет — TArray<FIntPoint> Chain;
1748 Если (NumVertices < 2)
1750   Возвращает Chain
1753 Вызывает Chain.Reserve(NumVertices - 1)
1754 Цикл — for (int32 Idx = 0; Idx + 1 < NumVertices; ++Idx)
1756   Вызывает Chain.Emplace(Idx, Idx + 1)
1758 Возвращает Chain
```

<a id="sym-648022"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendPolygonListTriangulation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1761 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendPolygonListTriangulation(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptPolygonsTriangulationOptions TriangulationOptions,bool & bTriangulationError,UGeometryScriptDebug * Debug)
```

AST · строки 1761–1816

```
1770 Если (TargetMesh == nullptr)
1772   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendPolygonListTriangulation_NullTarget", "AppendDelaunayTriangulation2D: TargetMesh is Null"))
1773   Возвращает TargetMesh
1775 Если (!PolygonList.Polygons)
1777   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendPolygonListTriangulation_NullPolygonList", "AppendPolygonListTriangulation: Polygon List is not set"))
1778   Возвращает TargetMesh
1782 Объявляет — FFlatTriangulationMeshGenerator TriangulationMeshGen;
1783 Записывает в TriangulationMeshGen.bReverseOrientation значение true
1786 Записывает в bTriangulationError значение false
1787 Перебор — for (const UE::Geometry::FGeneralPolygon2d& Polygon : *PolygonList.Polygons)
1789   Объявляет — UE::Geometry::FDelaunay2 Delaunay;
1790   Записывает в Delaunay.bAutomaticallyFixEdgesToDuplicateVertices значение true
1791   Объявляет — TArray<FIndex3i> Triangles;
1792   Объявляет — TArray<FVector2d> Vertices;
1793   Объявляет — const bool bSuccess = Delaunay.Triangulate(Polygon, &Triangles, &Vertices, true);
1794   Если (!bSuccess)
1796     Записывает в bTriangulationError значение true
1797     Если (!TriangulationOptions.bStillAppendOnTriangulationError)
1799       Возвращает TargetMesh
1802   Объявляет — int32 VertStart = TriangulationMeshGen.Vertices2D.Num();
1803   Вызывает TriangulationMeshGen.Vertices2D.Append(Vertices)
1804   Вызывает TriangulationMeshGen.Triangles2D.Reserve(TriangulationMeshGen.Triangles2D.Num() + Triangles.Num())
1805   Перебор — for (const FIndex3i& Tri : Triangles)
1807     Вызывает TriangulationMeshGen.Triangles2D.Emplace(Tri.A + VertStart, Tri.B + VertStart, Tri.C + VertStart)
1810 Если (TriangulationMeshGen.Vertices2D.Num() > 2 && TriangulationMeshGen.Triangles2D.Num() > 0)
1812   Вызывает AppendPrimitive(TargetMesh, &TriangulationMeshGen.Generate(), Transform, PrimitiveOptions)
1815 Возвращает TargetMesh
```

<a id="sym-648023"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleCollisionShapes

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1819 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleCollisionShapes(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const FGeometryScriptSimpleCollision & SimpleCollision,FGeometryScriptSimpleCollisionTriangulationOptions TriangulationOptions,UGeometryScriptDebug * Debug)
```

AST · строки 1819–1862

```
1828 Если (TargetMesh == nullptr)
1830   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendSimpleCollisionShapes", "AppendSimpleCollisionShapes: TargetMesh is Null"))
1831   Возвращает TargetMesh
1834 Объявляет — FSimpleCollisionTriangulationSettings UseTriOptions;
1835 Записывает в UseTriOptions.bUseBoxSphere значение true
1836 Записывает в UseTriOptions.BoxSphereStepsPerSide значение TriangulationOptions.SphereStepsPerSide
1837 Записывает в UseTriOptions.CapsuleCircleSteps значение TriangulationOptions.CapsuleCircleSteps
1838 Записывает в UseTriOptions.CapsuleHemisphereSteps значение TriangulationOptions.CapsuleHemisphereSteps
1839 Записывает в UseTriOptions.bApproximateLevelSetWithCubes значение TriangulationOptions.bApproximateLevelSetsWithCubes
1841 Объявляет — FSimpleCollisionToMeshAttributeSettings UseAttributeOptions(true /*enable attributes*/, false /*per-triangle normals*/, true /*initialize UVs*/);
1843 Объявляет — FVector ExternalScale = Transform.GetScale3D();
1844 Вызывает Transform.SetScale3D(FVector::OneVector)
1845 Вызывает ConvertSimpleCollisionToDynamicMeshes( SimpleCollision.AggGeom, ExternalScale, [&](int32 Index, const FKShapeElem& ShapeElem, FDynamicMesh3& Mesh) { AppendPrimitiveMesh(TargetMesh, Mesh, Transform, PrimitiveOptions); }, UseTriOptions, UseAttributeOptions )
1855 Если (!SimpleCollision.AggGeom.TaperedCapsuleElems.IsEmpty() || !SimpleCollision.AggGeom.SkinnedLevelSetElems.IsEmpty())
1858   Вызывает UE::Geometry::AppendWarning(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("PrimitiveFunctions_AppendSimpleCollisionShapes Tapered Capsules Unsupported", "AppendSimpleCollisionShapes: Tapered Capsules are not supported and will be skipped"))
1861 Возвращает TargetMesh
```

<a id="sym-648024"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleCollisionShapes::__anon8f96dde80e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1848 · function

```
UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleCollisionShapes::__anon8f96dde80e02(int32 Index, const FKShapeElem& ShapeElem, FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1848–1850

```
1847 Захват лямбды — [&]
1849 Вызывает AppendPrimitiveMesh(TargetMesh, Mesh, Transform, PrimitiveOptions)
```

<a id="sym-648025"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereCovering

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshPrimitiveFunctions.cpp, строка 1865 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereCovering(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const FGeometryScriptSphereCovering & SphereCovering,int32 StepsX,int32 StepsY,int32 StepsZ,UGeometryScriptDebug * Debug)
```

AST · строки 1865–1899

```
1876 Если (TargetMesh == nullptr)
1878   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendSphereCovering_NullTargetMesh", "AppendSphereCovering: TargetMesh is Null"))
1879   Возвращает TargetMesh
1881 Если (!SphereCovering.Spheres.IsValid())
1883   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("PrimitiveFunctions_AppendSphereCovering_NullSphereCovering", "AppendSphereCovering: Sphere Covering is Null"))
1884   Возвращает TargetMesh
1887 Цикл — for (int32 SphereIdx = 0; SphereIdx < SphereCovering.Spheres->Num(); ++SphereIdx)
1889   Объявляет — FBoxSphereGenerator SphereGenerator;
1890   Записывает в SphereGenerator.Box.Frame.Origin значение SphereCovering.Spheres->GetCenter(SphereIdx)
1891   Записывает в SphereGenerator.Radius значение FMath::Max(FMathf::ZeroTolerance, SphereCovering.Spheres->GetRadius(SphereIdx))
1892   Записывает в SphereGenerator.EdgeVertices значение FIndex3i(StepsX, StepsY, StepsZ)
1893   Записывает в SphereGenerator.bPolygroupPerQuad значение (PrimitiveOptions.PolygroupMode == EGeometryScriptPrimitivePolygroupMode::PerQuad)
1894   Вызывает SphereGenerator.Generate()
1895   Вызывает AppendPrimitive(TargetMesh, &SphereGenerator, Transform, PrimitiveOptions)
1898 Возвращает TargetMesh
```

<a id="sym-648026"></a>

## SimpleMeshQuery

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 19 · function

```
ReturnType SimpleMeshQuery(UDynamicMesh * Mesh,ReturnType DefaultValue,TFunctionRef<ReturnType (const FDynamicMesh3 & Mesh)> QueryFunc)
```

AST · строки 19–32

```
22 Если (Mesh)
24   Объявляет — ReturnType RetVal;
25   Вызывает Mesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { RetVal = QueryFunc(ReadMesh); })
29   Возвращает RetVal
31 Возвращает DefaultValue
```

<a id="sym-648027"></a>

## SimpleMeshQuery::__anon3008c5250102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 26 · function

```
SimpleMeshQuery::__anon3008c5250102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [&]
27 Записывает в RetVal значение QueryFunc(ReadMesh)
```

<a id="sym-648028"></a>

## SimpleMeshUVSetQuery

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 36 · function

```
ReturnType SimpleMeshUVSetQuery(UDynamicMesh * Mesh,int32 UVSetIndex,bool & bIsValidUVSet,ReturnType DefaultValue,TFunctionRef<ReturnType (const FDynamicMesh3 & Mesh,const FDynamicMeshUVOverlay & UVOverlay)> QueryFunc)
```

AST · строки 36–57

```
39 Записывает в bIsValidUVSet значение false
40 Объявляет — ReturnType RetVal = DefaultValue;
41 Если (Mesh)
43   Вызывает Mesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (ReadMesh.HasAttributes() && UVSetIndex < ReadMesh.Attributes()->NumUVLayers() ) { const FDynamicMeshUVOverlay* Overlay = ReadMesh.Attributes()->GetUVLayer(UVSetIndex); if (Overlay != nullptr) { bIsValidUVSet = true; RetVal = QueryFunc(ReadMesh, *ReadMesh.Attributes()->GetUVLayer(UVSetIndex)); } } })
56 Возвращает RetVal
```

<a id="sym-648029"></a>

## SimpleMeshUVSetQuery::__anon3008c5250202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 44 · function

```
SimpleMeshUVSetQuery::__anon3008c5250202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 44–54

```
43 Захват лямбды — [&]
45 Если (ReadMesh.HasAttributes() && UVSetIndex < ReadMesh.Attributes()->NumUVLayers() )
47   Объявляет — const FDynamicMeshUVOverlay* Overlay = ReadMesh.Attributes()->GetUVLayer(UVSetIndex);
48   Если (Overlay != nullptr)
50     Записывает в bIsValidUVSet значение true
51     Записывает в RetVal значение QueryFunc(ReadMesh, *ReadMesh.Attributes()->GetUVLayer(UVSetIndex))
```

<a id="sym-648030"></a>

## UE::MeshQueryFunctionLocals::ValidateMeshVertexID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 62 · function

```
bool UE::MeshQueryFunctionLocals::ValidateMeshVertexID(const FDynamicMesh3 & Mesh,int32 VID,bool bLogError=true)
```

AST · строки 62–75

```
64 Если (!Mesh.IsVertex(VID))
66   Если (bLogError)
68     Вызывает UE::Geometry::MakeScriptError(EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("MeshQueryInvalidVertexID", "Mesh queried with invalid vertex ID: {0} (Max ID: {1})"), VID, Mesh.MaxVertexID()))
72   Возвращает false
74 Возвращает true
```

<a id="sym-648031"></a>

## UE::MeshQueryFunctionLocals::ValidateMeshTriangleID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 77 · function

```
bool UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(const FDynamicMesh3 & Mesh,int32 TID,bool bLogError=true)
```

AST · строки 77–90

```
79 Если (!Mesh.IsTriangle(TID))
81   Если (bLogError)
83     Вызывает UE::Geometry::MakeScriptError(EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("MeshQueryInvalidTriangleID", "Mesh queried with invalid triangle ID: {0} (Max ID: {1})"), TID, Mesh.MaxTriangleID()))
87   Возвращает false
89 Возвращает true
```

<a id="sym-648032"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshInfoString

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 93 · function

```
FString UGeometryScriptLibrary_MeshQueryFunctions::GetMeshInfoString(UDynamicMesh * TargetMesh)
```

AST · строки 93–96

```
95 Возвращает SimpleMeshQuery<FString>(TargetMesh, FString(TEXT("Mesh is Null")), [&](const FDynamicMesh3& Mesh) { return Mesh.MeshInfoString(); })
```

<a id="sym-648033"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshInfoString::__anon3008c5250302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 95 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetMeshInfoString::__anon3008c5250302(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [&]
95 Возвращает Mesh.MeshInfoString()
```

<a id="sym-648034"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetIsDenseMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 99 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::GetIsDenseMesh(UDynamicMesh * TargetMesh)
```

AST · строки 99–102

```
101 Возвращает SimpleMeshQuery<bool>(TargetMesh, true, [&](const FDynamicMesh3& Mesh) { return Mesh.IsCompact(); })
```

<a id="sym-648035"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetIsDenseMesh::__anon3008c5250402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 101 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetIsDenseMesh::__anon3008c5250402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [&]
101 Возвращает Mesh.IsCompact()
```

<a id="sym-648036"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshHasAttributeSet

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 104 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::GetMeshHasAttributeSet(UDynamicMesh * TargetMesh)
```

AST · строки 104–107

```
106 Возвращает SimpleMeshQuery<bool>(TargetMesh, true, [&](const FDynamicMesh3& Mesh) { return Mesh.HasAttributes(); })
```

<a id="sym-648037"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshHasAttributeSet::__anon3008c5250502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 106 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetMeshHasAttributeSet::__anon3008c5250502(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [&]
106 Возвращает Mesh.HasAttributes()
```

<a id="sym-648038"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshBoundingBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 109 · function

```
FBox UGeometryScriptLibrary_MeshQueryFunctions::GetMeshBoundingBox(UDynamicMesh * TargetMesh)
```

AST · строки 109–112

```
111 Возвращает SimpleMeshQuery<FBox>(TargetMesh, FBox(EForceInit::ForceInit), [&](const FDynamicMesh3& Mesh) { return (FBox)Mesh.GetBounds(true); })
```

<a id="sym-648039"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshBoundingBox::__anon3008c5250602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 111 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetMeshBoundingBox::__anon3008c5250602(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [&]
111 Возвращает (FBox)Mesh.GetBounds(true)
```

<a id="sym-648040"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 114 · function

```
void UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeArea(UDynamicMesh * TargetMesh,float & SurfaceArea,float & Volume)
```

AST · строки 114–123

```
116 Записывает в SurfaceArea значение Volume = 0
117 Вызывает SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { FVector2d VolArea = TMeshQueries<FDynamicMesh3>::GetVolumeArea(Mesh); Volume = VolArea.X; SurfaceArea = VolArea.Y; return true; })
```

<a id="sym-648041"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeArea::__anon3008c5250702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 117 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeArea::__anon3008c5250702(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 117–122

```
117 Захват лямбды — [&]
118 Объявляет — FVector2d VolArea = TMeshQueries<FDynamicMesh3>::GetVolumeArea(Mesh);
119 Записывает в Volume значение VolArea.X
120 Записывает в SurfaceArea значение VolArea.Y
121 Возвращает true
```

<a id="sym-648042"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeAreaCenter

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 125 · function

```
void UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeAreaCenter(UDynamicMesh * TargetMesh,float & SurfaceArea,float & Volume,FVector & CenterOfMass)
```

AST · строки 125–137

```
127 Записывает в SurfaceArea значение Volume = 0
128 Записывает в CenterOfMass значение FVector::ZeroVector
129 Вызывает SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { FVector3d CoM; FVector2d VolArea = TMeshQueries<FDynamicMesh3>::GetVolumeAreaCenter(Mesh, CoM); Volume = VolArea.X; SurfaceArea = VolArea.Y; CenterOfMass = (FVector)CoM; return true; })
```

<a id="sym-648043"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeAreaCenter::__anon3008c5250802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 129 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeAreaCenter::__anon3008c5250802(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 129–136

```
129 Захват лямбды — [&]
130 Объявляет — FVector3d CoM;
131 Объявляет — FVector2d VolArea = TMeshQueries<FDynamicMesh3>::GetVolumeAreaCenter(Mesh, CoM);
132 Записывает в Volume значение VolArea.X
133 Записывает в SurfaceArea значение VolArea.Y
134 Записывает в CenterOfMass значение (FVector)CoM
135 Возвращает true
```

<a id="sym-648044"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetIsClosedMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 139 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::GetIsClosedMesh(UDynamicMesh * TargetMesh)
```

AST · строки 139–142

```
141 Возвращает SimpleMeshQuery<bool>(TargetMesh, true, [&](const FDynamicMesh3& Mesh) { return Mesh.IsClosed(); })
```

<a id="sym-648045"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetIsClosedMesh::__anon3008c5250902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 141 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetIsClosedMesh::__anon3008c5250902(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [&]
141 Возвращает Mesh.IsClosed()
```

<a id="sym-648046"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 144 · function

```
int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderEdges(UDynamicMesh * TargetMesh)
```

AST · строки 144–157

```
146 Возвращает SimpleMeshQuery<int32>(TargetMesh, 0, [&](const FDynamicMesh3& Mesh) { int32 Count = 0; for (int32 eid : Mesh.EdgeIndicesItr()) { if (Mesh.IsBoundaryEdge(eid)) { Count++; } } return Count; })
```

<a id="sym-648047"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderEdges::__anon3008c5250a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 146 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderEdges::__anon3008c5250a02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 146–156

```
146 Захват лямбды — [&]
147 Объявляет — int32 Count = 0;
148 Перебор — for (int32 eid : Mesh.EdgeIndicesItr())
150   Если (Mesh.IsBoundaryEdge(eid))
152     Операция — Count++
155 Возвращает Count
```

<a id="sym-648048"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderLoops

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 159 · function

```
int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderLoops(UDynamicMesh * TargetMesh,bool & bAmbiguousTopologyFound)
```

AST · строки 159–166

```
161 Возвращает SimpleMeshQuery<int32>(TargetMesh, 0, [&](const FDynamicMesh3& Mesh) { FMeshBoundaryLoops BoundaryLoops(&Mesh, false); bAmbiguousTopologyFound = (BoundaryLoops.Compute() == false); return BoundaryLoops.GetLoopCount(); })
```

<a id="sym-648049"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderLoops::__anon3008c5250b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 161 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderLoops::__anon3008c5250b02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 161–165

```
161 Захват лямбды — [&]
162 Объявляет — FMeshBoundaryLoops BoundaryLoops(&Mesh, false);
163 Записывает в bAmbiguousTopologyFound значение (BoundaryLoops.Compute() == false)
164 Возвращает BoundaryLoops.GetLoopCount()
```

<a id="sym-648050"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumConnectedComponents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 169 · function

```
int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumConnectedComponents(UDynamicMesh * TargetMesh)
```

AST · строки 169–176

```
171 Возвращает SimpleMeshQuery<int32>(TargetMesh, 0, [&](const FDynamicMesh3& Mesh) { FMeshConnectedComponents Components(&Mesh); Components.FindConnectedTriangles(); return Components.Num(); })
```

<a id="sym-648051"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumConnectedComponents::__anon3008c5250c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 171 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetNumConnectedComponents::__anon3008c5250c02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 171–175

```
171 Захват лямбды — [&]
172 Объявляет — FMeshConnectedComponents Components(&Mesh);
173 Вызывает Components.FindConnectedTriangles()
174 Возвращает Components.Num()
```

<a id="sym-648052"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumTriangleIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 180 · function

```
int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumTriangleIDs(UDynamicMesh * TargetMesh)
```

AST · строки 180–183

```
182 Возвращает SimpleMeshQuery<int32>(TargetMesh, 0, [&](const FDynamicMesh3& Mesh) { return Mesh.MaxTriangleID(); })
```

<a id="sym-648053"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumTriangleIDs::__anon3008c5250d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 182 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetNumTriangleIDs::__anon3008c5250d02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [&]
182 Возвращает Mesh.MaxTriangleID()
```

<a id="sym-648054"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleIDGaps

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 185 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleIDGaps(UDynamicMesh * TargetMesh)
```

AST · строки 185–188

```
187 Возвращает SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { return !Mesh.IsCompactT(); })
```

<a id="sym-648055"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleIDGaps::__anon3008c5250e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 187 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleIDGaps::__anon3008c5250e02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [&]
187 Возвращает !Mesh.IsCompactT()
```

<a id="sym-648056"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::IsValidTriangleID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 190 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::IsValidTriangleID(UDynamicMesh * TargetMesh,int32 TriangleID)
```

AST · строки 190–193

```
192 Возвращает SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { return Mesh.IsTriangle(TriangleID); })
```

<a id="sym-648057"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::IsValidTriangleID::__anon3008c5250f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 192 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::IsValidTriangleID::__anon3008c5250f02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [&]
192 Возвращает Mesh.IsTriangle(TriangleID)
```

<a id="sym-648058"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 195 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIDs(UDynamicMesh * TargetMesh,FGeometryScriptIndexList & TriangleIDList,bool & bHasTriangleIDGaps)
```

AST · строки 195–212

```
197 Вызывает TriangleIDList.Reset(EGeometryScriptIndexType::Triangle)
198 Записывает в bHasTriangleIDGaps значение false
199 Если (TargetMesh)
201   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { TriangleIDList.List->Reserve(ReadMesh.TriangleCount()); for (int32 tid : ReadMesh.TriangleIndicesItr()) { TriangleIDList.List->Add(tid); } bHasTriangleIDGaps = ! ReadMesh.IsCompactT(); })
211 Возвращает TargetMesh
```

<a id="sym-648059"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIDs::__anon3008c5251002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 202 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIDs::__anon3008c5251002(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 202–209

```
201 Захват лямбды — [&]
203 Вызывает TriangleIDList.List->Reserve(ReadMesh.TriangleCount())
204 Перебор — for (int32 tid : ReadMesh.TriangleIndicesItr())
206   Вызывает TriangleIDList.List->Add(tid)
208 Записывает в bHasTriangleIDGaps значение ! ReadMesh.IsCompactT()
```

<a id="sym-648060"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleIndices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 214 · function

```
FIntVector UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleIndices(UDynamicMesh * TargetMesh,int32 TriangleID,bool & bIsValidTriangle)
```

AST · строки 214–220

```
216 Возвращает SimpleMeshQuery<FIntVector>(TargetMesh, FIntVector::NoneValue, [&](const FDynamicMesh3& Mesh) { bIsValidTriangle = Mesh.IsTriangle(TriangleID); return (bIsValidTriangle) ? (FIntVector)Mesh.GetTriangle(TriangleID) : FIntVector::NoneValue; })
```

<a id="sym-648061"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleIndices::__anon3008c5251102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 216 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleIndices::__anon3008c5251102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 216–219

```
216 Захват лямбды — [&]
217 Записывает в bIsValidTriangle значение Mesh.IsTriangle(TriangleID)
218 Возвращает (bIsValidTriangle) ? (FIntVector)Mesh.GetTriangle(TriangleID) : FIntVector::NoneValue
```

<a id="sym-648062"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIndices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 222 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIndices(UDynamicMesh * TargetMesh,FGeometryScriptTriangleList & TriangleList,bool bSkipGaps,bool & bHasTriangleIDGaps)
```

AST · строки 222–253

```
224 Вызывает TriangleList.Reset()
225 Объявляет — TArray<FIntVector>& Triangles = *TriangleList.List;
226 Записывает в bHasTriangleIDGaps значение false
227 Если (TargetMesh)
229   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (bSkipGaps) { Triangles.Reserve(ReadMesh.TriangleCount()); for (int32 tid : ReadMesh.TriangleIndicesItr()) { Triangles.Add( (FIntVector)ReadMesh.GetTriangle(tid) ); } bHasTriangleIDGaps = false; } else { Triangles.Init(FIntVector::NoneValue, ReadMesh.MaxTriangleID()); for (int32 tid : ReadMesh.TriangleIndicesItr()) { Triangles[tid] = (FIntVector)ReadMesh.GetTriangle(tid); } bHasTriangleIDGaps = ! ReadMesh.IsCompactT(); } })
252 Возвращает TargetMesh
```

<a id="sym-648063"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIndices::__anon3008c5251202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 230 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIndices::__anon3008c5251202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 230–249

```
229 Захват лямбды — [&]
231 Если (bSkipGaps)
233   Вызывает Triangles.Reserve(ReadMesh.TriangleCount())
234   Перебор — for (int32 tid : ReadMesh.TriangleIndicesItr())
236     Вызывает Triangles.Add( (FIntVector)ReadMesh.GetTriangle(tid) )
238   Записывает в bHasTriangleIDGaps значение false
240 Иначе
242   Вызывает Triangles.Init(FIntVector::NoneValue, ReadMesh.MaxTriangleID())
243   Перебор — for (int32 tid : ReadMesh.TriangleIndicesItr())
245     Записывает в Triangles[tid] значение (FIntVector)ReadMesh.GetTriangle(tid)
247   Записывает в bHasTriangleIDGaps значение ! ReadMesh.IsCompactT()
```

<a id="sym-648064"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTrianglePositions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 256 · function

```
void UGeometryScriptLibrary_MeshQueryFunctions::GetTrianglePositions(UDynamicMesh * TargetMesh,int32 TriangleID,bool & bIsValidTriangle,FVector & Vertex1,FVector & Vertex2,FVector & Vertex3)
```

AST · строки 256–271

```
258 Записывает в bIsValidTriangle значение SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { bIsValidTriangle = Mesh.IsTriangle(TriangleID); if (bIsValidTriangle) { Mesh.GetTriVertices<FVector>(TriangleID, Vertex1, Vertex2, Vertex3); } else { Vertex1 = Vertex2 = Vertex3 = FVector::ZeroVector; } return bIsValidTriangle; })
```

<a id="sym-648065"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTrianglePositions::__anon3008c5251302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 259 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetTrianglePositions::__anon3008c5251302(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 259–270

```
258 Захват лямбды — [&]
260 Записывает в bIsValidTriangle значение Mesh.IsTriangle(TriangleID)
261 Если (bIsValidTriangle)
263   Вызывает Mesh.GetTriVertices<FVector>(TriangleID, Vertex1, Vertex2, Vertex3)
265 Иначе
267   Записывает в Vertex1 значение Vertex2 = Vertex3 = FVector::ZeroVector
269 Возвращает bIsValidTriangle
```

<a id="sym-648066"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTrianglePosition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 273 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTrianglePosition(UDynamicMesh * TargetMesh,int32 TriangleID,FVector BarycentricCoords,bool & bIsValidTriangle,FVector & InterpolatedPosition)
```

AST · строки 273–288

```
275 Записывает в InterpolatedPosition значение FVector::Zero()
276 Записывает в bIsValidTriangle значение SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { if (Mesh.IsTriangle(TriangleID)) { FVector A,B,C; Mesh.GetTriVertices<FVector>(TriangleID, A, B, C); InterpolatedPosition = BarycentricCoords.X*A + BarycentricCoords.Y*B + BarycentricCoords.Z*C; return true; } return false; })
287 Возвращает TargetMesh
```

<a id="sym-648067"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTrianglePosition::__anon3008c5251402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 277 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTrianglePosition::__anon3008c5251402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 277–286

```
276 Захват лямбды — [&]
278 Если (Mesh.IsTriangle(TriangleID))
280   Объявляет — FVector A,B,C;
281   Вызывает Mesh.GetTriVertices<FVector>(TriangleID, A, B, C)
282   Записывает в InterpolatedPosition значение BarycentricCoords.X*A + BarycentricCoords.Y*B + BarycentricCoords.Z*C
283   Возвращает true
285 Возвращает false
```

<a id="sym-648068"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleFaceNormal

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 292 · function

```
FVector UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleFaceNormal(UDynamicMesh * TargetMesh,int32 TriangleID,bool & bIsValidTriangle)
```

AST · строки 292–298

```
294 Возвращает SimpleMeshQuery<FVector>(TargetMesh, FVector::ZeroVector, [&](const FDynamicMesh3& Mesh) { bIsValidTriangle = Mesh.IsTriangle(TriangleID); return (bIsValidTriangle) ? (FVector)Mesh.GetTriNormal(TriangleID) : FVector::ZeroVector; })
```

<a id="sym-648069"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleFaceNormal::__anon3008c5251502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 294 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleFaceNormal::__anon3008c5251502(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 294–297

```
294 Захват лямбды — [&]
295 Записывает в bIsValidTriangle значение Mesh.IsTriangle(TriangleID)
296 Возвращает (bIsValidTriangle) ? (FVector)Mesh.GetTriNormal(TriangleID) : FVector::ZeroVector
```

<a id="sym-648070"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::ComputeTriangleBarycentricCoords

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 301 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::ComputeTriangleBarycentricCoords(UDynamicMesh * TargetMesh,int32 TriangleID,bool & bIsValidTriangle,FVector Point,FVector & Vertex1,FVector & Vertex2,FVector & Vertex3,FVector & BarycentricCoords)
```

AST · строки 301–321

```
303 Записывает в BarycentricCoords значение SimpleMeshQuery<FVector>(TargetMesh, FVector::Zero(), [&](const FDynamicMesh3& Mesh) { bIsValidTriangle = Mesh.IsTriangle(TriangleID); if (bIsValidTriangle) { Mesh.GetTriVertices(TriangleID, Vertex1, Vertex2, Vertex3); if ( VectorUtil::NormalDirection(Vertex1, Vertex2, Vertex3).SquaredLength() > FMathd::ZeroTolerance ) { FVector BaryCoords = VectorUtil::BarycentricCoords(Point, Vertex1, Vertex2, Vertex3); // Point may not be inside the triangle in which case the coords are invalid, but we want to return something that won't cause later interpolations to explode... BaryCoords.X = FMathd::Clamp(BaryCoords.X, 0, 1); BaryCoords.Y = FMathd::Clamp(BaryCoords.Y, 0, 1); BaryCoords.Z = FMathd::Clamp(BaryCoords.Z, 0, 1); return BaryCoords; } } return FVector::Zero(); })
320 Возвращает TargetMesh
```

<a id="sym-648071"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::ComputeTriangleBarycentricCoords::__anon3008c5251602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 303 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::ComputeTriangleBarycentricCoords::__anon3008c5251602(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 303–319

```
303 Захват лямбды — [&]
304 Записывает в bIsValidTriangle значение Mesh.IsTriangle(TriangleID)
305 Если (bIsValidTriangle)
307   Вызывает Mesh.GetTriVertices(TriangleID, Vertex1, Vertex2, Vertex3)
308   Если ( VectorUtil::NormalDirection(Vertex1, Vertex2, Vertex3).SquaredLength() > FMathd::ZeroTolerance )
310     Объявляет — FVector BaryCoords = VectorUtil::BarycentricCoords(Point, Vertex1, Vertex2, Vertex3);
312     Записывает в BaryCoords.X значение FMathd::Clamp(BaryCoords.X, 0, 1)
313     Записывает в BaryCoords.Y значение FMathd::Clamp(BaryCoords.Y, 0, 1)
314     Записывает в BaryCoords.Z значение FMathd::Clamp(BaryCoords.Z, 0, 1)
315     Возвращает BaryCoords
318 Возвращает FVector::Zero()
```

<a id="sym-648072"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 324 · function

```
int32 UGeometryScriptLibrary_MeshQueryFunctions::GetVertexCount(UDynamicMesh * TargetMesh)
```

AST · строки 324–327

```
326 Возвращает SimpleMeshQuery<int32>(TargetMesh, 0, [&](const FDynamicMesh3& Mesh) { return Mesh.VertexCount(); })
```

<a id="sym-648073"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexCount::__anon3008c5251702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 326 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetVertexCount::__anon3008c5251702(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — [&]
326 Возвращает Mesh.VertexCount()
```

<a id="sym-648074"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumVertexIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 329 · function

```
int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumVertexIDs(UDynamicMesh * TargetMesh)
```

AST · строки 329–332

```
331 Возвращает SimpleMeshQuery<int32>(TargetMesh, 0, [&](const FDynamicMesh3& Mesh) { return Mesh.MaxVertexID(); })
```

<a id="sym-648075"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumVertexIDs::__anon3008c5251802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 331 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetNumVertexIDs::__anon3008c5251802(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 331–331

```
331 Захват лямбды — [&]
331 Возвращает Mesh.MaxVertexID()
```

<a id="sym-648076"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexIDGaps

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 334 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexIDGaps(UDynamicMesh * TargetMesh)
```

AST · строки 334–337

```
336 Возвращает SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { return !Mesh.IsCompactV(); })
```

<a id="sym-648077"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexIDGaps::__anon3008c5251902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 336 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexIDGaps::__anon3008c5251902(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — [&]
336 Возвращает !Mesh.IsCompactV()
```

<a id="sym-648078"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::IsValidVertexID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 339 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::IsValidVertexID(UDynamicMesh * TargetMesh,int32 VertexID)
```

AST · строки 339–342

```
341 Возвращает SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { return Mesh.IsVertex(VertexID); })
```

<a id="sym-648079"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::IsValidVertexID::__anon3008c5251a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 341 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::IsValidVertexID::__anon3008c5251a02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [&]
341 Возвращает Mesh.IsVertex(VertexID)
```

<a id="sym-648080"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 344 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexIDs(UDynamicMesh * TargetMesh,FGeometryScriptIndexList & VertexIDList,bool & bHasVertexIDGaps)
```

AST · строки 344–361

```
346 Вызывает VertexIDList.Reset(EGeometryScriptIndexType::Vertex)
347 Записывает в bHasVertexIDGaps значение false
348 Если (TargetMesh)
350   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { VertexIDList.List->Reserve(ReadMesh.VertexCount()); for (int32 vid : ReadMesh.VertexIndicesItr()) { VertexIDList.List->Add(vid); } bHasVertexIDGaps = ! ReadMesh.IsCompactV(); })
360 Возвращает TargetMesh
```

<a id="sym-648081"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexIDs::__anon3008c5251b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 351 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexIDs::__anon3008c5251b02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 351–358

```
350 Захват лямбды — [&]
352 Вызывает VertexIDList.List->Reserve(ReadMesh.VertexCount())
353 Перебор — for (int32 vid : ReadMesh.VertexIndicesItr())
355   Вызывает VertexIDList.List->Add(vid)
357 Записывает в bHasVertexIDGaps значение ! ReadMesh.IsCompactV()
```

<a id="sym-648082"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexPosition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 363 · function

```
FVector UGeometryScriptLibrary_MeshQueryFunctions::GetVertexPosition(UDynamicMesh * TargetMesh,int32 VertexID,bool & bIsValidVertex)
```

AST · строки 363–369

```
365 Возвращает SimpleMeshQuery<FVector>(TargetMesh, FVector::ZeroVector, [&](const FDynamicMesh3& Mesh) { bIsValidVertex = Mesh.IsVertex(VertexID); return (bIsValidVertex) ? (FVector)Mesh.GetVertex(VertexID) : FVector::ZeroVector; })
```

<a id="sym-648083"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexPosition::__anon3008c5251c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 365 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetVertexPosition::__anon3008c5251c02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 365–368

```
365 Захват лямбды — [&]
366 Записывает в bIsValidVertex значение Mesh.IsVertex(VertexID)
367 Возвращает (bIsValidVertex) ? (FVector)Mesh.GetVertex(VertexID) : FVector::ZeroVector
```

<a id="sym-648084"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 371 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositions(UDynamicMesh * TargetMesh,FGeometryScriptVectorList & PositionList,bool bSkipGaps,bool & bHasVertexIDGaps)
```

AST · строки 371–402

```
373 Вызывает PositionList.Reset()
374 Объявляет — TArray<FVector>& VertexPositions = *PositionList.List;
375 Записывает в bHasVertexIDGaps значение false
376 Если (TargetMesh)
378   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (bSkipGaps) { VertexPositions.Reserve(ReadMesh.VertexCount()); for (int32 vid : ReadMesh.VertexIndicesItr()) { VertexPositions.Add( (FVector)ReadMesh.GetVertex(vid) ); } bHasVertexIDGaps = false; } else { VertexPositions.Init(FVector::ZeroVector, ReadMesh.MaxVertexID()); for (int32 vid : ReadMesh.VertexIndicesItr()) { VertexPositions[vid] = (FVector)ReadMesh.GetVertex(vid); } bHasVertexIDGaps = ! ReadMesh.IsCompactV(); } })
401 Возвращает TargetMesh
```

<a id="sym-648085"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositions::__anon3008c5251d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 379 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositions::__anon3008c5251d02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 379–398

```
378 Захват лямбды — [&]
380 Если (bSkipGaps)
382   Вызывает VertexPositions.Reserve(ReadMesh.VertexCount())
383   Перебор — for (int32 vid : ReadMesh.VertexIndicesItr())
385     Вызывает VertexPositions.Add( (FVector)ReadMesh.GetVertex(vid) )
387   Записывает в bHasVertexIDGaps значение false
389 Иначе
391   Вызывает VertexPositions.Init(FVector::ZeroVector, ReadMesh.MaxVertexID())
392   Перебор — for (int32 vid : ReadMesh.VertexIndicesItr())
394     Записывает в VertexPositions[vid] значение (FVector)ReadMesh.GetVertex(vid)
396   Записывает в bHasVertexIDGaps значение ! ReadMesh.IsCompactV()
```

<a id="sym-648086"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedTriangles

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 405 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedTriangles(UDynamicMesh * TargetMesh,int32 VertexID,TArray<int32> & Triangles)
```

AST · строки 405–416

```
407 Вызывает SimpleMeshQuery<int32>(TargetMesh, 0, [&](const FDynamicMesh3& Mesh) { if (!UE::MeshQueryFunctionLocals::ValidateMeshVertexID(Mesh, VertexID)) { return 0; } Mesh.GetVtxTriangles(VertexID, Triangles); return 0; })
415 Возвращает TargetMesh
```

<a id="sym-648087"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedTriangles::__anon3008c5251e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 407 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedTriangles::__anon3008c5251e02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 407–414

```
407 Захват лямбды — [&]
408 Если (!UE::MeshQueryFunctionLocals::ValidateMeshVertexID(Mesh, VertexID))
410   Возвращает 0
412 Вызывает Mesh.GetVtxTriangles(VertexID, Triangles)
413 Возвращает 0
```

<a id="sym-648088"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedVertices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 419 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedVertices(UDynamicMesh * TargetMesh,int32 VertexID,TArray<int32> & Vertices)
```

AST · строки 419–430

```
421 Вызывает SimpleMeshQuery<int32>(TargetMesh, 0, [&](const FDynamicMesh3& Mesh) { if (!UE::MeshQueryFunctionLocals::ValidateMeshVertexID(Mesh, VertexID)) { return 0; } Mesh.EnumerateVertexVertices(VertexID, [&](int32 vid) { Vertices.Add(vid); }); return 0; })
429 Возвращает TargetMesh
```

<a id="sym-648089"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedVertices::__anon3008c5251f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 421 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedVertices::__anon3008c5251f02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 421–428

```
421 Захват лямбды — [&]
422 Если (!UE::MeshQueryFunctionLocals::ValidateMeshVertexID(Mesh, VertexID))
424   Возвращает 0
426 Вызывает Mesh.EnumerateVertexVertices(VertexID, [&](int32 vid) { Vertices.Add(vid); })
427 Возвращает 0
```

<a id="sym-648090"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedVertices::__anon3008c5251f02::__anon3008c5252002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 426 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedVertices::__anon3008c5251f02::__anon3008c5252002(int32 vid)
```

Лямбда AST · строки 426–426

```
426 Захват лямбды — [&]
426 Вызывает Vertices.Add(vid)
```

<a id="sym-648091"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositionsAtEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 433 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositionsAtEdges(UDynamicMesh * TargetMesh,const FGeometryScriptIndexList & EdgeIDs,FGeometryScriptVectorList & Start,FGeometryScriptVectorList & End)
```

AST · строки 433–458

```
435 Вызывает Start.Reset()
436 Вызывает End.Reset()
438 Если (!EdgeIDs.IsCompatibleWith(EGeometryScriptIndexType::Edge) && EdgeIDs.List.IsValid() && EdgeIDs.List->Num() > 0)
440   Возвращает TargetMesh
443 Вызывает SimpleMeshQuery<bool>(TargetMesh, false, [&EdgeIDs, &Start, &End](const FDynamicMesh3& Mesh) { for (const int EID : *EdgeIDs.List) { if (Mesh.IsEdge(EID)) { FIndex2i VIDs = Mesh.GetEdgeV(EID); Start.List->Add(Mesh.GetVertex(VIDs[0])); End.List->Add(Mesh.GetVertex(VIDs[1])); } } return true; })
457 Возвращает TargetMesh
```

<a id="sym-648092"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositionsAtEdges::__anon3008c5252102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 445 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositionsAtEdges::__anon3008c5252102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 445–456

```
444 Захват лямбды — [&EdgeIDs, &Start, &End]
446 Перебор — for (const int EID : *EdgeIDs.List)
448   Если (Mesh.IsEdge(EID))
450     Объявляет — FIndex2i VIDs = Mesh.GetEdgeV(EID);
451     Вызывает Start.List->Add(Mesh.GetVertex(VIDs[0]))
452     Вызывает End.List->Add(Mesh.GetVertex(VIDs[1]))
455 Возвращает true
```

<a id="sym-648093"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVSets

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 461 · function

```
int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVSets(UDynamicMesh * TargetMesh)
```

AST · строки 461–465

```
463 Возвращает SimpleMeshQuery<int32>(TargetMesh, 0, [&](const FDynamicMesh3& Mesh) { return Mesh.HasAttributes() ? Mesh.Attributes()->NumUVLayers() : 0; })
```

<a id="sym-648094"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVSets::__anon3008c5252202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 463 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVSets::__anon3008c5252202(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 463–464

```
463 Захват лямбды — [&]
464 Возвращает Mesh.HasAttributes() ? Mesh.Attributes()->NumUVLayers() : 0
```

<a id="sym-648095"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetUVSetBoundingBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 467 · function

```
FBox2D UGeometryScriptLibrary_MeshQueryFunctions::GetUVSetBoundingBox(UDynamicMesh * TargetMesh,int UVSetIndex,bool & bIsValidUVSet,bool & bUVSetIsEmpty)
```

AST · строки 467–487

```
469 Возвращает SimpleMeshUVSetQuery<FBox2D>(TargetMesh, UVSetIndex, bIsValidUVSet, FBox2D(EForceInit::ForceInit), [&](const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVSet) { FAxisAlignedBox2d Bounds = FAxisAlignedBox2d::Empty(); int32 ValidTriCount = 0; for (int32 TriangleID : Mesh.TriangleIndicesItr()) { FVector2f A, B, C; if (UVSet.IsSetTriangle(TriangleID)) { UVSet.GetTriElements(TriangleID, A, B, C); Bounds.Contain((FVector2d)A); Bounds.Contain((FVector2d)B); Bounds.Contain((FVector2d)C); ValidTriCount++; } } bUVSetIsEmpty = (ValidTriCount == 0); return (ValidTriCount > 0) ? (FBox2D)Bounds : FBox2D(EForceInit::ForceInit); })
```

<a id="sym-648096"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetUVSetBoundingBox::__anon3008c5252302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 471 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetUVSetBoundingBox::__anon3008c5252302(const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVSet)
```

Лямбда AST · строки 471–486

```
470 Захват лямбды — [&]
472 Объявляет — FAxisAlignedBox2d Bounds = FAxisAlignedBox2d::Empty();
473 Объявляет — int32 ValidTriCount = 0;
474 Перебор — for (int32 TriangleID : Mesh.TriangleIndicesItr())
476   Объявляет — FVector2f A, B, C;
477   Если (UVSet.IsSetTriangle(TriangleID))
479     Вызывает UVSet.GetTriElements(TriangleID, A, B, C)
480     Вызывает Bounds.Contain((FVector2d)A)
480     Вызывает Bounds.Contain((FVector2d)B)
480     Вызывает Bounds.Contain((FVector2d)C)
481     Операция — ValidTriCount++
484 Записывает в bUVSetIsEmpty значение (ValidTriCount == 0)
485 Возвращает (ValidTriCount > 0) ? (FBox2D)Bounds : FBox2D(EForceInit::ForceInit)
```

<a id="sym-648097"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshUVArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 489 · function

```
double UGeometryScriptLibrary_MeshQueryFunctions::GetMeshUVArea(UDynamicMesh * TargetMesh,int UVChannelIndex,bool & bIsValidUVChannel)
```

AST · строки 489–506

```
491 Возвращает SimpleMeshUVSetQuery<double>(TargetMesh, UVChannelIndex, bIsValidUVChannel, 0.0, [](const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVOverlay) -> double { double AreaSum = 0; for (int32 TriangleID : Mesh.TriangleIndicesItr()) { FTriangle2f Tri; if (UVOverlay.IsSetTriangle(TriangleID)) { UVOverlay.GetTriElements(TriangleID, Tri.V[0], Tri.V[1], Tri.V[2]); AreaSum += (double)Tri.Area(); } } return AreaSum; })
```

<a id="sym-648098"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshUVArea::__anon3008c5252402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 493 · function

```
double UGeometryScriptLibrary_MeshQueryFunctions::GetMeshUVArea::__anon3008c5252402(const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVOverlay)
```

Лямбда AST · строки 493–505

```
492 Захват лямбды — []
494 Объявляет — double AreaSum = 0;
495 Перебор — for (int32 TriangleID : Mesh.TriangleIndicesItr())
497   Объявляет — FTriangle2f Tri;
498   Если (UVOverlay.IsSetTriangle(TriangleID))
500     Вызывает UVOverlay.GetTriElements(TriangleID, Tri.V[0], Tri.V[1], Tri.V[2])
501     Обновляет AreaSum операцией += с (double)Tri.Area()
504 Возвращает AreaSum
```

<a id="sym-648099"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 508 · function

```
void UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleUVs(UDynamicMesh * TargetMesh,int32 UVSetIndex,int32 TriangleID,FVector2D & UV1,FVector2D & UV2,FVector2D & UV3,bool & bHaveValidUVs)
```

AST · строки 508–527

```
511 Записывает в bHaveValidUVs значение SimpleMeshUVSetQuery<bool>(TargetMesh, UVSetIndex, bHaveValidUVs, false, [&](const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVSet) { if (Mesh.IsTriangle(TriangleID) && UVSet.IsSetTriangle(TriangleID)) { FVector2f A, B, C; UVSet.GetTriElements(TriangleID, A, B, C); UV1 = (FVector2D)A; UV2 = (FVector2D)B; UV3 = (FVector2D)C; return true; } else { UV1 = UV2 = UV3 = FVector2D::ZeroVector; return false; } })
```

<a id="sym-648100"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleUVs::__anon3008c5252502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 513 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleUVs::__anon3008c5252502(const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVSet)
```

Лямбда AST · строки 513–526

```
512 Захват лямбды — [&]
514 Если (Mesh.IsTriangle(TriangleID) && UVSet.IsSetTriangle(TriangleID))
516   Объявляет — FVector2f A, B, C;
517   Вызывает UVSet.GetTriElements(TriangleID, A, B, C)
518   Записывает в UV1 значение (FVector2D)A
518   Записывает в UV2 значение (FVector2D)B
518   Записывает в UV3 значение (FVector2D)C
519   Возвращает true
521 Иначе
523   Записывает в UV1 значение UV2 = UV3 = FVector2D::ZeroVector
524   Возвращает false
```

<a id="sym-648101"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllSplitUVsAtVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 529 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllSplitUVsAtVertex(UDynamicMesh * TargetMesh,int32 UVSetIndex,int32 VertexID,TArray<int32> & ElementIDs,TArray<FVector2D> & ElementUVs,bool & bHaveValidUVs)
```

AST · строки 529–548

```
532 Записывает в bHaveValidUVs значение SimpleMeshUVSetQuery<bool>(TargetMesh, UVSetIndex, bHaveValidUVs, false, [&](const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVSet) { if (Mesh.IsVertex(VertexID)) { UVSet.EnumerateVertexElements(VertexID, [&](int TriangleID, int ElementID, const FVector2f& UVValue) { ElementIDs.Add(ElementID); ElementUVs.Add((FVector2D)UVValue); return true; }); return true; } return false; })
547 Возвращает TargetMesh
```

<a id="sym-648102"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllSplitUVsAtVertex::__anon3008c5252602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 534 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetAllSplitUVsAtVertex::__anon3008c5252602(const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVSet)
```

Лямбда AST · строки 534–546

```
533 Захват лямбды — [&]
535 Если (Mesh.IsVertex(VertexID))
537   Вызывает UVSet.EnumerateVertexElements(VertexID, [&](int TriangleID, int ElementID, const FVector2f& UVValue) { ElementIDs.Add(ElementID); ElementUVs.Add((FVector2D)UVValue); return true; })
543   Возвращает true
545 Возвращает false
```

<a id="sym-648103"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllSplitUVsAtVertex::__anon3008c5252602::__anon3008c5252702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 538 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetAllSplitUVsAtVertex::__anon3008c5252602::__anon3008c5252702(int TriangleID, int ElementID, const FVector2f& UVValue)
```

Лямбда AST · строки 538–542

```
537 Захват лямбды — [&]
539 Вызывает ElementIDs.Add(ElementID)
540 Вызывает ElementUVs.Add((FVector2D)UVValue)
541 Возвращает true
```

<a id="sym-648104"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleUV

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 551 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleUV(UDynamicMesh * TargetMesh,int32 UVSetIndex,int32 TriangleID,FVector BarycentricCoords,bool & bHaveValidUVs,FVector2D & InterpolatedUV)
```

AST · строки 551–567

```
553 Записывает в InterpolatedUV значение FVector2D::Zero()
554 Записывает в bHaveValidUVs значение SimpleMeshUVSetQuery<bool>(TargetMesh, UVSetIndex, bHaveValidUVs, false, [&](const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVSet) { if (Mesh.IsTriangle(TriangleID) && UVSet.IsSetTriangle(TriangleID)) { FVector2f A, B, C; UVSet.GetTriElements(TriangleID, A, B, C); InterpolatedUV = BarycentricCoords.X*(FVector2D)A + BarycentricCoords.Y*(FVector2D)B + BarycentricCoords.Z*(FVector2D)C; return true; } return false; })
566 Возвращает TargetMesh
```

<a id="sym-648105"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleUV::__anon3008c5252802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 556 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleUV::__anon3008c5252802(const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVSet)
```

Лямбда AST · строки 556–565

```
555 Захват лямбды — [&]
557 Если (Mesh.IsTriangle(TriangleID) && UVSet.IsSetTriangle(TriangleID))
559   Объявляет — FVector2f A, B, C;
560   Вызывает UVSet.GetTriElements(TriangleID, A, B, C)
561   Записывает в InterpolatedUV значение BarycentricCoords.X*(FVector2D)A + BarycentricCoords.Y*(FVector2D)B + BarycentricCoords.Z*(FVector2D)C
562   Возвращает true
564 Возвращает false
```

<a id="sym-648106"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllUVSeamEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 569 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllUVSeamEdges(UDynamicMesh * TargetMesh,int32 UVSetIndex,bool & bHaveValidUVs,FGeometryScriptIndexList & ElementIDs)
```

AST · строки 569–585

```
571 Вызывает ElementIDs.Reset(EGeometryScriptIndexType::Edge)
572 Записывает в bHaveValidUVs значение SimpleMeshUVSetQuery<bool>(TargetMesh, UVSetIndex, bHaveValidUVs, false, [&](const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVSet) { for (int EID : Mesh.EdgeIndicesItr()) { if (UVSet.IsSeamEdge(EID)) { ElementIDs.List->Add(EID); } } return true; })
584 Возвращает TargetMesh
```

<a id="sym-648107"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllUVSeamEdges::__anon3008c5252902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 574 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetAllUVSeamEdges::__anon3008c5252902(const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVSet)
```

Лямбда AST · строки 574–583

```
573 Захват лямбды — [&]
575 Перебор — for (int EID : Mesh.EdgeIndicesItr())
577   Если (UVSet.IsSeamEdge(EID))
579     Вызывает ElementIDs.List->Add(EID)
582 Возвращает true
```

<a id="sym-648108"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVIslands

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 587 · function

```
int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVIslands(UDynamicMesh * TargetMesh,int32 UVChannel,bool & bIsValidUVChannel)
```

AST · строки 587–607

```
589 Возвращает SimpleMeshUVSetQuery<int32>(TargetMesh, UVChannel, bIsValidUVChannel, -1, [](const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVOverlay) -> int32 { auto UVIslandPredicate = [&UVOverlay](int32 Triangle0, int32 Triangle1) { return UVOverlay.AreTrianglesConnected(Triangle0, Triangle1); }; FMeshConnectedComponents UVComponents(&Mesh); UVComponents.FindConnectedTriangles(UVIslandPredicate); int32 NumIslands = 0; // only count the islands with set triangles for (const FMeshConnectedComponents::FComponent& Component : UVComponents.Components) { NumIslands += (int32)(!Component.Indices.IsEmpty() && UVOverlay.IsSetTriangle(Component.Indices[0])); } return NumIslands; })
```

<a id="sym-648109"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVIslands::__anon3008c5252a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 591 · function

```
int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVIslands::__anon3008c5252a02(const FDynamicMesh3& Mesh, const FDynamicMeshUVOverlay& UVOverlay)
```

Лямбда AST · строки 591–606

```
590 Захват лямбды — []
592 Объявляет — auto UVIslandPredicate = [&UVOverlay](int32 Triangle0, int32 Triangle1) { return UVOverlay.AreTrianglesConnected(Triangle0, Triangle1); };
597 Объявляет — FMeshConnectedComponents UVComponents(&Mesh);
598 Вызывает UVComponents.FindConnectedTriangles(UVIslandPredicate)
599 Объявляет — int32 NumIslands = 0;
601 Перебор — for (const FMeshConnectedComponents::FComponent& Component : UVComponents.Components)
603   Обновляет NumIslands операцией += с (int32)(!Component.Indices.IsEmpty() && UVOverlay.IsSetTriangle(Component.Indices[0]))
605 Возвращает NumIslands
```

<a id="sym-648110"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVIslands::__anon3008c5252a02::__anon3008c5252b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 593 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVIslands::__anon3008c5252a02::__anon3008c5252b02(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [&UVOverlay]
594 Возвращает UVOverlay.AreTrianglesConnected(Triangle0, Triangle1)
```

<a id="sym-648111"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 610 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleNormals(UDynamicMesh * TargetMesh)
```

AST · строки 610–615

```
612 Возвращает SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { return (Mesh.HasAttributes() && Mesh.Attributes()->PrimaryNormals() != nullptr); })
```

<a id="sym-648112"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleNormals::__anon3008c5252c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 612 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleNormals::__anon3008c5252c02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 612–614

```
612 Захват лямбды — [&]
613 Возвращает (Mesh.HasAttributes() && Mesh.Attributes()->PrimaryNormals() != nullptr)
```

<a id="sym-648113"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 618 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormals(UDynamicMesh * TargetMesh,int32 TriangleID,FVector & Normal1,FVector & Normal2,FVector & Normal3,bool & bTriHasValidNormals)
```

AST · строки 618–644

```
620 Записывает в bTriHasValidNormals значение SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { if (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID)) { return false; } if (Mesh.HasAttributes()) { if (const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals()) { if ( Normals->IsSetTriangle(TriangleID) ) { FVector3f A,B,C; Normals->GetTriElements(TriangleID, A,B,C); Normal1 = (FVector)A; Normal2 = (FVector)B; Normal3 = (FVector)C; return true; } } } return false; })
643 Возвращает TargetMesh
```

<a id="sym-648114"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormals::__anon3008c5252d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 621 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormals::__anon3008c5252d02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 621–642

```
620 Захват лямбды — [&]
622 Если (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID))
624   Возвращает false
626 Если (Mesh.HasAttributes())
628   Если (const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals())
630     Если ( Normals->IsSetTriangle(TriangleID) )
632       Объявляет — FVector3f A,B,C;
633       Вызывает Normals->GetTriElements(TriangleID, A,B,C)
634       Записывает в Normal1 значение (FVector)A
635       Записывает в Normal2 значение (FVector)B
636       Записывает в Normal3 значение (FVector)C
637       Возвращает true
641 Возвращает false
```

<a id="sym-648115"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormal

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 647 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormal(UDynamicMesh * TargetMesh,int32 TriangleID,FVector BarycentricCoords,bool & bTriHasValidNormals,FVector & InterpolatedNormal)
```

AST · строки 647–672

```
649 Записывает в bTriHasValidNormals значение false
650 Записывает в InterpolatedNormal значение SimpleMeshQuery<FVector>(TargetMesh, FVector::UnitZ(), [&](const FDynamicMesh3& Mesh) { if (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID)) { return FVector::UnitZ(); } if (Mesh.HasAttributes()) { if (const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals()) { if ( Normals->IsSetTriangle(TriangleID) ) { bTriHasValidNormals = true; FVector3f A,B,C; Normals->GetTriElements(TriangleID, A,B,C); return BarycentricCoords.X*(FVector)A + BarycentricCoords.Y*(FVector)B + BarycentricCoords.Z*(FVector)C; } } } return FVector::UnitZ(); })
671 Возвращает TargetMesh
```

<a id="sym-648116"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormal::__anon3008c5252e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 651 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormal::__anon3008c5252e02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 651–670

```
650 Захват лямбды — [&]
652 Если (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID))
654   Возвращает FVector::UnitZ()
656 Если (Mesh.HasAttributes())
658   Если (const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals())
660     Если ( Normals->IsSetTriangle(TriangleID) )
662       Записывает в bTriHasValidNormals значение true
663       Объявляет — FVector3f A,B,C;
664       Вызывает Normals->GetTriElements(TriangleID, A,B,C)
665       Возвращает BarycentricCoords.X*(FVector)A + BarycentricCoords.Y*(FVector)B + BarycentricCoords.Z*(FVector)C
669 Возвращает FVector::UnitZ()
```

<a id="sym-648117"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormalTangents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 675 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormalTangents(UDynamicMesh * TargetMesh,int32 TriangleID,bool & bTriHasValidElements,FGeometryScriptTriangle & NormalsTri,FGeometryScriptTriangle & TangentsTri,FGeometryScriptTriangle & BiTangentsTri)
```

AST · строки 675–704

```
678 Записывает в bTriHasValidElements значение SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { if (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID)) { return false; } if (Mesh.HasAttributes() && Mesh.Attributes()->HasTangentSpace() ) { const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals(); const FDynamicMeshNormalOverlay* Tangents = Mesh.Attributes()->PrimaryTangents(); const FDynamicMeshNormalOverlay* BiTangents = Mesh.Attributes()->PrimaryBiTangents(); if ( Normals->IsSetTriangle(TriangleID) && Tangents->IsSetTriangle(TriangleID) && BiTangents->IsSetTriangle(TriangleID) ) { FVector3f A,B,C; Normals->GetTriElements(TriangleID, A,B,C); NormalsTri.Vector0 = (FVector)A; NormalsTri.Vector1 = (FVector)B; NormalsTri.Vector2 = (FVector)C; Tangents->GetTriElements(TriangleID, A,B,C); TangentsTri.Vector0 = (FVector)A; TangentsTri.Vector1 = (FVector)B; TangentsTri.Vector2 = (FVector)C; BiTangents->GetTriElements(TriangleID, A,B,C); BiTangentsTri.Vector0 = (FVector)A; BiTangentsTri.Vector1 = (FVector)B; BiTangentsTri.Vector2 = (FVector)C; return true; } } return false; })
703 Возвращает TargetMesh
```

<a id="sym-648118"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormalTangents::__anon3008c5252f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 679 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormalTangents::__anon3008c5252f02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 679–702

```
678 Захват лямбды — [&]
680 Если (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID))
682   Возвращает false
684 Если (Mesh.HasAttributes() && Mesh.Attributes()->HasTangentSpace() )
686   Объявляет — const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals();
687   Объявляет — const FDynamicMeshNormalOverlay* Tangents = Mesh.Attributes()->PrimaryTangents();
688   Объявляет — const FDynamicMeshNormalOverlay* BiTangents = Mesh.Attributes()->PrimaryBiTangents();
689   Если ( Normals->IsSetTriangle(TriangleID) && Tangents->IsSetTriangle(TriangleID) && BiTangents->IsSetTriangle(TriangleID) )
691     Объявляет — FVector3f A,B,C;
692     Вызывает Normals->GetTriElements(TriangleID, A,B,C)
693     Записывает в NormalsTri.Vector0 значение (FVector)A
693     Записывает в NormalsTri.Vector1 значение (FVector)B
693     Записывает в NormalsTri.Vector2 значение (FVector)C
694     Вызывает Tangents->GetTriElements(TriangleID, A,B,C)
695     Записывает в TangentsTri.Vector0 значение (FVector)A
695     Записывает в TangentsTri.Vector1 значение (FVector)B
695     Записывает в TangentsTri.Vector2 значение (FVector)C
696     Вызывает BiTangents->GetTriElements(TriangleID, A,B,C)
697     Записывает в BiTangentsTri.Vector0 значение (FVector)A
697     Записывает в BiTangentsTri.Vector1 значение (FVector)B
697     Записывает в BiTangentsTri.Vector2 значение (FVector)C
698     Возвращает true
701 Возвращает false
```

<a id="sym-648119"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormalTangents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 707 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormalTangents(UDynamicMesh * TargetMesh,int32 TriangleID,FVector BarycentricCoords,bool & bTriHasValidElements,FVector & InterpolatedNormal,FVector & InterpolatedTangent,FVector & InterpolatedBiTangent)
```

AST · строки 707–736

```
710 Записывает в bTriHasValidElements значение SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { if (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID)) { return false; } if (Mesh.HasAttributes() && Mesh.Attributes()->HasTangentSpace() ) { const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals(); const FDynamicMeshNormalOverlay* Tangents = Mesh.Attributes()->PrimaryTangents(); const FDynamicMeshNormalOverlay* BiTangents = Mesh.Attributes()->PrimaryBiTangents(); if ( Normals->IsSetTriangle(TriangleID) && Tangents->IsSetTriangle(TriangleID) && BiTangents->IsSetTriangle(TriangleID) ) { FVector3f A,B,C; Normals->GetTriElements(TriangleID, A,B,C); InterpolatedNormal = BarycentricCoords.X*(FVector)A + BarycentricCoords.Y*(FVector)B + BarycentricCoords.Z*(FVector)C; Tangents->GetTriElements(TriangleID, A,B,C); InterpolatedTangent = BarycentricCoords.X*(FVector)A + BarycentricCoords.Y*(FVector)B + BarycentricCoords.Z*(FVector)C; BiTangents->GetTriElements(TriangleID, A,B,C); InterpolatedBiTangent = BarycentricCoords.X*(FVector)A + BarycentricCoords.Y*(FVector)B + BarycentricCoords.Z*(FVector)C; return true; } } return false; })
735 Возвращает TargetMesh
```

<a id="sym-648120"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormalTangents::__anon3008c5253002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 711 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormalTangents::__anon3008c5253002(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 711–734

```
710 Захват лямбды — [&]
712 Если (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID))
714   Возвращает false
716 Если (Mesh.HasAttributes() && Mesh.Attributes()->HasTangentSpace() )
718   Объявляет — const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals();
719   Объявляет — const FDynamicMeshNormalOverlay* Tangents = Mesh.Attributes()->PrimaryTangents();
720   Объявляет — const FDynamicMeshNormalOverlay* BiTangents = Mesh.Attributes()->PrimaryBiTangents();
721   Если ( Normals->IsSetTriangle(TriangleID) && Tangents->IsSetTriangle(TriangleID) && BiTangents->IsSetTriangle(TriangleID) )
723     Объявляет — FVector3f A,B,C;
724     Вызывает Normals->GetTriElements(TriangleID, A,B,C)
725     Записывает в InterpolatedNormal значение BarycentricCoords.X*(FVector)A + BarycentricCoords.Y*(FVector)B + BarycentricCoords.Z*(FVector)C
726     Вызывает Tangents->GetTriElements(TriangleID, A,B,C)
727     Записывает в InterpolatedTangent значение BarycentricCoords.X*(FVector)A + BarycentricCoords.Y*(FVector)B + BarycentricCoords.Z*(FVector)C
728     Вызывает BiTangents->GetTriElements(TriangleID, A,B,C)
729     Записывает в InterpolatedBiTangent значение BarycentricCoords.X*(FVector)A + BarycentricCoords.Y*(FVector)B + BarycentricCoords.Z*(FVector)C
730     Возвращает true
733 Возвращает false
```

<a id="sym-648121"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 740 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexColors(UDynamicMesh * TargetMesh)
```

AST · строки 740–745

```
742 Возвращает SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { return (Mesh.HasAttributes() && Mesh.Attributes()->PrimaryColors() != nullptr); })
```

<a id="sym-648122"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexColors::__anon3008c5253102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 742 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexColors::__anon3008c5253102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 742–744

```
742 Захват лямбды — [&]
743 Возвращает (Mesh.HasAttributes() && Mesh.Attributes()->PrimaryColors() != nullptr)
```

<a id="sym-648123"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleVertexColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 748 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleVertexColors(UDynamicMesh * TargetMesh,int32 TriangleID,FLinearColor & Color1,FLinearColor & Color2,FLinearColor & Color3,bool & bHaveValidVertexColors)
```

AST · строки 748–774

```
750 Записывает в bHaveValidVertexColors значение SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { if (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID)) { return false; } if (Mesh.HasAttributes()) { if (const FDynamicMeshColorOverlay* Colors = Mesh.Attributes()->PrimaryColors()) { if ( Colors->IsSetTriangle(TriangleID) ) { FVector4f A,B,C; Colors->GetTriElements(TriangleID, A,B,C); Color1 = (FLinearColor)A; Color2 = (FLinearColor)B; Color3 = (FLinearColor)C; return true; } } } return false; })
773 Возвращает TargetMesh
```

<a id="sym-648124"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleVertexColors::__anon3008c5253202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 751 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleVertexColors::__anon3008c5253202(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 751–772

```
750 Захват лямбды — [&]
752 Если (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID))
754   Возвращает false
756 Если (Mesh.HasAttributes())
758   Если (const FDynamicMeshColorOverlay* Colors = Mesh.Attributes()->PrimaryColors())
760     Если ( Colors->IsSetTriangle(TriangleID) )
762       Объявляет — FVector4f A,B,C;
763       Вызывает Colors->GetTriElements(TriangleID, A,B,C)
764       Записывает в Color1 значение (FLinearColor)A
765       Записывает в Color2 значение (FLinearColor)B
766       Записывает в Color3 значение (FLinearColor)C
767       Возвращает true
771 Возвращает false
```

<a id="sym-648125"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleVertexColor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 777 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleVertexColor(UDynamicMesh * TargetMesh,int32 TriangleID,FVector BarycentricCoords,FLinearColor DefaultColor,bool & bHaveValidVertexColors,FLinearColor & InterpolatedColor)
```

AST · строки 777–803

```
779 Записывает в bHaveValidVertexColors значение false
780 Записывает в InterpolatedColor значение SimpleMeshQuery<FLinearColor>(TargetMesh, DefaultColor, [&](const FDynamicMesh3& Mesh) { if (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID)) { return DefaultColor; } if (Mesh.HasAttributes()) { if (const FDynamicMeshColorOverlay* Colors = Mesh.Attributes()->PrimaryColors()) { if ( Colors->IsSetTriangle(TriangleID) ) { FVector4f A,B,C; Colors->GetTriElements(TriangleID, A,B,C); FVector4f Interpolated = BarycentricCoords.X*A + BarycentricCoords.Y*B + BarycentricCoords.Z*C; bHaveValidVertexColors = true; return (FLinearColor)Interpolated; } } } return DefaultColor; })
802 Возвращает TargetMesh
```

<a id="sym-648126"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleVertexColor::__anon3008c5253302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 781 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleVertexColor::__anon3008c5253302(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 781–801

```
780 Захват лямбды — [&]
782 Если (!UE::MeshQueryFunctionLocals::ValidateMeshTriangleID(Mesh, TriangleID))
784   Возвращает DefaultColor
786 Если (Mesh.HasAttributes())
788   Если (const FDynamicMeshColorOverlay* Colors = Mesh.Attributes()->PrimaryColors())
790     Если ( Colors->IsSetTriangle(TriangleID) )
792       Объявляет — FVector4f A,B,C;
793       Вызывает Colors->GetTriElements(TriangleID, A,B,C)
794       Объявляет — FVector4f Interpolated = BarycentricCoords.X*A + BarycentricCoords.Y*B + BarycentricCoords.Z*C;
795       Записывает в bHaveValidVertexColors значение true
796       Возвращает (FLinearColor)Interpolated
800 Возвращает DefaultColor
```

<a id="sym-648127"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasMaterialIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 806 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasMaterialIDs(UDynamicMesh * TargetMesh)
```

AST · строки 806–811

```
808 Возвращает SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { return (Mesh.HasAttributes() && Mesh.Attributes()->HasMaterialID() && Mesh.Attributes()->GetMaterialID() != nullptr); })
```

<a id="sym-648128"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasMaterialIDs::__anon3008c5253402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 808 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetHasMaterialIDs::__anon3008c5253402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 808–810

```
808 Захват лямбды — [&]
809 Возвращает (Mesh.HasAttributes() && Mesh.Attributes()->HasMaterialID() && Mesh.Attributes()->GetMaterialID() != nullptr)
```

<a id="sym-648129"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasPolygroups

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 813 · function

```
bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasPolygroups(UDynamicMesh * TargetMesh)
```

AST · строки 813–818

```
815 Возвращает SimpleMeshQuery<bool>(TargetMesh, false, [&](const FDynamicMesh3& Mesh) { return Mesh.HasTriangleGroups(); })
```

<a id="sym-648130"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasPolygroups::__anon3008c5253502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 815 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetHasPolygroups::__anon3008c5253502(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 815–817

```
815 Захват лямбды — [&]
816 Возвращает Mesh.HasTriangleGroups()
```

<a id="sym-648131"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumExtendedPolygroupLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 820 · function

```
int UGeometryScriptLibrary_MeshQueryFunctions::GetNumExtendedPolygroupLayers(UDynamicMesh * TargetMesh)
```

AST · строки 820–825

```
822 Возвращает SimpleMeshQuery<int>(TargetMesh, 0, [&](const FDynamicMesh3& Mesh) { return Mesh.HasAttributes() ? Mesh.Attributes()->NumPolygroupLayers() : 0; })
```

<a id="sym-648132"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumExtendedPolygroupLayers::__anon3008c5253602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 822 · function

```
UGeometryScriptLibrary_MeshQueryFunctions::GetNumExtendedPolygroupLayers::__anon3008c5253602(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 822–824

```
822 Захват лямбды — [&]
823 Возвращает Mesh.HasAttributes() ? Mesh.Attributes()->NumPolygroupLayers() : 0
```

<a id="sym-648133"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetWeightMapHandle

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 827 · function

```
FGeometryScriptWeightMapHandle UGeometryScriptLibrary_MeshQueryFunctions::GetWeightMapHandle(UDynamicMesh * TargetMesh,FName Name,EGeometryScriptSearchOutcomePins & FoundWeights)
```

AST · строки 827–852

```
829 Объявляет — FGeometryScriptWeightMapHandle Handle;
830 Записывает в Handle.WeightMapAttributeLayerIndex значение SimpleMeshQuery<int32>(TargetMesh, (int32)-1, [&Name](const FDynamicMesh3& Mesh) -> int32 { if (Mesh.HasAttributes()) { for (int32 LayerIndex = 0; LayerIndex < Mesh.Attributes()->NumWeightLayers(); ++LayerIndex) { if (Mesh.Attributes()->GetWeightLayer(LayerIndex)->GetName() == Name) { return LayerIndex; } } } UE::Geometry::MakeScriptWarning(EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("InvalidWeightMapName", "Weight Map Layer with name \"{0}\" not found on TargetMesh"), FText::FromName(Name))); return -1; })
849 Записывает в FoundWeights значение Handle.IsValid() ? EGeometryScriptSearchOutcomePins::Found : EGeometryScriptSearchOutcomePins::NotFound
851 Возвращает Handle
```

<a id="sym-648134"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetWeightMapHandle::__anon3008c5253702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshQueryFunctions.cpp, строка 831 · function

```
int32 UGeometryScriptLibrary_MeshQueryFunctions::GetWeightMapHandle::__anon3008c5253702(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 831–847

```
830 Захват лямбды — [&Name]
832 Если (Mesh.HasAttributes())
834   Цикл — for (int32 LayerIndex = 0; LayerIndex < Mesh.Attributes()->NumWeightLayers(); ++LayerIndex)
836     Если (Mesh.Attributes()->GetWeightLayer(LayerIndex)->GetName() == Name)
838       Возвращает LayerIndex
843 Вызывает UE::Geometry::MakeScriptWarning(EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("InvalidWeightMapName", "Weight Map Layer with name \"{0}\" not found on TargetMesh"), FText::FromName(Name)))
846 Возвращает -1
```

<a id="sym-648135"></a>

## GeometryScriptRemeshLocals::MakeEdgeRefineFlagsFromConstraintType

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRemeshFunctions.cpp, строка 24 · function

```
EEdgeRefineFlags GeometryScriptRemeshLocals::MakeEdgeRefineFlagsFromConstraintType(EGeometryScriptRemeshEdgeConstraintType ConstraintType)
```

AST · строки 24–34

```
26 Выбор ветви — switch (ConstraintType)
28   Ветка EGeometryScriptRemeshEdgeConstraintType::Fixed
28     Возвращает EEdgeRefineFlags::FullyConstrained
29   Ветка EGeometryScriptRemeshEdgeConstraintType::Refine
29     Возвращает EEdgeRefineFlags::SplitsOnly
30   Ветка EGeometryScriptRemeshEdgeConstraintType::Free
30     Возвращает EEdgeRefineFlags::NoFlip
31   Ветка EGeometryScriptRemeshEdgeConstraintType::Ignore
31     Возвращает EEdgeRefineFlags::NoConstraint
33 Возвращает EEdgeRefineFlags::NoFlip
```

<a id="sym-648136"></a>

## GeometryScriptRemeshLocals::CreateRemeshOp

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRemeshFunctions.cpp, строка 37 · function

```
void GeometryScriptRemeshLocals::CreateRemeshOp(TSharedPtr<FDynamicMesh3> SourceMesh,const FGeometryScriptRemeshOptions & RemeshOptions,const OptionsT & Options,FRemeshMeshOp & RemeshOp)
```

AST · строки 37–110

```
42 Объявляет — TSharedPtr<FDynamicMeshAABBTree3> SourceSpatial;
43 Если (RemeshOptions.bReprojectToInputMesh)
45   Записывает в SourceSpatial значение MakeShared<FDynamicMeshAABBTree3>(SourceMesh.Get(), true)
48 Записывает в RemeshOp.OriginalMesh значение SourceMesh
49 Записывает в RemeshOp.OriginalMeshSpatial значение SourceSpatial
51 Записывает в RemeshOp.bDiscardAttributes значение RemeshOptions.bDiscardAttributes
53 Записывает в RemeshOp.RemeshType значение (RemeshOptions.bUseFullRemeshPasses) ? ERemeshType::FullPass : ERemeshType::Standard
55 Записывает в RemeshOp.RemeshIterations значение RemeshOptions.RemeshIterations
56 Записывает в RemeshOp.MaxRemeshIterations значение RemeshOptions.RemeshIterations
57 Записывает в RemeshOp.ExtraProjectionIterations значение 0
58 Записывает в RemeshOp.TriangleCountHint значение 0
61 Записывает в RemeshOp.SmoothingStrength значение FMath::Clamp(RemeshOptions.SmoothingRate, 0.0f, 1.0f)
62 Выбор ветви — switch (RemeshOptions.SmoothingType)
64   Ветка EGeometryScriptRemeshSmoothingType::Mixed
65     Записывает в RemeshOp.SmoothingType значение ERemeshSmoothingType::MeanValue
66     Выходит из ближайшего цикла или switch — break;
67   Ветка EGeometryScriptRemeshSmoothingType::UVPreserving
68     Записывает в RemeshOp.SmoothingType значение ERemeshSmoothingType::Cotangent
69     Выходит из ближайшего цикла или switch — break;
70   Ветка EGeometryScriptRemeshSmoothingType::Uniform
71   Ветка default
72     Записывает в RemeshOp.SmoothingType значение ERemeshSmoothingType::Uniform
73     Выходит из ближайшего цикла или switch — break;
76 Если (Options.TargetType == EGeometryScriptUniformRemeshTargetType::TriangleCount)
78   Записывает в RemeshOp.TargetEdgeLength значение FRemeshMeshOp::CalculateTargetEdgeLength(SourceMesh.Get(), Options.TargetTriangleCount)
80 Иначе
82   Записывает в RemeshOp.TargetEdgeLength значение Options.TargetEdgeLength
86 Записывает в RemeshOp.bPreserveSharpEdges значение (RemeshOp.bDiscardAttributes == false)
87 Записывает в RemeshOp.bFlips значение RemeshOptions.bAllowFlips
88 Записывает в RemeshOp.bSplits значение RemeshOptions.bAllowSplits
89 Записывает в RemeshOp.bCollapses значение RemeshOptions.bAllowCollapses
90 Записывает в RemeshOp.bPreventNormalFlips значение RemeshOptions.bPreventNormalFlips
91 Записывает в RemeshOp.bPreventTinyTriangles значение RemeshOptions.bPreventTinyTriangles
93 Записывает в RemeshOp.MeshBoundaryConstraint значение MakeEdgeRefineFlagsFromConstraintType(RemeshOptions.MeshBoundaryConstraint)
94 Записывает в RemeshOp.GroupBoundaryConstraint значение MakeEdgeRefineFlagsFromConstraintType(RemeshOptions.GroupBoundaryConstraint)
95 Записывает в RemeshOp.MaterialBoundaryConstraint значение MakeEdgeRefineFlagsFromConstraintType(RemeshOptions.MaterialBoundaryConstraint)
97 Записывает в RemeshOp.bReproject значение RemeshOptions.bReprojectToInputMesh
98 Записывает в RemeshOp.ProjectionTarget значение nullptr
99 Записывает в RemeshOp.ProjectionTargetSpatial значение nullptr
102 Записывает в RemeshOp.bReprojectConstraints значение false
103 Записывает в RemeshOp.BoundaryCornerAngleThreshold значение 45.0
106 Записывает в RemeshOp.TargetMeshLocalToWorld значение FTransformSRT3d::Identity()
107 Записывает в RemeshOp.ToolMeshLocalToWorld значение FTransformSRT3d::Identity()
108 Записывает в RemeshOp.bUseWorldSpace значение false
109 Записывает в RemeshOp.bParallel значение true
```

<a id="sym-648137"></a>

## UGeometryScriptLibrary_RemeshingFunctions::ApplyUniformRemesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRemeshFunctions.cpp, строка 114 · function

```
UDynamicMesh * UGeometryScriptLibrary_RemeshingFunctions::ApplyUniformRemesh(UDynamicMesh * TargetMesh,FGeometryScriptRemeshOptions RemeshOptions,FGeometryScriptUniformRemeshOptions UniformOptions,UGeometryScriptDebug * Debug)
```

AST · строки 114–164

```
120 Если (TargetMesh == nullptr)
122   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyUniformRemesh_InvalidInput", "ApplyUniformRemesh: TargetMesh is Null"))
123   Возвращает TargetMesh
126 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { TSharedPtr<FDynamicMesh3> SourceMesh = MakeShared<FDynamicMesh3>(MoveTemp(EditMesh)); FRemeshMeshOp RemeshOp; GeometryScriptRemeshLocals::CreateRemeshOp(SourceMesh, RemeshOptions, UniformOptions, RemeshOp); RemeshOp.CalculateResult(nullptr); if (RemeshOp.GetResultInfo().Result == EGeometryResultType::Success) { TUniquePtr<FDynamicMesh3> ResultMesh = RemeshOp.ExtractResult(); EditMesh = MoveTemp(*ResultMesh); } else { EditMesh = MoveTemp(*SourceMesh); UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyUniformRemesh_ComputeError", "ApplyUniformRemesh: Error computing result, returning input mesh")); } // compact the input mesh if enabled if (RemeshOptions.bAutoCompact) { EditMesh.CompactInPlace(); } // if we discarded attributes, re-enable the standard attributes, and initialize with per-vertex normals if (RemeshOptions.bDiscardAttributes) { EditMesh.EnableTriangleGroups(); EditMesh.EnableAttributes(); FMeshNormals::InitializeOverlayToPerVertexNormals(EditMesh.Attributes()->PrimaryNormals(), false); EditMesh.Attributes()->EnableMaterialID(); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
163 Возвращает TargetMesh
```

<a id="sym-648138"></a>

## UGeometryScriptLibrary_RemeshingFunctions::ApplyUniformRemesh::__anonfbef7f330102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRemeshFunctions.cpp, строка 127 · function

```
UGeometryScriptLibrary_RemeshingFunctions::ApplyUniformRemesh::__anonfbef7f330102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 127–161

```
126 Захват лямбды — [&]
128 Объявляет — TSharedPtr<FDynamicMesh3> SourceMesh = MakeShared<FDynamicMesh3>(MoveTemp(EditMesh));
130 Объявляет — FRemeshMeshOp RemeshOp;
131 Вызывает GeometryScriptRemeshLocals::CreateRemeshOp(SourceMesh, RemeshOptions, UniformOptions, RemeshOp)
133 Вызывает RemeshOp.CalculateResult(nullptr)
134 Если (RemeshOp.GetResultInfo().Result == EGeometryResultType::Success)
136   Объявляет — TUniquePtr<FDynamicMesh3> ResultMesh = RemeshOp.ExtractResult();
137   Записывает в EditMesh значение MoveTemp(*ResultMesh)
139 Иначе
141   Записывает в EditMesh значение MoveTemp(*SourceMesh)
142   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyUniformRemesh_ComputeError", "ApplyUniformRemesh: Error computing result, returning input mesh"))
146 Если (RemeshOptions.bAutoCompact)
148   Вызывает EditMesh.CompactInPlace()
152 Если (RemeshOptions.bDiscardAttributes)
154   Вызывает EditMesh.EnableTriangleGroups()
155   Вызывает EditMesh.EnableAttributes()
156   Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(EditMesh.Attributes()->PrimaryNormals(), false)
157   Вызывает EditMesh.Attributes()->EnableMaterialID()
```

<a id="sym-648139"></a>

## UGeometryScriptLibrary_RemeshingFunctions::ApplyAdaptiveRemesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRemeshFunctions.cpp, строка 167 · function

```
UDynamicMesh * UGeometryScriptLibrary_RemeshingFunctions::ApplyAdaptiveRemesh(UDynamicMesh * TargetMesh,FGeometryScriptRemeshOptions RemeshOptions,FGeometryScriptAdaptiveRemeshOptions AdaptiveOptions,FGeometryScriptWeightMapHandle WeightMapHandle,UGeometryScriptDebug * Debug)
```

AST · строки 167–246

```
174 Если (TargetMesh == nullptr)
176   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyAdaptiveRemesh_InvalidInput", "ApplyAdaptiveRemesh: TargetMesh is Null"))
177   Возвращает TargetMesh
180 Если (!WeightMapHandle.IsValid() || WeightMapHandle.WeightMapAttributeLayerIndex >= TargetMesh->GetMeshRef().Attributes()->NumWeightLayers())
182   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyAdaptiveRemesh_InvalidWeightMap", "ApplyAdaptiveRemesh: WeightMapHandle is not valid"))
183   Возвращает TargetMesh
186 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { TSharedPtr<FDynamicMesh3> SourceMesh = MakeShared<FDynamicMesh3>(MoveTemp(EditMesh)); FRemeshMeshOp RemeshOp; GeometryScriptRemeshLocals::CreateRemeshOp(SourceMesh, RemeshOptions, AdaptiveOptions, RemeshOp); if (SourceMesh->HasAttributes()) { const int32 WeightMapAttributeLayerIndex = WeightMapHandle.WeightMapAttributeLayerIndex; RemeshOp.bNeedsWeightMaps = true; RemeshOp.CustomEdgeLengthScaleF = [WeightMapAttributeLayerIndex, RelativeDensity = AdaptiveOptions.RelativeDensity](const FDynamicMesh3& Mesh, int VertexA, int VertexB) -> double { const FDynamicMeshWeightAttribute* const AttributeLayer = Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex); float WeightValueA; AttributeLayer->GetValue(VertexA, &WeightValueA); WeightValueA = FMath::Clamp(WeightValueA, 0.0f, 1.0f); float WeightValueB; AttributeLayer->GetValue(VertexB, &WeightValueB); WeightValueB = FMath::Clamp(WeightValueB, 0.0f, 1.0f); const double AvgWeight = 0.5 * (WeightValueA + WeightValueB); return FMath::Pow(0.5, -RelativeDensity * AvgWeight); }; } RemeshOp.CalculateResult(nullptr); if (RemeshOp.GetResultInfo().Result == EGeometryResultType::Success) { TUniquePtr<FDynamicMesh3> ResultMesh = RemeshOp.ExtractResult(); EditMesh = MoveTemp(*ResultMesh); } else { EditMesh = MoveTemp(*SourceMesh); UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyAdaptiveRemesh_ComputeError", "ApplyAdaptiveRemesh: Error computing result, returning input mesh")); } // compact the input mesh if enabled if (RemeshOptions.bAutoCompact) { EditMesh.CompactInPlace(); } // if we discarded attributes, re-enable the standard attributes, and initialize with per-vertex normals if (RemeshOptions.bDiscardAttributes) { EditMesh.EnableTriangleGroups(); EditMesh.EnableAttributes(); FMeshNormals::InitializeOverlayToPerVertexNormals(EditMesh.Attributes()->PrimaryNormals(), false); EditMesh.Attributes()->EnableMaterialID(); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
245 Возвращает TargetMesh
```

<a id="sym-648140"></a>

## UGeometryScriptLibrary_RemeshingFunctions::ApplyAdaptiveRemesh::__anonfbef7f330202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRemeshFunctions.cpp, строка 187 · function

```
UGeometryScriptLibrary_RemeshingFunctions::ApplyAdaptiveRemesh::__anonfbef7f330202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 187–243

```
186 Захват лямбды — [&]
188 Объявляет — TSharedPtr<FDynamicMesh3> SourceMesh = MakeShared<FDynamicMesh3>(MoveTemp(EditMesh));
190 Объявляет — FRemeshMeshOp RemeshOp;
191 Вызывает GeometryScriptRemeshLocals::CreateRemeshOp(SourceMesh, RemeshOptions, AdaptiveOptions, RemeshOp)
193 Если (SourceMesh->HasAttributes())
195   Объявляет — const int32 WeightMapAttributeLayerIndex = WeightMapHandle.WeightMapAttributeLayerIndex;
196   Записывает в RemeshOp.bNeedsWeightMaps значение true
198   Записывает в RemeshOp.CustomEdgeLengthScaleF значение [WeightMapAttributeLayerIndex, RelativeDensity = AdaptiveOptions.RelativeDensity](const FDynamicMesh3& Mesh, int VertexA, int VertexB) -> double { const FDynamicMeshWeightAttribute* const AttributeLayer = Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex); float WeightValueA; AttributeLayer->GetValue(VertexA, &WeightValueA); WeightValueA = FMath::Clamp(WeightValueA, 0.0f, 1.0f); float WeightValueB; AttributeLayer->GetValue(VertexB, &WeightValueB); WeightValueB = FMath::Clamp(WeightValueB, 0.0f, 1.0f); const double AvgWeight = 0.5 * (WeightValueA + WeightValueB); return FMath::Pow(0.5, -RelativeDensity * AvgWeight); }
216 Вызывает RemeshOp.CalculateResult(nullptr)
217 Если (RemeshOp.GetResultInfo().Result == EGeometryResultType::Success)
219   Объявляет — TUniquePtr<FDynamicMesh3> ResultMesh = RemeshOp.ExtractResult();
220   Записывает в EditMesh значение MoveTemp(*ResultMesh)
222 Иначе
224   Записывает в EditMesh значение MoveTemp(*SourceMesh)
225   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyAdaptiveRemesh_ComputeError", "ApplyAdaptiveRemesh: Error computing result, returning input mesh"))
229 Если (RemeshOptions.bAutoCompact)
231   Вызывает EditMesh.CompactInPlace()
235 Если (RemeshOptions.bDiscardAttributes)
237   Вызывает EditMesh.EnableTriangleGroups()
238   Вызывает EditMesh.EnableAttributes()
239   Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(EditMesh.Attributes()->PrimaryNormals(), false)
240   Вызывает EditMesh.Attributes()->EnableMaterialID()
```

<a id="sym-648141"></a>

## UGeometryScriptLibrary_RemeshingFunctions::ApplyAdaptiveRemesh::__anonfbef7f330202::__anonfbef7f330302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRemeshFunctions.cpp, строка 199 · function

```
double UGeometryScriptLibrary_RemeshingFunctions::ApplyAdaptiveRemesh::__anonfbef7f330202::__anonfbef7f330302(const FDynamicMesh3& Mesh, int VertexA, int VertexB)
```

Лямбда AST · строки 199–213

```
198 Захват лямбды — [WeightMapAttributeLayerIndex, RelativeDensity = AdaptiveOptions.RelativeDensity]
200 Объявляет — const FDynamicMeshWeightAttribute* const AttributeLayer = Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex);
202 Объявляет — float WeightValueA;
203 Вызывает AttributeLayer->GetValue(VertexA, &WeightValueA)
204 Записывает в WeightValueA значение FMath::Clamp(WeightValueA, 0.0f, 1.0f)
206 Объявляет — float WeightValueB;
207 Вызывает AttributeLayer->GetValue(VertexB, &WeightValueB)
208 Записывает в WeightValueB значение FMath::Clamp(WeightValueB, 0.0f, 1.0f)
210 Объявляет — const double AvgWeight = 0.5 * (WeightValueA + WeightValueB);
212 Возвращает FMath::Pow(0.5, -RelativeDensity * AvgWeight)
```

<a id="sym-648142"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::CompactMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 32 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::CompactMesh(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug)
```

AST · строки 32–49

```
36 Если (TargetMesh == nullptr)
38   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CompactMesh_InvalidInput", "CompactMesh: TargetMesh is Null"))
39   Возвращает TargetMesh
42 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh.CompactInPlace(); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
48 Возвращает TargetMesh
```

<a id="sym-648143"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::CompactMesh::__anon736084720102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 43 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::CompactMesh::__anon736084720102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — [&]
44 Вызывает EditMesh.CompactInPlace()
```

<a id="sym-648144"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RemoveUnusedVertices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 51 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::RemoveUnusedVertices(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug)
```

AST · строки 51–67

```
55 Если (TargetMesh == nullptr)
57   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RemoveUnusedVertices_InvalidInput", "RemoveUnusedVertices: TargetMesh is Null"))
58   Возвращает TargetMesh
61 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh.RemoveUnusedVertices(); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
66 Возвращает TargetMesh
```

<a id="sym-648145"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RemoveUnusedVertices::__anon736084720202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 62 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::RemoveUnusedVertices::__anon736084720202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [&]
63 Вызывает EditMesh.RemoveUnusedVertices()
```

<a id="sym-648146"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SnapMeshOpenBoundaries

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 72 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::SnapMeshOpenBoundaries(UDynamicMesh * TargetMesh,FGeometryScriptSnapBoundariesOptions SnapOptions,UGeometryScriptDebug * Debug)
```

AST · строки 72–98

```
77 Если (TargetMesh == nullptr)
79   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SnapMeshOpenBoundaries_InvalidInput", "SnapMeshOpenBoundaries: TargetMesh is Null"))
80   Возвращает TargetMesh
83 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FMeshSnapOpenBoundaries Snapper(&EditMesh); Snapper.DistanceTolerance = 2 * SnapOptions.Tolerance; Snapper.MaxIterations = SnapOptions.MaxIterations; Snapper.bSnapToEdges = SnapOptions.bSnapToEdges; bool bResolveOK = Snapper.Apply(); if (!bResolveOK) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("SnapMeshOpenBoundaries_Error", "SnapMeshOpenBoundaries: SnapMeshOpenBoundaries Operation returned error flag")); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
97 Возвращает TargetMesh
```

<a id="sym-648147"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SnapMeshOpenBoundaries::__anon736084720302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 84 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::SnapMeshOpenBoundaries::__anon736084720302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 84–95

```
83 Захват лямбды — [&]
85 Объявляет — FMeshSnapOpenBoundaries Snapper(&EditMesh);
86 Записывает в Snapper.DistanceTolerance значение 2 * SnapOptions.Tolerance
87 Записывает в Snapper.MaxIterations значение SnapOptions.MaxIterations
88 Записывает в Snapper.bSnapToEdges значение SnapOptions.bSnapToEdges
89 Объявляет — bool bResolveOK = Snapper.Apply();
90 Если (!bResolveOK)
92   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("SnapMeshOpenBoundaries_Error", "SnapMeshOpenBoundaries: SnapMeshOpenBoundaries Operation returned error flag"))
```

<a id="sym-648148"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::ResolveMeshTJunctions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 100 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::ResolveMeshTJunctions(UDynamicMesh * TargetMesh,FGeometryScriptResolveTJunctionOptions ResolveOptions,UGeometryScriptDebug * Debug)
```

AST · строки 100–124

```
105 Если (TargetMesh == nullptr)
107   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ResolveMeshTJunctions_InvalidInput", "ResolveMeshTJunctions: TargetMesh is Null"))
108   Возвращает TargetMesh
111 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FMeshResolveTJunctions Resolver(&EditMesh); Resolver.DistanceTolerance = 2 * ResolveOptions.Tolerance; bool bResolveOK = Resolver.Apply(); if (!bResolveOK) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ResolveMeshTJunctions_Error", "ResolveMeshTJunctions: ResolveTJunctions Operation returned error flag")); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
123 Возвращает TargetMesh
```

<a id="sym-648149"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::ResolveMeshTJunctions::__anon736084720402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 112 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::ResolveMeshTJunctions::__anon736084720402(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 112–121

```
111 Захват лямбды — [&]
113 Объявляет — FMeshResolveTJunctions Resolver(&EditMesh);
114 Записывает в Resolver.DistanceTolerance значение 2 * ResolveOptions.Tolerance
115 Объявляет — bool bResolveOK = Resolver.Apply();
116 Если (!bResolveOK)
118   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ResolveMeshTJunctions_Error", "ResolveMeshTJunctions: ResolveTJunctions Operation returned error flag"))
```

<a id="sym-648150"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::WeldMeshEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 128 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::WeldMeshEdges(UDynamicMesh * TargetMesh,FGeometryScriptWeldEdgesOptions WeldOptions,UGeometryScriptDebug * Debug)
```

AST · строки 128–153

```
133 Если (TargetMesh == nullptr)
135   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("WeldMeshEdges_InvalidInput", "WeldMeshEdges: TargetMesh is Null"))
136   Возвращает TargetMesh
139 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FMergeCoincidentMeshEdges Welder(&EditMesh); Welder.MergeVertexTolerance = WeldOptions.Tolerance; Welder.OnlyUniquePairs = WeldOptions.bOnlyUniquePairs; bool bOK = Welder.Apply(); if (!bOK) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("WeldMeshEdges_Error", "WeldMeshEdges: Weld Operation returned error flag")); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
152 Возвращает TargetMesh
```

<a id="sym-648151"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::WeldMeshEdges::__anon736084720502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 140 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::WeldMeshEdges::__anon736084720502(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 140–150

```
139 Захват лямбды — [&]
141 Объявляет — FMergeCoincidentMeshEdges Welder(&EditMesh);
142 Записывает в Welder.MergeVertexTolerance значение WeldOptions.Tolerance
143 Записывает в Welder.OnlyUniquePairs значение WeldOptions.bOnlyUniquePairs
144 Объявляет — bool bOK = Welder.Apply();
145 Если (!bOK)
147   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("WeldMeshEdges_Error", "WeldMeshEdges: Weld Operation returned error flag"))
```

<a id="sym-648152"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::FillAllMeshHoles

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 157 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::FillAllMeshHoles(UDynamicMesh * TargetMesh,FGeometryScriptFillHolesOptions FillOptions,int32 & NumFilledHoles,int32 & NumFailedHoleFills,UGeometryScriptDebug * Debug)
```

AST · строки 157–208

```
164 Если (TargetMesh == nullptr)
166   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("FillAllMeshHoles_InvalidInput", "FillAllMeshHoles: TargetMesh is Null"))
167   Возвращает TargetMesh
170 Объявляет — TSharedPtr<FDynamicMesh3> MeshCopy = MakeShared<FDynamicMesh3>();
171 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& EditMesh) { MeshCopy->Copy(EditMesh); })
173 Объявляет — FMeshBoundaryLoops Loops(MeshCopy.Get(), true);
175 Объявляет — FHoleFillOp HoleFiller;
176 Записывает в HoleFiller.OriginalMesh значение MeshCopy
177 Записывает в HoleFiller.Loops значение MoveTemp(Loops.Loops)
179 Выбор ветви — switch (FillOptions.FillMethod)
181   Ветка EGeometryScriptFillHolesMethod::Automatic
183   Ветка EGeometryScriptFillHolesMethod::MinimalFill
184     Записывает в HoleFiller.FillType значение EHoleFillOpFillType::Minimal
185     Выходит из ближайшего цикла или switch — break;
186   Ветка EGeometryScriptFillHolesMethod::PolygonTriangulation
187     Записывает в HoleFiller.FillType значение EHoleFillOpFillType::PolygonEarClipping
188     Выходит из ближайшего цикла или switch — break;
189   Ветка EGeometryScriptFillHolesMethod::TriangleFan
190     Записывает в HoleFiller.FillType значение EHoleFillOpFillType::TriangleFan
191     Выходит из ближайшего цикла или switch — break;
192   Ветка EGeometryScriptFillHolesMethod::PlanarProjection
193     Записывает в HoleFiller.FillType значение EHoleFillOpFillType::Planar
194     Выходит из ближайшего цикла или switch — break;
196 Записывает в HoleFiller.FillOptions.bRemoveIsolatedTriangles значение FillOptions.bDeleteIsolatedTriangles
197 Записывает в HoleFiller.FillOptions.bQuickFillSmallHoles значение true
199 Вызывает HoleFiller.CalculateResult(nullptr)
201 Записывает в NumFailedHoleFills значение HoleFiller.NumFailedLoops
202 Записывает в NumFilledHoles значение HoleFiller.Loops.Num() - NumFailedHoleFills
204 Объявляет — TUniquePtr<FDynamicMesh3> NewResultMesh = HoleFiller.ExtractResult();
205 Объявляет — FDynamicMesh3* NewResultMeshPtr = NewResultMesh.Release();
206 Вызывает TargetMesh->SetMesh(MoveTemp(*NewResultMeshPtr))
207 Возвращает TargetMesh
```

<a id="sym-648153"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::FillAllMeshHoles::__anon736084720602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 171 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::FillAllMeshHoles::__anon736084720602(const FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [&]
171 Вызывает MeshCopy->Copy(EditMesh)
```

<a id="sym-648154"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RemoveSmallComponents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 213 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::RemoveSmallComponents(UDynamicMesh * TargetMesh,FGeometryScriptRemoveSmallComponentOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 213–232

```
218 Если (TargetMesh == nullptr)
220   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RemoveSmallComponents_InvalidInput", "RemoveSmallComponents: TargetMesh is Null"))
221   Возвращает TargetMesh
224 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FDynamicMeshEditor Editor(&EditMesh); Editor.RemoveSmallComponents(Options.MinVolume, Options.MinArea, Options.MinTriangleCount); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
231 Возвращает TargetMesh
```

<a id="sym-648155"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RemoveSmallComponents::__anon736084720702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 225 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::RemoveSmallComponents::__anon736084720702(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 225–229

```
224 Захват лямбды — [&]
226 Объявляет — FDynamicMeshEditor Editor(&EditMesh);
227 Вызывает Editor.RemoveSmallComponents(Options.MinVolume, Options.MinArea, Options.MinTriangleCount)
```

<a id="sym-648156"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RemoveHiddenTriangles

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 236 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::RemoveHiddenTriangles(UDynamicMesh * TargetMesh,FGeometryScriptRemoveHiddenTrianglesOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 236–303

```
241 Если (TargetMesh == nullptr)
243   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RemoveHiddenTriangles_InvalidInput", "RemoveHiddenTriangles: TargetMesh is Null"))
244   Возвращает TargetMesh
247 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { TRemoveOccludedTriangles<FDynamicMesh3> Jacket(&EditMesh); Jacket.InsideMode = static_cast<UE::Geometry::EOcclusionCalculationMode>(Options.Method); //Jacket.TriangleSamplingMethod = UE::Geometry::EOcclusionTriangleSampling::Centroids Jacket.TriangleSamplingMethod = UE::Geometry::EOcclusionTriangleSampling::VerticesAndCentroids; Jacket.WindingIsoValue = Options.WindingIsoValue; Jacket.NormalOffset = Options.NormalOffset; Jacket.AddRandomRays = Options.RaysPerSample; Jacket.AddTriangleSamples = Options.SamplesPerTriangle; TArray<FTransformSRT3d> NoTransforms; NoTransforms.Add(FTransformSRT3d::Identity()); // set up AABBTree and FWNTree lists FDynamicMeshAABBTree3 Spatial(&EditMesh); TArray<FDynamicMeshAABBTree3*> OccluderTrees; OccluderTrees.Add(&Spatial); TFastWindingTree<FDynamicMesh3> FastWinding(&Spatial, false); TArray<TFastWindingTree<FDynamicMesh3>*> OccluderWindings; if (Options.Method == EGeometryScriptRemoveHiddenTrianglesMethod::FastWindingNumber) { FastWinding.Build(); } OccluderWindings.Add(&FastWinding); Jacket.Select(NoTransforms, OccluderTrees, OccluderWindings, NoTransforms); if (Options.ShrinkSelection > 0) { FMeshFaceSelection Selection(&EditMesh); Selection.Select(Jacket.RemovedT); Selection.ContractBorderByOneRingNeighbours(Options.ShrinkSelection); Jacket.RemovedT = Selection.AsArray(); } if (Jacket.RemovedT.Num() > 0) { Jacket.RemoveSelected(); if (EditMesh.TriangleCount() == 0) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("RemoveHiddenTriangles_EmptyMesh", "RemoveHiddenTriangles: Operation resulted in an empty mesh")); } if (Options.bCompactResult) { EditMesh.CompactInPlace(); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
302 Возвращает TargetMesh
```

<a id="sym-648157"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RemoveHiddenTriangles::__anon736084720802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 248 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::RemoveHiddenTriangles::__anon736084720802(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 248–300

```
247 Захват лямбды — [&]
249 Объявляет — TRemoveOccludedTriangles<FDynamicMesh3> Jacket(&EditMesh);
251 Записывает в Jacket.InsideMode значение static_cast<UE::Geometry::EOcclusionCalculationMode>(Options.Method)
253 Записывает в Jacket.TriangleSamplingMethod значение UE::Geometry::EOcclusionTriangleSampling::VerticesAndCentroids
254 Записывает в Jacket.WindingIsoValue значение Options.WindingIsoValue
255 Записывает в Jacket.NormalOffset значение Options.NormalOffset
256 Записывает в Jacket.AddRandomRays значение Options.RaysPerSample
257 Записывает в Jacket.AddTriangleSamples значение Options.SamplesPerTriangle
259 Объявляет — TArray<FTransformSRT3d> NoTransforms;
260 Вызывает NoTransforms.Add(FTransformSRT3d::Identity())
263 Объявляет — FDynamicMeshAABBTree3 Spatial(&EditMesh);
264 Объявляет — TArray<FDynamicMeshAABBTree3*> OccluderTrees;
265 Вызывает OccluderTrees.Add(&Spatial)
267 Объявляет — TFastWindingTree<FDynamicMesh3> FastWinding(&Spatial, false);
268 Объявляет — TArray<TFastWindingTree<FDynamicMesh3>*> OccluderWindings;
269 Если (Options.Method == EGeometryScriptRemoveHiddenTrianglesMethod::FastWindingNumber)
271   Вызывает FastWinding.Build()
273 Вызывает OccluderWindings.Add(&FastWinding)
275 Вызывает Jacket.Select(NoTransforms, OccluderTrees, OccluderWindings, NoTransforms)
277 Если (Options.ShrinkSelection > 0)
279   Объявляет — FMeshFaceSelection Selection(&EditMesh);
280   Вызывает Selection.Select(Jacket.RemovedT)
281   Вызывает Selection.ContractBorderByOneRingNeighbours(Options.ShrinkSelection)
282   Записывает в Jacket.RemovedT значение Selection.AsArray()
285 Если (Jacket.RemovedT.Num() > 0)
287   Вызывает Jacket.RemoveSelected()
289   Если (EditMesh.TriangleCount() == 0)
291     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("RemoveHiddenTriangles_EmptyMesh", "RemoveHiddenTriangles: Operation resulted in an empty mesh"))
294   Если (Options.bCompactResult)
296     Вызывает EditMesh.CompactInPlace()
```

<a id="sym-648158"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 306 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside(UDynamicMesh * TargetMesh,FGeometryScriptSelectHiddenTrianglesFromOutsideOptions Options,FGeometryScriptMeshSelection IgnoreSelection,FGeometryScriptMeshSelection TransparentSelection,FGeometryScriptMeshSelection & ResultSelection,UGeometryScriptDebug * Debug)
```

AST · строки 306–384

```
314 Если (TargetMesh == nullptr)
316   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SelectHiddenTrianglesFromOutside_InvalidInput", "SelectHiddenTrianglesFromOutside: TargetMesh is Null"))
317   Возвращает TargetMesh
320 Вызывает TargetMesh->ProcessMesh([&Options, &IgnoreSelection, &TransparentSelection, &ResultSelection](const FDynamicMesh3& Mesh) { FExteriorVisibilitySampling SamplingParameters; SamplingParameters.bDoubleSided = Options.bDoubleSided; SamplingParameters.NumSearchDirections = Options.NumSearchDirections; SamplingParameters.SamplingDensity = Options.SampleSpacing; const bool bPerPolyGroup = Options.bPerPolyGroup; TSet<int32> TransparentTriangles, IgnoreTriangles; TransparentSelection.ProcessByTriangleID(Mesh, [&TransparentTriangles](int32 TriangleID) { TransparentTriangles.Add(TriangleID); }); IgnoreSelection.ProcessByTriangleID(Mesh, [&IgnoreTriangles](int32 TriangleID) { IgnoreTriangles.Add(TriangleID); }); auto IsTriTransparent = [&TransparentTriangles](int32 TID) { return TransparentTriangles.Contains(TID); }; TArray<bool> SkipTris; if (!IgnoreTriangles.IsEmpty()) { SkipTris.SetNumZeroed(Mesh.MaxTriangleID()); for (int32 IgnoreTID : IgnoreTriangles) { SkipTris[IgnoreTID] = true; } } TArray<bool> ResultTriOccluded; if (!Options.RestrictToViewDirections.IsEmpty()) { TArray<FVector3d> NormalizedRestrictDirections = Options.RestrictToViewDirections; for (FVector3d& V : NormalizedRestrictDirections) { V = Normalized(V); } TArray<FVector3d> FullTestDirections = FExteriorVisibilitySampling::GetRestrictedViewDirections(NormalizedRestrictDirections, Options.ViewDirectionAngleRange, Options.NumSearchDirections); FExteriorVisibilitySampling::ComputePerTriangleOcclusionFromDirections(Mesh, IsTriTransparent, ResultTriOccluded, bPerPolyGroup, NormalizedRestrictDirections, FullTestDirections, false, SamplingParameters, SkipTris); } else { FExteriorVisibilitySampling::ComputePerTriangleOcclusion(Mesh, IsTriTransparent, ResultTriOccluded, bPerPolyGroup, SamplingParameters, SkipTris); } // transfer boolean array to a geometry script selection result FGeometrySelection NewSelection; for (int32 TID = 0; TID < ResultTriOccluded.Num(); ++TID) { if (ResultTriOccluded[TID]) { NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TID).Encoded()); } } ResultSelection.SetSelection(MoveTemp(NewSelection)); } )
383 Возвращает TargetMesh
```

<a id="sym-648159"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside::__anon736084720902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 321 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside::__anon736084720902(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 321–380

```
320 Захват лямбды — [&Options, &IgnoreSelection, &TransparentSelection, &ResultSelection]
322 Объявляет — FExteriorVisibilitySampling SamplingParameters;
323 Записывает в SamplingParameters.bDoubleSided значение Options.bDoubleSided
324 Записывает в SamplingParameters.NumSearchDirections значение Options.NumSearchDirections
325 Записывает в SamplingParameters.SamplingDensity значение Options.SampleSpacing
326 Объявляет — const bool bPerPolyGroup = Options.bPerPolyGroup;
328 Объявляет — TSet<int32> TransparentTriangles, IgnoreTriangles;
329 Вызывает TransparentSelection.ProcessByTriangleID(Mesh, [&TransparentTriangles](int32 TriangleID) { TransparentTriangles.Add(TriangleID); })
333 Вызывает IgnoreSelection.ProcessByTriangleID(Mesh, [&IgnoreTriangles](int32 TriangleID) { IgnoreTriangles.Add(TriangleID); })
337 Объявляет — auto IsTriTransparent = [&TransparentTriangles](int32 TID) { return TransparentTriangles.Contains(TID); };
341 Объявляет — TArray<bool> SkipTris;
342 Если (!IgnoreTriangles.IsEmpty())
344   Вызывает SkipTris.SetNumZeroed(Mesh.MaxTriangleID())
345   Перебор — for (int32 IgnoreTID : IgnoreTriangles)
347     Записывает в SkipTris[IgnoreTID] значение true
351 Объявляет — TArray<bool> ResultTriOccluded;
353 Если (!Options.RestrictToViewDirections.IsEmpty())
355   Объявляет — TArray<FVector3d> NormalizedRestrictDirections = Options.RestrictToViewDirections;
356   Перебор — for (FVector3d& V : NormalizedRestrictDirections)
358     Записывает в V значение Normalized(V)
361   Объявляет — TArray<FVector3d> FullTestDirections = FExteriorVisibilitySampling::GetRestrictedViewDirections(NormalizedRestrictDirections, Options.ViewDirectionAngleRange, Options.NumSearchDirections);
362   Вызывает FExteriorVisibilitySampling::ComputePerTriangleOcclusionFromDirections(Mesh, IsTriTransparent, ResultTriOccluded, bPerPolyGroup, NormalizedRestrictDirections, FullTestDirections, false, SamplingParameters, SkipTris)
364 Иначе
366   Вызывает FExteriorVisibilitySampling::ComputePerTriangleOcclusion(Mesh, IsTriTransparent, ResultTriOccluded, bPerPolyGroup, SamplingParameters, SkipTris)
371 Объявляет — FGeometrySelection NewSelection;
372 Цикл — for (int32 TID = 0; TID < ResultTriOccluded.Num(); ++TID)
374   Если (ResultTriOccluded[TID])
376     Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TID).Encoded())
379 Вызывает ResultSelection.SetSelection(MoveTemp(NewSelection))
```

<a id="sym-648160"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside::__anon736084720902::__anon736084720a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 330 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside::__anon736084720902::__anon736084720a02(int32 TriangleID)
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [&TransparentTriangles]
331 Вызывает TransparentTriangles.Add(TriangleID)
```

<a id="sym-648161"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside::__anon736084720902::__anon736084720b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 334 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside::__anon736084720902::__anon736084720b02(int32 TriangleID)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [&IgnoreTriangles]
335 Вызывает IgnoreTriangles.Add(TriangleID)
```

<a id="sym-648162"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside::__anon736084720902::__anon736084720c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 338 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside::__anon736084720902::__anon736084720c02(int32 TID)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [&TransparentTriangles]
339 Возвращает TransparentTriangles.Contains(TID)
```

<a id="sym-648163"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SplitMeshBowties

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 388 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::SplitMeshBowties(UDynamicMesh * TargetMesh,bool bMeshBowties,bool bAttributeBowties,UGeometryScriptDebug * Debug)
```

AST · строки 388–420

```
394 Если (TargetMesh == nullptr)
396   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SplitMeshBowties_InvalidInput", "SplitMeshBowties: TargetMesh is Null"))
397   Возвращает TargetMesh
400 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (bMeshBowties) { FDynamicMeshEditor Editor(&EditMesh); FDynamicMeshEditResult EditResult; Editor.SplitBowties(EditResult); } if (bAttributeBowties) { if (EditMesh.HasAttributes()) { EditMesh.Attributes()->SplitAllBowties(true); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
419 Возвращает TargetMesh
```

<a id="sym-648164"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SplitMeshBowties::__anon736084720d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 401 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::SplitMeshBowties::__anon736084720d02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 401–417

```
400 Захват лямбды — [&]
402 Если (bMeshBowties)
404   Объявляет — FDynamicMeshEditor Editor(&EditMesh);
405   Объявляет — FDynamicMeshEditResult EditResult;
406   Вызывает Editor.SplitBowties(EditResult)
409 Если (bAttributeBowties)
411   Если (EditMesh.HasAttributes())
413     Вызывает EditMesh.Attributes()->SplitAllBowties(true)
```

<a id="sym-648165"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RepairMeshDegenerateGeometry

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 424 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::RepairMeshDegenerateGeometry(UDynamicMesh * TargetMesh,FGeometryScriptDegenerateTriangleOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 424–517

```
429 Если (TargetMesh == nullptr)
431   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RepairMeshDegenerateGeometry_InvalidInput", "RepairMeshDegenerateGeometry: TargetMesh is Null"))
432   Возвращает TargetMesh
435 Объявляет — bool bModified = false;
437 Объявляет — auto DeleteByAreaPass = [&bModified, &Options](FDynamicMesh3& EditMesh) { TArray<int32> ToDelete; for (int32 tid : EditMesh.TriangleIndicesItr()) { if (EditMesh.GetTriArea(tid) < Options.MinTriangleArea) { ToDelete.Add(tid); } } FDynamicMeshEditor Editor(&EditMesh); Editor.RemoveTriangles(ToDelete, true); bModified = true; };
452 Объявляет — auto DeleteByEdgePass = [&bModified, &Options](FDynamicMesh3& EditMesh) { TArray<int32> ToDelete; for (int32 eid : EditMesh.EdgeIndicesItr()) { FDynamicMesh3::FEdge Edge = EditMesh.GetEdge(eid); if ( Distance(EditMesh.GetVertex(Edge.Vert.A), EditMesh.GetVertex(Edge.Vert.B)) < Options.MinEdgeLength ) { ToDelete.AddUnique(Edge.Tri.A); if (Edge.Tri.B != IndexConstants::InvalidID) { ToDelete.AddUnique(Edge.Tri.B); } } } FDynamicMeshEditor Editor(&EditMesh); Editor.RemoveTriangles(ToDelete, true); bModified = true; };
473 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { bool bTryRepair = (Options.Mode != EGeometryScriptRepairMeshMode::DeleteOnly); bool bDoDelete = (Options.Mode != EGeometryScriptRepairMeshMode::RepairOrSkip); if (bTryRepair) { FQEMSimplification Simplifier(&EditMesh); Simplifier.ProjectionMode = FQEMSimplification::ETargetProjectionMode::NoProjection; Simplifier.DEBUG_CHECK_LEVEL = 0; Simplifier.bRetainQuadricMemory = false; if (EditMesh.HasAttributes()) { Simplifier.bAllowSeamCollapse = true; Simplifier.SetEdgeFlipTolerance(1.e-5); EditMesh.Attributes()->SplitAllBowties(); // eliminate any bowties that might have formed on attribute seams. } FMeshConstraints Constraints; FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams(Constraints, EditMesh, EEdgeRefineFlags::NoFlip, EEdgeRefineFlags::NoConstraint, EEdgeRefineFlags::NoConstraint, false, false, true); Simplifier.SetExternalConstraints(MoveTemp(Constraints)); Simplifier.SimplifyToEdgeLength(Options.MinEdgeLength); //TODO: this would not resolve sliver triangles that have all long-edges... //TODO: could we do explicit collapse passes here? we would need to still respect constraints... bModified = true; } if (bDoDelete) { DeleteByAreaPass(EditMesh); DeleteByEdgePass(EditMesh); } if (bModified && Options.bCompactOnCompletion) { EditMesh.CompactInPlace(); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
516 Возвращает TargetMesh
```

<a id="sym-648166"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RepairMeshDegenerateGeometry::__anon736084720e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 438 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::RepairMeshDegenerateGeometry::__anon736084720e02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 438–450

```
437 Захват лямбды — [&bModified, &Options]
439 Объявляет — TArray<int32> ToDelete;
440 Перебор — for (int32 tid : EditMesh.TriangleIndicesItr())
442   Если (EditMesh.GetTriArea(tid) < Options.MinTriangleArea)
444     Вызывает ToDelete.Add(tid)
447 Объявляет — FDynamicMeshEditor Editor(&EditMesh);
448 Вызывает Editor.RemoveTriangles(ToDelete, true)
449 Записывает в bModified значение true
```

<a id="sym-648167"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RepairMeshDegenerateGeometry::__anon736084720f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 453 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::RepairMeshDegenerateGeometry::__anon736084720f02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 453–470

```
452 Захват лямбды — [&bModified, &Options]
454 Объявляет — TArray<int32> ToDelete;
455 Перебор — for (int32 eid : EditMesh.EdgeIndicesItr())
457   Объявляет — FDynamicMesh3::FEdge Edge = EditMesh.GetEdge(eid);
458   Если ( Distance(EditMesh.GetVertex(Edge.Vert.A), EditMesh.GetVertex(Edge.Vert.B)) < Options.MinEdgeLength )
460     Вызывает ToDelete.AddUnique(Edge.Tri.A)
461     Если (Edge.Tri.B != IndexConstants::InvalidID)
463       Вызывает ToDelete.AddUnique(Edge.Tri.B)
467 Объявляет — FDynamicMeshEditor Editor(&EditMesh);
468 Вызывает Editor.RemoveTriangles(ToDelete, true)
469 Записывает в bModified значение true
```

<a id="sym-648168"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RepairMeshDegenerateGeometry::__anon736084721002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshRepairFunctions.cpp, строка 474 · function

```
UGeometryScriptLibrary_MeshRepairFunctions::RepairMeshDegenerateGeometry::__anon736084721002(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 474–514

```
473 Захват лямбды — [&]
475 Объявляет — bool bTryRepair = (Options.Mode != EGeometryScriptRepairMeshMode::DeleteOnly);
476 Объявляет — bool bDoDelete = (Options.Mode != EGeometryScriptRepairMeshMode::RepairOrSkip);
478 Если (bTryRepair)
480   Объявляет — FQEMSimplification Simplifier(&EditMesh);
481   Записывает в Simplifier.ProjectionMode значение FQEMSimplification::ETargetProjectionMode::NoProjection
482   Записывает в Simplifier.DEBUG_CHECK_LEVEL значение 0
483   Записывает в Simplifier.bRetainQuadricMemory значение false
484   Если (EditMesh.HasAttributes())
486     Записывает в Simplifier.bAllowSeamCollapse значение true
487     Вызывает Simplifier.SetEdgeFlipTolerance(1.e-5)
488     Вызывает EditMesh.Attributes()->SplitAllBowties()
490   Объявляет — FMeshConstraints Constraints;
491   Вызывает FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams(Constraints, EditMesh, EEdgeRefineFlags::NoFlip, EEdgeRefineFlags::NoConstraint, EEdgeRefineFlags::NoConstraint, false, false, true)
494   Вызывает Simplifier.SetExternalConstraints(MoveTemp(Constraints))
495   Вызывает Simplifier.SimplifyToEdgeLength(Options.MinEdgeLength)
500   Записывает в bModified значение true
503 Если (bDoDelete)
505   Вызывает DeleteByAreaPass(EditMesh)
506   Вызывает DeleteByEdgePass(EditMesh)
509 Если (bModified && Options.bCompactOnCompletion)
511   Вызывает EditMesh.CompactInPlace()
```

<a id="sym-648169"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeUniformRandomPointSampling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 20 · function

```
const UDynamicMesh * UGeometryScriptLibrary_MeshSamplingFunctions::ComputeUniformRandomPointSampling(const UDynamicMesh * TargetMesh,int32 NumSamples,TArray<FTransform> & Samples,FGeometryScriptIndexList & TriangleIDs,int RandomSeed,UGeometryScriptDebug * Debug)
```

AST · строки 20–65

```
28 Если (TargetMesh == nullptr)
30   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ComputeUniformRandomPointSampling_InvalidInput", "ComputeUniformRandomPointSampling: TargetMesh is Null"))
31   Возвращает TargetMesh
34 Вызывает TargetMesh->ProcessMesh([Debug, NumSamples, RandomSeed, &Samples, &TriangleIDs](const FDynamicMesh3& ReadMesh) { if (ReadMesh.TriangleCount() == 0) { return; } FMeshUniformSurfaceSampling MeshUniformSampling(ReadMesh); if (!MeshUniformSampling.IsValid()) { // cannot sample mesh (e.g., if there are no triangles) UE::Geometry::AppendWarning(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ComputeUniformRandomPointSampling_EmptyMesh", "ComputeUniformRandomPointSampling: TargetMesh does not have triangles to sample.")); return; } FRandomStream RandomStream(RandomSeed); FTriangle3d Tri; TriangleIDs.Reset(EGeometryScriptIndexType::Triangle); TArray<int>& IndexList = *TriangleIDs.List; for (int32 SampleIdx = 0; SampleIdx < NumSamples; ++SampleIdx) { int32 TID = MeshUniformSampling.DrawTriangleIDSample(RandomStream.GetFraction(), RandomStream.GetFraction()); if (!ensure(ReadMesh.IsTriangle(TID))) // guard against sampling invalid IDs (should never happen) { continue; } ReadMesh.GetTriVertices(TID, Tri.V[0], Tri.V[1], Tri.V[2]); Samples.Add(FFrame3d(VectorUtil::UniformSampleTrianglePoint<double>(RandomStream.GetFraction(), RandomStream.GetFraction(), Tri.V[0], Tri.V[1], Tri.V[2]), Tri.Normal()).ToFTransform()); IndexList.Add(TID); } })
64 Возвращает TargetMesh
```

<a id="sym-648170"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeUniformRandomPointSampling::__anon3c70a66a0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 35 · function

```
UGeometryScriptLibrary_MeshSamplingFunctions::ComputeUniformRandomPointSampling::__anon3c70a66a0102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 35–62

```
34 Захват лямбды — [Debug, NumSamples, RandomSeed, &Samples, &TriangleIDs]
36 Если (ReadMesh.TriangleCount() == 0)
38   Завершает вызов без значения
40 Объявляет — FMeshUniformSurfaceSampling MeshUniformSampling(ReadMesh);
41 Если (!MeshUniformSampling.IsValid())
44   Вызывает UE::Geometry::AppendWarning(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ComputeUniformRandomPointSampling_EmptyMesh", "ComputeUniformRandomPointSampling: TargetMesh does not have triangles to sample."))
45   Завершает вызов без значения
47 Объявляет — FRandomStream RandomStream(RandomSeed);
48 Объявляет — FTriangle3d Tri;
49 Вызывает TriangleIDs.Reset(EGeometryScriptIndexType::Triangle)
50 Объявляет — TArray<int>& IndexList = *TriangleIDs.List;
51 Цикл — for (int32 SampleIdx = 0; SampleIdx < NumSamples; ++SampleIdx)
53   Объявляет — int32 TID = MeshUniformSampling.DrawTriangleIDSample(RandomStream.GetFraction(), RandomStream.GetFraction());
54   Если (!ensure(ReadMesh.IsTriangle(TID)))
56     Переходит к следующей итерации — continue;
58   Вызывает ReadMesh.GetTriVertices(TID, Tri.V[0], Tri.V[1], Tri.V[2])
59   Вызывает Samples.Add(FFrame3d(VectorUtil::UniformSampleTrianglePoint<double>(RandomStream.GetFraction(), RandomStream.GetFraction(), Tri.V[0], Tri.V[1], Tri.V[2]), Tri.Normal()).ToFTransform())
60   Вызывает IndexList.Add(TID)
```

<a id="sym-648171"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputePointSampling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 67 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSamplingFunctions::ComputePointSampling(UDynamicMesh * TargetMesh,FGeometryScriptMeshPointSamplingOptions Options,TArray<FTransform> & Samples,FGeometryScriptIndexList & TriangleIDs,UGeometryScriptDebug * Debug)
```

AST · строки 67–106

```
74 Если (TargetMesh == nullptr)
76   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ComputePointSampling", "ComputePointSampling: TargetMesh is Null"))
77   Возвращает TargetMesh
80 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GS_ComputePointSampling)
82 Объявляет — FMeshSurfacePointSampling Sampler;
83 Записывает в Sampler.SampleRadius значение Options.SamplingRadius
84 Записывает в Sampler.MaxSamples значение Options.MaxNumSamples
85 Записывает в Sampler.SubSampleDensity значение Options.SubSampleDensity
86 Записывает в Sampler.RandomSeed значение Options.RandomSeed
87 Записывает в Sampler.SamplingMethodVersion значение Options.SamplingMethodVersion
89 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { Sampler.ComputePoissonSampling(ReadMesh); })
94 Вызывает TriangleIDs.Reset(EGeometryScriptIndexType::Triangle)
95 Объявляет — TArray<int>& IndexList = *TriangleIDs.List;
96 Объявляет — int32 NumSamples = Sampler.Samples.Num();
97 Цикл — for ( int32 k = 0; k < NumSamples; ++k )
99   Объявляет — const FFrame3d& Frame = Sampler.Samples[k];
100   Вызывает Samples.Add( Frame.ToFTransform() )
102   Вызывает IndexList.Add( Sampler.TriangleIDs[k] )
105 Возвращает TargetMesh
```

<a id="sym-648172"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputePointSampling::__anon3c70a66a0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 90 · function

```
UGeometryScriptLibrary_MeshSamplingFunctions::ComputePointSampling::__anon3c70a66a0202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [&]
91 Вызывает Sampler.ComputePoissonSampling(ReadMesh)
```

<a id="sym-648173"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeNonUniformPointSampling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 109 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSamplingFunctions::ComputeNonUniformPointSampling(UDynamicMesh * TargetMesh,FGeometryScriptMeshPointSamplingOptions Options,FGeometryScriptNonUniformPointSamplingOptions NonUniformOptions,TArray<FTransform> & Samples,TArray<double> & SampleRadii,FGeometryScriptIndexList & TriangleIDs,UGeometryScriptDebug * Debug)
```

AST · строки 109–156

```
118 Если (TargetMesh == nullptr)
120   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ComputeNonUniformPointSampling", "ComputeNonUniformPointSampling: TargetMesh is Null"))
121   Возвращает TargetMesh
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GS_ComputeNonUniformPointSampling)
126 Объявляет — FMeshSurfacePointSampling Sampler;
127 Записывает в Sampler.SampleRadius значение Options.SamplingRadius
128 Записывает в Sampler.MaxSamples значение Options.MaxNumSamples
129 Записывает в Sampler.SubSampleDensity значение Options.SubSampleDensity
130 Записывает в Sampler.RandomSeed значение Options.RandomSeed
131 Записывает в Sampler.SamplingMethodVersion значение Options.SamplingMethodVersion
132 Если (NonUniformOptions.MaxSamplingRadius > Options.SamplingRadius)
134   Записывает в Sampler.MaxSampleRadius значение NonUniformOptions.MaxSamplingRadius
135   Записывает в Sampler.SizeDistribution значение (FMeshSurfacePointSampling::ESizeDistribution)(int)(NonUniformOptions.SizeDistribution)
136   Записывает в Sampler.SizeDistributionPower значение FMath::Clamp(NonUniformOptions.SizeDistributionPower, 1.0, 10.0)
139 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { Sampler.ComputePoissonSampling(ReadMesh); })
144 Вызывает TriangleIDs.Reset(EGeometryScriptIndexType::Triangle)
145 Объявляет — TArray<int>& IndexList = *TriangleIDs.List;
146 Объявляет — int32 NumSamples = Sampler.Samples.Num();
147 Цикл — for ( int32 k = 0; k < NumSamples; ++k )
149   Вызывает Samples.Add( Sampler.Samples[k].ToFTransform() )
150   Вызывает SampleRadii.Add( Sampler.Radii[k])
152   Вызывает IndexList.Add( Sampler.TriangleIDs[k] )
155 Возвращает TargetMesh
```

<a id="sym-648174"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeNonUniformPointSampling::__anon3c70a66a0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 140 · function

```
UGeometryScriptLibrary_MeshSamplingFunctions::ComputeNonUniformPointSampling::__anon3c70a66a0302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [&]
141 Вызывает Sampler.ComputePoissonSampling(ReadMesh)
```

<a id="sym-648175"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeVertexWeightedPointSampling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 162 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSamplingFunctions::ComputeVertexWeightedPointSampling(UDynamicMesh * TargetMesh,FGeometryScriptMeshPointSamplingOptions Options,FGeometryScriptNonUniformPointSamplingOptions NonUniformOptions,FGeometryScriptScalarList VertexWeights,TArray<FTransform> & Samples,TArray<double> & SampleRadii,FGeometryScriptIndexList & TriangleIDs,UGeometryScriptDebug * Debug)
```

AST · строки 162–219

```
172 Если (TargetMesh == nullptr)
174   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ComputeVertexWeightedPointSampling_InvalidInput", "ComputeVertexWeightedPointSampling: TargetMesh is Null"))
175   Возвращает TargetMesh
178 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GS_ComputeVertexWeightedPointSampling)
180 Объявляет — FMeshSurfacePointSampling Sampler;
181 Записывает в Sampler.SampleRadius значение Options.SamplingRadius
182 Записывает в Sampler.MaxSamples значение Options.MaxNumSamples
183 Записывает в Sampler.SubSampleDensity значение Options.SubSampleDensity
184 Записывает в Sampler.RandomSeed значение Options.RandomSeed
185 Записывает в Sampler.SamplingMethodVersion значение Options.SamplingMethodVersion
186 Объявляет — bool bIsNonUniform = false;
187 Если (NonUniformOptions.MaxSamplingRadius > Options.SamplingRadius)
189   Записывает в bIsNonUniform значение true
190   Записывает в Sampler.MaxSampleRadius значение NonUniformOptions.MaxSamplingRadius
191   Записывает в Sampler.SizeDistribution значение (FMeshSurfacePointSampling::ESizeDistribution)(int)(NonUniformOptions.SizeDistribution)
192   Записывает в Sampler.SizeDistributionPower значение FMath::Clamp(NonUniformOptions.SizeDistributionPower, 1.0, 10.0)
195 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if ( bIsNonUniform && VertexWeights.List.IsValid() && VertexWeights.List->Num() == ReadMesh.MaxVertexID() ) { Sampler.VertexWeights = *VertexWeights.List.Get(); Sampler.bUseVertexWeights = true; Sampler.InterpretWeightMode = (FMeshSurfacePointSampling::EInterpretWeightMode)(int)(NonUniformOptions.WeightMode); Sampler.bInvertWeights = NonUniformOptions.bInvertWeights; } Sampler.ComputePoissonSampling(ReadMesh); })
207 Вызывает TriangleIDs.Reset(EGeometryScriptIndexType::Triangle)
208 Объявляет — TArray<int>& IndexList = *TriangleIDs.List;
209 Объявляет — int32 NumSamples = Sampler.Samples.Num();
210 Цикл — for ( int32 k = 0; k < NumSamples; ++k )
212   Вызывает Samples.Add( Sampler.Samples[k].ToFTransform() )
213   Вызывает SampleRadii.Add( Sampler.Radii[k])
215   Вызывает IndexList.Add( Sampler.TriangleIDs[k] )
218 Возвращает TargetMesh
```

<a id="sym-648176"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeVertexWeightedPointSampling::__anon3c70a66a0402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 196 · function

```
UGeometryScriptLibrary_MeshSamplingFunctions::ComputeVertexWeightedPointSampling::__anon3c70a66a0402(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 196–205

```
195 Захват лямбды — [&]
197 Если ( bIsNonUniform && VertexWeights.List.IsValid() && VertexWeights.List->Num() == ReadMesh.MaxVertexID() )
199   Записывает в Sampler.VertexWeights значение *VertexWeights.List.Get()
200   Записывает в Sampler.bUseVertexWeights значение true
201   Записывает в Sampler.InterpretWeightMode значение (FMeshSurfacePointSampling::EInterpretWeightMode)(int)(NonUniformOptions.WeightMode)
202   Записывает в Sampler.bInvertWeights значение NonUniformOptions.bInvertWeights
204 Вызывает Sampler.ComputePoissonSampling(ReadMesh)
```

<a id="sym-648177"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCaptureCamerasForBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 223 · function

```
void UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCaptureCamerasForBox(TArray<FGeometryScriptRenderCaptureCamera> & Cameras,FBox Box,const FGeometryScriptRenderCaptureCamerasForBoxOptions & Options,UGeometryScriptDebug * Debug)
```

AST · строки 223–316

```
229 Объявляет — TArray<FVector> Directions;
231 Если (Options.bViewFromBoxFaces)
233   Вызывает Directions.Add( FVector3d::UnitX())
234   Вызывает Directions.Add(-FVector3d::UnitX())
235   Вызывает Directions.Add( FVector3d::UnitY())
236   Вызывает Directions.Add(-FVector3d::UnitY())
237   Вызывает Directions.Add( FVector3d::UnitZ())
238   Вызывает Directions.Add(-FVector3d::UnitZ())
241 Если (Options.bViewFromUpperCorners)
243   Вызывает Directions.Add(Normalized(FVector3d( 1, 1, -1)))
244   Вызывает Directions.Add(Normalized(FVector3d(-1, 1, -1)))
245   Вызывает Directions.Add(Normalized(FVector3d( 1, -1, -1)))
246   Вызывает Directions.Add(Normalized(FVector3d(-1, -1, -1)))
249 Если (Options.bViewFromLowerCorners)
251   Вызывает Directions.Add(Normalized(FVector3d( 1, 1, 1)))
252   Вызывает Directions.Add(Normalized(FVector3d(-1, 1, 1)))
253   Вызывает Directions.Add(Normalized(FVector3d( 1, -1, 1)))
254   Вызывает Directions.Add(Normalized(FVector3d(-1, -1, 1)))
257 Если (Options.bViewFromUpperEdges)
259   Вызывает Directions.Add(Normalized(FVector3d(-1, 0, -1)))
260   Вызывает Directions.Add(Normalized(FVector3d( 1, 0, -1)))
261   Вызывает Directions.Add(Normalized(FVector3d( 0, -1, -1)))
262   Вызывает Directions.Add(Normalized(FVector3d( 0, 1, -1)))
265 Если (Options.bViewFromLowerEdges)
267   Вызывает Directions.Add(Normalized(FVector3d(-1, 0, 1)))
268   Вызывает Directions.Add(Normalized(FVector3d( 1, 0, 1)))
269   Вызывает Directions.Add(Normalized(FVector3d( 0, -1, 1)))
270   Вызывает Directions.Add(Normalized(FVector3d( 0, 1, 1)))
273 Если (Options.bViewFromSideEdges)
275   Вызывает Directions.Add(Normalized(FVector3d( 1, 1, 0)))
276   Вызывает Directions.Add(Normalized(FVector3d(-1, 1, 0)))
277   Вызывает Directions.Add(Normalized(FVector3d( 1, -1, 0)))
278   Вызывает Directions.Add(Normalized(FVector3d(-1, -1, 0)))
281 Перебор — for (FVector Position : Options.ExtraViewFromPositions)
283   Если (Position.Normalize(TMathUtil<double>::ZeroTolerance))
285     Вызывает Directions.Add(-Position)
287   Иначе
289     Объявляет — const FText Message = FText::Format( LOCTEXT("ComputeRenderCaptureCamerasForBox", "ComputeRenderCaptureCamerasForBox: Unable to normalize view direction for position ({0}, {1}, {2})"), Position.X, Position.Y, Position.Z);
294     Вызывает UE::Geometry::AppendWarning(Debug, EGeometryScriptErrorType::InvalidInputs, Message)
298 Объявляет — FSphere Sphere = FBoxSphereBounds(Box).GetSphere();
300 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(Options.FieldOfViewDegrees) * .5f;
301 Объявляет — const float CameraToCenterDist = Sphere.W / FMath::Tan(HalfFOVRadians);
303 Перебор — for (FVector ViewDirection : Directions)
305   Вызывает ensure(IsNormalized(ViewDirection))
307   Объявляет — FGeometryScriptRenderCaptureCamera Camera;
308   Записывает в Camera.NearPlaneDist значение CameraToCenterDist - Sphere.W
309   Записывает в Camera.FieldOfViewDegrees значение Options.FieldOfViewDegrees
310   Записывает в Camera.Resolution значение FMath::Max(1, Options.Resolution)
311   Записывает в Camera.ViewDirection значение ViewDirection
312   Записывает в Camera.ViewPosition значение Box.GetCenter() - CameraToCenterDist * Camera.ViewDirection
314   Вызывает Cameras.Add(Camera)
```

<a id="sym-648178"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCapturePointSampling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 320 · function

```
void UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCapturePointSampling(TArray<FTransform> & Samples,const TArray<AActor * > & Actors,const TArray<FGeometryScriptRenderCaptureCamera> & Cameras,UGeometryScriptDebug * Debug)
```

AST · строки 320–383

```
326 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GS_ComputeRenderCapturePointSampling)
329 Объявляет — const TArray<AActor*> ValidActors = Actors.FilterByPredicate([](AActor* Actor) { return Actor != nullptr; });
330 Если (ValidActors.IsEmpty())
332   Завершает вызов без значения
336 Объявляет — TUniquePtr<FSceneCapturePhotoSet> SceneCapture = MakeUnique<FSceneCapturePhotoSet>();
338 Вызывает ForEachCaptureType([&SceneCapture](ERenderCaptureType CaptureType) { const bool bCaptureTypeEnabled = CaptureType == ERenderCaptureType::DeviceDepth || CaptureType == ERenderCaptureType::WorldNormal; SceneCapture->SetCaptureTypeEnabled(CaptureType, bCaptureTypeEnabled); FRenderCaptureConfig Config; Config.bAntiAliasing = false; SceneCapture->SetCaptureConfig(CaptureType, Config); })
350 Вызывает SceneCapture->SetCaptureSceneActors(ValidActors[0]->GetWorld(), ValidActors)
352 Объявляет — TArray<FSpatialPhotoParams> SpatialParams;
353 Перебор — for (const FGeometryScriptRenderCaptureCamera& Camera : Cameras)
356   Объявляет — FSpatialPhotoParams Params;
357   Записывает в Params.NearPlaneDist значение Camera.NearPlaneDist
358   Записывает в Params.HorzFOVDegrees значение Camera.FieldOfViewDegrees
359   Записывает в Params.Dimensions значение FImageDimensions(FMath::Max(1, Camera.Resolution), FMath::Max(1, Camera.Resolution))
360   Вызывает Params.Frame.AlignAxis(0, Camera.ViewDirection)
361   Вызывает Params.Frame.ConstrainedAlignAxis(2, FVector3d::UnitZ(), Params.Frame.X())
362   Записывает в Params.Frame.Origin значение Camera.ViewPosition
363   Вызывает SpatialParams.Add(Params)
365 Вызывает SceneCapture->SetSpatialPhotoParams(SpatialParams)
368 Вызывает SceneCapture->Compute()
372 Объявляет — FSceneCapturePhotoSet::FSceneSamples SceneSamples;
373 Объявляет — TArray<FFrame3f> WorldOrientedPoints;
374 Записывает в SceneSamples.WorldOrientedPoints значение &WorldOrientedPoints
375 Вызывает SceneCapture->GetSceneSamples(SceneSamples)
377 Вызывает Samples.SetNum(WorldOrientedPoints.Num())
378 Вызывает ParallelFor(WorldOrientedPoints.Num(), [&Samples, &WorldOrientedPoints](int32 Index) { Samples[Index] = WorldOrientedPoints[Index].ToFTransform(); })
```

<a id="sym-648179"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCapturePointSampling::__anon3c70a66a0502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 329 · function

```
UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCapturePointSampling::__anon3c70a66a0502(AActor* Actor)
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — []
329 Возвращает Actor != nullptr
```

<a id="sym-648180"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCapturePointSampling::__anon3c70a66a0602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 339 · function

```
UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCapturePointSampling::__anon3c70a66a0602(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 339–348

```
338 Захват лямбды — [&SceneCapture]
340 Объявляет — const bool bCaptureTypeEnabled = CaptureType == ERenderCaptureType::DeviceDepth || CaptureType == ERenderCaptureType::WorldNormal;
343 Вызывает SceneCapture->SetCaptureTypeEnabled(CaptureType, bCaptureTypeEnabled)
345 Объявляет — FRenderCaptureConfig Config;
346 Записывает в Config.bAntiAliasing значение false
347 Вызывает SceneCapture->SetCaptureConfig(CaptureType, Config)
```

<a id="sym-648181"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCapturePointSampling::__anon3c70a66a0702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSamplingFunctions.cpp, строка 379 · function

```
UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCapturePointSampling::__anon3c70a66a0702(int32 Index)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [&Samples, &WorldOrientedPoints]
380 Записывает в Samples[Index] значение WorldOrientedPoints[Index].ToFTransform()
```

<a id="sym-648182"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::EnableSculptLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 18 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::EnableSculptLayers(UDynamicMesh * TargetMesh,int32 NumLayers,UGeometryScriptDebug * Debug)
```

AST · строки 18–39

```
23 Если (TargetMesh == nullptr)
25   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("EnableSculptLayers_InvalidInput", "EnableSculptLayers: TargetMesh is Null"))
26   Возвращает TargetMesh
29 Вызывает TargetMesh->EditMesh([NumLayers](FDynamicMesh3& EditMesh) { if (!EditMesh.HasAttributes()) { EditMesh.EnableAttributes(); } EditMesh.Attributes()->EnableSculptLayers(NumLayers); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
38 Возвращает TargetMesh
```

<a id="sym-648183"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::EnableSculptLayers::__anon59c1fdfa0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 30 · function

```
UGeometryScriptLibrary_MeshSculptLayersFunctions::EnableSculptLayers::__anon59c1fdfa0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 30–36

```
29 Захват лямбды — [NumLayers]
31 Если (!EditMesh.HasAttributes())
33   Вызывает EditMesh.EnableAttributes()
35 Вызывает EditMesh.Attributes()->EnableSculptLayers(NumLayers)
```

<a id="sym-648184"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeight

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 41 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeight(UDynamicMesh * TargetMesh,int32 LayerIndex,double Weight,FGeometryScriptSculptLayerUpdateOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 41–78

```
48 Если (TargetMesh == nullptr)
50   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetSculptLayerWeight_InvalidInput", "SetSculptLayerWeight: TargetMesh is Null"))
51   Возвращает TargetMesh
54 Вызывает TargetMesh->EditMesh([LayerIndex, Weight, &Options, Debug](FDynamicMesh3& EditMesh) { if (!EditMesh.HasAttributes()) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetSculptLayerWeight_NoAttribs", "SetSculptLayerWeight: TargetMesh does not have attributes enabled")); return; } if (LayerIndex >= 0 && LayerIndex < EditMesh.Attributes()->NumSculptLayers()) { TArray<double> Wts(EditMesh.Attributes()->GetSculptLayers()->GetLayerWeights()); Wts[LayerIndex] = Weight; EditMesh.Attributes()->GetSculptLayers()->UpdateLayerWeights(Wts); if (Options.bRecomputeNormals) { FMeshNormals::QuickRecomputeOverlayNormals(EditMesh); } } else { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetSculptLayerWeight_LayerNotFound", "SetSculptLayerWeight: Requested sculpt layer was not enabled on TargetMesh. Use EnableSculptLayers first.")); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
77 Возвращает TargetMesh
```

<a id="sym-648185"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeight::__anon59c1fdfa0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 55 · function

```
UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeight::__anon59c1fdfa0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 55–75

```
54 Захват лямбды — [LayerIndex, Weight, &Options, Debug]
56 Если (!EditMesh.HasAttributes())
58   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetSculptLayerWeight_NoAttribs", "SetSculptLayerWeight: TargetMesh does not have attributes enabled"))
59   Завершает вызов без значения
61 Если (LayerIndex >= 0 && LayerIndex < EditMesh.Attributes()->NumSculptLayers())
63   Объявляет — TArray<double> Wts(EditMesh.Attributes()->GetSculptLayers()->GetLayerWeights());
64   Записывает в Wts[LayerIndex] значение Weight
65   Вызывает EditMesh.Attributes()->GetSculptLayers()->UpdateLayerWeights(Wts)
66   Если (Options.bRecomputeNormals)
68     Вызывает FMeshNormals::QuickRecomputeOverlayNormals(EditMesh)
71 Иначе
73   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetSculptLayerWeight_LayerNotFound", "SetSculptLayerWeight: Requested sculpt layer was not enabled on TargetMesh. Use EnableSculptLayers first."))
```

<a id="sym-648186"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeightsArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 80 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeightsArray(UDynamicMesh * TargetMesh,TArray<double> SetWeights,FGeometryScriptSculptLayerUpdateOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 80–120

```
86 Если (TargetMesh == nullptr)
88   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetSculptLayerWeight_InvalidInput", "SetSculptLayerWeight: TargetMesh is Null"))
89   Возвращает TargetMesh
92 Вызывает TargetMesh->EditMesh([&SetWeights, &Options, Debug](FDynamicMesh3& EditMesh) { if (!EditMesh.HasAttributes()) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetSculptLayerWeight_NoAttribs", "SetSculptLayerWeight: TargetMesh does not have attributes enabled")); return; } if (SetWeights.Num() > 0 && EditMesh.Attributes()->NumSculptLayers() > 0) { TArray<double> Wts(EditMesh.Attributes()->GetSculptLayers()->GetLayerWeights()); int32 NumToCopy = FMath::Min(Wts.Num(), SetWeights.Num()); for (int32 Idx = 0; Idx < NumToCopy; ++Idx) { Wts[Idx] = SetWeights[Idx]; } EditMesh.Attributes()->GetSculptLayers()->UpdateLayerWeights(Wts); if (Options.bRecomputeNormals) { FMeshNormals::QuickRecomputeOverlayNormals(EditMesh); } } else { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetActiveSculptLayer_LayerNotFound", "SetActiveSculptLayer: Requested sculpt layer was not enabled on TargetMesh. Use EnableSculptLayers first.")); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
119 Возвращает TargetMesh
```

<a id="sym-648187"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeightsArray::__anon59c1fdfa0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 93 · function

```
UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeightsArray::__anon59c1fdfa0302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 93–117

```
92 Захват лямбды — [&SetWeights, &Options, Debug]
94 Если (!EditMesh.HasAttributes())
96   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetSculptLayerWeight_NoAttribs", "SetSculptLayerWeight: TargetMesh does not have attributes enabled"))
97   Завершает вызов без значения
99 Если (SetWeights.Num() > 0 && EditMesh.Attributes()->NumSculptLayers() > 0)
101   Объявляет — TArray<double> Wts(EditMesh.Attributes()->GetSculptLayers()->GetLayerWeights());
102   Объявляет — int32 NumToCopy = FMath::Min(Wts.Num(), SetWeights.Num());
103   Цикл — for (int32 Idx = 0; Idx < NumToCopy; ++Idx)
105     Записывает в Wts[Idx] значение SetWeights[Idx]
107   Вызывает EditMesh.Attributes()->GetSculptLayers()->UpdateLayerWeights(Wts)
108   Если (Options.bRecomputeNormals)
110     Вызывает FMeshNormals::QuickRecomputeOverlayNormals(EditMesh)
113 Иначе
115   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetActiveSculptLayer_LayerNotFound", "SetActiveSculptLayer: Requested sculpt layer was not enabled on TargetMesh. Use EnableSculptLayers first."))
```

<a id="sym-648188"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::GetSculptLayerWeightsArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 122 · function

```
TArray<double> UGeometryScriptLibrary_MeshSculptLayersFunctions::GetSculptLayerWeightsArray(UDynamicMesh * TargetMesh)
```

AST · строки 122–143

```
124 Объявляет — TArray<double> Weights;
126 Если (TargetMesh == nullptr)
128   Вызывает UE_LOGF(LogGeometry, Error, "GetActiveSculptLayer: TargetMesh is Null")
129   Возвращает Weights
132 Вызывает TargetMesh->ProcessMesh([&Weights](const FDynamicMesh3& EditMesh) { if (!EditMesh.HasAttributes() || !EditMesh.Attributes()->NumSculptLayers()) { UE_LOGF(LogGeometry, Error, "GetActiveSculptLayer: TargetMesh does not have sculpt layers enabled"); return; } Weights = EditMesh.Attributes()->GetSculptLayers()->GetLayerWeights(); })
142 Возвращает Weights
```

<a id="sym-648189"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::GetSculptLayerWeightsArray::__anon59c1fdfa0402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 133 · function

```
UGeometryScriptLibrary_MeshSculptLayersFunctions::GetSculptLayerWeightsArray::__anon59c1fdfa0402(const FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 133–140

```
132 Захват лямбды — [&Weights]
134 Если (!EditMesh.HasAttributes() || !EditMesh.Attributes()->NumSculptLayers())
136   Вызывает UE_LOGF(LogGeometry, Error, "GetActiveSculptLayer: TargetMesh does not have sculpt layers enabled")
137   Завершает вызов без значения
139 Записывает в Weights значение EditMesh.Attributes()->GetSculptLayers()->GetLayerWeights()
```

<a id="sym-648190"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::SetActiveSculptLayer

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 145 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::SetActiveSculptLayer(UDynamicMesh * TargetMesh,int32 LayerIndex,UGeometryScriptDebug * Debug)
```

AST · строки 145–174

```
150 Если (TargetMesh == nullptr)
152   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetActiveSculptLayer_InvalidInput", "SetActiveSculptLayer: TargetMesh is Null"))
153   Возвращает TargetMesh
156 Вызывает TargetMesh->EditMesh([LayerIndex, Debug](FDynamicMesh3& EditMesh) { if (!EditMesh.HasAttributes()) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetActiveSculptLayer_NoAttribs", "SetActiveSculptLayer: TargetMesh does not have attributes enabled")); return; } if (LayerIndex >= 0 && LayerIndex < EditMesh.Attributes()->NumSculptLayers()) { EditMesh.Attributes()->GetSculptLayers()->SetActiveLayer(LayerIndex); } else { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetActiveSculptLayer_LayerNotFound", "SetActiveSculptLayer: Requested sculpt layer was not enabled on TargetMesh. Use EnableSculptLayers first.")); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
173 Возвращает TargetMesh
```

<a id="sym-648191"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::SetActiveSculptLayer::__anon59c1fdfa0502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 157 · function

```
UGeometryScriptLibrary_MeshSculptLayersFunctions::SetActiveSculptLayer::__anon59c1fdfa0502(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 157–171

```
156 Захват лямбды — [LayerIndex, Debug]
158 Если (!EditMesh.HasAttributes())
160   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetActiveSculptLayer_NoAttribs", "SetActiveSculptLayer: TargetMesh does not have attributes enabled"))
161   Завершает вызов без значения
163 Если (LayerIndex >= 0 && LayerIndex < EditMesh.Attributes()->NumSculptLayers())
165   Вызывает EditMesh.Attributes()->GetSculptLayers()->SetActiveLayer(LayerIndex)
167 Иначе
169   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetActiveSculptLayer_LayerNotFound", "SetActiveSculptLayer: Requested sculpt layer was not enabled on TargetMesh. Use EnableSculptLayers first."))
```

<a id="sym-648192"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::GetNumSculptLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 176 · function

```
int32 UGeometryScriptLibrary_MeshSculptLayersFunctions::GetNumSculptLayers(const UDynamicMesh * TargetMesh)
```

AST · строки 176–195

```
178 Если (TargetMesh == nullptr)
180   Вызывает UE_LOGF(LogGeometry, Error, "GetNumSculptLayers: TargetMesh is Null")
181   Возвращает -1
184 Объявляет — int32 FoundLayerCount = -1;
185 Вызывает TargetMesh->ProcessMesh([&FoundLayerCount](const FDynamicMesh3& EditMesh) { if (!EditMesh.HasAttributes()) { UE_LOGF(LogGeometry, Error, "GetNumSculptLayers: TargetMesh does not have attributes enabled"); return; } FoundLayerCount = EditMesh.Attributes()->NumSculptLayers(); })
194 Возвращает FoundLayerCount
```

<a id="sym-648193"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::GetNumSculptLayers::__anon59c1fdfa0602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 186 · function

```
UGeometryScriptLibrary_MeshSculptLayersFunctions::GetNumSculptLayers::__anon59c1fdfa0602(const FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 186–193

```
185 Захват лямбды — [&FoundLayerCount]
187 Если (!EditMesh.HasAttributes())
189   Вызывает UE_LOGF(LogGeometry, Error, "GetNumSculptLayers: TargetMesh does not have attributes enabled")
190   Завершает вызов без значения
192 Записывает в FoundLayerCount значение EditMesh.Attributes()->NumSculptLayers()
```

<a id="sym-648194"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::GetActiveSculptLayer

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 197 · function

```
int32 UGeometryScriptLibrary_MeshSculptLayersFunctions::GetActiveSculptLayer(const UDynamicMesh * TargetMesh)
```

AST · строки 197–216

```
199 Если (TargetMesh == nullptr)
201   Вызывает UE_LOGF(LogGeometry, Error, "GetActiveSculptLayer: TargetMesh is Null")
202   Возвращает INDEX_NONE
205 Объявляет — int32 ActiveSculptLayer = INDEX_NONE;
206 Вызывает TargetMesh->ProcessMesh([&ActiveSculptLayer](const FDynamicMesh3& EditMesh) { if (!EditMesh.HasAttributes() || !EditMesh.Attributes()->NumSculptLayers()) { UE_LOGF(LogGeometry, Error, "GetActiveSculptLayer: TargetMesh does not have sculpt layers enabled"); return; } ActiveSculptLayer = EditMesh.Attributes()->GetSculptLayers()->GetActiveLayer(); })
215 Возвращает ActiveSculptLayer
```

<a id="sym-648195"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::GetActiveSculptLayer::__anon59c1fdfa0702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 207 · function

```
UGeometryScriptLibrary_MeshSculptLayersFunctions::GetActiveSculptLayer::__anon59c1fdfa0702(const FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 207–214

```
206 Захват лямбды — [&ActiveSculptLayer]
208 Если (!EditMesh.HasAttributes() || !EditMesh.Attributes()->NumSculptLayers())
210   Вызывает UE_LOGF(LogGeometry, Error, "GetActiveSculptLayer: TargetMesh does not have sculpt layers enabled")
211   Завершает вызов без значения
213 Записывает в ActiveSculptLayer значение EditMesh.Attributes()->GetSculptLayers()->GetActiveLayer()
```

<a id="sym-648196"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::DiscardSculptLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 218 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::DiscardSculptLayers(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug)
```

AST · строки 218–238

```
222 Если (TargetMesh == nullptr)
224   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("DiscardSculptLayers_InvalidInput", "DiscardSculptLayers: TargetMesh is Null"))
225   Возвращает TargetMesh
228 Вызывает TargetMesh->EditMesh([](FDynamicMesh3& EditMesh) { if (!EditMesh.HasAttributes()) { return; } EditMesh.Attributes()->DiscardSculptLayers(); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
237 Возвращает TargetMesh
```

<a id="sym-648197"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::DiscardSculptLayers::__anon59c1fdfa0802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 229 · function

```
UGeometryScriptLibrary_MeshSculptLayersFunctions::DiscardSculptLayers::__anon59c1fdfa0802(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 229–235

```
228 Захват лямбды — []
230 Если (!EditMesh.HasAttributes())
232   Завершает вызов без значения
234 Вызывает EditMesh.Attributes()->DiscardSculptLayers()
```

<a id="sym-648198"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::MergeSculptLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 240 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::MergeSculptLayers(UDynamicMesh * TargetMesh,int32 & OutActiveLayer,int32 MergeLayerStart,int32 MergeLayerNum,bool bUseWeights,UGeometryScriptDebug * Debug)
```

AST · строки 240–279

```
248 Если (TargetMesh == nullptr)
250   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("MergeSculptLayers_InvalidInput", "MergeSculptLayers: TargetMesh is Null"))
251   Возвращает TargetMesh
254 Вызывает TargetMesh->EditMesh([MergeLayerStart, MergeLayerNum, &OutActiveLayer, bUseWeights, Debug](FDynamicMesh3& EditMesh) { if (!EditMesh.HasAttributes()) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("MergeSculptLayers_NoAttribs", "MergeSculptLayers: TargetMesh does not have attributes enabled")); return; } if (FDynamicMeshSculptLayers* SculptLayers = EditMesh.Attributes()->GetSculptLayers()) { if (MergeLayerStart >= 0 && MergeLayerStart < SculptLayers->NumLayers()) { int32 EndLayer = FMath::Min(SculptLayers->NumLayers() - 1, MergeLayerStart + MergeLayerNum); if (EndLayer > MergeLayerStart) { SculptLayers->MergeSculptLayers(MergeLayerStart, EndLayer, bUseWeights); } } else { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("MergeSculptLayers_LayerNotFound", "MergeSculptLayers: Requested merge start layer not found on TargetMesh.")); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
278 Возвращает TargetMesh
```

<a id="sym-648199"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::MergeSculptLayers::__anon59c1fdfa0902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSculptLayersFunctions.cpp, строка 255 · function

```
UGeometryScriptLibrary_MeshSculptLayersFunctions::MergeSculptLayers::__anon59c1fdfa0902(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 255–276

```
254 Захват лямбды — [MergeLayerStart, MergeLayerNum, &OutActiveLayer, bUseWeights, Debug]
256 Если (!EditMesh.HasAttributes())
258   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("MergeSculptLayers_NoAttribs", "MergeSculptLayers: TargetMesh does not have attributes enabled"))
259   Завершает вызов без значения
261 Если (FDynamicMeshSculptLayers* SculptLayers = EditMesh.Attributes()->GetSculptLayers())
263   Если (MergeLayerStart >= 0 && MergeLayerStart < SculptLayers->NumLayers())
265     Объявляет — int32 EndLayer = FMath::Min(SculptLayers->NumLayers() - 1, MergeLayerStart + MergeLayerNum);
266     Если (EndLayer > MergeLayerStart)
268       Вызывает SculptLayers->MergeSculptLayers(MergeLayerStart, EndLayer, bUseWeights)
271   Иначе
273     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("MergeSculptLayers_LayerNotFound", "MergeSculptLayers: Requested merge start layer not found on TargetMesh."))
```

<a id="sym-648200"></a>

## UE::MeshSelectionLocals::SelectByTriangleAttribute

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 29 · function

```
void UE::MeshSelectionLocals::SelectByTriangleAttribute(const FDynamicMesh3 & ReadMesh,FGeometryScriptMeshSelection & Selection,EGeometryScriptMeshSelectionType SelectionType,TFunctionRef<bool (int32)> TriangleFilter)
```

AST · строки 29–97

```
34 Объявляет — FGeometrySelection NewSelection;
35 Если (SelectionType == EGeometryScriptMeshSelectionType::Vertices)
37   Вызывает NewSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle)
38   Перебор — for (int32 TID : ReadMesh.TriangleIndicesItr())
40     Если (TriangleFilter(TID))
42       Объявляет — FIndex3i Tri = ReadMesh.GetTriangle(TID);
44       Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
46         Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshVertex(Tri[SubIdx]).Encoded())
51 Иначе
51   Если (SelectionType == EGeometryScriptMeshSelectionType::Triangles)
53     Вызывает NewSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle)
54     Перебор — for (int32 TID : ReadMesh.TriangleIndicesItr())
56       Если (TriangleFilter(TID))
58         Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TID).Encoded())
62   Иначе
62     Если (SelectionType == EGeometryScriptMeshSelectionType::Edges)
64       Вызывает NewSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
65       Перебор — for (int32 TID : ReadMesh.TriangleIndicesItr())
67         Если (TriangleFilter(TID))
69           Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
72             Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshEdge(FMeshTriEdgeID(TID, SubIdx)).Encoded())
77     Иначе
79       Вызывает NewSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Polygroup)
80       Объявляет — TSet<int32> UniqueGroupIDs;
81       Перебор — for (int32 TID : ReadMesh.TriangleIndicesItr())
83         Если (!TriangleFilter(TID))
85           Переходит к следующей итерации — continue;
88         Объявляет — int32 GroupID = ReadMesh.GetTriangleGroup(TID);
89         Если (UniqueGroupIDs.Contains(GroupID) == false)
91           Вызывает NewSelection.Selection.Add(FGeoSelectionID::GroupFace(TID, GroupID).Encoded())
92           Вызывает UniqueGroupIDs.Add(GroupID)
96 Вызывает Selection.SetSelection(MoveTemp(NewSelection))
```

<a id="sym-648201"></a>

## UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 100 · function

```
void UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest(UDynamicMesh * TargetMesh,TFunctionRef<bool (const FVector3d & Position,const FVector3d & Normal)> ContainmentFunc,FGeometryScriptMeshSelection & SelectionOut,EGeometryScriptMeshSelectionType SelectionType,int NumTrianglePoints,bool bNeedsNormals)
```

AST · строки 100–185

```
108 Записывает в NumTrianglePoints значение FMath::Clamp(NumTrianglePoints, 1, 3)
110 Объявляет — FGeometrySelection GeoSelection;
111 Если (SelectionType == EGeometryScriptMeshSelectionType::Vertices)
113   Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle)
115   Вызывает TargetMesh->ProcessMesh([&ContainmentFunc, &GeoSelection, bNeedsNormals](const FDynamicMesh3& Mesh) { for (int32 vid : Mesh.VertexIndicesItr()) { FVector3d UseNormal = (bNeedsNormals) ? FMeshNormals::ComputeVertexNormal(Mesh,vid) : FVector3d::UnitZ(); if ( ContainmentFunc(Mesh.GetVertex(vid), UseNormal) ) { GeoSelection.Selection.Add( FGeoSelectionID::MeshVertex(vid).Encoded() ); } } })
127 Иначе
127   Если (SelectionType == EGeometryScriptMeshSelectionType::Edges)
129     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
130     Вызывает TargetMesh->ProcessMesh([&ContainmentFunc, &GeoSelection, bNeedsNormals, NumTrianglePoints](const FDynamicMesh3& Mesh) { int32 UseNumEdgePoints = FMath::Clamp(NumTrianglePoints, 1, 2); for (int32 EID : Mesh.EdgeIndicesItr()) { FIndex2i EdgeV = Mesh.GetEdgeV(EID); FVector3d UseNormal = bNeedsNormals ? Mesh.GetEdgeNormal(EID) : FVector3d::UnitZ(); int32 NumContained = int32(ContainmentFunc(Mesh.GetVertex(EdgeV.A), UseNormal)) + int32(ContainmentFunc(Mesh.GetVertex(EdgeV.B), UseNormal)); if (NumContained >= UseNumEdgePoints) { Mesh.EnumerateTriEdgeIDsFromEdgeID(EID, [&GeoSelection](FMeshTriEdgeID TriEdgeID) { GeoSelection.Selection.Add(TriEdgeID.Encoded()); }); } } })
150   Иначе
152     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Face, (SelectionType == EGeometryScriptMeshSelectionType::Triangles) ? EGeometryTopologyType::Triangle : EGeometryTopologyType::Polygroup)
155     Вызывает TargetMesh->ProcessMesh([&ContainmentFunc, &GeoSelection, SelectionType, NumTrianglePoints, bNeedsNormals](const FDynamicMesh3& Mesh) { for (int32 tid : Mesh.TriangleIndicesItr()) { FVector3d UseNormal = (bNeedsNormals) ? Mesh.GetTriNormal(tid) : FVector3d::UnitZ(); FIndex3i Tri = Mesh.GetTriangle(tid); // may be wasteful to test each vertex multiple times...could accumulate a cache at cost of some memory allocation... int NumContained = (ContainmentFunc(Mesh.GetVertex(Tri.A), UseNormal) ? 1 : 0) + (ContainmentFunc(Mesh.GetVertex(Tri.B), UseNormal) ? 1 : 0) + (ContainmentFunc(Mesh.GetVertex(Tri.C), UseNormal) ? 1 : 0); if ( NumContained >= NumTrianglePoints ) { if (SelectionType == EGeometryScriptMeshSelectionType::Triangles) { GeoSelection.Selection.Add( FGeoSelectionID::MeshTriangle(tid).Encoded() ); } else { int32 gid = Mesh.GetTriangleGroup(tid); GeoSelection.Selection.Add( FGeoSelectionID::GroupFace(tid, gid).Encoded() ); } } } })
184 Вызывает SelectionOut.SetSelection(MoveTemp(GeoSelection))
```

<a id="sym-648202"></a>

## UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest::__anonb15e97f50102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 116 · function

```
UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest::__anonb15e97f50102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 116–125

```
115 Захват лямбды — [&ContainmentFunc, &GeoSelection, bNeedsNormals]
117 Перебор — for (int32 vid : Mesh.VertexIndicesItr())
119   Объявляет — FVector3d UseNormal = (bNeedsNormals) ? FMeshNormals::ComputeVertexNormal(Mesh,vid) : FVector3d::UnitZ();
120   Если ( ContainmentFunc(Mesh.GetVertex(vid), UseNormal) )
122     Вызывает GeoSelection.Selection.Add( FGeoSelectionID::MeshVertex(vid).Encoded() )
```

<a id="sym-648203"></a>

## UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest::__anonb15e97f50202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 131 · function

```
UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest::__anonb15e97f50202(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 131–148

```
130 Захват лямбды — [&ContainmentFunc, &GeoSelection, bNeedsNormals, NumTrianglePoints]
132 Объявляет — int32 UseNumEdgePoints = FMath::Clamp(NumTrianglePoints, 1, 2);
133 Перебор — for (int32 EID : Mesh.EdgeIndicesItr())
135   Объявляет — FIndex2i EdgeV = Mesh.GetEdgeV(EID);
136   Объявляет — FVector3d UseNormal = bNeedsNormals ? Mesh.GetEdgeNormal(EID) : FVector3d::UnitZ();
137   Объявляет — int32 NumContained = int32(ContainmentFunc(Mesh.GetVertex(EdgeV.A), UseNormal)) + int32(ContainmentFunc(Mesh.GetVertex(EdgeV.B), UseNormal));
140   Если (NumContained >= UseNumEdgePoints)
142     Вызывает Mesh.EnumerateTriEdgeIDsFromEdgeID(EID, [&GeoSelection](FMeshTriEdgeID TriEdgeID) { GeoSelection.Selection.Add(TriEdgeID.Encoded()); })
```

<a id="sym-648204"></a>

## UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest::__anonb15e97f50202::__anonb15e97f50302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 143 · function

```
UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest::__anonb15e97f50202::__anonb15e97f50302(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [&GeoSelection]
144 Вызывает GeoSelection.Selection.Add(TriEdgeID.Encoded())
```

<a id="sym-648205"></a>

## UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest::__anonb15e97f50402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 156 · function

```
UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest::__anonb15e97f50402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 156–180

```
155 Захват лямбды — [&ContainmentFunc, &GeoSelection, SelectionType, NumTrianglePoints, bNeedsNormals]
157 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
159   Объявляет — FVector3d UseNormal = (bNeedsNormals) ? Mesh.GetTriNormal(tid) : FVector3d::UnitZ();
160   Объявляет — FIndex3i Tri = Mesh.GetTriangle(tid);
162   Объявляет — int NumContained = (ContainmentFunc(Mesh.GetVertex(Tri.A), UseNormal) ? 1 : 0) + (ContainmentFunc(Mesh.GetVertex(Tri.B), UseNormal) ? 1 : 0) + (ContainmentFunc(Mesh.GetVertex(Tri.C), UseNormal) ? 1 : 0);
167   Если ( NumContained >= NumTrianglePoints )
169     Если (SelectionType == EGeometryScriptMeshSelectionType::Triangles)
171       Вызывает GeoSelection.Selection.Add( FGeoSelectionID::MeshTriangle(tid).Encoded() )
173     Иначе
175       Объявляет — int32 gid = Mesh.GetTriangleGroup(tid);
176       Вызывает GeoSelection.Selection.Add( FGeoSelectionID::GroupFace(tid, gid).Encoded() )
```

<a id="sym-648206"></a>

## UE::MeshSelectionLocals::SelectEdgesWithFilter

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 187 · function

```
void UE::MeshSelectionLocals::SelectEdgesWithFilter(const FDynamicMesh3 & ReadMesh,FGeometryScriptMeshSelection & SelectionOut,TFunctionRef<bool (int32)> EdgeFilter,bool bExcludeMeshBoundaryEdges=false)
```

AST · строки 187–210

```
189 Объявляет — FGeometrySelection GeoSelection;
190 Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
191 Перебор — for (int32 EID : ReadMesh.EdgeIndicesItr())
193   Если (bExcludeMeshBoundaryEdges)
195     Объявляет — FIndex2i EdgeT = ReadMesh.GetEdgeT(EID);
196     Если (EdgeT.B == INDEX_NONE)
198       Переходит к следующей итерации — continue;
201   Если (EdgeFilter(EID))
203     Вызывает ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EID, [&GeoSelection](FMeshTriEdgeID TriEdgeID) { GeoSelection.Selection.Add(TriEdgeID.Encoded()); })
209 Вызывает SelectionOut.SetSelection(MoveTemp(GeoSelection))
```

<a id="sym-648207"></a>

## UE::MeshSelectionLocals::SelectEdgesWithFilter::__anonb15e97f50502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 204 · function

```
UE::MeshSelectionLocals::SelectEdgesWithFilter::__anonb15e97f50502(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [&GeoSelection]
205 Вызывает GeoSelection.Selection.Add(TriEdgeID.Encoded())
```

<a id="sym-648208"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::GetMeshSelectionInfo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 214 · function

```
void UGeometryScriptLibrary_MeshSelectionFunctions::GetMeshSelectionInfo(FGeometryScriptMeshSelection Selection,EGeometryScriptMeshSelectionType & SelectionType,int & NumSelected)
```

AST · строки 214–221

```
219 Записывает в SelectionType значение Selection.GetSelectionType()
220 Записывает в NumSelected значение Selection.GetNumSelected()
```

<a id="sym-648209"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::GetMeshUniqueSelectionInfo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 223 · function

```
void UGeometryScriptLibrary_MeshSelectionFunctions::GetMeshUniqueSelectionInfo(const UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,EGeometryScriptMeshSelectionType & SelectionType,int & NumSelected)
```

AST · строки 223–244

```
230 Записывает в SelectionType значение Selection.GetSelectionType()
231 Если (!TargetMesh)
233   Вызывает UE_LOGF(LogGeometry, Warning, "GetMeshUniqueSelectionInfo: TargetMesh is Null")
234   Записывает в NumSelected значение Selection.GetNumSelected()
235   Завершает вызов без значения
237 Иначе
239   Вызывает TargetMesh->ProcessMesh([&NumSelected, &Selection](const FDynamicMesh3& Mesh) { NumSelected = Selection.GetNumUniqueSelected(Mesh); })
```

<a id="sym-648210"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::GetMeshUniqueSelectionInfo::__anonb15e97f50602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 240 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::GetMeshUniqueSelectionInfo::__anonb15e97f50602(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [&NumSelected, &Selection]
241 Записывает в NumSelected значение Selection.GetNumUniqueSelected(Mesh)
```

<a id="sym-648211"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::DebugPrintMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 248 · function

```
void UGeometryScriptLibrary_MeshSelectionFunctions::DebugPrintMeshSelection(FGeometryScriptMeshSelection Selection,bool bDisable)
```

AST · строки 248–256

```
252 Если (!bDisable)
254   Вызывает Selection.DebugPrint()
```

<a id="sym-648212"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::CreateSelectAllMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 259 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::CreateSelectAllMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection,EGeometryScriptMeshSelectionType SelectionType)
```

AST · строки 259–315

```
264 Если (TargetMesh == nullptr)
266   Вызывает UE_LOGF(LogGeometry, Warning, "CreateSelectAllMeshSelection: TargetMesh is Null")
267   Возвращает TargetMesh
269 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { FGeometrySelection NewSelection; if (SelectionType == EGeometryScriptMeshSelectionType::Vertices) { NewSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle); for (int32 vid : ReadMesh.VertexIndicesItr()) { NewSelection.Selection.Add(FGeoSelectionID::MeshVertex(vid).Encoded()); } } else if (SelectionType == EGeometryScriptMeshSelectionType::Triangles) { NewSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle); for (int32 tid : ReadMesh.TriangleIndicesItr()) { NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(tid).Encoded()); } } else if (SelectionType == EGeometryScriptMeshSelectionType::Edges) { NewSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle); for (int32 TID : ReadMesh.TriangleIndicesItr()) { NewSelection.Selection.Add(FMeshTriEdgeID(TID, 0).Encoded()); NewSelection.Selection.Add(FMeshTriEdgeID(TID, 1).Encoded()); NewSelection.Selection.Add(FMeshTriEdgeID(TID, 2).Encoded()); } } else { NewSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Polygroup); TSet<int32> UniqueGroupIDs; for (int32 tid : ReadMesh.TriangleIndicesItr()) { int32 GroupID = ReadMesh.GetTriangleGroup(tid); if (UniqueGroupIDs.Contains(GroupID) == false) { NewSelection.Selection.Add(FGeoSelectionID::GroupFace(tid, GroupID).Encoded()); UniqueGroupIDs.Add(GroupID); } } } Selection.SetSelection(MoveTemp(NewSelection)); })
314 Возвращает TargetMesh
```

<a id="sym-648213"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::CreateSelectAllMeshSelection::__anonb15e97f50702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 270 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::CreateSelectAllMeshSelection::__anonb15e97f50702(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 270–313

```
269 Захват лямбды — [&]
271 Объявляет — FGeometrySelection NewSelection;
272 Если (SelectionType == EGeometryScriptMeshSelectionType::Vertices)
274   Вызывает NewSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle)
275   Перебор — for (int32 vid : ReadMesh.VertexIndicesItr())
277     Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshVertex(vid).Encoded())
280 Иначе
280   Если (SelectionType == EGeometryScriptMeshSelectionType::Triangles)
282     Вызывает NewSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle)
283     Перебор — for (int32 tid : ReadMesh.TriangleIndicesItr())
285       Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(tid).Encoded())
288   Иначе
288     Если (SelectionType == EGeometryScriptMeshSelectionType::Edges)
290       Вызывает NewSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
291       Перебор — for (int32 TID : ReadMesh.TriangleIndicesItr())
293         Вызывает NewSelection.Selection.Add(FMeshTriEdgeID(TID, 0).Encoded())
294         Вызывает NewSelection.Selection.Add(FMeshTriEdgeID(TID, 1).Encoded())
295         Вызывает NewSelection.Selection.Add(FMeshTriEdgeID(TID, 2).Encoded())
298     Иначе
300       Вызывает NewSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Polygroup)
301       Объявляет — TSet<int32> UniqueGroupIDs;
302       Перебор — for (int32 tid : ReadMesh.TriangleIndicesItr())
304         Объявляет — int32 GroupID = ReadMesh.GetTriangleGroup(tid);
305         Если (UniqueGroupIDs.Contains(GroupID) == false)
307           Вызывает NewSelection.Selection.Add(FGeoSelectionID::GroupFace(tid, GroupID).Encoded())
308           Вызывает UniqueGroupIDs.Add(GroupID)
312 Вызывает Selection.SetSelection(MoveTemp(NewSelection))
```

<a id="sym-648214"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByMaterialID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 317 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByMaterialID(UDynamicMesh * TargetMesh,int MaterialID,FGeometryScriptMeshSelection & Selection,EGeometryScriptMeshSelectionType SelectionType)
```

AST · строки 317–344

```
322 Если (TargetMesh == nullptr)
324   Вызывает UE_LOGF(LogGeometry, Warning, "CreateMeshSelectionByMaterialID: TargetMesh is Null")
325   Возвращает TargetMesh
328 Вызывает TargetMesh->ProcessMesh([MaterialID, &Selection, SelectionType](const FDynamicMesh3& ReadMesh) { if (!ReadMesh.HasAttributes() || ReadMesh.Attributes()->GetMaterialID() == nullptr) { UE_LOGF(LogGeometry, Warning, "CreateMeshSelectionByMaterialID: Mesh does not have material IDs"); return; } const FDynamicMeshMaterialAttribute* MaterialIDAttr = ReadMesh.Attributes()->GetMaterialID(); UE::MeshSelectionLocals::SelectByTriangleAttribute(ReadMesh, Selection, SelectionType, [&MaterialIDAttr, MaterialID](int32 TID) { return MaterialIDAttr->GetValue(TID) == MaterialID; }); })
343 Возвращает TargetMesh
```

<a id="sym-648215"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByMaterialID::__anonb15e97f50802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 329 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByMaterialID::__anonb15e97f50802(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 329–342

```
328 Захват лямбды — [MaterialID, &Selection, SelectionType]
330 Если (!ReadMesh.HasAttributes() || ReadMesh.Attributes()->GetMaterialID() == nullptr)
332   Вызывает UE_LOGF(LogGeometry, Warning, "CreateMeshSelectionByMaterialID: Mesh does not have material IDs")
333   Завершает вызов без значения
336 Объявляет — const FDynamicMeshMaterialAttribute* MaterialIDAttr = ReadMesh.Attributes()->GetMaterialID();
338 Вызывает UE::MeshSelectionLocals::SelectByTriangleAttribute(ReadMesh, Selection, SelectionType, [&MaterialIDAttr, MaterialID](int32 TID) { return MaterialIDAttr->GetValue(TID) == MaterialID; })
```

<a id="sym-648216"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByMaterialID::__anonb15e97f50802::__anonb15e97f50902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 339 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByMaterialID::__anonb15e97f50802::__anonb15e97f50902(int32 TID)
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — [&MaterialIDAttr, MaterialID]
340 Возвращает MaterialIDAttr->GetValue(TID) == MaterialID
```

<a id="sym-648217"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByPolygroup

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 346 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByPolygroup(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int PolygroupID,FGeometryScriptMeshSelection & Selection,EGeometryScriptMeshSelectionType SelectionType)
```

AST · строки 346–384

```
353 Если (TargetMesh == nullptr)
355   Вызывает UE_LOGF(LogGeometry, Warning, "CreateMeshSelectionByPolygroup: TargetMesh is Null")
356   Возвращает TargetMesh
359 Вызывает TargetMesh->ProcessMesh([GroupLayer, PolygroupID, &Selection, SelectionType](const FDynamicMesh3& ReadMesh) { if (GroupLayer.bDefaultLayer == true) { UE::MeshSelectionLocals::SelectByTriangleAttribute(ReadMesh, Selection, SelectionType, [&ReadMesh, PolygroupID](int32 TID) { return ReadMesh.GetTriangleGroup(TID) == PolygroupID; }); } else { if (!ReadMesh.HasAttributes() || ReadMesh.Attributes()->NumPolygroupLayers() <= GroupLayer.ExtendedLayerIndex) { UE_LOGF(LogGeometry, Warning, "CreateMeshSelectionByPolygroup: Requested Polygroup Layer (%d) not found", GroupLayer.ExtendedLayerIndex); return; } const FDynamicMeshPolygroupAttribute* PolygroupAttr = ReadMesh.Attributes()->GetPolygroupLayer(GroupLayer.ExtendedLayerIndex); UE::MeshSelectionLocals::SelectByTriangleAttribute(ReadMesh, Selection, SelectionType, [&PolygroupAttr, PolygroupID](int32 TID) { return PolygroupAttr->GetValue(TID) == PolygroupID; }); } })
383 Возвращает TargetMesh
```

<a id="sym-648218"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByPolygroup::__anonb15e97f50a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 360 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByPolygroup::__anonb15e97f50a02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 360–382

```
359 Захват лямбды — [GroupLayer, PolygroupID, &Selection, SelectionType]
361 Если (GroupLayer.bDefaultLayer == true)
363   Вызывает UE::MeshSelectionLocals::SelectByTriangleAttribute(ReadMesh, Selection, SelectionType, [&ReadMesh, PolygroupID](int32 TID) { return ReadMesh.GetTriangleGroup(TID) == PolygroupID; })
368 Иначе
370   Если (!ReadMesh.HasAttributes() || ReadMesh.Attributes()->NumPolygroupLayers() <= GroupLayer.ExtendedLayerIndex)
372     Вызывает UE_LOGF(LogGeometry, Warning, "CreateMeshSelectionByPolygroup: Requested Polygroup Layer (%d) not found", GroupLayer.ExtendedLayerIndex)
373     Завершает вызов без значения
376   Объявляет — const FDynamicMeshPolygroupAttribute* PolygroupAttr = ReadMesh.Attributes()->GetPolygroupLayer(GroupLayer.ExtendedLayerIndex);
377   Вызывает UE::MeshSelectionLocals::SelectByTriangleAttribute(ReadMesh, Selection, SelectionType, [&PolygroupAttr, PolygroupID](int32 TID) { return PolygroupAttr->GetValue(TID) == PolygroupID; })
```

<a id="sym-648219"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByPolygroup::__anonb15e97f50a02::__anonb15e97f50b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 364 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByPolygroup::__anonb15e97f50a02::__anonb15e97f50b02(int32 TID)
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — [&ReadMesh, PolygroupID]
365 Возвращает ReadMesh.GetTriangleGroup(TID) == PolygroupID
```

<a id="sym-648220"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByPolygroup::__anonb15e97f50a02::__anonb15e97f50c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 378 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByPolygroup::__anonb15e97f50a02::__anonb15e97f50c02(int32 TID)
```

Лямбда AST · строки 378–380

```
377 Захват лямбды — [&PolygroupAttr, PolygroupID]
379 Возвращает PolygroupAttr->GetValue(TID) == PolygroupID
```

<a id="sym-648221"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::CombineMeshSelections

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 386 · function

```
void UGeometryScriptLibrary_MeshSelectionFunctions::CombineMeshSelections(FGeometryScriptMeshSelection SelectionA,FGeometryScriptMeshSelection SelectionB,FGeometryScriptMeshSelection & ResultSelectionOut,EGeometryScriptCombineSelectionMode CombineMode)
```

AST · строки 386–398

```
392 Если (SelectionA.GetSelectionType() != SelectionB.GetSelectionType())
394   Вызывает UE_LOGF(LogGeometry, Warning, "CombineMeshSelections: Selections have different types, cannot combine")
396 Вызывает ResultSelectionOut.SetSelection(SelectionA)
397 Вызывает ResultSelectionOut.CombineSelectionInPlace(SelectionB, CombineMode)
```

<a id="sym-648222"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 402 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection FromSelection,FGeometryScriptMeshSelection & ToSelection,EGeometryScriptMeshSelectionType NewType,bool bAllowPartialInclusion)
```

AST · строки 402–659

```
409 Если (TargetMesh == nullptr)
411   Вызывает UE_LOGF(LogGeometry, Warning, "ConvertMeshSelection: TargetMesh is Null")
412   Возвращает TargetMesh
414 Если (FromSelection.GetSelectionType() == NewType)
416   Вызывает UE_LOGF(LogGeometry, Warning, "ConvertMeshSelection: Trying to convert to same type")
417   Вызывает ToSelection.SetSelection(FromSelection)
418   Возвращает TargetMesh
421 Если (NewType == EGeometryScriptMeshSelectionType::Vertices)
423   Вызывает TargetMesh->ProcessMesh([&FromSelection, &ToSelection, bAllowPartialInclusion](const FDynamicMesh3& ReadMesh) { TSet<int32> CurElements, CurVertices; FGeometrySelection NewSelection; NewSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle); if (bAllowPartialInclusion) { FromSelection.ProcessByVertexID(ReadMesh, [&NewSelection](int32 VertexID) { NewSelection.Selection.Add(FGeoSelectionID::MeshVertex(VertexID).Encoded()); }); } else if(FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Triangles || FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Polygroups) { FromSelection.ProcessByTriangleID(ReadMesh, [&CurElements, &CurVertices, &ReadMesh](int32 TriangleID) { CurElements.Add(TriangleID); FIndex3i Vertices = ReadMesh.GetTriangle(TriangleID); CurVertices.Add(Vertices.A); CurVertices.Add(Vertices.B); CurVertices.Add(Vertices.C); }); for (int32 VID : CurVertices) { bool bAllInSet = true; ReadMesh.EnumerateVertexTriangles(VID, [&bAllInSet, &CurElements](int32 TID) { bAllInSet = bAllInSet && CurElements.Contains(TID); }); if (bAllInSet) { NewSelection.Selection.Add(FGeoSelectionID::MeshVertex(VID).Encoded()); } } } else if (FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Edges) { FromSelection.ProcessByEdgeID(ReadMesh, [&CurElements, &CurVertices, &ReadMesh](int32 EdgeID) { CurElements.Add(EdgeID); FIndex2i Vertices = ReadMesh.GetEdgeV(EdgeID); CurVertices.Add(Vertices.A); CurVertices.Add(Vertices.B); }); for (int32 VID : CurVertices) { bool bAllInSet = true; ReadMesh.EnumerateVertexEdges(VID, [&bAllInSet, &CurElements](int32 EID) { bAllInSet = bAllInSet && CurElements.Contains(EID); }); if (bAllInSet) { NewSelection.Selection.Add(FGeoSelectionID::MeshVertex(VID).Encoded()); } } } else { ensureMsgf(false, TEXT("Unhandled mesh selection type")); } ToSelection.SetSelection(MoveTemp(NewSelection)); })
484 Иначе
484   Если (NewType == EGeometryScriptMeshSelectionType::Edges)
486     Объявляет — FGeometrySelection NewSelection;
487     Вызывает NewSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
489     Если (bAllowPartialInclusion)
491       Вызывает TargetMesh->ProcessMesh([&FromSelection, &NewSelection](const FDynamicMesh3& ReadMesh) { FromSelection.ProcessByEdgeID(ReadMesh, [&ReadMesh, &NewSelection](int32 EdgeID) { ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewSelection](FMeshTriEdgeID TriEdgeID) { NewSelection.Selection.Add(TriEdgeID.Encoded()); }); }); })
502     Иначе
502       Если (FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Vertices)
504         Вызывает TargetMesh->ProcessMesh([&FromSelection, &NewSelection](const FDynamicMesh3& ReadMesh) { TSet<int32> CurVertices; FromSelection.ProcessByVertexID(ReadMesh, [&CurVertices](int32 VertexID) { CurVertices.Add(VertexID); }); FromSelection.ProcessByEdgeID(ReadMesh, [&CurVertices, &ReadMesh, &NewSelection](int32 EdgeID) { FIndex2i EdgeV = ReadMesh.GetEdgeV(EdgeID); if (CurVertices.Contains(EdgeV.A) && CurVertices.Contains(EdgeV.B)) { ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewSelection](FMeshTriEdgeID TriEdgeID) { NewSelection.Selection.Add(TriEdgeID.Encoded()); }); } }); })
525       Иначе
525         Если (FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Triangles || FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Polygroups)
528           Вызывает TargetMesh->ProcessMesh([&FromSelection, &NewSelection](const FDynamicMesh3& ReadMesh) { TSet<int32> CurTriangles; FromSelection.ProcessByTriangleID(ReadMesh, [&CurTriangles](int32 TriangleID) { CurTriangles.Add(TriangleID); }); FromSelection.ProcessByEdgeID(ReadMesh, [&CurTriangles, &ReadMesh, &NewSelection](int32 EdgeID) { FIndex2i EdgeT = ReadMesh.GetEdgeT(EdgeID); if (CurTriangles.Contains(EdgeT.A) && (EdgeT.B == FDynamicMesh3::InvalidID || CurTriangles.Contains(EdgeT.B))) { ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewSelection](FMeshTriEdgeID TriEdgeID) { NewSelection.Selection.Add(TriEdgeID.Encoded()); }); } }); })
548         Иначе
550           Вызывает ensureMsgf(false, TEXT("Unhandled mesh selection type"))
553     Вызывает ToSelection.SetSelection(MoveTemp(NewSelection))
555   Иначе
555     Если (NewType == EGeometryScriptMeshSelectionType::Triangles)
557       Объявляет — FGeometrySelection NewSelection;
558       Вызывает NewSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle)
560       Если (FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Polygroups || bAllowPartialInclusion)
562         Вызывает TargetMesh->ProcessMesh([&FromSelection, &NewSelection](const FDynamicMesh3& ReadMesh) { FromSelection.ProcessByTriangleID(ReadMesh, [&NewSelection](int32 TriangleID) { NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded()); }); })
569       Иначе
569         Если (FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Vertices)
571           Вызывает TargetMesh->ProcessMesh([&FromSelection, &NewSelection](const FDynamicMesh3& ReadMesh) { // in this case FromSelection already has this set! but we do not have access to it... TSet<int32> CurVertices; FromSelection.ProcessByVertexID(ReadMesh, [&CurVertices](int32 VertexID) { CurVertices.Add(VertexID); }); FromSelection.ProcessByTriangleID(ReadMesh, [&CurVertices, &NewSelection, &ReadMesh](int32 TriangleID) { FIndex3i Triangle = ReadMesh.GetTriangle(TriangleID); if (CurVertices.Contains(Triangle.A) && CurVertices.Contains(Triangle.B) && CurVertices.Contains(Triangle.C)) { NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded()); } }); })
587         Иначе
587           Если (FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Edges)
589             Вызывает TargetMesh->ProcessMesh([&FromSelection, &NewSelection](const FDynamicMesh3& ReadMesh) { TSet<int32> CurEdges; FromSelection.ProcessByEdgeID(ReadMesh, [&CurEdges](int32 EdgeID) { CurEdges.Add(EdgeID); }); FromSelection.ProcessByTriangleID(ReadMesh, [&ReadMesh, &CurEdges, &NewSelection](int32 TriangleID) { FIndex3i TriangleEdges = ReadMesh.GetTriEdges(TriangleID); if (CurEdges.Contains(TriangleEdges.A) && CurEdges.Contains(TriangleEdges.B) && CurEdges.Contains(TriangleEdges.C)) { NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded()); } }); })
604           Иначе
606             Вызывает ensureMsgf(false, TEXT("Unhandled mesh selection type"))
609       Вызывает ToSelection.SetSelection(MoveTemp(NewSelection))
611     Иначе
613       Если (bAllowPartialInclusion)
615         Объявляет — TSet<int32> UniqueGroupIDs;
616         Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { FromSelection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { UniqueGroupIDs.Add(ReadMesh.GetTriangleGroup(TriangleID)); }); })
622         Вызывает ConvertIndexSetToMeshSelection(TargetMesh, UniqueGroupIDs, EGeometryScriptMeshSelectionType::Polygroups, ToSelection)
624       Иначе
626         Объявляет — TSet<int32> UniqueGroupIDs;
627         Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { // Note: for vertex and edge selections, will include all 'touched' triangles // This is less strict than one might expect. // If the stricter selection conversion is desired, please consider how to do so without changing existing BP behavior. TSet<int32> AllTriangles; FromSelection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { AllTriangles.Add(TriangleID); UniqueGroupIDs.Add(ReadMesh.GetTriangleGroup(TriangleID)); }); // if we have a non-selected triangle whose group is in our group set, that group is not fully selected TSet<int32> FailGroups; for (int32 TriangleID : ReadMesh.TriangleIndicesItr()) { int32 GroupID = ReadMesh.GetTriangleGroup(TriangleID); if (UniqueGroupIDs.Contains(GroupID) && AllTriangles.Contains(TriangleID) == false) { FailGroups.Add(GroupID); } } for (int32 GroupID : FailGroups) { UniqueGroupIDs.Remove(GroupID); } })
653         Вызывает ConvertIndexSetToMeshSelection(TargetMesh, UniqueGroupIDs, EGeometryScriptMeshSelectionType::Polygroups, ToSelection)
658 Возвращает TargetMesh
```

<a id="sym-648223"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 424 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 424–481

```
423 Захват лямбды — [&FromSelection, &ToSelection, bAllowPartialInclusion]
425 Объявляет — TSet<int32> CurElements, CurVertices;
427 Объявляет — FGeometrySelection NewSelection;
428 Вызывает NewSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle)
430 Если (bAllowPartialInclusion)
432   Вызывает FromSelection.ProcessByVertexID(ReadMesh, [&NewSelection](int32 VertexID) { NewSelection.Selection.Add(FGeoSelectionID::MeshVertex(VertexID).Encoded()); })
436 Иначе
436   Если (FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Triangles || FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Polygroups)
439     Вызывает FromSelection.ProcessByTriangleID(ReadMesh, [&CurElements, &CurVertices, &ReadMesh](int32 TriangleID) { CurElements.Add(TriangleID); FIndex3i Vertices = ReadMesh.GetTriangle(TriangleID); CurVertices.Add(Vertices.A); CurVertices.Add(Vertices.B); CurVertices.Add(Vertices.C); })
446     Перебор — for (int32 VID : CurVertices)
448       Объявляет — bool bAllInSet = true;
449       Вызывает ReadMesh.EnumerateVertexTriangles(VID, [&bAllInSet, &CurElements](int32 TID) { bAllInSet = bAllInSet && CurElements.Contains(TID); })
450       Если (bAllInSet)
452         Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshVertex(VID).Encoded())
456   Иначе
456     Если (FromSelection.GetSelectionType() == EGeometryScriptMeshSelectionType::Edges)
458       Вызывает FromSelection.ProcessByEdgeID(ReadMesh, [&CurElements, &CurVertices, &ReadMesh](int32 EdgeID) { CurElements.Add(EdgeID); FIndex2i Vertices = ReadMesh.GetEdgeV(EdgeID); CurVertices.Add(Vertices.A); CurVertices.Add(Vertices.B); })
465       Перебор — for (int32 VID : CurVertices)
467         Объявляет — bool bAllInSet = true;
468         Вызывает ReadMesh.EnumerateVertexEdges(VID, [&bAllInSet, &CurElements](int32 EID) { bAllInSet = bAllInSet && CurElements.Contains(EID); })
469         Если (bAllInSet)
471           Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshVertex(VID).Encoded())
475     Иначе
477       Вызывает ensureMsgf(false, TEXT("Unhandled mesh selection type"))
480 Вызывает ToSelection.SetSelection(MoveTemp(NewSelection))
```

<a id="sym-648224"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02::__anonb15e97f50e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 432 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02::__anonb15e97f50e02(int32 VertexID)
```

Лямбда AST · строки 432–434

```
432 Захват лямбды — [&NewSelection]
433 Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshVertex(VertexID).Encoded())
```

<a id="sym-648225"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02::__anonb15e97f50f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 440 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02::__anonb15e97f50f02(int32 TriangleID)
```

Лямбда AST · строки 440–444

```
439 Захват лямбды — [&CurElements, &CurVertices, &ReadMesh]
441 Вызывает CurElements.Add(TriangleID)
442 Объявляет — FIndex3i Vertices = ReadMesh.GetTriangle(TriangleID);
443 Вызывает CurVertices.Add(Vertices.A)
443 Вызывает CurVertices.Add(Vertices.B)
443 Вызывает CurVertices.Add(Vertices.C)
```

<a id="sym-648226"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02::__anonb15e97f51002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 449 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02::__anonb15e97f51002(int32 TID)
```

Лямбда AST · строки 449–449

```
449 Захват лямбды — [&bAllInSet, &CurElements]
449 Записывает в bAllInSet значение bAllInSet && CurElements.Contains(TID)
```

<a id="sym-648227"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02::__anonb15e97f51102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 459 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02::__anonb15e97f51102(int32 EdgeID)
```

Лямбда AST · строки 459–463

```
458 Захват лямбды — [&CurElements, &CurVertices, &ReadMesh]
460 Вызывает CurElements.Add(EdgeID)
461 Объявляет — FIndex2i Vertices = ReadMesh.GetEdgeV(EdgeID);
462 Вызывает CurVertices.Add(Vertices.A)
462 Вызывает CurVertices.Add(Vertices.B)
```

<a id="sym-648228"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02::__anonb15e97f51202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 468 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f50d02::__anonb15e97f51202(int32 EID)
```

Лямбда AST · строки 468–468

```
468 Захват лямбды — [&bAllInSet, &CurElements]
468 Записывает в bAllInSet значение bAllInSet && CurElements.Contains(EID)
```

<a id="sym-648229"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 492 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 492–500

```
491 Захват лямбды — [&FromSelection, &NewSelection]
493 Вызывает FromSelection.ProcessByEdgeID(ReadMesh, [&ReadMesh, &NewSelection](int32 EdgeID) { ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewSelection](FMeshTriEdgeID TriEdgeID) { NewSelection.Selection.Add(TriEdgeID.Encoded()); }); })
```

<a id="sym-648230"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51302::__anonb15e97f51402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 494 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51302::__anonb15e97f51402(int32 EdgeID)
```

Лямбда AST · строки 494–499

```
493 Захват лямбды — [&ReadMesh, &NewSelection]
495 Вызывает ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewSelection](FMeshTriEdgeID TriEdgeID) { NewSelection.Selection.Add(TriEdgeID.Encoded()); })
```

<a id="sym-648231"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51302::__anonb15e97f51402::__anonb15e97f51502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 496 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51302::__anonb15e97f51402::__anonb15e97f51502(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 496–498

```
495 Захват лямбды — [&NewSelection]
497 Вызывает NewSelection.Selection.Add(TriEdgeID.Encoded())
```

<a id="sym-648232"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 505 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51602(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 505–522

```
504 Захват лямбды — [&FromSelection, &NewSelection]
506 Объявляет — TSet<int32> CurVertices;
507 Вызывает FromSelection.ProcessByVertexID(ReadMesh, [&CurVertices](int32 VertexID) { CurVertices.Add(VertexID); })
511 Вызывает FromSelection.ProcessByEdgeID(ReadMesh, [&CurVertices, &ReadMesh, &NewSelection](int32 EdgeID) { FIndex2i EdgeV = ReadMesh.GetEdgeV(EdgeID); if (CurVertices.Contains(EdgeV.A) && CurVertices.Contains(EdgeV.B)) { ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewSelection](FMeshTriEdgeID TriEdgeID) { NewSelection.Selection.Add(TriEdgeID.Encoded()); }); } })
```

<a id="sym-648233"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51602::__anonb15e97f51702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 508 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51602::__anonb15e97f51702(int32 VertexID)
```

Лямбда AST · строки 508–510

```
507 Захват лямбды — [&CurVertices]
509 Вызывает CurVertices.Add(VertexID)
```

<a id="sym-648234"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51602::__anonb15e97f51802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 512 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51602::__anonb15e97f51802(int32 EdgeID)
```

Лямбда AST · строки 512–521

```
511 Захват лямбды — [&CurVertices, &ReadMesh, &NewSelection]
513 Объявляет — FIndex2i EdgeV = ReadMesh.GetEdgeV(EdgeID);
514 Если (CurVertices.Contains(EdgeV.A) && CurVertices.Contains(EdgeV.B))
516   Вызывает ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewSelection](FMeshTriEdgeID TriEdgeID) { NewSelection.Selection.Add(TriEdgeID.Encoded()); })
```

<a id="sym-648235"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51602::__anonb15e97f51802::__anonb15e97f51902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 517 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51602::__anonb15e97f51802::__anonb15e97f51902(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 517–519

```
516 Захват лямбды — [&NewSelection]
518 Вызывает NewSelection.Selection.Add(TriEdgeID.Encoded())
```

<a id="sym-648236"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 529 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51a02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 529–546

```
528 Захват лямбды — [&FromSelection, &NewSelection]
530 Объявляет — TSet<int32> CurTriangles;
531 Вызывает FromSelection.ProcessByTriangleID(ReadMesh, [&CurTriangles](int32 TriangleID) { CurTriangles.Add(TriangleID); })
535 Вызывает FromSelection.ProcessByEdgeID(ReadMesh, [&CurTriangles, &ReadMesh, &NewSelection](int32 EdgeID) { FIndex2i EdgeT = ReadMesh.GetEdgeT(EdgeID); if (CurTriangles.Contains(EdgeT.A) && (EdgeT.B == FDynamicMesh3::InvalidID || CurTriangles.Contains(EdgeT.B))) { ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewSelection](FMeshTriEdgeID TriEdgeID) { NewSelection.Selection.Add(TriEdgeID.Encoded()); }); } })
```

<a id="sym-648237"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51a02::__anonb15e97f51b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 532 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51a02::__anonb15e97f51b02(int32 TriangleID)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [&CurTriangles]
533 Вызывает CurTriangles.Add(TriangleID)
```

<a id="sym-648238"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51a02::__anonb15e97f51c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 536 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51a02::__anonb15e97f51c02(int32 EdgeID)
```

Лямбда AST · строки 536–545

```
535 Захват лямбды — [&CurTriangles, &ReadMesh, &NewSelection]
537 Объявляет — FIndex2i EdgeT = ReadMesh.GetEdgeT(EdgeID);
538 Если (CurTriangles.Contains(EdgeT.A) && (EdgeT.B == FDynamicMesh3::InvalidID || CurTriangles.Contains(EdgeT.B)))
540   Вызывает ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewSelection](FMeshTriEdgeID TriEdgeID) { NewSelection.Selection.Add(TriEdgeID.Encoded()); })
```

<a id="sym-648239"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51a02::__anonb15e97f51c02::__anonb15e97f51d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 541 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51a02::__anonb15e97f51c02::__anonb15e97f51d02(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — [&NewSelection]
542 Вызывает NewSelection.Selection.Add(TriEdgeID.Encoded())
```

<a id="sym-648240"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 563 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51e02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 563–567

```
562 Захват лямбды — [&FromSelection, &NewSelection]
564 Вызывает FromSelection.ProcessByTriangleID(ReadMesh, [&NewSelection](int32 TriangleID) { NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded()); })
```

<a id="sym-648241"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51e02::__anonb15e97f51f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 564 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f51e02::__anonb15e97f51f02(int32 TriangleID)
```

Лямбда AST · строки 564–566

```
564 Захват лямбды — [&NewSelection]
565 Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded())
```

<a id="sym-648242"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 572 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52002(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 572–585

```
571 Захват лямбды — [&FromSelection, &NewSelection]
574 Объявляет — TSet<int32> CurVertices;
575 Вызывает FromSelection.ProcessByVertexID(ReadMesh, [&CurVertices](int32 VertexID) { CurVertices.Add(VertexID); })
578 Вызывает FromSelection.ProcessByTriangleID(ReadMesh, [&CurVertices, &NewSelection, &ReadMesh](int32 TriangleID) { FIndex3i Triangle = ReadMesh.GetTriangle(TriangleID); if (CurVertices.Contains(Triangle.A) && CurVertices.Contains(Triangle.B) && CurVertices.Contains(Triangle.C)) { NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded()); } })
```

<a id="sym-648243"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52002::__anonb15e97f52102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 575 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52002::__anonb15e97f52102(int32 VertexID)
```

Лямбда AST · строки 575–577

```
575 Захват лямбды — [&CurVertices]
576 Вызывает CurVertices.Add(VertexID)
```

<a id="sym-648244"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52002::__anonb15e97f52202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 578 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52002::__anonb15e97f52202(int32 TriangleID)
```

Лямбда AST · строки 578–584

```
578 Захват лямбды — [&CurVertices, &NewSelection, &ReadMesh]
579 Объявляет — FIndex3i Triangle = ReadMesh.GetTriangle(TriangleID);
580 Если (CurVertices.Contains(Triangle.A) && CurVertices.Contains(Triangle.B) && CurVertices.Contains(Triangle.C))
582   Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded())
```

<a id="sym-648245"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 590 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 590–602

```
589 Захват лямбды — [&FromSelection, &NewSelection]
591 Объявляет — TSet<int32> CurEdges;
592 Вызывает FromSelection.ProcessByEdgeID(ReadMesh, [&CurEdges](int32 EdgeID) { CurEdges.Add(EdgeID); })
595 Вызывает FromSelection.ProcessByTriangleID(ReadMesh, [&ReadMesh, &CurEdges, &NewSelection](int32 TriangleID) { FIndex3i TriangleEdges = ReadMesh.GetTriEdges(TriangleID); if (CurEdges.Contains(TriangleEdges.A) && CurEdges.Contains(TriangleEdges.B) && CurEdges.Contains(TriangleEdges.C)) { NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded()); } })
```

<a id="sym-648246"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52302::__anonb15e97f52402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 592 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52302::__anonb15e97f52402(int32 EdgeID)
```

Лямбда AST · строки 592–594

```
592 Захват лямбды — [&CurEdges]
593 Вызывает CurEdges.Add(EdgeID)
```

<a id="sym-648247"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52302::__anonb15e97f52502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 595 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52302::__anonb15e97f52502(int32 TriangleID)
```

Лямбда AST · строки 595–601

```
595 Захват лямбды — [&ReadMesh, &CurEdges, &NewSelection]
596 Объявляет — FIndex3i TriangleEdges = ReadMesh.GetTriEdges(TriangleID);
597 Если (CurEdges.Contains(TriangleEdges.A) && CurEdges.Contains(TriangleEdges.B) && CurEdges.Contains(TriangleEdges.C))
599   Вызывает NewSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded())
```

<a id="sym-648248"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 617 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52602(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 617–621

```
616 Захват лямбды — [&]
618 Вызывает FromSelection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { UniqueGroupIDs.Add(ReadMesh.GetTriangleGroup(TriangleID)); })
```

<a id="sym-648249"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52602::__anonb15e97f52702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 618 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52602::__anonb15e97f52702(int32 TriangleID)
```

Лямбда AST · строки 618–620

```
618 Захват лямбды — [&]
619 Вызывает UniqueGroupIDs.Add(ReadMesh.GetTriangleGroup(TriangleID))
```

<a id="sym-648250"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 628 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52802(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 628–652

```
627 Захват лямбды — [&]
632 Объявляет — TSet<int32> AllTriangles;
633 Вызывает FromSelection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { AllTriangles.Add(TriangleID); UniqueGroupIDs.Add(ReadMesh.GetTriangleGroup(TriangleID)); })
639 Объявляет — TSet<int32> FailGroups;
640 Перебор — for (int32 TriangleID : ReadMesh.TriangleIndicesItr())
642   Объявляет — int32 GroupID = ReadMesh.GetTriangleGroup(TriangleID);
643   Если (UniqueGroupIDs.Contains(GroupID) && AllTriangles.Contains(TriangleID) == false)
645     Вызывает FailGroups.Add(GroupID)
648 Перебор — for (int32 GroupID : FailGroups)
650   Вызывает UniqueGroupIDs.Remove(GroupID)
```

<a id="sym-648251"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52802::__anonb15e97f52902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 633 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection::__anonb15e97f52802::__anonb15e97f52902(int32 TriangleID)
```

Лямбда AST · строки 633–636

```
633 Захват лямбды — [&]
634 Вызывает AllTriangles.Add(TriangleID)
635 Вызывает UniqueGroupIDs.Add(ReadMesh.GetTriangleGroup(TriangleID))
```

<a id="sym-648252"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexArrayToMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 662 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexArrayToMeshSelection(UDynamicMesh * TargetMesh,const TArray<int32> & IndexArray,EGeometryScriptMeshSelectionType SelectionType,FGeometryScriptMeshSelection & SelectionOut)
```

AST · строки 662–726

```
668 Если (TargetMesh == nullptr)
670   Вызывает UE_LOGF(LogGeometry, Warning, "ConvertIndexArrayToMeshSelection: TargetMesh is Null")
671   Возвращает TargetMesh
674 Объявляет — FGeometrySelection GeoSelection;
676 Выбор ветви — switch (SelectionType)
678   Ветка EGeometryScriptMeshSelectionType::Triangles
679     Перебор — for (int32 tid : IndexArray)
681       Вызывает GeoSelection.Selection.Add( FGeoSelectionID::MeshTriangle(tid).Encoded() )
683     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle)
684     Выходит из ближайшего цикла или switch — break;
686   Ветка EGeometryScriptMeshSelectionType::Vertices
687     Перебор — for (int32 vid : IndexArray)
689       Вызывает GeoSelection.Selection.Add( FGeoSelectionID::MeshVertex(vid).Encoded() )
691     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle)
692     Выходит из ближайшего цикла или switch — break;
694   Ветка EGeometryScriptMeshSelectionType::Edges
695     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
696     Вызывает TargetMesh->ProcessMesh([&GeoSelection, &IndexArray](const FDynamicMesh3& Mesh) { for (int32 EID : IndexArray) { Mesh.EnumerateTriEdgeIDsFromEdgeID(EID, [&GeoSelection](FMeshTriEdgeID TriEdgeID) { GeoSelection.Selection.Add(TriEdgeID.Encoded()); }); } })
706     Выходит из ближайшего цикла или switch — break;
708   Ветка EGeometryScriptMeshSelectionType::Polygroups
709     Перебор — for (int32 gid : IndexArray)
711       Объявляет — FGeoSelectionID HackGroupFace;
712       Записывает в HackGroupFace.TopologyID значение (uint32)gid
713       Записывает в HackGroupFace.GeometryID значение 0xFFFFFFFFu
714       Вызывает GeoSelection.Selection.Add( HackGroupFace.Encoded() )
716     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Polygroup)
717     Выходит из ближайшего цикла или switch — break;
719   Ветка default
720     Вызывает ensureMsgf(false, TEXT("Unhandled mesh selection type"))
724 Вызывает SelectionOut.SetSelection(MoveTemp(GeoSelection))
725 Возвращает TargetMesh
```

<a id="sym-648253"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexArrayToMeshSelection::__anonb15e97f52a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 697 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexArrayToMeshSelection::__anonb15e97f52a02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 697–705

```
696 Захват лямбды — [&GeoSelection, &IndexArray]
698 Перебор — for (int32 EID : IndexArray)
700   Вызывает Mesh.EnumerateTriEdgeIDsFromEdgeID(EID, [&GeoSelection](FMeshTriEdgeID TriEdgeID) { GeoSelection.Selection.Add(TriEdgeID.Encoded()); })
```

<a id="sym-648254"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexArrayToMeshSelection::__anonb15e97f52a02::__anonb15e97f52b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 701 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexArrayToMeshSelection::__anonb15e97f52a02::__anonb15e97f52b02(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 701–703

```
700 Захват лямбды — [&GeoSelection]
702 Вызывает GeoSelection.Selection.Add(TriEdgeID.Encoded())
```

<a id="sym-648255"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexSetToMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 730 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexSetToMeshSelection(UDynamicMesh * TargetMesh,const TSet<int32> & IndexSet,EGeometryScriptMeshSelectionType SelectionType,FGeometryScriptMeshSelection & SelectionOut)
```

AST · строки 730–794

```
736 Если (TargetMesh == nullptr)
738   Вызывает UE_LOGF(LogGeometry, Warning, "ConvertIndexSetToMeshSelection: TargetMesh is Null")
739   Возвращает TargetMesh
742 Объявляет — FGeometrySelection GeoSelection;
744 Выбор ветви — switch (SelectionType)
746   Ветка EGeometryScriptMeshSelectionType::Triangles
747     Перебор — for (int32 tid : IndexSet)
749       Вызывает GeoSelection.Selection.Add( FGeoSelectionID::MeshTriangle(tid).Encoded() )
751     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle)
752     Выходит из ближайшего цикла или switch — break;
754   Ветка EGeometryScriptMeshSelectionType::Vertices
755     Перебор — for (int32 vid : IndexSet)
757       Вызывает GeoSelection.Selection.Add( FGeoSelectionID::MeshVertex(vid).Encoded() )
759     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle)
760     Выходит из ближайшего цикла или switch — break;
762   Ветка EGeometryScriptMeshSelectionType::Edges
763     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
764     Вызывает TargetMesh->ProcessMesh([&GeoSelection, &IndexSet](const FDynamicMesh3& Mesh) { for (int32 EID : IndexSet) { Mesh.EnumerateTriEdgeIDsFromEdgeID(EID, [&GeoSelection](FMeshTriEdgeID TriEdgeID) { GeoSelection.Selection.Add(TriEdgeID.Encoded()); }); } })
774     Выходит из ближайшего цикла или switch — break;
776   Ветка EGeometryScriptMeshSelectionType::Polygroups
777     Перебор — for (int32 gid : IndexSet)
779       Объявляет — FGeoSelectionID HackGroupFace;
780       Записывает в HackGroupFace.TopologyID значение (uint32)gid
781       Записывает в HackGroupFace.GeometryID значение 0xFFFFFFFFu
782       Вызывает GeoSelection.Selection.Add( HackGroupFace.Encoded() )
784     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Polygroup)
786     Выходит из ближайшего цикла или switch — break;
788   Ветка default
789     Вызывает ensureMsgf(false, TEXT("Unhandled mesh selection type"))
792 Вызывает SelectionOut.SetSelection(MoveTemp(GeoSelection))
793 Возвращает TargetMesh
```

<a id="sym-648256"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexSetToMeshSelection::__anonb15e97f52c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 765 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexSetToMeshSelection::__anonb15e97f52c02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 765–773

```
764 Захват лямбды — [&GeoSelection, &IndexSet]
766 Перебор — for (int32 EID : IndexSet)
768   Вызывает Mesh.EnumerateTriEdgeIDsFromEdgeID(EID, [&GeoSelection](FMeshTriEdgeID TriEdgeID) { GeoSelection.Selection.Add(TriEdgeID.Encoded()); })
```

<a id="sym-648257"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexSetToMeshSelection::__anonb15e97f52c02::__anonb15e97f52d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 769 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexSetToMeshSelection::__anonb15e97f52c02::__anonb15e97f52d02(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 769–771

```
768 Захват лямбды — [&GeoSelection]
770 Вызывает GeoSelection.Selection.Add(TriEdgeID.Encoded())
```

<a id="sym-648258"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 797 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexArray(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,TArray<int32> & IndexArray,EGeometryScriptMeshSelectionType & SelectionType)
```

AST · строки 797–816

```
803 Если (TargetMesh == nullptr)
805   Вызывает UE_LOGF(LogGeometry, Warning, "ConvertMeshSelectionToIndexArray: TargetMesh is Null")
806   Возвращает TargetMesh
809 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& Mesh) { Selection.ConvertToMeshIndexArray(Mesh, IndexArray); SelectionType = Selection.GetSelectionType(); })
815 Возвращает TargetMesh
```

<a id="sym-648259"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexArray::__anonb15e97f52e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 810 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexArray::__anonb15e97f52e02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 810–813

```
809 Захват лямбды — [&]
811 Вызывает Selection.ConvertToMeshIndexArray(Mesh, IndexArray)
812 Записывает в SelectionType значение Selection.GetSelectionType()
```

<a id="sym-648260"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexListToMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 820 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexListToMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptIndexList IndexList,EGeometryScriptMeshSelectionType SelectionType,FGeometryScriptMeshSelection & SelectionOut)
```

AST · строки 820–883

```
826 Если (TargetMesh == nullptr)
828   Вызывает UE_LOGF(LogGeometry, Warning, "ConvertIndexListToMeshSelection: TargetMesh is Null")
829   Возвращает TargetMesh
831 Если (IndexList.IndexType == EGeometryScriptIndexType::Any)
833   Вызывает UE_LOGF(LogGeometry, Warning, "ConvertIndexListToMeshSelection: IndexList has type Any, cannot convert")
834   Возвращает TargetMesh
837 Объявляет — EGeometryScriptMeshSelectionType InitialType;
838 Если (FGeometryScriptMeshSelection::ConvertIndexTypeToSelectionType(IndexList.IndexType, InitialType))
840   Если (SelectionType == InitialType)
842     Вызывает ConvertIndexArrayToMeshSelection(TargetMesh, *IndexList.List, InitialType, SelectionOut)
844   Иначе
846     Объявляет — FGeometryScriptMeshSelection TempSelection;
847     Вызывает ConvertIndexArrayToMeshSelection(TargetMesh, *IndexList.List, InitialType, TempSelection)
848     Вызывает ConvertMeshSelection(TargetMesh, TempSelection, SelectionOut, SelectionType, true)
851 Иначе
851   Если (IndexList.IndexType == EGeometryScriptIndexType::MaterialID)
853     Объявляет — TArray<int32> Triangles;
854     Объявляет — const TArray<int32>& MaterialIDSelection = *IndexList.List;
855     Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (ReadMesh.HasAttributes() && ReadMesh.Attributes()->HasMaterialID()) { const FDynamicMeshMaterialAttribute* MaterialIDs = ReadMesh.Attributes()->GetMaterialID(); for (int32 tid : ReadMesh.TriangleIndicesItr()) { if (MaterialIDSelection.Contains(MaterialIDs->GetValue(tid))) { Triangles.Add(tid); } } } })
870     Если (SelectionType == EGeometryScriptMeshSelectionType::Triangles)
872       Вызывает ConvertIndexArrayToMeshSelection(TargetMesh, Triangles, EGeometryScriptMeshSelectionType::Triangles, SelectionOut)
874     Иначе
876       Объявляет — FGeometryScriptMeshSelection TempSelection;
877       Вызывает ConvertIndexArrayToMeshSelection(TargetMesh, Triangles, EGeometryScriptMeshSelectionType::Triangles, TempSelection)
878       Вызывает ConvertMeshSelection(TargetMesh, TempSelection, SelectionOut, SelectionType, true)
882 Возвращает TargetMesh
```

<a id="sym-648261"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexListToMeshSelection::__anonb15e97f52f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 856 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexListToMeshSelection::__anonb15e97f52f02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 856–868

```
855 Захват лямбды — [&]
857 Если (ReadMesh.HasAttributes() && ReadMesh.Attributes()->HasMaterialID())
859   Объявляет — const FDynamicMeshMaterialAttribute* MaterialIDs = ReadMesh.Attributes()->GetMaterialID();
860   Перебор — for (int32 tid : ReadMesh.TriangleIndicesItr())
862     Если (MaterialIDSelection.Contains(MaterialIDs->GetValue(tid)))
864       Вызывает Triangles.Add(tid)
```

<a id="sym-648262"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 888 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexList(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptIndexList & IndexList,EGeometryScriptIndexType & ResultType,EGeometryScriptIndexType ConvertToType)
```

AST · строки 888–917

```
895 Если (TargetMesh == nullptr)
897   Вызывает UE_LOGF(LogGeometry, Warning, "ConvertMeshSelectionToIndexList: TargetMesh is Null")
898   Возвращает TargetMesh
901 Записывает в ResultType значение EGeometryScriptIndexType::Any
902 Объявляет — TArray<int32> TempArray;
903 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& Mesh) { ResultType = Selection.ConvertToMeshIndexArray(Mesh, TempArray, ConvertToType); })
908 Вызывает IndexList.Reset(ResultType)
909 Записывает в *IndexList.List значение MoveTemp(TempArray)
911 Если (ResultType == EGeometryScriptIndexType::Any)
913   Вызывает UE_LOGF(LogGeometry, Warning, "ConvertMeshSelectionToIndexList: Conversion is not currently supported")
916 Возвращает TargetMesh
```

<a id="sym-648263"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexList::__anonb15e97f53002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 904 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexList::__anonb15e97f53002(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 904–906

```
903 Захват лямбды — [&]
905 Записывает в ResultType значение Selection.ConvertToMeshIndexArray(Mesh, TempArray, ConvertToType)
```

<a id="sym-648264"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 922 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInBox(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & SelectionOut,FBox Box,EGeometryScriptMeshSelectionType SelectionType,bool bInvert,int MinNumTrianglePoints)
```

AST · строки 922–944

```
930 Если (TargetMesh == nullptr)
932   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshElementsInBox: TargetMesh is Null")
933   Возвращает TargetMesh
936 Объявляет — FAxisAlignedBox3d Container(Box);
937 Объявляет — auto ContainsFunc = [&Container, bInvert](const FVector3d& Point, const FVector3d& Normal) { return Container.Contains(Point) != bInvert; };
941 Вызывает UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest(TargetMesh, ContainsFunc, SelectionOut, SelectionType, MinNumTrianglePoints, false)
943 Возвращает TargetMesh
```

<a id="sym-648265"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInBox::__anonb15e97f53102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 938 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInBox::__anonb15e97f53102(const FVector3d& Point, const FVector3d& Normal)
```

Лямбда AST · строки 938–940

```
937 Захват лямбды — [&Container, bInvert]
939 Возвращает Container.Contains(Point) != bInvert
```

<a id="sym-648266"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInSphere

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 947 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInSphere(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & SelectionOut,FVector SphereOrigin,double SphereRadius,EGeometryScriptMeshSelectionType SelectionType,bool bInvert,int MinNumTrianglePoints)
```

AST · строки 947–972

```
956 Если (TargetMesh == nullptr)
958   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshElementsInSphere: TargetMesh is Null")
959   Возвращает TargetMesh
962 Записывает в SphereRadius значение FMathd::Clamp(SphereRadius, FMathd::Epsilon, FMathd::Sqrt(TNumericLimits<double>::Max()))
963 Объявляет — UE::Geometry::FSphere3d Container(SphereOrigin, SphereRadius);
965 Объявляет — auto ContainsFunc = [&Container, bInvert](const FVector3d& Point, const FVector3d& Normal) { return Container.Contains(Point) != bInvert; };
969 Вызывает UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest(TargetMesh, ContainsFunc, SelectionOut, SelectionType, MinNumTrianglePoints, false)
971 Возвращает TargetMesh
```

<a id="sym-648267"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInSphere::__anonb15e97f53202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 966 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInSphere::__anonb15e97f53202(const FVector3d& Point, const FVector3d& Normal)
```

Лямбда AST · строки 966–968

```
965 Захват лямбды — [&Container, bInvert]
967 Возвращает Container.Contains(Point) != bInvert
```

<a id="sym-648268"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsWithPlane

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 976 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsWithPlane(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & SelectionOut,FVector PlaneOrigin,FVector PlaneNormal,EGeometryScriptMeshSelectionType SelectionType,bool bInvert,int MinNumTrianglePoints)
```

AST · строки 976–1000

```
985 Если (TargetMesh == nullptr)
987   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshElementsWithPlane: TargetMesh is Null")
988   Возвращает TargetMesh
991 Записывает в PlaneNormal значение Normalized(PlaneNormal)
992 Объявляет — auto ContainsFunc = [&PlaneOrigin, &PlaneNormal, bInvert](const FVector3d& Point, const FVector3d& Normal) { bool bContains = (Point - PlaneOrigin).Dot(PlaneNormal) >= 0; return bContains != bInvert; };
997 Вызывает UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest(TargetMesh, ContainsFunc, SelectionOut, SelectionType, MinNumTrianglePoints, false)
999 Возвращает TargetMesh
```

<a id="sym-648269"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsWithPlane::__anonb15e97f53302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 993 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsWithPlane::__anonb15e97f53302(const FVector3d& Point, const FVector3d& Normal)
```

Лямбда AST · строки 993–996

```
992 Захват лямбды — [&PlaneOrigin, &PlaneNormal, bInvert]
994 Объявляет — bool bContains = (Point - PlaneOrigin).Dot(PlaneNormal) >= 0;
995 Возвращает bContains != bInvert
```

<a id="sym-648270"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByNormalAngle

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1004 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByNormalAngle(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & SelectionOut,FVector PlaneNormal,double MaxAngleDeg,EGeometryScriptMeshSelectionType SelectionType,bool bInvert,int MinNumTrianglePoints)
```

AST · строки 1004–1029

```
1013 Если (TargetMesh == nullptr)
1015   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshElementsByNormalAngle: TargetMesh is Null")
1016   Возвращает TargetMesh
1019 Записывает в PlaneNormal значение Normalized(PlaneNormal)
1020 Объявляет — double CosMaxAngle = FMathd::Cos(MaxAngleDeg * FMathd::DegToRad);
1021 Объявляет — auto ContainsFunc = [&PlaneNormal, &CosMaxAngle, bInvert](const FVector3d& Point, const FVector3d& Normal) { bool bContains = PlaneNormal.Dot(Normal) >= CosMaxAngle; return bContains != bInvert; };
1026 Вызывает UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest(TargetMesh, ContainsFunc, SelectionOut, SelectionType, MinNumTrianglePoints, true)
1028 Возвращает TargetMesh
```

<a id="sym-648271"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByNormalAngle::__anonb15e97f53402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1022 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByNormalAngle::__anonb15e97f53402(const FVector3d& Point, const FVector3d& Normal)
```

Лямбда AST · строки 1022–1025

```
1021 Захват лямбды — [&PlaneNormal, &CosMaxAngle, bInvert]
1023 Объявляет — bool bContains = PlaneNormal.Dot(Normal) >= CosMaxAngle;
1024 Возвращает bContains != bInvert
```

<a id="sym-648272"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSharpEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1031 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSharpEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & SelectionOut,double MinAngleDeg)
```

AST · строки 1031–1058

```
1036 Если (TargetMesh == nullptr)
1038   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshSharpEdges: TargetMesh is Null")
1039   Возвращает TargetMesh
1042 Объявляет — double CosThresh = FMath::Cos(FMathd::DegToRad * MinAngleDeg);
1043 Вызывает TargetMesh->ProcessMesh([&SelectionOut, CosThresh](const FDynamicMesh3& Mesh) { UE::MeshSelectionLocals::SelectEdgesWithFilter(Mesh, SelectionOut, [CosThresh, &Mesh](int32 EID) { FIndex2i EdgeT = Mesh.GetEdgeT(EID); if (EdgeT.B == INDEX_NONE) { return false; } FVector3d NormalA = Mesh.GetTriNormal(EdgeT.A); FVector3d NormalB = Mesh.GetTriNormal(EdgeT.B); return NormalA.Dot(NormalB) <= CosThresh; }); })
1057 Возвращает TargetMesh
```

<a id="sym-648273"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSharpEdges::__anonb15e97f53502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1044 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSharpEdges::__anonb15e97f53502(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1044–1056

```
1043 Захват лямбды — [&SelectionOut, CosThresh]
1045 Вызывает UE::MeshSelectionLocals::SelectEdgesWithFilter(Mesh, SelectionOut, [CosThresh, &Mesh](int32 EID) { FIndex2i EdgeT = Mesh.GetEdgeT(EID); if (EdgeT.B == INDEX_NONE) { return false; } FVector3d NormalA = Mesh.GetTriNormal(EdgeT.A); FVector3d NormalB = Mesh.GetTriNormal(EdgeT.B); return NormalA.Dot(NormalB) <= CosThresh; })
```

<a id="sym-648274"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSharpEdges::__anonb15e97f53502::__anonb15e97f53602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1046 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSharpEdges::__anonb15e97f53502::__anonb15e97f53602(int32 EID)
```

Лямбда AST · строки 1046–1055

```
1045 Захват лямбды — [CosThresh, &Mesh]
1047 Объявляет — FIndex2i EdgeT = Mesh.GetEdgeT(EID);
1048 Если (EdgeT.B == INDEX_NONE)
1050   Возвращает false
1052 Объявляет — FVector3d NormalA = Mesh.GetTriNormal(EdgeT.A);
1053 Объявляет — FVector3d NormalB = Mesh.GetTriNormal(EdgeT.B);
1054 Возвращает NormalA.Dot(NormalB) <= CosThresh
```

<a id="sym-648275"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSplitNormalEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1060 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSplitNormalEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & SelectionOut)
```

AST · строки 1060–1090

```
1064 Если (TargetMesh == nullptr)
1066   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshSplitNormalEdges: TargetMesh is Null")
1067   Возвращает TargetMesh
1070 Вызывает TargetMesh->ProcessMesh([&SelectionOut](const FDynamicMesh3& Mesh) { if (!Mesh.HasAttributes() || !Mesh.Attributes()->PrimaryNormals()) { UE_LOGF(LogGeometry, Warning, "SelectMeshSplitNormalEdges: TargetMesh does has no normals attribute"); return; } const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals(); UE::MeshSelectionLocals::SelectEdgesWithFilter(Mesh, SelectionOut, [&Mesh, Normals](int32 EID) { FIndex2i EdgeT = Mesh.GetEdgeT(EID); // boundary edges are not split normal edges, but the overlay will consider them as seams, so handle them here if (EdgeT.B == INDEX_NONE) { return false; } return Normals->IsSeamEdge(EID); }); })
1089 Возвращает TargetMesh
```

<a id="sym-648276"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSplitNormalEdges::__anonb15e97f53702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1071 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSplitNormalEdges::__anonb15e97f53702(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1071–1088

```
1070 Захват лямбды — [&SelectionOut]
1072 Если (!Mesh.HasAttributes() || !Mesh.Attributes()->PrimaryNormals())
1074   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshSplitNormalEdges: TargetMesh does has no normals attribute")
1075   Завершает вызов без значения
1077 Объявляет — const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals();
1078 Вызывает UE::MeshSelectionLocals::SelectEdgesWithFilter(Mesh, SelectionOut, [&Mesh, Normals](int32 EID) { FIndex2i EdgeT = Mesh.GetEdgeT(EID); // boundary edges are not split normal edges, but the overlay will consider them as seams, so handle them here if (EdgeT.B == INDEX_NONE) { return false; } return Normals->IsSeamEdge(EID); })
```

<a id="sym-648277"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSplitNormalEdges::__anonb15e97f53702::__anonb15e97f53802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1079 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSplitNormalEdges::__anonb15e97f53702::__anonb15e97f53802(int32 EID)
```

Лямбда AST · строки 1079–1087

```
1078 Захват лямбды — [&Mesh, Normals]
1080 Объявляет — FIndex2i EdgeT = Mesh.GetEdgeT(EID);
1082 Если (EdgeT.B == INDEX_NONE)
1084   Возвращает false
1086 Возвращает Normals->IsSeamEdge(EID)
```

<a id="sym-648278"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshBoundaryEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1092 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshBoundaryEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & SelectionOut)
```

AST · строки 1092–1117

```
1096 Если (TargetMesh == nullptr)
1098   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshBoundaryEdges: TargetMesh is Null")
1099   Возвращает TargetMesh
1102 Объявляет — FGeometrySelection GeoSelection;
1103 Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
1104 Вызывает TargetMesh->ProcessMesh([&GeoSelection](const FDynamicMesh3& Mesh) { for (int32 EID : Mesh.EdgeIndicesItr()) { FIndex2i EdgeT = Mesh.GetEdgeT(EID); if (EdgeT.B == INDEX_NONE) { GeoSelection.Selection.Add(Mesh.GetTriEdgeIDFromEdgeID(EID).Encoded()); } } })
1115 Вызывает SelectionOut.SetSelection(MoveTemp(GeoSelection))
1116 Возвращает TargetMesh
```

<a id="sym-648279"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshBoundaryEdges::__anonb15e97f53902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1105 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshBoundaryEdges::__anonb15e97f53902(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1105–1114

```
1104 Захват лямбды — [&GeoSelection]
1106 Перебор — for (int32 EID : Mesh.EdgeIndicesItr())
1108   Объявляет — FIndex2i EdgeT = Mesh.GetEdgeT(EID);
1109   Если (EdgeT.B == INDEX_NONE)
1111     Вызывает GeoSelection.Selection.Add(Mesh.GetTriEdgeIDFromEdgeID(EID).Encoded())
```

<a id="sym-648280"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectSelectionBoundaryEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1119 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectSelectionBoundaryEdges(UDynamicMesh * TargetMesh,const FGeometryScriptMeshSelection & RegionSelection,FGeometryScriptMeshSelection & SelectionOut,bool bExcludeMeshBoundaryEdges)
```

AST · строки 1119–1163

```
1126 Если (TargetMesh == nullptr)
1128   Вызывает UE_LOGF(LogGeometry, Warning, "SelectSelectionBoundaryEdges: TargetMesh is Null")
1129   Возвращает TargetMesh
1132 Объявляет — FGeometrySelection GeoSelection;
1133 Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
1134 Вызывает TargetMesh->ProcessMesh([&GeoSelection, &RegionSelection, bExcludeMeshBoundaryEdges](const FDynamicMesh3& Mesh) { TSet<int32> TriSel; RegionSelection.ProcessByTriangleID(Mesh, [&TriSel](int32 TID) { TriSel.Add(TID); }); for (int32 TID : TriSel) { FIndex3i TriEdges = Mesh.GetTriEdges(TID); FIndex3i NbrTris = Mesh.GetTriNeighbourTris(TID); for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx) { if (NbrTris[SubIdx] == INDEX_NONE) { if (!bExcludeMeshBoundaryEdges) { GeoSelection.Selection.Add(Mesh.GetTriEdgeIDFromEdgeID(TriEdges[SubIdx]).Encoded()); } } else if (!TriSel.Contains(NbrTris[SubIdx])) { Mesh.EnumerateTriEdgeIDsFromEdgeID(TriEdges[SubIdx], [&GeoSelection](FMeshTriEdgeID TriEdgeID) { GeoSelection.Selection.Add(TriEdgeID.Encoded()); }); } } } })
1161 Вызывает SelectionOut.SetSelection(MoveTemp(GeoSelection))
1162 Возвращает TargetMesh
```

<a id="sym-648281"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectSelectionBoundaryEdges::__anonb15e97f53a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1135 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectSelectionBoundaryEdges::__anonb15e97f53a02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1135–1160

```
1134 Захват лямбды — [&GeoSelection, &RegionSelection, bExcludeMeshBoundaryEdges]
1136 Объявляет — TSet<int32> TriSel;
1137 Вызывает RegionSelection.ProcessByTriangleID(Mesh, [&TriSel](int32 TID) { TriSel.Add(TID); })
1138 Перебор — for (int32 TID : TriSel)
1140   Объявляет — FIndex3i TriEdges = Mesh.GetTriEdges(TID);
1141   Объявляет — FIndex3i NbrTris = Mesh.GetTriNeighbourTris(TID);
1142   Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
1144     Если (NbrTris[SubIdx] == INDEX_NONE)
1146       Если (!bExcludeMeshBoundaryEdges)
1148         Вызывает GeoSelection.Selection.Add(Mesh.GetTriEdgeIDFromEdgeID(TriEdges[SubIdx]).Encoded())
1151     Иначе
1151       Если (!TriSel.Contains(NbrTris[SubIdx]))
1153         Вызывает Mesh.EnumerateTriEdgeIDsFromEdgeID(TriEdges[SubIdx], [&GeoSelection](FMeshTriEdgeID TriEdgeID) { GeoSelection.Selection.Add(TriEdgeID.Encoded()); })
```

<a id="sym-648282"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectSelectionBoundaryEdges::__anonb15e97f53a02::__anonb15e97f53b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1137 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectSelectionBoundaryEdges::__anonb15e97f53a02::__anonb15e97f53b02(int32 TID)
```

Лямбда AST · строки 1137–1137

```
1137 Захват лямбды — [&TriSel]
1137 Вызывает TriSel.Add(TID)
```

<a id="sym-648283"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectSelectionBoundaryEdges::__anonb15e97f53a02::__anonb15e97f53c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1154 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectSelectionBoundaryEdges::__anonb15e97f53a02::__anonb15e97f53c02(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 1154–1156

```
1153 Захват лямбды — [&GeoSelection]
1155 Вызывает GeoSelection.Selection.Add(TriEdgeID.Encoded())
```

<a id="sym-648284"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshUVSeamEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1165 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshUVSeamEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & SelectionOut,int32 UVChannel,bool & bHaveValidUVs,bool bExcludeMeshBoundaryEdges)
```

AST · строки 1165–1193

```
1171 Записывает в bHaveValidUVs значение false
1172 Вызывает SelectionOut.ClearSelection()
1173 Если (TargetMesh == nullptr)
1175   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshUVSeamEdges: TargetMesh is Null")
1176   Возвращает TargetMesh
1179 Вызывает TargetMesh->ProcessMesh([&SelectionOut, UVChannel, &bHaveValidUVs, bExcludeMeshBoundaryEdges](const FDynamicMesh3& Mesh) { if (!Mesh.HasAttributes() || !Mesh.Attributes()->GetUVLayer(UVChannel)) { return; } bHaveValidUVs = true; const FDynamicMeshUVOverlay* UVLayer = Mesh.Attributes()->GetUVLayer(UVChannel); UE::MeshSelectionLocals::SelectEdgesWithFilter(Mesh, SelectionOut, [UVLayer](int32 EID) { return UVLayer->IsSeamEdge(EID); }, bExcludeMeshBoundaryEdges); })
1192 Возвращает TargetMesh
```

<a id="sym-648285"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshUVSeamEdges::__anonb15e97f53d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1180 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshUVSeamEdges::__anonb15e97f53d02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1180–1191

```
1179 Захват лямбды — [&SelectionOut, UVChannel, &bHaveValidUVs, bExcludeMeshBoundaryEdges]
1181 Если (!Mesh.HasAttributes() || !Mesh.Attributes()->GetUVLayer(UVChannel))
1183   Завершает вызов без значения
1185 Записывает в bHaveValidUVs значение true
1186 Объявляет — const FDynamicMeshUVOverlay* UVLayer = Mesh.Attributes()->GetUVLayer(UVChannel);
1187 Вызывает UE::MeshSelectionLocals::SelectEdgesWithFilter(Mesh, SelectionOut, [UVLayer](int32 EID) { return UVLayer->IsSeamEdge(EID); }, bExcludeMeshBoundaryEdges)
```

<a id="sym-648286"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshUVSeamEdges::__anonb15e97f53d02::__anonb15e97f53e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1188 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshUVSeamEdges::__anonb15e97f53d02::__anonb15e97f53e02(int32 EID)
```

Лямбда AST · строки 1188–1190

```
1187 Захват лямбды — [UVLayer]
1189 Возвращает UVLayer->IsSeamEdge(EID)
```

<a id="sym-648287"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshPolyGroupBoundaryEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1195 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshPolyGroupBoundaryEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & SelectionOut,FGeometryScriptGroupLayer GroupLayer,bool bExcludeMeshBoundaryEdges)
```

AST · строки 1195–1240

```
1201 Вызывает SelectionOut.ClearSelection()
1202 Если (TargetMesh == nullptr)
1204   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshPolyGroupBoundaryEdges: TargetMesh is Null")
1205   Возвращает TargetMesh
1208 Вызывает TargetMesh->ProcessMesh([&SelectionOut, GroupLayer, bExcludeMeshBoundaryEdges](const FDynamicMesh3& Mesh) { if (GroupLayer.bDefaultLayer == true) { if (!Mesh.HasTriangleGroups()) { UE_LOGF(LogGeometry, Warning, "SelectMeshPolyGroupBoundaryEdges: Mesh does not have PolyGroups enabled"); return; } UE::MeshSelectionLocals::SelectEdgesWithFilter(Mesh, SelectionOut, [&Mesh](int32 EID) { FIndex2i EdgeT = Mesh.GetEdgeT(EID); return EdgeT.B == INDEX_NONE || Mesh.GetTriangleGroup(EdgeT.A) != Mesh.GetTriangleGroup(EdgeT.B); }, bExcludeMeshBoundaryEdges); } else { if (!Mesh.HasAttributes() || Mesh.Attributes()->NumPolygroupLayers() <= GroupLayer.ExtendedLayerIndex) { UE_LOGF(LogGeometry, Warning, "SelectMeshPolyGroupBoundaryEdges: Requested Polygroup Layer (%d) not found", GroupLayer.ExtendedLayerIndex); return; } const FDynamicMeshPolygroupAttribute* PolygroupAttr = Mesh.Attributes()->GetPolygroupLayer(GroupLayer.ExtendedLayerIndex); UE::MeshSelectionLocals::SelectEdgesWithFilter(Mesh, SelectionOut, [&Mesh, PolygroupAttr](int32 EID) { FIndex2i EdgeT = Mesh.GetEdgeT(EID); return EdgeT.B == INDEX_NONE || PolygroupAttr->GetValue(EdgeT.A) != PolygroupAttr->GetValue(EdgeT.B); }, bExcludeMeshBoundaryEdges); } })
1239 Возвращает TargetMesh
```

<a id="sym-648288"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshPolyGroupBoundaryEdges::__anonb15e97f53f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1209 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshPolyGroupBoundaryEdges::__anonb15e97f53f02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1209–1238

```
1208 Захват лямбды — [&SelectionOut, GroupLayer, bExcludeMeshBoundaryEdges]
1210 Если (GroupLayer.bDefaultLayer == true)
1212   Если (!Mesh.HasTriangleGroups())
1214     Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshPolyGroupBoundaryEdges: Mesh does not have PolyGroups enabled")
1215     Завершает вызов без значения
1217   Вызывает UE::MeshSelectionLocals::SelectEdgesWithFilter(Mesh, SelectionOut, [&Mesh](int32 EID) { FIndex2i EdgeT = Mesh.GetEdgeT(EID); return EdgeT.B == INDEX_NONE || Mesh.GetTriangleGroup(EdgeT.A) != Mesh.GetTriangleGroup(EdgeT.B); }, bExcludeMeshBoundaryEdges)
1223 Иначе
1225   Если (!Mesh.HasAttributes() || Mesh.Attributes()->NumPolygroupLayers() <= GroupLayer.ExtendedLayerIndex)
1227     Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshPolyGroupBoundaryEdges: Requested Polygroup Layer (%d) not found", GroupLayer.ExtendedLayerIndex)
1228     Завершает вызов без значения
1231   Объявляет — const FDynamicMeshPolygroupAttribute* PolygroupAttr = Mesh.Attributes()->GetPolygroupLayer(GroupLayer.ExtendedLayerIndex);
1232   Вызывает UE::MeshSelectionLocals::SelectEdgesWithFilter(Mesh, SelectionOut, [&Mesh, PolygroupAttr](int32 EID) { FIndex2i EdgeT = Mesh.GetEdgeT(EID); return EdgeT.B == INDEX_NONE || PolygroupAttr->GetValue(EdgeT.A) != PolygroupAttr->GetValue(EdgeT.B); }, bExcludeMeshBoundaryEdges)
```

<a id="sym-648289"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshPolyGroupBoundaryEdges::__anonb15e97f53f02::__anonb15e97f54002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1218 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshPolyGroupBoundaryEdges::__anonb15e97f53f02::__anonb15e97f54002(int32 EID)
```

Лямбда AST · строки 1218–1221

```
1217 Захват лямбды — [&Mesh]
1219 Объявляет — FIndex2i EdgeT = Mesh.GetEdgeT(EID);
1220 Возвращает EdgeT.B == INDEX_NONE || Mesh.GetTriangleGroup(EdgeT.A) != Mesh.GetTriangleGroup(EdgeT.B)
```

<a id="sym-648290"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshPolyGroupBoundaryEdges::__anonb15e97f53f02::__anonb15e97f54102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1233 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshPolyGroupBoundaryEdges::__anonb15e97f53f02::__anonb15e97f54102(int32 EID)
```

Лямбда AST · строки 1233–1236

```
1232 Захват лямбды — [&Mesh, PolygroupAttr]
1234 Объявляет — FIndex2i EdgeT = Mesh.GetEdgeT(EID);
1235 Возвращает EdgeT.B == INDEX_NONE || PolygroupAttr->GetValue(EdgeT.A) != PolygroupAttr->GetValue(EdgeT.B)
```

<a id="sym-648291"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInsideMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1242 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInsideMesh(UDynamicMesh * TargetMesh,UDynamicMesh * SelectionMesh,FGeometryScriptMeshSelection & SelectionOut,FTransform SelectionMeshTransform,EGeometryScriptMeshSelectionType SelectionType,bool bInvert,double ShellDistance,double WindingThreshold,int MinNumTrianglePoints)
```

AST · строки 1242–1299

```
1254 Если (TargetMesh == nullptr)
1256   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshElementsInsideMesh: TargetMesh is Null")
1257   Возвращает TargetMesh
1259 Если (SelectionMesh == nullptr)
1261   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshElementsInsideMesh: SelectionMesh is Null")
1262   Возвращает TargetMesh
1264 Если (SelectionMesh == TargetMesh)
1266   Вызывает UE_LOGF(LogGeometry, Warning, "SelectMeshElementsInsideMesh: SelectionMesh == TargetMesh, this is not supported")
1268   Возвращает TargetMesh
1272 Объявляет — FTransform InvTransform = SelectionMeshTransform.Inverse();
1274 Вызывает SelectionMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { FDynamicMeshAABBTree3 Spatial(&ReadMesh, true); TFastWindingTree<FDynamicMesh3> FastWinding(&Spatial, true); auto ContainsFunc = [&Spatial, &FastWinding, InvTransform, WindingThreshold, ShellDistance, bInvert](const FVector3d& Point, const FVector3d& Normal) { FVector3d LocalPoint = InvTransform.TransformPosition(Point); bool bContains = FastWinding.IsInside(LocalPoint, WindingThreshold); if (!bContains && ShellDistance > 0) { double NearestDistSqr; int32 NearestTID = Spatial.FindNearestTriangle(LocalPoint, NearestDistSqr, IMeshSpatial::FQueryOptions(ShellDistance)); if (NearestTID >= 0 && NearestDistSqr < ShellDistance * ShellDistance) { bContains = true; } } return bContains != bInvert; }; UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest(TargetMesh, ContainsFunc, SelectionOut, SelectionType, MinNumTrianglePoints, true); })
1298 Возвращает TargetMesh
```

<a id="sym-648292"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInsideMesh::__anonb15e97f54202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1275 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInsideMesh::__anonb15e97f54202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1275–1296

```
1274 Захват лямбды — [&]
1276 Объявляет — FDynamicMeshAABBTree3 Spatial(&ReadMesh, true);
1277 Объявляет — TFastWindingTree<FDynamicMesh3> FastWinding(&Spatial, true);
1279 Объявляет — auto ContainsFunc = [&Spatial, &FastWinding, InvTransform, WindingThreshold, ShellDistance, bInvert](const FVector3d& Point, const FVector3d& Normal) { FVector3d LocalPoint = InvTransform.TransformPosition(Point); bool bContains = FastWinding.IsInside(LocalPoint, WindingThreshold); if (!bContains && ShellDistance > 0) { double NearestDistSqr; int32 NearestTID = Spatial.FindNearestTriangle(LocalPoint, NearestDistSqr, IMeshSpatial::FQueryOptions(ShellDistance)); if (NearestTID >= 0 && NearestDistSqr < ShellDistance * ShellDistance) { bContains = true; } } return bContains != bInvert; };
1294 Вызывает UE::MeshSelectionLocals::SelectMeshElementsWithContainmentTest(TargetMesh, ContainsFunc, SelectionOut, SelectionType, MinNumTrianglePoints, true)
```

<a id="sym-648293"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInsideMesh::__anonb15e97f54202::__anonb15e97f54302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1280 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInsideMesh::__anonb15e97f54202::__anonb15e97f54302(const FVector3d& Point, const FVector3d& Normal)
```

Лямбда AST · строки 1280–1293

```
1279 Захват лямбды — [&Spatial, &FastWinding, InvTransform, WindingThreshold, ShellDistance, bInvert]
1281 Объявляет — FVector3d LocalPoint = InvTransform.TransformPosition(Point);
1282 Объявляет — bool bContains = FastWinding.IsInside(LocalPoint, WindingThreshold);
1283 Если (!bContains && ShellDistance > 0)
1285   Объявляет — double NearestDistSqr;
1286   Объявляет — int32 NearestTID = Spatial.FindNearestTriangle(LocalPoint, NearestDistSqr, IMeshSpatial::FQueryOptions(ShellDistance));
1287   Если (NearestTID >= 0 && NearestDistSqr < ShellDistance * ShellDistance)
1289     Записывает в bContains значение true
1292 Возвращает bContains != bInvert
```

<a id="sym-648294"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::InvertMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1304 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::InvertMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptMeshSelection & NewSelection,bool bOnlyToConnected)
```

AST · строки 1304–1327

```
1310 Если (TargetMesh == nullptr)
1312   Вызывает UE_LOGF(LogGeometry, Warning, "InvertMeshSelection: TargetMesh is Null")
1313   Возвращает TargetMesh
1316 Если (bOnlyToConnected)
1318   Вызывает ExpandMeshSelectionToConnected(TargetMesh, Selection, NewSelection, EGeometryScriptTopologyConnectionType::Geometric)
1320 Иначе
1322   Вызывает CreateSelectAllMeshSelection(TargetMesh, NewSelection, Selection.GetSelectionType())
1324 Вызывает NewSelection.CombineSelectionInPlace(Selection, EGeometryScriptCombineSelectionMode::Subtract)
1326 Возвращает TargetMesh
```

<a id="sym-648295"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1332 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptMeshSelection & NewSelection,EGeometryScriptTopologyConnectionType ConnectionType)
```

AST · строки 1332–1429

```
1338 Если (TargetMesh == nullptr)
1340   Вызывает UE_LOGF(LogGeometry, Warning, "ExpandMeshSelectionToConnected: TargetMesh is Null")
1341   Возвращает TargetMesh
1343 Если (Selection.IsEmpty())
1345   Вызывает UE_LOGF(LogGeometry, Warning, "ExpandMeshSelectionToConnected: Initial Selection is Empty")
1346   Возвращает TargetMesh
1348 Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Vertices)
1351   Вызывает UE_LOGF(LogGeometry, Warning, "ExpandMeshSelectionToConnected: Vertex Selection currently not supported")
1352   Вызывает NewSelection.SetSelection(Selection)
1353   Возвращает TargetMesh
1355 Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Edges)
1358   Вызывает UE_LOGF(LogGeometry, Warning, "ExpandMeshSelectionToConnected: Edge Selection currently not supported")
1359   Вызывает NewSelection.SetSelection(Selection)
1360   Возвращает TargetMesh
1363 Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Polygroups && ConnectionType == EGeometryScriptTopologyConnectionType::Polygroup)
1366   Вызывает UE_LOGF(LogGeometry, Warning, "ExpandMeshSelectionToConnected: Expanding Polygroup Selection to Connected Polygroups will not change selection")
1367   Вызывает NewSelection.SetSelection(Selection)
1368   Возвращает TargetMesh
1372 Объявляет — TArray<int32> CurTriangles;
1373 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { Selection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { CurTriangles.Add(TriangleID); }); })
1378 Объявляет — TSet<int32> ResultTriangles;
1379 Если (ConnectionType == EGeometryScriptTopologyConnectionType::Geometric)
1381   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { FMeshConnectedComponents::GrowToConnectedTriangles(&ReadMesh, CurTriangles, ResultTriangles, nullptr, [](int32, int32) { return true; }); })
1386 Иначе
1386   Если (ConnectionType == EGeometryScriptTopologyConnectionType::Polygroup)
1388     Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { FMeshConnectedComponents::GrowToConnectedTriangles(&ReadMesh, CurTriangles, ResultTriangles, nullptr, [&](int32 FromTriID, int32 ToTriID) { return ReadMesh.GetTriangleGroup(FromTriID) == ReadMesh.GetTriangleGroup(ToTriID); }); })
1396   Иначе
1396     Если (ConnectionType == EGeometryScriptTopologyConnectionType::MaterialID)
1398       Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (ReadMesh.HasAttributes() && ReadMesh.Attributes()->GetMaterialID() != nullptr) { const FDynamicMeshMaterialAttribute* MaterialID = ReadMesh.Attributes()->GetMaterialID(); FMeshConnectedComponents::GrowToConnectedTriangles(&ReadMesh, CurTriangles, ResultTriangles, nullptr, [&](int32 FromTriID, int32 ToTriID) { return MaterialID->GetValue(FromTriID) == MaterialID->GetValue(ToTriID); }); } })
1411 Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Triangles)
1413   Вызывает ConvertIndexSetToMeshSelection(TargetMesh, ResultTriangles, EGeometryScriptMeshSelectionType::Triangles, NewSelection)
1415 Иначе
1417   Объявляет — TSet<int32> ResultGroupIDs;
1418   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { for (int32 tid : ResultTriangles) { ResultGroupIDs.Add(ReadMesh.GetTriangleGroup(tid)); } })
1425   Вызывает ConvertIndexSetToMeshSelection(TargetMesh, ResultGroupIDs, EGeometryScriptMeshSelectionType::Polygroups, NewSelection)
1428 Возвращает TargetMesh
```

<a id="sym-648296"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1374 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54402(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1374–1376

```
1373 Захват лямбды — [&]
1375 Вызывает Selection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { CurTriangles.Add(TriangleID); })
```

<a id="sym-648297"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54402::__anonb15e97f54502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1375 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54402::__anonb15e97f54502(int32 TriangleID)
```

Лямбда AST · строки 1375–1375

```
1375 Захват лямбды — [&]
1375 Вызывает CurTriangles.Add(TriangleID)
```

<a id="sym-648298"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1382 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54602(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1382–1384

```
1381 Захват лямбды — [&]
1383 Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(&ReadMesh, CurTriangles, ResultTriangles, nullptr, [](int32, int32) { return true; })
```

<a id="sym-648299"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54602::__anonb15e97f54702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1383 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54602::__anonb15e97f54702(int32, int32)
```

Лямбда AST · строки 1383–1383

```
1383 Захват лямбды — []
1383 Возвращает true
```

<a id="sym-648300"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1389 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54802(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1389–1394

```
1388 Захват лямбды — [&]
1390 Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(&ReadMesh, CurTriangles, ResultTriangles, nullptr, [&](int32 FromTriID, int32 ToTriID) { return ReadMesh.GetTriangleGroup(FromTriID) == ReadMesh.GetTriangleGroup(ToTriID); })
```

<a id="sym-648301"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54802::__anonb15e97f54902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1391 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54802::__anonb15e97f54902(int32 FromTriID, int32 ToTriID)
```

Лямбда AST · строки 1391–1393

```
1391 Захват лямбды — [&]
1392 Возвращает ReadMesh.GetTriangleGroup(FromTriID) == ReadMesh.GetTriangleGroup(ToTriID)
```

<a id="sym-648302"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1399 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54a02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1399–1408

```
1398 Захват лямбды — [&]
1400 Если (ReadMesh.HasAttributes() && ReadMesh.Attributes()->GetMaterialID() != nullptr)
1402   Объявляет — const FDynamicMeshMaterialAttribute* MaterialID = ReadMesh.Attributes()->GetMaterialID();
1403   Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(&ReadMesh, CurTriangles, ResultTriangles, nullptr, [&](int32 FromTriID, int32 ToTriID) { return MaterialID->GetValue(FromTriID) == MaterialID->GetValue(ToTriID); })
```

<a id="sym-648303"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54a02::__anonb15e97f54b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1404 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54a02::__anonb15e97f54b02(int32 FromTriID, int32 ToTriID)
```

Лямбда AST · строки 1404–1406

```
1404 Захват лямбды — [&]
1405 Возвращает MaterialID->GetValue(FromTriID) == MaterialID->GetValue(ToTriID)
```

<a id="sym-648304"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1419 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected::__anonb15e97f54c02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1419–1424

```
1418 Захват лямбды — [&]
1420 Перебор — for (int32 tid : ResultTriangles)
1422   Вызывает ResultGroupIDs.Add(ReadMesh.GetTriangleGroup(tid))
```

<a id="sym-648305"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1433 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptMeshSelection & NewSelection,int32 Iterations,bool bContract,bool bOnlyExpandToFaceNeighbours)
```

AST · строки 1433–1575

```
1441 Если (TargetMesh == nullptr)
1443   Вызывает UE_LOGF(LogGeometry, Warning, "ExpandContractMeshSelection: TargetMesh is Null")
1444   Возвращает TargetMesh
1446 Если (Selection.IsEmpty())
1448   Вызывает UE_LOGF(LogGeometry, Warning, "ExpandContractMeshSelection: Initial Selection is Empty")
1449   Возвращает TargetMesh
1451 Если (Iterations <= 0)
1453   Вызывает NewSelection.SetSelection(Selection)
1454   Возвращает TargetMesh
1456 Записывает в Iterations значение FMath::Clamp(Iterations, 1, 100)
1462 Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Polygroups && Iterations > 1)
1464   Объявляет — FGeometryScriptMeshSelection CurSelection = Selection;
1465   Объявляет — FGeometryScriptMeshSelection NextSelection;
1466   Цикл — for (int32 k = 0; k < Iterations; ++k)
1468     Вызывает ExpandContractMeshSelection(TargetMesh, CurSelection, NextSelection, 1, bContract, bOnlyExpandToFaceNeighbours)
1469     Записывает в CurSelection значение NextSelection
1471   Записывает в NewSelection значение CurSelection
1472   Возвращает TargetMesh
1476 Объявляет — FGeometrySelection NewGeoSelection;
1477 Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Vertices)
1479   Вызывает NewGeoSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle)
1480   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { FMeshVertexSelection VtxSelection(&ReadMesh); Selection.ProcessByVertexID(ReadMesh, [&](int32 VertexID) { VtxSelection.Select(VertexID); } ); if (bContract) { VtxSelection.ContractByBorderVertices(Iterations); } else { VtxSelection.ExpandToOneRingNeighbours(Iterations); } for (int32 VertexID : VtxSelection) { NewGeoSelection.Selection.Add(FGeoSelectionID::MeshVertex(VertexID).Encoded()); } })
1498 Иначе
1498   Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Edges)
1500     Вызывает NewGeoSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
1502     Вызывает TargetMesh->ProcessMesh([&Selection, &NewGeoSelection, bContract, Iterations](const FDynamicMesh3& ReadMesh) { FMeshEdgeSelection EdgeSelection(&ReadMesh); Selection.ProcessByEdgeID(ReadMesh, [&EdgeSelection](int32 EdgeID) { EdgeSelection.Select(EdgeID); }); if (bContract) { EdgeSelection.ContractByBorderEdges(Iterations); } else { EdgeSelection.ExpandToOneRingNeighbors(Iterations); } for (int32 EdgeID : EdgeSelection) { ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewGeoSelection](FMeshTriEdgeID TriEdgeID) { NewGeoSelection.Selection.Add(TriEdgeID.Encoded()); }); } })
1523   Иначе
1525     Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { FMeshFaceSelection TriSelection(&ReadMesh); Selection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { TriSelection.Select(TriangleID); }); if (bContract) { TriSelection.ContractBorderByOneRingNeighbours(Iterations, true); } else { if (bOnlyExpandToFaceNeighbours) { TriSelection.ExpandToFaceNeighbours(Iterations); } else { TriSelection.ExpandToOneRingNeighbours(Iterations); } } if (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Triangles) { NewGeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle); for (int32 TriangleID : TriSelection) { NewGeoSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded()); } } else { NewGeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Polygroup); TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { TSet<int32> UniqueGroupIDs; for (int32 tid : TriSelection) { int32 GroupID = ReadMesh.GetTriangleGroup(tid); if (UniqueGroupIDs.Contains(GroupID) == false) { NewGeoSelection.Selection.Add(FGeoSelectionID::GroupFace(tid, GroupID).Encoded()); } } }); } })
1572 Вызывает NewSelection.SetSelection(MoveTemp(NewGeoSelection))
1574 Возвращает TargetMesh
```

<a id="sym-648306"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f54d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1481 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f54d02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1481–1496

```
1480 Захват лямбды — [&]
1482 Объявляет — FMeshVertexSelection VtxSelection(&ReadMesh);
1483 Вызывает Selection.ProcessByVertexID(ReadMesh, [&](int32 VertexID) { VtxSelection.Select(VertexID); } )
1484 Если (bContract)
1486   Вызывает VtxSelection.ContractByBorderVertices(Iterations)
1488 Иначе
1490   Вызывает VtxSelection.ExpandToOneRingNeighbours(Iterations)
1492 Перебор — for (int32 VertexID : VtxSelection)
1494   Вызывает NewGeoSelection.Selection.Add(FGeoSelectionID::MeshVertex(VertexID).Encoded())
```

<a id="sym-648307"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f54d02::__anonb15e97f54e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1483 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f54d02::__anonb15e97f54e02(int32 VertexID)
```

Лямбда AST · строки 1483–1483

```
1483 Захват лямбды — [&]
1483 Вызывает VtxSelection.Select(VertexID)
```

<a id="sym-648308"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f54f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1503 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f54f02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1503–1521

```
1502 Захват лямбды — [&Selection, &NewGeoSelection, bContract, Iterations]
1504 Объявляет — FMeshEdgeSelection EdgeSelection(&ReadMesh);
1505 Вызывает Selection.ProcessByEdgeID(ReadMesh, [&EdgeSelection](int32 EdgeID) { EdgeSelection.Select(EdgeID); })
1506 Если (bContract)
1508   Вызывает EdgeSelection.ContractByBorderEdges(Iterations)
1510 Иначе
1512   Вызывает EdgeSelection.ExpandToOneRingNeighbors(Iterations)
1514 Перебор — for (int32 EdgeID : EdgeSelection)
1516   Вызывает ReadMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&NewGeoSelection](FMeshTriEdgeID TriEdgeID) { NewGeoSelection.Selection.Add(TriEdgeID.Encoded()); })
```

<a id="sym-648309"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f54f02::__anonb15e97f55002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1505 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f54f02::__anonb15e97f55002(int32 EdgeID)
```

Лямбда AST · строки 1505–1505

```
1505 Захват лямбды — [&EdgeSelection]
1505 Вызывает EdgeSelection.Select(EdgeID)
```

<a id="sym-648310"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f54f02::__anonb15e97f55102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1517 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f54f02::__anonb15e97f55102(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 1517–1519

```
1516 Захват лямбды — [&NewGeoSelection]
1518 Вызывает NewGeoSelection.Selection.Add(TriEdgeID.Encoded())
```

<a id="sym-648311"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f55202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1526 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f55202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1526–1569

```
1525 Захват лямбды — [&]
1527 Объявляет — FMeshFaceSelection TriSelection(&ReadMesh);
1528 Вызывает Selection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { TriSelection.Select(TriangleID); })
1529 Если (bContract)
1531   Вызывает TriSelection.ContractBorderByOneRingNeighbours(Iterations, true)
1533 Иначе
1535   Если (bOnlyExpandToFaceNeighbours)
1537     Вызывает TriSelection.ExpandToFaceNeighbours(Iterations)
1539   Иначе
1541     Вызывает TriSelection.ExpandToOneRingNeighbours(Iterations)
1544 Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Triangles)
1546   Вызывает NewGeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle)
1547   Перебор — for (int32 TriangleID : TriSelection)
1549     Вызывает NewGeoSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded())
1552 Иначе
1554   Вызывает NewGeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Polygroup)
1555   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { TSet<int32> UniqueGroupIDs; for (int32 tid : TriSelection) { int32 GroupID = ReadMesh.GetTriangleGroup(tid); if (UniqueGroupIDs.Contains(GroupID) == false) { NewGeoSelection.Selection.Add(FGeoSelectionID::GroupFace(tid, GroupID).Encoded()); } } })
```

<a id="sym-648312"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f55202::__anonb15e97f55302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1528 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f55202::__anonb15e97f55302(int32 TriangleID)
```

Лямбда AST · строки 1528–1528

```
1528 Захват лямбды — [&]
1528 Вызывает TriSelection.Select(TriangleID)
```

<a id="sym-648313"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f55202::__anonb15e97f55402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionFunctions.cpp, строка 1556 · function

```
UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection::__anonb15e97f55202::__anonb15e97f55402(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1556–1566

```
1555 Захват лямбды — [&]
1557 Объявляет — TSet<int32> UniqueGroupIDs;
1558 Перебор — for (int32 tid : TriSelection)
1560   Объявляет — int32 GroupID = ReadMesh.GetTriangleGroup(tid);
1561   Если (UniqueGroupIDs.Contains(GroupID) == false)
1563     Вызывает NewGeoSelection.Selection.Add(FGeoSelectionID::GroupFace(tid, GroupID).Encoded())
```

<a id="sym-648314"></a>

## UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionQueryFunctions.cpp, строка 20 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FBox & SelectionBounds,bool & bIsEmpty,UGeometryScriptDebug * Debug)
```

AST · строки 20–72

```
27 Если (TargetMesh == nullptr)
29   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("GetMeshSelectionBoundingBox_InvalidInput", "GetMeshSelectionBoundingBox: TargetMesh is Null"))
30   Возвращает TargetMesh
34 Записывает в bIsEmpty значение true
35 Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
36 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Vertices) { Selection.ProcessByVertexID(ReadMesh, [&](int32 VertexID) { Bounds.Contain(ReadMesh.GetVertex(VertexID)); }); } else if (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Edges) { Selection.ProcessByEdgeID(ReadMesh, [&Bounds, &ReadMesh](int32 EdgeID) { FIndex2i EdgeV = ReadMesh.GetEdgeV(EdgeID); Bounds.Contain(ReadMesh.GetVertex(EdgeV.A)); Bounds.Contain(ReadMesh.GetVertex(EdgeV.B)); }); } else // EGeometryScriptMeshSelectionType::Triangles or EGeometryScriptMeshSelectionType::Polygroups { Selection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { Bounds.Contain(ReadMesh.GetTriBounds(TriangleID)); }); } })
62 Если (Bounds != FAxisAlignedBox3d::Empty())
64   Записывает в bIsEmpty значение false
65   Записывает в SelectionBounds значение (FBox)Bounds
67 Иначе
69   Записывает в SelectionBounds значение FBox(EForceInit::ForceInitToZero)
71 Возвращает TargetMesh
```

<a id="sym-648315"></a>

## UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox::__anon5e50a08b0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionQueryFunctions.cpp, строка 37 · function

```
UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox::__anon5e50a08b0102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 37–60

```
36 Захват лямбды — [&]
38 Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Vertices)
40   Вызывает Selection.ProcessByVertexID(ReadMesh, [&](int32 VertexID) { Bounds.Contain(ReadMesh.GetVertex(VertexID)); })
45 Иначе
45   Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Edges)
47     Вызывает Selection.ProcessByEdgeID(ReadMesh, [&Bounds, &ReadMesh](int32 EdgeID) { FIndex2i EdgeV = ReadMesh.GetEdgeV(EdgeID); Bounds.Contain(ReadMesh.GetVertex(EdgeV.A)); Bounds.Contain(ReadMesh.GetVertex(EdgeV.B)); })
54   Иначе
56     Вызывает Selection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { Bounds.Contain(ReadMesh.GetTriBounds(TriangleID)); })
```

<a id="sym-648316"></a>

## UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox::__anon5e50a08b0102::__anon5e50a08b0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionQueryFunctions.cpp, строка 41 · function

```
UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox::__anon5e50a08b0102::__anon5e50a08b0202(int32 VertexID)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [&]
42 Вызывает Bounds.Contain(ReadMesh.GetVertex(VertexID))
```

<a id="sym-648317"></a>

## UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox::__anon5e50a08b0102::__anon5e50a08b0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionQueryFunctions.cpp, строка 48 · function

```
UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox::__anon5e50a08b0102::__anon5e50a08b0302(int32 EdgeID)
```

Лямбда AST · строки 48–52

```
47 Захват лямбды — [&Bounds, &ReadMesh]
49 Объявляет — FIndex2i EdgeV = ReadMesh.GetEdgeV(EdgeID);
50 Вызывает Bounds.Contain(ReadMesh.GetVertex(EdgeV.A))
51 Вызывает Bounds.Contain(ReadMesh.GetVertex(EdgeV.B))
```

<a id="sym-648318"></a>

## UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox::__anon5e50a08b0102::__anon5e50a08b0402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionQueryFunctions.cpp, строка 56 · function

```
UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox::__anon5e50a08b0102::__anon5e50a08b0402(int32 TriangleID)
```

Лямбда AST · строки 56–58

```
56 Захват лямбды — [&]
57 Вызывает Bounds.Contain(ReadMesh.GetTriBounds(TriangleID))
```

<a id="sym-648319"></a>

## UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundaryLoops

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionQueryFunctions.cpp, строка 78 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundaryLoops(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,TArray<FGeometryScriptIndexList> & IndexLoops,TArray<FGeometryScriptPolyPath> & PathLoops,int & NumLoops,bool & bFoundErrors,UGeometryScriptDebug * Debug)
```

AST · строки 78–134

```
87 Записывает в NumLoops значение 0
88 Если (TargetMesh == nullptr)
90   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("GetMeshSelectionBoundaryLoops_InvalidInput", "GetMeshSelectionBoundaryLoops: TargetMesh is Null"))
91   Возвращает TargetMesh
94 Записывает в bFoundErrors значение true
95 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { TArray<int32> Triangles; Selection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { Triangles.Add(TriangleID); }); // TODO: if #Triangles == Mesh.TriangleCount, use MeshBoundaryLoops FMeshRegionBoundaryLoops Loops(&ReadMesh, Triangles, false); // Compute returns false if errors occurred bFoundErrors = !Loops.Compute(); NumLoops = Loops.Num(); IndexLoops.Reserve(NumLoops); PathLoops.Reserve(NumLoops); for (int32 li = 0; li < NumLoops; ++li) { FEdgeLoop& Loop = Loops.Loops[li]; FGeometryScriptPolyPath LoopVertices; LoopVertices.Reset(); LoopVertices.bClosedLoop = true; LoopVertices.Path->Reserve(Loop.Vertices.Num()); for (int32 vid : Loop.Vertices) { LoopVertices.Path->Add(ReadMesh.GetVertex(vid)); } FGeometryScriptIndexList LoopIndices; LoopIndices.Reset(EGeometryScriptIndexType::Vertex); *LoopIndices.List = MoveTemp(Loop.Vertices); PathLoops.Add(LoopVertices); IndexLoops.Add(LoopIndices); } })
133 Возвращает TargetMesh
```

<a id="sym-648320"></a>

## UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundaryLoops::__anon5e50a08b0502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionQueryFunctions.cpp, строка 96 · function

```
UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundaryLoops::__anon5e50a08b0502(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 96–131

```
95 Захват лямбды — [&]
97 Объявляет — TArray<int32> Triangles;
98 Вызывает Selection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { Triangles.Add(TriangleID); })
104 Объявляет — FMeshRegionBoundaryLoops Loops(&ReadMesh, Triangles, false);
106 Записывает в bFoundErrors значение !Loops.Compute()
107 Записывает в NumLoops значение Loops.Num()
108 Вызывает IndexLoops.Reserve(NumLoops)
109 Вызывает PathLoops.Reserve(NumLoops)
110 Цикл — for (int32 li = 0; li < NumLoops; ++li)
112   Объявляет — FEdgeLoop& Loop = Loops.Loops[li];
114   Объявляет — FGeometryScriptPolyPath LoopVertices;
115   Вызывает LoopVertices.Reset()
116   Записывает в LoopVertices.bClosedLoop значение true
117   Вызывает LoopVertices.Path->Reserve(Loop.Vertices.Num())
118   Перебор — for (int32 vid : Loop.Vertices)
120     Вызывает LoopVertices.Path->Add(ReadMesh.GetVertex(vid))
123   Объявляет — FGeometryScriptIndexList LoopIndices;
124   Вызывает LoopIndices.Reset(EGeometryScriptIndexType::Vertex)
125   Записывает в *LoopIndices.List значение MoveTemp(Loop.Vertices)
127   Вызывает PathLoops.Add(LoopVertices)
128   Вызывает IndexLoops.Add(LoopIndices)
```

<a id="sym-648321"></a>

## UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundaryLoops::__anon5e50a08b0502::__anon5e50a08b0602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSelectionQueryFunctions.cpp, строка 98 · function

```
UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundaryLoops::__anon5e50a08b0502::__anon5e50a08b0602(int32 TriangleID)
```

Лямбда AST · строки 98–100

```
98 Захват лямбды — [&]
99 Вызывает Triangles.Add(TriangleID)
```

<a id="sym-648322"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPlanar

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 36 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPlanar(UDynamicMesh * TargetMesh,FGeometryScriptPlanarSimplifyOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 36–64

```
41 Если (TargetMesh == nullptr)
43   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplySimplifyToPlanar_InvalidInput", "ApplySimplifyToPlanar: TargetMesh is Null"))
44   Возвращает TargetMesh
47 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FQEMSimplification Simplifier(&EditMesh); // todo: set up seam collapse etc? Simplifier.CollapseMode = FQEMSimplification::ESimplificationCollapseModes::AverageVertexPosition; Simplifier.SimplifyToMinimalPlanar( FMath::Max(0.00001, Options.AngleThreshold) ); if (Options.bAutoCompact) { EditMesh.CompactInPlace(); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
63 Возвращает TargetMesh
```

<a id="sym-648323"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPlanar::__anonadf2b8bc0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 48 · function

```
UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPlanar::__anonadf2b8bc0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 48–61

```
47 Захват лямбды — [&]
49 Объявляет — FQEMSimplification Simplifier(&EditMesh);
53 Записывает в Simplifier.CollapseMode значение FQEMSimplification::ESimplificationCollapseModes::AverageVertexPosition
54 Вызывает Simplifier.SimplifyToMinimalPlanar( FMath::Max(0.00001, Options.AngleThreshold) )
56 Если (Options.bAutoCompact)
58   Вызывает EditMesh.CompactInPlace()
```

<a id="sym-648324"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPolygroupTopology

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 68 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPolygroupTopology(UDynamicMesh * TargetMesh,FGeometryScriptPolygroupSimplifyOptions Options,FGeometryScriptGroupLayer GroupLayer,UGeometryScriptDebug * Debug)
```

AST · строки 68–111

```
74 Если (TargetMesh == nullptr)
76   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplySimplifyToPolygroupTopology_InvalidInput", "ApplySimplifyToPolygroupTopology: TargetMesh is Null"))
77   Возвращает TargetMesh
80 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FPolygroupLayer InputGroupLayer{ GroupLayer.bDefaultLayer, GroupLayer.ExtendedLayerIndex }; if (InputGroupLayer.CheckExists(&EditMesh) == false) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplySimplifyToPolygroupTopology_MissingGroups", "ApplySimplifyToPolygroupTopology: Target Polygroup Layer does not exist")); return; } TUniquePtr<FGroupTopology> Topo; if (GroupLayer.bDefaultLayer) { Topo = MakeUnique<FGroupTopology>(&EditMesh, true); } else { Topo = MakeUnique<FGroupTopology>(&EditMesh, EditMesh.Attributes()->GetPolygroupLayer(GroupLayer.ExtendedLayerIndex), true); } FPolygroupRemesh Simplifier(&EditMesh, Topo.Get(), ConstrainedDelaunayTriangulate<double>); Simplifier.SimplificationAngleTolerance = Options.AngleThreshold; Simplifier.Compute(); if (Options.bAutoCompact) { EditMesh.CompactInPlace(); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
110 Возвращает TargetMesh
```

<a id="sym-648325"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPolygroupTopology::__anonadf2b8bc0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 81 · function

```
UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPolygroupTopology::__anonadf2b8bc0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 81–108

```
80 Захват лямбды — [&]
82 Объявляет — FPolygroupLayer InputGroupLayer{ GroupLayer.bDefaultLayer, GroupLayer.ExtendedLayerIndex };
83 Если (InputGroupLayer.CheckExists(&EditMesh) == false)
85   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplySimplifyToPolygroupTopology_MissingGroups", "ApplySimplifyToPolygroupTopology: Target Polygroup Layer does not exist"))
86   Завершает вызов без значения
89 Объявляет — TUniquePtr<FGroupTopology> Topo;
90 Если (GroupLayer.bDefaultLayer)
92   Записывает в Topo значение MakeUnique<FGroupTopology>(&EditMesh, true)
94 Иначе
96   Записывает в Topo значение MakeUnique<FGroupTopology>(&EditMesh, EditMesh.Attributes()->GetPolygroupLayer(GroupLayer.ExtendedLayerIndex), true)
99 Объявляет — FPolygroupRemesh Simplifier(&EditMesh, Topo.Get(), ConstrainedDelaunayTriangulate<double>);
100 Записывает в Simplifier.SimplificationAngleTolerance значение Options.AngleThreshold
101 Вызывает Simplifier.Compute()
103 Если (Options.bAutoCompact)
105   Вызывает EditMesh.CompactInPlace()
```

<a id="sym-648326"></a>

## UE::PrivateSimplifyHelper::UEStandardEditorSimplify

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 117 · function

```
bool UE::PrivateSimplifyHelper::UEStandardEditorSimplify(FDynamicMesh3 & Mesh,bool bTargetIsTriCount,int32 TargetCount=0.f)
```

AST · строки 117–145

```
119 Ветка препроцессора — #if WITH_EDITOR
120   Объявляет — IMeshReductionManagerModule* MeshReductionModule = FModuleManager::Get().LoadModulePtr<IMeshReductionManagerModule>("MeshReductionInterface");
121   Если (!MeshReductionModule)
123     Вызывает UE_LOGF(LogGeometry, Warning, "Failed to load mesh reduction module; cannot simplify mesh")
124     Возвращает false
126   Объявляет — IMeshReduction* MeshReduction = MeshReductionModule->GetStaticMeshReductionInterface();
127   Если (!MeshReduction)
129     Вызывает UE_LOGF(LogGeometry, Warning, "Failed to load mesh reduction interface; cannot simplify mesh")
130     Возвращает false
133   Объявляет — FMeshDescription SrcMeshDescription;
134   Объявляет — FStaticMeshAttributes Attributes(SrcMeshDescription);
135   Вызывает Attributes.Register()
137   Объявляет — FDynamicMeshToMeshDescription Converter;
138   Вызывает Converter.Convert(&Mesh, SrcMeshDescription, true)
139   Объявляет — float Total = (float)(bTargetIsTriCount ? Mesh.TriangleCount() : Mesh.VertexCount());
140   Объявляет — float Percent = Total > 0 ? (float)TargetCount / Total : 0.f;
141   Возвращает FSimplifyMeshOp::ComputeStandardSimplifier(MeshReduction, SrcMeshDescription, Mesh, Percent, bTargetIsTriCount, false, nullptr)
142   Ветка препроцессора — #else
143     Возвращает false
```

<a id="sym-648327"></a>

## UE::PrivateSimplifyHelper::InitQuadricOptions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 156 · function

```
void UE::PrivateSimplifyHelper::InitQuadricOptions(const FGeometryScriptSimplifyMeshOptions & Options,typename SimplificationType::FQuadricOptions & QuadricOptions)
```

AST · строки 156–159

```
158 Пустое тело функции.
```

<a id="sym-648328"></a>

## UE::PrivateSimplifyHelper::InitQuadricOptions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 162 · function

```
void UE::PrivateSimplifyHelper::InitQuadricOptions(const FGeometryScriptSimplifyMeshOptions & Options,typename TMeshSimplification<FAttrBasedQuadricErrorV2d>::FQuadricOptions & QuadricOptions)
```

AST · строки 162–178

```
165 Если (Options.QuadricVariant == EGeometryScriptMeshSimplificationQuadricVariant::PlaneQuadric)
167   Записывает в QuadricOptions.QuadricVariant значение FAttrBasedQuadricErrorV2d::EQuadricVariant::PlaneQuadric
169 Иначе
171   Записывает в QuadricOptions.QuadricVariant значение FAttrBasedQuadricErrorV2d::EQuadricVariant::TriangleQuadric
173 Записывает в QuadricOptions.NormalAttributeWeight значение Options.NormalAttributeWeight
174 Записывает в QuadricOptions.TangentAttributeWeight значение Options.TangentAttributeWeight
175 Записывает в QuadricOptions.ColorAttributeWeight значение Options.ColorAttributeWeight
176 Записывает в QuadricOptions.TexCoordAttributeWeight значение Options.TexCoordAttributeWeight
177 Записывает в QuadricOptions.ScaleCorrection значение Options.ScaleCorrection
```

<a id="sym-648329"></a>

## UE::PrivateSimplifyHelper::DoSimplifyMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 181 · function

```
void UE::PrivateSimplifyHelper::DoSimplifyMesh(FDynamicMesh3 & EditMesh,FGeometryScriptSimplifyMeshOptions Options,ESimplifyTargetMode SimplifyTargetMode,int32 TargetCount,double TargetMinEdgeLength=0.,FMeshProjectionTarget * ProjectionTarget=nullptr,double GeometricTolerance=-1)
```

AST · строки 181–303

```
191 Объявляет — SimplificationType Simplifier(&EditMesh);
193 Вызывает InitQuadricOptions<SimplificationType>(Options, Simplifier.QuadricOptions)
195 Записывает в Simplifier.ProjectionMode значение SimplificationType::ETargetProjectionMode::NoProjection
196 Если (ProjectionTarget != nullptr)
198   Вызывает Simplifier.SetProjectionTarget(ProjectionTarget)
201 Записывает в Simplifier.DEBUG_CHECK_LEVEL значение 0
202 Записывает в Simplifier.bRetainQuadricMemory значение Options.bRetainQuadricMemory
203 Записывает в Simplifier.bAllowSeamCollapse значение Options.bAllowSeamCollapse
204 Если (Options.bAllowSeamCollapse)
206   Вызывает Simplifier.SetEdgeFlipTolerance(1.e-5)
207   Если (EditMesh.HasAttributes())
209     Вызывает EditMesh.Attributes()->SplitAllBowties()
214 Объявляет — EEdgeRefineFlags MeshBoundaryConstraints = EEdgeRefineFlags::NoFlip;
215 Объявляет — EEdgeRefineFlags GroupBorderConstraints = EEdgeRefineFlags::NoConstraint;
216 Объявляет — EEdgeRefineFlags MaterialBorderConstraints = EEdgeRefineFlags::NoConstraint;
218 Объявляет — FMeshConstraints Constraints;
219 Вызывает FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams(Constraints, EditMesh, MeshBoundaryConstraints, GroupBorderConstraints, MaterialBorderConstraints, Options.bAllowSeamSplits, Options.bAllowSeamSmoothing, Options.bAllowSeamCollapse)
222 Вызывает Simplifier.SetExternalConstraints(MoveTemp(Constraints))
224 Если (Options.bPreserveVertexPositions)
226   Записывает в Simplifier.CollapseMode значение SimplificationType::ESimplificationCollapseModes::MinimalExistingVertexError
229 Объявляет — TFunction<double(const FDynamicMesh3& Mesh, int VertexA, int VertexB)> EdgeLengthScaleF = nullptr;
230 Объявляет — TFunction<double(const FDynamicMesh3& Mesh, int VertexA, int VertexB)> GeometricErrorScale = nullptr;
231 Объявляет — TFunction<double(const FDynamicMesh3& Mesh, int Vertex)> QEMErrorScale = nullptr;
232 Если (EditMesh.HasAttributes())
234   Объявляет — auto CreateWeightMapScaleF = [&EditMesh](int32 WeightMapAttributeLayerIndex, float RelativeDensity) -> TFunction<double(const FDynamicMesh3 & Mesh, int VertexA, int VertexB)> { TFunction<double(const FDynamicMesh3& Mesh, int VertexA, int VertexB)> ToRet = nullptr; if (WeightMapAttributeLayerIndex >= 0 && WeightMapAttributeLayerIndex < EditMesh.Attributes()->NumWeightLayers()) { const FDynamicMeshWeightAttribute* const AttributeLayer = EditMesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex); ToRet = [AttributeLayer, RelativeDensity](const FDynamicMesh3& Mesh, int VertexA, int VertexB) -> double { float WeightValueA; AttributeLayer->GetValue(VertexA, &WeightValueA); WeightValueA = FMath::Clamp(WeightValueA, 0.0f, 1.0f); float WeightValueB; AttributeLayer->GetValue(VertexB, &WeightValueB); WeightValueB = FMath::Clamp(WeightValueB, 0.0f, 1.0f); // choose the weight that will lead to a larger measure, so we choose the more conservative of the two weights const float UseWeight = RelativeDensity < 0 ? FMath::Max(WeightValueA, WeightValueB) : FMath::Min(WeightValueA, WeightValueB); return FMath::Pow(0.5, -RelativeDensity * (double)UseWeight); }; } return ToRet; };
258   Записывает в EdgeLengthScaleF значение CreateWeightMapScaleF(Options.EdgeLengthWeightMap.Handle.WeightMapAttributeLayerIndex, Options.EdgeLengthWeightMap.RelativeDensity)
259   Записывает в GeometricErrorScale значение CreateWeightMapScaleF(Options.GeometricToleranceWeightMap.Handle.WeightMapAttributeLayerIndex, Options.GeometricToleranceWeightMap.RelativeDensity)
260   Если (Options.QuadricErrorWeightMap.Handle.IsValid() && Options.QuadricErrorWeightMap.Handle.WeightMapAttributeLayerIndex < EditMesh.Attributes()->NumWeightLayers())
262     Объявляет — const FDynamicMeshWeightAttribute* const AttributeLayer = EditMesh.Attributes()->GetWeightLayer(Options.QuadricErrorWeightMap.Handle.WeightMapAttributeLayerIndex);
263     Записывает в QEMErrorScale значение [AttributeLayer, RelativeDensity = Options.QuadricErrorWeightMap.RelativeDensity](const FDynamicMesh3& Mesh, int Vertex) -> double { float WeightValue; AttributeLayer->GetValue(Vertex, &WeightValue); WeightValue = FMath::Clamp(WeightValue, 0.0f, 1.0f); // We use a squared error metric for the quadric error scale to get a similar scale in effect as the tolerance/edge-len scales, since it is a squared error term return FMath::Pow(0.5, -2. * RelativeDensity * (double)WeightValue); }
275 Если (ProjectionTarget != nullptr && GeometricTolerance >= 0)
277   Записывает в Simplifier.CustomGeometricErrorScaleF значение GeometricErrorScale
278   Записывает в Simplifier.GeometricErrorConstraint значение SimplificationType::EGeometricErrorCriteria::PredictedPointToProjectionTarget
279   Записывает в Simplifier.GeometricErrorTolerance значение GeometricTolerance
281 Записывает в Simplifier.CustomQuadricErrorScaleF значение QEMErrorScale
282 Записывает в Simplifier.RegularizeWeight значение Options.RegularizeWeight
284 Если (SimplifyTargetMode == ESimplifyTargetMode::TriangleCount)
286   Вызывает Simplifier.SimplifyToTriangleCount(FMath::Max(1, TargetCount))
288 Иначе
288   Если (SimplifyTargetMode == ESimplifyTargetMode::VertexCount)
290     Вызывает Simplifier.SimplifyToVertexCount(FMath::Max(1, TargetCount))
292   Иначе
294     Записывает в Simplifier.CustomEdgeLengthScaleF значение EdgeLengthScaleF
295     Вызывает Simplifier.SimplifyToEdgeLength(TargetMinEdgeLength)
299 Если (Options.bAutoCompact)
301   Вызывает EditMesh.CompactInPlace()
```

<a id="sym-648330"></a>

## UE::PrivateSimplifyHelper::DoSimplifyMesh::__anonadf2b8bc0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 235 · function

```
TFunction<double (const FDynamicMesh3 & Mesh,int VertexA,int VertexB)> UE::PrivateSimplifyHelper::DoSimplifyMesh::__anonadf2b8bc0302(int32 WeightMapAttributeLayerIndex, float RelativeDensity)
```

Лямбда AST · строки 235–257

```
234 Захват лямбды — [&EditMesh]
236 Объявляет — TFunction<double(const FDynamicMesh3& Mesh, int VertexA, int VertexB)> ToRet = nullptr;
237 Если (WeightMapAttributeLayerIndex >= 0 && WeightMapAttributeLayerIndex < EditMesh.Attributes()->NumWeightLayers())
239   Объявляет — const FDynamicMeshWeightAttribute* const AttributeLayer = EditMesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex);
240   Записывает в ToRet значение [AttributeLayer, RelativeDensity](const FDynamicMesh3& Mesh, int VertexA, int VertexB) -> double { float WeightValueA; AttributeLayer->GetValue(VertexA, &WeightValueA); WeightValueA = FMath::Clamp(WeightValueA, 0.0f, 1.0f); float WeightValueB; AttributeLayer->GetValue(VertexB, &WeightValueB); WeightValueB = FMath::Clamp(WeightValueB, 0.0f, 1.0f); // choose the weight that will lead to a larger measure, so we choose the more conservative of the two weights const float UseWeight = RelativeDensity < 0 ? FMath::Max(WeightValueA, WeightValueB) : FMath::Min(WeightValueA, WeightValueB); return FMath::Pow(0.5, -RelativeDensity * (double)UseWeight); }
256 Возвращает ToRet
```

<a id="sym-648331"></a>

## UE::PrivateSimplifyHelper::DoSimplifyMesh::__anonadf2b8bc0302::__anonadf2b8bc0402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 241 · function

```
double UE::PrivateSimplifyHelper::DoSimplifyMesh::__anonadf2b8bc0302::__anonadf2b8bc0402(const FDynamicMesh3& Mesh, int VertexA, int VertexB)
```

Лямбда AST · строки 241–254

```
240 Захват лямбды — [AttributeLayer, RelativeDensity]
242 Объявляет — float WeightValueA;
243 Вызывает AttributeLayer->GetValue(VertexA, &WeightValueA)
244 Записывает в WeightValueA значение FMath::Clamp(WeightValueA, 0.0f, 1.0f)
246 Объявляет — float WeightValueB;
247 Вызывает AttributeLayer->GetValue(VertexB, &WeightValueB)
248 Записывает в WeightValueB значение FMath::Clamp(WeightValueB, 0.0f, 1.0f)
251 Объявляет — const float UseWeight = RelativeDensity < 0 ? FMath::Max(WeightValueA, WeightValueB) : FMath::Min(WeightValueA, WeightValueB);
253 Возвращает FMath::Pow(0.5, -RelativeDensity * (double)UseWeight)
```

<a id="sym-648332"></a>

## UE::PrivateSimplifyHelper::DoSimplifyMesh::__anonadf2b8bc0502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 264 · function

```
double UE::PrivateSimplifyHelper::DoSimplifyMesh::__anonadf2b8bc0502(const FDynamicMesh3& Mesh, int Vertex)
```

Лямбда AST · строки 264–271

```
263 Захват лямбды — [AttributeLayer, RelativeDensity = Options.QuadricErrorWeightMap.RelativeDensity]
265 Объявляет — float WeightValue;
266 Вызывает AttributeLayer->GetValue(Vertex, &WeightValue)
267 Записывает в WeightValue значение FMath::Clamp(WeightValue, 0.0f, 1.0f)
270 Возвращает FMath::Pow(0.5, -2. * RelativeDensity * (double)WeightValue)
```

<a id="sym-648333"></a>

## UE::PrivateSimplifyHelper::DoSimplifyMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 305 · function

```
void UE::PrivateSimplifyHelper::DoSimplifyMesh(EGeometryScriptRemoveMeshSimplificationType SimplificationType,FDynamicMesh3 & EditMesh,FGeometryScriptSimplifyMeshOptions Options,ESimplifyTargetMode SimplifyTargetMode,int32 TargetCount,double TargetMinEdgeLength=0.,FMeshProjectionTarget * ProjectionTarget=nullptr,double GeometricTolerance=-1)
```

AST · строки 305–332

```
316 Если (Options.Method == EGeometryScriptRemoveMeshSimplificationType::AttributeAware)
318   Вызывает DoSimplifyMesh<FAttrMeshSimplification>(EditMesh, Options, SimplifyTargetMode, TargetCount, TargetMinEdgeLength, ProjectionTarget, GeometricTolerance)
320 Иначе
320   Если (Options.Method == EGeometryScriptRemoveMeshSimplificationType::VolumePreserving)
322     Вызывает DoSimplifyMesh<FVolPresMeshSimplification>(EditMesh, Options, SimplifyTargetMode, TargetCount, TargetMinEdgeLength, ProjectionTarget, GeometricTolerance)
324   Иначе
324     Если (Options.Method == EGeometryScriptRemoveMeshSimplificationType::AttributeAwareV2)
326       Вызывает DoSimplifyMesh<TMeshSimplification<FAttrBasedQuadricErrorV2d>>(EditMesh, Options, SimplifyTargetMode, TargetCount, TargetMinEdgeLength, ProjectionTarget, GeometricTolerance)
328     Иначе
330       Вызывает DoSimplifyMesh<FQEMSimplification>(EditMesh, Options, SimplifyTargetMode, TargetCount, TargetMinEdgeLength, ProjectionTarget, GeometricTolerance)
```

<a id="sym-648334"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToTriangleCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 335 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToTriangleCount(UDynamicMesh * TargetMesh,int32 TriangleCount,UGeometryScriptDebug * Debug)
```

AST · строки 335–352

```
340 Если (TargetMesh == nullptr)
342   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyEditorSimplifyToTriangleCount_InvalidInput", "ApplyEditorSimplifyToTriangleCount: TargetMesh is Null"))
343   Возвращает TargetMesh
346 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { UE::PrivateSimplifyHelper::UEStandardEditorSimplify(EditMesh, true, TriangleCount); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
351 Возвращает TargetMesh
```

<a id="sym-648335"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToTriangleCount::__anonadf2b8bc0602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 347 · function

```
UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToTriangleCount::__anonadf2b8bc0602(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [&]
348 Вызывает UE::PrivateSimplifyHelper::UEStandardEditorSimplify(EditMesh, true, TriangleCount)
```

<a id="sym-648336"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToVertexCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 357 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToVertexCount(UDynamicMesh * TargetMesh,int32 VertexCount,UGeometryScriptDebug * Debug)
```

AST · строки 357–374

```
362 Если (TargetMesh == nullptr)
364   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyEditorSimplifyToVertexCount_InvalidInput", "ApplySimplifyToVertexCount: TargetMesh is Null"))
365   Возвращает TargetMesh
368 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { UE::PrivateSimplifyHelper::UEStandardEditorSimplify(EditMesh, false, VertexCount); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
373 Возвращает TargetMesh
```

<a id="sym-648337"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToVertexCount::__anonadf2b8bc0702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 369 · function

```
UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToVertexCount::__anonadf2b8bc0702(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [&]
370 Вызывает UE::PrivateSimplifyHelper::UEStandardEditorSimplify(EditMesh, false, VertexCount)
```

<a id="sym-648338"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTriangleCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 379 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTriangleCount(UDynamicMesh * TargetMesh,int32 TriangleCount,FGeometryScriptSimplifyMeshOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 379–398

```
385 Если (TargetMesh == nullptr)
387   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplySimplifyToTriangleCount_InvalidInput", "ApplySimplifyToTriangleCount: TargetMesh is Null"))
388   Возвращает TargetMesh
391 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { using namespace UE::PrivateSimplifyHelper; DoSimplifyMesh(Options.Method, EditMesh, Options, ESimplifyTargetMode::TriangleCount, TriangleCount); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
397 Возвращает TargetMesh
```

<a id="sym-648339"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTriangleCount::__anonadf2b8bc0802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 392 · function

```
UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTriangleCount::__anonadf2b8bc0802(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 392–395

```
391 Захват лямбды — [&]
393 Объявляет — using namespace UE::PrivateSimplifyHelper;
394 Вызывает DoSimplifyMesh(Options.Method, EditMesh, Options, ESimplifyTargetMode::TriangleCount, TriangleCount)
```

<a id="sym-648340"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToVertexCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 400 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToVertexCount(UDynamicMesh * TargetMesh,int32 VertexCount,FGeometryScriptSimplifyMeshOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 400–419

```
406 Если (TargetMesh == nullptr)
408   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplySimplifyToVertexCount_InvalidInput", "ApplySimplifyToVertexCount: TargetMesh is Null"))
409   Возвращает TargetMesh
412 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { using namespace UE::PrivateSimplifyHelper; DoSimplifyMesh(Options.Method, EditMesh, Options, ESimplifyTargetMode::VertexCount, VertexCount); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
418 Возвращает TargetMesh
```

<a id="sym-648341"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToVertexCount::__anonadf2b8bc0902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 413 · function

```
UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToVertexCount::__anonadf2b8bc0902(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 413–416

```
412 Захват лямбды — [&]
414 Объявляет — using namespace UE::PrivateSimplifyHelper;
415 Вызывает DoSimplifyMesh(Options.Method, EditMesh, Options, ESimplifyTargetMode::VertexCount, VertexCount)
```

<a id="sym-648342"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTolerance

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 423 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTolerance(UDynamicMesh * TargetMesh,float Tolerance,FGeometryScriptSimplifyMeshOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 423–448

```
429 Если (TargetMesh == nullptr)
431   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplySimplifyToTolerance_InvalidInput", "ApplySimplifyToTolerance: TargetMesh is Null"))
432   Возвращает TargetMesh
435 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FDynamicMesh3 TempCopy; TempCopy.Copy(EditMesh, false, false, false, false); FDynamicMeshAABBTree3 Spatial(&TempCopy, true); FMeshProjectionTarget ProjTarget(&TempCopy, &Spatial); float UseTolerance = FMath::Max(0.0, Tolerance); using namespace UE::PrivateSimplifyHelper; DoSimplifyMesh(Options.Method, EditMesh, Options, ESimplifyTargetMode::TriangleCount, 1, -1., &ProjTarget, UseTolerance); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
447 Возвращает TargetMesh
```

<a id="sym-648343"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTolerance::__anonadf2b8bc0a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 436 · function

```
UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTolerance::__anonadf2b8bc0a02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 436–445

```
435 Захват лямбды — [&]
437 Объявляет — FDynamicMesh3 TempCopy;
438 Вызывает TempCopy.Copy(EditMesh, false, false, false, false)
439 Объявляет — FDynamicMeshAABBTree3 Spatial(&TempCopy, true);
440 Объявляет — FMeshProjectionTarget ProjTarget(&TempCopy, &Spatial);
441 Объявляет — float UseTolerance = FMath::Max(0.0, Tolerance);
443 Объявляет — using namespace UE::PrivateSimplifyHelper;
444 Вызывает DoSimplifyMesh(Options.Method, EditMesh, Options, ESimplifyTargetMode::TriangleCount, 1, -1., &ProjTarget, UseTolerance)
```

<a id="sym-648344"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToEdgeLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 450 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToEdgeLength(UDynamicMesh * TargetMesh,double EdgeLength,FGeometryScriptSimplifyMeshOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 450–472

```
456 Если (TargetMesh == nullptr)
458   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplySimplifyToVertexCount_InvalidInput", "ApplySimplifyToVertexCount: TargetMesh is Null"))
459   Возвращает TargetMesh
462 Вызывает TargetMesh->EditMesh([&EdgeLength, &Options](FDynamicMesh3& EditMesh) { // Clamp target length to non-negative double UseEdgeLength = FMath::Max(0.f, EdgeLength); using namespace UE::PrivateSimplifyHelper; DoSimplifyMesh(Options.Method, EditMesh, Options, ESimplifyTargetMode::EdgeLength, 1, UseEdgeLength); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
471 Возвращает TargetMesh
```

<a id="sym-648345"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToEdgeLength::__anonadf2b8bc0b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 463 · function

```
UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToEdgeLength::__anonadf2b8bc0b02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 463–469

```
462 Захват лямбды — [&EdgeLength, &Options]
465 Объявляет — double UseEdgeLength = FMath::Max(0.f, EdgeLength);
467 Объявляет — using namespace UE::PrivateSimplifyHelper;
468 Вызывает DoSimplifyMesh(Options.Method, EditMesh, Options, ESimplifyTargetMode::EdgeLength, 1, UseEdgeLength)
```

<a id="sym-648346"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyClusterSimplifyToEdgeLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 474 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyClusterSimplifyToEdgeLength(UDynamicMesh * TargetMesh,double EdgeLength,FGeometryScriptClusterSimplifyMeshOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 474–552

```
480 Если (TargetMesh == nullptr)
482   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplySimplifyToVertexCount_InvalidInput", "ApplySimplifyToVertexCount: TargetMesh is Null"))
483   Возвращает TargetMesh
486 Вызывает TargetMesh->EditMesh([&EdgeLength, &Options](FDynamicMesh3& EditMesh) { // Clamp target length to non-negative double UseEdgeLength = FMath::Max(0.f, EdgeLength); MeshClusterSimplify::FSimplifyOptions SimplifyOptions; SimplifyOptions.TargetEdgeLength = UseEdgeLength; SimplifyOptions.FixBoundaryAngleTolerance = Options.FixBoundaryAngleTolerance; auto ConvertConstraintLevel = [](EGeometryScriptClusterSimplifyConstraintLevel ConstraintLevel) -> MeshClusterSimplify::FSimplifyOptions::EConstraintLevel { switch (ConstraintLevel) { default: ensure(false); case EGeometryScriptClusterSimplifyConstraintLevel::Free: return MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free; case EGeometryScriptClusterSimplifyConstraintLevel::Constrained: return MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Constrained; case EGeometryScriptClusterSimplifyConstraintLevel::Fixed: return MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Fixed; } }; SimplifyOptions.bTransferGroups = true; SimplifyOptions.PreserveEdges.Boundary = ConvertConstraintLevel(Options.EdgeConstraints.MeshBoundary); SimplifyOptions.PreserveEdges.PolyGroup = ConvertConstraintLevel(Options.EdgeConstraints.GroupBoundary); SimplifyOptions.PreserveEdges.Material = ConvertConstraintLevel(Options.EdgeConstraints.MaterialBoundary); SimplifyOptions.PreserveEdges.UVSeam = ConvertConstraintLevel(Options.EdgeConstraints.UVSeam); SimplifyOptions.PreserveEdges.ColorSeam = ConvertConstraintLevel(Options.EdgeConstraints.ColorSeam); SimplifyOptions.PreserveEdges.NormalSeam = ConvertConstraintLevel(Options.EdgeConstraints.NormalSeam); // Note: Currently not exposing tangent seam constraints; they usually should be left free SimplifyOptions.PreserveEdges.TangentSeam = MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free; if (Options.bDiscardAttributes) { // if discarding attributes, also discard constraints from the attribute layer SimplifyOptions.PreserveEdges.SetSeamConstraints(MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free); SimplifyOptions.PreserveEdges.Material = MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free; SimplifyOptions.bTransferAttributes = false; } if (EditMesh.HasAttributes() && Options.WeightMapHandle.IsValid() && Options.WeightMapHandle.WeightMapAttributeLayerIndex < EditMesh.Attributes()->NumWeightLayers()) { const FDynamicMeshWeightAttribute* const AttributeLayer = EditMesh.Attributes()->GetWeightLayer(Options.WeightMapHandle.WeightMapAttributeLayerIndex); TFunction<double(int Vertex)> ClusterEdgeTargetLengthScale = [AttributeLayer, RelativeDensity = Options.RelativeDensity](int Vertex) -> double { float WeightValue; AttributeLayer->GetValue(Vertex, &WeightValue); WeightValue = FMath::Clamp(WeightValue, 0.0f, 1.0f); // Note: We use positive RelativeDensity here instead of negative, b/c cluster simplifier scales target length rather measured length return FMath::Pow(0.5, RelativeDensity * WeightValue); }; SimplifyOptions.OptionalTargetEdgeLengthScale = ClusterEdgeTargetLengthScale; } FDynamicMesh3 ResultMesh; MeshClusterSimplify::Simplify(EditMesh, ResultMesh, SimplifyOptions); EditMesh = ResultMesh; }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
551 Возвращает TargetMesh
```

<a id="sym-648347"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyClusterSimplifyToEdgeLength::__anonadf2b8bc0c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 487 · function

```
UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyClusterSimplifyToEdgeLength::__anonadf2b8bc0c02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 487–549

```
486 Захват лямбды — [&EdgeLength, &Options]
489 Объявляет — double UseEdgeLength = FMath::Max(0.f, EdgeLength);
491 Объявляет — MeshClusterSimplify::FSimplifyOptions SimplifyOptions;
492 Записывает в SimplifyOptions.TargetEdgeLength значение UseEdgeLength
493 Записывает в SimplifyOptions.FixBoundaryAngleTolerance значение Options.FixBoundaryAngleTolerance
495 Объявляет — auto ConvertConstraintLevel = [](EGeometryScriptClusterSimplifyConstraintLevel ConstraintLevel) -> MeshClusterSimplify::FSimplifyOptions::EConstraintLevel { switch (ConstraintLevel) { default: ensure(false); case EGeometryScriptClusterSimplifyConstraintLevel::Free: return MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free; case EGeometryScriptClusterSimplifyConstraintLevel::Constrained: return MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Constrained; case EGeometryScriptClusterSimplifyConstraintLevel::Fixed: return MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Fixed; } };
509 Записывает в SimplifyOptions.bTransferGroups значение true
511 Записывает в SimplifyOptions.PreserveEdges.Boundary значение ConvertConstraintLevel(Options.EdgeConstraints.MeshBoundary)
512 Записывает в SimplifyOptions.PreserveEdges.PolyGroup значение ConvertConstraintLevel(Options.EdgeConstraints.GroupBoundary)
513 Записывает в SimplifyOptions.PreserveEdges.Material значение ConvertConstraintLevel(Options.EdgeConstraints.MaterialBoundary)
514 Записывает в SimplifyOptions.PreserveEdges.UVSeam значение ConvertConstraintLevel(Options.EdgeConstraints.UVSeam)
515 Записывает в SimplifyOptions.PreserveEdges.ColorSeam значение ConvertConstraintLevel(Options.EdgeConstraints.ColorSeam)
516 Записывает в SimplifyOptions.PreserveEdges.NormalSeam значение ConvertConstraintLevel(Options.EdgeConstraints.NormalSeam)
519 Записывает в SimplifyOptions.PreserveEdges.TangentSeam значение MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free
521 Если (Options.bDiscardAttributes)
524   Вызывает SimplifyOptions.PreserveEdges.SetSeamConstraints(MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free)
525   Записывает в SimplifyOptions.PreserveEdges.Material значение MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free
526   Записывает в SimplifyOptions.bTransferAttributes значение false
529 Если (EditMesh.HasAttributes() && Options.WeightMapHandle.IsValid() && Options.WeightMapHandle.WeightMapAttributeLayerIndex < EditMesh.Attributes()->NumWeightLayers())
531   Объявляет — const FDynamicMeshWeightAttribute* const AttributeLayer = EditMesh.Attributes()->GetWeightLayer(Options.WeightMapHandle.WeightMapAttributeLayerIndex);
532   Объявляет — TFunction<double(int Vertex)> ClusterEdgeTargetLengthScale = [AttributeLayer, RelativeDensity = Options.RelativeDensity](int Vertex) -> double { float WeightValue; AttributeLayer->GetValue(Vertex, &WeightValue); WeightValue = FMath::Clamp(WeightValue, 0.0f, 1.0f); // Note: We use positive RelativeDensity here instead of negative, b/c cluster simplifier scales target length rather measured length return FMath::Pow(0.5, RelativeDensity * WeightValue); };
543   Записывает в SimplifyOptions.OptionalTargetEdgeLengthScale значение ClusterEdgeTargetLengthScale
546 Объявляет — FDynamicMesh3 ResultMesh;
547 Вызывает MeshClusterSimplify::Simplify(EditMesh, ResultMesh, SimplifyOptions)
548 Записывает в EditMesh значение ResultMesh
```

<a id="sym-648348"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyClusterSimplifyToEdgeLength::__anonadf2b8bc0c02::__anonadf2b8bc0d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 496 · function

```
MeshClusterSimplify::FSimplifyOptions::EConstraintLevel UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyClusterSimplifyToEdgeLength::__anonadf2b8bc0c02::__anonadf2b8bc0d02(EGeometryScriptClusterSimplifyConstraintLevel ConstraintLevel)
```

Лямбда AST · строки 496–508

```
495 Захват лямбды — []
497 Выбор ветви — switch (ConstraintLevel)
499   Ветка default
500     Вызывает ensure(false)
501   Ветка EGeometryScriptClusterSimplifyConstraintLevel::Free
502     Возвращает MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free
503   Ветка EGeometryScriptClusterSimplifyConstraintLevel::Constrained
504     Возвращает MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Constrained
505   Ветка EGeometryScriptClusterSimplifyConstraintLevel::Fixed
506     Возвращает MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Fixed
```

<a id="sym-648349"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyClusterSimplifyToEdgeLength::__anonadf2b8bc0c02::__anonadf2b8bc0e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSimplifyFunctions.cpp, строка 535 · function

```
double UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyClusterSimplifyToEdgeLength::__anonadf2b8bc0c02::__anonadf2b8bc0e02(int Vertex)
```

Лямбда AST · строки 535–542

```
533 Захват лямбды — [AttributeLayer, RelativeDensity = Options.RelativeDensity]
536 Объявляет — float WeightValue;
537 Вызывает AttributeLayer->GetValue(Vertex, &WeightValue)
538 Записывает в WeightValue значение FMath::Clamp(WeightValue, 0.0f, 1.0f)
541 Возвращает FMath::Pow(0.5, RelativeDensity * WeightValue)
```

<a id="sym-648350"></a>

## UGeometryScriptLibrary_MeshSpatial::ResetBVH

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 19 · function

```
void UGeometryScriptLibrary_MeshSpatial::ResetBVH(FGeometryScriptDynamicMeshBVH & ResetBVH)
```

AST · строки 19–23

```
21 Вызывает ResetBVH.Spatial.Reset()
22 Вызывает ResetBVH.FWNTree.Reset()
```

<a id="sym-648351"></a>

## UGeometryScriptLibrary_MeshSpatial::BuildBVHForMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 25 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::BuildBVHForMesh(UDynamicMesh * TargetMesh,FGeometryScriptDynamicMeshBVH & OutputBVH,UGeometryScriptDebug * Debug)
```

AST · строки 25–48

```
30 Если (TargetMesh == nullptr)
32   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("BuildBVHForMesh_InvalidInput", "BuildBVHForMesh: TargetMesh is Null"))
33   Возвращает TargetMesh
36 Если (OutputBVH.Spatial.IsValid() == false)
38   Записывает в OutputBVH.Spatial значение MakeShared<FDynamicMeshAABBTree3>()
41 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { OutputBVH.Spatial->SetMesh(&ReadMesh, true); OutputBVH.FWNTree = MakeShared<TFastWindingTree<FDynamicMesh3>>(OutputBVH.Spatial.Get(), true); })
47 Возвращает TargetMesh
```

<a id="sym-648352"></a>

## UGeometryScriptLibrary_MeshSpatial::BuildBVHForMesh::__anon240348dd0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 42 · function

```
UGeometryScriptLibrary_MeshSpatial::BuildBVHForMesh::__anon240348dd0102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 42–45

```
41 Захват лямбды — [&]
43 Вызывает OutputBVH.Spatial->SetMesh(&ReadMesh, true)
44 Записывает в OutputBVH.FWNTree значение MakeShared<TFastWindingTree<FDynamicMesh3>>(OutputBVH.Spatial.Get(), true)
```

<a id="sym-648353"></a>

## UGeometryScriptLibrary_MeshSpatial::IsBVHValidForMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 51 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::IsBVHValidForMesh(UDynamicMesh * TargetMesh,const FGeometryScriptDynamicMeshBVH & TestBVH,bool & bIsValid,UGeometryScriptDebug * Debug)
```

AST · строки 51–76

```
57 Записывает в bIsValid значение false
58 Если (TargetMesh == nullptr)
60   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("IsBVHValidForMesh_InvalidInput", "IsBVHValidForMesh: TargetMesh is Null"))
61   Возвращает TargetMesh
64 Если (TestBVH.Spatial.IsValid())
66   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (TestBVH.Spatial->GetMesh() == &ReadMesh) { bIsValid = TestBVH.Spatial->IsValid(false); } })
75 Возвращает TargetMesh
```

<a id="sym-648354"></a>

## UGeometryScriptLibrary_MeshSpatial::IsBVHValidForMesh::__anon240348dd0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 67 · function

```
UGeometryScriptLibrary_MeshSpatial::IsBVHValidForMesh::__anon240348dd0202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — [&]
68 Если (TestBVH.Spatial->GetMesh() == &ReadMesh)
70   Записывает в bIsValid значение TestBVH.Spatial->IsValid(false)
```

<a id="sym-648355"></a>

## UGeometryScriptLibrary_MeshSpatial::RebuildBVHForMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 79 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::RebuildBVHForMesh(UDynamicMesh * TargetMesh,FGeometryScriptDynamicMeshBVH & UpdateBVH,bool bOnlyIfInvalid,UGeometryScriptDebug * Debug)
```

AST · строки 79–108

```
85 Если (TargetMesh == nullptr)
87   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RebuildBVHForMesh_InvalidInput", "RebuildBVHForMesh: TargetMesh is Null"))
88   Возвращает TargetMesh
91 Если (UpdateBVH.Spatial.IsValid() == false)
93   Записывает в UpdateBVH.Spatial значение MakeShared<FDynamicMeshAABBTree3>()
96 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (bOnlyIfInvalid == false || UpdateBVH.Spatial->GetMesh() != &ReadMesh || UpdateBVH.Spatial->IsValid(false) == false) { UpdateBVH.Spatial->SetMesh(&ReadMesh, false); UpdateBVH.Spatial->Build(); // FWNTree does not support rebuilding like this? UpdateBVH.FWNTree = MakeShared<TFastWindingTree<FDynamicMesh3>>(UpdateBVH.Spatial.Get(), true); } })
107 Возвращает TargetMesh
```

<a id="sym-648356"></a>

## UGeometryScriptLibrary_MeshSpatial::RebuildBVHForMesh::__anon240348dd0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 97 · function

```
UGeometryScriptLibrary_MeshSpatial::RebuildBVHForMesh::__anon240348dd0302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 97–105

```
96 Захват лямбды — [&]
98 Если (bOnlyIfInvalid == false || UpdateBVH.Spatial->GetMesh() != &ReadMesh || UpdateBVH.Spatial->IsValid(false) == false)
100   Вызывает UpdateBVH.Spatial->SetMesh(&ReadMesh, false)
101   Вызывает UpdateBVH.Spatial->Build()
103   Записывает в UpdateBVH.FWNTree значение MakeShared<TFastWindingTree<FDynamicMesh3>>(UpdateBVH.Spatial.Get(), true)
```

<a id="sym-648357"></a>

## UGeometryScriptLibrary_MeshSpatial::FindNearestPointOnMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 112 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::FindNearestPointOnMesh(UDynamicMesh * TargetMesh,const FGeometryScriptDynamicMeshBVH & QueryBVH,FVector QueryPoint,FGeometryScriptSpatialQueryOptions Options,FGeometryScriptTrianglePoint & NearestResult,EGeometryScriptSearchOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

AST · строки 112–163

```
121 Записывает в Outcome значение EGeometryScriptSearchOutcomePins::NotFound
122 Записывает в NearestResult.bValid значение false
123 Если (TargetMesh == nullptr)
125   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("FindNearestPointOnMesh_InvalidInput", "FindNearestPointOnMesh: TargetMesh is Null"))
126   Возвращает TargetMesh
129 Объявляет — bool bHaveValidBVH = false;
130 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial.IsValid()) { TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries)) { bHaveValidBVH = true; IMeshSpatial::FQueryOptions QueryOptions; QueryOptions.MaxDistance = (Options.MaxDistance == 0) ? TNumericLimits<float>::Max() : Options.MaxDistance; double NearDistSqr = 0; int NearestTID = QueryBVH.Spatial->FindNearestTriangle( (FVector3d)QueryPoint, NearDistSqr, QueryOptions); if (NearestTID >= 0) { Outcome = EGeometryScriptSearchOutcomePins::Found; FDistPoint3Triangle3d Distance = TMeshQueries<FDynamicMesh3>::TriangleDistance(ReadMesh, NearestTID, (FVector3d)QueryPoint); NearestResult.bValid = true; NearestResult.TriangleID = NearestTID; NearestResult.Position = (FVector)Distance.ClosestTrianglePoint; NearestResult.BaryCoords = (FVector)Distance.TriangleBaryCoords; } } }); } })
157 Если (!bHaveValidBVH)
159   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("FindNearestPointOnMesh_InvalidBVH", "FindNearestPointOnMesh: QueryBVH is Invalid for this TargetMesh"))
162 Возвращает TargetMesh
```

<a id="sym-648358"></a>

## UGeometryScriptLibrary_MeshSpatial::FindNearestPointOnMesh::__anon240348dd0402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 131 · function

```
UGeometryScriptLibrary_MeshSpatial::FindNearestPointOnMesh::__anon240348dd0402(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 131–155

```
130 Захват лямбды — [&]
132 Если (QueryBVH.Spatial.IsValid())
134   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries)) { bHaveValidBVH = true; IMeshSpatial::FQueryOptions QueryOptions; QueryOptions.MaxDistance = (Options.MaxDistance == 0) ? TNumericLimits<float>::Max() : Options.MaxDistance; double NearDistSqr = 0; int NearestTID = QueryBVH.Spatial->FindNearestTriangle( (FVector3d)QueryPoint, NearDistSqr, QueryOptions); if (NearestTID >= 0) { Outcome = EGeometryScriptSearchOutcomePins::Found; FDistPoint3Triangle3d Distance = TMeshQueries<FDynamicMesh3>::TriangleDistance(ReadMesh, NearestTID, (FVector3d)QueryPoint); NearestResult.bValid = true; NearestResult.TriangleID = NearestTID; NearestResult.Position = (FVector)Distance.ClosestTrianglePoint; NearestResult.BaryCoords = (FVector)Distance.TriangleBaryCoords; } } })
```

<a id="sym-648359"></a>

## UGeometryScriptLibrary_MeshSpatial::FindNearestPointOnMesh::__anon240348dd0402::__anon240348dd0502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 135 · function

```
UGeometryScriptLibrary_MeshSpatial::FindNearestPointOnMesh::__anon240348dd0402::__anon240348dd0502(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 135–153

```
134 Захват лямбды — [&]
136 Если (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries))
138   Записывает в bHaveValidBVH значение true
139   Объявляет — IMeshSpatial::FQueryOptions QueryOptions;
140   Записывает в QueryOptions.MaxDistance значение (Options.MaxDistance == 0) ? TNumericLimits<float>::Max() : Options.MaxDistance
141   Объявляет — double NearDistSqr = 0;
142   Объявляет — int NearestTID = QueryBVH.Spatial->FindNearestTriangle( (FVector3d)QueryPoint, NearDistSqr, QueryOptions);
143   Если (NearestTID >= 0)
145     Записывает в Outcome значение EGeometryScriptSearchOutcomePins::Found
146     Объявляет — FDistPoint3Triangle3d Distance = TMeshQueries<FDynamicMesh3>::TriangleDistance(ReadMesh, NearestTID, (FVector3d)QueryPoint);
147     Записывает в NearestResult.bValid значение true
148     Записывает в NearestResult.TriangleID значение NearestTID
149     Записывает в NearestResult.Position значение (FVector)Distance.ClosestTrianglePoint
150     Записывает в NearestResult.BaryCoords значение (FVector)Distance.TriangleBaryCoords
```

<a id="sym-648360"></a>

## UGeometryScriptLibrary_MeshSpatial::FindNearestRayIntersectionWithMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 168 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::FindNearestRayIntersectionWithMesh(UDynamicMesh * TargetMesh,const FGeometryScriptDynamicMeshBVH & QueryBVH,FVector RayOrigin,FVector RayDirection,FGeometryScriptSpatialQueryOptions Options,FGeometryScriptRayHitResult & HitResult,EGeometryScriptSearchOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

AST · строки 168–222

```
178 Записывает в Outcome значение EGeometryScriptSearchOutcomePins::NotFound
179 Записывает в HitResult.bHit значение false
181 Если (TargetMesh == nullptr)
183   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("FindNearestRayIntersectionWithMesh_InvalidInput", "FindNearestRayIntersectionWithMesh: TargetMesh is Null"))
184   Возвращает TargetMesh
187 Объявляет — bool bHaveValidBVH = false;
188 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial.IsValid()) { TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries)) { bHaveValidBVH = true; IMeshSpatial::FQueryOptions QueryOptions; QueryOptions.MaxDistance = (Options.MaxDistance == 0) ? TNumericLimits<float>::Max() : Options.MaxDistance; FRay3d Ray((FVector3d)RayOrigin, Normalized((FVector3d)RayDirection)); int HitTID = QueryBVH.Spatial->FindNearestHitTriangle(Ray, QueryOptions); if (HitTID >= 0) { Outcome = EGeometryScriptSearchOutcomePins::Found; FIntrRay3Triangle3d Intersection = TMeshQueries<FDynamicMesh3>::TriangleIntersection(ReadMesh, HitTID, Ray); HitResult.RayParameter = Intersection.RayParameter; HitResult.bHit = true; HitResult.HitTriangleID = HitTID; HitResult.HitPosition = Ray.PointAt(Intersection.RayParameter); HitResult.HitBaryCoords = (FVector)Intersection.TriangleBaryCoords; } } }); } })
216 Если (!bHaveValidBVH)
218   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("FindNearestRayIntersectionWithMesh_InvalidBVH", "FindNearestRayIntersectionWithMesh: QueryBVH is Invalid for this TargetMesh"))
221 Возвращает TargetMesh
```

<a id="sym-648361"></a>

## UGeometryScriptLibrary_MeshSpatial::FindNearestRayIntersectionWithMesh::__anon240348dd0602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 189 · function

```
UGeometryScriptLibrary_MeshSpatial::FindNearestRayIntersectionWithMesh::__anon240348dd0602(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 189–214

```
188 Захват лямбды — [&]
190 Если (QueryBVH.Spatial.IsValid())
192   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries)) { bHaveValidBVH = true; IMeshSpatial::FQueryOptions QueryOptions; QueryOptions.MaxDistance = (Options.MaxDistance == 0) ? TNumericLimits<float>::Max() : Options.MaxDistance; FRay3d Ray((FVector3d)RayOrigin, Normalized((FVector3d)RayDirection)); int HitTID = QueryBVH.Spatial->FindNearestHitTriangle(Ray, QueryOptions); if (HitTID >= 0) { Outcome = EGeometryScriptSearchOutcomePins::Found; FIntrRay3Triangle3d Intersection = TMeshQueries<FDynamicMesh3>::TriangleIntersection(ReadMesh, HitTID, Ray); HitResult.RayParameter = Intersection.RayParameter; HitResult.bHit = true; HitResult.HitTriangleID = HitTID; HitResult.HitPosition = Ray.PointAt(Intersection.RayParameter); HitResult.HitBaryCoords = (FVector)Intersection.TriangleBaryCoords; } } })
```

<a id="sym-648362"></a>

## UGeometryScriptLibrary_MeshSpatial::FindNearestRayIntersectionWithMesh::__anon240348dd0602::__anon240348dd0702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 193 · function

```
UGeometryScriptLibrary_MeshSpatial::FindNearestRayIntersectionWithMesh::__anon240348dd0602::__anon240348dd0702(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 193–212

```
192 Захват лямбды — [&]
194 Если (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries))
196   Записывает в bHaveValidBVH значение true
197   Объявляет — IMeshSpatial::FQueryOptions QueryOptions;
198   Записывает в QueryOptions.MaxDistance значение (Options.MaxDistance == 0) ? TNumericLimits<float>::Max() : Options.MaxDistance
199   Объявляет — FRay3d Ray((FVector3d)RayOrigin, Normalized((FVector3d)RayDirection));
200   Объявляет — int HitTID = QueryBVH.Spatial->FindNearestHitTriangle(Ray, QueryOptions);
201   Если (HitTID >= 0)
203     Записывает в Outcome значение EGeometryScriptSearchOutcomePins::Found
204     Объявляет — FIntrRay3Triangle3d Intersection = TMeshQueries<FDynamicMesh3>::TriangleIntersection(ReadMesh, HitTID, Ray);
205     Записывает в HitResult.RayParameter значение Intersection.RayParameter
206     Записывает в HitResult.bHit значение true
207     Записывает в HitResult.HitTriangleID значение HitTID
208     Записывает в HitResult.HitPosition значение Ray.PointAt(Intersection.RayParameter)
209     Записывает в HitResult.HitBaryCoords значение (FVector)Intersection.TriangleBaryCoords
```

<a id="sym-648363"></a>

## UGeometryScriptLibrary_MeshSpatial::IsPointInsideMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 229 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::IsPointInsideMesh(UDynamicMesh * TargetMesh,const FGeometryScriptDynamicMeshBVH & QueryBVH,FVector QueryPoint,FGeometryScriptSpatialQueryOptions Options,bool & bIsInside,EGeometryScriptContainmentOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

AST · строки 229–273

```
238 Записывает в Outcome значение EGeometryScriptContainmentOutcomePins::Outside
239 Записывает в bIsInside значение false
241 Если (TargetMesh == nullptr)
243   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("IsPointInsideMesh_InvalidInput", "IsPointInsideMesh: TargetMesh is Null"))
244   Возвращает TargetMesh
247 Объявляет — bool bHaveValidBVH = false;
248 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial.IsValid() && QueryBVH.FWNTree.IsValid()) { TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries)) { bHaveValidBVH = true; bIsInside = QueryBVH.FWNTree->IsInside((FVector3d)QueryPoint, Options.WindingIsoThreshold); if (bIsInside) { Outcome = EGeometryScriptContainmentOutcomePins::Inside; } } }); } })
267 Если (!bHaveValidBVH)
269   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("IsPointInsideMesh_InvalidBVH", "IsPointInsideMesh: QueryBVH is Invalid for this TargetMesh"))
272 Возвращает TargetMesh
```

<a id="sym-648364"></a>

## UGeometryScriptLibrary_MeshSpatial::IsPointInsideMesh::__anon240348dd0802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 249 · function

```
UGeometryScriptLibrary_MeshSpatial::IsPointInsideMesh::__anon240348dd0802(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 249–265

```
248 Захват лямбды — [&]
250 Если (QueryBVH.Spatial.IsValid() && QueryBVH.FWNTree.IsValid())
252   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries)) { bHaveValidBVH = true; bIsInside = QueryBVH.FWNTree->IsInside((FVector3d)QueryPoint, Options.WindingIsoThreshold); if (bIsInside) { Outcome = EGeometryScriptContainmentOutcomePins::Inside; } } })
```

<a id="sym-648365"></a>

## UGeometryScriptLibrary_MeshSpatial::IsPointInsideMesh::__anon240348dd0802::__anon240348dd0902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 253 · function

```
UGeometryScriptLibrary_MeshSpatial::IsPointInsideMesh::__anon240348dd0802::__anon240348dd0902(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 253–263

```
252 Захват лямбды — [&]
254 Если (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries))
256   Записывает в bHaveValidBVH значение true
257   Записывает в bIsInside значение QueryBVH.FWNTree->IsInside((FVector3d)QueryPoint, Options.WindingIsoThreshold)
258   Если (bIsInside)
260     Записывает в Outcome значение EGeometryScriptContainmentOutcomePins::Inside
```

<a id="sym-648366"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 277 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH(UDynamicMesh * TargetMesh,const FGeometryScriptDynamicMeshBVH & QueryBVH,FBox QueryBox,FGeometryScriptSpatialQueryOptions Options,FGeometryScriptMeshSelection & SelectionOut,EGeometryScriptMeshSelectionType SelectionType,int MinNumTrianglePoints,UGeometryScriptDebug * Debug)
```

AST · строки 277–419

```
287 Записывает в MinNumTrianglePoints значение FMath::Clamp(MinNumTrianglePoints, 1, 3)
289 Если (TargetMesh == nullptr)
291   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SelectMeshElementsInBoxWithBVH_InvalidInput", "SelectMeshElementsInBoxWithBVH: TargetMesh is Null"))
292   Возвращает TargetMesh
295 Объявляет — FAxisAlignedBox3d QueryBounds(QueryBox);
296 Объявляет — IMeshSpatial::FQueryOptions QueryOptions;
297 Записывает в QueryOptions.MaxDistance значение (Options.MaxDistance == 0) ? TNumericLimits<float>::Max() : Options.MaxDistance
299 Объявляет — FGeometrySelection GeoSelection;
301 Объявляет — auto TriangleIntersectionTest = [](const FDynamicMesh3& Mesh, int32 TriangleID, const FAxisAlignedBox3d& Box, int MinNumTrianglePoints) -> bool { FIndex3i Tri = Mesh.GetTriangle(TriangleID); int NumContained = (Box.Contains(Mesh.GetVertex(Tri.A)) ? 1 : 0) + (Box.Contains(Mesh.GetVertex(Tri.B)) ? 1 : 0) + (Box.Contains(Mesh.GetVertex(Tri.C)) ? 1 : 0); return (NumContained >= MinNumTrianglePoints); };
311 Объявляет — bool bHaveValidBVH = false;
312 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial.IsValid()) { TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries)) { if (SelectionType == EGeometryScriptMeshSelectionType::Vertices) { GeoSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle); FDynamicMeshAABBTree3::FTreeTraversal Traversal; Traversal.NextBoxF = [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }; Traversal.NextTriangleF = [&ReadMesh,&GeoSelection,QueryBounds](int TriangleID) { FIndex3i Tri = ReadMesh.GetTriangle(TriangleID); for (int32 k = 0; k < 3; ++k) { if ( QueryBounds.Contains( ReadMesh.GetVertex(Tri[k])) ) { GeoSelection.Selection.Add(FGeoSelectionID::MeshVertex(Tri[k]).Encoded()); } } }; QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions); } else if (SelectionType == EGeometryScriptMeshSelectionType::Triangles) { GeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle); FDynamicMeshAABBTree3::FTreeTraversal Traversal; Traversal.NextBoxF = [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }; Traversal.NextTriangleF = [&](int TriangleID) { if (TriangleIntersectionTest(ReadMesh, TriangleID, QueryBounds, MinNumTrianglePoints)) { GeoSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded()); } }; QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions); } else if (SelectionType == EGeometryScriptMeshSelectionType::Edges) { int32 UseMinNumEdgePoints = FMath::Clamp(MinNumTrianglePoints, 1, 2); GeoSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle); FDynamicMeshAABBTree3::FTreeTraversal Traversal; Traversal.NextBoxF = [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }; Traversal.NextTriangleF = [&ReadMesh, &GeoSelection, QueryBounds, UseMinNumEdgePoints](int TriangleID) { FIndex3i Tri = ReadMesh.GetTriangle(TriangleID); bool ContainsV[3]{}; for (int32 k = 0; k < 3; ++k) { ContainsV[k] = QueryBounds.Contains(ReadMesh.GetVertex(Tri[k])); } for (int32 Idx = 0, PrevIdx = 2; Idx < 3; PrevIdx = Idx++) { int32 ContainCount = (int32)ContainsV[Idx] + (int32)ContainsV[PrevIdx]; if (ContainCount >= UseMinNumEdgePoints) { GeoSelection.Selection.Add(FMeshTriEdgeID(TriangleID, PrevIdx).Encoded()); } } }; QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions); } else if (SelectionType == EGeometryScriptMeshSelectionType::Polygroups) { TArray<int32> UniqueGroups; TArray<FIndex2i> GroupTriPairs; FDynamicMeshAABBTree3::FTreeTraversal Traversal; Traversal.NextBoxF = [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }; Traversal.NextTriangleF = [&](int TriangleID) { if (TriangleIntersectionTest(ReadMesh, TriangleID, QueryBounds, MinNumTrianglePoints)) { int32 GroupID = ReadMesh.GetTriangleGroup(TriangleID); if (UniqueGroups.Contains(GroupID) == false) { UniqueGroups.Add(GroupID); GroupTriPairs.Add(FIndex2i(TriangleID, GroupID)); } } }; QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions); GeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Polygroup); for (FIndex2i Pair : GroupTriPairs) { GeoSelection.Selection.Add(FGeoSelectionID::GroupFace(Pair.A, Pair.B).Encoded()); } } } }); } })
410 Если (!bHaveValidBVH)
412   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("IsPointInsideMesh_InvalidBVH", "IsPointInsideMesh: QueryBVH is Invalid for this TargetMesh"))
415 Вызывает SelectionOut.SetSelection(MoveTemp(GeoSelection))
418 Возвращает TargetMesh
```

<a id="sym-648367"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 302 · function

```
bool UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0a02(const FDynamicMesh3& Mesh, int32 TriangleID, const FAxisAlignedBox3d& Box, int MinNumTrianglePoints)
```

Лямбда AST · строки 302–309

```
301 Захват лямбды — []
303 Объявляет — FIndex3i Tri = Mesh.GetTriangle(TriangleID);
304 Объявляет — int NumContained = (Box.Contains(Mesh.GetVertex(Tri.A)) ? 1 : 0) + (Box.Contains(Mesh.GetVertex(Tri.B)) ? 1 : 0) + (Box.Contains(Mesh.GetVertex(Tri.C)) ? 1 : 0);
308 Возвращает (NumContained >= MinNumTrianglePoints)
```

<a id="sym-648368"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 313 · function

```
UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 313–408

```
312 Захват лямбды — [&]
314 Если (QueryBVH.Spatial.IsValid())
316   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries)) { if (SelectionType == EGeometryScriptMeshSelectionType::Vertices) { GeoSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle); FDynamicMeshAABBTree3::FTreeTraversal Traversal; Traversal.NextBoxF = [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }; Traversal.NextTriangleF = [&ReadMesh,&GeoSelection,QueryBounds](int TriangleID) { FIndex3i Tri = ReadMesh.GetTriangle(TriangleID); for (int32 k = 0; k < 3; ++k) { if ( QueryBounds.Contains( ReadMesh.GetVertex(Tri[k])) ) { GeoSelection.Selection.Add(FGeoSelectionID::MeshVertex(Tri[k]).Encoded()); } } }; QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions); } else if (SelectionType == EGeometryScriptMeshSelectionType::Triangles) { GeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle); FDynamicMeshAABBTree3::FTreeTraversal Traversal; Traversal.NextBoxF = [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }; Traversal.NextTriangleF = [&](int TriangleID) { if (TriangleIntersectionTest(ReadMesh, TriangleID, QueryBounds, MinNumTrianglePoints)) { GeoSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded()); } }; QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions); } else if (SelectionType == EGeometryScriptMeshSelectionType::Edges) { int32 UseMinNumEdgePoints = FMath::Clamp(MinNumTrianglePoints, 1, 2); GeoSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle); FDynamicMeshAABBTree3::FTreeTraversal Traversal; Traversal.NextBoxF = [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }; Traversal.NextTriangleF = [&ReadMesh, &GeoSelection, QueryBounds, UseMinNumEdgePoints](int TriangleID) { FIndex3i Tri = ReadMesh.GetTriangle(TriangleID); bool ContainsV[3]{}; for (int32 k = 0; k < 3; ++k) { ContainsV[k] = QueryBounds.Contains(ReadMesh.GetVertex(Tri[k])); } for (int32 Idx = 0, PrevIdx = 2; Idx < 3; PrevIdx = Idx++) { int32 ContainCount = (int32)ContainsV[Idx] + (int32)ContainsV[PrevIdx]; if (ContainCount >= UseMinNumEdgePoints) { GeoSelection.Selection.Add(FMeshTriEdgeID(TriangleID, PrevIdx).Encoded()); } } }; QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions); } else if (SelectionType == EGeometryScriptMeshSelectionType::Polygroups) { TArray<int32> UniqueGroups; TArray<FIndex2i> GroupTriPairs; FDynamicMeshAABBTree3::FTreeTraversal Traversal; Traversal.NextBoxF = [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }; Traversal.NextTriangleF = [&](int TriangleID) { if (TriangleIntersectionTest(ReadMesh, TriangleID, QueryBounds, MinNumTrianglePoints)) { int32 GroupID = ReadMesh.GetTriangleGroup(TriangleID); if (UniqueGroups.Contains(GroupID) == false) { UniqueGroups.Add(GroupID); GroupTriPairs.Add(FIndex2i(TriangleID, GroupID)); } } }; QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions); GeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Polygroup); for (FIndex2i Pair : GroupTriPairs) { GeoSelection.Selection.Add(FGeoSelectionID::GroupFace(Pair.A, Pair.B).Encoded()); } } } })
```

<a id="sym-648369"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 317 · function

```
UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 317–405

```
316 Захват лямбды — [&]
318 Если (QueryBVH.Spatial->GetMesh() == &ReadMesh && QueryBVH.Spatial->IsValid(Options.bAllowUnsafeModifiedQueries))
320   Если (SelectionType == EGeometryScriptMeshSelectionType::Vertices)
322     Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle)
324     Объявляет — FDynamicMeshAABBTree3::FTreeTraversal Traversal;
325     Записывает в Traversal.NextBoxF значение [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }
326     Записывает в Traversal.NextTriangleF значение [&ReadMesh,&GeoSelection,QueryBounds](int TriangleID) { FIndex3i Tri = ReadMesh.GetTriangle(TriangleID); for (int32 k = 0; k < 3; ++k) { if ( QueryBounds.Contains( ReadMesh.GetVertex(Tri[k])) ) { GeoSelection.Selection.Add(FGeoSelectionID::MeshVertex(Tri[k]).Encoded()); } } }
337     Вызывает QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions)
339   Иначе
339     Если (SelectionType == EGeometryScriptMeshSelectionType::Triangles)
341       Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle)
342       Объявляет — FDynamicMeshAABBTree3::FTreeTraversal Traversal;
343       Записывает в Traversal.NextBoxF значение [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }
344       Записывает в Traversal.NextTriangleF значение [&](int TriangleID) { if (TriangleIntersectionTest(ReadMesh, TriangleID, QueryBounds, MinNumTrianglePoints)) { GeoSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded()); } }
351       Вызывает QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions)
353     Иначе
353       Если (SelectionType == EGeometryScriptMeshSelectionType::Edges)
355         Объявляет — int32 UseMinNumEdgePoints = FMath::Clamp(MinNumTrianglePoints, 1, 2);
356         Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
357         Объявляет — FDynamicMeshAABBTree3::FTreeTraversal Traversal;
358         Записывает в Traversal.NextBoxF значение [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }
359         Записывает в Traversal.NextTriangleF значение [&ReadMesh, &GeoSelection, QueryBounds, UseMinNumEdgePoints](int TriangleID) { FIndex3i Tri = ReadMesh.GetTriangle(TriangleID); bool ContainsV[3]{}; for (int32 k = 0; k < 3; ++k) { ContainsV[k] = QueryBounds.Contains(ReadMesh.GetVertex(Tri[k])); } for (int32 Idx = 0, PrevIdx = 2; Idx < 3; PrevIdx = Idx++) { int32 ContainCount = (int32)ContainsV[Idx] + (int32)ContainsV[PrevIdx]; if (ContainCount >= UseMinNumEdgePoints) { GeoSelection.Selection.Add(FMeshTriEdgeID(TriangleID, PrevIdx).Encoded()); } } }
376         Вызывает QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions)
378       Иначе
378         Если (SelectionType == EGeometryScriptMeshSelectionType::Polygroups)
380           Объявляет — TArray<int32> UniqueGroups;
381           Объявляет — TArray<FIndex2i> GroupTriPairs;
382           Объявляет — FDynamicMeshAABBTree3::FTreeTraversal Traversal;
383           Записывает в Traversal.NextBoxF значение [QueryBounds](const FAxisAlignedBox3d& Box, int Depth) { return Box.Intersects(QueryBounds); }
384           Записывает в Traversal.NextTriangleF значение [&](int TriangleID) { if (TriangleIntersectionTest(ReadMesh, TriangleID, QueryBounds, MinNumTrianglePoints)) { int32 GroupID = ReadMesh.GetTriangleGroup(TriangleID); if (UniqueGroups.Contains(GroupID) == false) { UniqueGroups.Add(GroupID); GroupTriPairs.Add(FIndex2i(TriangleID, GroupID)); } } }
396           Вызывает QueryBVH.Spatial->DoTraversal(Traversal, QueryOptions)
398           Вызывает GeoSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Polygroup)
399           Перебор — for (FIndex2i Pair : GroupTriPairs)
401             Вызывает GeoSelection.Selection.Add(FGeoSelectionID::GroupFace(Pair.A, Pair.B).Encoded())
```

<a id="sym-648370"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd0d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 325 · function

```
UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd0d02(const FAxisAlignedBox3d& Box, int Depth)
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — [QueryBounds]
325 Возвращает Box.Intersects(QueryBounds)
```

<a id="sym-648371"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd0e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 327 · function

```
UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd0e02(int TriangleID)
```

Лямбда AST · строки 327–336

```
326 Захват лямбды — [&ReadMesh,&GeoSelection,QueryBounds]
328 Объявляет — FIndex3i Tri = ReadMesh.GetTriangle(TriangleID);
329 Цикл — for (int32 k = 0; k < 3; ++k)
331   Если ( QueryBounds.Contains( ReadMesh.GetVertex(Tri[k])) )
333     Вызывает GeoSelection.Selection.Add(FGeoSelectionID::MeshVertex(Tri[k]).Encoded())
```

<a id="sym-648372"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd0f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 343 · function

```
UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd0f02(const FAxisAlignedBox3d& Box, int Depth)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [QueryBounds]
343 Возвращает Box.Intersects(QueryBounds)
```

<a id="sym-648373"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd1002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 345 · function

```
UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd1002(int TriangleID)
```

Лямбда AST · строки 345–350

```
344 Захват лямбды — [&]
346 Если (TriangleIntersectionTest(ReadMesh, TriangleID, QueryBounds, MinNumTrianglePoints))
348   Вызывает GeoSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded())
```

<a id="sym-648374"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd1102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 358 · function

```
UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd1102(const FAxisAlignedBox3d& Box, int Depth)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [QueryBounds]
358 Возвращает Box.Intersects(QueryBounds)
```

<a id="sym-648375"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd1202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 360 · function

```
UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd1202(int TriangleID)
```

Лямбда AST · строки 360–375

```
359 Захват лямбды — [&ReadMesh, &GeoSelection, QueryBounds, UseMinNumEdgePoints]
361 Объявляет — FIndex3i Tri = ReadMesh.GetTriangle(TriangleID);
362 Объявляет — bool ContainsV[3]{};
363 Цикл — for (int32 k = 0; k < 3; ++k)
365   Записывает в ContainsV[k] значение QueryBounds.Contains(ReadMesh.GetVertex(Tri[k]))
367 Цикл — for (int32 Idx = 0, PrevIdx = 2; Idx < 3; PrevIdx = Idx++)
369   Объявляет — int32 ContainCount = (int32)ContainsV[Idx] + (int32)ContainsV[PrevIdx];
370   Если (ContainCount >= UseMinNumEdgePoints)
372     Вызывает GeoSelection.Selection.Add(FMeshTriEdgeID(TriangleID, PrevIdx).Encoded())
```

<a id="sym-648376"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd1302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 383 · function

```
UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd1302(const FAxisAlignedBox3d& Box, int Depth)
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — [QueryBounds]
383 Возвращает Box.Intersects(QueryBounds)
```

<a id="sym-648377"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd1402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSpatialFunctions.cpp, строка 385 · function

```
UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH::__anon240348dd0b02::__anon240348dd0c02::__anon240348dd1402(int TriangleID)
```

Лямбда AST · строки 385–395

```
384 Захват лямбды — [&]
386 Если (TriangleIntersectionTest(ReadMesh, TriangleID, QueryBounds, MinNumTrianglePoints))
388   Объявляет — int32 GroupID = ReadMesh.GetTriangleGroup(TriangleID);
389   Если (UniqueGroups.Contains(GroupID) == false)
391     Вызывает UniqueGroups.Add(GroupID)
392     Вызывает GroupTriPairs.Add(FIndex2i(TriangleID, GroupID))
```

<a id="sym-648378"></a>

## UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyPNTessellation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSubdivideFunctions.cpp, строка 20 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyPNTessellation(UDynamicMesh * TargetMesh,FGeometryScriptPNTessellateOptions Options,int TessellationLevel,UGeometryScriptDebug * Debug)
```

AST · строки 20–57

```
26 Если (TargetMesh == nullptr)
28   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyPNTessellation_InvalidInput", "ApplyPNTessellation: TargetMesh is Null"))
29   Возвращает TargetMesh
31 Если (TessellationLevel <= 0)
33   Возвращает TargetMesh
36 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FPNTriangles Tessellator(&EditMesh); Tessellator.TessellationLevel = TessellationLevel; Tessellator.bRecalculateNormals = Options.bRecomputeNormals; if (Tessellator.Validate() != EOperationValidationResult::Ok) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyPNTessellation_Error", "ApplyPNTessellation: The inputs are invalid")); return; } if (Tessellator.Compute() == false) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyPNTessellation_Failed", "ApplyPNTessellation: Tessellation failed")); return; } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
56 Возвращает TargetMesh
```

<a id="sym-648379"></a>

## UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyPNTessellation::__anonb8b0dcce0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSubdivideFunctions.cpp, строка 37 · function

```
UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyPNTessellation::__anonb8b0dcce0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 37–54

```
36 Захват лямбды — [&]
38 Объявляет — FPNTriangles Tessellator(&EditMesh);
39 Записывает в Tessellator.TessellationLevel значение TessellationLevel
40 Записывает в Tessellator.bRecalculateNormals значение Options.bRecomputeNormals
42 Если (Tessellator.Validate() != EOperationValidationResult::Ok)
44   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyPNTessellation_Error", "ApplyPNTessellation: The inputs are invalid"))
45   Завершает вызов без значения
48 Если (Tessellator.Compute() == false)
50   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyPNTessellation_Failed", "ApplyPNTessellation: Tessellation failed"))
51   Завершает вызов без значения
```

<a id="sym-648380"></a>

## UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyUniformTessellation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSubdivideFunctions.cpp, строка 59 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyUniformTessellation(UDynamicMesh * TargetMesh,int TessellationLevel,UGeometryScriptDebug * Debug)
```

AST · строки 59–92

```
64 Если (TargetMesh == nullptr)
66   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyUniformTessellation_InvalidInput", "ApplyUniformTessellation: TargetMesh is Null"))
67   Возвращает TargetMesh
69 Если (TessellationLevel <= 0)
71   Возвращает TargetMesh
74 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FUniformTessellate Tessellator(&EditMesh); Tessellator.TessellationNum = TessellationLevel; if (Tessellator.Validate() != EOperationValidationResult::Ok) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyUniformTessellation_Error", "ApplyUniformTessellation: The inputs are invalid")); return; } if (Tessellator.Compute() == false) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyUniformTessellation_Failed", "ApplyUniformTessellation: Tessellation failed")); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
91 Возвращает TargetMesh
```

<a id="sym-648381"></a>

## UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyUniformTessellation::__anonb8b0dcce0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSubdivideFunctions.cpp, строка 75 · function

```
UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyUniformTessellation::__anonb8b0dcce0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 75–89

```
74 Захват лямбды — [&]
76 Объявляет — FUniformTessellate Tessellator(&EditMesh);
77 Записывает в Tessellator.TessellationNum значение TessellationLevel
79 Если (Tessellator.Validate() != EOperationValidationResult::Ok)
81   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyUniformTessellation_Error", "ApplyUniformTessellation: The inputs are invalid"))
82   Завершает вызов без значения
85 Если (Tessellator.Compute() == false)
87   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyUniformTessellation_Failed", "ApplyUniformTessellation: Tessellation failed"))
```

<a id="sym-648382"></a>

## UGeometryScriptLibrary_MeshSubdivideFunctions::ApplySelectiveTessellation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSubdivideFunctions.cpp, строка 95 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshSubdivideFunctions::ApplySelectiveTessellation(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptSelectiveTessellateOptions Options,int TessellationLevel,ESelectiveTessellatePatternType PatternType,UGeometryScriptDebug * Debug)
```

AST · строки 95–168

```
103 Если (TargetMesh == nullptr)
105   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyAdapativeTessellation_InvalidInput", "ApplyAdapativeTessellation: TargetMesh is Null"))
106   Возвращает TargetMesh
108 Если (TessellationLevel <= 0)
110   Возвращает TargetMesh
112 Если (PatternType != ESelectiveTessellatePatternType::ConcentricRings)
114   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyAdapativeTessellation_InvalidPatternTypeNew", "ApplyAdapativeTessellation: Only ConcentricRings pattern is currently supported"))
115   Возвращает TargetMesh
117 Если (Selection.IsEmpty() && Options.EmptyBehavior != EGeometryScriptEmptySelectionBehavior::FullMeshSelection )
119   Возвращает TargetMesh
122 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FDynamicMesh3 TessellatedMesh; FSelectiveTessellate Tessellator(&EditMesh, &TessellatedMesh); TArray<int32> Triangles; Selection.ConvertToMeshIndexArray(EditMesh, Triangles, EGeometryScriptIndexType::Triangle); if (Triangles.Num() == 0 && Options.EmptyBehavior != EGeometryScriptEmptySelectionBehavior::FullMeshSelection) { return; } TUniquePtr<FTessellationPattern> Pattern; if (PatternType == ESelectiveTessellatePatternType::ConcentricRings) { Pattern = (Triangles.Num() > 0) ? FSelectiveTessellate::CreateConcentricRingsTessellationPattern(&EditMesh, TessellationLevel, Triangles) : FSelectiveTessellate::CreateConcentricRingsTessellationPattern(&EditMesh, TessellationLevel); } else { checkSlow(false); return; } Tessellator.SetPattern(Pattern.Get()); Tessellator.bUseParallel = Options.bEnableMultithreading; if (Tessellator.Validate() != EOperationValidationResult::Ok) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyAdapativeTessellation_Error", "ApplyAdapativeTessellation: The inputs are invalid")); return; } if (Tessellator.Compute() == false) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyAdapativeTessellate_Failed", "ApplyAdapativeTessellate: Tessellation failed")); } else { EditMesh = MoveTemp(TessellatedMesh); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
167 Возвращает TargetMesh
```

<a id="sym-648383"></a>

## UGeometryScriptLibrary_MeshSubdivideFunctions::ApplySelectiveTessellation::__anonb8b0dcce0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshSubdivideFunctions.cpp, строка 123 · function

```
UGeometryScriptLibrary_MeshSubdivideFunctions::ApplySelectiveTessellation::__anonb8b0dcce0302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 123–165

```
122 Захват лямбды — [&]
124 Объявляет — FDynamicMesh3 TessellatedMesh;
125 Объявляет — FSelectiveTessellate Tessellator(&EditMesh, &TessellatedMesh);
127 Объявляет — TArray<int32> Triangles;
128 Вызывает Selection.ConvertToMeshIndexArray(EditMesh, Triangles, EGeometryScriptIndexType::Triangle)
129 Если (Triangles.Num() == 0 && Options.EmptyBehavior != EGeometryScriptEmptySelectionBehavior::FullMeshSelection)
131   Завершает вызов без значения
134 Объявляет — TUniquePtr<FTessellationPattern> Pattern;
135 Если (PatternType == ESelectiveTessellatePatternType::ConcentricRings)
137   Записывает в Pattern значение (Triangles.Num() > 0) ? FSelectiveTessellate::CreateConcentricRingsTessellationPattern(&EditMesh, TessellationLevel, Triangles) : FSelectiveTessellate::CreateConcentricRingsTessellationPattern(&EditMesh, TessellationLevel)
141 Иначе
143   Вызывает checkSlow(false)
144   Завершает вызов без значения
147 Вызывает Tessellator.SetPattern(Pattern.Get())
148 Записывает в Tessellator.bUseParallel значение Options.bEnableMultithreading
150 Если (Tessellator.Validate() != EOperationValidationResult::Ok)
152   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyAdapativeTessellation_Error", "ApplyAdapativeTessellation: The inputs are invalid"))
153   Завершает вызов без значения
156 Если (Tessellator.Compute() == false)
158   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyAdapativeTessellate_Failed", "ApplyAdapativeTessellate: Tessellation failed"))
160 Иначе
162   Записывает в EditMesh значение MoveTemp(TessellatedMesh)
```

<a id="sym-648384"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TransformMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 17 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::TransformMesh(UDynamicMesh * TargetMesh,FTransform Transform,bool bFixOrientationForNegativeScale,UGeometryScriptDebug * Debug)
```

AST · строки 17–37

```
23 Если (TargetMesh == nullptr)
25   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("TransformMesh_InvalidInput", "TransformMesh: TargetMesh is Null"))
26   Возвращает TargetMesh
30 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { MeshTransforms::ApplyTransform(EditMesh, (FTransformSRT3d)Transform, bFixOrientationForNegativeScale); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
36 Возвращает TargetMesh
```

<a id="sym-648385"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TransformMesh::__anon84feee2b0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 31 · function

```
UGeometryScriptLibrary_MeshTransformFunctions::TransformMesh::__anon84feee2b0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 31–34

```
30 Захват лямбды — [&]
32 Вызывает MeshTransforms::ApplyTransform(EditMesh, (FTransformSRT3d)Transform, bFixOrientationForNegativeScale)
```

<a id="sym-648386"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 39 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMesh(UDynamicMesh * TargetMesh,FTransform Transform,bool bFixOrientationForNegativeScale,UGeometryScriptDebug * Debug)
```

AST · строки 39–59

```
45 Если (TargetMesh == nullptr)
47   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("InverseTransformMesh_InvalidInput", "InverseTransformMesh: TargetMesh is Null"))
48   Возвращает TargetMesh
52 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { MeshTransforms::ApplyTransformInverse(EditMesh, (FTransformSRT3d)Transform, bFixOrientationForNegativeScale); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
58 Возвращает TargetMesh
```

<a id="sym-648387"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMesh::__anon84feee2b0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 53 · function

```
UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMesh::__anon84feee2b0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [&]
54 Вызывает MeshTransforms::ApplyTransformInverse(EditMesh, (FTransformSRT3d)Transform, bFixOrientationForNegativeScale)
```

<a id="sym-648388"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TranslateMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 62 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::TranslateMesh(UDynamicMesh * TargetMesh,FVector Translation,UGeometryScriptDebug * Debug)
```

AST · строки 62–81

```
67 Если (TargetMesh == nullptr)
69   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("TranslateMesh_InvalidInput", "TranslateMesh: TargetMesh is Null"))
70   Возвращает TargetMesh
74 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { MeshTransforms::Translate(EditMesh, (FVector3d)Translation); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
80 Возвращает TargetMesh
```

<a id="sym-648389"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TranslateMesh::__anon84feee2b0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 75 · function

```
UGeometryScriptLibrary_MeshTransformFunctions::TranslateMesh::__anon84feee2b0302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 75–78

```
74 Захват лямбды — [&]
76 Вызывает MeshTransforms::Translate(EditMesh, (FVector3d)Translation)
```

<a id="sym-648390"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::RotateMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 84 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::RotateMesh(UDynamicMesh * TargetMesh,FRotator Rotation,FVector RotationOrigin,UGeometryScriptDebug * Debug)
```

AST · строки 84–103

```
90 Если (TargetMesh == nullptr)
92   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RotateMesh_InvalidInput", "RotateMesh: TargetMesh is Null"))
93   Возвращает TargetMesh
97 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { MeshTransforms::Rotate(EditMesh, Rotation, RotationOrigin); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
102 Возвращает TargetMesh
```

<a id="sym-648391"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::RotateMesh::__anon84feee2b0402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 98 · function

```
UGeometryScriptLibrary_MeshTransformFunctions::RotateMesh::__anon84feee2b0402(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [&]
99 Вызывает MeshTransforms::Rotate(EditMesh, Rotation, RotationOrigin)
```

<a id="sym-648392"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::ScaleMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 106 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::ScaleMesh(UDynamicMesh * TargetMesh,FVector Scale,FVector ScaleOrigin,bool bFixOrientationForNegativeScale,UGeometryScriptDebug * Debug)
```

AST · строки 106–127

```
113 Если (TargetMesh == nullptr)
115   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ScaleMesh_InvalidInput", "ScaleMesh: TargetMesh is Null"))
116   Возвращает TargetMesh
120 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { MeshTransforms::Scale(EditMesh, (FVector3d)Scale, (FVector3d)ScaleOrigin, bFixOrientationForNegativeScale); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
126 Возвращает TargetMesh
```

<a id="sym-648393"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::ScaleMesh::__anon84feee2b0502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 121 · function

```
UGeometryScriptLibrary_MeshTransformFunctions::ScaleMesh::__anon84feee2b0502(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — [&]
122 Вызывает MeshTransforms::Scale(EditMesh, (FVector3d)Scale, (FVector3d)ScaleOrigin, bFixOrientationForNegativeScale)
```

<a id="sym-648394"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TransformMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 135 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::TransformMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FTransform Transform,UGeometryScriptDebug * Debug)
```

AST · строки 135–165

```
141 Если (TargetMesh == nullptr)
143   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("TransformMeshSelection_InvalidInput", "TransformMeshSelection: TargetMesh is Null"))
144   Возвращает TargetMesh
148 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { TArray<int32> Vertices; Selection.ConvertToMeshIndexArray(EditMesh, Vertices, EGeometryScriptIndexType::Vertex); for ( int32 vid : Vertices) { if (EditMesh.IsVertex(vid)) { EditMesh.SetVertex(vid, Transform.TransformPosition( EditMesh.GetVertex(vid) ) ); } } // normals? }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
164 Возвращает TargetMesh
```

<a id="sym-648395"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TransformMeshSelection::__anon84feee2b0602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 149 · function

```
UGeometryScriptLibrary_MeshTransformFunctions::TransformMeshSelection::__anon84feee2b0602(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 149–162

```
148 Захват лямбды — [&]
150 Объявляет — TArray<int32> Vertices;
151 Вызывает Selection.ConvertToMeshIndexArray(EditMesh, Vertices, EGeometryScriptIndexType::Vertex)
152 Перебор — for ( int32 vid : Vertices)
154   Если (EditMesh.IsVertex(vid))
156     Вызывает EditMesh.SetVertex(vid, Transform.TransformPosition( EditMesh.GetVertex(vid) ) )
```

<a id="sym-648396"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 167 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FTransform Transform,UGeometryScriptDebug * Debug)
```

AST · строки 167–197

```
173 Если (TargetMesh == nullptr)
175   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("InverseTransformMeshSelection_InvalidInput", "InverseTransformMeshSelection: TargetMesh is Null"))
176   Возвращает TargetMesh
180 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { TArray<int32> Vertices; Selection.ConvertToMeshIndexArray(EditMesh, Vertices, EGeometryScriptIndexType::Vertex); for ( int32 vid : Vertices) { if (EditMesh.IsVertex(vid)) { EditMesh.SetVertex(vid, Transform.InverseTransformPosition( EditMesh.GetVertex(vid) ) ); } } // normals? }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
196 Возвращает TargetMesh
```

<a id="sym-648397"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMeshSelection::__anon84feee2b0702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 181 · function

```
UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMeshSelection::__anon84feee2b0702(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 181–194

```
180 Захват лямбды — [&]
182 Объявляет — TArray<int32> Vertices;
183 Вызывает Selection.ConvertToMeshIndexArray(EditMesh, Vertices, EGeometryScriptIndexType::Vertex)
184 Перебор — for ( int32 vid : Vertices)
186   Если (EditMesh.IsVertex(vid))
188     Вызывает EditMesh.SetVertex(vid, Transform.InverseTransformPosition( EditMesh.GetVertex(vid) ) )
```

<a id="sym-648398"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TranslateMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 200 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::TranslateMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FVector Translation,UGeometryScriptDebug * Debug)
```

AST · строки 200–231

```
206 Если (TargetMesh == nullptr)
208   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("TranslateMeshSelection_InvalidInput", "TranslateMeshSelection: TargetMesh is Null"))
209   Возвращает TargetMesh
213 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if ( ! Selection.IsEmpty() ) { TArray<int32> Vertices; Selection.ConvertToMeshIndexArray(EditMesh, Vertices, EGeometryScriptIndexType::Vertex); for ( int32 vid : Vertices) { if (EditMesh.IsVertex(vid)) { EditMesh.SetVertex(vid, EditMesh.GetVertex(vid) + Translation); } } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
230 Возвращает TargetMesh
```

<a id="sym-648399"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TranslateMeshSelection::__anon84feee2b0802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 214 · function

```
UGeometryScriptLibrary_MeshTransformFunctions::TranslateMeshSelection::__anon84feee2b0802(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 214–228

```
213 Захват лямбды — [&]
215 Если ( ! Selection.IsEmpty() )
217   Объявляет — TArray<int32> Vertices;
218   Вызывает Selection.ConvertToMeshIndexArray(EditMesh, Vertices, EGeometryScriptIndexType::Vertex)
219   Перебор — for ( int32 vid : Vertices)
221     Если (EditMesh.IsVertex(vid))
223       Вызывает EditMesh.SetVertex(vid, EditMesh.GetVertex(vid) + Translation)
```

<a id="sym-648400"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::RotateMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 234 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::RotateMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FRotator Rotation,FVector RotationOrigin,UGeometryScriptDebug * Debug)
```

AST · строки 234–266

```
241 Если (TargetMesh == nullptr)
243   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RotateMeshSelection_InvalidInput", "RotateMeshSelection: TargetMesh is Null"))
244   Возвращает TargetMesh
248 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if ( ! Selection.IsEmpty() ) { TArray<int32> Vertices; Selection.ConvertToMeshIndexArray(EditMesh, Vertices, EGeometryScriptIndexType::Vertex); for ( int32 vid : Vertices) { if (EditMesh.IsVertex(vid)) { EditMesh.SetVertex(vid, Rotation.RotateVector( (EditMesh.GetVertex(vid) - RotationOrigin) ) + RotationOrigin); } } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
265 Возвращает TargetMesh
```

<a id="sym-648401"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::RotateMeshSelection::__anon84feee2b0902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 249 · function

```
UGeometryScriptLibrary_MeshTransformFunctions::RotateMeshSelection::__anon84feee2b0902(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 249–263

```
248 Захват лямбды — [&]
250 Если ( ! Selection.IsEmpty() )
252   Объявляет — TArray<int32> Vertices;
253   Вызывает Selection.ConvertToMeshIndexArray(EditMesh, Vertices, EGeometryScriptIndexType::Vertex)
254   Перебор — for ( int32 vid : Vertices)
256     Если (EditMesh.IsVertex(vid))
258       Вызывает EditMesh.SetVertex(vid, Rotation.RotateVector( (EditMesh.GetVertex(vid) - RotationOrigin) ) + RotationOrigin)
```

<a id="sym-648402"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::ScaleMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 269 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::ScaleMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FVector Scale,FVector ScaleOrigin,UGeometryScriptDebug * Debug)
```

AST · строки 269–301

```
276 Если (TargetMesh == nullptr)
278   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ScaleMeshSelection_InvalidInput", "ScaleMeshSelection: TargetMesh is Null"))
279   Возвращает TargetMesh
283 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if ( ! Selection.IsEmpty() ) { TArray<int32> Vertices; Selection.ConvertToMeshIndexArray(EditMesh, Vertices, EGeometryScriptIndexType::Vertex); for ( int32 vid : Vertices) { if (EditMesh.IsVertex(vid)) { EditMesh.SetVertex(vid, (EditMesh.GetVertex(vid) - ScaleOrigin) * Scale + ScaleOrigin); } } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
300 Возвращает TargetMesh
```

<a id="sym-648403"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::ScaleMeshSelection::__anon84feee2b0a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshTransformFunctions.cpp, строка 284 · function

```
UGeometryScriptLibrary_MeshTransformFunctions::ScaleMeshSelection::__anon84feee2b0a02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 284–298

```
283 Захват лямбды — [&]
285 Если ( ! Selection.IsEmpty() )
287   Объявляет — TArray<int32> Vertices;
288   Вызывает Selection.ConvertToMeshIndexArray(EditMesh, Vertices, EGeometryScriptIndexType::Vertex)
289   Перебор — for ( int32 vid : Vertices)
291     Если (EditMesh.IsVertex(vid))
293       Вызывает EditMesh.SetVertex(vid, (EditMesh.GetVertex(vid) - ScaleOrigin) * Scale + ScaleOrigin)
```

<a id="sym-648404"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetNumUVSets

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 29 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetNumUVSets(UDynamicMesh * TargetMesh,int NumUVSets,UGeometryScriptDebug * Debug)
```

AST · строки 29–57

```
34 Если (TargetMesh == nullptr)
36   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetNumUVSets_InvalidInput", "SetNumUVSets: TargetMesh is Null"))
37   Возвращает TargetMesh
39 Если (NumUVSets > 8)
41   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetNumUVSets_InvalidNumUVSets", "SetNumUVSets: Maximum of 8 UV Sets are supported"))
42   Возвращает TargetMesh
44 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (EditMesh.HasAttributes() == false) { EditMesh.EnableAttributes(); } if (NumUVSets != EditMesh.Attributes()->NumUVLayers()) { EditMesh.Attributes()->SetNumUVLayers(NumUVSets); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
56 Возвращает TargetMesh
```

<a id="sym-648405"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetNumUVSets::__anon8a9e96ba0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 45 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetNumUVSets::__anon8a9e96ba0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 45–54

```
44 Захват лямбды — [&]
46 Если (EditMesh.HasAttributes() == false)
48   Вызывает EditMesh.EnableAttributes()
50 Если (NumUVSets != EditMesh.Attributes()->NumUVLayers())
52   Вызывает EditMesh.Attributes()->SetNumUVLayers(NumUVSets)
```

<a id="sym-648406"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ClearUVChannel

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 60 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::ClearUVChannel(UDynamicMesh * TargetMesh,int UVChannel,UGeometryScriptDebug * Debug)
```

AST · строки 60–86

```
65 Если (TargetMesh == nullptr)
67   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ClearUVChannel_InvalidInput", "ClearUVChannel: TargetMesh is Null"))
68   Возвращает TargetMesh
70 Вызывает TargetMesh->EditMesh([UVChannel, Debug](FDynamicMesh3& EditMesh) { FDynamicMeshUVOverlay* UVOverlay = nullptr; if (!EditMesh.HasAttributes() || UVChannel < 0 || UVChannel >= EditMesh.Attributes()->NumUVLayers()) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ClearUVChannel_NoChannel", "ClearUVChannel: Mesh did not have the requested UV channel, so it could not be cleared.")); return; } else { UVOverlay = EditMesh.Attributes()->GetUVLayer(UVChannel); UVOverlay->ClearElements(); } }, EDynamicMeshChangeType::AttributeEdit, EDynamicMeshAttributeChangeFlags::UVs, false)
85 Возвращает TargetMesh
```

<a id="sym-648407"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ClearUVChannel::__anon8a9e96ba0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 71 · function

```
UGeometryScriptLibrary_MeshUVFunctions::ClearUVChannel::__anon8a9e96ba0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 71–83

```
70 Захват лямбды — [UVChannel, Debug]
72 Объявляет — FDynamicMeshUVOverlay* UVOverlay = nullptr;
73 Если (!EditMesh.HasAttributes() || UVChannel < 0 || UVChannel >= EditMesh.Attributes()->NumUVLayers())
75   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ClearUVChannel_NoChannel", "ClearUVChannel: Mesh did not have the requested UV channel, so it could not be cleared."))
76   Завершает вызов без значения
78 Иначе
80   Записывает в UVOverlay значение EditMesh.Attributes()->GetUVLayer(UVChannel)
81   Вызывает UVOverlay->ClearElements()
```

<a id="sym-648408"></a>

## UGeometryScriptLibrary_MeshUVFunctions::CopyUVSet

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 89 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::CopyUVSet(UDynamicMesh * TargetMesh,int FromUVSet,int ToUVSet,UGeometryScriptDebug * Debug)
```

AST · строки 89–124

```
95 Если (TargetMesh == nullptr)
97   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyUVSet_InvalidInput", "CopyUVSet: TargetMesh is Null"))
98   Возвращает TargetMesh
100 Если (FromUVSet == ToUVSet)
102   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyUVSet_SameSet", "CopyUVSet: From and To UV Sets have the same Index"))
103   Возвращает TargetMesh
105 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FDynamicMeshUVOverlay* FromUVOverlay = nullptr, *ToUVOverlay = nullptr; if (EditMesh.HasAttributes()) { FromUVOverlay = (FromUVSet < EditMesh.Attributes()->NumUVLayers()) ? EditMesh.Attributes()->GetUVLayer(FromUVSet) : nullptr; ToUVOverlay = (ToUVSet < EditMesh.Attributes()->NumUVLayers()) ? EditMesh.Attributes()->GetUVLayer(ToUVSet) : nullptr; } if (FromUVOverlay == nullptr || ToUVOverlay == nullptr) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetNumUVSets_CopyUVSet", "CopyUVSet: From or To UV Set does not Exist")); return; } FDynamicMeshUVEditor UVEditor(&EditMesh, ToUVOverlay); UVEditor.CopyUVLayer(FromUVOverlay); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
123 Возвращает TargetMesh
```

<a id="sym-648409"></a>

## UGeometryScriptLibrary_MeshUVFunctions::CopyUVSet::__anon8a9e96ba0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 106 · function

```
UGeometryScriptLibrary_MeshUVFunctions::CopyUVSet::__anon8a9e96ba0302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 106–121

```
105 Захват лямбды — [&]
107 Объявляет — FDynamicMeshUVOverlay* FromUVOverlay = nullptr, *ToUVOverlay = nullptr;
108 Если (EditMesh.HasAttributes())
110   Записывает в FromUVOverlay значение (FromUVSet < EditMesh.Attributes()->NumUVLayers()) ? EditMesh.Attributes()->GetUVLayer(FromUVSet) : nullptr
111   Записывает в ToUVOverlay значение (ToUVSet < EditMesh.Attributes()->NumUVLayers()) ? EditMesh.Attributes()->GetUVLayer(ToUVSet) : nullptr
113 Если (FromUVOverlay == nullptr || ToUVOverlay == nullptr)
115   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetNumUVSets_CopyUVSet", "CopyUVSet: From or To UV Set does not Exist"))
116   Завершает вызов без значения
118 Объявляет — FDynamicMeshUVEditor UVEditor(&EditMesh, ToUVOverlay);
119 Вызывает UVEditor.CopyUVLayer(FromUVOverlay)
```

<a id="sym-648410"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 129 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVs(UDynamicMesh * TargetMesh,int UVSetIndex,int TriangleID,FGeometryScriptUVTriangle UVs,bool & bIsValidTriangle,bool bDeferChangeNotifications)
```

AST · строки 129–157

```
137 Записывает в bIsValidTriangle значение false
138 Если (TargetMesh)
140   Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (EditMesh.IsTriangle(TriangleID) && EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() ) { FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex); if (UVOverlay != nullptr) { bIsValidTriangle = true; int32 Elem0 = UVOverlay->AppendElement((FVector2f)UVs.UV0); int32 Elem1 = UVOverlay->AppendElement((FVector2f)UVs.UV1); int32 Elem2 = UVOverlay->AppendElement((FVector2f)UVs.UV2); UVOverlay->SetTriangle(TriangleID, FIndex3i(Elem0, Elem1, Elem2), true); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, bDeferChangeNotifications)
156 Возвращает TargetMesh
```

<a id="sym-648411"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVs::__anon8a9e96ba0402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 141 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVs::__anon8a9e96ba0402(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 141–154

```
140 Захват лямбды — [&]
142 Если (EditMesh.IsTriangle(TriangleID) && EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() )
144   Объявляет — FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex);
145   Если (UVOverlay != nullptr)
147     Записывает в bIsValidTriangle значение true
148     Объявляет — int32 Elem0 = UVOverlay->AppendElement((FVector2f)UVs.UV0);
149     Объявляет — int32 Elem1 = UVOverlay->AppendElement((FVector2f)UVs.UV1);
150     Объявляет — int32 Elem2 = UVOverlay->AppendElement((FVector2f)UVs.UV2);
151     Вызывает UVOverlay->SetTriangle(TriangleID, FIndex3i(Elem0, Elem1, Elem2), true)
```

<a id="sym-648412"></a>

## UGeometryScriptLibrary_MeshUVFunctions::AddUVElementToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 161 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::AddUVElementToMesh(UDynamicMesh * TargetMesh,int UVSetIndex,FVector2D NewUVPosition,int & NewUVElementID,bool & bIsValidUVSet,bool bDeferChangeNotifications)
```

AST · строки 161–187

```
169 Записывает в bIsValidUVSet значение false
170 Записывает в NewUVElementID значение -1
171 Если (TargetMesh)
173   Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() ) { FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex); if (UVOverlay != nullptr) { bIsValidUVSet = true; NewUVElementID = UVOverlay->AppendElement((FVector2f)NewUVPosition); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, bDeferChangeNotifications)
186 Возвращает TargetMesh
```

<a id="sym-648413"></a>

## UGeometryScriptLibrary_MeshUVFunctions::AddUVElementToMesh::__anon8a9e96ba0502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 174 · function

```
UGeometryScriptLibrary_MeshUVFunctions::AddUVElementToMesh::__anon8a9e96ba0502(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 174–184

```
173 Захват лямбды — [&]
175 Если (EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() )
177   Объявляет — FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex);
178   Если (UVOverlay != nullptr)
180     Записывает в bIsValidUVSet значение true
181     Записывает в NewUVElementID значение UVOverlay->AppendElement((FVector2f)NewUVPosition)
```

<a id="sym-648414"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVElementIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 192 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVElementIDs(UDynamicMesh * TargetMesh,int UVSetIndex,int TriangleID,FIntVector TriangleUVElements,bool & bIsValidTriangle,bool bDeferChangeNotifications)
```

AST · строки 192–233

```
200 Записывает в bIsValidTriangle значение false
201 Если (TargetMesh)
203   Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (EditMesh.IsTriangle(TriangleID) && EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() ) { FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex); if (UVOverlay != nullptr) { // sanity check here because SetTriangle does not FIndex3i MeshTri = EditMesh.GetTriangle(TriangleID); for (int32 j = 0; j < 3; ++j) { int32 VertexID = MeshTri[j]; int32 ElemID = TriangleUVElements[j]; int32 ParentVertexID = UVOverlay->GetParentVertex(ElemID); if (ParentVertexID != IndexConstants::InvalidID && ParentVertexID != VertexID) { return; // would create broken topology } } if (UVOverlay->SetTriangle(TriangleID, (FIndex3i)TriangleUVElements, false) == EMeshResult::Ok) { bIsValidTriangle = true; } } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, bDeferChangeNotifications)
232 Возвращает TargetMesh
```

<a id="sym-648415"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVElementIDs::__anon8a9e96ba0602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 204 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVElementIDs::__anon8a9e96ba0602(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 204–230

```
203 Захват лямбды — [&]
205 Если (EditMesh.IsTriangle(TriangleID) && EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() )
207   Объявляет — FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex);
208   Если (UVOverlay != nullptr)
211     Объявляет — FIndex3i MeshTri = EditMesh.GetTriangle(TriangleID);
212     Цикл — for (int32 j = 0; j < 3; ++j)
214       Объявляет — int32 VertexID = MeshTri[j];
215       Объявляет — int32 ElemID = TriangleUVElements[j];
216       Объявляет — int32 ParentVertexID = UVOverlay->GetParentVertex(ElemID);
217       Если (ParentVertexID != IndexConstants::InvalidID && ParentVertexID != VertexID)
219         Завершает вызов без значения
224     Если (UVOverlay->SetTriangle(TriangleID, (FIndex3i)TriangleUVElements, false) == EMeshResult::Ok)
226       Записывает в bIsValidTriangle значение true
```

<a id="sym-648416"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshTriangleUVElementIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 237 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::GetMeshTriangleUVElementIDs(UDynamicMesh * TargetMesh,int UVSetIndex,int TriangleID,FIntVector & TriangleUVElements,bool & bHaveValidUVs)
```

AST · строки 237–261

```
244 Записывает в bHaveValidUVs значение false
245 Если (TargetMesh)
247   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& EditMesh) { if (EditMesh.IsTriangle(TriangleID) && EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() ) { const FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex); if (UVOverlay != nullptr && UVOverlay->IsSetTriangle(TriangleID)) { bHaveValidUVs = true; TriangleUVElements = UVOverlay->GetTriangle(TriangleID); } } })
260 Возвращает TargetMesh
```

<a id="sym-648417"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshTriangleUVElementIDs::__anon8a9e96ba0702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 248 · function

```
UGeometryScriptLibrary_MeshUVFunctions::GetMeshTriangleUVElementIDs::__anon8a9e96ba0702(const FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 248–258

```
247 Захват лямбды — [&]
249 Если (EditMesh.IsTriangle(TriangleID) && EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() )
251   Объявляет — const FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex);
252   Если (UVOverlay != nullptr && UVOverlay->IsSetTriangle(TriangleID))
254     Записывает в bHaveValidUVs значение true
255     Записывает в TriangleUVElements значение UVOverlay->GetTriangle(TriangleID)
```

<a id="sym-648418"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVElementPosition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 265 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVElementPosition(UDynamicMesh * TargetMesh,int UVSetIndex,int ElementID,FVector2D & UVPosition,bool & bIsValidElementID)
```

AST · строки 265–289

```
272 Записывает в bIsValidElementID значение false
273 Если (TargetMesh)
275   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& EditMesh) { if (EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() ) { const FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex); if (UVOverlay != nullptr && UVOverlay->IsElement(ElementID)) { bIsValidElementID = true; UVPosition = (FVector2D)UVOverlay->GetElement(ElementID); } } })
288 Возвращает TargetMesh
```

<a id="sym-648419"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVElementPosition::__anon8a9e96ba0802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 276 · function

```
UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVElementPosition::__anon8a9e96ba0802(const FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 276–286

```
275 Захват лямбды — [&]
277 Если (EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() )
279   Объявляет — const FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex);
280   Если (UVOverlay != nullptr && UVOverlay->IsElement(ElementID))
282     Записывает в bIsValidElementID значение true
283     Записывает в UVPosition значение (FVector2D)UVOverlay->GetElement(ElementID)
```

<a id="sym-648420"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVElementPosition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 293 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVElementPosition(UDynamicMesh * TargetMesh,int UVSetIndex,int ElementID,FVector2D NewUVPosition,bool & bIsValidElementID,bool bDeferChangeNotifications)
```

AST · строки 293–318

```
301 Записывает в bIsValidElementID значение false
302 Если (TargetMesh)
304   Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() ) { FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex); if (UVOverlay != nullptr && UVOverlay->IsElement(ElementID)) { bIsValidElementID = true; UVOverlay->SetElement(ElementID, (FVector2f)NewUVPosition); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, bDeferChangeNotifications)
317 Возвращает TargetMesh
```

<a id="sym-648421"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVElementPosition::__anon8a9e96ba0902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 305 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVElementPosition::__anon8a9e96ba0902(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 305–315

```
304 Захват лямбды — [&]
306 Если (EditMesh.HasAttributes() && UVSetIndex < EditMesh.Attributes()->NumUVLayers() )
308   Объявляет — FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex);
309   Если (UVOverlay != nullptr && UVOverlay->IsElement(ElementID))
311     Записывает в bIsValidElementID значение true
312     Вызывает UVOverlay->SetElement(ElementID, (FVector2f)NewUVPosition)
```

<a id="sym-648422"></a>

## ApplyMeshUVEditorOperation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 321 · function

```
void ApplyMeshUVEditorOperation(UDynamicMesh * TargetMesh,int32 UVSetIndex,bool & bHasUVSet,UGeometryScriptDebug * Debug,TFunctionRef<void (FDynamicMesh3 & Mesh,FDynamicMeshUVOverlay * UVOverlay,FDynamicMeshUVEditor & UVEditor)> EditFunc,bool bDeferChangeNotifications=false)
```

AST · строки 321–340

```
324 Записывает в bHasUVSet значение false
325 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (EditMesh.HasAttributes() == false || UVSetIndex >= EditMesh.Attributes()->NumUVLayers() || EditMesh.Attributes()->GetUVLayer(UVSetIndex) == nullptr) { return; } bHasUVSet = true; FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex); FDynamicMeshUVEditor Editor(&EditMesh, UVOverlay); EditFunc(EditMesh, UVOverlay, Editor); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, bDeferChangeNotifications)
```

<a id="sym-648423"></a>

## ApplyMeshUVEditorOperation::__anon8a9e96ba0a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 326 · function

```
ApplyMeshUVEditorOperation::__anon8a9e96ba0a02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 326–339

```
325 Захват лямбды — [&]
327 Если (EditMesh.HasAttributes() == false || UVSetIndex >= EditMesh.Attributes()->NumUVLayers() || EditMesh.Attributes()->GetUVLayer(UVSetIndex) == nullptr)
331   Завершает вызов без значения
334 Записывает в bHasUVSet значение true
335 Объявляет — FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVSetIndex);
336 Объявляет — FDynamicMeshUVEditor Editor(&EditMesh, UVOverlay);
337 Вызывает EditFunc(EditMesh, UVOverlay, Editor)
```

<a id="sym-648424"></a>

## UELocal::ApplyUVTransform

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 345 · function

```
void UELocal::ApplyUVTransform(FDynamicMesh3 & EditMesh,FDynamicMeshUVOverlay & UVOverlay,FGeometryScriptMeshSelection & Selection,TFunctionRef<FVector2f (FVector2f)> UVTransformFunc)
```

AST · строки 345–377

```
352 Если (Selection.IsEmpty())
354   Перебор — for (int32 ElementID : UVOverlay.ElementIndicesItr())
356     Объявляет — FVector2f UV = UVOverlay.GetElement(ElementID);
357     Вызывает UVOverlay.SetElement(ElementID, UVTransformFunc(UV))
360 Иначе
362   Объявляет — TSet<int32> ElementSet;
363   Вызывает Selection.ProcessByTriangleID(EditMesh, [&](int32 TriangleID) { if (UVOverlay.IsSetTriangle(TriangleID)) { FIndex3i TriElems = UVOverlay.GetTriangle(TriangleID); ElementSet.Add(TriElems.A); ElementSet.Add(TriElems.B); ElementSet.Add(TriElems.C); } })
371   Перебор — for (int32 ElementID : ElementSet)
373     Объявляет — FVector2f UV = UVOverlay.GetElement(ElementID);
374     Вызывает UVOverlay.SetElement(ElementID, UVTransformFunc(UV))
```

<a id="sym-648425"></a>

## UELocal::ApplyUVTransform::__anon8a9e96ba0b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 364 · function

```
UELocal::ApplyUVTransform::__anon8a9e96ba0b02(int32 TriangleID)
```

Лямбда AST · строки 364–370

```
363 Захват лямбды — [&]
365 Если (UVOverlay.IsSetTriangle(TriangleID))
367   Объявляет — FIndex3i TriElems = UVOverlay.GetTriangle(TriangleID);
368   Вызывает ElementSet.Add(TriElems.A)
368   Вызывает ElementSet.Add(TriElems.B)
368   Вызывает ElementSet.Add(TriElems.C)
```

<a id="sym-648426"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetUVSeamsAlongSelectedEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 381 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetUVSeamsAlongSelectedEdges(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptMeshSelection Selection,bool bInsertSeams,bool bDeferChangeNotifications,UGeometryScriptDebug * Debug)
```

AST · строки 381–417

```
389 Если (TargetMesh == nullptr)
391   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetUVSeamsAlongSelectedEdges_InvalidInput", "SetUVSeamsAlongSelectedEdges: TargetMesh is Null"))
392   Возвращает TargetMesh
395 Объявляет — bool bHasUVSet = false;
396 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&Selection, bInsertSeams](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { TArray<int32> EdgeArr; Selection.ConvertToMeshIndexArray(EditMesh, EdgeArr, EGeometryScriptIndexType::Edge); TSet<int32> EdgeSet(EdgeArr); if (bInsertSeams) { UVEditor.CreateSeamsAtEdges(EdgeSet); } else { UVEditor.RemoveSeamsAtEdges(EdgeSet); } }, bDeferChangeNotifications)
411 Если (bHasUVSet == false)
413   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetUVSeamsAlongSelectedEdges_InvalidUVSet", "SetUVSeamsAlongSelectedEdges: UV Channel does not exist on TargetMesh"))
416 Возвращает TargetMesh
```

<a id="sym-648427"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetUVSeamsAlongSelectedEdges::__anon8a9e96ba0c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 398 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetUVSeamsAlongSelectedEdges::__anon8a9e96ba0c02(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 398–410

```
397 Захват лямбды — [&Selection, bInsertSeams]
399 Объявляет — TArray<int32> EdgeArr;
400 Вызывает Selection.ConvertToMeshIndexArray(EditMesh, EdgeArr, EGeometryScriptIndexType::Edge)
401 Объявляет — TSet<int32> EdgeSet(EdgeArr);
402 Если (bInsertSeams)
404   Вызывает UVEditor.CreateSeamsAtEdges(EdgeSet)
406 Иначе
408   Вызывает UVEditor.RemoveSeamsAtEdges(EdgeSet)
```

<a id="sym-648428"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TranslateMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 420 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::TranslateMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FVector2D Translation,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug)
```

AST · строки 420–446

```
427 Если (TargetMesh == nullptr)
429   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("TranslateMeshUVs_InvalidInput", "TranslateMeshUVs: TargetMesh is Null"))
430   Возвращает TargetMesh
433 Объявляет — bool bHasUVSet = false;
434 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { UELocal::ApplyUVTransform(EditMesh, *UVOverlay, Selection, [&](FVector2f UV) { return UV + (FVector2f)Translation; }); })
440 Если (bHasUVSet == false)
442   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("TranslateMeshUVs_InvalidUVSet", "TranslateMeshUVs: UVSetIndex does not exist on TargetMesh"))
445 Возвращает TargetMesh
```

<a id="sym-648429"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TranslateMeshUVs::__anon8a9e96ba0d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 436 · function

```
UGeometryScriptLibrary_MeshUVFunctions::TranslateMeshUVs::__anon8a9e96ba0d02(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 436–439

```
435 Захват лямбды — [&]
437 Вызывает UELocal::ApplyUVTransform(EditMesh, *UVOverlay, Selection, [&](FVector2f UV) { return UV + (FVector2f)Translation; })
```

<a id="sym-648430"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TranslateMeshUVs::__anon8a9e96ba0d02::__anon8a9e96ba0e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 438 · function

```
UGeometryScriptLibrary_MeshUVFunctions::TranslateMeshUVs::__anon8a9e96ba0d02::__anon8a9e96ba0e02(FVector2f UV)
```

Лямбда AST · строки 438–438

```
438 Захват лямбды — [&]
438 Возвращает UV + (FVector2f)Translation
```

<a id="sym-648431"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ScaleMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 449 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::ScaleMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FVector2D Scale,FVector2D ScaleOrigin,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug)
```

AST · строки 449–483

```
457 Если (TargetMesh == nullptr)
459   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ScaleMeshUVs_InvalidInput", "ScaleMeshUVs: TargetMesh is Null"))
460   Возвращает TargetMesh
463 Объявляет — FVector2f UseScale = FVector2f(Scale);
464 Если (UseScale.Length() < 0.0001)
466   Записывает в UseScale значение FVector2f::One()
468 Объявляет — FVector2f UseOrigin = (FVector2f)ScaleOrigin;
470 Объявляет — bool bHasUVSet = false;
471 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { UELocal::ApplyUVTransform(EditMesh, *UVOverlay, Selection, [&](FVector2f UV) { return (UV - UseOrigin) * UseScale + UseOrigin; }); })
477 Если (bHasUVSet == false)
479   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ScaleMeshUVs_InvalidUVSet", "ScaleMeshUVs: UVSetIndex does not exist on TargetMesh"))
482 Возвращает TargetMesh
```

<a id="sym-648432"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ScaleMeshUVs::__anon8a9e96ba0f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 473 · function

```
UGeometryScriptLibrary_MeshUVFunctions::ScaleMeshUVs::__anon8a9e96ba0f02(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 473–476

```
472 Захват лямбды — [&]
474 Вызывает UELocal::ApplyUVTransform(EditMesh, *UVOverlay, Selection, [&](FVector2f UV) { return (UV - UseOrigin) * UseScale + UseOrigin; })
```

<a id="sym-648433"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ScaleMeshUVs::__anon8a9e96ba0f02::__anon8a9e96ba1002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 475 · function

```
UGeometryScriptLibrary_MeshUVFunctions::ScaleMeshUVs::__anon8a9e96ba0f02::__anon8a9e96ba1002(FVector2f UV)
```

Лямбда AST · строки 475–475

```
475 Захват лямбды — [&]
475 Возвращает (UV - UseOrigin) * UseScale + UseOrigin
```

<a id="sym-648434"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RotateMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 487 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::RotateMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,float RotationAngle,FVector2D RotationOrigin,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug)
```

AST · строки 487–517

```
495 Если (TargetMesh == nullptr)
497   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RotateMeshUVs_InvalidInput", "RotateMeshUVs: TargetMesh is Null"))
498   Возвращает TargetMesh
501 Объявляет — FMatrix2f RotationMat = FMatrix2f::RotationDeg(RotationAngle);
502 Объявляет — FVector2f UseOrigin = (FVector2f)RotationOrigin;
504 Объявляет — bool bHasUVSet = false;
505 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { UELocal::ApplyUVTransform(EditMesh, *UVOverlay, Selection, [&](FVector2f UV) { return RotationMat * (UV - UseOrigin) + UseOrigin; }); })
511 Если (bHasUVSet == false)
513   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RotateMeshUVs_InvalidUVSet", "RotateMeshUVs: UVSetIndex does not exist on TargetMesh"))
516 Возвращает TargetMesh
```

<a id="sym-648435"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RotateMeshUVs::__anon8a9e96ba1102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 507 · function

```
UGeometryScriptLibrary_MeshUVFunctions::RotateMeshUVs::__anon8a9e96ba1102(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 507–510

```
506 Захват лямбды — [&]
508 Вызывает UELocal::ApplyUVTransform(EditMesh, *UVOverlay, Selection, [&](FVector2f UV) { return RotationMat * (UV - UseOrigin) + UseOrigin; })
```

<a id="sym-648436"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RotateMeshUVs::__anon8a9e96ba1102::__anon8a9e96ba1202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 509 · function

```
UGeometryScriptLibrary_MeshUVFunctions::RotateMeshUVs::__anon8a9e96ba1102::__anon8a9e96ba1202(FVector2f UV)
```

Лямбда AST · строки 509–509

```
509 Захват лямбды — [&]
509 Возвращает RotationMat * (UV - UseOrigin) + UseOrigin
```

<a id="sym-648437"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 522 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection(UDynamicMesh * TargetMesh,int UVSetIndex,FTransform PlaneTransform,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug)
```

AST · строки 522–555

```
529 Если (TargetMesh == nullptr)
531   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshUVsFromPlanarProjection_InvalidInput", "SetMeshUVsFromPlanarProjection: TargetMesh is Null"))
532   Возвращает TargetMesh
535 Объявляет — bool bHasUVSet = false;
536 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { TArray<int32> TriangleROI; Selection.ProcessByTriangleID(EditMesh, [&](int32 TriangleID) { TriangleROI.Add(TriangleID); }, true); FFrame3d ProjectionFrame(PlaneTransform); FVector Scale = PlaneTransform.GetScale3D(); FVector2d Dimensions(Scale.X, Scale.Y); UVEditor.SetTriangleUVsFromPlanarProjection(TriangleROI, [&](const FVector3d& Pos) { return Pos; }, ProjectionFrame, Dimensions); })
549 Если (bHasUVSet == false)
551   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshUVsFromPlanarProjection_InvalidUVSet", "SetMeshUVsFromPlanarProjection: UVSetIndex does not exist on TargetMesh"))
554 Возвращает TargetMesh
```

<a id="sym-648438"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection::__anon8a9e96ba1302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 538 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection::__anon8a9e96ba1302(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 538–548

```
537 Захват лямбды — [&]
539 Объявляет — TArray<int32> TriangleROI;
540 Вызывает Selection.ProcessByTriangleID(EditMesh, [&](int32 TriangleID) { TriangleROI.Add(TriangleID); }, true)
542 Объявляет — FFrame3d ProjectionFrame(PlaneTransform);
543 Объявляет — FVector Scale = PlaneTransform.GetScale3D();
544 Объявляет — FVector2d Dimensions(Scale.X, Scale.Y);
546 Вызывает UVEditor.SetTriangleUVsFromPlanarProjection(TriangleROI, [&](const FVector3d& Pos) { return Pos; }, ProjectionFrame, Dimensions)
```

<a id="sym-648439"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection::__anon8a9e96ba1302::__anon8a9e96ba1402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 540 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection::__anon8a9e96ba1302::__anon8a9e96ba1402(int32 TriangleID)
```

Лямбда AST · строки 540–540

```
540 Захват лямбды — [&]
540 Вызывает TriangleROI.Add(TriangleID)
```

<a id="sym-648440"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection::__anon8a9e96ba1302::__anon8a9e96ba1502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 546 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection::__anon8a9e96ba1302::__anon8a9e96ba1502(const FVector3d& Pos)
```

Лямбда AST · строки 546–546

```
546 Захват лямбды — [&]
546 Возвращает Pos
```

<a id="sym-648441"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromBoxProjection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 560 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromBoxProjection(UDynamicMesh * TargetMesh,int UVSetIndex,FTransform PlaneTransform,FGeometryScriptMeshSelection Selection,int MinIslandTriCount,UGeometryScriptDebug * Debug)
```

AST · строки 560–593

```
568 Если (TargetMesh == nullptr)
570   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshUVsFromBoxProjection_InvalidInput", "SetMeshUVsFromBoxProjection: TargetMesh is Null"))
571   Возвращает TargetMesh
574 Объявляет — bool bHasUVSet = false;
575 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { TArray<int32> TriangleROI; Selection.ProcessByTriangleID(EditMesh, [&](int32 TriangleID) { TriangleROI.Add(TriangleID); }, true); FFrame3d ProjectionFrame(PlaneTransform); FVector Scale = PlaneTransform.GetScale3D(); FVector3d Dimensions = (FVector)Scale; UVEditor.SetTriangleUVsFromBoxProjection(TriangleROI, [&](const FVector3d& Pos) { return Pos; }, ProjectionFrame, Dimensions, MinIslandTriCount); })
587 Если (bHasUVSet == false)
589   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshUVsFromBoxProjection_InvalidUVSet", "SetMeshUVsFromBoxProjection: UVSetIndex does not exist on TargetMesh"))
592 Возвращает TargetMesh
```

<a id="sym-648442"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromBoxProjection::__anon8a9e96ba1602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 577 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromBoxProjection::__anon8a9e96ba1602(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 577–586

```
576 Захват лямбды — [&]
578 Объявляет — TArray<int32> TriangleROI;
579 Вызывает Selection.ProcessByTriangleID(EditMesh, [&](int32 TriangleID) { TriangleROI.Add(TriangleID); }, true)
581 Объявляет — FFrame3d ProjectionFrame(PlaneTransform);
582 Объявляет — FVector Scale = PlaneTransform.GetScale3D();
583 Объявляет — FVector3d Dimensions = (FVector)Scale;
584 Вызывает UVEditor.SetTriangleUVsFromBoxProjection(TriangleROI, [&](const FVector3d& Pos) { return Pos; }, ProjectionFrame, Dimensions, MinIslandTriCount)
```

<a id="sym-648443"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromBoxProjection::__anon8a9e96ba1602::__anon8a9e96ba1702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 579 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromBoxProjection::__anon8a9e96ba1602::__anon8a9e96ba1702(int32 TriangleID)
```

Лямбда AST · строки 579–579

```
579 Захват лямбды — [&]
579 Вызывает TriangleROI.Add(TriangleID)
```

<a id="sym-648444"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromBoxProjection::__anon8a9e96ba1602::__anon8a9e96ba1802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 584 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromBoxProjection::__anon8a9e96ba1602::__anon8a9e96ba1802(const FVector3d& Pos)
```

Лямбда AST · строки 584–584

```
584 Захват лямбды — [&]
584 Возвращает Pos
```

<a id="sym-648445"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromCylinderProjection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 599 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromCylinderProjection(UDynamicMesh * TargetMesh,int UVSetIndex,FTransform CylinderTransform,FGeometryScriptMeshSelection Selection,float SplitAngle,UGeometryScriptDebug * Debug)
```

AST · строки 599–632

```
607 Если (TargetMesh == nullptr)
609   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshUVsFromCylinderProjection_InvalidInput", "SetMeshUVsFromCylinderProjection: TargetMesh is Null"))
610   Возвращает TargetMesh
613 Объявляет — bool bHasUVSet = false;
614 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { TArray<int32> TriangleROI; Selection.ProcessByTriangleID(EditMesh, [&](int32 TriangleID) { TriangleROI.Add(TriangleID); }, true); FFrame3d ProjectionFrame(CylinderTransform); FVector Scale = CylinderTransform.GetScale3D(); FVector3d Dimensions = (FVector)Scale; UVEditor.SetTriangleUVsFromCylinderProjection(TriangleROI, [&](const FVector3d& Pos) { return Pos; }, ProjectionFrame, Dimensions, SplitAngle); })
626 Если (bHasUVSet == false)
628   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshUVsFromCylinderProjection_InvalidUVSet", "SetMeshUVsFromCylinderProjection: UVSetIndex does not exist on TargetMesh"))
631 Возвращает TargetMesh
```

<a id="sym-648446"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromCylinderProjection::__anon8a9e96ba1902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 616 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromCylinderProjection::__anon8a9e96ba1902(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 616–625

```
615 Захват лямбды — [&]
617 Объявляет — TArray<int32> TriangleROI;
618 Вызывает Selection.ProcessByTriangleID(EditMesh, [&](int32 TriangleID) { TriangleROI.Add(TriangleID); }, true)
620 Объявляет — FFrame3d ProjectionFrame(CylinderTransform);
621 Объявляет — FVector Scale = CylinderTransform.GetScale3D();
622 Объявляет — FVector3d Dimensions = (FVector)Scale;
623 Вызывает UVEditor.SetTriangleUVsFromCylinderProjection(TriangleROI, [&](const FVector3d& Pos) { return Pos; }, ProjectionFrame, Dimensions, SplitAngle)
```

<a id="sym-648447"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromCylinderProjection::__anon8a9e96ba1902::__anon8a9e96ba1a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 618 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromCylinderProjection::__anon8a9e96ba1902::__anon8a9e96ba1a02(int32 TriangleID)
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — [&]
618 Вызывает TriangleROI.Add(TriangleID)
```

<a id="sym-648448"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromCylinderProjection::__anon8a9e96ba1902::__anon8a9e96ba1b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 623 · function

```
UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromCylinderProjection::__anon8a9e96ba1902::__anon8a9e96ba1b02(const FVector3d& Pos)
```

Лямбда AST · строки 623–623

```
623 Захват лямбды — [&]
623 Возвращает Pos
```

<a id="sym-648449"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 634 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection(UDynamicMesh * TargetMesh,int TargetUVChannel,FGeometryScriptMeshSelection TargetSelection,FTransform TargetTransform,const UDynamicMesh * SourceMesh,FGeometryScriptDynamicMeshBVH SourceMeshOptionalBVH,int SourceUVChannel,FGeometryScriptMeshSelection SourceSelection,FTransform SourceTransform,FGeometryScriptMeshProjectionSettings Settings,FVector ProjectionDirection,double ProjectionOffset,UGeometryScriptDebug * Debug)
```

AST · строки 634–731

```
649 Если (TargetMesh == nullptr)
651   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshUVsFromMeshProjection_InvalidInput_Target", "SetMeshUVsFromMeshProjection: TargetMesh is Null"))
652   Возвращает TargetMesh
655 Если (SourceMesh == nullptr)
657   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshUVsFromMeshProjection_InvalidInput_Source", "SetMeshUVsFromMeshProjection: SourceMesh is Null"))
658   Возвращает TargetMesh
661 Объявляет — const FDynamicMeshUVOverlay* SourceUVLayer = nullptr;
662 Вызывает SourceMesh->ProcessMesh([&SourceUVLayer, SourceUVChannel](const FDynamicMesh3& SourceMesh) { if (const FDynamicMeshAttributeSet* AttribSet = SourceMesh.Attributes()) { SourceUVLayer = AttribSet->GetUVLayer(SourceUVChannel); } })
669 Если (!SourceUVLayer)
671   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshUVsFromMeshProjection_InvalidSourceUVSet", "SetMeshUVsFromMeshProjection: Source UV Channel does not exist on SourceMesh"))
672   Возвращает TargetMesh
675 Если (TargetSelection.IsEmpty() && !Settings.bProcessAllIfEmptySelection)
677   Возвращает TargetMesh
679 Если (SourceSelection.IsEmpty() && !Settings.bProcessAllIfEmptySelection)
681   Возвращает TargetMesh
684 Объявляет — bool bHasUVSet = false;
685 Вызывает ApplyMeshUVEditorOperation(TargetMesh, TargetUVChannel, bHasUVSet, Debug, [SourceUVChannel, &SourceMesh, &SourceMeshOptionalBVH, &TargetSelection, &SourceSelection, ProjectionDirection, ProjectionOffset, &Settings, TargetTransform, SourceTransform] (FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { TArray<int32> TriangleROI; TargetSelection.ProcessByTriangleID(EditMesh, [&TriangleROI](int32 TriangleID) { TriangleROI.Add(TriangleID); }, true); FDynamicMeshUVEditor::FTransferFromMeshViaProjectionSettings ProjSettings; ProjSettings.bResetUVsForUnmatched = Settings.bResetUVsForUnmatched; ProjSettings.MaxDistance = Settings.ProjectionRangeMax; ProjSettings.MinDistance = Settings.ProjectionRangeMin; TSet<int32> SourceTriROI; if (!SourceSelection.IsEmpty()) { SourceSelection.ProcessByTriangleID(SourceMesh->GetMeshRef(), [&SourceTriROI](int32 TID) { SourceTriROI.Add(TID); }); ProjSettings.SourceMeshTriFilter = [&SourceTriROI](int32 TID) { return SourceTriROI.Contains(TID); }; } FDynamicMeshAABBTree3 SourceMeshSpatial(SourceMesh->GetMeshPtr(), false); FDynamicMeshAABBTree3* UseSpatial = &SourceMeshSpatial; if (SourceMeshOptionalBVH.Spatial.IsValid() && SourceMeshOptionalBVH.Spatial->GetMesh() == SourceMesh->GetMeshPtr()) { UseSpatial = SourceMeshOptionalBVH.Spatial.Get(); } else { SourceMeshSpatial.Build(); } UVEditor.TransferTriangleUVsFromMeshViaDirectionProjection(TriangleROI, [TargetTransform, SourceTransform](const FVector3d& Pos) -> FVector3d { return SourceTransform.InverseTransformPosition(TargetTransform.TransformPosition(Pos)); }, ProjectionDirection, ProjectionOffset, [SourceTransform](const FVector3d& Vec) -> FVector3d { return SourceTransform.InverseTransformVector(Vec); }, *UseSpatial, SourceUVChannel, ProjSettings); })
725 Если (bHasUVSet == false)
727   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshUVsFromMeshProjection_InvalidUVSet", "SetMeshUVsFromMeshProjection: Target UV Channel does not exist on TargetMesh"))
730 Возвращает TargetMesh
```

<a id="sym-648450"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 663 · function

```
UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1c02(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 663–668

```
662 Захват лямбды — [&SourceUVLayer, SourceUVChannel]
664 Если (const FDynamicMeshAttributeSet* AttribSet = SourceMesh.Attributes())
666   Записывает в SourceUVLayer значение AttribSet->GetUVLayer(SourceUVChannel)
```

<a id="sym-648451"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 689 · function

```
UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 689–724

```
686 Захват лямбды — [SourceUVChannel, &SourceMesh, &SourceMeshOptionalBVH, &TargetSelection, &SourceSelection, ProjectionDirection, ProjectionOffset, &Settings, TargetTransform, SourceTransform]
690 Объявляет — TArray<int32> TriangleROI;
691 Вызывает TargetSelection.ProcessByTriangleID(EditMesh, [&TriangleROI](int32 TriangleID) { TriangleROI.Add(TriangleID); }, true)
692 Объявляет — FDynamicMeshUVEditor::FTransferFromMeshViaProjectionSettings ProjSettings;
693 Записывает в ProjSettings.bResetUVsForUnmatched значение Settings.bResetUVsForUnmatched
694 Записывает в ProjSettings.MaxDistance значение Settings.ProjectionRangeMax
695 Записывает в ProjSettings.MinDistance значение Settings.ProjectionRangeMin
696 Объявляет — TSet<int32> SourceTriROI;
697 Если (!SourceSelection.IsEmpty())
699   Вызывает SourceSelection.ProcessByTriangleID(SourceMesh->GetMeshRef(), [&SourceTriROI](int32 TID) { SourceTriROI.Add(TID); })
700   Записывает в ProjSettings.SourceMeshTriFilter значение [&SourceTriROI](int32 TID) { return SourceTriROI.Contains(TID); }
705 Объявляет — FDynamicMeshAABBTree3 SourceMeshSpatial(SourceMesh->GetMeshPtr(), false);
706 Объявляет — FDynamicMeshAABBTree3* UseSpatial = &SourceMeshSpatial;
707 Если (SourceMeshOptionalBVH.Spatial.IsValid() && SourceMeshOptionalBVH.Spatial->GetMesh() == SourceMesh->GetMeshPtr())
709   Записывает в UseSpatial значение SourceMeshOptionalBVH.Spatial.Get()
711 Иначе
713   Вызывает SourceMeshSpatial.Build()
715 Вызывает UVEditor.TransferTriangleUVsFromMeshViaDirectionProjection(TriangleROI, [TargetTransform, SourceTransform](const FVector3d& Pos) -> FVector3d { return SourceTransform.InverseTransformPosition(TargetTransform.TransformPosition(Pos)); }, ProjectionDirection, ProjectionOffset, [SourceTransform](const FVector3d& Vec) -> FVector3d { return SourceTransform.InverseTransformVector(Vec); }, *UseSpatial, SourceUVChannel, ProjSettings)
```

<a id="sym-648452"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02::__anon8a9e96ba1e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 691 · function

```
UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02::__anon8a9e96ba1e02(int32 TriangleID)
```

Лямбда AST · строки 691–691

```
691 Захват лямбды — [&TriangleROI]
691 Вызывает TriangleROI.Add(TriangleID)
```

<a id="sym-648453"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02::__anon8a9e96ba1f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 699 · function

```
UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02::__anon8a9e96ba1f02(int32 TID)
```

Лямбда AST · строки 699–699

```
699 Захват лямбды — [&SourceTriROI]
699 Вызывает SourceTriROI.Add(TID)
```

<a id="sym-648454"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02::__anon8a9e96ba2002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 701 · function

```
UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02::__anon8a9e96ba2002(int32 TID)
```

Лямбда AST · строки 701–703

```
700 Захват лямбды — [&SourceTriROI]
702 Возвращает SourceTriROI.Contains(TID)
```

<a id="sym-648455"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02::__anon8a9e96ba2102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 716 · function

```
FVector3d UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02::__anon8a9e96ba2102(const FVector3d& Pos)
```

Лямбда AST · строки 716–718

```
715 Захват лямбды — [TargetTransform, SourceTransform]
717 Возвращает SourceTransform.InverseTransformPosition(TargetTransform.TransformPosition(Pos))
```

<a id="sym-648456"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02::__anon8a9e96ba2202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 720 · function

```
FVector3d UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection::__anon8a9e96ba1d02::__anon8a9e96ba2202(const FVector3d& Vec)
```

Лямбда AST · строки 720–722

```
719 Захват лямбды — [SourceTransform]
721 Возвращает SourceTransform.InverseTransformVector(Vec)
```

<a id="sym-648457"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ApplyTexelDensityUVScaling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 734 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::ApplyTexelDensityUVScaling(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptUVTexelDensityOptions Options,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug)
```

AST · строки 734–809

```
741 Если (TargetMesh == nullptr)
743   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyTexelDensityUVScaling_InvalidInput", "ApplyTexelDensityUVScaling: TargetMesh is Null"))
744   Возвращает TargetMesh
748 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { TSharedPtr<FDynamicMesh3> SourceMesh = MakeShared<FDynamicMesh3>(MoveTemp(EditMesh)); FUVEditorTexelDensityOp Op; Op.OriginalMesh = SourceMesh; switch (Options.TexelDensityMode) { case EGeometryScriptTexelDensityMode::ApplyToIslands: Op.TexelDensityMode = EUVTexelDensityOpModes::ScaleIslands; break; case EGeometryScriptTexelDensityMode::ApplyToWhole: Op.TexelDensityMode = EUVTexelDensityOpModes::ScaleGlobal; break; case EGeometryScriptTexelDensityMode::Normalize: Op.TexelDensityMode = EUVTexelDensityOpModes::Normalize; break; default: ensure(false); break; } TArray<int32> TriangleSelection; Selection.ConvertToMeshIndexArray(*SourceMesh, TriangleSelection, EGeometryScriptIndexType::Triangle); Op.TextureResolution = Options.TextureResolution; Op.TargetWorldSpaceMeasurement = Options.TargetWorldUnits; Op.TargetPixelCountMeasurement = Options.TargetPixelCount; Op.UVLayerIndex = UVSetIndex; Op.TextureResolution = Options.TextureResolution; Op.SetTransform(FTransformSRT3d::Identity()); Op.bMaintainOriginatingUDIM = Options.bEnableUDIMLayout; if (TriangleSelection.Num() > 0) { Op.Selection = TSet<int32>(TriangleSelection); } if (Options.UDIMResolutions.Num() > 0) { Op.TextureResolutionPerUDIM = Options.UDIMResolutions; } Op.CalculateResult(nullptr); if (Op.GetResultInfo().Result == EGeometryResultType::Success) { TUniquePtr<FDynamicMesh3> ResultMesh = Op.ExtractResult(); EditMesh = MoveTemp(*ResultMesh); } else { EditMesh = MoveTemp(*SourceMesh); UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyTexelDensityUVScaling_ComputeError", "ApplyTexelDensityUVScaling: Error computing result, returning input mesh")); } }, EDynamicMeshChangeType::AttributeEdit, EDynamicMeshAttributeChangeFlags::UVs, false)
808 Возвращает TargetMesh
```

<a id="sym-648458"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ApplyTexelDensityUVScaling::__anon8a9e96ba2302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 749 · function

```
UGeometryScriptLibrary_MeshUVFunctions::ApplyTexelDensityUVScaling::__anon8a9e96ba2302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 749–806

```
748 Захват лямбды — [&]
751 Объявляет — TSharedPtr<FDynamicMesh3> SourceMesh = MakeShared<FDynamicMesh3>(MoveTemp(EditMesh));
753 Объявляет — FUVEditorTexelDensityOp Op;
755 Записывает в Op.OriginalMesh значение SourceMesh
757 Выбор ветви — switch (Options.TexelDensityMode)
759   Ветка EGeometryScriptTexelDensityMode::ApplyToIslands
760     Записывает в Op.TexelDensityMode значение EUVTexelDensityOpModes::ScaleIslands
761     Выходит из ближайшего цикла или switch — break;
762   Ветка EGeometryScriptTexelDensityMode::ApplyToWhole
763     Записывает в Op.TexelDensityMode значение EUVTexelDensityOpModes::ScaleGlobal
764     Выходит из ближайшего цикла или switch — break;
765   Ветка EGeometryScriptTexelDensityMode::Normalize
766     Записывает в Op.TexelDensityMode значение EUVTexelDensityOpModes::Normalize
767     Выходит из ближайшего цикла или switch — break;
768   Ветка default
769     Вызывает ensure(false)
770     Выходит из ближайшего цикла или switch — break;
774 Объявляет — TArray<int32> TriangleSelection;
775 Вызывает Selection.ConvertToMeshIndexArray(*SourceMesh, TriangleSelection, EGeometryScriptIndexType::Triangle)
777 Записывает в Op.TextureResolution значение Options.TextureResolution
778 Записывает в Op.TargetWorldSpaceMeasurement значение Options.TargetWorldUnits
779 Записывает в Op.TargetPixelCountMeasurement значение Options.TargetPixelCount
781 Записывает в Op.UVLayerIndex значение UVSetIndex
782 Записывает в Op.TextureResolution значение Options.TextureResolution
783 Вызывает Op.SetTransform(FTransformSRT3d::Identity())
784 Записывает в Op.bMaintainOriginatingUDIM значение Options.bEnableUDIMLayout
785 Если (TriangleSelection.Num() > 0)
787   Записывает в Op.Selection значение TSet<int32>(TriangleSelection)
789 Если (Options.UDIMResolutions.Num() > 0)
791   Записывает в Op.TextureResolutionPerUDIM значение Options.UDIMResolutions
794 Вызывает Op.CalculateResult(nullptr)
795 Если (Op.GetResultInfo().Result == EGeometryResultType::Success)
797   Объявляет — TUniquePtr<FDynamicMesh3> ResultMesh = Op.ExtractResult();
798   Записывает в EditMesh значение MoveTemp(*ResultMesh)
800 Иначе
802   Записывает в EditMesh значение MoveTemp(*SourceMesh)
803   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyTexelDensityUVScaling_ComputeError", "ApplyTexelDensityUVScaling: Error computing result, returning input mesh"))
```

<a id="sym-648459"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 811 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptRecomputeUVsOptions Options,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug)
```

AST · строки 811–928

```
818 Если (TargetMesh == nullptr)
820   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RecomputeMeshUVs_InvalidInput", "RecomputeMeshUVs: TargetMesh is Null"))
821   Возвращает TargetMesh
824 Объявляет — bool bHasUVSet = false;
825 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { TUniquePtr<FPolygroupSet> IslandSourceGroups; if (Options.IslandSource == EGeometryScriptUVIslandSource::PolyGroups && Selection.IsEmpty()) { FPolygroupLayer InputGroupLayer{ Options.GroupLayer.bDefaultLayer, Options.GroupLayer.ExtendedLayerIndex }; if (InputGroupLayer.CheckExists(&EditMesh)) { IslandSourceGroups = MakeUnique<FPolygroupSet>(&EditMesh, InputGroupLayer); } else { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("RecomputeMeshUVs_MissingGroups", "RecomputeMeshUVs: Requested Polygroup Layer does not exist")); return; } } // find group-connected-components FMeshConnectedComponents ConnectedComponents(&EditMesh); if (Selection.IsEmpty()) { if (Options.IslandSource == EGeometryScriptUVIslandSource::PolyGroups) { ConnectedComponents.FindConnectedTriangles([&](int32 CurTri, int32 NbrTri) { return IslandSourceGroups->GetTriangleGroup(CurTri) == IslandSourceGroups->GetTriangleGroup(NbrTri); }); } else { ConnectedComponents.FindConnectedTriangles([&](int32 Triangle0, int32 Triangle1) { return UVOverlay->AreTrianglesConnected(Triangle0, Triangle1); }); } } else { TArray<int32> TriangleROI; Selection.ConvertToMeshIndexArray(EditMesh, TriangleROI, EGeometryScriptIndexType::Triangle); ConnectedComponents.FindConnectedTriangles(TriangleROI, [&](int32 Triangle0, int32 Triangle1) { return UVOverlay->AreTrianglesConnected(Triangle0, Triangle1); }); } int32 NumComponents = ConnectedComponents.Num(); TArray<bool> bComponentSolved; bComponentSolved.Init(false, NumComponents); int32 SuccessCount = 0; for (int32 k = 0; k < NumComponents; ++k) { const TArray<int32>& ComponentTris = ConnectedComponents[k].Indices; bComponentSolved[k] = false; switch (Options.Method) { case EGeometryScriptUVFlattenMethod::ExpMap: { FDynamicMeshUVEditor::FExpMapOptions ExpMapOptions; ExpMapOptions.NormalSmoothingRounds = Options.ExpMapOptions.NormalSmoothingRounds; ExpMapOptions.NormalSmoothingAlpha = Options.ExpMapOptions.NormalSmoothingAlpha; bComponentSolved[k] = UVEditor.SetTriangleUVsFromExpMap(ComponentTris, ExpMapOptions); break; } case EGeometryScriptUVFlattenMethod::Conformal: { bComponentSolved[k] = UVEditor.SetTriangleUVsFromFreeBoundaryConformal(ComponentTris); if ( bComponentSolved[k] ) { UVEditor.ScaleUVAreaTo3DArea(ComponentTris, true); } break; } case EGeometryScriptUVFlattenMethod::SpectralConformal: { bComponentSolved[k] = UVEditor.SetTriangleUVsFromFreeBoundarySpectralConformal(ComponentTris, false, Options.SpectralConformalOptions.bPreserveIrregularity); if ( bComponentSolved[k] ) { UVEditor.ScaleUVAreaTo3DArea(ComponentTris, true); } break; } } } if (Options.bAutoAlignIslandsWithAxes) { ParallelFor(NumComponents, [&](int32 k) { if (bComponentSolved[k]) { const TArray<int32>& ComponentTris = ConnectedComponents[k].Indices; UVEditor.AutoOrientUVArea(ComponentTris); }; }); } })
922 Если (bHasUVSet == false)
924   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RecomputeMeshUVs_InvalidUVSet", "RecomputeMeshUVs: UVSetIndex does not exist on TargetMesh"))
927 Возвращает TargetMesh
```

<a id="sym-648460"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs::__anon8a9e96ba2402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 827 · function

```
UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs::__anon8a9e96ba2402(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 827–921

```
826 Захват лямбды — [&]
828 Объявляет — TUniquePtr<FPolygroupSet> IslandSourceGroups;
829 Если (Options.IslandSource == EGeometryScriptUVIslandSource::PolyGroups && Selection.IsEmpty())
831   Объявляет — FPolygroupLayer InputGroupLayer{ Options.GroupLayer.bDefaultLayer, Options.GroupLayer.ExtendedLayerIndex };
832   Если (InputGroupLayer.CheckExists(&EditMesh))
835     Записывает в IslandSourceGroups значение MakeUnique<FPolygroupSet>(&EditMesh, InputGroupLayer)
837   Иначе
839     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("RecomputeMeshUVs_MissingGroups", "RecomputeMeshUVs: Requested Polygroup Layer does not exist"))
840     Завершает вызов без значения
845 Объявляет — FMeshConnectedComponents ConnectedComponents(&EditMesh);
846 Если (Selection.IsEmpty())
848   Если (Options.IslandSource == EGeometryScriptUVIslandSource::PolyGroups)
850     Вызывает ConnectedComponents.FindConnectedTriangles([&](int32 CurTri, int32 NbrTri) { return IslandSourceGroups->GetTriangleGroup(CurTri) == IslandSourceGroups->GetTriangleGroup(NbrTri); })
854   Иначе
856     Вызывает ConnectedComponents.FindConnectedTriangles([&](int32 Triangle0, int32 Triangle1) { return UVOverlay->AreTrianglesConnected(Triangle0, Triangle1); })
861 Иначе
863   Объявляет — TArray<int32> TriangleROI;
864   Вызывает Selection.ConvertToMeshIndexArray(EditMesh, TriangleROI, EGeometryScriptIndexType::Triangle)
865   Вызывает ConnectedComponents.FindConnectedTriangles(TriangleROI, [&](int32 Triangle0, int32 Triangle1) { return UVOverlay->AreTrianglesConnected(Triangle0, Triangle1); })
870 Объявляет — int32 NumComponents = ConnectedComponents.Num();
871 Объявляет — TArray<bool> bComponentSolved;
872 Вызывает bComponentSolved.Init(false, NumComponents)
873 Объявляет — int32 SuccessCount = 0;
874 Цикл — for (int32 k = 0; k < NumComponents; ++k)
876   Объявляет — const TArray<int32>& ComponentTris = ConnectedComponents[k].Indices;
877   Записывает в bComponentSolved[k] значение false
878   Выбор ветви — switch (Options.Method)
880     Ветка EGeometryScriptUVFlattenMethod::ExpMap
882       Объявляет — FDynamicMeshUVEditor::FExpMapOptions ExpMapOptions;
883       Записывает в ExpMapOptions.NormalSmoothingRounds значение Options.ExpMapOptions.NormalSmoothingRounds
884       Записывает в ExpMapOptions.NormalSmoothingAlpha значение Options.ExpMapOptions.NormalSmoothingAlpha
885       Записывает в bComponentSolved[k] значение UVEditor.SetTriangleUVsFromExpMap(ComponentTris, ExpMapOptions)
886       Выходит из ближайшего цикла или switch — break;
888     Ветка EGeometryScriptUVFlattenMethod::Conformal
890       Записывает в bComponentSolved[k] значение UVEditor.SetTriangleUVsFromFreeBoundaryConformal(ComponentTris)
891       Если ( bComponentSolved[k] )
893         Вызывает UVEditor.ScaleUVAreaTo3DArea(ComponentTris, true)
895       Выходит из ближайшего цикла или switch — break;
897     Ветка EGeometryScriptUVFlattenMethod::SpectralConformal
899       Записывает в bComponentSolved[k] значение UVEditor.SetTriangleUVsFromFreeBoundarySpectralConformal(ComponentTris, false, Options.SpectralConformalOptions.bPreserveIrregularity)
900       Если ( bComponentSolved[k] )
902         Вызывает UVEditor.ScaleUVAreaTo3DArea(ComponentTris, true)
904       Выходит из ближайшего цикла или switch — break;
909 Если (Options.bAutoAlignIslandsWithAxes)
911   Вызывает ParallelFor(NumComponents, [&](int32 k) { if (bComponentSolved[k]) { const TArray<int32>& ComponentTris = ConnectedComponents[k].Indices; UVEditor.AutoOrientUVArea(ComponentTris); }; })
```

<a id="sym-648461"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs::__anon8a9e96ba2402::__anon8a9e96ba2502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 850 · function

```
UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs::__anon8a9e96ba2402::__anon8a9e96ba2502(int32 CurTri, int32 NbrTri)
```

Лямбда AST · строки 850–852

```
850 Захват лямбды — [&]
851 Возвращает IslandSourceGroups->GetTriangleGroup(CurTri) == IslandSourceGroups->GetTriangleGroup(NbrTri)
```

<a id="sym-648462"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs::__anon8a9e96ba2402::__anon8a9e96ba2602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 856 · function

```
UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs::__anon8a9e96ba2402::__anon8a9e96ba2602(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 856–858

```
856 Захват лямбды — [&]
857 Возвращает UVOverlay->AreTrianglesConnected(Triangle0, Triangle1)
```

<a id="sym-648463"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs::__anon8a9e96ba2402::__anon8a9e96ba2702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 865 · function

```
UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs::__anon8a9e96ba2402::__anon8a9e96ba2702(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 865–867

```
865 Захват лямбды — [&]
866 Возвращает UVOverlay->AreTrianglesConnected(Triangle0, Triangle1)
```

<a id="sym-648464"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs::__anon8a9e96ba2402::__anon8a9e96ba2802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 912 · function

```
UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs::__anon8a9e96ba2402::__anon8a9e96ba2802(int32 k)
```

Лямбда AST · строки 912–918

```
911 Захват лямбды — [&]
913 Если (bComponentSolved[k])
915   Объявляет — const TArray<int32>& ComponentTris = ConnectedComponents[k].Indices;
916   Вызывает UVEditor.AutoOrientUVArea(ComponentTris)
917 Операция — ;
```

<a id="sym-648465"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RepackMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 933 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::RepackMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptRepackUVsOptions RepackOptions,UGeometryScriptDebug * Debug)
```

AST · строки 933–970

```
939 Если (TargetMesh == nullptr)
941   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RepackMeshUVs_InvalidInput", "RepackMeshUVs: TargetMesh is Null"))
942   Возвращает TargetMesh
945 Объявляет — bool bHasUVSet = false;
946 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { if (RepackOptions.bOptimizeIslandRotation) { FMeshConnectedComponents UVComponents(&EditMesh); UVComponents.FindConnectedTriangles([&](int32 Triangle0, int32 Triangle1) { return UVOverlay->AreTrianglesConnected(Triangle0, Triangle1); }); ParallelFor(UVComponents.Num(), [&](int32 k) { UVEditor.AutoOrientUVArea(UVComponents[k].Indices); }); } UVEditor.QuickPack(FMath::Max(16, RepackOptions.TargetImageWidth)); })
964 Если (bHasUVSet == false)
966   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RepackMeshUVs_InvalidUVSet", "RepackMeshUVs: UVSetIndex does not exist on TargetMesh"))
969 Возвращает TargetMesh
```

<a id="sym-648466"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RepackMeshUVs::__anon8a9e96ba2902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 948 · function

```
UGeometryScriptLibrary_MeshUVFunctions::RepackMeshUVs::__anon8a9e96ba2902(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 948–963

```
947 Захват лямбды — [&]
949 Если (RepackOptions.bOptimizeIslandRotation)
951   Объявляет — FMeshConnectedComponents UVComponents(&EditMesh);
952   Вызывает UVComponents.FindConnectedTriangles([&](int32 Triangle0, int32 Triangle1) { return UVOverlay->AreTrianglesConnected(Triangle0, Triangle1); })
956   Вызывает ParallelFor(UVComponents.Num(), [&](int32 k) { UVEditor.AutoOrientUVArea(UVComponents[k].Indices); })
962 Вызывает UVEditor.QuickPack(FMath::Max(16, RepackOptions.TargetImageWidth))
```

<a id="sym-648467"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RepackMeshUVs::__anon8a9e96ba2902::__anon8a9e96ba2a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 952 · function

```
UGeometryScriptLibrary_MeshUVFunctions::RepackMeshUVs::__anon8a9e96ba2902::__anon8a9e96ba2a02(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 952–954

```
952 Захват лямбды — [&]
953 Возвращает UVOverlay->AreTrianglesConnected(Triangle0, Triangle1)
```

<a id="sym-648468"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RepackMeshUVs::__anon8a9e96ba2902::__anon8a9e96ba2b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 957 · function

```
UGeometryScriptLibrary_MeshUVFunctions::RepackMeshUVs::__anon8a9e96ba2902::__anon8a9e96ba2b02(int32 k)
```

Лямбда AST · строки 957–959

```
956 Захват лямбды — [&]
958 Вызывает UVEditor.AutoOrientUVArea(UVComponents[k].Indices)
```

<a id="sym-648469"></a>

## UGeometryScriptLibrary_MeshUVFunctions::LayoutMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 972 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::LayoutMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptLayoutUVsOptions LayoutOptions,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug)
```

AST · строки 972–1053

```
979 Если (TargetMesh == nullptr)
981   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("LayoutMeshUVs_InvalidInput", "LayoutMeshUVs: TargetMesh is Null"))
982   Возвращает TargetMesh
986 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { TSharedPtr<FDynamicMesh3> SourceMesh = MakeShared<FDynamicMesh3>(MoveTemp(EditMesh)); FUVLayoutOp Op; Op.OriginalMesh = SourceMesh; switch (LayoutOptions.LayoutType) { case EGeometryScriptUVLayoutType::Normalize: Op.UVLayoutMode = EUVLayoutOpLayoutModes::Normalize; break; case EGeometryScriptUVLayoutType::Repack: Op.UVLayoutMode = EUVLayoutOpLayoutModes::RepackToUnitRect; break; case EGeometryScriptUVLayoutType::Stack: Op.UVLayoutMode = EUVLayoutOpLayoutModes::StackInUnitRect; break; case EGeometryScriptUVLayoutType::Transform: Op.UVLayoutMode = EUVLayoutOpLayoutModes::TransformOnly; break; default: ensure(false); break; } TArray<int32> TriangleSelection; Selection.ConvertToMeshIndexArray(*SourceMesh, TriangleSelection, EGeometryScriptIndexType::Triangle); Op.TextureResolution = LayoutOptions.TextureResolution; Op.bPreserveScale = LayoutOptions.bPreserveScale; Op.bPreserveRotation = LayoutOptions.bPreserveRotation; Op.bAllowFlips = LayoutOptions.bAllowFlips; Op.UVScaleFactor = LayoutOptions.Scale; Op.UVTranslation = FVector2f(LayoutOptions.Translation); Op.bMaintainOriginatingUDIM = LayoutOptions.bEnableUDIMLayout; Op.UVLayerIndex = UVSetIndex; Op.TextureResolution = LayoutOptions.TextureResolution; Op.SetTransform(FTransformSRT3d::Identity()); Op.bMaintainOriginatingUDIM = LayoutOptions.bEnableUDIMLayout; if (TriangleSelection.Num() > 0) { Op.Selection = TSet<int32>(TriangleSelection); } if (LayoutOptions.UDIMResolutions.Num() > 0) { Op.TextureResolutionPerUDIM = LayoutOptions.UDIMResolutions; } Op.CalculateResult(nullptr); if (Op.GetResultInfo().Result == EGeometryResultType::Success) { TUniquePtr<FDynamicMesh3> ResultMesh = Op.ExtractResult(); EditMesh = MoveTemp(*ResultMesh); } else { EditMesh = MoveTemp(*SourceMesh); UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("LayoutMeshUVs_ComputeError", "LayoutMeshUVs: Error computing result, returning input mesh")); } }, EDynamicMeshChangeType::AttributeEdit, EDynamicMeshAttributeChangeFlags::UVs, false)
1052 Возвращает TargetMesh
```

<a id="sym-648470"></a>

## UGeometryScriptLibrary_MeshUVFunctions::LayoutMeshUVs::__anon8a9e96ba2c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 987 · function

```
UGeometryScriptLibrary_MeshUVFunctions::LayoutMeshUVs::__anon8a9e96ba2c02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 987–1050

```
986 Захват лямбды — [&]
989 Объявляет — TSharedPtr<FDynamicMesh3> SourceMesh = MakeShared<FDynamicMesh3>(MoveTemp(EditMesh));
991 Объявляет — FUVLayoutOp Op;
993 Записывает в Op.OriginalMesh значение SourceMesh
995 Выбор ветви — switch (LayoutOptions.LayoutType)
997   Ветка EGeometryScriptUVLayoutType::Normalize
998     Записывает в Op.UVLayoutMode значение EUVLayoutOpLayoutModes::Normalize
999     Выходит из ближайшего цикла или switch — break;
1000   Ветка EGeometryScriptUVLayoutType::Repack
1001     Записывает в Op.UVLayoutMode значение EUVLayoutOpLayoutModes::RepackToUnitRect
1002     Выходит из ближайшего цикла или switch — break;
1003   Ветка EGeometryScriptUVLayoutType::Stack
1004     Записывает в Op.UVLayoutMode значение EUVLayoutOpLayoutModes::StackInUnitRect
1005     Выходит из ближайшего цикла или switch — break;
1006   Ветка EGeometryScriptUVLayoutType::Transform
1007     Записывает в Op.UVLayoutMode значение EUVLayoutOpLayoutModes::TransformOnly
1008     Выходит из ближайшего цикла или switch — break;
1009   Ветка default
1010     Вызывает ensure(false)
1011     Выходит из ближайшего цикла или switch — break;
1015 Объявляет — TArray<int32> TriangleSelection;
1016 Вызывает Selection.ConvertToMeshIndexArray(*SourceMesh, TriangleSelection, EGeometryScriptIndexType::Triangle)
1018 Записывает в Op.TextureResolution значение LayoutOptions.TextureResolution
1019 Записывает в Op.bPreserveScale значение LayoutOptions.bPreserveScale
1020 Записывает в Op.bPreserveRotation значение LayoutOptions.bPreserveRotation
1021 Записывает в Op.bAllowFlips значение LayoutOptions.bAllowFlips
1022 Записывает в Op.UVScaleFactor значение LayoutOptions.Scale
1023 Записывает в Op.UVTranslation значение FVector2f(LayoutOptions.Translation)
1024 Записывает в Op.bMaintainOriginatingUDIM значение LayoutOptions.bEnableUDIMLayout
1025 Записывает в Op.UVLayerIndex значение UVSetIndex
1026 Записывает в Op.TextureResolution значение LayoutOptions.TextureResolution
1027 Вызывает Op.SetTransform(FTransformSRT3d::Identity())
1028 Записывает в Op.bMaintainOriginatingUDIM значение LayoutOptions.bEnableUDIMLayout
1029 Если (TriangleSelection.Num() > 0)
1031   Записывает в Op.Selection значение TSet<int32>(TriangleSelection)
1033 Если (LayoutOptions.UDIMResolutions.Num() > 0)
1035   Записывает в Op.TextureResolutionPerUDIM значение LayoutOptions.UDIMResolutions
1038 Вызывает Op.CalculateResult(nullptr)
1039 Если (Op.GetResultInfo().Result == EGeometryResultType::Success)
1041   Объявляет — TUniquePtr<FDynamicMesh3> ResultMesh = Op.ExtractResult();
1042   Записывает в EditMesh значение MoveTemp(*ResultMesh)
1044 Иначе
1046   Записывает в EditMesh значение MoveTemp(*SourceMesh)
1047   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("LayoutMeshUVs_ComputeError", "LayoutMeshUVs: Error computing result, returning input mesh"))
```

<a id="sym-648471"></a>

## UGeometryScriptLibrary_MeshUVFunctions::AutoGeneratePatchBuilderMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1056 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::AutoGeneratePatchBuilderMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptPatchBuilderOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 1056–1122

```
1062 Если (TargetMesh == nullptr)
1064   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AutoGeneratePatchBuilderMeshUVs_InvalidInput", "AutoGeneratePatchBuilderMeshUVs: TargetMesh is Null"))
1065   Возвращает TargetMesh
1068 Объявляет — bool bHasUVSet = false;
1069 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { FPatchBasedMeshUVGenerator UVGenerator; TUniquePtr<FPolygroupSet> PolygroupConstraint; if (Options.bRespectInputGroups) { FPolygroupLayer InputGroupLayer{ Options.GroupLayer.bDefaultLayer, Options.GroupLayer.ExtendedLayerIndex }; if (InputGroupLayer.CheckExists(&EditMesh)) { PolygroupConstraint = MakeUnique<FPolygroupSet>(&EditMesh, InputGroupLayer); UVGenerator.GroupConstraint = PolygroupConstraint.Get(); } else { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AutoGeneratePatchBuilderMeshUVs_MissingGruops", "AutoGeneratePatchBuilderMeshUVs: Requested Polygroup Layer does not exist")); } } UVGenerator.TargetPatchCount = FMath::Max(1,Options.InitialPatchCount); UVGenerator.bNormalWeightedPatches = true; UVGenerator.PatchNormalWeight = FMath::Clamp(Options.PatchCurvatureAlignmentWeight, 0.0, 999999.0); UVGenerator.MinPatchSize = FMath::Max(1,Options.MinPatchSize); UVGenerator.MergingThreshold = FMath::Clamp(Options.PatchMergingMetricThresh, 0.001, 9999.0); UVGenerator.MaxNormalDeviationDeg = FMath::Clamp(Options.PatchMergingAngleThresh, 0.0, 180.0); UVGenerator.NormalSmoothingRounds = FMath::Clamp(Options.ExpMapOptions.NormalSmoothingRounds, 0, 9999); UVGenerator.NormalSmoothingAlpha = FMath::Clamp(Options.ExpMapOptions.NormalSmoothingAlpha, 0.0, 1.0); UVGenerator.bAutoPack = Options.bAutoPack; if (Options.bAutoPack) { UVGenerator.bAutoAlignPatches = Options.PackingOptions.bOptimizeIslandRotation; UVGenerator.PackingTextureResolution = FMath::Clamp(Options.PackingOptions.TargetImageWidth, 16, 4096); UVGenerator.PackingGutterWidth = 1.0; } FGeometryResult Result = UVGenerator.AutoComputeUVs(*UVEditor.GetMesh(), *UVEditor.GetOverlay(), nullptr); if (Result.HasFailed()) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("AutoGeneratePatchBuilderMeshUVs_Failed", "AutoGeneratePatchBuilderMeshUVs: UV Generation Failed")); } })
1116 Если (bHasUVSet == false)
1118   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AutoGeneratePatchBuilderMeshUVs_InvalidUVSet", "AutoGeneratePatchBuilderMeshUVs: UVSetIndex does not exist on TargetMesh"))
1121 Возвращает TargetMesh
```

<a id="sym-648472"></a>

## UGeometryScriptLibrary_MeshUVFunctions::AutoGeneratePatchBuilderMeshUVs::__anon8a9e96ba2d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1071 · function

```
UGeometryScriptLibrary_MeshUVFunctions::AutoGeneratePatchBuilderMeshUVs::__anon8a9e96ba2d02(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 1071–1115

```
1070 Захват лямбды — [&]
1072 Объявляет — FPatchBasedMeshUVGenerator UVGenerator;
1074 Объявляет — TUniquePtr<FPolygroupSet> PolygroupConstraint;
1075 Если (Options.bRespectInputGroups)
1077   Объявляет — FPolygroupLayer InputGroupLayer{ Options.GroupLayer.bDefaultLayer, Options.GroupLayer.ExtendedLayerIndex };
1078   Если (InputGroupLayer.CheckExists(&EditMesh))
1081     Записывает в PolygroupConstraint значение MakeUnique<FPolygroupSet>(&EditMesh, InputGroupLayer)
1082     Записывает в UVGenerator.GroupConstraint значение PolygroupConstraint.Get()
1084   Иначе
1086     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AutoGeneratePatchBuilderMeshUVs_MissingGruops", "AutoGeneratePatchBuilderMeshUVs: Requested Polygroup Layer does not exist"))
1090 Записывает в UVGenerator.TargetPatchCount значение FMath::Max(1,Options.InitialPatchCount)
1091 Записывает в UVGenerator.bNormalWeightedPatches значение true
1092 Записывает в UVGenerator.PatchNormalWeight значение FMath::Clamp(Options.PatchCurvatureAlignmentWeight, 0.0, 999999.0)
1093 Записывает в UVGenerator.MinPatchSize значение FMath::Max(1,Options.MinPatchSize)
1095 Записывает в UVGenerator.MergingThreshold значение FMath::Clamp(Options.PatchMergingMetricThresh, 0.001, 9999.0)
1096 Записывает в UVGenerator.MaxNormalDeviationDeg значение FMath::Clamp(Options.PatchMergingAngleThresh, 0.0, 180.0)
1098 Записывает в UVGenerator.NormalSmoothingRounds значение FMath::Clamp(Options.ExpMapOptions.NormalSmoothingRounds, 0, 9999)
1099 Записывает в UVGenerator.NormalSmoothingAlpha значение FMath::Clamp(Options.ExpMapOptions.NormalSmoothingAlpha, 0.0, 1.0)
1101 Записывает в UVGenerator.bAutoPack значение Options.bAutoPack
1102 Если (Options.bAutoPack)
1104   Записывает в UVGenerator.bAutoAlignPatches значение Options.PackingOptions.bOptimizeIslandRotation
1105   Записывает в UVGenerator.PackingTextureResolution значение FMath::Clamp(Options.PackingOptions.TargetImageWidth, 16, 4096)
1106   Записывает в UVGenerator.PackingGutterWidth значение 1.0
1108 Объявляет — FGeometryResult Result = UVGenerator.AutoComputeUVs(*UVEditor.GetMesh(), *UVEditor.GetOverlay(), nullptr);
1110 Если (Result.HasFailed())
1112   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("AutoGeneratePatchBuilderMeshUVs_Failed", "AutoGeneratePatchBuilderMeshUVs: UV Generation Failed"))
```

<a id="sym-648473"></a>

## UGeometryScriptLibrary_MeshUVFunctions::AutoGenerateXAtlasMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1127 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::AutoGenerateXAtlasMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptXAtlasOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 1127–1231

```
1133 Если (TargetMesh == nullptr)
1135   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AutoGenerateXAtlasMeshUVs_InvalidInput", "AutoGenerateXAtlasMeshUVs: TargetMesh is Null"))
1136   Возвращает TargetMesh
1139 Объявляет — bool bHasUVSet = false;
1140 Вызывает ApplyMeshUVEditorOperation(TargetMesh, UVSetIndex, bHasUVSet, Debug, [&](FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor) { if (EditMesh.IsCompact() == false) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AutoGenerateXAtlasMeshUVs_NonCompact", "AutoGenerateXAtlasMeshUVs: TargetMesh is non-Compact, XAtlas cannot be run. Try calling CompactMesh to update TargetMesh.")); return; } const bool bFixOrientation = false; //const bool bFixOrientation = true; //FDynamicMesh3 FlippedMesh(EMeshComponents::FaceGroups); //FlippedMesh.Copy(Mesh, false, false, false, false); //if (bFixOrientation) //{ // FlippedMesh.ReverseOrientation(false); //} int32 NumVertices = EditMesh.VertexCount(); TArray<FVector3f> VertexBuffer; VertexBuffer.SetNum(NumVertices); for (int32 k = 0; k < NumVertices; ++k) { VertexBuffer[k] = (FVector3f)EditMesh.GetVertex(k); } TArray<int32> IndexBuffer; IndexBuffer.Reserve(EditMesh.TriangleCount()*3); for (FIndex3i Triangle : EditMesh.TrianglesItr()) { IndexBuffer.Add(Triangle.A); IndexBuffer.Add(Triangle.B); IndexBuffer.Add(Triangle.C); } TArray<FVector2D> UVVertexBuffer; TArray<int32> UVIndexBuffer; TArray<int32> VertexRemapArray; // This maps the UV vertices to the original position vertices. Note multiple UV vertices might share the same positional vertex (due to UV boundaries) XAtlasWrapper::XAtlasChartOptions ChartOptions; ChartOptions.MaxIterations = Options.MaxIterations; XAtlasWrapper::XAtlasPackOptions PackOptions; bool bSuccess = XAtlasWrapper::ComputeUVs(IndexBuffer, VertexBuffer, ChartOptions, PackOptions, UVVertexBuffer, UVIndexBuffer, VertexRemapArray); if (bSuccess == false) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("AutoGenerateXAtlasMeshUVs_Failed", "AutoGenerateXAtlasMeshUVs: UV Generation Failed")); return; } UVOverlay->ClearElements(); int32 NumUVs = UVVertexBuffer.Num(); TArray<int32> UVOffsetToElID; UVOffsetToElID.Reserve(NumUVs); for (int32 i = 0; i < NumUVs; ++i) { FVector2D UV = UVVertexBuffer[i]; const int32 VertOffset = VertexRemapArray[i]; // The associated VertID in the dynamic mesh const int32 NewID = UVOverlay->AppendElement(FVector2f(UV)); // add the UV to the mesh overlay UVOffsetToElID.Add(NewID); } int32 NumUVTris = UVIndexBuffer.Num() / 3; for (int32 i = 0; i < NumUVTris; ++i) { int32 t = i * 3; FIndex3i UVTri(UVIndexBuffer[t], UVIndexBuffer[t + 1], UVIndexBuffer[t + 2]); // The triangle in UV space FIndex3i TriVertIDs; // the triangle in terms of the VertIDs in the DynamicMesh for (int c = 0; c < 3; ++c) { int32 Offset = VertexRemapArray[UVTri[c]]; // the offset for this vertex in the LinearMesh TriVertIDs[c] = Offset; } // NB: this could be slow.. int32 TriID = EditMesh.FindTriangle(TriVertIDs[0], TriVertIDs[1], TriVertIDs[2]); if (TriID != IndexConstants::InvalidID) { FIndex3i ElTri = (bFixOrientation) ? FIndex3i(UVOffsetToElID[UVTri[1]], UVOffsetToElID[UVTri[0]], UVOffsetToElID[UVTri[2]]) : FIndex3i(UVOffsetToElID[UVTri[0]], UVOffsetToElID[UVTri[1]], UVOffsetToElID[UVTri[2]]); UVOverlay->SetTriangle(TriID, ElTri); } } })
1225 Если (bHasUVSet == false)
1227   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AutoGenerateXAtlasMeshUVs_InvalidUVSet", "AutoGenerateXAtlasMeshUVs: UVSetIndex does not exist on TargetMesh"))
1230 Возвращает TargetMesh
```

<a id="sym-648474"></a>

## UGeometryScriptLibrary_MeshUVFunctions::AutoGenerateXAtlasMeshUVs::__anon8a9e96ba2e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1142 · function

```
UGeometryScriptLibrary_MeshUVFunctions::AutoGenerateXAtlasMeshUVs::__anon8a9e96ba2e02(FDynamicMesh3& EditMesh, FDynamicMeshUVOverlay* UVOverlay, FDynamicMeshUVEditor& UVEditor)
```

Лямбда AST · строки 1142–1224

```
1141 Захват лямбды — [&]
1143 Если (EditMesh.IsCompact() == false)
1145   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("AutoGenerateXAtlasMeshUVs_NonCompact", "AutoGenerateXAtlasMeshUVs: TargetMesh is non-Compact, XAtlas cannot be run. Try calling CompactMesh to update TargetMesh."))
1146   Завершает вызов без значения
1149 Объявляет — const bool bFixOrientation = false;
1158 Объявляет — int32 NumVertices = EditMesh.VertexCount();
1159 Объявляет — TArray<FVector3f> VertexBuffer;
1160 Вызывает VertexBuffer.SetNum(NumVertices)
1161 Цикл — for (int32 k = 0; k < NumVertices; ++k)
1163   Записывает в VertexBuffer[k] значение (FVector3f)EditMesh.GetVertex(k)
1166 Объявляет — TArray<int32> IndexBuffer;
1167 Вызывает IndexBuffer.Reserve(EditMesh.TriangleCount()*3)
1168 Перебор — for (FIndex3i Triangle : EditMesh.TrianglesItr())
1170   Вызывает IndexBuffer.Add(Triangle.A)
1171   Вызывает IndexBuffer.Add(Triangle.B)
1172   Вызывает IndexBuffer.Add(Triangle.C)
1175 Объявляет — TArray<FVector2D> UVVertexBuffer;
1176 Объявляет — TArray<int32> UVIndexBuffer;
1177 Объявляет — TArray<int32> VertexRemapArray;
1178 Объявляет — XAtlasWrapper::XAtlasChartOptions ChartOptions;
1179 Записывает в ChartOptions.MaxIterations значение Options.MaxIterations
1180 Объявляет — XAtlasWrapper::XAtlasPackOptions PackOptions;
1181 Объявляет — bool bSuccess = XAtlasWrapper::ComputeUVs(IndexBuffer, VertexBuffer, ChartOptions, PackOptions, UVVertexBuffer, UVIndexBuffer, VertexRemapArray);
1183 Если (bSuccess == false)
1185   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("AutoGenerateXAtlasMeshUVs_Failed", "AutoGenerateXAtlasMeshUVs: UV Generation Failed"))
1186   Завершает вызов без значения
1189 Вызывает UVOverlay->ClearElements()
1191 Объявляет — int32 NumUVs = UVVertexBuffer.Num();
1192 Объявляет — TArray<int32> UVOffsetToElID;
1192 Вызывает UVOffsetToElID.Reserve(NumUVs)
1193 Цикл — for (int32 i = 0; i < NumUVs; ++i)
1195   Объявляет — FVector2D UV = UVVertexBuffer[i];
1196   Объявляет — const int32 VertOffset = VertexRemapArray[i];
1197   Объявляет — const int32 NewID = UVOverlay->AppendElement(FVector2f(UV));
1198   Вызывает UVOffsetToElID.Add(NewID)
1201 Объявляет — int32 NumUVTris = UVIndexBuffer.Num() / 3;
1202 Цикл — for (int32 i = 0; i < NumUVTris; ++i)
1204   Объявляет — int32 t = i * 3;
1205   Объявляет — FIndex3i UVTri(UVIndexBuffer[t], UVIndexBuffer[t + 1], UVIndexBuffer[t + 2]);
1206   Объявляет — FIndex3i TriVertIDs;
1207   Цикл — for (int c = 0; c < 3; ++c)
1209     Объявляет — int32 Offset = VertexRemapArray[UVTri[c]];
1210     Записывает в TriVertIDs[c] значение Offset
1214   Объявляет — int32 TriID = EditMesh.FindTriangle(TriVertIDs[0], TriVertIDs[1], TriVertIDs[2]);
1215   Если (TriID != IndexConstants::InvalidID)
1217     Объявляет — FIndex3i ElTri = (bFixOrientation) ? FIndex3i(UVOffsetToElID[UVTri[1]], UVOffsetToElID[UVTri[0]], UVOffsetToElID[UVTri[2]]) : FIndex3i(UVOffsetToElID[UVTri[0]], UVOffsetToElID[UVTri[1]], UVOffsetToElID[UVTri[2]]);
1220     Вызывает UVOverlay->SetTriangle(TriID, ElTri)
```

<a id="sym-648475"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVSizeInfo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1235 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVSizeInfo(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptMeshSelection Selection,double & MeshArea,double & UVArea,FBox & MeshBounds,FBox2D & UVBounds,bool & bIsValidUVSet,bool & bFoundUnsetUVs,bool bOnlyIncludeValidUVTris,UGeometryScriptDebug * Debug)
```

AST · строки 1235–1302

```
1248 Записывает в MeshArea значение UVArea = 0
1249 Записывает в bIsValidUVSet значение false
1250 Записывает в bFoundUnsetUVs значение false
1251 Если (TargetMesh == nullptr)
1253   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("GetMeshUVSizeInfo_InvalidInput", "GetMeshUVSizeInfo: TargetMesh is Null"))
1254   Возвращает TargetMesh
1256 Объявляет — FAxisAlignedBox3d MeshBoundsTmp = FAxisAlignedBox3d::Empty();
1257 Объявляет — FAxisAlignedBox2f UVBoundsTmp = FAxisAlignedBox2f::Empty();
1258 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { const FDynamicMeshUVOverlay* UVOverlay = nullptr; if (ReadMesh.HasAttributes()) { UVOverlay = (UVSetIndex >= 0 && UVSetIndex < ReadMesh.Attributes()->NumUVLayers()) ? ReadMesh.Attributes()->GetUVLayer(UVSetIndex) : nullptr; } if (UVOverlay == nullptr) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("GetMeshUVSizeInfo_InvalidUVSet", "GetMeshUVSizeInfo: UV Set does not Exist")); return; } bIsValidUVSet = true; Selection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { bool bTriangleHasUVs = (UVOverlay->IsSetTriangle(TriangleID)); if (!bTriangleHasUVs) { bFoundUnsetUVs = true; } FVector3d Vertices[3]; FVector2f UVs[3]; if (bTriangleHasUVs || bOnlyIncludeValidUVTris == false) { ReadMesh.GetTriVertices(TriangleID, Vertices[0], Vertices[1], Vertices[2]); MeshArea += VectorUtil::Area(Vertices[0], Vertices[1], Vertices[2]); MeshBoundsTmp.Contain(Vertices[0]); MeshBoundsTmp.Contain(Vertices[1]); MeshBoundsTmp.Contain(Vertices[2]); } if (bTriangleHasUVs) { UVOverlay->GetTriElements(TriangleID, UVs[0], UVs[1], UVs[2]); UVArea += (double)VectorUtil::Area(UVs[0], UVs[1], UVs[2]); UVBoundsTmp.Contain(UVs[0]); UVBoundsTmp.Contain(UVs[1]); UVBoundsTmp.Contain(UVs[2]); } }, true); })
1298 Записывает в MeshBounds значение (FBox)MeshBoundsTmp
1299 Записывает в UVBounds значение (FBox2D)UVBoundsTmp
1301 Возвращает TargetMesh
```

<a id="sym-648476"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVSizeInfo::__anon8a9e96ba2f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1259 · function

```
UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVSizeInfo::__anon8a9e96ba2f02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1259–1296

```
1258 Захват лямбды — [&]
1260 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = nullptr;
1261 Если (ReadMesh.HasAttributes())
1263   Записывает в UVOverlay значение (UVSetIndex >= 0 && UVSetIndex < ReadMesh.Attributes()->NumUVLayers()) ? ReadMesh.Attributes()->GetUVLayer(UVSetIndex) : nullptr
1265 Если (UVOverlay == nullptr)
1267   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("GetMeshUVSizeInfo_InvalidUVSet", "GetMeshUVSizeInfo: UV Set does not Exist"))
1268   Завершает вызов без значения
1270 Записывает в bIsValidUVSet значение true
1272 Вызывает Selection.ProcessByTriangleID(ReadMesh, [&](int32 TriangleID) { bool bTriangleHasUVs = (UVOverlay->IsSetTriangle(TriangleID)); if (!bTriangleHasUVs) { bFoundUnsetUVs = true; } FVector3d Vertices[3]; FVector2f UVs[3]; if (bTriangleHasUVs || bOnlyIncludeValidUVTris == false) { ReadMesh.GetTriVertices(TriangleID, Vertices[0], Vertices[1], Vertices[2]); MeshArea += VectorUtil::Area(Vertices[0], Vertices[1], Vertices[2]); MeshBoundsTmp.Contain(Vertices[0]); MeshBoundsTmp.Contain(Vertices[1]); MeshBoundsTmp.Contain(Vertices[2]); } if (bTriangleHasUVs) { UVOverlay->GetTriElements(TriangleID, UVs[0], UVs[1], UVs[2]); UVArea += (double)VectorUtil::Area(UVs[0], UVs[1], UVs[2]); UVBoundsTmp.Contain(UVs[0]); UVBoundsTmp.Contain(UVs[1]); UVBoundsTmp.Contain(UVs[2]); } }, true)
```

<a id="sym-648477"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVSizeInfo::__anon8a9e96ba2f02::__anon8a9e96ba3002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1272 · function

```
UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVSizeInfo::__anon8a9e96ba2f02::__anon8a9e96ba3002(int32 TriangleID)
```

Лямбда AST · строки 1272–1295

```
1272 Захват лямбды — [&]
1274 Объявляет — bool bTriangleHasUVs = (UVOverlay->IsSetTriangle(TriangleID));
1275 Если (!bTriangleHasUVs)
1277   Записывает в bFoundUnsetUVs значение true
1280 Объявляет — FVector3d Vertices[3];
1281 Объявляет — FVector2f UVs[3];
1282 Если (bTriangleHasUVs || bOnlyIncludeValidUVTris == false)
1284   Вызывает ReadMesh.GetTriVertices(TriangleID, Vertices[0], Vertices[1], Vertices[2])
1285   Обновляет MeshArea операцией += с VectorUtil::Area(Vertices[0], Vertices[1], Vertices[2])
1286   Вызывает MeshBoundsTmp.Contain(Vertices[0])
1286   Вызывает MeshBoundsTmp.Contain(Vertices[1])
1286   Вызывает MeshBoundsTmp.Contain(Vertices[2])
1288 Если (bTriangleHasUVs)
1290   Вызывает UVOverlay->GetTriElements(TriangleID, UVs[0], UVs[1], UVs[2])
1291   Обновляет UVArea операцией += с (double)VectorUtil::Area(UVs[0], UVs[1], UVs[2])
1292   Вызывает UVBoundsTmp.Contain(UVs[0])
1292   Вызывает UVBoundsTmp.Contain(UVs[1])
1292   Вызывает UVBoundsTmp.Contain(UVs[2])
```

<a id="sym-648478"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshPerVertexUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1307 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::GetMeshPerVertexUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptUVList & UVList,bool & bIsValidUVSet,bool & bHasVertexIDGaps,bool & bHasSplitUVs,UGeometryScriptDebug * Debug)
```

AST · строки 1307–1365

```
1316 Вызывает UVList.Reset()
1317 Объявляет — TArray<FVector2D>& UVs = *UVList.List;
1318 Записывает в bHasVertexIDGaps значение false
1319 Записывает в bIsValidUVSet значение false
1320 Записывает в bHasSplitUVs значение false
1321 Если (TargetMesh)
1323   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { const FDynamicMeshUVOverlay* UVOverlay = (ReadMesh.HasAttributes() && UVSetIndex < ReadMesh.Attributes()->NumUVLayers()) ? ReadMesh.Attributes()->GetUVLayer(UVSetIndex) : nullptr; if (UVOverlay == nullptr) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("GetMeshPerVertexUVs_InvalidUVSet", "GetMeshPerVertexUVs: UVSetIndex does not exist on TargetMesh")); return; } bHasVertexIDGaps = ! ReadMesh.IsCompactV(); UVs.Init(FVector2D::Zero(), ReadMesh.MaxVertexID()); TArray<int32> ElemIndex; // set to elementID of first element seen at each vertex, if we see a second element ID, it is a split vertex ElemIndex.Init(-1, UVs.Num()); for (int32 tid : ReadMesh.TriangleIndicesItr()) { if (UVOverlay->IsSetTriangle(tid)) { FIndex3i TriV = ReadMesh.GetTriangle(tid); FIndex3i TriE = UVOverlay->GetTriangle(tid); for (int j = 0; j < 3; ++j) { if (ElemIndex[TriV[j]] == -1) { UVs[TriV[j]] = (FVector2D)UVOverlay->GetElement(TriE[j]); ElemIndex[TriV[j]] = TriE[j]; } else if (ElemIndex[TriV[j]] != TriE[j]) { bHasSplitUVs = true; } } } } bIsValidUVSet = true; })
1364 Возвращает TargetMesh
```

<a id="sym-648479"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshPerVertexUVs::__anon8a9e96ba3102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1324 · function

```
UGeometryScriptLibrary_MeshUVFunctions::GetMeshPerVertexUVs::__anon8a9e96ba3102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1324–1361

```
1323 Захват лямбды — [&]
1325 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = (ReadMesh.HasAttributes() && UVSetIndex < ReadMesh.Attributes()->NumUVLayers()) ? ReadMesh.Attributes()->GetUVLayer(UVSetIndex) : nullptr;
1327 Если (UVOverlay == nullptr)
1329   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("GetMeshPerVertexUVs_InvalidUVSet", "GetMeshPerVertexUVs: UVSetIndex does not exist on TargetMesh"))
1330   Завершает вызов без значения
1333 Записывает в bHasVertexIDGaps значение ! ReadMesh.IsCompactV()
1335 Вызывает UVs.Init(FVector2D::Zero(), ReadMesh.MaxVertexID())
1336 Объявляет — TArray<int32> ElemIndex;
1337 Вызывает ElemIndex.Init(-1, UVs.Num())
1339 Перебор — for (int32 tid : ReadMesh.TriangleIndicesItr())
1341   Если (UVOverlay->IsSetTriangle(tid))
1343     Объявляет — FIndex3i TriV = ReadMesh.GetTriangle(tid);
1344     Объявляет — FIndex3i TriE = UVOverlay->GetTriangle(tid);
1345     Цикл — for (int j = 0; j < 3; ++j)
1347       Если (ElemIndex[TriV[j]] == -1)
1349         Записывает в UVs[TriV[j]] значение (FVector2D)UVOverlay->GetElement(TriE[j])
1350         Записывает в ElemIndex[TriV[j]] значение TriE[j]
1352       Иначе
1352         Если (ElemIndex[TriV[j]] != TriE[j])
1354           Записывает в bHasSplitUVs значение true
1360 Записывает в bIsValidUVSet значение true
```

<a id="sym-648480"></a>

## UGeometryScriptLibrary_MeshUVFunctions::CopyMeshUVLayerToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1371 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::CopyMeshUVLayerToMesh(UDynamicMesh * CopyFromMesh,int UVSetIndex,UDynamicMesh * CopyToUVMesh,UDynamicMesh * & CopyToUVMeshOut,bool & bInvalidTopology,bool & bIsValidUVSet,UGeometryScriptDebug * Debug)
```

AST · строки 1371–1458

```
1380 Если (CopyFromMesh == nullptr)
1382   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshUVLayerToMesh_InvalidInput", "CopyMeshUVLayerToMesh: CopyFromMesh is Null"))
1383   Возвращает CopyFromMesh
1385 Если (CopyToUVMesh == nullptr)
1387   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshUVLayerToMesh_InvalidInput2", "CopyMeshUVLayerToMesh: CopyToUVMesh is Null"))
1388   Возвращает CopyFromMesh
1390 Если (CopyFromMesh == CopyToUVMesh)
1393   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshToUVMesh_SameMeshes", "CopyMeshUVLayerToMesh: CopyFromMesh and CopyToUVMesh are the same mesh, this is not supported"))
1394   Возвращает CopyFromMesh
1397 Объявляет — FDynamicMesh3 UVMesh;
1398 Записывает в bIsValidUVSet значение false
1399 Записывает в bInvalidTopology значение false
1400 Вызывает CopyFromMesh->ProcessMesh([&](const FDynamicMesh3& FromMesh) { const FDynamicMeshUVOverlay* UVOverlay = (FromMesh.HasAttributes() && UVSetIndex < FromMesh.Attributes()->NumUVLayers()) ? FromMesh.Attributes()->GetUVLayer(UVSetIndex) : nullptr; if (UVOverlay == nullptr) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshToUVMesh_InvalidUVSet", "CopyMeshUVLayerToMesh: UVSetIndex does not exist on CopyFromMesh")); return; } bIsValidUVSet = true; UVMesh.EnableTriangleGroups(); UVMesh.EnableAttributes(); UVMesh.Attributes()->SetNumUVLayers(0); const FDynamicMeshMaterialAttribute* FromMaterialID = (FromMesh.HasAttributes() && FromMesh.Attributes()->HasMaterialID()) ? FromMesh.Attributes()->GetMaterialID() : nullptr; FDynamicMeshMaterialAttribute* ToMaterialID = nullptr; if (FromMaterialID) { UVMesh.Attributes()->EnableMaterialID(); ToMaterialID = UVMesh.Attributes()->GetMaterialID(); } UVMesh.BeginUnsafeVerticesInsert(); for (int32 elemid : UVOverlay->ElementIndicesItr()) { FVector2f UV = UVOverlay->GetElement(elemid); UVMesh.InsertVertex(elemid, FVector3d(UV.X, UV.Y, 0), true); } UVMesh.EndUnsafeVerticesInsert(); UVMesh.BeginUnsafeTrianglesInsert(); for (int32 tid : FromMesh.TriangleIndicesItr()) { FIndex3i UVTri = UVOverlay->GetTriangle(tid); int32 GroupID = FromMesh.GetTriangleGroup(tid); EMeshResult Result = UVMesh.InsertTriangle(tid, UVTri, GroupID, true); if (Result != EMeshResult::Ok) { bInvalidTopology = true; } else { if (FromMaterialID) { ToMaterialID->SetValue(tid, FromMaterialID->GetValue(tid)); // could we use Copy() here ? } } } UVMesh.EndUnsafeTrianglesInsert(); })
1452 Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(UVMesh.Attributes()->PrimaryNormals())
1454 Вызывает CopyToUVMesh->SetMesh(MoveTemp(UVMesh))
1455 Записывает в CopyToUVMeshOut значение CopyToUVMesh
1457 Возвращает CopyFromMesh
```

<a id="sym-648481"></a>

## UGeometryScriptLibrary_MeshUVFunctions::CopyMeshUVLayerToMesh::__anon8a9e96ba3202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1401 · function

```
UGeometryScriptLibrary_MeshUVFunctions::CopyMeshUVLayerToMesh::__anon8a9e96ba3202(const FDynamicMesh3& FromMesh)
```

Лямбда AST · строки 1401–1450

```
1400 Захват лямбды — [&]
1402 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = (FromMesh.HasAttributes() && UVSetIndex < FromMesh.Attributes()->NumUVLayers()) ? FromMesh.Attributes()->GetUVLayer(UVSetIndex) : nullptr;
1404 Если (UVOverlay == nullptr)
1406   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshToUVMesh_InvalidUVSet", "CopyMeshUVLayerToMesh: UVSetIndex does not exist on CopyFromMesh"))
1407   Завершает вызов без значения
1409 Записывает в bIsValidUVSet значение true
1411 Вызывает UVMesh.EnableTriangleGroups()
1412 Вызывает UVMesh.EnableAttributes()
1413 Вызывает UVMesh.Attributes()->SetNumUVLayers(0)
1415 Объявляет — const FDynamicMeshMaterialAttribute* FromMaterialID = (FromMesh.HasAttributes() && FromMesh.Attributes()->HasMaterialID()) ? FromMesh.Attributes()->GetMaterialID() : nullptr;
1417 Объявляет — FDynamicMeshMaterialAttribute* ToMaterialID = nullptr;
1418 Если (FromMaterialID)
1420   Вызывает UVMesh.Attributes()->EnableMaterialID()
1421   Записывает в ToMaterialID значение UVMesh.Attributes()->GetMaterialID()
1424 Вызывает UVMesh.BeginUnsafeVerticesInsert()
1425 Перебор — for (int32 elemid : UVOverlay->ElementIndicesItr())
1427   Объявляет — FVector2f UV = UVOverlay->GetElement(elemid);
1428   Вызывает UVMesh.InsertVertex(elemid, FVector3d(UV.X, UV.Y, 0), true)
1430 Вызывает UVMesh.EndUnsafeVerticesInsert()
1431 Вызывает UVMesh.BeginUnsafeTrianglesInsert()
1432 Перебор — for (int32 tid : FromMesh.TriangleIndicesItr())
1434   Объявляет — FIndex3i UVTri = UVOverlay->GetTriangle(tid);
1435   Объявляет — int32 GroupID = FromMesh.GetTriangleGroup(tid);
1436   Объявляет — EMeshResult Result = UVMesh.InsertTriangle(tid, UVTri, GroupID, true);
1437   Если (Result != EMeshResult::Ok)
1439     Записывает в bInvalidTopology значение true
1441   Иначе
1443     Если (FromMaterialID)
1445       Вызывает ToMaterialID->SetValue(tid, FromMaterialID->GetValue(tid))
1449 Вызывает UVMesh.EndUnsafeTrianglesInsert()
```

<a id="sym-648482"></a>

## UGeometryScriptLibrary_MeshUVFunctions::CopyMeshToMeshUVLayer

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1462 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::CopyMeshToMeshUVLayer(UDynamicMesh * CopyFromUVMesh,int ToUVSetIndex,UDynamicMesh * CopyToMesh,UDynamicMesh * & CopyToMeshOut,bool & bFoundTopologyErrors,bool & bIsValidUVSet,bool bOnlyUVPositions,UGeometryScriptDebug * Debug)
```

AST · строки 1462–1563

```
1472 Если (CopyFromUVMesh == nullptr)
1474   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshToMeshUVLayer_InvalidInput", "CopyMeshToMeshUVLayer: CopyFromUVMesh is Null"))
1475   Возвращает CopyFromUVMesh
1477 Если (CopyToMesh == nullptr)
1479   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshToMeshUVLayer_InvalidInput2", "CopyMeshToMeshUVLayer: CopyToUVMesh is Null"))
1480   Возвращает CopyFromUVMesh
1482 Если (CopyFromUVMesh == CopyToMesh)
1485   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshToMeshUVLayer_SameMeshes", "CopyMeshToMeshUVLayer: CopyFromUVMesh and CopyToMesh are the same mesh, this is not supported"))
1486   Возвращает CopyFromUVMesh
1489 Записывает в bFoundTopologyErrors значение false
1490 Записывает в bIsValidUVSet значение false
1491 Вызывает CopyToMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FDynamicMeshUVOverlay* UVOverlay = (EditMesh.HasAttributes() && ToUVSetIndex < EditMesh.Attributes()->NumUVLayers()) ? EditMesh.Attributes()->GetUVLayer(ToUVSetIndex) : nullptr; if (UVOverlay == nullptr) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshToMeshUVLayer_InvalidUVSet", "CopyMeshToMeshUVLayer: ToUVSetIndex does not exist on CopyFromMesh")); return; } bIsValidUVSet = true; CopyFromUVMesh->ProcessMesh([&](const FDynamicMesh3& UVMesh) { if (bOnlyUVPositions) { if ( UVMesh.MaxVertexID() <= UVOverlay->MaxElementID() ) { for (int32 vid : UVMesh.VertexIndicesItr()) { if (UVOverlay->IsElement(vid)) { FVector3d Pos = UVMesh.GetVertex(vid); UVOverlay->SetElement(vid, FVector2f((float)Pos.X, (float)Pos.Y)); } else { bFoundTopologyErrors = true; } } } else { bFoundTopologyErrors = true; } } else { if (UVMesh.MaxTriangleID() <= EditMesh.MaxTriangleID()) { UVOverlay->ClearElements(); UVOverlay->BeginUnsafeElementsInsert(); for (int32 vid : UVMesh.VertexIndicesItr()) { FVector3d Pos = UVMesh.GetVertex(vid); FVector2f UV((float)Pos.X, (float)Pos.Y); UVOverlay->InsertElement(vid, &UV.X, true); } UVOverlay->EndUnsafeElementsInsert(); for (int32 tid : UVMesh.TriangleIndicesItr()) { if (EditMesh.IsTriangle(tid)) { FIndex3i Tri = UVMesh.GetTriangle(tid); UVOverlay->SetTriangle(tid, Tri); } else { bFoundTopologyErrors = true; } } } else { bFoundTopologyErrors = true; } } }); })
1561 Записывает в CopyToMeshOut значение CopyToMesh
1562 Возвращает CopyFromUVMesh
```

<a id="sym-648483"></a>

## UGeometryScriptLibrary_MeshUVFunctions::CopyMeshToMeshUVLayer::__anon8a9e96ba3302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1492 · function

```
UGeometryScriptLibrary_MeshUVFunctions::CopyMeshToMeshUVLayer::__anon8a9e96ba3302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 1492–1558

```
1491 Захват лямбды — [&]
1493 Объявляет — FDynamicMeshUVOverlay* UVOverlay = (EditMesh.HasAttributes() && ToUVSetIndex < EditMesh.Attributes()->NumUVLayers()) ? EditMesh.Attributes()->GetUVLayer(ToUVSetIndex) : nullptr;
1495 Если (UVOverlay == nullptr)
1497   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshToMeshUVLayer_InvalidUVSet", "CopyMeshToMeshUVLayer: ToUVSetIndex does not exist on CopyFromMesh"))
1498   Завершает вызов без значения
1500 Записывает в bIsValidUVSet значение true
1502 Вызывает CopyFromUVMesh->ProcessMesh([&](const FDynamicMesh3& UVMesh) { if (bOnlyUVPositions) { if ( UVMesh.MaxVertexID() <= UVOverlay->MaxElementID() ) { for (int32 vid : UVMesh.VertexIndicesItr()) { if (UVOverlay->IsElement(vid)) { FVector3d Pos = UVMesh.GetVertex(vid); UVOverlay->SetElement(vid, FVector2f((float)Pos.X, (float)Pos.Y)); } else { bFoundTopologyErrors = true; } } } else { bFoundTopologyErrors = true; } } else { if (UVMesh.MaxTriangleID() <= EditMesh.MaxTriangleID()) { UVOverlay->ClearElements(); UVOverlay->BeginUnsafeElementsInsert(); for (int32 vid : UVMesh.VertexIndicesItr()) { FVector3d Pos = UVMesh.GetVertex(vid); FVector2f UV((float)Pos.X, (float)Pos.Y); UVOverlay->InsertElement(vid, &UV.X, true); } UVOverlay->EndUnsafeElementsInsert(); for (int32 tid : UVMesh.TriangleIndicesItr()) { if (EditMesh.IsTriangle(tid)) { FIndex3i Tri = UVMesh.GetTriangle(tid); UVOverlay->SetTriangle(tid, Tri); } else { bFoundTopologyErrors = true; } } } else { bFoundTopologyErrors = true; } } })
```

<a id="sym-648484"></a>

## UGeometryScriptLibrary_MeshUVFunctions::CopyMeshToMeshUVLayer::__anon8a9e96ba3302::__anon8a9e96ba3402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1503 · function

```
UGeometryScriptLibrary_MeshUVFunctions::CopyMeshToMeshUVLayer::__anon8a9e96ba3302::__anon8a9e96ba3402(const FDynamicMesh3& UVMesh)
```

Лямбда AST · строки 1503–1557

```
1502 Захват лямбды — [&]
1504 Если (bOnlyUVPositions)
1506   Если ( UVMesh.MaxVertexID() <= UVOverlay->MaxElementID() )
1508     Перебор — for (int32 vid : UVMesh.VertexIndicesItr())
1510       Если (UVOverlay->IsElement(vid))
1512         Объявляет — FVector3d Pos = UVMesh.GetVertex(vid);
1513         Вызывает UVOverlay->SetElement(vid, FVector2f((float)Pos.X, (float)Pos.Y))
1515       Иначе
1517         Записывает в bFoundTopologyErrors значение true
1521   Иначе
1523     Записывает в bFoundTopologyErrors значение true
1526 Иначе
1528   Если (UVMesh.MaxTriangleID() <= EditMesh.MaxTriangleID())
1530     Вызывает UVOverlay->ClearElements()
1531     Вызывает UVOverlay->BeginUnsafeElementsInsert()
1532     Перебор — for (int32 vid : UVMesh.VertexIndicesItr())
1534       Объявляет — FVector3d Pos = UVMesh.GetVertex(vid);
1535       Объявляет — FVector2f UV((float)Pos.X, (float)Pos.Y);
1536       Вызывает UVOverlay->InsertElement(vid, &UV.X, true)
1538     Вызывает UVOverlay->EndUnsafeElementsInsert()
1539     Перебор — for (int32 tid : UVMesh.TriangleIndicesItr())
1541       Если (EditMesh.IsTriangle(tid))
1543         Объявляет — FIndex3i Tri = UVMesh.GetTriangle(tid);
1544         Вызывает UVOverlay->SetTriangle(tid, Tri)
1546       Иначе
1548         Записывает в bFoundTopologyErrors значение true
1552   Иначе
1554     Записывает в bFoundTopologyErrors значение true
```

<a id="sym-648485"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ComputeMeshLocalUVParam

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1567 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::ComputeMeshLocalUVParam(UDynamicMesh * TargetMesh,FVector CenterPoint,int32 CenterPointTriangleID,TArray<int> & VertexIDs,TArray<FVector2D> & VertexUVs,double Radius,bool bUseInterpolatedNormal,FVector TangentYDirection,double UVRotationDeg,UGeometryScriptDebug * Debug)
```

AST · строки 1567–1637

```
1579 Если (TargetMesh == nullptr)
1581   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ComputeMeshLocalUVParam_InvalidInput", "ComputeMeshLocalUVParam: TargetMesh is Null"))
1582   Возвращает TargetMesh
1585 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& Mesh) { if (Mesh.IsTriangle(CenterPointTriangleID) == false) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ComputeMeshLocalUVParam_InvalidTriangle", "ComputeMeshLocalUVParam: CenterPointTriangleID is not a valid triangle")); return; } FIndex3i TriVertices = Mesh.GetTriangle(CenterPointTriangleID); FFrame3d SeedFrame(Mesh.GetTriCentroid(CenterPointTriangleID), Mesh.GetTriNormal(CenterPointTriangleID)); SeedFrame.Origin = CenterPoint; if (bUseInterpolatedNormal && Mesh.HasAttributes()) { if (const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals()) { if (Normals->IsSetTriangle(CenterPointTriangleID)) { FTriangle3d Triangle(Mesh.GetVertex(TriVertices.A), Mesh.GetVertex(TriVertices.B), Mesh.GetVertex(TriVertices.C)); FVector3d BaryCoords = Triangle.GetBarycentricCoords(SeedFrame.Origin); FVector3d InterpNormal; Mesh.Attributes()->PrimaryNormals()->GetTriBaryInterpolate<double>(CenterPointTriangleID, &BaryCoords.X, &InterpNormal.X); SeedFrame.AlignAxis(2, InterpNormal); } } } if (TangentYDirection.SquaredLength() > 0.1) { SeedFrame.ConstrainedAlignAxis(1, TangentYDirection, SeedFrame.Z()); } else { SeedFrame.ConstrainedAlignAxis(1, FVector3d::UnitZ(), SeedFrame.Z()); } if (UVRotationDeg != 0) { SeedFrame.Rotate(FQuaterniond(SeedFrame.Z(), UVRotationDeg, true)); } TMeshLocalParam<FDynamicMesh3> Param(&Mesh); Param.ParamMode = ELocalParamTypes::ExponentialMapUpwindAvg; Param.bEnableExternalNormals = true; Param.ExternalNormalFunc = [&](int32 VertexID) { return FMeshNormals::ComputeVertexNormal(Mesh, VertexID); }; Param.ComputeToMaxDistance(SeedFrame, TriVertices, Radius * FMathd::Sqrt2); Param.GetAllComputedUVs(VertexIDs, VertexUVs, Radius, Radius * 2.0); })
1636 Возвращает TargetMesh
```

<a id="sym-648486"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ComputeMeshLocalUVParam::__anon8a9e96ba3502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1586 · function

```
UGeometryScriptLibrary_MeshUVFunctions::ComputeMeshLocalUVParam::__anon8a9e96ba3502(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1586–1634

```
1585 Захват лямбды — [&]
1587 Если (Mesh.IsTriangle(CenterPointTriangleID) == false)
1589   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ComputeMeshLocalUVParam_InvalidTriangle", "ComputeMeshLocalUVParam: CenterPointTriangleID is not a valid triangle"))
1590   Завершает вызов без значения
1592 Объявляет — FIndex3i TriVertices = Mesh.GetTriangle(CenterPointTriangleID);
1593 Объявляет — FFrame3d SeedFrame(Mesh.GetTriCentroid(CenterPointTriangleID), Mesh.GetTriNormal(CenterPointTriangleID));
1594 Записывает в SeedFrame.Origin значение CenterPoint
1596 Если (bUseInterpolatedNormal && Mesh.HasAttributes())
1598   Если (const FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals())
1600     Если (Normals->IsSetTriangle(CenterPointTriangleID))
1602       Объявляет — FTriangle3d Triangle(Mesh.GetVertex(TriVertices.A), Mesh.GetVertex(TriVertices.B), Mesh.GetVertex(TriVertices.C));
1603       Объявляет — FVector3d BaryCoords = Triangle.GetBarycentricCoords(SeedFrame.Origin);
1604       Объявляет — FVector3d InterpNormal;
1605       Вызывает Mesh.Attributes()->PrimaryNormals()->GetTriBaryInterpolate<double>(CenterPointTriangleID, &BaryCoords.X, &InterpNormal.X)
1606       Вызывает SeedFrame.AlignAxis(2, InterpNormal)
1611 Если (TangentYDirection.SquaredLength() > 0.1)
1613   Вызывает SeedFrame.ConstrainedAlignAxis(1, TangentYDirection, SeedFrame.Z())
1615 Иначе
1617   Вызывает SeedFrame.ConstrainedAlignAxis(1, FVector3d::UnitZ(), SeedFrame.Z())
1620 Если (UVRotationDeg != 0)
1622   Вызывает SeedFrame.Rotate(FQuaterniond(SeedFrame.Z(), UVRotationDeg, true))
1625 Объявляет — TMeshLocalParam<FDynamicMesh3> Param(&Mesh);
1626 Записывает в Param.ParamMode значение ELocalParamTypes::ExponentialMapUpwindAvg
1628 Записывает в Param.bEnableExternalNormals значение true
1629 Записывает в Param.ExternalNormalFunc значение [&](int32 VertexID) { return FMeshNormals::ComputeVertexNormal(Mesh, VertexID); }
1631 Вызывает Param.ComputeToMaxDistance(SeedFrame, TriVertices, Radius * FMathd::Sqrt2)
1633 Вызывает Param.GetAllComputedUVs(VertexIDs, VertexUVs, Radius, Radius * 2.0)
```

<a id="sym-648487"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ComputeMeshLocalUVParam::__anon8a9e96ba3502::__anon8a9e96ba3602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1629 · function

```
UGeometryScriptLibrary_MeshUVFunctions::ComputeMeshLocalUVParam::__anon8a9e96ba3502::__anon8a9e96ba3602(int32 VertexID)
```

Лямбда AST · строки 1629–1629

```
1629 Захват лямбды — [&]
1629 Возвращает FMeshNormals::ComputeVertexNormal(Mesh, VertexID)
```

<a id="sym-648488"></a>

## UGeometryScriptLibrary_MeshUVFunctions::IntersectsUVBox2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1640 · function

```
bool UGeometryScriptLibrary_MeshUVFunctions::IntersectsUVBox2D(FBox2D A,FBox2D B,bool bWrappedToUnitRange)
```

AST · строки 1640–1699

```
1642 Если (!A.bIsValid || !B.bIsValid)
1644   Возвращает false
1646 Если (!bWrappedToUnitRange)
1648   Возвращает A.Intersect(B)
1650 Иначе
1653   Объявляет — auto WrapMin = [](double& MinV, double& MaxV) -> void { double WrapMinV = FMath::Wrap(MinV, 0., 1.); // Offset MinV and MaxV by (WrapMinV-MinV), so MinV becomes wrapped and MaxV keeps the same distance MaxV += WrapMinV - MinV; MinV = WrapMinV; };
1661   Объявляет — auto Overlaps1DWrapped = [](double AMin, double AMax, double BMin, double BMax) -> bool { // either value covers the full range, must overlap if (AMax-AMin >= 1 || BMax - BMin >= 1) { return true; } if (BMax > 1) { if (AMax > 1) { // both wrap return true; } // only range B wraps, convert to the only-range-A-wraps case Swap(AMin, BMin); Swap(AMax, BMax); } if (AMax > 1) { AMax -= 1.; return BMin <= AMax || BMax >= AMin; } else { return !(AMax < BMin || AMin > BMax); } };
1689   Вызывает WrapMin(A.Min.X, A.Max.X)
1690   Вызывает WrapMin(B.Min.X, B.Max.X)
1691   Если (Overlaps1DWrapped(A.Min.X, A.Max.X, B.Min.X, B.Max.X))
1693     Вызывает WrapMin(A.Min.Y, A.Max.Y)
1694     Вызывает WrapMin(B.Min.Y, B.Max.Y)
1695     Возвращает Overlaps1DWrapped(A.Min.Y, A.Max.Y, B.Min.Y, B.Max.Y)
1697   Возвращает false
```

<a id="sym-648489"></a>

## UGeometryScriptLibrary_MeshUVFunctions::IntersectsUVBox2D::__anon8a9e96ba3702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1654 · function

```
void UGeometryScriptLibrary_MeshUVFunctions::IntersectsUVBox2D::__anon8a9e96ba3702(double& MinV, double& MaxV)
```

Лямбда AST · строки 1654–1659

```
1653 Захват лямбды — []
1655 Объявляет — double WrapMinV = FMath::Wrap(MinV, 0., 1.);
1657 Обновляет MaxV операцией += с WrapMinV - MinV
1658 Записывает в MinV значение WrapMinV
```

<a id="sym-648490"></a>

## UGeometryScriptLibrary_MeshUVFunctions::IntersectsUVBox2D::__anon8a9e96ba3802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshUVFunctions.cpp, строка 1662 · function

```
bool UGeometryScriptLibrary_MeshUVFunctions::IntersectsUVBox2D::__anon8a9e96ba3802(double AMin, double AMax, double BMin, double BMax)
```

Лямбда AST · строки 1662–1688

```
1661 Захват лямбды — []
1664 Если (AMax-AMin >= 1 || BMax - BMin >= 1)
1666   Возвращает true
1668 Если (BMax > 1)
1670   Если (AMax > 1)
1673     Возвращает true
1676   Вызывает Swap(AMin, BMin)
1677   Вызывает Swap(AMax, BMax)
1679 Если (AMax > 1)
1681   Обновляет AMax операцией -= с 1.
1682   Возвращает BMin <= AMax || BMax >= AMin
1684 Иначе
1686   Возвращает !(AMax < BMin || AMin > BMax)
```

<a id="sym-648491"></a>

## CombineColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 19 · function

```
FLinearColor CombineColors(FLinearColor ExistingColor,FLinearColor NewColor,FGeometryScriptColorFlags Flags)
```

AST · строки 19–26

```
21 Записывает в ExistingColor.R значение (Flags.bRed) ? NewColor.R : ExistingColor.R
22 Записывает в ExistingColor.G значение (Flags.bGreen) ? NewColor.G : ExistingColor.G
23 Записывает в ExistingColor.B значение (Flags.bBlue) ? NewColor.B : ExistingColor.B
24 Записывает в ExistingColor.A значение (Flags.bAlpha) ? NewColor.A : ExistingColor.A
25 Возвращает ExistingColor
```

<a id="sym-648492"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshConstantVertexColor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 28 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshConstantVertexColor(UDynamicMesh * TargetMesh,FLinearColor Color,FGeometryScriptColorFlags Flags,bool bClearExisting,UGeometryScriptDebug * Debug)
```

AST · строки 28–86

```
35 Если (TargetMesh == nullptr)
37   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshConstantVertexColor_InvalidInput", "SetMeshConstantVertexColor: TargetMesh is Null"))
38   Возвращает TargetMesh
41 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { bool bCreated = false; if (EditMesh.HasAttributes() == false) { EditMesh.EnableAttributes(); bCreated = true; } if (EditMesh.Attributes()->HasPrimaryColors() == false) { EditMesh.Attributes()->EnablePrimaryColors(); bCreated = true; } FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors(); if (bClearExisting && bCreated == false) { Colors->ClearElements(); } if (Colors->ElementCount() == 0) { TArray<int32> ElemIDs; ElemIDs.SetNum(EditMesh.MaxVertexID()); for (int32 VertexID : EditMesh.VertexIndicesItr()) { ElemIDs[VertexID] = Colors->AppendElement(FVector4f(Color.R, Color.G, Color.B, Color.A)); } for (int32 TriangleID : EditMesh.TriangleIndicesItr()) { FIndex3i Triangle = EditMesh.GetTriangle(TriangleID); Colors->SetTriangle(TriangleID, FIndex3i(ElemIDs[Triangle.A], ElemIDs[Triangle.B], ElemIDs[Triangle.C]) ); } } else { for (int32 ElementID : Colors->ElementIndicesItr()) { FLinearColor Existing = ToLinearColor(Colors->GetElement(ElementID)); FLinearColor NewColor = CombineColors(Existing, Color, Flags); Colors->SetElement(ElementID, ToVector4<float>(NewColor)); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
85 Возвращает TargetMesh
```

<a id="sym-648493"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshConstantVertexColor::__anon9dfc9a2c0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 42 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshConstantVertexColor::__anon9dfc9a2c0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 42–83

```
41 Захват лямбды — [&]
43 Объявляет — bool bCreated = false;
44 Если (EditMesh.HasAttributes() == false)
46   Вызывает EditMesh.EnableAttributes()
47   Записывает в bCreated значение true
49 Если (EditMesh.Attributes()->HasPrimaryColors() == false)
51   Вызывает EditMesh.Attributes()->EnablePrimaryColors()
52   Записывает в bCreated значение true
54 Объявляет — FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors();
55 Если (bClearExisting && bCreated == false)
57   Вызывает Colors->ClearElements()
59 Если (Colors->ElementCount() == 0)
61   Объявляет — TArray<int32> ElemIDs;
62   Вызывает ElemIDs.SetNum(EditMesh.MaxVertexID())
63   Перебор — for (int32 VertexID : EditMesh.VertexIndicesItr())
65     Записывает в ElemIDs[VertexID] значение Colors->AppendElement(FVector4f(Color.R, Color.G, Color.B, Color.A))
67   Перебор — for (int32 TriangleID : EditMesh.TriangleIndicesItr())
69     Объявляет — FIndex3i Triangle = EditMesh.GetTriangle(TriangleID);
70     Вызывает Colors->SetTriangle(TriangleID, FIndex3i(ElemIDs[Triangle.A], ElemIDs[Triangle.B], ElemIDs[Triangle.C]) )
73 Иначе
75   Перебор — for (int32 ElementID : Colors->ElementIndicesItr())
77     Объявляет — FLinearColor Existing = ToLinearColor(Colors->GetElement(ElementID));
78     Объявляет — FLinearColor NewColor = CombineColors(Existing, Color, Flags);
79     Вызывает Colors->SetElement(ElementID, ToVector4<float>(NewColor))
```

<a id="sym-648494"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 91 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FLinearColor Color,FGeometryScriptColorFlags Flags,bool bCreateColorSeam,UGeometryScriptDebug * Debug)
```

AST · строки 91–208

```
99 Если (TargetMesh == nullptr)
101   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshSelectionVertexColor_InvalidInput", "SetMeshSelectionVertexColor: TargetMesh is Null"))
102   Возвращает TargetMesh
105 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { bool bCreated = false; if (EditMesh.HasAttributes() == false) { EditMesh.EnableAttributes(); bCreated = true; } if (EditMesh.Attributes()->HasPrimaryColors() == false) { EditMesh.Attributes()->EnablePrimaryColors(); bCreated = true; } FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors(); // If we created a new color overlay, we are going to initialize the vertex colors to white. if (bCreated) { TArray<int32> ElemIDs; ElemIDs.SetNum(EditMesh.MaxVertexID()); for (int32 VertexID : EditMesh.VertexIndicesItr()) { ElemIDs[VertexID] = Colors->AppendElement(FVector4f::One()); } for (int32 TriangleID : EditMesh.TriangleIndicesItr()) { FIndex3i Triangle = EditMesh.GetTriangle(TriangleID); Colors->SetTriangle(TriangleID, FIndex3i(ElemIDs[Triangle.A], ElemIDs[Triangle.B], ElemIDs[Triangle.C])); } } if (bCreateColorSeam) { FLinearColor NewColor = CombineColors(FLinearColor::Black, Color, Flags); TArray<int32> Triangles; Selection.ConvertToMeshIndexArray(EditMesh, Triangles, EGeometryScriptIndexType::Triangle); TMap<int32, int32> VerticesToElements; for (int32 TriangleID : Triangles) { FIndex3i TriVerts = EditMesh.GetTriangle(TriangleID); for (int32 j = 0; j < 3; ++j) { const int32* FoundElemID = VerticesToElements.Find(TriVerts[j]); if (FoundElemID == nullptr) { int32 NewElemID = Colors->AppendElement(FVector4f(NewColor.R, NewColor.G, NewColor.B, NewColor.A)); VerticesToElements.Add(TriVerts[j], NewElemID); } } } for (int32 TriangleID : Triangles) { FIndex3i TriVerts = EditMesh.GetTriangle(TriangleID); TriVerts[0] = VerticesToElements[TriVerts[0]]; TriVerts[1] = VerticesToElements[TriVerts[1]]; TriVerts[2] = VerticesToElements[TriVerts[2]]; Colors->SetTriangle(TriangleID, TriVerts); } } else if (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Vertices || Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Edges) { Selection.ProcessByVertexID(EditMesh, [&](int32 VertexID) { EditMesh.EnumerateVertexTriangles(VertexID, [&](int32 TriangleID) { if (Colors->IsSetTriangle(TriangleID)) { FIndex3i TriElems = Colors->GetTriangle(TriangleID); for (int32 j = 0; j < 3; ++j) { if (Colors->GetParentVertex(TriElems[j]) == VertexID) { FLinearColor Existing = ToLinearColor(Colors->GetElement(TriElems[j])); FLinearColor NewColor = CombineColors(Existing, Color, Flags); Colors->SetElement(TriElems[j], ToVector4<float>(NewColor)); } } } }); }); } else { Selection.ProcessByTriangleID(EditMesh, [&](int32 TriangleID) { if (Colors->IsSetTriangle(TriangleID)) { FIndex3i TriElems = Colors->GetTriangle(TriangleID); for (int32 j = 0; j < 3; ++j) { FLinearColor Existing = ToLinearColor(Colors->GetElement(TriElems[j])); FLinearColor NewColor = CombineColors(Existing, Color, Flags); Colors->SetElement(TriElems[j], ToVector4<float>(NewColor)); } } }); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
207 Возвращает TargetMesh
```

<a id="sym-648495"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor::__anon9dfc9a2c0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 106 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor::__anon9dfc9a2c0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 106–205

```
105 Захват лямбды — [&]
107 Объявляет — bool bCreated = false;
108 Если (EditMesh.HasAttributes() == false)
110   Вызывает EditMesh.EnableAttributes()
111   Записывает в bCreated значение true
113 Если (EditMesh.Attributes()->HasPrimaryColors() == false)
115   Вызывает EditMesh.Attributes()->EnablePrimaryColors()
116   Записывает в bCreated значение true
118 Объявляет — FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors();
121 Если (bCreated)
123   Объявляет — TArray<int32> ElemIDs;
124   Вызывает ElemIDs.SetNum(EditMesh.MaxVertexID())
125   Перебор — for (int32 VertexID : EditMesh.VertexIndicesItr())
127     Записывает в ElemIDs[VertexID] значение Colors->AppendElement(FVector4f::One())
129   Перебор — for (int32 TriangleID : EditMesh.TriangleIndicesItr())
131     Объявляет — FIndex3i Triangle = EditMesh.GetTriangle(TriangleID);
132     Вызывает Colors->SetTriangle(TriangleID, FIndex3i(ElemIDs[Triangle.A], ElemIDs[Triangle.B], ElemIDs[Triangle.C]))
136 Если (bCreateColorSeam)
138   Объявляет — FLinearColor NewColor = CombineColors(FLinearColor::Black, Color, Flags);
140   Объявляет — TArray<int32> Triangles;
141   Вызывает Selection.ConvertToMeshIndexArray(EditMesh, Triangles, EGeometryScriptIndexType::Triangle)
142   Объявляет — TMap<int32, int32> VerticesToElements;
143   Перебор — for (int32 TriangleID : Triangles)
145     Объявляет — FIndex3i TriVerts = EditMesh.GetTriangle(TriangleID);
146     Цикл — for (int32 j = 0; j < 3; ++j)
148       Объявляет — const int32* FoundElemID = VerticesToElements.Find(TriVerts[j]);
149       Если (FoundElemID == nullptr)
151         Объявляет — int32 NewElemID = Colors->AppendElement(FVector4f(NewColor.R, NewColor.G, NewColor.B, NewColor.A));
152         Вызывает VerticesToElements.Add(TriVerts[j], NewElemID)
157   Перебор — for (int32 TriangleID : Triangles)
159     Объявляет — FIndex3i TriVerts = EditMesh.GetTriangle(TriangleID);
160     Записывает в TriVerts[0] значение VerticesToElements[TriVerts[0]]
161     Записывает в TriVerts[1] значение VerticesToElements[TriVerts[1]]
162     Записывает в TriVerts[2] значение VerticesToElements[TriVerts[2]]
163     Вызывает Colors->SetTriangle(TriangleID, TriVerts)
166 Иначе
166   Если (Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Vertices || Selection.GetSelectionType() == EGeometryScriptMeshSelectionType::Edges)
168     Вызывает Selection.ProcessByVertexID(EditMesh, [&](int32 VertexID) { EditMesh.EnumerateVertexTriangles(VertexID, [&](int32 TriangleID) { if (Colors->IsSetTriangle(TriangleID)) { FIndex3i TriElems = Colors->GetTriangle(TriangleID); for (int32 j = 0; j < 3; ++j) { if (Colors->GetParentVertex(TriElems[j]) == VertexID) { FLinearColor Existing = ToLinearColor(Colors->GetElement(TriElems[j])); FLinearColor NewColor = CombineColors(Existing, Color, Flags); Colors->SetElement(TriElems[j], ToVector4<float>(NewColor)); } } } }); })
188   Иначе
190     Вызывает Selection.ProcessByTriangleID(EditMesh, [&](int32 TriangleID) { if (Colors->IsSetTriangle(TriangleID)) { FIndex3i TriElems = Colors->GetTriangle(TriangleID); for (int32 j = 0; j < 3; ++j) { FLinearColor Existing = ToLinearColor(Colors->GetElement(TriElems[j])); FLinearColor NewColor = CombineColors(Existing, Color, Flags); Colors->SetElement(TriElems[j], ToVector4<float>(NewColor)); } } })
```

<a id="sym-648496"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor::__anon9dfc9a2c0202::__anon9dfc9a2c0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 169 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor::__anon9dfc9a2c0202::__anon9dfc9a2c0302(int32 VertexID)
```

Лямбда AST · строки 169–186

```
168 Захват лямбды — [&]
170 Вызывает EditMesh.EnumerateVertexTriangles(VertexID, [&](int32 TriangleID) { if (Colors->IsSetTriangle(TriangleID)) { FIndex3i TriElems = Colors->GetTriangle(TriangleID); for (int32 j = 0; j < 3; ++j) { if (Colors->GetParentVertex(TriElems[j]) == VertexID) { FLinearColor Existing = ToLinearColor(Colors->GetElement(TriElems[j])); FLinearColor NewColor = CombineColors(Existing, Color, Flags); Colors->SetElement(TriElems[j], ToVector4<float>(NewColor)); } } } })
```

<a id="sym-648497"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor::__anon9dfc9a2c0202::__anon9dfc9a2c0302::__anon9dfc9a2c0402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 171 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor::__anon9dfc9a2c0202::__anon9dfc9a2c0302::__anon9dfc9a2c0402(int32 TriangleID)
```

Лямбда AST · строки 171–185

```
170 Захват лямбды — [&]
172 Если (Colors->IsSetTriangle(TriangleID))
174   Объявляет — FIndex3i TriElems = Colors->GetTriangle(TriangleID);
175   Цикл — for (int32 j = 0; j < 3; ++j)
177     Если (Colors->GetParentVertex(TriElems[j]) == VertexID)
179       Объявляет — FLinearColor Existing = ToLinearColor(Colors->GetElement(TriElems[j]));
180       Объявляет — FLinearColor NewColor = CombineColors(Existing, Color, Flags);
181       Вызывает Colors->SetElement(TriElems[j], ToVector4<float>(NewColor))
```

<a id="sym-648498"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor::__anon9dfc9a2c0202::__anon9dfc9a2c0502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 191 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor::__anon9dfc9a2c0202::__anon9dfc9a2c0502(int32 TriangleID)
```

Лямбда AST · строки 191–202

```
190 Захват лямбды — [&]
192 Если (Colors->IsSetTriangle(TriangleID))
194   Объявляет — FIndex3i TriElems = Colors->GetTriangle(TriangleID);
195   Цикл — for (int32 j = 0; j < 3; ++j)
197     Объявляет — FLinearColor Existing = ToLinearColor(Colors->GetElement(TriElems[j]));
198     Объявляет — FLinearColor NewColor = CombineColors(Existing, Color, Flags);
199     Вызывает Colors->SetElement(TriElems[j], ToVector4<float>(NewColor))
```

<a id="sym-648499"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshPerVertexColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 211 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshPerVertexColors(UDynamicMesh * TargetMesh,FGeometryScriptColorList VertexColorList,UGeometryScriptDebug * Debug)
```

AST · строки 211–266

```
216 Если (TargetMesh == nullptr)
218   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshPerVertexColors_InvalidMesh", "SetMeshPerVertexColors: TargetMesh is Null"))
219   Возвращает TargetMesh
221 Если (VertexColorList.List.IsValid() == false || VertexColorList.List->Num() == 0)
223   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshPerVertexColors_InvalidList", "SetMeshPerVertexColors: List is empty"))
224   Возвращает TargetMesh
227 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { const TArray<FLinearColor>& VertexColors = *VertexColorList.List; if (VertexColors.Num() < EditMesh.MaxVertexID()) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshPerVertexColors_IncorrectCount", "SetMeshPerVertexColors: size of provided VertexColorList is smaller than MaxVertexID of Mesh")); } else { if (EditMesh.HasAttributes() == false) { EditMesh.EnableAttributes(); } if (EditMesh.Attributes()->HasPrimaryColors() == false) { EditMesh.Attributes()->EnablePrimaryColors(); } FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors(); Colors->ClearElements(); TArray<int32> ElemIDs; ElemIDs.SetNum(EditMesh.MaxVertexID()); for (int32 VertexID : EditMesh.VertexIndicesItr()) { //const FLinearColor& FromColor = VertexColors[VertexID]; //FColor SRGBFColor = FromColor.ToFColorSRGB(); //FLinearColor Color = SRGBFColor.ReinterpretAsLinear(); const FLinearColor& Color = VertexColors[VertexID]; ElemIDs[VertexID] = Colors->AppendElement(FVector4f(Color.R, Color.G, Color.B, Color.A)); } for (int32 TriangleID : EditMesh.TriangleIndicesItr()) { FIndex3i Triangle = EditMesh.GetTriangle(TriangleID); Colors->SetTriangle(TriangleID, FIndex3i(ElemIDs[Triangle.A], ElemIDs[Triangle.B], ElemIDs[Triangle.C]) ); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
265 Возвращает TargetMesh
```

<a id="sym-648500"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshPerVertexColors::__anon9dfc9a2c0602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 228 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshPerVertexColors::__anon9dfc9a2c0602(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 228–263

```
227 Захват лямбды — [&]
229 Объявляет — const TArray<FLinearColor>& VertexColors = *VertexColorList.List;
230 Если (VertexColors.Num() < EditMesh.MaxVertexID())
232   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshPerVertexColors_IncorrectCount", "SetMeshPerVertexColors: size of provided VertexColorList is smaller than MaxVertexID of Mesh"))
234 Иначе
236   Если (EditMesh.HasAttributes() == false)
238     Вызывает EditMesh.EnableAttributes()
240   Если (EditMesh.Attributes()->HasPrimaryColors() == false)
242     Вызывает EditMesh.Attributes()->EnablePrimaryColors()
244   Объявляет — FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors();
245   Вызывает Colors->ClearElements()
246   Объявляет — TArray<int32> ElemIDs;
247   Вызывает ElemIDs.SetNum(EditMesh.MaxVertexID())
248   Перебор — for (int32 VertexID : EditMesh.VertexIndicesItr())
253     Объявляет — const FLinearColor& Color = VertexColors[VertexID];
254     Записывает в ElemIDs[VertexID] значение Colors->AppendElement(FVector4f(Color.R, Color.G, Color.B, Color.A))
256   Перебор — for (int32 TriangleID : EditMesh.TriangleIndicesItr())
258     Объявляет — FIndex3i Triangle = EditMesh.GetTriangle(TriangleID);
259     Вызывает Colors->SetTriangle(TriangleID, FIndex3i(ElemIDs[Triangle.A], ElemIDs[Triangle.B], ElemIDs[Triangle.C]) )
```

<a id="sym-648501"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::GetMeshPerVertexColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 275 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::GetMeshPerVertexColors(UDynamicMesh * TargetMesh,FGeometryScriptColorList & ColorList,bool & bIsValidColorSet,bool & bHasVertexIDGaps,bool bBlendSplitVertexValues)
```

AST · строки 275–347

```
282 Вызывает ColorList.Reset()
283 Объявляет — TArray<FLinearColor>& Colors = *ColorList.List;
284 Записывает в bHasVertexIDGaps значение false
285 Записывает в bIsValidColorSet значение false
286 Если (TargetMesh)
288   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { Colors.Init(FLinearColor::Transparent, ReadMesh.MaxVertexID()); bHasVertexIDGaps = ! ReadMesh.IsCompactV(); if (ReadMesh.HasAttributes() && ReadMesh.Attributes()->HasPrimaryColors() ) { const FDynamicMeshColorOverlay* ColorOverlay = ReadMesh.Attributes()->PrimaryColors(); if (bBlendSplitVertexValues) { TArray<int32> ColorCounts; ColorCounts.Init(0, ReadMesh.MaxVertexID()); for (int32 tid : ReadMesh.TriangleIndicesItr()) { if (ColorOverlay->IsSetTriangle(tid)) { FIndex3i TriV = ReadMesh.GetTriangle(tid); FVector4f A, B, C; ColorOverlay->GetTriElements(tid, A, B, C); Colors[TriV.A] += ToLinearColor(A); ColorCounts[TriV.A]++; Colors[TriV.B] += ToLinearColor(B); ColorCounts[TriV.B]++; Colors[TriV.C] += ToLinearColor(C); ColorCounts[TriV.C]++; } } for (int32 k = 0; k < ColorCounts.Num(); ++k) { if (ColorCounts[k] > 1) { Colors[k] *= 1.0f / (float)ColorCounts[k]; } } } else { for (int32 tid : ReadMesh.TriangleIndicesItr()) { if (ColorOverlay->IsSetTriangle(tid)) { FIndex3i TriV = ReadMesh.GetTriangle(tid); FVector4f A, B, C; ColorOverlay->GetTriElements(tid, A, B, C); Colors[TriV.A] = ToLinearColor(A); Colors[TriV.B] = ToLinearColor(B); Colors[TriV.C] = ToLinearColor(C); } } } bIsValidColorSet = true; } })
346 Возвращает TargetMesh
```

<a id="sym-648502"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::GetMeshPerVertexColors::__anon9dfc9a2c0702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 289 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::GetMeshPerVertexColors::__anon9dfc9a2c0702(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 289–343

```
288 Захват лямбды — [&]
290 Вызывает Colors.Init(FLinearColor::Transparent, ReadMesh.MaxVertexID())
291 Записывает в bHasVertexIDGaps значение ! ReadMesh.IsCompactV()
293 Если (ReadMesh.HasAttributes() && ReadMesh.Attributes()->HasPrimaryColors() )
295   Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = ReadMesh.Attributes()->PrimaryColors();
297   Если (bBlendSplitVertexValues)
299     Объявляет — TArray<int32> ColorCounts;
300     Вызывает ColorCounts.Init(0, ReadMesh.MaxVertexID())
301     Перебор — for (int32 tid : ReadMesh.TriangleIndicesItr())
303       Если (ColorOverlay->IsSetTriangle(tid))
305         Объявляет — FIndex3i TriV = ReadMesh.GetTriangle(tid);
306         Объявляет — FVector4f A, B, C;
307         Вызывает ColorOverlay->GetTriElements(tid, A, B, C)
308         Обновляет Colors[TriV.A] операцией += с ToLinearColor(A)
309         Операция — ColorCounts[TriV.A]++
310         Обновляет Colors[TriV.B] операцией += с ToLinearColor(B)
311         Операция — ColorCounts[TriV.B]++
312         Обновляет Colors[TriV.C] операцией += с ToLinearColor(C)
313         Операция — ColorCounts[TriV.C]++
317     Цикл — for (int32 k = 0; k < ColorCounts.Num(); ++k)
319       Если (ColorCounts[k] > 1)
321         Обновляет Colors[k] операцией *= с 1.0f / (float)ColorCounts[k]
325   Иначе
327     Перебор — for (int32 tid : ReadMesh.TriangleIndicesItr())
329       Если (ColorOverlay->IsSetTriangle(tid))
331         Объявляет — FIndex3i TriV = ReadMesh.GetTriangle(tid);
332         Объявляет — FVector4f A, B, C;
333         Вызывает ColorOverlay->GetTriElements(tid, A, B, C)
334         Записывает в Colors[TriV.A] значение ToLinearColor(A)
335         Записывает в Colors[TriV.B] значение ToLinearColor(B)
336         Записывает в Colors[TriV.C] значение ToLinearColor(C)
341   Записывает в bIsValidColorSet значение true
```

<a id="sym-648503"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsSRGBToLinear

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 349 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsSRGBToLinear(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug)
```

AST · строки 349–379

```
353 Если (TargetMesh == nullptr)
355   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ConvertMeshVertexColorsSRGBToLinear_InvalidInput", "ConvertMeshVertexColorsSRGBToLinear: TargetMesh is Null"))
356   Возвращает TargetMesh
359 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (EditMesh.HasAttributes() == false || EditMesh.Attributes()->HasPrimaryColors() == false) { return; } FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors(); if (Colors->ElementCount() > 0) { for (int32 ElementID : Colors->ElementIndicesItr()) { FVector4f Existing = Colors->GetElement(ElementID); LinearColors::SRGBToLinear(Existing); Colors->SetElement(ElementID, Existing); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
378 Возвращает TargetMesh
```

<a id="sym-648504"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsSRGBToLinear::__anon9dfc9a2c0802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 360 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsSRGBToLinear::__anon9dfc9a2c0802(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 360–376

```
359 Захват лямбды — [&]
361 Если (EditMesh.HasAttributes() == false || EditMesh.Attributes()->HasPrimaryColors() == false)
363   Завершает вызов без значения
366 Объявляет — FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors();
367 Если (Colors->ElementCount() > 0)
369   Перебор — for (int32 ElementID : Colors->ElementIndicesItr())
371     Объявляет — FVector4f Existing = Colors->GetElement(ElementID);
372     Вызывает LinearColors::SRGBToLinear(Existing)
373     Вызывает Colors->SetElement(ElementID, Existing)
```

<a id="sym-648505"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsLinearToSRGB

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 381 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsLinearToSRGB(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug)
```

AST · строки 381–411

```
385 Если (TargetMesh == nullptr)
387   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ConvertMeshVertexColorsLinearToSRGB_InvalidInput", "ConvertMeshVertexColorsLinearToSRGB: TargetMesh is Null"))
388   Возвращает TargetMesh
391 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (EditMesh.HasAttributes() == false || EditMesh.Attributes()->HasPrimaryColors() == false) { return; } FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors(); if (Colors->ElementCount() > 0) { for (int32 ElementID : Colors->ElementIndicesItr()) { FVector4f Existing = Colors->GetElement(ElementID); LinearColors::LinearToSRGB(Existing); Colors->SetElement(ElementID, Existing); } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
410 Возвращает TargetMesh
```

<a id="sym-648506"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsLinearToSRGB::__anon9dfc9a2c0902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 392 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsLinearToSRGB::__anon9dfc9a2c0902(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 392–408

```
391 Захват лямбды — [&]
393 Если (EditMesh.HasAttributes() == false || EditMesh.Attributes()->HasPrimaryColors() == false)
395   Завершает вызов без значения
398 Объявляет — FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors();
399 Если (Colors->ElementCount() > 0)
401   Перебор — for (int32 ElementID : Colors->ElementIndicesItr())
403     Объявляет — FVector4f Existing = Colors->GetElement(ElementID);
404     Вызывает LinearColors::LinearToSRGB(Existing)
405     Вызывает Colors->SetElement(ElementID, Existing)
```

<a id="sym-648507"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::BlurMeshVertexColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 413 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::BlurMeshVertexColors(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,int NumIterations,double Strength,EGeometryScriptBlurColorMode BlurMode,FGeometryScriptBlurMeshVertexColorsOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 413–480

```
422 Если (TargetMesh == nullptr)
424   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("BlurMeshVertexColors_InvalidInput", "BlurMeshVertexColors: TargetMesh is Null."))
425   Возвращает TargetMesh
428 Если (NumIterations < 0)
430   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("BlurMeshVertexColors_InvalidIterationNumber", "BlurMeshVertexColors: Number of iterations must be non-negative."))
431   Возвращает TargetMesh
434 Если (Strength < 0)
436   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("BlurMeshVertexColors_InvalidStrength", "BlurMeshVertexColors: Blur strength must be non-negative."))
437   Возвращает TargetMesh
440 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (EditMesh.HasAttributes() == false || EditMesh.Attributes()->HasPrimaryColors() == false) { return; } FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors(); if (Colors->ElementCount() > 0) { FSmoothDynamicMeshAttributes BlurOp(EditMesh); BlurOp.bUseParallel = true; BlurOp.NumIterations = NumIterations; BlurOp.Strength = Strength; BlurOp.EdgeWeightMethod = static_cast<FSmoothDynamicMeshAttributes::EEdgeWeights>(BlurMode); TArray<bool> ColorsToSmooth; ColorsToSmooth.Reserve(4); ColorsToSmooth.Add(Options.Red); ColorsToSmooth.Add(Options.Green); ColorsToSmooth.Add(Options.Blue); ColorsToSmooth.Add(Options.Alpha); if (!Selection.IsEmpty()) { Selection.ProcessByVertexID(EditMesh, [&](int32 VertexID) { BlurOp.Selection.Add(VertexID); }); } if (!BlurOp.SmoothOverlay(Colors, ColorsToSmooth)) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("BlurMeshVertexColors_BlurFailed", "BlurMeshVertexColors: Failed to blur the colors.")); return; } } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
479 Возвращает TargetMesh
```

<a id="sym-648508"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::BlurMeshVertexColors::__anon9dfc9a2c0a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 441 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::BlurMeshVertexColors::__anon9dfc9a2c0a02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 441–477

```
440 Захват лямбды — [&]
442 Если (EditMesh.HasAttributes() == false || EditMesh.Attributes()->HasPrimaryColors() == false)
444   Завершает вызов без значения
447 Объявляет — FDynamicMeshColorOverlay* Colors = EditMesh.Attributes()->PrimaryColors();
448 Если (Colors->ElementCount() > 0)
450   Объявляет — FSmoothDynamicMeshAttributes BlurOp(EditMesh);
451   Записывает в BlurOp.bUseParallel значение true
452   Записывает в BlurOp.NumIterations значение NumIterations
453   Записывает в BlurOp.Strength значение Strength
454   Записывает в BlurOp.EdgeWeightMethod значение static_cast<FSmoothDynamicMeshAttributes::EEdgeWeights>(BlurMode)
456   Объявляет — TArray<bool> ColorsToSmooth;
457   Вызывает ColorsToSmooth.Reserve(4)
458   Вызывает ColorsToSmooth.Add(Options.Red)
459   Вызывает ColorsToSmooth.Add(Options.Green)
460   Вызывает ColorsToSmooth.Add(Options.Blue)
461   Вызывает ColorsToSmooth.Add(Options.Alpha)
463   Если (!Selection.IsEmpty())
465     Вызывает Selection.ProcessByVertexID(EditMesh, [&](int32 VertexID) { BlurOp.Selection.Add(VertexID); })
471   Если (!BlurOp.SmoothOverlay(Colors, ColorsToSmooth))
473     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("BlurMeshVertexColors_BlurFailed", "BlurMeshVertexColors: Failed to blur the colors."))
474     Завершает вызов без значения
```

<a id="sym-648509"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::BlurMeshVertexColors::__anon9dfc9a2c0a02::__anon9dfc9a2c0b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 466 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::BlurMeshVertexColors::__anon9dfc9a2c0a02::__anon9dfc9a2c0b02(int32 VertexID)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — [&]
467 Вызывает BlurOp.Selection.Add(VertexID)
```

<a id="sym-648510"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::TransferVertexColorsFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 482 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::TransferVertexColorsFromMesh(UDynamicMesh * SourceMesh,UDynamicMesh * TargetMesh,FGeometryScriptTransferMeshVertexColorsOptions Options,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug)
```

AST · строки 482–552

```
489 Объявляет — using namespace UE::Geometry;
491 Если (SourceMesh == nullptr)
493   Вызывает AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("TransferVertexColorsFromMesh_InvalidSourceMesh", "TransferVertexColorsFromMesh: Source Mesh is Null"))
494   Возвращает TargetMesh
496 Если (TargetMesh == nullptr)
498   Вызывает AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("TransferVertexColorsFromMesh_InvalidTargetMesh", "TransferVertexColorsFromMesh: Target Mesh is Null"))
499   Возвращает TargetMesh
502 Вызывает SourceMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { if (!ReadMesh.HasAttributes() || !ReadMesh.Attributes()->HasPrimaryColors()) { AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("TransferVertexColorsFromMesh_NoColor", "Source Mesh has no vertex color attribute")); return; } FTransferVertexColorAttribute TransferColors(&ReadMesh); TransferColors.TransferMethod = static_cast<FTransferVertexColorAttribute::ETransferMethod>(Options.TransferMethod); TransferColors.bUseParallel = true; TransferColors.bHardEdges = Options.bHardEdges; TransferColors.BiasRatio = Options.BiasRatio; TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (!Selection.IsEmpty()) { Selection.ConvertToMeshIndexArray(EditMesh, TransferColors.TargetVerticesSubset, EGeometryScriptIndexType::Vertex); } if (!EditMesh.HasAttributes()) { EditMesh.EnableAttributes(); } if (Options.TransferMethod == ETransferVertexColorMethod::Inpaint) { TransferColors.NormalThreshold = FMathd::DegToRad * Options.NormalThreshold; TransferColors.SearchRadius = Options.RadiusPercentage * EditMesh.GetBounds().DiagonalLength(); TransferColors.NumSmoothingIterations = Options.NumSmoothingIterations; TransferColors.SmoothingStrength = Options.SmoothingStrength; TransferColors.LayeredMeshSupport = Options.LayeredMeshSupport; } if (TransferColors.Validate() != EOperationValidationResult::Ok) { AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("TransferVertexColorsFromMesh_ValidationFailed", "TransferVertexColorsFromMesh: Invalid parameters were set for the transfer colors operator")); return; } if (!TransferColors.TransferColorsToMesh(EditMesh)) { AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("TransferVertexColorsFromMesh_TransferFailed", "TransferVertexColorsFromMesh: Failed to transfer the colors")); } }, EDynamicMeshChangeType::AttributeEdit, EDynamicMeshAttributeChangeFlags::Unknown, false); })
551 Возвращает TargetMesh
```

<a id="sym-648511"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::TransferVertexColorsFromMesh::__anon9dfc9a2c0c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 503 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::TransferVertexColorsFromMesh::__anon9dfc9a2c0c02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 503–549

```
502 Захват лямбды — [&]
504 Если (!ReadMesh.HasAttributes() || !ReadMesh.Attributes()->HasPrimaryColors())
506   Вызывает AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("TransferVertexColorsFromMesh_NoColor", "Source Mesh has no vertex color attribute"))
507   Завершает вызов без значения
510 Объявляет — FTransferVertexColorAttribute TransferColors(&ReadMesh);
511 Записывает в TransferColors.TransferMethod значение static_cast<FTransferVertexColorAttribute::ETransferMethod>(Options.TransferMethod)
512 Записывает в TransferColors.bUseParallel значение true
513 Записывает в TransferColors.bHardEdges значение Options.bHardEdges
514 Записывает в TransferColors.BiasRatio значение Options.BiasRatio
516 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { if (!Selection.IsEmpty()) { Selection.ConvertToMeshIndexArray(EditMesh, TransferColors.TargetVerticesSubset, EGeometryScriptIndexType::Vertex); } if (!EditMesh.HasAttributes()) { EditMesh.EnableAttributes(); } if (Options.TransferMethod == ETransferVertexColorMethod::Inpaint) { TransferColors.NormalThreshold = FMathd::DegToRad * Options.NormalThreshold; TransferColors.SearchRadius = Options.RadiusPercentage * EditMesh.GetBounds().DiagonalLength(); TransferColors.NumSmoothingIterations = Options.NumSmoothingIterations; TransferColors.SmoothingStrength = Options.SmoothingStrength; TransferColors.LayeredMeshSupport = Options.LayeredMeshSupport; } if (TransferColors.Validate() != EOperationValidationResult::Ok) { AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("TransferVertexColorsFromMesh_ValidationFailed", "TransferVertexColorsFromMesh: Invalid parameters were set for the transfer colors operator")); return; } if (!TransferColors.TransferColorsToMesh(EditMesh)) { AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("TransferVertexColorsFromMesh_TransferFailed", "TransferVertexColorsFromMesh: Failed to transfer the colors")); } }, EDynamicMeshChangeType::AttributeEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
```

<a id="sym-648512"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::TransferVertexColorsFromMesh::__anon9dfc9a2c0c02::__anon9dfc9a2c0d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVertexColorFunctions.cpp, строка 517 · function

```
UGeometryScriptLibrary_MeshVertexColorFunctions::TransferVertexColorsFromMesh::__anon9dfc9a2c0c02::__anon9dfc9a2c0d02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 517–548

```
516 Захват лямбды — [&]
518 Если (!Selection.IsEmpty())
520   Вызывает Selection.ConvertToMeshIndexArray(EditMesh, TransferColors.TargetVerticesSubset, EGeometryScriptIndexType::Vertex)
523 Если (!EditMesh.HasAttributes())
525   Вызывает EditMesh.EnableAttributes()
528 Если (Options.TransferMethod == ETransferVertexColorMethod::Inpaint)
530   Записывает в TransferColors.NormalThreshold значение FMathd::DegToRad * Options.NormalThreshold
531   Записывает в TransferColors.SearchRadius значение Options.RadiusPercentage * EditMesh.GetBounds().DiagonalLength()
532   Записывает в TransferColors.NumSmoothingIterations значение Options.NumSmoothingIterations
533   Записывает в TransferColors.SmoothingStrength значение Options.SmoothingStrength
534   Записывает в TransferColors.LayeredMeshSupport значение Options.LayeredMeshSupport
537 Если (TransferColors.Validate() != EOperationValidationResult::Ok)
539   Вызывает AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("TransferVertexColorsFromMesh_ValidationFailed", "TransferVertexColorsFromMesh: Invalid parameters were set for the transfer colors operator"))
540   Завершает вызов без значения
543 Если (!TransferColors.TransferColorsToMesh(EditMesh))
545   Вызывает AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("TransferVertexColorsFromMesh_TransferFailed", "TransferVertexColorsFromMesh: Failed to transfer the colors"))
```

<a id="sym-648513"></a>

## GetClampedGridResolution

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVoxelFunctions.cpp, строка 28 · function

```
int32 GetClampedGridResolution(int32 TargetResolution,FString ToolName,UGeometryScriptDebug * Debug)
```

AST · строки 28–38

```
30 Объявляет — int ClampResolution = FMath::Max(4, TargetResolution);
31 Если (ClampResolution > 256 && CVarGeometryScriptUnclampedGridDimensions.GetValueOnGameThread() == false)
33   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("ClampedGridResolution", "{0}: Requested GridResolution clamped to 256 to avoid significant memory/computation. Use CVar geometry.GeometryScript.AllowUnclampedGridDimensions to disable this limit."), FText::FromString(ToolName)))
35   Записывает в ClampResolution значение 256
37 Возвращает ClampResolution
```

<a id="sym-648514"></a>

## GetClampedCellSize

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVoxelFunctions.cpp, строка 40 · function

```
double GetClampedCellSize(double TargetCellSize,FAxisAlignedBox3d BoundingBox,FString ToolName,UGeometryScriptDebug * Debug)
```

AST · строки 40–51

```
42 Объявляет — double UseCellSize = FMath::Max(0.001, TargetCellSize);
43 Объявляет — int MaxGridDimEstimate = (int32)(BoundingBox.MaxDim() / UseCellSize);
44 Если (MaxGridDimEstimate > 256 && CVarGeometryScriptUnclampedGridDimensions.GetValueOnGameThread() == false)
46   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("ClampedCellSize", "{0}: Requested GridCellSize will require significant memory/computation, clamping to 256 cells. Use CVar geometry.GeometryScript.AllowUnclampedGridDimensions to disable this limit."), FText::FromString(ToolName)))
48   Записывает в UseCellSize значение (float)BoundingBox.MaxDim() / 256.0
50 Возвращает UseCellSize
```

<a id="sym-648515"></a>

## UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshSolidify

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVoxelFunctions.cpp, строка 59 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshSolidify(UDynamicMesh * TargetMesh,FGeometryScriptSolidifyOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 59–140

```
64 Если (TargetMesh == nullptr)
66   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyMeshSolidify_InvalidInput", "ApplyMeshSolidify: TargetMesh is Null"))
67   Возвращает TargetMesh
70 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FDynamicMesh3& UseSourceMesh = EditMesh; const bool bUseCustomBounds = (bool)Options.CustomBounds.IsValid; FAxisAlignedBox3d UseBounds = bUseCustomBounds ? FAxisAlignedBox3d(Options.CustomBounds) : EditMesh.GetBounds(true); if (bUseCustomBounds && UseBounds.Diagonal().GetMin() <= 0) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyMeshSolidify_EmptyCustomBounds", "ApplyMeshSolidify: Empty custom bounds")); EditMesh.Clear(); return; } FDynamicMesh3 ThickenedMesh; if (Options.bThickenShells) { // thickness should be at least a cell wide so we don't end up deleting a bunch of the input surface double CellSize = (Options.GridParameters.SizeMethod == EGeometryScriptGridSizingMethod::GridResolution) ? (UseBounds.MaxDim() / Options.GridParameters.GridResolution) : Options.GridParameters.GridCellSize; double SafeThickness = FMathd::Max(CellSize * 2, Options.ShellThickness); ThickenedMesh.Copy(UseSourceMesh, false, false, false, false); FMeshNormals::QuickComputeVertexNormals(ThickenedMesh); FExtrudeMesh Extrude(&ThickenedMesh); Extrude.bSkipClosedComponents = true; Extrude.DefaultExtrudeDistance = -SafeThickness; Extrude.IsPositiveOffset = false; Extrude.Apply(); UseSourceMesh = ThickenedMesh; } FDynamicMeshAABBTree3 Spatial(&UseSourceMesh); TFastWindingTree<FDynamicMesh3> FastWinding(&Spatial); TImplicitSolidify<FDynamicMesh3> Solidify(&UseSourceMesh, &Spatial, &FastWinding); Solidify.bUseCustomBounds = bUseCustomBounds; Solidify.CustomBounds = UseBounds; if (Options.GridParameters.SizeMethod == EGeometryScriptGridSizingMethod::GridResolution) { int ClampResolution = GetClampedGridResolution(Options.GridParameters.GridResolution, TEXT("ApplyMeshSolidify"), Debug); Solidify.SetCellSizeAndExtendBounds(UseBounds, Options.ExtendBounds, ClampResolution); } else { double UseCellSize = GetClampedCellSize(Options.GridParameters.GridCellSize, UseBounds, TEXT("ApplyMeshSolidify"), Debug); Solidify.ExtendBounds = Options.ExtendBounds; Solidify.MeshCellSize = UseCellSize; } Solidify.WindingThreshold = Options.WindingThreshold; Solidify.SurfaceSearchSteps = Options.SurfaceSearchSteps; Solidify.bSolidAtBoundaries = Options.bSolidAtBoundaries; Solidify.ExtendBounds = Options.ExtendBounds; EditMesh.Copy(&Solidify.Generate()); if (EditMesh.TriangleCount() == 0) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyMeshSolidify_EmptyMesh", "ApplyMeshSolidify: Solidify operation output an empty mesh")); } else { EditMesh.EnableAttributes(); FMeshNormals::InitializeOverlayToPerVertexNormals(EditMesh.Attributes()->PrimaryNormals(), false); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
139 Возвращает TargetMesh
```

<a id="sym-648516"></a>

## UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshSolidify::__anon006a737d0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVoxelFunctions.cpp, строка 71 · function

```
UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshSolidify::__anon006a737d0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 71–137

```
70 Захват лямбды — [&]
72 Объявляет — FDynamicMesh3& UseSourceMesh = EditMesh;
74 Объявляет — const bool bUseCustomBounds = (bool)Options.CustomBounds.IsValid;
75 Объявляет — FAxisAlignedBox3d UseBounds = bUseCustomBounds ? FAxisAlignedBox3d(Options.CustomBounds) : EditMesh.GetBounds(true);
78 Если (bUseCustomBounds && UseBounds.Diagonal().GetMin() <= 0)
80   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyMeshSolidify_EmptyCustomBounds", "ApplyMeshSolidify: Empty custom bounds"))
81   Вызывает EditMesh.Clear()
82   Завершает вызов без значения
85 Объявляет — FDynamicMesh3 ThickenedMesh;
86 Если (Options.bThickenShells)
89   Объявляет — double CellSize = (Options.GridParameters.SizeMethod == EGeometryScriptGridSizingMethod::GridResolution) ? (UseBounds.MaxDim() / Options.GridParameters.GridResolution) : Options.GridParameters.GridCellSize;
91   Объявляет — double SafeThickness = FMathd::Max(CellSize * 2, Options.ShellThickness);
92   Вызывает ThickenedMesh.Copy(UseSourceMesh, false, false, false, false)
93   Вызывает FMeshNormals::QuickComputeVertexNormals(ThickenedMesh)
94   Объявляет — FExtrudeMesh Extrude(&ThickenedMesh);
95   Записывает в Extrude.bSkipClosedComponents значение true
96   Записывает в Extrude.DefaultExtrudeDistance значение -SafeThickness
97   Записывает в Extrude.IsPositiveOffset значение false
98   Вызывает Extrude.Apply()
99   Записывает в UseSourceMesh значение ThickenedMesh
102 Объявляет — FDynamicMeshAABBTree3 Spatial(&UseSourceMesh);
103 Объявляет — TFastWindingTree<FDynamicMesh3> FastWinding(&Spatial);
105 Объявляет — TImplicitSolidify<FDynamicMesh3> Solidify(&UseSourceMesh, &Spatial, &FastWinding);
106 Записывает в Solidify.bUseCustomBounds значение bUseCustomBounds
107 Записывает в Solidify.CustomBounds значение UseBounds
109 Если (Options.GridParameters.SizeMethod == EGeometryScriptGridSizingMethod::GridResolution)
111   Объявляет — int ClampResolution = GetClampedGridResolution(Options.GridParameters.GridResolution, TEXT("ApplyMeshSolidify"), Debug);
112   Вызывает Solidify.SetCellSizeAndExtendBounds(UseBounds, Options.ExtendBounds, ClampResolution)
114 Иначе
116   Объявляет — double UseCellSize = GetClampedCellSize(Options.GridParameters.GridCellSize, UseBounds, TEXT("ApplyMeshSolidify"), Debug);
117   Записывает в Solidify.ExtendBounds значение Options.ExtendBounds
118   Записывает в Solidify.MeshCellSize значение UseCellSize
121 Записывает в Solidify.WindingThreshold значение Options.WindingThreshold
122 Записывает в Solidify.SurfaceSearchSteps значение Options.SurfaceSearchSteps
123 Записывает в Solidify.bSolidAtBoundaries значение Options.bSolidAtBoundaries
124 Записывает в Solidify.ExtendBounds значение Options.ExtendBounds
125 Вызывает EditMesh.Copy(&Solidify.Generate())
127 Если (EditMesh.TriangleCount() == 0)
129   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyMeshSolidify_EmptyMesh", "ApplyMeshSolidify: Solidify operation output an empty mesh"))
131 Иначе
133   Вызывает EditMesh.EnableAttributes()
134   Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(EditMesh.Attributes()->PrimaryNormals(), false)
```

<a id="sym-648517"></a>

## UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshMorphology

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVoxelFunctions.cpp, строка 148 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshMorphology(UDynamicMesh * TargetMesh,FGeometryScriptMorphologyOptions Options,UGeometryScriptDebug * Debug)
```

AST · строки 148–228

```
153 Если (TargetMesh == nullptr)
155   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyMeshMorphology_InvalidInput", "ApplyMeshMorphology: TargetMesh is Null"))
156   Возвращает TargetMesh
159 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FDynamicMeshAABBTree3 Spatial(&EditMesh); TImplicitMorphology<FDynamicMesh3> Morphology; Morphology.Source = &EditMesh; Morphology.SourceSpatial = &Spatial; const bool bUseCustomBounds = (bool)Options.CustomBounds.IsValid; FAxisAlignedBox3d UseBounds = bUseCustomBounds ? FAxisAlignedBox3d(Options.CustomBounds) : Spatial.GetBoundingBox(); if (bUseCustomBounds && UseBounds.Diagonal().GetMin() <= 0) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyMeshMorphology_EmptyCustomBounds", "ApplyMeshMorphology: Empty custom bounds")); EditMesh.Clear(); return; } Morphology.MorphologyOp = static_cast<TImplicitMorphology<FDynamicMesh3>::EMorphologyOp>(Options.Operation); Morphology.bUseCustomBounds = bUseCustomBounds; Morphology.CustomBounds = UseBounds; Morphology.Distance = Options.Distance; if (Morphology.Distance == 0) { // TImplicitMorphology does not like Distance=0, but in this function we want to fallback to basically just computing SDF Morphology.MorphologyOp = TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Dilate; Morphology.Distance = 0.00001; } FGeometryScript3DGridParameters SDFGridParameters = Options.SDFGridParameters; if (SDFGridParameters.SizeMethod == EGeometryScriptGridSizingMethod::GridResolution) { int ClampResolution = GetClampedGridResolution(SDFGridParameters.GridResolution, TEXT("ApplyMeshMorphology"), Debug); Morphology.SetGridCellSize(UseBounds, Options.Distance, ClampResolution); } else { double UseCellSize = GetClampedCellSize(SDFGridParameters.GridCellSize, UseBounds, TEXT("ApplyMeshMorphology"), Debug); Morphology.GridCellSize = UseCellSize; } FGeometryScript3DGridParameters MeshGridParameters = Options.bUseSeparateMeshGrid ? Options.MeshGridParameters : SDFGridParameters; if (MeshGridParameters.SizeMethod == EGeometryScriptGridSizingMethod::GridResolution) { int ClampResolution = GetClampedGridResolution(MeshGridParameters.GridResolution, TEXT("ApplyMeshMorphology"), Debug); Morphology.SetMeshCellSize(UseBounds, Options.Distance, ClampResolution); } else { double UseCellSize = GetClampedCellSize(MeshGridParameters.GridCellSize, UseBounds, TEXT("ApplyMeshMorphology"), Debug); Morphology.MeshCellSize = UseCellSize; } EditMesh.Copy(&Morphology.Generate()); if (EditMesh.TriangleCount() == 0) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyMeshMorphology_EmptyMesh", "ApplyMeshMorphology: Morphology operation output an empty mesh")); } else { EditMesh.EnableAttributes(); FMeshNormals::InitializeOverlayToPerVertexNormals(EditMesh.Attributes()->PrimaryNormals(), false); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
227 Возвращает TargetMesh
```

<a id="sym-648518"></a>

## UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshMorphology::__anon006a737d0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshVoxelFunctions.cpp, строка 160 · function

```
UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshMorphology::__anon006a737d0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 160–225

```
159 Захват лямбды — [&]
161 Объявляет — FDynamicMeshAABBTree3 Spatial(&EditMesh);
162 Объявляет — TImplicitMorphology<FDynamicMesh3> Morphology;
163 Записывает в Morphology.Source значение &EditMesh
164 Записывает в Morphology.SourceSpatial значение &Spatial
166 Объявляет — const bool bUseCustomBounds = (bool)Options.CustomBounds.IsValid;
167 Объявляет — FAxisAlignedBox3d UseBounds = bUseCustomBounds ? FAxisAlignedBox3d(Options.CustomBounds) : Spatial.GetBoundingBox();
170 Если (bUseCustomBounds && UseBounds.Diagonal().GetMin() <= 0)
172   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyMeshMorphology_EmptyCustomBounds", "ApplyMeshMorphology: Empty custom bounds"))
173   Вызывает EditMesh.Clear()
174   Завершает вызов без значения
177 Записывает в Morphology.MorphologyOp значение static_cast<TImplicitMorphology<FDynamicMesh3>::EMorphologyOp>(Options.Operation)
178 Записывает в Morphology.bUseCustomBounds значение bUseCustomBounds
179 Записывает в Morphology.CustomBounds значение UseBounds
180 Записывает в Morphology.Distance значение Options.Distance
181 Если (Morphology.Distance == 0)
184   Записывает в Morphology.MorphologyOp значение TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Dilate
185   Записывает в Morphology.Distance значение 0.00001
188 Объявляет — FGeometryScript3DGridParameters SDFGridParameters = Options.SDFGridParameters;
189 Если (SDFGridParameters.SizeMethod == EGeometryScriptGridSizingMethod::GridResolution)
191   Объявляет — int ClampResolution = GetClampedGridResolution(SDFGridParameters.GridResolution, TEXT("ApplyMeshMorphology"), Debug);
192   Вызывает Morphology.SetGridCellSize(UseBounds, Options.Distance, ClampResolution)
194 Иначе
196   Объявляет — double UseCellSize = GetClampedCellSize(SDFGridParameters.GridCellSize, UseBounds, TEXT("ApplyMeshMorphology"), Debug);
197   Записывает в Morphology.GridCellSize значение UseCellSize
201 Объявляет — FGeometryScript3DGridParameters MeshGridParameters = Options.bUseSeparateMeshGrid ? Options.MeshGridParameters : SDFGridParameters;
202 Если (MeshGridParameters.SizeMethod == EGeometryScriptGridSizingMethod::GridResolution)
204   Объявляет — int ClampResolution = GetClampedGridResolution(MeshGridParameters.GridResolution, TEXT("ApplyMeshMorphology"), Debug);
205   Вызывает Morphology.SetMeshCellSize(UseBounds, Options.Distance, ClampResolution)
207 Иначе
209   Объявляет — double UseCellSize = GetClampedCellSize(MeshGridParameters.GridCellSize, UseBounds, TEXT("ApplyMeshMorphology"), Debug);
210   Записывает в Morphology.MeshCellSize значение UseCellSize
213 Вызывает EditMesh.Copy(&Morphology.Generate())
215 Если (EditMesh.TriangleCount() == 0)
217   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyMeshMorphology_EmptyMesh", "ApplyMeshMorphology: Morphology operation output an empty mesh"))
219 Иначе
221   Вызывает EditMesh.EnableAttributes()
222   Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(EditMesh.Attributes()->PrimaryNormals(), false)
```

<a id="sym-648519"></a>

## UE::MeshWeightMapFunctionLocals::FindWeightMapLayerIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 18 · function

```
int32 UE::MeshWeightMapFunctionLocals::FindWeightMapLayerIndex(const FDynamicMesh3 & Mesh,const FName & Name)
```

AST · строки 18–31

```
20 Если (Mesh.HasAttributes())
22   Цикл — for (int32 LayerIndex = 0; LayerIndex < Mesh.Attributes()->NumWeightLayers(); ++LayerIndex)
24     Если (Mesh.Attributes()->GetWeightLayer(LayerIndex)->GetName() == Name)
26       Возвращает LayerIndex
30 Возвращает INDEX_NONE
```

<a id="sym-648520"></a>

## UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 33 · function

```
const FDynamicMeshWeightAttribute * UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle(const FDynamicMesh3 & Mesh,const FGeometryScriptWeightMapHandle & WeightMapHandle)
```

AST · строки 33–40

```
35 Если (WeightMapHandle.IsValid() && Mesh.HasAttributes() && WeightMapHandle.WeightMapAttributeLayerIndex < Mesh.Attributes()->NumWeightLayers())
37   Возвращает Mesh.Attributes()->GetWeightLayer(WeightMapHandle.WeightMapAttributeLayerIndex)
39 Возвращает nullptr
```

<a id="sym-648521"></a>

## UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 41 · function

```
FDynamicMeshWeightAttribute * UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle(FDynamicMesh3 & Mesh,const FGeometryScriptWeightMapHandle & WeightMapHandle)
```

AST · строки 41–48

```
43 Если (WeightMapHandle.IsValid() && Mesh.HasAttributes() && WeightMapHandle.WeightMapAttributeLayerIndex < Mesh.Attributes()->NumWeightLayers())
45   Возвращает Mesh.Attributes()->GetWeightLayer(WeightMapHandle.WeightMapAttributeLayerIndex)
47 Возвращает nullptr
```

<a id="sym-648522"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::FindOrAddMeshWeightMap

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 52 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::FindOrAddMeshWeightMap(UDynamicMesh * TargetMesh,FName Name,FGeometryScriptWeightMapHandle & WeightMapHandle,UGeometryScriptDebug * Debug)
```

AST · строки 52–84

```
56 Объявляет — using namespace UE::Geometry;
59 Записывает в WeightMapHandle значение FGeometryScriptWeightMapHandle()
61 Если (!TargetMesh)
63   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("FindOrAddWeightMap_NullMesh", "FindOrAddWeightMap: TargetMesh is Null"))
64   Возвращает TargetMesh
67 Вызывает TargetMesh->ProcessMesh([&Name, &WeightMapHandle](const FDynamicMesh3& Mesh) { WeightMapHandle.WeightMapAttributeLayerIndex = UE::MeshWeightMapFunctionLocals::FindWeightMapLayerIndex(Mesh, Name); })
72 Если (WeightMapHandle.WeightMapAttributeLayerIndex == INDEX_NONE)
74   Вызывает TargetMesh->EditMesh([&Name, &WeightMapHandle](FDynamicMesh3& Mesh) { Mesh.EnableAttributes(); WeightMapHandle.WeightMapAttributeLayerIndex = Mesh.Attributes()->NumWeightLayers(); Mesh.Attributes()->SetNumWeightLayers(WeightMapHandle.WeightMapAttributeLayerIndex + 1); Mesh.Attributes()->GetWeightLayer(WeightMapHandle.WeightMapAttributeLayerIndex)->SetName(Name); })
83 Возвращает TargetMesh
```

<a id="sym-648523"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::FindOrAddMeshWeightMap::__anon5285fc950102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 68 · function

```
UGeometryScriptLibrary_MeshWeightMapFunctions::FindOrAddMeshWeightMap::__anon5285fc950102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [&Name, &WeightMapHandle]
69 Записывает в WeightMapHandle.WeightMapAttributeLayerIndex значение UE::MeshWeightMapFunctionLocals::FindWeightMapLayerIndex(Mesh, Name)
```

<a id="sym-648524"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::FindOrAddMeshWeightMap::__anon5285fc950202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 75 · function

```
UGeometryScriptLibrary_MeshWeightMapFunctions::FindOrAddMeshWeightMap::__anon5285fc950202(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 75–80

```
74 Захват лямбды — [&Name, &WeightMapHandle]
76 Вызывает Mesh.EnableAttributes()
77 Записывает в WeightMapHandle.WeightMapAttributeLayerIndex значение Mesh.Attributes()->NumWeightLayers()
78 Вызывает Mesh.Attributes()->SetNumWeightLayers(WeightMapHandle.WeightMapAttributeLayerIndex + 1)
79 Вызывает Mesh.Attributes()->GetWeightLayer(WeightMapHandle.WeightMapAttributeLayerIndex)->SetName(Name)
```

<a id="sym-648525"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::RemoveMeshWeightMap

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 86 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::RemoveMeshWeightMap(UDynamicMesh * TargetMesh,FGeometryScriptWeightMapHandle Handle,UGeometryScriptDebug * Debug)
```

AST · строки 86–107

```
90 Объявляет — using namespace UE::Geometry;
92 Если (!TargetMesh)
94   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("RemoveMeshWeightMap_NullMesh", "RemoveMeshWeightMap: TargetMesh is Null"))
95   Возвращает TargetMesh
98 Вызывает TargetMesh->EditMesh([&Handle](FDynamicMesh3& Mesh) { if (Mesh.HasAttributes() && Handle.IsValid() && Handle.WeightMapAttributeLayerIndex < Mesh.Attributes()->NumWeightLayers()) { Mesh.Attributes()->RemoveWeightLayer(Handle.WeightMapAttributeLayerIndex); } })
106 Возвращает TargetMesh
```

<a id="sym-648526"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::RemoveMeshWeightMap::__anon5285fc950302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 99 · function

```
UGeometryScriptLibrary_MeshWeightMapFunctions::RemoveMeshWeightMap::__anon5285fc950302(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 99–104

```
98 Захват лямбды — [&Handle]
100 Если (Mesh.HasAttributes() && Handle.IsValid() && Handle.WeightMapAttributeLayerIndex < Mesh.Attributes()->NumWeightLayers())
102   Вызывает Mesh.Attributes()->RemoveWeightLayer(Handle.WeightMapAttributeLayerIndex)
```

<a id="sym-648527"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::GetMeshWeightMapValues

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 109 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::GetMeshWeightMapValues(UDynamicMesh * TargetMesh,FGeometryScriptScalarList & WeightValues,FGeometryScriptWeightMapHandle Handle,bool bSkipGaps,bool & bHasVertexIDGaps,UGeometryScriptDebug * Debug)
```

AST · строки 109–158

```
112 Объявляет — using namespace UE::Geometry;
114 Вызывает WeightValues.Reset()
115 Объявляет — TArray<double>& Weights = *WeightValues.List;
116 Записывает в bHasVertexIDGaps значение false
117 Если (!TargetMesh)
119   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("GetMeshWeightMapValues_NullMesh", "GetMeshWeightMapValues: TargetMesh is Null"))
120   Возвращает TargetMesh
122 Вызывает TargetMesh->ProcessMesh([&Weights, &Handle, bSkipGaps, &bHasVertexIDGaps, Debug](const FDynamicMesh3& Mesh) { const FDynamicMeshWeightAttribute* WeightAttrib = UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle(Mesh, Handle); if (!WeightAttrib) { Weights.SetNumZeroed(bSkipGaps ? Mesh.VertexCount() : Mesh.MaxVertexID()); UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("GetMeshWeightMapValues_WeightsNotFound", "GetMeshWeightMapValues: Weight Layer not found")); return; } if (bSkipGaps) { Weights.Reserve(Mesh.VertexCount()); for (int32 VID : Mesh.VertexIndicesItr()) { float Wt; WeightAttrib->GetValue(VID, &Wt); Weights.Add((double)Wt); } bHasVertexIDGaps = false; } else { Weights.SetNumZeroed(Mesh.MaxVertexID()); for (int32 VID = 0; VID < Mesh.MaxVertexID(); ++VID) { if (Mesh.IsVertex(VID)) { float Wt; WeightAttrib->GetValue(VID, &Wt); Weights[VID] = (double)Wt; } } bHasVertexIDGaps = !Mesh.IsCompactV(); } })
157 Возвращает TargetMesh
```

<a id="sym-648528"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::GetMeshWeightMapValues::__anon5285fc950402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 123 · function

```
UGeometryScriptLibrary_MeshWeightMapFunctions::GetMeshWeightMapValues::__anon5285fc950402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 123–156

```
122 Захват лямбды — [&Weights, &Handle, bSkipGaps, &bHasVertexIDGaps, Debug]
124 Объявляет — const FDynamicMeshWeightAttribute* WeightAttrib = UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle(Mesh, Handle);
125 Если (!WeightAttrib)
127   Вызывает Weights.SetNumZeroed(bSkipGaps ? Mesh.VertexCount() : Mesh.MaxVertexID())
128   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("GetMeshWeightMapValues_WeightsNotFound", "GetMeshWeightMapValues: Weight Layer not found"))
129   Завершает вызов без значения
131 Если (bSkipGaps)
133   Вызывает Weights.Reserve(Mesh.VertexCount())
134   Перебор — for (int32 VID : Mesh.VertexIndicesItr())
136     Объявляет — float Wt;
137     Вызывает WeightAttrib->GetValue(VID, &Wt)
138     Вызывает Weights.Add((double)Wt)
140   Записывает в bHasVertexIDGaps значение false
142 Иначе
144   Вызывает Weights.SetNumZeroed(Mesh.MaxVertexID())
145   Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); ++VID)
147     Если (Mesh.IsVertex(VID))
149       Объявляет — float Wt;
150       Вызывает WeightAttrib->GetValue(VID, &Wt)
151       Записывает в Weights[VID] значение (double)Wt
154   Записывает в bHasVertexIDGaps значение !Mesh.IsCompactV()
```

<a id="sym-648529"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshWeightMapValues

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 160 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshWeightMapValues(UDynamicMesh * TargetMesh,FGeometryScriptScalarList WeightValues,FGeometryScriptWeightMapHandle Handle,bool bSkipGaps,UGeometryScriptDebug * Debug)
```

AST · строки 160–210

```
163 Объявляет — using namespace UE::Geometry;
165 Если (!TargetMesh)
167   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshWeightMapValues_NullMesh", "SetMeshWeightMapValues: TargetMesh is Null"))
168   Возвращает TargetMesh
170 Если (!WeightValues.List)
172   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshWeightMapValues_NullWeights", "SetMeshWeightMapValues: Weight List is not set"))
173   Возвращает TargetMesh
175 Объявляет — const TArray<double>& Weights = *WeightValues.List;
177 Вызывает TargetMesh->EditMesh([&Weights, &Handle, bSkipGaps, Debug](FDynamicMesh3& Mesh) { FDynamicMeshWeightAttribute* WeightAttrib = UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle(Mesh, Handle); if (!WeightAttrib) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshWeightMapValues_WeightsNotFound", "SetMeshWeightMapValues: Weight Layer not found")); return; } if (Weights.Num() != (bSkipGaps ? Mesh.VertexCount() : Mesh.MaxVertexID())) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshWeightMapValues_IncorrectWeightNum", "SetMeshWeightMapValues: Weight List size mismatched with Target Mesh")); return; } if (bSkipGaps) { int32 CopyIdx = 0; for (int32 VID : Mesh.VertexIndicesItr()) { WeightAttrib->SetScalarValue(VID, (float)Weights[CopyIdx++]); } } else { for (int32 VID = 0; VID < Mesh.MaxVertexID(); ++VID) { if (Mesh.IsVertex(VID)) { WeightAttrib->SetScalarValue(VID, (float)Weights[VID]); } } } })
209 Возвращает TargetMesh
```

<a id="sym-648530"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshWeightMapValues::__anon5285fc950502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 178 · function

```
UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshWeightMapValues::__anon5285fc950502(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 178–208

```
177 Захват лямбды — [&Weights, &Handle, bSkipGaps, Debug]
179 Объявляет — FDynamicMeshWeightAttribute* WeightAttrib = UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle(Mesh, Handle);
180 Если (!WeightAttrib)
182   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshWeightMapValues_WeightsNotFound", "SetMeshWeightMapValues: Weight Layer not found"))
183   Завершает вызов без значения
185 Если (Weights.Num() != (bSkipGaps ? Mesh.VertexCount() : Mesh.MaxVertexID()))
187   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshWeightMapValues_IncorrectWeightNum", "SetMeshWeightMapValues: Weight List size mismatched with Target Mesh"))
188   Завершает вызов без значения
190 Если (bSkipGaps)
192   Объявляет — int32 CopyIdx = 0;
193   Перебор — for (int32 VID : Mesh.VertexIndicesItr())
195     Вызывает WeightAttrib->SetScalarValue(VID, (float)Weights[CopyIdx++])
198 Иначе
200   Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); ++VID)
202     Если (Mesh.IsVertex(VID))
204       Вызывает WeightAttrib->SetScalarValue(VID, (float)Weights[VID])
```

<a id="sym-648531"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshConstantWeightMapValue

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 212 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshConstantWeightMapValue(UDynamicMesh * TargetMesh,FGeometryScriptWeightMapHandle Handle,float ConstantWeight,UGeometryScriptDebug * Debug)
```

AST · строки 212–240

```
218 Объявляет — using namespace UE::Geometry;
220 Если (!TargetMesh)
222   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshConstantWeightMapValue_NullMesh", "SetMeshConstantWeightMapValue: TargetMesh is Null"))
223   Возвращает TargetMesh
226 Вызывает TargetMesh->EditMesh([&Handle, ConstantWeight, Debug](FDynamicMesh3& Mesh) { FDynamicMeshWeightAttribute* WeightAttrib = UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle(Mesh, Handle); if (!WeightAttrib) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshConstantWeightMapValue_WeightsNotFound", "SetMeshConstantWeightMapValue: Weight Layer not found")); return; } for (int32 VID : Mesh.VertexIndicesItr()) { WeightAttrib->SetScalarValue(VID, ConstantWeight); } })
239 Возвращает TargetMesh
```

<a id="sym-648532"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshConstantWeightMapValue::__anon5285fc950602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 227 · function

```
UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshConstantWeightMapValue::__anon5285fc950602(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 227–238

```
226 Захват лямбды — [&Handle, ConstantWeight, Debug]
228 Объявляет — FDynamicMeshWeightAttribute* WeightAttrib = UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle(Mesh, Handle);
229 Если (!WeightAttrib)
231   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshConstantWeightMapValue_WeightsNotFound", "SetMeshConstantWeightMapValue: Weight Layer not found"))
232   Завершает вызов без значения
234 Перебор — for (int32 VID : Mesh.VertexIndicesItr())
236   Вызывает WeightAttrib->SetScalarValue(VID, ConstantWeight)
```

<a id="sym-648533"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshSelectionWeightMapValue

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 242 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshSelectionWeightMapValue(UDynamicMesh * TargetMesh,FGeometryScriptWeightMapHandle Handle,FGeometryScriptMeshSelection Selection,float ConstantWeight,UGeometryScriptDebug * Debug)
```

AST · строки 242–271

```
249 Объявляет — using namespace UE::Geometry;
251 Если (!TargetMesh)
253   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshSelectionWeightMapValue_NullMesh", "SetMeshSelectionWeightMapValue: TargetMesh is Null"))
254   Возвращает TargetMesh
257 Вызывает TargetMesh->EditMesh([&Handle, &Selection, ConstantWeight, Debug](FDynamicMesh3& Mesh) { FDynamicMeshWeightAttribute* WeightAttrib = UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle(Mesh, Handle); if (!WeightAttrib) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshSelectionWeightMapValue_WeightsNotFound", "SetMeshSelectionWeightMapValue: Weight Layer not found")); return; } Selection.ProcessByVertexID(Mesh, [&WeightAttrib, ConstantWeight](int32 VID) { WeightAttrib->SetScalarValue(VID, ConstantWeight); }); })
270 Возвращает TargetMesh
```

<a id="sym-648534"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshSelectionWeightMapValue::__anon5285fc950702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 258 · function

```
UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshSelectionWeightMapValue::__anon5285fc950702(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 258–269

```
257 Захват лямбды — [&Handle, &Selection, ConstantWeight, Debug]
259 Объявляет — FDynamicMeshWeightAttribute* WeightAttrib = UE::MeshWeightMapFunctionLocals::GetWeightsFromHandle(Mesh, Handle);
260 Если (!WeightAttrib)
262   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetMeshSelectionWeightMapValue_WeightsNotFound", "SetMeshSelectionWeightMapValue: Weight Layer not found"))
263   Завершает вызов без значения
265 Вызывает Selection.ProcessByVertexID(Mesh, [&WeightAttrib, ConstantWeight](int32 VID) { WeightAttrib->SetScalarValue(VID, ConstantWeight); })
```

<a id="sym-648535"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshSelectionWeightMapValue::__anon5285fc950702::__anon5285fc950802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/MeshWeightMapFunctions.cpp, строка 266 · function

```
UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshSelectionWeightMapValue::__anon5285fc950702::__anon5285fc950802(int32 VID)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [&WeightAttrib, ConstantWeight]
267 Вызывает WeightAttrib->SetScalarValue(VID, ConstantWeight)
```

<a id="sym-648536"></a>

## UE::Private::PointSetFunctionLocals::GetClustering

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 16 · function

```
FClusterKMeans UE::Private::PointSetFunctionLocals::GetClustering(const TArray<FVector> & Points,const FGeometryScriptPointClusteringOptions & Options)
```

AST · строки 16–33

```
18 Объявляет — FClusterKMeans Clustering;
19 Записывает в Clustering.RandomSeed значение Options.RandomSeed
20 Записывает в Clustering.MaxIterations значение Options.MaxIterations
21 Объявляет — const TArray<FVector>* UseInitialCenters = &Options.InitialClusterCenters;
22 Объявляет — TArray<FVector> LocalInitialCenters;
23 Если (Options.InitialClusterCenters.IsEmpty())
25   Записывает в UseInitialCenters значение &LocalInitialCenters
26   Если (Options.InitializeMethod == EGeometryScriptInitKMeansMethod::UniformSpacing)
28     Вызывает Clustering.GetUniformSpacedInitialCenters<FVector>(Points, Options.TargetNumClusters, LocalInitialCenters)
31 Вызывает Clustering.ComputeClusters<FVector>(Points, Options.TargetNumClusters, *UseInitialCenters)
32 Возвращает Clustering
```

<a id="sym-648537"></a>

## UE::Private::PointSetFunctionLocals::FlattenedAxesMap

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 36 · function

```
FIndex2i UE::Private::PointSetFunctionLocals::FlattenedAxesMap(EGeometryScriptAxis DropAxis)
```

AST · строки 36–41

```
38 Возвращает FIndex2i( int32(DropAxis == EGeometryScriptAxis::X), 1 + int32(DropAxis != EGeometryScriptAxis::Z))
```

<a id="sym-648538"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::KMeansClusterToIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 44 · function

```
void UGeometryScriptLibrary_PointSetSamplingFunctions::KMeansClusterToIDs(const TArray<FVector> & Points,const FGeometryScriptPointClusteringOptions & Options,TArray<int32> & PointClusterIndices)
```

AST · строки 44–51

```
49 Объявляет — FClusterKMeans Clustering = UE::Private::PointSetFunctionLocals::GetClustering(Points, Options);
50 Записывает в PointClusterIndices значение MoveTemp(Clustering.ClusterIDs)
```

<a id="sym-648539"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::KMeansClusterToArrays

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 53 · function

```
void UGeometryScriptLibrary_PointSetSamplingFunctions::KMeansClusterToArrays(const TArray<FVector> & Points,const FGeometryScriptPointClusteringOptions & Options,TArray<FGeometryScriptIndexList> & ClusterIDToLists)
```

AST · строки 53–74

```
58 Объявляет — FClusterKMeans Clustering = UE::Private::PointSetFunctionLocals::GetClustering(Points, Options);
59 Вызывает ClusterIDToLists.SetNum(Clustering.ClusterSizes.Num())
60 Цикл — for (int32 ClusterIdx = 0; ClusterIdx < ClusterIDToLists.Num(); ++ClusterIdx)
62   Вызывает ClusterIDToLists[ClusterIdx].Reset(EGeometryScriptIndexType::Any)
63   Вызывает ClusterIDToLists[ClusterIdx].List->Reserve(Clustering.ClusterSizes[ClusterIdx])
65 Если (ClusterIDToLists.IsEmpty())
67   Завершает вызов без значения
70 Цикл — for (int32 PointIdx = 0; PointIdx < Clustering.ClusterIDs.Num(); ++PointIdx)
72   Вызывает ClusterIDToLists[Clustering.ClusterIDs[PointIdx]].List->Add(PointIdx)
```

<a id="sym-648540"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::TransformsToPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 76 · function

```
void UGeometryScriptLibrary_PointSetSamplingFunctions::TransformsToPoints(const TArray<FTransform> & Transforms,TArray<FVector> & Points)
```

AST · строки 76–86

```
81 Вызывает Points.SetNum(Transforms.Num())
82 Цикл — for (int32 Idx = 0; Idx < Transforms.Num(); ++Idx)
84   Записывает в Points[Idx] значение Transforms[Idx].GetLocation()
```

<a id="sym-648541"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::DownsamplePoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 88 · function

```
void UGeometryScriptLibrary_PointSetSamplingFunctions::DownsamplePoints(const TArray<FVector> & Points,const FGeometryScriptPointPriorityOptions & Options,FGeometryScriptIndexList & DownsampledIndices,int32 KeepNumPoints,UGeometryScriptDebug * Debug)
```

AST · строки 88–127

```
95 Вызывает DownsampledIndices.Reset(EGeometryScriptIndexType::Any)
96 Объявляет — int32 NumWeights = Options.OptionalPriorityWeights.Num();
97 Объявляет — bool bHasImportanceWeights = NumWeights >= Points.Num();
98 Если (NumWeights > 0 && NumWeights < Points.Num())
100   Вызывает UE::Geometry::AppendWarning(Debug, EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("DownsamplePointsMissingWeights", "DownsamplePoints: Found {0} points but only {1} PriorityWeights"), Points.Num(), NumWeights))
103 Записывает в KeepNumPoints значение FMath::Min(Points.Num(), KeepNumPoints)
104 Если (Options.bUniformSpacing || bHasImportanceWeights)
106   Объявляет — FPriorityOrderPoints Order;
107   Если (Options.bUniformSpacing)
109     Вызывает Order.ComputeUniformSpaced(Points, bHasImportanceWeights ? Options.OptionalPriorityWeights : TArrayView<const float>(), KeepNumPoints)
111   Иначе
113     Вызывает Order.ComputeDescendingImportance(Options.OptionalPriorityWeights)
115   Вызывает Order.Order.SetNum(KeepNumPoints)
116   Записывает в (*DownsampledIndices.List) значение MoveTemp(Order.Order)
119 Иначе
121   Вызывает DownsampledIndices.List->SetNumUninitialized(KeepNumPoints)
122   Цикл — for (int32 Idx = 0; Idx < KeepNumPoints; ++Idx)
124     Записывает в (*DownsampledIndices.List)[Idx] значение Idx
```

<a id="sym-648542"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::GetPointsFromIndexList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 129 · function

```
void UGeometryScriptLibrary_PointSetSamplingFunctions::GetPointsFromIndexList(const TArray<FVector> & AllPoints,const FGeometryScriptIndexList & Indices,TArray<FVector> & SelectedPoints)
```

AST · строки 129–145

```
135 Если (!Indices.List.IsValid())
137   Вызывает SelectedPoints.Reset()
138   Завершает вызов без значения
140 Вызывает SelectedPoints.Reset(Indices.List->Num())
141 Перебор — for (int32 Idx : *Indices.List)
143   Вызывает SelectedPoints.Add(AllPoints[Idx])
```

<a id="sym-648543"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::OffsetTransforms

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 147 · function

```
void UGeometryScriptLibrary_PointSetSamplingFunctions::OffsetTransforms(TArray<FTransform> & Transforms,double Offset,FVector Direction,EGeometryScriptCoordinateSpace Space)
```

AST · строки 147–164

```
154 Вызывает Direction.Normalize()
155 Перебор — for (FTransform& Transform : Transforms)
157   Объявляет — FVector OffsetVec = Direction * Offset;
158   Если (Space == EGeometryScriptCoordinateSpace::Local)
160     Записывает в OffsetVec значение Transform.TransformVector(OffsetVec)
162   Вызывает Transform.SetLocation(OffsetVec + Transform.GetLocation())
```

<a id="sym-648544"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::FlattenPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 166 · function

```
void UGeometryScriptLibrary_PointSetSamplingFunctions::FlattenPoints(const TArray<FVector> & PointsIn3D,TArray<FVector2D> & PointsIn2D,const FGeometryScriptPointFlatteningOptions & Options)
```

AST · строки 166–181

```
172 Вызывает PointsIn2D.SetNumUninitialized(PointsIn3D.Num())
174 Объявляет — FIndex2i AxesMap = UE::Private::PointSetFunctionLocals::FlattenedAxesMap(Options.DropAxis);
175 Цикл — for (int32 Idx = 0; Idx < PointsIn3D.Num(); ++Idx)
177   Объявляет — FVector RelPoint = Options.Frame.InverseTransformPosition(PointsIn3D[Idx]);
178   Записывает в PointsIn2D[Idx].X значение RelPoint[AxesMap[0]]
179   Записывает в PointsIn2D[Idx].Y значение RelPoint[AxesMap[1]]
```

<a id="sym-648545"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::UnflattenPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 183 · function

```
void UGeometryScriptLibrary_PointSetSamplingFunctions::UnflattenPoints(const TArray<FVector2D> & PointsIn2D,TArray<FVector> & PointsIn3D,const FGeometryScriptPointFlatteningOptions & Options,double Height)
```

AST · строки 183–201

```
190 Вызывает PointsIn3D.SetNumUninitialized(PointsIn2D.Num())
192 Объявляет — FIndex2i AxesMap = UE::Private::PointSetFunctionLocals::FlattenedAxesMap(Options.DropAxis);
193 Цикл — for (int32 Idx = 0; Idx < PointsIn2D.Num(); ++Idx)
195   Объявляет — FVector RelPoint;
196   Записывает в RelPoint[AxesMap[0]] значение PointsIn2D[Idx].X
197   Записывает в RelPoint[AxesMap[1]] значение PointsIn2D[Idx].Y
198   Записывает в RelPoint[(int32)Options.DropAxis] значение Height
199   Записывает в PointsIn3D[Idx] значение Options.Frame.TransformPosition(RelPoint)
```

<a id="sym-648546"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::MakeBoundingBoxFromPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PointSetFunctions.cpp, строка 204 · function

```
FBox UGeometryScriptLibrary_PointSetSamplingFunctions::MakeBoundingBoxFromPoints(const TArray<FVector> & Points,double ExpandBy)
```

AST · строки 204–208

```
206 Объявляет — FBox Bounds(Points);
207 Возвращает Bounds.ExpandBy(ExpandBy)
```

<a id="sym-648547"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathNumVertices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 12 · function

```
int UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathNumVertices(FGeometryScriptPolyPath PolyPath)
```

AST · строки 12–15

```
14 Возвращает (PolyPath.Path.IsValid()) ? PolyPath.Path->Num() : 0
```

<a id="sym-648548"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathLastIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 17 · function

```
int UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathLastIndex(FGeometryScriptPolyPath PolyPath)
```

AST · строки 17–20

```
19 Возвращает (PolyPath.Path.IsValid()) ? FMath::Max(PolyPath.Path->Num()-1,0) : 0
```

<a id="sym-648549"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 22 · function

```
FVector UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathVertex(FGeometryScriptPolyPath PolyPath,int Index,bool & bIsValidIndex)
```

AST · строки 22–31

```
24 Записывает в bIsValidIndex значение false
25 Если (PolyPath.Path.IsValid() && Index >= 0 && Index < PolyPath.Path->Num())
27   Записывает в bIsValidIndex значение true
28   Возвращает (*PolyPath.Path)[Index]
30 Возвращает FVector::ZeroVector
```

<a id="sym-648550"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathTangent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 33 · function

```
FVector UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathTangent(FGeometryScriptPolyPath PolyPath,int Index,bool & bIsValidIndex)
```

AST · строки 33–43

```
35 Записывает в bIsValidIndex значение false
36 Если (PolyPath.Path.IsValid() && Index >= 0 && Index < PolyPath.Path->Num())
38   Записывает в bIsValidIndex значение true
39   Объявляет — FVector Tangent = UE::Geometry::CurveUtil::Tangent<double, FVector>(*PolyPath.Path, Index, PolyPath.bClosedLoop);
40   Возвращает Tangent
42 Возвращает FVector::ZeroVector
```

<a id="sym-648551"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathArcLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 45 · function

```
double UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathArcLength(FGeometryScriptPolyPath PolyPath)
```

AST · строки 45–52

```
47 Если (PolyPath.Path.IsValid())
49   Возвращает UE::Geometry::CurveUtil::ArcLength<double, FVector>(*PolyPath.Path, PolyPath.bClosedLoop)
51 Возвращает 0
```

<a id="sym-648552"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetNearestVertexIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 54 · function

```
int32 UGeometryScriptLibrary_PolyPathFunctions::GetNearestVertexIndex(FGeometryScriptPolyPath PolyPath,FVector Point)
```

AST · строки 54–61

```
56 Если (PolyPath.Path.IsValid())
58   Возвращает UE::Geometry::CurveUtil::FindNearestIndex<double, FVector>(*PolyPath.Path, Point)
60 Возвращает -1
```

<a id="sym-648553"></a>

## UGeometryScriptLibrary_PolyPathFunctions::FlattenTo2DOnAxis

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 63 · function

```
FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::FlattenTo2DOnAxis(FGeometryScriptPolyPath PolyPath,EGeometryScriptAxis DropAxis)
```

AST · строки 63–82

```
65 Объявляет — FGeometryScriptPolyPath ToReturn;
66 Вызывает ToReturn.Reset()
67 Если (PolyPath.Path.IsValid())
69   Записывает в ToReturn.bClosedLoop значение PolyPath.bClosedLoop
70   Записывает в ToReturn.Path значение PolyPath.Path
72   Объявляет — int32 Keep0 = int32(DropAxis == EGeometryScriptAxis::X);
73   Объявляет — int32 Keep1 = 1 + int32(DropAxis != EGeometryScriptAxis::Z);
74   Перебор — for (FVector& V : *ToReturn.Path)
76     Записывает в V[0] значение V[Keep0]
77     Записывает в V[1] значение V[Keep1]
78     Записывает в V.Z значение 0
81 Возвращает ToReturn
```

<a id="sym-648554"></a>

## PolyPathInternal::CreateArcPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 87 · function

```
TArray<FVector> PolyPathInternal::CreateArcPoints(FTransform Transform,float Radius,int NumPoints,float StartAngle,float EndAngle,bool bIncludeEndPoint)
```

AST · строки 87–103

```
89 Объявляет — TArray<FVector> Points;
90 Записывает в NumPoints значение FMath::Max(2, NumPoints)
91 Вызывает Points.Reserve(NumPoints)
93 Объявляет — double AngleStartRad = FMathd::DegToRad * double(StartAngle);
94 Объявляет — double AngleRangeRad = FMathd::DegToRad * double(EndAngle) - AngleStartRad;
95 Объявляет — double ToAngle = AngleRangeRad / double(NumPoints - (int)bIncludeEndPoint);
96 Цикл — for (int PtIdx = 0; PtIdx < NumPoints; PtIdx++)
98   Объявляет — double Angle = AngleStartRad + PtIdx * ToAngle;
99   Вызывает Points.Emplace(Transform.TransformPosition(FVector3d(FMathd::Cos(Angle) * (double)Radius, FMathd::Sin(Angle) * (double)Radius, 0.0)))
102 Возвращает Points
```

<a id="sym-648555"></a>

## UGeometryScriptLibrary_PolyPathFunctions::CreateCirclePath3D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 107 · function

```
FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::CreateCirclePath3D(FTransform Transform,float Radius,int NumPoints)
```

AST · строки 107–116

```
109 Объявляет — FGeometryScriptPolyPath PolyPath;
110 Вызывает PolyPath.Reset()
111 Записывает в PolyPath.bClosedLoop значение true
113 Записывает в *PolyPath.Path значение PolyPathInternal::CreateArcPoints(Transform, Radius, NumPoints, 0, 360, false)
115 Возвращает PolyPath
```

<a id="sym-648556"></a>

## UGeometryScriptLibrary_PolyPathFunctions::CreateArcPath3D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 118 · function

```
FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::CreateArcPath3D(FTransform Transform,float Radius,int NumPoints,float StartAngle,float EndAngle)
```

AST · строки 118–128

```
120 Объявляет — FGeometryScriptPolyPath PolyPath;
121 Вызывает PolyPath.Reset()
123 Записывает в PolyPath.bClosedLoop значение false
125 Записывает в *PolyPath.Path значение PolyPathInternal::CreateArcPoints(Transform, Radius, NumPoints, StartAngle, EndAngle, true)
127 Возвращает PolyPath
```

<a id="sym-648557"></a>

## UGeometryScriptLibrary_PolyPathFunctions::CreateCirclePath2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 130 · function

```
FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::CreateCirclePath2D(FVector2D Center,float Radius,int NumPoints)
```

AST · строки 130–141

```
132 Объявляет — FGeometryScriptPolyPath PolyPath;
133 Вызывает PolyPath.Reset()
135 Записывает в PolyPath.bClosedLoop значение true
137 Объявляет — FTransform TransformCenter(FVector(Center.X, Center.Y, 0));
138 Записывает в *PolyPath.Path значение PolyPathInternal::CreateArcPoints(TransformCenter, Radius, NumPoints, 0, 360, false)
140 Возвращает PolyPath
```

<a id="sym-648558"></a>

## UGeometryScriptLibrary_PolyPathFunctions::CreateArcPath2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 143 · function

```
FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::CreateArcPath2D(FVector2D Center,float Radius,int NumPoints,float StartAngle,float EndAngle)
```

AST · строки 143–154

```
145 Объявляет — FGeometryScriptPolyPath PolyPath;
146 Вызывает PolyPath.Reset()
148 Записывает в PolyPath.bClosedLoop значение false
150 Объявляет — FTransform TransformCenter(FVector(Center.X, Center.Y, 0));
151 Записывает в *PolyPath.Path значение PolyPathInternal::CreateArcPoints(TransformCenter, Radius, NumPoints, StartAngle, EndAngle, true)
153 Возвращает PolyPath
```

<a id="sym-648559"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertPolyPathToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 156 · function

```
void UGeometryScriptLibrary_PolyPathFunctions::ConvertPolyPathToArray(FGeometryScriptPolyPath PolyPath,TArray<FVector> & PathVertices)
```

AST · строки 156–163

```
158 Вызывает PathVertices.Reset()
159 Если (PolyPath.Path.IsValid())
161   Вызывает PathVertices.Append(*PolyPath.Path)
```

<a id="sym-648560"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertArrayToPolyPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 165 · function

```
void UGeometryScriptLibrary_PolyPathFunctions::ConvertArrayToPolyPath(const TArray<FVector> & PathVertices,FGeometryScriptPolyPath & PolyPath)
```

AST · строки 165–169

```
167 Вызывает PolyPath.Reset()
168 Вызывает PolyPath.Path->Append(PathVertices)
```

<a id="sym-648561"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertPolyPathToArrayOfVector2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 171 · function

```
void UGeometryScriptLibrary_PolyPathFunctions::ConvertPolyPathToArrayOfVector2D(FGeometryScriptPolyPath PolyPath,TArray<FVector2D> & PathVertices)
```

AST · строки 171–182

```
173 Вызывает PathVertices.Reset()
174 Если (PolyPath.Path.IsValid())
176   Вызывает PathVertices.Reserve(PolyPath.Path->Num())
177   Перебор — for (const FVector& V : *PolyPath.Path)
179     Вызывает PathVertices.Emplace(V.X, V.Y)
```

<a id="sym-648562"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertArrayOfVector2DToPolyPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 184 · function

```
void UGeometryScriptLibrary_PolyPathFunctions::ConvertArrayOfVector2DToPolyPath(const TArray<FVector2D> & PathVertices,FGeometryScriptPolyPath & PolyPath)
```

AST · строки 184–192

```
186 Вызывает PolyPath.Reset()
187 Вызывает PolyPath.Path->Reserve(PathVertices.Num())
188 Перебор — for (const FVector2D& V : PathVertices)
190   Вызывает PolyPath.Path->Emplace(V.X, V.Y, 0)
```

<a id="sym-648563"></a>

## UE::Local::SplinePathHelpers::GetRangeFromSamplingOptions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 197 · function

```
void UE::Local::SplinePathHelpers::GetRangeFromSamplingOptions(const USplineComponent * Spline,const FGeometryScriptSplineSamplingOptions & SamplingOptions,float & OutStart,float & OutEnd,bool & bOutIsDistanceRange)
```

AST · строки 197–215

```
199 Записывает в OutStart значение SamplingOptions.RangeStart
200 Записывает в OutEnd значение SamplingOptions.RangeEnd
201 Записывает в bOutIsDistanceRange значение SamplingOptions.RangeMethod == EGeometryScriptEvaluateSplineRange::FullSpline || SamplingOptions.RangeMethod == EGeometryScriptEvaluateSplineRange::DistanceRange
204 Если (bOutIsDistanceRange)
206   Объявляет — float SplineLength = Spline->GetSplineLength();
208   Если (SamplingOptions.RangeMethod == EGeometryScriptEvaluateSplineRange::FullSpline)
210     Записывает в OutStart значение 0
211     Записывает в OutEnd значение SplineLength
```

<a id="sym-648564"></a>

## UE::Local::SplinePathHelpers::DistanceToTime

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 218 · function

```
float UE::Local::SplinePathHelpers::DistanceToTime(const USplineComponent * Spline,float Distance,bool bConstantSpeed)
```

AST · строки 218–229

```
220 Если (bConstantSpeed)
222   Возвращает Distance * Spline->Duration / Spline->GetSplineLength()
224 Иначе
226   Вызывает checkSlow(Distance >= 0 && Distance <= Spline->GetSplineLength())
227   Возвращает Spline->GetTimeAtDistanceAlongSpline(Distance)
```

<a id="sym-648565"></a>

## UE::Local::SplinePathHelpers::SwitchTimeType

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 233 · function

```
float UE::Local::SplinePathHelpers::SwitchTimeType(const USplineComponent * Spline,float Time,bool bWasConstantSpeed,bool bAllowWrappingIfClosed=true)
```

AST · строки 233–267

```
235 Объявляет — const float Duration = Spline->Duration;
236 Объявляет — float InRangeTime = Time;
237 Объявляет — float TimeAtStartOfLoop = 0;
238 Если (!bAllowWrappingIfClosed)
240   Записывает в InRangeTime значение FMath::Clamp(Time, 0, Duration)
242 Иначе
244   Записывает в InRangeTime значение FMath::Fmod(Time, Duration)
245   Если (InRangeTime < 0)
247     Обновляет InRangeTime операцией += с Duration
249   Записывает в TimeAtStartOfLoop значение FMath::Floor(Time / Duration) * Duration
251 Объявляет — const float InRangeTimeFrac = InRangeTime / Duration;
252 Объявляет — float InRangeDistance = 0;
253 Если (bWasConstantSpeed)
255   Записывает в InRangeDistance значение InRangeTimeFrac * Spline->GetSplineLength()
257 Иначе
259   Объявляет — const int32 NumSegments = Spline->GetNumberOfSplineSegments();
261   Объявляет — const float InRangeInputKey = InRangeTimeFrac * NumSegments;
262   Записывает в InRangeDistance значение Spline->GetDistanceAlongSplineAtSplineInputKey(InRangeInputKey)
265 Объявляет — float ConvertedInRangeTime = DistanceToTime(Spline, InRangeDistance, !bWasConstantSpeed);
266 Возвращает TimeAtStartOfLoop + ConvertedInRangeTime
```

<a id="sym-648566"></a>

## UE::Local::SplinePathHelpers::IterateSamplesInRange

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 270 · function

```
bool UE::Local::SplinePathHelpers::IterateSamplesInRange(const USplineComponent * Spline,const FGeometryScriptSplineSamplingOptions & SamplingOptions,bool bWantPos,TFunctionRef<void (const FVector &)> PositionFunc,bool bWantTime,TFunctionRef<void (float)> TimeFunc)
```

AST · строки 270–365

```
279 Если (!bWantPos && !bWantTime)
281   Возвращает false
284 Объявляет — float Start, End;
285 Объявляет — bool bWasDistanceRange;
286 Вызывает GetRangeFromSamplingOptions(Spline, SamplingOptions, Start, End, bWasDistanceRange)
288 Если (bWasDistanceRange)
290   Объявляет — float DistanceToTimeFrac = Spline->Duration / Spline->GetSplineLength();
291   Обновляет Start операцией *= с DistanceToTimeFrac
292   Обновляет End операцией *= с DistanceToTimeFrac
295 Объявляет — const bool bAllowWrap = Spline->IsClosedLoop() && SamplingOptions.RangeMethod != EGeometryScriptEvaluateSplineRange::FullSpline;
300 Объявляет — bool bTimeRangeWasConstantSpeed = SamplingOptions.RangeMethod != EGeometryScriptEvaluateSplineRange::TimeRange_VariableSpeed;
301 Объявляет — const bool bUniformSampleSpacing = SamplingOptions.SampleSpacing == EGeometryScriptSampleSpacing::UniformDistance;
302 Если (bUniformSampleSpacing != bTimeRangeWasConstantSpeed)
304   Записывает в Start значение UE::Local::SplinePathHelpers::SwitchTimeType(Spline, Start, bTimeRangeWasConstantSpeed, bAllowWrap)
305   Записывает в End значение UE::Local::SplinePathHelpers::SwitchTimeType(Spline, End, bTimeRangeWasConstantSpeed, bAllowWrap)
308 Объявляет — const float MaxValue = Spline->Duration;
309 Если (!bAllowWrap)
311   Записывает в End значение FMath::Min(MaxValue, End)
312   Записывает в Start значение FMath::Max(0, Start)
315 Объявляет — const float Range = End - Start;
316 Если (Range < 0)
318   Возвращает false
321 Объявляет — auto GetPos = [bUniformSampleSpacing, Spline, &SamplingOptions](float Value) -> FVector { return Spline->GetLocationAtTime(Value, SamplingOptions.CoordinateSpace, bUniformSampleSpacing); };
325 Объявляет — auto WrapValue = [MaxValue](float Value) { float WrappedValue = FMath::Fmod(Value, MaxValue); if (WrappedValue < 0) { WrappedValue += MaxValue; } return WrappedValue; };
335 Объявляет — int32 UseSamples = FMath::Max(2, SamplingOptions.NumSamples);
337 Если (Range == 0)
339   Записывает в UseSamples значение 1
343 Объявляет — const bool bSampleExactEnd = !(Spline->IsClosedLoop() && SamplingOptions.RangeMethod == EGeometryScriptEvaluateSplineRange::FullSpline);
344 Объявляет — const float DivNum = float(UseSamples - (int32)bSampleExactEnd);
346 Цикл — for (int32 Idx = 0; Idx < UseSamples; Idx++)
348   Объявляет — float Value = Start + Range * ((float)Idx / DivNum);
349   Если (bAllowWrap)
351     Записывает в Value значение WrapValue(Value)
354   Если (bWantPos)
356     Объявляет — FVector Pos = GetPos(Value);
357     Вызывает PositionFunc(Pos)
359   Если (bWantTime)
361     Вызывает TimeFunc(Value)
364 Возвращает true
```

<a id="sym-648567"></a>

## UE::Local::SplinePathHelpers::IterateSamplesInRange::__anon6cc245f30102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 322 · function

```
FVector UE::Local::SplinePathHelpers::IterateSamplesInRange::__anon6cc245f30102(float Value)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [bUniformSampleSpacing, Spline, &SamplingOptions]
323 Возвращает Spline->GetLocationAtTime(Value, SamplingOptions.CoordinateSpace, bUniformSampleSpacing)
```

<a id="sym-648568"></a>

## UE::Local::SplinePathHelpers::IterateSamplesInRange::__anon6cc245f30202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 326 · function

```
UE::Local::SplinePathHelpers::IterateSamplesInRange::__anon6cc245f30202(float Value)
```

Лямбда AST · строки 326–333

```
325 Захват лямбды — [MaxValue]
327 Объявляет — float WrappedValue = FMath::Fmod(Value, MaxValue);
328 Если (WrappedValue < 0)
330   Обновляет WrappedValue операцией += с MaxValue
332 Возвращает WrappedValue
```

<a id="sym-648569"></a>

## UE::Local::SplinePathHelpers::ErrorBasedSampleInRange

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 368 · function

```
bool UE::Local::SplinePathHelpers::ErrorBasedSampleInRange(const USplineComponent * Spline,FGeometryScriptSplineSamplingOptions SamplingOptions,TArray<FVector> & OutPositions,TArray<double> & OutDistances)
```

AST · строки 368–399

```
371 Вызывает ensure(SamplingOptions.SampleSpacing == EGeometryScriptSampleSpacing::ErrorTolerance)
373 Объявляет — bool bIsLoop = Spline->IsClosedLoop() && SamplingOptions.RangeMethod == EGeometryScriptEvaluateSplineRange::FullSpline;
374 Объявляет — float SquaredErrorTolerance = FMath::Max(KINDA_SMALL_NUMBER, SamplingOptions.ErrorTolerance * SamplingOptions.ErrorTolerance);
375 Объявляет — float UseRangeStart, UseRangeEnd;
376 Объявляет — bool bIsDistanceRange;
377 Вызывает UE::Local::SplinePathHelpers::GetRangeFromSamplingOptions(Spline, SamplingOptions, UseRangeStart, UseRangeEnd, bIsDistanceRange)
378 Если (bIsDistanceRange)
380   Объявляет — bool bAllowWrap = SamplingOptions.RangeMethod != EGeometryScriptEvaluateSplineRange::FullSpline;
381   Вызывает Spline->ConvertSplineToPolyline_InDistanceRange( SamplingOptions.CoordinateSpace, SquaredErrorTolerance, UseRangeStart, UseRangeEnd, OutPositions, OutDistances, bAllowWrap)
384 Иначе
386   Объявляет — bool bConstantSpeed = SamplingOptions.RangeMethod == EGeometryScriptEvaluateSplineRange::TimeRange_ConstantSpeed;
387   Вызывает Spline->ConvertSplineToPolyline_InTimeRange( SamplingOptions.CoordinateSpace, SquaredErrorTolerance, UseRangeStart, UseRangeEnd, bConstantSpeed, OutPositions, OutDistances, true)
390 Если (bIsLoop && !OutPositions.IsEmpty())
393   Вызывает OutPositions.RemoveAt(OutPositions.Num() - 1)
394   Вызывает OutDistances.RemoveAt(OutDistances.Num() - 1)
396 Вызывает checkSlow(OutPositions.Num() == OutDistances.Num())
398 Возвращает bIsLoop
```

<a id="sym-648570"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertSplineToPolyPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 402 · function

```
void UGeometryScriptLibrary_PolyPathFunctions::ConvertSplineToPolyPath(const USplineComponent * Spline,FGeometryScriptPolyPath & PolyPath,FGeometryScriptSplineSamplingOptions SamplingOptions)
```

AST · строки 402–430

```
404 Вызывает PolyPath.Reset()
405 Если (Spline)
407   Объявляет — bool bIsLoop = Spline->IsClosedLoop() && SamplingOptions.RangeMethod == EGeometryScriptEvaluateSplineRange::FullSpline;
408   Записывает в PolyPath.bClosedLoop значение bIsLoop
409   Если (SamplingOptions.SampleSpacing == EGeometryScriptSampleSpacing::ErrorTolerance)
411     Объявляет — TArray<double> Distances_Unused;
412     Вызывает UE::Local::SplinePathHelpers::ErrorBasedSampleInRange(Spline, SamplingOptions, *PolyPath.Path, Distances_Unused)
414   Иначе
416     Объявляет — int32 ExpectSamples = FMath::Max(2, SamplingOptions.NumSamples);
417     Вызывает PolyPath.Path->Reserve(ExpectSamples)
418     Вызывает UE::Local::SplinePathHelpers::IterateSamplesInRange( Spline, SamplingOptions, true, [&PolyPath](FVector Pos) { PolyPath.Path->Add(Pos); }, false, [](float) {})
```

<a id="sym-648571"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertSplineToPolyPath::__anon6cc245f30302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 423 · function

```
UGeometryScriptLibrary_PolyPathFunctions::ConvertSplineToPolyPath::__anon6cc245f30302(FVector Pos)
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [&PolyPath]
424 Вызывает PolyPath.Path->Add(Pos)
```

<a id="sym-648572"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertSplineToPolyPath::__anon6cc245f30402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 427 · function

```
UGeometryScriptLibrary_PolyPathFunctions::ConvertSplineToPolyPath::__anon6cc245f30402(float)
```

Лямбда AST · строки 427–427

```
427 Захват лямбды — []
427 Пустое тело функции.
```

<a id="sym-648573"></a>

## UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 433 · function

```
bool UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms(const USplineComponent * Spline,TArray<FTransform> & Frames,TArray<double> & FrameTimes,FGeometryScriptSplineSamplingOptions SamplingOptions,FTransform RelativeTransform,bool bIncludeScale)
```

AST · строки 433–500

```
442 Вызывает Frames.Reset()
443 Вызывает FrameTimes.Reset()
448 Объявляет — bool bOutputConstantSpeed = SamplingOptions.SampleSpacing == EGeometryScriptSampleSpacing::UniformDistance;
450 Если (SamplingOptions.SampleSpacing == EGeometryScriptSampleSpacing::ErrorTolerance)
452   Записывает в bOutputConstantSpeed значение SamplingOptions.RangeMethod != EGeometryScriptEvaluateSplineRange::TimeRange_VariableSpeed
455 Если (!Spline)
457   Возвращает bOutputConstantSpeed
460 Объявляет — auto AddAtTime = [Spline, &Frames, &FrameTimes, &SamplingOptions, &RelativeTransform, bIncludeScale, bOutputConstantSpeed](float Time) { FTransform Transform = Spline->GetTransformAtTime(Time, SamplingOptions.CoordinateSpace, bOutputConstantSpeed, bIncludeScale); FTransform::Multiply(&Transform, &RelativeTransform, &Transform); Frames.Add(Transform); FrameTimes.Add(Time); };
468 Объявляет — bool bIsLoop = Spline->IsClosedLoop() && SamplingOptions.RangeMethod == EGeometryScriptEvaluateSplineRange::FullSpline;
469 Если (SamplingOptions.SampleSpacing == EGeometryScriptSampleSpacing::ErrorTolerance)
471   Объявляет — TArray<double> Distances;
472   Объявляет — TArray<FVector> Positions_Unused;
473   Вызывает UE::Local::SplinePathHelpers::ErrorBasedSampleInRange(Spline, SamplingOptions, Positions_Unused, Distances)
474   Вызывает Frames.Reserve(Distances.Num())
475   Вызывает FrameTimes.Reserve(Distances.Num())
476   Перебор — for (float Dist : Distances)
478     Объявляет — float Time = UE::Local::SplinePathHelpers::DistanceToTime(Spline, Dist, bOutputConstantSpeed);
479     Вызывает AddAtTime(Time)
482 Иначе
484   Объявляет — int32 ExpectSamples = FMath::Max(2, SamplingOptions.NumSamples);
485   Вызывает Frames.Reserve(ExpectSamples)
486   Вызывает FrameTimes.Reserve(ExpectSamples)
487   Вызывает UE::Local::SplinePathHelpers::IterateSamplesInRange( Spline, SamplingOptions, false, [](FVector Pos) {}, true, [&](float Time) { AddAtTime(Time); })
499 Возвращает bOutputConstantSpeed
```

<a id="sym-648574"></a>

## UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms::__anon6cc245f30502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 461 · function

```
UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms::__anon6cc245f30502(float Time)
```

Лямбда AST · строки 461–466

```
460 Захват лямбды — [Spline, &Frames, &FrameTimes, &SamplingOptions, &RelativeTransform, bIncludeScale, bOutputConstantSpeed]
462 Объявляет — FTransform Transform = Spline->GetTransformAtTime(Time, SamplingOptions.CoordinateSpace, bOutputConstantSpeed, bIncludeScale);
463 Вызывает FTransform::Multiply(&Transform, &RelativeTransform, &Transform)
464 Вызывает Frames.Add(Transform)
465 Вызывает FrameTimes.Add(Time)
```

<a id="sym-648575"></a>

## UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms::__anon6cc245f30602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 491 · function

```
UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms::__anon6cc245f30602(FVector Pos)
```

Лямбда AST · строки 491–491

```
491 Захват лямбды — []
491 Пустое тело функции.
```

<a id="sym-648576"></a>

## UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms::__anon6cc245f30702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 494 · function

```
UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms::__anon6cc245f30702(float Time)
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — [&]
495 Вызывает AddAtTime(Time)
```

<a id="sym-648577"></a>

## UGeometryScriptLibrary_PolyPathFunctions::Conv_GeometryScriptPolyPathToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 504 · function

```
TArray<FVector> UGeometryScriptLibrary_PolyPathFunctions::Conv_GeometryScriptPolyPathToArray(FGeometryScriptPolyPath PolyPath)
```

AST · строки 504–509

```
506 Объявляет — TArray<FVector> PathVertices;
507 Вызывает ConvertPolyPathToArray(PolyPath, PathVertices)
508 Возвращает PathVertices
```

<a id="sym-648578"></a>

## UGeometryScriptLibrary_PolyPathFunctions::Conv_GeometryScriptPolyPathToArrayOfVector2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 511 · function

```
TArray<FVector2D> UGeometryScriptLibrary_PolyPathFunctions::Conv_GeometryScriptPolyPathToArrayOfVector2D(FGeometryScriptPolyPath PolyPath)
```

AST · строки 511–516

```
513 Объявляет — TArray<FVector2D> PathVertices;
514 Вызывает ConvertPolyPathToArrayOfVector2D(PolyPath, PathVertices)
515 Возвращает PathVertices
```

<a id="sym-648579"></a>

## UGeometryScriptLibrary_PolyPathFunctions::Conv_ArrayToGeometryScriptPolyPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 518 · function

```
FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::Conv_ArrayToGeometryScriptPolyPath(const TArray<FVector> & PathVertices)
```

AST · строки 518–523

```
520 Объявляет — FGeometryScriptPolyPath PolyPath;
521 Вызывает ConvertArrayToPolyPath(PathVertices, PolyPath)
522 Возвращает PolyPath
```

<a id="sym-648580"></a>

## UGeometryScriptLibrary_PolyPathFunctions::Conv_ArrayOfVector2DToGeometryScriptPolyPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolyPathFunctions.cpp, строка 525 · function

```
FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::Conv_ArrayOfVector2DToGeometryScriptPolyPath(const TArray<FVector2D> & PathVertices)
```

AST · строки 525–530

```
527 Объявляет — FGeometryScriptPolyPath PolyPath;
528 Вызывает ConvertArrayOfVector2DToPolyPath(PathVertices, PolyPath)
529 Возвращает PolyPath
```

<a id="sym-648581"></a>

## __anon716a066a0111::PosMod

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 16 · function

```
int32 __anon716a066a0111::PosMod(int32 InVertexIndex,int32 VertexCount)
```

AST · строки 16–24

```
18 Объявляет — int32 Index = InVertexIndex % VertexCount;
19 Если (Index < 0)
21   Обновляет Index операцией += с VertexCount
23 Возвращает Index
```

<a id="sym-648582"></a>

## __anon716a066a0111::GetGeneralPolygonHelper

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 27 · function

```
const UE::Geometry::FGeneralPolygon2d * __anon716a066a0111::GetGeneralPolygonHelper(const FGeometryScriptGeneralPolygonList & PolygonList,int PolygonIndex)
```

AST · строки 27–39

```
29 Если (PolygonList.Polygons.IsValid())
31   Объявляет — const TArray<UE::Geometry::FGeneralPolygon2d>& Polygons = *(PolygonList.Polygons);
32   Если (Polygons.IsValidIndex(PolygonIndex))
34     Возвращает &Polygons[PolygonIndex]
38 Возвращает nullptr
```

<a id="sym-648583"></a>

## __anon716a066a0111::GetGeneralPolygonHelper

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 41 · function

```
UE::Geometry::FGeneralPolygon2d * __anon716a066a0111::GetGeneralPolygonHelper(FGeometryScriptGeneralPolygonList & PolygonList,int PolygonIndex)
```

AST · строки 41–53

```
43 Если (PolygonList.Polygons.IsValid())
45   Объявляет — TArray<UE::Geometry::FGeneralPolygon2d>& Polygons = *(PolygonList.Polygons);
46   Если (Polygons.IsValidIndex(PolygonIndex))
48     Возвращает &Polygons[PolygonIndex]
52 Возвращает nullptr
```

<a id="sym-648584"></a>

## __anon716a066a0111::GetSubPolygonHelper

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 57 · function

```
const UE::Geometry::FPolygon2d * __anon716a066a0111::GetSubPolygonHelper(const FGeometryScriptGeneralPolygonList & PolygonList,int PolygonIndex,int32 HoleIndex)
```

AST · строки 57–77

```
59 Объявляет — const UE::Geometry::FGeneralPolygon2d* GeneralPolygon = GetGeneralPolygonHelper(PolygonList, PolygonIndex);
60 Если (GeneralPolygon)
62   Если (HoleIndex == INDEX_NONE)
64     Возвращает &GeneralPolygon->GetOuter()
66   Иначе
68     Объявляет — const TArray<UE::Geometry::FPolygon2d>& Holes = GeneralPolygon->GetHoles();
69     Если (Holes.IsValidIndex(HoleIndex))
71       Возвращает &Holes[HoleIndex]
76 Возвращает nullptr
```

<a id="sym-648585"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonVertexCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 81 · function

```
int32 UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonVertexCount(FGeometryScriptSimplePolygon Polygon)
```

AST · строки 81–88

```
83 Если (Polygon.Vertices.IsValid())
85   Возвращает Polygon.Vertices->Num()
87 Возвращает 0
```

<a id="sym-648586"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 90 · function

```
FVector2D UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonVertex(FGeometryScriptSimplePolygon Polygon,int32 VertexIndex,bool & bPolygonIsEmpty)
```

AST · строки 90–98

```
92 Записывает в bPolygonIsEmpty значение !Polygon.Vertices.IsValid() || Polygon.Vertices->IsEmpty()
93 Если (!bPolygonIsEmpty)
95   Возвращает (*Polygon.Vertices)[PosMod(VertexIndex, Polygon.Vertices->Num())]
97 Возвращает FVector2D::ZeroVector
```

<a id="sym-648587"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::SetPolygonVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 100 · function

```
void UGeometryScriptLibrary_SimplePolygonFunctions::SetPolygonVertex(FGeometryScriptSimplePolygon Polygon,int32 VertexIndex,FVector2D VertexPosition,bool & bPolygonIsEmpty)
```

AST · строки 100–107

```
102 Записывает в bPolygonIsEmpty значение !Polygon.Vertices.IsValid() || Polygon.Vertices->IsEmpty()
103 Если (!bPolygonIsEmpty)
105   Записывает в (*Polygon.Vertices)[PosMod(VertexIndex, Polygon.Vertices->Num())] значение VertexPosition
```

<a id="sym-648588"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::AddPolygonVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 109 · function

```
int32 UGeometryScriptLibrary_SimplePolygonFunctions::AddPolygonVertex(FGeometryScriptSimplePolygon & Polygon,FVector2D VertexPosition)
```

AST · строки 109–116

```
111 Если (!Polygon.Vertices.IsValid())
113   Вызывает Polygon.Reset()
115 Возвращает Polygon.Vertices->Add(VertexPosition)
```

<a id="sym-648589"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonTangent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 118 · function

```
FVector2D UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonTangent(FGeometryScriptSimplePolygon Polygon,int32 VertexIndex,bool & bPolygonIsEmpty)
```

AST · строки 118–127

```
120 Записывает в bPolygonIsEmpty значение !Polygon.Vertices.IsValid() || Polygon.Vertices->IsEmpty()
121 Если (!bPolygonIsEmpty)
123   Записывает в VertexIndex значение PosMod(VertexIndex, Polygon.Vertices->Num())
124   Возвращает UE::Geometry::CurveUtil::Tangent<double, FVector2D>(*Polygon.Vertices, VertexIndex, true)
126 Возвращает FVector2D::ZeroVector
```

<a id="sym-648590"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonArcLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 129 · function

```
double UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonArcLength(FGeometryScriptSimplePolygon Polygon)
```

AST · строки 129–136

```
131 Если (Polygon.Vertices.IsValid() && !Polygon.Vertices->IsEmpty())
133   Возвращает UE::Geometry::CurveUtil::ArcLength<double, FVector2D>(*Polygon.Vertices, true)
135 Возвращает 0.0
```

<a id="sym-648591"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 138 · function

```
double UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonArea(FGeometryScriptSimplePolygon Polygon)
```

AST · строки 138–145

```
140 Если (Polygon.Vertices.IsValid() && !Polygon.Vertices->IsEmpty())
142   Возвращает UE::Geometry::CurveUtil::SignedArea2<double, FVector2D>(*Polygon.Vertices)
144 Возвращает 0.0
```

<a id="sym-648592"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonBounds

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 147 · function

```
FBox2D UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonBounds(FGeometryScriptSimplePolygon Polygon)
```

AST · строки 147–154

```
149 Если (Polygon.Vertices.IsValid() && !Polygon.Vertices->IsEmpty())
151   Возвращает FBox2D(*Polygon.Vertices)
153 Возвращает FBox2D(ForceInit)
```

<a id="sym-648593"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::ConvertSplineToPolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 156 · function

```
void UGeometryScriptLibrary_SimplePolygonFunctions::ConvertSplineToPolygon(const USplineComponent * Spline,FGeometryScriptSimplePolygon & Polygon,FGeometryScriptSplineSamplingOptions SamplingOptions,EGeometryScriptAxis DropAxis)
```

AST · строки 156–204

```
158 Вызывает Polygon.Reset()
159 Если (Spline)
161   Объявляет — int32 Keep0 = int32(DropAxis == EGeometryScriptAxis::X);
162   Объявляет — int32 Keep1 = 1 + int32(DropAxis != EGeometryScriptAxis::Z);
163   Объявляет — auto ProjDropAxis = [Keep0, Keep1](const FVector& V3D) -> FVector2D { return FVector2D(V3D[Keep0], V3D[Keep1]); };
168   Объявляет — bool bIsLoop = Spline->IsClosedLoop();
169   Если (SamplingOptions.SampleSpacing == EGeometryScriptSampleSpacing::ErrorTolerance)
171     Объявляет — TArray<FVector> Path;
172     Объявляет — float SquaredErrorTolerance = FMath::Max(KINDA_SMALL_NUMBER, SamplingOptions.ErrorTolerance * SamplingOptions.ErrorTolerance);
173     Вызывает Spline->ConvertSplineToPolyLine(SamplingOptions.CoordinateSpace, SquaredErrorTolerance, Path)
174     Если (bIsLoop)
176       Вызывает Path.Pop()
180     Вызывает Polygon.Vertices->SetNum(Path.Num())
181     Цикл — for (int32 Idx = 0; Idx < Path.Num(); ++Idx)
183       Записывает в (*Polygon.Vertices)[Idx] значение ProjDropAxis(Path[Idx])
186   Иначе
188     Объявляет — float Duration = Spline->Duration;
190     Объявляет — bool bUseConstantVelocity = SamplingOptions.SampleSpacing == EGeometryScriptSampleSpacing::UniformDistance;
191     Объявляет — int32 UseSamples = FMath::Max(2, SamplingOptions.NumSamples);
194     Объявляет — float DivNum = float(UseSamples - (int32)!bIsLoop);
195     Вызывает Polygon.Vertices->Reserve(UseSamples)
196     Цикл — for (int32 Idx = 0; Idx < UseSamples; Idx++)
198       Объявляет — float Time = Duration * ((float)Idx / DivNum);
199       Вызывает Polygon.Vertices->Add(ProjDropAxis(Spline->GetLocationAtTime(Time, SamplingOptions.CoordinateSpace, bUseConstantVelocity)))
```

<a id="sym-648594"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::ConvertSplineToPolygon::__anon716a066a0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 164 · function

```
FVector2D UGeometryScriptLibrary_SimplePolygonFunctions::ConvertSplineToPolygon::__anon716a066a0202(const FVector& V3D)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [Keep0, Keep1]
165 Возвращает FVector2D(V3D[Keep0], V3D[Keep1])
```

<a id="sym-648595"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::Conv_GeometryScriptSimplePolygonToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 206 · function

```
TArray<FVector> UGeometryScriptLibrary_SimplePolygonFunctions::Conv_GeometryScriptSimplePolygonToArray(FGeometryScriptSimplePolygon Polygon)
```

AST · строки 206–218

```
208 Объявляет — TArray<FVector> Points3d;
209 Если (Polygon.Vertices.IsValid())
211   Вызывает Points3d.Reserve(Polygon.Vertices->Num())
212   Перебор — for (const FVector2D& V : *Polygon.Vertices)
214     Вызывает Points3d.Emplace(V.X, V.Y, 0.0)
217 Возвращает Points3d
```

<a id="sym-648596"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::Conv_GeometryScriptSimplePolygonToArrayOfVector2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 220 · function

```
TArray<FVector2D> UGeometryScriptLibrary_SimplePolygonFunctions::Conv_GeometryScriptSimplePolygonToArrayOfVector2D(FGeometryScriptSimplePolygon Polygon)
```

AST · строки 220–227

```
222 Если (Polygon.Vertices.IsValid())
224   Возвращает *Polygon.Vertices
226 Возвращает TArray<FVector2D>()
```

<a id="sym-648597"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::Conv_ArrayToGeometryScriptSimplePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 229 · function

```
FGeometryScriptSimplePolygon UGeometryScriptLibrary_SimplePolygonFunctions::Conv_ArrayToGeometryScriptSimplePolygon(const TArray<FVector> & PathVertices)
```

AST · строки 229–239

```
231 Объявляет — FGeometryScriptSimplePolygon Polygon;
232 Вызывает Polygon.Reset()
233 Вызывает Polygon.Vertices->Reserve(PathVertices.Num())
234 Перебор — for (FVector V : PathVertices)
236   Вызывает Polygon.Vertices->Emplace(V.X, V.Y)
238 Возвращает Polygon
```

<a id="sym-648598"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::Conv_ArrayOfVector2DToGeometryScriptSimplePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 241 · function

```
FGeometryScriptSimplePolygon UGeometryScriptLibrary_SimplePolygonFunctions::Conv_ArrayOfVector2DToGeometryScriptSimplePolygon(const TArray<FVector2D> & PathVertices)
```

AST · строки 241–247

```
243 Объявляет — FGeometryScriptSimplePolygon Polygon;
244 Вызывает Polygon.Reset()
245 Записывает в *Polygon.Vertices значение PathVertices
246 Возвращает Polygon
```

<a id="sym-648599"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 249 · function

```
int UGeometryScriptLibrary_PolygonListFunctions::GetPolygonCount(FGeometryScriptGeneralPolygonList PolygonList)
```

AST · строки 249–252

```
251 Возвращает PolygonList.Polygons.IsValid() ? PolygonList.Polygons->Num() : 0
```

<a id="sym-648600"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertexCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 254 · function

```
int UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertexCount(FGeometryScriptGeneralPolygonList PolygonList,bool & bValidIndices,int PolygonIndex,int HoleIndex)
```

AST · строки 254–263

```
256 Если (const UE::Geometry::FPolygon2d* Polygon = GetSubPolygonHelper(PolygonList, PolygonIndex, HoleIndex))
258   Записывает в bValidIndices значение true
259   Возвращает Polygon->VertexCount()
261 Записывает в bValidIndices значение false
262 Возвращает 0
```

<a id="sym-648601"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonHoleCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 265 · function

```
int UGeometryScriptLibrary_PolygonListFunctions::GetPolygonHoleCount(FGeometryScriptGeneralPolygonList PolygonList,bool & bValidIndex,int PolygonIndex)
```

AST · строки 265–274

```
267 Если (const UE::Geometry::FGeneralPolygon2d* Polygon = GetGeneralPolygonHelper(PolygonList, PolygonIndex))
269   Записывает в bValidIndex значение true
270   Возвращает Polygon->GetHoles().Num()
272 Записывает в bValidIndex значение false
273 Возвращает 0
```

<a id="sym-648602"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 276 · function

```
void UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertices(FGeometryScriptGeneralPolygonList PolygonList,TArray<FVector2D> & OutVertices,bool & bValidIndices,int PolygonIndex,int HoleIndex)
```

AST · строки 276–284

```
278 Если (const UE::Geometry::FPolygon2d* Polygon = GetSubPolygonHelper(PolygonList, PolygonIndex, HoleIndex))
280   Записывает в bValidIndices значение true
281   Записывает в OutVertices значение Polygon->GetVertices()
283 Записывает в bValidIndices значение false
```

<a id="sym-648603"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetSimplePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 286 · function

```
FGeometryScriptSimplePolygon UGeometryScriptLibrary_PolygonListFunctions::GetSimplePolygon(FGeometryScriptGeneralPolygonList PolygonList,bool & bValidIndices,int32 PolygonIndex,int32 HoleIndex)
```

AST · строки 286–297

```
288 Объявляет — FGeometryScriptSimplePolygon ToRet;
289 Вызывает ToRet.Reset()
290 Если (const UE::Geometry::FPolygon2d* Polygon = GetSubPolygonHelper(PolygonList, PolygonIndex, HoleIndex))
292   Записывает в bValidIndices значение true
293   Записывает в *ToRet.Vertices значение Polygon->GetVertices()
295 Записывает в bValidIndices значение false
296 Возвращает ToRet
```

<a id="sym-648604"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 299 · function

```
FVector2D UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertex(FGeometryScriptGeneralPolygonList PolygonList,bool & bIsValidVertex,int32 VertexIndex,int PolygonIndex,int HoleIndex)
```

AST · строки 299–313

```
301 Если (const UE::Geometry::FPolygon2d* Polygon = GetSubPolygonHelper(PolygonList, PolygonIndex, HoleIndex))
303   Объявляет — const TArray<FVector2D>& Vertices = Polygon->GetVertices();
304   Если (!Vertices.IsEmpty())
306     Записывает в bIsValidVertex значение true
307     Возвращает Vertices[PosMod(VertexIndex, Vertices.Num())]
310 Записывает в bIsValidVertex значение false
311 Вызывает UE_LOGF(LogGeometry, Warning, "GetPolygonVertex: No vertex found in Polygon List at Polygon Index: %d, Hole Index: %d, Vertex Index: %d", PolygonIndex, HoleIndex, VertexIndex)
312 Возвращает FVector2D(0, 0)
```

<a id="sym-648605"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 315 · function

```
double UGeometryScriptLibrary_PolygonListFunctions::GetPolygonArea(FGeometryScriptGeneralPolygonList PolygonList,bool & bValidIndex,int PolygonIndex)
```

AST · строки 315–324

```
317 Если (const UE::Geometry::FGeneralPolygon2d* Polygon = GetGeneralPolygonHelper(PolygonList, PolygonIndex))
319   Записывает в bValidIndex значение true
320   Возвращает Polygon->SignedArea()
322 Записывает в bValidIndex значение false
323 Возвращает 0
```

<a id="sym-648606"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonListArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 326 · function

```
double UGeometryScriptLibrary_PolygonListFunctions::GetPolygonListArea(FGeometryScriptGeneralPolygonList PolygonList)
```

AST · строки 326–337

```
328 Объявляет — double AreaSum = 0.0;
329 Если (PolygonList.Polygons.IsValid())
331   Перебор — for (const UE::Geometry::FGeneralPolygon2d& Polygon : *PolygonList.Polygons)
333     Обновляет AreaSum операцией += с Polygon.SignedArea()
336 Возвращает AreaSum
```

<a id="sym-648607"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonBounds

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 339 · function

```
FBox2D UGeometryScriptLibrary_PolygonListFunctions::GetPolygonBounds(FGeometryScriptGeneralPolygonList PolygonList,bool & bValidIndex,int PolygonIndex)
```

AST · строки 339–348

```
341 Если (const UE::Geometry::FGeneralPolygon2d* Polygon = GetGeneralPolygonHelper(PolygonList, PolygonIndex))
343   Записывает в bValidIndex значение true
344   Возвращает (FBox2D)Polygon->Bounds()
346 Записывает в bValidIndex значение false
347 Возвращает FBox2D(ForceInit)
```

<a id="sym-648608"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonListBounds

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 350 · function

```
FBox2D UGeometryScriptLibrary_PolygonListFunctions::GetPolygonListBounds(FGeometryScriptGeneralPolygonList PolygonList)
```

AST · строки 350–361

```
352 Объявляет — UE::Geometry::FAxisAlignedBox2d Bounds;
353 Если (PolygonList.Polygons.IsValid())
355   Перебор — for (const UE::Geometry::FGeneralPolygon2d& Polygon : *PolygonList.Polygons)
357     Вызывает Bounds.Contain(Polygon.Bounds())
360 Возвращает FBox2D(Bounds)
```

<a id="sym-648609"></a>

## UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonListFromSinglePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 363 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonListFromSinglePolygon(FGeometryScriptSimplePolygon OuterShape,const TArray<FGeometryScriptSimplePolygon> & Holes,bool bFixHoleOrientations)
```

AST · строки 363–369

```
365 Объявляет — FGeometryScriptGeneralPolygonList PolygonList;
366 Вызывает PolygonList.Reset()
367 Вызывает AddPolygonToList(PolygonList, OuterShape, Holes, bFixHoleOrientations)
368 Возвращает PolygonList
```

<a id="sym-648610"></a>

## UGeometryScriptLibrary_PolygonListFunctions::AddPolygonToList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 371 · function

```
int32 UGeometryScriptLibrary_PolygonListFunctions::AddPolygonToList(FGeometryScriptGeneralPolygonList & PolygonList,FGeometryScriptSimplePolygon OuterShape,const TArray<FGeometryScriptSimplePolygon> & Holes,bool bFixHoleOrientations)
```

AST · строки 371–401

```
373 Если (!PolygonList.Polygons.IsValid())
375   Вызывает PolygonList.Reset()
378 Объявляет — TArray<FVector2D>* UseOuterVertices = OuterShape.Vertices.Get();
379 Объявляет — TArray<FVector2D> EmptyVertices;
380 Если (!OuterShape.Vertices.IsValid())
383   Записывает в UseOuterVertices значение &EmptyVertices
385 Объявляет — int32 NewPolygonIndex = PolygonList.Polygons->Num();
386 Объявляет — UE::Geometry::FGeneralPolygon2d& AddedPolygon = PolygonList.Polygons->Emplace_GetRef(*UseOuterVertices);
387 Перебор — for (const FGeometryScriptSimplePolygon& Hole : Holes)
389   Если (!Hole.Vertices)
391     Переходит к следующей итерации — continue;
393   Объявляет — UE::Geometry::FPolygon2d HolePolygon(*Hole.Vertices);
394   Если (bFixHoleOrientations && HolePolygon.IsClockwise() == AddedPolygon.OuterIsClockwise())
396     Вызывает HolePolygon.Reverse()
398   Вызывает AddedPolygon.AddHole(HolePolygon, false, false)
400 Возвращает NewPolygonIndex
```

<a id="sym-648611"></a>

## UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonListFromSimplePolygons

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 403 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonListFromSimplePolygons(const TArray<FGeometryScriptSimplePolygon> & OuterPolygons)
```

AST · строки 403–415

```
405 Объявляет — FGeometryScriptGeneralPolygonList PolygonList;
406 Вызывает PolygonList.Reset()
407 Перебор — for (const FGeometryScriptSimplePolygon& Polygon : OuterPolygons)
409   Если (Polygon.Vertices.IsValid())
411     Вызывает PolygonList.Polygons->Emplace(*Polygon.Vertices.Get())
414 Возвращает PolygonList
```

<a id="sym-648612"></a>

## UGeometryScriptLibrary_PolygonListFunctions::AppendPolygonList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 417 · function

```
void UGeometryScriptLibrary_PolygonListFunctions::AppendPolygonList(FGeometryScriptGeneralPolygonList & PolygonList,FGeometryScriptGeneralPolygonList PolygonsToAppend)
```

AST · строки 417–428

```
419 Если (!PolygonList.Polygons)
421   Вызывает PolygonList.Reset()
423 Если (!PolygonsToAppend.Polygons)
425   Завершает вызов без значения
427 Вызывает PolygonList.Polygons->Append(*PolygonsToAppend.Polygons)
```

<a id="sym-648613"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsUnion

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 430 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsUnion(FGeometryScriptGeneralPolygonList PolygonList,bool bCopyInputOnFailure)
```

AST · строки 430–440

```
432 Объявляет — FGeometryScriptGeneralPolygonList PolygonListResult;
433 Вызывает PolygonListResult.Reset()
434 Если (!PolygonList.Polygons)
436   Возвращает PolygonListResult
438 Вызывает UE::Geometry::PolygonsUnion(*PolygonList.Polygons, *PolygonListResult.Polygons, bCopyInputOnFailure)
439 Возвращает PolygonListResult
```

<a id="sym-648614"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsDifference

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 442 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsDifference(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptGeneralPolygonList PolygonsToSubtract)
```

AST · строки 442–457

```
444 Объявляет — FGeometryScriptGeneralPolygonList PolygonListResult;
445 Вызывает PolygonListResult.Reset()
446 Если (!PolygonList.Polygons)
448   Возвращает PolygonListResult
450 Если (!PolygonsToSubtract.Polygons)
453   Записывает в *PolygonListResult.Polygons значение *PolygonList.Polygons
455 Вызывает UE::Geometry::PolygonsDifference(*PolygonList.Polygons, *PolygonsToSubtract.Polygons, *PolygonListResult.Polygons)
456 Возвращает PolygonListResult
```

<a id="sym-648615"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 459 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsIntersection(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptGeneralPolygonList PolygonsToSubtract)
```

AST · строки 459–469

```
461 Объявляет — FGeometryScriptGeneralPolygonList PolygonListResult;
462 Вызывает PolygonListResult.Reset()
463 Если (!PolygonList.Polygons || !PolygonsToSubtract.Polygons)
465   Возвращает PolygonListResult
467 Вызывает UE::Geometry::PolygonsIntersection(*PolygonList.Polygons, *PolygonsToSubtract.Polygons, *PolygonListResult.Polygons)
468 Возвращает PolygonListResult
```

<a id="sym-648616"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsExclusiveOr

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 471 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsExclusiveOr(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptGeneralPolygonList PolygonsToSubtract)
```

AST · строки 471–481

```
473 Объявляет — FGeometryScriptGeneralPolygonList PolygonListResult;
474 Вызывает PolygonListResult.Reset()
475 Если (!PolygonList.Polygons || !PolygonsToSubtract.Polygons)
477   Возвращает PolygonListResult
479 Вызывает UE::Geometry::PolygonsExclusiveOr(*PolygonList.Polygons, *PolygonsToSubtract.Polygons, *PolygonListResult.Polygons)
480 Возвращает PolygonListResult
```

<a id="sym-648617"></a>

## __anon716a066a0311::ConvertJoinTypeEnum

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 486 · function

```
UE::Geometry::EPolygonOffsetJoinType __anon716a066a0311::ConvertJoinTypeEnum(EGeometryScriptPolyOffsetJoinType GeometryScriptJoinType)
```

AST · строки 486–501

```
488 Объявляет — using namespace UE::Geometry;
489 Выбор ветви — switch (GeometryScriptJoinType)
491   Ветка EGeometryScriptPolyOffsetJoinType::Square
492     Возвращает EPolygonOffsetJoinType::Square
493   Ветка EGeometryScriptPolyOffsetJoinType::Round
494     Возвращает EPolygonOffsetJoinType::Round
495   Ветка EGeometryScriptPolyOffsetJoinType::Miter
496     Возвращает EPolygonOffsetJoinType::Miter
497   Ветка default
498     Вызывает checkNoEntry()
500 Возвращает EPolygonOffsetJoinType::Square
```

<a id="sym-648618"></a>

## __anon716a066a0311::ConvertEndTypeEnum

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 504 · function

```
UE::Geometry::EPolygonOffsetEndType __anon716a066a0311::ConvertEndTypeEnum(EGeometryScriptPathOffsetEndType GeometryScriptEndType)
```

AST · строки 504–519

```
506 Объявляет — using namespace UE::Geometry;
507 Выбор ветви — switch (GeometryScriptEndType)
509   Ветка EGeometryScriptPathOffsetEndType::Butt
510     Возвращает EPolygonOffsetEndType::Butt
511   Ветка EGeometryScriptPathOffsetEndType::Square
512     Возвращает EPolygonOffsetEndType::Square
513   Ветка EGeometryScriptPathOffsetEndType::Round
514     Возвращает EPolygonOffsetEndType::Round
515   Ветка default
516     Вызывает checkNoEntry()
518 Возвращает EPolygonOffsetEndType::Square
```

<a id="sym-648619"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsOffset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 522 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsOffset(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptPolygonOffsetOptions OffsetOptions,double Offset,bool & bOperationSuccess,bool bCopyInputOnFailure)
```

AST · строки 522–538

```
525 Объявляет — using namespace UE::Geometry;
526 Объявляет — FGeometryScriptGeneralPolygonList PolygonListResult;
527 Вызывает PolygonListResult.Reset()
528 Если (!PolygonList.Polygons)
530   Возвращает PolygonListResult
532 Записывает в bOperationSuccess значение UE::Geometry::PolygonsOffset( Offset, *PolygonList.Polygons, *PolygonListResult.Polygons, bCopyInputOnFailure, OffsetOptions.MiterLimit, ConvertJoinTypeEnum(OffsetOptions.JoinType), OffsetOptions.bOffsetBothSides ? EPolygonOffsetEndType::Joined : EPolygonOffsetEndType::Polygon, OffsetOptions.MaximumStepsPerRadian, OffsetOptions.StepsPerRadianScale)
537 Возвращает PolygonListResult
```

<a id="sym-648620"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsOffsets

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 540 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsOffsets(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptPolygonOffsetOptions OffsetOptions,double FirstOffset,double SecondOffset,bool & bOperationSuccess,bool bCopyInputOnFailure)
```

AST · строки 540–556

```
543 Объявляет — using namespace UE::Geometry;
544 Объявляет — FGeometryScriptGeneralPolygonList PolygonListResult;
545 Вызывает PolygonListResult.Reset()
546 Если (!PolygonList.Polygons)
548   Возвращает PolygonListResult
550 Записывает в bOperationSuccess значение UE::Geometry::PolygonsOffsets( FirstOffset, SecondOffset, *PolygonList.Polygons, *PolygonListResult.Polygons, bCopyInputOnFailure, OffsetOptions.MiterLimit, ConvertJoinTypeEnum(OffsetOptions.JoinType), OffsetOptions.bOffsetBothSides ? EPolygonOffsetEndType::Joined : EPolygonOffsetEndType::Polygon, OffsetOptions.MaximumStepsPerRadian, OffsetOptions.StepsPerRadianScale)
555 Возвращает PolygonListResult
```

<a id="sym-648621"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsMorphologyOpen

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 558 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsMorphologyOpen(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptPolygonOffsetOptions OffsetOptions,double Offset,bool & bOperationSuccess,bool bCopyInputOnFailure)
```

AST · строки 558–566

```
561 Если (OffsetOptions.bOffsetBothSides)
563   Вызывает UE_LOGF(LogGeometry, Warning, "The polygons Morphology Open operation was called with 'Offset Both Sides' enabled; this is likely not intended.")
565 Возвращает PolygonsOffsets(PolygonList, OffsetOptions, -Offset, +Offset, bOperationSuccess, bCopyInputOnFailure)
```

<a id="sym-648622"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsMorphologyClose

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 568 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsMorphologyClose(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptPolygonOffsetOptions OffsetOptions,double Offset,bool & bOperationSuccess,bool bCopyInputOnFailure)
```

AST · строки 568–576

```
571 Если (OffsetOptions.bOffsetBothSides)
573   Вызывает UE_LOGF(LogGeometry, Warning, "The polygons Morphology Close operation was called with 'Offset Both Sides' enabled; this is likely not intended.")
575 Возвращает PolygonsOffsets(PolygonList, OffsetOptions, +Offset, -Offset, bOperationSuccess, bCopyInputOnFailure)
```

<a id="sym-648623"></a>

## UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonsFromPathOffset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 578 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonsFromPathOffset(TArray<FVector2D> Path,FGeometryScriptOpenPathOffsetOptions OffsetOptions,double Offset,bool & bOperationSuccess,bool bCopyInputOnFailure)
```

AST · строки 578–602

```
581 Объявляет — using namespace UE::Geometry;
582 Объявляет — FOffsetPolygon2d PolygonOffset;
583 Записывает в PolygonOffset.EndType значение ConvertEndTypeEnum(OffsetOptions.EndType)
584 Записывает в PolygonOffset.JoinType значение ConvertJoinTypeEnum(OffsetOptions.JoinType)
585 Записывает в PolygonOffset.MiterLimit значение OffsetOptions.MiterLimit
586 Записывает в PolygonOffset.MaxStepsPerRadian значение OffsetOptions.MaximumStepsPerRadian
587 Записывает в PolygonOffset.DefaultStepsPerRadianScale значение OffsetOptions.StepsPerRadianScale
588 Записывает в PolygonOffset.Offset значение Offset
589 Вызывает PolygonOffset.Polygons.Add(TArrayView<FVector2D>(Path.GetData(), Path.Num()))
590 Записывает в bOperationSuccess значение PolygonOffset.ComputeResult()
591 Объявляет — FGeometryScriptGeneralPolygonList PolygonListResult;
592 Вызывает PolygonListResult.Reset()
593 Если (!bOperationSuccess && bCopyInputOnFailure)
595   Вызывает PolygonListResult.Polygons->Emplace(FPolygon2d(Path))
597 Иначе
599   Записывает в *PolygonListResult.Polygons значение MoveTemp(PolygonOffset.Result)
601 Возвращает PolygonListResult
```

<a id="sym-648624"></a>

## UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonsFromOpenPolyPathsOffset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/PolygonFunctions.cpp, строка 604 · function

```
FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonsFromOpenPolyPathsOffset(TArray<FGeometryScriptPolyPath> PolyPaths,FGeometryScriptOpenPathOffsetOptions OffsetOptions,double Offset,bool & bOperationSuccess,bool bCopyInputOnFailure)
```

AST · строки 604–658

```
607 Объявляет — using namespace UE::Geometry;
608 Объявляет — FOffsetPolygon2d PolygonOffset;
609 Записывает в PolygonOffset.EndType значение ConvertEndTypeEnum(OffsetOptions.EndType)
610 Записывает в PolygonOffset.JoinType значение ConvertJoinTypeEnum(OffsetOptions.JoinType)
611 Записывает в PolygonOffset.MiterLimit значение OffsetOptions.MiterLimit
612 Записывает в PolygonOffset.MaxStepsPerRadian значение OffsetOptions.MaximumStepsPerRadian
613 Записывает в PolygonOffset.DefaultStepsPerRadianScale значение OffsetOptions.StepsPerRadianScale
615 Записывает в PolygonOffset.Offset значение Offset
617 Объявляет — TArray<FVector2D> AllPathPts;
618 Объявляет — TArray<int32> PathLens;
619 Вызывает PathLens.Reserve(PolyPaths.Num())
620 Цикл — for (int32 Idx = 0; Idx < PolyPaths.Num(); ++Idx)
622   Объявляет — const TSharedPtr<TArray<FVector>>& Path = PolyPaths[Idx].Path;
623   Если (Path.IsValid() && !Path->IsEmpty())
625     Объявляет — int32 PathLen = Path->Num();
626     Объявляет — int32 Start = AllPathPts.Num();
627     Цикл — for (int32 PathIdx = 0; PathIdx < PathLen; ++PathIdx)
629       Объявляет — const FVector& Pt = (*Path)[PathIdx];
630       Вызывает AllPathPts.Emplace(Pt.X, Pt.Y)
632     Вызывает PathLens.Add(PathLen)
635 Вызывает PolygonOffset.Polygons.Reserve(PathLens.Num())
636 Цикл — for (int32 Idx = 0, PathPtIdx = 0; Idx < PathLens.Num(); PathPtIdx += PathLens[Idx++])
638   Вызывает PolygonOffset.Polygons.Add(TArrayView<FVector2D>(AllPathPts.GetData() + PathPtIdx, PathLens[Idx]))
640 Записывает в bOperationSuccess значение PolygonOffset.ComputeResult()
641 Объявляет — FGeometryScriptGeneralPolygonList PolygonListResult;
642 Вызывает PolygonListResult.Reset()
643 Если (!bOperationSuccess && bCopyInputOnFailure)
645   Перебор — for (const FGeometryScriptPolyPath& Path : PolyPaths)
647     Если (Path.Path)
649       Вызывает PolygonListResult.Polygons->Emplace(FPolygon2d(*Path.Path))
653 Иначе
655   Записывает в *PolygonListResult.Polygons значение MoveTemp(PolygonOffset.Result)
657 Возвращает PolygonListResult
```

<a id="sym-648625"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::CreateDynamicMeshPool

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/SceneUtilityFunctions.cpp, строка 37 · function

```
UDynamicMeshPool * UGeometryScriptLibrary_SceneUtilityFunctions::CreateDynamicMeshPool()
```

AST · строки 37–40

```
39 Возвращает NewObject<UDynamicMeshPool>()
```

<a id="sym-648626"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::CopyMeshFromComponent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/SceneUtilityFunctions.cpp, строка 43 · function

```
UDynamicMesh * UGeometryScriptLibrary_SceneUtilityFunctions::CopyMeshFromComponent(USceneComponent * Component,UDynamicMesh * ToDynamicMesh,FGeometryScriptCopyMeshFromComponentOptions Options,bool bTransformToWorld,FTransform & LocalToWorld,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

AST · строки 43–97

```
52 Записывает в Outcome значение EGeometryScriptOutcomePins::Failure
54 Если (ToDynamicMesh == nullptr)
56   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyMeshFromComponent_InvalidInput", "CopyMeshFromComponent: ToDynamicMesh is Null"))
57   Возвращает ToDynamicMesh
60 Объявляет — UE::Conversion::FToMeshOptions ToMeshOptions;
61 Записывает в ToMeshOptions.bUseClosestLOD значение false
62 Записывает в ToMeshOptions.LODIndex значение Options.RequestedLOD.LODIndex
63 Объявляет — auto SafeConvertLODType = [](EGeometryScriptLODType GSLODType) -> UE::Conversion::EMeshLODType { switch (GSLODType) { case EGeometryScriptLODType::MaxAvailable: return UE::Conversion::EMeshLODType::MaxAvailable; case EGeometryScriptLODType::HiResSourceModel: return UE::Conversion::EMeshLODType::HiResSourceModel; case EGeometryScriptLODType::SourceModel: return UE::Conversion::EMeshLODType::SourceModel; case EGeometryScriptLODType::RenderData: return UE::Conversion::EMeshLODType::RenderData; } checkNoEntry(); return UE::Conversion::EMeshLODType::MaxAvailable; };
79 Записывает в ToMeshOptions.LODType значение SafeConvertLODType(Options.RequestedLOD.LODType)
80 Записывает в ToMeshOptions.bWantNormals значение Options.bWantNormals
81 Записывает в ToMeshOptions.bWantTangents значение Options.bWantTangents
82 Записывает в ToMeshOptions.bWantInstanceColors значение Options.bWantInstanceColors
83 Объявляет — UE::Geometry::FDynamicMesh3 NewMesh;
84 Объявляет — FText ErrorMessage;
85 Объявляет — bool bSuccess = UE::Conversion::SceneComponentToDynamicMesh(Component, ToMeshOptions, bTransformToWorld, NewMesh, LocalToWorld, ErrorMessage);
86 Если (bSuccess)
88   Вызывает ToDynamicMesh->SetMesh(MoveTemp(NewMesh))
89   Записывает в Outcome значение EGeometryScriptOutcomePins::Success
91 Иначе
93   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("CopyMeshFromComponent_ConversionError", "CopyMeshFromComponent Error: {0}"), ErrorMessage))
96 Возвращает ToDynamicMesh
```

<a id="sym-648627"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::CopyMeshFromComponent::__anond6eca9240102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/SceneUtilityFunctions.cpp, строка 64 · function

```
UE::Conversion::EMeshLODType UGeometryScriptLibrary_SceneUtilityFunctions::CopyMeshFromComponent::__anond6eca9240102(EGeometryScriptLODType GSLODType)
```

Лямбда AST · строки 64–78

```
63 Захват лямбды — []
65 Выбор ветви — switch (GSLODType)
67   Ветка EGeometryScriptLODType::MaxAvailable
68     Возвращает UE::Conversion::EMeshLODType::MaxAvailable
69   Ветка EGeometryScriptLODType::HiResSourceModel
70     Возвращает UE::Conversion::EMeshLODType::HiResSourceModel
71   Ветка EGeometryScriptLODType::SourceModel
72     Возвращает UE::Conversion::EMeshLODType::SourceModel
73   Ветка EGeometryScriptLODType::RenderData
74     Возвращает UE::Conversion::EMeshLODType::RenderData
76 Вызывает checkNoEntry()
77 Возвращает UE::Conversion::EMeshLODType::MaxAvailable
```

<a id="sym-648628"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::SetComponentMaterialList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/SceneUtilityFunctions.cpp, строка 101 · function

```
void UGeometryScriptLibrary_SceneUtilityFunctions::SetComponentMaterialList(UPrimitiveComponent * Component,const TArray<UMaterialInterface * > & MaterialList,UGeometryScriptDebug * Debug)
```

AST · строки 101–116

```
106 Если (Component == nullptr)
108   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SetComponentMaterialList_InvalidInput1", "SetComponentMaterialList: FromStaticMeshAsset is Null"))
109   Завершает вызов без значения
112 Цикл — for (int32 k = 0; k < MaterialList.Num(); ++k)
114   Вызывает Component->SetMaterial(k, MaterialList[k])
```

<a id="sym-648629"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::CopyCollisionMeshesFromObject

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/SceneUtilityFunctions.cpp, строка 121 · function

```
UDynamicMesh * UGeometryScriptLibrary_SceneUtilityFunctions::CopyCollisionMeshesFromObject(UObject * FromObject,UDynamicMesh * ToDynamicMesh,bool bTransformToWorld,FTransform & LocalToWorld,EGeometryScriptOutcomePins & Outcome,bool bUseComplexCollision,int SphereResolution,UGeometryScriptDebug * Debug)
```

AST · строки 121–226

```
131 Записывает в Outcome значение EGeometryScriptOutcomePins::Failure
133 Если (ToDynamicMesh == nullptr)
135   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyCollisionMeshesFromObject_InvalidInput", "CopyCollisionMeshesFromObject: ToDynamicMesh is Null"))
136   Возвращает ToDynamicMesh
139 Объявляет — FDynamicMesh3 AccumulatedMesh;
140 Вызывает ToDynamicMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { AccumulatedMesh.EnableMatchingAttributes(ReadMesh, true); })
146 Записывает в LocalToWorld значение FTransform::Identity
147 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(FromObject))
149   Записывает в LocalToWorld значение SceneComponent->GetComponentTransform()
152 Если (bUseComplexCollision)
155   Объявляет — IInterface_CollisionDataProvider* CollisionProvider = Cast<IInterface_CollisionDataProvider>(FromObject);
157   Если (!CollisionProvider || !CollisionProvider->ContainsPhysicsTriMeshData(true))
159     Если (USkeletalMeshComponent* SkeletalMeshComp = Cast<USkeletalMeshComponent>(FromObject))
161       Объявляет — USkeletalMesh* SkeletalMesh = SkeletalMeshComp->GetSkeletalMeshAsset();
162       Записывает в CollisionProvider значение Cast<IInterface_CollisionDataProvider>(SkeletalMesh)
164     Иначе
164       Если (UStaticMeshComponent* StaticMeshComp = Cast<UStaticMeshComponent>(FromObject))
166         Объявляет — UStaticMesh* StaticMesh = StaticMeshComp->GetStaticMesh();
167         Записывает в CollisionProvider значение Cast<IInterface_CollisionDataProvider>(StaticMesh)
171   Если (CollisionProvider == nullptr)
173     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyCollisionMeshesFromObject_NoCollisionProvider", "CopyCollisionMeshesFromObject: Complex Collision Provider is not available for this object type"))
174     Возвращает ToDynamicMesh
177   Объявляет — FTransformSequence3d Transforms;
178   Если (bTransformToWorld)
180     Вызывает Transforms.Append(LocalToWorld)
184   Объявляет — bool bFoundMeshErrors = false;
185   Вызывает UE::Geometry::ConvertComplexCollisionToMeshes(CollisionProvider, AccumulatedMesh, Transforms, bFoundMeshErrors, true, true)
187 Иначе
189   Объявляет — const UBodySetup* BodySetup = nullptr;
190   Если (UPrimitiveComponent* AnyComponent = Cast<UPrimitiveComponent>(FromObject))
192     Записывает в BodySetup значение AnyComponent->GetBodySetup()
194   Иначе
194     Если (const UStaticMesh* StaticMesh = Cast<UStaticMesh>(FromObject))
196       Записывает в BodySetup значение StaticMesh->GetBodySetup()
199   Если (BodySetup == nullptr)
201     Вызывает UE::Geometry::AppendWarning(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CopyCollisionMeshesFromObject_NoBodySetup", "CopyCollisionMeshesFromObject: BodySetup is null or Object type is not supported"))
202     Возвращает ToDynamicMesh
205   Объявляет — FTransformSequence3d Transforms;
206   Объявляет — FVector ExternalScale = FVector::OneVector;
207   Если (bTransformToWorld)
209     Записывает в ExternalScale значение LocalToWorld.GetScale3D()
210     Объявляет — FTransform WithoutScale = LocalToWorld;
211     Вызывает WithoutScale.SetScale3D(FVector::OneVector)
212     Вызывает Transforms.Append(WithoutScale)
215   Вызывает UE::Geometry::ConvertSimpleCollisionToMeshes(BodySetup->AggGeom, AccumulatedMesh, Transforms, SphereResolution, true, true, nullptr, false, ExternalScale)
218 Вызывает ToDynamicMesh->EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh = MoveTemp(AccumulatedMesh); })
223 Записывает в Outcome значение EGeometryScriptOutcomePins::Success
225 Возвращает ToDynamicMesh
```

<a id="sym-648630"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::CopyCollisionMeshesFromObject::__anond6eca9240202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/SceneUtilityFunctions.cpp, строка 141 · function

```
UGeometryScriptLibrary_SceneUtilityFunctions::CopyCollisionMeshesFromObject::__anond6eca9240202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [&]
142 Вызывает AccumulatedMesh.EnableMatchingAttributes(ReadMesh, true)
```

<a id="sym-648631"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::CopyCollisionMeshesFromObject::__anond6eca9240302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/SceneUtilityFunctions.cpp, строка 219 · function

```
UGeometryScriptLibrary_SceneUtilityFunctions::CopyCollisionMeshesFromObject::__anond6eca9240302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [&]
220 Записывает в EditMesh значение MoveTemp(AccumulatedMesh)
```

<a id="sym-648632"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::DetermineMeshOcclusion

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/SceneUtilityFunctions.cpp, строка 228 · function

```
void UGeometryScriptLibrary_SceneUtilityFunctions::DetermineMeshOcclusion(const TArray<UDynamicMesh * > & SourceMeshes,const TArray<FTransform> & SourceMeshTransforms,TArray<bool> & OutMeshIsHidden,const TArray<UDynamicMesh * > & TransparentMeshes,const TArray<FTransform> & TransparentMeshTransforms,TArray<bool> & OutTransparentMeshIsHidden,const TArray<UDynamicMesh * > & OccludeMeshes,const TArray<FTransform> & OccludeMeshTransforms,const FGeometryScriptDetermineMeshOcclusionOptions & OcclusionOptions,UGeometryScriptDebug * Debug)
```

AST · строки 228–290

```
240 Если (SourceMeshes.Num() != SourceMeshTransforms.Num())
242   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("DetermineMeshOcclusion_SourceArrayMismatch", "DetermineMeshOcclusion: SourceMeshes and SourceMeshTransforms arrays must have same length"))
243   Завершает вызов без значения
245 Если (OccludeMeshes.Num() != OccludeMeshTransforms.Num())
247   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("DetermineMeshOcclusion_OccludeArrayMismatch", "DetermineMeshOcclusion: OccludeMeshes and OccludeMeshTransforms arrays must have same length"))
248   Завершает вызов без значения
250 Если (TransparentMeshes.Num() != TransparentMeshTransforms.Num())
252   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("DetermineMeshOcclusion_TransparentArrayMismatch", "DetermineMeshOcclusion: TransparentMeshes and TransparentMeshTransforms arrays must have same length"))
253   Завершает вызов без значения
256 Объявляет — FDetectPerDynamicMeshExteriorVisibility Occlusion;
257 Объявляет — auto AddInstances = [](const TArray<UDynamicMesh*>& Meshes, const TArray<FTransform>& Transforms, TArray<FDetectPerDynamicMeshExteriorVisibility::FDynamicMeshInstance>& OutInstances) -> bool { for (int32 MeshIndex = 0; MeshIndex < Meshes.Num(); ++MeshIndex) { UDynamicMesh* Mesh = Meshes[MeshIndex]; if (!Mesh) { return false; } OutInstances.Emplace(Mesh->GetMeshPtr(), Transforms[MeshIndex]); } return true; };
270 Если (!AddInstances(SourceMeshes, SourceMeshTransforms, Occlusion.Instances))
272   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("DetermineMeshOcclusion_InvalidSourceMesh", "DetermineMeshOcclusion: SourceMeshes array contained null mesh"))
273   Завершает вызов без значения
275 Если (!AddInstances(OccludeMeshes, OccludeMeshTransforms, Occlusion.OccludeInstances))
277   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("DetermineMeshOcclusion_InvalidOccludeMesh", "DetermineMeshOcclusion: OccludeMeshes array contained null mesh"))
278   Завершает вызов без значения
280 Если (!AddInstances(TransparentMeshes, TransparentMeshTransforms, Occlusion.TransparentInstances))
282   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("DetermineMeshOcclusion_InvalidTransparentMesh", "DetermineMeshOcclusion: TransparentMeshes array contained null mesh"))
283   Завершает вызов без значения
285 Записывает в Occlusion.SamplingParameters.bDoubleSided значение OcclusionOptions.bDoubleSided
286 Записывает в Occlusion.SamplingParameters.SamplingDensity значение OcclusionOptions.SamplingDensity
287 Записывает в Occlusion.SamplingParameters.NumSearchDirections значение OcclusionOptions.NumSearchDirections
289 Вызывает Occlusion.ComputeHidden(OutMeshIsHidden, &OutTransparentMeshIsHidden)
```

<a id="sym-648633"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::DetermineMeshOcclusion::__anond6eca9240402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/SceneUtilityFunctions.cpp, строка 258 · function

```
bool UGeometryScriptLibrary_SceneUtilityFunctions::DetermineMeshOcclusion::__anond6eca9240402(const TArray<UDynamicMesh*>& Meshes, const TArray<FTransform>& Transforms, TArray<FDetectPerDynamicMeshExteriorVisibility::FDynamicMeshInstance>& OutInstances)
```

Лямбда AST · строки 258–269

```
257 Захват лямбды — []
259 Цикл — for (int32 MeshIndex = 0; MeshIndex < Meshes.Num(); ++MeshIndex)
261   Объявляет — UDynamicMesh* Mesh = Meshes[MeshIndex];
262   Если (!Mesh)
264     Возвращает false
266   Вызывает OutInstances.Emplace(Mesh->GetMeshPtr(), Transforms[MeshIndex])
268 Возвращает true
```

<a id="sym-648634"></a>

## UGeometryScriptLibrary_TransformFunctions::MakeTransformFromZAxis

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 20 · function

```
FTransform UGeometryScriptLibrary_TransformFunctions::MakeTransformFromZAxis(FVector Location,FVector ZAxis)
```

AST · строки 20–23

```
22 Возвращает FFrame3d(Location, ZAxis).ToFTransform()
```

<a id="sym-648635"></a>

## UGeometryScriptLibrary_TransformFunctions::MakeTransformFromAxes

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 26 · function

```
FTransform UGeometryScriptLibrary_TransformFunctions::MakeTransformFromAxes(FVector Location,FVector ZAxis,FVector TangentAxis,bool bTangentIsX)
```

AST · строки 26–40

```
32 Объявляет — FFrame3d Frame(Location, ZAxis);
34 Если (FMathd::Abs(ZAxis.Dot(TangentAxis)) < 0.999)
36   Вызывает Frame.ConstrainedAlignAxis( (bTangentIsX) ? 0 : 1, TangentAxis, Frame.Z())
39 Возвращает Frame.ToFTransform()
```

<a id="sym-648636"></a>

## UGeometryScriptLibrary_TransformFunctions::GetTransformAxisVector

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 42 · function

```
FVector UGeometryScriptLibrary_TransformFunctions::GetTransformAxisVector(FTransform Transform,EGeometryScriptAxis Axis)
```

AST · строки 42–51

```
44 Выбор ветви — switch(Axis)
46   Ветка EGeometryScriptAxis::X
46     Возвращает ((FQuaterniond)Transform.GetRotation()).AxisX()
47   Ветка EGeometryScriptAxis::Y
47     Возвращает ((FQuaterniond)Transform.GetRotation()).AxisY()
48   Ветка default
49   Ветка EGeometryScriptAxis::Z
49     Возвращает ((FQuaterniond)Transform.GetRotation()).AxisZ()
```

<a id="sym-648637"></a>

## UGeometryScriptLibrary_TransformFunctions::GetTransformAxisRay

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 53 · function

```
FRay UGeometryScriptLibrary_TransformFunctions::GetTransformAxisRay(FTransform Transform,EGeometryScriptAxis Axis)
```

AST · строки 53–62

```
55 Выбор ветви — switch(Axis)
57   Ветка EGeometryScriptAxis::X
57     Возвращает FRay( Transform.GetLocation(), ((FQuaterniond)Transform.GetRotation()).AxisX() )
58   Ветка EGeometryScriptAxis::Y
58     Возвращает FRay( Transform.GetLocation(), ((FQuaterniond)Transform.GetRotation()).AxisY() )
59   Ветка default
60   Ветка EGeometryScriptAxis::Z
60     Возвращает FRay( Transform.GetLocation(), ((FQuaterniond)Transform.GetRotation()).AxisZ() )
```

<a id="sym-648638"></a>

## UGeometryScriptLibrary_TransformFunctions::GetTransformAxisPlane

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 64 · function

```
FPlane UGeometryScriptLibrary_TransformFunctions::GetTransformAxisPlane(FTransform Transform,EGeometryScriptAxis Axis)
```

AST · строки 64–73

```
66 Выбор ветви — switch(Axis)
68   Ветка EGeometryScriptAxis::X
68     Возвращает FPlane( Transform.GetLocation(), ((FQuaterniond)Transform.GetRotation()).AxisX() )
69   Ветка EGeometryScriptAxis::Y
69     Возвращает FPlane( Transform.GetLocation(), ((FQuaterniond)Transform.GetRotation()).AxisY() )
70   Ветка default
71   Ветка EGeometryScriptAxis::Z
71     Возвращает FPlane( Transform.GetLocation(), ((FQuaterniond)Transform.GetRotation()).AxisZ() )
```

<a id="sym-648639"></a>

## UGeometryScriptLibrary_RayFunctions::MakeRayFromPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 76 · function

```
FRay UGeometryScriptLibrary_RayFunctions::MakeRayFromPoints(FVector A,FVector B)
```

AST · строки 76–84

```
78 Объявляет — FVector Direction(B-A);
79 Если (Normalize(Direction) < FMathf::Epsilon)
81   Записывает в Direction значение FVector(0,0,1)
83 Возвращает FRay(A, Direction, true)
```

<a id="sym-648640"></a>

## UGeometryScriptLibrary_RayFunctions::MakeRayFromPointDirection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 86 · function

```
FRay UGeometryScriptLibrary_RayFunctions::MakeRayFromPointDirection(FVector Origin,FVector Direction,bool bDirectionIsNormalized)
```

Возвращает результат FRay с аргументами Origin, Direction, bDirectionIsNormalized. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FRay(Origin, Direction, bDirectionIsNormalized)
```

<a id="sym-648641"></a>

## UGeometryScriptLibrary_RayFunctions::GetTransformedRay

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 91 · function

```
FRay UGeometryScriptLibrary_RayFunctions::GetTransformedRay(FRay Ray,FTransform TransformIn,bool bInvert)
```

AST · строки 91–95

```
93 Объявляет — FTransformSRT3d Transform(TransformIn);
94 Возвращает (bInvert) ? Transform.InverseTransformRay(Ray) : Transform.TransformRay(Ray)
```

<a id="sym-648642"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayPoint

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 97 · function

```
FVector UGeometryScriptLibrary_RayFunctions::GetRayPoint(FRay Ray,double Distance)
```

Возвращает результат Ray.PointAt с аргументами Distance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Ray.PointAt(Distance)
```

<a id="sym-648643"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayStartEnd

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 102 · function

```
void UGeometryScriptLibrary_RayFunctions::GetRayStartEnd(FRay Ray,double StartDistance,double EndDistance,FVector & StartPoint,FVector & EndPoint)
```

AST · строки 102–106

```
104 Записывает в StartPoint значение Ray.PointAt(StartDistance)
105 Записывает в EndPoint значение Ray.PointAt(EndDistance == 0 ? TNumericLimits<float>::Max() : EndDistance )
```

<a id="sym-648644"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayParameter

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 108 · function

```
double UGeometryScriptLibrary_RayFunctions::GetRayParameter(FRay Ray,FVector Point)
```

Возвращает результат Ray.GetParameter с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Ray.GetParameter(Point)
```

<a id="sym-648645"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayPointDistance

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 113 · function

```
double UGeometryScriptLibrary_RayFunctions::GetRayPointDistance(FRay Ray,FVector Point)
```

Возвращает результат Ray.Dist с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает Ray.Dist(Point)
```

<a id="sym-648646"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayClosestPoint

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 118 · function

```
FVector UGeometryScriptLibrary_RayFunctions::GetRayClosestPoint(FRay Ray,FVector Point)
```

Возвращает результат Ray.ClosestPoint с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает Ray.ClosestPoint(Point)
```

<a id="sym-648647"></a>

## UGeometryScriptLibrary_RayFunctions::GetRaySphereIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 123 · function

```
bool UGeometryScriptLibrary_RayFunctions::GetRaySphereIntersection(FRay Ray,FVector SphereCenter,double SphereRadius,double & Distance1,double & Distance2)
```

AST · строки 123–134

```
125 Записывает в Distance1 значение Distance2 = (double)TNumericLimits<float>::Max()
126 Объявляет — FLinearIntersection Intersection;
127 Объявляет — bool bIntersects = IntersectionUtil::RaySphereIntersection(Ray.Origin, Ray.Direction, SphereCenter, SphereRadius, Intersection);
128 Если (bIntersects)
130   Записывает в Distance1 значение Intersection.parameter.Min
131   Записывает в Distance2 значение (Intersection.numIntersections > 1) ? Intersection.parameter.Max : Intersection.parameter.Min
133 Возвращает bIntersects
```

<a id="sym-648648"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayBoxIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 136 · function

```
bool UGeometryScriptLibrary_RayFunctions::GetRayBoxIntersection(FRay Ray,FBox Box,double & HitDistance)
```

AST · строки 136–140

```
138 Записывает в HitDistance значение (double)TNumericLimits<float>::Max()
139 Возвращает FIntrRay3AxisAlignedBox3d::FindIntersection(Ray, FAxisAlignedBox3d(Box), HitDistance)
```

<a id="sym-648649"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayPlaneIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 142 · function

```
bool UGeometryScriptLibrary_RayFunctions::GetRayPlaneIntersection(FRay Ray,FPlane Plane,double & HitDistance)
```

AST · строки 142–154

```
144 Объявляет — const FVector PlaneNormal = FVector(Plane.X, Plane.Y, Plane.Z);
145 Объявляет — const FVector PlaneOrigin = PlaneNormal * Plane.W;
146 Объявляет — const double DirDotN = Ray.Direction.Dot(PlaneNormal);
147 Если (FMathd::Abs(DirDotN) > FMathd::ZeroTolerance)
149   Записывает в HitDistance значение (Plane.W - Ray.Origin.Dot(PlaneNormal)) / DirDotN
150   Возвращает true
152 Записывает в HitDistance значение 0
153 Возвращает false
```

<a id="sym-648650"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayLineClosestPoint

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 157 · function

```
double UGeometryScriptLibrary_RayFunctions::GetRayLineClosestPoint(FRay Ray,FVector LineOrigin,FVector LineDirection,double & RayParameter,FVector & RayPoint,double & LineParameter,FVector & LinePoint)
```

AST · строки 157–166

```
159 Объявляет — FDistLine3Ray3d Distance( FLine3d(LineOrigin, LineDirection), Ray );
160 Объявляет — double Dist = Distance.Get();
161 Записывает в RayParameter значение Distance.RayParameter
162 Записывает в RayPoint значение Distance.RayClosestPoint
163 Записывает в LineParameter значение Distance.LineParameter
164 Записывает в LinePoint значение Distance.LineClosestPoint
165 Возвращает Dist
```

<a id="sym-648651"></a>

## UGeometryScriptLibrary_RayFunctions::GetRaySegmentClosestPoint

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 168 · function

```
double UGeometryScriptLibrary_RayFunctions::GetRaySegmentClosestPoint(FRay Ray,FVector SegStartPoint,FVector SegEndPoint,double & RayParameter,FVector & RayPoint,FVector & SegPoint)
```

AST · строки 168–176

```
170 Объявляет — FDistRay3Segment3d Distance( Ray, FSegment3d(SegStartPoint, SegEndPoint) );
171 Объявляет — double Dist = Distance.Get();
172 Записывает в RayParameter значение Distance.RayParameter
173 Записывает в RayPoint значение Distance.RayClosestPoint
174 Записывает в SegPoint значение Distance.SegmentClosestPoint
175 Возвращает Dist
```

<a id="sym-648652"></a>

## UGeometryScriptLibrary_BoxFunctions::MakeBoxFromCenterSize

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 180 · function

```
FBox UGeometryScriptLibrary_BoxFunctions::MakeBoxFromCenterSize(FVector Center,FVector Dimensions)
```

AST · строки 180–184

```
182 Объявляет — FVector Extents( FMathd::Max(0, Dimensions.X * 0.5), FMathd::Max(0, Dimensions.Y * 0.5), FMathd::Max(0, Dimensions.Z * 0.5) );
183 Возвращает FBox(Center - Extents, Center + Extents)
```

<a id="sym-648653"></a>

## UGeometryScriptLibrary_BoxFunctions::MakeBoxFromCenterExtents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 186 · function

```
FBox UGeometryScriptLibrary_BoxFunctions::MakeBoxFromCenterExtents(FVector Center,FVector Extents)
```

Возвращает результат FBox с аргументами Center - Extents, Center + Extents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает FBox(Center - Extents, Center + Extents)
```

<a id="sym-648654"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxCenterSize

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 192 · function

```
void UGeometryScriptLibrary_BoxFunctions::GetBoxCenterSize(FBox Box,FVector & Center,FVector & Dimensions)
```

AST · строки 192–197

```
194 Объявляет — FVector Extents;
195 Вызывает Box.GetCenterAndExtents(Center, Extents)
196 Записывает в Dimensions значение 2.0 * Extents
```

<a id="sym-648655"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxCorner

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 199 · function

```
FVector UGeometryScriptLibrary_BoxFunctions::GetBoxCorner(FBox Box,int CornerIndex)
```

AST · строки 199–214

```
201 Записывает в CornerIndex значение FMath::Clamp(CornerIndex, 0, 7)
202 Выбор ветви — switch (CornerIndex) // matches Box.GetVertices()
204   Ветка default
205   Ветка 0
205     Возвращает Box.Min
206   Ветка 1
206     Возвращает FVector(Box.Min.X, Box.Min.Y, Box.Max.Z)
207   Ветка 2
207     Возвращает FVector(Box.Min.X, Box.Max.Y, Box.Min.Z)
208   Ветка 3
208     Возвращает FVector(Box.Max.X, Box.Min.Y, Box.Min.Z)
209   Ветка 4
209     Возвращает FVector(Box.Max.X, Box.Max.Y, Box.Min.Z)
210   Ветка 5
210     Возвращает FVector(Box.Max.X, Box.Min.Y, Box.Max.Z)
211   Ветка 6
211     Возвращает FVector(Box.Min.X, Box.Max.Y, Box.Max.Z)
212   Ветка 7
212     Возвращает Box.Max
```

<a id="sym-648656"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxFaceCenter

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 216 · function

```
FVector UGeometryScriptLibrary_BoxFunctions::GetBoxFaceCenter(FBox Box,int FaceIndex,FVector & FaceNormal)
```

AST · строки 216–230

```
218 Записывает в FaceIndex значение FMath::Clamp(FaceIndex, 0, 5)
219 Объявляет — FVector Center = 0.5 * (Box.Min + Box.Max);
220 Выбор ветви — switch (FaceIndex)
222   Ветка default
223   Ветка 0
223     Записывает в FaceNormal значение FVector(0, 0, -1)
223     Возвращает FVector(Center.X, Center.Y, Box.Min.Z)
224   Ветка 1
224     Записывает в FaceNormal значение FVector(0, 0, 1)
224     Возвращает FVector(Center.X, Center.Y, Box.Max.Z)
225   Ветка 2
225     Записывает в FaceNormal значение FVector(0, -1, 0)
225     Возвращает FVector(Center.X, Box.Min.Y, Center.Z)
226   Ветка 3
226     Записывает в FaceNormal значение FVector(0, 1, 0)
226     Возвращает FVector(Center.X, Box.Max.Y, Center.Z)
227   Ветка 4
227     Записывает в FaceNormal значение FVector(-1, 0, 0)
227     Возвращает FVector(Box.Min.X, Center.Y, Center.Z)
228   Ветка 5
228     Записывает в FaceNormal значение FVector(1, 0, 0)
228     Возвращает FVector(Box.Max.X, Center.Y, Center.Z)
```

<a id="sym-648657"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxVolumeArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 232 · function

```
void UGeometryScriptLibrary_BoxFunctions::GetBoxVolumeArea(FBox Box,double & Volume,double & SurfaceArea)
```

AST · строки 232–240

```
234 Объявляет — FVector Dimensions = Box.GetSize();
235 Объявляет — double AreaXY = Dimensions.X * Dimensions.Y;
236 Объявляет — double AreaXZ = Dimensions.X * Dimensions.Z;
237 Объявляет — double AreaYZ = Dimensions.Y * Dimensions.Z;
238 Записывает в SurfaceArea значение 2.0*AreaXY + 2.0*AreaXZ + 2.0*AreaYZ
239 Записывает в Volume значение Dimensions.X * Dimensions.Y * Dimensions.Z
```

<a id="sym-648658"></a>

## UGeometryScriptLibrary_BoxFunctions::GetExpandedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 242 · function

```
FBox UGeometryScriptLibrary_BoxFunctions::GetExpandedBox(FBox Box,FVector ExpandBy)
```

AST · строки 242–254

```
244 Объявляет — FBox Result = Box.ExpandBy(ExpandBy);
246 Цикл — for (int32 j = 0; j < 3; ++j)
248   Если (Result.Min[j] > Result.Max[j])
250     Записывает в Result.Min[j] значение Result.Max[j] = 0.5*(Box.Min[j] + Box.Max[j])
253 Возвращает Result
```

<a id="sym-648659"></a>

## UGeometryScriptLibrary_BoxFunctions::GetTransformedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 256 · function

```
FBox UGeometryScriptLibrary_BoxFunctions::GetTransformedBox(FBox Box,FTransform Transform)
```

Возвращает результат Box.TransformBy с аргументами Transform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает Box.TransformBy(Transform)
```

<a id="sym-648660"></a>

## UGeometryScriptLibrary_BoxFunctions::TestBoxBoxIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 262 · function

```
bool UGeometryScriptLibrary_BoxFunctions::TestBoxBoxIntersection(FBox Box1,FBox Box2)
```

Возвращает результат Box1.Intersect с аргументами Box2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает Box1.Intersect(Box2)
```

<a id="sym-648661"></a>

## UGeometryScriptLibrary_BoxFunctions::FindBoxBoxIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 268 · function

```
FBox UGeometryScriptLibrary_BoxFunctions::FindBoxBoxIntersection(FBox Box1,FBox Box2,bool & bIsIntersecting)
```

AST · строки 268–272

```
270 Записывает в bIsIntersecting значение Box1.Intersect(Box2)
271 Возвращает Box1.Overlap(Box2)
```

<a id="sym-648662"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxBoxDistance

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 274 · function

```
double UGeometryScriptLibrary_BoxFunctions::GetBoxBoxDistance(FBox Box1,FBox Box2)
```

AST · строки 274–278

```
276 Объявляет — double DistSqr = FMathd::Max(0.0, Box1.ComputeSquaredDistanceToBox(Box2));
277 Возвращает FMathd::Sqrt(DistSqr)
```

<a id="sym-648663"></a>

## UGeometryScriptLibrary_BoxFunctions::TestPointInsideBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 280 · function

```
bool UGeometryScriptLibrary_BoxFunctions::TestPointInsideBox(FBox Box,FVector Point,bool bConsiderOnBoxAsInside)
```

AST · строки 280–283

```
282 Возвращает (bConsiderOnBoxAsInside) ? Box.IsInsideOrOn(Point) : Box.IsInside(Point)
```

<a id="sym-648664"></a>

## UGeometryScriptLibrary_BoxFunctions::FindClosestPointOnBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 285 · function

```
FVector UGeometryScriptLibrary_BoxFunctions::FindClosestPointOnBox(FBox Box,FVector Point,bool & bIsInside)
```

AST · строки 285–289

```
287 Записывает в bIsInside значение Box.IsInside(Point)
288 Возвращает Box.GetClosestPointTo(Point)
```

<a id="sym-648665"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxPointDistance

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 291 · function

```
double UGeometryScriptLibrary_BoxFunctions::GetBoxPointDistance(FBox Box,FVector Point)
```

AST · строки 291–295

```
293 Объявляет — double DistSqr = FMathd::Max(0.0, Box.ComputeSquaredDistanceToPoint(Point));
294 Возвращает FMathd::Sqrt(DistSqr)
```

<a id="sym-648666"></a>

## UGeometryScriptLibrary_BoxFunctions::TestBoxSphereIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 297 · function

```
bool UGeometryScriptLibrary_BoxFunctions::TestBoxSphereIntersection(FBox Box,FVector SphereCenter,double SphereRadius)
```

Возвращает результат FMath::SphereAABBIntersection с аргументами SphereCenter, SphereRadius*SphereRadius, Box. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает FMath::SphereAABBIntersection(SphereCenter, SphereRadius*SphereRadius, Box)
```

<a id="sym-648667"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::MakeOrientedBoxFromBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 306 · function

```
FOrientedBox UGeometryScriptLibrary_OrientedBoxFunctions::MakeOrientedBoxFromBox(FBox Box,FTransform Transform)
```

AST · строки 306–320

```
308 Объявляет — FOrientedBox OrientedBox;
309 Объявляет — FVector BoxCenter, BoxExtents;
310 Вызывает Box.GetCenterAndExtents(BoxCenter, BoxExtents)
311 Записывает в OrientedBox.Center значение Transform.TransformPosition(BoxCenter)
312 Объявляет — FVector OrientedExtents = (Transform.GetScale3D() * BoxExtents).GetAbs();
313 Записывает в OrientedBox.ExtentX значение OrientedExtents.X
314 Записывает в OrientedBox.ExtentY значение OrientedExtents.Y
315 Записывает в OrientedBox.ExtentZ значение OrientedExtents.Z
316 Записывает в OrientedBox.AxisX значение Transform.GetUnitAxis(EAxis::X)
317 Записывает в OrientedBox.AxisY значение Transform.GetUnitAxis(EAxis::Y)
318 Записывает в OrientedBox.AxisZ значение Transform.GetUnitAxis(EAxis::Z)
319 Возвращает OrientedBox
```

<a id="sym-648668"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxOrientation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 322 · function

```
FRotator UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxOrientation(FOrientedBox Box)
```

AST · строки 322–325

```
324 Возвращает FRotator(FQuat(FQuaterniond(FMatrix3d(Box.AxisX, Box.AxisY, Box.AxisZ, false))))
```

<a id="sym-648669"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxCorner

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 328 · function

```
FVector UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxCorner(FOrientedBox Box,int CornerIndex)
```

AST · строки 328–353

```
330 Записывает в CornerIndex значение FMath::Clamp(CornerIndex, 0, 7)
333 Объявляет — auto GetCornerDirection = [](int32 CornerIndex) { switch (CornerIndex) { default: case 0: return FVector(-1.); case 1: return FVector(-1., -1., 1.); case 2: return FVector(-1., 1., -1.); case 3: return FVector(1., -1., -1.); case 4: return FVector(1., 1., -1.); case 5: return FVector(1., -1., 1.); case 6: return FVector(-1., 1., 1.); case 7: return FVector(1.); } };
348 Объявляет — FVector Directions = GetCornerDirection(CornerIndex);
349 Возвращает Box.Center + Box.AxisX * Box.ExtentX * Directions.X + Box.AxisY * Box.ExtentY * Directions.Y + Box.AxisZ * Box.ExtentZ * Directions.Z
```

<a id="sym-648670"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxCorner::__anon8c2248730102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 334 · function

```
UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxCorner::__anon8c2248730102(int32 CornerIndex)
```

Лямбда AST · строки 334–347

```
333 Захват лямбды — []
335 Выбор ветви — switch (CornerIndex)
337   Ветка default
338   Ветка 0
338     Возвращает FVector(-1.)
339   Ветка 1
339     Возвращает FVector(-1., -1., 1.)
340   Ветка 2
340     Возвращает FVector(-1., 1., -1.)
341   Ветка 3
341     Возвращает FVector(1., -1., -1.)
342   Ветка 4
342     Возвращает FVector(1., 1., -1.)
343   Ветка 5
343     Возвращает FVector(1., -1., 1.)
344   Ветка 6
344     Возвращает FVector(-1., 1., 1.)
345   Ветка 7
345     Возвращает FVector(1.)
```

<a id="sym-648671"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxFaceCenter

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 355 · function

```
FVector UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxFaceCenter(FOrientedBox Box,int FaceIndex,FVector & FaceNormal)
```

AST · строки 355–380

```
357 Записывает в FaceIndex значение FMath::Clamp(FaceIndex, 0, 5)
358 Выбор ветви — switch (FaceIndex)
360   Ветка default
361   Ветка 0
362     Записывает в FaceNormal значение -Box.AxisZ
363     Возвращает Box.Center + FaceNormal * Box.ExtentZ
364   Ветка 1
365     Записывает в FaceNormal значение Box.AxisZ
366     Возвращает Box.Center + FaceNormal * Box.ExtentZ
367   Ветка 2
368     Записывает в FaceNormal значение -Box.AxisY
369     Возвращает Box.Center + FaceNormal * Box.ExtentY
370   Ветка 3
371     Записывает в FaceNormal значение Box.AxisY
372     Возвращает Box.Center + FaceNormal * Box.ExtentY
373   Ветка 4
374     Записывает в FaceNormal значение -Box.AxisX
375     Возвращает Box.Center + FaceNormal * Box.ExtentX
376   Ветка 5
377     Записывает в FaceNormal значение Box.AxisX
378     Возвращает Box.Center + FaceNormal * Box.ExtentX
```

<a id="sym-648672"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxVolumeArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 382 · function

```
void UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxVolumeArea(FOrientedBox Box,double & Volume,double & SurfaceArea)
```

AST · строки 382–390

```
384 Объявляет — FVector Dimensions = FVector(Box.ExtentX, Box.ExtentY, Box.ExtentZ) * 2.;
385 Объявляет — double AreaXY = Dimensions.X * Dimensions.Y;
386 Объявляет — double AreaXZ = Dimensions.X * Dimensions.Z;
387 Объявляет — double AreaYZ = Dimensions.Y * Dimensions.Z;
388 Записывает в SurfaceArea значение 2.0 * AreaXY + 2.0 * AreaXZ + 2.0 * AreaYZ
389 Записывает в Volume значение Dimensions.X * Dimensions.Y * Dimensions.Z
```

<a id="sym-648673"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetExpandedOrientedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 392 · function

```
FOrientedBox UGeometryScriptLibrary_OrientedBoxFunctions::GetExpandedOrientedBox(FOrientedBox Box,FVector ExpandBy,double MinExtent)
```

AST · строки 392–402

```
395 Записывает в MinExtent значение FMath::Max(0, MinExtent)
398 Записывает в Box.ExtentX значение FMath::Max(MinExtent, Box.ExtentX + ExpandBy.X)
399 Записывает в Box.ExtentY значение FMath::Max(MinExtent, Box.ExtentY + ExpandBy.Y)
400 Записывает в Box.ExtentZ значение FMath::Max(MinExtent, Box.ExtentZ + ExpandBy.Z)
401 Возвращает Box
```

<a id="sym-648674"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetTransformedOrientedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 404 · function

```
FOrientedBox UGeometryScriptLibrary_OrientedBoxFunctions::GetTransformedOrientedBox(FOrientedBox OrientedBox,FTransform Transform)
```

AST · строки 404–416

```
406 Объявляет — FOrientedBox Result;
407 Записывает в Result.Center значение Transform.TransformPosition(OrientedBox.Center)
408 Объявляет — FVector ScaledExtents = (Transform.GetScale3D() * FVector(OrientedBox.ExtentX, OrientedBox.ExtentY, OrientedBox.ExtentZ)).GetAbs();
409 Записывает в Result.ExtentX значение ScaledExtents.X
410 Записывает в Result.ExtentY значение ScaledExtents.Y
411 Записывает в Result.ExtentZ значение ScaledExtents.Z
412 Записывает в Result.AxisX значение Transform.TransformVectorNoScale(OrientedBox.AxisX)
413 Записывает в Result.AxisY значение Transform.TransformVectorNoScale(OrientedBox.AxisY)
414 Записывает в Result.AxisZ значение Transform.TransformVectorNoScale(OrientedBox.AxisZ)
415 Возвращает Result
```

<a id="sym-648675"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::ConvertOrientedBoxToAxisAlignedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 418 · function

```
FBox UGeometryScriptLibrary_OrientedBoxFunctions::ConvertOrientedBoxToAxisAlignedBox(FOrientedBox Box)
```

AST · строки 418–437

```
420 Объявляет — FBox Result;
422 Объявляет — FVector Size = FVector(Box.ExtentX, Box.ExtentY, Box.ExtentZ) * 2.;
423 Объявляет — FVector Corners[8];
424 Записывает в Corners[0] значение Box.Center - Box.AxisX * Box.ExtentX - Box.AxisY * Box.ExtentY - Box.ExtentZ * Box.AxisZ
425 Записывает в Corners[7] значение Box.Center + Box.AxisX * Box.ExtentX + Box.AxisY * Box.ExtentY + Box.ExtentZ * Box.AxisZ
426 Записывает в Corners[1] значение Corners[0] + Size.Z * Box.AxisZ
427 Записывает в Corners[2] значение Corners[0] + Size.Y * Box.AxisY
428 Записывает в Corners[3] значение Corners[0] + Size.X * Box.AxisX
429 Записывает в Corners[4] значение Corners[7] - Size.X * Box.AxisX
430 Записывает в Corners[5] значение Corners[7] - Size.Y * Box.AxisY
431 Записывает в Corners[6] значение Corners[7] - Size.Z * Box.AxisZ
432 Цикл — for (int32 Idx = 0; Idx < 8; ++Idx)
434   Обновляет Result операцией += с Corners[Idx]
436 Возвращает Result
```

<a id="sym-648676"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::TestPointInsideOrOnOrientedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 439 · function

```
bool UGeometryScriptLibrary_OrientedBoxFunctions::TestPointInsideOrOnOrientedBox(FOrientedBox Box,FVector Point)
```

AST · строки 439–443

```
441 Объявляет — UE::Geometry::FOrientedBox3d OBox(Box);
442 Возвращает OBox.Contains(Point)
```

<a id="sym-648677"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::FindClosestPointOnOrientedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 445 · function

```
FVector UGeometryScriptLibrary_OrientedBoxFunctions::FindClosestPointOnOrientedBox(FOrientedBox Box,FVector Point,bool & bIsInside)
```

AST · строки 445–450

```
447 Объявляет — UE::Geometry::FOrientedBox3d OBox(Box);
448 Записывает в bIsInside значение OBox.Contains(Point)
449 Возвращает OBox.ClosestPoint(Point)
```

<a id="sym-648678"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::TestOrientedBoxOrientedBoxIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 452 · function

```
bool UGeometryScriptLibrary_OrientedBoxFunctions::TestOrientedBoxOrientedBoxIntersection(FOrientedBox Box1,FOrientedBox Box2)
```

AST · строки 452–456

```
454 Объявляет — UE::Geometry::FOrientedBox3d OBox1(Box1), OBox2(Box2);
455 Возвращает OBox1.Intersects(OBox2)
```

<a id="sym-648679"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::TestBoxOrientedBoxIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/ShapeFunctions.cpp, строка 458 · function

```
bool UGeometryScriptLibrary_OrientedBoxFunctions::TestBoxOrientedBoxIntersection(FBox Box1,FOrientedBox OrientedBox2)
```

AST · строки 458–463

```
460 Объявляет — UE::Geometry::FOrientedBox3d OBox2(OrientedBox2);
461 Объявляет — UE::Geometry::FAxisAlignedBox3d ABox1(Box1);
462 Возвращает OBox2.Intersects(ABox1)
```

<a id="sym-648680"></a>

## UE::Geometry::__anon84ab16710111::SampleImageBuilderAtUVPositions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/TextureMapFunctions.cpp, строка 22 · function

```
void UE::Geometry::__anon84ab16710111::SampleImageBuilderAtUVPositions(const TImageBuilder<FVector4f> & ImageData,const FGeometryScriptUVList & UVList,const FGeometryScriptSampleTextureOptions & SampleOptions,FGeometryScriptColorList & ColorList)
```

AST · строки 22–63

```
28 Вызывает ColorList.Reset()
29 Если (UVList.List.IsValid() == false || UVList.List->Num() == 0)
31   Завершает вызов без значения
34 Объявляет — const TArray<FVector2D>& UVs = *UVList.List;
35 Объявляет — int32 NumUVs = UVs.Num();
37 Объявляет — TArray<FLinearColor>& Colors = *ColorList.List;
38 Вызывает Colors.SetNumUninitialized(NumUVs)
40 Цикл — for (int32 k = 0; k < NumUVs; ++k)
42   Объявляет — FVector2d UV = UVs[k];
45   Записывает в UV значение UV * SampleOptions.UVScale + SampleOptions.UVOffset
47   Объявляет — FVector4f InterpValue;
48   Если (SampleOptions.bWrap)
50     Объявляет — constexpr EImageTilingMethod TilingMethod = EImageTilingMethod::Wrap;
51     Записывает в InterpValue значение (SampleOptions.SamplingMethod == EGeometryScriptPixelSamplingMethod::Bilinear) ? ImageData.BilinearSampleUV<double, TilingMethod>(UV, FVector4f::Zero()) : ImageData.NearestSampleUV<TilingMethod>(UV)
54   Иначе
56     Объявляет — constexpr EImageTilingMethod TilingMethod = EImageTilingMethod::Clamp;
57     Записывает в InterpValue значение (SampleOptions.SamplingMethod == EGeometryScriptPixelSamplingMethod::Bilinear) ? ImageData.BilinearSampleUV<double, TilingMethod>(UV, FVector4f::Zero()) : ImageData.NearestSampleUV<TilingMethod>(UV)
61   Записывает в Colors[k] значение (FLinearColor)InterpValue
```

<a id="sym-648681"></a>

## UGeometryScriptLibrary_TextureMapFunctions::SampleTexture2DAtUVPositions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/TextureMapFunctions.cpp, строка 68 · function

```
void UGeometryScriptLibrary_TextureMapFunctions::SampleTexture2DAtUVPositions(FGeometryScriptUVList UVList,UTexture2D * TextureAsset,FGeometryScriptSampleTextureOptions SampleOptions,FGeometryScriptColorList & ColorList,UGeometryScriptDebug * Debug)
```

AST · строки 68–89

```
75 Если (TextureAsset == nullptr)
77   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SampleTexture2DAtUVPositions_InvalidInput2", "SampleTexture2DAtUVPositions: Texture is Null"))
78   Завершает вызов без значения
81 Объявляет — TImageBuilder<FVector4f> ImageData;
82 Если (UE::AssetUtils::ReadTexture(TextureAsset, ImageData, false) == false)
84   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("SampleTexture2DAtUVPositions_TexReadFailed", "SampleTexture2DAtUVPositions: Error reading source texture data. If using this function at Runtime, The Compression Settings type on the UTexture2D Asset must be set to VectorDisplacementmap (RGBA8)."))
85   Завершает вызов без значения
88 Вызывает SampleImageBuilderAtUVPositions(ImageData, UVList, SampleOptions, ColorList)
```

<a id="sym-648682"></a>

## UGeometryScriptLibrary_TextureMapFunctions::SampleTextureRenderTarget2DAtUVPositions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/TextureMapFunctions.cpp, строка 92 · function

```
void UGeometryScriptLibrary_TextureMapFunctions::SampleTextureRenderTarget2DAtUVPositions(FGeometryScriptUVList UVList,UTextureRenderTarget2D * Texture,FGeometryScriptSampleTextureOptions SampleOptions,FGeometryScriptColorList & ColorList,UGeometryScriptDebug * Debug)
```

AST · строки 92–125

```
99 Если (Texture == nullptr)
101   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("SampleTextureRenderTarget2DAtUVPositions_InvalidInput", "SampleTextureRenderTarget2DAtUVPositions: Texture is Null"))
102   Завершает вызов без значения
105 Объявляет — FTextureRenderTargetResource* RenderTargetResource = Texture->GameThread_GetRenderTargetResource();
106 Если (RenderTargetResource == nullptr)
108   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("SampleTextureRenderTarget2DAtUVPositions_NullResource", "SampleTextureRenderTarget2DAtUVPositions: Render target resource is Null"))
109   Завершает вызов без значения
112 Объявляет — FReadSurfaceDataFlags ReadSurfaceDataFlags(RCM_MinMax);
113 Вызывает ReadSurfaceDataFlags.SetLinearToGamma(false)
115 Объявляет — TImageBuilder<FVector4f> ImageData;
116 Вызывает ImageData.SetDimensions(FImageDimensions(Texture->SizeX, Texture->SizeY))
117 Объявляет — FLinearColor* Buffer = reinterpret_cast<FLinearColor*>(ImageData.GetImageBuffer().GetData());
118 Если (RenderTargetResource->ReadLinearColorPixelsPtr(Buffer, ReadSurfaceDataFlags, FIntRect(0, 0, Texture->SizeX, Texture->SizeY)) == false)
120   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("SampleTextureRenderTarget2DAtUVPositions_GpuReadFailed", "SampleTextureRenderTarget2DAtUVPositions: Error reading texture data from the GPU."))
121   Завершает вызов без значения
124 Вызывает SampleImageBuilderAtUVPositions(ImageData, UVList, SampleOptions, ColorList)
```

<a id="sym-648683"></a>

## VectorMathFunctionsLocal::UnaryListToListOp

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 25 · function

```
EListOpResultCode VectorMathFunctionsLocal::UnaryListToListOp(const ListType1 & List1,ListTypeOut & OutputList,Func OperationFunc)
```

AST · строки 25–52

```
27 Если (List1.List.IsValid() == false)
29   Возвращает EListOpResultCode::DifferentSizes
32 Объявляет — const auto& Array1 = *List1.List;
33 Объявляет — int32 N = Array1.Num();
36 Если (OutputList.List.IsValid() == false)
38   Вызывает OutputList.Reset()
40 Объявляет — auto& OutputArray = *OutputList.List;
41 Если ( OutputArray.Num() != N )
43   Вызывает OutputArray.SetNumUninitialized(N)
46 Цикл — for (int32 k = 0; k < N; ++k)
48   Записывает в OutputArray[k] значение OperationFunc(Array1[k])
51 Возвращает EListOpResultCode::Success
```

<a id="sym-648684"></a>

## VectorMathFunctionsLocal::BinaryListToListOp

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 57 · function

```
EListOpResultCode VectorMathFunctionsLocal::BinaryListToListOp(const ListType1 & List1,const ListType2 & List2,ListType3 & OutputList,Func OperationFunc)
```

AST · строки 57–86

```
59 Если (List1.List.IsValid() == false || List2.List.IsValid() == false || List1.List->Num() != List2.List->Num() )
61   Возвращает EListOpResultCode::DifferentSizes
64 Объявляет — const auto& Array1 = *List1.List;
65 Объявляет — const auto& Array2 = *List2.List;
66 Объявляет — int32 N = Array1.Num();
69 Если (OutputList.List.IsValid() == false)
71   Вызывает OutputList.Reset()
73 Объявляет — auto& OutputArray = *OutputList.List;
74 Если ( OutputArray.Num() != N )
76   Вызывает OutputArray.SetNumUninitialized(N)
80 Цикл — for (int32 k = 0; k < N; ++k)
82   Записывает в OutputArray[k] значение OperationFunc(Array1[k], Array2[k])
85 Возвращает EListOpResultCode::Success
```

<a id="sym-648685"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 93 · function

```
FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::VectorLength(FGeometryScriptVectorList VectorList)
```

AST · строки 93–104

```
95 Объявляет — FGeometryScriptScalarList ResultList;
96 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::UnaryListToListOp( VectorList, ResultList, [&](const FVector& Vector) { return Vector.Length(); } );
99 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
101   Вызывает UE_LOGF(LogGeometry, Warning, "VectorLength: VectorList is empty")
103 Возвращает ResultList
```

<a id="sym-648686"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorLength::__anonbdec7f9f0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 98 · function

```
UGeometryScriptLibrary_VectorMathFunctions::VectorLength::__anonbdec7f9f0102(const FVector& Vector)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [&]
98 Возвращает Vector.Length()
```

<a id="sym-648687"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorDot

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 107 · function

```
FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::VectorDot(FGeometryScriptVectorList VectorListA,FGeometryScriptVectorList VectorListB)
```

AST · строки 107–118

```
109 Объявляет — FGeometryScriptScalarList ResultList;
110 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::BinaryListToListOp( VectorListA, VectorListB, ResultList, [&](const FVector& VectorA, const FVector& VectorB) { return FVector::DotProduct(VectorA, VectorB); } );
113 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
115   Вызывает UE_LOGF(LogGeometry, Warning, "VectorDot: Vector lists have different sizes")
117 Возвращает ResultList
```

<a id="sym-648688"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorDot::__anonbdec7f9f0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 112 · function

```
UGeometryScriptLibrary_VectorMathFunctions::VectorDot::__anonbdec7f9f0202(const FVector& VectorA, const FVector& VectorB)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [&]
112 Возвращает FVector::DotProduct(VectorA, VectorB)
```

<a id="sym-648689"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorCross

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 121 · function

```
FGeometryScriptVectorList UGeometryScriptLibrary_VectorMathFunctions::VectorCross(FGeometryScriptVectorList VectorListA,FGeometryScriptVectorList VectorListB)
```

AST · строки 121–132

```
123 Объявляет — FGeometryScriptVectorList ResultList;
124 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::BinaryListToListOp( VectorListA, VectorListB, ResultList, [&](const FVector& VectorA, const FVector& VectorB) { return FVector::CrossProduct(VectorA, VectorB); } );
127 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
129   Вызывает UE_LOGF(LogGeometry, Warning, "VectorCross: Vector lists have different sizes")
131 Возвращает ResultList
```

<a id="sym-648690"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorCross::__anonbdec7f9f0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 126 · function

```
UGeometryScriptLibrary_VectorMathFunctions::VectorCross::__anonbdec7f9f0302(const FVector& VectorA, const FVector& VectorB)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [&]
126 Возвращает FVector::CrossProduct(VectorA, VectorB)
```

<a id="sym-648691"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorNormalizeInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 136 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::VectorNormalizeInPlace(FGeometryScriptVectorList & VectorList,FVector SetOnFailure)
```

AST · строки 136–146

```
138 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::UnaryListToListOp( VectorList, VectorList, [&](const FVector& Vec) { return Vec.GetSafeNormal(UE_SMALL_NUMBER, SetOnFailure); } );
142 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
144   Вызывает UE_LOGF(LogGeometry, Warning, "VectorNormalizeInPlace: VectorList is empty")
```

<a id="sym-648692"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorNormalizeInPlace::__anonbdec7f9f0402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 139 · function

```
UGeometryScriptLibrary_VectorMathFunctions::VectorNormalizeInPlace::__anonbdec7f9f0402(const FVector& Vec)
```

Лямбда AST · строки 139–141

```
139 Захват лямбды — [&]
140 Возвращает Vec.GetSafeNormal(UE_SMALL_NUMBER, SetOnFailure)
```

<a id="sym-648693"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorTransformInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 148 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::VectorTransformInPlace(FGeometryScriptVectorList & VectorList,FTransform Transform,bool bAsPosition)
```

AST · строки 148–170

```
150 Если (!VectorList.List.IsValid())
152   Вызывает UE_LOGF(LogGeometry, Warning, "VectorTransformInPlace: VectorList is empty")
153   Завершает вызов без значения
155 Если (bAsPosition)
157   Перебор — for (FVector& V : *VectorList.List)
159     Записывает в V значение Transform.TransformPosition(V)
162 Иначе
164   Перебор — for (FVector& V : *VectorList.List)
166     Записывает в V значение Transform.TransformVector(V)
```

<a id="sym-648694"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorInverseTransformInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 172 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::VectorInverseTransformInPlace(FGeometryScriptVectorList & VectorList,FTransform Transform,bool bAsPosition)
```

AST · строки 172–193

```
174 Если (!VectorList.List.IsValid())
176   Вызывает UE_LOGF(LogGeometry, Warning, "VectorInverseTransformInPlace: VectorList is empty")
177   Завершает вызов без значения
179 Если (bAsPosition)
181   Перебор — for (FVector& V : *VectorList.List)
183     Записывает в V значение Transform.InverseTransformPosition(V)
186 Иначе
188   Перебор — for (FVector& V : *VectorList.List)
190     Записывает в V значение Transform.InverseTransformVector(V)
```

<a id="sym-648695"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorPlaneProjectInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 195 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::VectorPlaneProjectInPlace(FGeometryScriptVectorList & VectorList,FPlane Plane)
```

AST · строки 195–206

```
197 Если (!VectorList.List.IsValid())
199   Вызывает UE_LOGF(LogGeometry, Warning, "VectorPlaneProjectInPlace: VectorList is empty")
200   Завершает вызов без значения
202 Перебор — for (FVector& V : *VectorList.List)
204   Записывает в V значение FVector::PointPlaneProject(V, Plane)
```

<a id="sym-648696"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorBlend

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 210 · function

```
FGeometryScriptVectorList UGeometryScriptLibrary_VectorMathFunctions::VectorBlend(FGeometryScriptVectorList VectorListA,FGeometryScriptVectorList VectorListB,double ConstantA,double ConstantB)
```

AST · строки 210–221

```
212 Объявляет — FGeometryScriptVectorList ResultList;
213 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::BinaryListToListOp( VectorListA, VectorListB, ResultList, [&](const FVector& VectorA, const FVector& VectorB) { return ConstantA*VectorA + ConstantB*VectorB; } );
216 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
218   Вызывает UE_LOGF(LogGeometry, Warning, "VectorBlend: Vector lists have different sizes")
220 Возвращает ResultList
```

<a id="sym-648697"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorBlend::__anonbdec7f9f0502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 215 · function

```
UGeometryScriptLibrary_VectorMathFunctions::VectorBlend::__anonbdec7f9f0502(const FVector& VectorA, const FVector& VectorB)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [&]
215 Возвращает ConstantA*VectorA + ConstantB*VectorB
```

<a id="sym-648698"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorBlendInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 223 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::VectorBlendInPlace(FGeometryScriptVectorList VectorListA,FGeometryScriptVectorList & VectorListB,double ConstantA,double ConstantB)
```

AST · строки 223–232

```
225 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::BinaryListToListOp( VectorListA, VectorListB, VectorListB, [&](const FVector& VectorA, const FVector& VectorB) { return ConstantA*VectorA + ConstantB*VectorB; } );
228 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
230   Вызывает UE_LOGF(LogGeometry, Warning, "VectorBlendInPlace: Vector lists have different sizes")
```

<a id="sym-648699"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorBlendInPlace::__anonbdec7f9f0602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 227 · function

```
UGeometryScriptLibrary_VectorMathFunctions::VectorBlendInPlace::__anonbdec7f9f0602(const FVector& VectorA, const FVector& VectorB)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [&]
227 Возвращает ConstantA*VectorA + ConstantB*VectorB
```

<a id="sym-648700"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiply

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 236 · function

```
FGeometryScriptVectorList UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiply(FGeometryScriptScalarList ScalarList,FGeometryScriptVectorList VectorList,double ScalarMultiplier)
```

AST · строки 236–247

```
238 Объявляет — FGeometryScriptVectorList ResultList;
239 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::BinaryListToListOp( ScalarList, VectorList, ResultList, [&](double Scalar, const FVector& Vector) { return (FVector::FReal)(Scalar * ScalarMultiplier) * Vector; } );
242 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
244   Вызывает UE_LOGF(LogGeometry, Warning, "ScalarVectorMultiply: Scalar and Vector lists have different sizes")
246 Возвращает ResultList
```

<a id="sym-648701"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiply::__anonbdec7f9f0702

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 241 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiply::__anonbdec7f9f0702(double Scalar, const FVector& Vector)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [&]
241 Возвращает (FVector::FReal)(Scalar * ScalarMultiplier) * Vector
```

<a id="sym-648702"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiplyInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 249 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiplyInPlace(FGeometryScriptScalarList ScalarList,FGeometryScriptVectorList & VectorList,double ScalarMultiplier)
```

AST · строки 249–258

```
251 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::BinaryListToListOp( ScalarList, VectorList, VectorList, [&](double Scalar, const FVector& Vector) { return (FVector::FReal)(Scalar * ScalarMultiplier) * Vector; } );
254 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
256   Вызывает UE_LOGF(LogGeometry, Warning, "ScalarVectorMultiplyInPlace: Scalar and Vector lists have different sizes")
```

<a id="sym-648703"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiplyInPlace::__anonbdec7f9f0802

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 253 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiplyInPlace::__anonbdec7f9f0802(double Scalar, const FVector& Vector)
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — [&]
253 Возвращает (FVector::FReal)(Scalar * ScalarMultiplier) * Vector
```

<a id="sym-648704"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiply

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 261 · function

```
FGeometryScriptVectorList UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiply(double Constant,FGeometryScriptVectorList VectorList)
```

AST · строки 261–272

```
263 Объявляет — FGeometryScriptVectorList ResultList;
264 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::UnaryListToListOp( VectorList, ResultList, [&](const FVector& Vector) { return (FVector::FReal)(Constant) * Vector; } );
267 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
269   Вызывает UE_LOGF(LogGeometry, Warning, "ConstantVectorMultiply: VectorList is empty")
271 Возвращает ResultList
```

<a id="sym-648705"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiply::__anonbdec7f9f0902

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 266 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiply::__anonbdec7f9f0902(const FVector& Vector)
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — [&]
266 Возвращает (FVector::FReal)(Constant) * Vector
```

<a id="sym-648706"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiplyInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 274 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiplyInPlace(double Constant,FGeometryScriptVectorList & VectorList)
```

AST · строки 274–283

```
276 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::UnaryListToListOp( VectorList, VectorList, [&](const FVector& Vector) { return (FVector::FReal)(Constant) * Vector; } );
279 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
281   Вызывает UE_LOGF(LogGeometry, Warning, "ConstantVectorMultiplyInPlace: VectorList is empty")
```

<a id="sym-648707"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiplyInPlace::__anonbdec7f9f0a02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 278 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiplyInPlace::__anonbdec7f9f0a02(const FVector& Vector)
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [&]
278 Возвращает (FVector::FReal)(Constant) * Vector
```

<a id="sym-648708"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorToScalar

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 286 · function

```
FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::VectorToScalar(FGeometryScriptVectorList VectorList,double ConstantX,double ConstantY,double ConstantZ)
```

AST · строки 286–297

```
288 Объявляет — FGeometryScriptScalarList ResultList;
289 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::UnaryListToListOp( VectorList, ResultList, [&](const FVector& Vector) { return ConstantX*Vector.X + ConstantY*Vector.Y + ConstantZ*Vector.Z; } );
292 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
294   Вызывает UE_LOGF(LogGeometry, Warning, "VectorToScalar: VectorList is empty")
296 Возвращает ResultList
```

<a id="sym-648709"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorToScalar::__anonbdec7f9f0b02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 291 · function

```
UGeometryScriptLibrary_VectorMathFunctions::VectorToScalar::__anonbdec7f9f0b02(const FVector& Vector)
```

Лямбда AST · строки 291–291

```
291 Захват лямбды — [&]
291 Возвращает ConstantX*Vector.X + ConstantY*Vector.Y + ConstantZ*Vector.Z
```

<a id="sym-648710"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarInvert

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 302 · function

```
FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::ScalarInvert(FGeometryScriptScalarList ScalarList,double Numerator,double SetOnFailure,double Epsilon)
```

AST · строки 302–313

```
304 Объявляет — FGeometryScriptScalarList ResultList;
305 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::UnaryListToListOp( ScalarList, ResultList, [&](const double& Scalar) { return (FMathd::Abs(Scalar) > Epsilon) ? (Numerator / Scalar) : SetOnFailure; } );
308 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
310   Вызывает UE_LOGF(LogGeometry, Warning, "ScalarInvert: Scalar lists have different sizes")
312 Возвращает ResultList
```

<a id="sym-648711"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarInvert::__anonbdec7f9f0c02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 307 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ScalarInvert::__anonbdec7f9f0c02(const double& Scalar)
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — [&]
307 Возвращает (FMathd::Abs(Scalar) > Epsilon) ? (Numerator / Scalar) : SetOnFailure
```

<a id="sym-648712"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarInvertInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 315 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::ScalarInvertInPlace(FGeometryScriptScalarList & ScalarList,double Numerator,double SetOnFailure,double Epsilon)
```

AST · строки 315–324

```
317 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::UnaryListToListOp( ScalarList, ScalarList, [&](const double& Scalar) { return (FMathd::Abs(Scalar) > Epsilon) ? (Numerator / Scalar) : SetOnFailure; } );
320 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
322   Вызывает UE_LOGF(LogGeometry, Warning, "ScalarInvertInPlace: ScalarList is empty")
```

<a id="sym-648713"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarInvertInPlace::__anonbdec7f9f0d02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 319 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ScalarInvertInPlace::__anonbdec7f9f0d02(const double& Scalar)
```

Лямбда AST · строки 319–319

```
319 Захват лямбды — [&]
319 Возвращает (FMathd::Abs(Scalar) > Epsilon) ? (Numerator / Scalar) : SetOnFailure
```

<a id="sym-648714"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarBlend

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 327 · function

```
FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::ScalarBlend(FGeometryScriptScalarList ScalarListA,FGeometryScriptScalarList ScalarListB,double ConstantA,double ConstantB)
```

AST · строки 327–338

```
329 Объявляет — FGeometryScriptScalarList ResultList;
330 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::BinaryListToListOp( ScalarListA, ScalarListB, ResultList, [&](const double& ScalarA, const double& ScalarB) { return ConstantA*ScalarA + ConstantB*ScalarB; } );
333 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
335   Вызывает UE_LOGF(LogGeometry, Warning, "ScalarBlend: Scalar lists have different sizes")
337 Возвращает ResultList
```

<a id="sym-648715"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarBlend::__anonbdec7f9f0e02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 332 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ScalarBlend::__anonbdec7f9f0e02(const double& ScalarA, const double& ScalarB)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [&]
332 Возвращает ConstantA*ScalarA + ConstantB*ScalarB
```

<a id="sym-648716"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarBlendInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 340 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::ScalarBlendInPlace(FGeometryScriptScalarList ScalarListA,FGeometryScriptScalarList & ScalarListB,double ConstantA,double ConstantB)
```

AST · строки 340–349

```
342 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::BinaryListToListOp( ScalarListA, ScalarListB, ScalarListB, [&](const double& ScalarA, const double& ScalarB) { return ConstantA*ScalarA + ConstantB*ScalarB; } );
345 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
347   Вызывает UE_LOGF(LogGeometry, Warning, "ScalarBlendInPlace: Scalar lists have different sizes")
```

<a id="sym-648717"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarBlendInPlace::__anonbdec7f9f0f02

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 344 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ScalarBlendInPlace::__anonbdec7f9f0f02(const double& ScalarA, const double& ScalarB)
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — [&]
344 Возвращает ConstantA*ScalarA + ConstantB*ScalarB
```

<a id="sym-648718"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiply

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 352 · function

```
FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiply(FGeometryScriptScalarList ScalarListA,FGeometryScriptScalarList ScalarListB,double ScalarMultiplier)
```

AST · строки 352–363

```
354 Объявляет — FGeometryScriptScalarList ResultList;
355 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::BinaryListToListOp( ScalarListA, ScalarListB, ResultList, [&](const double& ScalarA, const double& ScalarB) { return ScalarMultiplier*ScalarA*ScalarB; } );
358 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
360   Вызывает UE_LOGF(LogGeometry, Warning, "ScalarMultiply: Scalar lists have different sizes")
362 Возвращает ResultList
```

<a id="sym-648719"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiply::__anonbdec7f9f1002

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 357 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiply::__anonbdec7f9f1002(const double& ScalarA, const double& ScalarB)
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — [&]
357 Возвращает ScalarMultiplier*ScalarA*ScalarB
```

<a id="sym-648720"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiplyInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 365 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiplyInPlace(FGeometryScriptScalarList ScalarListA,FGeometryScriptScalarList & ScalarListB,double ScalarMultiplier)
```

AST · строки 365–374

```
367 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::BinaryListToListOp( ScalarListA, ScalarListB, ScalarListB, [&](const double& ScalarA, const double& ScalarB) { return ScalarMultiplier*ScalarA*ScalarB; } );
370 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
372   Вызывает UE_LOGF(LogGeometry, Warning, "ScalarMultiplyInPlace: Scalar lists have different sizes")
```

<a id="sym-648721"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiplyInPlace::__anonbdec7f9f1102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 369 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiplyInPlace::__anonbdec7f9f1102(const double& ScalarA, const double& ScalarB)
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [&]
369 Возвращает ScalarMultiplier*ScalarA*ScalarB
```

<a id="sym-648722"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiply

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 377 · function

```
FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiply(double Constant,FGeometryScriptScalarList ScalarList)
```

AST · строки 377–388

```
379 Объявляет — FGeometryScriptScalarList ResultList;
380 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::UnaryListToListOp( ScalarList, ResultList, [&](const double& Scalar) { return Constant*Scalar; } );
383 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
385   Вызывает UE_LOGF(LogGeometry, Warning, "ConstantScalarMultiply: Scalar lists have different sizes")
387 Возвращает ResultList
```

<a id="sym-648723"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiply::__anonbdec7f9f1202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 382 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiply::__anonbdec7f9f1202(const double& Scalar)
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — [&]
382 Возвращает Constant*Scalar
```

<a id="sym-648724"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiplyInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 390 · function

```
void UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiplyInPlace(double Constant,FGeometryScriptScalarList & ScalarList)
```

AST · строки 390–399

```
392 Объявляет — VectorMathFunctionsLocal::EListOpResultCode Result = VectorMathFunctionsLocal::UnaryListToListOp( ScalarList, ScalarList, [&](const double& Scalar) { return Constant*Scalar; } );
395 Если ( Result == VectorMathFunctionsLocal::EListOpResultCode::DifferentSizes )
397   Вызывает UE_LOGF(LogGeometry, Warning, "ConstantScalarMultiplyInPlace: ScalarList is empty")
```

<a id="sym-648725"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiplyInPlace::__anonbdec7f9f1302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VectorMathFunctions.cpp, строка 394 · function

```
UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiplyInPlace::__anonbdec7f9f1302(const double& Scalar)
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — [&]
394 Возвращает Constant*Scalar
```

<a id="sym-648726"></a>

## UE::VolumeTextureBakeLocal::InitializeWithSDF

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VolumeTextureBakeFunctions.cpp, строка 31 · function

```
bool UE::VolumeTextureBakeLocal::InitializeWithSDF(const FDynamicMesh3 & Mesh,UVolumeTexture * VolumeTexture,const FComputeDistanceFieldSettings & DistanceSettings,const FDistanceFieldToTextureSettings & TextureSettings,EVolumeTextureFormat Format)
```

AST · строки 31–123

```
35 Вызывает check(VolumeTexture)
37 Объявляет — FAxisAlignedBox3d MeshBounds = Mesh.GetBounds();
39 Операция — typedef TSweepingMeshSDF<FDynamicMesh3, false> SDFType;
40 Объявляет — SDFType SDF;
41 Объявляет — const int32 MaxVoxelCount = SDF.ApproxMaxCellsPerDimension;
42 Объявляет — constexpr int32 MinVoxelCount = 2;
44 Объявляет — FVector3i Dimensions = (FVector3i)DistanceSettings.VoxelsPerDimensions;
45 Цикл — for (int32 Dim = 0; Dim < 3; ++Dim)
47   Записывает в Dimensions[Dim] значение FMath::Clamp(Dimensions[Dim], MinVoxelCount, MaxVoxelCount)
48   Если (DistanceSettings.bRequirePower2)
50     Записывает в Dimensions[Dim] значение FMath::RoundUpToPowerOfTwo(Dimensions[Dim])
53 Объявляет — FVector3f CellSize = (FVector3f)(MeshBounds.Diagonal() / ((FVector3d)Dimensions - FVector3d::One()));
55 Записывает в SDF.Mesh значение &Mesh
56 Записывает в SDF.CellSize значение CellSize
57 Записывает в SDF.NarrowBandMaxDistance значение DistanceSettings.NarrowBandWidth * (DistanceSettings.NarrowBandUnits == EDistanceFieldUnits::NumberOfVoxels ? CellSize.GetMin() : 1)
58 Записывает в SDF.ExactBandWidth значение FMath::CeilToInt32(SDF.NarrowBandMaxDistance / CellSize.GetMin())
59 Записывает в SDF.ExpandBounds значение FVector3d::Zero()
63 Записывает в SDF.Spatial значение nullptr
64 Объявляет — double AvgEdgeLen = TMeshQueries<FDynamicMesh3>::AverageEdgeLength(Mesh);
65 Объявляет — TMeshAABBTree3<FDynamicMesh3> Spatial;
66 Если (DistanceSettings.ComputeMode == EDistanceFieldComputeMode::NarrowBand)
68   Если (SDF.ShouldUseSpatial(SDF.ExactBandWidth, CellSize.GetMin(), AvgEdgeLen))
70     Записывает в SDF.ComputeMode значение SDFType::EComputeModes::NarrowBand_SpatialFloodFill
71     Вызывает Spatial.SetMesh(&Mesh, true)
72     Записывает в SDF.Spatial значение &Spatial
74   Иначе
76     Записывает в SDF.ComputeMode значение SDFType::EComputeModes::NarrowBandOnly
79 Иначе
81   Записывает в SDF.ComputeMode значение SDFType::EComputeModes::FullGrid
84 Если (!SDF.Compute((FVector3f)MeshBounds.Min, Dimensions))
86   Возвращает false
90 Объявляет — auto QueryVoxel8 = [&SDF, TextureSettings](int32 PosX, int32 PosY, int32 PosZ, void* Value) { float SD = (float)SDF.Grid.GetValue(PosX, PosY, PosZ); uint8* const Voxel = static_cast<uint8*>(Value); Voxel[0] = (uint8)FMath::Clamp(TextureSettings.Offset + SD * TextureSettings.Scale, 0, 255); };
96 Объявляет — auto QueryVoxel16 = [&SDF, TextureSettings](int32 PosX, int32 PosY, int32 PosZ, void* Value) { float SD = (float)SDF.Grid.GetValue(PosX, PosY, PosZ); FFloat16* const Voxel = static_cast<FFloat16*>(Value); Voxel[0] = TextureSettings.Offset + SD * TextureSettings.Scale; };
102 Объявляет — auto QueryVoxel32 = [&SDF, TextureSettings](int32 PosX, int32 PosY, int32 PosZ, void* Value) { float SD = (float)SDF.Grid.GetValue(PosX, PosY, PosZ); float* const Voxel = static_cast<float*>(Value); Voxel[0] = TextureSettings.Offset + SD * TextureSettings.Scale; };
110 Объявляет — FVector3i Dims = SDF.Grid.GetDimensions();
111 Выбор ветви — switch (Format)
113   Ветка EVolumeTextureFormat::Unorm8
114     Возвращает VolumeTexture->UpdateSourceFromFunction(QueryVoxel8, Dims.X, Dims.Y, Dims.Z, TSF_G8)
115   Ветка EVolumeTextureFormat::Float16
116     Возвращает VolumeTexture->UpdateSourceFromFunction(QueryVoxel16, Dims.X, Dims.Y, Dims.Z, TSF_R16F)
117   Ветка EVolumeTextureFormat::Float32
118     Возвращает VolumeTexture->UpdateSourceFromFunction(QueryVoxel32, Dims.X, Dims.Y, Dims.Z, TSF_R32F)
119   Ветка default
120     Вызывает UE_LOGF(LogGeometry, Error, "Unknown volume texture format")
121     Возвращает false
```

<a id="sym-648727"></a>

## UE::VolumeTextureBakeLocal::InitializeWithSDF::__anon508e261e0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VolumeTextureBakeFunctions.cpp, строка 91 · function

```
UE::VolumeTextureBakeLocal::InitializeWithSDF::__anon508e261e0102(int32 PosX, int32 PosY, int32 PosZ, void* Value)
```

Лямбда AST · строки 91–95

```
90 Захват лямбды — [&SDF, TextureSettings]
92 Объявляет — float SD = (float)SDF.Grid.GetValue(PosX, PosY, PosZ);
93 Объявляет — uint8* const Voxel = static_cast<uint8*>(Value);
94 Записывает в Voxel[0] значение (uint8)FMath::Clamp(TextureSettings.Offset + SD * TextureSettings.Scale, 0, 255)
```

<a id="sym-648728"></a>

## UE::VolumeTextureBakeLocal::InitializeWithSDF::__anon508e261e0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VolumeTextureBakeFunctions.cpp, строка 97 · function

```
UE::VolumeTextureBakeLocal::InitializeWithSDF::__anon508e261e0202(int32 PosX, int32 PosY, int32 PosZ, void* Value)
```

Лямбда AST · строки 97–101

```
96 Захват лямбды — [&SDF, TextureSettings]
98 Объявляет — float SD = (float)SDF.Grid.GetValue(PosX, PosY, PosZ);
99 Объявляет — FFloat16* const Voxel = static_cast<FFloat16*>(Value);
100 Записывает в Voxel[0] значение TextureSettings.Offset + SD * TextureSettings.Scale
```

<a id="sym-648729"></a>

## UE::VolumeTextureBakeLocal::InitializeWithSDF::__anon508e261e0302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VolumeTextureBakeFunctions.cpp, строка 103 · function

```
UE::VolumeTextureBakeLocal::InitializeWithSDF::__anon508e261e0302(int32 PosX, int32 PosY, int32 PosZ, void* Value)
```

Лямбда AST · строки 103–107

```
102 Захват лямбды — [&SDF, TextureSettings]
104 Объявляет — float SD = (float)SDF.Grid.GetValue(PosX, PosY, PosZ);
105 Объявляет — float* const Voxel = static_cast<float*>(Value);
106 Записывает в Voxel[0] значение TextureSettings.Offset + SD * TextureSettings.Scale
```

<a id="sym-648730"></a>

## UGeometryScriptLibrary_VolumeTextureBakeFunctions::BakeSignedDistanceToVolumeTexture

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VolumeTextureBakeFunctions.cpp, строка 126 · function

```
bool UGeometryScriptLibrary_VolumeTextureBakeFunctions::BakeSignedDistanceToVolumeTexture(const UDynamicMesh * TargetMesh,UVolumeTexture * VolumeTexture,FComputeDistanceFieldSettings DistanceSettings,FDistanceFieldToTextureSettings TextureSettings)
```

AST · строки 126–156

```
132 Если (TargetMesh == nullptr)
134   Вызывает UE_LOGF(LogGeometry, Warning, "BakeSignedDistanceToVolumeTexture: Target Mesh was null")
135   Возвращает false
138 Если (VolumeTexture == nullptr)
140   Вызывает UE_LOGF(LogGeometry, Warning, "BakeSignedDistanceToVolumeTexture: Volume Texture was null")
141   Возвращает false
144 Ветка препроцессора — #if WITH_EDITOR
145   Объявляет — bool bSuccess = false;
146   Вызывает TargetMesh->ProcessMesh([VolumeTexture, &DistanceSettings, &TextureSettings, &bSuccess](const FDynamicMesh3& Mesh) { using namespace UE::VolumeTextureBakeLocal; bSuccess = InitializeWithSDF(Mesh, VolumeTexture, DistanceSettings, TextureSettings, EVolumeTextureFormat::Float32); })
151   Возвращает bSuccess
152   Ветка препроцессора — #else
153     Вызывает UE_LOGF(LogGeometry, Warning, "BakeSignedDistanceToVolumeTexture: Baking signed distance to volume texture is only supported in editor")
154     Возвращает false
```

<a id="sym-648731"></a>

## UGeometryScriptLibrary_VolumeTextureBakeFunctions::BakeSignedDistanceToVolumeTexture::__anon508e261e0402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Private/VolumeTextureBakeFunctions.cpp, строка 147 · function

```
UGeometryScriptLibrary_VolumeTextureBakeFunctions::BakeSignedDistanceToVolumeTexture::__anon508e261e0402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [VolumeTexture, &DistanceSettings, &TextureSettings, &bSuccess]
148 Объявляет — using namespace UE::VolumeTextureBakeLocal;
149 Записывает в bSuccess значение InitializeWithSDF(Mesh, VolumeTexture, DistanceSettings, TextureSettings, EVolumeTextureFormat::Float32)
```

<a id="sym-648732"></a>

## UGeometryScriptLibrary_CollisionFunctions::SetStaticMeshCustomComplexCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 382 · prototype

```
UE_API bool UGeometryScriptLibrary_CollisionFunctions::SetStaticMeshCustomComplexCollision(UStaticMesh * StaticMeshAsset,UStaticMesh * StaticMeshCollisionAsset,bool bEmitTransaction,bool bMarkCollisionAsCustomized=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647328)

Комментарий исходника

```
Set a static mesh as the custom collision for another static mesh to use.
Note: Only works if editor-only data is available.

@return true on success.
```

<a id="sym-648733"></a>

## UGeometryScriptLibrary_CollisionFunctions::SetStaticMeshCollisionFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 395 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_CollisionFunctions::SetStaticMeshCollisionFromMesh(UDynamicMesh * FromDynamicMesh,UStaticMesh * ToStaticMeshAsset,FGeometryScriptCollisionFromMeshOptions Options,FGeometryScriptSetStaticMeshCollisionOptions StaticMeshCollisionOptions=FGeometryScriptSetStaticMeshCollisionOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647330)

<a id="sym-648734"></a>

## UGeometryScriptLibrary_CollisionFunctions::SetStaticMeshCollisionFromComponent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 407 · prototype

```
UE_API void UGeometryScriptLibrary_CollisionFunctions::SetStaticMeshCollisionFromComponent(UStaticMesh * StaticMeshAsset,UPrimitiveComponent * SourceComponent,FGeometryScriptSetSimpleCollisionOptions Options=FGeometryScriptSetSimpleCollisionOptions (),FGeometryScriptSetStaticMeshCollisionOptions StaticMeshCollisionOptions=FGeometryScriptSetStaticMeshCollisionOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647332)

<a id="sym-648735"></a>

## UGeometryScriptLibrary_CollisionFunctions::StaticMeshHasCustomizedCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 418 · prototype

```
UE_API bool UGeometryScriptLibrary_CollisionFunctions::StaticMeshHasCustomizedCollision(UStaticMesh * StaticMeshAsset)
```

[Разбор связанной реализации](symbols-0648.md#sym-647333)

Комментарий исходника

```
@returns true if the static mesh has customized collision. If no editor data is available, returns false.
```

<a id="sym-648736"></a>

## UGeometryScriptLibrary_CollisionFunctions::SetDynamicMeshCollisionFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 425 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_CollisionFunctions::SetDynamicMeshCollisionFromMesh(UDynamicMesh * FromDynamicMesh,UDynamicMeshComponent * ToDynamicMeshComponent,FGeometryScriptCollisionFromMeshOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647334)

<a id="sym-648737"></a>

## UGeometryScriptLibrary_CollisionFunctions::ResetDynamicMeshCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 436 · prototype

```
UE_API void UGeometryScriptLibrary_CollisionFunctions::ResetDynamicMeshCollision(UDynamicMeshComponent * Component,bool bEmitTransaction=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647336)

<a id="sym-648738"></a>

## UGeometryScriptLibrary_CollisionFunctions::ResetSimpleCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 445 · prototype

```
UE_API void UGeometryScriptLibrary_CollisionFunctions::ResetSimpleCollision(FGeometryScriptSimpleCollision & SimpleCollision)
```

[Разбор связанной реализации](symbols-0648.md#sym-647337)

Комментарий исходника

```
Clears the Simple Collision shapes
```

<a id="sym-648739"></a>

## UGeometryScriptLibrary_CollisionFunctions::GetSimpleCollisionFromComponent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 452 · prototype

```
UE_API FGeometryScriptSimpleCollision UGeometryScriptLibrary_CollisionFunctions::GetSimpleCollisionFromComponent(UPrimitiveComponent * Component,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647340)

<a id="sym-648740"></a>

## UGeometryScriptLibrary_CollisionFunctions::SetSimpleCollisionOfDynamicMeshComponent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 461 · prototype

```
UE_API void UGeometryScriptLibrary_CollisionFunctions::SetSimpleCollisionOfDynamicMeshComponent(const FGeometryScriptSimpleCollision & SimpleCollision,UDynamicMeshComponent * DynamicMeshComponent,FGeometryScriptSetSimpleCollisionOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647341)

<a id="sym-648741"></a>

## UGeometryScriptLibrary_CollisionFunctions::GetSimpleCollisionFromStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 472 · prototype

```
UE_API FGeometryScriptSimpleCollision UGeometryScriptLibrary_CollisionFunctions::GetSimpleCollisionFromStaticMesh(UStaticMesh * StaticMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647342)

<a id="sym-648742"></a>

## UGeometryScriptLibrary_CollisionFunctions::SetSimpleCollisionOfStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 479 · prototype

```
UE_API void UGeometryScriptLibrary_CollisionFunctions::SetSimpleCollisionOfStaticMesh(const FGeometryScriptSimpleCollision & SimpleCollision,UStaticMesh * StaticMesh,FGeometryScriptSetSimpleCollisionOptions Options,FGeometryScriptSetStaticMeshCollisionOptions StaticMeshCollisionOptions=FGeometryScriptSetStaticMeshCollisionOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647343)

<a id="sym-648743"></a>

## UGeometryScriptLibrary_CollisionFunctions::GenerateCollisionFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 491 · prototype

```
UE_API FGeometryScriptSimpleCollision UGeometryScriptLibrary_CollisionFunctions::GenerateCollisionFromMesh(UDynamicMesh * FromDynamicMesh,FGeometryScriptCollisionFromMeshOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647338)

<a id="sym-648744"></a>

## UGeometryScriptLibrary_CollisionFunctions::GetSimpleCollisionShapeCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 500 · function

```
int32 UGeometryScriptLibrary_CollisionFunctions::GetSimpleCollisionShapeCount(const FGeometryScriptSimpleCollision & SimpleCollision)
```

Возвращает результат SimpleCollision.AggGeom.GetElementCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает SimpleCollision.AggGeom.GetElementCount()
```

<a id="sym-648745"></a>

## UGeometryScriptLibrary_CollisionFunctions::TransformSimpleCollisionShapes

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 510 · prototype

```
UE_API FGeometryScriptSimpleCollision UGeometryScriptLibrary_CollisionFunctions::TransformSimpleCollisionShapes(const FGeometryScriptSimpleCollision & SimpleCollision,FTransform Transform,const FGeometryScriptTransformCollisionOptions & TransformOptions,bool & bSuccess,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647344)

Комментарий исходника

```
Transform simple collision shapes
@param bSuccess	Indicates whether all collision shapes were accurately transformed. On failure, shapes will still be copied over and a best-effort transform will still be applied.
```

<a id="sym-648746"></a>

## UGeometryScriptLibrary_CollisionFunctions::CombineSimpleCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 522 · prototype

```
UE_API void UGeometryScriptLibrary_CollisionFunctions::CombineSimpleCollision(FGeometryScriptSimpleCollision & CollisionToUpdate,const FGeometryScriptSimpleCollision & AppendCollision,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647345)

Комментарий исходника

```
Add simple collision shapes from AppendCollision to CollisionToUpdate
```

<a id="sym-648747"></a>

## UGeometryScriptLibrary_CollisionFunctions::CombineSimpleCollisionArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 532 · prototype

```
UE_API void UGeometryScriptLibrary_CollisionFunctions::CombineSimpleCollisionArray(const TArray<FGeometryScriptSimpleCollision> & SimpleCollisionArray,FGeometryScriptSimpleCollision & SimpleCollision,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647346)

Комментарий исходника

```
Combine the SimpleCollisionArray collision shapes into a single SimpleCollision
```

<a id="sym-648748"></a>

## UGeometryScriptLibrary_CollisionFunctions::SimplifyConvexHulls

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 546 · prototype

```
UE_API void UGeometryScriptLibrary_CollisionFunctions::SimplifyConvexHulls(FGeometryScriptSimpleCollision & SimpleCollision,const FGeometryScriptConvexHullSimplificationOptions & SimplifyOptions,bool & bHasSimplified,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647347)

Комментарий исходника

```
Simplify any convex hulls in the given simple collision representation. Updates the passed-in Simple Collision.

@param SimpleCollision		The collision in which to attempt to simplify the convex hulls
@param ConvexSimplifyOptions	Options controlling how convex hulls are simplified
@param bHasSimplified		Indicates whether any convex hulls were modified
```

<a id="sym-648749"></a>

## UGeometryScriptLibrary_CollisionFunctions::ApproximateConvexHullsWithSimplerCollisionShapes

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 562 · prototype

```
UE_API void UGeometryScriptLibrary_CollisionFunctions::ApproximateConvexHullsWithSimplerCollisionShapes(FGeometryScriptSimpleCollision & SimpleCollision,const FGeometryScriptConvexHullApproximationOptions & ApproximateOptions,bool & bHasApproximated,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647348)

Комментарий исходника

```
Attempt to approximate any convex hulls in the given simple collision representation. Updates the passed-in Simple Collision.
Convex hulls that aren't well approximated (to tolerances set in ApproximateOptions) will remain as convex hulls.

@param SimpleCollision		The collision in which to attempt to approximate the convex hulls
@param ConvexSimplifyOptions	Options controlling how convex hulls are approximated
@param bHasApproximated		Indicates whether any convex hulls were replaced with simpler approximations
```

<a id="sym-648750"></a>

## UGeometryScriptLibrary_CollisionFunctions::MergeSimpleCollisionShapes

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 578 · prototype

```
UE_API FGeometryScriptSimpleCollision UGeometryScriptLibrary_CollisionFunctions::MergeSimpleCollisionShapes(const FGeometryScriptSimpleCollision & SimpleCollision,const FGeometryScriptMergeSimpleCollisionOptions & MergeOptions,bool & bHasMerged,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647357)

Комментарий исходника

```
Attempt to merge collision shapes to create a representation with fewer overall shapes.

@param SimpleCollision		The collision to attempt to simplify by merging shapes
@param MergeOptions			Options controlling how shapes can be merged
@param bHasMerged			Indicates whether any shapes have been merged
@return						Simple Collision with collision shapes merged, as allowed by settings
```

<a id="sym-648751"></a>

## UGeometryScriptLibrary_CollisionFunctions::ComputeNegativeSpace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 593 · prototype

```
UE_API FGeometryScriptSphereCovering UGeometryScriptLibrary_CollisionFunctions::ComputeNegativeSpace(const FGeometryScriptDynamicMeshBVH & MeshBVH,const FComputeNegativeSpaceOptions & NegativeSpaceOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647366)

Комментарий исходника

```
Compute the negative space of an input mesh surface that should be protected when merging simple collision shapes

@param MeshBVH				A Dynamic Mesh BVH structure of the surface for which we will compute negative space
@param NegativeSpaceOptions	Options controlling how the negative space is generated
@return						A set of spheres that cover the negative space of the input shape
```

<a id="sym-648752"></a>

## UGeometryScriptLibrary_CollisionFunctions::ComputeNavigableConvexDecomposition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 608 · prototype

```
UE_API FGeometryScriptSimpleCollision UGeometryScriptLibrary_CollisionFunctions::ComputeNavigableConvexDecomposition(const UDynamicMesh * TargetMesh,const FNavigableConvexDecompositionOptions & Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647367)

Комментарий исходника

```
Compute the 'navigable' convex decomposition of an input mesh surface, i.e. a convex decomposition 
appropriate for a character of (or larger than) a given size

@param TargetMesh	Mesh to decompose to convex hulls
@param Options		Options controlling the convex decomposition
@return				The resulting convex hulls as simple collision shapes
```

<a id="sym-648753"></a>

## UGeometryScriptLibrary_CollisionFunctions::Conv_GeometryScriptSphereCoveringToSphereArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 619 · prototype

```
UE_API TArray<FSphere> UGeometryScriptLibrary_CollisionFunctions::Conv_GeometryScriptSphereCoveringToSphereArray(const FGeometryScriptSphereCovering & SphereCovering)
```

[Разбор связанной реализации](symbols-0648.md#sym-647371)

Комментарий исходника

```
@return An array of the spheres in the given Sphere Covering
```

<a id="sym-648754"></a>

## UGeometryScriptLibrary_CollisionFunctions::Conv_SphereArrayToGeometryScriptSphereCovering

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/CollisionFunctions.h, строка 625 · prototype

```
UE_API FGeometryScriptSphereCovering UGeometryScriptLibrary_CollisionFunctions::Conv_SphereArrayToGeometryScriptSphereCovering(const TArray<FSphere> & Spheres)
```

[Разбор связанной реализации](symbols-0648.md#sym-647372)

Комментарий исходника

```
@return A sphere covering containing the spheres in the given Spheres array
```

<a id="sym-648755"></a>

## UGeometryScriptLibrary_ContainmentFunctions::ComputeMeshConvexHull

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ContainmentFunctions.h, строка 130 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_ContainmentFunctions::ComputeMeshConvexHull(UDynamicMesh * TargetMesh,UDynamicMesh * CopyToMesh,UDynamicMesh * & CopyToMeshOut,FGeometryScriptMeshSelection Selection,FGeometryScriptConvexHullOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647373)

<a id="sym-648756"></a>

## UGeometryScriptLibrary_ContainmentFunctions::ComputeMeshSweptHull

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ContainmentFunctions.h, строка 146 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_ContainmentFunctions::ComputeMeshSweptHull(UDynamicMesh * TargetMesh,UDynamicMesh * CopyToMesh,UDynamicMesh * & CopyToMeshOut,FTransform ProjectionFrame,FGeometryScriptSweptHullOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647376)

<a id="sym-648757"></a>

## UGeometryScriptLibrary_ContainmentFunctions::ComputeMeshConvexDecomposition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ContainmentFunctions.h, строка 165 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_ContainmentFunctions::ComputeMeshConvexDecomposition(UDynamicMesh * TargetMesh,UDynamicMesh * CopyToMesh,UDynamicMesh * & CopyToMeshOut,FGeometryScriptConvexDecompositionOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647378)

<a id="sym-648758"></a>

## UGeometryScriptLibrary_ContainmentFunctions::ComputeMeshOrientedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ContainmentFunctions.h, строка 179 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_ContainmentFunctions::ComputeMeshOrientedBox(UDynamicMesh * TargetMesh,FOrientedBox & OrientedBoxOut,FGeometryScriptMeshSelection Selection,FGeometryScriptFitOrientedBoxOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647380)

<a id="sym-648759"></a>

## FGeometryScriptMeshSelection::FGeometryScriptMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 81 · prototype

```
UE_API FGeometryScriptMeshSelection::FGeometryScriptMeshSelection()
```

[Разбор связанной реализации](symbols-0648.md#sym-647386)

<a id="sym-648760"></a>

## FGeometryScriptMeshSelection::SetSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 83 · prototype

```
UE_API void FGeometryScriptMeshSelection::SetSelection(const FGeometryScriptMeshSelection & Selection)
```

[Разбор связанной реализации](symbols-0648.md#sym-647387)

<a id="sym-648761"></a>

## FGeometryScriptMeshSelection::SetSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 84 · prototype

```
UE_API void FGeometryScriptMeshSelection::SetSelection(const UE::Geometry::FGeometrySelection & Selection)
```

[Разбор связанной реализации](symbols-0648.md#sym-647388)

<a id="sym-648762"></a>

## FGeometryScriptMeshSelection::SetSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 85 · prototype

```
UE_API void FGeometryScriptMeshSelection::SetSelection(UE::Geometry::FGeometrySelection && Selection)
```

[Разбор связанной реализации](symbols-0648.md#sym-647389)

<a id="sym-648763"></a>

## FGeometryScriptMeshSelection::ClearSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 86 · prototype

```
UE_API void FGeometryScriptMeshSelection::ClearSelection()
```

[Разбор связанной реализации](symbols-0648.md#sym-647390)

<a id="sym-648764"></a>

## FGeometryScriptMeshSelection::IsEmpty

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 88 · prototype

```
UE_API bool FGeometryScriptMeshSelection::IsEmpty() const
```

[Разбор связанной реализации](symbols-0648.md#sym-647391)

<a id="sym-648765"></a>

## FGeometryScriptMeshSelection::GetSelectionType

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 90 · prototype

```
UE_API EGeometryScriptMeshSelectionType FGeometryScriptMeshSelection::GetSelectionType() const
```

[Разбор связанной реализации](symbols-0648.md#sym-647392)

<a id="sym-648766"></a>

## FGeometryScriptMeshSelection::GetNumSelected

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 95 · prototype

```
UE_API int32 FGeometryScriptMeshSelection::GetNumSelected() const
```

[Разбор связанной реализации](symbols-0648.md#sym-647393)

Комментарий исходника

```
Note that for edge selections, this can return more elements than expected because both can be redundantly represented
i.e. an edge can be in the selection once per 'half edge', since it is represented by triangle/index-in-triangle pair.
Call GetNumUniqueValidSelected(Mesh) to get the number of unique elements in the selection
```

<a id="sym-648767"></a>

## FGeometryScriptMeshSelection::GetNumUniqueSelected

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 97 · prototype

```
UE_API int32 FGeometryScriptMeshSelection::GetNumUniqueSelected(const UE::Geometry::FDynamicMesh3 & Mesh) const
```

[Разбор связанной реализации](symbols-0648.md#sym-647394)

Комментарий исходника

```
Return the number of valid, unique elements in the selection; e.g., with no double-counting of selected edges
```

<a id="sym-648768"></a>

## FGeometryScriptMeshSelection::DebugPrint

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 98 · prototype

```
UE_API void FGeometryScriptMeshSelection::DebugPrint() const
```

[Разбор связанной реализации](symbols-0648.md#sym-647396)

<a id="sym-648769"></a>

## FGeometryScriptMeshSelection::ConvertIndexTypeToSelectionType

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 100 · function

```
bool FGeometryScriptMeshSelection::ConvertIndexTypeToSelectionType(EGeometryScriptIndexType IndexType,EGeometryScriptMeshSelectionType & OutSelectionType)
```

AST · строки 100–118

```
102 Выбор ветви — switch (IndexType)
104   Ветка EGeometryScriptIndexType::Triangle
105     Записывает в OutSelectionType значение EGeometryScriptMeshSelectionType::Triangles
106     Возвращает true
107   Ветка EGeometryScriptIndexType::Edge
108     Записывает в OutSelectionType значение EGeometryScriptMeshSelectionType::Edges
109     Возвращает true
110   Ветка EGeometryScriptIndexType::Vertex
111     Записывает в OutSelectionType значение EGeometryScriptMeshSelectionType::Vertices
112     Возвращает true
113   Ветка EGeometryScriptIndexType::PolygroupID
114     Записывает в OutSelectionType значение EGeometryScriptMeshSelectionType::Polygroups
115     Возвращает true
117 Возвращает false
```

<a id="sym-648770"></a>

## FGeometryScriptMeshSelection::CombineSelectionInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 123 · prototype

```
UE_API void FGeometryScriptMeshSelection::CombineSelectionInPlace(const FGeometryScriptMeshSelection & SelectionB,EGeometryScriptCombineSelectionMode CombineMode)
```

[Разбор связанной реализации](symbols-0648.md#sym-647397)

Комментарий исходника

```
Combine SelectionB with current selection, updating current selection, using CombineMode to control how combining happens
```

<a id="sym-648771"></a>

## FGeometryScriptMeshSelection::ConvertToMeshIndexArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 131 · prototype

```
UE_API EGeometryScriptIndexType FGeometryScriptMeshSelection::ConvertToMeshIndexArray(const UE::Geometry::FDynamicMesh3 & Mesh,TArray<int32> & IndexListOut,EGeometryScriptIndexType ConvertToType=EGeometryScriptIndexType::Any) const
```

Комментарий исходника

```
Convert the current selection to a TArray, optionally converting to ConvertToType.
For (Tri|Group)=>Vtx, all triangle vertices (in triangles or PolyGroups) are included.
For Vtx=>Tri, all one-ring vertices are included. For Group=>Tri, all Triangles are found via enumerating over mesh.
(Tri|Vtx)=>Group, all GroupIDs of all triangles/one-ring triangles are included
```

<a id="sym-648772"></a>

## FGeometryScriptMeshSelection::ProcessByTriangleID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 138 · prototype

```
UE_API void FGeometryScriptMeshSelection::ProcessByTriangleID(const UE::Geometry::FDynamicMesh3 & Mesh,TFunctionRef<void (int32)> PerTriangleFunc,bool bProcessAllTrisIfSelectionEmpty=false) const
```

[Разбор связанной реализации](symbols-0648.md#sym-647408)

Комментарий исходника

```
Call PerTriangleFunc for each TriangleID in the Selection.
For Vertex Selections, Vertex one-rings are enumerated and accumulated in a TSet.
For PolyGroup Selections, a full mesh iteration is used to find all Triangles in the groups.
```

<a id="sym-648773"></a>

## FGeometryScriptMeshSelection::ProcessByVertexID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 147 · prototype

```
UE_API void FGeometryScriptMeshSelection::ProcessByVertexID(const UE::Geometry::FDynamicMesh3 & Mesh,TFunctionRef<void (int32)> PerVertexFunc,bool bProcessAllVertsIfSelectionEmpty=false) const
```

[Разбор связанной реализации](symbols-0648.md#sym-647410)

Комментарий исходника

```
Call PerVertexFunc for each VertexID in the Selection.
For Triangle Selections, Triangles Vertex tuples are enumerated and accumulated in a TSet.
For PolyGroup Selections, a full mesh iteration is used to find all Triangle Vertices in the groups (accumulated in a TSet)
```

<a id="sym-648774"></a>

## FGeometryScriptMeshSelection::ProcessByEdgeID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 157 · prototype

```
UE_API void FGeometryScriptMeshSelection::ProcessByEdgeID(const UE::Geometry::FDynamicMesh3 & Mesh,TFunctionRef<void (int32)> PerEdgeFunc,bool bProcessAllVertsIfSelectionEmpty=false) const
```

[Разбор связанной реализации](symbols-0648.md#sym-647412)

Комментарий исходника

```
Call PerEdgeFunc for each EdgeID in the Selection.
For Vertex Selections, Vertex Edge one-rings are enumerated and accumulated in a TSet.
For Triangle Selections, Triangle Edges are enumerated and accumulated in a TSet.
For PolyGroup Selections, a full mesh iteration is used to find all Triangle Edges in the groups (accumulated in a TSet)
```

<a id="sym-648775"></a>

## FGeometryScriptMeshSelection::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 163 · function

```
bool FGeometryScriptMeshSelection::operator ==(const FGeometryScriptMeshSelection & Other) const
```

AST · строки 163–166

```
165 Возвращает GeoSelection.Get() == Other.GeoSelection.Get()
```

<a id="sym-648776"></a>

## FGeometryScriptMeshSelection::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptSelectionTypes.h, строка 167 · function

```
bool FGeometryScriptMeshSelection::operator !=(const FGeometryScriptMeshSelection & Other) const
```

AST · строки 167–170

```
169 Возвращает GeoSelection.Get() != Other.GeoSelection.Get()
```

<a id="sym-648777"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 12 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-648778"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 13 · prototype

```
PREDECLARE_GEOMETRY(template<typename MeshType> class TMeshAABBTree3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-648779"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 14 · prototype

```
PREDECLARE_GEOMETRY(template<typename MeshType> class TFastWindingTree)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-648780"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 15 · prototype

```
PREDECLARE_GEOMETRY(typedef TMeshAABBTree3<FDynamicMesh3> FDynamicMeshAABBTree3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-648781"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 16 · prototype

```
PREDECLARE_GEOMETRY(template<typename RealType> class TGeneralPolygon2)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-648782"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 17 · prototype

```
PREDECLARE_GEOMETRY(typedef TGeneralPolygon2<double> FGeneralPolygon2d)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-648783"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 18 · prototype

```
PREDECLARE_GEOMETRY(class FSphereCovering)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-648784"></a>

## FGeometryScriptSphereCovering::Reset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 136 · prototype

```
UE_API void FGeometryScriptSphereCovering::Reset()
```

[Разбор связанной реализации](symbols-0648.md#sym-647422)

<a id="sym-648785"></a>

## FGeometryScriptSphereCovering::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 139 · function

```
bool FGeometryScriptSphereCovering::operator ==(const FGeometryScriptSphereCovering & Other) const
```

AST · строки 139–142

```
141 Возвращает Spheres.Get() == Other.Spheres.Get()
```

<a id="sym-648786"></a>

## FGeometryScriptSphereCovering::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 143 · function

```
bool FGeometryScriptSphereCovering::operator !=(const FGeometryScriptSphereCovering & Other) const
```

AST · строки 143–146

```
145 Возвращает Spheres.Get() != Other.Spheres.Get()
```

<a id="sym-648787"></a>

## FGeometryScriptColorFlags::AllSet

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 264 · function

```
bool FGeometryScriptColorFlags::AllSet() const
```

AST · строки 264–264

```
264 Возвращает bRed && bGreen && bBlue && bAlpha
```

<a id="sym-648788"></a>

## FGeometryScriptWeightMapHandle::IsValid

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 303 · function

```
bool FGeometryScriptWeightMapHandle::IsValid() const
```

Результат определяет оператор >= для левого операнда WeightMapAttributeLayerIndex и правого операнда 0.

AST · строки 303–306

```
305 Возвращает WeightMapAttributeLayerIndex >= 0
```

<a id="sym-648789"></a>

## FGeometryScriptIndexList::Reset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 346 · function

```
void FGeometryScriptIndexList::Reset(EGeometryScriptIndexType TargetIndexType,int32 Num=0)
```

AST · строки 346–354

```
348 Если (List.IsValid() == false)
350   Записывает в List значение MakeShared<TArray<int>>()
352 Вызывает List->Reset(Num)
353 Записывает в IndexType значение TargetIndexType
```

<a id="sym-648790"></a>

## FGeometryScriptIndexList::IsCompatibleWith

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 356 · function

```
bool FGeometryScriptIndexList::IsCompatibleWith(EGeometryScriptIndexType OtherType) const
```

AST · строки 356–359

```
358 Возвращает IndexType == OtherType || IndexType == EGeometryScriptIndexType::Any
```

<a id="sym-648791"></a>

## FGeometryScriptIndexList::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 362 · function

```
bool FGeometryScriptIndexList::operator ==(const FGeometryScriptIndexList & Other) const
```

AST · строки 362–365

```
364 Возвращает IndexType == Other.IndexType && List.Get() == Other.List.Get()
```

<a id="sym-648792"></a>

## FGeometryScriptIndexList::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 366 · function

```
bool FGeometryScriptIndexList::operator !=(const FGeometryScriptIndexList & Other) const
```

AST · строки 366–369

```
368 Возвращает !(*this == Other)
```

<a id="sym-648793"></a>

## FGeometryScriptTriangleList::Reset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 389 · function

```
void FGeometryScriptTriangleList::Reset(int32 Num=0)
```

AST · строки 389–396

```
391 Если (List.IsValid() == false)
393   Записывает в List значение MakeShared<TArray<FIntVector>>()
395 Вызывает List->Reset(Num)
```

<a id="sym-648794"></a>

## FGeometryScriptTriangleList::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 399 · function

```
bool FGeometryScriptTriangleList::operator ==(const FGeometryScriptTriangleList & Other) const
```

AST · строки 399–402

```
401 Возвращает List.Get() == Other.List.Get()
```

<a id="sym-648795"></a>

## FGeometryScriptTriangleList::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 403 · function

```
bool FGeometryScriptTriangleList::operator !=(const FGeometryScriptTriangleList & Other) const
```

AST · строки 403–406

```
405 Возвращает List.Get() != Other.List.Get()
```

<a id="sym-648796"></a>

## FGeometryScriptScalarList::Reset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 426 · function

```
void FGeometryScriptScalarList::Reset(int32 Num=0)
```

AST · строки 426–433

```
428 Если (List.IsValid() == false)
430   Записывает в List значение MakeShared<TArray<double>>()
432 Вызывает List->Reset(Num)
```

<a id="sym-648797"></a>

## FGeometryScriptScalarList::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 436 · function

```
bool FGeometryScriptScalarList::operator ==(const FGeometryScriptScalarList & Other) const
```

AST · строки 436–439

```
438 Возвращает List.Get() == Other.List.Get()
```

<a id="sym-648798"></a>

## FGeometryScriptScalarList::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 440 · function

```
bool FGeometryScriptScalarList::operator !=(const FGeometryScriptScalarList & Other) const
```

AST · строки 440–443

```
442 Возвращает List.Get() != Other.List.Get()
```

<a id="sym-648799"></a>

## FGeometryScriptVectorList::Reset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 464 · function

```
void FGeometryScriptVectorList::Reset(int32 Num=0)
```

AST · строки 464–471

```
466 Если (List.IsValid() == false)
468   Записывает в List значение MakeShared<TArray<FVector>>()
470 Вызывает List->Reset(Num)
```

<a id="sym-648800"></a>

## FGeometryScriptVectorList::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 474 · function

```
bool FGeometryScriptVectorList::operator ==(const FGeometryScriptVectorList & Other) const
```

AST · строки 474–477

```
476 Возвращает List.Get() == Other.List.Get()
```

<a id="sym-648801"></a>

## FGeometryScriptVectorList::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 478 · function

```
bool FGeometryScriptVectorList::operator !=(const FGeometryScriptVectorList & Other) const
```

AST · строки 478–481

```
480 Возвращает List.Get() != Other.List.Get()
```

<a id="sym-648802"></a>

## FGeometryScriptUVList::Reset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 501 · function

```
void FGeometryScriptUVList::Reset(int32 Num=0)
```

AST · строки 501–508

```
503 Если (List.IsValid() == false)
505   Записывает в List значение MakeShared<TArray<FVector2D>>()
507 Вызывает List->Reset(Num)
```

<a id="sym-648803"></a>

## FGeometryScriptUVList::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 511 · function

```
bool FGeometryScriptUVList::operator ==(const FGeometryScriptUVList & Other) const
```

AST · строки 511–514

```
513 Возвращает List.Get() == Other.List.Get()
```

<a id="sym-648804"></a>

## FGeometryScriptUVList::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 515 · function

```
bool FGeometryScriptUVList::operator !=(const FGeometryScriptUVList & Other) const
```

AST · строки 515–518

```
517 Возвращает List.Get() != Other.List.Get()
```

<a id="sym-648805"></a>

## FGeometryScriptColorList::Reset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 539 · function

```
void FGeometryScriptColorList::Reset(int32 Num=0)
```

AST · строки 539–546

```
541 Если (List.IsValid() == false)
543   Записывает в List значение MakeShared<TArray<FLinearColor>>()
545 Вызывает List->Reset(Num)
```

<a id="sym-648806"></a>

## FGeometryScriptColorList::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 549 · function

```
bool FGeometryScriptColorList::operator ==(const FGeometryScriptColorList & Other) const
```

AST · строки 549–552

```
551 Возвращает List.Get() == Other.List.Get()
```

<a id="sym-648807"></a>

## FGeometryScriptColorList::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 553 · function

```
bool FGeometryScriptColorList::operator !=(const FGeometryScriptColorList & Other) const
```

AST · строки 553–556

```
555 Возвращает List.Get() != Other.List.Get()
```

<a id="sym-648808"></a>

## FGeometryScriptPolyPath::Reset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 579 · function

```
void FGeometryScriptPolyPath::Reset(int32 Num=0)
```

AST · строки 579–586

```
581 Если (!Path.IsValid())
583   Записывает в Path значение MakeShared<TArray<FVector>>()
585 Вызывает Path->Reset(Num)
```

<a id="sym-648809"></a>

## FGeometryScriptPolyPath::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 589 · function

```
bool FGeometryScriptPolyPath::operator ==(const FGeometryScriptPolyPath & Other) const
```

AST · строки 589–592

```
591 Возвращает bClosedLoop == Other.bClosedLoop && Path.Get() == Other.Path.Get()
```

<a id="sym-648810"></a>

## FGeometryScriptPolyPath::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 593 · function

```
bool FGeometryScriptPolyPath::operator !=(const FGeometryScriptPolyPath & Other) const
```

AST · строки 593–596

```
595 Возвращает !(*this == Other)
```

<a id="sym-648811"></a>

## FGeometryScriptSimplePolygon::Reset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 616 · function

```
void FGeometryScriptSimplePolygon::Reset(int32 Num=0)
```

AST · строки 616–623

```
618 Если (Vertices.IsValid() == false)
620   Записывает в Vertices значение MakeShared<TArray<FVector2D>>()
622 Вызывает Vertices->Reset(Num)
```

<a id="sym-648812"></a>

## FGeometryScriptSimplePolygon::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 626 · function

```
bool FGeometryScriptSimplePolygon::operator ==(const FGeometryScriptSimplePolygon & Other) const
```

AST · строки 626–629

```
628 Возвращает Vertices.Get() == Other.Vertices.Get()
```

<a id="sym-648813"></a>

## FGeometryScriptSimplePolygon::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 630 · function

```
bool FGeometryScriptSimplePolygon::operator !=(const FGeometryScriptSimplePolygon & Other) const
```

AST · строки 630–633

```
632 Возвращает Vertices.Get() != Other.Vertices.Get()
```

<a id="sym-648814"></a>

## FGeometryScriptGeneralPolygonList::Reset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 655 · prototype

```
UE_API void FGeometryScriptGeneralPolygonList::Reset(int32 Num=0)
```

[Разбор связанной реализации](symbols-0648.md#sym-647423)

<a id="sym-648815"></a>

## FGeometryScriptGeneralPolygonList::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 658 · function

```
bool FGeometryScriptGeneralPolygonList::operator ==(const FGeometryScriptGeneralPolygonList & Other) const
```

AST · строки 658–661

```
660 Возвращает Polygons.Get() == Other.Polygons.Get()
```

<a id="sym-648816"></a>

## FGeometryScriptGeneralPolygonList::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 662 · function

```
bool FGeometryScriptGeneralPolygonList::operator !=(const FGeometryScriptGeneralPolygonList & Other) const
```

AST · строки 662–665

```
664 Возвращает !(*this == Other)
```

<a id="sym-648817"></a>

## FGeometryScriptDynamicMeshBVH::operator ==

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 695 · function

```
bool FGeometryScriptDynamicMeshBVH::operator ==(const FGeometryScriptDynamicMeshBVH & Other) const
```

AST · строки 695–698

```
697 Возвращает Spatial.Get() == Other.Spatial.Get() && FWNTree.Get() == Other.FWNTree.Get()
```

<a id="sym-648818"></a>

## FGeometryScriptDynamicMeshBVH::operator !=

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 699 · function

```
bool FGeometryScriptDynamicMeshBVH::operator !=(const FGeometryScriptDynamicMeshBVH & Other) const
```

AST · строки 699–702

```
701 Возвращает !(*this == Other)
```

<a id="sym-648819"></a>

## UGeometryScriptDebug::Append

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 842 · function

```
void UGeometryScriptDebug::Append(const FGeometryScriptDebugMessage & MessageIn)
```

Передаёт управление Messages.Add с аргументами MessageIn. Сам вызов записан как отдельная инструкция.

AST · строки 842–845

```
844 Вызывает Messages.Add(MessageIn)
```

<a id="sym-648820"></a>

## UE::Geometry::MakeScriptError

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 854 · prototype

```
FGeometryScriptDebugMessage UE::Geometry::MakeScriptError(EGeometryScriptErrorType ErrorTypeIn,const FText & MessageIn)
```

[Разбор связанной реализации](symbols-0648.md#sym-647416)

<a id="sym-648821"></a>

## UE::Geometry::MakeScriptWarning

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 855 · prototype

```
FGeometryScriptDebugMessage UE::Geometry::MakeScriptWarning(EGeometryScriptErrorType WarningTypeIn,const FText & MessageIn)
```

[Разбор связанной реализации](symbols-0648.md#sym-647417)

<a id="sym-648822"></a>

## UE::Geometry::AppendError

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 858 · prototype

```
void UE::Geometry::AppendError(UGeometryScriptDebug * Debug,EGeometryScriptErrorType ErrorTypeIn,const FText & MessageIn)
```

[Разбор связанной реализации](symbols-0648.md#sym-647418)

<a id="sym-648823"></a>

## UE::Geometry::AppendWarning

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 859 · prototype

```
void UE::Geometry::AppendWarning(UGeometryScriptDebug * Debug,EGeometryScriptErrorType WarningTypeIn,const FText & MessageIn)
```

[Разбор связанной реализации](symbols-0648.md#sym-647419)

<a id="sym-648824"></a>

## UE::Geometry::AppendError

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 866 · prototype

```
void UE::Geometry::AppendError(TArray<FGeometryScriptDebugMessage> * DebugMessages,EGeometryScriptErrorType ErrorTypeIn,const FText & MessageIn)
```

[Разбор связанной реализации](symbols-0648.md#sym-647420)

Комментарий исходника

```
These variants of AppendError/Warning are for direct write to a debug message array.
This may be useful in cases where a function is async and needs to accumulate
debug messages for later collation on a game thread.
```

<a id="sym-648825"></a>

## UE::Geometry::AppendWarning

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/GeometryScriptTypes.h, строка 867 · prototype

```
void UE::Geometry::AppendWarning(TArray<FGeometryScriptDebugMessage> * DebugMessages,EGeometryScriptErrorType WarningTypeIn,const FText & MessageIn)
```

[Разбор связанной реализации](symbols-0648.md#sym-647421)

<a id="sym-648826"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetIndexListLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 24 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetIndexListLength(FGeometryScriptIndexList IndexList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647426)

Комментарий исходника

```
Returns the number of Items in Index List.
```

<a id="sym-648827"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetIndexListLastIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 31 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetIndexListLastIndex(FGeometryScriptIndexList IndexList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647427)

Комментарий исходника

```
Returns the index of the last element in the Index List.
Note, the value -1 will be returned if the list is empty or invalid.
```

<a id="sym-648828"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetIndexListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 38 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetIndexListItem(FGeometryScriptIndexList IndexList,int Index,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0648.md#sym-647428)

Комментарий исходника

```
Returns the item associated with Index in the Index List.
If Index is not valid for this Index List the value -1 will be returned and bIsValidIndex will be set to false.
```

<a id="sym-648829"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetIndexListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 45 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetIndexListItem(FGeometryScriptIndexList & IndexList,int Index,int NewValue,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0648.md#sym-647429)

Комментарий исходника

```
Updates the value associated with Index in the Index List.  
If the Index is invalid, the operation will fail and in this case bValidIndex will be set to false on return.
```

<a id="sym-648830"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertIndexListToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 51 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertIndexListToArray(FGeometryScriptIndexList IndexList,TArray<int> & IndexArray)
```

[Разбор связанной реализации](symbols-0648.md#sym-647430)

Комментарий исходника

```
Populates Index Array with the integer values stored in the Index List.
```

<a id="sym-648831"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToIndexList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 57 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToIndexList(const TArray<int> & IndexArray,FGeometryScriptIndexList & IndexList,EGeometryScriptIndexType IndexType=EGeometryScriptIndexType::Any)
```

[Разбор связанной реализации](symbols-0648.md#sym-647431)

Комментарий исходника

```
Populates Index List of the specified Index Type from the integer values stored in the Index Array.
```

<a id="sym-648832"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::DuplicateIndexList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 63 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::DuplicateIndexList(FGeometryScriptIndexList IndexList,FGeometryScriptIndexList & DuplicateList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647432)

Комментарий исходника

```
Updates Duplicate List to be identical to Index List.
```

<a id="sym-648833"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ClearIndexList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 69 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ClearIndexList(FGeometryScriptIndexList & IndexList,int ClearValue=0)
```

[Разбор связанной реализации](symbols-0648.md#sym-647433)

Комментарий исходника

```
Set each value in Index List to the given Clear Value.
```

<a id="sym-648834"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetTriangleListLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 75 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetTriangleListLength(FGeometryScriptTriangleList TriangleList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647434)

Комментарий исходника

```
Returns the number of Triangles in the  Triangle list.
```

<a id="sym-648835"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetTriangleListLastTriangle

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 82 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetTriangleListLastTriangle(FGeometryScriptTriangleList TriangleList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647435)

Комментарий исходника

```
Returns the index of the last element in the Triangle List.  
If the Triangle List is empty or invalid, the value 0 will be returned.
```

<a id="sym-648836"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetTriangleListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 89 · prototype

```
UE_API FIntVector UGeometryScriptLibrary_ListUtilityFunctions::GetTriangleListItem(FGeometryScriptTriangleList TriangleList,int Triangle,bool & bIsValidTriangle)
```

[Разбор связанной реализации](symbols-0648.md#sym-647436)

Комментарий исходника

```
Returns the integer triplet associated with the index Triangle in the Triangle  List.
If Triangle is not valid for this Triangle List, the triplet (-1, -1, -1) will be returned and bIsValidIndex set to false.
```

<a id="sym-648837"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertTriangleListToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 95 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertTriangleListToArray(FGeometryScriptTriangleList TriangleList,TArray<FIntVector> & TriangleArray)
```

[Разбор связанной реализации](symbols-0648.md#sym-647437)

Комментарий исходника

```
Converts Triangle List to Triangle Array by populating with the appropriate integer triplets.
```

<a id="sym-648838"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToTriangleList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 101 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToTriangleList(const TArray<FIntVector> & TriangleArray,FGeometryScriptTriangleList & TriangleList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647438)

Комментарий исходника

```
Converts a Triangle Array of integer triplets to a Triangle List.
```

<a id="sym-648839"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetScalarListLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 108 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetScalarListLength(FGeometryScriptScalarList ScalarList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647439)

Комментарий исходника

```
Returns the number of items in the Scalar List.
```

<a id="sym-648840"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetScalarListLastIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 115 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetScalarListLastIndex(FGeometryScriptScalarList ScalarList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647440)

Комментарий исходника

```
Returns the index of the last Scalar in Scalar List.
If Scalar List is empty or invalid, the value -1 will be returned
```

<a id="sym-648841"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetScalarListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 122 · prototype

```
UE_API double UGeometryScriptLibrary_ListUtilityFunctions::GetScalarListItem(FGeometryScriptScalarList ScalarList,int Index,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0648.md#sym-647441)

Комментарий исходника

```
Returns the Scalar value associated with Index in Scalar List.
If the Index is not valid for this Scalar List, the value 0.0 will be returned and bIsValidIndex set to false.
```

<a id="sym-648842"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetScalarListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 129 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetScalarListItem(FGeometryScriptScalarList & ScalarList,int Index,double NewValue,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0648.md#sym-647442)

Комментарий исходника

```
Updates the value associated with Index in the Scalar List.  
If the Index is invalid, the operation will fail and bValidIndex will be set to false.
```

<a id="sym-648843"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertScalarListToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 135 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertScalarListToArray(FGeometryScriptScalarList ScalarList,TArray<double> & ScalarArray)
```

[Разбор связанной реализации](symbols-0648.md#sym-647443)

Комментарий исходника

```
Converts a Scalar List to an Scalar Array (an array of doubles).
```

<a id="sym-648844"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToScalarList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 141 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToScalarList(const TArray<double> & VectorArray,FGeometryScriptScalarList & ScalarList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647444)

Комментарий исходника

```
Converts an array of doubles (Scalar Array) to Scalar List.
```

<a id="sym-648845"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::DuplicateScalarList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 147 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::DuplicateScalarList(FGeometryScriptScalarList ScalarList,FGeometryScriptScalarList & DuplicateList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647445)

Комментарий исходника

```
Copies the contents of Scalar List into Duplicate List.
```

<a id="sym-648846"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ClearScalarList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 153 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ClearScalarList(FGeometryScriptScalarList & ScalarList,double ClearValue=0.0)
```

[Разбор связанной реализации](symbols-0648.md#sym-647446)

Комментарий исходника

```
Resets all the items in the Scalar List to the Clear Value.
```

<a id="sym-648847"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetVectorListLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 161 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetVectorListLength(FGeometryScriptVectorList VectorList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647447)

Комментарий исходника

```
Returns the number of items in the Vector List.
```

<a id="sym-648848"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetVectorListLastIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 168 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetVectorListLastIndex(FGeometryScriptVectorList VectorList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647448)

Комментарий исходника

```
Returns the index of the last item in the Vector List.
If Vector List is empty or invalid, the value -1 will be returned.
```

<a id="sym-648849"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetVectorListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 175 · prototype

```
UE_API FVector UGeometryScriptLibrary_ListUtilityFunctions::GetVectorListItem(FGeometryScriptVectorList VectorList,int Index,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0648.md#sym-647449)

Комментарий исходника

```
Returns the FVector stored in the VectorList at the specified location.
if the Index is not valid for this Vector List, the Zero Vector will be returned and bIsValidIndex set to false.
```

<a id="sym-648850"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetVectorListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 182 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetVectorListItem(FGeometryScriptVectorList & VectorList,int Index,FVector NewValue,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0648.md#sym-647450)

Комментарий исходника

```
Updates the value of the FVector stored in the Vector List at the specified location.
If the Index is invalid, the operation will fail and bValidIndex will be set to false.
```

<a id="sym-648851"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertVectorListToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 188 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertVectorListToArray(FGeometryScriptVectorList VectorList,TArray<FVector> & VectorArray)
```

[Разбор связанной реализации](symbols-0648.md#sym-647451)

Комментарий исходника

```
Converts Vector List to an array of FVectors (Vector Array).
```

<a id="sym-648852"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToVectorList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 194 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToVectorList(const TArray<FVector> & VectorArray,FGeometryScriptVectorList & VectorList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647452)

Комментарий исходника

```
Converts an Array of FVectors (Vector Array) to Vector List.
```

<a id="sym-648853"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::DuplicateVectorList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 200 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::DuplicateVectorList(FGeometryScriptVectorList VectorList,FGeometryScriptVectorList & DuplicateList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647453)

Комментарий исходника

```
Copies the contents of Vector List into Duplicate Vector List.
```

<a id="sym-648854"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ClearVectorList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 206 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ClearVectorList(FGeometryScriptVectorList & VectorList,FVector ClearValue=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0648.md#sym-647454)

Комментарий исходника

```
Resets all the items in the Vector List to the Clear Value.
```

<a id="sym-648855"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetUVListLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 214 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetUVListLength(FGeometryScriptUVList UVList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647455)

Комментарий исходника

```
Returns the number of items in the UV List.
```

<a id="sym-648856"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetUVListLastIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 221 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetUVListLastIndex(FGeometryScriptUVList UVList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647456)

Комментарий исходника

```
Returns the index of the last item in the UV List.
If UV List is empty or invalid, the value -1 will be returned.
```

<a id="sym-648857"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetUVListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 228 · prototype

```
UE_API FVector2D UGeometryScriptLibrary_ListUtilityFunctions::GetUVListItem(FGeometryScriptUVList UVList,int Index,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0648.md#sym-647457)

Комментарий исходника

```
Returns the FVector2D stored in the UV List at the specified location.
If the Index is not valid for this UV List, the Zero Vector will be returned and bIsValidIndex set to false.
```

<a id="sym-648858"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetUVListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 235 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetUVListItem(FGeometryScriptUVList & UVList,int Index,FVector2D NewUV,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0648.md#sym-647458)

Комментарий исходника

```
Updates the value of the FVector2D stored in the UV List at the specified location.
If the Index is invalid, the operation will fail and bValidIndex will be set to false on return.
```

<a id="sym-648859"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertUVListToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 241 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertUVListToArray(FGeometryScriptUVList UVList,TArray<FVector2D> & UVArray)
```

[Разбор связанной реализации](symbols-0648.md#sym-647459)

Комментарий исходника

```
Converts a UV List to an array of FVector2Ds (UV Array).
```

<a id="sym-648860"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToUVList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 247 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToUVList(const TArray<FVector2D> & UVArray,FGeometryScriptUVList & UVList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647460)

Комментарий исходника

```
Converts an array of FVector2D (UV Array) to UV List.
```

<a id="sym-648861"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::DuplicateUVList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 253 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::DuplicateUVList(FGeometryScriptUVList UVList,FGeometryScriptUVList & DuplicateList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647461)

Комментарий исходника

```
Duplicates the contents of UV List into Duplicate List.
```

<a id="sym-648862"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ClearUVList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 259 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ClearUVList(FGeometryScriptUVList & UVList,FVector2D ClearUV)
```

[Разбор связанной реализации](symbols-0648.md#sym-647462)

Комментарий исходника

```
Resets all the items in the Vector List to the given Clear UV value.
```

<a id="sym-648863"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetColorListLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 266 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetColorListLength(FGeometryScriptColorList ColorList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647463)

Комментарий исходника

```
Returns the number of items in the Color List.
```

<a id="sym-648864"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetColorListLastIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 273 · prototype

```
UE_API int UGeometryScriptLibrary_ListUtilityFunctions::GetColorListLastIndex(FGeometryScriptColorList ColorList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647464)

Комментарий исходника

```
Returns the index of the last item in the Color List.
If Color List is empty or invalid, the value -1 will be returned.
```

<a id="sym-648865"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::GetColorListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 280 · prototype

```
UE_API FLinearColor UGeometryScriptLibrary_ListUtilityFunctions::GetColorListItem(FGeometryScriptColorList ColorList,int Index,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0648.md#sym-647465)

Комментарий исходника

```
Returns the FLinearColor stored in the Color List at the specified location.
If the Index is not valid for this Color List, FLinearColor::White will be returned and bIsValidIndex set to false.
```

<a id="sym-648866"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetColorListItem

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 287 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetColorListItem(FGeometryScriptColorList & ColorList,int Index,FLinearColor NewColor,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0648.md#sym-647466)

Комментарий исходника

```
Updates the value of the FLinearColor stored in the Color List at the specified location.
If the Index is invalid, the operation will fail and bValidIndex will be set to false.
```

<a id="sym-648867"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertColorListToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 293 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertColorListToArray(FGeometryScriptColorList ColorList,TArray<FLinearColor> & ColorArray)
```

[Разбор связанной реализации](symbols-0648.md#sym-647467)

Комментарий исходника

```
Converts the Color List to an array of FLinearColor (Color Array).
```

<a id="sym-648868"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToColorList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 299 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ConvertArrayToColorList(const TArray<FLinearColor> & ColorArray,FGeometryScriptColorList & ColorList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647468)

Комментарий исходника

```
Converts an array of FLinearColor (Color Array) to a Color List.
```

<a id="sym-648869"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::DuplicateColorList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 305 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::DuplicateColorList(FGeometryScriptColorList ColorList,FGeometryScriptColorList & DuplicateList)
```

[Разбор связанной реализации](symbols-0648.md#sym-647469)

Комментарий исходника

```
Duplicates the contents of Color List into Duplicate List.
```

<a id="sym-648870"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ClearColorList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 311 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ClearColorList(FGeometryScriptColorList & ColorList,FLinearColor ClearColor)
```

[Разбор связанной реализации](symbols-0648.md#sym-647470)

Комментарий исходника

```
Resets all the items in the Color List to the specified Clear Color.
```

<a id="sym-648871"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ExtractColorListChannel

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 317 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ExtractColorListChannel(FGeometryScriptColorList ColorList,FGeometryScriptScalarList & ScalarList,int32 ChannelIndex=0)
```

[Разбор связанной реализации](symbols-0648.md#sym-647483)

Комментарий исходника

```
Populates a Scalar List with values that correspond to the 0, 1, 2, or 3 channel of a Color List.
```

<a id="sym-648872"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ExtractColorListChannels

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 323 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ExtractColorListChannels(FGeometryScriptColorList ColorList,FGeometryScriptVectorList & VectorList,int32 XChannelIndex=0,int32 YChannelIndex=1,int32 ZChannelIndex=2)
```

[Разбор связанной реализации](symbols-0648.md#sym-647484)

Комментарий исходника

```
Populates a Vector List from a Color List. The channels in the Color List are mapped to vector components by means of X Channel Index, Y Channel Index, and Z Channel Index.
```

<a id="sym-648873"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ExtractUVListComponent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 329 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ExtractUVListComponent(FGeometryScriptUVList UVList,FGeometryScriptScalarList & ScalarList,int32 ComponentIndex=0)
```

[Разбор связанной реализации](symbols-0648.md#sym-647485)

Комментарий исходника

```
Populates a Scalar List with values that correspond to the U or V component of a UV List.
```

<a id="sym-648874"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ExtractVectorListComponent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 335 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ExtractVectorListComponent(FGeometryScriptVectorList VectorList,FGeometryScriptScalarList & ScalarList,int32 ComponentIndex=0)
```

[Разбор связанной реализации](symbols-0648.md#sym-647486)

Комментарий исходника

```
Populates a Scalar List with values that correspond to the X Y or Z component of a Vector List.
```

<a id="sym-648875"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::ExtractVectorListComponentsAsUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 341 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::ExtractVectorListComponentsAsUVs(FGeometryScriptVectorList VectorList,FGeometryScriptUVList & UVList,int32 UComponentIndex=0,int32 VComponentIndex=1)
```

[Разбор связанной реализации](symbols-0648.md#sym-647487)

Комментарий исходника

```
Populates a UV List with values that correspond to the X Y or Z components of a Vector List.
```

<a id="sym-648876"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetColorListChannelFromScalars

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 346 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetColorListChannelFromScalars(FGeometryScriptColorList & ColorList,FGeometryScriptScalarList ScalarList,int32 ColorChannel=0,FLinearColor DefaultColor=FLinearColor::Black)
```

[Разбор связанной реализации](symbols-0648.md#sym-647488)

Комментарий исходника

```
Sets the specified Color Channel of the Color List from the corresponding values in the Scalar List, resizing Color List as needed
```

<a id="sym-648877"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetColorListChannelsFromUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 351 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetColorListChannelsFromUVs(FGeometryScriptColorList & ColorList,FGeometryScriptUVList UVList,int32 UToChannelIndex=0,int32 VToChannelIndex=1,FLinearColor DefaultColor=FLinearColor::Black)
```

[Разбор связанной реализации](symbols-0648.md#sym-647489)

Комментарий исходника

```
Sets the specified Color Channels of the Color List from the corresponding values in the UV List, resizing Color List as needed
```

<a id="sym-648878"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetColorListChannelsFromVectors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 356 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetColorListChannelsFromVectors(FGeometryScriptColorList & ColorList,FGeometryScriptVectorList VectorList,int32 XToChannelIndex=0,int32 YToChannelIndex=1,int32 ZToChannelIndex=2,FLinearColor DefaultColor=FLinearColor::Black)
```

[Разбор связанной реализации](symbols-0648.md#sym-647490)

Комментарий исходника

```
Sets the specified Color Channels of the Color List from the corresponding values in the Vector List, resizing Color List as needed
```

<a id="sym-648879"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetUVListComponentFromScalars

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 361 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetUVListComponentFromScalars(FGeometryScriptUVList & UVList,FGeometryScriptScalarList ScalarList,int32 UVComponent=0,FVector2D DefaultUV=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0648.md#sym-647491)

Комментарий исходника

```
Sets the specified Component of the UV List from the corresponding values in the Scalar List, resizing UV List as needed
```

<a id="sym-648880"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetVectorListComponentFromScalars

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 366 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetVectorListComponentFromScalars(FGeometryScriptVectorList & VectorList,FGeometryScriptScalarList ScalarList,int32 VectorComponent=0,FVector DefaultVector=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0648.md#sym-647492)

Комментарий исходника

```
Sets the specified Component of the Vector List from the corresponding values in the Scalar List, resizing Vector List as needed
```

<a id="sym-648881"></a>

## UGeometryScriptLibrary_ListUtilityFunctions::SetVectorListComponentsFromUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ListUtilityFunctions.h, строка 371 · prototype

```
UE_API void UGeometryScriptLibrary_ListUtilityFunctions::SetVectorListComponentsFromUVs(FGeometryScriptVectorList & VectorList,FGeometryScriptUVList UVList,int32 UToVectorComponent=0,int32 VToVectorComponent=1,FVector DefaultVector=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0648.md#sym-647493)

Комментарий исходника

```
Sets the specified Components of the Vector List from the corresponding values in the UV List, resizing Vector List as needed
```

<a id="sym-648882"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::CheckStaticMeshHasAvailableLOD

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 242 · prototype

```
UE_API bool UGeometryScriptLibrary_StaticMeshFunctions::CheckStaticMeshHasAvailableLOD(UStaticMesh * StaticMeshAsset,FGeometryScriptMeshReadLOD RequestedLOD,EGeometryScriptSearchOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647507)

<a id="sym-648883"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::GetNumStaticMeshLODsOfType

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 253 · prototype

```
UE_API int UGeometryScriptLibrary_StaticMeshFunctions::GetNumStaticMeshLODsOfType(UStaticMesh * StaticMeshAsset,EGeometryScriptLODType LODType=EGeometryScriptLODType::SourceModel)
```

[Разбор связанной реализации](symbols-0648.md#sym-647508)

<a id="sym-648884"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMeshV2

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 267 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMeshV2(UStaticMesh * FromStaticMeshAsset,UDynamicMesh * ToDynamicMesh,FGeometryScriptCopyMeshFromAssetOptions AssetOptions,FGeometryScriptMeshReadLOD RequestedLOD,EGeometryScriptOutcomePins & Outcome,bool bUseSectionMaterials=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647497)

<a id="sym-648885"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 283 · function

```
UDynamicMesh * UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMesh(UStaticMesh * FromStaticMeshAsset,UDynamicMesh * ToDynamicMesh,FGeometryScriptCopyMeshFromAssetOptions AssetOptions,FGeometryScriptMeshReadLOD RequestedLOD,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

Возвращает результат CopyMeshFromStaticMeshV2 с аргументами FromStaticMeshAsset, ToDynamicMesh, AssetOptions, RequestedLOD, Outcome, true, Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–292

```
291 Возвращает CopyMeshFromStaticMeshV2(FromStaticMeshAsset, ToDynamicMesh, AssetOptions, RequestedLOD, Outcome, true, Debug)
```

<a id="sym-648886"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 301 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh(UDynamicMesh * FromDynamicMesh,UStaticMesh * ToStaticMeshAsset,FGeometryScriptCopyMeshToAssetOptions Options,FGeometryScriptMeshWriteLOD TargetLOD,EGeometryScriptOutcomePins & Outcome,bool bUseSectionMaterials=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647498)

<a id="sym-648887"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 312 · function

```
UDynamicMesh * UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh(UDynamicMesh * FromDynamicMesh,UStaticMesh * ToStaticMeshAsset,FGeometryScriptCopyMeshToAssetOptions Options,FGeometryScriptMeshWriteLOD TargetLOD,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

Возвращает результат CopyMeshToStaticMesh с аргументами FromDynamicMesh, ToStaticMeshAsset, Options, TargetLOD, Outcome, true, Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–321

```
320 Возвращает CopyMeshToStaticMesh(FromDynamicMesh, ToStaticMeshAsset, Options, TargetLOD, Outcome, true, Debug)
```

<a id="sym-648888"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::GetSectionMaterialListFromStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 337 · prototype

```
UE_API void UGeometryScriptLibrary_StaticMeshFunctions::GetSectionMaterialListFromStaticMesh(UStaticMesh * FromStaticMeshAsset,FGeometryScriptMeshReadLOD RequestedLOD,TArray<UMaterialInterface * > & MaterialList,TArray<int32> & MaterialIndex,TArray<FName> & MaterialSlotNames,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647513)

<a id="sym-648889"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::GetLODMaterialListFromSkeletalMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 357 · prototype

```
UE_API void UGeometryScriptLibrary_StaticMeshFunctions::GetLODMaterialListFromSkeletalMesh(USkeletalMesh * FromSkeletalMeshAsset,FGeometryScriptMeshReadLOD RequestedLOD,TArray<UMaterialInterface * > & MaterialList,TArray<int32> & MaterialIndex,TArray<FName> & MaterialSlotNames,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647514)

<a id="sym-648890"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 372 · prototype

```
UE_API void UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromStaticMesh(const UStaticMesh * FromStaticMeshAsset,TArray<UMaterialInterface * > & MaterialList,TArray<FName> & MaterialSlotNames,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647509)

<a id="sym-648891"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromSkeletalMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 383 · prototype

```
UE_API void UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromSkeletalMesh(const USkeletalMesh * FromSkeletalMeshAsset,TArray<UMaterialInterface * > & MaterialList,TArray<FName> & MaterialSlotNames,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647510)

<a id="sym-648892"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::ConvertMaterialMapToMaterialList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 392 · prototype

```
UE_API void UGeometryScriptLibrary_StaticMeshFunctions::ConvertMaterialMapToMaterialList(const TMap<FName,UMaterialInterface * > & MaterialMap,TArray<UMaterialInterface * > & MaterialList,TArray<FName> & MaterialSlotNames)
```

[Разбор связанной реализации](symbols-0648.md#sym-647511)

Комментарий исходника

```
Converts material map to a material list and a slot names list. Null materials will be kept in the list, and the list will have the same number of elements as the map.
```

<a id="sym-648893"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::ConvertMaterialListToMaterialMap

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 402 · prototype

```
UE_API TMap<FName,UMaterialInterface * > UGeometryScriptLibrary_StaticMeshFunctions::ConvertMaterialListToMaterialMap(const TArray<UMaterialInterface * > & MaterialList,const TArray<FName> & MaterialSlotNames)
```

[Разбор связанной реализации](symbols-0648.md#sym-647512)

Комментарий исходника

```
Converts material list and slot names list to material map, which is the format expected by CreateNewSkeletalMeshAssetFromMesh.
Material List and Material Slot Names should have the same length. However, if there are fewer slot names than materials, 
slot names will be auto-generated (as '[Name of material]_[Index]', or 'Material_[Index]' for null materials)
```

<a id="sym-648894"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromSkeletalMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 410 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromSkeletalMesh(USkeletalMesh * FromSkeletalMeshAsset,UDynamicMesh * ToDynamicMesh,FGeometryScriptCopyMeshFromAssetOptions AssetOptions,FGeometryScriptMeshReadLOD RequestedLOD,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647516)

<a id="sym-648895"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToSkeletalMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 423 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToSkeletalMesh(UDynamicMesh * FromDynamicMesh,USkeletalMesh * ToSkeletalMeshAsset,FGeometryScriptCopyMeshToAssetOptions Options,FGeometryScriptMeshWriteLOD TargetLOD,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647518)

<a id="sym-648896"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::CopyMorphTargetToSkeletalMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 441 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_StaticMeshFunctions::CopyMorphTargetToSkeletalMesh(UDynamicMesh * FromMorphTarget,USkeletalMesh * ToSkeletalMeshAsset,FName MorphTargetName,FGeometryScriptCopyMorphTargetToAssetOptions Options,FGeometryScriptMeshWriteLOD TargetLOD,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647521)

<a id="sym-648897"></a>

## UGeometryScriptLibrary_StaticMeshFunctions::CopySkinWeightProfileToSkeletalMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshAssetFunctions.h, строка 460 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_StaticMeshFunctions::CopySkinWeightProfileToSkeletalMesh(UDynamicMesh * FromDynamicMesh,USkeletalMesh * ToSkeletalMeshAsset,FName TargetProfileName,FName SourceProfileName,FGeometryScriptCopySkinWeightProfileToAssetOptions Options,FGeometryScriptMeshWriteLOD TargetLOD,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647522)

<a id="sym-648898"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::ConvertBakeResolutionToInt

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 553 · prototype

```
UE_API int UGeometryScriptLibrary_MeshBakeFunctions::ConvertBakeResolutionToInt(EGeometryScriptBakeResolution BakeResolution)
```

[Разбор связанной реализации](symbols-0648.md#sym-647552)

<a id="sym-648899"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeTangentNormal

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 556 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeTangentNormal()
```

[Разбор связанной реализации](symbols-0648.md#sym-647553)

<a id="sym-648900"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeObjectNormal

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 559 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeObjectNormal()
```

[Разбор связанной реализации](symbols-0648.md#sym-647554)

<a id="sym-648901"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeFaceNormal

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 562 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeFaceNormal()
```

[Разбор связанной реализации](symbols-0648.md#sym-647555)

<a id="sym-648902"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeBentNormal

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 565 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeBentNormal(int OcclusionRays=16,float MaxDistance=0.0f,float SpreadAngle=180.0f,EGeometryScriptBakeNormalSpace NormalSpace=EGeometryScriptBakeNormalSpace::Tangent)
```

[Разбор связанной реализации](symbols-0648.md#sym-647556)

<a id="sym-648903"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypePosition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 572 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypePosition()
```

[Разбор связанной реализации](symbols-0648.md#sym-647557)

<a id="sym-648904"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeCurvature

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 575 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeCurvature(EGeometryScriptBakeCurvatureTypeMode CurvatureType=EGeometryScriptBakeCurvatureTypeMode::Mean,EGeometryScriptBakeCurvatureColorMode ColorMapping=EGeometryScriptBakeCurvatureColorMode::Grayscale,float ColorRangeMultiplier=1.0f,float MinRangeMultiplier=0.0f,EGeometryScriptBakeCurvatureClampMode Clamping=EGeometryScriptBakeCurvatureClampMode::None)
```

[Разбор связанной реализации](symbols-0648.md#sym-647558)

<a id="sym-648905"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeAmbientOcclusion

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 583 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeAmbientOcclusion(int OcclusionRays=16,float MaxDistance=0.0f,float SpreadAngle=180.0f,float BiasAngle=15.0f)
```

[Разбор связанной реализации](symbols-0648.md#sym-647559)

<a id="sym-648906"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeTexture

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 590 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeTexture(UTexture2D * SourceTexture=nullptr,int SourceUVLayer=0)
```

[Разбор связанной реализации](symbols-0648.md#sym-647560)

<a id="sym-648907"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeMultiTexture

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 595 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeMultiTexture(const TArray<UTexture2D * > & MaterialIDSourceTextures,int SourceUVLayer=0)
```

[Разбор связанной реализации](symbols-0648.md#sym-647561)

<a id="sym-648908"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeVertexColor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 600 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeVertexColor()
```

[Разбор связанной реализации](symbols-0648.md#sym-647562)

<a id="sym-648909"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeMaterialID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 603 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeMaterialID()
```

[Разбор связанной реализации](symbols-0648.md#sym-647563)

<a id="sym-648910"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeUVShell

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 606 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeUVShell(int SourceUVLayer=0,float WireframeThickness=1.0f,FLinearColor WireframeColor=FLinearColor::Blue,FLinearColor ShellColor=FLinearColor::Gray,FLinearColor BackgroundColor=FLinearColor (0.0f,0.0f,0.0f,0.0f))
```

[Разбор связанной реализации](symbols-0648.md#sym-647564)

<a id="sym-648911"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeHeight

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 614 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeHeight(EGeometryScriptBakeHeightRangeMode RangeMode=EGeometryScriptBakeHeightRangeMode::Absolute,float InnerDistance=-1.0f,float OuterDistance=1.0f)
```

[Разбор связанной реализации](symbols-0648.md#sym-647565)

<a id="sym-648912"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeConstant

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 620 · prototype

```
UE_API FGeometryScriptBakeTypeOptions UGeometryScriptLibrary_MeshBakeFunctions::MakeBakeTypeConstant(float Value=0.0f)
```

[Разбор связанной реализации](symbols-0648.md#sym-647566)

<a id="sym-648913"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::BakeTexture

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 624 · prototype

```
UE_API TArray<UTexture2D * > UGeometryScriptLibrary_MeshBakeFunctions::BakeTexture(UDynamicMesh * TargetMesh,FTransform TargetTransform,FGeometryScriptBakeTargetMeshOptions TargetOptions,UDynamicMesh * SourceMesh,FTransform SourceTransform,FGeometryScriptBakeSourceMeshOptions SourceOptions,const TArray<FGeometryScriptBakeTypeOptions> & BakeTypes,FGeometryScriptBakeTextureOptions BakeOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647567)

<a id="sym-648914"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::BakeVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 636 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBakeFunctions::BakeVertex(UDynamicMesh * TargetMesh,FTransform TargetTransform,FGeometryScriptBakeTargetMeshOptions TargetOptions,UDynamicMesh * SourceMesh,FTransform SourceTransform,FGeometryScriptBakeSourceMeshOptions SourceOptions,FGeometryScriptBakeOutputType BakeTypes,FGeometryScriptBakeVertexOptions BakeOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647568)

<a id="sym-648915"></a>

## UGeometryScriptLibrary_MeshBakeFunctions::BakeTextureFromRenderCaptures

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBakeFunctions.h, строка 649 · prototype

```
UE_API FGeometryScriptRenderCaptureTextures UGeometryScriptLibrary_MeshBakeFunctions::BakeTextureFromRenderCaptures(UDynamicMesh * TargetMesh,FTransform TargetLocalToWorld,FGeometryScriptBakeTargetMeshOptions TargetOptions,const TArray<AActor * > SourceActors,FGeometryScriptBakeRenderCaptureOptions BakeOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647569)

<a id="sym-648916"></a>

## FGeometryScriptAppendMeshOptions::UpdateAttributesForCombineMode

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 88 · prototype

```
UE_API void FGeometryScriptAppendMeshOptions::UpdateAttributesForCombineMode(UE::Geometry::FDynamicMesh3 & Target,const UE::Geometry::FDynamicMesh3 & Source)
```

Реализация для этой записи пока не установлена.

<a id="sym-648917"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::DiscardMeshAttributes

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 120 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::DiscardMeshAttributes(UDynamicMesh * TargetMesh,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647572)

<a id="sym-648918"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::SetVertexPosition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 128 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::SetVertexPosition(UDynamicMesh * TargetMesh,int VertexID,FVector NewPosition,bool & bIsValidVertex,bool bDeferChangeNotifications=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-648919"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::SetAllMeshVertexPositions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 141 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::SetAllMeshVertexPositions(UDynamicMesh * TargetMesh,FGeometryScriptVectorList PositionList,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647576)

<a id="sym-648920"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AddVertexToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 151 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AddVertexToMesh(UDynamicMesh * TargetMesh,FVector NewPosition,int & NewVertexIndex,bool bDeferChangeNotifications=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-648921"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AddVerticesToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 162 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AddVerticesToMesh(UDynamicMesh * TargetMesh,FGeometryScriptVectorList NewPositionsList,FGeometryScriptIndexList & NewIndicesList,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647580)

<a id="sym-648922"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::DeleteVertexFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 174 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::DeleteVertexFromMesh(UDynamicMesh * TargetMesh,int VertexID,bool & bWasVertexDeleted,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647582)

<a id="sym-648923"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::DeleteVerticesFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 186 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::DeleteVerticesFromMesh(UDynamicMesh * TargetMesh,FGeometryScriptIndexList VertexList,int & NumDeleted,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647584)

<a id="sym-648924"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AddTriangleToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 197 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AddTriangleToMesh(UDynamicMesh * TargetMesh,FIntVector NewTriangle,int & NewTriangleIndex,int NewTriangleGroupID=0,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-648925"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AddTrianglesToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 210 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AddTrianglesToMesh(UDynamicMesh * TargetMesh,FGeometryScriptTriangleList NewTrianglesList,FGeometryScriptIndexList & NewIndicesList,int NewTriangleGroupID=0,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-648926"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::DeleteTriangleFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 224 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::DeleteTriangleFromMesh(UDynamicMesh * TargetMesh,int TriangleID,bool & bWasTriangleDeleted,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647590)

<a id="sym-648927"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::DeleteTrianglesFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 236 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::DeleteTrianglesFromMesh(UDynamicMesh * TargetMesh,FGeometryScriptIndexList TriangleList,int & NumDeleted,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647592)

<a id="sym-648928"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::DeleteSelectedTrianglesFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 248 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::DeleteSelectedTrianglesFromMesh(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,int & NumDeleted,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647594)

<a id="sym-648929"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::MergeMeshVertexPair

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 268 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::MergeMeshVertexPair(UDynamicMesh * TargetMesh,int32 VertexKeep,int32 VertexDiscard,FGeometryScriptMergeVertexOptions Options,bool & bSuccess,double InterpParam=.5,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647596)

<a id="sym-648930"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::MergeMeshVerticesInSelections

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 294 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::MergeMeshVerticesInSelections(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection SelectionKeep,FGeometryScriptMeshSelection SelectionDiscard,FGeometryScriptMergeVertexOptions Options,int & NumMerged,double InterpParam=.5,double DistanceThreshold=1,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647598)

<a id="sym-648931"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 314 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMesh(UDynamicMesh * TargetMesh,UDynamicMesh * AppendMesh,FTransform AppendTransform,bool bDeferChangeNotifications=false,FGeometryScriptAppendMeshOptions AppendOptions=FGeometryScriptAppendMeshOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647618)

<a id="sym-648932"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMeshWithMaterials

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 329 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMeshWithMaterials(UDynamicMesh * TargetMesh,const TArray<UMaterialInterface * > & TargetMeshMaterialList,UDynamicMesh * AppendMesh,const TArray<UMaterialInterface * > & AppendMeshMaterialList,TArray<UMaterialInterface * > & ResultMeshMaterialList,FTransform AppendTransform,bool bDeferChangeNotifications=false,FGeometryScriptAppendMeshOptions AppendOptions=FGeometryScriptAppendMeshOptions (),bool bCompactAppendedMaterials=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647619)

<a id="sym-648933"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMeshTransformed

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 349 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMeshTransformed(UDynamicMesh * TargetMesh,UDynamicMesh * AppendMesh,const TArray<FTransform> & AppendTransforms,FTransform ConstantTransform,bool bConstantTransformIsRelative=true,bool bDeferChangeNotifications=false,FGeometryScriptAppendMeshOptions AppendOptions=FGeometryScriptAppendMeshOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647620)

<a id="sym-648934"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMeshTransformedWithMaterials

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 369 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMeshTransformedWithMaterials(UDynamicMesh * TargetMesh,const TArray<UMaterialInterface * > & TargetMeshMaterialList,UDynamicMesh * AppendMesh,const TArray<UMaterialInterface * > & AppendMeshMaterialList,TArray<UMaterialInterface * > & ResultMeshMaterialList,const TArray<FTransform> & AppendTransforms,FTransform ConstantTransform,bool bConstantTransformIsRelative=true,bool bDeferChangeNotifications=false,FGeometryScriptAppendMeshOptions AppendOptions=FGeometryScriptAppendMeshOptions (),bool bCompactAppendedMaterials=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647621)

<a id="sym-648935"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMeshRepeated

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 391 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMeshRepeated(UDynamicMesh * TargetMesh,UDynamicMesh * AppendMesh,FTransform AppendTransform,int RepeatCount=1,bool bApplyTransformToFirstInstance=true,bool bDeferChangeNotifications=false,FGeometryScriptAppendMeshOptions AppendOptions=FGeometryScriptAppendMeshOptions (),UGeometryScriptDebug * Debug=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-648936"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMeshRepeatedWithMaterials

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 410 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AppendMeshRepeatedWithMaterials(UDynamicMesh * TargetMesh,const TArray<UMaterialInterface * > & TargetMeshMaterialList,UDynamicMesh * AppendMesh,const TArray<UMaterialInterface * > & AppendMeshMaterialList,TArray<UMaterialInterface * > & ResultMeshMaterialList,FTransform AppendTransform,int RepeatCount=1,bool bApplyTransformToFirstInstance=true,bool bDeferChangeNotifications=false,FGeometryScriptAppendMeshOptions AppendOptions=FGeometryScriptAppendMeshOptions (),bool bCompactAppendedMaterials=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647623)

<a id="sym-648937"></a>

## UGeometryScriptLibrary_MeshBasicEditFunctions::AppendBuffersToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBasicEditFunctions.h, строка 430 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBasicEditFunctions::AppendBuffersToMesh(UDynamicMesh * TargetMesh,const FGeometryScriptSimpleMeshBuffers & Buffers,FGeometryScriptIndexList & NewTriangleIndicesList,int MaterialID=0,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647624)

<a id="sym-648938"></a>

## FGeometryScriptBoneWeight::FGeometryScriptBoneWeight

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 23 · prototype

```
FGeometryScriptBoneWeight::FGeometryScriptBoneWeight()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-648939"></a>

## FGeometryScriptBoneWeight::FGeometryScriptBoneWeight

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 24 · function

```
FGeometryScriptBoneWeight::FGeometryScriptBoneWeight(int32 InBoneIndex,float InWeight)
```

AST · строки 24–27

```
24 Инициализирует — : BoneIndex(InBoneIndex), Weight(InWeight)
26 Пустое тело функции.
```

<a id="sym-648940"></a>

## FGeometryScriptBoneWeightProfile::GetProfileName

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 45 · function

```
FName FGeometryScriptBoneWeightProfile::GetProfileName() const
```

AST · строки 45–45

```
45 Возвращает ProfileName
```

<a id="sym-648941"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::MeshHasBoneWeights

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 266 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::MeshHasBoneWeights(UDynamicMesh * TargetMesh,bool & bHasBoneWeights,FGeometryScriptBoneWeightProfile Profile=FGeometryScriptBoneWeightProfile ())
```

[Разбор связанной реализации](symbols-0648.md#sym-647632)

<a id="sym-648942"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::MeshCreateBoneWeights

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 280 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::MeshCreateBoneWeights(UDynamicMesh * TargetMesh,bool & bProfileExisted,bool bReplaceExistingProfile=false,FGeometryScriptBoneWeightProfile Profile=FGeometryScriptBoneWeightProfile ())
```

[Разбор связанной реализации](symbols-0648.md#sym-647634)

<a id="sym-648943"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::MeshCopyBoneWeights

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 296 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::MeshCopyBoneWeights(UDynamicMesh * TargetMesh,bool & bProfileExisted,FGeometryScriptBoneWeightProfile TargetProfile,FGeometryScriptBoneWeightProfile SourceProfile=FGeometryScriptBoneWeightProfile ())
```

[Разбор связанной реализации](symbols-0648.md#sym-647636)

<a id="sym-648944"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::GetMaxBoneWeightIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 311 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::GetMaxBoneWeightIndex(UDynamicMesh * TargetMesh,bool & bHasBoneWeights,int & MaxBoneIndex,FGeometryScriptBoneWeightProfile Profile=FGeometryScriptBoneWeightProfile ())
```

[Разбор связанной реализации](symbols-0648.md#sym-647638)

<a id="sym-648945"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::GetVertexBoneWeights

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 326 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::GetVertexBoneWeights(UDynamicMesh * TargetMesh,int VertexID,TArray<FGeometryScriptBoneWeight> & BoneWeights,bool & bHasValidBoneWeights,FGeometryScriptBoneWeightProfile Profile=FGeometryScriptBoneWeightProfile ())
```

[Разбор связанной реализации](symbols-0648.md#sym-647640)

<a id="sym-648946"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::GetLargestVertexBoneWeight

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 342 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::GetLargestVertexBoneWeight(UDynamicMesh * TargetMesh,int VertexID,FGeometryScriptBoneWeight & BoneWeight,bool & bHasValidBoneWeights,FGeometryScriptBoneWeightProfile Profile=FGeometryScriptBoneWeightProfile ())
```

[Разбор связанной реализации](symbols-0648.md#sym-647642)

<a id="sym-648947"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::SetVertexBoneWeights

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 358 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::SetVertexBoneWeights(UDynamicMesh * TargetMesh,int VertexID,const TArray<FGeometryScriptBoneWeight> & BoneWeights,bool & bIsValidVertexID,FGeometryScriptBoneWeightProfile Profile=FGeometryScriptBoneWeightProfile (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647644)

<a id="sym-648948"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::BlendBoneWeights

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 379 · prototype

```
UE_API void UGeometryScriptLibrary_MeshBoneWeightFunctions::BlendBoneWeights(const TArray<FGeometryScriptBoneWeight> & BoneWeightsA,const TArray<FGeometryScriptBoneWeight> & BoneWeightsB,float Alpha,TArray<FGeometryScriptBoneWeight> & Result,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647646)

<a id="sym-648949"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::SetAllVertexBoneWeights

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 394 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::SetAllVertexBoneWeights(UDynamicMesh * TargetMesh,const TArray<FGeometryScriptBoneWeight> & BoneWeights,FGeometryScriptBoneWeightProfile Profile=FGeometryScriptBoneWeightProfile (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647647)

<a id="sym-648950"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::PruneBoneWeights

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 414 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::PruneBoneWeights(UDynamicMesh * TargetMesh,const TArray<FName> & BonesToPrune,FGeometryScriptPruneBoneWeightsOptions Options,FGeometryScriptBoneWeightProfile Profile=FGeometryScriptBoneWeightProfile (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647649)

<a id="sym-648951"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::ComputeSmoothBoneWeights

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 430 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::ComputeSmoothBoneWeights(UDynamicMesh * TargetMesh,USkeleton * Skeleton,FGeometryScriptSmoothBoneWeightsOptions Options,FGeometryScriptBoneWeightProfile Profile=FGeometryScriptBoneWeightProfile (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647653)

<a id="sym-648952"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::TransferBoneWeightsFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 449 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::TransferBoneWeightsFromMesh(UDynamicMesh * SourceMesh,UDynamicMesh * TargetMesh,FGeometryScriptTransferBoneWeightsOptions Options=FGeometryScriptTransferBoneWeightsOptions (),FGeometryScriptMeshSelection Selection=FGeometryScriptMeshSelection (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647655)

<a id="sym-648953"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::CopyBonesFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 464 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::CopyBonesFromMesh(UDynamicMesh * SourceMesh,UDynamicMesh * TargetMesh,FGeometryScriptCopyBonesFromMeshOptions Options=FGeometryScriptCopyBonesFromMeshOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647661)

<a id="sym-648954"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::CopyBonesFromSkeleton

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 478 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::CopyBonesFromSkeleton(USkeleton * SourceSkeleton,UDynamicMesh * TargetMesh,FGeometryScriptCopyBonesFromMeshOptions Options=FGeometryScriptCopyBonesFromMeshOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647664)

<a id="sym-648955"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::DiscardBonesFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 490 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::DiscardBonesFromMesh(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647666)

<a id="sym-648956"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::GetBoneIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 504 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::GetBoneIndex(UDynamicMesh * TargetMesh,FName BoneName,bool & bIsValidBoneName,int & BoneIndex,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647668)

<a id="sym-648957"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::GetRootBoneName

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 519 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::GetRootBoneName(UDynamicMesh * TargetMesh,FName & BoneName,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647670)

<a id="sym-648958"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::GetBoneChildren

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 535 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::GetBoneChildren(UDynamicMesh * TargetMesh,FName BoneName,bool bRecursive,bool & bIsValidBoneName,TArray<FGeometryScriptBoneInfo> & ChildrenInfo,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647672)

<a id="sym-648959"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::GetBoneInfo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 553 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::GetBoneInfo(UDynamicMesh * TargetMesh,FName BoneName,bool & bIsValidBoneName,FGeometryScriptBoneInfo & BoneInfo,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647674)

<a id="sym-648960"></a>

## UGeometryScriptLibrary_MeshBoneWeightFunctions::GetAllBonesInfo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBoneWeightFunctions.h, строка 568 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBoneWeightFunctions::GetAllBonesInfo(UDynamicMesh * TargetMesh,TArray<FGeometryScriptBoneInfo> & BonesInfo,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647676)

<a id="sym-648961"></a>

## UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshBoolean

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBooleanFunctions.h, строка 178 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshBoolean(UDynamicMesh * TargetMesh,FTransform TargetTransform,UDynamicMesh * ToolMesh,FTransform ToolTransform,EGeometryScriptBooleanOperation Operation,FGeometryScriptMeshBooleanOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647678)

<a id="sym-648962"></a>

## UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshSelfUnion

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBooleanFunctions.h, строка 192 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshSelfUnion(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelfUnionOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647682)

<a id="sym-648963"></a>

## UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshPlaneCut

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBooleanFunctions.h, строка 206 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshPlaneCut(UDynamicMesh * TargetMesh,FTransform CutFrame,FGeometryScriptMeshPlaneCutOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647686)

<a id="sym-648964"></a>

## UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshPlaneSlice

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBooleanFunctions.h, строка 220 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshPlaneSlice(UDynamicMesh * TargetMesh,FTransform CutFrame,FGeometryScriptMeshPlaneSliceOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647688)

<a id="sym-648965"></a>

## UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshMirror

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBooleanFunctions.h, строка 234 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshMirror(UDynamicMesh * TargetMesh,FTransform MirrorFrame,FGeometryScriptMeshMirrorOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647690)

<a id="sym-648966"></a>

## UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshIsoCurves

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshBooleanFunctions.h, строка 250 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshIsoCurves(UDynamicMesh * TargetMesh,FGeometryScriptMeshIsoCurveOptions Options,const FGeometryScriptScalarList & PerVertexValue,float IsoValue=.5,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647692)

<a id="sym-648967"></a>

## UGeometryScriptLibrary_MeshComparisonFunctions::IsSameMeshAs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshComparisonFunctions.h, строка 109 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshComparisonFunctions::IsSameMeshAs(UDynamicMesh * TargetMesh,UDynamicMesh * OtherMesh,FGeometryScriptIsSameMeshOptions Options,bool & bIsSameMesh,FGeometryScriptMeshDifferenceInfo & DifferenceInfo,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647695)

<a id="sym-648968"></a>

## UGeometryScriptLibrary_MeshComparisonFunctions::IsSameMeshAs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshComparisonFunctions.h, строка 119 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshComparisonFunctions::IsSameMeshAs(UDynamicMesh * TargetMesh,UDynamicMesh * OtherMesh,FGeometryScriptIsSameMeshOptions Options,bool & bIsSameMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647700)

<a id="sym-648969"></a>

## UGeometryScriptLibrary_MeshComparisonFunctions::MeasureDistancesBetweenMeshes

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshComparisonFunctions.h, строка 131 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshComparisonFunctions::MeasureDistancesBetweenMeshes(UDynamicMesh * TargetMesh,UDynamicMesh * OtherMesh,FGeometryScriptMeasureMeshDistanceOptions Options,double & MaxDistance,double & MinDistance,double & AverageDistance,double & RootMeanSqrDeviation,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647707)

<a id="sym-648970"></a>

## UGeometryScriptLibrary_MeshComparisonFunctions::IsIntersectingMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshComparisonFunctions.h, строка 146 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshComparisonFunctions::IsIntersectingMesh(UDynamicMesh * TargetMesh,FTransform TargetTransform,UDynamicMesh * OtherMesh,FTransform OtherTransform,bool & bIsIntersecting,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647701)

<a id="sym-648971"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::SplitMeshByComponents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 32 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDecompositionFunctions::SplitMeshByComponents(UDynamicMesh * TargetMesh,TArray<UDynamicMesh * > & ComponentMeshes,UDynamicMeshPool * MeshPool,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647713)

<a id="sym-648972"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::SplitMeshByVertexOverlap

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 47 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDecompositionFunctions::SplitMeshByVertexOverlap(UDynamicMesh * TargetMesh,TArray<UDynamicMesh * > & ComponentMeshes,UDynamicMeshPool * MeshPool,double ConnectVerticesThreshold=.001,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647716)

<a id="sym-648973"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::SplitMeshByMaterialIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 63 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDecompositionFunctions::SplitMeshByMaterialIDs(UDynamicMesh * TargetMesh,TArray<UDynamicMesh * > & ComponentMeshes,TArray<int> & ComponentMaterialIDs,UDynamicMeshPool * MeshPool,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647719)

<a id="sym-648974"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::SplitMeshByPolygroups

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 79 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDecompositionFunctions::SplitMeshByPolygroups(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,TArray<UDynamicMesh * > & ComponentMeshes,TArray<int> & ComponentPolygroups,UDynamicMeshPool * MeshPool,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647722)

<a id="sym-648975"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::SortMeshesByVolume

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 98 · prototype

```
UE_API void UGeometryScriptLibrary_MeshDecompositionFunctions::SortMeshesByVolume(TArray<UDynamicMesh * > & Meshes,bool bStableSort=false,EArraySortOrder SortOrder=EArraySortOrder::Ascending)
```

[Разбор связанной реализации](symbols-0648.md#sym-647727)

<a id="sym-648976"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::SortMeshesByArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 112 · prototype

```
UE_API void UGeometryScriptLibrary_MeshDecompositionFunctions::SortMeshesByArea(TArray<UDynamicMesh * > & Meshes,bool bStableSort=false,EArraySortOrder SortOrder=EArraySortOrder::Ascending)
```

[Разбор связанной реализации](symbols-0648.md#sym-647729)

<a id="sym-648977"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::SortMeshesByBoundsVolume

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 126 · prototype

```
UE_API void UGeometryScriptLibrary_MeshDecompositionFunctions::SortMeshesByBoundsVolume(TArray<UDynamicMesh * > & Meshes,bool bStableSort=false,EArraySortOrder SortOrder=EArraySortOrder::Ascending)
```

[Разбор связанной реализации](symbols-0648.md#sym-647731)

<a id="sym-648978"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::SortMeshesByCustomValues

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 142 · prototype

```
UE_API void UGeometryScriptLibrary_MeshDecompositionFunctions::SortMeshesByCustomValues(TArray<UDynamicMesh * > & Meshes,const TArray<float> & ValuesToSortBy,bool bStableSort=false,EArraySortOrder SortOrder=EArraySortOrder::Ascending)
```

[Разбор связанной реализации](symbols-0648.md#sym-647733)

<a id="sym-648979"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::GetSubMeshFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 153 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDecompositionFunctions::GetSubMeshFromMesh(UDynamicMesh * TargetMesh,UDynamicMesh * StoreToSubmesh,FGeometryScriptIndexList TriangleList,UDynamicMesh * & StoreToSubmeshOut,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647734)

<a id="sym-648980"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::CopyMeshSelectionToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 167 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDecompositionFunctions::CopyMeshSelectionToMesh(UDynamicMesh * TargetMesh,UDynamicMesh * StoreToSubmesh,FGeometryScriptMeshSelection Selection,UDynamicMesh * & StoreToSubmeshOut,bool bAppendToExisting=false,bool bPreserveGroupIDs=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647736)

<a id="sym-648981"></a>

## UGeometryScriptLibrary_MeshDecompositionFunctions::CopyMeshToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDecompositionFunctions.h, строка 181 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDecompositionFunctions::CopyMeshToMesh(UDynamicMesh * CopyFromMesh,UDynamicMesh * CopyToMesh,UDynamicMesh * & CopyToMeshOut,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647739)

<a id="sym-648982"></a>

## UGeometryScriptLibrary_MeshDeformFunctions::ApplyBendWarpToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDeformFunctions.h, строка 274 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDeformFunctions::ApplyBendWarpToMesh(UDynamicMesh * TargetMesh,FGeometryScriptBendWarpOptions Options,FTransform BendOrientation,float BendAngle=45,float BendExtent=50,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647742)

<a id="sym-648983"></a>

## UGeometryScriptLibrary_MeshDeformFunctions::ApplyTwistWarpToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDeformFunctions.h, строка 288 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDeformFunctions::ApplyTwistWarpToMesh(UDynamicMesh * TargetMesh,FGeometryScriptTwistWarpOptions Options,FTransform TwistOrientation,float TwistAngle=45,float TwistExtent=50,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647744)

<a id="sym-648984"></a>

## UGeometryScriptLibrary_MeshDeformFunctions::ApplyFlareWarpToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDeformFunctions.h, строка 303 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDeformFunctions::ApplyFlareWarpToMesh(UDynamicMesh * TargetMesh,FGeometryScriptFlareWarpOptions Options,FTransform FlareOrientation,float FlarePercentX=0,float FlarePercentY=0,float FlareExtent=50,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647746)

<a id="sym-648985"></a>

## UGeometryScriptLibrary_MeshDeformFunctions::ApplyMathWarpToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDeformFunctions.h, строка 319 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDeformFunctions::ApplyMathWarpToMesh(UDynamicMesh * TargetMesh,FTransform WarpOrientation,EGeometryScriptMathWarpType WarpType,FGeometryScriptMathWarpOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647748)

<a id="sym-648986"></a>

## UGeometryScriptLibrary_MeshDeformFunctions::ApplyPerlinNoiseToMesh2

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDeformFunctions.h, строка 333 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDeformFunctions::ApplyPerlinNoiseToMesh2(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptPerlinNoiseOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647752)

<a id="sym-648987"></a>

## UGeometryScriptLibrary_MeshDeformFunctions::ComputePerlinNoise

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDeformFunctions.h, строка 344 · prototype

```
UE_API FGeometryScriptScalarList UGeometryScriptLibrary_MeshDeformFunctions::ComputePerlinNoise(FGeometryScriptVectorList Positions,FGeometryScriptPerlinNoiseOptions Options)
```

[Разбор связанной реализации](symbols-0648.md#sym-647757)

<a id="sym-648988"></a>

## UGeometryScriptLibrary_MeshDeformFunctions::ApplyIterativeSmoothingToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDeformFunctions.h, строка 353 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDeformFunctions::ApplyIterativeSmoothingToMesh(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptIterativeMeshSmoothingOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647759)

<a id="sym-648989"></a>

## UGeometryScriptLibrary_MeshDeformFunctions::ApplyDisplaceFromTextureMap

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDeformFunctions.h, строка 366 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDeformFunctions::ApplyDisplaceFromTextureMap(UDynamicMesh * TargetMesh,UTexture2D * Texture,FGeometryScriptMeshSelection Selection,FGeometryScriptDisplaceFromTextureOptions Options,FGeometryScriptAdaptiveTessellationOptions TessellationOptions,int32 UVLayer=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647765)

<a id="sym-648990"></a>

## UGeometryScriptLibrary_MeshDeformFunctions::ApplyDisplaceFromPerVertexVectors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDeformFunctions.h, строка 382 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDeformFunctions::ApplyDisplaceFromPerVertexVectors(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,const FGeometryScriptVectorList & VectorList,float Magnitude=5.0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647768)

<a id="sym-648991"></a>

## UGeometryScriptLibrary_MeshDeformFunctions::ApplyPerlinNoiseToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshDeformFunctions.h, строка 407 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshDeformFunctions::ApplyPerlinNoiseToMesh(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptPerlinNoiseOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647751)

<a id="sym-648992"></a>

## UGeometryScriptLibrary_MeshGeodesicFunctions::GetShortestVertexPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshGeodesicFunctions.h, строка 34 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshGeodesicFunctions::GetShortestVertexPath(UDynamicMesh * TargetMesh,int32 StartVertexID,int32 EndVertexID,FGeometryScriptIndexList & VertexIDList,bool & bFoundErrors,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647772)

<a id="sym-648993"></a>

## UGeometryScriptLibrary_MeshGeodesicFunctions::GetShortestSurfacePath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshGeodesicFunctions.h, строка 57 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshGeodesicFunctions::GetShortestSurfacePath(UDynamicMesh * TargetMesh,int32 StartTriangleID,FVector StartBaryCoords,int32 EndTriangleID,FVector EndBaryCoords,FGeometryScriptPolyPath & ShortestPath,bool & bFoundErrors,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647777)

<a id="sym-648994"></a>

## UGeometryScriptLibrary_MeshGeodesicFunctions::CreateSurfacePath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshGeodesicFunctions.h, строка 83 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshGeodesicFunctions::CreateSurfacePath(UDynamicMesh * TargetMesh,FVector Direction,int32 StartTriangleID,FVector StartBaryCoords,float MaxPathLength,FGeometryScriptPolyPath & SurfacePath,bool & bFoundErrors,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647786)

<a id="sym-648995"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::GetMaxMaterialID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 23 · prototype

```
UE_API int UGeometryScriptLibrary_MeshMaterialFunctions::GetMaxMaterialID(UDynamicMesh * TargetMesh,bool & bHasMaterialIDs)
```

[Разбор связанной реализации](symbols-0648.md#sym-647805)

<a id="sym-648996"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::EnableMaterialIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 31 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::EnableMaterialIDs(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647793)

<a id="sym-648997"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::ClearMaterialIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 39 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::ClearMaterialIDs(UDynamicMesh * TargetMesh,int ClearValue=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647795)

<a id="sym-648998"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::RemapMaterialIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 46 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::RemapMaterialIDs(UDynamicMesh * TargetMesh,int FromMaterialID,int ToMaterialID,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647797)

<a id="sym-648999"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::RemapToNewMaterialIDsByMaterial

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 63 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::RemapToNewMaterialIDsByMaterial(UDynamicMesh * TargetMesh,const TArray<UMaterialInterface * > & FromMaterialList,const TArray<UMaterialInterface * > & ToMaterialList,int MissingMaterialID=-1,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647799)

<a id="sym-649000"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::RemapAndCombineMaterials

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 87 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::RemapAndCombineMaterials(UDynamicMesh * TargetMesh,const TArray<UMaterialInterface * > & TargetMeshMaterials,const TArray<UMaterialInterface * > & RequiredMaterials,TArray<UMaterialInterface * > & CombinedMaterials,int RemapInvalidMaterialID=-1,bool bCompactDuplicateMaterials=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647801)

