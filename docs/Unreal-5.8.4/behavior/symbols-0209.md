# Записи 208001–209000

[По модулям](README.md) · [Предыдущий том](symbols-0208.md) · [Следующий том](symbols-0210.md)

<a id="sym-208001"></a>

## UE::AnimDatabase::Math::ValueInterpolateCubicStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1142 · function

```
void UE::AnimDatabase::Math::ValueInterpolateCubicStart(float & OutValue,const float P1,const float P2,const float P3,const float Alpha)
```

AST · строки 1142–1147

```
1144 Объявляет — const float V1 = (P2 - P1);
1145 Объявляет — const float V2 = ((P2 - P1) + (P3 - P2)) / 2;
1146 Вызывает HermiteValueInterpolate(OutValue, P1, P2, V1, V2, Alpha)
```

<a id="sym-208002"></a>

## UE::AnimDatabase::Math::AngleInterpolateCubicStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1149 · function

```
void UE::AnimDatabase::Math::AngleInterpolateCubicStart(float & OutAngle,const float A1,const float A2,const float A3,const float Alpha)
```

AST · строки 1149–1156

```
1151 Объявляет — const float A2A1Diff = FMath::FindDeltaAngleRadians(A1, A2);
1152 Объявляет — const float A3A2Diff = FMath::FindDeltaAngleRadians(A2, A3);
1153 Объявляет — const float V1 = A2A1Diff;
1154 Объявляет — const float V2 = (A2A1Diff + A3A2Diff) / 2;
1155 Вызывает HermiteAngleInterpolate(OutAngle, A1, A2, V1, V2, Alpha)
```

<a id="sym-208003"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1158 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicStart(FVector & OutLocation,const FVector P1,const FVector P2,const FVector P3,const float Alpha)
```

AST · строки 1158–1163

```
1160 Объявляет — const FVector3f V1 = (FVector3f)(P2 - P1);
1161 Объявляет — const FVector3f V2 = (FVector3f)((P2 - P1) + (P3 - P2)) / 2;
1162 Вызывает HermiteLocationInterpolate(OutLocation, P1, P2, V1, V2, Alpha)
```

<a id="sym-208004"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1165 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicStart(FVector3f & OutLocation,const FVector3f P1,const FVector3f P2,const FVector3f P3,const float Alpha)
```

AST · строки 1165–1170

```
1167 Объявляет — const FVector3f V1 = (P2 - P1);
1168 Объявляет — const FVector3f V2 = ((P2 - P1) + (P3 - P2)) / 2;
1169 Вызывает HermiteLocationInterpolate(OutLocation, P1, P2, V1, V2, Alpha)
```

<a id="sym-208005"></a>

## UE::AnimDatabase::Math::RotationInterpolateCubicStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1172 · function

```
void UE::AnimDatabase::Math::RotationInterpolateCubicStart(FQuat4f & OutRotation,const FQuat4f R1,const FQuat4f R2,const FQuat4f R3,const float Alpha)
```

AST · строки 1172–1179

```
1174 Объявляет — const FVector3f R2R1Diff = (R2 * R1.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1175 Объявляет — const FVector3f R3R2Diff = (R3 * R2.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1176 Объявляет — const FVector3f V1 = R2R1Diff;
1177 Объявляет — const FVector3f V2 = (R2R1Diff + R3R2Diff) / 2;
1178 Вызывает HermiteRotationInterpolate(OutRotation, R1, R2, V1, V2, Alpha)
```

<a id="sym-208006"></a>

## UE::AnimDatabase::Math::ScaleInterpolateCubicStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1181 · function

```
void UE::AnimDatabase::Math::ScaleInterpolateCubicStart(FVector3f & OutScale,const FVector3f S1,const FVector3f S2,const FVector3f S3,const float Alpha)
```

AST · строки 1181–1188

```
1183 Объявляет — const FVector3f S2SubS1 = VectorLogSafe(VectorDivMax(S2, S1, UE_SMALL_NUMBER));
1184 Объявляет — const FVector3f S3SubS2 = VectorLogSafe(VectorDivMax(S3, S2, UE_SMALL_NUMBER));
1185 Объявляет — const FVector3f V1 = S2SubS1;
1186 Объявляет — const FVector3f V2 = (S2SubS1 + S3SubS2) / 2;
1187 Вызывает HermiteScaleInterpolate(OutScale, S1, S2, V1, V2, Alpha)
```

<a id="sym-208007"></a>

## UE::AnimDatabase::Math::DirectionInterpolateCubicStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1190 · function

```
void UE::AnimDatabase::Math::DirectionInterpolateCubicStart(FVector3f & OutDirection,const FVector3f D1,const FVector3f D2,const FVector3f D3,const float Alpha)
```

AST · строки 1190–1194

```
1192 Вызывает LocationInterpolateCubicStart(OutDirection, D1, D2, D3, Alpha)
1193 Записывает в OutDirection значение OutDirection.GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector)
```

<a id="sym-208008"></a>

## UE::AnimDatabase::Math::TransformInterpolateCubicStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1196 · function

```
void UE::AnimDatabase::Math::TransformInterpolateCubicStart(FTransform3f & OutTransform,const FTransform3f T1,const FTransform3f T2,const FTransform3f T3,const float Alpha)
```

AST · строки 1196–1205

```
1198 Объявляет — FVector3f OutLocation;
1199 Объявляет — FQuat4f OutRotation;
1200 Объявляет — FVector3f OutScale;
1201 Вызывает LocationInterpolateCubicStart(OutLocation, T1.GetLocation(), T2.GetLocation(), T3.GetLocation(), Alpha)
1202 Вызывает RotationInterpolateCubicStart(OutRotation, T1.GetRotation(), T2.GetRotation(), T3.GetRotation(), Alpha)
1203 Вызывает ScaleInterpolateCubicStart(OutScale, T1.GetScale3D(), T2.GetScale3D(), T3.GetScale3D(), Alpha)
1204 Записывает в OutTransform значение FTransform3f(OutRotation, OutLocation, OutScale)
```

<a id="sym-208009"></a>

## UE::AnimDatabase::Math::ArrayInterpolateCubicStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1207 · function

```
void UE::AnimDatabase::Math::ArrayInterpolateCubicStart(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,const float> P1,const TLearningArrayView<1,const float> P2,const TLearningArrayView<1,const float> P3,const float Alpha)
```

AST · строки 1207–1222

```
1214 Объявляет — const int64 ValueNum = OutValues.Num();
1216 Цикл — for (int64 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1218   Объявляет — const float V1 = (P2[ValueIdx] - P1[ValueIdx]);
1219   Объявляет — const float V2 = ((P2[ValueIdx] - P1[ValueIdx]) + (P3[ValueIdx] - P2[ValueIdx])) / 2;
1220   Вызывает HermiteValueInterpolate(OutValues[ValueIdx], P1[ValueIdx], P2[ValueIdx], V1, V2, Alpha)
```

<a id="sym-208010"></a>

## UE::AnimDatabase::Math::ValueInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1224 · function

```
void UE::AnimDatabase::Math::ValueInterpolateCubicEnd(float & OutValue,float & OutValueVelocity,const float P0,const float P1,const float P2,const float Alpha,const float FrameTime)
```

AST · строки 1224–1229

```
1226 Объявляет — const float V1 = ((P1 - P0) + (P2 - P1)) / 2;
1227 Объявляет — const float V2 = (P2 - P1);
1228 Вызывает HermiteValueInterpolate(OutValue, OutValueVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208011"></a>

## UE::AnimDatabase::Math::AngleInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1231 · function

```
void UE::AnimDatabase::Math::AngleInterpolateCubicEnd(float & OutAngle,float & OutAngularVelocity,const float A0,const float A1,const float A2,const float Alpha,const float FrameTime)
```

AST · строки 1231–1238

```
1233 Объявляет — const float A1A0Diff = FMath::FindDeltaAngleRadians(A0, A1);
1234 Объявляет — const float A2A1Diff = FMath::FindDeltaAngleRadians(A1, A2);
1235 Объявляет — const float V1 = (A1A0Diff + A2A1Diff) / 2;
1236 Объявляет — const float V2 = A2A1Diff;
1237 Вызывает HermiteAngleInterpolate(OutAngle, OutAngularVelocity, A1, A2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208012"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1240 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicEnd(FVector & OutLocation,FVector3f & OutLinearVelocity,const FVector P0,const FVector P1,const FVector P2,const float Alpha,const float FrameTime)
```

AST · строки 1240–1245

```
1242 Объявляет — const FVector3f V1 = (FVector3f)((P1 - P0) + (P2 - P1)) / 2;
1243 Объявляет — const FVector3f V2 = (FVector3f)(P2 - P1);
1244 Вызывает HermiteLocationInterpolate(OutLocation, OutLinearVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208013"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1247 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicEnd(FVector3f & OutLocation,FVector3f & OutLinearVelocity,const FVector3f P0,const FVector3f P1,const FVector3f P2,const float Alpha,const float FrameTime)
```

AST · строки 1247–1252

```
1249 Объявляет — const FVector3f V1 = ((P1 - P0) + (P2 - P1)) / 2;
1250 Объявляет — const FVector3f V2 = (P2 - P1);
1251 Вызывает HermiteLocationInterpolate(OutLocation, OutLinearVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208014"></a>

## UE::AnimDatabase::Math::RotationInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1254 · function

```
void UE::AnimDatabase::Math::RotationInterpolateCubicEnd(FQuat4f & OutRotation,FVector3f & OutAngularVelocity,const FQuat4f R0,const FQuat4f R1,const FQuat4f R2,const float Alpha,const float FrameTime)
```

AST · строки 1254–1261

```
1256 Объявляет — const FVector3f R1R0Diff = (R1 * R0.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1257 Объявляет — const FVector3f R2R1Diff = (R2 * R1.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1258 Объявляет — const FVector3f V1 = (R1R0Diff + R2R1Diff) / 2;
1259 Объявляет — const FVector3f V2 = R2R1Diff;
1260 Вызывает HermiteRotationInterpolate(OutRotation, OutAngularVelocity, R1, R2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208015"></a>

## UE::AnimDatabase::Math::ScaleInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1263 · function

```
void UE::AnimDatabase::Math::ScaleInterpolateCubicEnd(FVector3f & OutScale,FVector3f & OutScalarVelocity,const FVector3f S0,const FVector3f S1,const FVector3f S2,const float Alpha,const float FrameTime)
```

AST · строки 1263–1270

```
1265 Объявляет — const FVector3f S1SubS0 = VectorLogSafe(VectorDivMax(S1, S0, UE_SMALL_NUMBER));
1266 Объявляет — const FVector3f S2SubS1 = VectorLogSafe(VectorDivMax(S2, S1, UE_SMALL_NUMBER));
1267 Объявляет — const FVector3f V1 = (S1SubS0 + S2SubS1) / 2;
1268 Объявляет — const FVector3f V2 = S2SubS1;
1269 Вызывает HermiteScaleInterpolate(OutScale, OutScalarVelocity, S1, S2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208016"></a>

## UE::AnimDatabase::Math::ArrayInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1272 · function

```
void UE::AnimDatabase::Math::ArrayInterpolateCubicEnd(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,float> OutValueVelocities,const TLearningArrayView<1,const float> P0,const TLearningArrayView<1,const float> P1,const TLearningArrayView<1,const float> P2,const float Alpha,const float FrameTime)
```

AST · строки 1272–1289

```
1281 Объявляет — const int64 ValueNum = OutValues.Num();
1283 Цикл — for (int64 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1285   Объявляет — const float V1 = ((P1[ValueIdx] - P0[ValueIdx]) + (P2[ValueIdx] - P1[ValueIdx])) / 2;
1286   Объявляет — const float V2 = (P2[ValueIdx] - P1[ValueIdx]);
1287   Вызывает HermiteValueInterpolate(OutValues[ValueIdx], OutValueVelocities[ValueIdx], P1[ValueIdx], P2[ValueIdx], V1, V2, Alpha, FrameTime)
```

<a id="sym-208017"></a>

## UE::AnimDatabase::Math::ValueInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1291 · function

```
void UE::AnimDatabase::Math::ValueInterpolateCubicEnd(float & OutValue,const float P0,const float P1,const float P2,const float Alpha)
```

AST · строки 1291–1296

```
1293 Объявляет — const float V1 = ((P1 - P0) + (P2 - P1)) / 2;
1294 Объявляет — const float V2 = (P2 - P1);
1295 Вызывает HermiteValueInterpolate(OutValue, P1, P2, V1, V2, Alpha)
```

<a id="sym-208018"></a>

## UE::AnimDatabase::Math::AngleInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1298 · function

```
void UE::AnimDatabase::Math::AngleInterpolateCubicEnd(float & OutAngle,const float A0,const float A1,const float A2,const float Alpha)
```

AST · строки 1298–1305

```
1300 Объявляет — const float A1A0Diff = FMath::FindDeltaAngleRadians(A0, A1);
1301 Объявляет — const float A2A1Diff = FMath::FindDeltaAngleRadians(A1, A2);
1302 Объявляет — const float V1 = (A1A0Diff + A2A1Diff) / 2;
1303 Объявляет — const float V2 = A2A1Diff;
1304 Вызывает HermiteAngleInterpolate(OutAngle, A1, A2, V1, V2, Alpha)
```

<a id="sym-208019"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1307 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicEnd(FVector & OutLocation,const FVector P0,const FVector P1,const FVector P2,const float Alpha)
```

AST · строки 1307–1312

```
1309 Объявляет — const FVector3f V1 = (FVector3f)((P1 - P0) + (P2 - P1)) / 2;
1310 Объявляет — const FVector3f V2 = (FVector3f)(P2 - P1);
1311 Вызывает HermiteLocationInterpolate(OutLocation, P1, P2, V1, V2, Alpha)
```

<a id="sym-208020"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1314 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicEnd(FVector3f & OutLocation,const FVector3f P0,const FVector3f P1,const FVector3f P2,const float Alpha)
```

AST · строки 1314–1319

```
1316 Объявляет — const FVector3f V1 = ((P1 - P0) + (P2 - P1)) / 2;
1317 Объявляет — const FVector3f V2 = (P2 - P1);
1318 Вызывает HermiteLocationInterpolate(OutLocation, P1, P2, V1, V2, Alpha)
```

<a id="sym-208021"></a>

## UE::AnimDatabase::Math::RotationInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1321 · function

```
void UE::AnimDatabase::Math::RotationInterpolateCubicEnd(FQuat4f & OutRotation,const FQuat4f R0,const FQuat4f R1,const FQuat4f R2,const float Alpha)
```

AST · строки 1321–1328

```
1323 Объявляет — const FVector3f R1R0Diff = (R1 * R0.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1324 Объявляет — const FVector3f R2R1Diff = (R2 * R1.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1325 Объявляет — const FVector3f V1 = (R1R0Diff + R2R1Diff) / 2;
1326 Объявляет — const FVector3f V2 = R2R1Diff;
1327 Вызывает HermiteRotationInterpolate(OutRotation, R1, R2, V1, V2, Alpha)
```

<a id="sym-208022"></a>

## UE::AnimDatabase::Math::ScaleInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1330 · function

```
void UE::AnimDatabase::Math::ScaleInterpolateCubicEnd(FVector3f & OutScale,const FVector3f S0,const FVector3f S1,const FVector3f S2,const float Alpha)
```

AST · строки 1330–1337

```
1332 Объявляет — const FVector3f S1SubS0 = VectorLogSafe(VectorDivMax(S1, S0, UE_SMALL_NUMBER));
1333 Объявляет — const FVector3f S2SubS1 = VectorLogSafe(VectorDivMax(S2, S1, UE_SMALL_NUMBER));
1334 Объявляет — const FVector3f V1 = (S1SubS0 + S2SubS1) / 2;
1335 Объявляет — const FVector3f V2 = S2SubS1;
1336 Вызывает HermiteScaleInterpolate(OutScale, S1, S2, V1, V2, Alpha)
```

<a id="sym-208023"></a>

## UE::AnimDatabase::Math::DirectionInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1339 · function

```
void UE::AnimDatabase::Math::DirectionInterpolateCubicEnd(FVector3f & OutDirection,const FVector3f D0,const FVector3f D1,const FVector3f D2,const float Alpha)
```

AST · строки 1339–1343

```
1341 Вызывает LocationInterpolateCubicEnd(OutDirection, D0, D1, D2, Alpha)
1342 Записывает в OutDirection значение OutDirection.GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector)
```

<a id="sym-208024"></a>

## UE::AnimDatabase::Math::TransformInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1345 · function

```
void UE::AnimDatabase::Math::TransformInterpolateCubicEnd(FTransform3f & OutTransform,const FTransform3f T0,const FTransform3f T1,const FTransform3f T2,const float Alpha)
```

AST · строки 1345–1354

```
1347 Объявляет — FVector3f OutLocation;
1348 Объявляет — FQuat4f OutRotation;
1349 Объявляет — FVector3f OutScale;
1350 Вызывает LocationInterpolateCubicEnd(OutLocation, T0.GetLocation(), T1.GetLocation(), T2.GetLocation(), Alpha)
1351 Вызывает RotationInterpolateCubicEnd(OutRotation, T0.GetRotation(), T1.GetRotation(), T2.GetRotation(), Alpha)
1352 Вызывает ScaleInterpolateCubicEnd(OutScale, T0.GetScale3D(), T1.GetScale3D(), T2.GetScale3D(), Alpha)
1353 Записывает в OutTransform значение FTransform3f(OutRotation, OutLocation, OutScale)
```

<a id="sym-208025"></a>

## UE::AnimDatabase::Math::ArrayInterpolateCubicEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1356 · function

```
void UE::AnimDatabase::Math::ArrayInterpolateCubicEnd(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,const float> P0,const TLearningArrayView<1,const float> P1,const TLearningArrayView<1,const float> P2,const float Alpha)
```

AST · строки 1356–1371

```
1363 Объявляет — const int64 ValueNum = OutValues.Num();
1365 Цикл — for (int64 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1367   Объявляет — const float V1 = ((P1[ValueIdx] - P0[ValueIdx]) + (P2[ValueIdx] - P1[ValueIdx])) / 2;
1368   Объявляет — const float V2 = (P2[ValueIdx] - P1[ValueIdx]);
1369   Вызывает HermiteValueInterpolate(OutValues[ValueIdx], P1[ValueIdx], P2[ValueIdx], V1, V2, Alpha)
```

<a id="sym-208026"></a>

## UE::AnimDatabase::Math::ComputeMonotoneVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1375 · function

```
float UE::AnimDatabase::Math::ComputeMonotoneVelocity(const float D0,const float D1)
```

AST · строки 1375–1382

```
1377 Возвращает FMath::Sign(D0) != FMath::Sign(D1) ? 0.0f : FMath::Clamp( (D0 + D1) / 2.0f, FMath::Max(-3.0f * FMath::Abs(D0), -3.0f * FMath::Abs(D1)), FMath::Min(+3.0f * FMath::Abs(D0), +3.0f * FMath::Abs(D1)))
```

<a id="sym-208027"></a>

## UE::AnimDatabase::Math::ComputeMonotoneVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1384 · function

```
FVector3f UE::AnimDatabase::Math::ComputeMonotoneVelocity(const FVector3f D0,const FVector3f D1)
```

AST · строки 1384–1390

```
1386 Возвращает FVector3f( ComputeMonotoneVelocity(D0.X, D1.X), ComputeMonotoneVelocity(D0.Y, D1.Y), ComputeMonotoneVelocity(D0.Z, D1.Z))
```

<a id="sym-208028"></a>

## UE::AnimDatabase::Math::ValueInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1392 · function

```
void UE::AnimDatabase::Math::ValueInterpolateCubicMono(float & OutValue,float & OutValueVelocity,const float P0,const float P1,const float P2,const float P3,const float Alpha,const float FrameTime)
```

AST · строки 1392–1397

```
1394 Объявляет — const float V1 = ComputeMonotoneVelocity(P1 - P0, P2 - P1);
1395 Объявляет — const float V2 = ComputeMonotoneVelocity(P2 - P1, P3 - P2);
1396 Вызывает HermiteValueInterpolate(OutValue, OutValueVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208029"></a>

## UE::AnimDatabase::Math::AngleInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1399 · function

```
void UE::AnimDatabase::Math::AngleInterpolateCubicMono(float & OutAngle,float & OutAngularVelocity,const float A0,const float A1,const float A2,const float A3,const float Alpha,const float FrameTime)
```

AST · строки 1399–1407

```
1401 Объявляет — const float A1A0Diff = FMath::FindDeltaAngleRadians(A0, A1);
1402 Объявляет — const float A2A1Diff = FMath::FindDeltaAngleRadians(A1, A2);
1403 Объявляет — const float A3A2Diff = FMath::FindDeltaAngleRadians(A2, A3);
1404 Объявляет — const float V1 = ComputeMonotoneVelocity(A1A0Diff, A2A1Diff);
1405 Объявляет — const float V2 = ComputeMonotoneVelocity(A2A1Diff, A3A2Diff);
1406 Вызывает HermiteAngleInterpolate(OutAngle, OutAngularVelocity, A1, A2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208030"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1409 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMono(FVector & OutLocation,FVector3f & OutLinearVelocity,const FVector P0,const FVector P1,const FVector P2,const FVector P3,const float Alpha,const float FrameTime)
```

AST · строки 1409–1414

```
1411 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity((FVector3f)(P1 - P0), (FVector3f)(P2 - P1));
1412 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity((FVector3f)(P2 - P1), (FVector3f)(P3 - P2));
1413 Вызывает HermiteLocationInterpolate(OutLocation, OutLinearVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208031"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1416 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMono(FVector3f & OutLocation,FVector3f & OutLinearVelocity,const FVector3f P0,const FVector3f P1,const FVector3f P2,const FVector3f P3,const float Alpha,const float FrameTime)
```

AST · строки 1416–1421

```
1418 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(P1 - P0, P2 - P1);
1419 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(P2 - P1, P3 - P2);
1420 Вызывает HermiteLocationInterpolate(OutLocation, OutLinearVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208032"></a>

## UE::AnimDatabase::Math::RotationInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1423 · function

```
void UE::AnimDatabase::Math::RotationInterpolateCubicMono(FQuat4f & OutRotation,FVector3f & OutAngularVelocity,const FQuat4f R0,const FQuat4f R1,const FQuat4f R2,const FQuat4f R3,const float Alpha,const float FrameTime)
```

AST · строки 1423–1431

```
1425 Объявляет — const FVector3f R1R0Diff = (R1 * R0.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1426 Объявляет — const FVector3f R2R1Diff = (R2 * R1.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1427 Объявляет — const FVector3f R3R2Diff = (R3 * R2.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1428 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(R1R0Diff, R2R1Diff);
1429 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(R2R1Diff, R3R2Diff);
1430 Вызывает HermiteRotationInterpolate(OutRotation, OutAngularVelocity, R1, R2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208033"></a>

## UE::AnimDatabase::Math::ScaleInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1433 · function

```
void UE::AnimDatabase::Math::ScaleInterpolateCubicMono(FVector3f & OutScale,FVector3f & OutScalarVelocity,const FVector3f S0,const FVector3f S1,const FVector3f S2,const FVector3f S3,const float Alpha,const float FrameTime)
```

AST · строки 1433–1441

```
1435 Объявляет — const FVector3f S1SubS0 = VectorLogSafe(VectorDivMax(S1, S0, UE_SMALL_NUMBER));
1436 Объявляет — const FVector3f S2SubS1 = VectorLogSafe(VectorDivMax(S2, S1, UE_SMALL_NUMBER));
1437 Объявляет — const FVector3f S3SubS2 = VectorLogSafe(VectorDivMax(S3, S2, UE_SMALL_NUMBER));
1438 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(S1SubS0, S2SubS1);
1439 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(S2SubS1, S3SubS2);
1440 Вызывает HermiteScaleInterpolate(OutScale, OutScalarVelocity, S1, S2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208034"></a>

## UE::AnimDatabase::Math::ArrayInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1443 · function

```
void UE::AnimDatabase::Math::ArrayInterpolateCubicMono(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,float> OutValueVelocities,const TLearningArrayView<1,const float> P0,const TLearningArrayView<1,const float> P1,const TLearningArrayView<1,const float> P2,const TLearningArrayView<1,const float> P3,const float Alpha,const float FrameTime)
```

AST · строки 1443–1461

```
1453 Объявляет — const int64 ValueNum = OutValues.Num();
1455 Цикл — for (int64 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1457   Объявляет — const float V1 = ComputeMonotoneVelocity(P1[ValueIdx] - P0[ValueIdx], P2[ValueIdx] - P1[ValueIdx]);
1458   Объявляет — const float V2 = ComputeMonotoneVelocity(P2[ValueIdx] - P1[ValueIdx], P3[ValueIdx] - P2[ValueIdx]);
1459   Вызывает HermiteValueInterpolate(OutValues[ValueIdx], OutValueVelocities[ValueIdx], P1[ValueIdx], P2[ValueIdx], V1, V2, Alpha, FrameTime)
```

<a id="sym-208035"></a>

## UE::AnimDatabase::Math::ValueInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1463 · function

```
void UE::AnimDatabase::Math::ValueInterpolateCubicMono(float & OutValue,const float P0,const float P1,const float P2,const float P3,const float Alpha)
```

AST · строки 1463–1468

```
1465 Объявляет — const float V1 = ComputeMonotoneVelocity(P1 - P0, P2 - P1);
1466 Объявляет — const float V2 = ComputeMonotoneVelocity(P2 - P1, P3 - P2);
1467 Вызывает HermiteValueInterpolate(OutValue, P1, P2, V1, V2, Alpha)
```

<a id="sym-208036"></a>

## UE::AnimDatabase::Math::AngleInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1470 · function

```
void UE::AnimDatabase::Math::AngleInterpolateCubicMono(float & OutAngle,const float A0,const float A1,const float A2,const float A3,const float Alpha)
```

AST · строки 1470–1478

```
1472 Объявляет — const float A1A0Diff = FMath::FindDeltaAngleRadians(A0, A1);
1473 Объявляет — const float A2A1Diff = FMath::FindDeltaAngleRadians(A1, A2);
1474 Объявляет — const float A3A2Diff = FMath::FindDeltaAngleRadians(A2, A3);
1475 Объявляет — const float V1 = ComputeMonotoneVelocity(A1A0Diff, A2A1Diff);
1476 Объявляет — const float V2 = ComputeMonotoneVelocity(A2A1Diff, A3A2Diff);
1477 Вызывает HermiteAngleInterpolate(OutAngle, A1, A2, V1, V2, Alpha)
```

<a id="sym-208037"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1480 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMono(FVector & OutLocation,const FVector P0,const FVector P1,const FVector P2,const FVector P3,const float Alpha)
```

AST · строки 1480–1485

```
1482 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity((FVector3f)(P1 - P0), (FVector3f)(P2 - P1));
1483 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity((FVector3f)(P2 - P1), (FVector3f)(P3 - P2));
1484 Вызывает HermiteLocationInterpolate(OutLocation, P1, P2, V1, V2, Alpha)
```

<a id="sym-208038"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1487 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMono(FVector3f & OutLocation,const FVector3f P0,const FVector3f P1,const FVector3f P2,const FVector3f P3,const float Alpha)
```

AST · строки 1487–1492

```
1489 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(P1 - P0, P2 - P1);
1490 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(P2 - P1, P3 - P2);
1491 Вызывает HermiteLocationInterpolate(OutLocation, P1, P2, V1, V2, Alpha)
```

<a id="sym-208039"></a>

## UE::AnimDatabase::Math::RotationInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1494 · function

```
void UE::AnimDatabase::Math::RotationInterpolateCubicMono(FQuat4f & OutRotation,const FQuat4f R0,const FQuat4f R1,const FQuat4f R2,const FQuat4f R3,const float Alpha)
```

AST · строки 1494–1502

```
1496 Объявляет — const FVector3f R1R0Diff = (R1 * R0.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1497 Объявляет — const FVector3f R2R1Diff = (R2 * R1.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1498 Объявляет — const FVector3f R3R2Diff = (R3 * R2.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1499 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(R1R0Diff, R2R1Diff);
1500 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(R2R1Diff, R3R2Diff);
1501 Вызывает HermiteRotationInterpolate(OutRotation, R1, R2, V1, V2, Alpha)
```

<a id="sym-208040"></a>

## UE::AnimDatabase::Math::ScaleInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1504 · function

```
void UE::AnimDatabase::Math::ScaleInterpolateCubicMono(FVector3f & OutScale,const FVector3f S0,const FVector3f S1,const FVector3f S2,const FVector3f S3,const float Alpha)
```

AST · строки 1504–1512

```
1506 Объявляет — const FVector3f S1SubS0 = VectorLogSafe(VectorDivMax(S1, S0, UE_SMALL_NUMBER));
1507 Объявляет — const FVector3f S2SubS1 = VectorLogSafe(VectorDivMax(S2, S1, UE_SMALL_NUMBER));
1508 Объявляет — const FVector3f S3SubS2 = VectorLogSafe(VectorDivMax(S3, S2, UE_SMALL_NUMBER));
1509 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(S1SubS0, S2SubS1);
1510 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(S2SubS1, S3SubS2);
1511 Вызывает HermiteScaleInterpolate(OutScale, S1, S2, V1, V2, Alpha)
```

<a id="sym-208041"></a>

## UE::AnimDatabase::Math::DirectionInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1514 · function

```
void UE::AnimDatabase::Math::DirectionInterpolateCubicMono(FVector3f & OutDirection,const FVector3f D0,const FVector3f D1,const FVector3f D2,const FVector3f D3,const float Alpha)
```

AST · строки 1514–1518

```
1516 Вызывает LocationInterpolateCubicMono(OutDirection, D0, D1, D2, D3, Alpha)
1517 Записывает в OutDirection значение OutDirection.GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector)
```

<a id="sym-208042"></a>

## UE::AnimDatabase::Math::TransformInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1520 · function

```
void UE::AnimDatabase::Math::TransformInterpolateCubicMono(FTransform3f & OutTransform,const FTransform3f T0,const FTransform3f T1,const FTransform3f T2,const FTransform3f T3,const float Alpha)
```

AST · строки 1520–1529

```
1522 Объявляет — FVector3f OutLocation;
1523 Объявляет — FQuat4f OutRotation;
1524 Объявляет — FVector3f OutScale;
1525 Вызывает LocationInterpolateCubicMono(OutLocation, T0.GetLocation(), T1.GetLocation(), T2.GetLocation(), T3.GetLocation(), Alpha)
1526 Вызывает RotationInterpolateCubicMono(OutRotation, T0.GetRotation(), T1.GetRotation(), T2.GetRotation(), T3.GetRotation(), Alpha)
1527 Вызывает ScaleInterpolateCubicMono(OutScale, T0.GetScale3D(), T1.GetScale3D(), T2.GetScale3D(), T3.GetScale3D(), Alpha)
1528 Записывает в OutTransform значение FTransform3f(OutRotation, OutLocation, OutScale)
```

<a id="sym-208043"></a>

## UE::AnimDatabase::Math::ArrayInterpolateCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1531 · function

```
void UE::AnimDatabase::Math::ArrayInterpolateCubicMono(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,const float> P0,const TLearningArrayView<1,const float> P1,const TLearningArrayView<1,const float> P2,const TLearningArrayView<1,const float> P3,const float Alpha)
```

AST · строки 1531–1547

```
1539 Объявляет — const int64 ValueNum = OutValues.Num();
1541 Цикл — for (int64 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1543   Объявляет — const float V1 = ComputeMonotoneVelocity(P1[ValueIdx] - P0[ValueIdx], P2[ValueIdx] - P1[ValueIdx]);
1544   Объявляет — const float V2 = ComputeMonotoneVelocity(P2[ValueIdx] - P1[ValueIdx], P3[ValueIdx] - P2[ValueIdx]);
1545   Вызывает HermiteValueInterpolate(OutValues[ValueIdx], P1[ValueIdx], P2[ValueIdx], V1, V2, Alpha)
```

<a id="sym-208044"></a>

## UE::AnimDatabase::Math::ValueInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1549 · function

```
void UE::AnimDatabase::Math::ValueInterpolateCubicMonoStart(float & OutValue,float & OutValueVelocity,const float P1,const float P2,const float P3,const float Alpha,const float FrameTime)
```

AST · строки 1549–1554

```
1551 Объявляет — const float V1 = (P2 - P1);
1552 Объявляет — const float V2 = ComputeMonotoneVelocity(P2 - P1, P3 - P2);
1553 Вызывает HermiteValueInterpolate(OutValue, OutValueVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208045"></a>

## UE::AnimDatabase::Math::AngleInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1556 · function

```
void UE::AnimDatabase::Math::AngleInterpolateCubicMonoStart(float & OutAngle,float & OutAngularVelocity,const float A1,const float A2,const float A3,const float Alpha,const float FrameTime)
```

AST · строки 1556–1563

```
1558 Объявляет — const float A2A1Diff = FMath::FindDeltaAngleRadians(A1, A2);
1559 Объявляет — const float A3A2Diff = FMath::FindDeltaAngleRadians(A2, A3);
1560 Объявляет — const float V1 = A2A1Diff;
1561 Объявляет — const float V2 = ComputeMonotoneVelocity(A2A1Diff, A3A2Diff);
1562 Вызывает HermiteAngleInterpolate(OutAngle, OutAngularVelocity, A1, A2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208046"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1565 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMonoStart(FVector & OutLocation,FVector3f & OutLinearVelocity,const FVector P1,const FVector P2,const FVector P3,const float Alpha,const float FrameTime)
```

AST · строки 1565–1570

```
1567 Объявляет — const FVector3f V1 = (FVector3f)(P2 - P1);
1568 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity((FVector3f)(P2 - P1), (FVector3f)(P3 - P2));
1569 Вызывает HermiteLocationInterpolate(OutLocation, OutLinearVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208047"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1572 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMonoStart(FVector3f & OutLocation,FVector3f & OutLinearVelocity,const FVector3f P1,const FVector3f P2,const FVector3f P3,const float Alpha,const float FrameTime)
```

AST · строки 1572–1577

```
1574 Объявляет — const FVector3f V1 = (P2 - P1);
1575 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(P2 - P1, P3 - P2);
1576 Вызывает HermiteLocationInterpolate(OutLocation, OutLinearVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208048"></a>

## UE::AnimDatabase::Math::RotationInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1579 · function

```
void UE::AnimDatabase::Math::RotationInterpolateCubicMonoStart(FQuat4f & OutRotation,FVector3f & OutAngularVelocity,const FQuat4f R1,const FQuat4f R2,const FQuat4f R3,const float Alpha,const float FrameTime)
```

AST · строки 1579–1586

```
1581 Объявляет — const FVector3f R2R1Diff = (R2 * R1.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1582 Объявляет — const FVector3f R3R2Diff = (R3 * R2.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1583 Объявляет — const FVector3f V1 = R2R1Diff;
1584 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(R2R1Diff, R3R2Diff);
1585 Вызывает HermiteRotationInterpolate(OutRotation, OutAngularVelocity, R1, R2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208049"></a>

## UE::AnimDatabase::Math::ScaleInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1588 · function

```
void UE::AnimDatabase::Math::ScaleInterpolateCubicMonoStart(FVector3f & OutScale,FVector3f & OutScalarVelocity,const FVector3f S1,const FVector3f S2,const FVector3f S3,const float Alpha,const float FrameTime)
```

AST · строки 1588–1595

```
1590 Объявляет — const FVector3f S2SubS1 = VectorLogSafe(VectorDivMax(S2, S1, UE_SMALL_NUMBER));
1591 Объявляет — const FVector3f S3SubS2 = VectorLogSafe(VectorDivMax(S3, S2, UE_SMALL_NUMBER));
1592 Объявляет — const FVector3f V1 = S2SubS1;
1593 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(S2SubS1, S3SubS2);
1594 Вызывает HermiteScaleInterpolate(OutScale, OutScalarVelocity, S1, S2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208050"></a>

## UE::AnimDatabase::Math::ArrayInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1597 · function

```
void UE::AnimDatabase::Math::ArrayInterpolateCubicMonoStart(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,float> OutValueVelocities,const TLearningArrayView<1,const float> P1,const TLearningArrayView<1,const float> P2,const TLearningArrayView<1,const float> P3,const float Alpha,const float FrameTime)
```

AST · строки 1597–1614

```
1606 Объявляет — const int64 ValueNum = OutValues.Num();
1608 Цикл — for (int64 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1610   Объявляет — const float V1 = (P2[ValueIdx] - P1[ValueIdx]);
1611   Объявляет — const float V2 = ComputeMonotoneVelocity(P2[ValueIdx] - P1[ValueIdx], P3[ValueIdx] - P2[ValueIdx]);
1612   Вызывает HermiteValueInterpolate(OutValues[ValueIdx], OutValueVelocities[ValueIdx], P1[ValueIdx], P2[ValueIdx], V1, V2, Alpha, FrameTime)
```

<a id="sym-208051"></a>

## UE::AnimDatabase::Math::ValueInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1616 · function

```
void UE::AnimDatabase::Math::ValueInterpolateCubicMonoStart(float & OutValue,const float P1,const float P2,const float P3,const float Alpha)
```

AST · строки 1616–1621

```
1618 Объявляет — const float V1 = (P2 - P1);
1619 Объявляет — const float V2 = ComputeMonotoneVelocity(P2 - P1, P3 - P2);
1620 Вызывает HermiteValueInterpolate(OutValue, P1, P2, V1, V2, Alpha)
```

<a id="sym-208052"></a>

## UE::AnimDatabase::Math::AngleInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1623 · function

```
void UE::AnimDatabase::Math::AngleInterpolateCubicMonoStart(float & OutAngle,const float A1,const float A2,const float A3,const float Alpha)
```

AST · строки 1623–1630

```
1625 Объявляет — const float A2A1Diff = FMath::FindDeltaAngleRadians(A1, A2);
1626 Объявляет — const float A3A2Diff = FMath::FindDeltaAngleRadians(A2, A3);
1627 Объявляет — const float V1 = A2A1Diff;
1628 Объявляет — const float V2 = ComputeMonotoneVelocity(A2A1Diff, A3A2Diff);
1629 Вызывает HermiteAngleInterpolate(OutAngle, A1, A2, V1, V2, Alpha)
```

<a id="sym-208053"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1632 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMonoStart(FVector & OutLocation,const FVector P1,const FVector P2,const FVector P3,const float Alpha)
```

AST · строки 1632–1637

```
1634 Объявляет — const FVector3f V1 = (FVector3f)(P2 - P1);
1635 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity((FVector3f)(P2 - P1), (FVector3f)(P3 - P2));
1636 Вызывает HermiteLocationInterpolate(OutLocation, P1, P2, V1, V2, Alpha)
```

<a id="sym-208054"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1639 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMonoStart(FVector3f & OutLocation,const FVector3f P1,const FVector3f P2,const FVector3f P3,const float Alpha)
```

AST · строки 1639–1644

```
1641 Объявляет — const FVector3f V1 = (P2 - P1);
1642 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(P2 - P1, P3 - P2);
1643 Вызывает HermiteLocationInterpolate(OutLocation, P1, P2, V1, V2, Alpha)
```

<a id="sym-208055"></a>

## UE::AnimDatabase::Math::RotationInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1646 · function

```
void UE::AnimDatabase::Math::RotationInterpolateCubicMonoStart(FQuat4f & OutRotation,const FQuat4f R1,const FQuat4f R2,const FQuat4f R3,const float Alpha)
```

AST · строки 1646–1653

```
1648 Объявляет — const FVector3f R2R1Diff = (R2 * R1.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1649 Объявляет — const FVector3f R3R2Diff = (R3 * R2.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1650 Объявляет — const FVector3f V1 = R2R1Diff;
1651 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(R2R1Diff, R3R2Diff);
1652 Вызывает HermiteRotationInterpolate(OutRotation, R1, R2, V1, V2, Alpha)
```

<a id="sym-208056"></a>

## UE::AnimDatabase::Math::ScaleInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1655 · function

```
void UE::AnimDatabase::Math::ScaleInterpolateCubicMonoStart(FVector3f & OutScale,const FVector3f S1,const FVector3f S2,const FVector3f S3,const float Alpha)
```

AST · строки 1655–1662

```
1657 Объявляет — const FVector3f S2SubS1 = VectorLogSafe(VectorDivMax(S2, S1, UE_SMALL_NUMBER));
1658 Объявляет — const FVector3f S3SubS2 = VectorLogSafe(VectorDivMax(S3, S2, UE_SMALL_NUMBER));
1659 Объявляет — const FVector3f V1 = S2SubS1;
1660 Объявляет — const FVector3f V2 = ComputeMonotoneVelocity(S2SubS1, S3SubS2);
1661 Вызывает HermiteScaleInterpolate(OutScale, S1, S2, V1, V2, Alpha)
```

<a id="sym-208057"></a>

## UE::AnimDatabase::Math::DirectionInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1664 · function

```
void UE::AnimDatabase::Math::DirectionInterpolateCubicMonoStart(FVector3f & OutDirection,const FVector3f D1,const FVector3f D2,const FVector3f D3,const float Alpha)
```

AST · строки 1664–1668

```
1666 Вызывает LocationInterpolateCubicMonoStart(OutDirection, D1, D2, D3, Alpha)
1667 Записывает в OutDirection значение OutDirection.GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector)
```

<a id="sym-208058"></a>

## UE::AnimDatabase::Math::TransformInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1670 · function

```
void UE::AnimDatabase::Math::TransformInterpolateCubicMonoStart(FTransform3f & OutTransform,const FTransform3f T1,const FTransform3f T2,const FTransform3f T3,const float Alpha)
```

AST · строки 1670–1679

```
1672 Объявляет — FVector3f OutLocation;
1673 Объявляет — FQuat4f OutRotation;
1674 Объявляет — FVector3f OutScale;
1675 Вызывает LocationInterpolateCubicMonoStart(OutLocation, T1.GetLocation(), T2.GetLocation(), T3.GetLocation(), Alpha)
1676 Вызывает RotationInterpolateCubicMonoStart(OutRotation, T1.GetRotation(), T2.GetRotation(), T3.GetRotation(), Alpha)
1677 Вызывает ScaleInterpolateCubicMonoStart(OutScale, T1.GetScale3D(), T2.GetScale3D(), T3.GetScale3D(), Alpha)
1678 Записывает в OutTransform значение FTransform3f(OutRotation, OutLocation, OutScale)
```

<a id="sym-208059"></a>

## UE::AnimDatabase::Math::ArrayInterpolateCubicMonoStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1681 · function

```
void UE::AnimDatabase::Math::ArrayInterpolateCubicMonoStart(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,const float> P1,const TLearningArrayView<1,const float> P2,const TLearningArrayView<1,const float> P3,const float Alpha)
```

AST · строки 1681–1696

```
1688 Объявляет — const int64 ValueNum = OutValues.Num();
1690 Цикл — for (int64 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1692   Объявляет — const float V1 = (P2[ValueIdx] - P1[ValueIdx]);
1693   Объявляет — const float V2 = ComputeMonotoneVelocity(P2[ValueIdx] - P1[ValueIdx], P3[ValueIdx] - P2[ValueIdx]);
1694   Вызывает HermiteValueInterpolate(OutValues[ValueIdx], P1[ValueIdx], P2[ValueIdx], V1, V2, Alpha)
```

<a id="sym-208060"></a>

## UE::AnimDatabase::Math::ValueInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1698 · function

```
void UE::AnimDatabase::Math::ValueInterpolateCubicMonoEnd(float & OutValue,float & OutValueVelocity,const float P0,const float P1,const float P2,const float Alpha,const float FrameTime)
```

AST · строки 1698–1703

```
1700 Объявляет — const float V1 = ComputeMonotoneVelocity(P1 - P0, P2 - P1);
1701 Объявляет — const float V2 = (P2 - P1);
1702 Вызывает HermiteValueInterpolate(OutValue, OutValueVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208061"></a>

## UE::AnimDatabase::Math::AngleInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1705 · function

```
void UE::AnimDatabase::Math::AngleInterpolateCubicMonoEnd(float & OutAngle,float & OutAngularVelocity,const float A0,const float A1,const float A2,const float Alpha,const float FrameTime)
```

AST · строки 1705–1712

```
1707 Объявляет — const float A1A0Diff = FMath::FindDeltaAngleRadians(A0, A1);
1708 Объявляет — const float A2A1Diff = FMath::FindDeltaAngleRadians(A1, A2);
1709 Объявляет — const float V1 = ComputeMonotoneVelocity(A1A0Diff, A2A1Diff);
1710 Объявляет — const float V2 = A2A1Diff;
1711 Вызывает HermiteAngleInterpolate(OutAngle, OutAngularVelocity, A1, A2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208062"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1714 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMonoEnd(FVector & OutLocation,FVector3f & OutLinearVelocity,const FVector P0,const FVector P1,const FVector P2,const float Alpha,const float FrameTime)
```

AST · строки 1714–1719

```
1716 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity((FVector3f)(P1 - P0), (FVector3f)(P2 - P1));
1717 Объявляет — const FVector3f V2 = (FVector3f)(P2 - P1);
1718 Вызывает HermiteLocationInterpolate(OutLocation, OutLinearVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208063"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1721 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMonoEnd(FVector3f & OutLocation,FVector3f & OutLinearVelocity,const FVector3f P0,const FVector3f P1,const FVector3f P2,const float Alpha,const float FrameTime)
```

AST · строки 1721–1726

```
1723 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(P1 - P0, P2 - P1);
1724 Объявляет — const FVector3f V2 = (P2 - P1);
1725 Вызывает HermiteLocationInterpolate(OutLocation, OutLinearVelocity, P1, P2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208064"></a>

## UE::AnimDatabase::Math::RotationInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1728 · function

```
void UE::AnimDatabase::Math::RotationInterpolateCubicMonoEnd(FQuat4f & OutRotation,FVector3f & OutAngularVelocity,const FQuat4f R0,const FQuat4f R1,const FQuat4f R2,const float Alpha,const float FrameTime)
```

AST · строки 1728–1735

```
1730 Объявляет — const FVector3f R1R0Diff = (R1 * R0.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1731 Объявляет — const FVector3f R2R1Diff = (R2 * R1.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1732 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(R1R0Diff, R2R1Diff);
1733 Объявляет — const FVector3f V2 = R2R1Diff;
1734 Вызывает HermiteRotationInterpolate(OutRotation, OutAngularVelocity, R1, R2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208065"></a>

## UE::AnimDatabase::Math::ScaleInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1737 · function

```
void UE::AnimDatabase::Math::ScaleInterpolateCubicMonoEnd(FVector3f & OutScale,FVector3f & OutScalarVelocity,const FVector3f S0,const FVector3f S1,const FVector3f S2,const float Alpha,const float FrameTime)
```

AST · строки 1737–1744

```
1739 Объявляет — const FVector3f S1SubS0 = VectorLogSafe(VectorDivMax(S1, S0, UE_SMALL_NUMBER));
1740 Объявляет — const FVector3f S2SubS1 = VectorLogSafe(VectorDivMax(S2, S1, UE_SMALL_NUMBER));
1741 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(S1SubS0, S2SubS1);
1742 Объявляет — const FVector3f V2 = S2SubS1;
1743 Вызывает HermiteScaleInterpolate(OutScale, OutScalarVelocity, S1, S2, V1, V2, Alpha, FrameTime)
```

<a id="sym-208066"></a>

## UE::AnimDatabase::Math::ArrayInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1746 · function

```
void UE::AnimDatabase::Math::ArrayInterpolateCubicMonoEnd(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,float> OutValueVelocities,const TLearningArrayView<1,const float> P0,const TLearningArrayView<1,const float> P1,const TLearningArrayView<1,const float> P2,const float Alpha,const float FrameTime)
```

AST · строки 1746–1763

```
1755 Объявляет — const int64 ValueNum = OutValues.Num();
1757 Цикл — for (int64 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1759   Объявляет — const float V1 = ComputeMonotoneVelocity(P1[ValueIdx] - P0[ValueIdx], P2[ValueIdx] - P1[ValueIdx]);
1760   Объявляет — const float V2 = (P2[ValueIdx] - P1[ValueIdx]);
1761   Вызывает HermiteValueInterpolate(OutValues[ValueIdx], OutValueVelocities[ValueIdx], P1[ValueIdx], P2[ValueIdx], V1, V2, Alpha, FrameTime)
```

<a id="sym-208067"></a>

## UE::AnimDatabase::Math::ValueInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1765 · function

```
void UE::AnimDatabase::Math::ValueInterpolateCubicMonoEnd(float & OutValue,const float P0,const float P1,const float P2,const float Alpha)
```

AST · строки 1765–1770

```
1767 Объявляет — const float V1 = ComputeMonotoneVelocity(P1 - P0, P2 - P1);
1768 Объявляет — const float V2 = (P2 - P1);
1769 Вызывает HermiteValueInterpolate(OutValue, P1, P2, V1, V2, Alpha)
```

<a id="sym-208068"></a>

## UE::AnimDatabase::Math::AngleInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1772 · function

```
void UE::AnimDatabase::Math::AngleInterpolateCubicMonoEnd(float & OutAngle,const float A0,const float A1,const float A2,const float Alpha)
```

AST · строки 1772–1779

```
1774 Объявляет — const float A1A0Diff = FMath::FindDeltaAngleRadians(A0, A1);
1775 Объявляет — const float A2A1Diff = FMath::FindDeltaAngleRadians(A1, A2);
1776 Объявляет — const float V1 = ComputeMonotoneVelocity(A1A0Diff, A2A1Diff);
1777 Объявляет — const float V2 = A2A1Diff;
1778 Вызывает HermiteAngleInterpolate(OutAngle, A1, A2, V1, V2, Alpha)
```

<a id="sym-208069"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1781 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMonoEnd(FVector & OutLocation,const FVector P0,const FVector P1,const FVector P2,const float Alpha)
```

AST · строки 1781–1786

```
1783 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity((FVector3f)(P1 - P0), (FVector3f)(P2 - P1));
1784 Объявляет — const FVector3f V2 = (FVector3f)(P2 - P1);
1785 Вызывает HermiteLocationInterpolate(OutLocation, P1, P2, V1, V2, Alpha)
```

<a id="sym-208070"></a>

## UE::AnimDatabase::Math::LocationInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1788 · function

```
void UE::AnimDatabase::Math::LocationInterpolateCubicMonoEnd(FVector3f & OutLocation,const FVector3f P0,const FVector3f P1,const FVector3f P2,const float Alpha)
```

AST · строки 1788–1793

```
1790 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(P1 - P0, P2 - P1);
1791 Объявляет — const FVector3f V2 = (P2 - P1);
1792 Вызывает HermiteLocationInterpolate(OutLocation, P1, P2, V1, V2, Alpha)
```

<a id="sym-208071"></a>

## UE::AnimDatabase::Math::RotationInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1795 · function

```
void UE::AnimDatabase::Math::RotationInterpolateCubicMonoEnd(FQuat4f & OutRotation,const FQuat4f R0,const FQuat4f R1,const FQuat4f R2,const float Alpha)
```

AST · строки 1795–1802

```
1797 Объявляет — const FVector3f R1R0Diff = (R1 * R0.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1798 Объявляет — const FVector3f R2R1Diff = (R2 * R1.Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
1799 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(R1R0Diff, R2R1Diff);
1800 Объявляет — const FVector3f V2 = R2R1Diff;
1801 Вызывает HermiteRotationInterpolate(OutRotation, R1, R2, V1, V2, Alpha)
```

<a id="sym-208072"></a>

## UE::AnimDatabase::Math::ScaleInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1804 · function

```
void UE::AnimDatabase::Math::ScaleInterpolateCubicMonoEnd(FVector3f & OutScale,const FVector3f S0,const FVector3f S1,const FVector3f S2,const float Alpha)
```

AST · строки 1804–1811

```
1806 Объявляет — const FVector3f S1SubS0 = VectorLogSafe(VectorDivMax(S1, S0, UE_SMALL_NUMBER));
1807 Объявляет — const FVector3f S2SubS1 = VectorLogSafe(VectorDivMax(S2, S1, UE_SMALL_NUMBER));
1808 Объявляет — const FVector3f V1 = ComputeMonotoneVelocity(S1SubS0, S2SubS1);
1809 Объявляет — const FVector3f V2 = S2SubS1;
1810 Вызывает HermiteScaleInterpolate(OutScale, S1, S2, V1, V2, Alpha)
```

<a id="sym-208073"></a>

## UE::AnimDatabase::Math::DirectionInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1813 · function

```
void UE::AnimDatabase::Math::DirectionInterpolateCubicMonoEnd(FVector3f & OutDirection,const FVector3f D0,const FVector3f D1,const FVector3f D2,const float Alpha)
```

AST · строки 1813–1817

```
1815 Вызывает LocationInterpolateCubicMonoEnd(OutDirection, D0, D1, D2, Alpha)
1816 Записывает в OutDirection значение OutDirection.GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector)
```

<a id="sym-208074"></a>

## UE::AnimDatabase::Math::TransformInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1819 · function

```
void UE::AnimDatabase::Math::TransformInterpolateCubicMonoEnd(FTransform3f & OutTransform,const FTransform3f T0,const FTransform3f T1,const FTransform3f T2,const float Alpha)
```

AST · строки 1819–1828

```
1821 Объявляет — FVector3f OutLocation;
1822 Объявляет — FQuat4f OutRotation;
1823 Объявляет — FVector3f OutScale;
1824 Вызывает LocationInterpolateCubicMonoEnd(OutLocation, T0.GetLocation(), T1.GetLocation(), T2.GetLocation(), Alpha)
1825 Вызывает RotationInterpolateCubicMonoEnd(OutRotation, T0.GetRotation(), T1.GetRotation(), T2.GetRotation(), Alpha)
1826 Вызывает ScaleInterpolateCubicMonoEnd(OutScale, T0.GetScale3D(), T1.GetScale3D(), T2.GetScale3D(), Alpha)
1827 Записывает в OutTransform значение FTransform3f(OutRotation, OutLocation, OutScale)
```

<a id="sym-208075"></a>

## UE::AnimDatabase::Math::ArrayInterpolateCubicMonoEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1830 · function

```
void UE::AnimDatabase::Math::ArrayInterpolateCubicMonoEnd(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,const float> P0,const TLearningArrayView<1,const float> P1,const TLearningArrayView<1,const float> P2,const float Alpha)
```

AST · строки 1830–1845

```
1837 Объявляет — const int64 ValueNum = OutValues.Num();
1839 Цикл — for (int64 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
1841   Объявляет — const float V1 = ComputeMonotoneVelocity(P1[ValueIdx] - P0[ValueIdx], P2[ValueIdx] - P1[ValueIdx]);
1842   Объявляет — const float V2 = (P2[ValueIdx] - P1[ValueIdx]);
1843   Вызывает HermiteValueInterpolate(OutValues[ValueIdx], P1[ValueIdx], P2[ValueIdx], V1, V2, Alpha)
```

<a id="sym-208076"></a>

## UE::AnimDatabase::Math::ComputeNearestSampleFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1849 · function

```
int64 UE::AnimDatabase::Math::ComputeNearestSampleFrame(const float FrameTime,const int64 FrameNum)
```

AST · строки 1849–1855

```
1853 Объявляет — const float ClampedFrameTime = FMath::Clamp(FrameTime, 0.0f, FMath::Max(FrameNum - 1, 0));
1854 Возвращает FMath::Clamp(FMath::RoundToInt(ClampedFrameTime), 0, FMath::Max(FrameNum - 1, 0))
```

<a id="sym-208077"></a>

## UE::AnimDatabase::Math::ComputeLinearSampleFramesAndAlpha

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1857 · function

```
void UE::AnimDatabase::Math::ComputeLinearSampleFramesAndAlpha(int64 & OutSampleFrame0,int64 & OutSampleFrame1,float & OutSampleAlpha,const float FrameTime,const int64 FrameNum)
```

AST · строки 1857–1869

```
1864 Объявляет — const float ClampedFrameTime = FMath::Clamp(FrameTime, 0.0f, FMath::Max(FrameNum - 1, 0));
1865 Объявляет — const int64 SampleFrame = FMath::Clamp(FMath::FloorToInt(ClampedFrameTime), 0, FMath::Max(FrameNum - 1, 0));
1866 Записывает в OutSampleFrame0 значение FMath::Clamp(SampleFrame + 0, 0, FMath::Max(FrameNum - 1, 0))
1867 Записывает в OutSampleFrame1 значение FMath::Clamp(SampleFrame + 1, 0, FMath::Max(FrameNum - 1, 0))
1868 Записывает в OutSampleAlpha значение ClampedFrameTime - (float)SampleFrame
```

<a id="sym-208078"></a>

## UE::AnimDatabase::Math::ComputeCubicSampleFramesAndAlpha

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1871 · function

```
void UE::AnimDatabase::Math::ComputeCubicSampleFramesAndAlpha(int64 & OutSampleFrame0,int64 & OutSampleFrame1,int64 & OutSampleFrame2,int64 & OutSampleFrame3,float & OutSampleAlpha,const float FrameTime,const int64 FrameNum)
```

AST · строки 1871–1887

```
1880 Объявляет — const float ClampedFrameTime = FMath::Clamp(FrameTime, 0.0f, FMath::Max(FrameNum - 1, 0));
1881 Объявляет — const int64 SampleFrame = FMath::Clamp(FMath::FloorToInt(ClampedFrameTime), 0, FMath::Max(FrameNum - 2, 0));
1882 Записывает в OutSampleFrame0 значение FMath::Clamp(SampleFrame - 1, 0, FMath::Max(FrameNum - 1, 0))
1883 Записывает в OutSampleFrame1 значение FMath::Clamp(SampleFrame + 0, 0, FMath::Max(FrameNum - 1, 0))
1884 Записывает в OutSampleFrame2 значение FMath::Clamp(SampleFrame + 1, 0, FMath::Max(FrameNum - 1, 0))
1885 Записывает в OutSampleFrame3 значение FMath::Clamp(SampleFrame + 2, 0, FMath::Max(FrameNum - 1, 0))
1886 Записывает в OutSampleAlpha значение ClampedFrameTime - (float)SampleFrame
```

<a id="sym-208079"></a>

## UE::AnimDatabase::Math::ComputeNearestSampleFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1889 · function

```
int64 UE::AnimDatabase::Math::ComputeNearestSampleFrame(const int64 FrameTime,const int64 FrameNum)
```

AST · строки 1889–1894

```
1893 Возвращает FMath::Clamp(FrameTime, 0, FMath::Max(FrameNum - 1, 0))
```

<a id="sym-208080"></a>

## UE::AnimDatabase::Math::ComputeLinearSampleFramesAndAlpha

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1896 · function

```
void UE::AnimDatabase::Math::ComputeLinearSampleFramesAndAlpha(int64 & OutSampleFrame0,int64 & OutSampleFrame1,float & OutSampleAlpha,const int64 FrameTime,const int64 FrameNum)
```

AST · строки 1896–1908

```
1903 Объявляет — const int64 ClampedFrameTime = FMath::Clamp(FrameTime, 0, FMath::Max(FrameNum - 1, 0));
1904 Объявляет — const int64 SampleFrame = FMath::Clamp(ClampedFrameTime, 0, FMath::Max(FrameNum - 1, 0));
1905 Записывает в OutSampleFrame0 значение FMath::Clamp(SampleFrame + 0, 0, FMath::Max(FrameNum - 1, 0))
1906 Записывает в OutSampleFrame1 значение FMath::Clamp(SampleFrame + 1, 0, FMath::Max(FrameNum - 1, 0))
1907 Записывает в OutSampleAlpha значение ClampedFrameTime - SampleFrame
```

<a id="sym-208081"></a>

## UE::AnimDatabase::Math::ComputeCubicSampleFramesAndAlpha

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1910 · function

```
void UE::AnimDatabase::Math::ComputeCubicSampleFramesAndAlpha(int64 & OutSampleFrame0,int64 & OutSampleFrame1,int64 & OutSampleFrame2,int64 & OutSampleFrame3,float & OutSampleAlpha,const int64 FrameTime,const int64 FrameNum)
```

AST · строки 1910–1926

```
1919 Объявляет — const int64 ClampedFrameTime = FMath::Clamp(FrameTime, 0, FMath::Max(FrameNum - 1, 0));
1920 Объявляет — const int64 SampleFrame = FMath::Clamp(ClampedFrameTime, 0, FMath::Max(FrameNum - 2, 0));
1921 Записывает в OutSampleFrame0 значение FMath::Clamp(SampleFrame - 1, 0, FMath::Max(FrameNum - 1, 0))
1922 Записывает в OutSampleFrame1 значение FMath::Clamp(SampleFrame + 0, 0, FMath::Max(FrameNum - 1, 0))
1923 Записывает в OutSampleFrame2 значение FMath::Clamp(SampleFrame + 1, 0, FMath::Max(FrameNum - 1, 0))
1924 Записывает в OutSampleFrame3 значение FMath::Clamp(SampleFrame + 2, 0, FMath::Max(FrameNum - 1, 0))
1925 Записывает в OutSampleAlpha значение ClampedFrameTime - SampleFrame
```

<a id="sym-208082"></a>

## UE::AnimDatabase::Math::ValueSampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1930 · function

```
void UE::AnimDatabase::Math::ValueSampleNearest(float & OutValue,const TLearningArrayView<1,const float> InValues,const int32 SampleFrame)
```

AST · строки 1930–1936

```
1935 Записывает в OutValue значение InValues[SampleFrame]
```

<a id="sym-208083"></a>

## UE::AnimDatabase::Math::AngleSampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1938 · function

```
void UE::AnimDatabase::Math::AngleSampleNearest(float & OutAngle,const TLearningArrayView<1,const float> InAngles,const int32 SampleFrame)
```

AST · строки 1938–1944

```
1943 Записывает в OutAngle значение InAngles[SampleFrame]
```

<a id="sym-208084"></a>

## UE::AnimDatabase::Math::LocationSampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1946 · function

```
void UE::AnimDatabase::Math::LocationSampleNearest(FVector & OutLocation,const TLearningArrayView<1,const FVector> InLocations,const int32 SampleFrame)
```

AST · строки 1946–1952

```
1951 Записывает в OutLocation значение InLocations[SampleFrame]
```

<a id="sym-208085"></a>

## UE::AnimDatabase::Math::LocationSampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1954 · function

```
void UE::AnimDatabase::Math::LocationSampleNearest(FVector & OutLocation,FVector3f & OutLinearVelocity,const TLearningArrayView<1,const FVector> InLocations,const int32 SampleFrame)
```

AST · строки 1954–1962

```
1960 Записывает в OutLocation значение InLocations[SampleFrame]
1961 Записывает в OutLinearVelocity значение FVector3f::ZeroVector
```

<a id="sym-208086"></a>

## UE::AnimDatabase::Math::RotationSampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1964 · function

```
void UE::AnimDatabase::Math::RotationSampleNearest(FQuat4f & OutRotation,const TLearningArrayView<1,const FQuat4f> InRotations,const int32 SampleFrame)
```

AST · строки 1964–1970

```
1969 Записывает в OutRotation значение InRotations[SampleFrame]
```

<a id="sym-208087"></a>

## UE::AnimDatabase::Math::RotationSampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1972 · function

```
void UE::AnimDatabase::Math::RotationSampleNearest(FQuat4f & OutRotation,FVector3f & OutAngularVelocity,const TLearningArrayView<1,const FQuat4f> InRotations,const int32 SampleFrame)
```

AST · строки 1972–1980

```
1978 Записывает в OutRotation значение InRotations[SampleFrame]
1979 Записывает в OutAngularVelocity значение FVector3f::ZeroVector
```

<a id="sym-208088"></a>

## UE::AnimDatabase::Math::TransformSampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1982 · function

```
void UE::AnimDatabase::Math::TransformSampleNearest(FVector & OutLocation,FQuat4f & OutRotation,FVector3f & OutScale,const TLearningArrayView<1,const FVector> InLocations,const TLearningArrayView<1,const FQuat4f> InRotations,const TLearningArrayView<1,const FVector3f> InScales,const int32 SampleFrame)
```

AST · строки 1982–1994

```
1991 Записывает в OutLocation значение InLocations[SampleFrame]
1992 Записывает в OutRotation значение InRotations[SampleFrame]
1993 Записывает в OutScale значение InScales[SampleFrame]
```

<a id="sym-208089"></a>

## UE::AnimDatabase::Math::TransformSampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 1996 · function

```
void UE::AnimDatabase::Math::TransformSampleNearest(FVector & OutLocation,FQuat4f & OutRotation,FVector3f & OutScale,FVector3f & OutLinearVelocity,FVector3f & OutAngularVelocity,FVector3f & OutScalarVelocity,const TLearningArrayView<1,const FVector> InLocations,const TLearningArrayView<1,const FQuat4f> InRotations,const TLearningArrayView<1,const FVector3f> InScales,const int32 SampleFrame)
```

AST · строки 1996–2014

```
2008 Записывает в OutLocation значение InLocations[SampleFrame]
2009 Записывает в OutRotation значение InRotations[SampleFrame]
2010 Записывает в OutScale значение InScales[SampleFrame]
2011 Записывает в OutLinearVelocity значение FVector3f::ZeroVector
2012 Записывает в OutAngularVelocity значение FVector3f::ZeroVector
2013 Записывает в OutScalarVelocity значение FVector3f::ZeroVector
```

<a id="sym-208090"></a>

## UE::AnimDatabase::Math::TransformSampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2016 · function

```
void UE::AnimDatabase::Math::TransformSampleNearest(const TLearningArrayView<1,FVector3f> OutLocations,const TLearningArrayView<1,FQuat4f> OutRotations,const TLearningArrayView<1,FVector3f> OutScales,const TLearningArrayView<1,FVector3f> OutLinearVelocities,const TLearningArrayView<1,FVector3f> OutAngularVelocities,const TLearningArrayView<1,FVector3f> OutScalarVelocities,const TLearningArrayView<2,const FVector3f> InLocations,const TLearningArrayView<2,const FQuat4f> InRotations,const TLearningArrayView<2,const FVector3f> InScales,const int32 SampleFrame)
```

AST · строки 2016–2034

```
2028 Вызывает Learning::Array::Copy(OutLocations, InLocations[SampleFrame])
2029 Вызывает Learning::Array::Copy(OutRotations, InRotations[SampleFrame])
2030 Вызывает Learning::Array::Copy(OutScales, InScales[SampleFrame])
2031 Вызывает Learning::Array::Zero(OutLinearVelocities)
2032 Вызывает Learning::Array::Zero(OutAngularVelocities)
2033 Вызывает Learning::Array::Zero(OutScalarVelocities)
```

<a id="sym-208091"></a>

## UE::AnimDatabase::Math::ArraySampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2036 · function

```
void UE::AnimDatabase::Math::ArraySampleNearest(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<2,const float> InValues,const int32 SampleFrame)
```

Передаёт управление Learning::Array::Copy с аргументами OutValues, InValues[SampleFrame]. Сам вызов записан как отдельная инструкция.

AST · строки 2036–2042

```
2041 Вызывает Learning::Array::Copy(OutValues, InValues[SampleFrame])
```

<a id="sym-208092"></a>

## UE::AnimDatabase::Math::ArraySampleNearest

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2044 · function

```
void UE::AnimDatabase::Math::ArraySampleNearest(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,float> OutVelocities,const TLearningArrayView<2,const float> InValues,const int32 SampleFrame)
```

AST · строки 2044–2052

```
2050 Вызывает Learning::Array::Copy(OutValues, InValues[SampleFrame])
2051 Вызывает Learning::Array::Zero(OutVelocities)
```

<a id="sym-208093"></a>

## UE::AnimDatabase::Math::ValueSampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2055 · function

```
void UE::AnimDatabase::Math::ValueSampleLinear(float & OutValue,const TLearningArrayView<1,const float> InValues,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha)
```

Передаёт управление Math::ValueInterpolateLinear с аргументами OutValue, InValues[SampleFrame0], InValues[SampleFrame1], SampleAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 2055–2063

```
2062 Вызывает Math::ValueInterpolateLinear(OutValue, InValues[SampleFrame0], InValues[SampleFrame1], SampleAlpha)
```

<a id="sym-208094"></a>

## UE::AnimDatabase::Math::AngleSampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2065 · function

```
void UE::AnimDatabase::Math::AngleSampleLinear(float & OutAngle,const TLearningArrayView<1,const float> InAngles,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha)
```

Передаёт управление Math::AngleInterpolateLinear с аргументами OutAngle, InAngles[SampleFrame0], InAngles[SampleFrame1], SampleAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 2065–2073

```
2072 Вызывает Math::AngleInterpolateLinear(OutAngle, InAngles[SampleFrame0], InAngles[SampleFrame1], SampleAlpha)
```

<a id="sym-208095"></a>

## UE::AnimDatabase::Math::LocationSampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2075 · function

```
void UE::AnimDatabase::Math::LocationSampleLinear(FVector & OutLocation,const TLearningArrayView<1,const FVector> InLocations,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha)
```

Передаёт управление Math::LocationInterpolateLinear с аргументами OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], SampleAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 2075–2083

```
2082 Вызывает Math::LocationInterpolateLinear(OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], SampleAlpha)
```

<a id="sym-208096"></a>

## UE::AnimDatabase::Math::LocationSampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2085 · function

```
void UE::AnimDatabase::Math::LocationSampleLinear(FVector & OutLocation,FVector3f & OutLinearVelocity,const TLearningArrayView<1,const FVector> InLocations,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha,const float FrameDeltaTime)
```

Передаёт управление Math::LocationInterpolateLinear с аргументами OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], SampleAlpha, FrameDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 2085–2095

```
2094 Вызывает Math::LocationInterpolateLinear(OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208097"></a>

## UE::AnimDatabase::Math::RotationSampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2097 · function

```
void UE::AnimDatabase::Math::RotationSampleLinear(FQuat4f & OutRotation,const TLearningArrayView<1,const FQuat4f> InRotations,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha)
```

Передаёт управление Math::RotationInterpolateLinear с аргументами OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], SampleAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 2097–2105

```
2104 Вызывает Math::RotationInterpolateLinear(OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], SampleAlpha)
```

<a id="sym-208098"></a>

## UE::AnimDatabase::Math::RotationSampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2107 · function

```
void UE::AnimDatabase::Math::RotationSampleLinear(FQuat4f & OutRotation,FVector3f & OutAngularVelocity,const TLearningArrayView<1,const FQuat4f> InRotations,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha,const float FrameDeltaTime)
```

Передаёт управление Math::RotationInterpolateLinear с аргументами OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], SampleAlpha, FrameDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 2107–2117

```
2116 Вызывает Math::RotationInterpolateLinear(OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208099"></a>

## UE::AnimDatabase::Math::TransformSampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2119 · function

```
void UE::AnimDatabase::Math::TransformSampleLinear(FVector & OutLocation,FQuat4f & OutRotation,FVector3f & OutScale,const TLearningArrayView<1,const FVector> InLocations,const TLearningArrayView<1,const FQuat4f> InRotations,const TLearningArrayView<1,const FVector3f> InScales,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha)
```

AST · строки 2119–2133

```
2130 Вызывает Math::LocationInterpolateLinear(OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], SampleAlpha)
2131 Вызывает Math::RotationInterpolateLinear(OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], SampleAlpha)
2132 Вызывает Math::ScaleInterpolateLinear(OutScale, InScales[SampleFrame0], InScales[SampleFrame1], SampleAlpha)
```

<a id="sym-208100"></a>

## UE::AnimDatabase::Math::TransformSampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2135 · function

```
void UE::AnimDatabase::Math::TransformSampleLinear(FVector & OutLocation,FQuat4f & OutRotation,FVector3f & OutScale,FVector3f & OutLinearVelocity,FVector3f & OutAngularVelocity,FVector3f & OutScalarVelocity,const TLearningArrayView<1,const FVector> InLocations,const TLearningArrayView<1,const FQuat4f> InRotations,const TLearningArrayView<1,const FVector3f> InScales,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2135–2153

```
2150 Вызывает Math::LocationInterpolateLinear(OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], SampleAlpha, FrameDeltaTime)
2151 Вызывает Math::RotationInterpolateLinear(OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], SampleAlpha, FrameDeltaTime)
2152 Вызывает Math::ScaleInterpolateLinear(OutScale, OutScalarVelocity, InScales[SampleFrame0], InScales[SampleFrame1], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208101"></a>

## UE::AnimDatabase::Math::TransformSampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2155 · function

```
void UE::AnimDatabase::Math::TransformSampleLinear(const TLearningArrayView<1,FVector3f> OutLocations,const TLearningArrayView<1,FQuat4f> OutRotations,const TLearningArrayView<1,FVector3f> OutScales,const TLearningArrayView<1,FVector3f> OutLinearVelocities,const TLearningArrayView<1,FVector3f> OutAngularVelocities,const TLearningArrayView<1,FVector3f> OutScalarVelocities,const TLearningArrayView<2,const FVector3f> InLocations,const TLearningArrayView<2,const FQuat4f> InRotations,const TLearningArrayView<2,const FVector3f> InScales,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2155–2178

```
2170 Объявляет — const int32 BoneNum = OutLocations.Num();
2172 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2174   Вызывает Math::LocationInterpolateLinear(OutLocations[BoneIdx], OutLinearVelocities[BoneIdx], InLocations[SampleFrame0][BoneIdx], InLocations[SampleFrame1][BoneIdx], SampleAlpha, FrameDeltaTime)
2175   Вызывает Math::RotationInterpolateLinear(OutRotations[BoneIdx], OutAngularVelocities[BoneIdx], InRotations[SampleFrame0][BoneIdx], InRotations[SampleFrame1][BoneIdx], SampleAlpha, FrameDeltaTime)
2176   Вызывает Math::ScaleInterpolateLinear(OutScales[BoneIdx], OutScalarVelocities[BoneIdx], InScales[SampleFrame0][BoneIdx], InScales[SampleFrame1][BoneIdx], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208102"></a>

## UE::AnimDatabase::Math::ArraySampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2180 · function

```
void UE::AnimDatabase::Math::ArraySampleLinear(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<2,const float> InValues,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha)
```

Передаёт управление ArrayInterpolateLinear с аргументами OutValues, InValues[SampleFrame0], InValues[SampleFrame1], SampleAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 2180–2188

```
2187 Вызывает ArrayInterpolateLinear(OutValues, InValues[SampleFrame0], InValues[SampleFrame1], SampleAlpha)
```

<a id="sym-208103"></a>

## UE::AnimDatabase::Math::ArraySampleLinear

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2190 · function

```
void UE::AnimDatabase::Math::ArraySampleLinear(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,float> OutVelocities,const TLearningArrayView<2,const float> InValues,const int32 SampleFrame0,const int32 SampleFrame1,const float SampleAlpha,const float FrameDeltaTime)
```

Передаёт управление ArrayInterpolateLinear с аргументами OutValues, OutVelocities, InValues[SampleFrame0], InValues[SampleFrame1], SampleAlpha, FrameDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 2190–2200

```
2199 Вызывает ArrayInterpolateLinear(OutValues, OutVelocities, InValues[SampleFrame0], InValues[SampleFrame1], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208104"></a>

## UE::AnimDatabase::Math::ValueSampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2202 · function

```
void UE::AnimDatabase::Math::ValueSampleCubic(float & OutValue,const TLearningArrayView<1,const float> InValues,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2202–2227

```
2211 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2213   Вызывает Math::ValueInterpolateLinear(OutValue, InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha)
2215 Иначе
2215   Если (SampleFrame0 == SampleFrame1)
2217     Вызывает Math::ValueInterpolateCubicStart(OutValue, InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha)
2219   Иначе
2219     Если (SampleFrame2 == SampleFrame3)
2221       Вызывает Math::ValueInterpolateCubicEnd(OutValue, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha)
2223     Иначе
2225       Вызывает Math::ValueInterpolateCubic(OutValue, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha)
```

<a id="sym-208105"></a>

## UE::AnimDatabase::Math::AngleSampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2229 · function

```
void UE::AnimDatabase::Math::AngleSampleCubic(float & OutAngle,const TLearningArrayView<1,const float> InAngles,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2229–2254

```
2238 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2240   Вызывает Math::AngleInterpolateLinear(OutAngle, InAngles[SampleFrame1], InAngles[SampleFrame2], SampleAlpha)
2242 Иначе
2242   Если (SampleFrame0 == SampleFrame1)
2244     Вызывает Math::AngleInterpolateCubicStart(OutAngle, InAngles[SampleFrame1], InAngles[SampleFrame2], InAngles[SampleFrame3], SampleAlpha)
2246   Иначе
2246     Если (SampleFrame2 == SampleFrame3)
2248       Вызывает Math::AngleInterpolateCubicEnd(OutAngle, InAngles[SampleFrame0], InAngles[SampleFrame1], InAngles[SampleFrame2], SampleAlpha)
2250     Иначе
2252       Вызывает Math::AngleInterpolateCubic(OutAngle, InAngles[SampleFrame0], InAngles[SampleFrame1], InAngles[SampleFrame2], InAngles[SampleFrame3], SampleAlpha)
```

<a id="sym-208106"></a>

## UE::AnimDatabase::Math::LocationSampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2256 · function

```
void UE::AnimDatabase::Math::LocationSampleCubic(FVector & OutLocation,const TLearningArrayView<1,const FVector> InLocations,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2256–2281

```
2265 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2267   Вызывает Math::LocationInterpolateLinear(OutLocation, InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha)
2269 Иначе
2269   Если (SampleFrame0 == SampleFrame1)
2271     Вызывает Math::LocationInterpolateCubicStart(OutLocation, InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha)
2273   Иначе
2273     Если (SampleFrame2 == SampleFrame3)
2275       Вызывает Math::LocationInterpolateCubicEnd(OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha)
2277     Иначе
2279       Вызывает Math::LocationInterpolateCubic(OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha)
```

<a id="sym-208107"></a>

## UE::AnimDatabase::Math::LocationSampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2283 · function

```
void UE::AnimDatabase::Math::LocationSampleCubic(FVector & OutLocation,FVector3f & OutLinearVelocity,const TLearningArrayView<1,const FVector> InLocations,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2283–2310

```
2294 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2296   Вызывает Math::LocationInterpolateLinear(OutLocation, OutLinearVelocity, InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2298 Иначе
2298   Если (SampleFrame0 == SampleFrame1)
2300     Вызывает Math::LocationInterpolateCubicStart(OutLocation, OutLinearVelocity, InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2302   Иначе
2302     Если (SampleFrame2 == SampleFrame3)
2304       Вызывает Math::LocationInterpolateCubicEnd(OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2306     Иначе
2308       Вызывает Math::LocationInterpolateCubic(OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208108"></a>

## UE::AnimDatabase::Math::RotationSampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2312 · function

```
void UE::AnimDatabase::Math::RotationSampleCubic(FQuat4f & OutRotation,const TLearningArrayView<1,const FQuat4f> InRotations,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2312–2337

```
2321 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2323   Вызывает Math::RotationInterpolateLinear(OutRotation, InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha)
2325 Иначе
2325   Если (SampleFrame0 == SampleFrame1)
2327     Вызывает Math::RotationInterpolateCubicStart(OutRotation, InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha)
2329   Иначе
2329     Если (SampleFrame2 == SampleFrame3)
2331       Вызывает Math::RotationInterpolateCubicEnd(OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha)
2333     Иначе
2335       Вызывает Math::RotationInterpolateCubic(OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha)
```

<a id="sym-208109"></a>

## UE::AnimDatabase::Math::RotationSampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2339 · function

```
void UE::AnimDatabase::Math::RotationSampleCubic(FQuat4f & OutRotation,FVector3f & OutAngularVelocity,const TLearningArrayView<1,const FQuat4f> InRotations,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2339–2366

```
2350 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2352   Вызывает Math::RotationInterpolateLinear(OutRotation, OutAngularVelocity, InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2354 Иначе
2354   Если (SampleFrame0 == SampleFrame1)
2356     Вызывает Math::RotationInterpolateCubicStart(OutRotation, OutAngularVelocity, InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2358   Иначе
2358     Если (SampleFrame2 == SampleFrame3)
2360       Вызывает Math::RotationInterpolateCubicEnd(OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2362     Иначе
2364       Вызывает Math::RotationInterpolateCubic(OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208110"></a>

## UE::AnimDatabase::Math::TransformSampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2368 · function

```
void UE::AnimDatabase::Math::TransformSampleCubic(FVector & OutLocation,FQuat4f & OutRotation,FVector3f & OutScale,const TLearningArrayView<1,const FVector> InLocations,const TLearningArrayView<1,const FQuat4f> InRotations,const TLearningArrayView<1,const FVector3f> InScales,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2368–2405

```
2381 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2383   Вызывает Math::LocationInterpolateLinear(OutLocation, InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha)
2384   Вызывает Math::RotationInterpolateLinear(OutRotation, InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha)
2385   Вызывает Math::ScaleInterpolateLinear(OutScale, InScales[SampleFrame1], InScales[SampleFrame2], SampleAlpha)
2387 Иначе
2387   Если (SampleFrame0 == SampleFrame1)
2389     Вызывает Math::LocationInterpolateCubicStart(OutLocation, InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha)
2390     Вызывает Math::RotationInterpolateCubicStart(OutRotation, InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha)
2391     Вызывает Math::ScaleInterpolateCubicStart(OutScale, InScales[SampleFrame1], InScales[SampleFrame2], InScales[SampleFrame3], SampleAlpha)
2393   Иначе
2393     Если (SampleFrame2 == SampleFrame3)
2395       Вызывает Math::LocationInterpolateCubicEnd(OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha)
2396       Вызывает Math::RotationInterpolateCubicEnd(OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha)
2397       Вызывает Math::ScaleInterpolateCubicEnd(OutScale, InScales[SampleFrame0], InScales[SampleFrame1], InScales[SampleFrame2], SampleAlpha)
2399     Иначе
2401       Вызывает Math::LocationInterpolateCubic(OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha)
2402       Вызывает Math::RotationInterpolateCubic(OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha)
2403       Вызывает Math::ScaleInterpolateCubic(OutScale, InScales[SampleFrame0], InScales[SampleFrame1], InScales[SampleFrame2], InScales[SampleFrame3], SampleAlpha)
```

<a id="sym-208111"></a>

## UE::AnimDatabase::Math::TransformSampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2407 · function

```
void UE::AnimDatabase::Math::TransformSampleCubic(FVector & OutLocation,FQuat4f & OutRotation,FVector3f & OutScale,FVector3f & OutLinearVelocity,FVector3f & OutAngularVelocity,FVector3f & OutScalarVelocity,const TLearningArrayView<1,const FVector> InLocations,const TLearningArrayView<1,const FQuat4f> InRotations,const TLearningArrayView<1,const FVector3f> InScales,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2407–2448

```
2424 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2426   Вызывает Math::LocationInterpolateLinear(OutLocation, OutLinearVelocity, InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2427   Вызывает Math::RotationInterpolateLinear(OutRotation, OutAngularVelocity, InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2428   Вызывает Math::ScaleInterpolateLinear(OutScale, OutScalarVelocity, InScales[SampleFrame1], InScales[SampleFrame2], SampleAlpha, FrameDeltaTime)
2430 Иначе
2430   Если (SampleFrame0 == SampleFrame1)
2432     Вызывает Math::LocationInterpolateCubicStart(OutLocation, OutLinearVelocity, InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2433     Вызывает Math::RotationInterpolateCubicStart(OutRotation, OutAngularVelocity, InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2434     Вызывает Math::ScaleInterpolateCubicStart(OutScale, OutScalarVelocity, InScales[SampleFrame1], InScales[SampleFrame2], InScales[SampleFrame3], SampleAlpha, FrameDeltaTime)
2436   Иначе
2436     Если (SampleFrame2 == SampleFrame3)
2438       Вызывает Math::LocationInterpolateCubicEnd(OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2439       Вызывает Math::RotationInterpolateCubicEnd(OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2440       Вызывает Math::ScaleInterpolateCubicEnd(OutScale, OutScalarVelocity, InScales[SampleFrame0], InScales[SampleFrame1], InScales[SampleFrame2], SampleAlpha, FrameDeltaTime)
2442     Иначе
2444       Вызывает Math::LocationInterpolateCubic(OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2445       Вызывает Math::RotationInterpolateCubic(OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2446       Вызывает Math::ScaleInterpolateCubic(OutScale, OutScalarVelocity, InScales[SampleFrame0], InScales[SampleFrame1], InScales[SampleFrame2], InScales[SampleFrame3], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208112"></a>

## UE::AnimDatabase::Math::TransformSampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2450 · function

```
void UE::AnimDatabase::Math::TransformSampleCubic(const TLearningArrayView<1,FVector3f> OutLocations,const TLearningArrayView<1,FQuat4f> OutRotations,const TLearningArrayView<1,FVector3f> OutScales,const TLearningArrayView<1,FVector3f> OutLinearVelocities,const TLearningArrayView<1,FVector3f> OutAngularVelocities,const TLearningArrayView<1,FVector3f> OutScalarVelocities,const TLearningArrayView<2,const FVector3f> InLocations,const TLearningArrayView<2,const FQuat4f> InRotations,const TLearningArrayView<2,const FVector3f> InScales,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2450–2505

```
2467 Объявляет — const int32 BoneNum = OutLocations.Num();
2469 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2471   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2473     Вызывает Math::LocationInterpolateLinear(OutLocations[BoneIdx], OutLinearVelocities[BoneIdx], InLocations[SampleFrame1][BoneIdx], InLocations[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2474     Вызывает Math::RotationInterpolateLinear(OutRotations[BoneIdx], OutAngularVelocities[BoneIdx], InRotations[SampleFrame1][BoneIdx], InRotations[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2475     Вызывает Math::ScaleInterpolateLinear(OutScales[BoneIdx], OutScalarVelocities[BoneIdx], InScales[SampleFrame1][BoneIdx], InScales[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2478 Иначе
2478   Если (SampleFrame0 == SampleFrame1)
2480     Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2482       Вызывает Math::LocationInterpolateCubicStart(OutLocations[BoneIdx], OutLinearVelocities[BoneIdx], InLocations[SampleFrame1][BoneIdx], InLocations[SampleFrame2][BoneIdx], InLocations[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
2483       Вызывает Math::RotationInterpolateCubicStart(OutRotations[BoneIdx], OutAngularVelocities[BoneIdx], InRotations[SampleFrame1][BoneIdx], InRotations[SampleFrame2][BoneIdx], InRotations[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
2484       Вызывает Math::ScaleInterpolateCubicStart(OutScales[BoneIdx], OutScalarVelocities[BoneIdx], InScales[SampleFrame1][BoneIdx], InScales[SampleFrame2][BoneIdx], InScales[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
2487   Иначе
2487     Если (SampleFrame2 == SampleFrame3)
2489       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2491         Вызывает Math::LocationInterpolateCubicEnd(OutLocations[BoneIdx], OutLinearVelocities[BoneIdx], InLocations[SampleFrame0][BoneIdx], InLocations[SampleFrame1][BoneIdx], InLocations[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2492         Вызывает Math::RotationInterpolateCubicEnd(OutRotations[BoneIdx], OutAngularVelocities[BoneIdx], InRotations[SampleFrame0][BoneIdx], InRotations[SampleFrame1][BoneIdx], InRotations[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2493         Вызывает Math::ScaleInterpolateCubicEnd(OutScales[BoneIdx], OutScalarVelocities[BoneIdx], InScales[SampleFrame0][BoneIdx], InScales[SampleFrame1][BoneIdx], InScales[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2496     Иначе
2498       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2500         Вызывает Math::LocationInterpolateCubic(OutLocations[BoneIdx], OutLinearVelocities[BoneIdx], InLocations[SampleFrame0][BoneIdx], InLocations[SampleFrame1][BoneIdx], InLocations[SampleFrame2][BoneIdx], InLocations[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
2501         Вызывает Math::RotationInterpolateCubic(OutRotations[BoneIdx], OutAngularVelocities[BoneIdx], InRotations[SampleFrame0][BoneIdx], InRotations[SampleFrame1][BoneIdx], InRotations[SampleFrame2][BoneIdx], InRotations[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
2502         Вызывает Math::ScaleInterpolateCubic(OutScales[BoneIdx], OutScalarVelocities[BoneIdx], InScales[SampleFrame0][BoneIdx], InScales[SampleFrame1][BoneIdx], InScales[SampleFrame2][BoneIdx], InScales[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208113"></a>

## UE::AnimDatabase::Math::ArraySampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2507 · function

```
void UE::AnimDatabase::Math::ArraySampleCubic(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<2,const float> InValues,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2507–2532

```
2516 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2518   Вызывает ArrayInterpolateLinear(OutValues, InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha)
2520 Иначе
2520   Если (SampleFrame0 == SampleFrame1)
2522     Вызывает ArrayInterpolateCubicStart(OutValues, InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha)
2524   Иначе
2524     Если (SampleFrame2 == SampleFrame3)
2526       Вызывает ArrayInterpolateCubicEnd(OutValues, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha)
2528     Иначе
2530       Вызывает ArrayInterpolateCubic(OutValues, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha)
```

<a id="sym-208114"></a>

## UE::AnimDatabase::Math::ArraySampleCubic

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2534 · function

```
void UE::AnimDatabase::Math::ArraySampleCubic(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,float> OutVelocities,const TLearningArrayView<2,const float> InValues,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2534–2561

```
2545 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2547   Вызывает ArrayInterpolateLinear(OutValues, OutVelocities, InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha, FrameDeltaTime)
2549 Иначе
2549   Если (SampleFrame0 == SampleFrame1)
2551     Вызывает ArrayInterpolateCubicStart(OutValues, OutVelocities, InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha, FrameDeltaTime)
2553   Иначе
2553     Если (SampleFrame2 == SampleFrame3)
2555       Вызывает ArrayInterpolateCubicEnd(OutValues, OutVelocities, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha, FrameDeltaTime)
2557     Иначе
2559       Вызывает ArrayInterpolateCubic(OutValues, OutVelocities, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208115"></a>

## UE::AnimDatabase::Math::ValueSampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2563 · function

```
void UE::AnimDatabase::Math::ValueSampleCubicMono(float & OutValue,const TLearningArrayView<1,const float> InValues,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2563–2588

```
2572 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2574   Вызывает Math::ValueInterpolateLinear(OutValue, InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha)
2576 Иначе
2576   Если (SampleFrame0 == SampleFrame1)
2578     Вызывает Math::ValueInterpolateCubicMonoStart(OutValue, InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha)
2580   Иначе
2580     Если (SampleFrame2 == SampleFrame3)
2582       Вызывает Math::ValueInterpolateCubicMonoEnd(OutValue, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha)
2584     Иначе
2586       Вызывает Math::ValueInterpolateCubicMono(OutValue, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha)
```

<a id="sym-208116"></a>

## UE::AnimDatabase::Math::AngleSampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2590 · function

```
void UE::AnimDatabase::Math::AngleSampleCubicMono(float & OutAngle,const TLearningArrayView<1,const float> InAngles,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2590–2615

```
2599 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2601   Вызывает Math::AngleInterpolateLinear(OutAngle, InAngles[SampleFrame1], InAngles[SampleFrame2], SampleAlpha)
2603 Иначе
2603   Если (SampleFrame0 == SampleFrame1)
2605     Вызывает Math::AngleInterpolateCubicMonoStart(OutAngle, InAngles[SampleFrame1], InAngles[SampleFrame2], InAngles[SampleFrame3], SampleAlpha)
2607   Иначе
2607     Если (SampleFrame2 == SampleFrame3)
2609       Вызывает Math::AngleInterpolateCubicMonoEnd(OutAngle, InAngles[SampleFrame0], InAngles[SampleFrame1], InAngles[SampleFrame2], SampleAlpha)
2611     Иначе
2613       Вызывает Math::AngleInterpolateCubicMono(OutAngle, InAngles[SampleFrame0], InAngles[SampleFrame1], InAngles[SampleFrame2], InAngles[SampleFrame3], SampleAlpha)
```

<a id="sym-208117"></a>

## UE::AnimDatabase::Math::LocationSampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2617 · function

```
void UE::AnimDatabase::Math::LocationSampleCubicMono(FVector & OutLocation,const TLearningArrayView<1,const FVector> InLocations,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2617–2642

```
2626 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2628   Вызывает Math::LocationInterpolateLinear(OutLocation, InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha)
2630 Иначе
2630   Если (SampleFrame0 == SampleFrame1)
2632     Вызывает Math::LocationInterpolateCubicMonoStart(OutLocation, InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha)
2634   Иначе
2634     Если (SampleFrame2 == SampleFrame3)
2636       Вызывает Math::LocationInterpolateCubicMonoEnd(OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha)
2638     Иначе
2640       Вызывает Math::LocationInterpolateCubicMono(OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha)
```

<a id="sym-208118"></a>

## UE::AnimDatabase::Math::LocationSampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2644 · function

```
void UE::AnimDatabase::Math::LocationSampleCubicMono(FVector & OutLocation,FVector3f & OutLinearVelocity,const TLearningArrayView<1,const FVector> InLocations,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2644–2671

```
2655 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2657   Вызывает Math::LocationInterpolateLinear(OutLocation, OutLinearVelocity, InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2659 Иначе
2659   Если (SampleFrame0 == SampleFrame1)
2661     Вызывает Math::LocationInterpolateCubicMonoStart(OutLocation, OutLinearVelocity, InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2663   Иначе
2663     Если (SampleFrame2 == SampleFrame3)
2665       Вызывает Math::LocationInterpolateCubicMonoEnd(OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2667     Иначе
2669       Вызывает Math::LocationInterpolateCubicMono(OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208119"></a>

## UE::AnimDatabase::Math::RotationSampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2673 · function

```
void UE::AnimDatabase::Math::RotationSampleCubicMono(FQuat4f & OutRotation,const TLearningArrayView<1,const FQuat4f> InRotations,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2673–2698

```
2682 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2684   Вызывает Math::RotationInterpolateLinear(OutRotation, InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha)
2686 Иначе
2686   Если (SampleFrame0 == SampleFrame1)
2688     Вызывает Math::RotationInterpolateCubicMonoStart(OutRotation, InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha)
2690   Иначе
2690     Если (SampleFrame2 == SampleFrame3)
2692       Вызывает Math::RotationInterpolateCubicMonoEnd(OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha)
2694     Иначе
2696       Вызывает Math::RotationInterpolateCubicMono(OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha)
```

<a id="sym-208120"></a>

## UE::AnimDatabase::Math::RotationSampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2700 · function

```
void UE::AnimDatabase::Math::RotationSampleCubicMono(FQuat4f & OutRotation,FVector3f & OutAngularVelocity,const TLearningArrayView<1,const FQuat4f> InRotations,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2700–2727

```
2711 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2713   Вызывает Math::RotationInterpolateLinear(OutRotation, OutAngularVelocity, InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2715 Иначе
2715   Если (SampleFrame0 == SampleFrame1)
2717     Вызывает Math::RotationInterpolateCubicMonoStart(OutRotation, OutAngularVelocity, InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2719   Иначе
2719     Если (SampleFrame2 == SampleFrame3)
2721       Вызывает Math::RotationInterpolateCubicMonoEnd(OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2723     Иначе
2725       Вызывает Math::RotationInterpolateCubicMono(OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208121"></a>

## UE::AnimDatabase::Math::TransformSampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2729 · function

```
void UE::AnimDatabase::Math::TransformSampleCubicMono(FVector & OutLocation,FQuat4f & OutRotation,FVector3f & OutScale,const TLearningArrayView<1,const FVector> InLocations,const TLearningArrayView<1,const FQuat4f> InRotations,const TLearningArrayView<1,const FVector3f> InScales,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2729–2766

```
2742 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2744   Вызывает Math::LocationInterpolateLinear(OutLocation, InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha)
2745   Вызывает Math::RotationInterpolateLinear(OutRotation, InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha)
2746   Вызывает Math::ScaleInterpolateLinear(OutScale, InScales[SampleFrame1], InScales[SampleFrame2], SampleAlpha)
2748 Иначе
2748   Если (SampleFrame0 == SampleFrame1)
2750     Вызывает Math::LocationInterpolateCubicMonoStart(OutLocation, InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha)
2751     Вызывает Math::RotationInterpolateCubicMonoStart(OutRotation, InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha)
2752     Вызывает Math::ScaleInterpolateCubicMonoStart(OutScale, InScales[SampleFrame1], InScales[SampleFrame2], InScales[SampleFrame3], SampleAlpha)
2754   Иначе
2754     Если (SampleFrame2 == SampleFrame3)
2756       Вызывает Math::LocationInterpolateCubicMonoEnd(OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha)
2757       Вызывает Math::RotationInterpolateCubicMonoEnd(OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha)
2758       Вызывает Math::ScaleInterpolateCubicMonoEnd(OutScale, InScales[SampleFrame0], InScales[SampleFrame1], InScales[SampleFrame2], SampleAlpha)
2760     Иначе
2762       Вызывает Math::LocationInterpolateCubicMono(OutLocation, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha)
2763       Вызывает Math::RotationInterpolateCubicMono(OutRotation, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha)
2764       Вызывает Math::ScaleInterpolateCubicMono(OutScale, InScales[SampleFrame0], InScales[SampleFrame1], InScales[SampleFrame2], InScales[SampleFrame3], SampleAlpha)
```

<a id="sym-208122"></a>

## UE::AnimDatabase::Math::TransformSampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2768 · function

```
void UE::AnimDatabase::Math::TransformSampleCubicMono(FVector & OutLocation,FQuat4f & OutRotation,FVector3f & OutScale,FVector3f & OutLinearVelocity,FVector3f & OutAngularVelocity,FVector3f & OutScalarVelocity,const TLearningArrayView<1,const FVector> InLocations,const TLearningArrayView<1,const FQuat4f> InRotations,const TLearningArrayView<1,const FVector3f> InScales,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2768–2809

```
2785 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2787   Вызывает Math::LocationInterpolateLinear(OutLocation, OutLinearVelocity, InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2788   Вызывает Math::RotationInterpolateLinear(OutRotation, OutAngularVelocity, InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2789   Вызывает Math::ScaleInterpolateLinear(OutScale, OutScalarVelocity, InScales[SampleFrame1], InScales[SampleFrame2], SampleAlpha, FrameDeltaTime)
2791 Иначе
2791   Если (SampleFrame0 == SampleFrame1)
2793     Вызывает Math::LocationInterpolateCubicMonoStart(OutLocation, OutLinearVelocity, InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2794     Вызывает Math::RotationInterpolateCubicMonoStart(OutRotation, OutAngularVelocity, InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2795     Вызывает Math::ScaleInterpolateCubicMonoStart(OutScale, OutScalarVelocity, InScales[SampleFrame1], InScales[SampleFrame2], InScales[SampleFrame3], SampleAlpha, FrameDeltaTime)
2797   Иначе
2797     Если (SampleFrame2 == SampleFrame3)
2799       Вызывает Math::LocationInterpolateCubicMonoEnd(OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2800       Вызывает Math::RotationInterpolateCubicMonoEnd(OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], SampleAlpha, FrameDeltaTime)
2801       Вызывает Math::ScaleInterpolateCubicMonoEnd(OutScale, OutScalarVelocity, InScales[SampleFrame0], InScales[SampleFrame1], InScales[SampleFrame2], SampleAlpha, FrameDeltaTime)
2803     Иначе
2805       Вызывает Math::LocationInterpolateCubicMono(OutLocation, OutLinearVelocity, InLocations[SampleFrame0], InLocations[SampleFrame1], InLocations[SampleFrame2], InLocations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2806       Вызывает Math::RotationInterpolateCubicMono(OutRotation, OutAngularVelocity, InRotations[SampleFrame0], InRotations[SampleFrame1], InRotations[SampleFrame2], InRotations[SampleFrame3], SampleAlpha, FrameDeltaTime)
2807       Вызывает Math::ScaleInterpolateCubicMono(OutScale, OutScalarVelocity, InScales[SampleFrame0], InScales[SampleFrame1], InScales[SampleFrame2], InScales[SampleFrame3], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208123"></a>

## UE::AnimDatabase::Math::TransformSampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2811 · function

```
void UE::AnimDatabase::Math::TransformSampleCubicMono(const TLearningArrayView<1,FVector3f> OutLocations,const TLearningArrayView<1,FQuat4f> OutRotations,const TLearningArrayView<1,FVector3f> OutScales,const TLearningArrayView<1,FVector3f> OutLinearVelocities,const TLearningArrayView<1,FVector3f> OutAngularVelocities,const TLearningArrayView<1,FVector3f> OutScalarVelocities,const TLearningArrayView<2,const FVector3f> InLocations,const TLearningArrayView<2,const FQuat4f> InRotations,const TLearningArrayView<2,const FVector3f> InScales,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2811–2866

```
2828 Объявляет — const int32 BoneNum = OutLocations.Num();
2830 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2832   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2834     Вызывает Math::LocationInterpolateLinear(OutLocations[BoneIdx], OutLinearVelocities[BoneIdx], InLocations[SampleFrame1][BoneIdx], InLocations[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2835     Вызывает Math::RotationInterpolateLinear(OutRotations[BoneIdx], OutAngularVelocities[BoneIdx], InRotations[SampleFrame1][BoneIdx], InRotations[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2836     Вызывает Math::ScaleInterpolateLinear(OutScales[BoneIdx], OutScalarVelocities[BoneIdx], InScales[SampleFrame1][BoneIdx], InScales[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2839 Иначе
2839   Если (SampleFrame0 == SampleFrame1)
2841     Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2843       Вызывает Math::LocationInterpolateCubicMonoStart(OutLocations[BoneIdx], OutLinearVelocities[BoneIdx], InLocations[SampleFrame1][BoneIdx], InLocations[SampleFrame2][BoneIdx], InLocations[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
2844       Вызывает Math::RotationInterpolateCubicMonoStart(OutRotations[BoneIdx], OutAngularVelocities[BoneIdx], InRotations[SampleFrame1][BoneIdx], InRotations[SampleFrame2][BoneIdx], InRotations[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
2845       Вызывает Math::ScaleInterpolateCubicMonoStart(OutScales[BoneIdx], OutScalarVelocities[BoneIdx], InScales[SampleFrame1][BoneIdx], InScales[SampleFrame2][BoneIdx], InScales[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
2848   Иначе
2848     Если (SampleFrame2 == SampleFrame3)
2850       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2852         Вызывает Math::LocationInterpolateCubicMonoEnd(OutLocations[BoneIdx], OutLinearVelocities[BoneIdx], InLocations[SampleFrame0][BoneIdx], InLocations[SampleFrame1][BoneIdx], InLocations[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2853         Вызывает Math::RotationInterpolateCubicMonoEnd(OutRotations[BoneIdx], OutAngularVelocities[BoneIdx], InRotations[SampleFrame0][BoneIdx], InRotations[SampleFrame1][BoneIdx], InRotations[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2854         Вызывает Math::ScaleInterpolateCubicMonoEnd(OutScales[BoneIdx], OutScalarVelocities[BoneIdx], InScales[SampleFrame0][BoneIdx], InScales[SampleFrame1][BoneIdx], InScales[SampleFrame2][BoneIdx], SampleAlpha, FrameDeltaTime)
2857     Иначе
2859       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2861         Вызывает Math::LocationInterpolateCubicMono(OutLocations[BoneIdx], OutLinearVelocities[BoneIdx], InLocations[SampleFrame0][BoneIdx], InLocations[SampleFrame1][BoneIdx], InLocations[SampleFrame2][BoneIdx], InLocations[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
2862         Вызывает Math::RotationInterpolateCubicMono(OutRotations[BoneIdx], OutAngularVelocities[BoneIdx], InRotations[SampleFrame0][BoneIdx], InRotations[SampleFrame1][BoneIdx], InRotations[SampleFrame2][BoneIdx], InRotations[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
2863         Вызывает Math::ScaleInterpolateCubicMono(OutScales[BoneIdx], OutScalarVelocities[BoneIdx], InScales[SampleFrame0][BoneIdx], InScales[SampleFrame1][BoneIdx], InScales[SampleFrame2][BoneIdx], InScales[SampleFrame3][BoneIdx], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208124"></a>

## UE::AnimDatabase::Math::ArraySampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2868 · function

```
void UE::AnimDatabase::Math::ArraySampleCubicMono(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<2,const float> InValues,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha)
```

AST · строки 2868–2893

```
2877 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2879   Вызывает ArrayInterpolateLinear(OutValues, InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha)
2881 Иначе
2881   Если (SampleFrame0 == SampleFrame1)
2883     Вызывает ArrayInterpolateCubicMonoStart(OutValues, InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha)
2885   Иначе
2885     Если (SampleFrame2 == SampleFrame3)
2887       Вызывает ArrayInterpolateCubicMonoEnd(OutValues, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha)
2889     Иначе
2891       Вызывает ArrayInterpolateCubicMono(OutValues, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha)
```

<a id="sym-208125"></a>

## UE::AnimDatabase::Math::ArraySampleCubicMono

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2895 · function

```
void UE::AnimDatabase::Math::ArraySampleCubicMono(const TLearningArrayView<1,float> OutValues,const TLearningArrayView<1,float> OutVelocities,const TLearningArrayView<2,const float> InValues,const int32 SampleFrame0,const int32 SampleFrame1,const int32 SampleFrame2,const int32 SampleFrame3,const float SampleAlpha,const float FrameDeltaTime)
```

AST · строки 2895–2922

```
2906 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
2908   Вызывает ArrayInterpolateLinear(OutValues, OutVelocities, InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha, FrameDeltaTime)
2910 Иначе
2910   Если (SampleFrame0 == SampleFrame1)
2912     Вызывает ArrayInterpolateCubicMonoStart(OutValues, OutVelocities, InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha, FrameDeltaTime)
2914   Иначе
2914     Если (SampleFrame2 == SampleFrame3)
2916       Вызывает ArrayInterpolateCubicMonoEnd(OutValues, OutVelocities, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha, FrameDeltaTime)
2918     Иначе
2920       Вызывает ArrayInterpolateCubicMono(OutValues, OutVelocities, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha, FrameDeltaTime)
```

<a id="sym-208126"></a>

## UE::AnimDatabase::Math::NearestSample

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2924 · function

```
void UE::AnimDatabase::Math::NearestSample(float & OutSampledValue,const TLearningArrayView<1,const float> InValues,const float Time,const float FrameDeltaTime)
```

AST · строки 2924–2932

```
2930 Объявляет — const int64 SampleFrame = ComputeNearestSampleFrame(Time / FMath::Max(FrameDeltaTime, UE_SMALL_NUMBER), InValues.Num<0>());
2931 Записывает в OutSampledValue значение InValues[SampleFrame]
```

<a id="sym-208127"></a>

## UE::AnimDatabase::Math::NearestSampleArray

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2934 · function

```
void UE::AnimDatabase::Math::NearestSampleArray(const TLearningArrayView<1,float> OutSampledVector,const TLearningArrayView<2,const float> InVectors,const float Time,const float FrameDeltaTime)
```

AST · строки 2934–2942

```
2940 Объявляет — const int64 SampleFrame = ComputeNearestSampleFrame(Time / FMath::Max(FrameDeltaTime, UE_SMALL_NUMBER), InVectors.Num<0>());
2941 Вызывает Learning::Array::Copy(OutSampledVector, InVectors[SampleFrame])
```

<a id="sym-208128"></a>

## UE::AnimDatabase::Math::LinearSample

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2944 · function

```
void UE::AnimDatabase::Math::LinearSample(float & OutSampledValue,const TLearningArrayView<1,const float> InValues,const float Time,const float FrameDeltaTime)
```

AST · строки 2944–2966

```
2950 Объявляет — const int64 FrameNum = InValues.Num<0>();
2952 Объявляет — int64 SampleFrame0, SampleFrame1;
2953 Объявляет — float SampleAlpha;
2954 Вызывает ComputeLinearSampleFramesAndAlpha( SampleFrame0, SampleFrame1, SampleAlpha, Time / FMath::Max(FrameDeltaTime, UE_SMALL_NUMBER), FrameNum)
2961 Вызывает ValueInterpolateLinear( OutSampledValue, InValues[SampleFrame0], InValues[SampleFrame1], SampleAlpha)
```

<a id="sym-208129"></a>

## UE::AnimDatabase::Math::LinearSampleArray

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2968 · function

```
void UE::AnimDatabase::Math::LinearSampleArray(const TLearningArrayView<1,float> OutSampledVector,const TLearningArrayView<2,const float> InVectors,const float Time,const float FrameDeltaTime)
```

AST · строки 2968–2990

```
2974 Объявляет — const int64 FrameNum = InVectors.Num<0>();
2976 Объявляет — int64 SampleFrame0, SampleFrame1;
2977 Объявляет — float SampleAlpha;
2978 Вызывает ComputeLinearSampleFramesAndAlpha( SampleFrame0, SampleFrame1, SampleAlpha, Time / FMath::Max(FrameDeltaTime, UE_SMALL_NUMBER), FrameNum)
2985 Вызывает ArrayInterpolateLinear( OutSampledVector, InVectors[SampleFrame0], InVectors[SampleFrame1], SampleAlpha)
```

<a id="sym-208130"></a>

## UE::AnimDatabase::Math::CubicSample

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 2992 · function

```
void UE::AnimDatabase::Math::CubicSample(float & OutSampledValue,const TLearningArrayView<1,const float> InValues,const float Time,const float FrameDeltaTime)
```

AST · строки 2992–3047

```
2998 Объявляет — const int64 FrameNum = InValues.Num<0>();
3000 Объявляет — int64 SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3;
3001 Объявляет — float SampleAlpha;
3002 Вызывает ComputeCubicSampleFramesAndAlpha( SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3, SampleAlpha, Time / FMath::Max(FrameDeltaTime, UE_SMALL_NUMBER), FrameNum)
3011 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
3013   Вызывает ValueInterpolateLinear( OutSampledValue, InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha)
3019 Иначе
3019   Если (SampleFrame0 == SampleFrame1)
3021     Вызывает ValueInterpolateCubicStart( OutSampledValue, InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha)
3028   Иначе
3028     Если (SampleFrame2 == SampleFrame3)
3030       Вызывает ValueInterpolateCubicEnd( OutSampledValue, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], SampleAlpha)
3037     Иначе
3039       Вызывает ValueInterpolateCubic( OutSampledValue, InValues[SampleFrame0], InValues[SampleFrame1], InValues[SampleFrame2], InValues[SampleFrame3], SampleAlpha)
```

<a id="sym-208131"></a>

## UE::AnimDatabase::Math::CubicSampleArray

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3049 · function

```
void UE::AnimDatabase::Math::CubicSampleArray(const TLearningArrayView<1,float> OutSampledVector,const TLearningArrayView<2,const float> InVectors,const float Time,const float FrameDeltaTime)
```

AST · строки 3049–3104

```
3055 Объявляет — const int64 FrameNum = InVectors.Num<0>();
3057 Объявляет — int64 SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3;
3058 Объявляет — float SampleAlpha;
3059 Вызывает ComputeCubicSampleFramesAndAlpha( SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3, SampleAlpha, Time / FMath::Max(FrameDeltaTime, UE_SMALL_NUMBER), FrameNum)
3068 Если (SampleFrame0 == SampleFrame1 && SampleFrame2 == SampleFrame3)
3070   Вызывает ArrayInterpolateLinear( OutSampledVector, InVectors[SampleFrame1], InVectors[SampleFrame2], SampleAlpha)
3076 Иначе
3076   Если (SampleFrame0 == SampleFrame1)
3078     Вызывает ArrayInterpolateCubicStart( OutSampledVector, InVectors[SampleFrame1], InVectors[SampleFrame2], InVectors[SampleFrame3], SampleAlpha)
3085   Иначе
3085     Если (SampleFrame2 == SampleFrame3)
3087       Вызывает ArrayInterpolateCubicEnd( OutSampledVector, InVectors[SampleFrame0], InVectors[SampleFrame1], InVectors[SampleFrame2], SampleAlpha)
3094     Иначе
3096       Вызывает ArrayInterpolateCubic( OutSampledVector, InVectors[SampleFrame0], InVectors[SampleFrame1], InVectors[SampleFrame2], InVectors[SampleFrame3], SampleAlpha)
```

<a id="sym-208132"></a>

## UE::AnimDatabase::Math::CubicMonoSample

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3106 · function

```
void UE::AnimDatabase::Math::CubicMonoSample(float & OutSampledValue,const TLearningArrayView<1,const float> InValues,const float Time,const float FrameDeltaTime)
```

AST · строки 3106–3133

```
3112 Объявляет — const int64 FrameNum = InValues.Num<0>();
3114 Объявляет — int64 SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3;
3115 Объявляет — float SampleAlpha;
3116 Вызывает ComputeCubicSampleFramesAndAlpha( SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3, SampleAlpha, Time / FMath::Max(FrameDeltaTime, UE_SMALL_NUMBER), FrameNum)
3125 Вызывает ValueSampleCubicMono( OutSampledValue, InValues, SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3, SampleAlpha)
```

<a id="sym-208133"></a>

## UE::AnimDatabase::Math::CubicMonoSampleLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3135 · function

```
void UE::AnimDatabase::Math::CubicMonoSampleLocation(FVector & OutSampledLocation,FVector3f & OutSampledVelocity,const TLearningArrayView<1,const FVector> InLocations,const float Time,const float FrameDeltaTime)
```

AST · строки 3135–3165

```
3142 Объявляет — const int64 FrameNum = InLocations.Num<0>();
3144 Объявляет — int64 SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3;
3145 Объявляет — float SampleAlpha;
3146 Вызывает ComputeCubicSampleFramesAndAlpha( SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3, SampleAlpha, Time / FMath::Max(FrameDeltaTime, UE_SMALL_NUMBER), FrameNum)
3155 Вызывает LocationSampleCubicMono( OutSampledLocation, OutSampledVelocity, InLocations, SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3, SampleAlpha, FrameDeltaTime)
```

<a id="sym-208134"></a>

## UE::AnimDatabase::Math::CubicMonoSampleLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3167 · function

```
void UE::AnimDatabase::Math::CubicMonoSampleLocation(FVector & OutSampledValue,const TLearningArrayView<1,const FVector> InValues,const float Time,const float FrameDeltaTime)
```

AST · строки 3167–3194

```
3173 Объявляет — const int64 FrameNum = InValues.Num<0>();
3175 Объявляет — int64 SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3;
3176 Объявляет — float SampleAlpha;
3177 Вызывает ComputeCubicSampleFramesAndAlpha( SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3, SampleAlpha, Time / FMath::Max(FrameDeltaTime, UE_SMALL_NUMBER), FrameNum)
3186 Вызывает LocationSampleCubicMono( OutSampledValue, InValues, SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3, SampleAlpha)
```

<a id="sym-208135"></a>

## UE::AnimDatabase::Math::CubicMonoSampleArray

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3196 · function

```
void UE::AnimDatabase::Math::CubicMonoSampleArray(const TLearningArrayView<1,float> OutSampledVector,const TLearningArrayView<2,const float> InVectors,const float Time,const float FrameDeltaTime)
```

AST · строки 3196–3223

```
3202 Объявляет — const int64 FrameNum = InVectors.Num<0>();
3204 Объявляет — int64 SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3;
3205 Объявляет — float SampleAlpha;
3206 Вызывает ComputeCubicSampleFramesAndAlpha( SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3, SampleAlpha, Time / FMath::Max(FrameDeltaTime, UE_SMALL_NUMBER), FrameNum)
3215 Вызывает ArraySampleCubicMono( OutSampledVector, InVectors, SampleFrame0, SampleFrame1, SampleFrame2, SampleFrame3, SampleAlpha)
```

<a id="sym-208136"></a>

## UE::AnimDatabase::Math::Sum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3227 · function

```
float UE::AnimDatabase::Math::Sum(const TLearningArrayView<1,const float> Data)
```

AST · строки 3227–3239

```
3229 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::Sum)
3231 Объявляет — const int64 Num = Data.Num();
3233 Объявляет — float Total = 0.0f;
3234 Цикл — for (int64 Idx = 0; Idx < Num; Idx++)
3236   Обновляет Total операцией += с Data[Idx]
3238 Возвращает Total
```

<a id="sym-208137"></a>

## UE::AnimDatabase::Math::ComputeMean

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3241 · function

```
void UE::AnimDatabase::Math::ComputeMean(float & OutMean,const TLearningArrayView<1,const float> Data)
```

AST · строки 3241–3252

```
3243 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMean)
3245 Объявляет — const int64 Num = Data.Num();
3247 Записывает в OutMean значение 0.0f
3248 Цикл — for (int64 Idx = 0; Idx < Num; Idx++)
3250   Обновляет OutMean операцией += с (Data[Idx] - OutMean) / (Idx + 1)
```

<a id="sym-208138"></a>

## UE::AnimDatabase::Math::ComputeMeanStd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3254 · function

```
void UE::AnimDatabase::Math::ComputeMeanStd(float & OutMean,float & OutStd,const TLearningArrayView<1,const float> Data)
```

AST · строки 3254–3269

```
3256 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStd)
3258 Объявляет — const int64 Num = Data.Num();
3260 Записывает в OutMean значение 0.0f
3261 Записывает в OutStd значение 0.0f
3262 Цикл — for (int64 Idx = 0; Idx < Num; Idx++)
3264   Обновляет OutStd операцией += с (((float)Idx / Num) / (Idx + 1)) * FMath::Square(Data[Idx] - OutMean)
3265   Обновляет OutMean операцией += с (Data[Idx] - OutMean) / (Idx + 1)
3268 Записывает в OutStd значение FMath::Sqrt(OutStd)
```

<a id="sym-208139"></a>

## UE::AnimDatabase::Math::ComputeMean

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3271 · function

```
void UE::AnimDatabase::Math::ComputeMean(const TLearningArrayView<1,float> OutMean,const TLearningArrayView<2,const float> Data)
```

AST · строки 3271–3304

```
3275 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMean)
3277 Объявляет — const int64 SampleNum = Data.Num<0>();
3278 Объявляет — const int64 DimNum = Data.Num<1>();
3280 Вызывает check(OutMean.Num() == DimNum)
3282 Если (UE_ANIMDATABASE_ISPC && SampleNum * DimNum * sizeof(float) < MAX_int32)
3284   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3285     Вызывает ispc::AnimDatabaseComputeMean( OutMean.GetData(), Data.GetData(), SampleNum, DimNum)
3292 Иначе
3294   Вызывает Learning::Array::Zero(OutMean)
3296   Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
3298     Цикл — for (int64 DimIdx = 0; DimIdx < DimNum; DimIdx++)
3300       Обновляет OutMean[DimIdx] операцией += с (Data[SampleIdx][DimIdx] - OutMean[DimIdx]) / (SampleIdx + 1)
```

<a id="sym-208140"></a>

## UE::AnimDatabase::Math::ComputeMeanStd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3306 · function

```
void UE::AnimDatabase::Math::ComputeMeanStd(const TLearningArrayView<1,float> OutMean,const TLearningArrayView<1,float> OutStd,const TLearningArrayView<2,const float> Data)
```

AST · строки 3306–3312

```
3311 Вызывает ComputeMeanStd(OutMean, OutStd, Data, 0, Data.Num<1>())
```

<a id="sym-208141"></a>

## UE::AnimDatabase::Math::ComputeMeanStd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3314 · function

```
void UE::AnimDatabase::Math::ComputeMeanStd(const TLearningArrayView<1,float> OutMean,const TLearningArrayView<1,float> OutStd,const TLearningArrayView<2,const float> Data,const int32 ColSliceStart,const int32 ColSliceNum)
```

AST · строки 3314–3362

```
3321 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStd)
3323 Объявляет — const int64 SampleNum = Data.Num<0>();
3324 Объявляет — const int64 DimNum = Data.Num<1>();
3326 Вызывает check(OutMean.Num() == DimNum)
3327 Вызывает check(OutStd.Num() == DimNum)
3328 Вызывает check(ColSliceStart >= 0 && ColSliceNum >= 0 && ColSliceStart + ColSliceNum <= DimNum)
3330 Если (UE_ANIMDATABASE_ISPC && SampleNum * DimNum * sizeof(float) < MAX_int32)
3332   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3333     Вызывает ispc::AnimDatabaseComputeMeanStd( OutMean.GetData(), OutStd.GetData(), Data.GetData(), SampleNum, DimNum, ColSliceStart, ColSliceNum)
3343 Иначе
3345   Вызывает Learning::Array::Zero(OutMean.Slice(ColSliceStart, ColSliceNum))
3346   Вызывает Learning::Array::Zero(OutStd.Slice(ColSliceStart, ColSliceNum))
3348   Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
3350     Цикл — for (int64 DimIdx = ColSliceStart; DimIdx < ColSliceStart + ColSliceNum; DimIdx++)
3352       Обновляет OutStd[DimIdx] операцией += с (((float)SampleIdx / SampleNum) / (SampleIdx + 1)) * FMath::Square(Data[SampleIdx][DimIdx] - OutMean[DimIdx])
3353       Обновляет OutMean[DimIdx] операцией += с (Data[SampleIdx][DimIdx] - OutMean[DimIdx]) / (SampleIdx + 1)
3357   Цикл — for (int64 DimIdx = ColSliceStart; DimIdx < ColSliceStart + ColSliceNum; DimIdx++)
3359     Записывает в OutStd[DimIdx] значение FMath::Sqrt(OutStd[DimIdx])
```

<a id="sym-208142"></a>

## UE::AnimDatabase::Math::ComputeMeanStdMasked

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3364 · function

```
void UE::AnimDatabase::Math::ComputeMeanStdMasked(const TLearningArrayView<1,float> OutMean,const TLearningArrayView<1,float> OutStd,const TLearningArrayView<2,const float> Data,const TLearningArrayView<1,const bool> Mask,const int32 ColSliceStart,const int32 ColSliceNum)
```

AST · строки 3364–3413

```
3372 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStdMasked)
3374 Объявляет — const int64 SampleNum = Data.Num<0>();
3375 Объявляет — const int64 DimNum = Data.Num<1>();
3377 Вызывает check(OutMean.Num() == DimNum)
3378 Вызывает check(OutStd.Num() == DimNum)
3379 Вызывает check(ColSliceStart >= 0 && ColSliceNum >= 0 && ColSliceStart + ColSliceNum <= DimNum)
3380 Вызывает check(Mask.Num() == SampleNum)
3382 Вызывает Learning::Array::Zero(OutMean.Slice(ColSliceStart, ColSliceNum))
3383 Вызывает Learning::Array::Zero(OutStd.Slice(ColSliceStart, ColSliceNum))
3385 Объявляет — int64 MaskedNum = 0;
3386 Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
3388   Обновляет MaskedNum операцией += с Mask[SampleIdx] ? 1 : 0
3391 Если (MaskedNum == 0)
3391   Завершает вызов без значения
3393 Объявляет — int64 MaskedIdx = 0;
3394 Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
3396   Если (Mask[SampleIdx])
3398     Цикл — for (int64 DimIdx = ColSliceStart; DimIdx < ColSliceStart + ColSliceNum; DimIdx++)
3400       Обновляет OutStd[DimIdx] операцией += с (((float)MaskedIdx / MaskedNum) / (MaskedIdx + 1)) * FMath::Square(Data[SampleIdx][DimIdx] - OutMean[DimIdx])
3401       Обновляет OutMean[DimIdx] операцией += с (Data[SampleIdx][DimIdx] - OutMean[DimIdx]) / (MaskedIdx + 1)
3403     Операция — MaskedIdx++
3407 Вызывает check(MaskedIdx == MaskedNum)
3409 Цикл — for (int64 DimIdx = ColSliceStart; DimIdx < ColSliceStart + ColSliceNum; DimIdx++)
3411   Записывает в OutStd[DimIdx] значение FMath::Sqrt(OutStd[DimIdx])
```

<a id="sym-208143"></a>

## UE::AnimDatabase::Math::ComputeMeanStd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3415 · function

```
void UE::AnimDatabase::Math::ComputeMeanStd(FVector3f & OutMean,FVector3f & OutStd,const TLearningArrayView<1,const FVector3f> Data)
```

AST · строки 3415–3449

```
3420 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStd)
3422 Объявляет — const int64 Num = Data.Num();
3424 Если (UE_ANIMDATABASE_ISPC && Data.NumBytes() < MAX_int32)
3426   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3427     Вызывает ispc::AnimDatabaseComputeMeanStd( (float*)&OutMean, (float*)&OutStd, (const float*)Data.GetData(), Num, 3, 0, 3)
3437 Иначе
3439   Записывает в OutMean значение FVector3f::ZeroVector
3440   Записывает в OutStd значение FVector3f::ZeroVector
3441   Цикл — for (int64 Idx = 0; Idx < Num; Idx++)
3443     Обновляет OutStd операцией += с (((float)Idx / Num) / (Idx + 1)) * FMath::Square(Data[Idx] - OutMean)
3444     Обновляет OutMean операцией += с (Data[Idx] - OutMean) / (Idx + 1)
3447   Записывает в OutStd значение VectorSqrt(OutStd)
```

<a id="sym-208144"></a>

## UE::AnimDatabase::Math::ComputeLocalMeanStd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3451 · function

```
void UE::AnimDatabase::Math::ComputeLocalMeanStd(FVector3f & OutMean,FVector3f & OutStd,const TLearningArrayView<1,const FVector3f> Data,const TLearningArrayView<1,const FQuat4f> Reference)
```

AST · строки 3451–3470

```
3457 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeLocalMeanStd)
3459 Объявляет — const int64 Num = Data.Num();
3461 Записывает в OutMean значение FVector3f::ZeroVector
3462 Записывает в OutStd значение FVector3f::ZeroVector
3463 Цикл — for (int64 Idx = 0; Idx < Num; Idx++)
3465   Обновляет OutStd операцией += с (((float)Idx / Num) / (Idx + 1)) * FMath::Square(Reference[Idx].UnrotateVector(Data[Idx]) - OutMean)
3466   Обновляет OutMean операцией += с (Reference[Idx].UnrotateVector(Data[Idx]) - OutMean) / (Idx + 1)
3469 Записывает в OutStd значение VectorSqrt(OutStd)
```

<a id="sym-208145"></a>

## UE::AnimDatabase::Math::ComputeMeanStdOfLog

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3472 · function

```
void UE::AnimDatabase::Math::ComputeMeanStdOfLog(FVector3f & OutMeanLog,FVector3f & OutStdLog,const TLearningArrayView<1,const FVector3f> Data)
```

AST · строки 3472–3505

```
3477 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStdOfLog)
3479 Объявляет — const int64 Num = Data.Num();
3481 Если (UE_ANIMDATABASE_ISPC && Data.NumBytes() < MAX_int32)
3483   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3484     Вызывает ispc::AnimDatabaseComputeMeanStdOfLog( (float*)&OutMeanLog, (float*)&OutStdLog, (const float*)Data.GetData(), Num, 3)
3492 Иначе
3494   Записывает в OutMeanLog значение FVector3f::ZeroVector
3495   Записывает в OutStdLog значение FVector3f::ZeroVector
3496   Цикл — for (int64 Idx = 0; Idx < Num; Idx++)
3498     Обновляет OutStdLog операцией += с (((float)Idx / Num) / (Idx + 1)) * FMath::Square(VectorLogSafe(Data[Idx]) - OutMeanLog)
3499     Обновляет OutMeanLog операцией += с (VectorLogSafe(Data[Idx]) - OutMeanLog) / (Idx + 1)
3502   Записывает в OutMeanLog значение VectorExp(OutMeanLog)
3503   Записывает в OutStdLog значение VectorSqrt(OutStdLog)
```

<a id="sym-208146"></a>

## UE::AnimDatabase::Math::ComputeMeanStd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3507 · function

```
void UE::AnimDatabase::Math::ComputeMeanStd(const TLearningArrayView<1,FVector3f> OutMeans,const TLearningArrayView<1,FVector3f> OutStds,const TLearningArrayView<2,const FVector3f> Vectors)
```

AST · строки 3507–3554

```
3512 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStd)
3514 Объявляет — const int64 RowNum = Vectors.Num<0>();
3515 Объявляет — const int64 ColNum = Vectors.Num<1>();
3516 Вызывает check(RowNum > 0)
3518 Если (UE_ANIMDATABASE_ISPC && Vectors.NumBytes() < MAX_int32)
3520   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3521     Вызывает ispc::AnimDatabaseComputeMeanStd( (float*)OutMeans.GetData(), (float*)OutStds.GetData(), (const float*)Vectors.GetData(), RowNum, ColNum * 3, 0, ColNum * 3)
3531 Иначе
3533   Вызывает Learning::Array::Zero(OutMeans)
3534   Вызывает Learning::Array::Zero(OutStds)
3536   Цикл — for (int64 RowIdx = 0; RowIdx < RowNum; RowIdx++)
3538     Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3540       Обновляет OutStds[ColIdx] операцией += с (((float)RowIdx / RowNum) / (RowIdx + 1)) * FMath::Square(Vectors[RowIdx][ColIdx] - OutMeans[ColIdx])
3543     Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3545       Обновляет OutMeans[ColIdx] операцией += с (Vectors[RowIdx][ColIdx] - OutMeans[ColIdx]) / (RowIdx + 1)
3549   Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3551     Записывает в OutStds[ColIdx] значение VectorSqrt(OutStds[ColIdx])
```

<a id="sym-208147"></a>

## UE::AnimDatabase::Math::ComputeMeanStdOfLog

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3556 · function

```
void UE::AnimDatabase::Math::ComputeMeanStdOfLog(const TLearningArrayView<1,FVector3f> OutMeanLogs,const TLearningArrayView<1,FVector3f> OutStdLogs,const TLearningArrayView<2,const FVector3f> Vectors)
```

AST · строки 3556–3602

```
3561 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStdOfLog)
3563 Объявляет — const int64 RowNum = Vectors.Num<0>();
3564 Объявляет — const int64 ColNum = Vectors.Num<1>();
3565 Вызывает check(RowNum > 0)
3567 Если (UE_ANIMDATABASE_ISPC && Vectors.NumBytes() < MAX_int32)
3569   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3570     Вызывает ispc::AnimDatabaseComputeMeanStdOfLog( (float*)OutMeanLogs.GetData(), (float*)OutStdLogs.GetData(), (const float*)Vectors.GetData(), RowNum, ColNum * 3)
3578 Иначе
3580   Вызывает Learning::Array::Zero(OutMeanLogs)
3581   Вызывает Learning::Array::Zero(OutStdLogs)
3583   Цикл — for (int64 RowIdx = 0; RowIdx < RowNum; RowIdx++)
3585     Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3587       Обновляет OutStdLogs[ColIdx] операцией += с (((float)RowIdx / RowNum) / (RowIdx + 1)) * FMath::Square(VectorLogSafe(Vectors[RowIdx][ColIdx]) - OutMeanLogs[ColIdx])
3590     Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3592       Обновляет OutMeanLogs[ColIdx] операцией += с (VectorLogSafe(Vectors[RowIdx][ColIdx]) - OutMeanLogs[ColIdx]) / (RowIdx + 1)
3596   Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3598     Записывает в OutMeanLogs[ColIdx] значение VectorExp(OutMeanLogs[ColIdx])
3599     Записывает в OutStdLogs[ColIdx] значение VectorSqrt(OutStdLogs[ColIdx])
```

<a id="sym-208148"></a>

## UE::AnimDatabase::Math::DominantEigenVector

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3604 · function

```
FVector4f UE::AnimDatabase::Math::DominantEigenVector(const FMatrix44f & A,const FVector4f V0)
```

AST · строки 3604–3621

```
3609 Объявляет — FVector4f V = V0;
3611 Цикл — for (int32 Iteration = 0; Iteration < 20; Iteration++)
3614   Объявляет — const FVector4f Av = A.TransformFVector4(V);
3617   Записывает в V значение VectorNormalize(Av)
3620 Возвращает V
```

<a id="sym-208149"></a>

## UE::AnimDatabase::Math::ComputeMeanStd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3623 · function

```
void UE::AnimDatabase::Math::ComputeMeanStd(const TLearningArrayView<1,FQuat4f> OutMeans,const TLearningArrayView<1,FMatrix44f> OutAccum,const TLearningArrayView<1,FVector3f> OutStds,const TLearningArrayView<2,const FQuat4f> Rotations)
```

AST · строки 3623–3686

```
3629 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStd)
3631 Объявляет — const int64 RowNum = Rotations.Num<0>();
3632 Объявляет — const int64 ColNum = Rotations.Num<1>();
3633 Вызывает check(RowNum > 0)
3635 Вызывает Learning::Array::Zero(OutAccum)
3636 Цикл — for (int64 RowIdx = 0; RowIdx < RowNum; RowIdx++)
3638   Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3640     Объявляет — const FQuat4f Q = Rotations[RowIdx][ColIdx];
3644     Обновляет OutAccum[ColIdx].M[0][0] операцией += с ((Q.X * Q.X) - OutAccum[ColIdx].M[0][0]) / (RowIdx + 1)
3645     Обновляет OutAccum[ColIdx].M[0][1] операцией += с ((Q.X * Q.Y) - OutAccum[ColIdx].M[0][1]) / (RowIdx + 1)
3646     Обновляет OutAccum[ColIdx].M[0][2] операцией += с ((Q.X * Q.Z) - OutAccum[ColIdx].M[0][2]) / (RowIdx + 1)
3647     Обновляет OutAccum[ColIdx].M[0][3] операцией += с ((Q.X * Q.W) - OutAccum[ColIdx].M[0][3]) / (RowIdx + 1)
3649     Обновляет OutAccum[ColIdx].M[1][0] операцией += с ((Q.Y * Q.X) - OutAccum[ColIdx].M[1][0]) / (RowIdx + 1)
3650     Обновляет OutAccum[ColIdx].M[1][1] операцией += с ((Q.Y * Q.Y) - OutAccum[ColIdx].M[1][1]) / (RowIdx + 1)
3651     Обновляет OutAccum[ColIdx].M[1][2] операцией += с ((Q.Y * Q.Z) - OutAccum[ColIdx].M[1][2]) / (RowIdx + 1)
3652     Обновляет OutAccum[ColIdx].M[1][3] операцией += с ((Q.Y * Q.W) - OutAccum[ColIdx].M[1][3]) / (RowIdx + 1)
3654     Обновляет OutAccum[ColIdx].M[2][0] операцией += с ((Q.Z * Q.X) - OutAccum[ColIdx].M[2][0]) / (RowIdx + 1)
3655     Обновляет OutAccum[ColIdx].M[2][1] операцией += с ((Q.Z * Q.Y) - OutAccum[ColIdx].M[2][1]) / (RowIdx + 1)
3656     Обновляет OutAccum[ColIdx].M[2][2] операцией += с ((Q.Z * Q.Z) - OutAccum[ColIdx].M[2][2]) / (RowIdx + 1)
3657     Обновляет OutAccum[ColIdx].M[2][3] операцией += с ((Q.Z * Q.W) - OutAccum[ColIdx].M[2][3]) / (RowIdx + 1)
3659     Обновляет OutAccum[ColIdx].M[3][0] операцией += с ((Q.W * Q.X) - OutAccum[ColIdx].M[3][0]) / (RowIdx + 1)
3660     Обновляет OutAccum[ColIdx].M[3][1] операцией += с ((Q.W * Q.Y) - OutAccum[ColIdx].M[3][1]) / (RowIdx + 1)
3661     Обновляет OutAccum[ColIdx].M[3][2] операцией += с ((Q.W * Q.Z) - OutAccum[ColIdx].M[3][2]) / (RowIdx + 1)
3662     Обновляет OutAccum[ColIdx].M[3][3] операцией += с ((Q.W * Q.W) - OutAccum[ColIdx].M[3][3]) / (RowIdx + 1)
3666 Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3668   Объявляет — const FVector4f AverageQuat = DominantEigenVector(OutAccum[ColIdx], FVector4f(0.0f, 0.0f, 0.0f, 1.0f) );
3669   Записывает в OutMeans[ColIdx] значение FQuat4f(AverageQuat.X, AverageQuat.Y, AverageQuat.Z, AverageQuat.W)
3672 Вызывает Learning::Array::Zero(OutStds)
3673 Цикл — for (int64 RowIdx = 0; RowIdx < RowNum; RowIdx++)
3675   Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3677     Объявляет — const FQuat4f Diff = (Rotations[RowIdx][ColIdx] * OutMeans[ColIdx].Inverse()).GetShortestArcWith(FQuat4f::Identity);
3678     Обновляет OutStds[ColIdx] операцией += с FMath::Square(Diff.ToRotationVector()) / RowNum
3682 Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3684   Записывает в OutStds[ColIdx] значение VectorSqrt(OutStds[ColIdx])
```

<a id="sym-208150"></a>

## UE::AnimDatabase::Math::ComputeMeanStdWithReference

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3688 · function

```
void UE::AnimDatabase::Math::ComputeMeanStdWithReference(FQuat4f & OutMean,FVector3f & OutStd,const TLearningArrayView<1,const FQuat4f> Rotations,const FQuat4f Reference)
```

AST · строки 3688–3755

```
3694 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStdWithReference)
3696 Объявляет — const int64 Num = Rotations.Num<0>();
3697 Вызывает check(Num > 0)
3699 Если (UE_ANIMDATABASE_ISPC && Rotations.NumBytes() < MAX_int32)
3701   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3702     Вызывает ispc::AnimDatabaseComputeMeanStdWithReference1D( (float*)&OutMean, (float*)&OutStd, (const float*)Rotations.GetData(), (const float*)&Reference, Num)
3710 Иначе
3712   Объявляет — FMatrix44f Accum;
3713   Вызывает FMemory::Memzero(Accum)
3715   Цикл — for (int64 Idx = 0; Idx < Num; Idx++)
3717     Объявляет — const FQuat4f Q = Rotations[Idx];
3721     Обновляет Accum.M[0][0] операцией += с ((Q.X * Q.X) - Accum.M[0][0]) / (Idx + 1)
3722     Обновляет Accum.M[0][1] операцией += с ((Q.X * Q.Y) - Accum.M[0][1]) / (Idx + 1)
3723     Обновляет Accum.M[0][2] операцией += с ((Q.X * Q.Z) - Accum.M[0][2]) / (Idx + 1)
3724     Обновляет Accum.M[0][3] операцией += с ((Q.X * Q.W) - Accum.M[0][3]) / (Idx + 1)
3726     Обновляет Accum.M[1][0] операцией += с ((Q.Y * Q.X) - Accum.M[1][0]) / (Idx + 1)
3727     Обновляет Accum.M[1][1] операцией += с ((Q.Y * Q.Y) - Accum.M[1][1]) / (Idx + 1)
3728     Обновляет Accum.M[1][2] операцией += с ((Q.Y * Q.Z) - Accum.M[1][2]) / (Idx + 1)
3729     Обновляет Accum.M[1][3] операцией += с ((Q.Y * Q.W) - Accum.M[1][3]) / (Idx + 1)
3731     Обновляет Accum.M[2][0] операцией += с ((Q.Z * Q.X) - Accum.M[2][0]) / (Idx + 1)
3732     Обновляет Accum.M[2][1] операцией += с ((Q.Z * Q.Y) - Accum.M[2][1]) / (Idx + 1)
3733     Обновляет Accum.M[2][2] операцией += с ((Q.Z * Q.Z) - Accum.M[2][2]) / (Idx + 1)
3734     Обновляет Accum.M[2][3] операцией += с ((Q.Z * Q.W) - Accum.M[2][3]) / (Idx + 1)
3736     Обновляет Accum.M[3][0] операцией += с ((Q.W * Q.X) - Accum.M[3][0]) / (Idx + 1)
3737     Обновляет Accum.M[3][1] операцией += с ((Q.W * Q.Y) - Accum.M[3][1]) / (Idx + 1)
3738     Обновляет Accum.M[3][2] операцией += с ((Q.W * Q.Z) - Accum.M[3][2]) / (Idx + 1)
3739     Обновляет Accum.M[3][3] операцией += с ((Q.W * Q.W) - Accum.M[3][3]) / (Idx + 1)
3742   Объявляет — const FQuat4f R = Reference;
3743   Объявляет — const FVector4f AverageQuat = DominantEigenVector(Accum, FVector4f(R.X, R.Y, R.Z, R.W) );
3744   Записывает в OutMean значение FQuat4f(AverageQuat.X, AverageQuat.Y, AverageQuat.Z, AverageQuat.W)
3746   Записывает в OutStd значение FVector3f::ZeroVector
3747   Цикл — for (int64 Idx = 0; Idx < Num; Idx++)
3749     Объявляет — const FQuat4f Diff = (Rotations[Idx] * OutMean.Inverse()).GetShortestArcWith(FQuat4f::Identity);
3750     Обновляет OutStd операцией += с FMath::Square(Diff.ToRotationVector()) / Num
3753   Записывает в OutStd значение VectorSqrt(OutStd)
```

<a id="sym-208151"></a>

## UE::AnimDatabase::Math::ComputeMeanStdWithReference

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3757 · function

```
void UE::AnimDatabase::Math::ComputeMeanStdWithReference(const TLearningArrayView<1,FQuat4f> OutMeans,const TLearningArrayView<1,FMatrix44f> OutAccum,const TLearningArrayView<1,FVector3f> OutStds,const TLearningArrayView<2,const FQuat4f> Rotations,const TLearningArrayView<1,const FQuat4f> Reference)
```

AST · строки 3757–3836

```
3764 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStdWithReference)
3766 Объявляет — const int64 RowNum = Rotations.Num<0>();
3767 Объявляет — const int64 ColNum = Rotations.Num<1>();
3768 Вызывает check(RowNum > 0)
3770 Если (UE_ANIMDATABASE_ISPC && Rotations.NumBytes() < MAX_int32)
3772   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3773     Вызывает ispc::AnimDatabaseComputeMeanStdWithReference( (float*)OutMeans.GetData(), (float*)OutAccum.GetData(), (float*)OutStds.GetData(), (const float*)Rotations.GetData(), (const float*)Reference.GetData(), RowNum, ColNum)
3783 Иначе
3785   Вызывает Learning::Array::Zero(OutAccum)
3786   Цикл — for (int64 RowIdx = 0; RowIdx < RowNum; RowIdx++)
3788     Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3790       Объявляет — const FQuat4f Q = Rotations[RowIdx][ColIdx];
3792       Обновляет OutAccum[ColIdx].M[0][0] операцией += с ((Q.X * Q.X) - OutAccum[ColIdx].M[0][0]) / (RowIdx + 1)
3793       Обновляет OutAccum[ColIdx].M[0][1] операцией += с ((Q.X * Q.Y) - OutAccum[ColIdx].M[0][1]) / (RowIdx + 1)
3794       Обновляет OutAccum[ColIdx].M[0][2] операцией += с ((Q.X * Q.Z) - OutAccum[ColIdx].M[0][2]) / (RowIdx + 1)
3795       Обновляет OutAccum[ColIdx].M[0][3] операцией += с ((Q.X * Q.W) - OutAccum[ColIdx].M[0][3]) / (RowIdx + 1)
3797       Обновляет OutAccum[ColIdx].M[1][0] операцией += с ((Q.Y * Q.X) - OutAccum[ColIdx].M[1][0]) / (RowIdx + 1)
3798       Обновляет OutAccum[ColIdx].M[1][1] операцией += с ((Q.Y * Q.Y) - OutAccum[ColIdx].M[1][1]) / (RowIdx + 1)
3799       Обновляет OutAccum[ColIdx].M[1][2] операцией += с ((Q.Y * Q.Z) - OutAccum[ColIdx].M[1][2]) / (RowIdx + 1)
3800       Обновляет OutAccum[ColIdx].M[1][3] операцией += с ((Q.Y * Q.W) - OutAccum[ColIdx].M[1][3]) / (RowIdx + 1)
3802       Обновляет OutAccum[ColIdx].M[2][0] операцией += с ((Q.Z * Q.X) - OutAccum[ColIdx].M[2][0]) / (RowIdx + 1)
3803       Обновляет OutAccum[ColIdx].M[2][1] операцией += с ((Q.Z * Q.Y) - OutAccum[ColIdx].M[2][1]) / (RowIdx + 1)
3804       Обновляет OutAccum[ColIdx].M[2][2] операцией += с ((Q.Z * Q.Z) - OutAccum[ColIdx].M[2][2]) / (RowIdx + 1)
3805       Обновляет OutAccum[ColIdx].M[2][3] операцией += с ((Q.Z * Q.W) - OutAccum[ColIdx].M[2][3]) / (RowIdx + 1)
3807       Обновляет OutAccum[ColIdx].M[3][0] операцией += с ((Q.W * Q.X) - OutAccum[ColIdx].M[3][0]) / (RowIdx + 1)
3808       Обновляет OutAccum[ColIdx].M[3][1] операцией += с ((Q.W * Q.Y) - OutAccum[ColIdx].M[3][1]) / (RowIdx + 1)
3809       Обновляет OutAccum[ColIdx].M[3][2] операцией += с ((Q.W * Q.Z) - OutAccum[ColIdx].M[3][2]) / (RowIdx + 1)
3810       Обновляет OutAccum[ColIdx].M[3][3] операцией += с ((Q.W * Q.W) - OutAccum[ColIdx].M[3][3]) / (RowIdx + 1)
3814   Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3816     Объявляет — const FQuat4f R = Reference[ColIdx];
3817     Объявляет — const FVector4f AverageQuat = DominantEigenVector(OutAccum[ColIdx], FVector4f(R.X, R.Y, R.Z, R.W) );
3818     Записывает в OutMeans[ColIdx] значение FQuat4f(AverageQuat.X, AverageQuat.Y, AverageQuat.Z, AverageQuat.W)
3821   Вызывает Learning::Array::Zero(OutStds)
3822   Цикл — for (int64 RowIdx = 0; RowIdx < RowNum; RowIdx++)
3824     Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3826       Объявляет — const FQuat4f Diff = (Rotations[RowIdx][ColIdx] * OutMeans[ColIdx].Inverse()).GetShortestArcWith(FQuat4f::Identity);
3827       Обновляет OutStds[ColIdx] операцией += с FMath::Square(Diff.ToRotationVector()) / RowNum
3831   Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3833     Записывает в OutStds[ColIdx] значение VectorSqrt(OutStds[ColIdx])
```

<a id="sym-208152"></a>

## UE::AnimDatabase::Math::ComputeMeanStdAroundReference

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3838 · function

```
void UE::AnimDatabase::Math::ComputeMeanStdAroundReference(const TLearningArrayView<1,FQuat4f> OutMeans,const TLearningArrayView<1,FVector3f> OutStds,const TLearningArrayView<2,const FQuat4f> Rotations,const TLearningArrayView<1,const FQuat4f> Reference)
```

AST · строки 3838–3879

```
3844 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMeanStdAroundReference)
3846 Объявляет — const int64 RowNum = Rotations.Num<0>();
3847 Объявляет — const int64 ColNum = Rotations.Num<1>();
3848 Вызывает check(RowNum > 0)
3850 Вызывает Learning::Array::Zero(OutMeans)
3851 Цикл — for (int64 RowIdx = 0; RowIdx < RowNum; RowIdx++)
3853   Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3855     Объявляет — const FQuat4f Q = (Reference[ColIdx].Inverse() * Rotations[RowIdx][ColIdx]).GetShortestArcWith(FQuat4f::Identity);
3856     Обновляет OutMeans[ColIdx] операцией += с (Q - OutMeans[ColIdx]) / (float)(RowIdx + 1)
3860 Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3862   Записывает в OutMeans[ColIdx] значение Reference[ColIdx] * OutMeans[ColIdx].GetNormalized()
3865 Вызывает Learning::Array::Zero(OutStds)
3866 Цикл — for (int64 RowIdx = 0; RowIdx < RowNum; RowIdx++)
3868   Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3870     Объявляет — const FQuat4f Diff = (Rotations[RowIdx][ColIdx] * OutMeans[ColIdx].Inverse()).GetShortestArcWith(FQuat4f::Identity);
3871     Обновляет OutStds[ColIdx] операцией += с FMath::Square(Diff.ToRotationVector()) / RowNum
3875 Цикл — for (int64 ColIdx = 0; ColIdx < ColNum; ColIdx++)
3877   Записывает в OutStds[ColIdx] значение VectorSqrt(OutStds[ColIdx])
```

<a id="sym-208153"></a>

## UE::AnimDatabase::Math::ComputeMinMax

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3881 · function

```
void UE::AnimDatabase::Math::ComputeMinMax(float & OutMin,float & OutMax,const TLearningArrayView<1,const float> Data)
```

AST · строки 3881–3898

```
3886 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMinMax)
3888 Объявляет — const int64 SampleNum = Data.Num<0>();
3890 Записывает в OutMin значение +UE_MAX_FLT
3891 Записывает в OutMax значение -UE_MAX_FLT
3893 Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
3895   Записывает в OutMin значение FMath::Min(OutMin, Data[SampleIdx])
3896   Записывает в OutMax значение FMath::Max(OutMax, Data[SampleIdx])
```

<a id="sym-208154"></a>

## UE::AnimDatabase::Math::ComputeMinMax

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3900 · function

```
void UE::AnimDatabase::Math::ComputeMinMax(const TLearningArrayView<1,float> OutMin,const TLearningArrayView<1,float> OutMax,const TLearningArrayView<2,const float> Data)
```

AST · строки 3900–3906

```
3905 Вызывает ComputeMinMax(OutMin, OutMax, Data, 0, Data.Num<1>())
```

<a id="sym-208155"></a>

## UE::AnimDatabase::Math::ComputeMinMax

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3908 · function

```
void UE::AnimDatabase::Math::ComputeMinMax(const TLearningArrayView<1,float> OutMin,const TLearningArrayView<1,float> OutMax,const TLearningArrayView<2,const float> Data,const int32 ColSliceStart,const int32 ColSliceNum)
```

AST · строки 3908–3951

```
3915 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMinMax)
3917 Объявляет — const int64 SampleNum = Data.Num<0>();
3918 Объявляет — const int64 DimNum = Data.Num<1>();
3920 Вызывает check(OutMin.Num() == DimNum)
3921 Вызывает check(OutMax.Num() == DimNum)
3922 Вызывает check(ColSliceStart >= 0 && ColSliceNum >= 0 && ColSliceStart + ColSliceNum <= DimNum)
3924 Если (UE_ANIMDATABASE_ISPC && Data.NumBytes() < MAX_int32)
3926   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3927     Вызывает ispc::AnimDatabaseComputeMinMax( OutMin.GetData(), OutMax.GetData(), Data.GetData(), SampleNum, DimNum, ColSliceStart, ColSliceNum)
3937 Иначе
3939   Вызывает Learning::Array::Set(OutMin.Slice(ColSliceStart, ColSliceNum), +UE_MAX_FLT)
3940   Вызывает Learning::Array::Set(OutMax.Slice(ColSliceStart, ColSliceNum), -UE_MAX_FLT)
3942   Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
3944     Цикл — for (int64 DimIdx = ColSliceStart; DimIdx < ColSliceStart + ColSliceNum; DimIdx++)
3946       Записывает в OutMin[DimIdx] значение FMath::Min(OutMin[DimIdx], Data[SampleIdx][DimIdx])
3947       Записывает в OutMax[DimIdx] значение FMath::Max(OutMax[DimIdx], Data[SampleIdx][DimIdx])
```

<a id="sym-208156"></a>

## UE::AnimDatabase::Math::ComputeMaskedMinMax

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3953 · function

```
void UE::AnimDatabase::Math::ComputeMaskedMinMax(const TLearningArrayView<1,float> OutMin,const TLearningArrayView<1,float> OutMax,const TLearningArrayView<2,const float> Data,const TLearningArrayView<2,const bool> Mask)
```

AST · строки 3953–3983

```
3959 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::AnimDatabase::Math::ComputeMaskedMinMax)
3961 Объявляет — const int64 SampleNum = Data.Num<0>();
3962 Объявляет — const int64 DimNum = Data.Num<1>();
3964 Вызывает check(OutMin.Num() == DimNum)
3965 Вызывает check(OutMax.Num() == DimNum)
3966 Вызывает check(Mask.Num<0>() == SampleNum)
3967 Вызывает check(Mask.Num<1>() == DimNum)
3969 Вызывает Learning::Array::Set(OutMin, +UE_MAX_FLT)
3970 Вызывает Learning::Array::Set(OutMax, -UE_MAX_FLT)
3972 Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
3974   Цикл — for (int64 DimIdx = 0; DimIdx < DimNum; DimIdx++)
3976     Если (Mask[SampleIdx][DimIdx])
3978       Записывает в OutMin[DimIdx] значение FMath::Min(OutMin[DimIdx], Data[SampleIdx][DimIdx])
3979       Записывает в OutMax[DimIdx] значение FMath::Max(OutMax[DimIdx], Data[SampleIdx][DimIdx])
```

<a id="sym-208157"></a>

## UE::AnimDatabase::Math::ScaleInplace

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 3985 · function

```
void UE::AnimDatabase::Math::ScaleInplace(const TLearningArrayView<2,float> InOutData,const TLearningArrayView<1,const float> Scale)
```

AST · строки 3985–4014

```
3989 Объявляет — const int64 SampleNum = InOutData.Num<0>();
3990 Объявляет — const int64 DimNum = InOutData.Num<1>();
3992 Вызывает check(Scale.Num() == DimNum)
3994 Если (UE_ANIMDATABASE_ISPC && InOutData.NumBytes() < MAX_int32)
3996   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3997     Вызывает ispc::AnimDatabaseScaleInplace( InOutData.GetData(), Scale.GetData(), SampleNum, DimNum)
4004 Иначе
4006   Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
4008     Цикл — for (int64 DimIdx = 0; DimIdx < DimNum; DimIdx++)
4010       Записывает в InOutData[SampleIdx][DimIdx] значение InOutData[SampleIdx][DimIdx] * Scale[DimIdx]
```

<a id="sym-208158"></a>

## UE::AnimDatabase::Math::NormalizeInplace

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4016 · function

```
void UE::AnimDatabase::Math::NormalizeInplace(const TLearningArrayView<2,float> InOutData,const TLearningArrayView<1,const float> Mean,const TLearningArrayView<1,const float> Std,const float Eps)
```

AST · строки 4016–4050

```
4022 Объявляет — const int64 SampleNum = InOutData.Num<0>();
4023 Объявляет — const int64 DimNum = InOutData.Num<1>();
4025 Вызывает check(Mean.Num() == DimNum)
4026 Вызывает check(Std.Num() == DimNum)
4028 Если (UE_ANIMDATABASE_ISPC && InOutData.NumBytes() < MAX_int32)
4030   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
4031     Вызывает ispc::AnimDatabaseNormalizeInplace( InOutData.GetData(), Mean.GetData(), Std.GetData(), SampleNum, DimNum, Eps)
4040 Иначе
4042   Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
4044     Цикл — for (int64 DimIdx = 0; DimIdx < DimNum; DimIdx++)
4046       Записывает в InOutData[SampleIdx][DimIdx] значение (InOutData[SampleIdx][DimIdx] - Mean[DimIdx]) / FMath::Max(Std[DimIdx], Eps)
```

<a id="sym-208159"></a>

## UE::AnimDatabase::Math::NormalizeInplace

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4052 · function

```
void UE::AnimDatabase::Math::NormalizeInplace(const TLearningArrayView<2,float> InOutData,const TLearningArrayView<1,const float> Mean,const float Std,const float Eps)
```

AST · строки 4052–4085

```
4058 Объявляет — const int64 SampleNum = InOutData.Num<0>();
4059 Объявляет — const int64 DimNum = InOutData.Num<1>();
4061 Вызывает check(Mean.Num() == DimNum)
4063 Если (UE_ANIMDATABASE_ISPC && InOutData.NumBytes() < MAX_int32)
4065   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
4066     Вызывает ispc::AnimDatabaseNormalizeSingleScaleInplace( InOutData.GetData(), Mean.GetData(), Std, SampleNum, DimNum, Eps)
4075 Иначе
4077   Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
4079     Цикл — for (int64 DimIdx = 0; DimIdx < DimNum; DimIdx++)
4081       Записывает в InOutData[SampleIdx][DimIdx] значение (InOutData[SampleIdx][DimIdx] - Mean[DimIdx]) / FMath::Max(Std, Eps)
```

<a id="sym-208160"></a>

## UE::AnimDatabase::Math::DenormalizeInplace

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4087 · function

```
void UE::AnimDatabase::Math::DenormalizeInplace(const TLearningArrayView<2,float> InOutData,const TLearningArrayView<1,const float> Mean,const TLearningArrayView<1,const float> Std)
```

AST · строки 4087–4119

```
4092 Объявляет — const int64 SampleNum = InOutData.Num<0>();
4093 Объявляет — const int64 DimNum = InOutData.Num<1>();
4095 Вызывает check(Mean.Num() == DimNum)
4096 Вызывает check(Std.Num() == DimNum)
4098 Если (UE_ANIMDATABASE_ISPC && InOutData.NumBytes() < MAX_int32)
4100   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
4101     Вызывает ispc::AnimDatabaseDenormalizeInplace( InOutData.GetData(), Mean.GetData(), Std.GetData(), SampleNum, DimNum)
4109 Иначе
4111   Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
4113     Цикл — for (int64 DimIdx = 0; DimIdx < DimNum; DimIdx++)
4115       Записывает в InOutData[SampleIdx][DimIdx] значение InOutData[SampleIdx][DimIdx] * Std[DimIdx] + Mean[DimIdx]
```

<a id="sym-208161"></a>

## UE::AnimDatabase::Math::DenormalizeInplace

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4121 · function

```
void UE::AnimDatabase::Math::DenormalizeInplace(const TLearningArrayView<2,float> InOutData,const TLearningArrayView<1,const float> Mean,const float Std)
```

AST · строки 4121–4152

```
4126 Объявляет — const int64 SampleNum = InOutData.Num<0>();
4127 Объявляет — const int64 DimNum = InOutData.Num<1>();
4129 Вызывает check(Mean.Num() == DimNum)
4131 Если (UE_ANIMDATABASE_ISPC && InOutData.NumBytes() < MAX_int32)
4133   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
4134     Вызывает ispc::AnimDatabaseDenormalizeSingleScaleInplace( InOutData.GetData(), Mean.GetData(), Std, SampleNum, DimNum)
4142 Иначе
4144   Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
4146     Цикл — for (int64 DimIdx = 0; DimIdx < DimNum; DimIdx++)
4148       Записывает в InOutData[SampleIdx][DimIdx] значение InOutData[SampleIdx][DimIdx] * Std + Mean[DimIdx]
```

<a id="sym-208162"></a>

## UE::AnimDatabase::Math::ClampInplace

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4154 · function

```
void UE::AnimDatabase::Math::ClampInplace(const TLearningArrayView<2,float> InOutData,const TLearningArrayView<1,const float> Min,const TLearningArrayView<1,const float> Max)
```

AST · строки 4154–4186

```
4159 Объявляет — const int64 SampleNum = InOutData.Num<0>();
4160 Объявляет — const int64 DimNum = InOutData.Num<1>();
4162 Вызывает check(Min.Num() == DimNum)
4163 Вызывает check(Max.Num() == DimNum)
4165 Если (UE_ANIMDATABASE_ISPC && InOutData.NumBytes() < MAX_int32)
4167   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
4168     Вызывает ispc::AnimDatabaseClampInplace( InOutData.GetData(), Min.GetData(), Max.GetData(), SampleNum, DimNum)
4176 Иначе
4178   Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
4180     Цикл — for (int64 DimIdx = 0; DimIdx < DimNum; DimIdx++)
4182       Записывает в InOutData[SampleIdx][DimIdx] значение FMath::Clamp(InOutData[SampleIdx][DimIdx], Min[DimIdx], Max[DimIdx])
```

<a id="sym-208163"></a>

## UE::AnimDatabase::Math::MaskedClampInplace

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4188 · function

```
void UE::AnimDatabase::Math::MaskedClampInplace(const TLearningArrayView<2,float> InOutData,const TLearningArrayView<2,const bool> Mask,const TLearningArrayView<1,const float> Min,const TLearningArrayView<1,const float> Max)
```

AST · строки 4188–4212

```
4194 Объявляет — const int64 SampleNum = InOutData.Num<0>();
4195 Объявляет — const int64 DimNum = InOutData.Num<1>();
4197 Вызывает check(Min.Num() == DimNum)
4198 Вызывает check(Max.Num() == DimNum)
4199 Вызывает check(Mask.Num<0>() == SampleNum)
4200 Вызывает check(Mask.Num<1>() == DimNum)
4202 Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
4204   Цикл — for (int64 DimIdx = 0; DimIdx < DimNum; DimIdx++)
4206     Если (Mask[SampleIdx][DimIdx])
4208       Записывает в InOutData[SampleIdx][DimIdx] значение FMath::Clamp(InOutData[SampleIdx][DimIdx], Min[DimIdx], Max[DimIdx])
```

<a id="sym-208164"></a>

## UE::AnimDatabase::Math::ClampNormalizedInplace

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4214 · function

```
void UE::AnimDatabase::Math::ClampNormalizedInplace(const TLearningArrayView<2,float> InOutData,const TLearningArrayView<1,const float> Mean,const float Std,const TLearningArrayView<1,const float> Min,const TLearningArrayView<1,const float> Max)
```

AST · строки 4214–4253

```
4221 Объявляет — const int64 SampleNum = InOutData.Num<0>();
4222 Объявляет — const int64 DimNum = InOutData.Num<1>();
4223 Вызывает check(DimNum == Mean.Num())
4224 Вызывает check(DimNum == Min.Num())
4225 Вызывает check(DimNum == Max.Num())
4227 Если (UE_ANIMDATABASE_ISPC && InOutData.NumBytes() < MAX_int32)
4229   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
4230     Вызывает ispc::AnimDatabaseClampNormalizedSingleScaleInplace( InOutData.GetData(), Mean.GetData(), Std, Min.GetData(), Max.GetData(), SampleNum, DimNum)
4240 Иначе
4242   Цикл — for (int64 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
4244     Цикл — for (int64 DimIdx = 0; DimIdx < DimNum; DimIdx++)
4246       Записывает в InOutData[SampleIdx][DimIdx] значение FMath::Clamp( InOutData[SampleIdx][DimIdx], (Min[DimIdx] - Mean[DimIdx]) / FMath::Max(Std, UE_SMALL_NUMBER), (Max[DimIdx] - Mean[DimIdx]) / FMath::Max(Std, UE_SMALL_NUMBER))
```

<a id="sym-208165"></a>

## UE::AnimDatabase::Math::AnyBoneIndicesInvalid

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4255 · function

```
bool UE::AnimDatabase::Math::AnyBoneIndicesInvalid(const UE::Learning::FIndexSet Indices)
```

AST · строки 4255–4265

```
4257 Перебор — for (int32 Idx : Indices)
4259   Если (Idx == INDEX_NONE)
4261     Возвращает true
4264 Возвращает false
```

<a id="sym-208166"></a>

## UE::AnimDatabase::Math::BoneIndicesAreSortedAndUnique

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4267 · function

```
bool UE::AnimDatabase::Math::BoneIndicesAreSortedAndUnique(const UE::Learning::FIndexSet Indices)
```

AST · строки 4267–4275

```
4269 Объявляет — const int32 Num = Indices.Num();
4270 Цикл — for (int32 Idx = 0; Idx < Num - 1; Idx++)
4272   Если (Indices[Idx] >= Indices[Idx + 1])
4272     Возвращает false
4274 Возвращает true
```

<a id="sym-208167"></a>

## UE::AnimDatabase::Math::BoneAscendantsInclusiveNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4277 · function

```
int32 UE::AnimDatabase::Math::BoneAscendantsInclusiveNum(const int32 BoneIdx,const TLearningArrayView<1,const int32> BoneParents)
```

AST · строки 4277–4294

```
4281 Вызывает check(BoneIdx != INDEX_NONE)
4283 Объявляет — int32 Idx = BoneIdx;
4285 Объявляет — int32 Total = 0;
4286 Цикл с условием — while (BoneParents[Idx] != INDEX_NONE)
4288   Операция — Total++
4289   Записывает в Idx значение BoneParents[Idx]
4291 Операция — Total++
4293 Возвращает Total
```

<a id="sym-208168"></a>

## UE::AnimDatabase::Math::BoneAscendantsInclusive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4296 · function

```
void UE::AnimDatabase::Math::BoneAscendantsInclusive(const TLearningArrayView<1,int32> OutBoneAscendants,const int32 BoneIdx,const TLearningArrayView<1,const int32> BoneParents)
```

AST · строки 4296–4321

```
4301 Объявляет — int32 Idx = BoneIdx;
4303 Объявляет — int32 Total = 0;
4304 Записывает в OutBoneAscendants[Total] значение Idx
4305 Цикл с условием — while (BoneParents[Idx] != INDEX_NONE)
4307   Операция — Total++
4308   Записывает в Idx значение BoneParents[Idx]
4309   Записывает в OutBoneAscendants[Total] значение Idx
4311 Операция — Total++
4313 Вызывает check(Total == OutBoneAscendants.Num())
4315 Цикл — for (Idx = 0; Idx < Total / 2; Idx++)
4317   Вызывает Swap(OutBoneAscendants[Idx], OutBoneAscendants[Total - 1 - Idx])
4320 Вызывает check(BoneIndicesAreSortedAndUnique(OutBoneAscendants))
```

<a id="sym-208169"></a>

## UE::AnimDatabase::Math::BoneAscendantsInclusive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4323 · function

```
void UE::AnimDatabase::Math::BoneAscendantsInclusive(TArray<int32> & OutBoneAscendants,const int32 BoneIdx,const TLearningArrayView<1,const int32> BoneParents)
```

AST · строки 4323–4331

```
4329 Вызывает OutBoneAscendants.SetNumUninitialized(BoneAscendantsInclusiveNum(BoneIdx, BoneParents))
4330 Вызывает BoneAscendantsInclusive(MakeArrayView(OutBoneAscendants), BoneIdx, BoneParents)
```

<a id="sym-208170"></a>

## UE::AnimDatabase::Math::BoneUnionNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4333 · function

```
int32 UE::AnimDatabase::Math::BoneUnionNum(const UE::Learning::FIndexSet Lhs,const UE::Learning::FIndexSet Rhs)
```

AST · строки 4333–4371

```
4337 Вызывает check(BoneIndicesAreSortedAndUnique(Lhs))
4338 Вызывает check(BoneIndicesAreSortedAndUnique(Rhs))
4340 Объявляет — const int32 LhsNum = Lhs.Num();
4341 Объявляет — const int32 RhsNum = Rhs.Num();
4343 Объявляет — int32 Total = 0;
4344 Объявляет — int32 LhsIdx = 0;
4345 Объявляет — int32 RhsIdx = 0;
4347 Цикл с условием — while (LhsIdx < LhsNum && RhsIdx < RhsNum)
4349   Если (Lhs[LhsIdx] == Rhs[RhsIdx])
4351     Операция — Total++
4352     Операция — LhsIdx++
4353     Операция — RhsIdx++
4355   Иначе
4355     Если (Lhs[LhsIdx] < Rhs[RhsIdx])
4357       Операция — Total++
4358       Операция — LhsIdx++
4360     Иначе
4360       Если (Rhs[RhsIdx] < Lhs[LhsIdx])
4362         Операция — Total++
4363         Операция — RhsIdx++
4367 Обновляет Total операцией += с LhsNum - LhsIdx
4368 Обновляет Total операцией += с RhsNum - RhsIdx
4370 Возвращает Total
```

<a id="sym-208171"></a>

## UE::AnimDatabase::Math::BoneUnion

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4373 · function

```
void UE::AnimDatabase::Math::BoneUnion(const TLearningArrayView<1,int32> OutBoneUnion,const UE::Learning::FIndexSet Lhs,const UE::Learning::FIndexSet Rhs)
```

AST · строки 4373–4427

```
4378 Вызывает check(BoneIndicesAreSortedAndUnique(Lhs))
4379 Вызывает check(BoneIndicesAreSortedAndUnique(Rhs))
4381 Объявляет — const int32 LhsNum = Lhs.Num();
4382 Объявляет — const int32 RhsNum = Rhs.Num();
4384 Объявляет — int32 Total = 0;
4385 Объявляет — int32 LhsIdx = 0;
4386 Объявляет — int32 RhsIdx = 0;
4388 Цикл с условием — while (LhsIdx < LhsNum && RhsIdx < RhsNum)
4390   Если (Lhs[LhsIdx] == Rhs[RhsIdx])
4392     Записывает в OutBoneUnion[Total] значение Lhs[LhsIdx]
4393     Операция — Total++
4394     Операция — LhsIdx++
4395     Операция — RhsIdx++
4397   Иначе
4397     Если (Lhs[LhsIdx] < Rhs[RhsIdx])
4399       Записывает в OutBoneUnion[Total] значение Lhs[LhsIdx]
4400       Операция — Total++
4401       Операция — LhsIdx++
4403     Иначе
4403       Если (Rhs[RhsIdx] < Lhs[LhsIdx])
4405         Записывает в OutBoneUnion[Total] значение Rhs[RhsIdx]
4406         Операция — Total++
4407         Операция — RhsIdx++
4411 Цикл с условием — while (LhsIdx < LhsNum)
4413   Записывает в OutBoneUnion[Total] значение Lhs[LhsIdx]
4414   Операция — Total++
4415   Операция — LhsIdx++
4418 Цикл с условием — while (RhsIdx < RhsNum)
4420   Записывает в OutBoneUnion[Total] значение Rhs[RhsIdx]
4421   Операция — Total++
4422   Операция — RhsIdx++
4425 Вызывает check(OutBoneUnion.Num() == Total)
4426 Вызывает check(BoneIndicesAreSortedAndUnique(OutBoneUnion))
```

<a id="sym-208172"></a>

## UE::AnimDatabase::Math::BoneUnion

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4429 · function

```
void UE::AnimDatabase::Math::BoneUnion(TArray<int32> & OutBoneUnion,const UE::Learning::FIndexSet Lhs,const UE::Learning::FIndexSet Rhs)
```

AST · строки 4429–4436

```
4434 Вызывает OutBoneUnion.SetNumUninitialized(BoneUnionNum(Lhs, Rhs))
4435 Вызывает BoneUnion(MakeArrayView(OutBoneUnion), Lhs, Rhs)
```

<a id="sym-208173"></a>

## UE::AnimDatabase::Math::BoneFindIndicesOf

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4438 · function

```
void UE::AnimDatabase::Math::BoneFindIndicesOf(const TLearningArrayView<1,int32> OutIndicesOf,const UE::Learning::FIndexSet Items,const UE::Learning::FIndexSet Elements)
```

AST · строки 4438–4450

```
4443 Объявляет — const int32 ItemNum = Items.Num();
4445 Вызывает check(OutIndicesOf.Num() == ItemNum)
4446 Цикл — for (int32 ItemIdx = 0; ItemIdx < ItemNum; ItemIdx++)
4448   Записывает в OutIndicesOf[ItemIdx] значение Elements.Find(Items[ItemIdx])
```

<a id="sym-208174"></a>

## UE::AnimDatabase::Math::BoneChildrenMatrix

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4452 · function

```
void UE::AnimDatabase::Math::BoneChildrenMatrix(TLearningArrayView<2,bool> OutBoneChildren,const TLearningArrayView<1,const int32> BoneParents)
```

AST · строки 4452–4467

```
4456 Объявляет — const int32 BoneNum = BoneParents.Num();
4457 Вызывает check(BoneNum == OutBoneChildren.Num<0>())
4458 Вызывает check(BoneNum == OutBoneChildren.Num<1>())
4460 Цикл — for (int32 RowIdx = 0; RowIdx < BoneNum; RowIdx++)
4462   Цикл — for (int32 ColIdx = 0; ColIdx < BoneNum; ColIdx++)
4464     Записывает в OutBoneChildren[RowIdx][ColIdx] значение BoneParents[ColIdx] == RowIdx
```

<a id="sym-208175"></a>

## UE::AnimDatabase::Math::BoneDescedantsMatrix

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabaseMath.cpp, строка 4469 · function

```
void UE::AnimDatabase::Math::BoneDescedantsMatrix(TLearningArrayView<2,bool> OutBoneDescendants,const TLearningArrayView<1,const int32> BoneParents)
```

AST · строки 4469–4497

```
4473 Объявляет — const int32 BoneNum = BoneParents.Num();
4474 Вызывает check(BoneNum == OutBoneDescendants.Num<0>())
4475 Вызывает check(BoneNum == OutBoneDescendants.Num<1>())
4477 Цикл — for (int32 RowIdx = 0; RowIdx < BoneNum; RowIdx++)
4479   Цикл — for (int32 ColIdx = 0; ColIdx < BoneNum; ColIdx++)
4481     Записывает в OutBoneDescendants[RowIdx][ColIdx] значение false
4483     Объявляет — int32 ParIdx = BoneParents[ColIdx];
4484     Цикл с условием — while (ParIdx != -1)
4486       Если (ParIdx == RowIdx)
4488         Записывает в OutBoneDescendants[RowIdx][ColIdx] значение true
4489         Выходит из ближайшего цикла или switch — break;
4492       Записывает в ParIdx значение BoneParents[ParIdx]
```

<a id="sym-208176"></a>

## UE::AnimDatabase::FPoseRootDataView::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 25 · function

```
int32 UE::AnimDatabase::FPoseRootDataView::GetFrameNum() const
```

AST · строки 25–25

```
25 Возвращает RootLocations.Num<0>()
```

<a id="sym-208177"></a>

## UE::AnimDatabase::FPoseRootData::View

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 27 · function

```
FPoseRootDataView UE::AnimDatabase::FPoseRootData::View()
```

AST · строки 27–37

```
29 Объявляет — FPoseRootDataView View;
30 Записывает в View.RootLocations значение RootLocations
31 Записывает в View.RootRotations значение RootRotations
32 Записывает в View.RootScales значение RootScales
33 Записывает в View.RootLinearVelocities значение RootLinearVelocities
34 Записывает в View.RootAngularVelocities значение RootAngularVelocities
35 Записывает в View.RootScalarVelocities значение RootScalarVelocities
36 Возвращает View
```

<a id="sym-208178"></a>

## UE::AnimDatabase::FPoseRootData::ConstView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 39 · function

```
FPoseRootDataConstView UE::AnimDatabase::FPoseRootData::ConstView() const
```

AST · строки 39–49

```
41 Объявляет — FPoseRootDataConstView View;
42 Записывает в View.RootLocations значение RootLocations
43 Записывает в View.RootRotations значение RootRotations
44 Записывает в View.RootScales значение RootScales
45 Записывает в View.RootLinearVelocities значение RootLinearVelocities
46 Записывает в View.RootAngularVelocities значение RootAngularVelocities
47 Записывает в View.RootScalarVelocities значение RootScalarVelocities
48 Возвращает View
```

<a id="sym-208179"></a>

## UE::AnimDatabase::FPoseRootData::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 51 · function

```
FPoseRootDataView UE::AnimDatabase::FPoseRootData::Slice(const int32 FrameStart,const int32 FrameNum)
```

AST · строки 51–54

```
53 Возвращает View().Slice(FrameStart, FrameNum)
```

<a id="sym-208180"></a>

## UE::AnimDatabase::FPoseRootData::ConstSlice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 56 · function

```
FPoseRootDataConstView UE::AnimDatabase::FPoseRootData::ConstSlice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 56–59

```
58 Возвращает ConstView().Slice(FrameStart, FrameNum)
```

<a id="sym-208181"></a>

## UE::AnimDatabase::FPoseRootDataView::ConstView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 61 · function

```
FPoseRootDataConstView UE::AnimDatabase::FPoseRootDataView::ConstView() const
```

AST · строки 61–71

```
63 Объявляет — FPoseRootDataConstView View;
64 Записывает в View.RootLocations значение RootLocations
65 Записывает в View.RootRotations значение RootRotations
66 Записывает в View.RootScales значение RootScales
67 Записывает в View.RootLinearVelocities значение RootLinearVelocities
68 Записывает в View.RootAngularVelocities значение RootAngularVelocities
69 Записывает в View.RootScalarVelocities значение RootScalarVelocities
70 Возвращает View
```

<a id="sym-208182"></a>

## UE::AnimDatabase::FPoseRootDataView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 73 · function

```
FPoseRootDataView UE::AnimDatabase::FPoseRootDataView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 73–83

```
75 Объявляет — FPoseRootDataView View;
76 Записывает в View.RootLocations значение RootLocations.Slice(FrameStart, FrameNum)
77 Записывает в View.RootRotations значение RootRotations.Slice(FrameStart, FrameNum)
78 Записывает в View.RootScales значение RootScales.Slice(FrameStart, FrameNum)
79 Записывает в View.RootLinearVelocities значение RootLinearVelocities.Slice(FrameStart, FrameNum)
80 Записывает в View.RootAngularVelocities значение RootAngularVelocities.Slice(FrameStart, FrameNum)
81 Записывает в View.RootScalarVelocities значение RootScalarVelocities.Slice(FrameStart, FrameNum)
82 Возвращает View
```

<a id="sym-208183"></a>

## UE::AnimDatabase::FPoseRootDataConstView::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 85 · function

```
int32 UE::AnimDatabase::FPoseRootDataConstView::GetFrameNum() const
```

AST · строки 85–85

```
85 Возвращает RootLocations.Num<0>()
```

<a id="sym-208184"></a>

## UE::AnimDatabase::FPoseRootDataConstView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 87 · function

```
FPoseRootDataConstView UE::AnimDatabase::FPoseRootDataConstView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 87–97

```
89 Объявляет — FPoseRootDataConstView View;
90 Записывает в View.RootLocations значение RootLocations.Slice(FrameStart, FrameNum)
91 Записывает в View.RootRotations значение RootRotations.Slice(FrameStart, FrameNum)
92 Записывает в View.RootScales значение RootScales.Slice(FrameStart, FrameNum)
93 Записывает в View.RootLinearVelocities значение RootLinearVelocities.Slice(FrameStart, FrameNum)
94 Записывает в View.RootAngularVelocities значение RootAngularVelocities.Slice(FrameStart, FrameNum)
95 Записывает в View.RootScalarVelocities значение RootScalarVelocities.Slice(FrameStart, FrameNum)
96 Возвращает View
```

<a id="sym-208185"></a>

## UE::AnimDatabase::FPoseRootData::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 99 · function

```
int32 UE::AnimDatabase::FPoseRootData::GetFrameNum() const
```

AST · строки 99–99

```
99 Возвращает RootLocations.Num<0>()
```

<a id="sym-208186"></a>

## UE::AnimDatabase::FPoseRootData::Resize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 101 · function

```
void UE::AnimDatabase::FPoseRootData::Resize(const int32 FrameNum)
```

AST · строки 101–109

```
103 Вызывает RootLocations.SetNumUninitialized({ FrameNum })
104 Вызывает RootRotations.SetNumUninitialized({ FrameNum })
105 Вызывает RootScales.SetNumUninitialized({ FrameNum })
106 Вызывает RootLinearVelocities.SetNumUninitialized({ FrameNum })
107 Вызывает RootAngularVelocities.SetNumUninitialized({ FrameNum })
108 Вызывает RootScalarVelocities.SetNumUninitialized({ FrameNum })
```

<a id="sym-208187"></a>

## UE::AnimDatabase::FPoseRootData::IsEmpty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 111 · function

```
bool UE::AnimDatabase::FPoseRootData::IsEmpty() const
```

Возвращает результат RootLocations.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает RootLocations.IsEmpty()
```

<a id="sym-208188"></a>

## UE::AnimDatabase::FPoseRootData::Empty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 116 · function

```
void UE::AnimDatabase::FPoseRootData::Empty()
```

AST · строки 116–124

```
118 Вызывает RootLocations.Empty()
119 Вызывает RootRotations.Empty()
120 Вызывает RootScales.Empty()
121 Вызывает RootLinearVelocities.Empty()
122 Вызывает RootAngularVelocities.Empty()
123 Вызывает RootScalarVelocities.Empty()
```

<a id="sym-208189"></a>

## UE::AnimDatabase::FPoseLocalBoneDataView::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 128 · function

```
int32 UE::AnimDatabase::FPoseLocalBoneDataView::GetFrameNum() const
```

AST · строки 128–128

```
128 Возвращает BoneLocations.Num<0>()
```

<a id="sym-208190"></a>

## UE::AnimDatabase::FPoseLocalBoneDataView::GetBoneNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 129 · function

```
int32 UE::AnimDatabase::FPoseLocalBoneDataView::GetBoneNum() const
```

AST · строки 129–129

```
129 Возвращает BoneLocations.Num<1>()
```

<a id="sym-208191"></a>

## UE::AnimDatabase::FPoseLocalBoneData::View

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 131 · function

```
FPoseLocalBoneDataView UE::AnimDatabase::FPoseLocalBoneData::View()
```

AST · строки 131–141

```
133 Объявляет — FPoseLocalBoneDataView View;
134 Записывает в View.BoneLocations значение BoneLocations
135 Записывает в View.BoneRotations значение BoneRotations
136 Записывает в View.BoneScales значение BoneScales
137 Записывает в View.BoneLinearVelocities значение BoneLinearVelocities
138 Записывает в View.BoneAngularVelocities значение BoneAngularVelocities
139 Записывает в View.BoneScalarVelocities значение BoneScalarVelocities
140 Возвращает View
```

<a id="sym-208192"></a>

## UE::AnimDatabase::FPoseLocalBoneData::ConstView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 143 · function

```
FPoseLocalBoneDataConstView UE::AnimDatabase::FPoseLocalBoneData::ConstView() const
```

AST · строки 143–153

```
145 Объявляет — FPoseLocalBoneDataConstView View;
146 Записывает в View.BoneLocations значение BoneLocations
147 Записывает в View.BoneRotations значение BoneRotations
148 Записывает в View.BoneScales значение BoneScales
149 Записывает в View.BoneLinearVelocities значение BoneLinearVelocities
150 Записывает в View.BoneAngularVelocities значение BoneAngularVelocities
151 Записывает в View.BoneScalarVelocities значение BoneScalarVelocities
152 Возвращает View
```

<a id="sym-208193"></a>

## UE::AnimDatabase::FPoseLocalBoneData::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 155 · function

```
FPoseLocalBoneDataView UE::AnimDatabase::FPoseLocalBoneData::Slice(const int32 FrameStart,const int32 FrameNum)
```

AST · строки 155–158

```
157 Возвращает View().Slice(FrameStart, FrameNum)
```

<a id="sym-208194"></a>

## UE::AnimDatabase::FPoseLocalBoneData::ConstSlice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 160 · function

```
FPoseLocalBoneDataConstView UE::AnimDatabase::FPoseLocalBoneData::ConstSlice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 160–163

```
162 Возвращает ConstView().Slice(FrameStart, FrameNum)
```

<a id="sym-208195"></a>

## UE::AnimDatabase::FPoseLocalBoneDataView::ConstView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 165 · function

```
FPoseLocalBoneDataConstView UE::AnimDatabase::FPoseLocalBoneDataView::ConstView() const
```

AST · строки 165–175

```
167 Объявляет — FPoseLocalBoneDataConstView View;
168 Записывает в View.BoneLocations значение BoneLocations
169 Записывает в View.BoneRotations значение BoneRotations
170 Записывает в View.BoneScales значение BoneScales
171 Записывает в View.BoneLinearVelocities значение BoneLinearVelocities
172 Записывает в View.BoneAngularVelocities значение BoneAngularVelocities
173 Записывает в View.BoneScalarVelocities значение BoneScalarVelocities
174 Возвращает View
```

<a id="sym-208196"></a>

## UE::AnimDatabase::FPoseLocalBoneDataView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 177 · function

```
FPoseLocalBoneDataView UE::AnimDatabase::FPoseLocalBoneDataView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 177–187

```
179 Объявляет — FPoseLocalBoneDataView View;
180 Записывает в View.BoneLocations значение BoneLocations.Slice(FrameStart, FrameNum)
181 Записывает в View.BoneRotations значение BoneRotations.Slice(FrameStart, FrameNum)
182 Записывает в View.BoneScales значение BoneScales.Slice(FrameStart, FrameNum)
183 Записывает в View.BoneLinearVelocities значение BoneLinearVelocities.Slice(FrameStart, FrameNum)
184 Записывает в View.BoneAngularVelocities значение BoneAngularVelocities.Slice(FrameStart, FrameNum)
185 Записывает в View.BoneScalarVelocities значение BoneScalarVelocities.Slice(FrameStart, FrameNum)
186 Возвращает View
```

<a id="sym-208197"></a>

## UE::AnimDatabase::FPoseLocalBoneDataConstView::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 189 · function

```
int32 UE::AnimDatabase::FPoseLocalBoneDataConstView::GetFrameNum() const
```

AST · строки 189–189

```
189 Возвращает BoneLocations.Num<0>()
```

<a id="sym-208198"></a>

## UE::AnimDatabase::FPoseLocalBoneDataConstView::GetBoneNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 190 · function

```
int32 UE::AnimDatabase::FPoseLocalBoneDataConstView::GetBoneNum() const
```

AST · строки 190–190

```
190 Возвращает BoneLocations.Num<1>()
```

<a id="sym-208199"></a>

## UE::AnimDatabase::FPoseLocalBoneDataConstView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 192 · function

```
FPoseLocalBoneDataConstView UE::AnimDatabase::FPoseLocalBoneDataConstView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 192–202

```
194 Объявляет — FPoseLocalBoneDataConstView View;
195 Записывает в View.BoneLocations значение BoneLocations.Slice(FrameStart, FrameNum)
196 Записывает в View.BoneRotations значение BoneRotations.Slice(FrameStart, FrameNum)
197 Записывает в View.BoneScales значение BoneScales.Slice(FrameStart, FrameNum)
198 Записывает в View.BoneLinearVelocities значение BoneLinearVelocities.Slice(FrameStart, FrameNum)
199 Записывает в View.BoneAngularVelocities значение BoneAngularVelocities.Slice(FrameStart, FrameNum)
200 Записывает в View.BoneScalarVelocities значение BoneScalarVelocities.Slice(FrameStart, FrameNum)
201 Возвращает View
```

<a id="sym-208200"></a>

## UE::AnimDatabase::FPoseLocalBoneData::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 204 · function

```
int32 UE::AnimDatabase::FPoseLocalBoneData::GetFrameNum() const
```

AST · строки 204–204

```
204 Возвращает BoneLocations.Num<0>()
```

<a id="sym-208201"></a>

## UE::AnimDatabase::FPoseLocalBoneData::GetBoneNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 205 · function

```
int32 UE::AnimDatabase::FPoseLocalBoneData::GetBoneNum() const
```

AST · строки 205–205

```
205 Возвращает BoneLocations.Num<1>()
```

<a id="sym-208202"></a>

## UE::AnimDatabase::FPoseLocalBoneData::Resize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 207 · function

```
void UE::AnimDatabase::FPoseLocalBoneData::Resize(const int32 FrameNum,const int32 BoneNum)
```

AST · строки 207–215

```
209 Вызывает BoneLocations.SetNumUninitialized({ FrameNum, BoneNum })
210 Вызывает BoneRotations.SetNumUninitialized({ FrameNum, BoneNum })
211 Вызывает BoneScales.SetNumUninitialized({ FrameNum, BoneNum })
212 Вызывает BoneLinearVelocities.SetNumUninitialized({ FrameNum, BoneNum })
213 Вызывает BoneAngularVelocities.SetNumUninitialized({ FrameNum, BoneNum })
214 Вызывает BoneScalarVelocities.SetNumUninitialized({ FrameNum, BoneNum })
```

<a id="sym-208203"></a>

## UE::AnimDatabase::FPoseLocalBoneData::IsEmpty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 217 · function

```
bool UE::AnimDatabase::FPoseLocalBoneData::IsEmpty() const
```

Возвращает результат BoneLocations.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает BoneLocations.IsEmpty()
```

<a id="sym-208204"></a>

## UE::AnimDatabase::FPoseLocalBoneData::Empty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 222 · function

```
void UE::AnimDatabase::FPoseLocalBoneData::Empty()
```

AST · строки 222–230

```
224 Вызывает BoneLocations.Empty()
225 Вызывает BoneRotations.Empty()
226 Вызывает BoneScales.Empty()
227 Вызывает BoneLinearVelocities.Empty()
228 Вызывает BoneAngularVelocities.Empty()
229 Вызывает BoneScalarVelocities.Empty()
```

<a id="sym-208205"></a>

## UE::AnimDatabase::FPoseGlobalBoneDataView::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 234 · function

```
int32 UE::AnimDatabase::FPoseGlobalBoneDataView::GetFrameNum() const
```

AST · строки 234–234

```
234 Возвращает BoneLocations.Num<0>()
```

<a id="sym-208206"></a>

## UE::AnimDatabase::FPoseGlobalBoneDataView::GetBoneNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 235 · function

```
int32 UE::AnimDatabase::FPoseGlobalBoneDataView::GetBoneNum() const
```

AST · строки 235–235

```
235 Возвращает BoneLocations.Num<1>()
```

<a id="sym-208207"></a>

## UE::AnimDatabase::FPoseGlobalBoneData::View

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 237 · function

```
FPoseGlobalBoneDataView UE::AnimDatabase::FPoseGlobalBoneData::View()
```

AST · строки 237–247

```
239 Объявляет — FPoseGlobalBoneDataView View;
240 Записывает в View.BoneLocations значение BoneLocations
241 Записывает в View.BoneRotations значение BoneRotations
242 Записывает в View.BoneScales значение BoneScales
243 Записывает в View.BoneLinearVelocities значение BoneLinearVelocities
244 Записывает в View.BoneAngularVelocities значение BoneAngularVelocities
245 Записывает в View.BoneScalarVelocities значение BoneScalarVelocities
246 Возвращает View
```

<a id="sym-208208"></a>

## UE::AnimDatabase::FPoseGlobalBoneData::ConstView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 249 · function

```
FPoseGlobalBoneDataConstView UE::AnimDatabase::FPoseGlobalBoneData::ConstView() const
```

AST · строки 249–259

```
251 Объявляет — FPoseGlobalBoneDataConstView View;
252 Записывает в View.BoneLocations значение BoneLocations
253 Записывает в View.BoneRotations значение BoneRotations
254 Записывает в View.BoneScales значение BoneScales
255 Записывает в View.BoneLinearVelocities значение BoneLinearVelocities
256 Записывает в View.BoneAngularVelocities значение BoneAngularVelocities
257 Записывает в View.BoneScalarVelocities значение BoneScalarVelocities
258 Возвращает View
```

<a id="sym-208209"></a>

## UE::AnimDatabase::FPoseGlobalBoneData::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 261 · function

```
FPoseGlobalBoneDataView UE::AnimDatabase::FPoseGlobalBoneData::Slice(const int32 FrameStart,const int32 FrameNum)
```

AST · строки 261–264

```
263 Возвращает View().Slice(FrameStart, FrameNum)
```

<a id="sym-208210"></a>

## UE::AnimDatabase::FPoseGlobalBoneData::ConstSlice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 266 · function

```
FPoseGlobalBoneDataConstView UE::AnimDatabase::FPoseGlobalBoneData::ConstSlice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 266–269

```
268 Возвращает ConstView().Slice(FrameStart, FrameNum)
```

<a id="sym-208211"></a>

## UE::AnimDatabase::FPoseGlobalBoneDataView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 271 · function

```
FPoseGlobalBoneDataView UE::AnimDatabase::FPoseGlobalBoneDataView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 271–281

```
273 Объявляет — FPoseGlobalBoneDataView View;
274 Записывает в View.BoneLocations значение BoneLocations.Slice(FrameStart, FrameNum)
275 Записывает в View.BoneRotations значение BoneRotations.Slice(FrameStart, FrameNum)
276 Записывает в View.BoneScales значение BoneScales.Slice(FrameStart, FrameNum)
277 Записывает в View.BoneLinearVelocities значение BoneLinearVelocities.Slice(FrameStart, FrameNum)
278 Записывает в View.BoneAngularVelocities значение BoneAngularVelocities.Slice(FrameStart, FrameNum)
279 Записывает в View.BoneScalarVelocities значение BoneScalarVelocities.Slice(FrameStart, FrameNum)
280 Возвращает View
```

<a id="sym-208212"></a>

## UE::AnimDatabase::FPoseGlobalBoneDataConstView::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 283 · function

```
int32 UE::AnimDatabase::FPoseGlobalBoneDataConstView::GetFrameNum() const
```

AST · строки 283–283

```
283 Возвращает BoneLocations.Num<0>()
```

<a id="sym-208213"></a>

## UE::AnimDatabase::FPoseGlobalBoneDataConstView::GetBoneNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 284 · function

```
int32 UE::AnimDatabase::FPoseGlobalBoneDataConstView::GetBoneNum() const
```

AST · строки 284–284

```
284 Возвращает BoneLocations.Num<1>()
```

<a id="sym-208214"></a>

## UE::AnimDatabase::FPoseGlobalBoneDataConstView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 286 · function

```
FPoseGlobalBoneDataConstView UE::AnimDatabase::FPoseGlobalBoneDataConstView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 286–296

```
288 Объявляет — FPoseGlobalBoneDataConstView View;
289 Записывает в View.BoneLocations значение BoneLocations.Slice(FrameStart, FrameNum)
290 Записывает в View.BoneRotations значение BoneRotations.Slice(FrameStart, FrameNum)
291 Записывает в View.BoneScales значение BoneScales.Slice(FrameStart, FrameNum)
292 Записывает в View.BoneLinearVelocities значение BoneLinearVelocities.Slice(FrameStart, FrameNum)
293 Записывает в View.BoneAngularVelocities значение BoneAngularVelocities.Slice(FrameStart, FrameNum)
294 Записывает в View.BoneScalarVelocities значение BoneScalarVelocities.Slice(FrameStart, FrameNum)
295 Возвращает View
```

<a id="sym-208215"></a>

## UE::AnimDatabase::FPoseGlobalBoneData::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 298 · function

```
int32 UE::AnimDatabase::FPoseGlobalBoneData::GetFrameNum() const
```

AST · строки 298–298

```
298 Возвращает BoneLocations.Num<0>()
```

<a id="sym-208216"></a>

## UE::AnimDatabase::FPoseGlobalBoneData::GetBoneNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 299 · function

```
int32 UE::AnimDatabase::FPoseGlobalBoneData::GetBoneNum() const
```

AST · строки 299–299

```
299 Возвращает BoneLocations.Num<1>()
```

<a id="sym-208217"></a>

## UE::AnimDatabase::FPoseGlobalBoneData::Resize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 301 · function

```
void UE::AnimDatabase::FPoseGlobalBoneData::Resize(const int32 FrameNum,const int32 BoneNum)
```

AST · строки 301–309

```
303 Вызывает BoneLocations.SetNumUninitialized({ FrameNum, BoneNum })
304 Вызывает BoneRotations.SetNumUninitialized({ FrameNum, BoneNum })
305 Вызывает BoneScales.SetNumUninitialized({ FrameNum, BoneNum })
306 Вызывает BoneLinearVelocities.SetNumUninitialized({ FrameNum, BoneNum })
307 Вызывает BoneAngularVelocities.SetNumUninitialized({ FrameNum, BoneNum })
308 Вызывает BoneScalarVelocities.SetNumUninitialized({ FrameNum, BoneNum })
```

<a id="sym-208218"></a>

## UE::AnimDatabase::FPoseGlobalBoneData::IsEmpty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 311 · function

```
bool UE::AnimDatabase::FPoseGlobalBoneData::IsEmpty() const
```

Возвращает результат BoneLocations.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает BoneLocations.IsEmpty()
```

<a id="sym-208219"></a>

## UE::AnimDatabase::FPoseGlobalBoneData::Empty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 316 · function

```
void UE::AnimDatabase::FPoseGlobalBoneData::Empty()
```

AST · строки 316–324

```
318 Вызывает BoneLocations.Empty()
319 Вызывает BoneRotations.Empty()
320 Вызывает BoneScales.Empty()
321 Вызывает BoneLinearVelocities.Empty()
322 Вызывает BoneAngularVelocities.Empty()
323 Вызывает BoneScalarVelocities.Empty()
```

<a id="sym-208220"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 328 · function

```
int32 UE::AnimDatabase::FPoseAttributeDataConstView::GetFrameNum() const
```

AST · строки 328–328

```
328 Возвращает AttributeActive.Num<0>()
```

<a id="sym-208221"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 329 · function

```
int32 UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeNum() const
```

AST · строки 329–329

```
329 Возвращает AttributeActive.Num<1>()
```

<a id="sym-208222"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeTypes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 330 · function

```
TLearningArrayView<1,const EAnimDatabaseAttributeType> UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeTypes() const
```

AST · строки 330–330

```
330 Возвращает AttributeTypes
```

<a id="sym-208223"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 331 · function

```
TLearningArrayView<1,const FName> UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeNames() const
```

AST · строки 331–331

```
331 Возвращает AttributeNames
```

<a id="sym-208224"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 333 · function

```
FPoseAttributeDataConstView UE::AnimDatabase::FPoseAttributeDataConstView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 333–342

```
335 Объявляет — FPoseAttributeDataConstView View;
336 Записывает в View.AttributeTypes значение AttributeTypes
337 Записывает в View.AttributeNames значение AttributeNames
338 Записывает в View.AttributeOffsets значение AttributeOffsets
339 Записывает в View.AttributeActive значение AttributeActive.Slice(FrameStart, FrameNum)
340 Записывает в View.AttributeData значение AttributeData.Slice(FrameStart, FrameNum)
341 Возвращает View
```

<a id="sym-208225"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 344 · function

```
int32 UE::AnimDatabase::FPoseAttributeDataView::GetFrameNum() const
```

AST · строки 344–344

```
344 Возвращает AttributeActive.Num<0>()
```

<a id="sym-208226"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetAttributeNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 345 · function

```
int32 UE::AnimDatabase::FPoseAttributeDataView::GetAttributeNum() const
```

AST · строки 345–345

```
345 Возвращает AttributeActive.Num<1>()
```

<a id="sym-208227"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetAttributeTypes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 346 · function

```
TLearningArrayView<1,const EAnimDatabaseAttributeType> UE::AnimDatabase::FPoseAttributeDataView::GetAttributeTypes() const
```

AST · строки 346–346

```
346 Возвращает AttributeTypes
```

<a id="sym-208228"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetAttributeNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 347 · function

```
TLearningArrayView<1,const FName> UE::AnimDatabase::FPoseAttributeDataView::GetAttributeNames() const
```

AST · строки 347–347

```
347 Возвращает AttributeNames
```

<a id="sym-208229"></a>

## UE::AnimDatabase::FPoseAttributeDataView::ConstView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 349 · function

```
FPoseAttributeDataConstView UE::AnimDatabase::FPoseAttributeDataView::ConstView() const
```

AST · строки 349–358

```
351 Объявляет — FPoseAttributeDataConstView View;
352 Записывает в View.AttributeTypes значение AttributeTypes
353 Записывает в View.AttributeNames значение AttributeNames
354 Записывает в View.AttributeOffsets значение AttributeOffsets
355 Записывает в View.AttributeActive значение AttributeActive
356 Записывает в View.AttributeData значение AttributeData
357 Возвращает View
```

<a id="sym-208230"></a>

## UE::AnimDatabase::FPoseAttributeDataView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 360 · function

```
FPoseAttributeDataView UE::AnimDatabase::FPoseAttributeDataView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 360–369

```
362 Объявляет — FPoseAttributeDataView View;
363 Записывает в View.AttributeTypes значение AttributeTypes
364 Записывает в View.AttributeNames значение AttributeNames
365 Записывает в View.AttributeOffsets значение AttributeOffsets
366 Записывает в View.AttributeActive значение AttributeActive.Slice(FrameStart, FrameNum)
367 Записывает в View.AttributeData значение AttributeData.Slice(FrameStart, FrameNum)
368 Возвращает View
```

<a id="sym-208231"></a>

## UE::AnimDatabase::FPoseAttributeData::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 371 · function

```
int32 UE::AnimDatabase::FPoseAttributeData::GetFrameNum() const
```

AST · строки 371–371

```
371 Возвращает AttributeActive.Num<0>()
```

<a id="sym-208232"></a>

## UE::AnimDatabase::FPoseAttributeData::GetAttributeNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 372 · function

```
int32 UE::AnimDatabase::FPoseAttributeData::GetAttributeNum() const
```

AST · строки 372–372

```
372 Возвращает AttributeActive.Num<1>()
```

<a id="sym-208233"></a>

## UE::AnimDatabase::FPoseAttributeData::GetAttributeTypes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 373 · function

```
TLearningArrayView<1,const EAnimDatabaseAttributeType> UE::AnimDatabase::FPoseAttributeData::GetAttributeTypes() const
```

AST · строки 373–373

```
373 Возвращает AttributeTypes
```

<a id="sym-208234"></a>

## UE::AnimDatabase::FPoseAttributeData::GetAttributeNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 374 · function

```
TLearningArrayView<1,const FName> UE::AnimDatabase::FPoseAttributeData::GetAttributeNames() const
```

AST · строки 374–374

```
374 Возвращает AttributeNames
```

<a id="sym-208235"></a>

## UE::AnimDatabase::FPoseAttributeData::Resize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 376 · function

```
void UE::AnimDatabase::FPoseAttributeData::Resize(const int32 FrameNum,const TLearningArrayView<1,const EAnimDatabaseAttributeType> InAttributeTypes,const TLearningArrayView<1,const FName> InAttributeNames)
```

AST · строки 376–396

```
378 Объявляет — const int32 AttributeNum = InAttributeTypes.Num();
379 Вызывает check(InAttributeNames.Num() == AttributeNum)
381 Вызывает AttributeTypes.SetNumUninitialized({ AttributeNum })
382 Вызывает AttributeNames.SetNumUninitialized({ AttributeNum })
383 Вызывает Learning::Array::Copy(AttributeTypes, InAttributeTypes)
384 Вызывает Learning::Array::Copy(AttributeNames, InAttributeNames)
385 Вызывает AttributeOffsets.SetNumUninitialized({ AttributeNum })
387 Объявляет — int32 TotalAttributeSize = 0;
388 Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
390   Записывает в AttributeOffsets[AttributeIdx] значение TotalAttributeSize
391   Обновляет TotalAttributeSize операцией += с UAnimDatabaseFrameAttributeLibrary::AttributeTypeSize(AttributeTypes[AttributeIdx])
394 Вызывает AttributeActive.SetNumUninitialized({ FrameNum, AttributeNum })
395 Вызывает AttributeData.SetNumUninitialized({ FrameNum, TotalAttributeSize })
```

<a id="sym-208236"></a>

## UE::AnimDatabase::FPoseAttributeData::IsEmpty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 398 · function

```
bool UE::AnimDatabase::FPoseAttributeData::IsEmpty() const
```

Возвращает результат AttributeData.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает AttributeData.IsEmpty()
```

<a id="sym-208237"></a>

## UE::AnimDatabase::FPoseAttributeData::Empty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 403 · function

```
void UE::AnimDatabase::FPoseAttributeData::Empty()
```

AST · строки 403–410

```
405 Вызывает AttributeTypes.Empty()
406 Вызывает AttributeNames.Empty()
407 Вызывает AttributeOffsets.Empty()
408 Вызывает AttributeActive.Empty()
409 Вызывает AttributeData.Empty()
```

<a id="sym-208238"></a>

## UE::AnimDatabase::FPoseAttributeData::View

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 412 · function

```
FPoseAttributeDataView UE::AnimDatabase::FPoseAttributeData::View()
```

AST · строки 412–421

```
414 Объявляет — FPoseAttributeDataView View;
415 Записывает в View.AttributeTypes значение AttributeTypes
416 Записывает в View.AttributeNames значение AttributeNames
417 Записывает в View.AttributeOffsets значение AttributeOffsets
418 Записывает в View.AttributeActive значение AttributeActive
419 Записывает в View.AttributeData значение AttributeData
420 Возвращает View
```

<a id="sym-208239"></a>

## UE::AnimDatabase::FPoseAttributeData::ConstView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 423 · function

```
FPoseAttributeDataConstView UE::AnimDatabase::FPoseAttributeData::ConstView() const
```

AST · строки 423–432

```
425 Объявляет — FPoseAttributeDataConstView View;
426 Записывает в View.AttributeTypes значение AttributeTypes
427 Записывает в View.AttributeNames значение AttributeNames
428 Записывает в View.AttributeOffsets значение AttributeOffsets
429 Записывает в View.AttributeActive значение AttributeActive
430 Записывает в View.AttributeData значение AttributeData
431 Возвращает View
```

<a id="sym-208240"></a>

## UE::AnimDatabase::FPoseAttributeData::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 434 · function

```
FPoseAttributeDataView UE::AnimDatabase::FPoseAttributeData::Slice(const int32 FrameStart,const int32 FrameNum)
```

AST · строки 434–443

```
436 Объявляет — FPoseAttributeDataView View;
437 Записывает в View.AttributeTypes значение AttributeTypes
438 Записывает в View.AttributeNames значение AttributeNames
439 Записывает в View.AttributeOffsets значение AttributeOffsets
440 Записывает в View.AttributeActive значение AttributeActive.Slice(FrameStart, FrameNum)
441 Записывает в View.AttributeData значение AttributeData.Slice(FrameStart, FrameNum)
442 Возвращает View
```

<a id="sym-208241"></a>

## UE::AnimDatabase::FPoseAttributeData::ConstSlice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 445 · function

```
FPoseAttributeDataConstView UE::AnimDatabase::FPoseAttributeData::ConstSlice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 445–454

```
447 Объявляет — FPoseAttributeDataConstView View;
448 Записывает в View.AttributeTypes значение AttributeTypes
449 Записывает в View.AttributeNames значение AttributeNames
450 Записывает в View.AttributeOffsets значение AttributeOffsets
451 Записывает в View.AttributeActive значение AttributeActive.Slice(FrameStart, FrameNum)
452 Записывает в View.AttributeData значение AttributeData.Slice(FrameStart, FrameNum)
453 Возвращает View
```

<a id="sym-208242"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeType

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 456 · function

```
EAnimDatabaseAttributeType UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeType(const int32 AttributeIdx) const
```

Возвращает результат индексирования AttributeTypes значением AttributeIdx. Проверка допустимости индекса внутри оператора [] зависит от типа AttributeTypes.

AST · строки 456–459

```
458 Возвращает AttributeTypes[AttributeIdx]
```

<a id="sym-208243"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 461 · function

```
FName UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeName(const int32 AttributeIdx) const
```

Возвращает результат индексирования AttributeNames значением AttributeIdx. Проверка допустимости индекса внутри оператора [] зависит от типа AttributeNames.

AST · строки 461–464

```
463 Возвращает AttributeNames[AttributeIdx]
```

<a id="sym-208244"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeOffset

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 466 · function

```
int32 UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeOffset(const int32 AttributeIdx) const
```

Возвращает результат индексирования AttributeOffsets значением AttributeIdx. Проверка допустимости индекса внутри оператора [] зависит от типа AttributeOffsets.

AST · строки 466–469

```
468 Возвращает AttributeOffsets[AttributeIdx]
```

<a id="sym-208245"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeSize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 471 · function

```
int32 UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeSize(const int32 AttributeIdx) const
```

AST · строки 471–474

```
473 Возвращает UAnimDatabaseFrameAttributeLibrary::AttributeTypeSize(GetAttributeType(AttributeIdx))
```

<a id="sym-208246"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeActive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 476 · function

```
bool UE::AnimDatabase::FPoseAttributeDataConstView::GetAttributeActive(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 476–479

```
478 Возвращает AttributeActive[FrameIdx][AttributeIdx]
```

<a id="sym-208247"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetBool

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 481 · function

```
bool UE::AnimDatabase::FPoseAttributeDataConstView::GetBool(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 481–487

```
483 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::Bool)
484 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
486 Возвращает AttributeData[FrameIdx][AttributeOffsets[AttributeIdx]] > 0.0f
```

<a id="sym-208248"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 489 · function

```
float UE::AnimDatabase::FPoseAttributeDataConstView::GetFloat(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 489–495

```
491 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::Float)
492 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
494 Возвращает AttributeData[FrameIdx][AttributeOffsets[AttributeIdx]]
```

<a id="sym-208249"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetAngle

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 497 · function

```
float UE::AnimDatabase::FPoseAttributeDataConstView::GetAngle(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 497–503

```
499 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::Angle)
500 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
502 Возвращает AttributeData[FrameIdx][AttributeOffsets[AttributeIdx]]
```

<a id="sym-208250"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 505 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataConstView::GetLocation(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 505–514

```
507 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::Location)
508 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
510 Возвращает FVector3f( AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2])
```

<a id="sym-208251"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 516 · function

```
FQuat4f UE::AnimDatabase::FPoseAttributeDataConstView::GetRotation(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 516–526

```
518 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::Rotation)
519 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
521 Возвращает FQuat4f( AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 3])
```

<a id="sym-208252"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 528 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataConstView::GetScale(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 528–537

```
530 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::Scale)
531 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
533 Возвращает FVector3f( AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2])
```

<a id="sym-208253"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetLinearVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 539 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataConstView::GetLinearVelocity(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 539–548

```
541 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::LinearVelocity)
542 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
544 Возвращает FVector3f( AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2])
```

<a id="sym-208254"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetAngularVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 550 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataConstView::GetAngularVelocity(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 550–559

```
552 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::AngularVelocity)
553 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
555 Возвращает FVector3f( AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2])
```

<a id="sym-208255"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetScalarVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 561 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataConstView::GetScalarVelocity(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 561–570

```
563 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::ScalarVelocity)
564 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
566 Возвращает FVector3f( AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2])
```

<a id="sym-208256"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 572 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataConstView::GetDirection(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 572–581

```
574 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::Direction)
575 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
577 Возвращает FVector3f( AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2])
```

<a id="sym-208257"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 583 · function

```
FTransform3f UE::AnimDatabase::FPoseAttributeDataConstView::GetTransform(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 583–602

```
585 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::Transform)
586 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
588 Возвращает FTransform3f( FQuat4f( AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 3], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 4], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 5], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 6]), FVector3f( AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2]), FVector3f( AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 7], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 8], AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 9]))
```

<a id="sym-208258"></a>

## UE::AnimDatabase::FPoseAttributeDataConstView::GetEvent

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 604 · function

```
void UE::AnimDatabase::FPoseAttributeDataConstView::GetEvent(bool & bOutTimeUntilEventKnown,float & OutTimeUntilEvent,const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 604–611

```
606 Вызывает check(AttributeTypes[AttributeIdx] == EAnimDatabaseAttributeType::Event)
607 Вызывает check(AttributeActive[FrameIdx][AttributeIdx])
609 Записывает в bOutTimeUntilEventKnown значение AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] == 1.0f
610 Записывает в OutTimeUntilEvent значение bOutTimeUntilEventKnown ? AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1] : UE_MAX_FLT
```

<a id="sym-208259"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetAttributeType

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 613 · function

```
EAnimDatabaseAttributeType UE::AnimDatabase::FPoseAttributeDataView::GetAttributeType(const int32 AttributeIdx) const
```

AST · строки 613–613

```
613 Возвращает ConstView().GetAttributeType(AttributeIdx)
```

<a id="sym-208260"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetAttributeName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 614 · function

```
FName UE::AnimDatabase::FPoseAttributeDataView::GetAttributeName(const int32 AttributeIdx) const
```

AST · строки 614–614

```
614 Возвращает ConstView().GetAttributeName(AttributeIdx)
```

<a id="sym-208261"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetAttributeOffset

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 615 · function

```
int32 UE::AnimDatabase::FPoseAttributeDataView::GetAttributeOffset(const int32 AttributeIdx) const
```

AST · строки 615–615

```
615 Возвращает ConstView().GetAttributeOffset(AttributeIdx)
```

<a id="sym-208262"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetAttributeSize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 616 · function

```
int32 UE::AnimDatabase::FPoseAttributeDataView::GetAttributeSize(const int32 AttributeIdx) const
```

AST · строки 616–616

```
616 Возвращает ConstView().GetAttributeSize(AttributeIdx)
```

<a id="sym-208263"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetAttributeActive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 617 · function

```
bool UE::AnimDatabase::FPoseAttributeDataView::GetAttributeActive(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 617–617

```
617 Возвращает ConstView().GetAttributeActive(FrameIdx, AttributeIdx)
```

<a id="sym-208264"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetBool

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 618 · function

```
bool UE::AnimDatabase::FPoseAttributeDataView::GetBool(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 618–618

```
618 Возвращает ConstView().GetBool(FrameIdx, AttributeIdx)
```

<a id="sym-208265"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 619 · function

```
float UE::AnimDatabase::FPoseAttributeDataView::GetFloat(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 619–619

```
619 Возвращает ConstView().GetFloat(FrameIdx, AttributeIdx)
```

<a id="sym-208266"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetAngle

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 620 · function

```
float UE::AnimDatabase::FPoseAttributeDataView::GetAngle(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 620–620

```
620 Возвращает ConstView().GetAngle(FrameIdx, AttributeIdx)
```

<a id="sym-208267"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 621 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataView::GetLocation(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 621–621

```
621 Возвращает ConstView().GetLocation(FrameIdx, AttributeIdx)
```

<a id="sym-208268"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 622 · function

```
FQuat4f UE::AnimDatabase::FPoseAttributeDataView::GetRotation(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 622–622

```
622 Возвращает ConstView().GetRotation(FrameIdx, AttributeIdx)
```

<a id="sym-208269"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 623 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataView::GetScale(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 623–623

```
623 Возвращает ConstView().GetScale(FrameIdx, AttributeIdx)
```

<a id="sym-208270"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetLinearVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 624 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataView::GetLinearVelocity(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 624–624

```
624 Возвращает ConstView().GetLinearVelocity(FrameIdx, AttributeIdx)
```

<a id="sym-208271"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetAngularVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 625 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataView::GetAngularVelocity(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 625–625

```
625 Возвращает ConstView().GetAngularVelocity(FrameIdx, AttributeIdx)
```

<a id="sym-208272"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetScalarVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 626 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataView::GetScalarVelocity(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 626–626

```
626 Возвращает ConstView().GetScalarVelocity(FrameIdx, AttributeIdx)
```

<a id="sym-208273"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 627 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeDataView::GetDirection(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 627–627

```
627 Возвращает ConstView().GetDirection(FrameIdx, AttributeIdx)
```

<a id="sym-208274"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 628 · function

```
FTransform3f UE::AnimDatabase::FPoseAttributeDataView::GetTransform(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 628–628

```
628 Возвращает ConstView().GetTransform(FrameIdx, AttributeIdx)
```

<a id="sym-208275"></a>

## UE::AnimDatabase::FPoseAttributeDataView::GetEvent

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 629 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::GetEvent(bool & bOutTimeUntilEventKnown,float & OutTimeUntilEvent,const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 629–629

```
629 Вызывает ConstView().GetEvent(bOutTimeUntilEventKnown, OutTimeUntilEvent, FrameIdx, AttributeIdx)
```

<a id="sym-208276"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetAttributeActive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 631 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetAttributeActive(const int32 FrameIdx,const int32 AttributeIdx,const bool bActive) const
```

AST · строки 631–634

```
633 Записывает в AttributeActive[FrameIdx][AttributeIdx] значение bActive
```

<a id="sym-208277"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetBool

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 636 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetBool(const int32 FrameIdx,const int32 AttributeIdx,const bool bValue) const
```

AST · строки 636–639

```
638 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение bValue ? 1.0f : 0.0f
```

<a id="sym-208278"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 641 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetFloat(const int32 FrameIdx,const int32 AttributeIdx,const float Value) const
```

AST · строки 641–644

```
643 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение Value
```

<a id="sym-208279"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetAngle

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 646 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetAngle(const int32 FrameIdx,const int32 AttributeIdx,const float Value) const
```

AST · строки 646–649

```
648 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение Value
```

<a id="sym-208280"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 651 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetLocation(const int32 FrameIdx,const int32 AttributeIdx,const FVector3f Location) const
```

AST · строки 651–656

```
653 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение Location.X
654 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1] значение Location.Y
655 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2] значение Location.Z
```

<a id="sym-208281"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 658 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetRotation(const int32 FrameIdx,const int32 AttributeIdx,const FQuat4f Rotation) const
```

AST · строки 658–664

```
660 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение Rotation.X
661 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1] значение Rotation.Y
662 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2] значение Rotation.Z
663 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 3] значение Rotation.W
```

<a id="sym-208282"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 666 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetScale(const int32 FrameIdx,const int32 AttributeIdx,const FVector3f Scale) const
```

AST · строки 666–671

```
668 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение Scale.X
669 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1] значение Scale.Y
670 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2] значение Scale.Z
```

<a id="sym-208283"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetLinearVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 673 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetLinearVelocity(const int32 FrameIdx,const int32 AttributeIdx,const FVector3f LinearVelocity) const
```

AST · строки 673–678

```
675 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение LinearVelocity.X
676 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1] значение LinearVelocity.Y
677 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2] значение LinearVelocity.Z
```

<a id="sym-208284"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetAngularVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 680 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetAngularVelocity(const int32 FrameIdx,const int32 AttributeIdx,const FVector3f AngularVelocity) const
```

AST · строки 680–685

```
682 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение AngularVelocity.X
683 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1] значение AngularVelocity.Y
684 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2] значение AngularVelocity.Z
```

<a id="sym-208285"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetScalarVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 687 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetScalarVelocity(const int32 FrameIdx,const int32 AttributeIdx,const FVector3f ScalarVelocity) const
```

AST · строки 687–692

```
689 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение ScalarVelocity.X
690 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1] значение ScalarVelocity.Y
691 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2] значение ScalarVelocity.Z
```

<a id="sym-208286"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 694 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetDirection(const int32 FrameIdx,const int32 AttributeIdx,const FVector3f Direction) const
```

AST · строки 694–699

```
696 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение Direction.X
697 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1] значение Direction.Y
698 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2] значение Direction.Z
```

<a id="sym-208287"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 701 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetTransform(const int32 FrameIdx,const int32 AttributeIdx,const FTransform3f Transform) const
```

AST · строки 701–713

```
703 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение Transform.GetLocation().X
704 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1] значение Transform.GetLocation().Y
705 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 2] значение Transform.GetLocation().Z
706 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 3] значение Transform.GetRotation().X
707 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 4] значение Transform.GetRotation().Y
708 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 5] значение Transform.GetRotation().Z
709 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 6] значение Transform.GetRotation().W
710 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 7] значение Transform.GetScale3D().X
711 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 8] значение Transform.GetScale3D().Y
712 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 9] значение Transform.GetScale3D().Z
```

<a id="sym-208288"></a>

## UE::AnimDatabase::FPoseAttributeDataView::SetEvent

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 715 · function

```
void UE::AnimDatabase::FPoseAttributeDataView::SetEvent(const int32 FrameIdx,const int32 AttributeIdx,const bool bTimeUntilEventKnown,const float TimeUntilEvent) const
```

AST · строки 715–719

```
717 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 0] значение bTimeUntilEventKnown ? 1.0f : 0.0f
718 Записывает в AttributeData[FrameIdx][AttributeOffsets[AttributeIdx] + 1] значение bTimeUntilEventKnown ? TimeUntilEvent : UE_MAX_FLT
```

<a id="sym-208289"></a>

## UE::AnimDatabase::FPoseAttributeData::GetAttributeType

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 721 · function

```
EAnimDatabaseAttributeType UE::AnimDatabase::FPoseAttributeData::GetAttributeType(const int32 AttributeIdx) const
```

AST · строки 721–721

```
721 Возвращает ConstView().GetAttributeType(AttributeIdx)
```

<a id="sym-208290"></a>

## UE::AnimDatabase::FPoseAttributeData::GetAttributeName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 722 · function

```
FName UE::AnimDatabase::FPoseAttributeData::GetAttributeName(const int32 AttributeIdx) const
```

AST · строки 722–722

```
722 Возвращает ConstView().GetAttributeName(AttributeIdx)
```

<a id="sym-208291"></a>

## UE::AnimDatabase::FPoseAttributeData::GetAttributeOffset

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 723 · function

```
int32 UE::AnimDatabase::FPoseAttributeData::GetAttributeOffset(const int32 AttributeIdx) const
```

AST · строки 723–723

```
723 Возвращает ConstView().GetAttributeOffset(AttributeIdx)
```

<a id="sym-208292"></a>

## UE::AnimDatabase::FPoseAttributeData::GetAttributeSize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 724 · function

```
int32 UE::AnimDatabase::FPoseAttributeData::GetAttributeSize(const int32 AttributeIdx) const
```

AST · строки 724–724

```
724 Возвращает ConstView().GetAttributeSize(AttributeIdx)
```

<a id="sym-208293"></a>

## UE::AnimDatabase::FPoseAttributeData::GetAttributeActive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 725 · function

```
bool UE::AnimDatabase::FPoseAttributeData::GetAttributeActive(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 725–725

```
725 Возвращает ConstView().GetAttributeActive(FrameIdx, AttributeIdx)
```

<a id="sym-208294"></a>

## UE::AnimDatabase::FPoseAttributeData::GetBool

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 726 · function

```
bool UE::AnimDatabase::FPoseAttributeData::GetBool(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 726–726

```
726 Возвращает ConstView().GetBool(FrameIdx, AttributeIdx)
```

<a id="sym-208295"></a>

## UE::AnimDatabase::FPoseAttributeData::GetFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 727 · function

```
float UE::AnimDatabase::FPoseAttributeData::GetFloat(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 727–727

```
727 Возвращает ConstView().GetFloat(FrameIdx, AttributeIdx)
```

<a id="sym-208296"></a>

## UE::AnimDatabase::FPoseAttributeData::GetAngle

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 728 · function

```
float UE::AnimDatabase::FPoseAttributeData::GetAngle(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 728–728

```
728 Возвращает ConstView().GetAngle(FrameIdx, AttributeIdx)
```

<a id="sym-208297"></a>

## UE::AnimDatabase::FPoseAttributeData::GetLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 729 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeData::GetLocation(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 729–729

```
729 Возвращает ConstView().GetLocation(FrameIdx, AttributeIdx)
```

<a id="sym-208298"></a>

## UE::AnimDatabase::FPoseAttributeData::GetRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 730 · function

```
FQuat4f UE::AnimDatabase::FPoseAttributeData::GetRotation(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 730–730

```
730 Возвращает ConstView().GetRotation(FrameIdx, AttributeIdx)
```

<a id="sym-208299"></a>

## UE::AnimDatabase::FPoseAttributeData::GetScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 731 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeData::GetScale(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 731–731

```
731 Возвращает ConstView().GetScale(FrameIdx, AttributeIdx)
```

<a id="sym-208300"></a>

## UE::AnimDatabase::FPoseAttributeData::GetLinearVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 732 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeData::GetLinearVelocity(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 732–732

```
732 Возвращает ConstView().GetLinearVelocity(FrameIdx, AttributeIdx)
```

<a id="sym-208301"></a>

## UE::AnimDatabase::FPoseAttributeData::GetAngularVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 733 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeData::GetAngularVelocity(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 733–733

```
733 Возвращает ConstView().GetAngularVelocity(FrameIdx, AttributeIdx)
```

<a id="sym-208302"></a>

## UE::AnimDatabase::FPoseAttributeData::GetScalarVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 734 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeData::GetScalarVelocity(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 734–734

```
734 Возвращает ConstView().GetScalarVelocity(FrameIdx, AttributeIdx)
```

<a id="sym-208303"></a>

## UE::AnimDatabase::FPoseAttributeData::GetDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 735 · function

```
FVector3f UE::AnimDatabase::FPoseAttributeData::GetDirection(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 735–735

```
735 Возвращает ConstView().GetDirection(FrameIdx, AttributeIdx)
```

<a id="sym-208304"></a>

## UE::AnimDatabase::FPoseAttributeData::GetTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 736 · function

```
FTransform3f UE::AnimDatabase::FPoseAttributeData::GetTransform(const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 736–736

```
736 Возвращает ConstView().GetTransform(FrameIdx, AttributeIdx)
```

<a id="sym-208305"></a>

## UE::AnimDatabase::FPoseAttributeData::GetEvent

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 737 · function

```
void UE::AnimDatabase::FPoseAttributeData::GetEvent(bool & bOutTimeUntilEventKnown,float & OutTimeUntilEvent,const int32 FrameIdx,const int32 AttributeIdx) const
```

AST · строки 737–737

```
737 Вызывает ConstView().GetEvent(bOutTimeUntilEventKnown, OutTimeUntilEvent, FrameIdx, AttributeIdx)
```

<a id="sym-208306"></a>

## UE::AnimDatabase::FPoseDataConstView::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 741 · function

```
int32 UE::AnimDatabase::FPoseDataConstView::GetFrameNum() const
```

Возвращает результат RootData.GetFrameNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–741

```
741 Возвращает RootData.GetFrameNum()
```

<a id="sym-208307"></a>

## UE::AnimDatabase::FPoseDataConstView::GetBoneNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 742 · function

```
int32 UE::AnimDatabase::FPoseDataConstView::GetBoneNum() const
```

Возвращает результат LocalBoneData.GetBoneNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–742

```
742 Возвращает LocalBoneData.GetBoneNum()
```

<a id="sym-208308"></a>

## UE::AnimDatabase::FPoseDataConstView::GetAttributeNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 743 · function

```
int32 UE::AnimDatabase::FPoseDataConstView::GetAttributeNum() const
```

Возвращает результат AttributeData.GetAttributeNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–743

```
743 Возвращает AttributeData.GetAttributeNum()
```

<a id="sym-208309"></a>

## UE::AnimDatabase::FPoseDataConstView::GetAttributeTypes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 744 · function

```
TLearningArrayView<1,const EAnimDatabaseAttributeType> UE::AnimDatabase::FPoseDataConstView::GetAttributeTypes() const
```

AST · строки 744–744

```
744 Возвращает AttributeData.AttributeTypes
```

<a id="sym-208310"></a>

## UE::AnimDatabase::FPoseDataConstView::GetAttributeNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 745 · function

```
TLearningArrayView<1,const FName> UE::AnimDatabase::FPoseDataConstView::GetAttributeNames() const
```

AST · строки 745–745

```
745 Возвращает AttributeData.AttributeNames
```

<a id="sym-208311"></a>

## UE::AnimDatabase::FPoseDataView::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 747 · function

```
int32 UE::AnimDatabase::FPoseDataView::GetFrameNum() const
```

Возвращает результат RootData.GetFrameNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–747

```
747 Возвращает RootData.GetFrameNum()
```

<a id="sym-208312"></a>

## UE::AnimDatabase::FPoseDataView::GetBoneNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 748 · function

```
int32 UE::AnimDatabase::FPoseDataView::GetBoneNum() const
```

Возвращает результат LocalBoneData.GetBoneNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–748

```
748 Возвращает LocalBoneData.GetBoneNum()
```

<a id="sym-208313"></a>

## UE::AnimDatabase::FPoseDataView::GetAttributeNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 749 · function

```
int32 UE::AnimDatabase::FPoseDataView::GetAttributeNum() const
```

Возвращает результат AttributeData.GetAttributeNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–749

```
749 Возвращает AttributeData.GetAttributeNum()
```

<a id="sym-208314"></a>

## UE::AnimDatabase::FPoseDataView::GetAttributeTypes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 750 · function

```
TLearningArrayView<1,const EAnimDatabaseAttributeType> UE::AnimDatabase::FPoseDataView::GetAttributeTypes() const
```

AST · строки 750–750

```
750 Возвращает AttributeData.AttributeTypes
```

<a id="sym-208315"></a>

## UE::AnimDatabase::FPoseDataView::GetAttributeNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 751 · function

```
TLearningArrayView<1,const FName> UE::AnimDatabase::FPoseDataView::GetAttributeNames() const
```

AST · строки 751–751

```
751 Возвращает AttributeData.AttributeNames
```

<a id="sym-208316"></a>

## UE::AnimDatabase::FPoseData::GetFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 753 · function

```
int32 UE::AnimDatabase::FPoseData::GetFrameNum() const
```

Возвращает результат RootData.GetFrameNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–753

```
753 Возвращает RootData.GetFrameNum()
```

<a id="sym-208317"></a>

## UE::AnimDatabase::FPoseData::GetBoneNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 754 · function

```
int32 UE::AnimDatabase::FPoseData::GetBoneNum() const
```

Возвращает результат LocalBoneData.GetBoneNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–754

```
754 Возвращает LocalBoneData.GetBoneNum()
```

<a id="sym-208318"></a>

## UE::AnimDatabase::FPoseData::GetAttributeNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 755 · function

```
int32 UE::AnimDatabase::FPoseData::GetAttributeNum() const
```

Возвращает результат AttributeData.GetAttributeNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–755

```
755 Возвращает AttributeData.GetAttributeNum()
```

<a id="sym-208319"></a>

## UE::AnimDatabase::FPoseData::GetAttributeTypes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 756 · function

```
TLearningArrayView<1,const EAnimDatabaseAttributeType> UE::AnimDatabase::FPoseData::GetAttributeTypes() const
```

AST · строки 756–756

```
756 Возвращает AttributeData.AttributeTypes
```

<a id="sym-208320"></a>

## UE::AnimDatabase::FPoseData::GetAttributeNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 757 · function

```
TLearningArrayView<1,const FName> UE::AnimDatabase::FPoseData::GetAttributeNames() const
```

AST · строки 757–757

```
757 Возвращает AttributeData.AttributeNames
```

<a id="sym-208321"></a>

## UE::AnimDatabase::FPoseData::View

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 759 · function

```
FPoseDataView UE::AnimDatabase::FPoseData::View()
```

AST · строки 759–766

```
761 Объявляет — FPoseDataView View;
762 Записывает в View.RootData значение RootData.View()
763 Записывает в View.LocalBoneData значение LocalBoneData.View()
764 Записывает в View.AttributeData значение AttributeData.View()
765 Возвращает View
```

<a id="sym-208322"></a>

## UE::AnimDatabase::FPoseData::ConstView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 768 · function

```
FPoseDataConstView UE::AnimDatabase::FPoseData::ConstView() const
```

AST · строки 768–775

```
770 Объявляет — FPoseDataConstView View;
771 Записывает в View.RootData значение RootData.ConstView()
772 Записывает в View.LocalBoneData значение LocalBoneData.ConstView()
773 Записывает в View.AttributeData значение AttributeData.ConstView()
774 Возвращает View
```

<a id="sym-208323"></a>

## UE::AnimDatabase::FPoseData::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 777 · function

```
FPoseDataView UE::AnimDatabase::FPoseData::Slice(const int32 FrameStart,const int32 FrameNum)
```

AST · строки 777–780

```
779 Возвращает View().Slice(FrameStart, FrameNum)
```

<a id="sym-208324"></a>

## UE::AnimDatabase::FPoseData::ConstSlice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 782 · function

```
FPoseDataConstView UE::AnimDatabase::FPoseData::ConstSlice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 782–785

```
784 Возвращает ConstView().Slice(FrameStart, FrameNum)
```

<a id="sym-208325"></a>

## UE::AnimDatabase::FPoseDataView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 787 · function

```
FPoseDataView UE::AnimDatabase::FPoseDataView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 787–794

```
789 Объявляет — FPoseDataView View;
790 Записывает в View.RootData значение RootData.Slice(FrameStart, FrameNum)
791 Записывает в View.LocalBoneData значение LocalBoneData.Slice(FrameStart, FrameNum)
792 Записывает в View.AttributeData значение AttributeData.Slice(FrameStart, FrameNum)
793 Возвращает View
```

<a id="sym-208326"></a>

## UE::AnimDatabase::FPoseDataConstView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 796 · function

```
FPoseDataConstView UE::AnimDatabase::FPoseDataConstView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 796–803

```
798 Объявляет — FPoseDataConstView View;
799 Записывает в View.RootData значение RootData.Slice(FrameStart, FrameNum)
800 Записывает в View.LocalBoneData значение LocalBoneData.Slice(FrameStart, FrameNum)
801 Записывает в View.AttributeData значение AttributeData.Slice(FrameStart, FrameNum)
802 Возвращает View
```

<a id="sym-208327"></a>

## UE::AnimDatabase::FPoseData::Resize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 805 · function

```
void UE::AnimDatabase::FPoseData::Resize(const int32 FrameNum,const int32 BoneNum,const TLearningArrayView<1,const EAnimDatabaseAttributeType> InAttributeTypes,const TLearningArrayView<1,const FName> InAttributeNames)
```

AST · строки 805–810

```
807 Вызывает RootData.Resize(FrameNum)
808 Вызывает LocalBoneData.Resize(FrameNum, BoneNum)
809 Вызывает AttributeData.Resize(FrameNum, InAttributeTypes, InAttributeNames)
```

<a id="sym-208328"></a>

## UE::AnimDatabase::FPoseData::IsEmpty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 812 · function

```
bool UE::AnimDatabase::FPoseData::IsEmpty() const
```

Возвращает результат RootData.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–815

```
814 Возвращает RootData.IsEmpty()
```

<a id="sym-208329"></a>

## UE::AnimDatabase::FPoseData::Empty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 817 · function

```
void UE::AnimDatabase::FPoseData::Empty()
```

AST · строки 817–822

```
819 Вызывает RootData.Empty()
820 Вызывает LocalBoneData.Empty()
821 Вызывает AttributeData.Empty()
```

<a id="sym-208330"></a>

## UE::AnimDatabase::PoseData::Reset

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 828 · function

```
void UE::AnimDatabase::PoseData::Reset(const FPoseRootDataView & OutRootData)
```

AST · строки 828–836

```
830 Вызывает Learning::Array::Zero(OutRootData.RootLocations)
831 Вызывает Learning::Array::Set(OutRootData.RootRotations, FQuat4f::Identity)
832 Вызывает Learning::Array::Set(OutRootData.RootScales, FVector3f::OneVector)
833 Вызывает Learning::Array::Zero(OutRootData.RootLinearVelocities)
834 Вызывает Learning::Array::Zero(OutRootData.RootAngularVelocities)
835 Вызывает Learning::Array::Zero(OutRootData.RootScalarVelocities)
```

<a id="sym-208331"></a>

## UE::AnimDatabase::PoseData::Reset

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 838 · function

```
void UE::AnimDatabase::PoseData::Reset(const FPoseLocalBoneDataView & OutPoseLocalBoneData,const TLearningArrayView<1,const FTransform> ReferenceTransforms,const TLearningArrayView<1,const int32> IgnoreBoneIndices)
```

AST · строки 838–860

```
840 Объявляет — const int32 BoneNum = ReferenceTransforms.Num();
841 Вызывает check(BoneNum == OutPoseLocalBoneData.GetBoneNum())
843 Объявляет — const int32 FrameNum = OutPoseLocalBoneData.GetFrameNum();
844 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
846   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
848     Если (!IgnoreBoneIndices.Contains(BoneIdx))
850       Записывает в OutPoseLocalBoneData.BoneLocations[FrameIdx][BoneIdx] значение (FVector3f)ReferenceTransforms[BoneIdx].GetLocation()
851       Записывает в OutPoseLocalBoneData.BoneRotations[FrameIdx][BoneIdx] значение (FQuat4f)ReferenceTransforms[BoneIdx].GetRotation()
852       Записывает в OutPoseLocalBoneData.BoneScales[FrameIdx][BoneIdx] значение (FVector3f)ReferenceTransforms[BoneIdx].GetScale3D()
857 Вызывает Learning::Array::Zero(OutPoseLocalBoneData.BoneLinearVelocities)
858 Вызывает Learning::Array::Zero(OutPoseLocalBoneData.BoneAngularVelocities)
859 Вызывает Learning::Array::Zero(OutPoseLocalBoneData.BoneScalarVelocities)
```

<a id="sym-208332"></a>

## UE::AnimDatabase::PoseData::Reset

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 862 · function

```
void UE::AnimDatabase::PoseData::Reset(const FPoseAttributeDataView & OutAttributeData)
```

AST · строки 862–866

```
864 Вызывает Learning::Array::Zero(OutAttributeData.AttributeActive)
865 Вызывает Learning::Array::Zero(OutAttributeData.AttributeData)
```

<a id="sym-208333"></a>

## UE::AnimDatabase::PoseData::Reset

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 868 · function

```
void UE::AnimDatabase::PoseData::Reset(const FPoseDataView & OutPoseData,const TLearningArrayView<1,const FTransform> ReferenceTransforms,const TLearningArrayView<1,const int32> IgnoreBoneIndices)
```

AST · строки 868–873

```
870 Вызывает Reset(OutPoseData.RootData)
871 Вызывает Reset(OutPoseData.LocalBoneData, ReferenceTransforms, IgnoreBoneIndices)
872 Вызывает Reset(OutPoseData.AttributeData)
```

<a id="sym-208334"></a>

## UE::AnimDatabase::PoseData::Copy

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 875 · function

```
void UE::AnimDatabase::PoseData::Copy(const FPoseRootDataView & OutRootData,const FPoseRootDataConstView & InRootData)
```

AST · строки 875–883

```
877 Вызывает Learning::Array::Copy(OutRootData.RootLocations, InRootData.RootLocations)
878 Вызывает Learning::Array::Copy(OutRootData.RootRotations, InRootData.RootRotations)
879 Вызывает Learning::Array::Copy(OutRootData.RootScales, InRootData.RootScales)
880 Вызывает Learning::Array::Copy(OutRootData.RootLinearVelocities, InRootData.RootLinearVelocities)
881 Вызывает Learning::Array::Copy(OutRootData.RootAngularVelocities, InRootData.RootAngularVelocities)
882 Вызывает Learning::Array::Copy(OutRootData.RootScalarVelocities, InRootData.RootScalarVelocities)
```

<a id="sym-208335"></a>

## UE::AnimDatabase::PoseData::Copy

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 885 · function

```
void UE::AnimDatabase::PoseData::Copy(const FPoseLocalBoneDataView & OutPoseLocalBoneData,const FPoseLocalBoneDataConstView & InPoseLocalBoneData)
```

AST · строки 885–893

```
887 Вызывает Learning::Array::Copy(OutPoseLocalBoneData.BoneLocations, InPoseLocalBoneData.BoneLocations)
888 Вызывает Learning::Array::Copy(OutPoseLocalBoneData.BoneRotations, InPoseLocalBoneData.BoneRotations)
889 Вызывает Learning::Array::Copy(OutPoseLocalBoneData.BoneScales, InPoseLocalBoneData.BoneScales)
890 Вызывает Learning::Array::Copy(OutPoseLocalBoneData.BoneLinearVelocities, InPoseLocalBoneData.BoneLinearVelocities)
891 Вызывает Learning::Array::Copy(OutPoseLocalBoneData.BoneAngularVelocities, InPoseLocalBoneData.BoneAngularVelocities)
892 Вызывает Learning::Array::Copy(OutPoseLocalBoneData.BoneScalarVelocities, InPoseLocalBoneData.BoneScalarVelocities)
```

<a id="sym-208336"></a>

## UE::AnimDatabase::PoseData::Copy

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 895 · function

```
void UE::AnimDatabase::PoseData::Copy(const FPoseAttributeDataView & OutAttributeData,const FPoseAttributeDataConstView & InAttributeData)
```

AST · строки 895–899

```
897 Вызывает Learning::Array::Copy(OutAttributeData.AttributeActive, InAttributeData.AttributeActive)
898 Вызывает Learning::Array::Copy(OutAttributeData.AttributeData, InAttributeData.AttributeData)
```

<a id="sym-208337"></a>

## UE::AnimDatabase::PoseData::Copy

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 901 · function

```
void UE::AnimDatabase::PoseData::Copy(const FPoseDataView & OutPoseData,const FPoseDataConstView & InPoseData)
```

AST · строки 901–908

```
905 Вызывает Copy(OutPoseData.RootData, InPoseData.RootData)
906 Вызывает Copy(OutPoseData.LocalBoneData, InPoseData.LocalBoneData)
907 Вызывает Copy(OutPoseData.AttributeData, InPoseData.AttributeData)
```

<a id="sym-208338"></a>

## UE::AnimDatabase::PoseData::ComputeUsedBones

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 910 · function

```
void UE::AnimDatabase::PoseData::ComputeUsedBones(TArray<int32> & OutBoneIndices,const FPoseLocalBoneDataConstView & InPoseLocalBoneData,const TLearningArrayView<1,const FTransform> ReferenceTransforms,const bool bRootIsAlwaysUsed,const float Eps)
```

AST · строки 910–949

```
917 Объявляет — const int32 FrameNum = InPoseLocalBoneData.GetFrameNum();
918 Объявляет — const int32 BoneNum = InPoseLocalBoneData.GetBoneNum();
919 Вызывает check(BoneNum == ReferenceTransforms.Num())
921 Вызывает OutBoneIndices.Empty()
922 Если (bRootIsAlwaysUsed)
922   Вызывает OutBoneIndices.Add(0)
924 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
926   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
928     Если (OutBoneIndices.Contains(BoneIdx))
928       Переходит к следующей итерации — continue;
930     Если (!InPoseLocalBoneData.BoneLocations[FrameIdx][BoneIdx].Equals((FVector3f)ReferenceTransforms[BoneIdx].GetLocation(), Eps))
932       Вызывает OutBoneIndices.Add(BoneIdx)
933       Переходит к следующей итерации — continue;
936     Если (!InPoseLocalBoneData.BoneRotations[FrameIdx][BoneIdx].Equals((FQuat4f)ReferenceTransforms[BoneIdx].GetRotation(), Eps))
938       Вызывает OutBoneIndices.Add(BoneIdx)
939       Переходит к следующей итерации — continue;
942     Если (!InPoseLocalBoneData.BoneScales[FrameIdx][BoneIdx].Equals((FVector3f)ReferenceTransforms[BoneIdx].GetScale3D(), Eps))
944       Вызывает OutBoneIndices.Add(BoneIdx)
945       Переходит к следующей итерации — continue;
```

<a id="sym-208339"></a>

## UE::AnimDatabase::PoseData::ComputeDefaultBoneValuesAndIndices

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 951 · function

```
void UE::AnimDatabase::PoseData::ComputeDefaultBoneValuesAndIndices(TLearningArrayView<1,FVector3f> OutDefaultBoneLocations,TLearningArrayView<1,FQuat4f> OutDefaultBoneRotations,TLearningArrayView<1,FVector3f> OutDefaultBoneScales,TArray<int32> & OutBoneLocationIndices,TArray<int32> & OutBoneRotationIndices,TArray<int32> & OutBoneScaleIndices,const FPoseLocalBoneDataConstView & InPoseLocalBoneData,const TLearningArrayView<1,const FTransform> ReferenceTransforms,const TLearningArrayView<1,const int32> ExcludedBoneIndices,const float BoneLocationThreshold,const float BoneRotationThreshold,const float BoneLogScaleThreshold)
```

AST · строки 951–1068

```
965 Объявляет — const int32 BoneNum = InPoseLocalBoneData.GetBoneNum();
966 Объявляет — const int32 FrameNum = InPoseLocalBoneData.GetFrameNum();
968 Вызывает check(OutDefaultBoneLocations.Num() == BoneNum)
969 Вызывает check(OutDefaultBoneRotations.Num() == BoneNum)
970 Вызывает check(OutDefaultBoneScales.Num() == BoneNum)
971 Вызывает check(ReferenceTransforms.Num() == BoneNum)
975 Объявляет — TLearningArray<1, FVector3f> BoneLocationsMean;
976 Объявляет — TLearningArray<1, FQuat4f> BoneRotationsMean;
977 Объявляет — TLearningArray<1, FVector3f> BoneScalesMean;
979 Объявляет — TLearningArray<1, FVector3f> BoneLocationsStd;
980 Объявляет — TLearningArray<1, FVector3f> BoneRotationsStd;
981 Объявляет — TLearningArray<1, FVector3f> BoneLogScalesStd;
983 Вызывает BoneLocationsMean.SetNumUninitialized({ BoneNum })
984 Вызывает BoneRotationsMean.SetNumUninitialized({ BoneNum })
985 Вызывает BoneScalesMean.SetNumUninitialized({ BoneNum })
987 Вызывает BoneLocationsStd.SetNumUninitialized({ BoneNum })
988 Вызывает BoneRotationsStd.SetNumUninitialized({ BoneNum })
989 Вызывает BoneLogScalesStd.SetNumUninitialized({ BoneNum })
991 Вызывает ParallelFor(BoneNum, [FrameNum, &InPoseLocalBoneData, &ReferenceTransforms, &BoneLocationsMean, &BoneLocationsStd, &BoneRotationsMean, &BoneRotationsStd, &BoneScalesMean, &BoneLogScalesStd](int32 BoneIdx) { TLearningArray<1, FVector3f> BoneLocations; BoneLocations.SetNumUninitialized({ FrameNum }); TLearningArray<1, FQuat4f> BoneRotations; BoneRotations.SetNumUninitialized({ FrameNum }); TLearningArray<1, FVector3f> BoneScales; BoneScales.SetNumUninitialized({ FrameNum }); for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++) { BoneLocations[FrameIdx] = InPoseLocalBoneData.BoneLocations[FrameIdx][BoneIdx]; BoneRotations[FrameIdx] = InPoseLocalBoneData.BoneRotations[FrameIdx][BoneIdx]; BoneScales[FrameIdx] = InPoseLocalBoneData.BoneScales[FrameIdx][BoneIdx]; } const FQuat4f BoneReference = (FQuat4f)ReferenceTransforms[BoneIdx].GetRotation(); Math::ComputeMeanStd(BoneLocationsMean[BoneIdx], BoneLocationsStd[BoneIdx], BoneLocations); Math::ComputeMeanStdWithReference(BoneRotationsMean[BoneIdx], BoneRotationsStd[BoneIdx], BoneRotations, BoneReference); Math::ComputeMeanStdOfLog(BoneScalesMean[BoneIdx], BoneLogScalesStd[BoneIdx], BoneScales); })
1017 Вызывает Learning::Array::Copy<1, FVector3f>(TLearningArrayView<1, FVector3f>(OutDefaultBoneLocations), BoneLocationsMean)
1018 Вызывает Learning::Array::Copy<1, FQuat4f>(TLearningArrayView<1, FQuat4f>(OutDefaultBoneRotations), BoneRotationsMean)
1019 Вызывает Learning::Array::Copy<1, FVector3f>(TLearningArrayView<1, FVector3f>(OutDefaultBoneScales), BoneScalesMean)
1023 Перебор — for (const int32 BoneIdx : ExcludedBoneIndices)
1025   Если (BoneIdx >= 0 && BoneIdx < BoneNum)
1027     Записывает в OutDefaultBoneLocations[BoneIdx] значение (FVector3f)ReferenceTransforms[BoneIdx].GetLocation()
1028     Записывает в OutDefaultBoneRotations[BoneIdx] значение (FQuat4f)ReferenceTransforms[BoneIdx].GetRotation()
1029     Записывает в OutDefaultBoneScales[BoneIdx] значение (FVector3f)ReferenceTransforms[BoneIdx].GetScale3D()
1035 Вызывает OutBoneLocationIndices.Empty(BoneNum)
1036 Вызывает OutBoneRotationIndices.Empty(BoneNum)
1037 Вызывает OutBoneScaleIndices.Empty(BoneNum)
1039 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
1041   Если (ExcludedBoneIndices.Contains(BoneIdx))
1041     Переходит к следующей итерации — continue;
1043   Если (BoneLocationsStd[BoneIdx].X > BoneLocationThreshold || BoneLocationsStd[BoneIdx].Y > BoneLocationThreshold || BoneLocationsStd[BoneIdx].Z > BoneLocationThreshold)
1047     Вызывает OutBoneLocationIndices.Add(BoneIdx)
1050   Если (BoneRotationsStd[BoneIdx].X > BoneRotationThreshold || BoneRotationsStd[BoneIdx].Y > BoneRotationThreshold || BoneRotationsStd[BoneIdx].Z > BoneRotationThreshold)
1054     Вызывает OutBoneRotationIndices.Add(BoneIdx)
1057   Если (BoneLogScalesStd[BoneIdx].X > BoneLogScaleThreshold || BoneLogScalesStd[BoneIdx].Y > BoneLogScaleThreshold || BoneLogScalesStd[BoneIdx].Z > BoneLogScaleThreshold)
1061     Вызывает OutBoneScaleIndices.Add(BoneIdx)
1065 Вызывает OutBoneLocationIndices.Shrink()
1066 Вызывает OutBoneRotationIndices.Shrink()
1067 Вызывает OutBoneScaleIndices.Shrink()
```

<a id="sym-208340"></a>

## UE::AnimDatabase::PoseData::ComputeDefaultBoneValuesAndIndices::__anon95c1a8c00102

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 996 · function

```
UE::AnimDatabase::PoseData::ComputeDefaultBoneValuesAndIndices::__anon95c1a8c00102(int32 BoneIdx)
```

Лямбда AST · строки 996–1013

```
991 Захват лямбды — [FrameNum, &InPoseLocalBoneData, &ReferenceTransforms, &BoneLocationsMean, &BoneLocationsStd, &BoneRotationsMean, &BoneRotationsStd, &BoneScalesMean, &BoneLogScalesStd]
997 Объявляет — TLearningArray<1, FVector3f> BoneLocations;
997 Вызывает BoneLocations.SetNumUninitialized({ FrameNum })
998 Объявляет — TLearningArray<1, FQuat4f> BoneRotations;
998 Вызывает BoneRotations.SetNumUninitialized({ FrameNum })
999 Объявляет — TLearningArray<1, FVector3f> BoneScales;
999 Вызывает BoneScales.SetNumUninitialized({ FrameNum })
1001 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
1003   Записывает в BoneLocations[FrameIdx] значение InPoseLocalBoneData.BoneLocations[FrameIdx][BoneIdx]
1004   Записывает в BoneRotations[FrameIdx] значение InPoseLocalBoneData.BoneRotations[FrameIdx][BoneIdx]
1005   Записывает в BoneScales[FrameIdx] значение InPoseLocalBoneData.BoneScales[FrameIdx][BoneIdx]
1008 Объявляет — const FQuat4f BoneReference = (FQuat4f)ReferenceTransforms[BoneIdx].GetRotation();
1010 Вызывает Math::ComputeMeanStd(BoneLocationsMean[BoneIdx], BoneLocationsStd[BoneIdx], BoneLocations)
1011 Вызывает Math::ComputeMeanStdWithReference(BoneRotationsMean[BoneIdx], BoneRotationsStd[BoneIdx], BoneRotations, BoneReference)
1012 Вызывает Math::ComputeMeanStdOfLog(BoneScalesMean[BoneIdx], BoneLogScalesStd[BoneIdx], BoneScales)
```

<a id="sym-208341"></a>

## UE::AnimDatabase::PoseData::ComputeRequiredBoneIndices

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1070 · function

```
void UE::AnimDatabase::PoseData::ComputeRequiredBoneIndices(TArray<int32> & OutBoneRequiredIndices,const TLearningArrayView<1,const int32> BoneLocationIndices,const TLearningArrayView<1,const int32> BoneRotationIndices,const TLearningArrayView<1,const int32> BoneScaleIndices)
```

AST · строки 1070–1079

```
1076 Вызывает Math::BoneUnion(OutBoneRequiredIndices, BoneLocationIndices, BoneRotationIndices)
1077 Объявляет — TArray<int32> TempRequiredBoneIndices = OutBoneRequiredIndices;
1078 Вызывает Math::BoneUnion(OutBoneRequiredIndices, TempRequiredBoneIndices, BoneScaleIndices)
```

<a id="sym-208342"></a>

## UE::AnimDatabase::PoseData::AttributeTypeEncodingSize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1081 · function

```
int32 UE::AnimDatabase::PoseData::AttributeTypeEncodingSize(const EAnimDatabaseAttributeType Type)
```

AST · строки 1081–1100

```
1083 Выбор ветви — switch (Type)
1085   Ветка EAnimDatabaseAttributeType::Null
1085     Возвращает 1 + 0
1086   Ветка EAnimDatabaseAttributeType::Bool
1086     Возвращает 1 + 1
1087   Ветка EAnimDatabaseAttributeType::Float
1087     Возвращает 1 + 1
1088   Ветка EAnimDatabaseAttributeType::Location
1088     Возвращает 1 + 3
1089   Ветка EAnimDatabaseAttributeType::Rotation
1089     Возвращает 1 + 6
1090   Ветка EAnimDatabaseAttributeType::Scale
1090     Возвращает 1 + 3
1091   Ветка EAnimDatabaseAttributeType::LinearVelocity
1091     Возвращает 1 + 3
1092   Ветка EAnimDatabaseAttributeType::AngularVelocity
1092     Возвращает 1 + 3
1093   Ветка EAnimDatabaseAttributeType::ScalarVelocity
1093     Возвращает 1 + 3
1094   Ветка EAnimDatabaseAttributeType::Direction
1094     Возвращает 1 + 3
1095   Ветка EAnimDatabaseAttributeType::Transform
1095     Возвращает 1 + 3 + 6 + 3
1096   Ветка EAnimDatabaseAttributeType::Event
1096     Возвращает 1 + 2
1097   Ветка EAnimDatabaseAttributeType::Angle
1097     Возвращает 1 + 2
1098   Ветка default
1098     Вызывает checkNoEntry()
1098     Возвращает 0
```

<a id="sym-208343"></a>

## UE::AnimDatabase::PoseData::PoseVectorSize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1102 · function

```
int32 UE::AnimDatabase::PoseData::PoseVectorSize(const int32 BoneLocationNum,const int32 BoneRotationNum,const int32 BoneScaleNum,const TLearningArrayView<1,const EAnimDatabaseAttributeType> AttributeTypes)
```

AST · строки 1102–1128

```
1109 Объявляет — int32 Total = 3 + // Root Log Scale 3 + // Root Linear Velocity 3 + // Root Angular Velocity 3 + // Root Scalar Velocity BoneLocationNum * 3 + // Bone Locations BoneRotationNum * 6 + // Bone Rotations BoneScaleNum * 3 + // Bone Scales BoneLocationNum * 3 + // Bone Linear Velocities BoneRotationNum * 3 + // Bone Angular Velocities BoneScaleNum * 3;
1122 Перебор — for (const EAnimDatabaseAttributeType& Type : AttributeTypes)
1124   Обновляет Total операцией += с AttributeTypeEncodingSize(Type)
1127 Возвращает Total
```

<a id="sym-208344"></a>

## UE::AnimDatabase::PoseData::SetDefaultPoseData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1130 · function

```
void UE::AnimDatabase::PoseData::SetDefaultPoseData(const FPoseDataView & OutPoseData,const TLearningArrayView<1,const FVector3f> DefaultBoneLocations,const TLearningArrayView<1,const FQuat4f> DefaultBoneRotations,const TLearningArrayView<1,const FVector3f> DefaultBoneScales)
```

AST · строки 1130–1142

```
1136 Вызывает SetDefaultPoseData( OutPoseData, DefaultBoneLocations, DefaultBoneRotations, DefaultBoneScales, Learning::FIndexSet(0, OutPoseData.GetBoneNum()))
```

<a id="sym-208345"></a>

## UE::AnimDatabase::PoseData::SetDefaultPoseData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1144 · function

```
void UE::AnimDatabase::PoseData::SetDefaultPoseData(const FPoseDataView & OutPoseData,const TLearningArrayView<1,const FVector3f> DefaultBoneLocations,const TLearningArrayView<1,const FQuat4f> DefaultBoneRotations,const TLearningArrayView<1,const FVector3f> DefaultBoneScales,const Learning::FIndexSet BoneIndices)
```

AST · строки 1144–1180

```
1151 Вызывает check(Math::BoneIndicesAreSortedAndUnique(BoneIndices))
1153 Вызывает Learning::Array::Set(OutPoseData.RootData.RootLocations, FVector::ZeroVector)
1154 Вызывает Learning::Array::Set(OutPoseData.RootData.RootRotations, FQuat4f::Identity)
1155 Вызывает Learning::Array::Set(OutPoseData.RootData.RootScales, FVector3f::OneVector)
1156 Вызывает Learning::Array::Set(OutPoseData.RootData.RootLinearVelocities, FVector3f::ZeroVector)
1157 Вызывает Learning::Array::Set(OutPoseData.RootData.RootAngularVelocities, FVector3f::ZeroVector)
1158 Вызывает Learning::Array::Set(OutPoseData.RootData.RootScalarVelocities, FVector3f::ZeroVector)
1160 Объявляет — const int32 FrameNum = OutPoseData.GetFrameNum();
1161 Объявляет — const int32 BoneNum = OutPoseData.GetBoneNum();
1162 Вызывает check(BoneNum == BoneIndices.Num())
1164 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
1166   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
1168     Записывает в OutPoseData.LocalBoneData.BoneLocations[FrameIdx][BoneIdx] значение DefaultBoneLocations[BoneIndices[BoneIdx]]
1169     Записывает в OutPoseData.LocalBoneData.BoneRotations[FrameIdx][BoneIdx] значение DefaultBoneRotations[BoneIndices[BoneIdx]]
1170     Записывает в OutPoseData.LocalBoneData.BoneScales[FrameIdx][BoneIdx] значение DefaultBoneScales[BoneIndices[BoneIdx]]
1174 Вызывает Learning::Array::Set(OutPoseData.LocalBoneData.BoneLinearVelocities, FVector3f::ZeroVector)
1175 Вызывает Learning::Array::Set(OutPoseData.LocalBoneData.BoneAngularVelocities, FVector3f::ZeroVector)
1176 Вызывает Learning::Array::Set(OutPoseData.LocalBoneData.BoneScalarVelocities, FVector3f::ZeroVector)
1178 Вызывает Learning::Array::Zero(OutPoseData.AttributeData.AttributeActive)
1179 Вызывает Learning::Array::Zero(OutPoseData.AttributeData.AttributeData)
```

<a id="sym-208346"></a>

## UE::AnimDatabase::PoseData::ToPoseVectors

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1182 · function

```
void UE::AnimDatabase::PoseData::ToPoseVectors(const TLearningArrayView<2,float> OutPoseVectors,const FPoseDataConstView & InPoseData,const Learning::FIndexSet BoneLocationIndices,const Learning::FIndexSet BoneRotationIndices,const Learning::FIndexSet BoneScaleIndices,const TLearningArrayView<1,const FVector3f> DefaultBoneLocations,const TLearningArrayView<1,const FQuat4f> DefaultBoneRotations,const TLearningArrayView<1,const FVector3f> DefaultBoneScales)
```

AST · строки 1182–1202

```
1192 Вызывает ToPoseVectors( OutPoseVectors, InPoseData, BoneLocationIndices, BoneRotationIndices, BoneScaleIndices, DefaultBoneLocations, DefaultBoneRotations, DefaultBoneScales, Learning::FIndexSet(0, InPoseData.GetBoneNum()))
```

<a id="sym-208347"></a>

## UE::AnimDatabase::PoseData::ToPoseVectors

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1204 · function

```
void UE::AnimDatabase::PoseData::ToPoseVectors(const TLearningArrayView<2,float> OutPoseVectors,const FPoseDataConstView & InPoseData,const Learning::FIndexSet BoneLocationIndices,const Learning::FIndexSet BoneRotationIndices,const Learning::FIndexSet BoneScaleIndices,const TLearningArrayView<1,const FVector3f> DefaultBoneLocations,const TLearningArrayView<1,const FQuat4f> DefaultBoneRotations,const TLearningArrayView<1,const FVector3f> DefaultBoneScales,const Learning::FIndexSet BoneIndices)
```

AST · строки 1204–1492

```
1215 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::ToPoseVectors)
1217 Объявляет — const int32 BoneLocationNum = BoneLocationIndices.Num();
1218 Объявляет — const int32 BoneRotationNum = BoneRotationIndices.Num();
1219 Объявляет — const int32 BoneScaleNum = BoneScaleIndices.Num();
1220 Объявляет — const int32 FrameNum = InPoseData.GetFrameNum();
1221 Объявляет — const int32 AttributeNum = InPoseData.GetAttributeNum();
1222 Объявляет — const int32 BoneNum = BoneIndices.Num();
1224 Вызывает check(InPoseData.GetBoneNum() == BoneNum)
1225 Вызывает check(OutPoseVectors.Num<0>() == FrameNum)
1226 Вызывает check(OutPoseVectors.Num<1>() == PoseVectorSize(BoneLocationNum, BoneRotationNum, BoneScaleNum, InPoseData.GetAttributeTypes()))
1227 Вызывает check(Math::BoneIndicesAreSortedAndUnique(BoneIndices))
1229 Объявляет — TArray<int32, TInlineAllocator<128>> BoneLocationPoseDataIndices;
1230 Объявляет — TArray<int32, TInlineAllocator<128>> BoneRotationPoseDataIndices;
1231 Объявляет — TArray<int32, TInlineAllocator<128>> BoneScalePoseDataIndices;
1233 Вызывает BoneLocationPoseDataIndices.SetNumUninitialized(BoneLocationNum)
1234 Вызывает BoneRotationPoseDataIndices.SetNumUninitialized(BoneRotationNum)
1235 Вызывает BoneScalePoseDataIndices.SetNumUninitialized(BoneScaleNum)
1237 Вызывает Math::BoneFindIndicesOf(BoneLocationPoseDataIndices, BoneLocationIndices, BoneIndices)
1238 Вызывает Math::BoneFindIndicesOf(BoneRotationPoseDataIndices, BoneRotationIndices, BoneIndices)
1239 Вызывает Math::BoneFindIndicesOf(BoneScalePoseDataIndices, BoneScaleIndices, BoneIndices)
1241 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
1243   Объявляет — int32 Offset = 0;
1245   Записывает в OutPoseVectors[FrameIdx][0] значение FMath::Loge(FMath::Max(InPoseData.RootData.RootScales[FrameIdx].X, UE_SMALL_NUMBER))
1246   Записывает в OutPoseVectors[FrameIdx][1] значение FMath::Loge(FMath::Max(InPoseData.RootData.RootScales[FrameIdx].Y, UE_SMALL_NUMBER))
1247   Записывает в OutPoseVectors[FrameIdx][2] значение FMath::Loge(FMath::Max(InPoseData.RootData.RootScales[FrameIdx].Z, UE_SMALL_NUMBER))
1249   Объявляет — const FVector3f LocalRootLinearVelocity = InPoseData.RootData.RootRotations[FrameIdx].UnrotateVector(InPoseData.RootData.RootLinearVelocities[FrameIdx]);
1250   Объявляет — const FVector3f LocalRootAngularVelocity = InPoseData.RootData.RootRotations[FrameIdx].UnrotateVector(InPoseData.RootData.RootAngularVelocities[FrameIdx]);
1252   Записывает в OutPoseVectors[FrameIdx][3] значение LocalRootLinearVelocity.X
1253   Записывает в OutPoseVectors[FrameIdx][4] значение LocalRootLinearVelocity.Y
1254   Записывает в OutPoseVectors[FrameIdx][5] значение LocalRootLinearVelocity.Z
1256   Записывает в OutPoseVectors[FrameIdx][6] значение LocalRootAngularVelocity.X
1257   Записывает в OutPoseVectors[FrameIdx][7] значение LocalRootAngularVelocity.Y
1258   Записывает в OutPoseVectors[FrameIdx][8] значение LocalRootAngularVelocity.Z
1260   Записывает в OutPoseVectors[FrameIdx][9] значение InPoseData.RootData.RootScalarVelocities[FrameIdx].X
1261   Записывает в OutPoseVectors[FrameIdx][10] значение InPoseData.RootData.RootScalarVelocities[FrameIdx].Y
1262   Записывает в OutPoseVectors[FrameIdx][11] значение InPoseData.RootData.RootScalarVelocities[FrameIdx].Z
1264   Обновляет Offset операцией += с 12
1266   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneLocationNum; BoneIdx++)
1268     Объявляет — const int32 BoneLocationIdx = BoneLocationPoseDataIndices[BoneIdx];
1269     Объявляет — const FVector3f BoneLocation = BoneLocationIdx != INDEX_NONE ? InPoseData.LocalBoneData.BoneLocations[FrameIdx][BoneLocationIdx] : DefaultBoneLocations[BoneLocationIndices[BoneIdx]];
1273     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 0] значение BoneLocation.X
1274     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 1] значение BoneLocation.Y
1275     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 2] значение BoneLocation.Z
1277   Обновляет Offset операцией += с BoneLocationNum * 3
1279   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneRotationNum; BoneIdx++)
1281     Объявляет — const int32 BoneRotationIdx = BoneRotationPoseDataIndices[BoneIdx];
1282     Объявляет — const FQuat4f BoneRotation = BoneRotationIdx != INDEX_NONE ? InPoseData.LocalBoneData.BoneRotations[FrameIdx][BoneRotationIdx] : DefaultBoneRotations[BoneRotationIndices[BoneIdx]];
1286     Объявляет — const FVector3f BoneRotationForward = BoneRotation.RotateVector(FVector3f::ForwardVector);
1287     Объявляет — const FVector3f BoneRotationRight = BoneRotation.RotateVector(FVector3f::RightVector);
1289     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 0] значение BoneRotationForward.X
1290     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 1] значение BoneRotationForward.Y
1291     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 2] значение BoneRotationForward.Z
1292     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 3] значение BoneRotationRight.X
1293     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 4] значение BoneRotationRight.Y
1294     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 5] значение BoneRotationRight.Z
1296   Обновляет Offset операцией += с BoneRotationNum * 6
1298   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneScaleNum; BoneIdx++)
1300     Объявляет — const int32 BoneScaleIdx = BoneScalePoseDataIndices[BoneIdx];
1301     Объявляет — const FVector3f BoneScale = BoneScaleIdx != INDEX_NONE ? InPoseData.LocalBoneData.BoneScales[FrameIdx][BoneScaleIdx] : DefaultBoneScales[BoneScaleIndices[BoneIdx]];
1305     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 0] значение FMath::Loge(FMath::Max(BoneScale.X, UE_SMALL_NUMBER))
1306     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 1] значение FMath::Loge(FMath::Max(BoneScale.Y, UE_SMALL_NUMBER))
1307     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 2] значение FMath::Loge(FMath::Max(BoneScale.Z, UE_SMALL_NUMBER))
1309   Обновляет Offset операцией += с BoneScaleNum * 3
1311   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneLocationNum; BoneIdx++)
1313     Объявляет — const int32 BoneLocationIdx = BoneLocationPoseDataIndices[BoneIdx];
1314     Объявляет — const FVector3f BoneLinearVelocity = BoneLocationIdx != INDEX_NONE ? InPoseData.LocalBoneData.BoneLinearVelocities[FrameIdx][BoneLocationIdx] : FVector3f::ZeroVector;
1318     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 0] значение BoneLinearVelocity.X
1319     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 1] значение BoneLinearVelocity.Y
1320     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 2] значение BoneLinearVelocity.Z
1322   Обновляет Offset операцией += с BoneLocationNum * 3
1324   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneRotationNum; BoneIdx++)
1326     Объявляет — const int32 BoneRotationIdx = BoneRotationPoseDataIndices[BoneIdx];
1327     Объявляет — const FVector3f BoneAngularVelocity = BoneRotationIdx != INDEX_NONE ? InPoseData.LocalBoneData.BoneAngularVelocities[FrameIdx][BoneRotationIdx] : FVector3f::ZeroVector;
1331     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 0] значение BoneAngularVelocity.X
1332     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 1] значение BoneAngularVelocity.Y
1333     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 2] значение BoneAngularVelocity.Z
1335   Обновляет Offset операцией += с BoneRotationNum * 3
1337   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneScaleNum; BoneIdx++)
1339     Объявляет — const int32 BoneScaleIdx = BoneScalePoseDataIndices[BoneIdx];
1340     Объявляет — const FVector3f BoneScalarVelocity = BoneScaleIdx != INDEX_NONE ? InPoseData.LocalBoneData.BoneScalarVelocities[FrameIdx][BoneScaleIdx] : FVector3f::ZeroVector;
1344     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 0] значение BoneScalarVelocity.X
1345     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 1] значение BoneScalarVelocity.Y
1346     Записывает в OutPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 2] значение BoneScalarVelocity.Z
1348   Обновляет Offset операцией += с BoneScaleNum * 3
1350   Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
1352     Объявляет — const EAnimDatabaseAttributeType AttributeType = InPoseData.AttributeData.GetAttributeType(AttributeIdx);
1353     Объявляет — const int32 AttributeOffet = InPoseData.AttributeData.GetAttributeOffset(AttributeIdx);
1354     Объявляет — const int32 AttributeSize = InPoseData.AttributeData.GetAttributeSize(AttributeIdx);
1355     Объявляет — const int32 PoseVectorFrameAttributeSize = AttributeTypeEncodingSize(AttributeType);
1357     Записывает в OutPoseVectors[FrameIdx][Offset + 0] значение InPoseData.AttributeData.AttributeActive[FrameIdx][AttributeIdx] ? 1.0 : -1.0f
1359     Если (InPoseData.AttributeData.AttributeActive[FrameIdx][AttributeIdx])
1361       Выбор ветви — switch (AttributeType)
1363         Ветка EAnimDatabaseAttributeType::Null
1365           Выходит из ближайшего цикла или switch — break;
1368         Ветка EAnimDatabaseAttributeType::Bool
1370           Записывает в OutPoseVectors[FrameIdx][Offset + 1] значение (InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 0] > 0.0f) ? 1.0f : -1.0f
1371           Выходит из ближайшего цикла или switch — break;
1374         Ветка EAnimDatabaseAttributeType::Float
1376           Записывает в OutPoseVectors[FrameIdx][Offset + 1] значение InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 0]
1377           Выходит из ближайшего цикла или switch — break;
1380         Ветка EAnimDatabaseAttributeType::Location
1381         Ветка EAnimDatabaseAttributeType::LinearVelocity
1382         Ветка EAnimDatabaseAttributeType::AngularVelocity
1383         Ветка EAnimDatabaseAttributeType::ScalarVelocity
1384         Ветка EAnimDatabaseAttributeType::Direction
1386           Записывает в OutPoseVectors[FrameIdx][Offset + 1] значение InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 0]
1387           Записывает в OutPoseVectors[FrameIdx][Offset + 2] значение InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 1]
1388           Записывает в OutPoseVectors[FrameIdx][Offset + 3] значение InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 2]
1389           Выходит из ближайшего цикла или switch — break;
1392         Ветка EAnimDatabaseAttributeType::Rotation
1394           Объявляет — const FQuat4f FrameAttributeRotation = FQuat4f( InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 0], InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 1], InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 2], InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 3]);
1400           Объявляет — const FVector3f BoneRotationForward = FrameAttributeRotation.RotateVector(FVector3f::ForwardVector);
1401           Объявляет — const FVector3f BoneRotationRight = FrameAttributeRotation.RotateVector(FVector3f::RightVector);
1403           Записывает в OutPoseVectors[FrameIdx][Offset + 1] значение BoneRotationForward.X
1404           Записывает в OutPoseVectors[FrameIdx][Offset + 2] значение BoneRotationForward.Y
1405           Записывает в OutPoseVectors[FrameIdx][Offset + 3] значение BoneRotationForward.Z
1406           Записывает в OutPoseVectors[FrameIdx][Offset + 4] значение BoneRotationRight.X
1407           Записывает в OutPoseVectors[FrameIdx][Offset + 5] значение BoneRotationRight.Y
1408           Записывает в OutPoseVectors[FrameIdx][Offset + 6] значение BoneRotationRight.Z
1409           Выходит из ближайшего цикла или switch — break;
1412         Ветка EAnimDatabaseAttributeType::Scale
1414           Записывает в OutPoseVectors[FrameIdx][Offset + 1] значение FMath::Loge(FMath::Max(InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 0], UE_SMALL_NUMBER))
1415           Записывает в OutPoseVectors[FrameIdx][Offset + 2] значение FMath::Loge(FMath::Max(InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 1], UE_SMALL_NUMBER))
1416           Записывает в OutPoseVectors[FrameIdx][Offset + 3] значение FMath::Loge(FMath::Max(InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 2], UE_SMALL_NUMBER))
1417           Выходит из ближайшего цикла или switch — break;
1420         Ветка EAnimDatabaseAttributeType::Transform
1422           Объявляет — const FQuat4f FrameAttributeTransform = FQuat4f( InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 3], InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 4], InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 5], InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 6]);
1428           Объявляет — const FVector3f BoneTransformForward = FrameAttributeTransform.RotateVector(FVector3f::ForwardVector);
1429           Объявляет — const FVector3f BoneTransformRight = FrameAttributeTransform.RotateVector(FVector3f::RightVector);
1431           Записывает в OutPoseVectors[FrameIdx][Offset + 1] значение InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 0]
1432           Записывает в OutPoseVectors[FrameIdx][Offset + 2] значение InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 1]
1433           Записывает в OutPoseVectors[FrameIdx][Offset + 3] значение InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 2]
1434           Записывает в OutPoseVectors[FrameIdx][Offset + 4] значение BoneTransformForward.X
1435           Записывает в OutPoseVectors[FrameIdx][Offset + 5] значение BoneTransformForward.Y
1436           Записывает в OutPoseVectors[FrameIdx][Offset + 6] значение BoneTransformForward.Z
1437           Записывает в OutPoseVectors[FrameIdx][Offset + 7] значение BoneTransformRight.X
1438           Записывает в OutPoseVectors[FrameIdx][Offset + 8] значение BoneTransformRight.Y
1439           Записывает в OutPoseVectors[FrameIdx][Offset + 9] значение BoneTransformRight.Z
1440           Записывает в OutPoseVectors[FrameIdx][Offset + 10] значение FMath::Loge(FMath::Max(InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 7], UE_SMALL_NUMBER))
1441           Записывает в OutPoseVectors[FrameIdx][Offset + 11] значение FMath::Loge(FMath::Max(InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 8], UE_SMALL_NUMBER))
1442           Записывает в OutPoseVectors[FrameIdx][Offset + 12] значение FMath::Loge(FMath::Max(InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 9], UE_SMALL_NUMBER))
1443           Выходит из ближайшего цикла или switch — break;
1446         Ветка EAnimDatabaseAttributeType::Event
1448           Объявляет — const float TimeUntilEventKnown = InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 0];
1449           Объявляет — const float TimeUntilEvent = InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 1];
1451           Если (TimeUntilEventKnown == 0.0f)
1453             Записывает в OutPoseVectors[FrameIdx][Offset + 1] значение 0.0f
1454             Записывает в OutPoseVectors[FrameIdx][Offset + 2] значение -1.0f
1456           Иначе
1458             Объявляет — const float Aprehension = 1.0f;
1459             Объявляет — const float AprehensionPadding = 0.1f;
1460             Объявляет — const float ClampedTimeUntilEvent = FMath::Clamp(TimeUntilEvent / (Aprehension + AprehensionPadding), -1.0f, 1.0f);
1461             Записывает в OutPoseVectors[FrameIdx][Offset + 1] значение FMath::Sin(UE_PI * ClampedTimeUntilEvent)
1462             Записывает в OutPoseVectors[FrameIdx][Offset + 2] значение FMath::Cos(UE_PI * ClampedTimeUntilEvent)
1465           Выходит из ближайшего цикла или switch — break;
1468         Ветка EAnimDatabaseAttributeType::Angle
1470           Записывает в OutPoseVectors[FrameIdx][Offset + 1] значение FMath::Sin(InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 0])
1471           Записывает в OutPoseVectors[FrameIdx][Offset + 2] значение FMath::Cos(InPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffet + 0])
1472           Выходит из ближайшего цикла или switch — break;
1475         Ветка default
1477           Вызывает checkNoEntry()
1478           Выходит из ближайшего цикла или switch — break;
1482     Иначе
1484       Вызывает Learning::Array::Zero(OutPoseVectors[FrameIdx].Slice(Offset + 1, PoseVectorFrameAttributeSize - 1))
1487     Обновляет Offset операцией += с PoseVectorFrameAttributeSize
1490   Вызывает check(Offset == PoseVectorSize(BoneLocationNum, BoneRotationNum, BoneScaleNum, InPoseData.GetAttributeTypes()))
```

<a id="sym-208348"></a>

## UE::AnimDatabase::PoseData::FromPoseVectors

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1494 · function

```
void UE::AnimDatabase::PoseData::FromPoseVectors(const FPoseDataView & OutPoseData,const TLearningArrayView<2,const float> InPoseVectors,const TLearningArrayView<1,const FVector> InRootLocations,const TLearningArrayView<1,const FQuat4f> InRootRotations,const Learning::FIndexSet BoneLocationIndices,const Learning::FIndexSet BoneRotationIndices,const Learning::FIndexSet BoneScaleIndices,const TLearningArrayView<1,const FVector3f> DefaultBoneLocations,const TLearningArrayView<1,const FQuat4f> DefaultBoneRotations,const TLearningArrayView<1,const FVector3f> DefaultBoneScales)
```

AST · строки 1494–1518

```
1506 Вызывает FromPoseVectors( OutPoseData, InPoseVectors, InRootLocations, InRootRotations, BoneLocationIndices, BoneRotationIndices, BoneScaleIndices, DefaultBoneLocations, DefaultBoneRotations, DefaultBoneScales, Learning::FIndexSet(0, OutPoseData.GetBoneNum()))
```

<a id="sym-208349"></a>

## UE::AnimDatabase::PoseData::FromPoseVectors

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1520 · function

```
void UE::AnimDatabase::PoseData::FromPoseVectors(const FPoseDataView & OutPoseData,const TLearningArrayView<2,const float> InPoseVectors,const TLearningArrayView<1,const FVector> InRootLocations,const TLearningArrayView<1,const FQuat4f> InRootRotations,const Learning::FIndexSet BoneLocationIndices,const Learning::FIndexSet BoneRotationIndices,const Learning::FIndexSet BoneScaleIndices,const TLearningArrayView<1,const FVector3f> DefaultBoneLocations,const TLearningArrayView<1,const FQuat4f> DefaultBoneRotations,const TLearningArrayView<1,const FVector3f> DefaultBoneScales,const Learning::FIndexSet BoneIndices)
```

AST · строки 1520–1932

```
1533 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::FromPoseVectors)
1535 Объявляет — const int32 BoneLocationNum = BoneLocationIndices.Num();
1536 Объявляет — const int32 BoneRotationNum = BoneRotationIndices.Num();
1537 Объявляет — const int32 BoneScaleNum = BoneScaleIndices.Num();
1538 Объявляет — const int32 FrameNum = InPoseVectors.Num<0>();
1539 Объявляет — const int32 BoneNum = BoneIndices.Num();
1540 Объявляет — const int32 AttributeNum = OutPoseData.GetAttributeNum();
1542 Вызывает check(OutPoseData.GetFrameNum() == FrameNum)
1543 Вызывает check(OutPoseData.GetBoneNum() == BoneNum)
1544 Вызывает check(InPoseVectors.Num<1>() == PoseVectorSize(BoneLocationNum, BoneRotationNum, BoneScaleNum, OutPoseData.GetAttributeTypes()))
1545 Вызывает check(InRootLocations.Num<0>() == FrameNum)
1546 Вызывает check(InRootRotations.Num<0>() == FrameNum)
1547 Вызывает check(Math::BoneIndicesAreSortedAndUnique(BoneIndices))
1549 Вызывает Learning::Array::Copy(OutPoseData.RootData.RootLocations, InRootLocations)
1550 Вызывает Learning::Array::Copy(OutPoseData.RootData.RootRotations, InRootRotations)
1552 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
1554   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
1556     Записывает в OutPoseData.LocalBoneData.BoneLocations[FrameIdx][BoneIdx] значение DefaultBoneLocations[BoneIndices[BoneIdx]]
1557     Записывает в OutPoseData.LocalBoneData.BoneRotations[FrameIdx][BoneIdx] значение DefaultBoneRotations[BoneIndices[BoneIdx]]
1558     Записывает в OutPoseData.LocalBoneData.BoneScales[FrameIdx][BoneIdx] значение DefaultBoneScales[BoneIndices[BoneIdx]]
1562 Вызывает Learning::Array::Zero(OutPoseData.LocalBoneData.BoneLinearVelocities)
1563 Вызывает Learning::Array::Zero(OutPoseData.LocalBoneData.BoneAngularVelocities)
1564 Вызывает Learning::Array::Zero(OutPoseData.LocalBoneData.BoneScalarVelocities)
1566 Объявляет — TArray<int32, TInlineAllocator<128>> BoneLocationPoseDataIndices;
1567 Объявляет — TArray<int32, TInlineAllocator<128>> BoneRotationPoseDataIndices;
1568 Объявляет — TArray<int32, TInlineAllocator<128>> BoneScalePoseDataIndices;
1570 Вызывает BoneLocationPoseDataIndices.SetNumUninitialized(BoneLocationNum)
1571 Вызывает BoneRotationPoseDataIndices.SetNumUninitialized(BoneRotationNum)
1572 Вызывает BoneScalePoseDataIndices.SetNumUninitialized(BoneScaleNum)
1574 Вызывает Math::BoneFindIndicesOf(BoneLocationPoseDataIndices, BoneLocationIndices, BoneIndices)
1575 Вызывает Math::BoneFindIndicesOf(BoneRotationPoseDataIndices, BoneRotationIndices, BoneIndices)
1576 Вызывает Math::BoneFindIndicesOf(BoneScalePoseDataIndices, BoneScaleIndices, BoneIndices)
1578 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
1580   Объявляет — int32 Offset = 0;
1582   Объявляет — static constexpr float MaxLogScale = 10.0f;
1584   Записывает в OutPoseData.RootData.RootScales[FrameIdx] значение FVector3f( FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][0], MaxLogScale)), FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][1], MaxLogScale)), FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][2], MaxLogScale)))
1589   Объявляет — const FVector3f LocalRootLinearVelocity = FVector3f(InPoseVectors[FrameIdx][3], InPoseVectors[FrameIdx][4], InPoseVectors[FrameIdx][5]);
1590   Объявляет — const FVector3f LocalRootAngularVelocity = FVector3f(InPoseVectors[FrameIdx][6], InPoseVectors[FrameIdx][7], InPoseVectors[FrameIdx][8]);
1592   Записывает в OutPoseData.RootData.RootLinearVelocities[FrameIdx] значение OutPoseData.RootData.RootRotations[FrameIdx].RotateVector(LocalRootLinearVelocity)
1593   Записывает в OutPoseData.RootData.RootAngularVelocities[FrameIdx] значение OutPoseData.RootData.RootRotations[FrameIdx].RotateVector(LocalRootAngularVelocity)
1594   Записывает в OutPoseData.RootData.RootScalarVelocities[FrameIdx] значение FVector3f(InPoseVectors[FrameIdx][9], InPoseVectors[FrameIdx][10], InPoseVectors[FrameIdx][11])
1596   Обновляет Offset операцией += с 12
1598   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
1599     Вызывает ispc::AnimDatabaseFromPoseVectorCopyVector3( (float*)OutPoseData.LocalBoneData.BoneLocations[FrameIdx].GetData(), InPoseVectors[FrameIdx].GetData(), BoneLocationPoseDataIndices.GetData(), BoneLocationNum, Offset)
1605     Ветка препроцессора — #else
1606       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneLocationNum; BoneIdx++)
1608         Объявляет — const int32 BoneLocationIdx = BoneLocationPoseDataIndices[BoneIdx];
1610         Если (BoneLocationIdx != INDEX_NONE)
1612           Записывает в OutPoseData.LocalBoneData.BoneLocations[FrameIdx][BoneLocationIdx].X значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 0]
1613           Записывает в OutPoseData.LocalBoneData.BoneLocations[FrameIdx][BoneLocationIdx].Y значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 1]
1614           Записывает в OutPoseData.LocalBoneData.BoneLocations[FrameIdx][BoneLocationIdx].Z значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 2]
1618   Обновляет Offset операцией += с BoneLocationNum * 3
1620   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
1621     Вызывает ispc::AnimDatabaseFromPoseVectorCopyRotation( (float*)OutPoseData.LocalBoneData.BoneRotations[FrameIdx].GetData(), InPoseVectors[FrameIdx].GetData(), BoneRotationPoseDataIndices.GetData(), BoneRotationNum, Offset)
1627     Ветка препроцессора — #else
1628       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneRotationNum; BoneIdx++)
1630         Объявляет — const int32 BoneRotationIdx = BoneRotationPoseDataIndices[BoneIdx];
1632         Если (BoneRotationIdx != INDEX_NONE)
1634           Объявляет — FVector3f BoneRotationForward, BoneRotationRight, BoneRotationUp;
1636           Записывает в BoneRotationForward значение FVector3f( InPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 0], InPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 1], InPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 2])
1641           Записывает в BoneRotationRight значение FVector3f( InPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 3], InPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 4], InPoseVectors[FrameIdx][Offset + BoneIdx * 6 + 5])
1646           Записывает в BoneRotationUp значение BoneRotationForward.Cross(BoneRotationRight).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::UpVector)
1647           Записывает в BoneRotationRight значение BoneRotationUp.Cross(BoneRotationForward).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::RightVector)
1648           Записывает в BoneRotationForward значение BoneRotationForward.GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector)
1650           Объявляет — FMatrix44f RotationMatrix = FMatrix44f::Identity;
1651           Вызывает RotationMatrix.SetAxis(0, BoneRotationForward)
1652           Вызывает RotationMatrix.SetAxis(1, BoneRotationRight)
1653           Вызывает RotationMatrix.SetAxis(2, BoneRotationUp)
1655           Записывает в OutPoseData.LocalBoneData.BoneRotations[FrameIdx][BoneRotationIdx] значение RotationMatrix.ToQuat()
1660   Обновляет Offset операцией += с BoneRotationNum * 6
1662   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
1663     Вызывает ispc::AnimDatabaseFromPoseVectorCopyScale( (float*)OutPoseData.LocalBoneData.BoneScales[FrameIdx].GetData(), InPoseVectors[FrameIdx].GetData(), BoneScalePoseDataIndices.GetData(), BoneScaleNum, Offset, MaxLogScale)
1670     Ветка препроцессора — #else
1671       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneScaleNum; BoneIdx++)
1673         Объявляет — const int32 BoneScaleIdx = BoneScalePoseDataIndices[BoneIdx];
1675         Если (BoneScaleIdx != INDEX_NONE)
1677           Записывает в OutPoseData.LocalBoneData.BoneScales[FrameIdx][BoneScaleIdx].X значение FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 0], MaxLogScale))
1678           Записывает в OutPoseData.LocalBoneData.BoneScales[FrameIdx][BoneScaleIdx].Y значение FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 1], MaxLogScale))
1679           Записывает в OutPoseData.LocalBoneData.BoneScales[FrameIdx][BoneScaleIdx].Z значение FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 2], MaxLogScale))
1684   Обновляет Offset операцией += с BoneScaleNum * 3
1686   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
1687     Вызывает ispc::AnimDatabaseFromPoseVectorCopyVector3( (float*)OutPoseData.LocalBoneData.BoneLinearVelocities[FrameIdx].GetData(), InPoseVectors[FrameIdx].GetData(), BoneLocationPoseDataIndices.GetData(), BoneLocationNum, Offset)
1693     Ветка препроцессора — #else
1694       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneLocationNum; BoneIdx++)
1696         Объявляет — const int32 BoneLocationIdx = BoneLocationPoseDataIndices[BoneIdx];
1698         Если (BoneLocationIdx != INDEX_NONE)
1700           Записывает в OutPoseData.LocalBoneData.BoneLinearVelocities[FrameIdx][BoneLocationIdx].X значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 0]
1701           Записывает в OutPoseData.LocalBoneData.BoneLinearVelocities[FrameIdx][BoneLocationIdx].Y значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 1]
1702           Записывает в OutPoseData.LocalBoneData.BoneLinearVelocities[FrameIdx][BoneLocationIdx].Z значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 2]
1707   Обновляет Offset операцией += с BoneLocationNum * 3
1709   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
1710     Вызывает ispc::AnimDatabaseFromPoseVectorCopyVector3( (float*)OutPoseData.LocalBoneData.BoneAngularVelocities[FrameIdx].GetData(), InPoseVectors[FrameIdx].GetData(), BoneRotationPoseDataIndices.GetData(), BoneRotationNum, Offset)
1716     Ветка препроцессора — #else
1717       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneRotationNum; BoneIdx++)
1719         Объявляет — const int32 BoneRotationIdx = BoneRotationPoseDataIndices[BoneIdx];
1721         Если (BoneRotationIdx != INDEX_NONE)
1723           Записывает в OutPoseData.LocalBoneData.BoneAngularVelocities[FrameIdx][BoneRotationIdx].X значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 0]
1724           Записывает в OutPoseData.LocalBoneData.BoneAngularVelocities[FrameIdx][BoneRotationIdx].Y значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 1]
1725           Записывает в OutPoseData.LocalBoneData.BoneAngularVelocities[FrameIdx][BoneRotationIdx].Z значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 2]
1730   Обновляет Offset операцией += с BoneRotationNum * 3
1732   Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
1733     Вызывает ispc::AnimDatabaseFromPoseVectorCopyVector3( (float*)OutPoseData.LocalBoneData.BoneScalarVelocities[FrameIdx].GetData(), InPoseVectors[FrameIdx].GetData(), BoneScalePoseDataIndices.GetData(), BoneScaleNum, Offset)
1739     Ветка препроцессора — #else
1740       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneScaleNum; BoneIdx++)
1742         Объявляет — const int32 BoneScaleIdx = BoneScalePoseDataIndices[BoneIdx];
1744         Если (BoneScaleIdx != INDEX_NONE)
1746           Записывает в OutPoseData.LocalBoneData.BoneScalarVelocities[FrameIdx][BoneScaleIdx].X значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 0]
1747           Записывает в OutPoseData.LocalBoneData.BoneScalarVelocities[FrameIdx][BoneScaleIdx].Y значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 1]
1748           Записывает в OutPoseData.LocalBoneData.BoneScalarVelocities[FrameIdx][BoneScaleIdx].Z значение InPoseVectors[FrameIdx][Offset + BoneIdx * 3 + 2]
1753   Обновляет Offset операцией += с BoneScaleNum * 3
1755   Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
1757     Объявляет — const EAnimDatabaseAttributeType AttributeType = OutPoseData.AttributeData.GetAttributeType(AttributeIdx);
1758     Объявляет — const int32 AttributeOffset = OutPoseData.AttributeData.GetAttributeOffset(AttributeIdx);
1759     Объявляет — const int32 AttributeSize = OutPoseData.AttributeData.GetAttributeSize(AttributeIdx);
1760     Объявляет — const int32 PoseVectorFrameAttributeSize = AttributeTypeEncodingSize(AttributeType);
1762     Записывает в OutPoseData.AttributeData.AttributeActive[FrameIdx][AttributeIdx] значение InPoseVectors[FrameIdx][Offset + 0] > 0.0f
1764     Если (OutPoseData.AttributeData.AttributeActive[FrameIdx][AttributeIdx])
1766       Выбор ветви — switch (AttributeType)
1768         Ветка EAnimDatabaseAttributeType::Null
1770           Выходит из ближайшего цикла или switch — break;
1773         Ветка EAnimDatabaseAttributeType::Bool
1775           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 0] значение InPoseVectors[FrameIdx][Offset + 1] > 0.0f ? 1.0f : 0.0f
1776           Выходит из ближайшего цикла или switch — break;
1779         Ветка EAnimDatabaseAttributeType::Float
1781           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 0] значение InPoseVectors[FrameIdx][Offset + 1]
1782           Выходит из ближайшего цикла или switch — break;
1785         Ветка EAnimDatabaseAttributeType::Location
1786         Ветка EAnimDatabaseAttributeType::LinearVelocity
1787         Ветка EAnimDatabaseAttributeType::AngularVelocity
1788         Ветка EAnimDatabaseAttributeType::ScalarVelocity
1790           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 0] значение InPoseVectors[FrameIdx][Offset + 1]
1791           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 1] значение InPoseVectors[FrameIdx][Offset + 2]
1792           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 2] значение InPoseVectors[FrameIdx][Offset + 3]
1793           Выходит из ближайшего цикла или switch — break;
1796         Ветка EAnimDatabaseAttributeType::Direction
1798           Объявляет — const FVector3f FrameAttributeDirection = FVector3f( InPoseVectors[FrameIdx][Offset + 1], InPoseVectors[FrameIdx][Offset + 2], InPoseVectors[FrameIdx][Offset + 3]).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector);
1803           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 0] значение FrameAttributeDirection.X
1804           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 1] значение FrameAttributeDirection.Y
1805           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 2] значение FrameAttributeDirection.Z
1806           Выходит из ближайшего цикла или switch — break;
1809         Ветка EAnimDatabaseAttributeType::Rotation
1811           Объявляет — FVector3f FrameAttributeRotationForward, FrameAttributeRotationRight, FrameAttributeRotationUp;
1813           Записывает в FrameAttributeRotationForward значение FVector3f( InPoseVectors[FrameIdx][Offset + 1], InPoseVectors[FrameIdx][Offset + 2], InPoseVectors[FrameIdx][Offset + 3])
1818           Записывает в FrameAttributeRotationRight значение FVector3f( InPoseVectors[FrameIdx][Offset + 4], InPoseVectors[FrameIdx][Offset + 5], InPoseVectors[FrameIdx][Offset + 6])
1823           Записывает в FrameAttributeRotationUp значение FrameAttributeRotationForward.Cross(FrameAttributeRotationRight).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::UpVector)
1824           Записывает в FrameAttributeRotationRight значение FrameAttributeRotationUp.Cross(FrameAttributeRotationForward).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::RightVector)
1825           Записывает в FrameAttributeRotationForward значение FrameAttributeRotationForward.GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector)
1827           Объявляет — FMatrix44f FrameAttributeRotationMatrix = FMatrix44f::Identity;
1828           Вызывает FrameAttributeRotationMatrix.SetAxis(0, FrameAttributeRotationForward)
1829           Вызывает FrameAttributeRotationMatrix.SetAxis(1, FrameAttributeRotationRight)
1830           Вызывает FrameAttributeRotationMatrix.SetAxis(2, FrameAttributeRotationUp)
1832           Объявляет — const FQuat4f FrameAttributeRotationQuat = FrameAttributeRotationMatrix.ToQuat();
1834           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 0] значение FrameAttributeRotationQuat.X
1835           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 1] значение FrameAttributeRotationQuat.Y
1836           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 2] значение FrameAttributeRotationQuat.Z
1837           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 3] значение FrameAttributeRotationQuat.W
1838           Выходит из ближайшего цикла или switch — break;
1841         Ветка EAnimDatabaseAttributeType::Scale
1843           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 0] значение FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][Offset + 1], MaxLogScale))
1844           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 1] значение FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][Offset + 2], MaxLogScale))
1845           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 2] значение FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][Offset + 3], MaxLogScale))
1846           Выходит из ближайшего цикла или switch — break;
1849         Ветка EAnimDatabaseAttributeType::Transform
1851           Объявляет — FVector3f FrameAttributeTransformForward, FrameAttributeTransformRight, FrameAttributeTransformUp;
1853           Записывает в FrameAttributeTransformForward значение FVector3f( InPoseVectors[FrameIdx][Offset + 4], InPoseVectors[FrameIdx][Offset + 5], InPoseVectors[FrameIdx][Offset + 6])
1858           Записывает в FrameAttributeTransformRight значение FVector3f( InPoseVectors[FrameIdx][Offset + 7], InPoseVectors[FrameIdx][Offset + 8], InPoseVectors[FrameIdx][Offset + 9])
1863           Записывает в FrameAttributeTransformUp значение FrameAttributeTransformForward.Cross(FrameAttributeTransformRight).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::UpVector)
1864           Записывает в FrameAttributeTransformRight значение FrameAttributeTransformUp.Cross(FrameAttributeTransformForward).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::RightVector)
1865           Записывает в FrameAttributeTransformForward значение FrameAttributeTransformForward.GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector)
1867           Объявляет — FMatrix44f FrameAttributeTransformMatrix = FMatrix44f::Identity;
1868           Вызывает FrameAttributeTransformMatrix.SetAxis(0, FrameAttributeTransformForward)
1869           Вызывает FrameAttributeTransformMatrix.SetAxis(1, FrameAttributeTransformRight)
1870           Вызывает FrameAttributeTransformMatrix.SetAxis(2, FrameAttributeTransformUp)
1872           Объявляет — const FQuat4f FrameAttributeTransformQuat = FrameAttributeTransformMatrix.ToQuat();
1874           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 0] значение InPoseVectors[FrameIdx][Offset + 1]
1875           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 1] значение InPoseVectors[FrameIdx][Offset + 2]
1876           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 2] значение InPoseVectors[FrameIdx][Offset + 3]
1877           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 3] значение FrameAttributeTransformQuat.X
1878           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 4] значение FrameAttributeTransformQuat.Y
1879           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 5] значение FrameAttributeTransformQuat.Z
1880           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 6] значение FrameAttributeTransformQuat.W
1881           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 7] значение FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][Offset + 10], MaxLogScale))
1882           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 8] значение FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][Offset + 11], MaxLogScale))
1883           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 9] значение FMath::Exp(FMath::Min(InPoseVectors[FrameIdx][Offset + 12], MaxLogScale))
1884           Выходит из ближайшего цикла или switch — break;
1887         Ветка EAnimDatabaseAttributeType::Event
1889           Объявляет — const float Aprehension = 1.0f;
1890           Объявляет — const float AprehensionPadding = 0.1f;
1891           Объявляет — const float TimeUntilEvent = (Aprehension + AprehensionPadding) * (FMath::Atan2( InPoseVectors[FrameIdx][Offset + 1], InPoseVectors[FrameIdx][Offset + 2]) / UE_PI);
1895           Если (TimeUntilEvent < +Aprehension && TimeUntilEvent > -Aprehension)
1897             Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 0] значение 1.0f
1898             Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 1] значение TimeUntilEvent
1900           Иначе
1902             Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 0] значение 0.0f
1903             Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 1] значение UE_MAX_FLT
1906           Выходит из ближайшего цикла или switch — break;
1909         Ветка EAnimDatabaseAttributeType::Angle
1911           Записывает в OutPoseData.AttributeData.AttributeData[FrameIdx][AttributeOffset + 0] значение FMath::Atan2(InPoseVectors[FrameIdx][Offset + 1], InPoseVectors[FrameIdx][Offset + 2])
1912           Выходит из ближайшего цикла или switch — break;
1915         Ветка default
1917           Вызывает checkNoEntry()
1918           Выходит из ближайшего цикла или switch — break;
1922     Иначе
1924       Вызывает Learning::Array::Zero(OutPoseData.AttributeData.AttributeData[FrameIdx].Slice(AttributeOffset, AttributeSize))
1927     Обновляет Offset операцией += с PoseVectorFrameAttributeSize
1930   Вызывает check(Offset == PoseVectorSize(BoneLocationNum, BoneRotationNum, BoneScaleNum, OutPoseData.GetAttributeTypes()))
```

<a id="sym-208350"></a>

## UE::AnimDatabase::PoseData::FitPoseVectorNormalization

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1934 · function

```
void UE::AnimDatabase::PoseData::FitPoseVectorNormalization(TLearningArrayView<1,float> OutPoseVectorOffset,TLearningArrayView<1,float> OutPoseVectorScale,const TLearningArrayView<2,const float> InPoseVectors,const int32 BoneLocationNum,const int32 BoneRotationNum,const int32 BoneScaleNum,const TLearningArrayView<1,const EAnimDatabaseAttributeType> AttributeTypes)
```

AST · строки 1934–2108

```
1943 Вызывает check(OutPoseVectorOffset.Num() == InPoseVectors.Num<1>())
1944 Вызывает check(OutPoseVectorScale.Num() == InPoseVectors.Num<1>())
1945 Вызывает check(InPoseVectors.Num<1>() == PoseVectorSize(BoneLocationNum, BoneRotationNum, BoneScaleNum, AttributeTypes))
1947 Вызывает UE::Learning::SlicedParallelFor(InPoseVectors.Num<1>(), 16, [&OutPoseVectorOffset, &OutPoseVectorScale, &InPoseVectors](const int32 Start, const int32 Length) { Math::ComputeMeanStd( OutPoseVectorOffset, OutPoseVectorScale, InPoseVectors, Start, Length); })
1958 Объявляет — const float Epsilon = UE_SMALL_NUMBER;
1960 Объявляет — int32 Offset = 0;
1962 Объявляет — float RootLogScaleStdMean = 0.0f;
1963 Вызывает Math::ComputeMean(RootLogScaleStdMean, OutPoseVectorScale.Slice(Offset, 3))
1964 Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, 3), FMath::Max(RootLogScaleStdMean, Epsilon))
1965 Обновляет Offset операцией += с 3
1967 Объявляет — float LocalRootLinearVelocityStdMean = 0.0f;
1968 Вызывает Math::ComputeMean(LocalRootLinearVelocityStdMean, OutPoseVectorScale.Slice(Offset, 3))
1969 Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, 3), FMath::Max(LocalRootLinearVelocityStdMean, Epsilon))
1970 Обновляет Offset операцией += с 3
1972 Объявляет — float LocalRootAngularVelocityStdMean = 0.0f;
1973 Вызывает Math::ComputeMean(LocalRootAngularVelocityStdMean, OutPoseVectorScale.Slice(Offset, 3))
1974 Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, 3), FMath::Max(LocalRootAngularVelocityStdMean, Epsilon))
1975 Обновляет Offset операцией += с 3
1977 Объявляет — float RootScalarVelocityStdMean = 0.0f;
1978 Вызывает Math::ComputeMean(RootScalarVelocityStdMean, OutPoseVectorScale.Slice(Offset, 3))
1979 Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, 3), FMath::Max(RootScalarVelocityStdMean, Epsilon))
1980 Обновляет Offset операцией += с 3
1982 Объявляет — float BoneLocationStdMean = 0.0f;
1983 Вызывает Math::ComputeMean(BoneLocationStdMean, OutPoseVectorScale.Slice(Offset, BoneLocationNum * 3))
1984 Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, BoneLocationNum * 3), FMath::Max(BoneLocationStdMean, Epsilon))
1985 Обновляет Offset операцией += с BoneLocationNum * 3
1987 Объявляет — float BoneRotationStdMean = 0.0f;
1988 Вызывает Math::ComputeMean(BoneRotationStdMean, OutPoseVectorScale.Slice(Offset, BoneRotationNum * 6))
1989 Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, BoneRotationNum * 6), FMath::Max(BoneRotationStdMean, Epsilon))
1990 Обновляет Offset операцией += с BoneRotationNum * 6
1992 Объявляет — float BoneScaleStdMean = 0.0f;
1993 Вызывает Math::ComputeMean(BoneScaleStdMean, OutPoseVectorScale.Slice(Offset, BoneScaleNum * 3))
1994 Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, BoneScaleNum * 3), FMath::Max(BoneScaleStdMean, Epsilon))
1995 Обновляет Offset операцией += с BoneScaleNum * 3
1997 Объявляет — float BoneLinearVelocityStdMean = 0.0f;
1998 Вызывает Math::ComputeMean(BoneLinearVelocityStdMean, OutPoseVectorScale.Slice(Offset, BoneLocationNum * 3))
1999 Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, BoneLocationNum * 3), FMath::Max(BoneLinearVelocityStdMean, Epsilon))
2000 Обновляет Offset операцией += с BoneLocationNum * 3
2002 Объявляет — float BoneAngularVelocityStdMean = 0.0f;
2003 Вызывает Math::ComputeMean(BoneAngularVelocityStdMean, OutPoseVectorScale.Slice(Offset, BoneRotationNum * 3))
2004 Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, BoneRotationNum * 3), FMath::Max(BoneAngularVelocityStdMean, Epsilon))
2005 Обновляет Offset операцией += с BoneRotationNum * 3
2007 Объявляет — float BoneScalarVelocityStdMean = 0.0f;
2008 Вызывает Math::ComputeMean(BoneScalarVelocityStdMean, OutPoseVectorScale.Slice(Offset, BoneScaleNum * 3))
2009 Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, BoneScaleNum * 3), FMath::Max(BoneScalarVelocityStdMean, Epsilon))
2010 Обновляет Offset операцией += с BoneScaleNum * 3
2014 Объявляет — const int32 AttributeNum = AttributeTypes.Num();
2016 Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
2018   Объявляет — const EAnimDatabaseAttributeType AttributeType = AttributeTypes[AttributeIdx];
2019   Объявляет — const int32 AttributeEncodingSize = AttributeTypeEncodingSize(AttributeType);
2020   Вызывает check(AttributeEncodingSize >= 1)
2023   Записывает в OutPoseVectorOffset[Offset] значение 0.0f
2024   Записывает в OutPoseVectorScale[Offset] значение 1.0f
2025   Обновляет Offset операцией += с 1
2029   Выбор ветви — switch (AttributeType)
2031     Ветка EAnimDatabaseAttributeType::Null
2033       Выходит из ближайшего цикла или switch — break;
2036     Ветка EAnimDatabaseAttributeType::Bool
2038       Вызывает check(AttributeEncodingSize == 1 + 1)
2041       Вызывает Learning::Array::Set(OutPoseVectorOffset.Slice(Offset, 1), 0.0f)
2042       Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, 1), 1.0f)
2043       Обновляет Offset операцией += с 1
2044       Выходит из ближайшего цикла или switch — break;
2047     Ветка EAnimDatabaseAttributeType::Float
2048     Ветка EAnimDatabaseAttributeType::Angle
2049     Ветка EAnimDatabaseAttributeType::Location
2050     Ветка EAnimDatabaseAttributeType::LinearVelocity
2051     Ветка EAnimDatabaseAttributeType::AngularVelocity
2052     Ветка EAnimDatabaseAttributeType::ScalarVelocity
2053     Ветка EAnimDatabaseAttributeType::Direction
2054     Ветка EAnimDatabaseAttributeType::Rotation
2055     Ветка EAnimDatabaseAttributeType::Scale
2058       Объявляет — float BoneAttributeStdMean = 0.0f;
2059       Вызывает Math::ComputeMean(BoneAttributeStdMean, OutPoseVectorScale.Slice(Offset, AttributeEncodingSize - 1))
2060       Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, AttributeEncodingSize - 1), FMath::Max(BoneAttributeStdMean, Epsilon))
2061       Обновляет Offset операцией += с AttributeEncodingSize - 1
2062       Выходит из ближайшего цикла или switch — break;
2065     Ветка EAnimDatabaseAttributeType::Transform
2068       Вызывает check(AttributeEncodingSize == 1 + 3 + 6 + 3)
2070       Объявляет — float BoneAttributeLocationStdMean = 0.0f;
2071       Вызывает Math::ComputeMean(BoneAttributeLocationStdMean, OutPoseVectorScale.Slice(Offset, 3))
2072       Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, 3), FMath::Max(BoneAttributeLocationStdMean, Epsilon))
2073       Обновляет Offset операцией += с 3
2075       Объявляет — float BoneAttributeRotationStdMean = 0.0f;
2076       Вызывает Math::ComputeMean(BoneAttributeRotationStdMean, OutPoseVectorScale.Slice(Offset, 6))
2077       Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, 6), FMath::Max(BoneAttributeRotationStdMean, Epsilon))
2078       Обновляет Offset операцией += с 6
2080       Объявляет — float BoneAttributeScaleStdMean = 0.0f;
2081       Вызывает Math::ComputeMean(BoneAttributeScaleStdMean, OutPoseVectorScale.Slice(Offset, 3))
2082       Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, 3), FMath::Max(BoneAttributeScaleStdMean, Epsilon))
2083       Обновляет Offset операцией += с 3
2085       Выходит из ближайшего цикла или switch — break;
2088     Ветка EAnimDatabaseAttributeType::Event
2090       Вызывает check(AttributeEncodingSize == 1 + 2)
2093       Вызывает Learning::Array::Set(OutPoseVectorOffset.Slice(Offset, 2), 0.0f)
2094       Вызывает Learning::Array::Set(OutPoseVectorScale.Slice(Offset, 2), 1.0f)
2095       Обновляет Offset операцией += с 2
2096       Выходит из ближайшего цикла или switch — break;
2099     Ветка default
2101       Вызывает checkNoEntry()
2102       Выходит из ближайшего цикла или switch — break;
2107 Вызывает check(Offset == PoseVectorSize(BoneLocationNum, BoneRotationNum, BoneScaleNum, AttributeTypes))
```

<a id="sym-208351"></a>

## UE::AnimDatabase::PoseData::FitPoseVectorNormalization::__anon95c1a8c00202

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 1948 · function

```
UE::AnimDatabase::PoseData::FitPoseVectorNormalization::__anon95c1a8c00202(const int32 Start, const int32 Length)
```

Лямбда AST · строки 1948–1954

```
1947 Захват лямбды — [&OutPoseVectorOffset, &OutPoseVectorScale, &InPoseVectors]
1949 Вызывает Math::ComputeMeanStd( OutPoseVectorOffset, OutPoseVectorScale, InPoseVectors, Start, Length)
```

<a id="sym-208352"></a>

## UE::AnimDatabase::PoseData::ComputePoseVectorWeightsFromDescendantBoneLengths

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2110 · function

```
void UE::AnimDatabase::PoseData::ComputePoseVectorWeightsFromDescendantBoneLengths(TLearningArrayView<1,float> OutPoseVectorWeights,const TLearningArrayView<1,const FTransform> ReferenceTransforms,const TLearningArrayView<1,const int32> BoneParents,const Learning::FIndexSet BoneLocationIndices,const Learning::FIndexSet BoneRotationIndices,const Learning::FIndexSet BoneScaleIndices,const float RootWeight)
```

AST · строки 2110–2215

```
2119 Вызывает Learning::Array::Set(OutPoseVectorWeights, 1.0f)
2120 Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(0, 12), RootWeight)
2122 Объявляет — const int32 BoneNum = ReferenceTransforms.Num();
2123 Объявляет — const int32 BoneLocationNum = BoneLocationIndices.Num();
2124 Объявляет — const int32 BoneRotationNum = BoneRotationIndices.Num();
2125 Объявляет — const int32 BoneScaleNum = BoneScaleIndices.Num();
2127 Вызывает check(BoneNum == BoneParents.Num())
2130 Объявляет — const float BaseCylinderSurfaceArea = UE_PI * 6.0f * 4.0f;
2131 Объявляет — const float BaseCylinderDistance = 10.0f;
2133 Объявляет — const float Discount = 0.9f;
2135 Объявляет — TLearningArray<1, float> BoneWeights;
2136 Вызывает BoneWeights.SetNumUninitialized({ BoneNum })
2137 Вызывает Learning::Array::Set(BoneWeights, BaseCylinderSurfaceArea * BaseCylinderDistance)
2139 Цикл — for (int32 BoneIdx = BoneNum - 1; BoneIdx >= 0; BoneIdx--)
2141   Вызывает check(BoneParents[BoneIdx] < BoneIdx)
2142   Если (BoneParents[BoneIdx] != INDEX_NONE)
2145     Объявляет — const float CylinderDiameterFromBoneLength = 0.33f;
2148     Объявляет — const float BoneLength = ReferenceTransforms[BoneIdx].GetLocation().Length();
2149     Объявляет — const float CylinderHeight = BoneLength;
2150     Объявляет — const float CylinderDiameter = BoneLength * CylinderDiameterFromBoneLength;
2152     Обновляет BoneWeights[BoneParents[BoneIdx]] операцией += с Discount * (CylinderHeight * CylinderDiameter + BoneWeights[BoneIdx])
2158 Объявляет — TLearningArray<1, float> BoneLocationWeights;
2159 Вызывает BoneLocationWeights.SetNumUninitialized({ BoneLocationNum })
2161 Объявляет — float TotalLocationWeight = UE_KINDA_SMALL_NUMBER;
2162 Цикл — for (int32 LocBoneIdx = 0; LocBoneIdx < BoneLocationNum; LocBoneIdx++)
2164   Записывает в BoneLocationWeights[LocBoneIdx] значение BoneWeights[BoneLocationIndices[LocBoneIdx]]
2165   Обновляет TotalLocationWeight операцией += с BoneLocationWeights[LocBoneIdx]
2168 Цикл — for (int32 LocBoneIdx = 0; LocBoneIdx < BoneLocationNum; LocBoneIdx++)
2170   Записывает в BoneLocationWeights[LocBoneIdx] значение BoneLocationNum * (BoneLocationWeights[LocBoneIdx] / TotalLocationWeight)
2175 Объявляет — TLearningArray<1, float> BoneRotationWeights;
2176 Вызывает BoneRotationWeights.SetNumUninitialized({ BoneRotationNum })
2178 Объявляет — float TotalRotationWeight = UE_KINDA_SMALL_NUMBER;
2179 Цикл — for (int32 RotBoneIdx = 0; RotBoneIdx < BoneRotationNum; RotBoneIdx++)
2181   Записывает в BoneRotationWeights[RotBoneIdx] значение BoneWeights[BoneRotationIndices[RotBoneIdx]]
2182   Обновляет TotalRotationWeight операцией += с BoneRotationWeights[RotBoneIdx]
2185 Цикл — for (int32 RotBoneIdx = 0; RotBoneIdx < BoneRotationNum; RotBoneIdx++)
2187   Записывает в BoneRotationWeights[RotBoneIdx] значение BoneRotationNum * (BoneRotationWeights[RotBoneIdx] / TotalRotationWeight)
2192 Объявляет — const int32 BoneLocationOffset = 12;
2193 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneLocationNum; BoneIdx++)
2195   Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(BoneLocationOffset + BoneIdx * 3, 3), BoneLocationWeights[BoneIdx])
2198 Объявляет — const int32 BoneRotationOffset = 12 + BoneLocationNum * 3;
2199 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneRotationNum; BoneIdx++)
2201   Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(BoneRotationOffset + BoneIdx * 6, 6), BoneRotationWeights[BoneIdx])
2204 Объявляет — const int32 BoneLinearVelocityOffset = 12 + BoneLocationNum * 3 + BoneRotationNum * 6 + BoneScaleNum * 3;
2205 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneLocationNum; BoneIdx++)
2207   Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(BoneLinearVelocityOffset + BoneIdx * 3, 3), BoneLocationWeights[BoneIdx])
2210 Объявляет — const int32 BoneAngularVelocityOffset = 12 + BoneLocationNum * 3 + BoneRotationNum * 6 + BoneScaleNum * 3 + BoneLocationNum * 3;
2211 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneRotationNum; BoneIdx++)
2213   Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(BoneAngularVelocityOffset + BoneIdx * 3, 3), BoneRotationWeights[BoneIdx])
```

<a id="sym-208353"></a>

## UE::AnimDatabase::PoseData::ComputePoseVectorWeightsCylinderApprox

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2217 · function

```
void UE::AnimDatabase::PoseData::ComputePoseVectorWeightsCylinderApprox(TLearningArrayView<1,float> OutPoseVectorWeights,const TLearningArrayView<1,const FTransform> ReferenceTransforms,const TLearningArrayView<1,const int32> BoneParents,const Learning::FIndexSet RequiredIndices,const Learning::FIndexSet BoneLocationIndices,const Learning::FIndexSet BoneRotationIndices,const Learning::FIndexSet BoneScaleIndices,const float RootWeight,const float BoneBaseWeightMultiplier,const float AttributeWeight)
```

AST · строки 2217–2386

```
2229 Вызывает Learning::Array::Set(OutPoseVectorWeights, 1.0f)
2230 Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(0, 12), RootWeight)
2232 Объявляет — const int32 BoneNum = ReferenceTransforms.Num();
2233 Объявляет — const int32 BoneLocationNum = BoneLocationIndices.Num();
2234 Объявляет — const int32 BoneRotationNum = BoneRotationIndices.Num();
2235 Объявляет — const int32 BoneScaleNum = BoneScaleIndices.Num();
2237 Вызывает check(BoneNum == BoneParents.Num())
2241 Объявляет — TLearningArray<1, FTransform> GlobalReferenceTransforms;
2242 Вызывает GlobalReferenceTransforms.SetNumUninitialized({ BoneNum })
2243 Вызывает Learning::Array::Copy(GlobalReferenceTransforms, ReferenceTransforms)
2244 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2246   Если (BoneParents[BoneIdx] != INDEX_NONE)
2248     Записывает в GlobalReferenceTransforms[BoneIdx] значение GlobalReferenceTransforms[BoneIdx] * GlobalReferenceTransforms[BoneParents[BoneIdx]]
2254 Объявляет — TLearningArray<1, float> BoneSurfaceAreas;
2255 Вызывает BoneSurfaceAreas.SetNumUninitialized({ BoneNum })
2256 Вызывает Learning::Array::Zero(BoneSurfaceAreas)
2258 Объявляет — TLearningArray<1, float> BoneAverageChildDistances;
2259 Вызывает BoneAverageChildDistances.SetNumUninitialized({ BoneNum })
2260 Вызывает Learning::Array::Zero(BoneAverageChildDistances)
2262 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2264   Объявляет — int32 ActiveChildNum = 0;
2266   Цикл — for (int32 ChildIdx = 0; ChildIdx < BoneNum; ChildIdx++)
2268     Если (BoneParents[ChildIdx] == BoneIdx)
2271       Объявляет — const float CylinderDiameterFromBoneLength = 0.33f;
2273       Объявляет — const float BoneLength = ReferenceTransforms[ChildIdx].GetLocation().Length();
2274       Объявляет — const float CylinderHeight = BoneLength;
2275       Объявляет — const float CylinderDiameter = BoneLength * CylinderDiameterFromBoneLength;
2276       Обновляет BoneSurfaceAreas[BoneIdx] операцией += с UE_PI * CylinderHeight * CylinderDiameter
2277       Обновляет BoneAverageChildDistances[BoneIdx] операцией += с BoneLength / 2.0f
2278       Операция — ActiveChildNum++
2282   Если (ActiveChildNum > 0)
2284     Обновляет BoneAverageChildDistances[BoneIdx] операцией /= с ActiveChildNum
2290 Объявляет — TLearningArray<2, bool> BoneDescendants;
2291 Вызывает BoneDescendants.SetNumUninitialized({ BoneNum, BoneNum })
2292 Вызывает Math::BoneDescedantsMatrix(BoneDescendants, BoneParents)
2295 Объявляет — const float BaseCylinderHeight = 20.0f;
2296 Объявляет — const float BaseCylinderDiameter = 10.0f;
2297 Объявляет — const float BaseCylinderSurfaceArea = UE_PI * BaseCylinderHeight * BaseCylinderDiameter;
2298 Объявляет — const float BaseCylinderDistance = 10.0f;
2302 Объявляет — TLearningArray<1, float> BoneLocationWeights;
2303 Вызывает BoneLocationWeights.SetNumUninitialized({ BoneLocationNum })
2304 Объявляет — float BoneLocationWeightTotal = 0.0f;
2306 Цикл — for (int32 LocBoneIdx = 0; LocBoneIdx < BoneLocationNum; LocBoneIdx++)
2308   Объявляет — const int32 BoneIdx = BoneLocationIndices[LocBoneIdx];
2309   Записывает в BoneLocationWeights[LocBoneIdx] значение BoneBaseWeightMultiplier * BaseCylinderSurfaceArea
2311   Цикл — for (int32 DescIdx = 0; DescIdx < BoneNum; DescIdx++)
2313     Если (BoneIdx == DescIdx || (BoneDescendants[BoneIdx][DescIdx] && RequiredIndices.Contains(DescIdx)))
2315       Обновляет BoneLocationWeights[LocBoneIdx] операцией += с BoneSurfaceAreas[DescIdx]
2319   Обновляет BoneLocationWeightTotal операцией += с BoneLocationWeights[LocBoneIdx]
2322 Цикл — for (int32 LocBoneIdx = 0; LocBoneIdx < BoneLocationNum; LocBoneIdx++)
2324   Записывает в BoneLocationWeights[LocBoneIdx] значение BoneLocationNum * (BoneLocationWeights[LocBoneIdx] / FMath::Max(BoneLocationWeightTotal, UE_SMALL_NUMBER))
2329 Объявляет — TLearningArray<1, float> BoneRotationWeights;
2330 Вызывает BoneRotationWeights.SetNumUninitialized({ BoneRotationNum })
2331 Объявляет — float BoneRotationWeightTotal = 0.0f;
2333 Цикл — for (int32 RotBoneIdx = 0; RotBoneIdx < BoneRotationNum; RotBoneIdx++)
2335   Объявляет — const int32 BoneIdx = BoneRotationIndices[RotBoneIdx];
2336   Записывает в BoneRotationWeights[RotBoneIdx] значение BoneBaseWeightMultiplier * BaseCylinderDistance * BaseCylinderSurfaceArea
2338   Цикл — for (int32 DescIdx = 0; DescIdx < BoneNum; DescIdx++)
2340     Если (BoneIdx == DescIdx || (BoneDescendants[BoneIdx][DescIdx] && RequiredIndices.Contains(DescIdx)))
2342       Объявляет — const float Distance = FVector::Distance( GlobalReferenceTransforms[BoneIdx].GetLocation(), GlobalReferenceTransforms[DescIdx].GetLocation()) + BoneAverageChildDistances[DescIdx];
2346       Обновляет BoneRotationWeights[RotBoneIdx] операцией += с Distance * BoneSurfaceAreas[DescIdx]
2350   Обновляет BoneRotationWeightTotal операцией += с BoneRotationWeights[RotBoneIdx]
2353 Цикл — for (int32 RotBoneIdx = 0; RotBoneIdx < BoneRotationNum; RotBoneIdx++)
2355   Записывает в BoneRotationWeights[RotBoneIdx] значение BoneRotationNum * (BoneRotationWeights[RotBoneIdx] / FMath::Max(BoneRotationWeightTotal, UE_SMALL_NUMBER))
2360 Объявляет — const int32 BoneLocationOffset = 12;
2361 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneLocationNum; BoneIdx++)
2363   Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(BoneLocationOffset + BoneIdx * 3, 3), BoneLocationWeights[BoneIdx])
2366 Объявляет — const int32 BoneRotationOffset = 12 + BoneLocationNum * 3;
2367 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneRotationNum; BoneIdx++)
2369   Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(BoneRotationOffset + BoneIdx * 6, 6), BoneRotationWeights[BoneIdx])
2372 Объявляет — const int32 BoneLinearVelocityOffset = 12 + BoneLocationNum * 3 + BoneRotationNum * 6 + BoneScaleNum * 3;
2373 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneLocationNum; BoneIdx++)
2375   Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(BoneLinearVelocityOffset + BoneIdx * 3, 3), BoneLocationWeights[BoneIdx])
2378 Объявляет — const int32 BoneAngularVelocityOffset = 12 + BoneLocationNum * 3 + BoneRotationNum * 6 + BoneScaleNum * 3 + BoneLocationNum * 3;
2379 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneRotationNum; BoneIdx++)
2381   Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(BoneAngularVelocityOffset + BoneIdx * 3, 3), BoneRotationWeights[BoneIdx])
2384 Объявляет — const int32 AttributeOffset = 12 + BoneLocationNum * 3 + BoneRotationNum * 6 + BoneScaleNum * 3 + BoneLocationNum * 3 + BoneRotationNum * 3 + BoneScaleNum * 3;
2385 Вызывает Learning::Array::Set(OutPoseVectorWeights.Slice(AttributeOffset, OutPoseVectorWeights.Num() - AttributeOffset), AttributeWeight)
```

<a id="sym-208354"></a>

## UE::AnimDatabase::PoseData::MakeLooped

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2388 · function

```
void UE::AnimDatabase::PoseData::MakeLooped(const FPoseDataView & InOutPoseData,const FFrameRate FrameRate,const float StartEndRatio,const float BlendInTime,const float BlendOutTime)
```

AST · строки 2388–2506

```
2395 Объявляет — const int32 FrameNum = InOutPoseData.GetFrameNum();
2396 Объявляет — const int32 BoneNum = InOutPoseData.GetBoneNum();
2397 Вызывает check(FrameNum >= 1)
2399 Объявляет — const float DeltaTime = 1.0f / FMath::Max(FrameRate.AsDecimal(), UE_SMALL_NUMBER);
2400 Объявляет — const float InTime = FMath::Clamp(BlendInTime, 0.0f, FrameNum * DeltaTime / 2.0f);
2401 Объявляет — const float OutTime = FMath::Clamp(BlendOutTime, 0.0f, FrameNum * DeltaTime / 2.0f);
2402 Объявляет — const float StartAmount = 1.0f - StartEndRatio;
2403 Объявляет — const float EndAmount = StartEndRatio;
2405 Объявляет — FVector3f LocationOffsetStart = FVector3f::ZeroVector;
2406 Объявляет — FVector3f LinearVelocityOffsetStart = FVector3f::ZeroVector;
2407 Объявляет — FVector3f RotationOffsetStart = FVector3f::ZeroVector;
2408 Объявляет — FVector3f AngularVelocityOffsetStart = FVector3f::ZeroVector;
2409 Объявляет — FVector3f ScaleOffsetStart = FVector3f::ZeroVector;
2410 Объявляет — FVector3f ScalarVelocityOffsetStart = FVector3f::ZeroVector;
2412 Объявляет — FVector3f LocationOffsetEnd = FVector3f::ZeroVector;
2413 Объявляет — FVector3f LinearVelocityOffsetEnd = FVector3f::ZeroVector;
2414 Объявляет — FVector3f RotationOffsetEnd = FVector3f::ZeroVector;
2415 Объявляет — FVector3f AngularVelocityOffsetEnd = FVector3f::ZeroVector;
2416 Объявляет — FVector3f ScaleOffsetEnd = FVector3f::ZeroVector;
2417 Объявляет — FVector3f ScalarVelocityOffsetEnd = FVector3f::ZeroVector;
2421 Объявляет — const FQuat4f RootStartRotation = InOutPoseData.RootData.RootRotations[0];
2422 Объявляет — const FQuat4f RootEndRotation = InOutPoseData.RootData.RootRotations[FrameNum - 1];
2424 Объявляет — const FVector3f RootLocalLinearVelocityOffset = RootEndRotation.UnrotateVector(InOutPoseData.RootData.RootLinearVelocities[FrameNum - 1]) - RootStartRotation.UnrotateVector(InOutPoseData.RootData.RootLinearVelocities[0]);
2428 Объявляет — const FVector3f RootLocalAngularVelocityOffset = RootEndRotation.UnrotateVector(InOutPoseData.RootData.RootAngularVelocities[FrameNum - 1]) - RootStartRotation.UnrotateVector(InOutPoseData.RootData.RootAngularVelocities[0]);
2432 Объявляет — const FVector3f RootScaleOffset = Math::VectorLogSafe(Math::VectorDivMax( InOutPoseData.RootData.RootScales[FrameNum - 1], InOutPoseData.RootData.RootScales[0]));
2436 Объявляет — const FVector3f RootScalarVelocityOffset = InOutPoseData.RootData.RootScalarVelocities[FrameNum - 1] - InOutPoseData.RootData.RootScalarVelocities[0];
2440 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2442   Вызывает Math::DecayCubic(LocationOffsetStart, LinearVelocityOffsetStart, FVector3f::ZeroVector, StartAmount * RootStartRotation.RotateVector(RootLocalLinearVelocityOffset), FrameIdx * DeltaTime, InTime)
2443   Вызывает Math::DecayCubic(RotationOffsetStart, AngularVelocityOffsetStart, FVector3f::ZeroVector, StartAmount * RootStartRotation.RotateVector(RootLocalAngularVelocityOffset), FrameIdx * DeltaTime, InTime)
2444   Вызывает Math::DecayCubic(ScaleOffsetStart, ScalarVelocityOffsetStart, StartAmount * RootScaleOffset, StartAmount * RootScalarVelocityOffset, FrameIdx * DeltaTime, InTime)
2446   Вызывает Math::DecayCubic(LocationOffsetEnd, LinearVelocityOffsetEnd, FVector3f::ZeroVector, EndAmount * RootEndRotation.RotateVector(RootLocalLinearVelocityOffset), (FrameNum - 1 - FrameIdx) * DeltaTime, OutTime)
2447   Вызывает Math::DecayCubic(RotationOffsetEnd, AngularVelocityOffsetEnd, FVector3f::ZeroVector, EndAmount * RootEndRotation.RotateVector(RootLocalAngularVelocityOffset), (FrameNum - 1 - FrameIdx) * DeltaTime, OutTime)
2448   Вызывает Math::DecayCubic(ScaleOffsetEnd, ScalarVelocityOffsetEnd, EndAmount * -RootScaleOffset, EndAmount * RootScalarVelocityOffset, (FrameNum - 1 - FrameIdx) * DeltaTime, OutTime)
2450   Записывает в InOutPoseData.RootData.RootLocations[FrameIdx] значение InOutPoseData.RootData.RootLocations[FrameIdx] + (FVector)(LocationOffsetStart + LocationOffsetEnd)
2451   Записывает в InOutPoseData.RootData.RootLinearVelocities[FrameIdx] значение InOutPoseData.RootData.RootLinearVelocities[FrameIdx] + (LinearVelocityOffsetStart + LinearVelocityOffsetEnd)
2452   Записывает в InOutPoseData.RootData.RootRotations[FrameIdx] значение FQuat4f::MakeFromRotationVector(RotationOffsetStart + RotationOffsetEnd) * InOutPoseData.RootData.RootRotations[FrameIdx]
2453   Записывает в InOutPoseData.RootData.RootAngularVelocities[FrameIdx] значение InOutPoseData.RootData.RootAngularVelocities[FrameIdx] + (AngularVelocityOffsetStart + AngularVelocityOffsetEnd)
2454   Записывает в InOutPoseData.RootData.RootScales[FrameIdx] значение Math::VectorExpSafe(ScaleOffsetStart + ScaleOffsetEnd) * InOutPoseData.RootData.RootScales[FrameIdx]
2455   Записывает в InOutPoseData.RootData.RootScalarVelocities[FrameIdx] значение InOutPoseData.RootData.RootScalarVelocities[FrameIdx] + (ScalarVelocityOffsetStart + ScalarVelocityOffsetEnd)
2460 Объявляет — TLearningArray<1, FVector3f> BoneLocationOffset;
2461 Объявляет — TLearningArray<1, FVector3f> BoneLinearVelocityOffset;
2462 Объявляет — TLearningArray<1, FVector3f> BoneRotationOffset;
2463 Объявляет — TLearningArray<1, FVector3f> BoneAngularVelocityOffset;
2464 Объявляет — TLearningArray<1, FVector3f> BoneScaleOffset;
2465 Объявляет — TLearningArray<1, FVector3f> BoneScalarVelocityOffset;
2467 Вызывает BoneLocationOffset.SetNumUninitialized({ BoneNum })
2468 Вызывает BoneLinearVelocityOffset.SetNumUninitialized({ BoneNum })
2469 Вызывает BoneRotationOffset.SetNumUninitialized({ BoneNum })
2470 Вызывает BoneAngularVelocityOffset.SetNumUninitialized({ BoneNum })
2471 Вызывает BoneScaleOffset.SetNumUninitialized({ BoneNum })
2472 Вызывает BoneScalarVelocityOffset.SetNumUninitialized({ BoneNum })
2474 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2476   Записывает в BoneLocationOffset[BoneIdx] значение InOutPoseData.LocalBoneData.BoneLocations[FrameNum - 1][BoneIdx] - InOutPoseData.LocalBoneData.BoneLocations[0][BoneIdx]
2477   Записывает в BoneLinearVelocityOffset[BoneIdx] значение InOutPoseData.LocalBoneData.BoneLinearVelocities[FrameNum - 1][BoneIdx] - InOutPoseData.LocalBoneData.BoneLinearVelocities[0][BoneIdx]
2479   Записывает в BoneRotationOffset[BoneIdx] значение (InOutPoseData.LocalBoneData.BoneRotations[FrameNum - 1][BoneIdx] * InOutPoseData.LocalBoneData.BoneRotations[0][BoneIdx].Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector()
2480   Записывает в BoneAngularVelocityOffset[BoneIdx] значение InOutPoseData.LocalBoneData.BoneAngularVelocities[FrameNum - 1][BoneIdx] - InOutPoseData.LocalBoneData.BoneAngularVelocities[0][BoneIdx]
2482   Записывает в BoneScaleOffset[BoneIdx] значение Math::VectorLogSafe(Math::VectorDivMax(InOutPoseData.LocalBoneData.BoneScales[FrameNum - 1][BoneIdx], InOutPoseData.LocalBoneData.BoneScales[0][BoneIdx]))
2483   Записывает в BoneScalarVelocityOffset[BoneIdx] значение InOutPoseData.LocalBoneData.BoneScalarVelocities[FrameNum - 1][BoneIdx] - InOutPoseData.LocalBoneData.BoneScalarVelocities[0][BoneIdx]
2486 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2488   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2490     Вызывает Math::DecayCubic(LocationOffsetStart, LinearVelocityOffsetStart, StartAmount * BoneLocationOffset[BoneIdx], StartAmount * BoneLinearVelocityOffset[BoneIdx], FrameIdx * DeltaTime, InTime)
2491     Вызывает Math::DecayCubic(RotationOffsetStart, AngularVelocityOffsetStart, StartAmount * BoneRotationOffset[BoneIdx], StartAmount * BoneAngularVelocityOffset[BoneIdx], FrameIdx * DeltaTime, InTime)
2492     Вызывает Math::DecayCubic(ScaleOffsetStart, ScalarVelocityOffsetStart, StartAmount * BoneScaleOffset[BoneIdx], StartAmount * BoneScalarVelocityOffset[BoneIdx], FrameIdx * DeltaTime, InTime)
2494     Вызывает Math::DecayCubic(LocationOffsetEnd, LinearVelocityOffsetEnd, EndAmount * -BoneLocationOffset[BoneIdx], EndAmount * BoneLinearVelocityOffset[BoneIdx], (FrameNum - 1 - FrameIdx) * DeltaTime, OutTime)
2495     Вызывает Math::DecayCubic(RotationOffsetEnd, AngularVelocityOffsetEnd, EndAmount * -BoneRotationOffset[BoneIdx], EndAmount * BoneAngularVelocityOffset[BoneIdx], (FrameNum - 1 - FrameIdx) * DeltaTime, OutTime)
2496     Вызывает Math::DecayCubic(ScaleOffsetEnd, ScalarVelocityOffsetEnd, EndAmount * -BoneScaleOffset[BoneIdx], EndAmount * BoneScalarVelocityOffset[BoneIdx], (FrameNum - 1 - FrameIdx) * DeltaTime, OutTime)
2498     Записывает в InOutPoseData.LocalBoneData.BoneLocations[FrameIdx][BoneIdx] значение InOutPoseData.LocalBoneData.BoneLocations[FrameIdx][BoneIdx] + (LocationOffsetStart + LocationOffsetEnd)
2499     Записывает в InOutPoseData.LocalBoneData.BoneLinearVelocities[FrameIdx][BoneIdx] значение InOutPoseData.LocalBoneData.BoneLinearVelocities[FrameIdx][BoneIdx] + (LinearVelocityOffsetStart + LinearVelocityOffsetEnd)
2500     Записывает в InOutPoseData.LocalBoneData.BoneRotations[FrameIdx][BoneIdx] значение FQuat4f::MakeFromRotationVector(RotationOffsetStart + RotationOffsetEnd) * InOutPoseData.LocalBoneData.BoneRotations[FrameIdx][BoneIdx]
2501     Записывает в InOutPoseData.LocalBoneData.BoneAngularVelocities[FrameIdx][BoneIdx] значение InOutPoseData.LocalBoneData.BoneAngularVelocities[FrameIdx][BoneIdx] + (AngularVelocityOffsetStart + AngularVelocityOffsetEnd)
2502     Записывает в InOutPoseData.LocalBoneData.BoneScales[FrameIdx][BoneIdx] значение Math::VectorExpSafe(ScaleOffsetStart + ScaleOffsetEnd) * InOutPoseData.LocalBoneData.BoneScales[FrameIdx][BoneIdx]
2503     Записывает в InOutPoseData.LocalBoneData.BoneScalarVelocities[FrameIdx][BoneIdx] значение InOutPoseData.LocalBoneData.BoneScalarVelocities[FrameIdx][BoneIdx] + (ScalarVelocityOffsetStart + ScalarVelocityOffsetEnd)
```

<a id="sym-208355"></a>

## UE::AnimDatabase::PoseData::PatchInterpolate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2508 · function

```
void UE::AnimDatabase::PoseData::PatchInterpolate(const FPoseDataView & InOutPoseData,const FFrameRate FrameRate,const bool bApplyToRoot,const UE::Learning::FIndexSet Bones)
```

AST · строки 2508–2588

```
2510 Объявляет — const int32 FrameNum = InOutPoseData.GetFrameNum();
2511 Вызывает check(FrameNum >= 1)
2513 Объявляет — const float DeltaTime = 1.0f / FMath::Max(FrameRate.AsDecimal(), UE_SMALL_NUMBER);
2515 Если (bApplyToRoot)
2517   Цикл — for (int32 FrameIdx = 1; FrameIdx < FrameNum - 1; FrameIdx++)
2519     Вызывает Math::HermiteLocationInterpolate( InOutPoseData.RootData.RootLocations[FrameIdx], InOutPoseData.RootData.RootLinearVelocities[FrameIdx], InOutPoseData.RootData.RootLocations[0], InOutPoseData.RootData.RootLocations[FrameNum - 1], InOutPoseData.RootData.RootLinearVelocities[0], InOutPoseData.RootData.RootLinearVelocities[FrameNum - 1], (float)FrameIdx / (FrameNum - 1), DeltaTime)
2529     Вызывает Math::HermiteRotationInterpolate( InOutPoseData.RootData.RootRotations[FrameIdx], InOutPoseData.RootData.RootAngularVelocities[FrameIdx], InOutPoseData.RootData.RootRotations[0], InOutPoseData.RootData.RootRotations[FrameNum - 1], InOutPoseData.RootData.RootAngularVelocities[0], InOutPoseData.RootData.RootAngularVelocities[FrameNum - 1], (float)FrameIdx / (FrameNum - 1), DeltaTime)
2539     Вызывает Math::HermiteScaleInterpolate( InOutPoseData.RootData.RootScales[FrameIdx], InOutPoseData.RootData.RootScalarVelocities[FrameIdx], InOutPoseData.RootData.RootScales[0], InOutPoseData.RootData.RootScales[FrameNum - 1], InOutPoseData.RootData.RootScalarVelocities[0], InOutPoseData.RootData.RootScalarVelocities[FrameNum - 1], (float)FrameIdx / (FrameNum - 1), DeltaTime)
2551 Цикл — for (int32 FrameIdx = 1; FrameIdx < FrameNum - 1; FrameIdx++)
2553   Перебор — for (int32 BoneIdx : Bones)
2555     Если (BoneIdx == INDEX_NONE)
2555       Переходит к следующей итерации — continue;
2557     Вызывает Math::HermiteLocationInterpolate( InOutPoseData.LocalBoneData.BoneLocations[FrameIdx][BoneIdx], InOutPoseData.LocalBoneData.BoneLinearVelocities[FrameIdx][BoneIdx], InOutPoseData.LocalBoneData.BoneLocations[0][BoneIdx], InOutPoseData.LocalBoneData.BoneLocations[FrameNum - 1][BoneIdx], InOutPoseData.LocalBoneData.BoneLinearVelocities[0][BoneIdx], InOutPoseData.LocalBoneData.BoneLinearVelocities[FrameNum - 1][BoneIdx], (float)FrameIdx / (FrameNum - 1), DeltaTime)
2567     Вызывает Math::HermiteRotationInterpolate( InOutPoseData.LocalBoneData.BoneRotations[FrameIdx][BoneIdx], InOutPoseData.LocalBoneData.BoneAngularVelocities[FrameIdx][BoneIdx], InOutPoseData.LocalBoneData.BoneRotations[0][BoneIdx], InOutPoseData.LocalBoneData.BoneRotations[FrameNum - 1][BoneIdx], InOutPoseData.LocalBoneData.BoneAngularVelocities[0][BoneIdx], InOutPoseData.LocalBoneData.BoneAngularVelocities[FrameNum - 1][BoneIdx], (float)FrameIdx / (FrameNum - 1), DeltaTime)
2577     Вызывает Math::HermiteScaleInterpolate( InOutPoseData.LocalBoneData.BoneScales[FrameIdx][BoneIdx], InOutPoseData.LocalBoneData.BoneScalarVelocities[FrameIdx][BoneIdx], InOutPoseData.LocalBoneData.BoneScales[0][BoneIdx], InOutPoseData.LocalBoneData.BoneScales[FrameNum - 1][BoneIdx], InOutPoseData.LocalBoneData.BoneScalarVelocities[0][BoneIdx], InOutPoseData.LocalBoneData.BoneScalarVelocities[FrameNum - 1][BoneIdx], (float)FrameIdx / (FrameNum - 1), DeltaTime)
```

<a id="sym-208356"></a>

## UE::AnimDatabase::PoseData::RecomputeVelocities

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2590 · function

```
void UE::AnimDatabase::PoseData::RecomputeVelocities(const FPoseRootDataView & InOutRootData,const float DeltaTime)
```

AST · строки 2590–2617

```
2592 Объявляет — const int32 FrameNum = InOutRootData.GetFrameNum();
2593 Если (!ensure(FrameNum >= 2))
2593   Завершает вызов без значения
2595 Записывает в InOutRootData.RootLinearVelocities[0] значение (FVector3f)(InOutRootData.RootLocations[1] - InOutRootData.RootLocations[0]) / FMath::Max(DeltaTime, UE_SMALL_NUMBER)
2596 Записывает в InOutRootData.RootAngularVelocities[0] значение (InOutRootData.RootRotations[1] * InOutRootData.RootRotations[0].Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector() / FMath::Max(DeltaTime, UE_SMALL_NUMBER)
2597 Записывает в InOutRootData.RootScalarVelocities[0] значение Math::VectorLogSafe(Math::VectorDivMax(InOutRootData.RootScales[1], InOutRootData.RootScales[0])) / FMath::Max(DeltaTime, UE_SMALL_NUMBER)
2599 Записывает в InOutRootData.RootLinearVelocities[FrameNum - 1] значение (FVector3f)(InOutRootData.RootLocations[FrameNum - 1] - InOutRootData.RootLocations[FrameNum - 2]) / FMath::Max(DeltaTime, UE_SMALL_NUMBER)
2600 Записывает в InOutRootData.RootAngularVelocities[FrameNum - 1] значение (InOutRootData.RootRotations[FrameNum - 1] * InOutRootData.RootRotations[FrameNum - 2].Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector() / FMath::Max(DeltaTime, UE_SMALL_NUMBER)
2601 Записывает в InOutRootData.RootScalarVelocities[FrameNum - 1] значение Math::VectorLogSafe(Math::VectorDivMax(InOutRootData.RootScales[FrameNum - 1], InOutRootData.RootScales[FrameNum - 2])) / FMath::Max(DeltaTime, UE_SMALL_NUMBER)
2603 Цикл — for (int32 FrameIdx = 1; FrameIdx < FrameNum - 1; FrameIdx++)
2605   Объявляет — const FVector3f LinearVelocity0 = (FVector3f)(InOutRootData.RootLocations[FrameIdx] - InOutRootData.RootLocations[FrameIdx - 1]) / FMath::Max(DeltaTime, UE_SMALL_NUMBER);
2606   Объявляет — const FVector3f AngularVelocity0 = (InOutRootData.RootRotations[FrameIdx] * InOutRootData.RootRotations[FrameIdx - 1].Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector() / FMath::Max(DeltaTime, UE_SMALL_NUMBER);
2607   Объявляет — const FVector3f ScalarVelocity0 = Math::VectorLogSafe(Math::VectorDivMax(InOutRootData.RootScales[FrameIdx], InOutRootData.RootScales[FrameIdx - 1])) / FMath::Max(DeltaTime, UE_SMALL_NUMBER);
2609   Объявляет — const FVector3f LinearVelocity1 = (FVector3f)(InOutRootData.RootLocations[FrameIdx + 1] - InOutRootData.RootLocations[FrameIdx]) / FMath::Max(DeltaTime, UE_SMALL_NUMBER);
2610   Объявляет — const FVector3f AngularVelocity1 = (InOutRootData.RootRotations[FrameIdx + 1] * InOutRootData.RootRotations[FrameIdx].Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector() / FMath::Max(DeltaTime, UE_SMALL_NUMBER);
2611   Объявляет — const FVector3f ScalarVelocity1 = Math::VectorLogSafe(Math::VectorDivMax(InOutRootData.RootScales[FrameIdx + 1], InOutRootData.RootScales[FrameIdx])) / FMath::Max(DeltaTime, UE_SMALL_NUMBER);
2613   Записывает в InOutRootData.RootLinearVelocities[FrameIdx] значение (LinearVelocity0 + LinearVelocity1) / 2.0f
2614   Записывает в InOutRootData.RootAngularVelocities[FrameIdx] значение (AngularVelocity0 + AngularVelocity1) / 2.0f
2615   Записывает в InOutRootData.RootScalarVelocities[FrameIdx] значение (ScalarVelocity0 + ScalarVelocity1) / 2.0f
```

<a id="sym-208357"></a>

## UE::AnimDatabase::PoseData::ForwardKinematics

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2620 · function

```
void UE::AnimDatabase::PoseData::ForwardKinematics(const FPoseGlobalBoneDataView & OutPoseGlobalBoneData,const FPoseLocalBoneDataConstView & InPoseLocalBoneData,const FPoseRootDataConstView & InPoseRootData,const TLearningArrayView<1,const int32> BoneParents,const Learning::FIndexSet BoneIndices)
```

AST · строки 2620–2628

```
2627 Вызывает ForwardKinematicsPartial(OutPoseGlobalBoneData, InPoseLocalBoneData, InPoseRootData, BoneParents, BoneIndices, Learning::FIndexSet(0, BoneIndices.Num()))
```

<a id="sym-208358"></a>

## UE::AnimDatabase::PoseData::ForwardKinematics

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2630 · function

```
void UE::AnimDatabase::PoseData::ForwardKinematics(const FPoseGlobalBoneDataView & OutGlobalPoseData,const FPoseLocalBoneDataConstView & InPoseLocalBoneData,const FPoseRootDataConstView & InPoseRootData,const TLearningArrayView<1,const int32> BoneParents)
```

AST · строки 2630–2637

```
2636 Вызывает ForwardKinematics(OutGlobalPoseData, InPoseLocalBoneData, InPoseRootData, BoneParents, Learning::FIndexSet(0, BoneParents.Num()))
```

<a id="sym-208359"></a>

## UE::AnimDatabase::PoseData::ForwardKinematicsPartial

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2639 · function

```
void UE::AnimDatabase::PoseData::ForwardKinematicsPartial(const FPoseGlobalBoneDataView & OutPoseGlobalBoneData,const FPoseLocalBoneDataConstView & InPoseLocalBoneData,const FPoseRootDataConstView & InPoseRootData,const TLearningArrayView<1,const int32> BoneParents,const UE::Learning::FIndexSet BoneIndices,const UE::Learning::FIndexSet BonesToUpdate)
```

AST · строки 2639–2716

```
2647 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::ForwardKinematicsPartial)
2649 Объявляет — const int32 FrameNum = InPoseLocalBoneData.GetFrameNum();
2650 Объявляет — const int32 BoneNum = InPoseLocalBoneData.GetBoneNum();
2651 Объявляет — const int32 RefBoneNum = BoneParents.Num();
2652 Вызывает check(OutPoseGlobalBoneData.GetFrameNum() == FrameNum)
2653 Вызывает check(OutPoseGlobalBoneData.GetBoneNum() == BoneNum)
2654 Вызывает check(BoneIndices.Num() == BoneNum)
2655 Вызывает check(Math::BoneIndicesAreSortedAndUnique(BoneIndices))
2657 Объявляет — TArray<int32, TInlineAllocator<256>> RefToBoneIndices;
2658 Вызывает RefToBoneIndices.SetNumUninitialized(RefBoneNum)
2659 Вызывает Math::BoneFindIndicesOf(RefToBoneIndices, Learning::FIndexSet(0, RefBoneNum), BoneIndices)
2661 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2663   Перебор — for (int32 BoneIdx : BonesToUpdate)
2665     Объявляет — const FVector3f CurrBoneLocation = InPoseLocalBoneData.BoneLocations[FrameIdx][BoneIdx];
2666     Объявляет — const FQuat4f CurrBoneRotation = InPoseLocalBoneData.BoneRotations[FrameIdx][BoneIdx];
2667     Объявляет — const FVector3f CurrBoneScale = InPoseLocalBoneData.BoneScales[FrameIdx][BoneIdx];
2668     Объявляет — const FVector3f CurrBoneLinearVelocity = InPoseLocalBoneData.BoneLinearVelocities[FrameIdx][BoneIdx];
2669     Объявляет — const FVector3f CurrBoneAngularVelocity = InPoseLocalBoneData.BoneAngularVelocities[FrameIdx][BoneIdx];
2670     Объявляет — const FVector3f CurrBoneScalarVelocity = InPoseLocalBoneData.BoneScalarVelocities[FrameIdx][BoneIdx];
2672     Объявляет — FVector ParentBoneLocation = FVector::ZeroVector;
2673     Объявляет — FQuat4f ParentBoneRotation = FQuat4f::Identity;
2674     Объявляет — FVector3f ParentBoneScale = FVector3f::OneVector;
2675     Объявляет — FVector3f ParentBoneLinearVelocity = FVector3f::ZeroVector;
2676     Объявляет — FVector3f ParentBoneAngularVelocity = FVector3f::ZeroVector;
2677     Объявляет — FVector3f ParentBoneScalarVelocity = FVector3f::ZeroVector;
2679     Объявляет — const int32 RefParentBoneIdx = BoneParents[BoneIndices[BoneIdx]];
2681     Если (RefParentBoneIdx == INDEX_NONE)
2683       Записывает в ParentBoneLocation значение InPoseRootData.RootLocations[FrameIdx]
2684       Записывает в ParentBoneRotation значение InPoseRootData.RootRotations[FrameIdx]
2685       Записывает в ParentBoneScale значение InPoseRootData.RootScales[FrameIdx]
2686       Записывает в ParentBoneLinearVelocity значение InPoseRootData.RootLinearVelocities[FrameIdx]
2687       Записывает в ParentBoneAngularVelocity значение InPoseRootData.RootAngularVelocities[FrameIdx]
2688       Записывает в ParentBoneScalarVelocity значение InPoseRootData.RootScalarVelocities[FrameIdx]
2690     Иначе
2692       Объявляет — const int32 ParentBoneIdx = RefToBoneIndices[RefParentBoneIdx];
2693       Вызывает check(ParentBoneIdx != INDEX_NONE)
2694       Вызывает check(ParentBoneIdx < BoneIdx)
2695       Вызывает check(BonesToUpdate.Contains(ParentBoneIdx))
2697       Записывает в ParentBoneLocation значение OutPoseGlobalBoneData.BoneLocations[FrameIdx][ParentBoneIdx]
2698       Записывает в ParentBoneRotation значение OutPoseGlobalBoneData.BoneRotations[FrameIdx][ParentBoneIdx]
2699       Записывает в ParentBoneScale значение OutPoseGlobalBoneData.BoneScales[FrameIdx][ParentBoneIdx]
2700       Записывает в ParentBoneLinearVelocity значение OutPoseGlobalBoneData.BoneLinearVelocities[FrameIdx][ParentBoneIdx]
2701       Записывает в ParentBoneAngularVelocity значение OutPoseGlobalBoneData.BoneAngularVelocities[FrameIdx][ParentBoneIdx]
2702       Записывает в ParentBoneScalarVelocity значение OutPoseGlobalBoneData.BoneScalarVelocities[FrameIdx][ParentBoneIdx]
2705     Записывает в OutPoseGlobalBoneData.BoneLocations[FrameIdx][BoneIdx] значение ParentBoneLocation + (FVector)ParentBoneRotation.RotateVector(CurrBoneLocation * ParentBoneScale)
2706     Записывает в OutPoseGlobalBoneData.BoneRotations[FrameIdx][BoneIdx] значение ParentBoneRotation * CurrBoneRotation
2707     Записывает в OutPoseGlobalBoneData.BoneScales[FrameIdx][BoneIdx] значение ParentBoneScale * CurrBoneScale
2708     Записывает в OutPoseGlobalBoneData.BoneLinearVelocities[FrameIdx][BoneIdx] значение ParentBoneLinearVelocity + ParentBoneRotation.RotateVector(CurrBoneLinearVelocity * ParentBoneScale) + ParentBoneAngularVelocity.Cross(ParentBoneRotation.RotateVector(CurrBoneLocation * ParentBoneScale)) + ParentBoneRotation.RotateVector(CurrBoneLocation * ParentBoneScale * ParentBoneScalarVelocity)
2712     Записывает в OutPoseGlobalBoneData.BoneAngularVelocities[FrameIdx][BoneIdx] значение ParentBoneAngularVelocity + ParentBoneRotation.RotateVector(CurrBoneAngularVelocity)
2713     Записывает в OutPoseGlobalBoneData.BoneScalarVelocities[FrameIdx][BoneIdx] значение ParentBoneScalarVelocity + CurrBoneScalarVelocity
```

<a id="sym-208360"></a>

## UE::AnimDatabase::PoseData::Teleport

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2718 · function

```
void UE::AnimDatabase::PoseData::Teleport(const FPoseRootDataView & InOutPoseRootData,const TLearningArrayView<1,const FVector> RootLocations,const TLearningArrayView<1,const FQuat4f> RootRotations)
```

AST · строки 2718–2738

```
2723 Вызывает check(InOutPoseRootData.GetFrameNum() == RootLocations.Num())
2724 Вызывает check(InOutPoseRootData.GetFrameNum() == RootRotations.Num())
2726 Объявляет — const int32 FrameNum = InOutPoseRootData.GetFrameNum();
2728 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2730   Объявляет — const FVector RootLocationDifference = RootLocations[FrameIdx] - InOutPoseRootData.RootLocations[FrameIdx];
2731   Объявляет — const FQuat4f RootRotationDifference = RootRotations[FrameIdx] * InOutPoseRootData.RootRotations[FrameIdx].Inverse();
2733   Записывает в InOutPoseRootData.RootLocations[FrameIdx] значение RootLocationDifference + InOutPoseRootData.RootLocations[FrameIdx]
2734   Записывает в InOutPoseRootData.RootRotations[FrameIdx] значение RootRotationDifference * InOutPoseRootData.RootRotations[FrameIdx]
2735   Записывает в InOutPoseRootData.RootLinearVelocities[FrameIdx] значение RootRotationDifference.RotateVector(InOutPoseRootData.RootLinearVelocities[FrameIdx])
2736   Записывает в InOutPoseRootData.RootAngularVelocities[FrameIdx] значение RootRotationDifference.RotateVector(InOutPoseRootData.RootAngularVelocities[FrameIdx])
```

<a id="sym-208361"></a>

## UE::AnimDatabase::PoseData::BlendRoot

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2740 · function

```
void UE::AnimDatabase::PoseData::BlendRoot(const FPoseRootDataView & OutPoseData,const FPoseRootDataConstView & InPoseA,const FPoseRootDataConstView & InPoseB,const float Alpha)
```

AST · строки 2740–2759

```
2746 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::Blend)
2748 Вызывает check(OutPoseData.GetFrameNum() == InPoseA.GetFrameNum())
2749 Вызывает check(OutPoseData.GetFrameNum() == InPoseB.GetFrameNum())
2751 Объявляет — const int32 FrameNum = OutPoseData.GetFrameNum();
2753 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2755   Записывает в OutPoseData.RootLocations[FrameIdx] значение FMath::Lerp(InPoseA.RootLocations[FrameIdx], InPoseB.RootLocations[FrameIdx], Alpha)
2756   Записывает в OutPoseData.RootRotations[FrameIdx] значение FQuat4f::Slerp(InPoseA.RootRotations[FrameIdx], InPoseB.RootRotations[FrameIdx], Alpha)
2757   Записывает в OutPoseData.RootScales[FrameIdx] значение Math::VectorEerp(InPoseA.RootScales[FrameIdx], InPoseB.RootScales[FrameIdx], Alpha)
```

<a id="sym-208362"></a>

## UE::AnimDatabase::PoseData::IntegrateRoot

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2761 · function

```
void UE::AnimDatabase::PoseData::IntegrateRoot(const FPoseRootDataView & InOutRootData,const float DeltaTime)
```

AST · строки 2761–2775

```
2763 Объявляет — const int32 FrameNum = InOutRootData.GetFrameNum();
2765 Цикл — for (int32 FrameIdx = 1; FrameIdx < FrameNum; FrameIdx++)
2767   Объявляет — const FVector3f RootLocalLinearVelocity = InOutRootData.RootRotations[FrameIdx].UnrotateVector(InOutRootData.RootLinearVelocities[FrameIdx]);
2768   Объявляет — const FVector3f RootLocalAngularVelocity = InOutRootData.RootRotations[FrameIdx].UnrotateVector(InOutRootData.RootAngularVelocities[FrameIdx]);
2770   Записывает в InOutRootData.RootLocations[FrameIdx] значение InOutRootData.RootLocations[FrameIdx - 1] + DeltaTime * (FVector)InOutRootData.RootLinearVelocities[FrameIdx - 1]
2771   Записывает в InOutRootData.RootRotations[FrameIdx] значение FQuat4f::MakeFromRotationVector(DeltaTime * InOutRootData.RootAngularVelocities[FrameIdx - 1]) * InOutRootData.RootRotations[FrameIdx - 1]
2772   Записывает в InOutRootData.RootLinearVelocities[FrameIdx] значение InOutRootData.RootRotations[FrameIdx].RotateVector(RootLocalLinearVelocity)
2773   Записывает в InOutRootData.RootAngularVelocities[FrameIdx] значение InOutRootData.RootRotations[FrameIdx].RotateVector(RootLocalAngularVelocity)
```

<a id="sym-208363"></a>

## UE::AnimDatabase::PoseData::BlendVia

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2777 · function

```
void UE::AnimDatabase::PoseData::BlendVia(const FPoseLocalBoneDataView & OutPoseData,const TLearningArrayView<2,FQuat4f> InOutViaRotations,const FPoseLocalBoneDataConstView & InPoseA,const FPoseLocalBoneDataConstView & InPoseB,const float Alpha)
```

AST · строки 2777–2809

```
2784 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::BlendVia)
2786 Вызывает check(OutPoseData.GetFrameNum() == InPoseA.GetFrameNum())
2787 Вызывает check(OutPoseData.GetFrameNum() == InPoseB.GetFrameNum())
2788 Вызывает check(OutPoseData.GetBoneNum() == InPoseA.GetBoneNum())
2789 Вызывает check(OutPoseData.GetBoneNum() == InPoseB.GetBoneNum())
2790 Вызывает check(OutPoseData.GetFrameNum() == InOutViaRotations.Num<0>())
2791 Вызывает check(OutPoseData.GetBoneNum() == InOutViaRotations.Num<1>())
2793 Объявляет — const int32 FrameNum = OutPoseData.GetFrameNum();
2794 Объявляет — const int32 BoneNum = OutPoseData.GetBoneNum();
2796 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2798   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2800     Объявляет — const FQuat4f RotationDiff = (InPoseB.BoneRotations[FrameIdx][BoneIdx] * InPoseA.BoneRotations[FrameIdx][BoneIdx].Inverse()).GetShortestArcWith(InOutViaRotations[FrameIdx][BoneIdx]);
2802     Записывает в InOutViaRotations[FrameIdx][BoneIdx] значение RotationDiff
2804     Записывает в OutPoseData.BoneLocations[FrameIdx][BoneIdx] значение FMath::Lerp(InPoseA.BoneLocations[FrameIdx][BoneIdx], InPoseB.BoneLocations[FrameIdx][BoneIdx], Alpha)
2805     Записывает в OutPoseData.BoneRotations[FrameIdx][BoneIdx] значение FQuat4f::MakeFromRotationVector(RotationDiff.ToRotationVector() * Alpha) * InPoseA.BoneRotations[FrameIdx][BoneIdx]
2806     Записывает в OutPoseData.BoneScales[FrameIdx][BoneIdx] значение Math::VectorEerp(InPoseA.BoneScales[FrameIdx][BoneIdx], InPoseB.BoneScales[FrameIdx][BoneIdx], Alpha)
```

<a id="sym-208364"></a>

## UE::AnimDatabase::PoseData::FitExtrapolationHalfLives

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2811 · function

```
void UE::AnimDatabase::PoseData::FitExtrapolationHalfLives(const TLearningArrayView<2,FVector3f> OutBoneLocationHalfLives,const TLearningArrayView<2,FVector3f> OutBoneRotationHalfLives,const TLearningArrayView<2,FVector3f> OutBoneScaleHalfLives,const FPoseLocalBoneDataConstView & InPoseSource,const FPoseLocalBoneDataConstView & InPoseTarget,const float ExtrapolationHalfLife,const float ExtrapolationHalfLifeMin,const float ExtrapolationHalfLifeMax,const float MaxLinearVelocity,const float MaxAngularVelocity,const float MaxScalarVelocity)
```

AST · строки 2811–2872

```
2824 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::FitExtrapolationHalfLives)
2826 Вызывает check(InPoseSource.GetFrameNum() == InPoseTarget.GetFrameNum())
2827 Вызывает check(InPoseSource.GetBoneNum() == InPoseTarget.GetBoneNum())
2828 Вызывает check(InPoseSource.GetFrameNum() == OutBoneLocationHalfLives.Num<0>())
2829 Вызывает check(InPoseSource.GetFrameNum() == OutBoneRotationHalfLives.Num<0>())
2830 Вызывает check(InPoseSource.GetFrameNum() == OutBoneScaleHalfLives.Num<0>())
2831 Вызывает check(InPoseSource.GetBoneNum() == OutBoneLocationHalfLives.Num<1>())
2832 Вызывает check(InPoseSource.GetBoneNum() == OutBoneRotationHalfLives.Num<1>())
2833 Вызывает check(InPoseSource.GetBoneNum() == OutBoneScaleHalfLives.Num<1>())
2835 Объявляет — const int32 FrameNum = InPoseSource.GetFrameNum();
2836 Объявляет — const int32 BoneNum = InPoseSource.GetBoneNum();
2838 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2840   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2842     Объявляет — const FVector3f ClampedBoneLinearVelocity = InPoseSource.BoneLinearVelocities[FrameIdx][BoneIdx].GetClampedToMaxSize(MaxLinearVelocity);
2843     Объявляет — const FVector3f ClampedBoneAngularVelocity = InPoseSource.BoneAngularVelocities[FrameIdx][BoneIdx].GetClampedToMaxSize(MaxAngularVelocity);
2844     Объявляет — const FVector3f ClampedBoneScalarVelocity = InPoseSource.BoneScalarVelocities[FrameIdx][BoneIdx].GetClampedToMaxSize(MaxScalarVelocity);
2846     Объявляет — const FVector3f BoneLocationDifference = InPoseTarget.BoneLocations[FrameIdx][BoneIdx] - InPoseSource.BoneLocations[FrameIdx][BoneIdx];
2847     Объявляет — const FVector3f BoneRotationDifference = (InPoseTarget.BoneRotations[FrameIdx][BoneIdx] * InPoseSource.BoneRotations[FrameIdx][BoneIdx].Inverse()).GetShortestArcWith(FQuat4f::Identity).ToRotationVector();
2848     Объявляет — const FVector3f BoneScaleDifference = Math::VectorDivMax(InPoseTarget.BoneScales[FrameIdx][BoneIdx], InPoseSource.BoneScales[FrameIdx][BoneIdx]);
2850     Записывает в OutBoneLocationHalfLives[FrameIdx][BoneIdx] значение Math::ComputeDecayHalfLifeFromDiffAndVelocity( BoneLocationDifference, ClampedBoneLinearVelocity, ExtrapolationHalfLife, ExtrapolationHalfLifeMin, ExtrapolationHalfLifeMax)
2857     Записывает в OutBoneRotationHalfLives[FrameIdx][BoneIdx] значение Math::ComputeDecayHalfLifeFromDiffAndVelocity( BoneRotationDifference, ClampedBoneAngularVelocity, ExtrapolationHalfLife, ExtrapolationHalfLifeMin, ExtrapolationHalfLifeMax)
2864     Записывает в OutBoneScaleHalfLives[FrameIdx][BoneIdx] значение Math::ComputeDecayHalfLifeFromDiffAndVelocity( BoneScaleDifference, ClampedBoneScalarVelocity, ExtrapolationHalfLife, ExtrapolationHalfLifeMin, ExtrapolationHalfLifeMax)
```

<a id="sym-208365"></a>

## UE::AnimDatabase::PoseData::ExtrapolateRoot

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2874 · function

```
void UE::AnimDatabase::PoseData::ExtrapolateRoot(const FPoseRootDataView & OutPoseData,const FPoseRootDataConstView & InPoseData,const float Time,const float RootHalfLife)
```

AST · строки 2874–2914

```
2880 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::ExtrapolateRoot)
2882 Вызывает check(OutPoseData.GetFrameNum() == InPoseData.GetFrameNum())
2884 Объявляет — const int32 FrameNum = OutPoseData.GetFrameNum();
2886 Объявляет — const FVector3f RootHalfLifeVector = FVector3f(RootHalfLife, RootHalfLife, RootHalfLife);
2888 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2890   Вызывает Math::ExtrapolateTranslation( OutPoseData.RootLocations[FrameIdx], OutPoseData.RootLinearVelocities[FrameIdx], InPoseData.RootLocations[FrameIdx], InPoseData.RootLinearVelocities[FrameIdx], Time, RootHalfLifeVector)
2898   Вызывает Math::ExtrapolateRotation( OutPoseData.RootRotations[FrameIdx], OutPoseData.RootAngularVelocities[FrameIdx], InPoseData.RootRotations[FrameIdx], InPoseData.RootAngularVelocities[FrameIdx], Time, RootHalfLifeVector)
2906   Вызывает Math::ExtrapolateScale( OutPoseData.RootScales[FrameIdx], OutPoseData.RootScalarVelocities[FrameIdx], InPoseData.RootScales[FrameIdx], InPoseData.RootScalarVelocities[FrameIdx], Time, RootHalfLifeVector)
```

<a id="sym-208366"></a>

## UE::AnimDatabase::PoseData::Extrapolate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2916 · function

```
void UE::AnimDatabase::PoseData::Extrapolate(const FPoseLocalBoneDataView & OutPoseData,const FPoseLocalBoneDataConstView & InPoseData,const float Time,const TLearningArrayView<2,const FVector3f> BoneLocationHalfLives,const TLearningArrayView<2,const FVector3f> BoneRotationHalfLives,const TLearningArrayView<2,const FVector3f> BoneScaleHalfLives)
```

AST · строки 2916–2967

```
2924 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::Extrapolate)
2926 Вызывает check(OutPoseData.GetFrameNum() == InPoseData.GetFrameNum())
2927 Вызывает check(OutPoseData.GetBoneNum() == InPoseData.GetBoneNum())
2928 Вызывает check(OutPoseData.GetFrameNum() == BoneLocationHalfLives.Num<0>())
2929 Вызывает check(OutPoseData.GetFrameNum() == BoneRotationHalfLives.Num<0>())
2930 Вызывает check(OutPoseData.GetFrameNum() == BoneScaleHalfLives.Num<0>())
2931 Вызывает check(OutPoseData.GetBoneNum() == BoneLocationHalfLives.Num<1>())
2932 Вызывает check(OutPoseData.GetBoneNum() == BoneRotationHalfLives.Num<1>())
2933 Вызывает check(OutPoseData.GetBoneNum() == BoneScaleHalfLives.Num<1>())
2935 Объявляет — const int32 FrameNum = OutPoseData.GetFrameNum();
2936 Объявляет — const int32 BoneNum = OutPoseData.GetBoneNum();
2938 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2940   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2942     Вызывает Math::ExtrapolateTranslation( OutPoseData.BoneLocations[FrameIdx][BoneIdx], OutPoseData.BoneLinearVelocities[FrameIdx][BoneIdx], InPoseData.BoneLocations[FrameIdx][BoneIdx], InPoseData.BoneLinearVelocities[FrameIdx][BoneIdx], Time, BoneLocationHalfLives[FrameIdx][BoneIdx])
2950     Вызывает Math::ExtrapolateRotation( OutPoseData.BoneRotations[FrameIdx][BoneIdx], OutPoseData.BoneAngularVelocities[FrameIdx][BoneIdx], InPoseData.BoneRotations[FrameIdx][BoneIdx], InPoseData.BoneAngularVelocities[FrameIdx][BoneIdx], Time, BoneRotationHalfLives[FrameIdx][BoneIdx])
2958     Вызывает Math::ExtrapolateScale( OutPoseData.BoneScales[FrameIdx][BoneIdx], OutPoseData.BoneScalarVelocities[FrameIdx][BoneIdx], InPoseData.BoneScales[FrameIdx][BoneIdx], InPoseData.BoneScalarVelocities[FrameIdx][BoneIdx], Time, BoneScaleHalfLives[FrameIdx][BoneIdx])
```

<a id="sym-208367"></a>

## UE::AnimDatabase::PoseData::FitInertializationOffsetsRoot

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2969 · function

```
void UE::AnimDatabase::PoseData::FitInertializationOffsetsRoot(const FPoseRootDataView & OutOffsetPose,const FPoseRootDataConstView & InPoseSource,const FPoseRootDataConstView & InPoseTarget)
```

AST · строки 2969–2994

```
2974 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::FitInertializationOffsetsRoot)
2976 Вызывает check(OutOffsetPose.GetFrameNum() == InPoseSource.GetFrameNum())
2977 Вызывает check(OutOffsetPose.GetFrameNum() == InPoseTarget.GetFrameNum())
2979 Объявляет — const int32 FrameNum = OutOffsetPose.GetFrameNum();
2981 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
2983   Объявляет — const FVector RootLocationDifference = InPoseSource.RootLocations[FrameIdx] - InPoseTarget.RootLocations[FrameIdx];
2984   Объявляет — const FQuat4f RootRotationDifference = (InPoseSource.RootRotations[FrameIdx] * InPoseTarget.RootRotations[FrameIdx].Inverse()).GetShortestArcWith(FQuat4f::Identity);
2985   Объявляет — const FVector3f RootScaleDifference = Math::VectorDivMax(InPoseSource.RootScales[FrameIdx], InPoseTarget.RootScales[FrameIdx]);
2987   Записывает в OutOffsetPose.RootLocations[FrameIdx] значение RootLocationDifference
2988   Записывает в OutOffsetPose.RootRotations[FrameIdx] значение RootRotationDifference
2989   Записывает в OutOffsetPose.RootScales[FrameIdx] значение RootScaleDifference
2990   Записывает в OutOffsetPose.RootLinearVelocities[FrameIdx] значение InPoseSource.RootLinearVelocities[FrameIdx] - InPoseTarget.RootLinearVelocities[FrameIdx]
2991   Записывает в OutOffsetPose.RootAngularVelocities[FrameIdx] значение InPoseSource.RootAngularVelocities[FrameIdx] - InPoseTarget.RootAngularVelocities[FrameIdx]
2992   Записывает в OutOffsetPose.RootScalarVelocities[FrameIdx] значение InPoseSource.RootScalarVelocities[FrameIdx] - InPoseTarget.RootScalarVelocities[FrameIdx]
```

<a id="sym-208368"></a>

## UE::AnimDatabase::PoseData::ApplyInertializationOffsetsRoot

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 2996 · function

```
void UE::AnimDatabase::PoseData::ApplyInertializationOffsetsRoot(const FPoseRootDataView & OutFinalPose,const FPoseRootDataConstView & InOffsetPose,const FPoseRootDataConstView & InPoseTarget,const float BlendTime,const float BlendDuration)
```

AST · строки 2996–3035

```
3003 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::ApplyInertializationOffsetsRoot)
3005 Вызывает check(OutFinalPose.GetFrameNum() == InOffsetPose.GetFrameNum())
3006 Вызывает check(OutFinalPose.GetFrameNum() == InPoseTarget.GetFrameNum())
3008 Объявляет — const int32 FrameNum = OutFinalPose.GetFrameNum();
3011 Объявляет — const float RT = FMath::Clamp(BlendTime / (BlendDuration + UE_SMALL_NUMBER), 0.0f, 1.0f);
3012 Объявляет — const float RW0 = 2.0f * RT * RT * RT - 3.0f * RT * RT + 1.0f;
3013 Объявляет — const float RW1 = (RT * RT * RT - 2.0f * RT * RT + RT) * BlendDuration;
3014 Объявляет — const float RW2 = (6.0f * RT * RT - 6.0f * RT) / (BlendDuration + UE_SMALL_NUMBER);
3015 Объявляет — const float RW3 = 3.0f * RT * RT - 4.0f * RT + 1.0f;
3017 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3019   Объявляет — const FVector RootLocationOffset = RW0 * InOffsetPose.RootLocations[FrameIdx] + RW1 * (FVector)InOffsetPose.RootLinearVelocities[FrameIdx];
3020   Объявляет — const FQuat4f RootRotationOffset = FQuat4f::MakeFromRotationVector( RW0 * InOffsetPose.RootRotations[FrameIdx].ToRotationVector() + RW1 * InOffsetPose.RootAngularVelocities[FrameIdx]);
3022   Объявляет — const FVector3f RootScaleOffset =Math::VectorExp(RW0 * Math::VectorLogSafe(InOffsetPose.RootScales[FrameIdx]) + RW1 * InOffsetPose.RootScalarVelocities[FrameIdx]);
3023   Объявляет — const FVector3f RootLinearVelocityOffset = RW2 * (FVector3f)InOffsetPose.RootLocations[FrameIdx] + RW3 * InOffsetPose.RootLinearVelocities[FrameIdx];
3024   Объявляет — const FVector3f RootAngularVelocityOffset = RW2 * InOffsetPose.RootRotations[FrameIdx].ToRotationVector() + RW3 * InOffsetPose.RootAngularVelocities[FrameIdx];
3026   Объявляет — const FVector3f RootScalarVelocityOffset = RW2 * Math::VectorLogSafe(InOffsetPose.RootScales[FrameIdx]) + RW3 * InOffsetPose.RootScalarVelocities[FrameIdx];
3028   Записывает в OutFinalPose.RootLocations[FrameIdx] значение RootLocationOffset + InPoseTarget.RootLocations[FrameIdx]
3029   Записывает в OutFinalPose.RootRotations[FrameIdx] значение RootRotationOffset * InPoseTarget.RootRotations[FrameIdx]
3030   Записывает в OutFinalPose.RootScales[FrameIdx] значение RootScaleOffset * InPoseTarget.RootScales[FrameIdx]
3031   Записывает в OutFinalPose.RootLinearVelocities[FrameIdx] значение RootLinearVelocityOffset + InPoseTarget.RootLinearVelocities[FrameIdx]
3032   Записывает в OutFinalPose.RootAngularVelocities[FrameIdx] значение RootAngularVelocityOffset + RootRotationOffset.RotateVector(InPoseTarget.RootAngularVelocities[FrameIdx])
3033   Записывает в OutFinalPose.RootScalarVelocities[FrameIdx] значение RootScalarVelocityOffset + InPoseTarget.RootScalarVelocities[FrameIdx]
```

<a id="sym-208369"></a>

## UE::AnimDatabase::PoseData::FitInertializationOffsets

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3037 · function

```
void UE::AnimDatabase::PoseData::FitInertializationOffsets(const FPoseLocalBoneDataView & OutOffsetPose,const FPoseLocalBoneDataConstView & InPoseSource,const FPoseLocalBoneDataConstView & InPoseTarget)
```

AST · строки 3037–3068

```
3042 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::FitInertializationOffsets)
3044 Вызывает check(OutOffsetPose.GetFrameNum() == InPoseSource.GetFrameNum())
3045 Вызывает check(OutOffsetPose.GetBoneNum() == InPoseSource.GetBoneNum())
3046 Вызывает check(OutOffsetPose.GetFrameNum() == InPoseTarget.GetFrameNum())
3047 Вызывает check(OutOffsetPose.GetBoneNum() == InPoseTarget.GetBoneNum())
3049 Объявляет — const int32 FrameNum = OutOffsetPose.GetFrameNum();
3050 Объявляет — const int32 BoneNum = OutOffsetPose.GetBoneNum();
3052 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3054   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
3056     Объявляет — const FVector3f BoneLocationDifference = InPoseSource.BoneLocations[FrameIdx][BoneIdx] - InPoseTarget.BoneLocations[FrameIdx][BoneIdx];
3057     Объявляет — const FQuat4f BoneRotationDifference = (InPoseSource.BoneRotations[FrameIdx][BoneIdx] * InPoseTarget.BoneRotations[FrameIdx][BoneIdx].Inverse()).GetShortestArcWith(FQuat4f::Identity);
3058     Объявляет — const FVector3f BoneScaleDifference = Math::VectorDivMax(InPoseSource.BoneScales[FrameIdx][BoneIdx], InPoseTarget.BoneScales[FrameIdx][BoneIdx]);
3060     Записывает в OutOffsetPose.BoneLocations[FrameIdx][BoneIdx] значение BoneLocationDifference
3061     Записывает в OutOffsetPose.BoneRotations[FrameIdx][BoneIdx] значение BoneRotationDifference
3062     Записывает в OutOffsetPose.BoneScales[FrameIdx][BoneIdx] значение BoneScaleDifference
3063     Записывает в OutOffsetPose.BoneLinearVelocities[FrameIdx][BoneIdx] значение InPoseSource.BoneLinearVelocities[FrameIdx][BoneIdx] - InPoseTarget.BoneLinearVelocities[FrameIdx][BoneIdx]
3064     Записывает в OutOffsetPose.BoneAngularVelocities[FrameIdx][BoneIdx] значение InPoseSource.BoneAngularVelocities[FrameIdx][BoneIdx] - InPoseTarget.BoneAngularVelocities[FrameIdx][BoneIdx]
3065     Записывает в OutOffsetPose.BoneScalarVelocities[FrameIdx][BoneIdx] значение InPoseSource.BoneScalarVelocities[FrameIdx][BoneIdx] - InPoseTarget.BoneScalarVelocities[FrameIdx][BoneIdx]
```

<a id="sym-208370"></a>

## UE::AnimDatabase::PoseData::ApplyInertializationOffsets

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3070 · function

```
void UE::AnimDatabase::PoseData::ApplyInertializationOffsets(const FPoseLocalBoneDataView & OutFinalPose,const FPoseLocalBoneDataConstView & InOffsetPose,const FPoseLocalBoneDataConstView & InPoseTarget,const float BlendTime,const float BlendDuration)
```

AST · строки 3070–3115

```
3077 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::ApplyInertializationOffsets)
3079 Вызывает check(OutFinalPose.GetFrameNum() == InOffsetPose.GetFrameNum())
3080 Вызывает check(OutFinalPose.GetBoneNum() == InOffsetPose.GetBoneNum())
3081 Вызывает check(OutFinalPose.GetFrameNum() == InPoseTarget.GetFrameNum())
3082 Вызывает check(OutFinalPose.GetBoneNum() == InPoseTarget.GetBoneNum())
3084 Объявляет — const int32 FrameNum = OutFinalPose.GetFrameNum();
3085 Объявляет — const int32 BoneNum = OutFinalPose.GetBoneNum();
3088 Объявляет — const float T = FMath::Clamp(BlendTime / (BlendDuration + UE_SMALL_NUMBER), 0.0f, 1.0f);
3089 Объявляет — const float W0 = 2.0f * T * T * T - 3.0f * T * T + 1.0f;
3090 Объявляет — const float W1 = (T * T * T - 2.0f * T * T + T) * BlendDuration;
3091 Объявляет — const float W2 = (6.0f * T * T - 6.0f * T) / (BlendDuration + UE_SMALL_NUMBER);
3092 Объявляет — const float W3 = 3.0f * T * T - 4.0f * T + 1.0f;
3094 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3096   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
3098     Объявляет — const FVector3f BoneLocationOffset = W0 * InOffsetPose.BoneLocations[FrameIdx][BoneIdx] + W1 * InOffsetPose.BoneLinearVelocities[FrameIdx][BoneIdx];
3099     Объявляет — const FQuat4f BoneRotationOffset = FQuat4f::MakeFromRotationVector( W0 * InOffsetPose.BoneRotations[FrameIdx][BoneIdx].ToRotationVector() + W1 * InOffsetPose.BoneAngularVelocities[FrameIdx][BoneIdx]);
3101     Объявляет — const FVector3f BoneScaleOffset = Math::VectorExp(W0 * Math::VectorLogSafe(InOffsetPose.BoneScales[FrameIdx][BoneIdx]) + W1 * InOffsetPose.BoneScalarVelocities[FrameIdx][BoneIdx]);
3102     Объявляет — const FVector3f BoneLinearVelocityOffset = W2 * InOffsetPose.BoneLocations[FrameIdx][BoneIdx] + W3 * InOffsetPose.BoneLinearVelocities[FrameIdx][BoneIdx];
3103     Объявляет — const FVector3f BoneAngularVelocityOffset = W2 * InOffsetPose.BoneRotations[FrameIdx][BoneIdx].ToRotationVector() + W3 * InOffsetPose.BoneAngularVelocities[FrameIdx][BoneIdx];
3105     Объявляет — const FVector3f BoneScalarVelocityOffset = W2 * Math::VectorLogSafe(InOffsetPose.BoneScales[FrameIdx][BoneIdx]) + W3 * InOffsetPose.BoneScalarVelocities[FrameIdx][BoneIdx];
3107     Записывает в OutFinalPose.BoneLocations[FrameIdx][BoneIdx] значение BoneLocationOffset + InPoseTarget.BoneLocations[FrameIdx][BoneIdx]
3108     Записывает в OutFinalPose.BoneRotations[FrameIdx][BoneIdx] значение BoneRotationOffset * InPoseTarget.BoneRotations[FrameIdx][BoneIdx]
3109     Записывает в OutFinalPose.BoneScales[FrameIdx][BoneIdx] значение BoneScaleOffset * InPoseTarget.BoneScales[FrameIdx][BoneIdx]
3110     Записывает в OutFinalPose.BoneLinearVelocities[FrameIdx][BoneIdx] значение BoneLinearVelocityOffset + InPoseTarget.BoneLinearVelocities[FrameIdx][BoneIdx]
3111     Записывает в OutFinalPose.BoneAngularVelocities[FrameIdx][BoneIdx] значение BoneAngularVelocityOffset + BoneRotationOffset.RotateVector(InPoseTarget.BoneAngularVelocities[FrameIdx][BoneIdx])
3112     Записывает в OutFinalPose.BoneScalarVelocities[FrameIdx][BoneIdx] значение BoneScalarVelocityOffset + InPoseTarget.BoneScalarVelocities[FrameIdx][BoneIdx]
```

<a id="sym-208371"></a>

## UE::AnimDatabase::PoseData::FitInertializationOffsetsAttributes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3117 · function

```
void UE::AnimDatabase::PoseData::FitInertializationOffsetsAttributes(const FPoseAttributeDataView & OutOffsetPose,const FPoseAttributeDataConstView & InPoseSource,const FPoseAttributeDataConstView & InPoseTarget)
```

AST · строки 3117–3196

```
3122 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::FitInertializationOffsetsAttributes)
3124 Вызывает check(OutOffsetPose.GetFrameNum() == InPoseSource.GetFrameNum())
3125 Вызывает check(UE::Learning::Array::Equal(OutOffsetPose.GetAttributeTypes(), InPoseSource.GetAttributeTypes()))
3126 Вызывает check(OutOffsetPose.GetFrameNum() == InPoseTarget.GetFrameNum())
3127 Вызывает check(UE::Learning::Array::Equal(OutOffsetPose.GetAttributeTypes(), InPoseTarget.GetAttributeTypes()))
3129 Объявляет — const int32 FrameNum = OutOffsetPose.GetFrameNum();
3130 Объявляет — const int32 AttributeNum = OutOffsetPose.GetAttributeNum();
3132 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3134   Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
3136     Объявляет — const EAnimDatabaseAttributeType AttributeType = InPoseSource.GetAttributeType(AttributeIdx);
3137     Объявляет — const bool bSourceActive = InPoseSource.GetAttributeActive(FrameIdx, AttributeIdx);
3138     Объявляет — const bool bTargetActive = InPoseTarget.GetAttributeActive(FrameIdx, AttributeIdx);
3140     Вызывает OutOffsetPose.SetAttributeActive(FrameIdx, AttributeIdx, bSourceActive && bTargetActive)
3142     Если (OutOffsetPose.GetAttributeActive(FrameIdx, AttributeIdx))
3144       Выбор ветви — switch (AttributeType)
3146         Ветка EAnimDatabaseAttributeType::Null
3146           Выходит из ближайшего цикла или switch — break;
3147         Ветка EAnimDatabaseAttributeType::Bool
3147           Вызывает OutOffsetPose.SetBool(FrameIdx, AttributeIdx, false)
3147           Выходит из ближайшего цикла или switch — break;
3148         Ветка EAnimDatabaseAttributeType::Float
3148           Вызывает OutOffsetPose.SetFloat(FrameIdx, AttributeIdx, InPoseSource.GetFloat(FrameIdx, AttributeIdx) - InPoseTarget.GetFloat(FrameIdx, AttributeIdx))
3148           Выходит из ближайшего цикла или switch — break;
3149         Ветка EAnimDatabaseAttributeType::Angle
3149           Вызывает OutOffsetPose.SetAngle(FrameIdx, AttributeIdx, FMath::FindDeltaAngleRadians(InPoseTarget.GetAngle(FrameIdx, AttributeIdx), InPoseSource.GetAngle(FrameIdx, AttributeIdx)))
3149           Выходит из ближайшего цикла или switch — break;
3150         Ветка EAnimDatabaseAttributeType::Location
3150           Вызывает OutOffsetPose.SetLocation(FrameIdx, AttributeIdx, InPoseSource.GetLocation(FrameIdx, AttributeIdx) - InPoseTarget.GetLocation(FrameIdx, AttributeIdx))
3150           Выходит из ближайшего цикла или switch — break;
3151         Ветка EAnimDatabaseAttributeType::Rotation
3151           Вызывает OutOffsetPose.SetRotation(FrameIdx, AttributeIdx, (InPoseSource.GetRotation(FrameIdx, AttributeIdx) * InPoseTarget.GetRotation(FrameIdx, AttributeIdx).Inverse()).GetShortestArcWith(FQuat4f::Identity))
3151           Выходит из ближайшего цикла или switch — break;
3152         Ветка EAnimDatabaseAttributeType::Scale
3152           Вызывает OutOffsetPose.SetScale(FrameIdx, AttributeIdx, Math::VectorDivMax(InPoseSource.GetScale(FrameIdx, AttributeIdx), InPoseTarget.GetScale(FrameIdx, AttributeIdx)))
3152           Выходит из ближайшего цикла или switch — break;
3153         Ветка EAnimDatabaseAttributeType::LinearVelocity
3153           Вызывает OutOffsetPose.SetLinearVelocity(FrameIdx, AttributeIdx, InPoseSource.GetLinearVelocity(FrameIdx, AttributeIdx) - InPoseTarget.GetLinearVelocity(FrameIdx, AttributeIdx))
3153           Выходит из ближайшего цикла или switch — break;
3154         Ветка EAnimDatabaseAttributeType::AngularVelocity
3154           Вызывает OutOffsetPose.SetAngularVelocity(FrameIdx, AttributeIdx, InPoseSource.GetAngularVelocity(FrameIdx, AttributeIdx) - InPoseTarget.GetAngularVelocity(FrameIdx, AttributeIdx))
3154           Выходит из ближайшего цикла или switch — break;
3155         Ветка EAnimDatabaseAttributeType::ScalarVelocity
3155           Вызывает OutOffsetPose.SetScalarVelocity(FrameIdx, AttributeIdx, InPoseSource.GetScalarVelocity(FrameIdx, AttributeIdx) - InPoseTarget.GetScalarVelocity(FrameIdx, AttributeIdx))
3155           Выходит из ближайшего цикла или switch — break;
3156         Ветка EAnimDatabaseAttributeType::Direction
3156           Вызывает OutOffsetPose.SetDirection(FrameIdx, AttributeIdx, InPoseSource.GetDirection(FrameIdx, AttributeIdx) - InPoseTarget.GetDirection(FrameIdx, AttributeIdx))
3156           Выходит из ближайшего цикла или switch — break;
3157         Ветка EAnimDatabaseAttributeType::Transform
3159           Объявляет — const FTransform3f TargetTransform = InPoseTarget.GetTransform(FrameIdx, AttributeIdx);
3160           Объявляет — const FTransform3f SourceTransform = InPoseSource.GetTransform(FrameIdx, AttributeIdx);
3161           Объявляет — FTransform3f OutTransform = FTransform3f::Identity;
3162           Вызывает OutTransform.SetLocation(SourceTransform.GetLocation() - TargetTransform.GetLocation())
3163           Вызывает OutTransform.SetRotation((SourceTransform.GetRotation() * TargetTransform.GetRotation().Inverse()).GetShortestArcWith(FQuat4f::Identity))
3164           Вызывает OutTransform.SetScale3D(Math::VectorDivMax(SourceTransform.GetScale3D(), TargetTransform.GetScale3D()))
3165           Вызывает OutOffsetPose.SetTransform(FrameIdx, AttributeIdx, OutTransform)
3166           Выходит из ближайшего цикла или switch — break;
3169         Ветка EAnimDatabaseAttributeType::Event
3171           Объявляет — bool bTargetEventKnown = false, bSourceEventKnown = false;
3172           Объявляет — float TargetTimeUntilEvent = UE_MAX_FLT, SourceTimeUntilEvent = UE_MAX_FLT;
3173           Вызывает InPoseTarget.GetEvent(bTargetEventKnown, TargetTimeUntilEvent, FrameIdx, AttributeIdx)
3174           Вызывает InPoseSource.GetEvent(bSourceEventKnown, SourceTimeUntilEvent, FrameIdx, AttributeIdx)
3176           Если (bTargetEventKnown && bSourceEventKnown)
3178             Вызывает OutOffsetPose.SetEvent(FrameIdx, AttributeIdx, true, SourceTimeUntilEvent - TargetTimeUntilEvent)
3180           Иначе
3182             Вызывает OutOffsetPose.SetEvent(FrameIdx, AttributeIdx, false, UE_MAX_FLT)
3187     Иначе
3189       Вызывает UE::Learning::Array::Zero( OutOffsetPose.AttributeData[FrameIdx].Slice( OutOffsetPose.GetAttributeOffset(AttributeIdx), OutOffsetPose.GetAttributeSize(AttributeIdx)))
```

<a id="sym-208372"></a>

## UE::AnimDatabase::PoseData::ApplyInertializationOffsetsAttributes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3198 · function

```
void UE::AnimDatabase::PoseData::ApplyInertializationOffsetsAttributes(const FPoseAttributeDataView & OutFinalPose,const FPoseAttributeDataConstView & InOffsetPose,const FPoseAttributeDataConstView & InPoseTarget,const float BlendTime,const float BlendDuration)
```

AST · строки 3198–3295

```
3205 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::ApplyInertializationOffsetsAttributes)
3207 Вызывает check(OutFinalPose.GetFrameNum() == InOffsetPose.GetFrameNum())
3208 Вызывает check(Learning::Array::Equal(OutFinalPose.GetAttributeTypes(), InOffsetPose.GetAttributeTypes()))
3209 Вызывает check(OutFinalPose.GetFrameNum() == InPoseTarget.GetFrameNum())
3210 Вызывает check(Learning::Array::Equal(OutFinalPose.GetAttributeTypes(), InPoseTarget.GetAttributeTypes()))
3212 Объявляет — const int32 FrameNum = OutFinalPose.GetFrameNum();
3213 Объявляет — const int32 AttributeNum = OutFinalPose.GetAttributeNum();
3215 Объявляет — const float T = FMath::Clamp(BlendTime / (BlendDuration + UE_SMALL_NUMBER), 0.0f, 1.0f);
3216 Объявляет — const float Alpha = 1.0f - T * T * (3.0f - 2.0f * T);
3218 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3220   Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
3222     Объявляет — const EAnimDatabaseAttributeType AttributeType = InPoseTarget.GetAttributeType(AttributeIdx);
3223     Объявляет — const bool bTargetActive = InPoseTarget.GetAttributeActive(FrameIdx, AttributeIdx);
3224     Объявляет — const bool bOffsetActive = InOffsetPose.GetAttributeActive(FrameIdx, AttributeIdx);
3226     Вызывает OutFinalPose.SetAttributeActive(FrameIdx, AttributeIdx, bTargetActive)
3228     Если (bTargetActive && bOffsetActive)
3230       Выбор ветви — switch (AttributeType)
3232         Ветка EAnimDatabaseAttributeType::Null
3232           Выходит из ближайшего цикла или switch — break;
3233         Ветка EAnimDatabaseAttributeType::Bool
3233           Вызывает OutFinalPose.SetBool(FrameIdx, AttributeIdx, InPoseTarget.GetBool(FrameIdx, AttributeIdx))
3233           Выходит из ближайшего цикла или switch — break;
3234         Ветка EAnimDatabaseAttributeType::Float
3234           Вызывает OutFinalPose.SetFloat(FrameIdx, AttributeIdx, Alpha * InOffsetPose.GetFloat(FrameIdx, AttributeIdx) + InPoseTarget.GetFloat(FrameIdx, AttributeIdx))
3234           Выходит из ближайшего цикла или switch — break;
3235         Ветка EAnimDatabaseAttributeType::Angle
3235           Вызывает OutFinalPose.SetAngle(FrameIdx, AttributeIdx, Alpha * InOffsetPose.GetAngle(FrameIdx, AttributeIdx) + InPoseTarget.GetAngle(FrameIdx, AttributeIdx))
3235           Выходит из ближайшего цикла или switch — break;
3236         Ветка EAnimDatabaseAttributeType::Location
3236           Вызывает OutFinalPose.SetLocation(FrameIdx, AttributeIdx, Alpha * InOffsetPose.GetLocation(FrameIdx, AttributeIdx) + InPoseTarget.GetLocation(FrameIdx, AttributeIdx))
3236           Выходит из ближайшего цикла или switch — break;
3237         Ветка EAnimDatabaseAttributeType::Rotation
3237           Вызывает OutFinalPose.SetRotation(FrameIdx, AttributeIdx, FQuat4f::MakeFromRotationVector(Alpha * InOffsetPose.GetRotation(FrameIdx, AttributeIdx).ToRotationVector()) * InPoseTarget.GetRotation(FrameIdx, AttributeIdx))
3237           Выходит из ближайшего цикла или switch — break;
3238         Ветка EAnimDatabaseAttributeType::Scale
3238           Вызывает OutFinalPose.SetScale(FrameIdx, AttributeIdx, Math::VectorExp(Alpha * Math::VectorLogSafe(InOffsetPose.GetScale(FrameIdx, AttributeIdx))) * InPoseTarget.GetScale(FrameIdx, AttributeIdx))
3238           Выходит из ближайшего цикла или switch — break;
3239         Ветка EAnimDatabaseAttributeType::LinearVelocity
3239           Вызывает OutFinalPose.SetLinearVelocity(FrameIdx, AttributeIdx, Alpha * InOffsetPose.GetLinearVelocity(FrameIdx, AttributeIdx) + InPoseTarget.GetLinearVelocity(FrameIdx, AttributeIdx))
3239           Выходит из ближайшего цикла или switch — break;
3240         Ветка EAnimDatabaseAttributeType::AngularVelocity
3240           Вызывает OutFinalPose.SetAngularVelocity(FrameIdx, AttributeIdx, Alpha * InOffsetPose.GetAngularVelocity(FrameIdx, AttributeIdx) + InPoseTarget.GetAngularVelocity(FrameIdx, AttributeIdx))
3240           Выходит из ближайшего цикла или switch — break;
3241         Ветка EAnimDatabaseAttributeType::ScalarVelocity
3241           Вызывает OutFinalPose.SetScalarVelocity(FrameIdx, AttributeIdx, Alpha * InOffsetPose.GetScalarVelocity(FrameIdx, AttributeIdx) + InPoseTarget.GetScalarVelocity(FrameIdx, AttributeIdx))
3241           Выходит из ближайшего цикла или switch — break;
3242         Ветка EAnimDatabaseAttributeType::Direction
3242           Вызывает OutFinalPose.SetDirection(FrameIdx, AttributeIdx, (Alpha * InOffsetPose.GetDirection(FrameIdx, AttributeIdx) + InPoseTarget.GetDirection(FrameIdx, AttributeIdx)).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector))
3242           Выходит из ближайшего цикла или switch — break;
3243         Ветка EAnimDatabaseAttributeType::Transform
3245           Объявляет — const FTransform3f TargetTransform = InPoseTarget.GetTransform(FrameIdx, AttributeIdx);
3246           Объявляет — const FTransform3f OffsetTransform = InOffsetPose.GetTransform(FrameIdx, AttributeIdx);
3247           Объявляет — FTransform3f OutTransform = FTransform3f::Identity;
3248           Вызывает OutTransform.SetLocation(Alpha * OffsetTransform.GetLocation() + TargetTransform.GetLocation())
3249           Вызывает OutTransform.SetRotation(FQuat4f::MakeFromRotationVector(Alpha * OffsetTransform.GetRotation().ToRotationVector()) * TargetTransform.GetRotation())
3250           Вызывает OutTransform.SetScale3D(Math::VectorExp(Alpha * Math::VectorLogSafe(OffsetTransform.GetScale3D())) * TargetTransform.GetScale3D())
3251           Вызывает OutFinalPose.SetTransform(FrameIdx, AttributeIdx, OutTransform)
3252           Выходит из ближайшего цикла или switch — break;
3255         Ветка EAnimDatabaseAttributeType::Event
3257           Объявляет — bool bTargetEventKnown = false, bOffsetEventKnown = false;
3258           Объявляет — float TargetTimeUntilEvent = UE_MAX_FLT, OffsetTimeUntilEvent = UE_MAX_FLT;
3259           Вызывает InPoseTarget.GetEvent(bTargetEventKnown, TargetTimeUntilEvent, FrameIdx, AttributeIdx)
3260           Вызывает InOffsetPose.GetEvent(bOffsetEventKnown, OffsetTimeUntilEvent, FrameIdx, AttributeIdx)
3262           Если (bTargetEventKnown)
3264             Если (bOffsetEventKnown)
3266               Вызывает OutFinalPose.SetEvent(FrameIdx, AttributeIdx, true, Alpha * OffsetTimeUntilEvent + TargetTimeUntilEvent)
3268             Иначе
3270               Вызывает OutFinalPose.SetEvent(FrameIdx, AttributeIdx, true, TargetTimeUntilEvent)
3273           Иначе
3275             Вызывает OutFinalPose.SetEvent(FrameIdx, AttributeIdx, false, UE_MAX_FLT)
3277           Выходит из ближайшего цикла или switch — break;
3279         Ветка default
3280           Вызывает checkNoEntry()
3283     Иначе
3285       Вызывает UE::Learning::Array::Copy( OutFinalPose.AttributeData[FrameIdx].Slice( OutFinalPose.GetAttributeOffset(AttributeIdx), OutFinalPose.GetAttributeSize(AttributeIdx)), InPoseTarget.AttributeData[FrameIdx].Slice( InPoseTarget.GetAttributeOffset(AttributeIdx), InPoseTarget.GetAttributeSize(AttributeIdx)))
```

<a id="sym-208373"></a>

## UE::AnimDatabase::PoseData::UpdateInplaceUsingVelocityIntegrationMix

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3297 · function

```
void UE::AnimDatabase::PoseData::UpdateInplaceUsingVelocityIntegrationMix(const FPoseRootDataView & InOutPose,const FPoseRootDataConstView & InTargetPose,const float DeltaTime,const float VelocityAlpha)
```

AST · строки 3297–3323

```
3303 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::UpdateInplaceUsingVelocityIntegrationMix)
3305 Вызывает check(InOutPose.GetFrameNum() == InTargetPose.GetFrameNum())
3306 Вызывает check(InOutPose.GetFrameNum() == InTargetPose.GetFrameNum())
3308 Объявляет — const int32 FrameNum = InOutPose.GetFrameNum();
3310 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3312   Объявляет — const FVector RootLocationIntegrated = InOutPose.RootLocations[FrameIdx] + DeltaTime * (FVector)InTargetPose.RootLinearVelocities[FrameIdx];
3313   Объявляет — const FQuat4f RootRotationIntegrated = FQuat4f::MakeFromRotationVector(DeltaTime * InTargetPose.RootAngularVelocities[FrameIdx]) * InOutPose.RootRotations[FrameIdx];
3314   Объявляет — const FVector3f RootScaleIntegrated = Math::VectorExpSafe(DeltaTime * InTargetPose.RootScalarVelocities[FrameIdx]) * InOutPose.RootScales[FrameIdx];
3316   Записывает в InOutPose.RootLocations[FrameIdx] значение FMath::Lerp(InTargetPose.RootLocations[FrameIdx], RootLocationIntegrated, VelocityAlpha)
3317   Записывает в InOutPose.RootRotations[FrameIdx] значение FQuat4f::Slerp(InTargetPose.RootRotations[FrameIdx], RootRotationIntegrated, VelocityAlpha)
3318   Записывает в InOutPose.RootScales[FrameIdx] значение Math::VectorEerp(InTargetPose.RootScales[FrameIdx], RootScaleIntegrated, VelocityAlpha)
3319   Записывает в InOutPose.RootLinearVelocities[FrameIdx] значение InTargetPose.RootLinearVelocities[FrameIdx]
3320   Записывает в InOutPose.RootAngularVelocities[FrameIdx] значение InTargetPose.RootAngularVelocities[FrameIdx]
3321   Записывает в InOutPose.RootScalarVelocities[FrameIdx] значение InTargetPose.RootScalarVelocities[FrameIdx]
```

<a id="sym-208374"></a>

## UE::AnimDatabase::PoseData::UpdateInplaceUsingVelocityIntegrationMix

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3325 · function

```
void UE::AnimDatabase::PoseData::UpdateInplaceUsingVelocityIntegrationMix(const FPoseLocalBoneDataView & InOutPose,const FPoseLocalBoneDataConstView & InTargetPose,const float DeltaTime,const float VelocityAlpha)
```

AST · строки 3325–3357

```
3331 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::UpdateInplaceUsingVelocityIntegrationMix)
3333 Вызывает check(InOutPose.GetFrameNum() == InTargetPose.GetFrameNum())
3334 Вызывает check(InOutPose.GetBoneNum() == InTargetPose.GetBoneNum())
3335 Вызывает check(InOutPose.GetFrameNum() == InTargetPose.GetFrameNum())
3336 Вызывает check(InOutPose.GetBoneNum() == InTargetPose.GetBoneNum())
3338 Объявляет — const int32 FrameNum = InOutPose.GetFrameNum();
3339 Объявляет — const int32 BoneNum = InOutPose.GetBoneNum();
3341 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3343   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
3345     Объявляет — const FVector3f BoneLocationIntegrated = DeltaTime * InTargetPose.BoneLinearVelocities[FrameIdx][BoneIdx] + InOutPose.BoneLocations[FrameIdx][BoneIdx];
3346     Объявляет — const FQuat4f BoneRotationIntegrated = FQuat4f::MakeFromRotationVector(DeltaTime * InTargetPose.BoneAngularVelocities[FrameIdx][BoneIdx]) * InOutPose.BoneRotations[FrameIdx][BoneIdx];
3347     Объявляет — const FVector3f BoneScaleIntegrated = Math::VectorExpSafe(DeltaTime * InTargetPose.BoneScalarVelocities[FrameIdx][BoneIdx]) * InOutPose.BoneScales[FrameIdx][BoneIdx];
3349     Записывает в InOutPose.BoneLocations[FrameIdx][BoneIdx] значение FMath::Lerp(InTargetPose.BoneLocations[FrameIdx][BoneIdx], BoneLocationIntegrated, VelocityAlpha)
3350     Записывает в InOutPose.BoneRotations[FrameIdx][BoneIdx] значение FQuat4f::Slerp(InTargetPose.BoneRotations[FrameIdx][BoneIdx], BoneRotationIntegrated, VelocityAlpha)
3351     Записывает в InOutPose.BoneScales[FrameIdx][BoneIdx] значение Math::VectorEerp(InTargetPose.BoneScales[FrameIdx][BoneIdx], BoneScaleIntegrated, VelocityAlpha)
3352     Записывает в InOutPose.BoneLinearVelocities[FrameIdx][BoneIdx] значение InTargetPose.BoneLinearVelocities[FrameIdx][BoneIdx]
3353     Записывает в InOutPose.BoneAngularVelocities[FrameIdx][BoneIdx] значение InTargetPose.BoneAngularVelocities[FrameIdx][BoneIdx]
3354     Записывает в InOutPose.BoneScalarVelocities[FrameIdx][BoneIdx] значение InTargetPose.BoneScalarVelocities[FrameIdx][BoneIdx]
```

<a id="sym-208375"></a>

## UE::AnimDatabase::PoseData::DampInplaceUsingVelocityIntegrationMix

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3359 · function

```
void UE::AnimDatabase::PoseData::DampInplaceUsingVelocityIntegrationMix(const FPoseLocalBoneDataView & InOutPose,const FPoseLocalBoneDataConstView & InTargetPose,const float DeltaTime,const float PoseSmoothingTime)
```

AST · строки 3359–3419

```
3365 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::DampInplaceUsingVelocityIntegrationMix)
3367 Вызывает check(InOutPose.GetFrameNum() == InTargetPose.GetFrameNum())
3368 Вызывает check(InOutPose.GetBoneNum() == InTargetPose.GetBoneNum())
3369 Вызывает check(InOutPose.GetFrameNum() == InTargetPose.GetFrameNum())
3370 Вызывает check(InOutPose.GetBoneNum() == InTargetPose.GetBoneNum())
3372 Объявляет — const int32 FrameNum = InOutPose.GetFrameNum();
3373 Объявляет — const int32 BoneNum = InOutPose.GetBoneNum();
3375 Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3376   Вызывает ispc::AnimDatabasePoseDampInplaceUsingVelocityIntegrationMix( (float*)InOutPose.BoneLocations.GetData(), (float*)InOutPose.BoneRotations.GetData(), (float*)InOutPose.BoneScales.GetData(), (float*)InOutPose.BoneLinearVelocities.GetData(), (float*)InOutPose.BoneAngularVelocities.GetData(), (float*)InOutPose.BoneScalarVelocities.GetData(), (const float*)InTargetPose.BoneLocations.GetData(), (const float*)InTargetPose.BoneRotations.GetData(), (const float*)InTargetPose.BoneScales.GetData(), (const float*)InTargetPose.BoneLinearVelocities.GetData(), (const float*)InTargetPose.BoneAngularVelocities.GetData(), (const float*)InTargetPose.BoneScalarVelocities.GetData(), DeltaTime, PoseSmoothingTime, FrameNum, BoneNum)
3393   Ветка препроцессора — #else
3395     Объявляет — const float Factor = 1.0f - FMath::InvExpApprox(DeltaTime / FMath::Max(PoseSmoothingTime, UE_SMALL_NUMBER));
3397     Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3399       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
3402         Объявляет — const FVector3f LinearVelocity = FMath::Lerp(InTargetPose.BoneLinearVelocities[FrameIdx][BoneIdx], InOutPose.BoneLinearVelocities[FrameIdx][BoneIdx], 0.5f);
3403         Объявляет — const FVector3f AngularVelocity = FMath::Lerp(InTargetPose.BoneAngularVelocities[FrameIdx][BoneIdx], InOutPose.BoneAngularVelocities[FrameIdx][BoneIdx], 0.5f);
3404         Объявляет — const FVector3f ScalarVelocity = FMath::Lerp(InTargetPose.BoneScalarVelocities[FrameIdx][BoneIdx], InOutPose.BoneScalarVelocities[FrameIdx][BoneIdx], 0.5f);
3406         Объявляет — const FVector3f BoneLocationIntegrated = DeltaTime * LinearVelocity + InOutPose.BoneLocations[FrameIdx][BoneIdx];
3407         Объявляет — const FQuat4f BoneRotationIntegrated = FQuat4f::MakeFromRotationVector(DeltaTime * AngularVelocity) * InOutPose.BoneRotations[FrameIdx][BoneIdx];
3408         Объявляет — const FVector3f BoneScaleIntegrated = Math::VectorExpSafe(DeltaTime * ScalarVelocity) * InOutPose.BoneScales[FrameIdx][BoneIdx];
3410         Записывает в InOutPose.BoneLocations[FrameIdx][BoneIdx] значение FMath::Lerp(BoneLocationIntegrated, InTargetPose.BoneLocations[FrameIdx][BoneIdx], Factor)
3411         Записывает в InOutPose.BoneRotations[FrameIdx][BoneIdx] значение FQuat4f::Slerp(BoneRotationIntegrated, InTargetPose.BoneRotations[FrameIdx][BoneIdx], Factor)
3412         Записывает в InOutPose.BoneScales[FrameIdx][BoneIdx] значение Math::VectorEerp(BoneScaleIntegrated, InTargetPose.BoneScales[FrameIdx][BoneIdx], Factor)
3413         Записывает в InOutPose.BoneLinearVelocities[FrameIdx][BoneIdx] значение InTargetPose.BoneLinearVelocities[FrameIdx][BoneIdx]
3414         Записывает в InOutPose.BoneAngularVelocities[FrameIdx][BoneIdx] значение InTargetPose.BoneAngularVelocities[FrameIdx][BoneIdx]
3415         Записывает в InOutPose.BoneScalarVelocities[FrameIdx][BoneIdx] значение InTargetPose.BoneScalarVelocities[FrameIdx][BoneIdx]
```

<a id="sym-208376"></a>

## UE::AnimDatabase::PoseData::DampInplaceUsingAdaptiveVelocityIntegrationMix

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3421 · function

```
void UE::AnimDatabase::PoseData::DampInplaceUsingAdaptiveVelocityIntegrationMix(const FPoseLocalBoneDataView & InOutPose,const FPoseLocalBoneDataConstView & InTargetPose,const float DeltaTime,const float MinPoseSmoothingTime,const float MaxPoseSmoothingTime,const float LinearVelocitySmoothingThreshold,const float AngularVelocitySmoothingThreshold,const float ScalarVelocitySmoothingThreshold)
```

AST · строки 3421–3499

```
3431 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::DampInplaceUsingAdaptiveVelocityIntegrationMix)
3433 Вызывает check(InOutPose.GetFrameNum() == InTargetPose.GetFrameNum())
3434 Вызывает check(InOutPose.GetBoneNum() == InTargetPose.GetBoneNum())
3435 Вызывает check(InOutPose.GetFrameNum() == InTargetPose.GetFrameNum())
3436 Вызывает check(InOutPose.GetBoneNum() == InTargetPose.GetBoneNum())
3438 Объявляет — const int32 FrameNum = InOutPose.GetFrameNum();
3439 Объявляет — const int32 BoneNum = InOutPose.GetBoneNum();
3441 Ветка препроцессора — #if UE_ANIMDATABASE_ISPC
3442   Вызывает ispc::AnimDatabasePoseDampInplaceUsingAdaptiveVelocityIntegrationMix( (float*)InOutPose.BoneLocations.GetData(), (float*)InOutPose.BoneRotations.GetData(), (float*)InOutPose.BoneScales.GetData(), (float*)InOutPose.BoneLinearVelocities.GetData(), (float*)InOutPose.BoneAngularVelocities.GetData(), (float*)InOutPose.BoneScalarVelocities.GetData(), (const float*)InTargetPose.BoneLocations.GetData(), (const float*)InTargetPose.BoneRotations.GetData(), (const float*)InTargetPose.BoneScales.GetData(), (const float*)InTargetPose.BoneLinearVelocities.GetData(), (const float*)InTargetPose.BoneAngularVelocities.GetData(), (const float*)InTargetPose.BoneScalarVelocities.GetData(), DeltaTime, MinPoseSmoothingTime, MaxPoseSmoothingTime, LinearVelocitySmoothingThreshold, AngularVelocitySmoothingThreshold, ScalarVelocitySmoothingThreshold, FrameNum, BoneNum)
3463   Ветка препроцессора — #else
3465     Объявляет — const float ClampedMinPoseSmoothingTime = FMath::Max(MinPoseSmoothingTime, UE_SMALL_NUMBER);
3466     Объявляет — const float ClampedMaxPoseSmoothingTime = FMath::Max(MaxPoseSmoothingTime, UE_SMALL_NUMBER);
3468     Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3470       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
3473         Объявляет — const FVector3f LinearVelocity = FMath::Lerp(InTargetPose.BoneLinearVelocities[FrameIdx][BoneIdx], InOutPose.BoneLinearVelocities[FrameIdx][BoneIdx], 0.5f);
3474         Объявляет — const FVector3f AngularVelocity = FMath::Lerp(InTargetPose.BoneAngularVelocities[FrameIdx][BoneIdx], InOutPose.BoneAngularVelocities[FrameIdx][BoneIdx], 0.5f);
3475         Объявляет — const FVector3f ScalarVelocity = FMath::Lerp(InTargetPose.BoneScalarVelocities[FrameIdx][BoneIdx], InOutPose.BoneScalarVelocities[FrameIdx][BoneIdx], 0.5f);
3477         Объявляет — const FVector3f BoneLocationIntegrated = DeltaTime * LinearVelocity + InOutPose.BoneLocations[FrameIdx][BoneIdx];
3478         Объявляет — const FQuat4f BoneRotationIntegrated = FQuat4f::MakeFromRotationVector(DeltaTime * AngularVelocity) * InOutPose.BoneRotations[FrameIdx][BoneIdx];
3479         Объявляет — const FVector3f BoneScaleIntegrated = Math::VectorExpSafe(DeltaTime * ScalarVelocity) * InOutPose.BoneScales[FrameIdx][BoneIdx];
3481         Объявляет — const float LinearVelocitySmoothingTime = (ClampedMaxPoseSmoothingTime * LinearVelocitySmoothingThreshold) / FMath::Max(LinearVelocity.Length(), UE_SMALL_NUMBER);
3482         Объявляет — const float AngularVelocitySmoothingTime = (ClampedMaxPoseSmoothingTime * AngularVelocitySmoothingThreshold) / FMath::Max(AngularVelocity.Length(), UE_SMALL_NUMBER);
3483         Объявляет — const float ScalarVelocitySmoothingTime = (ClampedMaxPoseSmoothingTime * ScalarVelocitySmoothingThreshold) / FMath::Max(ScalarVelocity.Length(), UE_SMALL_NUMBER);
3485         Объявляет — const float LinearVelocityFactor = 1.0f - FMath::InvExpApprox(DeltaTime / FMath::Clamp(LinearVelocitySmoothingTime, ClampedMinPoseSmoothingTime, ClampedMaxPoseSmoothingTime));
3486         Объявляет — const float AngularVelocityFactor = 1.0f - FMath::InvExpApprox(DeltaTime / FMath::Clamp(AngularVelocitySmoothingTime, ClampedMinPoseSmoothingTime, ClampedMaxPoseSmoothingTime));
3487         Объявляет — const float ScalarVelocityFactor = 1.0f - FMath::InvExpApprox(DeltaTime / FMath::Clamp(ScalarVelocitySmoothingTime, ClampedMinPoseSmoothingTime, ClampedMaxPoseSmoothingTime));
3489         Записывает в InOutPose.BoneLocations[FrameIdx][BoneIdx] значение FMath::Lerp(BoneLocationIntegrated, InTargetPose.BoneLocations[FrameIdx][BoneIdx], LinearVelocityFactor)
3490         Записывает в InOutPose.BoneRotations[FrameIdx][BoneIdx] значение FQuat4f::Slerp(BoneRotationIntegrated, InTargetPose.BoneRotations[FrameIdx][BoneIdx], AngularVelocityFactor)
3491         Записывает в InOutPose.BoneScales[FrameIdx][BoneIdx] значение Math::VectorEerp(BoneScaleIntegrated, InTargetPose.BoneScales[FrameIdx][BoneIdx], ScalarVelocityFactor)
3492         Записывает в InOutPose.BoneLinearVelocities[FrameIdx][BoneIdx] значение InTargetPose.BoneLinearVelocities[FrameIdx][BoneIdx]
3493         Записывает в InOutPose.BoneAngularVelocities[FrameIdx][BoneIdx] значение InTargetPose.BoneAngularVelocities[FrameIdx][BoneIdx]
3494         Записывает в InOutPose.BoneScalarVelocities[FrameIdx][BoneIdx] значение InTargetPose.BoneScalarVelocities[FrameIdx][BoneIdx]
```

<a id="sym-208377"></a>

## UE::AnimDatabase::PoseData::DampFramesInplaceUsingAdaptiveVelocityIntegrationMix

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3501 · function

```
void UE::AnimDatabase::PoseData::DampFramesInplaceUsingAdaptiveVelocityIntegrationMix(const FPoseLocalBoneDataView & InOutPoses,const float DeltaTime,const float MinPoseSmoothingTime,const float MaxPoseSmoothingTime,const float LinearVelocitySmoothingThreshold,const float AngularVelocitySmoothingThreshold,const float ScalarVelocitySmoothingThreshold)
```

AST · строки 3501–3544

```
3510 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::DampFramesInplaceUsingAdaptiveVelocityIntegrationMix)
3512 Объявляет — const float ClampedMinPoseSmoothingTime = FMath::Max(MinPoseSmoothingTime, UE_SMALL_NUMBER);
3513 Объявляет — const float ClampedMaxPoseSmoothingTime = FMath::Max(MaxPoseSmoothingTime, UE_SMALL_NUMBER);
3515 Объявляет — const int32 FrameNum = InOutPoses.GetFrameNum();
3516 Объявляет — const int32 BoneNum = InOutPoses.GetBoneNum();
3518 Цикл — for (int32 FrameIdx = 1; FrameIdx < FrameNum; FrameIdx++)
3520   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
3523     Объявляет — const FVector3f LinearVelocity = FMath::Lerp(InOutPoses.BoneLinearVelocities[FrameIdx - 1][BoneIdx], InOutPoses.BoneLinearVelocities[FrameIdx][BoneIdx], 0.5f);
3524     Объявляет — const FVector3f AngularVelocity = FMath::Lerp(InOutPoses.BoneAngularVelocities[FrameIdx - 1][BoneIdx], InOutPoses.BoneAngularVelocities[FrameIdx][BoneIdx], 0.5f);
3525     Объявляет — const FVector3f ScalarVelocity = FMath::Lerp(InOutPoses.BoneScalarVelocities[FrameIdx - 1][BoneIdx], InOutPoses.BoneScalarVelocities[FrameIdx][BoneIdx], 0.5f);
3527     Объявляет — const FVector3f BoneLocationIntegrated = DeltaTime * LinearVelocity + InOutPoses.BoneLocations[FrameIdx - 1][BoneIdx];
3528     Объявляет — const FQuat4f BoneRotationIntegrated = FQuat4f::MakeFromRotationVector(DeltaTime * AngularVelocity) * InOutPoses.BoneRotations[FrameIdx - 1][BoneIdx];
3529     Объявляет — const FVector3f BoneScaleIntegrated = Math::VectorExpSafe(DeltaTime * ScalarVelocity) * InOutPoses.BoneScales[FrameIdx - 1][BoneIdx];
3531     Объявляет — const float LinearVelocitySmoothingTime = (ClampedMaxPoseSmoothingTime * LinearVelocitySmoothingThreshold) / FMath::Max(LinearVelocity.Length(), UE_SMALL_NUMBER);
3532     Объявляет — const float AngularVelocitySmoothingTime = (ClampedMaxPoseSmoothingTime * AngularVelocitySmoothingThreshold) / FMath::Max(AngularVelocity.Length(), UE_SMALL_NUMBER);
3533     Объявляет — const float ScalarVelocitySmoothingTime = (ClampedMaxPoseSmoothingTime * ScalarVelocitySmoothingThreshold) / FMath::Max(ScalarVelocity.Length(), UE_SMALL_NUMBER);
3535     Объявляет — const float LinearVelocityFactor = 1.0f - FMath::InvExpApprox(DeltaTime / FMath::Clamp(LinearVelocitySmoothingTime, ClampedMinPoseSmoothingTime, ClampedMaxPoseSmoothingTime));
3536     Объявляет — const float AngularVelocityFactor = 1.0f - FMath::InvExpApprox(DeltaTime / FMath::Clamp(AngularVelocitySmoothingTime, ClampedMinPoseSmoothingTime, ClampedMaxPoseSmoothingTime));
3537     Объявляет — const float ScalarVelocityFactor = 1.0f - FMath::InvExpApprox(DeltaTime / FMath::Clamp(ScalarVelocitySmoothingTime, ClampedMinPoseSmoothingTime, ClampedMaxPoseSmoothingTime));
3539     Записывает в InOutPoses.BoneLocations[FrameIdx][BoneIdx] значение FMath::Lerp(BoneLocationIntegrated, InOutPoses.BoneLocations[FrameIdx][BoneIdx], LinearVelocityFactor)
3540     Записывает в InOutPoses.BoneRotations[FrameIdx][BoneIdx] значение FQuat4f::Slerp(BoneRotationIntegrated, InOutPoses.BoneRotations[FrameIdx][BoneIdx], AngularVelocityFactor)
3541     Записывает в InOutPoses.BoneScales[FrameIdx][BoneIdx] значение Math::VectorEerp(BoneScaleIntegrated, InOutPoses.BoneScales[FrameIdx][BoneIdx], ScalarVelocityFactor)
```

<a id="sym-208378"></a>

## UE::AnimDatabase::PoseData::DampAttributesInPlace

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3546 · function

```
void UE::AnimDatabase::PoseData::DampAttributesInPlace(const FPoseAttributeDataView & InOutAttributes,const FPoseAttributeDataConstView & InTargetAttributes,const float DeltaTime,const float SmoothingTime)
```

AST · строки 3546–3639

```
3552 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimDatabase::PoseData::DampAttributesInPlace)
3554 Вызывает check(InOutAttributes.GetFrameNum() == InTargetAttributes.GetFrameNum())
3555 Вызывает check(Learning::Array::Equal(InOutAttributes.GetAttributeTypes(), InTargetAttributes.GetAttributeTypes()))
3557 Объявляет — const int32 FrameNum = InOutAttributes.GetFrameNum();
3558 Объявляет — const int32 AttributeNum = InOutAttributes.GetAttributeNum();
3560 Объявляет — const float Factor = 1.0f - FMath::InvExpApprox(DeltaTime / FMath::Max(SmoothingTime, UE_SMALL_NUMBER));
3562 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3564   Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
3566     Объявляет — const EAnimDatabaseAttributeType AttributeType = InOutAttributes.GetAttributeType(AttributeIdx);
3567     Объявляет — const bool bCurrentActive = InOutAttributes.GetAttributeActive(FrameIdx, AttributeIdx);
3568     Объявляет — const bool bTargetActive = InTargetAttributes.GetAttributeActive(FrameIdx, AttributeIdx);
3570     Вызывает InOutAttributes.SetAttributeActive(FrameIdx, AttributeIdx, bTargetActive)
3572     Если (bTargetActive && bCurrentActive)
3574       Выбор ветви — switch (AttributeType)
3576         Ветка EAnimDatabaseAttributeType::Null
3576           Выходит из ближайшего цикла или switch — break;
3577         Ветка EAnimDatabaseAttributeType::Bool
3577           Вызывает InOutAttributes.SetBool(FrameIdx, AttributeIdx, InTargetAttributes.GetBool(FrameIdx, AttributeIdx))
3577           Выходит из ближайшего цикла или switch — break;
3578         Ветка EAnimDatabaseAttributeType::Float
3578           Вызывает InOutAttributes.SetFloat(FrameIdx, AttributeIdx, FMath::Lerp(InOutAttributes.GetFloat(FrameIdx, AttributeIdx), InTargetAttributes.GetFloat(FrameIdx, AttributeIdx), Factor))
3578           Выходит из ближайшего цикла или switch — break;
3579         Ветка EAnimDatabaseAttributeType::Angle
3579           Вызывает InOutAttributes.SetAngle(FrameIdx, AttributeIdx, InOutAttributes.GetAngle(FrameIdx, AttributeIdx) + Factor * FMath::FindDeltaAngleRadians(InOutAttributes.GetAngle(FrameIdx, AttributeIdx), InTargetAttributes.GetAngle(FrameIdx, AttributeIdx)))
3579           Выходит из ближайшего цикла или switch — break;
3580         Ветка EAnimDatabaseAttributeType::Location
3580           Вызывает InOutAttributes.SetLocation(FrameIdx, AttributeIdx, FMath::Lerp(InOutAttributes.GetLocation(FrameIdx, AttributeIdx), InTargetAttributes.GetLocation(FrameIdx, AttributeIdx), Factor))
3580           Выходит из ближайшего цикла или switch — break;
3581         Ветка EAnimDatabaseAttributeType::Rotation
3581           Вызывает InOutAttributes.SetRotation(FrameIdx, AttributeIdx, FQuat4f::Slerp(InOutAttributes.GetRotation(FrameIdx, AttributeIdx), InTargetAttributes.GetRotation(FrameIdx, AttributeIdx), Factor))
3581           Выходит из ближайшего цикла или switch — break;
3582         Ветка EAnimDatabaseAttributeType::Scale
3582           Вызывает InOutAttributes.SetScale(FrameIdx, AttributeIdx, Math::VectorEerp(InOutAttributes.GetScale(FrameIdx, AttributeIdx), InTargetAttributes.GetScale(FrameIdx, AttributeIdx), Factor))
3582           Выходит из ближайшего цикла или switch — break;
3583         Ветка EAnimDatabaseAttributeType::LinearVelocity
3583           Вызывает InOutAttributes.SetLinearVelocity(FrameIdx, AttributeIdx, FMath::Lerp(InOutAttributes.GetLinearVelocity(FrameIdx, AttributeIdx), InTargetAttributes.GetLinearVelocity(FrameIdx, AttributeIdx), Factor))
3583           Выходит из ближайшего цикла или switch — break;
3584         Ветка EAnimDatabaseAttributeType::AngularVelocity
3584           Вызывает InOutAttributes.SetAngularVelocity(FrameIdx, AttributeIdx, FMath::Lerp(InOutAttributes.GetAngularVelocity(FrameIdx, AttributeIdx), InTargetAttributes.GetAngularVelocity(FrameIdx, AttributeIdx), Factor))
3584           Выходит из ближайшего цикла или switch — break;
3585         Ветка EAnimDatabaseAttributeType::ScalarVelocity
3585           Вызывает InOutAttributes.SetScalarVelocity(FrameIdx, AttributeIdx, FMath::Lerp(InOutAttributes.GetScalarVelocity(FrameIdx, AttributeIdx), InTargetAttributes.GetScalarVelocity(FrameIdx, AttributeIdx), Factor))
3585           Выходит из ближайшего цикла или switch — break;
3586         Ветка EAnimDatabaseAttributeType::Direction
3586           Вызывает InOutAttributes.SetDirection(FrameIdx, AttributeIdx, FMath::Lerp(InOutAttributes.GetDirection(FrameIdx, AttributeIdx), InTargetAttributes.GetDirection(FrameIdx, AttributeIdx), Factor).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector))
3586           Выходит из ближайшего цикла или switch — break;
3587         Ветка EAnimDatabaseAttributeType::Transform
3589           Объявляет — const FTransform3f TargetTransform = InTargetAttributes.GetTransform(FrameIdx, AttributeIdx);
3590           Объявляет — const FTransform3f CurrentTransform = InOutAttributes.GetTransform(FrameIdx, AttributeIdx);
3591           Объявляет — FTransform3f OutTransform = FTransform3f::Identity;
3592           Вызывает OutTransform.SetLocation(FMath::Lerp(CurrentTransform.GetLocation(), TargetTransform.GetLocation(), Factor))
3593           Вызывает OutTransform.SetRotation(FQuat4f::Slerp(CurrentTransform.GetRotation(), TargetTransform.GetRotation(), Factor))
3594           Вызывает OutTransform.SetScale3D(Math::VectorEerp(CurrentTransform.GetScale3D(), TargetTransform.GetScale3D(), Factor))
3595           Вызывает InOutAttributes.SetTransform(FrameIdx, AttributeIdx, OutTransform)
3596           Выходит из ближайшего цикла или switch — break;
3599         Ветка EAnimDatabaseAttributeType::Event
3601           Объявляет — bool bTargetEventKnown = false, bCurrentEventKnown = false;
3602           Объявляет — float TargetTimeUntilEvent = UE_MAX_FLT, CurrentTimeUntilEvent = UE_MAX_FLT;
3603           Вызывает InTargetAttributes.GetEvent(bTargetEventKnown, TargetTimeUntilEvent, FrameIdx, AttributeIdx)
3604           Вызывает InOutAttributes.GetEvent(bCurrentEventKnown, CurrentTimeUntilEvent, FrameIdx, AttributeIdx)
3606           Если (bTargetEventKnown)
3608             Если (bCurrentEventKnown)
3610               Вызывает InOutAttributes.SetEvent(FrameIdx, AttributeIdx, true, FMath::Lerp(CurrentTimeUntilEvent, TargetTimeUntilEvent, Factor))
3612             Иначе
3614               Вызывает InOutAttributes.SetEvent(FrameIdx, AttributeIdx, true, TargetTimeUntilEvent)
3617           Иначе
3619             Вызывает InOutAttributes.SetEvent(FrameIdx, AttributeIdx, false, UE_MAX_FLT)
3621           Выходит из ближайшего цикла или switch — break;
3623         Ветка default
3624           Вызывает checkNoEntry()
3627     Иначе
3629       Вызывает UE::Learning::Array::Copy( InOutAttributes.AttributeData[FrameIdx].Slice( InOutAttributes.GetAttributeOffset(AttributeIdx), InOutAttributes.GetAttributeSize(AttributeIdx)), InTargetAttributes.AttributeData[FrameIdx].Slice( InTargetAttributes.GetAttributeOffset(AttributeIdx), InTargetAttributes.GetAttributeSize(AttributeIdx)))
```

<a id="sym-208379"></a>

## UE::AnimDatabase::PoseData::ContactPinning::FContactStateConstView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3643 · function

```
FContactStateConstView UE::AnimDatabase::PoseData::ContactPinning::FContactStateConstView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 3643–3655

```
3645 Возвращает { Locked.Slice(FrameStart, FrameNum), TimeSinceTransition.Slice(FrameStart, FrameNum), Position.Slice(FrameStart, FrameNum), Velocity.Slice(FrameStart, FrameNum), Point.Slice(FrameStart, FrameNum), OffsetPosition.Slice(FrameStart, FrameNum), OffsetVelocity.Slice(FrameStart, FrameNum) }
```

<a id="sym-208380"></a>

## UE::AnimDatabase::PoseData::ContactPinning::FContactStateView::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3657 · function

```
FContactStateView UE::AnimDatabase::PoseData::ContactPinning::FContactStateView::Slice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 3657–3669

```
3659 Возвращает { Locked.Slice(FrameStart, FrameNum), TimeSinceTransition.Slice(FrameStart, FrameNum), Position.Slice(FrameStart, FrameNum), Velocity.Slice(FrameStart, FrameNum), Point.Slice(FrameStart, FrameNum), OffsetPosition.Slice(FrameStart, FrameNum), OffsetVelocity.Slice(FrameStart, FrameNum) }
```

<a id="sym-208381"></a>

## UE::AnimDatabase::PoseData::ContactPinning::FContactState::Resize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3671 · function

```
void UE::AnimDatabase::PoseData::ContactPinning::FContactState::Resize(const int32 FrameNum,const int32 BoneNum)
```

AST · строки 3671–3680

```
3673 Вызывает Locked.SetNumUninitialized({ FrameNum, BoneNum })
3674 Вызывает TimeSinceTransition.SetNumUninitialized({ FrameNum, BoneNum })
3675 Вызывает Position.SetNumUninitialized({ FrameNum, BoneNum })
3676 Вызывает Velocity.SetNumUninitialized({ FrameNum, BoneNum })
3677 Вызывает Point.SetNumUninitialized({ FrameNum, BoneNum })
3678 Вызывает OffsetPosition.SetNumUninitialized({ FrameNum, BoneNum })
3679 Вызывает OffsetVelocity.SetNumUninitialized({ FrameNum, BoneNum })
```

<a id="sym-208382"></a>

## UE::AnimDatabase::PoseData::ContactPinning::FContactState::IsEmpty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3682 · function

```
bool UE::AnimDatabase::PoseData::ContactPinning::FContactState::IsEmpty() const
```

Возвращает результат Locked.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3682–3682

```
3682 Возвращает Locked.IsEmpty()
```

<a id="sym-208383"></a>

## UE::AnimDatabase::PoseData::ContactPinning::FContactState::Empty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3684 · function

```
void UE::AnimDatabase::PoseData::ContactPinning::FContactState::Empty()
```

AST · строки 3684–3693

```
3686 Вызывает Locked.Empty()
3687 Вызывает TimeSinceTransition.Empty()
3688 Вызывает Position.Empty()
3689 Вызывает Velocity.Empty()
3690 Вызывает Point.Empty()
3691 Вызывает OffsetPosition.Empty()
3692 Вызывает OffsetVelocity.Empty()
```

<a id="sym-208384"></a>

## UE::AnimDatabase::PoseData::ContactPinning::FContactState::View

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3695 · function

```
FContactStateView UE::AnimDatabase::PoseData::ContactPinning::FContactState::View()
```

AST · строки 3695–3707

```
3697 Возвращает { Locked, TimeSinceTransition, Position, Velocity, Point, OffsetPosition, OffsetVelocity }
```

<a id="sym-208385"></a>

## UE::AnimDatabase::PoseData::ContactPinning::FContactState::ConstView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3709 · function

```
FContactStateConstView UE::AnimDatabase::PoseData::ContactPinning::FContactState::ConstView() const
```

AST · строки 3709–3721

```
3711 Возвращает { Locked, TimeSinceTransition, Position, Velocity, Point, OffsetPosition, OffsetVelocity }
```

<a id="sym-208386"></a>

## UE::AnimDatabase::PoseData::ContactPinning::FContactState::Slice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3723 · function

```
FContactStateView UE::AnimDatabase::PoseData::ContactPinning::FContactState::Slice(const int32 FrameStart,const int32 FrameNum)
```

AST · строки 3723–3735

```
3725 Возвращает { Locked.Slice(FrameStart, FrameNum), TimeSinceTransition.Slice(FrameStart, FrameNum), Position.Slice(FrameStart, FrameNum), Velocity.Slice(FrameStart, FrameNum), Point.Slice(FrameStart, FrameNum), OffsetPosition.Slice(FrameStart, FrameNum), OffsetVelocity.Slice(FrameStart, FrameNum) }
```

<a id="sym-208387"></a>

## UE::AnimDatabase::PoseData::ContactPinning::FContactState::ConstSlice

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3737 · function

```
FContactStateConstView UE::AnimDatabase::PoseData::ContactPinning::FContactState::ConstSlice(const int32 FrameStart,const int32 FrameNum) const
```

AST · строки 3737–3749

```
3739 Возвращает { Locked.Slice(FrameStart, FrameNum), TimeSinceTransition.Slice(FrameStart, FrameNum), Position.Slice(FrameStart, FrameNum), Velocity.Slice(FrameStart, FrameNum), Point.Slice(FrameStart, FrameNum), OffsetPosition.Slice(FrameStart, FrameNum), OffsetVelocity.Slice(FrameStart, FrameNum) }
```

<a id="sym-208388"></a>

## UE::AnimDatabase::PoseData::ContactPinning::ContactLookAtIK

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3751 · function

```
void UE::AnimDatabase::PoseData::ContactPinning::ContactLookAtIK(FQuat4f & InOutBoneRotation,const FQuat4f GlobalParentRotation,const FQuat4f GlobalRotation,const FVector GlobalPosition,const FVector ChildPosition,const FVector TargetPosition,const float Eps)
```

AST · строки 3751–3767

```
3760 Объявляет — const FVector3f CurrDir = ((FVector3f)(ChildPosition - GlobalPosition)).GetSafeNormal(Eps, FVector3f::ForwardVector);
3761 Объявляет — const FVector3f TargDir = ((FVector3f)(TargetPosition - GlobalPosition)).GetSafeNormal(Eps, FVector3f::ForwardVector);
3763 Если (FMath::Abs(1.0f - CurrDir.Dot(TargDir)) > Eps)
3765   Записывает в InOutBoneRotation значение GlobalParentRotation.Inverse() * (FQuat4f::FindBetweenNormals(CurrDir, TargDir) * GlobalRotation)
```

<a id="sym-208389"></a>

## UE::AnimDatabase::PoseData::ContactPinning::ContactTwoBoneIK

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3769 · function

```
void UE::AnimDatabase::PoseData::ContactPinning::ContactTwoBoneIK(FQuat4f & BoneRootLocalRotation,FQuat4f & BoneMidLocalRotation,const FVector BoneRoot,const FVector BoneMid,const FVector BoneEnd,const FVector Target,const FVector3f RotationAxis,const FQuat4f BoneRootGlobalRotation,const FQuat4f BoneMidGlobalRotation,const FQuat4f BoneParentGlobalRotation,const float MaxLengthBuffer)
```

AST · строки 3769–3818

```
3782 Объявляет — const float MaxExtension = FVector::Distance(BoneRoot, BoneMid) + FVector::Distance(BoneMid, BoneEnd) - MaxLengthBuffer;
3784 Объявляет — const float TargetDistance = FVector::Distance(Target, BoneRoot);
3785 Объявляет — FVector TargetClamp = Target;
3787 Если (TargetDistance > MaxExtension)
3789   Объявляет — const float Saturation = (1.0f - FMath::InvExpApprox((TargetDistance - MaxExtension) / FMath::Max(MaxLengthBuffer, UE_SMALL_NUMBER)));
3790   Записывает в TargetClamp значение BoneRoot + (MaxExtension + MaxLengthBuffer * Saturation) * (Target - BoneRoot).GetUnsafeNormal()
3793 Объявляет — const FVector3f AxisDwn = ((FVector3f)(BoneEnd - BoneRoot)).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector);
3794 Объявляет — const FVector3f AxisFwd = RotationAxis.Cross(AxisDwn).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::UpVector);
3795 Объявляет — const FVector3f AxisRot = AxisFwd.Cross(AxisDwn).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::UpVector);
3797 Объявляет — const FVector A = BoneRoot;
3798 Объявляет — const FVector B = BoneMid;
3799 Объявляет — const FVector C = BoneEnd;
3800 Объявляет — const FVector T = TargetClamp;
3802 Объявляет — const float LAB = FVector::Distance(B, A);
3803 Объявляет — const float LCB = FVector::Distance(B, C);
3804 Объявляет — const float LAT = FVector::Distance(T, A);
3806 Объявляет — const float ACAB0 = FMath::Acos(((FVector3f)(C - A)).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector).Dot(((FVector3f)(B - A)).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector)));
3807 Объявляет — const float BABC0 = FMath::Acos(((FVector3f)(A - B)).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector).Dot(((FVector3f)(C - B)).GetSafeNormal(UE_SMALL_NUMBER, FVector3f::ForwardVector)));
3809 Объявляет — const float ACAB1 = FMath::Acos((LAB * LAB + LAT * LAT - LCB * LCB) / FMath::Max(2.0f * LAB * LAT, UE_SMALL_NUMBER));
3810 Объявляет — const float BABC1 = FMath::Acos((LAB * LAB + LCB * LCB - LAT * LAT) / FMath::Max(2.0f * LAB * LCB, UE_SMALL_NUMBER));
3812 Объявляет — const FQuat4f R0 = FQuat4f::MakeFromRotationVector((ACAB1 - ACAB0) * AxisRot);
3813 Объявляет — const FQuat4f R1 = FQuat4f::MakeFromRotationVector((BABC1 - BABC0) * AxisRot);
3814 Объявляет — const FQuat4f R2 = FQuat4f::FindBetween((FVector3f)(BoneEnd - BoneRoot), (FVector3f)(TargetClamp - BoneRoot));
3816 Записывает в BoneRootLocalRotation значение BoneParentGlobalRotation.Inverse() * (R2 * (R0 * BoneRootGlobalRotation))
3817 Записывает в BoneMidLocalRotation значение BoneRootGlobalRotation.Inverse() * (R1 * BoneMidGlobalRotation)
```

<a id="sym-208390"></a>

## UE::AnimDatabase::PoseData::ContactPinning::ResetContactPinning

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3820 · function

```
void UE::AnimDatabase::PoseData::ContactPinning::ResetContactPinning(const FContactStateView & OutContactState,const FPoseGlobalBoneDataConstView & InPoseGlobalBoneData,const TArrayView<const int32> ToeBoneIndices)
```

AST · строки 3820–3844

```
3825 Вызывает check(OutContactState.GetFrameNum() == InPoseGlobalBoneData.GetFrameNum())
3826 Вызывает check(OutContactState.GetBoneNum() == ToeBoneIndices.Num())
3828 Объявляет — const int32 FrameNum = OutContactState.GetFrameNum();
3829 Объявляет — const int32 BoneNum = OutContactState.GetBoneNum();
3831 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3833   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
3835     Записывает в OutContactState.Locked[FrameIdx][BoneIdx] значение false
3836     Записывает в OutContactState.TimeSinceTransition[FrameIdx][BoneIdx] значение 0.0f
3837     Записывает в OutContactState.Position[FrameIdx][BoneIdx] значение InPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]]
3838     Записывает в OutContactState.Velocity[FrameIdx][BoneIdx] значение InPoseGlobalBoneData.BoneLinearVelocities[FrameIdx][ToeBoneIndices[BoneIdx]]
3839     Записывает в OutContactState.Point[FrameIdx][BoneIdx] значение InPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]]
3840     Записывает в OutContactState.OffsetPosition[FrameIdx][BoneIdx] значение FVector3f::ZeroVector
3841     Записывает в OutContactState.OffsetVelocity[FrameIdx][BoneIdx] значение FVector3f::ZeroVector
```

<a id="sym-208391"></a>

## UE::AnimDatabase::PoseData::ContactPinning::UpdateContactPinning

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 3846 · function

```
void UE::AnimDatabase::PoseData::ContactPinning::UpdateContactPinning(const FContactStateView & InOutContactState,const FPoseGlobalBoneDataView & InOutPoseGlobalBoneData,const FPoseLocalBoneDataView & InOutPoseLocalBoneData,const FPoseRootDataConstView & InPoseRootData,const FPoseAttributeDataConstView & InPoseAttributeData,const TArrayView<const int32> InBoneParents,const TArrayView<const int32> ContactStateAttributeIndices,const TArrayView<const int32> PelvisBoneIndices,const TArrayView<const int32> HipBoneIndices,const TArrayView<const int32> KneeBoneIndices,const TArrayView<const int32> AnkleBoneIndices,const TArrayView<const int32> ToeBoneIndices,const TArrayView<const FVector3f> KneeSideVectors,const TArrayView<const FVector3f> ToeForwardVectors,const float DeltaTime,const FContactPinningSettings & Settings)
```

AST · строки 3846–4031

```
3864 Вызывает check(InOutContactState.GetFrameNum() == InOutPoseGlobalBoneData.GetFrameNum())
3865 Вызывает check(InOutContactState.GetFrameNum() == InOutPoseLocalBoneData.GetFrameNum())
3866 Вызывает check(InOutContactState.GetFrameNum() == InPoseRootData.GetFrameNum())
3867 Вызывает check(InOutContactState.GetFrameNum() == InPoseAttributeData.GetFrameNum())
3868 Вызывает check(InOutContactState.GetBoneNum() == ContactStateAttributeIndices.Num())
3869 Вызывает check(InOutContactState.GetBoneNum() == PelvisBoneIndices.Num())
3870 Вызывает check(InOutContactState.GetBoneNum() == HipBoneIndices.Num())
3871 Вызывает check(InOutContactState.GetBoneNum() == KneeBoneIndices.Num())
3872 Вызывает check(InOutContactState.GetBoneNum() == AnkleBoneIndices.Num())
3873 Вызывает check(InOutContactState.GetBoneNum() == ToeBoneIndices.Num())
3874 Вызывает check(InOutContactState.GetBoneNum() == KneeSideVectors.Num())
3875 Вызывает check(InOutContactState.GetBoneNum() == ToeForwardVectors.Num())
3877 Объявляет — const int32 FrameNum = InOutContactState.GetFrameNum();
3878 Объявляет — const int32 BoneNum = InOutContactState.GetBoneNum();
3880 Объявляет — TArray<int32, TInlineAllocator<32>> RequiredBones;
3881 Объявляет — TArray<int32, TInlineAllocator<32>> Lhs;
3882 Объявляет — TArray<int32, TInlineAllocator<32>> Rhs;
3883 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
3885   Записывает в Lhs значение RequiredBones
3886   Вызывает Rhs.SetNumUninitialized(Math::BoneAscendantsInclusiveNum(ToeBoneIndices[BoneIdx], InBoneParents))
3887   Вызывает Math::BoneAscendantsInclusive(Rhs, ToeBoneIndices[BoneIdx], InBoneParents)
3888   Вызывает RequiredBones.SetNumUninitialized(Math::BoneUnionNum(Lhs, Rhs))
3889   Вызывает Math::BoneUnion(RequiredBones, Lhs, Rhs)
3892 Вызывает PoseData::ForwardKinematicsPartial( InOutPoseGlobalBoneData, InOutPoseLocalBoneData.ConstView(), InPoseRootData, InBoneParents, UE::Learning::FIndexSet(0, InBoneParents.Num()), RequiredBones)
3900 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3902   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
3904     Объявляет — const int32 AttributeIdx = ContactStateAttributeIndices[BoneIdx];
3906     Объявляет — const FVector ContactPosition = InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]];
3907     Объявляет — const FVector3f ContactVelocity = InOutPoseGlobalBoneData.BoneLinearVelocities[FrameIdx][ToeBoneIndices[BoneIdx]];
3908     Объявляет — const bool bContactState = (AttributeIdx >= 0 && AttributeIdx < InPoseAttributeData.GetAttributeNum()) && InPoseAttributeData.GetAttributeType(AttributeIdx) == EAnimDatabaseAttributeType::Float && InPoseAttributeData.GetAttributeActive(FrameIdx, AttributeIdx) && InPoseAttributeData.GetFloat(FrameIdx, AttributeIdx) > 0.5f;
3914     Вызывает UE::AnimDatabase::Math::LocationInertializeCubicUpdate( InOutContactState.Position[FrameIdx][BoneIdx], InOutContactState.Velocity[FrameIdx][BoneIdx], InOutContactState.TimeSinceTransition[FrameIdx][BoneIdx], InOutContactState.Locked[FrameIdx][BoneIdx] ? InOutContactState.Point[FrameIdx][BoneIdx] : ContactPosition, InOutContactState.Locked[FrameIdx][BoneIdx] ? FVector3f::ZeroVector : ContactVelocity, InOutContactState.OffsetPosition[FrameIdx][BoneIdx], InOutContactState.OffsetVelocity[FrameIdx][BoneIdx], DeltaTime, Settings.BlendTime)
3925     Объявляет — const float LockDistanceSquared = (InOutContactState.Position[FrameIdx][BoneIdx] - ContactPosition).SquaredLength();
3927     Если (!InOutContactState.Locked[FrameIdx][BoneIdx] && bContactState && LockDistanceSquared < FMath::Square(Settings.LockRadius))
3929       Записывает в InOutContactState.Locked[FrameIdx][BoneIdx] значение true
3930       Записывает в InOutContactState.Point[FrameIdx][BoneIdx] значение ContactPosition
3931       Записывает в InOutContactState.Point[FrameIdx][BoneIdx].Z значение Settings.ContactHeight
3933       Вызывает UE::AnimDatabase::Math::LocationInertializeCubicTransition( InOutContactState.OffsetPosition[FrameIdx][BoneIdx], InOutContactState.OffsetVelocity[FrameIdx][BoneIdx], InOutContactState.TimeSinceTransition[FrameIdx][BoneIdx], ContactPosition, ContactVelocity, InOutContactState.Point[FrameIdx][BoneIdx], FVector3f::ZeroVector, Settings.BlendTime)
3943     Иначе
3943       Если (InOutContactState.Locked[FrameIdx][BoneIdx] && (!bContactState || LockDistanceSquared > FMath::Square(Settings.UnlockRadius)))
3945         Записывает в InOutContactState.Locked[FrameIdx][BoneIdx] значение false
3947         Вызывает UE::AnimDatabase::Math::LocationInertializeCubicTransition( InOutContactState.OffsetPosition[FrameIdx][BoneIdx], InOutContactState.OffsetVelocity[FrameIdx][BoneIdx], InOutContactState.TimeSinceTransition[FrameIdx][BoneIdx], InOutContactState.Point[FrameIdx][BoneIdx], FVector3f::ZeroVector, ContactPosition, ContactVelocity, Settings.BlendTime)
3958     Объявляет — FVector ToePosition = InOutContactState.Position[FrameIdx][BoneIdx];
3959     Записывает в ToePosition.Z значение FMath::Max(ToePosition.Z, Settings.MinToeHeight)
3961     Объявляет — FVector AnklePosition = ToePosition + (InOutPoseGlobalBoneData.BoneLocations[FrameIdx][AnkleBoneIndices[BoneIdx]] - InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]]);
3962     Записывает в AnklePosition.Z значение FMath::Max(AnklePosition.Z, Settings.MinAnkleHeight)
3964     Вызывает ContactTwoBoneIK( InOutPoseLocalBoneData.BoneRotations[FrameIdx][HipBoneIndices[BoneIdx]], InOutPoseLocalBoneData.BoneRotations[FrameIdx][KneeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][HipBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][KneeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][AnkleBoneIndices[BoneIdx]], AnklePosition, InOutPoseGlobalBoneData.BoneRotations[FrameIdx][KneeBoneIndices[BoneIdx]].RotateVector(KneeSideVectors[BoneIdx]), InOutPoseGlobalBoneData.BoneRotations[FrameIdx][HipBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][KneeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][PelvisBoneIndices[BoneIdx]], Settings.HyperExtensionLimit)
3979 Вызывает PoseData::ForwardKinematicsPartial( InOutPoseGlobalBoneData, InOutPoseLocalBoneData.ConstView(), InPoseRootData, InBoneParents, UE::Learning::FIndexSet(0, InBoneParents.Num()), RequiredBones)
3987 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3989   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
3991     Объявляет — const FVector ToePosition = InOutContactState.Position[FrameIdx][BoneIdx];
3993     Вызывает ContactLookAtIK( InOutPoseLocalBoneData.BoneRotations[FrameIdx][AnkleBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][KneeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][AnkleBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][AnkleBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]], ToePosition)
4003 Вызывает PoseData::ForwardKinematicsPartial( InOutPoseGlobalBoneData, InOutPoseLocalBoneData.ConstView(), InPoseRootData, InBoneParents, UE::Learning::FIndexSet(0, InBoneParents.Num()), RequiredBones)
4011 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
4013   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
4015     Объявляет — const FVector ToeEndCurr = (FVector)InOutPoseGlobalBoneData.BoneRotations[FrameIdx][ToeBoneIndices[BoneIdx]].RotateVector(Settings.ToeLength * ToeForwardVectors[BoneIdx]) + InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]];
4019     Объявляет — FVector ToeEndTarg = ToeEndCurr;
4020     Записывает в ToeEndTarg.Z значение FMath::Max(ToeEndTarg.Z, Settings.MinToeHeight)
4022     Вызывает ContactLookAtIK( InOutPoseLocalBoneData.BoneRotations[FrameIdx][ToeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][AnkleBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][ToeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]], ToeEndCurr, ToeEndTarg)
```

<a id="sym-208392"></a>

## UE::AnimDatabase::PoseData::ContactPinning::RemoveFootGroundPenetration

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4033 · function

```
void UE::AnimDatabase::PoseData::ContactPinning::RemoveFootGroundPenetration(const FPoseGlobalBoneDataView & InOutPoseGlobalBoneData,const FPoseLocalBoneDataView & InOutPoseLocalBoneData,const FPoseRootDataConstView & InPoseRootData,const TArrayView<const int32> InBoneParents,const TArrayView<const int32> PelvisBoneIndices,const TArrayView<const int32> HipBoneIndices,const TArrayView<const int32> KneeBoneIndices,const TArrayView<const int32> AnkleBoneIndices,const TArrayView<const int32> ToeBoneIndices,const TArrayView<const FVector3f> KneeSideVectors,const TArrayView<const FVector3f> ToeForwardVectors,const FContactPinningSettings & Settings)
```

AST · строки 4033–4157

```
4047 Вызывает check(InOutPoseGlobalBoneData.GetFrameNum() == InOutPoseLocalBoneData.GetFrameNum())
4048 Вызывает check(InOutPoseGlobalBoneData.GetFrameNum() == InPoseRootData.GetFrameNum())
4049 Вызывает check(PelvisBoneIndices.Num() == HipBoneIndices.Num())
4050 Вызывает check(PelvisBoneIndices.Num() == KneeBoneIndices.Num())
4051 Вызывает check(PelvisBoneIndices.Num() == AnkleBoneIndices.Num())
4052 Вызывает check(PelvisBoneIndices.Num() == ToeBoneIndices.Num())
4053 Вызывает check(PelvisBoneIndices.Num() == KneeSideVectors.Num())
4054 Вызывает check(PelvisBoneIndices.Num() == ToeForwardVectors.Num())
4056 Объявляет — const int32 FrameNum = InOutPoseGlobalBoneData.GetFrameNum();
4057 Объявляет — const int32 BoneNum = PelvisBoneIndices.Num();
4059 Объявляет — TArray<int32, TInlineAllocator<32>> RequiredBones;
4060 Объявляет — TArray<int32, TInlineAllocator<32>> Lhs;
4061 Объявляет — TArray<int32, TInlineAllocator<32>> Rhs;
4062 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
4064   Записывает в Lhs значение RequiredBones
4065   Вызывает Rhs.SetNumUninitialized(Math::BoneAscendantsInclusiveNum(ToeBoneIndices[BoneIdx], InBoneParents))
4066   Вызывает Math::BoneAscendantsInclusive(Rhs, ToeBoneIndices[BoneIdx], InBoneParents)
4067   Вызывает RequiredBones.SetNumUninitialized(Math::BoneUnionNum(Lhs, Rhs))
4068   Вызывает Math::BoneUnion(RequiredBones, Lhs, Rhs)
4071 Вызывает PoseData::ForwardKinematicsPartial( InOutPoseGlobalBoneData, InOutPoseLocalBoneData.ConstView(), InPoseRootData, InBoneParents, UE::Learning::FIndexSet(0, InBoneParents.Num()), RequiredBones)
4079 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
4081   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
4083     Объявляет — FVector ToePosition = InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]];
4084     Записывает в ToePosition.Z значение FMath::Max(ToePosition.Z, Settings.MinToeHeight)
4086     Объявляет — FVector AnklePosition = ToePosition + (InOutPoseGlobalBoneData.BoneLocations[FrameIdx][AnkleBoneIndices[BoneIdx]] - InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]]);
4087     Записывает в AnklePosition.Z значение FMath::Max(AnklePosition.Z, Settings.MinAnkleHeight)
4089     Вызывает ContactTwoBoneIK( InOutPoseLocalBoneData.BoneRotations[FrameIdx][HipBoneIndices[BoneIdx]], InOutPoseLocalBoneData.BoneRotations[FrameIdx][KneeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][HipBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][KneeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][AnkleBoneIndices[BoneIdx]], AnklePosition, InOutPoseGlobalBoneData.BoneRotations[FrameIdx][KneeBoneIndices[BoneIdx]].RotateVector(KneeSideVectors[BoneIdx]), InOutPoseGlobalBoneData.BoneRotations[FrameIdx][HipBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][KneeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][PelvisBoneIndices[BoneIdx]], Settings.HyperExtensionLimit)
4104 Вызывает PoseData::ForwardKinematicsPartial( InOutPoseGlobalBoneData, InOutPoseLocalBoneData.ConstView(), InPoseRootData, InBoneParents, UE::Learning::FIndexSet(0, InBoneParents.Num()), RequiredBones)
4112 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
4114   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
4116     Объявляет — FVector ToePosition = InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]];
4117     Записывает в ToePosition.Z значение FMath::Max(ToePosition.Z, Settings.MinToeHeight)
4119     Вызывает ContactLookAtIK( InOutPoseLocalBoneData.BoneRotations[FrameIdx][AnkleBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][KneeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][AnkleBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][AnkleBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]], ToePosition)
4129 Вызывает PoseData::ForwardKinematicsPartial( InOutPoseGlobalBoneData, InOutPoseLocalBoneData.ConstView(), InPoseRootData, InBoneParents, UE::Learning::FIndexSet(0, InBoneParents.Num()), RequiredBones)
4137 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
4139   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
4141     Объявляет — const FVector ToeEndCurr = (FVector)InOutPoseGlobalBoneData.BoneRotations[FrameIdx][ToeBoneIndices[BoneIdx]].RotateVector(Settings.ToeLength * ToeForwardVectors[BoneIdx]) + InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]];
4145     Объявляет — FVector ToeEndTarg = ToeEndCurr;
4146     Записывает в ToeEndTarg.Z значение FMath::Max(ToeEndTarg.Z, Settings.MinToeHeight)
4148     Вызывает ContactLookAtIK( InOutPoseLocalBoneData.BoneRotations[FrameIdx][ToeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][AnkleBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneRotations[FrameIdx][ToeBoneIndices[BoneIdx]], InOutPoseGlobalBoneData.BoneLocations[FrameIdx][ToeBoneIndices[BoneIdx]], ToeEndCurr, ToeEndTarg)
```

<a id="sym-208393"></a>

## FAnimDatabasePoseState::IsValid

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4164 · function

```
bool FAnimDatabasePoseState::IsValid() const
```

AST · строки 4164–4167

```
4166 Возвращает CurrPoseData && PoseGlobalBoneData
```

<a id="sym-208394"></a>

## FAnimDatabasePoseState::Init

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4169 · function

```
void FAnimDatabasePoseState::Init(const UE::AnimDatabase::FPoseDataConstView & PoseData,const TLearningArrayView<1,const int32> InBoneParents)
```

AST · строки 4169–4178

```
4171 Записывает в CurrPoseData значение MakeShared<UE::AnimDatabase::FPoseData>()
4172 Записывает в PoseGlobalBoneData значение MakeShared<UE::AnimDatabase::FPoseGlobalBoneData>()
4173 Вызывает BoneParents.SetNumUninitialized({ InBoneParents.Num() })
4174 Вызывает UE::Learning::Array::Copy(BoneParents, InBoneParents)
4176 Вызывает CurrPoseData->Resize(PoseData.GetFrameNum(), PoseData.GetBoneNum(), PoseData.GetAttributeTypes(), PoseData.GetAttributeNames())
4177 Вызывает PoseGlobalBoneData->Resize(PoseData.GetFrameNum(), PoseData.GetBoneNum())
```

<a id="sym-208395"></a>

## UAnimDatabasePoseStateLibrary::MakePoseState

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4180 · function

```
FAnimDatabasePoseState UAnimDatabasePoseStateLibrary::MakePoseState()
```

AST · строки 4180–4186

```
4182 Объявляет — FAnimDatabasePoseState PoseState;
4183 Записывает в PoseState.CurrPoseData значение MakeShared<UE::AnimDatabase::FPoseData>()
4184 Записывает в PoseState.PoseGlobalBoneData значение MakeShared<UE::AnimDatabase::FPoseGlobalBoneData>()
4185 Возвращает PoseState
```

<a id="sym-208396"></a>

## UAnimDatabasePoseStateLibrary::PoseStateCopy

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4188 · function

```
void UAnimDatabasePoseStateLibrary::PoseStateCopy(FAnimDatabasePoseState & OutPoseState,const FAnimDatabasePoseState & InPoseState)
```

AST · строки 4188–4197

```
4190 Если (!OutPoseState.IsValid())
4192   Записывает в OutPoseState значение MakePoseState()
4195 Записывает в *OutPoseState.CurrPoseData значение *InPoseState.CurrPoseData
4196 Записывает в *OutPoseState.PoseGlobalBoneData значение *InPoseState.PoseGlobalBoneData
```

<a id="sym-208397"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRootTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4199 · function

```
FTransform UAnimDatabasePoseStateLibrary::PoseStateRootTransform(const FAnimDatabasePoseState & PoseState)
```

AST · строки 4199–4207

```
4201 Возвращает !PoseState.CurrPoseData || PoseState.CurrPoseData->IsEmpty() ? FTransform::Identity : FTransform( (FQuat)PoseState.CurrPoseData->RootData.RootRotations[PoseState.PoseIdx], (FVector)PoseState.CurrPoseData->RootData.RootLocations[PoseState.PoseIdx], (FVector)PoseState.CurrPoseData->RootData.RootScales[PoseState.PoseIdx])
```

<a id="sym-208398"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRootLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4209 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateRootLocation(const FAnimDatabasePoseState & PoseState)
```

AST · строки 4209–4215

```
4211 Если (!PoseState.CurrPoseData)
4211   Возвращает FVector::ZeroVector
4212 Если (PoseState.CurrPoseData->IsEmpty())
4212   Возвращает FVector::ZeroVector
4214 Возвращает (FVector)PoseState.CurrPoseData->RootData.RootLocations[PoseState.PoseIdx]
```

<a id="sym-208399"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRootRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4217 · function

```
FRotator UAnimDatabasePoseStateLibrary::PoseStateRootRotation(const FAnimDatabasePoseState & PoseState)
```

AST · строки 4217–4223

```
4219 Если (!PoseState.CurrPoseData)
4219   Возвращает FRotator::ZeroRotator
4220 Если (PoseState.CurrPoseData->IsEmpty())
4220   Возвращает FRotator::ZeroRotator
4222 Возвращает (FRotator)PoseState.CurrPoseData->RootData.RootRotations[PoseState.PoseIdx].Rotator()
```

<a id="sym-208400"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRootLocationAndRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4225 · function

```
void UAnimDatabasePoseStateLibrary::PoseStateRootLocationAndRotation(FVector & OutRootLocation,FRotator & OutRootRotation,const FAnimDatabasePoseState & PoseState)
```

AST · строки 4225–4229

```
4227 Записывает в OutRootLocation значение PoseStateRootLocation(PoseState)
4228 Записывает в OutRootRotation значение PoseStateRootRotation(PoseState)
```

<a id="sym-208401"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRootScale3D

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4231 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateRootScale3D(const FAnimDatabasePoseState & PoseState)
```

AST · строки 4231–4237

```
4233 Если (!PoseState.CurrPoseData)
4233   Возвращает FVector::OneVector
4234 Если (PoseState.CurrPoseData->IsEmpty())
4234   Возвращает FVector::OneVector
4236 Возвращает (FVector)PoseState.CurrPoseData->RootData.RootScales[PoseState.PoseIdx]
```

<a id="sym-208402"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRootDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4239 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateRootDirection(const FAnimDatabasePoseState & PoseState,const FVector ForwardVector)
```

AST · строки 4239–4245

```
4241 Если (!PoseState.CurrPoseData)
4241   Возвращает FVector::ForwardVector
4242 Если (PoseState.CurrPoseData->IsEmpty())
4242   Возвращает FVector::ForwardVector
4244 Возвращает ((FVector)PoseState.CurrPoseData->RootData.RootRotations[PoseState.PoseIdx].RotateVector((FVector3f)ForwardVector)).GetSafeNormal()
```

<a id="sym-208403"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRootLinearVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4247 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateRootLinearVelocity(const FAnimDatabasePoseState & PoseState)
```

AST · строки 4247–4253

```
4249 Если (!PoseState.CurrPoseData)
4249   Возвращает FVector::ZeroVector
4250 Если (PoseState.CurrPoseData->IsEmpty())
4250   Возвращает FVector::ZeroVector
4252 Возвращает (FVector)PoseState.CurrPoseData->RootData.RootLinearVelocities[PoseState.PoseIdx]
```

<a id="sym-208404"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRootAngularVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4255 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateRootAngularVelocity(const FAnimDatabasePoseState & PoseState)
```

AST · строки 4255–4261

```
4257 Если (!PoseState.CurrPoseData)
4257   Возвращает FVector::ZeroVector
4258 Если (PoseState.CurrPoseData->IsEmpty())
4258   Возвращает FVector::ZeroVector
4260 Возвращает (FVector)PoseState.CurrPoseData->RootData.RootAngularVelocities[PoseState.PoseIdx]
```

<a id="sym-208405"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRootScalarVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4263 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateRootScalarVelocity(const FAnimDatabasePoseState & PoseState)
```

AST · строки 4263–4269

```
4265 Если (!PoseState.CurrPoseData)
4265   Возвращает FVector::ZeroVector
4266 Если (PoseState.CurrPoseData->IsEmpty())
4266   Возвращает FVector::ZeroVector
4268 Возвращает (FVector)PoseState.CurrPoseData->RootData.RootScalarVelocities[PoseState.PoseIdx]
```

<a id="sym-208406"></a>

## UAnimDatabasePoseStateLibrary::PoseStateBoneWorldLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4271 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateBoneWorldLocation(const FAnimDatabasePoseState & PoseState,const int32 BoneIndex)
```

AST · строки 4271–4278

```
4273 Если (!PoseState.PoseGlobalBoneData)
4273   Возвращает FVector::ZeroVector
4274 Если (PoseState.PoseGlobalBoneData->IsEmpty())
4274   Возвращает FVector::ZeroVector
4275 Если (!(BoneIndex >= 0 && BoneIndex < PoseState.PoseGlobalBoneData->GetBoneNum()))
4275   Возвращает FVector::ZeroVector
4277 Возвращает (FVector)PoseState.PoseGlobalBoneData->BoneLocations[PoseState.PoseIdx][BoneIndex]
```

<a id="sym-208407"></a>

## UAnimDatabasePoseStateLibrary::PoseStateBoneWorldRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4280 · function

```
FRotator UAnimDatabasePoseStateLibrary::PoseStateBoneWorldRotation(const FAnimDatabasePoseState & PoseState,const int32 BoneIndex)
```

AST · строки 4280–4287

```
4282 Если (!PoseState.PoseGlobalBoneData)
4282   Возвращает FRotator::ZeroRotator
4283 Если (PoseState.PoseGlobalBoneData->IsEmpty())
4283   Возвращает FRotator::ZeroRotator
4284 Если (!(BoneIndex >= 0 && BoneIndex < PoseState.PoseGlobalBoneData->GetBoneNum()))
4284   Возвращает FRotator::ZeroRotator
4286 Возвращает (FRotator)PoseState.PoseGlobalBoneData->BoneRotations[PoseState.PoseIdx][BoneIndex].Rotator()
```

<a id="sym-208408"></a>

## UAnimDatabasePoseStateLibrary::PoseStateBoneWorldTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4289 · function

```
FTransform UAnimDatabasePoseStateLibrary::PoseStateBoneWorldTransform(const FAnimDatabasePoseState & PoseState,const int32 BoneIndex)
```

AST · строки 4289–4299

```
4291 Если (!PoseState.PoseGlobalBoneData)
4291   Возвращает FTransform::Identity
4292 Если (PoseState.PoseGlobalBoneData->IsEmpty())
4292   Возвращает FTransform::Identity
4293 Если (!(BoneIndex >= 0 && BoneIndex < PoseState.PoseGlobalBoneData->GetBoneNum()))
4293   Возвращает FTransform::Identity
4295 Возвращает FTransform( ((FQuat)PoseState.PoseGlobalBoneData->BoneRotations[PoseState.PoseIdx][BoneIndex]).GetNormalized(), (FVector)PoseState.PoseGlobalBoneData->BoneLocations[PoseState.PoseIdx][BoneIndex], (FVector)PoseState.PoseGlobalBoneData->BoneScales[PoseState.PoseIdx][BoneIndex])
```

<a id="sym-208409"></a>

## UAnimDatabasePoseStateLibrary::PoseStateBoneWorldLinearVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4301 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateBoneWorldLinearVelocity(const FAnimDatabasePoseState & PoseState,const int32 BoneIndex)
```

AST · строки 4301–4308

```
4303 Если (!PoseState.PoseGlobalBoneData)
4303   Возвращает FVector::ZeroVector
4304 Если (PoseState.PoseGlobalBoneData->IsEmpty())
4304   Возвращает FVector::ZeroVector
4305 Если (!(BoneIndex >= 0 && BoneIndex < PoseState.PoseGlobalBoneData->GetBoneNum()))
4305   Возвращает FVector::ZeroVector
4307 Возвращает (FVector)PoseState.PoseGlobalBoneData->BoneLinearVelocities[PoseState.PoseIdx][BoneIndex]
```

<a id="sym-208410"></a>

## UAnimDatabasePoseStateLibrary::PoseStateAttributeNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4310 · function

```
int32 UAnimDatabasePoseStateLibrary::PoseStateAttributeNum(const FAnimDatabasePoseState & PoseState)
```

AST · строки 4310–4315

```
4312 Если (!PoseState.CurrPoseData)
4312   Возвращает 0
4313 Если (PoseState.CurrPoseData->IsEmpty())
4313   Возвращает 0
4314 Возвращает PoseState.CurrPoseData->GetAttributeNum()
```

<a id="sym-208411"></a>

## UAnimDatabasePoseStateLibrary::PoseStateIsAttributeActive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4317 · function

```
bool UAnimDatabasePoseStateLibrary::PoseStateIsAttributeActive(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4317–4324

```
4319 Если (!PoseState.CurrPoseData)
4319   Возвращает false
4320 Если (PoseState.CurrPoseData->IsEmpty())
4320   Возвращает false
4321 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4321   Возвращает false
4323 Возвращает PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex)
```

<a id="sym-208412"></a>

## UAnimDatabasePoseStateLibrary::PoseStateAttributeType

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4326 · function

```
EAnimDatabaseAttributeType UAnimDatabasePoseStateLibrary::PoseStateAttributeType(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4326–4333

```
4328 Если (!PoseState.CurrPoseData)
4328   Возвращает EAnimDatabaseAttributeType::Null
4329 Если (PoseState.CurrPoseData->IsEmpty())
4329   Возвращает EAnimDatabaseAttributeType::Null
4330 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4330   Возвращает EAnimDatabaseAttributeType::Null
4332 Возвращает PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex)
```

<a id="sym-208413"></a>

## UAnimDatabasePoseStateLibrary::PoseStateAttributeName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4335 · function

```
FName UAnimDatabasePoseStateLibrary::PoseStateAttributeName(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4335–4342

```
4337 Если (!PoseState.CurrPoseData)
4337   Возвращает NAME_None
4338 Если (PoseState.CurrPoseData->IsEmpty())
4338   Возвращает NAME_None
4339 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4339   Возвращает NAME_None
4341 Возвращает PoseState.CurrPoseData->AttributeData.GetAttributeName(AttributeIndex)
```

<a id="sym-208414"></a>

## UAnimDatabasePoseStateLibrary::PoseStateAttributeString

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4344 · function

```
FString UAnimDatabasePoseStateLibrary::PoseStateAttributeString(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4344–4413

```
4346 Если (!PoseState.CurrPoseData)
4346   Возвращает FString()
4347 Если (PoseState.CurrPoseData->IsEmpty())
4347   Возвращает FString()
4348 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4348   Возвращает FString()
4350 Объявляет — bool bEventTimeKnown = false;
4351 Объявляет — float EventTimeUntilEvent = 0.0f;
4353 Выбор ветви — switch (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex))
4355   Ветка EAnimDatabaseAttributeType::Null
4355     Возвращает TEXT("Null")
4356   Ветка EAnimDatabaseAttributeType::Bool
4356     Возвращает PoseState.CurrPoseData->AttributeData.GetBool(PoseState.PoseIdx, AttributeIndex) ? TEXT("true") : TEXT("false")
4357   Ветка EAnimDatabaseAttributeType::Float
4357     Возвращает FString::Printf(TEXT("% 0.2f"), PoseState.CurrPoseData->AttributeData.GetFloat(PoseState.PoseIdx, AttributeIndex))
4358   Ветка EAnimDatabaseAttributeType::Location
4358     Возвращает FString::Printf(TEXT("X=% 0.2f Y=% 0.2f Z=% 0.2f"), PoseState.CurrPoseData->AttributeData.GetLocation(PoseState.PoseIdx, AttributeIndex).X, PoseState.CurrPoseData->AttributeData.GetLocation(PoseState.PoseIdx, AttributeIndex).Y, PoseState.CurrPoseData->AttributeData.GetLocation(PoseState.PoseIdx, AttributeIndex).Z)
4363   Ветка EAnimDatabaseAttributeType::Rotation
4363     Возвращает FString::Printf(TEXT("Yaw=% 0.2f Pitch=% 0.2f Roll=% 0.2f"), PoseState.CurrPoseData->AttributeData.GetRotation(PoseState.PoseIdx, AttributeIndex).Rotator().Yaw, PoseState.CurrPoseData->AttributeData.GetRotation(PoseState.PoseIdx, AttributeIndex).Rotator().Pitch, PoseState.CurrPoseData->AttributeData.GetRotation(PoseState.PoseIdx, AttributeIndex).Rotator().Roll)
4368   Ветка EAnimDatabaseAttributeType::Scale
4368     Возвращает FString::Printf(TEXT("X=% 0.2f Y=% 0.2f Z=% 0.2f"), PoseState.CurrPoseData->AttributeData.GetScale(PoseState.PoseIdx, AttributeIndex).X, PoseState.CurrPoseData->AttributeData.GetScale(PoseState.PoseIdx, AttributeIndex).Y, PoseState.CurrPoseData->AttributeData.GetScale(PoseState.PoseIdx, AttributeIndex).Z)
4373   Ветка EAnimDatabaseAttributeType::LinearVelocity
4373     Возвращает FString::Printf(TEXT("X=% 0.2f Y=% 0.2f Z=% 0.2f"), PoseState.CurrPoseData->AttributeData.GetLinearVelocity(PoseState.PoseIdx, AttributeIndex).X, PoseState.CurrPoseData->AttributeData.GetLinearVelocity(PoseState.PoseIdx, AttributeIndex).Y, PoseState.CurrPoseData->AttributeData.GetLinearVelocity(PoseState.PoseIdx, AttributeIndex).Z)
4378   Ветка EAnimDatabaseAttributeType::AngularVelocity
4378     Возвращает FString::Printf(TEXT("X=% 0.2f Y=% 0.2f Z=% 0.2f"), FMath::RadiansToDegrees(PoseState.CurrPoseData->AttributeData.GetAngularVelocity(PoseState.PoseIdx, AttributeIndex).X), FMath::RadiansToDegrees(PoseState.CurrPoseData->AttributeData.GetAngularVelocity(PoseState.PoseIdx, AttributeIndex).Y), FMath::RadiansToDegrees(PoseState.CurrPoseData->AttributeData.GetAngularVelocity(PoseState.PoseIdx, AttributeIndex).Z))
4383   Ветка EAnimDatabaseAttributeType::ScalarVelocity
4383     Возвращает FString::Printf(TEXT("X=% 0.2f Y=% 0.2f Z=% 0.2f"), PoseState.CurrPoseData->AttributeData.GetScalarVelocity(PoseState.PoseIdx, AttributeIndex).X, PoseState.CurrPoseData->AttributeData.GetScalarVelocity(PoseState.PoseIdx, AttributeIndex).Y, PoseState.CurrPoseData->AttributeData.GetScalarVelocity(PoseState.PoseIdx, AttributeIndex).Z)
4388   Ветка EAnimDatabaseAttributeType::Direction
4388     Возвращает FString::Printf(TEXT("X=% 0.2f Y=% 0.2f Z=% 0.2f"), PoseState.CurrPoseData->AttributeData.GetDirection(PoseState.PoseIdx, AttributeIndex).X, PoseState.CurrPoseData->AttributeData.GetDirection(PoseState.PoseIdx, AttributeIndex).Y, PoseState.CurrPoseData->AttributeData.GetDirection(PoseState.PoseIdx, AttributeIndex).Z)
4393   Ветка EAnimDatabaseAttributeType::Transform
4393     Возвращает FString::Printf(TEXT("LocX=% 0.2f LocY=% 0.2f LocZ=% 0.2f  Yaw=% 0.2f Pitch=% 0.2f Roll=% 0.2f  ScaleX=% 0.2f ScaleY=% 0.2f ScaleZ=% 0.2f"), PoseState.CurrPoseData->AttributeData.GetTransform(PoseState.PoseIdx, AttributeIndex).GetLocation().X, PoseState.CurrPoseData->AttributeData.GetTransform(PoseState.PoseIdx, AttributeIndex).GetLocation().Y, PoseState.CurrPoseData->AttributeData.GetTransform(PoseState.PoseIdx, AttributeIndex).GetLocation().Z, PoseState.CurrPoseData->AttributeData.GetTransform(PoseState.PoseIdx, AttributeIndex).GetRotation().Rotator().Yaw, PoseState.CurrPoseData->AttributeData.GetTransform(PoseState.PoseIdx, AttributeIndex).GetRotation().Rotator().Pitch, PoseState.CurrPoseData->AttributeData.GetTransform(PoseState.PoseIdx, AttributeIndex).GetRotation().Rotator().Roll, PoseState.CurrPoseData->AttributeData.GetTransform(PoseState.PoseIdx, AttributeIndex).GetScale3D().X, PoseState.CurrPoseData->AttributeData.GetTransform(PoseState.PoseIdx, AttributeIndex).GetScale3D().Y, PoseState.CurrPoseData->AttributeData.GetTransform(PoseState.PoseIdx, AttributeIndex).GetScale3D().Z)
4404   Ветка EAnimDatabaseAttributeType::Event
4406     Вызывает PoseState.CurrPoseData->AttributeData.GetEvent(bEventTimeKnown, EventTimeUntilEvent, PoseState.PoseIdx, AttributeIndex)
4407     Возвращает bEventTimeKnown ? FString::Printf(TEXT("TimeUntilEvent=% 0.2f"), EventTimeUntilEvent) : TEXT("TimeUntilEventUnknown")
4410   Ветка EAnimDatabaseAttributeType::Angle
4410     Возвращает FString::Printf(TEXT("% 0.2f"), FMath::RadiansToDegrees(PoseState.CurrPoseData->AttributeData.GetAngle(PoseState.PoseIdx, AttributeIndex)))
4411   Ветка default
4411     Вызывает checkNoEntry()
4411     Возвращает FString()
4412 Операция — ;
```

<a id="sym-208415"></a>

## UAnimDatabasePoseStateLibrary::PoseStateBoolAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4415 · function

```
bool UAnimDatabasePoseStateLibrary::PoseStateBoolAttribute(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4415–4424

```
4417 Если (!PoseState.CurrPoseData)
4417   Возвращает false
4418 Если (PoseState.CurrPoseData->IsEmpty())
4418   Возвращает false
4419 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4419   Возвращает false
4420 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::Bool)
4420   Возвращает false
4421 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4421   Возвращает false
4423 Возвращает PoseState.CurrPoseData->AttributeData.GetBool(PoseState.PoseIdx, AttributeIndex)
```

<a id="sym-208416"></a>

## UAnimDatabasePoseStateLibrary::PoseStateFloatAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4426 · function

```
float UAnimDatabasePoseStateLibrary::PoseStateFloatAttribute(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4426–4435

```
4428 Если (!PoseState.CurrPoseData)
4428   Возвращает 0.0f
4429 Если (PoseState.CurrPoseData->IsEmpty())
4429   Возвращает 0.0f
4430 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4430   Возвращает 0.0f
4431 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::Float)
4431   Возвращает 0.0f
4432 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4432   Возвращает 0.0f
4434 Возвращает PoseState.CurrPoseData->AttributeData.GetFloat(PoseState.PoseIdx, AttributeIndex)
```

<a id="sym-208417"></a>

## UAnimDatabasePoseStateLibrary::PoseStateAngleAttributeRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4437 · function

```
float UAnimDatabasePoseStateLibrary::PoseStateAngleAttributeRadians(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4437–4446

```
4439 Если (!PoseState.CurrPoseData)
4439   Возвращает 0.0f
4440 Если (PoseState.CurrPoseData->IsEmpty())
4440   Возвращает 0.0f
4441 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4441   Возвращает 0.0f
4442 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::Angle)
4442   Возвращает 0.0f
4443 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4443   Возвращает 0.0f
4445 Возвращает PoseState.CurrPoseData->AttributeData.GetAngle(PoseState.PoseIdx, AttributeIndex)
```

<a id="sym-208418"></a>

## UAnimDatabasePoseStateLibrary::PoseStateAngleAttributeDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4448 · function

```
float UAnimDatabasePoseStateLibrary::PoseStateAngleAttributeDegrees(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4448–4457

```
4450 Если (!PoseState.CurrPoseData)
4450   Возвращает 0.0f
4451 Если (PoseState.CurrPoseData->IsEmpty())
4451   Возвращает 0.0f
4452 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4452   Возвращает 0.0f
4453 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::Angle)
4453   Возвращает 0.0f
4454 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4454   Возвращает 0.0f
4456 Возвращает FMath::RadiansToDegrees(PoseState.CurrPoseData->AttributeData.GetAngle(PoseState.PoseIdx, AttributeIndex))
```

<a id="sym-208419"></a>

## UAnimDatabasePoseStateLibrary::PoseStateLocationAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4459 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateLocationAttribute(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4459–4468

```
4461 Если (!PoseState.CurrPoseData)
4461   Возвращает FVector::ZeroVector
4462 Если (PoseState.CurrPoseData->IsEmpty())
4462   Возвращает FVector::ZeroVector
4463 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4463   Возвращает FVector::ZeroVector
4464 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::Location)
4464   Возвращает FVector::ZeroVector
4465 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4465   Возвращает FVector::ZeroVector
4467 Возвращает (FVector)PoseState.CurrPoseData->AttributeData.GetLocation(PoseState.PoseIdx, AttributeIndex)
```

<a id="sym-208420"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRotationAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4470 · function

```
FRotator UAnimDatabasePoseStateLibrary::PoseStateRotationAttribute(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4470–4473

```
4472 Возвращает PoseStateRotationAttributeAsQuat(PoseState, AttributeIndex).Rotator()
```

<a id="sym-208421"></a>

## UAnimDatabasePoseStateLibrary::PoseStateRotationAttributeAsQuat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4475 · function

```
FQuat UAnimDatabasePoseStateLibrary::PoseStateRotationAttributeAsQuat(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4475–4484

```
4477 Если (!PoseState.CurrPoseData)
4477   Возвращает FQuat::Identity
4478 Если (PoseState.CurrPoseData->IsEmpty())
4478   Возвращает FQuat::Identity
4479 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4479   Возвращает FQuat::Identity
4480 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::Rotation)
4480   Возвращает FQuat::Identity
4481 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4481   Возвращает FQuat::Identity
4483 Возвращает ((FQuat)PoseState.CurrPoseData->AttributeData.GetRotation(PoseState.PoseIdx, AttributeIndex)).GetNormalized()
```

<a id="sym-208422"></a>

## UAnimDatabasePoseStateLibrary::PoseStateScaleAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4486 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateScaleAttribute(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4486–4495

```
4488 Если (!PoseState.CurrPoseData)
4488   Возвращает FVector::OneVector
4489 Если (PoseState.CurrPoseData->IsEmpty())
4489   Возвращает FVector::OneVector
4490 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4490   Возвращает FVector::OneVector
4491 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::Scale)
4491   Возвращает FVector::OneVector
4492 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4492   Возвращает FVector::OneVector
4494 Возвращает (FVector)PoseState.CurrPoseData->AttributeData.GetScale(PoseState.PoseIdx, AttributeIndex)
```

<a id="sym-208423"></a>

## UAnimDatabasePoseStateLibrary::PoseStateLinearVelocityAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4497 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateLinearVelocityAttribute(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4497–4506

```
4499 Если (!PoseState.CurrPoseData)
4499   Возвращает FVector::ZeroVector
4500 Если (PoseState.CurrPoseData->IsEmpty())
4500   Возвращает FVector::ZeroVector
4501 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4501   Возвращает FVector::ZeroVector
4502 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::LinearVelocity)
4502   Возвращает FVector::ZeroVector
4503 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4503   Возвращает FVector::ZeroVector
4505 Возвращает (FVector)PoseState.CurrPoseData->AttributeData.GetLinearVelocity(PoseState.PoseIdx, AttributeIndex)
```

<a id="sym-208424"></a>

## UAnimDatabasePoseStateLibrary::PoseStateAngularVelocityAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4508 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateAngularVelocityAttribute(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4508–4517

```
4510 Если (!PoseState.CurrPoseData)
4510   Возвращает FVector::ZeroVector
4511 Если (PoseState.CurrPoseData->IsEmpty())
4511   Возвращает FVector::ZeroVector
4512 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4512   Возвращает FVector::ZeroVector
4513 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::AngularVelocity)
4513   Возвращает FVector::ZeroVector
4514 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4514   Возвращает FVector::ZeroVector
4516 Возвращает (FVector)PoseState.CurrPoseData->AttributeData.GetAngularVelocity(PoseState.PoseIdx, AttributeIndex)
```

<a id="sym-208425"></a>

## UAnimDatabasePoseStateLibrary::PoseStateScalarVelocityAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4519 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateScalarVelocityAttribute(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4519–4528

```
4521 Если (!PoseState.CurrPoseData)
4521   Возвращает FVector::ZeroVector
4522 Если (PoseState.CurrPoseData->IsEmpty())
4522   Возвращает FVector::ZeroVector
4523 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4523   Возвращает FVector::ZeroVector
4524 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::ScalarVelocity)
4524   Возвращает FVector::ZeroVector
4525 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4525   Возвращает FVector::ZeroVector
4527 Возвращает (FVector)PoseState.CurrPoseData->AttributeData.GetScalarVelocity(PoseState.PoseIdx, AttributeIndex)
```

<a id="sym-208426"></a>

## UAnimDatabasePoseStateLibrary::PoseStateDirectionAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4530 · function

```
FVector UAnimDatabasePoseStateLibrary::PoseStateDirectionAttribute(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4530–4539

```
4532 Если (!PoseState.CurrPoseData)
4532   Возвращает FVector::ForwardVector
4533 Если (PoseState.CurrPoseData->IsEmpty())
4533   Возвращает FVector::ForwardVector
4534 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4534   Возвращает FVector::ForwardVector
4535 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::Direction)
4535   Возвращает FVector::ForwardVector
4536 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4536   Возвращает FVector::ForwardVector
4538 Возвращает ((FVector)PoseState.CurrPoseData->AttributeData.GetDirection(PoseState.PoseIdx, AttributeIndex)).GetSafeNormal()
```

<a id="sym-208427"></a>

## UAnimDatabasePoseStateLibrary::PoseStateTransformAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4541 · function

```
FTransform UAnimDatabasePoseStateLibrary::PoseStateTransformAttribute(const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4541–4555

```
4543 Если (!PoseState.CurrPoseData)
4543   Возвращает FTransform::Identity
4544 Если (PoseState.CurrPoseData->IsEmpty())
4544   Возвращает FTransform::Identity
4545 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4545   Возвращает FTransform::Identity
4546 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::Transform)
4546   Возвращает FTransform::Identity
4547 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4547   Возвращает FTransform::Identity
4549 Объявляет — const FTransform3f Transform = PoseState.CurrPoseData->AttributeData.GetTransform(PoseState.PoseIdx, AttributeIndex);
4551 Возвращает FTransform( ((FQuat)Transform.GetRotation()).GetNormalized(), (FVector)Transform.GetLocation(), (FVector)Transform.GetScale3D())
```

<a id="sym-208428"></a>

## UAnimDatabasePoseStateLibrary::PoseStateEventAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/AnimDatabasePose.cpp, строка 4557 · function

```
void UAnimDatabasePoseStateLibrary::PoseStateEventAttribute(bool & bOutTimeUntilEventKnown,float & OutTimeUntilEvent,const FAnimDatabasePoseState & PoseState,const int32 AttributeIndex)
```

AST · строки 4557–4566

```
4559 Если (!PoseState.CurrPoseData)
4559   Записывает в bOutTimeUntilEventKnown значение false
4559   Записывает в OutTimeUntilEvent значение UE_MAX_FLT
4559   Завершает вызов без значения
4560 Если (PoseState.CurrPoseData->IsEmpty())
4560   Записывает в bOutTimeUntilEventKnown значение false
4560   Записывает в OutTimeUntilEvent значение UE_MAX_FLT
4560   Завершает вызов без значения
4561 Если (!(AttributeIndex >= 0 && AttributeIndex < PoseState.CurrPoseData->GetAttributeNum()))
4561   Записывает в bOutTimeUntilEventKnown значение false
4561   Записывает в OutTimeUntilEvent значение UE_MAX_FLT
4561   Завершает вызов без значения
4562 Если (PoseState.CurrPoseData->AttributeData.GetAttributeType(AttributeIndex) != EAnimDatabaseAttributeType::Event)
4562   Записывает в bOutTimeUntilEventKnown значение false
4562   Записывает в OutTimeUntilEvent значение UE_MAX_FLT
4562   Завершает вызов без значения
4563 Если (!PoseState.CurrPoseData->AttributeData.GetAttributeActive(PoseState.PoseIdx, AttributeIndex))
4563   Записывает в bOutTimeUntilEventKnown значение false
4563   Записывает в OutTimeUntilEvent значение UE_MAX_FLT
4563   Завершает вызов без значения
4565 Вызывает PoseState.CurrPoseData->AttributeData.GetEvent(bOutTimeUntilEventKnown, OutTimeUntilEvent, PoseState.PoseIdx, AttributeIndex)
```

<a id="sym-208429"></a>

## FRigVMFunction_FrameAttributeIntersection_Execute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.cpp, строка 11 · function

```
FRigVMFunction_FrameAttributeIntersection_Execute()
```

AST · строки 11–14

```
13 Записывает в Result значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeIntersection(A, B)
```

<a id="sym-208430"></a>

## FRigVMFunction_FrameAttributeAdd_Execute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.cpp, строка 16 · function

```
FRigVMFunction_FrameAttributeAdd_Execute()
```

AST · строки 16–19

```
18 Записывает в Result значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeAdd(A, B)
```

<a id="sym-208431"></a>

## FRigVMFunction_FrameAttributeInertializationMatchingDistance_Execute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.cpp, строка 21 · function

```
FRigVMFunction_FrameAttributeInertializationMatchingDistance_Execute()
```

AST · строки 21–33

```
23 Записывает в Result значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeInertializationMatchingDistance( LocationAttribute, VelocityAttribute, Location, Velocity, BlendTime, LocationScale, VelocityScale, LocationWeight, VelocityWeight)
```

<a id="sym-208432"></a>

## FRigUnit_FindFrameAttributeMinimumSequence_Execute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.cpp, строка 35 · function

```
FRigUnit_FindFrameAttributeMinimumSequence_Execute()
```

AST · строки 35–48

```
37 Объявляет — UAnimSequence* OutAnimSequence = nullptr;
39 Вызывает UAnimDatabaseFrameAttributeLibrary::FindFrameAttributeMinimumSequence( OutAnimSequence, SequenceTime, bIsMirrored, MinimumValue, Attribute, Database)
47 Записывает в AnimSequence значение OutAnimSequence
```

<a id="sym-208433"></a>

## FRigVMFunction_MakeFloatFrameAttributeFromUniformRandom_Execute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.cpp, строка 50 · function

```
FRigVMFunction_MakeFloatFrameAttributeFromUniformRandom_Execute()
```

AST · строки 50–53

```
52 Записывает в Result значение UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromUniformRandom(FrameRanges, Seed, Min, Max)
```

<a id="sym-208434"></a>

## FRigVMFunction_DatabaseIndexGetDatabase_Execute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.cpp, строка 55 · function

```
FRigVMFunction_DatabaseIndexGetDatabase_Execute()
```

AST · строки 55–58

```
57 Записывает в Database значение Index ? Index->IndexDatabase : nullptr
```

<a id="sym-208435"></a>

## FRigVMFunction_FindDatabaseIndexFrames_Execute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.cpp, строка 60 · function

```
FRigVMFunction_FindDatabaseIndexFrames_Execute()
```

AST · строки 60–74

```
62 Если (Index)
64   Если (FAnimDatabaseFrames* FoundFrames = Index->IndexFrames.Find(Name))
66     Записывает в bFound значение true
67     Записывает в Frames значение *FoundFrames
68     Завершает вызов без значения
72 Записывает в bFound значение false
73 Записывает в Frames значение FAnimDatabaseFrames()
```

<a id="sym-208436"></a>

## FRigVMFunction_FindDatabaseIndexFrameRanges_Execute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.cpp, строка 76 · function

```
FRigVMFunction_FindDatabaseIndexFrameRanges_Execute()
```

AST · строки 76–90

```
78 Если (Index)
80   Если (FAnimDatabaseFrameRanges* FoundFrameRanges = Index->IndexFrameRanges.Find(Name))
82     Записывает в bFound значение true
83     Записывает в FrameRanges значение *FoundFrameRanges
84     Завершает вызов без значения
88 Записывает в bFound значение false
89 Записывает в FrameRanges значение FAnimDatabaseFrameRanges()
```

<a id="sym-208437"></a>

## FRigVMFunction_FindDatabaseIndexFrameAttribute_Execute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.cpp, строка 92 · function

```
FRigVMFunction_FindDatabaseIndexFrameAttribute_Execute()
```

AST · строки 92–106

```
94 Если (Index)
96   Если (FAnimDatabaseFrameAttribute* FoundFrameAttribute = Index->IndexFrameAttributes.Find(Name))
98     Записывает в bFound значение true
99     Записывает в FrameAttribute значение *FoundFrameAttribute
100     Завершает вызов без значения
104 Записывает в bFound значение false
105 Записывает в FrameAttribute значение FAnimDatabaseFrameAttribute()
```

<a id="sym-208438"></a>

## FRigVMFunction_FrameAttributeIntersection::RIGVM_METHOD

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.h, строка 45 · prototype

```
FRigVMFunction_FrameAttributeIntersection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-208439"></a>

## FRigVMFunction_FrameAttributeAdd::RIGVM_METHOD

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.h, строка 67 · prototype

```
FRigVMFunction_FrameAttributeAdd::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-208440"></a>

## FRigVMFunction_FrameAttributeInertializationMatchingDistance::RIGVM_METHOD

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.h, строка 89 · prototype

```
FRigVMFunction_FrameAttributeInertializationMatchingDistance::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-208441"></a>

## FRigUnit_FindFrameAttributeMinimumSequence::RIGVM_METHOD

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.h, строка 139 · prototype

```
FRigUnit_FindFrameAttributeMinimumSequence::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-208442"></a>

## FRigVMFunction_MakeFloatFrameAttributeFromUniformRandom::RIGVM_METHOD

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.h, строка 173 · prototype

```
FRigVMFunction_MakeFloatFrameAttributeFromUniformRandom::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-208443"></a>

## FRigVMFunction_DatabaseIndexGetDatabase::RIGVM_METHOD

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.h, строка 203 · prototype

```
FRigVMFunction_DatabaseIndexGetDatabase::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-208444"></a>

## FRigVMFunction_FindDatabaseIndexFrames::RIGVM_METHOD

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.h, строка 221 · prototype

```
FRigVMFunction_FindDatabaseIndexFrames::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-208445"></a>

## FRigVMFunction_FindDatabaseIndexFrameRanges::RIGVM_METHOD

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.h, строка 247 · prototype

```
FRigVMFunction_FindDatabaseIndexFrameRanges::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-208446"></a>

## FRigVMFunction_FindDatabaseIndexFrameAttribute::RIGVM_METHOD

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Private/RigUnit_AnimDatabase.h, строка 273 · prototype

```
FRigVMFunction_FindDatabaseIndexFrameAttribute::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-208447"></a>

## FAnimDatabaseModule::StartupModule

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 57 · prototype

```
void FAnimDatabaseModule::StartupModule()
```

[Разбор связанной реализации](symbols-0207.md#sym-206986)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-208448"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 60 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogAnimDatabase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-208449"></a>

## UAnimDatabaseQuery::ForceRefresh

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 312 · prototype

```
UE_API void UAnimDatabaseQuery::ForceRefresh()
```

[Разбор связанной реализации](symbols-0208.md#sym-207031)

Комментарий исходника

```
Forces a refresh of the query object
```

<a id="sym-208450"></a>

## UAnimDatabaseQuery::Update

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 358 · prototype

```
UE_API bool UAnimDatabaseQuery::Update()
```

[Разбор связанной реализации](symbols-0208.md#sym-207033)

Комментарий исходника

```
Checks if QueryRanges needs updating, and if so updates it. returns true if QueryRanges was updated (and therefore the UI may need updating),
otherwise false.
```

<a id="sym-208451"></a>

## UAnimDatabaseQuery::DeleteSelectedFromDatabase

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 361 · prototype

```
UE_API void UAnimDatabaseQuery::DeleteSelectedFromDatabase()
```

[Разбор связанной реализации](symbols-0208.md#sym-207032)

Комментарий исходника

```
Deletes the selected sequences from the database
```

<a id="sym-208452"></a>

## UAnimDatabaseQuery::UpdateQueryEntries

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 366 · prototype

```
UE_API void UAnimDatabaseQuery::UpdateQueryEntries()
```

[Разбор связанной реализации](symbols-0208.md#sym-207030)

Комментарий исходника

```
Internal function for updating the QueryEntries array from an updated QueryRanges
```

<a id="sym-208453"></a>

## UAnimDatabaseQuery::RunFunction

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 416 · prototype

```
void UAnimDatabaseQuery::RunFunction()
```

[Разбор связанной реализации](symbols-0208.md#sym-207034)

Комментарий исходника

```
Evaluate the given function on the database with the chosen ranges
```

<a id="sym-208454"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 460 · prototype

```
DECLARE_MULTICAST_DELEGATE(FAnimDatabaseOnSkeletonChanged)
```

Явное объявление · строки 460–460

```
Объявляет многоадресный делегат. Аргументы объявления — (FAnimDatabaseOnSkeletonChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-208455"></a>

## UAnimDatabase::UAnimDatabase

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 479 · prototype

```
UE_API UAnimDatabase::UAnimDatabase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0208.md#sym-207037)

<a id="sym-208456"></a>

## UAnimDatabase::PostEditChangeProperty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 518 · prototype

```
UE_API void UAnimDatabase::PostEditChangeProperty(struct FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0208.md#sym-207038)

Комментарий исходника

```
We use this to ensure that entries added have a matching skeleton
```

<a id="sym-208457"></a>

## UAnimDatabase::GetContentHash

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 528 · prototype

```
UE_API int32 UAnimDatabase::GetContentHash() const
```

[Разбор связанной реализации](symbols-0208.md#sym-207039)

Комментарий исходника

```
Gets a hash value which can be used to test if the underlying content in the database, or database properties have changed. This hash should 
not be relied on for detecting changes with certainty, and so should only be used for non-critical purposes (e.g. UI updates).
```

<a id="sym-208458"></a>

## UAnimDatabase::GetFrameRate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 534 · prototype

```
UE_API FFrameRate UAnimDatabase::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0208.md#sym-207049)

Комментарий исходника

```
Get the database frame rate
```

<a id="sym-208459"></a>

## UAnimDatabase::GetSkeleton

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 538 · prototype

```
UE_API USkeleton * UAnimDatabase::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0208.md#sym-207050)

Комментарий исходника

```
Get a pointer to the database skeleton
```

<a id="sym-208460"></a>

## UAnimDatabase::GetMirrorDataTable

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 542 · prototype

```
UE_API UMirrorDataTable * UAnimDatabase::GetMirrorDataTable() const
```

[Разбор связанной реализации](symbols-0208.md#sym-207051)

Комментарий исходника

```
Get a pointer to the database mirror table
```

<a id="sym-208461"></a>

## UAnimDatabase::GetBoneNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 546 · prototype

```
UE_API int32 UAnimDatabase::GetBoneNum() const
```

[Разбор связанной реализации](symbols-0208.md#sym-207040)

Комментарий исходника

```
Gets the number of bones in the database skeleton
```

<a id="sym-208462"></a>

## UAnimDatabase::GetBoneName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 550 · prototype

```
UE_API FName UAnimDatabase::GetBoneName(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207042)

Комментарий исходника

```
Gets the bone name for the given bone index in the database skeleton
```

<a id="sym-208463"></a>

## UAnimDatabase::GetBoneNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 554 · prototype

```
UE_API void UAnimDatabase::GetBoneNames(TArray<FName> & OutBoneNames) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207043)

Комментарий исходника

```
Gets the bone names for all bones on the skeleton
```

<a id="sym-208464"></a>

## UAnimDatabase::GetBoneNamesToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 555 · prototype

```
UE_API void UAnimDatabase::GetBoneNamesToArrayView(TArrayView<FName> OutBoneNames) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207044)

<a id="sym-208465"></a>

## UAnimDatabase::FindBoneIndex

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 559 · prototype

```
UE_API int32 UAnimDatabase::FindBoneIndex(const FName BoneName) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207041)

Комментарий исходника

```
Finds the bone index for a given bone name in the database skeleton
```

<a id="sym-208466"></a>

## UAnimDatabase::FindBoneIndices

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 563 · prototype

```
UE_API void UAnimDatabase::FindBoneIndices(TArray<int32> & OutBoneIndices,const TArray<FName> & BoneNames) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207045)

Комментарий исходника

```
Finds the bone indices associated with the given bone names in the database skeleton
```

<a id="sym-208467"></a>

## UAnimDatabase::FindBoneIndicesFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 564 · prototype

```
UE_API void UAnimDatabase::FindBoneIndicesFromArrayViews(const TArrayView<int32> OutBoneIndices,const TArrayView<const FName> BoneNames) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207046)

<a id="sym-208468"></a>

## UAnimDatabase::GetBoneParent

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 568 · prototype

```
UE_API int32 UAnimDatabase::GetBoneParent(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207066)

Комментарий исходника

```
Gets the parent bone index
```

<a id="sym-208469"></a>

## UAnimDatabase::GetBoneParents

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 572 · prototype

```
UE_API void UAnimDatabase::GetBoneParents(TArray<int32> & OutParents) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207067)

Комментарий исходника

```
Gets the array of bone parent indices for the database skeleton
```

<a id="sym-208470"></a>

## UAnimDatabase::GetBoneParentsToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 573 · prototype

```
UE_API void UAnimDatabase::GetBoneParentsToArrayView(const TArrayView<int32> OutParents) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207068)

<a id="sym-208471"></a>

## UAnimDatabase::GetSequenceNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 579 · prototype

```
UE_API int32 UAnimDatabase::GetSequenceNum() const
```

[Разбор связанной реализации](symbols-0208.md#sym-207047)

Комментарий исходника

```
Gets the number of sequences in the database. This will be two times the number of entries when a mirror table is provided.
```

<a id="sym-208472"></a>

## UAnimDatabase::FindSequenceIndex

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 583 · prototype

```
UE_API int32 UAnimDatabase::FindSequenceIndex(UAnimSequence * AnimSequence,const bool bIsMirrored) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207048)

Комментарий исходника

```
Finds the sequence index associated with a given animation
```

<a id="sym-208473"></a>

## UAnimDatabase::GetAnimSequence

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 587 · prototype

```
UE_API UAnimSequence * UAnimDatabase::GetAnimSequence(const int32 SequenceIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207052)

Комментарий исходника

```
Gets a pointer for the animation corresponding to a particular sequence index
```

<a id="sym-208474"></a>

## UAnimDatabase::WaitForCompressionOnAnimSequence

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 594 · prototype

```
UE_API void UAnimDatabase::WaitForCompressionOnAnimSequence(const int32 SequenceIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207053)

Комментарий исходника

```
Waits for the animation compression to complete for the given sequence. It is generally best to do this before trying to sample a sequence as
otherwise the evaluation can be incredibly slow.
```

<a id="sym-208475"></a>

## UAnimDatabase::WaitForCompressionOnAnimSequences

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 601 · prototype

```
UE_API void UAnimDatabase::WaitForCompressionOnAnimSequences(const TArray<int32> & SequenceIndices) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207054)

Комментарий исходника

```
Waits for the animation compression to complete for the given sequences. It is generally best to do this before trying to sample a sequence as
otherwise the evaluation can be incredibly slow.
```

<a id="sym-208476"></a>

## UAnimDatabase::WaitForCompressionOnAnimSequencesFromArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 602 · prototype

```
UE_API void UAnimDatabase::WaitForCompressionOnAnimSequencesFromArrayView(const TArrayView<const int32> SequenceIndices) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207055)

<a id="sym-208477"></a>

## UAnimDatabase::WaitForCompressionOnAll

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 603 · prototype

```
UE_API void UAnimDatabase::WaitForCompressionOnAll() const
```

[Разбор связанной реализации](symbols-0208.md#sym-207056)

<a id="sym-208478"></a>

## UAnimDatabase::GetIsMirrored

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 607 · prototype

```
UE_API bool UAnimDatabase::GetIsMirrored(const int32 SequenceIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207057)

Комментарий исходника

```
Returns if a given sequence index is for a mirrored animation or not
```

<a id="sym-208479"></a>

## UAnimDatabase::GetSequenceDuration

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 611 · prototype

```
UE_API float UAnimDatabase::GetSequenceDuration(const int32 SequenceIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207063)

Комментарий исходника

```
Returns the duration of a sequence in seconds
```

<a id="sym-208480"></a>

## UAnimDatabase::GetSequenceFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 615 · prototype

```
UE_API int32 UAnimDatabase::GetSequenceFrameNum(const int32 SequenceIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207058)

Комментарий исходника

```
Gets the number of frames in a sequence
```

<a id="sym-208481"></a>

## UAnimDatabase::GetSequenceAssetName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 619 · prototype

```
UE_API FString UAnimDatabase::GetSequenceAssetName(const int32 SequenceIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207064)

Комментарий исходника

```
Gets the asset name for a sequence index
```

<a id="sym-208482"></a>

## UAnimDatabase::GetSequencePathString

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 623 · prototype

```
UE_API FString UAnimDatabase::GetSequencePathString(const int32 SequenceIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207065)

Комментарий исходника

```
Gets the path string for a sequence index
```

<a id="sym-208483"></a>

## UAnimDatabase::GetTotalDuration

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 627 · prototype

```
UE_API float UAnimDatabase::GetTotalDuration() const
```

[Разбор связанной реализации](symbols-0208.md#sym-207059)

Комментарий исходника

```
Gets the total duration of all sequences
```

<a id="sym-208484"></a>

## UAnimDatabase::GetTotalFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 631 · prototype

```
UE_API int32 UAnimDatabase::GetTotalFrameNum() const
```

[Разбор связанной реализации](symbols-0208.md#sym-207060)

Комментарий исходника

```
Gets the total number of frames across all sequences
```

<a id="sym-208485"></a>

## UAnimDatabase::GetSequenceTimeFromFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 635 · prototype

```
UE_API float UAnimDatabase::GetSequenceTimeFromFrame(const int32 SequenceIdx,const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207061)

Комментарий исходника

```
Gets the sequence time for the start of a given frame
```

<a id="sym-208486"></a>

## UAnimDatabase::GetClosestFrameFromSequenceTime

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 639 · prototype

```
UE_API int32 UAnimDatabase::GetClosestFrameFromSequenceTime(const int32 SequenceIdx,const float SequenceTime) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207062)

Комментарий исходника

```
Gets the closest frame associated with a sequence time
```

<a id="sym-208487"></a>

## UAnimDatabase::GetBoneReferenceLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 645 · prototype

```
UE_API FVector UAnimDatabase::GetBoneReferenceLocation(const int32 BoneIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207069)

Комментарий исходника

```
Gets the bone location in the reference skeleton
```

<a id="sym-208488"></a>

## UAnimDatabase::GetBoneReferenceLocations

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 649 · prototype

```
UE_API void UAnimDatabase::GetBoneReferenceLocations(TArray<FVector> & OutReferenceLocations)
```

[Разбор связанной реализации](symbols-0208.md#sym-207070)

Комментарий исходника

```
Gets the bone locations in the reference skeleton
```

<a id="sym-208489"></a>

## UAnimDatabase::GetBoneReferenceLocationsToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 650 · prototype

```
UE_API void UAnimDatabase::GetBoneReferenceLocationsToArrayView(TArrayView<FVector> OutReferenceLocations)
```

[Разбор связанной реализации](symbols-0208.md#sym-207071)

<a id="sym-208490"></a>

## UAnimDatabase::GetBoneReferenceRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 654 · prototype

```
UE_API FQuat UAnimDatabase::GetBoneReferenceRotation(const int32 BoneIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207072)

Комментарий исходника

```
Gets the bone rotation in the reference skeleton
```

<a id="sym-208491"></a>

## UAnimDatabase::GetBoneReferenceRotations

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 658 · prototype

```
UE_API void UAnimDatabase::GetBoneReferenceRotations(TArray<FQuat> & OutReferenceRotations)
```

[Разбор связанной реализации](symbols-0208.md#sym-207073)

Комментарий исходника

```
Gets the bone rotations in the reference skeleton
```

<a id="sym-208492"></a>

## UAnimDatabase::GetBoneReferenceRotationsToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 659 · prototype

```
UE_API void UAnimDatabase::GetBoneReferenceRotationsToArrayView(TArrayView<FQuat> OutReferenceRotations)
```

[Разбор связанной реализации](symbols-0208.md#sym-207074)

<a id="sym-208493"></a>

## UAnimDatabase::GetBoneReferenceScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 663 · prototype

```
UE_API FVector UAnimDatabase::GetBoneReferenceScale(const int32 BoneIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207075)

Комментарий исходника

```
Gets the bone scale in the reference skeleton
```

<a id="sym-208494"></a>

## UAnimDatabase::GetRootTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 668 · prototype

```
UE_API void UAnimDatabase::GetRootTransform(const TLearningArrayView<1,FTransform> OutTransforms,const int32 SequenceIdx,const int32 FrameStart) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207076)

Комментарий исходника

```
Gets the root transform for a given sequence and start frame
```

<a id="sym-208495"></a>

## UAnimDatabase::GetRootLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 671 · prototype

```
UE_API void UAnimDatabase::GetRootLocation(const TLearningArrayView<1,FVector> OutLocations,const int32 SequenceIdx,const int32 FrameStart) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207077)

Комментарий исходника

```
Gets the root location for a given sequence and start frame
```

<a id="sym-208496"></a>

## UAnimDatabase::GetRootRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 674 · prototype

```
UE_API void UAnimDatabase::GetRootRotation(const TLearningArrayView<1,FQuat4f> OutRotations,const int32 SequenceIdx,const int32 FrameStart) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207078)

Комментарий исходника

```
Gets the root rotation for a given sequence and start frame
```

<a id="sym-208497"></a>

## UAnimDatabase::GetRootDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 677 · prototype

```
UE_API void UAnimDatabase::GetRootDirection(const TLearningArrayView<1,FVector3f> OutDirections,const int32 SequenceIdx,const int32 FrameStart,const FVector3f ForwardVector=FVector3f (0.0f,1.0f,0.0f)) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207079)

Комментарий исходника

```
Gets the root direction for a given sequence and start frame
```

<a id="sym-208498"></a>

## UAnimDatabase::GetRootLinearVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 680 · prototype

```
UE_API void UAnimDatabase::GetRootLinearVelocity(const TLearningArrayView<1,FVector3f> OutLinearVelocities,const int32 SequenceIdx,const int32 FrameStart) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207080)

Комментарий исходника

```
Gets the root linear velocity for a given sequence and start frame
```

<a id="sym-208499"></a>

## UAnimDatabase::GetRootAngularVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 683 · prototype

```
UE_API void UAnimDatabase::GetRootAngularVelocity(const TLearningArrayView<1,FVector3f> OutAngularVelocities,const int32 SequenceIdx,const int32 FrameStart) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207081)

Комментарий исходника

```
Gets the root angular velocity for a given sequence and start frame
```

<a id="sym-208500"></a>

## UAnimDatabase::GetPoseRootData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 686 · prototype

```
UE_API void UAnimDatabase::GetPoseRootData(const UE::AnimDatabase::FPoseRootDataView & OutPoseRootData,const int32 SequenceIdx,const int32 FrameStart) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207082)

Комментарий исходника

```
Get a number of frames of root data for a given sequence and frame range
```

<a id="sym-208501"></a>

## UAnimDatabase::GetPoseLocalBoneData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 692 · prototype

```
UE_API void UAnimDatabase::GetPoseLocalBoneData(const UE::AnimDatabase::FPoseLocalBoneDataView & OutPoseLocalBoneData,const int32 SequenceIdx,const int32 FrameStart) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207083)

Комментарий исходника

```
Gets a number of frames of local bone data for a given sequence and frame range
```

<a id="sym-208502"></a>

## UAnimDatabase::GetPoseLocalBoneSubsetData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 698 · prototype

```
UE_API void UAnimDatabase::GetPoseLocalBoneSubsetData(const UE::AnimDatabase::FPoseLocalBoneDataView & OutPoseLocalBoneData,const int32 SequenceIdx,const int32 FrameStart,const UE::Learning::FIndexSet BoneIndices) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207084)

Комментарий исходника

```
Gets a number of frames of local bone data for a given sequence and frame range, and a subset of bones
```

<a id="sym-208503"></a>

## UAnimDatabase::GetCurveActiveData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 705 · prototype

```
UE_API void UAnimDatabase::GetCurveActiveData(const TLearningArrayView<2,bool> OutCurveActive,const int32 SequenceIdx,const int32 FrameStart,const TArrayView<const FName> CurveNames) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207085)

Комментарий исходника

```
Gets if the given curves are active for a given sequence and frame range
```

<a id="sym-208504"></a>

## UAnimDatabase::GetCurveData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 712 · prototype

```
UE_API void UAnimDatabase::GetCurveData(const TLearningArrayView<2,float> OutCurveValues,const TLearningArrayView<2,float> OutCurveVelocities,const TLearningArrayView<2,bool> OutCurveActive,const int32 SequenceIdx,const int32 FrameStart,const TArrayView<const FName> CurveNames) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207086)

Комментарий исходника

```
Gets curve data for a given sequence and frame range
```

<a id="sym-208505"></a>

## UAnimDatabase::GetAttributeData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 721 · prototype

```
UE_API void UAnimDatabase::GetAttributeData(const UE::AnimDatabase::FPoseAttributeDataView & OutAttributeData,const int32 SequenceIdx,const int32 FrameStart,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207087)

Комментарий исходника

```
Gets a number of frames of attribute data for a given sequence and frame range
```

<a id="sym-208506"></a>

## UAnimDatabase::GetPoseData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 728 · prototype

```
UE_API void UAnimDatabase::GetPoseData(const UE::AnimDatabase::FPoseDataView & OutPoseData,const int32 SequenceIdx,const int32 FrameStart,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes={}) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207088)

Комментарий исходника

```
Gets a number of frames of pose data for a given sequence and frame range
```

<a id="sym-208507"></a>

## UAnimDatabase::GetPoseSubsetData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 735 · prototype

```
UE_API void UAnimDatabase::GetPoseSubsetData(const UE::AnimDatabase::FPoseDataView & OutPoseData,const int32 SequenceIdx,const int32 FrameStart,const UE::Learning::FIndexSet BoneIndices,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes={}) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207089)

Комментарий исходника

```
Gets a number of frames of pose data for a given sequence and frame range, and a subset of bones
```

<a id="sym-208508"></a>

## UAnimDatabase::SampleRootTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 745 · prototype

```
UE_API FTransform UAnimDatabase::SampleRootTransform(const int32 SequenceIdx,const float SequenceTime) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207090)

Комментарий исходника

```
Samples the root transform for a given sequence and sequence time
```

<a id="sym-208509"></a>

## UAnimDatabase::SampleRootLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 748 · prototype

```
UE_API FVector UAnimDatabase::SampleRootLocation(const int32 SequenceIdx,const float SequenceTime) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207091)

Комментарий исходника

```
Samples the root location for a given sequence and sequence time
```

<a id="sym-208510"></a>

## UAnimDatabase::SampleRootRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 751 · prototype

```
UE_API FQuat4f UAnimDatabase::SampleRootRotation(const int32 SequenceIdx,const float SequenceTime) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207092)

Комментарий исходника

```
Samples the root rotation for a given sequence and sequence time
```

<a id="sym-208511"></a>

## UAnimDatabase::SampleRootDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 754 · prototype

```
UE_API FVector3f UAnimDatabase::SampleRootDirection(const int32 SequenceIdx,const float SequenceTime,const FVector3f ForwardVector=FVector3f (0.0f,1.0f,0.0f)) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207093)

Комментарий исходника

```
Samples the root direction for a given sequence and sequence time
```

<a id="sym-208512"></a>

## UAnimDatabase::SampleRootLinearVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 757 · prototype

```
UE_API FVector3f UAnimDatabase::SampleRootLinearVelocity(const int32 SequenceIdx,const float SequenceTime) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207094)

Комментарий исходника

```
Samples the root linear velocity for a given sequence and sequence time
```

<a id="sym-208513"></a>

## UAnimDatabase::SamplePoseRootData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 760 · prototype

```
UE_API void UAnimDatabase::SamplePoseRootData(const UE::AnimDatabase::FPoseRootDataView & OutPoseRootData,const TLearningArrayView<1,const int32> SequenceIndices,const TLearningArrayView<1,const float> SequenceTimes) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207096)

Комментарий исходника

```
Samples root data for the given sequences and times in those sequences
```

<a id="sym-208514"></a>

## UAnimDatabase::SamplePoseLocalBoneData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 766 · prototype

```
UE_API void UAnimDatabase::SamplePoseLocalBoneData(const UE::AnimDatabase::FPoseLocalBoneDataView & OutPoseLocalBoneData,const TLearningArrayView<1,const int32> SequenceIndices,const TLearningArrayView<1,const float> SequenceTimes) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207097)

Комментарий исходника

```
Samples local bone data for the given sequences and times in those sequences
```

<a id="sym-208515"></a>

## UAnimDatabase::SamplePoseLocalBoneSubsetData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 772 · prototype

```
UE_API void UAnimDatabase::SamplePoseLocalBoneSubsetData(const UE::AnimDatabase::FPoseLocalBoneDataView & OutPoseLocalBoneData,const TLearningArrayView<1,const int32> SequenceIndices,const TLearningArrayView<1,const float> SequenceTimes,const UE::Learning::FIndexSet BoneIndices) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207098)

Комментарий исходника

```
Samples local bone data for the given sequences and times in those sequences, and a subset of bones.
```

<a id="sym-208516"></a>

## UAnimDatabase::SampleCurveActiveData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 779 · prototype

```
UE_API void UAnimDatabase::SampleCurveActiveData(const TLearningArrayView<2,bool> OutCurveActive,const TLearningArrayView<1,const int32> SequenceIndices,const TLearningArrayView<1,const float> SequenceTimes,const TArrayView<const FName> CurveNames) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207101)

Комментарий исходника

```
Samples if curve are active for the given sequences and times in those sequences.
```

<a id="sym-208517"></a>

## UAnimDatabase::SampleCurveData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 786 · prototype

```
UE_API void UAnimDatabase::SampleCurveData(const TLearningArrayView<2,float> OutCurveValues,const TLearningArrayView<2,float> OutCurveVelocities,const TLearningArrayView<2,bool> OutCurveActive,const TLearningArrayView<1,const int32> SequenceIndices,const TLearningArrayView<1,const float> SequenceTimes,const TArrayView<const FName> CurveNames) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207102)

Комментарий исходника

```
Samples curve data for the given sequences and times in those sequences.
```

<a id="sym-208518"></a>

## UAnimDatabase::SampleAttributeData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 795 · prototype

```
UE_API void UAnimDatabase::SampleAttributeData(const UE::AnimDatabase::FPoseAttributeDataView & OutAttributeData,const TLearningArrayView<1,const int32> SequenceIndices,const TLearningArrayView<1,const float> SequenceTimes,const TLearningArrayView<1,const FAnimDatabaseFrameAttribute> FrameAttributes) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207095)

Комментарий исходника

```
Samples attribute data for the given sequences and times in those sequences.
```

<a id="sym-208519"></a>

## UAnimDatabase::SamplePoseData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 802 · prototype

```
UE_API void UAnimDatabase::SamplePoseData(const UE::AnimDatabase::FPoseDataView & OutPoseData,const TLearningArrayView<1,const int32> SequenceIndices,const TLearningArrayView<1,const float> SequenceTimes,const TLearningArrayView<1,const FAnimDatabaseFrameAttribute> FrameAttributes={}) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207099)

Комментарий исходника

```
Samples pose data for the given sequences and times in those sequences.
```

<a id="sym-208520"></a>

## UAnimDatabase::SamplePoseSubsetData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 809 · prototype

```
UE_API void UAnimDatabase::SamplePoseSubsetData(const UE::AnimDatabase::FPoseDataView & OutPoseData,const TLearningArrayView<1,const int32> SequenceIndices,const TLearningArrayView<1,const float> SequenceTimes,const UE::Learning::FIndexSet BoneIndices,const TLearningArrayView<1,const FAnimDatabaseFrameAttribute> FrameAttributes={}) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207100)

Комментарий исходника

```
Samples pose data for the given sequences and times in those sequences, for a subset of bones.
```

<a id="sym-208521"></a>

## UAnimDatabaseFunction::Run

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 841 · prototype

```
UE_API void UAnimDatabaseFunction::Run(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

Явное объявление · строки 841–841

```
841 Событие UAnimDatabaseFunction::Run допускает переопределение в Blueprint. Нативная точка реализации — Run_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0208.md#sym-207103)

<a id="sym-208522"></a>

## UAnimDatabaseLibrary::GetAnimSequenceAnimNotifyClasses

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 862 · prototype

```
UE_API void UAnimDatabaseLibrary::GetAnimSequenceAnimNotifyClasses(TArray<TSubclassOf<UAnimNotify>> & OutClasses,UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0208.md#sym-207104)

Комментарий исходника

```
Gets all the AnimNotify classes present in a given AnimSequence
```

<a id="sym-208523"></a>

## UAnimDatabaseLibrary::GetAnimSequenceAnimNotifyStateClasses

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 866 · prototype

```
UE_API void UAnimDatabaseLibrary::GetAnimSequenceAnimNotifyStateClasses(TArray<TSubclassOf<UAnimNotifyState>> & OutClasses,UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0208.md#sym-207105)

Комментарий исходника

```
Gets all the AnimNotifyState classes present in a given AnimSequence
```

<a id="sym-208524"></a>

## UAnimDatabaseLibrary::GetAnimSequenceAnimNotifyTimes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 870 · prototype

```
UE_API void UAnimDatabaseLibrary::GetAnimSequenceAnimNotifyTimes(TArray<float> & OutTimes,const TSubclassOf<UAnimNotify> & Class,UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0208.md#sym-207106)

Комментарий исходника

```
Gets the times of each AnimNotify of the given class, in the given sequence
```

<a id="sym-208525"></a>

## UAnimDatabaseLibrary::GetAnimSequenceAnimNotifyStateTimesAndDurations

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 874 · prototype

```
UE_API void UAnimDatabaseLibrary::GetAnimSequenceAnimNotifyStateTimesAndDurations(TArray<float> & OutTimes,TArray<float> & OutDurations,const TSubclassOf<UAnimNotifyState> & Class,UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0208.md#sym-207108)

Комментарий исходника

```
Gets the times and durations of each AnimNotifyState of the given class, in the given sequence
```

<a id="sym-208526"></a>

## UAnimDatabaseLibrary::SetAnimSequencePoseData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 877 · prototype

```
UE_API void UAnimDatabaseLibrary::SetAnimSequencePoseData(UAnimSequence * AnimSequence,TScriptInterface<IAnimationDataController> Controller,const int32 StartFrame,const UE::AnimDatabase::FPoseDataConstView & PoseData,const UE::Learning::FIndexSet UsedBones,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207110)

Комментарий исходника

```
Sets the pose data on a sequence using the given FPoseDataConstView
```

<a id="sym-208527"></a>

## UAnimDatabaseLibrary::AddAnimNotifiesToSequence

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 887 · prototype

```
UE_API void UAnimDatabaseLibrary::AddAnimNotifiesToSequence(UAnimSequence * AnimSequence,const FName TrackName,const TSubclassOf<UAnimNotify> & Class,const TArray<float> & Times)
```

[Разбор связанной реализации](symbols-0208.md#sym-207111)

Комментарий исходника

```
Adds AnimNotifies of the provided class to a sequence at the given times
```

<a id="sym-208528"></a>

## UAnimDatabaseLibrary::AddAnimNotifiesToSequenceArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 888 · prototype

```
UE_API void UAnimDatabaseLibrary::AddAnimNotifiesToSequenceArrayView(UAnimSequence * AnimSequence,const FName TrackName,const TSubclassOf<UAnimNotify> & Class,const TArrayView<const float> Times)
```

[Разбор связанной реализации](symbols-0208.md#sym-207112)

<a id="sym-208529"></a>

## UAnimDatabaseLibrary::AddAnimNotifyStatesToSequence

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 892 · prototype

```
UE_API void UAnimDatabaseLibrary::AddAnimNotifyStatesToSequence(UAnimSequence * AnimSequence,const FName TrackName,const TSubclassOf<UAnimNotifyState> & Class,const TArray<float> & Times,const TArray<float> & Durations)
```

[Разбор связанной реализации](symbols-0208.md#sym-207115)

Комментарий исходника

```
Adds AnimNotifyStates of the provided class to a sequence at the given times with the given durations
```

<a id="sym-208530"></a>

## UAnimDatabaseLibrary::AddAnimNotifyStatesToSequenceArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 893 · prototype

```
UE_API void UAnimDatabaseLibrary::AddAnimNotifyStatesToSequenceArrayView(UAnimSequence * AnimSequence,const FName TrackName,const TSubclassOf<UAnimNotifyState> & Class,const TArrayView<const float> Times,const TArrayView<const float> Durations)
```

[Разбор связанной реализации](symbols-0208.md#sym-207116)

<a id="sym-208531"></a>

## UAnimDatabaseLibrary::RemoveAllAnimNotifiesAndAnimNotifyStatesFromSequence

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 897 · prototype

```
UE_API void UAnimDatabaseLibrary::RemoveAllAnimNotifiesAndAnimNotifyStatesFromSequence(UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0208.md#sym-207114)

Комментарий исходника

```
Removes all AnimNotifies and AnimNotifyStates from a sequence
```

<a id="sym-208532"></a>

## UAnimDatabaseLibrary::EnableRootMotionAndForceRootLockOnSequences

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 901 · prototype

```
UE_API void UAnimDatabaseLibrary::EnableRootMotionAndForceRootLockOnSequences(const TArray<UAnimSequence * > & Sequences)
```

[Разбор связанной реализации](symbols-0208.md#sym-207118)

Комментарий исходника

```
Enables root motion and force root lock on the given animation sequences
```

<a id="sym-208533"></a>

## UAnimDatabaseLibrary::EnableRootMotionAndForceRootLockOnSequencesArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 902 · prototype

```
UE_API void UAnimDatabaseLibrary::EnableRootMotionAndForceRootLockOnSequencesArrayView(TConstArrayView<UAnimSequence * > Sequences)
```

[Разбор связанной реализации](symbols-0208.md#sym-207119)

<a id="sym-208534"></a>

## UAnimDatabaseLibrary::DatabaseRemoveNotifies

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 908 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseRemoveNotifies(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207120)

Комментарий исходника

```
Removes all AnimNotifies and AnimNotifyStates from the given frame ranges
```

<a id="sym-208535"></a>

## UAnimDatabaseLibrary::DatabaseExportNotifies

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 912 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseExportNotifies(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FFilePath & Path)
```

[Разбор связанной реализации](symbols-0208.md#sym-207121)

Комментарий исходника

```
Exports all AnimNotifies and AnimNotifyStates as JSON
```

<a id="sym-208536"></a>

## UAnimDatabaseLibrary::DatabaseImportNotifies

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 916 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseImportNotifies(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FFilePath & Path)
```

[Разбор связанной реализации](symbols-0208.md#sym-207123)

Комментарий исходника

```
Imports AnimNotifies and AnimNotifyStates from a JSON file
```

<a id="sym-208537"></a>

## UAnimDatabaseLibrary::DatabaseExportAsBVH

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 922 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseExportAsBVH(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FDirectoryPath & Path,const bool bAddRootAxesChangeRotation=true,const EAnimDatabaseRotationOrder RotationOrder=EAnimDatabaseRotationOrder::XYZ)
```

[Разбор связанной реализации](symbols-0208.md#sym-207125)

Комментарий исходника

```
Exports the given frame ranges in the database as BVH files into the provided directory
```

<a id="sym-208538"></a>

## UAnimDatabaseLibrary::DatabaseImportFromBVH

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 926 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseImportFromBVH(UAnimDatabase * Database,const FDirectoryPath & ImportPath,const FDirectoryPath & AssetPath,const bool bRemoveRootAxesChangeRotation=true,const bool bAddToDatabase=true,const bool bIgnoreMirrored=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207127)

Комментарий исходника

```
Imports all the BVH files from the given ImportPath directory into the AssetPath directory and adds them to the database
```

<a id="sym-208539"></a>

## UAnimDatabaseLibrary::DatabaseExportAsAnimSequences

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 930 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseExportAsAnimSequences(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FDirectoryPath & Path,const FString & AssetNameFormatString,const bool bExportMirrored,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207128)

Комментарий исходника

```
Exports the given frame ranges in the database as AnimSequences into the provided path
```

<a id="sym-208540"></a>

## UAnimDatabaseLibrary::DatabaseExportRootMotion

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 934 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseExportRootMotion(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FFilePath & Path)
```

[Разбор связанной реализации](symbols-0208.md#sym-207129)

Комментарий исходника

```
Exports the root motion of given frame ranges in the database as a JSON file
```

<a id="sym-208541"></a>

## UAnimDatabaseLibrary::DatabaseAddCurve

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 940 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddCurve(UAnimDatabase * Database,const FName CurveName,const FAnimDatabaseFrameAttribute & FloatFrameAttribute,const FLinearColor Color=FLinearColor::Red,const bool bSparseKeys=false,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207130)

Комментарий исходника

```
Write the provided float frame attribute back to the animations in the database with the given curve name
```

<a id="sym-208542"></a>

## UAnimDatabaseLibrary::DatabaseAddCurves

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 944 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddCurves(UAnimDatabase * Database,const TArray<FName> & CurveNames,const TArray<FAnimDatabaseFrameAttribute> & FloatFrameAttributes,const TArray<FLinearColor> & Colors,const bool bSparseKeys=false,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207131)

Комментарий исходника

```
Write the provided float frame attributes back to the animations in the database with the given curve names
```

<a id="sym-208543"></a>

## UAnimDatabaseLibrary::DatabaseAddCurvesFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 945 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddCurvesFromArrayViews(UAnimDatabase * Database,const TArrayView<const FName> CurveNames,const TArrayView<const FAnimDatabaseFrameAttribute> FloatFrameAttributes,const TArrayView<const FLinearColor> Colors,const bool bSparseKeys=false,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207132)

<a id="sym-208544"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotify

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 951 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotify(UAnimDatabase * Database,const FName AnimNotifyTrackName,const TSubclassOf<UAnimNotify> Class,const FAnimDatabaseFrames & Frames,const FLinearColor Color=FLinearColor::Red,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207145)

Комментарий исходника

```
Create AnimNotifies at the provided Frames in the database using the given track name and class
```

<a id="sym-208545"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifies

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 955 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifies(UAnimDatabase * Database,const TArray<FName> & AnimNotifyTrackNames,const TArray<TSubclassOf<UAnimNotify>> & Classes,const TArray<FAnimDatabaseFrames> & Frames,const TArray<FLinearColor> & Colors,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207146)

Комментарий исходника

```
Create AnimNotifies at the provided Frames in the database using the given track names and classes
```

<a id="sym-208546"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifiesFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 956 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifiesFromArrayViews(UAnimDatabase * Database,const TArrayView<const FName> AnimNotifyTrackNames,const TArrayView<const TSubclassOf<UAnimNotify>> Classes,const TArrayView<const FAnimDatabaseFrames> Frames,const TArrayView<const FLinearColor> Colors,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207147)

<a id="sym-208547"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifyObject

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 960 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifyObject(UAnimDatabase * Database,const FName & TrackName,UAnimNotify * AnimNotify,const FAnimDatabaseFrames & Frames,const FLinearColor Color=FLinearColor::Red,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207137)

Комментарий исходника

```
Create AnimNotifies at the provided Frames from a duplicate of the given AnimNotify
```

<a id="sym-208548"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifyObjects

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 964 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifyObjects(UAnimDatabase * Database,const TArray<FName> & AnimNotifyTrackNames,const TArray<UAnimNotify * > & AnimNotifies,const TArray<FAnimDatabaseFrames> & Frames,const TArray<FLinearColor> & Colors,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207138)

Комментарий исходника

```
Create AnimNotifies at the provided Frames in the database using the given track names and duplicates of the given AnimNotifies
```

<a id="sym-208549"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifyObjectsFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 965 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifyObjectsFromArrayViews(UAnimDatabase * Database,const TArrayView<const FName> AnimNotifyTrackNames,const TArrayView<UAnimNotify * const> AnimNotifies,const TArrayView<const FAnimDatabaseFrames> Frames,const TArrayView<const FLinearColor> Colors,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207139)

<a id="sym-208550"></a>

## UAnimDatabaseLibrary::DatabaseRemoveAnimNotifiesFromTrack

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 969 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseRemoveAnimNotifiesFromTrack(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName AnimNotifyTrackName,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207149)

Комментарий исходника

```
Remove all the anim notifies on a given track
```

<a id="sym-208551"></a>

## UAnimDatabaseLibrary::DatabaseRemoveAnimNotifiesFromTracks

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 973 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseRemoveAnimNotifiesFromTracks(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & AnimNotifyTrackNames,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207150)

Комментарий исходника

```
Remove all the anim notifies from the given tracks
```

<a id="sym-208552"></a>

## UAnimDatabaseLibrary::DatabaseRemoveAnimNotifiesFromTracksArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 974 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseRemoveAnimNotifiesFromTracksArrayView(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> AnimNotifyTrackNames,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207151)

<a id="sym-208553"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifyState

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 980 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifyState(UAnimDatabase * Database,const FName AnimNotifyStateTrackName,const TSubclassOf<UAnimNotifyState> Class,const FAnimDatabaseFrameRanges & FrameRanges,const FLinearColor Color=FLinearColor::Red,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207133)

Комментарий исходника

```
Create AnimNotifyStates at the provided FrameRanges in the database using the given track name and class
```

<a id="sym-208554"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifyStates

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 984 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifyStates(UAnimDatabase * Database,const TArray<FName> & AnimNotifyStateTrackNames,const TArray<TSubclassOf<UAnimNotifyState>> & Classes,const TArray<FAnimDatabaseFrameRanges> & FrameRanges,const TArray<FLinearColor> & Colors,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207134)

Комментарий исходника

```
Create AnimNotifyStates at the provided FrameRanges in the database using the given track names and classes
```

<a id="sym-208555"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifyStatesFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 985 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifyStatesFromArrayViews(UAnimDatabase * Database,const TArrayView<const FName> AnimNotifyStateTrackNames,const TArrayView<const TSubclassOf<UAnimNotifyState>> Classes,const TArrayView<const FAnimDatabaseFrameRanges> FrameRanges,const TArrayView<const FLinearColor> Colors,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207135)

<a id="sym-208556"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifyStateObject

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 989 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifyStateObject(UAnimDatabase * Database,const FName TrackName,UAnimNotifyState * AnimNotifyState,const FAnimDatabaseFrameRanges & FrameRanges,const FLinearColor Color=FLinearColor::Red,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207141)

Комментарий исходника

```
Create AnimNotifyStates at the provided FrameRanges from a duplicate of the given AnimNotifyState
```

<a id="sym-208557"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifyStateObjects

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 993 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifyStateObjects(UAnimDatabase * Database,const TArray<FName> & AnimNotifyStateTrackNames,const TArray<UAnimNotifyState * > & AnimNotifyStates,const TArray<FAnimDatabaseFrameRanges> & FrameRanges,const TArray<FLinearColor> & Colors,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207142)

Комментарий исходника

```
Create AnimNotifyStates at the provided FrameRanges in the database using the given track names and duplicates of the given AnimNotifyStates
```

<a id="sym-208558"></a>

## UAnimDatabaseLibrary::DatabaseAddAnimNotifyStateObjectsFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 994 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddAnimNotifyStateObjectsFromArrayViews(UAnimDatabase * Database,const TArrayView<const FName> AnimNotifyStateTrackNames,const TArrayView<UAnimNotifyState * const> AnimNotifyStates,const TArrayView<const FAnimDatabaseFrameRanges> FrameRanges,const TArrayView<const FLinearColor> Colors,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207143)

<a id="sym-208559"></a>

## UAnimDatabaseLibrary::DatabaseAddSyncMarker

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1000 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddSyncMarker(UAnimDatabase * Database,const FName SyncMarkerTrackName,const FName SyncMarkerName,const FAnimDatabaseFrames & Frames,const FLinearColor Color=FLinearColor::Red,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207154)

Комментарий исходника

```
Create SyncMarkers at the provided Frames in the database using the given track name and sync marker name
```

<a id="sym-208560"></a>

## UAnimDatabaseLibrary::DatabaseAddSyncMarkers

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1004 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddSyncMarkers(UAnimDatabase * Database,const TArray<FName> & SyncMarkerTrackNames,const TArray<FName> & SyncMarkerNames,const TArray<FAnimDatabaseFrames> & Frames,const TArray<FLinearColor> & Colors,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207155)

Комментарий исходника

```
Create SyncMarkers at the provided Frames in the database using the given track names and sync marker names
```

<a id="sym-208561"></a>

## UAnimDatabaseLibrary::DatabaseAddSyncMarkersFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1005 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseAddSyncMarkersFromArrayViews(UAnimDatabase * Database,const TArrayView<const FName> SyncMarkerTrackNames,const TArrayView<const FName> SyncMarkerNames,const TArrayView<const FAnimDatabaseFrames> Frames,const TArrayView<const FLinearColor> Colors,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207156)

<a id="sym-208562"></a>

## UAnimDatabaseLibrary::DatabaseRemoveSyncMarkerFromTrack

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1009 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseRemoveSyncMarkerFromTrack(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName SyncMarkerTrackName,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207158)

Комментарий исходника

```
Remove all the sync markers on a given track
```

<a id="sym-208563"></a>

## UAnimDatabaseLibrary::DatabaseRemoveSyncMarkerFromTracks

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1013 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseRemoveSyncMarkerFromTracks(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & SyncMarkerTrackNames,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207159)

Комментарий исходника

```
Remove all the sync markers from the given tracks
```

<a id="sym-208564"></a>

## UAnimDatabaseLibrary::DatabaseRemoveSyncMarkerFromTracksArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1014 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseRemoveSyncMarkerFromTracksArrayView(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> SyncMarkerTrackNames,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207160)

<a id="sym-208565"></a>

## UAnimDatabaseLibrary::DatabaseSetLocalBoneTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1020 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseSetLocalBoneTransform(UAnimDatabase * Database,const FName BoneName,const FAnimDatabaseFrameAttribute & TransformFrameAttribute,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207163)

Комментарий исходника

```
Set the given bone's local transform in the database at the given transform frame attribute
```

<a id="sym-208566"></a>

## UAnimDatabaseLibrary::DatabaseSetLocalBoneTransforms

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1024 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseSetLocalBoneTransforms(UAnimDatabase * Database,const TArray<FName> & BoneNames,const TArray<FAnimDatabaseFrameAttribute> & TransformFrameAttributes,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207164)

Комментарий исходника

```
Set the given bones' local transforms in the database at the given transform frame attributes
```

<a id="sym-208567"></a>

## UAnimDatabaseLibrary::DatabaseSetLocalBoneTransformsFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1025 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseSetLocalBoneTransformsFromArrayViews(UAnimDatabase * Database,const TArrayView<const FName> BoneNames,const TArrayView<const FAnimDatabaseFrameAttribute> TransformFrameAttributes,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207165)

<a id="sym-208568"></a>

## UAnimDatabaseLibrary::DatabaseSetGlobalBoneTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1029 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseSetGlobalBoneTransform(UAnimDatabase * Database,const FName BoneName,const FAnimDatabaseFrameAttribute & TransformFrameAttribute,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207166)

Комментарий исходника

```
Set the given bone's global transform in the database at the given transform frame attribute
```

<a id="sym-208569"></a>

## UAnimDatabaseLibrary::DatabaseSetGlobalBoneTransforms

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1033 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseSetGlobalBoneTransforms(UAnimDatabase * Database,const TArray<FName> & BoneNames,const TArray<FAnimDatabaseFrameAttribute> & TransformFrameAttributes,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207167)

Комментарий исходника

```
Set the given bones' global transforms in the database at the given transform frame attributes
```

<a id="sym-208570"></a>

## UAnimDatabaseLibrary::DatabaseSetGlobalBoneTransformsFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1034 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseSetGlobalBoneTransformsFromArrayViews(UAnimDatabase * Database,const TArrayView<const FName> BoneNames,const TArrayView<const FAnimDatabaseFrameAttribute> TransformFrameAttributes,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207168)

<a id="sym-208571"></a>

## UAnimDatabaseLibrary::DatabaseResetBoneTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1038 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseResetBoneTransform(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207169)

Комментарий исходника

```
Set the given bone's local transforms in the database to the reference pose
```

<a id="sym-208572"></a>

## UAnimDatabaseLibrary::DatabaseResetBoneTransforms

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1042 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseResetBoneTransforms(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & BoneNames,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207170)

Комментарий исходника

```
Set the given bones' local transforms in the database to the reference pose
```

<a id="sym-208573"></a>

## UAnimDatabaseLibrary::DatabaseResetBoneTransformsFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1043 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseResetBoneTransformsFromArrayViews(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> BoneNames,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207171)

<a id="sym-208574"></a>

## UAnimDatabaseLibrary::DatabaseStripUnusedBoneTracks

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1049 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseStripUnusedBoneTracks(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207172)

Комментарий исходника

```
Strips unused bone tracks from the data to reduce the file size on disk
```

<a id="sym-208575"></a>

## UAnimDatabaseLibrary::DatabaseModifyPoseData

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1052 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseModifyPoseData(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TFunctionRef<void (const UE::AnimDatabase::FPoseDataView & InOutPoseData)> Function,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207174)

Комментарий исходника

```
Uses the provided function to modify the database pose data
```

<a id="sym-208576"></a>

## UAnimDatabaseLibrary::DatabaseMakeLooped

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1056 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseMakeLooped(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float StartEndRatio,const float BlendInTime,const float BlendOutTime,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207176)

Комментарий исходника

```
Makes the given ranges looped in the database
```

<a id="sym-208577"></a>

## UAnimDatabaseLibrary::DatabasePatchRanges

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1060 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabasePatchRanges(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const bool bApplyToRoot,const TArray<int32> & BoneIndices,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207178)

Комментарий исходника

```
Patches the given ranges for the provided bones with a simple interpolation
```

<a id="sym-208578"></a>

## UAnimDatabaseLibrary::DatabaseSetToReferencePose

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1064 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseSetToReferencePose(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const bool bApplyToRoot,const TArray<int32> & IgnoreBoneIndices,const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207180)

Комментарий исходника

```
Sets the given ranges to the reference pose, with the exception of the provided IgnoreBoneIndices
```

<a id="sym-208579"></a>

## UAnimDatabaseLibrary::DatabaseRemoveFootGroundPenetration

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1068 · prototype

```
UE_API void UAnimDatabaseLibrary::DatabaseRemoveFootGroundPenetration(UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName LeftToeBone,const FName RightToeBone,const float ToeBoneLength,const float PelvisHeightAdjustment=-1.0f,const FVector LeftKneeSideVector=FVector (0.0f,0.0f,+1.0f),const FVector RightKneeSideVector=FVector (0.0f,0.0f,+1.0f),const FVector LeftToeForwardVector=FVector (-1.0f,0.0f,0.0f),const FVector RightToeForwardVector=FVector (-1.0f,0.0f,0.0f),const bool bShouldTransact=false)
```

[Разбор связанной реализации](symbols-0208.md#sym-207182)

Комментарий исходника

```
Removes foot ground penetration in the database
```

<a id="sym-208580"></a>

## UAnimDatabaseLibrary::LoadAllBlueprintAssetsOfClass

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1073 · prototype

```
void UAnimDatabaseLibrary::LoadAllBlueprintAssetsOfClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0208.md#sym-207122)

Комментарий исходника

```
Loads into memory all the blueprint assets of a given class.
```

<a id="sym-208581"></a>

## UAnimDatabaseFunction_StripUnusedBoneTracks::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1088 · prototype

```
UE_API void UAnimDatabaseFunction_StripUnusedBoneTracks::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207184)

<a id="sym-208582"></a>

## UAnimDatabaseFunction_ExportBVH::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1117 · prototype

```
UE_API void UAnimDatabaseFunction_ExportBVH::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207185)

<a id="sym-208583"></a>

## UAnimDatabaseFunction_ImportBVH::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1154 · prototype

```
UE_API void UAnimDatabaseFunction_ImportBVH::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207186)

<a id="sym-208584"></a>

## UAnimDatabaseFunction_ExportNotifies::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1179 · prototype

```
UE_API void UAnimDatabaseFunction_ExportNotifies::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207187)

<a id="sym-208585"></a>

## UAnimDatabaseFunction_ImportNotifies::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1200 · prototype

```
UE_API void UAnimDatabaseFunction_ImportNotifies::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207188)

<a id="sym-208586"></a>

## UAnimDatabaseFunction_RemoveNotifies::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1215 · prototype

```
UE_API void UAnimDatabaseFunction_RemoveNotifies::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207189)

<a id="sym-208587"></a>

## UAnimDatabaseFunction_UpdateIKBones::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1268 · prototype

```
UE_API void UAnimDatabaseFunction_UpdateIKBones::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207190)

<a id="sym-208588"></a>

## UAnimDatabaseFunction_SetRootFromLookAt::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1351 · prototype

```
UE_API void UAnimDatabaseFunction_SetRootFromLookAt::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207191)

<a id="sym-208589"></a>

## UAnimDatabaseFunction_SetRootFromPelvis::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1388 · prototype

```
UE_API void UAnimDatabaseFunction_SetRootFromPelvis::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207192)

<a id="sym-208590"></a>

## UAnimDatabaseFunction_BakeRootMotionIntoPelvis::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1415 · prototype

```
UE_API void UAnimDatabaseFunction_BakeRootMotionIntoPelvis::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207193)

<a id="sym-208591"></a>

## UAnimDatabaseFunction_MakeRootStartAtOrigin::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1439 · prototype

```
UE_API void UAnimDatabaseFunction_MakeRootStartAtOrigin::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207194)

<a id="sym-208592"></a>

## UAnimDatabaseFunction_ExportToAnimSequences::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1469 · prototype

```
UE_API void UAnimDatabaseFunction_ExportToAnimSequences::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207195)

<a id="sym-208593"></a>

## UAnimDatabaseFunction_ExportRootMotion::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1498 · prototype

```
UE_API void UAnimDatabaseFunction_ExportRootMotion::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207196)

<a id="sym-208594"></a>

## UAnimDatabaseFunction_MakeLooped::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1528 · prototype

```
UE_API void UAnimDatabaseFunction_MakeLooped::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207197)

<a id="sym-208595"></a>

## UAnimDatabaseFunction_PatchBones::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1558 · prototype

```
UE_API void UAnimDatabaseFunction_PatchBones::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207198)

<a id="sym-208596"></a>

## UAnimDatabaseFunction_SetToReferencePose::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1585 · prototype

```
UE_API void UAnimDatabaseFunction_SetToReferencePose::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207199)

<a id="sym-208597"></a>

## UAnimDatabaseFunction_BoneApplyTransform::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1615 · prototype

```
UE_API void UAnimDatabaseFunction_BoneApplyTransform::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207200)

<a id="sym-208598"></a>

## UAnimDatabaseFunction_AddAnimNotifyState::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1645 · prototype

```
UE_API void UAnimDatabaseFunction_AddAnimNotifyState::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207201)

<a id="sym-208599"></a>

## UAnimDatabaseFunction_Sequence::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1669 · prototype

```
UE_API void UAnimDatabaseFunction_Sequence::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207202)

<a id="sym-208600"></a>

## UAnimDatabaseFunction_AddAnimNotifyAtFrames::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1702 · prototype

```
UE_API void UAnimDatabaseFunction_AddAnimNotifyAtFrames::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207203)

<a id="sym-208601"></a>

## UAnimDatabaseFunction_AddAnimNotifyStateAtFrameRanges::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1735 · prototype

```
UE_API void UAnimDatabaseFunction_AddAnimNotifyStateAtFrameRanges::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207204)

<a id="sym-208602"></a>

## UAnimDatabaseFunction_AddCurveFromFrameAttribute::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1768 · prototype

```
UE_API void UAnimDatabaseFunction_AddCurveFromFrameAttribute::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207205)

<a id="sym-208603"></a>

## UAnimDatabaseFunction_ProcessContacts::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 1959 · prototype

```
UE_API void UAnimDatabaseFunction_ProcessContacts::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207206)

<a id="sym-208604"></a>

## UAnimDatabaseFunction_ProcessPhaseCurves::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2051 · prototype

```
UE_API void UAnimDatabaseFunction_ProcessPhaseCurves::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207213)

<a id="sym-208605"></a>

## UAnimDatabaseFunction_SetBoneLocalTransformFromFrameAttribute::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2079 · prototype

```
UE_API void UAnimDatabaseFunction_SetBoneLocalTransformFromFrameAttribute::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207214)

<a id="sym-208606"></a>

## UAnimDatabaseFunction_SetBoneGlobalTransformFromFrameAttribute::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2106 · prototype

```
UE_API void UAnimDatabaseFunction_SetBoneGlobalTransformFromFrameAttribute::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207215)

<a id="sym-208607"></a>

## UAnimDatabaseFunction_CopyBones::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2144 · prototype

```
UE_API void UAnimDatabaseFunction_CopyBones::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207216)

<a id="sym-208608"></a>

## UAnimDatabaseFunction_ResetBones::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2168 · prototype

```
UE_API void UAnimDatabaseFunction_ResetBones::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207217)

<a id="sym-208609"></a>

## UAnimDatabaseFunction_SetBoneToRootTransformAtFrames::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2195 · prototype

```
UE_API void UAnimDatabaseFunction_SetBoneToRootTransformAtFrames::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207218)

<a id="sym-208610"></a>

## UAnimDatabaseFunction_AdjustNeckRotation::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2244 · prototype

```
UE_API void UAnimDatabaseFunction_AdjustNeckRotation::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207219)

<a id="sym-208611"></a>

## UAnimDatabaseFunction_RemoveFootGroundPenetration::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2297 · prototype

```
UE_API void UAnimDatabaseFunction_RemoveFootGroundPenetration::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207220)

<a id="sym-208612"></a>

## UAnimDatabaseFunction_Statistics::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2322 · prototype

```
UE_API void UAnimDatabaseFunction_Statistics::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207221)

<a id="sym-208613"></a>

## UAnimDatabaseFunction_SpeedStatistics::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2373 · prototype

```
UE_API void UAnimDatabaseFunction_SpeedStatistics::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207222)

<a id="sym-208614"></a>

## UAnimDatabaseFunction_TransitionStatistics::Run_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2436 · prototype

```
UE_API void UAnimDatabaseFunction_TransitionStatistics::Run_Implementation(UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0208.md#sym-207223)

<a id="sym-208615"></a>

## UAnimDatabaseDebugDraw::InitializeDrawDebug

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2457 · prototype

```
UE_API void UAnimDatabaseDebugDraw::InitializeDrawDebug(const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges)
```

Явное объявление · строки 2457–2457

```
2457 Событие UAnimDatabaseDebugDraw::InitializeDrawDebug допускает переопределение в Blueprint. Нативная точка реализации — InitializeDrawDebug_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0208.md#sym-207035)

<a id="sym-208616"></a>

## UAnimDatabaseDebugDraw::DrawDebug

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2463 · prototype

```
UE_API void UAnimDatabaseDebugDraw::DrawDebug(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

Явное объявление · строки 2463–2463

```
2463 Событие UAnimDatabaseDebugDraw::DrawDebug допускает переопределение в Blueprint. Нативная точка реализации — DrawDebug_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0208.md#sym-207036)

<a id="sym-208617"></a>

## UAnimDatabaseDebugDraw_Attributes::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2504 · prototype

```
void UAnimDatabaseDebugDraw_Attributes::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

[Разбор связанной реализации](symbols-0208.md#sym-207224)

<a id="sym-208618"></a>

## UAnimDatabaseDebugDraw_ContactCurves::InitializeDrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2565 · prototype

```
void UAnimDatabaseDebugDraw_ContactCurves::InitializeDrawDebug_Implementation(const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207225)

<a id="sym-208619"></a>

## UAnimDatabaseDebugDraw_ContactCurves::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2567 · prototype

```
void UAnimDatabaseDebugDraw_ContactCurves::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

[Разбор связанной реализации](symbols-0208.md#sym-207226)

<a id="sym-208620"></a>

## UAnimDatabaseDebugDraw_ContactThresholds::InitializeDrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2662 · prototype

```
void UAnimDatabaseDebugDraw_ContactThresholds::InitializeDrawDebug_Implementation(const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207227)

<a id="sym-208621"></a>

## UAnimDatabaseDebugDraw_ContactThresholds::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2664 · prototype

```
void UAnimDatabaseDebugDraw_ContactThresholds::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

[Разбор связанной реализации](symbols-0208.md#sym-207228)

<a id="sym-208622"></a>

## UAnimDatabaseDebugDraw_Multi::InitializeDrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2702 · prototype

```
void UAnimDatabaseDebugDraw_Multi::InitializeDrawDebug_Implementation(const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207229)

<a id="sym-208623"></a>

## UAnimDatabaseDebugDraw_Multi::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2704 · prototype

```
void UAnimDatabaseDebugDraw_Multi::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

[Разбор связанной реализации](symbols-0208.md#sym-207230)

<a id="sym-208624"></a>

## UAnimDatabaseDebugDraw_RootOrientation::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2749 · prototype

```
void UAnimDatabaseDebugDraw_RootOrientation::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

[Разбор связанной реализации](symbols-0208.md#sym-207231)

<a id="sym-208625"></a>

## UAnimDatabaseDebugDraw_MovementDirection::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2806 · prototype

```
void UAnimDatabaseDebugDraw_MovementDirection::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

[Разбор связанной реализации](symbols-0208.md#sym-207232)

<a id="sym-208626"></a>

## UAnimDatabaseDebugDraw_BoneTransform::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2855 · prototype

```
void UAnimDatabaseDebugDraw_BoneTransform::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

[Разбор связанной реализации](symbols-0208.md#sym-207233)

<a id="sym-208627"></a>

## UAnimDatabaseDebugDraw_BoneAttachment::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2921 · prototype

```
void UAnimDatabaseDebugDraw_BoneAttachment::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

[Разбор связанной реализации](symbols-0208.md#sym-207234)

<a id="sym-208628"></a>

## UAnimDatabaseDebugDraw_RootVelocity::InitializeDrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2970 · prototype

```
void UAnimDatabaseDebugDraw_RootVelocity::InitializeDrawDebug_Implementation(const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207235)

<a id="sym-208629"></a>

## UAnimDatabaseDebugDraw_RootVelocity::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 2972 · prototype

```
void UAnimDatabaseDebugDraw_RootVelocity::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

[Разбор связанной реализации](symbols-0208.md#sym-207236)

<a id="sym-208630"></a>

## UAnimDatabaseDebugDraw_ChairOnAttach::InitializeDrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 3019 · prototype

```
void UAnimDatabaseDebugDraw_ChairOnAttach::InitializeDrawDebug_Implementation(const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207237)

<a id="sym-208631"></a>

## UAnimDatabaseDebugDraw_ChairOnAttach::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabase.h, строка 3021 · prototype

```
void UAnimDatabaseDebugDraw_ChairOnAttach::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor)
```

[Разбор связанной реализации](symbols-0208.md#sym-207238)

<a id="sym-208632"></a>

## FAnimDatabaseFrameAttribute::IsValid

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 73 · prototype

```
UE_API bool FAnimDatabaseFrameAttribute::IsValid() const
```

[Разбор связанной реализации](symbols-0208.md#sym-207241)

Комментарий исходника

```
Checks if the given FrameAttribute is valid (i.e. the shared pointer is not null)
```

<a id="sym-208633"></a>

## FAnimDatabaseFrameAttribute::GetAsBool

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 76 · prototype

```
UE_API bool FAnimDatabaseFrameAttribute::GetAsBool(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207242)

Комментарий исходника

```
Returns the attribute data at the given frame as a Bool. Assumes the Attribute Type is correct.
```

<a id="sym-208634"></a>

## FAnimDatabaseFrameAttribute::GetAsFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 79 · prototype

```
UE_API float FAnimDatabaseFrameAttribute::GetAsFloat(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207243)

Комментарий исходника

```
Returns the attribute data at the given frame as a float. Assumes the Attribute Type is correct.
```

<a id="sym-208635"></a>

## FAnimDatabaseFrameAttribute::GetAsEvent

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 82 · prototype

```
UE_API void FAnimDatabaseFrameAttribute::GetAsEvent(bool & bOutTimeUntilEventKnown,float & OutTimeUntilEvent,const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207244)

Комментарий исходника

```
Returns the attribute data at the given frame as an event. Assumes the Attribute Type is correct.
```

<a id="sym-208636"></a>

## FAnimDatabaseFrameAttribute::GetAsLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 85 · prototype

```
UE_API FVector3f FAnimDatabaseFrameAttribute::GetAsLocation(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207245)

Комментарий исходника

```
Returns the attribute data at the given frame as a location. Assumes the Attribute Type is correct.
```

<a id="sym-208637"></a>

## FAnimDatabaseFrameAttribute::GetAsScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 88 · prototype

```
UE_API FVector3f FAnimDatabaseFrameAttribute::GetAsScale(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207246)

Комментарий исходника

```
Returns the attribute data at the given frame as a scale. Assumes the Attribute Type is correct.
```

<a id="sym-208638"></a>

## FAnimDatabaseFrameAttribute::GetAsVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 91 · prototype

```
UE_API FVector3f FAnimDatabaseFrameAttribute::GetAsVelocity(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207247)

Комментарий исходника

```
Returns the attribute data at the given frame as a velocity. Assumes the Attribute Type is correct.
```

<a id="sym-208639"></a>

## FAnimDatabaseFrameAttribute::GetAsDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 94 · prototype

```
UE_API FVector3f FAnimDatabaseFrameAttribute::GetAsDirection(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207248)

Комментарий исходника

```
Returns the attribute data at the given frame as a direction. Assumes the Attribute Type is correct.
```

<a id="sym-208640"></a>

## FAnimDatabaseFrameAttribute::GetAsRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 97 · prototype

```
UE_API FQuat4f FAnimDatabaseFrameAttribute::GetAsRotation(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207249)

Комментарий исходника

```
Returns the attribute data at the given frame as a rotation. Assumes the Attribute Type is correct.
```

<a id="sym-208641"></a>

## FAnimDatabaseFrameAttribute::GetAsTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 100 · prototype

```
UE_API FTransform3f FAnimDatabaseFrameAttribute::GetAsTransform(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207250)

Комментарий исходника

```
Returns the attribute data at the given frame as a transform. Assumes the Attribute Type is correct.
```

<a id="sym-208642"></a>

## FAnimDatabaseFrameAttribute::GetAsLocationDouble

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 103 · prototype

```
UE_API FVector FAnimDatabaseFrameAttribute::GetAsLocationDouble(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207251)

Комментарий исходника

```
Returns the attribute data at the given frame as a double-precision location. Assumes the Attribute Type is correct.
```

<a id="sym-208643"></a>

## FAnimDatabaseFrameAttribute::GetAsScaleDouble

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 106 · prototype

```
UE_API FVector FAnimDatabaseFrameAttribute::GetAsScaleDouble(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207252)

Комментарий исходника

```
Returns the attribute data at the given frame as a double-precision scale. Assumes the Attribute Type is correct.
```

<a id="sym-208644"></a>

## FAnimDatabaseFrameAttribute::GetAsVelocityDouble

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 109 · prototype

```
UE_API FVector FAnimDatabaseFrameAttribute::GetAsVelocityDouble(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207253)

Комментарий исходника

```
Returns the attribute data at the given frame as a double-precision velocity. Assumes the Attribute Type is correct.
```

<a id="sym-208645"></a>

## FAnimDatabaseFrameAttribute::GetAsDirectionDouble

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 112 · prototype

```
UE_API FVector FAnimDatabaseFrameAttribute::GetAsDirectionDouble(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207254)

Комментарий исходника

```
Returns the attribute data at the given frame as a double-precision direction. Assumes the Attribute Type is correct.
```

<a id="sym-208646"></a>

## FAnimDatabaseFrameAttribute::GetAsRotationDouble

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 115 · prototype

```
UE_API FQuat FAnimDatabaseFrameAttribute::GetAsRotationDouble(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207255)

Комментарий исходника

```
Returns the attribute data at the given frame as a double-precision rotation. Assumes the Attribute Type is correct.
```

<a id="sym-208647"></a>

## FAnimDatabaseFrameAttribute::GetAsTransformDouble

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 118 · prototype

```
UE_API FTransform FAnimDatabaseFrameAttribute::GetAsTransformDouble(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207256)

Комментарий исходника

```
Returns the attribute data at the given frame as a double-precision transform. Assumes the Attribute Type is correct.
```

<a id="sym-208648"></a>

## FAnimDatabaseFrameAttribute::GetAsAngleDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 121 · prototype

```
UE_API float FAnimDatabaseFrameAttribute::GetAsAngleDegrees(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207257)

Комментарий исходника

```
Returns the attribute data at the given frame as an angle in degrees. Assumes the Attribute Type is correct.
```

<a id="sym-208649"></a>

## FAnimDatabaseFrameAttribute::GetAsAngleRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 124 · prototype

```
UE_API float FAnimDatabaseFrameAttribute::GetAsAngleRadians(const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0208.md#sym-207258)

Комментарий исходника

```
Returns the attribute data at the given frame as an angle in radians. Assumes the Attribute Type is correct.
```

<a id="sym-208650"></a>

## FAnimDatabaseFrameAttribute::Serialize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 127 · prototype

```
UE_API bool FAnimDatabaseFrameAttribute::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0208.md#sym-207259)

Комментарий исходника

```
Custom Serialization
```

<a id="sym-208651"></a>

## operator ==

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 138 · prototype

```
UE_API bool operator ==(const FAnimDatabaseFrameAttribute & Lhs,const FAnimDatabaseFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0208.md#sym-207260)

<a id="sym-208652"></a>

## UAnimDatabaseFrameAttributeLibrary::AttributeTypeSize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 160 · prototype

```
UE_API int32 UAnimDatabaseFrameAttributeLibrary::AttributeTypeSize(const EAnimDatabaseAttributeType Type)
```

[Разбор связанной реализации](symbols-0208.md#sym-207262)

Комментарий исходника

```
Gets the size (number of channels in the FrameAttribute) for a given type
```

<a id="sym-208653"></a>

## UAnimDatabaseFrameAttributeLibrary::AttributeTypeName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 164 · prototype

```
UE_API FString UAnimDatabaseFrameAttributeLibrary::AttributeTypeName(const EAnimDatabaseAttributeType Type)
```

[Разбор связанной реализации](symbols-0208.md#sym-207263)

Комментарий исходника

```
Gets the name for a given type
```

<a id="sym-208654"></a>

## UAnimDatabaseFrameAttributeLibrary::AttributeTypeNameInternal

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 165 · prototype

```
UE_API const TCHAR * UAnimDatabaseFrameAttributeLibrary::AttributeTypeNameInternal(const EAnimDatabaseAttributeType Type)
```

[Разбор связанной реализации](symbols-0208.md#sym-207264)

<a id="sym-208655"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRanges

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 169 · prototype

```
UE_API FAnimDatabaseFrameRanges UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRanges(const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207656)

Комментарий исходника

```
Gets the Frame Ranges associated with a given Frame Attribute
```

<a id="sym-208656"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAnimSequences

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 173 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeAnimSequences(TArray<UAnimSequence * > & OutAnimSequences,const UAnimDatabase * Database,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207657)

Комментарий исходника

```
Gets the Frame Ranges associated with a given Frame Attribute
```

<a id="sym-208657"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeEmptyFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 179 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeEmptyFrameAttribute()
```

[Разбор связанной реализации](symbols-0208.md#sym-207265)

Комментарий исходника

```
Make an empty Frame Attribute
```

<a id="sym-208658"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeNullFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 183 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeNullFrameAttribute(const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207266)

Комментарий исходника

```
Make a null Frame Attribute for the given ranges
```

<a id="sym-208659"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributeFromFunction

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 187 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributeFromFunction(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const UAnimDatabaseFrameAttributeFunction * Function)
```

[Разбор связанной реализации](symbols-0208.md#sym-207267)

Комментарий исходника

```
Make a Frame Attribute using the given UAnimDatabaseFrameAttributeFunction
```

<a id="sym-208660"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromFunctions

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 191 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromFunctions(TArray<FAnimDatabaseFrameAttribute> & OutFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<UAnimDatabaseFrameAttributeFunction * > & Functions)
```

[Разбор связанной реализации](symbols-0208.md#sym-207268)

Комментарий исходника

```
Makes Frame Attributes using the given UAnimDatabaseFrameAttributeFunctions
```

<a id="sym-208661"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromFunctionsArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 197 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromFunctionsArrayView(const TArrayView<FAnimDatabaseFrameAttribute> OutFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<UAnimDatabaseFrameAttributeFunction * const> Functions)
```

[Разбор связанной реализации](symbols-0208.md#sym-207269)

<a id="sym-208662"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributeFromClass

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 206 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributeFromClass(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TSubclassOf<UAnimDatabaseFrameAttributeFunction> Class)
```

[Разбор связанной реализации](symbols-0208.md#sym-207270)

Комментарий исходника

```
Make a Frame Attribute using the given UAnimDatabaseFrameAttributeFunction
```

<a id="sym-208663"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromClasses

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 210 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromClasses(TArray<FAnimDatabaseFrameAttribute> & OutFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<TSubclassOf<UAnimDatabaseFrameAttributeFunction>> & Classes)
```

[Разбор связанной реализации](symbols-0208.md#sym-207271)

Комментарий исходника

```
Make Frame Attributes using the given array of UAnimDatabaseFrameAttributeFunctions
```

<a id="sym-208664"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromClassesArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 216 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromClassesArrayView(const TArrayView<FAnimDatabaseFrameAttribute> OutFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const TSubclassOf<UAnimDatabaseFrameAttributeFunction>> Classes)
```

[Разбор связанной реализации](symbols-0208.md#sym-207272)

<a id="sym-208665"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromClassesMap

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 224 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromClassesMap(TMap<FName,FAnimDatabaseFrameAttribute> & OutFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,TSubclassOf<UAnimDatabaseFrameAttributeFunction>> & Classes)
```

[Разбор связанной реализации](symbols-0208.md#sym-207273)

Комментарий исходника

```
Make Frame Attributes using the given map of UAnimDatabaseFrameAttributeFunctions
```

<a id="sym-208666"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromConstant

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 234 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromConstant(const bool bActive,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207279)

Комментарий исходника

```
Make a bool frame range attribute from the given ranges and constant value
```

<a id="sym-208667"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromTrue

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 238 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromTrue(const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207280)

Комментарий исходника

```
Make a bool frame range attribute from the given ranges with all frames set to true
```

<a id="sym-208668"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromFalse

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 242 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromFalse(const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207281)

Комментарий исходника

```
Make a bool frame range attribute from the given ranges with all frames set to false
```

<a id="sym-208669"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRandomBoolFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 246 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRandomBoolFrameAttribute(int32 & State,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207282)

Комментарий исходника

```
Makes a bool frame attribute for the given ranges where each truth value is randomly sampled
```

<a id="sym-208670"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRandomBoolFrameAttributes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 250 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeRandomBoolFrameAttributes(TArray<FAnimDatabaseFrameAttribute> & OutFrameAttributes,int32 & State,const FAnimDatabaseFrameRanges & FrameRanges,const int32 FrameAttributeNum)
```

[Разбор связанной реализации](symbols-0208.md#sym-207283)

Комментарий исходника

```
Makes multiple random bool frame attributes from the given range set
```

<a id="sym-208671"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromActiveRanges

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 254 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromActiveRanges(const FAnimDatabaseFrameRanges & Active,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207274)

Комментарий исходника

```
Makes a bool frame attribute which is true where the frame is contained in given Active FrameRangeSet, and false elsewhere
```

<a id="sym-208672"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributesFromActiveRanges

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 258 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributesFromActiveRanges(TArray<FAnimDatabaseFrameAttribute> & OutFrameAttributes,const TArray<FAnimDatabaseFrameRanges> & Actives,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207276)

Комментарий исходника

```
Makes multiple bool frame attributes which are true where the frame is contained in given Active FrameRangeSets, and false elsewhere
```

<a id="sym-208673"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributesFromActiveRangesArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 259 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributesFromActiveRangesArrayViews(TArrayView<FAnimDatabaseFrameAttribute> OutFrameAttributes,const TArrayView<const FAnimDatabaseFrameRanges> Actives,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207277)

<a id="sym-208674"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromAnimNotifyState

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 263 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromAnimNotifyState(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TSubclassOf<UAnimNotifyState> NotifyState)
```

[Разбор связанной реализации](symbols-0208.md#sym-207284)

Комментарий исходника

```
Makes a bool frame attribute from the given ranges, which is true when the provided NotifyState is active, and false everywhere else
```

<a id="sym-208675"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromCurveActive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 267 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromCurveActive(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName CurveName)
```

[Разбор связанной реализации](symbols-0208.md#sym-207288)

Комментарий исходника

```
Makes a bool frame attribute from the given ranges, which is true when the provided curve is present in the data, and false everywhere else
```

<a id="sym-208676"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributesFromCurvesActive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 271 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributesFromCurvesActive(TArray<FAnimDatabaseFrameAttribute> & OutBoolFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & CurveNames)
```

[Разбор связанной реализации](symbols-0208.md#sym-207285)

Комментарий исходника

```
Makes a set of bool frame attributes from the given ranges, which are true when the provided curves are present in the data and false everywhere else
```

<a id="sym-208677"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributesFromCurvesActiveArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 272 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributesFromCurvesActiveArrayView(TArrayView<FAnimDatabaseFrameAttribute> OutBoolFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> CurveNames)
```

[Разбор связанной реализации](symbols-0208.md#sym-207286)

<a id="sym-208678"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromMirrored

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 276 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromMirrored(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207289)

Комментарий исходника

```
Makes a bool frame attribute which is true where the frame is mirrored, and false elsewhere
```

<a id="sym-208679"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromNotMirrored

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 280 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromNotMirrored(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207290)

Комментарий исходника

```
Makes a bool frame attribute which is true where the frame is NOT mirrored, and false elsewhere
```

<a id="sym-208680"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromConstant

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 286 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromConstant(const FAnimDatabaseFrameRanges & FrameRanges,const float Value=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207317)

Комментарий исходника

```
Makes a float frame attribute from the given ranges, filled with the provided value.
```

<a id="sym-208681"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromZero

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 290 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromZero(const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207318)

Комментарий исходника

```
Makes a float frame attribute from the given ranges, filled with zero.
```

<a id="sym-208682"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromOne

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 294 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromOne(const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207319)

Комментарий исходника

```
Makes a float frame attribute from the given ranges, filled with one.
```

<a id="sym-208683"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromCurve

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 298 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromCurve(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName CurveName)
```

[Разбор связанной реализации](symbols-0208.md#sym-207307)

Комментарий исходника

```
Makes a float frame attribute from the given ranges, using the given curve name. For when the curve is not present in the animations a default value of 0 will be used.
```

<a id="sym-208684"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributesFromCurves

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 302 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributesFromCurves(TArray<FAnimDatabaseFrameAttribute> & OutFloatFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & CurveNames)
```

[Разбор связанной реализации](symbols-0208.md#sym-207304)

Комментарий исходника

```
Makes multiple float frame attributes from the given ranges and curve names. For when the curve is not present in the animations a default value of 0 will be used.
```

<a id="sym-208685"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributesFromCurvesArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 303 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributesFromCurvesArrayView(const TArrayView<FAnimDatabaseFrameAttribute> OutFloatFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> CurveNames)
```

[Разбор связанной реализации](symbols-0208.md#sym-207305)

<a id="sym-208686"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromCurveWhenActive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 307 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromCurveWhenActive(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName CurveName)
```

[Разбор связанной реализации](symbols-0208.md#sym-207310)

Комментарий исходника

```
Makes a float frame attribute using the given curve name. For when the curve is not present in the database the attribute will be inactive.
```

<a id="sym-208687"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributesFromCurvesWhenActive

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 311 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributesFromCurvesWhenActive(TArray<FAnimDatabaseFrameAttribute> & OutFloatFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & CurveNames)
```

[Разбор связанной реализации](symbols-0208.md#sym-207308)

Комментарий исходника

```
Makes multiple float frame attributes from the given ranges and curve names. For when the curve is not present in the animations the attribute will be inactive.
```

<a id="sym-208688"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributesFromCurvesWhenActiveArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 312 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributesFromCurvesWhenActiveArrayView(const TArrayView<FAnimDatabaseFrameAttribute> OutFloatFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> CurveNames)
```

[Разбор связанной реализации](symbols-0208.md#sym-207309)

<a id="sym-208689"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromRangeTimes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 316 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromRangeTimes(const FAnimDatabaseFrameRanges & FrameRanges,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207311)

Комментарий исходника

```
Makes a float frame attribute where the value of the attribute is given by the time since the start of the range for each frame in each range in the set.
```

<a id="sym-208690"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromSequenceTimes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 320 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromSequenceTimes(const FAnimDatabaseFrameRanges & FrameRanges,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207313)

Комментарий исходника

```
Makes a float frame attribute where the value of the attribute is given by the sequence time of each frame in each range in the set.
```

<a id="sym-208691"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromNearestFrameSequenceTimes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 324 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromNearestFrameSequenceTimes(const FAnimDatabaseFrameRanges & FrameRanges,const FAnimDatabaseFrames & Frames,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207315)

Комментарий исходника

```
Makes a float frame attribute where the value of the attribute is given by the sequence time of the nearest frame in the Frames frames set. If the range does not contain a frame from Frames, then the time is 0.0
```

<a id="sym-208692"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromUniformRandom

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 328 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromUniformRandom(const FAnimDatabaseFrameRanges & FrameRanges,int32 & State,const float Min=0.0f,const float Max=1.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207320)

Комментарий исходника

```
Makes a float frame attribute from a uniform distribution.
```

<a id="sym-208693"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeLocationFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 334 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeLocationFrameAttribute(const FAnimDatabaseFrameAttribute & X,const FAnimDatabaseFrameAttribute & Y,const FAnimDatabaseFrameAttribute & Z)
```

[Разбор связанной реализации](symbols-0208.md#sym-207321)

Комментарий исходника

```
Makes a location frame attribute from X, Y and Z attributes.
```

<a id="sym-208694"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeLocationFrameAttributeFromConstant

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 338 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeLocationFrameAttributeFromConstant(const FAnimDatabaseFrameRanges & FrameRanges,const FVector Location=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0208.md#sym-207322)

Комментарий исходника

```
Makes a location frame attribute from the given ranges, filled with the provided value.
```

<a id="sym-208695"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRotationFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 344 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRotationFrameAttribute(const FAnimDatabaseFrameAttribute & Pitch,const FAnimDatabaseFrameAttribute & Yaw,const FAnimDatabaseFrameAttribute & Roll)
```

[Разбор связанной реализации](symbols-0208.md#sym-207323)

Комментарий исходника

```
Makes a rotation frame attribute from Yaw, Pitch and Roll.
```

<a id="sym-208696"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRotationFrameAttributeFromConstant

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 348 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRotationFrameAttributeFromConstant(const FAnimDatabaseFrameRanges & FrameRanges,const FRotator Rotation=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-0208.md#sym-207324)

Комментарий исходника

```
Makes a rotation frame attribute from the given ranges, filled with the provided value.
```

<a id="sym-208697"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRotationFrameAttributeFromConstantQuat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 352 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRotationFrameAttributeFromConstantQuat(const FAnimDatabaseFrameRanges & FrameRanges,const FQuat Rotation)
```

[Разбор связанной реализации](symbols-0208.md#sym-207325)

Комментарий исходника

```
Makes a rotation frame attribute from the given ranges, filled with the provided value.
```

<a id="sym-208698"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRotationFrameAttributeFromBasisDirections

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 356 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRotationFrameAttributeFromBasisDirections(const FAnimDatabaseFrameAttribute & ForwardDirection,const FAnimDatabaseFrameAttribute & RightDirection,const FAnimDatabaseFrameAttribute & UpDirection)
```

[Разбор связанной реализации](symbols-0208.md#sym-207326)

Комментарий исходника

```
Makes a rotation frame attribute from a set of basis directions.
```

<a id="sym-208699"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeDirectionFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 362 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeDirectionFrameAttribute(const FAnimDatabaseFrameAttribute & X,const FAnimDatabaseFrameAttribute & Y,const FAnimDatabaseFrameAttribute & Z)
```

[Разбор связанной реализации](symbols-0208.md#sym-207327)

Комментарий исходника

```
Makes a direction frame attribute from X, Y and Z attributes.
```

<a id="sym-208700"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeDirectionFrameAttributeFromConstant

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 366 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeDirectionFrameAttributeFromConstant(const FAnimDatabaseFrameRanges & FrameRanges,const FVector Direction=FVector::ForwardVector)
```

[Разбор связанной реализации](symbols-0208.md#sym-207328)

Комментарий исходника

```
Makes a direction frame attribute from the given ranges, filled with the provided value.
```

<a id="sym-208701"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeScaleFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 372 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeScaleFrameAttribute(const FAnimDatabaseFrameAttribute & X,const FAnimDatabaseFrameAttribute & Y,const FAnimDatabaseFrameAttribute & Z)
```

[Разбор связанной реализации](symbols-0208.md#sym-207329)

Комментарий исходника

```
Makes a scale frame attribute from X, Y and Z attributes.
```

<a id="sym-208702"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeScaleFrameAttributeFromConstant

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 376 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeScaleFrameAttributeFromConstant(const FAnimDatabaseFrameRanges & FrameRanges,const FVector Scale=FVector (1,1,1))
```

[Разбор связанной реализации](symbols-0208.md#sym-207330)

Комментарий исходника

```
Makes a scale frame attribute from the given ranges, filled with the provided value.
```

<a id="sym-208703"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeAngleFrameAttributeFromFloatDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 382 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeAngleFrameAttributeFromFloatDegrees(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207333)

Комментарий исходника

```
Makes an angle frame attribute from a float frame attribute with values in degrees
```

<a id="sym-208704"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeAngleFrameAttributeFromFloatRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 386 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeAngleFrameAttributeFromFloatRadians(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207334)

Комментарий исходника

```
Makes an angle frame attribute from a float frame attribute with values in radians
```

<a id="sym-208705"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeAngleFrameAttributeFromConstantDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 390 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeAngleFrameAttributeFromConstantDegrees(const FAnimDatabaseFrameRanges & FrameRanges,const float Value=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207331)

Комментарий исходника

```
Makes an angle frame attribute from the given ranges, filled with the provided value in degrees.
```

<a id="sym-208706"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeAngleFrameAttributeFromConstantRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 394 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeAngleFrameAttributeFromConstantRadians(const FAnimDatabaseFrameRanges & FrameRanges,const float Value=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207332)

Комментарий исходника

```
Makes an angle frame attribute from the given ranges, filled with the provided value in radians.
```

<a id="sym-208707"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootLocationFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 400 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootLocationFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207335)

Комментарий исходника

```
Makes a location frame attribute from the root location of the character at the given frame ranges
```

<a id="sym-208708"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootRotationFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 407 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootRotationFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207341)

Комментарий исходника

```
Makes a rotation frame attribute from the root rotation of the character at the given frame ranges
```

<a id="sym-208709"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootLinearVelocityFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 414 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootLinearVelocityFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207343)

Комментарий исходника

```
Makes a linear velocity frame attribute from the root linear velocity of the character at the given frame ranges
```

<a id="sym-208710"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootAngularVelocityFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 421 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootAngularVelocityFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207345)

Комментарий исходника

```
Makes a angular velocity frame attribute from the root angular velocity of the character at the given frame ranges
```

<a id="sym-208711"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootDirectionFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 428 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootDirectionFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float RelativeTime=0.0f,const FVector ForwardVector=FVector (0.0f,1.0f,0.0f))
```

[Разбор связанной реализации](symbols-0208.md#sym-207337)

Комментарий исходника

```
Makes a direction frame attribute from the root direction of the character at the given frame ranges
```

<a id="sym-208712"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 436 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207347)

Комментарий исходника

```
Makes a transform frame attribute from the root transform of the character at the given frame ranges
```

<a id="sym-208713"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootTransformAtSequenceStartFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 443 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootTransformAtSequenceStartFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207349)

Комментарий исходника

```
Makes a transform frame attribute from the root transform of the character at the start of each sequence
```

<a id="sym-208714"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAndRotationFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 449 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAndRotationFrameAttribute(FAnimDatabaseFrameAttribute & OutRootLocationFrameAttribute,FAnimDatabaseFrameAttribute & OutRootRotationFrameAttribute,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207338)

Комментарий исходника

```
Makes a location and rotation frame attribute from the root location and rotation of the character at the given frame ranges
```

<a id="sym-208715"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAndDirectionFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 458 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAndDirectionFrameAttribute(FAnimDatabaseFrameAttribute & OutRootLocationFrameAttribute,FAnimDatabaseFrameAttribute & OutRootDirectionFrameAttribute,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float RelativeTime=0.0f,const FVector ForwardVector=FVector (0.0f,1.0f,0.0f))
```

[Разбор связанной реализации](symbols-0208.md#sym-207340)

Комментарий исходника

```
Makes a location and direction frame attribute from the root location and direction of the character at the given frame ranges
```

<a id="sym-208716"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAtRangeStartFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 468 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAtRangeStartFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207415)

Комментарий исходника

```
Makes a location frame attribute from the character root location at the start of the range for every range in the given frame ranges
```

<a id="sym-208717"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootDirectionAtRangeStartFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 474 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootDirectionAtRangeStartFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FVector ForwardVector=FVector (0.0f,1.0f,0.0f))
```

[Разбор связанной реализации](symbols-0208.md#sym-207417)

Комментарий исходника

```
Makes a direction frame attribute from the character root direction at the start of the range for every range in the given frame ranges
```

<a id="sym-208718"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAtRangeEndFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 481 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAtRangeEndFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207419)

Комментарий исходника

```
Makes a location frame attribute from the character root location at the end of the range for every range in the given frame ranges
```

<a id="sym-208719"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootDirectionAtRangeEndFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 487 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeRootDirectionAtRangeEndFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FVector ForwardVector=FVector (0.0f,1.0f,0.0f))
```

[Разбор связанной реализации](symbols-0208.md#sym-207421)

Комментарий исходника

```
Makes a direction frame attribute from the character root direction at the end of the range for every range in the given frame ranges
```

<a id="sym-208720"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAndDirectionAtRangeEndFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 497 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAndDirectionAtRangeEndFrameAttribute(FAnimDatabaseFrameAttribute & OutLocationFrameAttribute,FAnimDatabaseFrameAttribute & OutDirectionFrameAttribute,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FVector ForwardVector=FVector (0.0f,1.0f,0.0f))
```

[Разбор связанной реализации](symbols-0208.md#sym-207423)

Комментарий исходника

```
Makes a location and direction frame attribute from the character root location and direction at the end of the range for every range in the 
given frame ranges
```

<a id="sym-208721"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeTrajectoryFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 508 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeTrajectoryFrameAttribute(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutDirectionFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 SampleNum=4,const float FutureTime=1.0f,const float PastTime=0.0f,const FVector ForwardVector=FVector (0.0f,1.0f,0.0f))
```

[Разбор связанной реализации](symbols-0208.md#sym-207351)

Комментарий исходника

```
Makes an array of location and direction frame attributes for the root at the given sample times into the future
```

<a id="sym-208722"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeLocationTrajectoryFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 520 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeLocationTrajectoryFrameAttribute(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 SampleNum=4,const float FutureTime=1.0f,const float PastTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207353)

Комментарий исходника

```
Makes an array of location frame attributes for the root at the given sample times into the future
```

<a id="sym-208723"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeLookAtTrajectoryFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 533 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeLookAtTrajectoryFrameAttribute(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutDirectionFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 LookAtBoneIndex,const int32 SampleNum=4,const float FutureTime=1.0f,const float PastTime=0.0f,const FVector LocalDirection=FVector (0.0f,1.0f,0.0f),const float DirectionSmoothingAmount=15.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207355)

Комментарий исходника

```
Makes an array of location and direction frame attributes for the root location and look-at-direction of the provided bone at the given 
sample times into the future
```

<a id="sym-208724"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootLocalTrajectoryFrameAttributeAndScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 550 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeRootLocalTrajectoryFrameAttributeAndScale(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutDirectionFrameAttributes,float & OutLocationScale,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 SampleNum=4,const float FutureTime=1.0f,const float PastTime=0.0f,const FVector ForwardVector=FVector (0.0f,1.0f,0.0f))
```

[Разбор связанной реализации](symbols-0208.md#sym-207357)

Комментарий исходника

```
Makes trajectory frame attributes transformed local to the character's root location and rotation. Computes the overall scale of locations -
which is useful for scaling distance costs for use with matching.
```

<a id="sym-208725"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootLocalLookAtTrajectoryFrameAttributeAndScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 566 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeRootLocalLookAtTrajectoryFrameAttributeAndScale(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutDirectionFrameAttributes,float & OutLocationScale,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 LookAtBoneIndex,const int32 SampleNum=4,const float FutureTime=1.0f,const float PastTime=0.0f,const FVector LocalDirection=FVector (0.0f,1.0f,0.0f),const float DirectionSmoothingAmount=15.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207358)

Комментарий исходника

```
Makes look-at trajectory frame attributes transformed local to the character's root location and rotation. Computes the overall scale of 
locations - which is useful for scaling distance costs for use with matching.
```

<a id="sym-208726"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalFrameAttributes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 590 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalFrameAttributes(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutRotationFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutScaleFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutLinearVelocityFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutAngularVelocityFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutScalarVelocityFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<int32> & BoneLocationIndices,const TArray<int32> & BoneRotationIndices,const TArray<int32> & BoneScaleIndices,const TArray<int32> & BoneLinearVelocityIndices,const TArray<int32> & BoneAngularVelocityIndices,const TArray<int32> & BoneScalarVelocityIndices,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207359)

Комментарий исходника

```
General function for computing bone attributes in the local space. Outputs various arrays of frame attributes based on the bone indices passed
in. This is the most efficient way of computing multiple local bone attributes as it combines all required bone indices into one large array,
evaluates the pose data in the animation sequences once extracting information for these bones.

Given that evaluating the animation data for a whole animation database can be relatively slow it is encouraged to use this function wherever
possible rather than the more convenient individual functions for computing bone attributes.
```

<a id="sym-208727"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalFrameAttributesFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 607 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalFrameAttributesFromArrayViews(const TArrayView<FAnimDatabaseFrameAttribute> OutLocationFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutRotationFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutScaleFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutLinearVelocityFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutAngularVelocityFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutScalarVelocityFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const int32> BoneLocationIndices={},const TArrayView<const int32> BoneRotationIndices={},const TArrayView<const int32> BoneScaleIndices={},const TArrayView<const int32> BoneLinearVelocityIndices={},const TArrayView<const int32> BoneAngularVelocityIndices={},const TArrayView<const int32> BoneScalarVelocityIndices={},const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207360)

<a id="sym-208728"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttributes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 633 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttributes(TArray<FAnimDatabaseFrameAttribute> & OutTransformFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<int32> & BoneIndices,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207363)

Комментарий исходника

```
General function for computing bone transforms in the local space. Outputs frame attributes based on the bone indices passed in. This is the
most efficient way of computing multiple local bone transform attributes as it combines all required bone indices into one large array,
evaluates the pose data in the animation sequences once extracting information for these bones.

Given that evaluating the animation data for a whole animation database can be relatively slow it is encouraged to use this function wherever
possible rather than the more convenient individual functions for computing bone transform attributes.
```

<a id="sym-208729"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttributesFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 640 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttributesFromArrayViews(const TArrayView<FAnimDatabaseFrameAttribute> OutTransformFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const int32> BoneIndices={},const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207366)

<a id="sym-208730"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttributesFromNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 648 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttributesFromNames(TArray<FAnimDatabaseFrameAttribute> & OutTransformFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & BoneNames,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207364)

<a id="sym-208731"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttributesFromNamesArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 655 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttributesFromNamesArrayView(const TArrayView<FAnimDatabaseFrameAttribute> OutTransformFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> BoneNames={},const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207365)

<a id="sym-208732"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 664 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207369)

Комментарий исходника

```
Makes a location frame attribute from the local transform of a bone
```

<a id="sym-208733"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 668 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalTransformFrameAttributeFromName(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207370)

Комментарий исходника

```
Makes a location frame attribute from the local transform of a bone, provided by name
```

<a id="sym-208734"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalLocationFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 672 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalLocationFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207371)

Комментарий исходника

```
Makes a location frame attribute from the local location of a bone
```

<a id="sym-208735"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalLocationFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 676 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalLocationFrameAttributeFromName(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207372)

Комментарий исходника

```
Makes a location frame attribute from the local location of a bone, provided by name
```

<a id="sym-208736"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalRotationFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 680 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalRotationFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207373)

Комментарий исходника

```
Makes a rotation frame attribute from the local rotation of a bone
```

<a id="sym-208737"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalRotationFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 684 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalRotationFrameAttributeFromName(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207374)

Комментарий исходника

```
Makes a rotation frame attribute from the local rotation of a bone, provided by name
```

<a id="sym-208738"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalScaleFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 688 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalScaleFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207375)

Комментарий исходника

```
Makes a scale frame attribute from the local scale of a bone
```

<a id="sym-208739"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalScaleFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 692 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneLocalScaleFrameAttributeFromName(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207376)

Комментарий исходника

```
Makes a scale frame attribute from the local scale of a bone, provided by name
```

<a id="sym-208740"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalFrameAttributes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 705 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalFrameAttributes(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutRotationFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutScaleFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutLinearVelocityFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutAngularVelocityFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutScalarVelocityFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<int32> & BoneLocationIndices,const TArray<int32> & BoneRotationIndices,const TArray<int32> & BoneScaleIndices,const TArray<int32> & BoneLinearVelocityIndices,const TArray<int32> & BoneAngularVelocityIndices,const TArray<int32> & BoneScalarVelocityIndices,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207377)

Комментарий исходника

```
General function for computing bone attributes in the world space. Outputs various arrays of frame attributes based on the bone indices passed
in. This is the most efficient way of computing multiple global bone attributes as it combines all required bone indices into one large array, 
evaluates the pose data in the animation sequences once extracting information for these bones, and then performs just the subset of forward 
kinematics required to extract the desired properties.

Given that evaluating the animation data for a whole animation database can be relatively slow it is encouraged to use this function wherever
possible rather than the more convenient individual functions for computing bone attributes.
```

<a id="sym-208741"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalFrameAttributesFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 722 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalFrameAttributesFromArrayViews(const TArrayView<FAnimDatabaseFrameAttribute> OutLocationFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutRotationFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutScaleFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutLinearVelocityFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutAngularVelocityFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutScalarVelocityFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const int32> BoneLocationIndices={},const TArrayView<const int32> BoneRotationIndices={},const TArrayView<const int32> BoneScaleIndices={},const TArrayView<const int32> BoneLinearVelocityIndices={},const TArrayView<const int32> BoneAngularVelocityIndices={},const TArrayView<const int32> BoneScalarVelocityIndices={},const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207378)

<a id="sym-208742"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalTransformFrameAttributes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 749 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalTransformFrameAttributes(TArray<FAnimDatabaseFrameAttribute> & OutTransformFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<int32> & BoneIndices,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207382)

Комментарий исходника

```
General function for computing bone transforms in the world space. Outputs frame attributes based on the bone indices passed in. This is the 
most efficient way of computing multiple global bone transform attributes as it combines all required bone indices into one large array,
evaluates the pose data in the animation sequences once extracting information for these bones, and then performs just the subset of forward
kinematics required to extract the desired properties.

Given that evaluating the animation data for a whole animation database can be relatively slow it is encouraged to use this function wherever
possible rather than the more convenient individual functions for computing bone transform attributes.
```

<a id="sym-208743"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalFrameAttributesFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 756 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalFrameAttributesFromArrayViews(const TArrayView<FAnimDatabaseFrameAttribute> OutTransformFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const int32> BoneIndices={},const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207383)

<a id="sym-208744"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalTransformFrameAttributesFromNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 773 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalTransformFrameAttributesFromNames(TArray<FAnimDatabaseFrameAttribute> & OutTransformFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & BoneNames,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207387)

Комментарий исходника

```
General function for computing bone transforms in the world space. Outputs frame attributes based on the bone names passed in. This is the
most efficient way of computing multiple global bone transform attributes as it combines all required bone names into one large array,
evaluates the pose data in the animation sequences once extracting information for these bones, and then performs just the subset of forward
kinematics required to extract the desired properties.

Given that evaluating the animation data for a whole animation database can be relatively slow it is encouraged to use this function wherever
possible rather than the more convenient individual functions for computing bone transform attributes.
```

<a id="sym-208745"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalTransformFrameAttributesFromNamesArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 780 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalTransformFrameAttributesFromNamesArrayView(const TArrayView<FAnimDatabaseFrameAttribute> OutTransformFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> BoneNames,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207388)

<a id="sym-208746"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 789 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207389)

Комментарий исходника

```
Makes a location frame attribute from the global location of a bone
```

<a id="sym-208747"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 793 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttributeFromName(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207390)

Комментарий исходника

```
Makes a location frame attribute from the global location of a bone, provided by name
```

<a id="sym-208748"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttributes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 797 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttributes(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<int32> & BoneIndices,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207391)

Комментарий исходника

```
Makes location frame attributes from the global location of bones
```

<a id="sym-208749"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttributesFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 798 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttributesFromArrayViews(const TArrayView<FAnimDatabaseFrameAttribute> OutLocationFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const int32> BoneIndices,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207392)

<a id="sym-208750"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttributesFromNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 802 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttributesFromNames(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & BoneNames,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207393)

Комментарий исходника

```
Makes location frame attributes from the global location of bones, provided by name
```

<a id="sym-208751"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttributesFromNamesArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 803 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttributesFromNamesArrayView(const TArrayView<FAnimDatabaseFrameAttribute> OutLocationFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> BoneNames,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207394)

<a id="sym-208752"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalRotationFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 807 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalRotationFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207395)

Комментарий исходника

```
Makes a rotation frame attribute from the global rotation of a bone
```

<a id="sym-208753"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalRotationFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 811 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalRotationFrameAttributeFromName(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207396)

Комментарий исходника

```
Makes a rotation frame attribute from the global rotation of a bone, provided by name
```

<a id="sym-208754"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 815 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FVector LocalDirection=FVector::ForwardVector,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207397)

Комментарий исходника

```
Makes a direction frame attribute from the global direction of a bone
```

<a id="sym-208755"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 819 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttributeFromName(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const FVector LocalDirection=FVector::ForwardVector,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207398)

Комментарий исходника

```
Makes a direction frame attribute from the global direction of a bone, provided by name
```

<a id="sym-208756"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttributes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 823 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttributes(TArray<FAnimDatabaseFrameAttribute> & OutDirectionFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<int32> & BoneIndices,const FVector LocalDirection=FVector::ForwardVector,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207399)

Комментарий исходника

```
Makes direction frame attributes from the global direction of bones
```

<a id="sym-208757"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttributesFromArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 824 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttributesFromArrayViews(const TArrayView<FAnimDatabaseFrameAttribute> OutDirectionFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const int32> BoneIndices,const FVector LocalDirection=FVector::ForwardVector,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207400)

<a id="sym-208758"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttributesFromNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 828 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttributesFromNames(TArray<FAnimDatabaseFrameAttribute> & OutDirectionFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & BoneNames,const FVector LocalDirection=FVector::ForwardVector,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207401)

Комментарий исходника

```
Makes direction frame attributes from the global direction of bones, provided by name
```

<a id="sym-208759"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttributesFromNamesArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 829 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttributesFromNamesArrayView(const TArrayView<FAnimDatabaseFrameAttribute> OutDirectionFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> BoneNames,const FVector LocalDirection=FVector::ForwardVector,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207402)

<a id="sym-208760"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLinearVelocityFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 833 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLinearVelocityFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207403)

Комментарий исходника

```
Makes a linear velocity frame attribute from the global linear velocity of a bone
```

<a id="sym-208761"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLinearVelocityFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 837 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLinearVelocityFrameAttributeFromName(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207404)

Комментарий исходника

```
Makes a linear velocity frame attribute from the global linear velocity of a bone, provided by name
```

<a id="sym-208762"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalAngularVelocityFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 841 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalAngularVelocityFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207405)

Комментарий исходника

```
Makes a angular velocity frame attribute from the global angular velocity of a bone
```

<a id="sym-208763"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalAngularVelocityFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 845 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalAngularVelocityFrameAttributeFromName(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207406)

Комментарий исходника

```
Makes a angular velocity frame attribute from the global angular velocity of a bone, provided by name
```

<a id="sym-208764"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalTransformFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 849 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalTransformFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207409)

Комментарий исходника

```
Makes a transform frame attribute from the global transform of a bone
```

<a id="sym-208765"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalTransformFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 853 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalTransformFrameAttributeFromName(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207410)

Комментарий исходника

```
Makes a transform frame attribute from the global transform of a bone, provided by name
```

<a id="sym-208766"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationAndLinearVelocityFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 857 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationAndLinearVelocityFrameAttribute(FAnimDatabaseFrameAttribute & OutLocationFrameAttribute,FAnimDatabaseFrameAttribute & OutLinearVelocityFrameAttribute,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207407)

Комментарий исходника

```
Makes a location and linear velocity frame attribute from the global location and linear velocity of a bone
```

<a id="sym-208767"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationAndLinearVelocityFrameAttributeFromName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 861 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationAndLinearVelocityFrameAttributeFromName(FAnimDatabaseFrameAttribute & OutLocationFrameAttribute,FAnimDatabaseFrameAttribute & OutLinearVelocityFrameAttribute,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207408)

Комментарий исходника

```
Makes a location and linear velocity frame attribute from the global location and linear velocity of a bone, provided by name
```

<a id="sym-208768"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeGlobalDirectionBetweenBonesFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 865 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeGlobalDirectionBetweenBonesFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndexFrom,const int32 BoneIndexTo)
```

[Разбор связанной реализации](symbols-0208.md#sym-207411)

Комментарий исходника

```
Makes a direction frame attribute from the global vector between bones
```

<a id="sym-208769"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeGlobalDirectionBetweenBonesFrameAttributeFromNames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 869 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeGlobalDirectionBetweenBonesFrameAttributeFromNames(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneNameFrom,const FName BoneNameTo)
```

[Разбор связанной реализации](symbols-0208.md#sym-207412)

Комментарий исходника

```
Makes a direction frame attribute from the global vector between bones, provided by name
```

<a id="sym-208770"></a>

## UAnimDatabaseFrameAttributeLibrary::MakePoseFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 873 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakePoseFrameAttribute(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutLinearVelocityFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<int32> & BoneIndices,const float RelativeTime=0.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207413)

Комментарий исходника

```
Makes arrays of frame attributes for a pose from the provided bone indices
```

<a id="sym-208771"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeRootLocalPoseFrameAttributeAndScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 886 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeRootLocalPoseFrameAttributeAndScale(TArray<FAnimDatabaseFrameAttribute> & OutLocationFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutLinearVelocityFrameAttributes,float & OutLocationScale,float & OutLinearVelocityScale,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<int32> & BoneIndices)
```

[Разбор связанной реализации](symbols-0208.md#sym-207414)

Комментарий исходника

```
Makes arrays of frame attributes for a pose from the provided bone indices, transformed to be local to the root location and rotation, and 
then computes the overall scale of the locations and velocities.
```

<a id="sym-208772"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationAtNearestFramesFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 897 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationAtNearestFramesFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FAnimDatabaseFrames & Frames)
```

[Разбор связанной реализации](symbols-0208.md#sym-207425)

Комментарий исходника

```
Computes the global bone location of a bone at the nearest frame in the set of Frames
```

<a id="sym-208773"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionAtNearestFramesFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 905 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionAtNearestFramesFrameAttribute(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FAnimDatabaseFrames & Frames,const FVector LocalDirection=FVector::ForwardVector)
```

[Разбор связанной реализации](symbols-0208.md#sym-207427)

Комментарий исходника

```
Computes the global bone direction of a bone at the nearest frame in the set of Frames
```

<a id="sym-208774"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromCurves

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 916 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromCurves(TArray<FAnimDatabaseFrameAttribute> & OutFloatCurveValueFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutFloatCurveVelocityFrameAttributes,TArray<FAnimDatabaseFrameAttribute> & OutBoolCurveActiveFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<FName> & CurveNames)
```

[Разбор связанной реализации](symbols-0208.md#sym-207429)

Комментарий исходника

```
Makes frame attributes for curve values, curve velocities, and if a curve is active from a set of given curves
```

<a id="sym-208775"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromCurvesArrayViews

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 924 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributesFromCurvesArrayViews(const TArrayView<FAnimDatabaseFrameAttribute> OutFloatCurveValueFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutFloatCurveVelocityFrameAttributes,const TArrayView<FAnimDatabaseFrameAttribute> OutBoolCurveActiveFrameAttributes,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> CurveNames)
```

[Разбор связанной реализации](symbols-0208.md#sym-207430)

<a id="sym-208776"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeTransformFrameAttributeFromConstant

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 936 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeTransformFrameAttributeFromConstant(const FAnimDatabaseFrameRanges & FrameRanges,const FTransform Transform=FTransform ())
```

[Разбор связанной реализации](symbols-0208.md#sym-207300)

Комментарий исходника

```
Makes a transform frame attribute from the given frame ranges filled with a constant value
```

<a id="sym-208777"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeTransformFrameAttributeFromIdentity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 940 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeTransformFrameAttributeFromIdentity(const FAnimDatabaseFrameRanges & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207301)

Комментарий исходника

```
Makes a transform frame attribute from the given frame ranges filled with the identity transform
```

<a id="sym-208778"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeTransformFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 944 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeTransformFrameAttribute(const FAnimDatabaseFrameAttribute & Location,const FAnimDatabaseFrameAttribute & Rotation,const FAnimDatabaseFrameAttribute & Scale)
```

[Разбор связанной реализации](symbols-0208.md#sym-207302)

Комментарий исходника

```
Makes a transform frame attribute from the given Location, Rotation, and Scale frame attributes
```

<a id="sym-208779"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeTransformFrameAttributeNoScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 948 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeTransformFrameAttributeNoScale(const FAnimDatabaseFrameAttribute & Location,const FAnimDatabaseFrameAttribute & Rotation)
```

[Разбор связанной реализации](symbols-0208.md#sym-207303)

Комментарий исходника

```
Makes a transform frame attribute from the given Location and Rotation frame attributes
```

<a id="sym-208780"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttribute

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 954 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttribute(const FAnimDatabaseFrames & EventFrames,const FAnimDatabaseFrameRanges & FrameRanges,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207291)

Комментарий исходника

```
Makes an event frame attribute from the given ranges, at the times of the given frames
```

<a id="sym-208781"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeAtRangeStarts

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 958 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeAtRangeStarts(const FAnimDatabaseFrameRanges & EventFrameRanges,const FAnimDatabaseFrameRanges & FrameRanges,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207293)

Комментарий исходника

```
Makes an event frame attribute from the given ranges, at the start times of the given EventFrameRanges
```

<a id="sym-208782"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeAtRangeEnds

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 962 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeAtRangeEnds(const FAnimDatabaseFrameRanges & EventFrameRanges,const FAnimDatabaseFrameRanges & FrameRanges,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207294)

Комментарий исходника

```
Makes an event frame attribute from the given ranges, at the end times of the given EventFrameRanges
```

<a id="sym-208783"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeFromAnimNotify

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 966 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeFromAnimNotify(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TSubclassOf<UAnimNotify> Notify)
```

[Разбор связанной реализации](symbols-0208.md#sym-207295)

Комментарий исходника

```
Makes an event frame attribute from the given ranges, at the times of the given anim notifies
```

<a id="sym-208784"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeFromAnimNotifyUnion

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 970 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeFromAnimNotifyUnion(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<TSubclassOf<UAnimNotify>> & Notifies)
```

[Разбор связанной реализации](symbols-0208.md#sym-207296)

Комментарий исходника

```
Makes an event frame attribute from the given ranges, at the times of the given anim notifies
```

<a id="sym-208785"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeFromAnimNotifyUnionArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 971 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeFromAnimNotifyUnionArrayView(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const TSubclassOf<UAnimNotify>> Notifies)
```

[Разбор связанной реализации](symbols-0208.md#sym-207297)

<a id="sym-208786"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeFromAnimNotifyStateStarts

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 975 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeFromAnimNotifyStateStarts(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TSubclassOf<UAnimNotifyState> NotifyState)
```

[Разбор связанной реализации](symbols-0208.md#sym-207298)

Комментарий исходника

```
Makes an event frame attribute from the given ranges, at the times of the given anim notify state starts
```

<a id="sym-208787"></a>

## UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeFromAnimNotifyStateEnds

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 979 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::MakeEventFrameAttributeFromAnimNotifyStateEnds(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TSubclassOf<UAnimNotifyState> NotifyState)
```

[Разбор связанной реализации](symbols-0208.md#sym-207299)

Комментарий исходника

```
Makes an event frame attribute from the given ranges, at the times of the given anim notify state ends
```

<a id="sym-208788"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeBoolAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 985 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeBoolAtFrame(bool & OutBool,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207432)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as a bool. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208789"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFloatAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 989 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeFloatAtFrame(float & OutValue,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207433)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as a float. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208790"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 993 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationAtFrame(FVector & OutLocation,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207434)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as a location. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208791"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationAtFrameFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 994 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationAtFrameFloat(FVector3f & OutLocation,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207435)

<a id="sym-208792"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 998 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationAtFrame(FRotator & OutRotation,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207436)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as a rotation. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208793"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationAtFrameAsQuat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 999 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationAtFrameAsQuat(FQuat & OutRotation,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207437)

<a id="sym-208794"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationAtFrameAsQuatFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1000 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationAtFrameAsQuatFloat(FQuat4f & OutRotation,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207438)

<a id="sym-208795"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeScaleAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1004 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeScaleAtFrame(FVector & OutScale,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207439)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as a scale. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208796"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeScaleAtFrameFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1005 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeScaleAtFrameFloat(FVector3f & OutScale,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207440)

<a id="sym-208797"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLinearVelocityAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1009 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeLinearVelocityAtFrame(FVector & OutLinearVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207441)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as a linear velocity. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208798"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLinearVelocityAtFrameFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1010 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeLinearVelocityAtFrameFloat(FVector3f & OutLinearVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207442)

<a id="sym-208799"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngularVelocityAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1014 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngularVelocityAtFrame(FVector & OutAngularVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207443)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as an angular velocity. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208800"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngularVelocityAtFrameFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1015 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngularVelocityAtFrameFloat(FVector3f & OutAngularVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207444)

<a id="sym-208801"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeScalarVelocityAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1019 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeScalarVelocityAtFrame(FVector & OutScalarVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207445)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as scalar velocity. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208802"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeScalarVelocityAtFrameFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1020 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeScalarVelocityAtFrameFloat(FVector3f & OutScalarVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207446)

<a id="sym-208803"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1024 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionAtFrame(FVector & OutDirection,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207447)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as a direction. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208804"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionAtFrameFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1025 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionAtFrameFloat(FVector3f & OutDirection,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207448)

<a id="sym-208805"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1029 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformAtFrame(FTransform & OutTransform,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207449)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as a transform. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208806"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformAtFrameFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1030 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformAtFrameFloat(FTransform3f & OutTransform,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207450)

<a id="sym-208807"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeEventAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1034 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeEventAtFrame(bool & OutTimeUntilEventKnown,float & OutTimeUntilEvent,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207451)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as an event. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208808"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationsAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1038 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationsAtFrame(TArray<FVector> & OutLocations,const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207454)

Комментарий исходника

```
Sample the given FrameAttributes at the provide Sequence and Frame as an array of locations. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208809"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationsAtFrameToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1039 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationsAtFrameToArrayView(const TArrayView<FVector> OutLocations,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207455)

<a id="sym-208810"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionsAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1043 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionsAtFrame(TArray<FVector> & OutDirections,const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207456)

Комментарий исходника

```
Sample the given FrameAttributes at the provide Sequence and Frame as an array of directions. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208811"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionsAtFrameToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1044 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionsAtFrameToArrayView(const TArrayView<FVector> OutDirections,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207457)

<a id="sym-208812"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLinearVelocitiesAtFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1048 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeLinearVelocitiesAtFrame(TArray<FVector> & OutLinearVelocities,const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207458)

Комментарий исходника

```
Sample the given FrameAttributes at the provide Sequence and Frame as an array of linear velocities. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208813"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLinearVelocitiesAtFrameToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1049 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeLinearVelocitiesAtFrameToArrayView(const TArrayView<FVector> OutLinearVelocities,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207459)

<a id="sym-208814"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngleAtFrameDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1053 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngleAtFrameDegrees(float & OutValue,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207452)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as an angle in degrees. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208815"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngleAtFrameRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1057 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngleAtFrameRadians(float & OutValue,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0208.md#sym-207453)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Frame as an angle in radians. Returns false if sequence and frame is not within Frame Attribute Ranges.
```

<a id="sym-208816"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleBool

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1064 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleBool(bool & OutBool,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207460)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as a bool. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208817"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1068 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleFloat(float & OutValue,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207461)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as a float. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208818"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleFloatRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1072 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleFloatRange(TArray<float> & OutValues,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float StartTime,const float EndTime,const int32 Num,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207462)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time Range as a float.
```

<a id="sym-208819"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleFloatRangeToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1073 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleFloatRangeToArrayView(TArrayView<float> OutValues,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float StartTime,const float EndTime,const int32 Num,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207463)

<a id="sym-208820"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1077 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLocation(FVector & OutLocation,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207464)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as a location. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208821"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLocationFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1078 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLocationFloat(FVector3f & OutLocation,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207465)

<a id="sym-208822"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1082 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleRotation(FRotator & OutRotation,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207466)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as a rotation. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208823"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleRotationAsQuat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1083 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleRotationAsQuat(FQuat & OutRotation,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207467)

<a id="sym-208824"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleRotationAsQuatFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1084 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleRotationAsQuatFloat(FQuat4f & OutRotation,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207468)

<a id="sym-208825"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1088 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleScale(FVector & OutScale,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207469)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as a scale. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208826"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleScaleFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1089 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleScaleFloat(FVector3f & OutScale,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207470)

<a id="sym-208827"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLinearVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1093 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLinearVelocity(FVector & OutLinearVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207471)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as a linear velocity. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208828"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLinearVelocityFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1094 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLinearVelocityFloat(FVector3f & OutLinearVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207472)

<a id="sym-208829"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleAngularVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1098 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleAngularVelocity(FVector & OutAngularVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207473)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as an angular velocity. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208830"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleAngularVelocityFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1099 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleAngularVelocityFloat(FVector3f & OutAngularVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207474)

<a id="sym-208831"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleScalarVelocity

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1103 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleScalarVelocity(FVector & OutScalarVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207475)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as scalar velocity. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208832"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleScalarVelocityFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1104 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleScalarVelocityFloat(FVector3f & OutScalarVelocity,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207476)

<a id="sym-208833"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1108 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleDirection(FVector & OutDirection,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207477)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as a direction. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208834"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleDirectionFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1109 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleDirectionFloat(FVector3f & OutDirection,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207478)

<a id="sym-208835"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1113 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleTransform(FTransform & OutTransform,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207479)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as a transform. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208836"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleTransformFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1114 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleTransformFloat(FTransform3f & OutTransform,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207480)

<a id="sym-208837"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleEvent

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1118 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleEvent(bool & OutTimeUntilEventKnown,float & OutTimeUntilEvent,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207481)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as an event. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208838"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLocations

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1122 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLocations(TArray<FVector> & OutLocations,const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207484)

Комментарий исходника

```
Sample the given FrameAttributes at the provide Sequence and Time as an array of locations. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208839"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLocationsToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1123 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLocationsToArrayView(const TArrayView<FVector> OutLocations,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207485)

<a id="sym-208840"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleDirections

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1127 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleDirections(TArray<FVector> & OutDirections,const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207486)

Комментарий исходника

```
Sample the given FrameAttributes at the provide Sequence and Time as an array of directions. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208841"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleDirectionsToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1128 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleDirectionsToArrayView(const TArrayView<FVector> OutDirections,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207487)

<a id="sym-208842"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLinearVelocities

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1132 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLinearVelocities(TArray<FVector> & OutLinearVelocities,const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207488)

Комментарий исходника

```
Sample the given FrameAttributes at the provide Sequence and Time as an array of linear velocities. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208843"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLinearVelocitiesToArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1133 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleLinearVelocitiesToArrayView(const TArrayView<FVector> OutLinearVelocities,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207489)

<a id="sym-208844"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleAngleDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1137 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleAngleDegrees(float & OutValue,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207482)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as an angle in degrees. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208845"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleAngleRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1141 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeSampleAngleRadians(float & OutValue,const FAnimDatabaseFrameAttribute & FrameAttribute,const int32 SequenceIdx,const float SequenceTime,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0208.md#sym-207483)

Комментарий исходника

```
Sample the given FrameAttribute at the provide Sequence and Time as an angle in radians. Returns false if sequence and time is not within Frame Attribute Ranges.
```

<a id="sym-208846"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeTotalRangeNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1147 · prototype

```
UE_API int32 UAnimDatabaseFrameAttributeLibrary::FrameAttributeTotalRangeNum(const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207490)

Комментарий исходника

```
Gets the total number of ranges in a frame attribute
```

<a id="sym-208847"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeTotalFrameNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1151 · prototype

```
UE_API int32 UAnimDatabaseFrameAttributeLibrary::FrameAttributeTotalFrameNum(const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207491)

Комментарий исходника

```
Gets the total number of frames in a frame attribute
```

<a id="sym-208848"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToBoolArray

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1155 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToBoolArray(TArray<bool> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207492)

Комментарий исходника

```
Converts a frame attribute to an array of bools
```

<a id="sym-208849"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToBoolArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1156 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToBoolArrayView(const TArrayView<bool> OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207493)

<a id="sym-208850"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToFloatArray

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1160 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToFloatArray(TArray<float> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207494)

Комментарий исходника

```
Converts a frame attribute to an array of floats
```

<a id="sym-208851"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToFloatArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1161 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToFloatArrayView(const TArrayView<float> OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207495)

<a id="sym-208852"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToVectorArray

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1165 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToVectorArray(TArray<FVector> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207496)

Комментарий исходника

```
Converts a frame attribute to an array of vectors
```

<a id="sym-208853"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToVectorArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1166 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToVectorArrayView(TArray<FVector> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207497)

<a id="sym-208854"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToQuatArray

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1170 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToQuatArray(TArray<FQuat> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207498)

Комментарий исходника

```
Converts a frame attribute to an array of quats
```

<a id="sym-208855"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToQuatArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1171 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToQuatArrayView(TArray<FQuat> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207499)

<a id="sym-208856"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToRotatorArray

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1175 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToRotatorArray(TArray<FRotator> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207500)

Комментарий исходника

```
Converts a frame attribute to an array of rotators
```

<a id="sym-208857"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToRotatorArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1176 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToRotatorArrayView(TArray<FRotator> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207501)

<a id="sym-208858"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToTransformArray

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1180 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToTransformArray(TArray<FTransform> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207502)

Комментарий исходника

```
Converts a frame attribute to an array of transforms
```

<a id="sym-208859"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToTransformArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1181 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToTransformArrayView(TArray<FTransform> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207503)

<a id="sym-208860"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToAngleArrayDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1185 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToAngleArrayDegrees(TArray<float> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207504)

Комментарий исходника

```
Converts a frame attribute to an array of floats in degrees
```

<a id="sym-208861"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToAngleArrayViewDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1186 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToAngleArrayViewDegrees(const TArrayView<float> OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207505)

<a id="sym-208862"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToAngleArrayRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1190 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToAngleArrayRadians(TArray<float> & OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207506)

Комментарий исходника

```
Converts a frame attribute to an array of floats in radians
```

<a id="sym-208863"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToAngleArrayViewRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1191 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributeToAngleArrayViewRadians(const TArrayView<float> OutArray,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207507)

<a id="sym-208864"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationMatchingDistance

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1197 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationMatchingDistance(const FAnimDatabaseFrameAttribute & LocationFrameAttribute,const FVector Location,const float Scale=100.0f,const float Weight=1.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207508)

Комментарий исходника

```
Computes a float frame attribute representing the matching distance between some location frame attribute and a constant location value.
```

<a id="sym-208865"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionMatchingDistance

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1205 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionMatchingDistance(const FAnimDatabaseFrameAttribute & DirectionFrameAttribute,const FVector Direction,const float Weight=1.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207509)

Комментарий исходника

```
Computes a float frame attribute representing the matching distance between some direction frame attribute and a constant direction value.
```

<a id="sym-208866"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationMatchingDistance

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1212 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationMatchingDistance(const FAnimDatabaseFrameAttribute & RotationFrameAttribute,const FQuat Rotation,const float Weight=1.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207510)

Комментарий исходника

```
Computes a float frame attribute representing the matching distance between some rotation frame attribute and a constant rotation value.
```

<a id="sym-208867"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeVelocityMatchingDistance

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1219 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeVelocityMatchingDistance(const FAnimDatabaseFrameAttribute & VelocityFrameAttribute,const FVector Velocity,const float Scale=200.0f,const float Weight=1.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207511)

Комментарий исходника

```
Computes a float frame attribute representing the matching distance between some velocity frame attribute and a constant velocity value.
```

<a id="sym-208868"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeEventMatchingDistance

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1227 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeEventMatchingDistance(const FAnimDatabaseFrameAttribute & EventFrameAttribute,const bool bTimeUntilEventKnown,const float TimeUntilEvent,const float Weight=1.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207512)

Комментарий исходника

```
Computes a float frame attribute representing the matching distance between some event frame attribute and a constant event value.
```

<a id="sym-208869"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeInertializationMatchingDistance

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1242 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeInertializationMatchingDistance(const FAnimDatabaseFrameAttribute & LocationFrameAttribute,const FAnimDatabaseFrameAttribute & LinearVelocityFrameAttribute,const FVector Location,const FVector Velocity,const float BlendTime=0.2f,const float LocationScale=100.0f,const float VelocityScale=200.0f,const float LocationWeight=1.0f,const float VelocityWeight=1.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207514)

Комментарий исходника

```
Computes a float frame attribute representing the matching distance between some location and linear velocity frame attributes and a constant 
location and velocity. Computes this distance using a combination of the maximum velocity offset that would be produced by inertialization,
and the integral of the offset displacement produced from inertialization.

In general this provides a "nicer" distance metric than just comparing locations and velocities independently because it accounts for the fact
that some velocity offsets can actually better correct location offsets during inertialization.
```

<a id="sym-208870"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAverageStd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1257 · prototype

```
UE_API float UAnimDatabaseFrameAttributeLibrary::FrameAttributeAverageStd(const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207515)

Комментарий исходника

```
Computes the average of the std across all channels of a frame attribute
```

<a id="sym-208871"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesAverageStd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1261 · prototype

```
UE_API float UAnimDatabaseFrameAttributeLibrary::FrameAttributesAverageStd(const TArray<FAnimDatabaseFrameAttribute> & FrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207517)

Комментарий исходника

```
Computes the average of the std across all channels of multiple frame attributes
```

<a id="sym-208872"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesAverageStdFromArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1262 · prototype

```
UE_API float UAnimDatabaseFrameAttributeLibrary::FrameAttributesAverageStdFromArrayView(const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes)
```

[Разбор связанной реализации](symbols-0208.md#sym-207518)

<a id="sym-208873"></a>

## UAnimDatabaseFrameAttributeLibrary::FindFrameAttributeMinimum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1268 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FindFrameAttributeMinimum(int32 & OutSequenceIdx,int32 & OutSequenceFrame,float & OutMinimumValue,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207519)

Комментарий исходника

```
Find the sequence and sequence frame with the smallest value in a float frame attribute
```

<a id="sym-208874"></a>

## UAnimDatabaseFrameAttributeLibrary::FindFrameAttributeMaximum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1276 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FindFrameAttributeMaximum(int32 & OutSequenceIdx,int32 & OutSequenceFrame,float & OutMaximumValue,const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207521)

Комментарий исходника

```
Find the sequence and sequence frame with the largest value in a float frame attribute
```

<a id="sym-208875"></a>

## UAnimDatabaseFrameAttributeLibrary::FindFrameAttributeMinimumSequence

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1284 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FindFrameAttributeMinimumSequence(UAnimSequence * & OutAnimSequence,float & OutAnimSequenceTime,bool & bOutAnimSequenceMirrored,float & OutMinimumValue,const FAnimDatabaseFrameAttribute & FrameAttribute,const UAnimDatabase * Database)
```

[Разбор связанной реализации](symbols-0208.md#sym-207520)

Комментарий исходника

```
Find the sequence with the smallest value in a float frame attribute
```

<a id="sym-208876"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1296 · prototype

```
UE_API bool UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(const FAnimDatabaseFrameAttribute & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207658)

Комментарий исходника

```
Checks if the frame ranges associated with two frame attributes are equal
```

<a id="sym-208877"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeIntersection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1300 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeIntersection(const FAnimDatabaseFrameAttribute & InFrameAttribute,const FAnimDatabaseFrameRanges & InFrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207522)

Комментарий исходника

```
Returns the intersection of a frame attribute and some range set.
```

<a id="sym-208878"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeBoolToFrameRanges

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1304 · prototype

```
UE_API FAnimDatabaseFrameRanges UAnimDatabaseFrameAttributeLibrary::FrameAttributeBoolToFrameRanges(const FAnimDatabaseFrameAttribute & BoolFrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207641)

Комментарий исходника

```
Converts a Bool frame attribute into frame ranges
```

<a id="sym-208879"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesToBool

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1308 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesToBool(const FAnimDatabaseFrameRanges & ActiveFrameRanges,const FAnimDatabaseFrameRanges & InFrameRanges)
```

[Разбор связанной реализации](symbols-0208.md#sym-207642)

Комментарий исходника

```
Converts frame ranges to a Bool frame attribute
```

<a id="sym-208880"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSelect

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1312 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeSelect(const FAnimDatabaseFrameAttribute & Cond,const FAnimDatabaseFrameAttribute & True,const FAnimDatabaseFrameAttribute & False)
```

[Разбор связанной реализации](symbols-0208.md#sym-207643)

Комментарий исходника

```
Selects between True and False based on the given condition bool frame attribute
```

<a id="sym-208881"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeRepeatFirstInRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1319 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeRepeatFirstInRange(const FAnimDatabaseFrameAttribute & FrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207644)

Комментарий исходника

```
Creates a frame attribute that repeats the first value in each range for the rest of the range
```

<a id="sym-208882"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAdd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1325 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeAdd(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207523)

Комментарий исходника

```
Adds two frame attributes. Assumes types are compatible
```

<a id="sym-208883"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtract

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1329 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtract(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207524)

Комментарий исходника

```
Subtracts two frame attributes. Assumes types are compatible
```

<a id="sym-208884"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiply

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1333 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiply(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207525)

Комментарий исходника

```
Multiplies two frame attributes. Assumes types are compatible
```

<a id="sym-208885"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDivide

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1337 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeDivide(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207526)

Комментарий исходника

```
Divides two frame attributes. Assumes types are compatible
```

<a id="sym-208886"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeMax

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1341 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeMax(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207527)

Комментарий исходника

```
Computes the component-wise maximum of two frame attributes. Assumes types are compatible
```

<a id="sym-208887"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeMin

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1345 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeMin(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207528)

Комментарий исходника

```
Computes the component-wise minimum of two frame attributes. Assumes types are compatible
```

<a id="sym-208888"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDot

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1349 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeDot(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207529)

Комментарий исходника

```
Computes the dot product of two frame attributes. Assumes types are compatible
```

<a id="sym-208889"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeCross

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1353 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeCross(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207530)

Комментарий исходника

```
Computes the cross product of two frame attributes. Assumes types are compatible
```

<a id="sym-208890"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAddFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1359 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeAddFloat(const FAnimDatabaseFrameAttribute & A,const float B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207531)

Комментарий исходника

```
Adds a constant float value to a frame attribute. Assumes types are compatible
```

<a id="sym-208891"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtractFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1363 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtractFloat(const FAnimDatabaseFrameAttribute & A,const float B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207532)

Комментарий исходника

```
Subtracts a constant float value to a frame attribute. Assumes types are compatible
```

<a id="sym-208892"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiplyFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1367 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiplyFloat(const FAnimDatabaseFrameAttribute & A,const float B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207533)

Комментарий исходника

```
Multiplies a frame attribute by a constant float value. Assumes types are compatible
```

<a id="sym-208893"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDivideFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1371 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeDivideFloat(const FAnimDatabaseFrameAttribute & A,const float B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207534)

Комментарий исходника

```
Divides a frame attribute by a constant float value. Assumes types are compatible
```

<a id="sym-208894"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeMaxFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1375 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeMaxFloat(const FAnimDatabaseFrameAttribute & A,const float B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207535)

Комментарий исходника

```
Computes the component-wise maximum of a frame attribute and a float value. Assumes types are compatible
```

<a id="sym-208895"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeMinFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1379 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeMinFloat(const FAnimDatabaseFrameAttribute & A,const float B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207536)

Комментарий исходника

```
Computes the component-wise minimum of a frame attribute and a float value. Assumes types are compatible
```

<a id="sym-208896"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAddVector

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1384 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeAddVector(const FAnimDatabaseFrameAttribute & A,const FVector B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207537)

Комментарий исходника

```
Adds a constant vector value to a frame attribute. Assumes types are compatible
```

<a id="sym-208897"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtractVector

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1388 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtractVector(const FAnimDatabaseFrameAttribute & A,const FVector B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207538)

Комментарий исходника

```
Subtracts a constant vector value to a frame attribute. Assumes types are compatible
```

<a id="sym-208898"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiplyVector

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1392 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiplyVector(const FAnimDatabaseFrameAttribute & A,const FVector B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207539)

Комментарий исходника

```
Multiplies a frame attribute by a constant vector value. Assumes types are compatible
```

<a id="sym-208899"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDivideVector

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1396 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeDivideVector(const FAnimDatabaseFrameAttribute & A,const FVector B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207540)

Комментарий исходника

```
Divides a frame attribute by a constant vector value. Assumes types are compatible
```

<a id="sym-208900"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeQuatMultiply

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1401 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeQuatMultiply(const FQuat A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207541)

Комментарий исходника

```
Multiplies a frame attribute by a constant quat value. Assumes types are compatible
```

<a id="sym-208901"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeQuatDivide

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1405 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeQuatDivide(const FQuat A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207542)

Комментарий исходника

```
Divides a frame attribute by a constant quat value. Assumes types are compatible
```

<a id="sym-208902"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiplyQuat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1409 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiplyQuat(const FAnimDatabaseFrameAttribute & A,const FQuat B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207543)

Комментарий исходника

```
Multiplies a frame attribute by a constant quat value. Assumes types are compatible
```

<a id="sym-208903"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDivideQuat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1413 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeDivideQuat(const FAnimDatabaseFrameAttribute & A,const FQuat B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207544)

Комментарий исходника

```
Divides a frame attribute by a constant quat value. Assumes types are compatible
```

<a id="sym-208904"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformMultiply

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1418 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformMultiply(const FTransform & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207545)

Комментарий исходника

```
Multiplies a frame attribute by a constant transform value. Assumes types are compatible
```

<a id="sym-208905"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformDivide

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1422 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformDivide(const FTransform & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207546)

Комментарий исходника

```
Divides a frame attribute by a constant transform value. Assumes types are compatible
```

<a id="sym-208906"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiplyTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1426 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiplyTransform(const FAnimDatabaseFrameAttribute & A,const FTransform & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207547)

Комментарий исходника

```
Multiplies a frame attribute by a constant transform value. Assumes types are compatible
```

<a id="sym-208907"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDivideTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1430 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeDivideTransform(const FAnimDatabaseFrameAttribute & A,const FTransform & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207548)

Комментарий исходника

```
Divides a frame attribute by a constant transform value. Assumes types are compatible
```

<a id="sym-208908"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformApply

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1434 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformApply(const FTransform & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207549)

Комментарий исходника

```
Applies a constant transformation to a frame attribute. Assumes types are compatible
```

<a id="sym-208909"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeApplyTransformLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1438 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeApplyTransformLocation(const FAnimDatabaseFrameAttribute & A,const FVector B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207550)

Комментарий исходника

```
Applies a transformation to a constant location vector. Assumes types are compatible
```

<a id="sym-208910"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeApplyTransformDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1442 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeApplyTransformDirection(const FAnimDatabaseFrameAttribute & A,const FVector B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207551)

Комментарий исходника

```
Applies a transformation to a constant direction vector. Assumes types are compatible
```

<a id="sym-208911"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAddAngleDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1447 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeAddAngleDegrees(const FAnimDatabaseFrameAttribute & A,const float B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207552)

Комментарий исходника

```
Adds a constant angle value in degrees to an angle frame attribute.
```

<a id="sym-208912"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtractAngleDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1451 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtractAngleDegrees(const FAnimDatabaseFrameAttribute & A,const float B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207553)

Комментарий исходника

```
Subtracts a constant angle value in degrees to an angle frame attribute.
```

<a id="sym-208913"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAddAngleRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1455 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeAddAngleRadians(const FAnimDatabaseFrameAttribute & A,const float B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207554)

Комментарий исходника

```
Adds a constant angle value in radians to an angle frame attribute.
```

<a id="sym-208914"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtractAngleRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1459 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtractAngleRadians(const FAnimDatabaseFrameAttribute & A,const float B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207555)

Комментарий исходника

```
Subtracts a constant angle value in radians to an angle frame attribute.
```

<a id="sym-208915"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesAdd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1465 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesAdd(TArray<FAnimDatabaseFrameAttribute> & Out,const TArray<FAnimDatabaseFrameAttribute> & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207556)

Комментарий исходника

```
Adds a frame attribute to multiple others. Assumes types are compatible
```

<a id="sym-208916"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesAddArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1466 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesAddArrayView(const TArrayView<FAnimDatabaseFrameAttribute> Out,const TArrayView<const FAnimDatabaseFrameAttribute> A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207557)

<a id="sym-208917"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesSubtract

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1470 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesSubtract(TArray<FAnimDatabaseFrameAttribute> & Out,const TArray<FAnimDatabaseFrameAttribute> & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207559)

Комментарий исходника

```
Subtracts a frame attribute to multiple others. Assumes types are compatible
```

<a id="sym-208918"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesSubtractArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1471 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesSubtractArrayView(const TArrayView<FAnimDatabaseFrameAttribute> Out,const TArrayView<const FAnimDatabaseFrameAttribute> A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207560)

<a id="sym-208919"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesMultiply

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1475 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesMultiply(TArray<FAnimDatabaseFrameAttribute> & Out,const TArray<FAnimDatabaseFrameAttribute> & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207562)

Комментарий исходника

```
Multiplies a frame attribute to multiple others. Assumes types are compatible
```

<a id="sym-208920"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesMultiplyArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1476 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesMultiplyArrayView(const TArrayView<FAnimDatabaseFrameAttribute> Out,const TArrayView<const FAnimDatabaseFrameAttribute> A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207563)

<a id="sym-208921"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesDivide

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1480 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesDivide(TArray<FAnimDatabaseFrameAttribute> & Out,const TArray<FAnimDatabaseFrameAttribute> & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207565)

Комментарий исходника

```
Divides a frame attribute to multiple others. Assumes types are compatible
```

<a id="sym-208922"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesDivideArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1481 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesDivideArrayView(const TArrayView<FAnimDatabaseFrameAttribute> Out,const TArrayView<const FAnimDatabaseFrameAttribute> A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207566)

<a id="sym-208923"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1487 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeSum(const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes)
```

[Разбор связанной реализации](symbols-0208.md#sym-207648)

Комментарий исходника

```
Computes the sum of multiple frame attributes. Assumes all are the same type
```

<a id="sym-208924"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSumFromArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1488 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeSumFromArrayView(const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes)
```

[Разбор связанной реализации](symbols-0208.md#sym-207649)

<a id="sym-208925"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeWeightedSum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1492 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeWeightedSum(const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes,const TArray<float> & Weights)
```

[Разбор связанной реализации](symbols-0208.md#sym-207650)

Комментарий исходника

```
Computes the weighted sum of multiple frame attributes. Assumes all are the same type
```

<a id="sym-208926"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeWeightedSumFromArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1493 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeWeightedSumFromArrayView(const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const TArrayView<const float> Weights)
```

[Разбор связанной реализации](symbols-0208.md#sym-207651)

<a id="sym-208927"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDynamicWeightedSum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1497 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeDynamicWeightedSum(const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes,const TArray<FAnimDatabaseFrameAttribute> & Weights)
```

[Разбор связанной реализации](symbols-0208.md#sym-207652)

Комментарий исходника

```
Computes the weighted sum of multiple frame attributes where the weights are dynamic. Assumes all are the same type
```

<a id="sym-208928"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDynamicWeightedSumFromArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1498 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeDynamicWeightedSumFromArrayView(const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const TArrayView<const FAnimDatabaseFrameAttribute> Weights)
```

[Разбор связанной реализации](symbols-0208.md#sym-207653)

<a id="sym-208929"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeProduct

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1502 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeProduct(const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes)
```

[Разбор связанной реализации](symbols-0208.md#sym-207654)

Комментарий исходника

```
Computes the product of multiple frame attributes. Assumes all are the same type
```

<a id="sym-208930"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeProductFromArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1503 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeProductFromArrayView(const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes)
```

[Разбор связанной реализации](symbols-0208.md#sym-207655)

<a id="sym-208931"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeCopy

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1509 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeCopy(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207598)

Комментарий исходника

```
Copies a frame attribute.
```

<a id="sym-208932"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeNegate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1513 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeNegate(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207599)

Комментарий исходника

```
Negates a frame attribute. Assumes types can be negated
```

<a id="sym-208933"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeInvert

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1517 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeInvert(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207600)

Комментарий исходника

```
Inverts a frame attribute. Assumes types can be inverted. For float attributes this computes 1/A
```

<a id="sym-208934"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAbs

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1521 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeAbs(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207601)

Комментарий исходника

```
Takes the absolute value of a frame attribute. Assumes operation is valid on the input type
```

<a id="sym-208935"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLog

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1525 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeLog(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207602)

Комментарий исходника

```
Takes the log value of a frame attribute. Assumes operation is valid on the input type
```

<a id="sym-208936"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeExp

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1529 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeExp(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207603)

Комментарий исходника

```
Takes the exp value of a frame attribute. Assumes operation is valid on the input type
```

<a id="sym-208937"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSin

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1533 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeSin(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207604)

Комментарий исходника

```
Takes the sin value of a frame attribute. Assumes input is an Angle attribute.
```

<a id="sym-208938"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeCos

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1537 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeCos(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207605)

Комментарий исходника

```
Takes the cos value of a frame attribute. Assumes input is an Angle attribute.
```

<a id="sym-208939"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAtan2

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1541 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeAtan2(const FAnimDatabaseFrameAttribute & Y,const FAnimDatabaseFrameAttribute & X)
```

[Разбор связанной реализации](symbols-0208.md#sym-207606)

Комментарий исходника

```
Computes the atan2 value of two frame attributes. Assumes inputs are Float attributes. Output is an Angle attribute.
```

<a id="sym-208940"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeInverseMultiply

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1547 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeInverseMultiply(const FAnimDatabaseFrameAttribute & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207568)

Комментарий исходника

```
Computes inv(A) x B for two frame attributes. Assumes types are compatible
```

<a id="sym-208941"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiplyInverse

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1551 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeMultiplyInverse(const FAnimDatabaseFrameAttribute & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207569)

Комментарий исходника

```
Computes A x inv(B) for two frame attributes. This is the same as division. Assumes types are compatible
```

<a id="sym-208942"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesInverseMultiply

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1555 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesInverseMultiply(TArray<FAnimDatabaseFrameAttribute> & Out,const TArray<FAnimDatabaseFrameAttribute> & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207582)

Комментарий исходника

```
Computes inv(A) x B for arrays of frame attributes. Assumes types are compatible
```

<a id="sym-208943"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesInverseMultiplyArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1556 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesInverseMultiplyArrayView(const TArrayView<FAnimDatabaseFrameAttribute> Out,const TArrayView<const FAnimDatabaseFrameAttribute> A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207583)

<a id="sym-208944"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesMultiplyInverse

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1560 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesMultiplyInverse(TArray<FAnimDatabaseFrameAttribute> & Out,const TArray<FAnimDatabaseFrameAttribute> & A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207585)

Комментарий исходника

```
Computes A x inv(B) for arrays of frame attributes. Assumes types are compatible
```

<a id="sym-208945"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesMultiplyInverseArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1561 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesMultiplyInverseArrayView(const TArrayView<FAnimDatabaseFrameAttribute> Out,const TArrayView<const FAnimDatabaseFrameAttribute> A,const FAnimDatabaseFrameAttribute & B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207586)

<a id="sym-208946"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1567 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotate(const FAnimDatabaseFrameAttribute & Rotation,const FAnimDatabaseFrameAttribute & Vector)
```

[Разбор связанной реализации](symbols-0208.md#sym-207570)

Комментарий исходника

```
Rotates a vector frame attribute by the given rotation frame attribute
```

<a id="sym-208947"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeUnrotate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1571 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeUnrotate(const FAnimDatabaseFrameAttribute & Rotation,const FAnimDatabaseFrameAttribute & Vector)
```

[Разбор связанной реализации](symbols-0208.md#sym-207571)

Комментарий исходника

```
Unrotates a vector frame attribute by the given rotation frame attribute
```

<a id="sym-208948"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeQuatRotate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1575 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeQuatRotate(const FQuat & Rotation,const FAnimDatabaseFrameAttribute & Vector)
```

[Разбор связанной реализации](symbols-0208.md#sym-207572)

Комментарий исходника

```
Rotates a vector frame attribute by the given rotation
```

<a id="sym-208949"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeQuatUnrotate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1579 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeQuatUnrotate(const FQuat & Rotation,const FAnimDatabaseFrameAttribute & Vector)
```

[Разбор связанной реализации](symbols-0208.md#sym-207573)

Комментарий исходника

```
Unrotates a vector frame attribute by the given rotation
```

<a id="sym-208950"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotateDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1584 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotateDirection(const FAnimDatabaseFrameAttribute & Rotation,const FVector Direction=FVector::ForwardVector)
```

[Разбор связанной реализации](symbols-0208.md#sym-207594)

Комментарий исходника

```
Rotates the given constant direction by the rotation frame attribute
```

<a id="sym-208951"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeUnrotateDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1588 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeUnrotateDirection(const FAnimDatabaseFrameAttribute & Rotation,const FVector Direction=FVector::ForwardVector)
```

[Разбор связанной реализации](symbols-0208.md#sym-207595)

Комментарий исходника

```
Unrotates the given constant direction by the rotation frame attribute
```

<a id="sym-208952"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationBetweenDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1592 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationBetweenDirection(const FAnimDatabaseFrameAttribute & Directions,const FVector Direction=FVector::ForwardVector)
```

[Разбор связанной реализации](symbols-0208.md#sym-207596)

Комментарий исходника

```
Compute the rotation between the given direction frame attribute and the constant direction provided
```

<a id="sym-208953"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotateAndAdd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1596 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotateAndAdd(const FAnimDatabaseFrameAttribute & Vector,const FAnimDatabaseFrameAttribute & Rotation,const FAnimDatabaseFrameAttribute & Addition)
```

[Разбор связанной реализации](symbols-0208.md#sym-207574)

Комментарий исходника

```
Rotates and Adds a vector frame attribute by the given addition and rotation frame attributes
```

<a id="sym-208954"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtractAndUnrotate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1600 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeSubtractAndUnrotate(const FAnimDatabaseFrameAttribute & Vector,const FAnimDatabaseFrameAttribute & Subtraction,const FAnimDatabaseFrameAttribute & Rotation)
```

[Разбор связанной реализации](symbols-0208.md#sym-207575)

Комментарий исходника

```
Subtracts and Unrotates a vector frame attribute by the given subtract and rotation frame attributes
```

<a id="sym-208955"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesRotate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1604 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesRotate(TArray<FAnimDatabaseFrameAttribute> & OutVectors,const FAnimDatabaseFrameAttribute & Rotation,const TArray<FAnimDatabaseFrameAttribute> & InVectors)
```

[Разбор связанной реализации](symbols-0208.md#sym-207576)

Комментарий исходника

```
Rotates multiple frame attributes by a rotation frame attribute. Assumes types are compatible
```

<a id="sym-208956"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesRotateArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1605 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesRotateArrayView(const TArrayView<FAnimDatabaseFrameAttribute> OutVectors,const FAnimDatabaseFrameAttribute & Rotation,const TArrayView<const FAnimDatabaseFrameAttribute> InVectors)
```

[Разбор связанной реализации](symbols-0208.md#sym-207577)

<a id="sym-208957"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesUnrotate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1609 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesUnrotate(TArray<FAnimDatabaseFrameAttribute> & OutVectors,const FAnimDatabaseFrameAttribute & Rotation,const TArray<FAnimDatabaseFrameAttribute> & InVectors)
```

[Разбор связанной реализации](symbols-0208.md#sym-207579)

Комментарий исходника

```
Unrotates multiple frame attributes by a rotation frame attribute. Assumes types are compatible
```

<a id="sym-208958"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesUnrotateArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1610 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesUnrotateArrayView(const TArrayView<FAnimDatabaseFrameAttribute> OutVectors,const FAnimDatabaseFrameAttribute & Rotation,const TArrayView<const FAnimDatabaseFrameAttribute> InVectors)
```

[Разбор связанной реализации](symbols-0208.md#sym-207580)

<a id="sym-208959"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesRotateAndAdd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1614 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesRotateAndAdd(TArray<FAnimDatabaseFrameAttribute> & Out,const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes,const FAnimDatabaseFrameAttribute & Rotation,const FAnimDatabaseFrameAttribute & Addition)
```

[Разбор связанной реализации](symbols-0208.md#sym-207588)

Комментарий исходника

```
Rotates and adds multiple frame attributes by rotation and addition frame attributes. Assumes types are compatible
```

<a id="sym-208960"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesRotateAndAddArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1615 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesRotateAndAddArrayView(const TArrayView<FAnimDatabaseFrameAttribute> Out,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const FAnimDatabaseFrameAttribute & Rotation,const FAnimDatabaseFrameAttribute & Addition)
```

[Разбор связанной реализации](symbols-0208.md#sym-207589)

<a id="sym-208961"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesSubtractAndUnrotate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1619 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesSubtractAndUnrotate(TArray<FAnimDatabaseFrameAttribute> & Out,const TArray<FAnimDatabaseFrameAttribute> & FrameAttributes,const FAnimDatabaseFrameAttribute & Subtraction,const FAnimDatabaseFrameAttribute & Rotation)
```

[Разбор связанной реализации](symbols-0208.md#sym-207591)

Комментарий исходника

```
Subtracts and unrotates multiple frame attributes by subtraction and rotation frame attributes. Assumes types are compatible
```

<a id="sym-208962"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributesSubtractAndUnrotateArrayView

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1620 · prototype

```
UE_API void UAnimDatabaseFrameAttributeLibrary::FrameAttributesSubtractAndUnrotateArrayView(const TArrayView<FAnimDatabaseFrameAttribute> Out,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const FAnimDatabaseFrameAttribute & Subtraction,const FAnimDatabaseFrameAttribute & Rotation)
```

[Разбор связанной реализации](symbols-0208.md#sym-207592)

<a id="sym-208963"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeToRotationVector

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1624 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeToRotationVector(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207608)

Комментарий исходника

```
Converts a rotation frame attribute into an angular velocity frame attribute.
```

<a id="sym-208964"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFromRotationVector

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1628 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeFromRotationVector(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207609)

Комментарий исходника

```
Converts an angular velocity frame attribute into a rotation frame attribute.
```

<a id="sym-208965"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeX

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1634 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeX(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207610)

Комментарий исходника

```
Extracts the X component of a frame attribute. Assumes type is subscriptable
```

<a id="sym-208966"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeY

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1638 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeY(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207611)

Комментарий исходника

```
Extracts the Y component of a frame attribute. Assumes type is subscriptable
```

<a id="sym-208967"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeZ

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1642 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeZ(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207612)

Комментарий исходника

```
Extracts the Z component of a frame attribute. Assumes type is subscriptable
```

<a id="sym-208968"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeW

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1646 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeW(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207613)

Комментарий исходника

```
Extracts the W component of a frame attribute. Assumes type is subscriptable
```

<a id="sym-208969"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1650 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformLocation(const FAnimDatabaseFrameAttribute & Transform)
```

[Разбор связанной реализации](symbols-0208.md#sym-207617)

Комментарий исходника

```
Gets the Location part of a Transform frame attribute
```

<a id="sym-208970"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformRotation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1654 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformRotation(const FAnimDatabaseFrameAttribute & Transform)
```

[Разбор связанной реализации](symbols-0208.md#sym-207618)

Комментарий исходника

```
Gets the Rotation part of a Transform frame attribute
```

<a id="sym-208971"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1658 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeTransformScale(const FAnimDatabaseFrameAttribute & Transform)
```

[Разбор связанной реализации](symbols-0208.md#sym-207619)

Комментарий исходника

```
Gets the Scale part of a Transform frame attribute
```

<a id="sym-208972"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLength

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1662 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeLength(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207607)

Комментарий исходника

```
Computes the vector length of a frame attribute. Assumes type has a meaningful length
```

<a id="sym-208973"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeProject

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1666 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeProject(const FAnimDatabaseFrameAttribute & A,const FVector Projection=FVector (1.0f,1.0f,0.0f))
```

[Разбор связанной реализации](symbols-0208.md#sym-207597)

Комментарий исходника

```
Projects a frame attribute with the given vector. Assumes type is compatible
```

<a id="sym-208974"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributePitch

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1670 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributePitch(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207615)

Комментарий исходника

```
Extracts the Pitch component of a rotation frame attribute.
```

<a id="sym-208975"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeYaw

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1674 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeYaw(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207614)

Комментарий исходника

```
Extracts the Yaw component of a rotation frame attribute.
```

<a id="sym-208976"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeRoll

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1678 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeRoll(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207616)

Комментарий исходника

```
Extracts the Roll component of a rotation frame attribute.
```

<a id="sym-208977"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeEqual

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1684 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeEqual(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207620)

Комментарий исходника

```
Returns a bool frame attribute describing if two frame attributes are numerically equal on each frame
```

<a id="sym-208978"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeEqualTransform

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1688 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeEqualTransform(const FAnimDatabaseFrameAttribute & TransformFrameAttribute,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0208.md#sym-207621)

Комментарий исходника

```
Returns a bool frame attribute describing if the given transform attribute is equal to the provided transform on each frame
```

<a id="sym-208979"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeGreaterThanFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1692 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeGreaterThanFloat(const FAnimDatabaseFrameAttribute & FloatFrameAttribute,const float Threshold)
```

[Разбор связанной реализации](symbols-0208.md#sym-207622)

Комментарий исходника

```
Compares if a float frame attribute is greater than the given threshold and returns a bool frame attribute
```

<a id="sym-208980"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLessThanFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1696 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeLessThanFloat(const FAnimDatabaseFrameAttribute & FloatFrameAttribute,const float Threshold)
```

[Разбор связанной реализации](symbols-0208.md#sym-207623)

Комментарий исходника

```
Compares if a float frame attribute is less than the given threshold and returns a bool frame attribute
```

<a id="sym-208981"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeGreaterThanAngleDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1700 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeGreaterThanAngleDegrees(const FAnimDatabaseFrameAttribute & AngleFrameAttribute,const float Threshold)
```

[Разбор связанной реализации](symbols-0208.md#sym-207624)

Комментарий исходника

```
Compares if a angle frame attribute is greater than the given threshold in degrees and returns a bool frame attribute
```

<a id="sym-208982"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLessThanAngleDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1704 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeLessThanAngleDegrees(const FAnimDatabaseFrameAttribute & AngleFrameAttribute,const float Threshold)
```

[Разбор связанной реализации](symbols-0208.md#sym-207625)

Комментарий исходника

```
Compares if a angle frame attribute is less than the given threshold in degrees and returns a bool frame attribute
```

<a id="sym-208983"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeGreaterThanAngleRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1708 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeGreaterThanAngleRadians(const FAnimDatabaseFrameAttribute & AngleFrameAttribute,const float Threshold)
```

[Разбор связанной реализации](symbols-0208.md#sym-207626)

Комментарий исходника

```
Compares if a angle frame attribute is greater than the given threshold in radians and returns a bool frame attribute
```

<a id="sym-208984"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLessThanAngleRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1712 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeLessThanAngleRadians(const FAnimDatabaseFrameAttribute & AngleFrameAttribute,const float Threshold)
```

[Разбор связанной реализации](symbols-0208.md#sym-207627)

Комментарий исходника

```
Compares if a angle frame attribute is less than the given threshold in radians and returns a bool frame attribute
```

<a id="sym-208985"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeNot

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1716 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeNot(const FAnimDatabaseFrameAttribute & A)
```

[Разбор связанной реализации](symbols-0208.md#sym-207645)

Комментарий исходника

```
Computes the logical not of a bool frame attribute
```

<a id="sym-208986"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1720 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeAnd(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207646)

Комментарий исходника

```
Computes the logical and of two bool frame attributes
```

<a id="sym-208987"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeOr

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1724 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeOr(FAnimDatabaseFrameAttribute A,FAnimDatabaseFrameAttribute B)
```

[Разбор связанной реализации](symbols-0208.md#sym-207647)

Комментарий исходника

```
Computes the logical or of two bool frame attributes
```

<a id="sym-208988"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeBoolToFloat

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1728 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeBoolToFloat(const FAnimDatabaseFrameAttribute & BoolFrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207628)

Комментарий исходника

```
Converts a bool frame attribute to a float frame attribute
```

<a id="sym-208989"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngleToFloatDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1732 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngleToFloatDegrees(const FAnimDatabaseFrameAttribute & AngleFrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207629)

Комментарий исходника

```
Converts an angle frame attribute to a float frame attribute in degrees
```

<a id="sym-208990"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngleToFloatRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1736 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeAngleToFloatRadians(const FAnimDatabaseFrameAttribute & AngleFrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207630)

Комментарий исходника

```
Converts an angle frame attribute to a float frame attribute in radians
```

<a id="sym-208991"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFloatToBool

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1740 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeFloatToBool(const FAnimDatabaseFrameAttribute & FloatFrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207631)

Комментарий исходника

```
Converts a float frame attribute to a bool frame attribute
```

<a id="sym-208992"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFloatToAngleDegrees

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1744 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeFloatToAngleDegrees(const FAnimDatabaseFrameAttribute & FloatFrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207632)

Комментарий исходника

```
Converts a float frame attribute to an angle frame attribute in degrees
```

<a id="sym-208993"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFloatToAngleRadians

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1748 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeFloatToAngleRadians(const FAnimDatabaseFrameAttribute & FloatFrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207633)

Комментарий исходника

```
Converts a float frame attribute to an angle frame attribute in radians
```

<a id="sym-208994"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionToLocation

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1752 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionToLocation(const FAnimDatabaseFrameAttribute & DirectionFrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207634)

Комментарий исходника

```
Converts a direction frame attribute to a location frame attribute
```

<a id="sym-208995"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationToDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1756 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationToDirection(const FAnimDatabaseFrameAttribute & LocationFrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207635)

Комментарий исходника

```
Converts a location frame attribute to a direction frame attribute (normalizing the result)
```

<a id="sym-208996"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeVelocityToDirection

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1760 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeVelocityToDirection(const FAnimDatabaseFrameAttribute & VelocityFrameAttribute)
```

[Разбор связанной реализации](symbols-0208.md#sym-207636)

Комментарий исходника

```
Converts a velocity frame attribute to a direction frame attribute (normalizing the result)
```

<a id="sym-208997"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeExtractPhase

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1766 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeExtractPhase(const FAnimDatabaseFrameRanges & FrameRanges,const FAnimDatabaseFrames & ZeroPhaseFrames,const FAnimDatabaseFrames & HalfPhaseFrames,const EAnimDatabasePhaseExtrapolationMode ExtrapolationMode=EAnimDatabasePhaseExtrapolationMode::Repeat)
```

[Разбор связанной реализации](symbols-0208.md#sym-207637)

Комментарий исходника

```
Extracts a phase angle from two sets of frames representing the start of the phase and half way through the phase
```

<a id="sym-208998"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFilterGaussian

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1772 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeFilterGaussian(const FAnimDatabaseFrameAttribute & FloatFrameAttribute,const float StandardDeviationInFrames=3.0f)
```

[Разбор связанной реализации](symbols-0208.md#sym-207638)

Комментарий исходника

```
Applies a Gaussian smoothing filter to the values in each range of a frame attribute. Assumes type is compatible
```

<a id="sym-208999"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFilterSavGol

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1776 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeFilterSavGol(const FAnimDatabaseFrameAttribute & FloatFrameAttribute,const int32 FilterWidthInFrames=7,const int32 PolynomialDegree=3,const bool bGaussianWindowed=true)
```

[Разбор связанной реализации](symbols-0208.md#sym-207639)

Комментарий исходника

```
Applies a SavGol filter to the values in each range of a frame attribute. Assumes type is compatible
```

<a id="sym-209000"></a>

## UAnimDatabaseFrameAttributeLibrary::FrameAttributeFilterMajorityVote

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/Public/AnimDatabaseFrameAttribute.h, строка 1780 · prototype

```
UE_API FAnimDatabaseFrameAttribute UAnimDatabaseFrameAttributeLibrary::FrameAttributeFilterMajorityVote(const FAnimDatabaseFrameAttribute & BoolFrameAttribute,const int32 FilterWidthInFrames=5)
```

[Разбор связанной реализации](symbols-0208.md#sym-207640)

Комментарий исходника

```
Applies a majority vote filter to the values in each range of a frame attribute. Assumes type is compatible
```

